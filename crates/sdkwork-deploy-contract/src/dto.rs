use serde::{Deserialize, Serialize};

/// How many host shapes one certificate aggregate is sold and validated as.
///
/// The scope is a property of the certificate, not of an individual identifier:
/// `deploy_certificate_identifier` keeps recording the per-identifier
/// `EXACT`/`WILDCARD` shape, while this value states the product intent the
/// operator chose and drives validation, planning, and quota accounting.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CertificateScope {
    /// Exactly one exact FQDN identifier.
    #[default]
    SingleDomain,
    /// One leading-label wildcard plus the apex it hangs off. A wildcard SAN does
    /// not cover the apex, so the aggregate always plans two identifiers.
    Wildcard,
}

impl CertificateScope {
    pub const ALL: [Self; 2] = [Self::SingleDomain, Self::Wildcard];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SingleDomain => "SINGLE_DOMAIN",
            Self::Wildcard => "WILDCARD",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "SINGLE_DOMAIN" => Some(Self::SingleDomain),
            "WILDCARD" => Some(Self::Wildcard),
            _ => None,
        }
    }

    /// Whether an issuance using this scope may present an HTTP-01 challenge.
    /// Wildcards require DNS-01 because the CA must prove control of every
    /// name the wildcard could expand to.
    pub const fn allows_http01(self) -> bool {
        matches!(self, Self::SingleDomain)
    }
}

impl std::fmt::Display for CertificateScope {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// ACME challenge method selected for an issuance.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ValidationMethod {
    /// Prefer HTTP-01 when the edge proof path is healthy, otherwise DNS-01.
    /// Wildcard scopes always resolve to DNS-01 regardless of this value.
    #[default]
    Auto,
    /// `/.well-known/acme-challenge/<token>` served by the edge. Exact names only.
    ///
    /// The wire spelling is `HTTP_01`, matching `as_str`, the DDL
    /// `chk_deploy_certificate_validation_method` and every client: the
    /// `rename_all` on the enum would otherwise produce `HTTP01`, which no client
    /// sends and no column stores.
    #[serde(rename = "HTTP_01")]
    Http01,
    /// `_acme-challenge.<host>` TXT record, presented manually by an operator or
    /// automatically through a configured DNS provider credential.
    #[serde(rename = "DNS_01")]
    Dns01,
}

impl ValidationMethod {
    pub const ALL: [Self; 3] = [Self::Auto, Self::Http01, Self::Dns01];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "AUTO",
            Self::Http01 => "HTTP_01",
            Self::Dns01 => "DNS_01",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "AUTO" => Some(Self::Auto),
            "HTTP_01" => Some(Self::Http01),
            "DNS_01" => Some(Self::Dns01),
            _ => None,
        }
    }

    /// Resolves the concrete ACME challenge type for a certificate scope.
    ///
    /// A wildcard scope can never resolve to HTTP-01: the returned method is the
    /// one the challenge orchestrator must present, not merely the operator's
    /// preference.
    pub const fn resolve_for_scope(self, scope: CertificateScope) -> Self {
        match (scope, self) {
            (CertificateScope::Wildcard, _) => Self::Dns01,
            (CertificateScope::SingleDomain, Self::Auto) => Self::Http01,
            (_, method) => method,
        }
    }
}

impl std::fmt::Display for ValidationMethod {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Who presents a challenge response to the CA.
///
/// This is deliberately orthogonal to [`ValidationMethod`]: DNS-01 can be proven
/// either by a configured DNS provider credential (managed) or by an operator
/// pasting a TXT record (manual), and both are legitimate for the same
/// certificate. HTTP-01 is managed-only, because the edge webroot is written by
/// the platform and an operator has no path to serve the token.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ChallengePresentation {
    /// The platform publishes and withdraws the challenge response itself.
    #[default]
    Managed,
    /// The platform returns the exact record and waits for an operator to publish
    /// it before validation is released.
    Manual,
}

impl ChallengePresentation {
    pub const ALL: [Self; 2] = [Self::Managed, Self::Manual];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Managed => "MANAGED",
            Self::Manual => "MANUAL",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "MANAGED" => Some(Self::Managed),
            "MANUAL" => Some(Self::Manual),
            _ => None,
        }
    }
}

impl std::fmt::Display for ChallengePresentation {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Who owns a domain zone, and therefore what the zone means.
///
/// The domain inventory holds two kinds of row that look alike but answer
/// different questions, and a reader that cannot tell them apart will show a
/// platform publishing zone as if the operator had registered it:
///
/// * [`ZoneScope::User`] — a root domain an operator defined, with an owner
///   (`deploy_dns_zone.user_id`) and a DNS zone they control.
/// * [`ZoneScope::Platform`] — the tenant-level `app.<suffix>` zone the
///   deployment provisions so apps get default publishing hostnames. It has no
///   owner (`user_id IS NULL`), is visible to every tenant member, and its apex
///   is *derived* from a suffix rather than declared by anyone.
///
/// See `TECH-cloud-site-publishing-control-plane.md` §`deploy_dns_zone`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ZoneScope {
    /// An operator-defined root domain owned by `user_id`.
    #[default]
    #[serde(rename = "USER")]
    User,
    /// A platform-provisioned `app.<suffix>` zone (`user_id IS NULL`).
    #[serde(rename = "PLATFORM")]
    Platform,
}

impl ZoneScope {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::User => "USER",
            Self::Platform => "PLATFORM",
        }
    }

    /// The scope of a zone carrying this `user_id`.
    pub const fn for_owner(user_id: Option<i64>) -> Self {
        match user_id {
            Some(_) => Self::User,
            None => Self::Platform,
        }
    }
}

impl std::fmt::Display for ZoneScope {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Root-domain ICP filing information. Missing members are omitted on the wire.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DomainZoneFiling {
    #[serde(rename = "recordNumber", skip_serializing_if = "Option::is_none")]
    pub record_number: Option<String>,
    #[serde(rename = "entityName", skip_serializing_if = "Option::is_none")]
    pub entity_name: Option<String>,
    #[serde(rename = "websiteName", skip_serializing_if = "Option::is_none")]
    pub website_name: Option<String>,
    #[serde(rename = "reviewDate", skip_serializing_if = "Option::is_none")]
    pub review_date: Option<String>,
}

/// Root-domain public security (police) filing information.
///
/// Missing members are omitted on the wire. The service trims text, stores blank
/// members as absent, and treats an object with no normalized members as a clear.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DomainZonePoliceFiling {
    /// Public security filing record number.
    #[serde(rename = "recordNumber", skip_serializing_if = "Option::is_none")]
    pub record_number: Option<String>,
    /// Absolute HTTP or HTTPS URL of the public security filing record.
    #[serde(rename = "recordUrl", skip_serializing_if = "Option::is_none")]
    pub record_url: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DomainZoneResponse {
    pub id: String,
    #[serde(rename = "apexHostname")]
    pub apex_hostname: String,
    /// `USER` for an operator-defined root domain, `PLATFORM` for a
    /// provisioned `app.<suffix>` zone. Lets a console keep the root-domain
    /// inventory honest instead of presenting both as user domains.
    pub scope: ZoneScope,
    #[serde(rename = "displayName", skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(rename = "dnsProvider", skip_serializing_if = "Option::is_none")]
    pub dns_provider: Option<String>,
    /// Cloud account pinned to serve this zone's DNS-01 challenges.
    ///
    /// Absent means "resolve one": the certificate then falls back to the zone's
    /// account, and failing that to the deployment-level DNS provider
    /// configuration. See [`CloudAccountResponse`] — the id refers to the IAM
    /// provider account center, not to a Deploy-owned row.
    #[serde(rename = "providerAccountId", skip_serializing_if = "Option::is_none")]
    pub provider_account_id: Option<String>,
    #[serde(rename = "filing", skip_serializing_if = "Option::is_none")]
    pub filing: Option<DomainZoneFiling>,
    #[serde(rename = "policeFiling", skip_serializing_if = "Option::is_none")]
    pub police_filing: Option<DomainZonePoliceFiling>,
    pub status: String,
    #[serde(rename = "hostnameCount")]
    pub hostname_count: i64,
    #[serde(rename = "verifiedHostnameCount")]
    pub verified_hostname_count: i64,
    #[serde(rename = "certificateCount")]
    pub certificate_count: i64,
    #[serde(rename = "bindingCount")]
    pub binding_count: i64,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
    pub version: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DomainZonePage {
    pub items: Vec<DomainZoneResponse>,
    pub total: i64,
    pub page: i32,
    pub page_size: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CreateDomainZoneRequest {
    #[serde(rename = "apexHostname")]
    pub apex_hostname: String,
    #[serde(rename = "displayName", default)]
    pub display_name: Option<String>,
    #[serde(rename = "dnsProvider", default)]
    pub dns_provider: Option<String>,
    #[serde(rename = "providerZoneRef", default)]
    pub provider_zone_ref: Option<String>,
    /// Cloud account that will present this zone's DNS-01 challenges.
    ///
    /// Optional. Omitting it is legal and common: the zone then carries no pin, and
    /// issuance resolves an account from the account center by provider, falling
    /// back to the deployment-level provider configuration. Nothing is derived and
    /// stored, so re-registering the account later cannot leave the zone pointing
    /// at an id that no longer exists.
    #[serde(rename = "providerAccountId", default)]
    pub provider_account_id: Option<String>,
}

fn deserialize_filing_patch<'de, D>(
    deserializer: D,
) -> Result<Option<Option<DomainZoneFiling>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    // Deserialize into a single Option first: deriving the nested shape directly
    // collapses JSON null and an omitted field to the same outer None.
    Option::<DomainZoneFiling>::deserialize(deserializer).map(Some)
}

fn deserialize_police_filing_patch<'de, D>(
    deserializer: D,
) -> Result<Option<Option<DomainZonePoliceFiling>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    // Preserve the distinction between JSON null and an omitted property while
    // retaining a present object, including an initially empty object.
    Option::<DomainZonePoliceFiling>::deserialize(deserializer).map(Some)
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UpdateDomainZoneRequest {
    #[serde(rename = "displayName", default)]
    pub display_name: Option<String>,
    #[serde(rename = "dnsProvider", default)]
    pub dns_provider: Option<String>,
    #[serde(rename = "providerZoneRef", default)]
    pub provider_zone_ref: Option<String>,
    /// Re-pins the zone's cloud account.
    ///
    /// Three states, because "leave it" and "unpin it" are different requests and a
    /// certificate's fallback depends on the difference: omitted leaves the current
    /// pin alone, an empty string clears it (the zone then resolves an account per
    /// issuance), and any other value must name an account this caller may bind.
    #[serde(rename = "providerAccountId", default)]
    pub provider_account_id: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    /// ICP filing PATCH state: omitted = unchanged, null = clear, object = replace.
    #[serde(
        rename = "filing",
        default,
        deserialize_with = "deserialize_filing_patch"
    )]
    pub filing: Option<Option<DomainZoneFiling>>,
    /// Police filing PATCH state: omitted = unchanged, null = clear, object = replace.
    #[serde(
        rename = "policeFiling",
        default,
        deserialize_with = "deserialize_police_filing_patch"
    )]
    pub police_filing: Option<Option<DomainZonePoliceFiling>>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DomainHostnameResponse {
    pub id: String,
    #[serde(rename = "zoneId")]
    pub zone_id: String,
    pub hostname: String,
    #[serde(rename = "relativeName")]
    pub relative_name: String,
    #[serde(rename = "hostnameType")]
    pub hostname_type: String,
    #[serde(rename = "verificationStatus")]
    pub verification_status: String,
    #[serde(rename = "verifiedAt", skip_serializing_if = "Option::is_none")]
    pub verified_at: Option<String>,
    pub status: String,
    #[serde(rename = "certificateCount")]
    pub certificate_count: i64,
    #[serde(rename = "bindingCount")]
    pub binding_count: i64,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
    pub version: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DomainHostnamePage {
    pub items: Vec<DomainHostnameResponse>,
    pub total: i64,
    pub page: i32,
    pub page_size: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CreateDomainHostnameRequest {
    #[serde(rename = "relativeName")]
    pub relative_name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UpdateDomainHostnameRequest {
    #[serde(rename = "relativeName")]
    pub relative_name: String,
}

pub(crate) fn default_page() -> i32 {
    1
}

pub(crate) fn default_page_size() -> i32 {
    20
}

#[cfg(test)]
mod tests {
    use super::{
        DomainZoneFiling, DomainZonePoliceFiling, DomainZoneResponse, UpdateDomainZoneRequest,
    };

    #[test]
    fn filing_patch_distinguishes_omitted_null_and_object() {
        let omitted: UpdateDomainZoneRequest = serde_json::from_str("{}").expect("omitted filing");
        assert_eq!(omitted.filing, None);

        let cleared: UpdateDomainZoneRequest =
            serde_json::from_str(r#"{"filing":null}"#).expect("null filing");
        assert_eq!(cleared.filing, Some(None));

        let replaced: UpdateDomainZoneRequest = serde_json::from_str(
            r#"{"filing":{"recordNumber":"ICP-1","reviewDate":"2026-01-31"}}"#,
        )
        .expect("object filing");
        assert_eq!(
            replaced.filing,
            Some(Some(DomainZoneFiling {
                record_number: Some("ICP-1".to_owned()),
                entity_name: None,
                website_name: None,
                review_date: Some("2026-01-31".to_owned()),
            }))
        );
    }

    #[test]
    fn response_omits_absent_filing_and_serializes_wire_names() {
        let response = DomainZoneResponse::default();
        let value = serde_json::to_value(response).expect("serialize zone");
        assert!(value.get("filing").is_none());
        assert!(value.get("policeFiling").is_none());

        let filing = DomainZoneFiling {
            record_number: Some("ICP-1".to_owned()),
            entity_name: None,
            website_name: Some("Example".to_owned()),
            review_date: None,
        };
        let value = serde_json::to_value(filing).expect("serialize filing");
        assert_eq!(value["recordNumber"], "ICP-1");
        assert_eq!(value["websiteName"], "Example");
        assert!(value.get("entityName").is_none());
        assert!(value.get("reviewDate").is_none());
    }

    #[test]
    fn police_filing_patch_distinguishes_omitted_null_and_object() {
        let omitted: UpdateDomainZoneRequest = serde_json::from_str("{}").expect("omitted filing");
        assert_eq!(omitted.filing, None);
        assert_eq!(omitted.police_filing, None);

        let cleared: UpdateDomainZoneRequest =
            serde_json::from_str(r#"{"policeFiling":null}"#).expect("null police filing");
        assert_eq!(cleared.filing, None);
        assert_eq!(cleared.police_filing, Some(None));

        let replaced: UpdateDomainZoneRequest = serde_json::from_str(
            r#"{"policeFiling":{"recordNumber":"PS-1","recordUrl":"https://beian.mps.gov.cn/"}}"#,
        )
        .expect("object police filing");
        assert_eq!(
            replaced.police_filing,
            Some(Some(DomainZonePoliceFiling {
                record_number: Some("PS-1".to_owned()),
                record_url: Some("https://beian.mps.gov.cn/".to_owned()),
            }))
        );

        let empty: UpdateDomainZoneRequest =
            serde_json::from_str(r#"{"policeFiling":{}}"#).expect("empty police filing");
        assert_eq!(
            empty.police_filing,
            Some(Some(DomainZonePoliceFiling::default()))
        );
    }

    #[test]
    fn police_filing_response_and_object_use_wire_names() {
        let response = DomainZoneResponse {
            police_filing: Some(DomainZonePoliceFiling {
                record_number: Some("PS-1".to_owned()),
                record_url: None,
            }),
            ..Default::default()
        };
        let value = serde_json::to_value(response).expect("serialize zone");
        assert_eq!(value["policeFiling"]["recordNumber"], "PS-1");
        assert!(value["policeFiling"].get("recordUrl").is_none());
        assert!(value.get("filing").is_none());
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DomainVerifyResponse {
    pub verified: bool,
    pub method: String,
    #[serde(rename = "verificationId", skip_serializing_if = "Option::is_none")]
    pub verification_id: Option<String>,
    #[serde(rename = "recordName", skip_serializing_if = "Option::is_none")]
    pub record_name: Option<String>,
    /// The same record relative to its zone, which is the value a DNS
    /// provider's "host"/"主机记录" field expects. Omitted when the zone is
    /// unknown or the record is not inside it.
    #[serde(rename = "recordRelativeName", skip_serializing_if = "Option::is_none")]
    pub record_relative_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    #[serde(rename = "expiresAt", skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
}

/// One synced DNS resolution record of a Zone.
///
/// A row of the snapshot the last cloud-account sync read from the provider —
/// the "how does this hostname resolve" answer the hostname page renders:
/// the record type (解析类型) and the record content (解析 IP for `A`/`AAAA`,
/// the target for `CNAME`/`MX`). The row is a snapshot, not live DNS: it is
/// what the provider answered at `syncedAt`, and a later sync replaces it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DomainDnsRecordResponse {
    pub id: String,
    /// Absolute record owner inside the zone, e.g. `www.example.com`.
    #[serde(rename = "recordName")]
    pub record_name: String,
    /// Zone-relative owner — the 主机记录 the provider consoles ask for
    /// (`@` for the apex, `www`, `api.eu`, `*`). Derived from `recordName`
    /// against the Zone apex, so the two cannot disagree.
    #[serde(rename = "host")]
    pub host: String,
    /// Record type as the provider spells it (`A`, `AAAA`, `CNAME`, `TXT`, `MX`).
    #[serde(rename = "recordType")]
    pub record_type: String,
    /// Record content: the resolution address for `A`/`AAAA`, the target for
    /// `CNAME`/`MX`/`NS`, the text for `TXT`.
    #[serde(rename = "recordValue")]
    pub record_value: String,
    #[serde(rename = "ttlSeconds", skip_serializing_if = "Option::is_none")]
    pub ttl_seconds: Option<i32>,
    /// Priority for the record types that carry one (`MX`, `SRV`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<i32>,
    /// Provider resolution line, when the provider splits one owner into
    /// per-line records.
    #[serde(rename = "recordLine", skip_serializing_if = "Option::is_none")]
    pub record_line: Option<String>,
    /// The provider-side resolution state: `ENABLED` answers, `DISABLED` is
    /// the vendor's paused record (暂停解析).
    #[serde(rename = "recordStatus")]
    pub record_status: String,
    /// The registered hostname this record resolves, when its owner matched
    /// one at sync time (wildcard semantics applied there); absent when the
    /// owner matches none.
    #[serde(rename = "hostnameId", skip_serializing_if = "Option::is_none")]
    pub hostname_id: Option<String>,
    /// Exact DNS owner for this hostname's internal TXT challenge, when issued.
    #[serde(rename = "txtRecordName", skip_serializing_if = "Option::is_none")]
    pub txt_record_name: Option<String>,
    #[serde(rename = "txtRecordValue", skip_serializing_if = "Option::is_none")]
    pub txt_record_value: Option<String>,
    #[serde(rename = "txtExpiresAt", skip_serializing_if = "Option::is_none")]
    pub txt_expires_at: Option<String>,
    /// Provider family the snapshot was read from (`ALIYUN_DNS`, `DNSPOD`,
    /// `CLOUDFLARE`).
    #[serde(rename = "dnsProvider")]
    pub dns_provider: String,
    /// The cloud account the snapshot was read through.
    #[serde(rename = "providerAccountId")]
    pub provider_account_id: String,
    /// Provider-assigned record identity, when the provider returned one.
    #[serde(rename = "providerRecordRef", skip_serializing_if = "Option::is_none")]
    pub provider_record_ref: Option<String>,
    /// When this row was read from the provider.
    #[serde(rename = "syncedAt")]
    pub synced_at: String,
    /// Whether the public DNS actually answers with this record.
    ///
    /// Distinct from `record_status`: that is the provider's pause state of a
    /// record the provider holds, while this is what a resolver *outside* the
    /// zone sees. A row is created `UNVERIFIED`, and it can only be verified by
    /// an explicit check against public DNS — see [`DomainDnsVerificationStatus`].
    #[serde(rename = "verificationStatus")]
    pub verification_status: String,
    /// When the last verification check ran, absent until one has.
    #[serde(rename = "verifiedAt", skip_serializing_if = "Option::is_none")]
    pub verified_at: Option<String>,
    /// The resolver's own words when a check found nothing, so an operator sees
    /// why rather than only that the row is not verified.
    #[serde(
        rename = "verificationMessage",
        skip_serializing_if = "Option::is_none"
    )]
    pub verification_message: Option<String>,
}

/// The verification state of one resolution record.
///
/// A record can be stored — and therefore edited and listed — before any DNS
/// provider is bound to its zone, so **storage never depends on a provider**.
/// What a provider or the public DNS does with the record afterwards is this
/// separate axis, and it is what the resolution page renders as 验证状态.
pub mod dns_verification_status {
    /// Never checked, or checked before the current owner/value took effect.
    pub const UNVERIFIED: &str = "UNVERIFIED";
    /// Public DNS answered with the record's own value.
    pub const VERIFIED: &str = "VERIFIED";
    /// Public DNS answered authoritatively and does not carry the value yet —
    /// a real negative that may still be propagation delay.
    pub const MISMATCHED: &str = "MISMATCHED";
    /// The check could not reach a resolver, so nothing is claimed either way.
    /// Kept apart from `MISMATCHED` on purpose: "nobody could ask" is not
    /// evidence that the record is wrong.
    pub const UNREACHABLE: &str = "UNREACHABLE";

    pub const ALL: [&str; 4] = [UNVERIFIED, VERIFIED, MISMATCHED, UNREACHABLE];
}

/// The outcome of one verification check, in contract vocabulary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DomainDnsVerificationObservation {
    pub status: String,
    pub message: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DomainDnsRecordPage {
    pub items: Vec<DomainDnsRecordResponse>,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    pub total: i64,
    pub page: i32,
    pub page_size: i32,
}

/// Creates one resolution record of any managed type through the Zone's cloud
/// account. The host is the zone-relative 主机记录 (`@`, `www`, `*`); the value
/// is validated per type before the vendor is asked.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateDomainDnsRecordRequest {
    #[serde(rename = "recordType")]
    pub record_type: String,
    #[serde(rename = "host")]
    pub host: String,
    #[serde(rename = "recordValue")]
    pub record_value: String,
    #[serde(rename = "ttlSeconds", default)]
    pub ttl_seconds: Option<i32>,
    #[serde(default)]
    pub priority: Option<i32>,
    #[serde(rename = "recordLine", default)]
    pub record_line: Option<String>,
}

/// Edits one record in place: a full replace of owner/type/value/TTL.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateDomainDnsRecordRequest {
    #[serde(rename = "recordType")]
    pub record_type: String,
    #[serde(rename = "host")]
    pub host: String,
    #[serde(rename = "recordValue")]
    pub record_value: String,
    #[serde(rename = "ttlSeconds", default)]
    pub ttl_seconds: Option<i32>,
    #[serde(default)]
    pub priority: Option<i32>,
    #[serde(rename = "recordLine", default)]
    pub record_line: Option<String>,
}

/// Pauses one record (暂停解析) or resumes it.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DomainDnsRecordStatusRequest {
    #[serde(rename = "enabled")]
    pub enabled: bool,
}

/// What one cloud-account sync run established.
///
/// Returned by the sync endpoint so the caller can show the run's outcome
/// without re-reading: how many records the provider answered, when, through
/// which account and provider. `recordCount` counts the whole Zone snapshot,
/// not one hostname's rows — a sync reads the Zone's inventory in one pass.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DomainDnsSyncResponse {
    #[serde(rename = "recordCount", with = "sdkwork_utils_rust::serde_int64")]
    pub record_count: i64,
    #[serde(rename = "syncedAt")]
    pub synced_at: String,
    /// The zone apex the provider inventory was read for.
    #[serde(rename = "zoneApex")]
    pub zone_apex: String,
    /// Provider family the inventory was read from.
    #[serde(rename = "dnsProvider")]
    pub dns_provider: String,
    /// The cloud account whose credential answered the inventory read.
    #[serde(rename = "providerAccountId")]
    pub provider_account_id: String,
}

/// Batch ownership intent: "these are the hostnames this certificate order will
/// cover — make sure I own them".
///
/// The names are **fully qualified** hostnames (a leading `*.` is allowed on the
/// leftmost label) rather than the relative names `CreateDomainHostnameRequest`
/// speaks. A caller that already knows what it wants to issue for should not
/// have to fold the name back into the zone itself: that arithmetic is
/// zone-local and every consumer that repeats it is a place to get it wrong.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EnsureDomainHostnameClaimsRequest {
    pub hostnames: Vec<String>,
}

/// One hostname's ownership state after an `ensure` pass.
///
/// `verified` is the **observation made by this call**, not a copy of the row:
/// ownership is proven by a DNS TXT lookup, so asking again is the only way to
/// learn whether the operator has published the record yet. The presentation
/// fields are populated only while a challenge is outstanding, and `dnsRecordValue`
/// is the public proof digest — never key material.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DomainHostnameClaimResponse {
    pub hostname: DomainHostnameResponse,
    pub verified: bool,
    #[serde(rename = "dnsRecordName", skip_serializing_if = "Option::is_none")]
    pub dns_record_name: Option<String>,
    /// The same record relative to the zone that owns it — the value a DNS
    /// provider's "host"/"主机记录" field expects. Omitted when the record is
    /// not inside a known zone.
    #[serde(
        rename = "dnsRecordRelativeName",
        skip_serializing_if = "Option::is_none"
    )]
    pub dns_record_relative_name: Option<String>,
    #[serde(rename = "dnsRecordType", skip_serializing_if = "Option::is_none")]
    pub dns_record_type: Option<String>,
    #[serde(rename = "dnsRecordValue", skip_serializing_if = "Option::is_none")]
    pub dns_record_value: Option<String>,
    #[serde(rename = "expiresAt", skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DomainHostnameClaimBatchResponse {
    pub items: Vec<DomainHostnameClaimResponse>,
}

/// A DNS-capable cloud account, as the Deploy console renders it.
///
/// A projection of the IAM provider account center, not a Deploy-owned resource:
/// the same Aliyun or Cloudflare key is wanted by other business modules, and its
/// custody — envelope encryption, rotation, write-only access — stays with IAM.
/// Deploy therefore never returns credential material here, only whether one is
/// configured.
///
/// `tenant_global` is the wire form of the distinction the picker shows: `true`
/// for `platform` and `tenant` accounts any member of the tenant may use, `false`
/// for an account one user bound to themselves. It is derived rather than sent by
/// IAM so the two surfaces cannot drift.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CloudAccountResponse {
    pub id: String,
    #[serde(rename = "accountCode")]
    pub account_code: String,
    #[serde(rename = "displayName")]
    pub display_name: String,
    #[serde(rename = "vendorCode")]
    pub vendor_code: String,
    /// Canonical DNS provider spelling this account drives: `ALIYUN_DNS`,
    /// `DNSPOD`, or `CLOUDFLARE`. Absent when the vendor drives no DNS family this
    /// build supports, which is why such an account is never offered for binding.
    #[serde(rename = "dnsProvider", skip_serializing_if = "Option::is_none")]
    pub dns_provider: Option<String>,
    /// `platform`, `tenant`, or `user`.
    #[serde(rename = "scopeType")]
    pub scope_type: String,
    /// Whether every member of the tenant may use this account.
    #[serde(rename = "tenantGlobal")]
    pub tenant_global: bool,
    /// Set for `user`-scope accounts only.
    #[serde(rename = "ownerUserId", skip_serializing_if = "Option::is_none")]
    pub owner_user_id: Option<String>,
    #[serde(rename = "isDefault")]
    pub is_default: bool,
    pub status: String,
    /// Whether an active credential exists behind the account. An account without
    /// one can be listed but not bound: it looks configured and is not.
    #[serde(rename = "credentialConfigured")]
    pub credential_configured: bool,
    /// Capabilities the account advertises. Empty means unspecified, which stays
    /// reusable for everything.
    #[serde(rename = "capabilityCodes", default)]
    pub capability_codes: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub environment: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CloudAccountPage {
    /// Matching accounts, **narrowest first**: personal accounts, then the tenant's
    /// shared ones, then platform ones, with each level's default ahead of its other
    /// candidates.
    ///
    /// The order is part of the contract rather than an accident of the query: it is
    /// the same precedence the server itself resolves in, so `items[0]` is the
    /// account a create would reuse whenever the choice is unambiguous. Without that
    /// stated, every console would re-derive the rule and some would get it wrong.
    pub items: Vec<CloudAccountResponse>,
    pub total: i64,
    pub page: i32,
    pub page_size: i32,
}

/// Filters for the account picker.
///
/// Also the console's "先判断是否已存在" pre-check: filtering by `dnsProvider` and
/// finding anything at all means the credential form can be skipped in favour of
/// pinning what is already there, and a create would reuse it.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ListCloudAccountsQuery {
    #[serde(default = "default_page")]
    pub page: i32,
    #[serde(default = "default_page_size")]
    pub page_size: i32,
    /// The DNS family being configured. Present whenever the picker is opened from a
    /// zone or certificate form, and the reason an account list is short rather than
    /// confusing: an object-storage account is not a DNS answer.
    ///
    /// Query parameters are `lower_snake_case` (`API_SPEC.md` section 13); the
    /// camelCase alias keeps a console that predates the rename working.
    #[serde(
        rename = "dns_provider",
        alias = "dnsProvider",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub dns_provider: Option<String>,
    /// `platform`, `tenant`, or `user`. Absent walks every level the caller can see.
    #[serde(
        rename = "scope_type",
        alias = "scopeType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub scope_type: Option<String>,
    /// Only the caller's own accounts.
    #[serde(default)]
    pub mine: bool,
    /// Keyword over account code and display name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keyword: Option<String>,
}

/// Registers a DNS cloud account from console input.
///
/// The credential halves are what the chosen family needs, so the console renders
/// the vendor's own field names for that family rather than a union of every
/// family's: `accessKeyId` is the public half (Aliyun AccessKeyId, DNSPod LoginId)
/// and is absent for Cloudflare, and `secretAccessKey` is always the secret half
/// (Aliyun AccessKeySecret, DNSPod ApiToken, Cloudflare ApiToken). A
/// `dns_provider` that names no supported family is refused rather than stored,
/// because a credential whose vendor does not match the domain it will publish for
/// fails at the first order.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CreateCloudAccountRequest {
    #[serde(rename = "displayName")]
    pub display_name: String,
    /// The account code within its scope. Pre-filled by the console with a
    /// suggestion rather than derived server-side: a derived code collides the
    /// second time a tenant adds a second account for the same vendor.
    #[serde(rename = "accountCode", default)]
    pub account_code: Option<String>,
    /// The DNS family being configured; decides the credential shape.
    #[serde(rename = "dnsProvider")]
    pub dns_provider: String,
    /// `platform`, `tenant`, or `user`. Defaults to `tenant`.
    ///
    /// A tenant member may not publish a `platform` account — the account center
    /// refuses it — so the console offers the level as a choice only where it can
    /// succeed.
    #[serde(rename = "scopeType", default)]
    pub scope_type: Option<String>,
    #[serde(rename = "environment", default)]
    pub environment: Option<String>,
    /// Promote this account to its scope's default for its vendor.
    #[serde(rename = "isDefault", default)]
    pub is_default: bool,
    #[serde(rename = "accessKeyId", default)]
    pub access_key_id: Option<String>,
    #[serde(rename = "secretAccessKey")]
    pub secret_access_key: String,
    #[serde(rename = "sessionToken", default)]
    pub session_token: Option<String>,
    /// The operator's own statement that the credential is an active one for the
    /// declared vendor with permission to edit the zones it will publish into.
    ///
    /// The console cannot probe a credential — that would mean dispatching it to
    /// the vendor from the read path — so it asks the operator instead, and this
    /// is what records that they were asked. `false` is refused rather than
    /// silently defaulted, so a caller cannot store an unattested credential by
    /// omission. Unlike the optional fields above it is therefore *not* `default`
    /// in the accepting sense: the service reads an absent value as `false`.
    #[serde(rename = "confirmsCredential", default)]
    pub confirms_credential: bool,
}

/// What registering produced.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CloudAccountRegistrationResponse {
    pub account: CloudAccountResponse,
    /// `true` when an equivalent account already existed and was reused, so the
    /// console reports "已存在，直接复用" rather than "已创建".
    pub reused: bool,
    /// `true` when this call stored the secret. A reused account that already had a
    /// credential is left alone: silently rotating a credential another business
    /// module may be using is not this flow's decision to make.
    #[serde(rename = "credentialApplied")]
    pub credential_applied: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct EnvVariableResponse {
    pub id: String,
    pub key: String,
    pub value: String,
    pub environment: String,
    #[serde(rename = "isSecret")]
    pub is_secret: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct EnvVariablePage {
    pub items: Vec<EnvVariableResponse>,
    pub total: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CreateEnvVariableRequest {
    pub key: String,
    pub value: String,
    #[serde(default = "default_environment")]
    pub environment: String,
    #[serde(rename = "isSecret", default)]
    pub is_secret: bool,
}

fn default_environment() -> String {
    "production".to_string()
}

/// The renewal attempt currently running for one certificate, if any.
///
/// Present only while the ledger row is `PLANNED`, `PROCESSING` or `ORDERED`.
/// The console uses it to show progress and to poll the attempt instead of
/// re-clicking "renew"; its absence means the next renewal would open a new
/// attempt rather than join one.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CertificateRenewalInProgress {
    #[serde(rename = "renewalId")]
    pub renewal_id: String,
    /// `PLANNED`, `PROCESSING` or `ORDERED` — the ledger's own vocabulary.
    pub status: String,
}

/// One manual DNS-01 record an operator has to publish.
///
/// This is the wire shape of the instruction the console renders: the exact TXT
/// owner and value, the instant the CA stops accepting it, and the challenge's own
/// state. The value is a public ACME proof, so echoing it here exposes nothing that
/// DNS itself does not.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CertificateChallengePresentationResponse {
    pub identifier: String,
    #[serde(rename = "recordName", skip_serializing_if = "Option::is_none")]
    pub record_name: Option<String>,
    #[serde(rename = "recordType", skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    #[serde(rename = "recordValue", skip_serializing_if = "Option::is_none")]
    pub record_value: Option<String>,
    #[serde(rename = "expiresAt", skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    pub status: String,
}

/// The manual presentation of one certificate's current order.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CertificateChallengePresentationList {
    /// `MANAGED` or `MANUAL`; a managed certificate has no instructions to show.
    #[serde(rename = "presentationMode")]
    pub presentation_mode: String,
    /// Whether the operator's release has already been recorded.
    #[serde(rename = "presentationReleased")]
    pub presentation_released: bool,
    /// Why an empty `items` is empty, when the platform can say so.
    ///
    /// An empty list is three different situations — the order has not been
    /// prepared yet, no order could be opened at all, or this API version does
    /// not report it — and they need different operator actions. Without this
    /// field the console could only show "preparing…" for all three, which is
    /// what made a missing CA account look like a slow worker.
    #[serde(rename = "pendingReason", skip_serializing_if = "Option::is_none")]
    pub pending_reason: Option<String>,
    /// The last failure recorded for the order or challenge, when there is one.
    ///
    /// A parked order whose preparation failed used to look identical to one that
    /// is merely slow: both returned identifiers with no record. Echoing the
    /// code lets the console say what happened instead of showing an empty panel.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    pub items: Vec<CertificateChallengePresentationResponse>,
}

/// One certificate's activation: whether it answers, and which version it serves.
///
/// This is the wire shape of the switch the edge obeys. It mirrors Drive's
/// `state.json`, so the console renders what was actually stored rather than what
/// it asked for, and an operator reading the Drive folder sees the same values.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CertificateActivationResponse {
    #[serde(rename = "certificateId")]
    pub certificate_id: String,
    /// `false` takes the certificate out of name resolution entirely.
    pub enabled: bool,
    /// The version to serve; absent means the newest one.
    #[serde(rename = "activeVersionId", skip_serializing_if = "Option::is_none")]
    pub active_version_id: Option<String>,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
    #[serde(rename = "updatedBy")]
    pub updated_by: String,
}

/// Input of the activation command.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UpdateCertificateActivationRequest {
    /// `true` to let the certificate answer its names, `false` to withdraw it.
    pub enabled: bool,
}

/// Outcome of an operator's "release this presentation for validation" command.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CertificateChallengeReleaseResult {
    /// `true` when this call recorded the release. `false` means there was
    /// nothing left to release (already released, already finished, or no parked
    /// manual order) — a retry, not an error.
    pub accepted: bool,
}

/// One resolver's answer to a manual presentation check.
///
/// Echoed to the console so "not visible" can name who looked and what they saw.
/// Without it an operator with a correctly published record has no way to tell a
/// propagation delay from a resolver the control plane cannot reach.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CertificateChallengeCheckResolver {
    pub resolver: String,
    pub observed: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// One TXT value of a manual order and whether the platform can currently see it.
///
/// A wildcard certificate covers the wildcard **and** its apex, and the CA opens a
/// separate authorization for each; both are published at the same
/// `_acme-challenge.<apex>` owner with different values, so a check is per value
/// even when two items share one record name.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CertificateChallengeCheckItem {
    /// The certificate identifier this value proves (`*.example.com`, `example.com`).
    pub identifier: String,
    #[serde(rename = "recordName")]
    pub record_name: String,
    #[serde(rename = "recordType")]
    pub record_type: String,
    #[serde(rename = "recordValue")]
    pub record_value: String,
    /// Whether this exact value was observed by at least one resolver.
    pub visible: bool,
    pub resolvers: Vec<CertificateChallengeCheckResolver>,
}

/// What the platform's own DNS self-check currently sees for a manual order.
///
/// A read-only answer: unlike the release command it records nothing and never
/// asks the CA to validate, so an operator can check as often as they like while
/// DNS propagates.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CertificateChallengeCheckResponse {
    #[serde(rename = "checkedAt")]
    pub checked_at: String,
    /// `true` only when **every** value is visible; the release command needs all
    /// of them before it will hand the order to the CA.
    #[serde(rename = "allVisible")]
    pub all_visible: bool,
    pub items: Vec<CertificateChallengeCheckItem>,
}

/// One archive row a worker has claimed and may now upload.
///
/// The repository returns this rather than the caller re-reading its own row: the
/// claim is the moment the row became this worker's, and everything the upload
/// needs is already on it. `attempt_count` is the value *before* the attempt, so
/// the caller decides the next state from `attempt_count + 1`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CertificateArchiveClaim {
    /// The archive row's own id, which the holder needs to address the outcome.
    pub archive_row_id: i64,
    pub tenant_id: i64,
    pub certificate_id: String,
    pub certificate_uuid: String,
    pub certificate_version_id: String,
    pub certificate_version_uuid: String,
    pub bundle_kind: String,
    pub cert_name: String,
    pub ca_profile: String,
    pub version_no: i64,
    pub issuer: String,
    pub subject: String,
    pub key_algorithm: String,
    pub serial_sha256: String,
    pub fingerprint_sha256: String,
    pub spki_sha256: String,
    pub chain_sha256: String,
    pub not_before: String,
    pub not_after: String,
    pub order_uuid: Option<String>,
    pub identifiers: Vec<String>,
    /// Owning organization of the certificate, when it belongs to one.
    ///
    /// Selects the `org-*` folder level in Drive and is recorded in the
    /// manifest, so the isolation an operator sees in the tree is the same
    /// ownership the row records.
    pub organization_id: Option<String>,
    /// User who requested the certificate; `None` for automation.
    ///
    /// Selects the `user-*` folder level. A renewal sweep acts with no operator,
    /// and its versions land under the reserved system segment.
    pub actor_id: Option<String>,
    pub attempt_count: i32,
}

/// Where an archive landed, as the repository records it.
///
/// Mirrors the `(drive_space_id, drive_folder_node_id, drive_manifest_node_id,
/// manifest_sha256)` columns. The three ids are what the console needs to open the
/// folder and to name a file; the digest proves the folder is the one this control
/// plane wrote.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CertificateArchiveOutcome {
    pub space_id: String,
    pub certificate_folder_node_id: String,
    pub version_folder_node_id: String,
    pub manifest_node_id: String,
    pub manifest_sha256: String,
}

/// Outcome of an operator's "retry the Drive archive" command.
///
/// A command, not a query: it answers whether *this* call moved the certificate's
/// archive, and the state the certificate is in afterwards. The archive itself
/// still runs in the worker, so a successful retry usually reads back `PENDING`
/// and the console polls `archiveStatus` exactly as it does after an issuance.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CertificateArchiveRetryResult {
    /// `true` when this call re-armed the archive. `false` means there was
    /// nothing to retry — already archived or archived, or archiving is switched
    /// off on this deployment — and is a retry-safe answer rather than an error.
    pub accepted: bool,
    /// The certificate's archive state after the command, as [`Self::accepted`]
    /// reports it. `SKIPPED` here is the honest refusal for a deployment that
    /// does not archive.
    #[serde(rename = "archiveStatus")]
    pub archive_status: CertificateArchiveStatus,
}

/// Whether an issued certificate's material has been archived to Drive.
///
/// Archival is asynchronous and retriable, so it is a state rather than a
/// timestamp: `PENDING` is "the archive step is queued or running", `ARCHIVED`
/// is "the material is in Drive and the ids below name where", and `FAILED` is
/// "the last attempt did not land" — the state the retry command exists for.
/// `NONE` is a certificate that has never been issued, and the default, so a row
/// written before the archive feature existed reads honestly instead of claiming
/// a failed archive.
///
/// `STORING` and `SKIPPED` are the two states that keep the report from being a
/// half-truth. `STORING` is a claimed row whose bytes are being uploaded right
/// now, and `SKIPPED` is a deployment where archiving is switched off: reporting
/// the second as `FAILED` would send an operator to debug a Drive they never
/// configured, and reporting it as `ARCHIVED` would be a false claim that
/// certificate files are downloadable.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CertificateArchiveStatus {
    #[default]
    None,
    Pending,
    Storing,
    Archived,
    Failed,
    Skipped,
}

impl CertificateArchiveStatus {
    pub const ALL: [Self; 6] = [
        Self::None,
        Self::Pending,
        Self::Storing,
        Self::Archived,
        Self::Failed,
        Self::Skipped,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "NONE",
            Self::Pending => "PENDING",
            Self::Storing => "STORING",
            Self::Archived => "ARCHIVED",
            Self::Failed => "FAILED",
            Self::Skipped => "SKIPPED",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "NONE" => Some(Self::None),
            "PENDING" => Some(Self::Pending),
            "STORING" => Some(Self::Storing),
            "ARCHIVED" => Some(Self::Archived),
            "FAILED" => Some(Self::Failed),
            "SKIPPED" => Some(Self::Skipped),
            _ => None,
        }
    }

    /// Whether the console should offer a retry for this state.
    ///
    /// `PENDING` (never attempted, or holding a backoff), `STORING` (a worker
    /// died mid-upload and the row was left claimed) and `FAILED` (the attempt
    /// budget is spent) are all states an explicit retry can move. `SKIPPED`
    /// is not: nothing failed, and the fix is a deployment setting rather than a
    /// button.
    pub const fn is_retryable(self) -> bool {
        matches!(self, Self::Pending | Self::Storing | Self::Failed)
    }

    /// Whether the archived driver location is known and may be linked.
    pub const fn is_located(self) -> bool {
        matches!(self, Self::Archived)
    }
}

impl std::fmt::Display for CertificateArchiveStatus {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CertificateResponse {
    pub id: String,
    #[serde(rename = "certName")]
    pub cert_name: String,
    #[serde(rename = "certificateSource")]
    pub certificate_source: String,
    #[serde(rename = "caProfile")]
    pub ca_profile: String,
    #[serde(rename = "certificateScope")]
    pub certificate_scope: CertificateScope,
    #[serde(rename = "validationMethod")]
    pub validation_method: ValidationMethod,
    /// Who presents this certificate's challenge responses.
    ///
    /// Reported per certificate so the console can tell an order the platform
    /// drives from one parked waiting for an operator to publish a TXT record:
    /// the two look identical in `status`, and only this field says whether the
    /// operator has work to do. Always serialized — including for legacy rows,
    /// which read as `MANAGED` because that is what every pre-switch issuance
    /// was.
    #[serde(rename = "presentationMode")]
    pub presentation_mode: ChallengePresentation,
    /// Cloud account pinned to present this certificate's DNS-01 challenges.
    ///
    /// The certificate-level pin overrides the zone's, which is what makes a
    /// single zone able to serve certificates issued through different vendor
    /// accounts. Absent means the zone decides, and failing that the
    /// deployment-level provider configuration. Only meaningful for DNS-01; an
    /// HTTP-01 certificate may carry one anyway so that switching validation
    /// method later does not require re-entering it.
    #[serde(rename = "providerAccountId", skip_serializing_if = "Option::is_none")]
    pub provider_account_id: Option<String>,
    #[serde(rename = "preferredKeyAlgorithm")]
    pub preferred_key_algorithm: String,
    pub identifiers: Vec<String>,
    #[serde(rename = "currentVersionId", skip_serializing_if = "Option::is_none")]
    pub current_version_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issuer: Option<String>,
    #[serde(rename = "notBefore", skip_serializing_if = "Option::is_none")]
    pub not_before: Option<String>,
    #[serde(rename = "notAfter", skip_serializing_if = "Option::is_none")]
    pub not_after: Option<String>,
    #[serde(rename = "autoRenew")]
    pub auto_renew: bool,
    #[serde(rename = "renewalStatus")]
    pub renewal_status: String,
    /// Lead time before expiry at which renewal starts.
    ///
    /// A lead time longer than the certificate's own lifetime is harmless rather
    /// than pathological: the renewal window is floored at one third of the
    /// lifetime, so a fresh short-lived certificate can never be immediately due.
    #[serde(rename = "renewBeforeDays")]
    pub renew_before_days: i32,
    /// The instant renewal work becomes due for the version being served.
    ///
    /// Sent by the server rather than derived by each client so that every
    /// surface — console, alerting, the scheduler itself — agrees on one window
    /// rule.
    #[serde(rename = "renewalDueAt", skip_serializing_if = "Option::is_none")]
    pub renewal_due_at: Option<String>,
    /// Whole days until the served version expires, floored; negative once past.
    #[serde(rename = "daysUntilExpiry", skip_serializing_if = "Option::is_none")]
    pub days_until_expiry: Option<i64>,
    /// Which part of its validity window the served version is in right now.
    ///
    /// Computed at read time from the X.509 window, never persisted: a stored
    /// phase would be wrong from the instant the clock crossed a boundary.
    #[serde(rename = "validityPhase", skip_serializing_if = "Option::is_none")]
    pub validity_phase: Option<String>,
    /// When renewal last ran to completion, successfully or not.
    #[serde(rename = "lastRenewalAt", skip_serializing_if = "Option::is_none")]
    pub last_renewal_at: Option<String>,
    /// Whether the edge currently serves this certificate for its names.
    ///
    /// Read from the switch the operator controls (`state.json` in Drive), not
    /// derived from the status: a certificate can be `ACTIVE` and withdrawn at
    /// the same time, and a console that inferred "serving" from `ACTIVE` would
    /// claim a name is answered when nothing answers it. Absent on an API that
    /// does not model the switch yet, which the console renders as serving.
    #[serde(rename = "enabled", skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// Consecutive failed renewal attempts; a success resets it to zero.
    ///
    /// Surfaced because the retry backoff hides a repeated failure from the
    /// schedule: without the count, a certificate failing every day looks the
    /// same as one that has never been tried.
    #[serde(rename = "renewalFailureCount")]
    pub renewal_failure_count: i32,
    /// The renewal attempt running right now, if any.
    ///
    /// A second "renew" click joins this attempt instead of opening another one,
    /// so the console needs its id to poll. Absent means no attempt is in flight.
    #[serde(rename = "renewalInProgress", skip_serializing_if = "Option::is_none")]
    pub renewal_in_progress: Option<CertificateRenewalInProgress>,
    /// Graded alert state derived from the served version's window and the
    /// renewal failure count (30/14/7/3/1 ladder).
    ///
    /// Sent by the server so the console, alerting and the scheduler all agree on
    /// one ladder instead of each carrying its own thresholds.
    #[serde(rename = "alertPhase", skip_serializing_if = "Option::is_none")]
    pub alert_phase: Option<String>,
    /// Whether the issued certificate material has been archived to Drive.
    ///
    /// `NONE` until the archive feature runs for this certificate; the console
    /// renders the retention story from this field rather than assuming the
    /// certificate is only ever distributed to listeners.
    #[serde(rename = "archiveStatus", default)]
    pub archive_status: CertificateArchiveStatus,
    /// Drive space the certificate material is archived in.
    #[serde(rename = "archiveSpaceId", skip_serializing_if = "Option::is_none")]
    pub archive_space_id: Option<String>,
    /// Drive folder node holding the archived certificate material.
    #[serde(
        rename = "archiveFolderNodeId",
        skip_serializing_if = "Option::is_none"
    )]
    pub archive_folder_node_id: Option<String>,
    pub status: String,
    /// When the certificate was revoked, and why.
    ///
    /// The list hides revoked rows by default, so without these two the only way to
    /// answer "was this revoked, when, and why" is a database query — which is not an
    /// answer a customer-facing product can give. Present only for a revoked
    /// certificate; the two are written together.
    #[serde(rename = "revokedAt", skip_serializing_if = "Option::is_none")]
    pub revoked_at: Option<String>,
    #[serde(rename = "revocationReason", skip_serializing_if = "Option::is_none")]
    pub revocation_reason: Option<String>,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
    pub version: String,
}

/// Public-only certificate bundle prepared for download.
///
/// The private key is deliberately absent: HTTP material reads must never turn a
/// console permission into key-exfiltration capability. `contentBase64` is the
/// deterministic ZIP bytes, bound to the digest by `sha256`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CertificateArtifactResponse {
    #[serde(rename = "fileName")]
    pub file_name: String,
    #[serde(rename = "mediaType")]
    pub media_type: String,
    #[serde(rename = "sizeBytes", with = "sdkwork_utils_rust::serde_int64")]
    pub size_bytes: i64,
    #[serde(rename = "sha256")]
    pub sha256: String,
    #[serde(rename = "contentBase64")]
    pub content_base64: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CertificatePage {
    pub items: Vec<CertificateResponse>,
    pub total: i64,
    pub page: i32,
    pub page_size: i32,
}

/// The four certificate settings an operator may change after issuance.
///
/// Each field is a PATCH member: `None` leaves the stored value alone, and a
/// supplied value replaces it whole. The identifier set, the certificate name and
/// the presentation mode are deliberately absent — they decide what the
/// certificate *is*, and changing them after a leaf exists would mean issuing a
/// different certificate behind the same row, which a refresh has to be able to
/// express as a new order rather than an edit.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UpdateCertificateRequest {
    /// Whether the control plane keeps this certificate renewed on its own.
    #[serde(rename = "autoRenew", default)]
    pub auto_renew: Option<bool>,
    /// Days before expiry at which a renewal starts, floored at one third of the
    /// lifetime by the same rule `CreateCertificateRequest` documents.
    #[serde(rename = "renewBeforeDays", default)]
    pub renew_before_days: Option<i32>,
    /// CA profile for every renewal ordered after this change.
    #[serde(rename = "caProfile", default)]
    pub ca_profile: Option<String>,
    /// Key algorithm for the next issued leaf.
    #[serde(rename = "preferredKeyAlgorithm", default)]
    pub preferred_key_algorithm: Option<String>,
}

impl UpdateCertificateRequest {
    /// Whether the request would change nothing.
    ///
    /// Answered before the row is read, so an empty PATCH is a caller's mistake
    /// rather than a write that consumes a row version for no reason.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.auto_renew.is_none()
            && self.renew_before_days.is_none()
            && self.ca_profile.is_none()
            && self.preferred_key_algorithm.is_none()
    }
}

/// Apex of a leading-label wildcard hostname, or `None` when the input is not a
/// single-label wildcard.
///
/// Only one leading label is stripped: `*.example.com` yields `example.com`,
/// while `*.a.example.com` yields `a.example.com` (its own apex) and
/// `*.*.example.com` / `a.*.example.com` are rejected because a certificate can
/// only ever contain a single leading wildcard label (RFC 6125 §6.4.3).
pub fn wildcard_apex(hostname: &str) -> Option<&str> {
    let apex = hostname.strip_prefix("*.")?;
    if apex.is_empty() || apex.contains('*') {
        return None;
    }
    Some(apex)
}

/// Whether a hostname is exactly one leading-label wildcard.
///
/// `*.example.com` is valid; `*` alone, `*.*.example.com`, and
/// `a.*.example.com` are not.
pub fn is_single_label_wildcard(hostname: &str) -> bool {
    wildcard_apex(hostname).is_some()
}

/// Tenant-scoped consumption of the CA budget.
///
/// The counters mirror the public CA policy surface (registered-domain budget,
/// duplicate-certificate budget, new-order rate, failed-validation rate) so an
/// operator can see why a request was refused instead of receiving an opaque
/// provider error after the order was already created.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CertificateQuotaResponse {
    #[serde(rename = "certificatesPerDomain")]
    pub certificates_per_domain: CertificateQuotaWindow,
    #[serde(rename = "duplicateCertificateSets")]
    pub duplicate_certificate_sets: CertificateQuotaWindow,
    #[serde(rename = "newOrders")]
    pub new_orders: CertificateQuotaWindow,
    #[serde(rename = "failedValidations")]
    pub failed_validations: CertificateQuotaWindow,
    #[serde(rename = "concurrentOrders")]
    pub concurrent_orders: CertificateQuotaWindow,
}

/// One bounded counter: what was consumed inside the rolling window, and what the
/// configured ceiling is. `retry_after_at` is present only when the window is
/// currently exhausted.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CertificateQuotaWindow {
    pub consumed: i64,
    pub limit: i64,
    #[serde(rename = "windowSeconds")]
    pub window_seconds: i64,
    #[serde(rename = "retryAfterAt", skip_serializing_if = "Option::is_none")]
    pub retry_after_at: Option<String>,
}

impl CertificateQuotaWindow {
    pub const fn exhausted(&self) -> bool {
        self.consumed >= self.limit
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CreateCertificateRequest {
    #[serde(rename = "certName")]
    pub cert_name: String,
    /// Identifiers named by their `deploy_domain` claim id.
    ///
    /// The original shape of this request: a console picker selected from the
    /// tenant's verified hostnames. Still supported unchanged, and still
    /// resolved against ACTIVE + VERIFIED claims — naming a claim by id never
    /// bypasses the ownership gate.
    #[serde(rename = "domainIds", default)]
    pub domain_ids: Vec<String>,
    /// Identifiers named directly as FQDNs.
    ///
    /// What a free-form hostname field produces: an operator types
    /// `www.example.com` instead of hunting for its claim id. Every submitted
    /// name is canonicalized by the contract's own rule and then resolved
    /// against the tenant's existing ACTIVE + VERIFIED claims, so a name that is
    /// not a verified claim of this tenant is refused — the ownership gate is
    /// identical to the one `domainIds` goes through, only its input differs.
    ///
    /// Mutually exclusive with [`Self::domain_ids`]: sending both is a
    /// validation error rather than a union or an intersection, because either
    /// interpretation would silently rewrite the operator's request.
    #[serde(rename = "requestedIdentifiers", default)]
    pub requested_identifiers: Vec<String>,
    /// `SINGLE_DOMAIN` (default) or `WILDCARD`. A wildcard scope plans the apex
    /// in addition to the wildcard itself, because a wildcard SAN does not
    /// cover its own apex.
    #[serde(rename = "certificateScope", default)]
    pub certificate_scope: CertificateScope,
    /// Operator preference. `AUTO` (default) resolves to HTTP-01 for a
    /// single-domain scope and always to DNS-01 for a wildcard scope.
    #[serde(rename = "validationMethod", default)]
    pub validation_method: ValidationMethod,
    /// Who presents the challenge response. `MANAGED` (default) means the
    /// platform publishes and withdraws it; `MANUAL` means the API returns the
    /// record and waits for an operator to publish it before validation is
    /// released.
    ///
    /// Orthogonal to `validation_method` on purpose: DNS-01 is legitimate in both
    /// modes. `MANUAL` with `HTTP_01` is refused by the planning rules because the
    /// edge webroot is not operator-addressable.
    #[serde(rename = "challengePresentation", default)]
    pub challenge_presentation: ChallengePresentation,
    #[serde(rename = "caProfile", default = "default_certificate_ca_profile")]
    pub ca_profile: String,
    #[serde(
        rename = "preferredKeyAlgorithm",
        default = "default_certificate_key_algorithm"
    )]
    pub preferred_key_algorithm: String,
    /// Whether the control plane keeps this certificate renewed on its own.
    ///
    /// Defaults to true: an operator asking for a managed certificate is asking
    /// for a name that stays covered, not for a reminder to renew it.
    #[serde(rename = "autoRenew", default = "default_certificate_auto_renew")]
    pub auto_renew: bool,
    /// Days before expiry at which renewal starts; 7..=90, default 30.
    ///
    /// Stored per certificate rather than read from `deploy_tls_policy` because a
    /// certificate may be bound to several listeners with different policies, and
    /// a renewal trigger has to resolve to exactly one window. The configured lead
    /// time is additionally floored at one third of the certificate's lifetime, so
    /// a value larger than a short-lived certificate's lifetime is safe.
    #[serde(
        rename = "renewBeforeDays",
        default = "default_certificate_renew_before_days"
    )]
    pub renew_before_days: i32,
    /// Cloud account that will present this certificate's DNS-01 challenges.
    ///
    /// Overrides the zone's pin, so one zone can issue through several vendor
    /// accounts. Omitting it is the common case and leaves the certificate deferring
    /// to its zone, then to the account center, then to the deployment-level provider
    /// configuration — decided when an order runs, not frozen at creation. Not
    /// required for an HTTP-01 certificate, which never presents a DNS record.
    #[serde(rename = "providerAccountId", default)]
    pub provider_account_id: Option<String>,
    /// The CA account the certificate is issued under, chosen by the operator.
    ///
    /// Omitting it keeps the caller-scope rule: a caller that may issue as the
    /// platform gets the tenant's default account, an organization caller gets the
    /// organization's, and a user gets their own. Naming an id is how the console
    /// lets an operator pick among the accounts the tenant already registered —
    /// several staging/production accounts, or a shared one plus their own — and it
    /// is verified before the certificate row is written: the account must be this
    /// tenant's, `ACTIVE`, and owned by an owner kind this caller may spend.
    #[serde(rename = "acmeAccountId", default)]
    pub acme_account_id: Option<String>,
}

fn default_certificate_ca_profile() -> String {
    "LETS_ENCRYPT_PRODUCTION".to_owned()
}

fn default_certificate_key_algorithm() -> String {
    // Not a literal: the chosen default is a platform decision that the ACME engine
    // and the DDL-level check alike have to agree with, so it lives once, in the
    // shared vocabulary, and changes everywhere at once.
    sdkwork_deploy_core::CERTIFICATE_DEFAULT_KEY_ALGORITHM.to_owned()
}

fn default_certificate_auto_renew() -> bool {
    true
}

fn default_certificate_renew_before_days() -> i32 {
    sdkwork_deploy_core::CERTIFICATE_DEFAULT_RENEW_BEFORE_DAYS
}

pub fn is_deploy_package_artifact_type(package_type: i32) -> bool {
    (1..=5).contains(&package_type)
}

pub const ARTIFACT_STATUS_ACTIVE: i32 = 1;
pub const ARTIFACT_STATUS_RETAINED: i32 = 2;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CreateArtifactRequest {
    #[serde(rename = "appId", default)]
    pub app_id: Option<String>,
    #[serde(rename = "packageType")]
    pub package_type: i32,
    #[serde(rename = "fileName")]
    pub file_name: String,
    #[serde(rename = "contentType")]
    pub content_type: String,
    #[serde(rename = "contentLength")]
    pub content_length: i64,
    #[serde(rename = "checksumSha256", default)]
    pub checksum_sha256: Option<String>,
    #[serde(rename = "driveUploadSessionId")]
    pub drive_upload_session_id: String,
    #[serde(rename = "driveUploadItemId", default)]
    pub drive_upload_item_id: Option<String>,
    #[serde(rename = "driveSpaceId")]
    pub drive_space_id: String,
    #[serde(rename = "driveNodeId")]
    pub drive_node_id: String,
    #[serde(rename = "idempotencyKey")]
    pub idempotency_key: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ArtifactResponse {
    pub id: String,
    #[serde(rename = "appId", skip_serializing_if = "Option::is_none")]
    pub app_id: Option<String>,
    #[serde(rename = "packageType")]
    pub package_type: i32,
    #[serde(rename = "fileName")]
    pub file_name: String,
    #[serde(rename = "contentType")]
    pub content_type: String,
    #[serde(rename = "contentLength")]
    pub content_length: i64,
    #[serde(rename = "checksumSha256", skip_serializing_if = "Option::is_none")]
    pub checksum_sha256: Option<String>,
    #[serde(rename = "driveNodeId")]
    pub drive_node_id: String,
    #[serde(rename = "uploadSessionId")]
    pub upload_session_id: String,
    pub status: i32,
    #[serde(rename = "createdAt")]
    pub created_at: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ArtifactPage {
    pub items: Vec<ArtifactResponse>,
    pub total: i64,
}

pub const UPLOAD_SESSION_STATUS_COMPLETED: i32 = 1;
pub const UPLOAD_SESSION_STATUS_CANCELLED: i32 = 2;

pub const CERTIFICATE_SOURCE_MANAGED: &str = "MANAGED";
pub const CERTIFICATE_STATUS_PENDING: &str = "PENDING";
pub const CERTIFICATE_STATUS_REVOKED: &str = "REVOKED";
pub const CERTIFICATE_RENEWAL_STATUS_NONE: &str = "NONE";
pub const CERTIFICATE_RENEWAL_STATUS_PLANNED: &str = "PLANNED";

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct HealthCheckResponse {
    pub id: String,
    #[serde(rename = "checkType")]
    pub check_type: i32,
    pub url: String,
    pub status: i32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct HealthCheckPage {
    pub items: Vec<HealthCheckResponse>,
    pub total: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CreateHealthCheckRequest {
    #[serde(rename = "checkType")]
    pub check_type: i32,
    pub url: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct NginxConfigResponse {
    pub id: String,
    #[serde(rename = "appId")]
    pub app_id: String,
    #[serde(rename = "configName")]
    pub config_name: String,
    #[serde(rename = "configType")]
    pub config_type: i32,
    #[serde(rename = "isActive")]
    pub is_active: bool,
    pub status: i32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct NginxConfigPage {
    pub items: Vec<NginxConfigResponse>,
    pub total: i64,
    pub page: i32,
    pub page_size: i32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ListNginxConfigsQuery {
    #[serde(default = "crate::dto::default_page")]
    pub page: i32,
    #[serde(default = "crate::dto::default_page_size")]
    pub page_size: i32,
    // PAGINATION_SPEC §3：query 参数使用 lower_snake_case 规范词汇。
    #[serde(default)]
    pub app_id: Option<String>,
    #[serde(default)]
    pub config_type: Option<i32>,
    #[serde(default)]
    pub is_active: Option<bool>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CreateNginxConfigRequest {
    #[serde(rename = "appId")]
    pub app_id: String,
    #[serde(rename = "configName")]
    pub config_name: String,
    #[serde(rename = "configType")]
    pub config_type: i32,
    #[serde(rename = "configContent")]
    pub config_content: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UpdateNginxConfigRequest {
    #[serde(rename = "configName", default)]
    pub config_name: Option<String>,
    #[serde(rename = "configContent", default)]
    pub config_content: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NginxValidateResponse {
    pub valid: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NginxReloadResponse {
    pub reloaded: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NginxStatusResponse {
    pub running: bool,
    #[serde(rename = "activeConfigs")]
    pub active_configs: i64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ServerResponse {
    pub id: String,
    pub name: String,
    pub host: String,
    #[serde(rename = "sshPort")]
    pub ssh_port: i32,
    #[serde(rename = "clusterId", skip_serializing_if = "Option::is_none")]
    pub cluster_id: Option<String>,
    #[serde(rename = "clusterName", skip_serializing_if = "Option::is_none")]
    pub cluster_name: Option<String>,
    #[serde(rename = "nodeRole")]
    pub node_role: i32,
    pub status: i32,
    #[serde(rename = "sshUser", skip_serializing_if = "Option::is_none")]
    pub ssh_user: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(rename = "createdAt")]
    pub created_at: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ServerPage {
    pub items: Vec<ServerResponse>,
    pub total: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CreateServerRequest {
    pub name: String,
    pub host: String,
    #[serde(rename = "sshPort", default = "default_ssh_port")]
    pub ssh_port: i32,
    #[serde(rename = "clusterId", default)]
    pub cluster_id: Option<String>,
    #[serde(rename = "sshUser", default)]
    pub ssh_user: Option<String>,
    #[serde(rename = "sshKeyPath", default)]
    pub ssh_key_path: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UpdateServerRequest {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(rename = "sshPort", default)]
    pub ssh_port: Option<i32>,
    #[serde(rename = "clusterId", default)]
    pub cluster_id: Option<String>,
    #[serde(rename = "sshUser", default)]
    pub ssh_user: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub status: Option<i32>,
}

fn default_ssh_port() -> i32 {
    22
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct NodeClusterResponse {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    pub status: i32,
    #[serde(rename = "nodeCount")]
    pub node_count: i64,
    #[serde(rename = "createdAt")]
    pub created_at: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct NodeClusterPage {
    pub items: Vec<NodeClusterResponse>,
    pub total: i64,
    pub page: i32,
    pub page_size: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CreateNodeClusterRequest {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub region: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UpdateNodeClusterRequest {
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub region: Option<String>,
    #[serde(default)]
    pub status: Option<i32>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AuditLogResponse {
    pub id: String,
    pub action: String,
    pub resource: String,
    #[serde(rename = "createdAt")]
    pub created_at: String,
}

/// 审计日志列表过滤（PAGINATION_SPEC §4：声明即实现；wire 参数使用
/// lower_snake_case 规范词汇，禁止 camelCase 别名）。
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AuditLogQuery {
    #[serde(default = "crate::dto::default_page")]
    pub page: i32,
    #[serde(default = "crate::dto::default_page_size")]
    pub page_size: i32,
    #[serde(default)]
    pub target_type: Option<String>,
    #[serde(default)]
    pub action: Option<String>,
    #[serde(default)]
    pub operator_id: Option<i64>,
    #[serde(default)]
    pub start_date: Option<String>,
    #[serde(default)]
    pub end_date: Option<String>,
    /// Opaque keyset continuation token（PAGINATION_SPEC §6）；提供时走
    /// cursor 模式（过滤参数不适用于 cursor 模式）。
    #[serde(default)]
    pub cursor: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AuditLogPage {
    pub items: Vec<AuditLogResponse>,
    pub total: i64,
    pub page: i32,
    pub page_size: i32,
    /// Opaque keyset continuation (PAGINATION_SPEC §6). An offset page carries
    /// one as well, which is how a client obtains its first cursor and switches
    /// from `page` paging to keyset continuation; absent on the last page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    /// Whether a further window exists, in either mode; absent only when the
    /// caller did not request page continuation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_more: Option<bool>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CreateDeployUploadSessionRequest {
    #[serde(rename = "appId", default)]
    pub app_id: Option<String>,
    #[serde(rename = "packageType")]
    pub package_type: i32,
    #[serde(rename = "fileName")]
    pub file_name: String,
    #[serde(rename = "contentType")]
    pub content_type: String,
    #[serde(rename = "contentLength")]
    pub content_length: i64,
    #[serde(default)]
    pub checksum: Option<String>,
    #[serde(rename = "idempotencyKey")]
    pub idempotency_key: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DeployUploadSessionResponse {
    pub id: String,
    #[serde(rename = "appId", skip_serializing_if = "Option::is_none")]
    pub app_id: Option<String>,
    #[serde(rename = "packageType")]
    pub package_type: i32,
    #[serde(rename = "fileName")]
    pub file_name: String,
    #[serde(rename = "contentType")]
    pub content_type: String,
    #[serde(rename = "contentLength")]
    pub content_length: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checksum: Option<String>,
    pub status: i32,
    #[serde(rename = "driveUploadSessionId")]
    pub drive_upload_session_id: String,
    #[serde(rename = "driveUploadItemId", skip_serializing_if = "Option::is_none")]
    pub drive_upload_item_id: Option<String>,
    #[serde(rename = "driveSpaceId", skip_serializing_if = "Option::is_none")]
    pub drive_space_id: Option<String>,
    #[serde(rename = "driveNodeId", skip_serializing_if = "Option::is_none")]
    pub drive_node_id: Option<String>,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}

/// One domain-ownership verification file a Zone publishes.
///
/// A zone may carry several at once — one per platform (WeChat official account,
/// WeChat mini program, Alipay, ByteDance, Google Search Console, Apple, custom) —
/// so the file is addressed by its own id, not by its zone.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DomainVerificationFileResponse {
    pub id: String,
    #[serde(rename = "zoneId")]
    pub zone_id: String,
    /// Authoritative publication host; this may be the apex without a hostnameId.
    #[serde(default)]
    pub hostname: String,
    #[serde(rename = "hostnameId", skip_serializing_if = "Option::is_none")]
    pub hostname_id: Option<String>,
    /// Issuing platform wire code (`WECHAT_OFFICIAL_ACCOUNT`, …).
    pub platform: String,
    #[serde(rename = "fileName")]
    pub file_name: String,
    pub content: String,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}

/// Every verification file registered on one Zone.
///
/// Not paginated: the number of platforms that ask for a root-path proof file is
/// small and bounded, so the zone's whole set is the useful answer.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DomainVerificationFilePage {
    pub items: Vec<DomainVerificationFileResponse>,
    pub total: i64,
    pub page: i32,
    pub page_size: i32,
}

/// Register (or replace) one verification file on a Zone.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CreateDomainVerificationFileRequest {
    /// Issuing platform wire code; the closed set the DDL's `CHECK` admits.
    pub platform: String,
    #[serde(rename = "fileName")]
    pub file_name: String,
    pub content: String,
    /// Existing exact hostname to bind the file to. Omit for a zone-level file.
    #[serde(rename = "hostnameId", skip_serializing_if = "Option::is_none")]
    pub hostname_id: Option<String>,
    /// A DNS owner (relative or FQDN), used when the operator has not registered it yet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hostname: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DomainVerificationFileCheckResponse {
    /// Automatic record for exact-host binding of a DNS-only upload. Does not
    /// replace the file and is not a platform ownership or review result.
    #[serde(
        rename = "hostScopeTxt",
        skip_serializing_if = "Option::is_none",
        default
    )]
    pub host_scope_txt: Option<DomainVerificationHostScopeTxt>,
    #[serde(rename = "fileName", skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    #[serde(rename = "txtRecordName", skip_serializing_if = "Option::is_none")]
    pub txt_record_name: Option<String>,
    #[serde(rename = "txtRecordValue", skip_serializing_if = "Option::is_none")]
    pub txt_record_value: Option<String>,
    #[serde(rename = "txtExpiresAt", skip_serializing_if = "Option::is_none")]
    pub txt_expires_at: Option<String>,
    #[serde(rename = "hostname", skip_serializing_if = "Option::is_none")]
    pub hostname: Option<String>,
    #[serde(rename = "hostnameId", skip_serializing_if = "Option::is_none")]
    pub hostname_id: Option<String>,
    #[serde(rename = "reachable")]
    pub reachable: bool,
    #[serde(rename = "matched")]
    pub matched: bool,
    #[serde(rename = "statusCode", skip_serializing_if = "Option::is_none")]
    pub status_code: Option<i32>,
    #[serde(rename = "scheme", skip_serializing_if = "Option::is_none")]
    pub scheme: Option<String>,
    #[serde(rename = "detail", skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    #[serde(rename = "checkedAt")]
    pub checked_at: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DomainVerificationHostScopeTxt {
    #[serde(rename = "recordName")]
    pub record_name: String,
    #[serde(rename = "recordValue")]
    pub record_value: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CompletedUploadPartInput {
    #[serde(rename = "partNo")]
    pub part_no: i64,
    pub etag: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CompleteDeployUploadSessionRequest {
    #[serde(rename = "checksumSha256Hex")]
    pub checksum_sha256_hex: String,
    #[serde(rename = "contentLength", default)]
    pub content_length: Option<i64>,
    #[serde(rename = "contentType", default)]
    pub content_type: Option<String>,
    #[serde(default)]
    pub parts: Vec<CompletedUploadPartInput>,
}
