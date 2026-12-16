//! Read model for anonymous file ownership publication. Administration and
//! database identity never cross this boundary.

use sdkwork_deploy_contract::DeployServiceResult;

pub const MAX_PUBLIC_FILE_BYTES: usize = 4096;

pub trait PublicVerificationRepositoryPort {
    fn lookup_publication(
        &self,
        host: &str,
    ) -> impl std::future::Future<Output = DeployServiceResult<Vec<(String, String)>>> + Send;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublishedVerificationFile {
    pub content: String,
}

/// Lowercase an HTTP Host; no URL syntax, list, wildcard, credentials, or
/// multi-level domain names are allowed to choose tenant/distribution scope.
pub fn normalize_public_host(raw: &str) -> Option<String> {
    let host = raw
        .trim()
        .strip_suffix('.')
        .unwrap_or(raw.trim())
        .to_ascii_lowercase();
    if host.is_empty()
        || host.len() > 253
        || host.contains(':')
        || host.contains(['/', '\\', '@', '*', ' '])
        || host.split('.').any(|label| {
            label.is_empty()
                || label.len() > 63
                || label.starts_with('-')
                || label.ends_with('-')
                || !label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
    {
        return None;
    }
    Some(host)
}

/// Only a single filename in the designated roots; the API may read .html/.xml
/// for other platforms, while public DNS is intentionally never resolved here.
pub fn verification_file_name(raw: &str) -> Option<&str> {
    let legal_suffix = [".txt", ".html", ".xml"]
        .iter()
        .any(|suffix| raw.ends_with(suffix));
    let names_ok = raw.len() <= 128
        && raw
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || [b'.', b'-', b'_'].contains(&byte));
    (legal_suffix
        && names_ok
        && raw
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphanumeric))
    .then_some(raw)
}

#[cfg(test)]
mod tests {
    use super::{normalize_public_host, verification_file_name};
    #[test]
    fn only_a_bare_host_and_single_filename_reach_public_reads() {
        assert_eq!(normalize_public_host(" MP.Example.COM.:443 "), None);
        assert_eq!(
            normalize_public_host("mp.example.com."),
            Some("mp.example.com".into())
        );
        assert_eq!(normalize_public_host("*.example.com"), None);
        assert_eq!(normalize_public_host("x/example.com"), None);
        assert_eq!(
            verification_file_name("MP_verify_tok.txt"),
            Some("MP_verify_tok.txt")
        );
        assert_eq!(verification_file_name("../MP_verify_tok.txt"), None);
        assert_eq!(verification_file_name("dir/MP_verify_tok.txt"), None);
        assert_eq!(verification_file_name("MP_verify_tok.TXT"), None);
    }
}
