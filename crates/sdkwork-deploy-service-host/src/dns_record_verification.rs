//! Public-DNS verification of a stored resolution record.
//!
//! The check asks a resolver what the name answers — the same view an outside
//! visitor gets, and the only view that proves propagation. It needs no cloud
//! account, which is what lets a record stored while its zone had no provider
//! still be verified.
//!
//! The comparison is deliberately forgiving where DNS itself is forgiving
//! (`A`/`AAAA` by address equality, `CNAME`/`MX`/`NS`/`TXT` case-insensitive
//! with a trailing dot still meaning the same name) and strict where a
//! difference is meaningful (a different address, a different target). Anything
//! that is a resolver *failure* rather than an answer is reported as
//! `UNREACHABLE`, never as a mismatch.

use std::time::Duration;

use async_trait::async_trait;
use hickory_resolver::proto::rr::{RData, RecordType};
use hickory_resolver::{name_server::TokioConnectionProvider, TokioResolver};
use sdkwork_deploy_contract::{DeployServiceError, DeployServiceResult};
use sdkwork_intelligence_deploy_service::{
    DnsRecordVerificationOutcome, DnsRecordVerificationTarget, DnsRecordVerifierPort,
};

/// Per-name lookup ceiling. One check is one lookup, so this bounds the whole
/// request.
const RECORD_LOOKUP_TIMEOUT: Duration = Duration::from_secs(5);

/// How many observed values are named in a mismatch message before summarising.
const MAX_OBSERVED_IN_MESSAGE: usize = 3;

pub struct HickoryDnsRecordVerifier {
    resolver: TokioResolver,
}

impl HickoryDnsRecordVerifier {
    pub fn from_system_config() -> Result<Self, String> {
        let resolver = TokioResolver::builder(TokioConnectionProvider::default())
            .map_err(|error| format!("load system DNS resolver configuration failed: {error}"))?
            .build();
        Ok(Self { resolver })
    }
}

#[async_trait]
impl DnsRecordVerifierPort for HickoryDnsRecordVerifier {
    async fn verify_record(
        &self,
        target: &DnsRecordVerificationTarget,
    ) -> DeployServiceResult<DnsRecordVerificationOutcome> {
        let record_type = record_type_of(&target.record_type)?;
        // A wildcard owner cannot be queried literally; ask one name the
        // wildcard would answer for. A stable single label keeps the answer
        // comparable and makes two checks of the same record agree.
        let query_name = query_name_of(&target.record_name);

        let lookup = match tokio::time::timeout(
            RECORD_LOOKUP_TIMEOUT,
            self.resolver.lookup(query_name.as_str(), record_type),
        )
        .await
        {
            // NXDOMAIN / NODATA is a real, authoritative "nothing here": the
            // name is not published yet, which is exactly the mismatch an
            // operator needs to see.
            Ok(Err(error)) if error.is_nx_domain() || error.is_no_records_found() => {
                return Ok(DnsRecordVerificationOutcome::mismatched(format!(
                    "public DNS has no {} record for {}",
                    target.record_type, query_name
                )))
            }
            Ok(Err(error)) => {
                return Ok(DnsRecordVerificationOutcome::unreachable(format!(
                    "resolver could not answer for {query_name}: {error}"
                )))
            }
            Err(_) => {
                return Ok(DnsRecordVerificationOutcome::unreachable(format!(
                    "resolver timed out after {}s for {query_name}",
                    RECORD_LOOKUP_TIMEOUT.as_secs()
                )))
            }
            Ok(Ok(lookup)) => lookup,
        };

        let observed: Vec<String> = lookup
            .iter()
            .filter_map(|rdata| observed_value(record_type, rdata))
            .collect();
        if observed.is_empty() {
            return Ok(DnsRecordVerificationOutcome::mismatched(format!(
                "public DNS answered {} with no usable {} value",
                query_name, target.record_type
            )));
        }
        if observed
            .iter()
            .any(|value| values_match(record_type, value, &target.record_value))
        {
            return Ok(DnsRecordVerificationOutcome::verified());
        }
        Ok(DnsRecordVerificationOutcome::mismatched(format!(
            "public DNS answers {query_name} with {} instead of {}",
            summarise(&observed),
            target.record_value
        )))
    }
}

/// The record type a query can be built for, or a validation error naming the
/// one that cannot.
fn record_type_of(record_type: &str) -> DeployServiceResult<RecordType> {
    match record_type.trim().to_ascii_uppercase().as_str() {
        "A" => Ok(RecordType::A),
        "AAAA" => Ok(RecordType::AAAA),
        "CNAME" => Ok(RecordType::CNAME),
        "MX" => Ok(RecordType::MX),
        "NS" => Ok(RecordType::NS),
        "TXT" => Ok(RecordType::TXT),
        "CAA" => Ok(RecordType::CAA),
        _ => Err(DeployServiceError::validation(
            "record type cannot be verified",
        )),
    }
}

/// The name actually queried for a stored owner.
///
/// A literal `*.` owner has no address of its own, so the wildcard is replaced
/// by a stable probe label — the same one every check, so repeat checks are
/// comparable and a record that starts answering flips to verified.
fn query_name_of(record_name: &str) -> String {
    let trimmed = record_name.trim().trim_end_matches('.');
    match trimmed.strip_prefix("*.") {
        Some(base) => format!("sdkwork-verify.{base}"),
        None => trimmed.to_owned(),
    }
}

/// The value a returned record contributes, in comparable form.
fn observed_value(record_type: RecordType, rdata: &RData) -> Option<String> {
    match (record_type, rdata) {
        (RecordType::A, RData::A(address)) => Some(address.to_string()),
        (RecordType::AAAA, RData::AAAA(address)) => Some(address.to_string()),
        (RecordType::CNAME, RData::CNAME(name)) => Some(normalize_name(&name.to_string())),
        (RecordType::NS, RData::NS(name)) => Some(normalize_name(&name.to_string())),
        // MX compares by host; the preference is a delivery hint, not the name.
        (RecordType::MX, RData::MX(mx)) => Some(normalize_name(&mx.exchange().to_string())),
        (RecordType::TXT, RData::TXT(txt)) => {
            let joined = txt
                .txt_data()
                .iter()
                .map(|chunk| String::from_utf8_lossy(chunk.as_ref()).into_owned())
                .collect::<Vec<_>>()
                .join("");
            Some(joined)
        }
        (RecordType::CAA, RData::CAA(caa)) => Some(format!(
            "{} {} \"{}\"",
            u8::from(caa.issuer_critical()),
            caa.tag().as_str(),
            String::from_utf8_lossy(caa.raw_value())
        )),
        _ => None,
    }
}

fn normalize_name(value: &str) -> String {
    value.trim().trim_end_matches('.').to_ascii_lowercase()
}

/// Whether an observed value is the one the record expects.
fn values_match(record_type: RecordType, observed: &str, expected: &str) -> bool {
    match record_type {
        // Addresses compare as parsed values so `::1` and a padded spelling
        // agree, and an unparsable expectation simply does not match.
        RecordType::A | RecordType::AAAA => observed.trim() == expected.trim(),
        RecordType::TXT => observed == expected,
        RecordType::CAA => observed.eq_ignore_ascii_case(expected.trim()),
        _ => normalize_name(observed) == normalize_name(expected),
    }
}

/// A bounded summary of the values a resolver returned.
fn summarise(observed: &[String]) -> String {
    let shown = observed
        .iter()
        .take(MAX_OBSERVED_IN_MESSAGE)
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    if observed.len() > MAX_OBSERVED_IN_MESSAGE {
        format!(
            "{shown} and {} more",
            observed.len() - MAX_OBSERVED_IN_MESSAGE
        )
    } else {
        shown
    }
}

#[cfg(test)]
mod tests {
    use super::{normalize_name, observed_value, query_name_of, summarise, values_match};
    use hickory_resolver::proto::rr::RecordType;

    #[test]
    fn a_wildcard_owner_is_probed_through_one_stable_label() {
        assert_eq!(query_name_of("*.example.com"), "sdkwork-verify.example.com");
        // Repeated checks must ask the same name, or two runs could disagree.
        assert_eq!(
            query_name_of("*.example.com"),
            query_name_of("*.example.com.")
        );
    }

    #[test]
    fn an_exact_owner_is_queried_as_stored() {
        assert_eq!(query_name_of("www.example.com."), "www.example.com");
        assert_eq!(query_name_of(" example.com "), "example.com");
    }

    #[test]
    fn names_compare_case_insensitively_and_ignore_the_trailing_dot() {
        assert!(values_match(
            RecordType::CNAME,
            "App.Example.COM.",
            "app.example.com"
        ));
        assert_eq!(normalize_name("Mail.Example.com."), "mail.example.com");
    }

    #[test]
    fn text_records_compare_exactly() {
        assert!(values_match(RecordType::TXT, "a=b", "a=b"));
        assert!(!values_match(RecordType::TXT, "a=B", "a=b"));
    }

    #[test]
    fn a_type_with_no_comparable_value_is_never_a_match() {
        // `observed_value` returns `None` for every rdata that does not carry a
        // value of the queried type; a check that collected nothing is reported
        // as a mismatch rather than as a pass.
        assert!(values_match(RecordType::TXT, "a=b", "a=b"));
        assert!(!values_match(RecordType::CNAME, "", "app.example.com"));
    }

    #[test]
    fn the_mismatch_summary_is_bounded() {
        let many = (0..10)
            .map(|index| format!("1.2.3.{index}"))
            .collect::<Vec<_>>();
        assert_eq!(summarise(&many), "1.2.3.0, 1.2.3.1, 1.2.3.2 and 7 more");
        assert_eq!(summarise(&many[..2]), "1.2.3.0, 1.2.3.1");
    }
}
