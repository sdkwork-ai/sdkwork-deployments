//! Answers whether public DNS actually serves one stored resolution record.
//!
//! This is deliberately *not* the cloud-account sync. The sync reads the
//! provider's own inventory over an authenticated API and therefore needs a
//! bound account; this check asks a resolver what anybody on the internet
//! sees, which needs no credential at all. That difference is what lets the
//! resolution page verify a record whose zone has no provider attached, and
//! it is also the only axis that proves propagation actually happened.
//!
//! The port returns evidence, never an error for a negative answer: "the
//! resolver could not be reached" and "the record is genuinely absent" are
//! different facts, and collapsing them into one would let a network blip
//! overwrite a record's real verification state.

use async_trait::async_trait;
use sdkwork_deploy_contract::{dns_verification_status, DeployServiceResult};

/// One record as the check needs to see it: the absolute owner name, its
/// type, and the value the operator expects to find there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DnsRecordVerificationTarget {
    pub record_name: String,
    pub record_type: String,
    pub record_value: String,
}

/// Evidence produced by one check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DnsRecordVerificationOutcome {
    /// One of [`dns_verification_status`]'s constants.
    pub status: String,
    /// Resolver words for a negative answer, capped for display.
    pub message: Option<String>,
}

impl DnsRecordVerificationOutcome {
    pub fn verified() -> Self {
        Self {
            status: dns_verification_status::VERIFIED.to_owned(),
            message: None,
        }
    }

    pub fn mismatched(message: impl Into<String>) -> Self {
        Self {
            status: dns_verification_status::MISMATCHED.to_owned(),
            message: Some(message.into()),
        }
    }

    pub fn unreachable(message: impl Into<String>) -> Self {
        Self {
            status: dns_verification_status::UNREACHABLE.to_owned(),
            message: Some(message.into()),
        }
    }
}

#[async_trait]
pub trait DnsRecordVerifierPort: Send + Sync {
    async fn verify_record(
        &self,
        target: &DnsRecordVerificationTarget,
    ) -> DeployServiceResult<DnsRecordVerificationOutcome>;
}

/// The default: no resolver was installed.
///
/// Answers `UNREACHABLE` rather than `MISMATCHED`, because a deployment that
/// cannot resolve anything has produced no evidence about the record.
pub struct UnconfiguredDnsRecordVerifier;

#[async_trait]
impl DnsRecordVerifierPort for UnconfiguredDnsRecordVerifier {
    async fn verify_record(
        &self,
        _target: &DnsRecordVerificationTarget,
    ) -> DeployServiceResult<DnsRecordVerificationOutcome> {
        Ok(DnsRecordVerificationOutcome::unreachable(
            "no DNS resolver is configured for this deployment",
        ))
    }
}

/// Longest resolver message kept. The column is `VARCHAR(512)` and a provider's
/// verbose SERVFAIL reason is not worth a truncation error at the store.
pub const MAX_VERIFICATION_MESSAGE_CHARS: usize = 500;

/// Truncates a resolver message to what the store accepts, on a char boundary
/// so multi-byte text is never split.
pub fn clamp_verification_message(message: &str) -> String {
    let trimmed = message.trim();
    if trimmed.chars().count() <= MAX_VERIFICATION_MESSAGE_CHARS {
        return trimmed.to_owned();
    }
    trimmed
        .chars()
        .take(MAX_VERIFICATION_MESSAGE_CHARS)
        .collect::<String>()
}

#[cfg(test)]
mod tests {
    use super::{clamp_verification_message, MAX_VERIFICATION_MESSAGE_CHARS};

    #[test]
    fn short_messages_pass_through_trimmed() {
        assert_eq!(clamp_verification_message("  no records  "), "no records");
    }

    #[test]
    fn long_ascii_messages_are_capped() {
        let capped = clamp_verification_message(&"x".repeat(MAX_VERIFICATION_MESSAGE_CHARS + 50));
        assert_eq!(capped.chars().count(), MAX_VERIFICATION_MESSAGE_CHARS);
    }

    #[test]
    fn long_multibyte_messages_stay_on_a_char_boundary() {
        let capped = clamp_verification_message(&"测".repeat(MAX_VERIFICATION_MESSAGE_CHARS + 10));
        assert_eq!(capped.chars().count(), MAX_VERIFICATION_MESSAGE_CHARS);
        // Would have panicked on a mid-character slice.
        assert_eq!(capped.chars().next(), Some('测'));
    }
}
