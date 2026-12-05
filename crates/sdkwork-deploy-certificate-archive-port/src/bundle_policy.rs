//! The bundle policy: which material kinds are archived, and the bytes that are
//! handed to the store.
//!
//! Every generated file is archived, including the private key. The edge loads a
//! certificate *from Drive* (see `certificate-store-and-edge-resolution.md`), so
//! a bundle without its key could not be served. The bound on the key is the
//! space's ACL — creator, generating operators, admin, and the web server — and
//! the `PUBLIC`/`FULL` policy pair still exists so a deployment can declare what
//! it intends to publish; `PUBLIC` is now a strict subset that this build does not
//! produce, and `FULL` is what every archive is.

use sdkwork_deploy_certificate_material::{CertificateFile, MaterialKind};

use crate::layout::{archived_file_name, ArchiveBundleKind, LayoutError, MANIFEST_MEDIA_TYPE};

/// One file of an archive: the name Drive records and the bytes to write.
///
/// The bytes are owned here rather than borrowed so a caller can hold a plan
/// while reading rows in a transaction. Under `FULL` this includes the private
/// key, so a plan is key material and must not be logged or sent over the wire.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArchiveFileContent {
    pub file_name: String,
    pub content: Vec<u8>,
    pub media_type: String,
}

/// Builds the archive write plan from an assembled bundle.
///
/// Files arrive in [`MaterialKind::ALL`] order from the material crate; this keeps
/// the archive's own order and appends the manifest last.
///
/// # Errors
///
/// * [`ArchiveBundleError::PrivateKeyPolicy`] if a caller asks for `PUBLIC`: a
///   public-only bundle cannot be served by the edge, so silently producing one
///   would publish a certificate that never answers a handshake.
/// * [`ArchiveBundleError::MissingFile`] when the bundle has no bytes for a kind
///   the archive is supposed to contain. An empty `chain.pem` is legitimate (a
///   self-signed development certificate has no intermediates) and is written as
///   an empty file; a *missing* row is not, because the manifest would then claim
///   a file nobody wrote.
pub fn archive_bundle_files(
    bundle_kind: ArchiveBundleKind,
    files: &[CertificateFile],
    manifest: &[u8],
) -> Result<Vec<ArchiveFileContent>, ArchiveBundleError> {
    if bundle_kind != ArchiveBundleKind::Full {
        return Err(ArchiveBundleError::PrivateKeyPolicy);
    }
    let mut plan = Vec::with_capacity(crate::layout::ARCHIVED_BUNDLE_FILES.len() + 1);
    for kind in crate::layout::ARCHIVED_BUNDLE_FILES {
        let file =
            files
                .iter()
                .find(|file| file.kind == kind)
                .ok_or(ArchiveBundleError::MissingFile {
                    kind: kind.as_str(),
                })?;
        plan.push(ArchiveFileContent {
            file_name: archived_file_name(kind).to_owned(),
            content: file.content.clone(),
            media_type: kind.media_type().to_owned(),
        });
    }
    plan.push(ArchiveFileContent {
        file_name: crate::layout::MANIFEST_FILE_NAME.to_owned(),
        content: manifest.to_vec(),
        media_type: MANIFEST_MEDIA_TYPE.to_owned(),
    });
    Ok(plan)
}

/// Why a bundle could not be turned into an archive plan.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ArchiveBundleError {
    /// `PUBLIC` was requested, which cannot serve a TLS handshake.
    #[error(
        "certificate archives must carry the private key (bundle FULL); \
         a PUBLIC-only bundle cannot be served by the edge"
    )]
    PrivateKeyPolicy,
    #[error("the issued bundle has no {kind} file to archive")]
    MissingFile { kind: &'static str },
    #[error(transparent)]
    Layout(#[from] LayoutError),
}

/// A refusal, spelled out for the operator.
///
/// Kept separate from [`ArchiveBundleError`] so the wording lives in one place and
/// the API layer can pass it through as the problem detail.
#[must_use]
pub fn private_key_refusal_detail() -> &'static str {
    "CERTIFICATE_ARCHIVE_POLICY_UNSUPPORTED: certificate archives carry the private key so the \
     edge can serve them; the bundle policy can only be FULL"
}

/// The material kinds an archive writes, for documentation and tests.
#[must_use]
pub fn archived_material_kinds() -> [MaterialKind; 5] {
    crate::layout::ARCHIVED_BUNDLE_FILES
}

#[cfg(test)]
mod tests {
    use sdkwork_deploy_certificate_material::CertificateFile;

    use super::*;

    fn bundle() -> Vec<CertificateFile> {
        MaterialKind::ALL
            .into_iter()
            .map(|kind| CertificateFile {
                kind,
                content: format!("{} bytes", kind.as_str()).into_bytes(),
            })
            .collect()
    }

    #[test]
    fn every_generated_file_reaches_the_plan() {
        let plan = archive_bundle_files(ArchiveBundleKind::Full, &bundle(), b"{}\n").expect("plan");
        let names: Vec<&str> = plan.iter().map(|file| file.file_name.as_str()).collect();
        assert_eq!(
            names,
            vec![
                "cert.pem",
                "chain.pem",
                "root.pem",
                "privkey.pem",
                "fullchain.pem",
                "manifest.json"
            ]
        );
        // The key is present because the edge must be able to terminate TLS from
        // the Drive bundle alone; its protection is the space ACL.
        let private_key = plan
            .iter()
            .find(|file| file.file_name == "privkey.pem")
            .expect("privkey.pem must be in the plan");
        assert!(!private_key.content.is_empty());
    }

    #[test]
    fn a_public_only_archive_is_refused_instead_of_written() {
        // A bundle without the key cannot answer a handshake. Writing one would
        // publish a certificate that silently never serves.
        assert_eq!(
            archive_bundle_files(ArchiveBundleKind::Public, &bundle(), b"{}\n"),
            Err(ArchiveBundleError::PrivateKeyPolicy)
        );
    }

    #[test]
    fn a_missing_file_is_refused() {
        let files: Vec<CertificateFile> = bundle()
            .into_iter()
            .filter(|file| file.kind != MaterialKind::RootCert)
            .collect();
        let error = archive_bundle_files(ArchiveBundleKind::Full, &files, b"{}\n")
            .expect_err("must refuse");
        assert_eq!(
            error,
            ArchiveBundleError::MissingFile {
                kind: MaterialKind::RootCert.as_str()
            }
        );
    }

    #[test]
    fn an_empty_intermediate_chain_is_written_rather_than_skipped() {
        // A self-signed development certificate genuinely has no intermediates.
        // The file must exist and be empty, or the manifest claims a file that is
        // not there.
        let mut files = bundle();
        for file in &mut files {
            if file.kind == MaterialKind::IntermediateChain {
                file.content.clear();
            }
        }
        let plan = archive_bundle_files(ArchiveBundleKind::Full, &files, b"{}\n").expect("plan");
        let chain = plan
            .iter()
            .find(|file| file.file_name == "chain.pem")
            .expect("chain.pem");
        assert!(chain.content.is_empty());
    }

    #[test]
    fn the_manifest_is_last_and_typed_as_json() {
        let plan = archive_bundle_files(ArchiveBundleKind::Full, &bundle(), b"{}").expect("plan");
        let last = plan.last().expect("manifest");
        assert_eq!(last.file_name, "manifest.json");
        assert_eq!(last.media_type, MANIFEST_MEDIA_TYPE);
        assert!(plan[..plan.len() - 1]
            .iter()
            .all(|file| file.media_type == "application/x-pem-file"));
    }

    #[test]
    fn the_refusal_detail_names_the_private_key() {
        assert!(private_key_refusal_detail().contains("private key"));
        assert_eq!(
            archived_material_kinds(),
            [
                MaterialKind::LeafCert,
                MaterialKind::IntermediateChain,
                MaterialKind::RootCert,
                MaterialKind::PrivateKey,
                MaterialKind::FullChain
            ]
        );
    }
}
