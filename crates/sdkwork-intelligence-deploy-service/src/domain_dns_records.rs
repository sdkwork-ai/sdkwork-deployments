//! Syncing a Zone's DNS resolution records through its cloud account.
//!
//! The read half of the zone's DNS relationship: where
//! [`crate::certificate_dns_account`] publishes challenge TXT records, this
//! reads back the whole inventory the provider already holds — the A / AAAA /
//! CNAME answers a hostname page renders — and stores it as one replaceable
//! snapshot. The provider is never consulted on a page render; the sync is
//! the only provider gesture, and the snapshot instant travels with every row.

use std::sync::Arc;

use sdkwork_deploy_contract::{
    DeployServiceError, DeployServiceResult, DomainDnsSyncResponse, OwnershipReach,
};
use sdkwork_webserver_acme_service::{DnsRecordChange, DnsZoneRecord};

use crate::certificate_issuance::CertificateDns01Selector;
use crate::repository::{
    DeployRepositoryPort, DnsRecordSnapshotRow, DomainDnsRecordFilter, DomainDnsRecordUpsert,
    DomainDnsSnapshotWrite, DomainHostnameAsset,
};

/// Store-only page over the snapshot, optionally restricted to one hostname.
pub(crate) async fn list_zone_dns_records(
    repository: &Arc<dyn DeployRepositoryPort>,
    tenant_id: i64,
    owner: OwnershipReach,
    zone_id: &str,
    filter: &DomainDnsRecordFilter,
    page: i32,
    page_size: i32,
) -> DeployServiceResult<sdkwork_deploy_contract::DomainDnsRecordPage> {
    repository
        .list_domain_zone_dns_records(tenant_id, owner, zone_id, filter, page, page_size)
        .await
}

/// The account-id literal a snapshot carries when the deployment-level
/// configuration answered instead of an account-center row. It matches the
/// account-id shape rule so the column stays uniform; it is metadata about
/// *which credential* answered, never a reference to look up.
pub const DEPLOYMENT_CONFIG_ACCOUNT: &str = "deployment-config";

/// The owner match a snapshot's `hostnameId` stamp applies.
///
/// An exact hostname matches only its own owner. A wildcard hostname
/// (`*.base`) matches its literal star record, its base owner, and every
/// owner exactly one label beneath the base — the names a single-label DNS
/// wildcard actually answers for; a two-label descendant has its own name and
/// is not the wildcard's answer.
pub fn hostname_matches_record(hostname: &str, record_name: &str) -> bool {
    match hostname.strip_prefix("*.") {
        Some(base) => {
            record_name == hostname
                || record_name == base
                || record_name
                    .strip_suffix(&format!(".{base}"))
                    .is_some_and(|prefix| !prefix.is_empty() && !prefix.contains('.'))
        }
        None => record_name == hostname,
    }
}

/// The hostname a record resolves: the exact hostname row that owns the name
/// outright wins, and a wildcard row answers only what no exact row claims.
/// The order matters for a zone that registered both `api.example.com` and
/// `*.example.com` — the record at `api.example.com` is the exact row's
/// answer, whatever the wildcard would also cover.
pub(crate) fn matched_domain<'a>(
    assets: &'a [DomainHostnameAsset],
    record_name: &str,
) -> Option<i64> {
    assets
        .iter()
        .find(|asset| asset.hostname_ascii == record_name)
        .or_else(|| {
            assets.iter().find(|asset| {
                asset.hostname_type == "WILDCARD"
                    && asset.hostname_ascii != record_name
                    && hostname_matches_record(&asset.hostname_ascii, record_name)
            })
        })
        .map(|asset| asset.domain_id)
}

/// Reads the Zone's inventory through the same presenter chain issuance uses
/// and replaces the stored snapshot.
///
/// The account resolves exactly as a challenge does: the zone's pin, then the
/// account center's choice for the declared provider, then the
/// deployment-level configuration. Nothing about the decision is recorded
/// back onto the zone, so a re-registered account is picked up by the next
/// sync rather than being stuck behind a stored one.
pub(crate) async fn sync_zone_dns_records(
    repository: &Arc<dyn DeployRepositoryPort>,
    dns01: &Arc<dyn crate::certificate_issuance::CertificateDns01PresenterPort>,
    tenant_id: i64,
    owner: OwnershipReach,
    zone_id: &str,
) -> DeployServiceResult<DomainDnsSyncResponse> {
    let target = repository
        .domain_zone_dns_sync_target(tenant_id, owner, zone_id)
        .await?
        .ok_or_else(|| DeployServiceError::NotFound("domain zone not found".to_string()))?;
    let resolved = dns01
        .resolve(CertificateDns01Selector {
            tenant_id,
            certificate_provider_account_id: target.provider_account_id.as_deref(),
            hostname: &target.apex_hostname,
        })
        .await?
        .ok_or_else(|| {
            DeployServiceError::validation(
                "no DNS provider is configured for this zone; bind a cloud account \
                 to it or configure the deployment-level DNS provider",
            )
        })?;
    let records: Vec<DnsZoneRecord> = resolved
        .presenter
        .list_zone_records(&resolved.zone_apex)
        .await
        .map_err(map_dns_sync_error)?;
    let provider = resolved
        .presenter
        .provider_kind()
        .map(|kind| kind.as_str().to_owned())
        .unwrap_or_else(|| "UNKNOWN".to_owned());
    // The account the resolution actually answered through — the zone's pin
    // when one is set, the account center's choice when it picked one, or the
    // deployment-config literal when the deployment-wide credential answered.
    let account_id = resolved
        .provider_account_id
        .clone()
        .unwrap_or_else(|| DEPLOYMENT_CONFIG_ACCOUNT.to_owned());

    let hostname_assets = repository
        .list_domain_hostname_assets(tenant_id, owner, zone_id)
        .await?;
    let snapshot_rows: Vec<DnsRecordSnapshotRow> = records
        .iter()
        .map(|record| DnsRecordSnapshotRow {
            record_name: record.record_name.clone(),
            record_type: record.record_type.clone(),
            record_value: record.record_value.clone(),
            ttl_seconds: record
                .ttl_seconds
                .and_then(|value| i32::try_from(value).ok()),
            priority: record.priority.and_then(|value| i32::try_from(value).ok()),
            record_line: record.record_line.clone(),
            provider_record_ref: record.provider_record_ref.clone(),
            domain_id: matched_domain(&hostname_assets, &record.record_name),
        })
        .collect();
    let synced_at =
        sdkwork_utils_rust::datetime::format_datetime(sdkwork_utils_rust::datetime::now(), None);
    let record_count = repository
        .replace_domain_zone_dns_records(
            tenant_id,
            owner,
            zone_id,
            &DomainDnsSnapshotWrite {
                dns_provider: provider.clone(),
                provider_account_id: account_id.clone(),
                synced_at: synced_at.clone(),
                records: snapshot_rows,
            },
        )
        .await?;
    Ok(DomainDnsSyncResponse {
        record_count,
        synced_at,
        zone_apex: resolved.zone_apex.clone(),
        dns_provider: provider,
        provider_account_id: account_id,
    })
}

/// Validates and converts a create/edit request into the adapter's change
/// shape. Runs before the vendor is asked, so a malformed value is a
/// validation error naming the field; an owner that already carries the zone
/// suffix is refused here, where the apex is in hand — the doubled-name
/// mistake (\`www.example.com.<zone>\`) every provider console sees.
pub(crate) fn normalize_dns_record_change(
    request: &impl DnsRecordChangeFields,
    zone_apex: &str,
) -> DeployServiceResult<DnsRecordChange> {
    let owner = request.host().trim();
    let lowered = owner.to_ascii_lowercase();
    if lowered == zone_apex.to_ascii_lowercase()
        || lowered.ends_with(&format!(".{}", zone_apex.to_ascii_lowercase()))
    {
        return Err(DeployServiceError::validation(format!(
            "host must be the zone-relative 主机记录 (for example `@` or `www`), not the absolute name `{owner}` which would create `{owner}.{zone_apex}`"
        )));
    }
    let ttl_seconds = match request.ttl_seconds() {
        None => None,
        Some(value) => Some(u32::try_from(value).map_err(|_| {
            DeployServiceError::validation("ttlSeconds must be a positive number of seconds")
        })?),
    };
    let priority = match request.priority() {
        None => None,
        Some(value) => Some(u32::try_from(value).map_err(|_| {
            DeployServiceError::validation("priority must be a non-negative number")
        })?),
    };
    DnsRecordChange::new(
        request.record_type(),
        owner,
        request.record_value(),
        ttl_seconds,
        priority,
        request.record_line().as_deref(),
    )
    .map_err(|error| DeployServiceError::validation(error.to_string()))
}

/// The two field sets a create and an edit carry; the trait form lets
/// [`normalize_dns_record_change`] read either request without duplication.
pub(crate) trait DnsRecordChangeFields {
    fn record_type(&self) -> &str;
    fn host(&self) -> &str;
    fn record_value(&self) -> &str;
    fn ttl_seconds(&self) -> Option<i32>;
    fn priority(&self) -> Option<i32>;
    fn record_line(&self) -> &Option<String>;
}

impl DnsRecordChangeFields for sdkwork_deploy_contract::CreateDomainDnsRecordRequest {
    fn record_type(&self) -> &str {
        &self.record_type
    }
    fn host(&self) -> &str {
        &self.host
    }
    fn record_value(&self) -> &str {
        &self.record_value
    }
    fn ttl_seconds(&self) -> Option<i32> {
        self.ttl_seconds
    }
    fn priority(&self) -> Option<i32> {
        self.priority
    }
    fn record_line(&self) -> &Option<String> {
        &self.record_line
    }
}

impl DnsRecordChangeFields for sdkwork_deploy_contract::UpdateDomainDnsRecordRequest {
    fn record_type(&self) -> &str {
        &self.record_type
    }
    fn host(&self) -> &str {
        &self.host
    }
    fn record_value(&self) -> &str {
        &self.record_value
    }
    fn ttl_seconds(&self) -> Option<i32> {
        self.ttl_seconds
    }
    fn priority(&self) -> Option<i32> {
        self.priority
    }
    fn record_line(&self) -> &Option<String> {
        &self.record_line
    }
}

// The shared write skeleton that used to live here resolved the provider
// eagerly and returned a validation error when none was bound, which made a
// record impossible to store in exactly the state every zone starts in. Create
// and update now resolve the provider inside themselves and treat "none bound"
// as a fact to record on the row, not as a reason to reject the write.
/// Stores one resolution record, then publishes it when a provider is bound.
///
/// The order is the point. A record is durable the moment it passes field
/// validation, because that is the operator's work and it must not be lost to a
/// configuration gap: a zone with no cloud account is a perfectly normal state
/// during setup, and it used to make creation impossible (40001) long after the
/// operator had typed a correct record.
///
/// Publication is therefore a second, best-effort step:
///
/// * No provider bound → the row stays stored and `UNVERIFIED`, with a message
///   saying so. That is a successful create; only a *check* can fail.
/// * Provider bound but the vendor refuses → the row is still stored, marked
///   `MISMATCHED` with the vendor's words. Deleting the row would throw away
///   input the operator can fix and retry.
///
/// Either way the response is the stored row, so the page renders exactly what
/// the database holds instead of a value invented by the client.
pub(crate) async fn create_zone_dns_record(
    repository: &Arc<dyn DeployRepositoryPort>,
    dns01: &Arc<dyn crate::certificate_issuance::CertificateDns01PresenterPort>,
    tenant_id: i64,
    owner: OwnershipReach,
    zone_id: &str,
    request: &sdkwork_deploy_contract::CreateDomainDnsRecordRequest,
) -> DeployServiceResult<sdkwork_deploy_contract::DomainDnsRecordResponse> {
    use sdkwork_deploy_contract::dns_verification_status;

    let target = repository
        .domain_zone_dns_sync_target(tenant_id, owner, zone_id)
        .await?
        .ok_or_else(|| DeployServiceError::NotFound("domain zone not found".to_string()))?;
    // Field validation runs against the zone apex the store already holds, so a
    // malformed record is still refused before anything is written — storing an
    // invalid record would be its own kind of data loss.
    let change = normalize_dns_record_change(request, &target.apex_hostname)?;

    // The relative owner the caller sent, folded to the absolute name the store
    // keeps, so the row is written even when no provider is there to answer
    // with a canonical one.
    let record_name = qualify_record_name(&change.relative_owner, &target.apex_hostname);
    let hostname_assets = repository
        .list_domain_hostname_assets(tenant_id, owner, zone_id)
        .await?;
    let domain_id = matched_domain(&hostname_assets, &record_name);

    let mut record_value = change.record_value.clone();
    let mut ttl_seconds = change
        .ttl_seconds
        .and_then(|value| i32::try_from(value).ok());
    let mut priority = change.priority.and_then(|value| i32::try_from(value).ok());
    let mut provider_record_ref = None;
    let mut verification_status = dns_verification_status::UNVERIFIED.to_owned();
    let mut verification_message = Some(UNASSIGNED_PROVIDER_MESSAGE.to_owned());

    // Resolving the provider must never be able to cost the operator the record:
    // the credential chain can fail for reasons that have nothing to do with this
    // write (an unreachable account center, a rotated secret). Such a failure is
    // recorded on the row exactly like an unbound provider, because in both cases
    // nothing was published.
    let resolved = match dns01
        .resolve(CertificateDns01Selector {
            tenant_id,
            certificate_provider_account_id: target.provider_account_id.as_deref(),
            hostname: &target.apex_hostname,
        })
        .await
    {
        Ok(resolved) => resolved,
        Err(error) => {
            verification_message = Some(
                crate::domain_dns_verification::clamp_verification_message(&format!(
                    "the DNS credential chain could not be resolved, so the record is stored but \
                     not published: {error}"
                )),
            );
            None
        }
    };

    let mut provider = resolved
        .as_ref()
        .and_then(|resolved| resolved.presenter.provider_kind())
        .map(|kind| kind.as_str().to_owned())
        .unwrap_or_else(|| UNASSIGNED_PROVIDER.to_owned());
    let mut account_id = resolved
        .as_ref()
        .and_then(|resolved| resolved.provider_account_id.clone())
        .unwrap_or_else(|| UNASSIGNED_PROVIDER.to_owned());

    if let Some(resolved) = resolved.as_ref() {
        match resolved
            .presenter
            .create_record(&resolved.zone_apex, &change)
            .await
        {
            Ok(record) => {
                record_value = record.record_value.clone();
                ttl_seconds = record
                    .ttl_seconds
                    .and_then(|value| i32::try_from(value).ok());
                priority = record.priority.and_then(|value| i32::try_from(value).ok());
                provider_record_ref = record.provider_record_ref.clone();
                if let Some(kind) = resolved.presenter.provider_kind() {
                    provider = kind.as_str().to_owned();
                }
                if let Some(account) = resolved.provider_account_id.clone() {
                    account_id = account;
                } else {
                    account_id = DEPLOYMENT_CONFIG_ACCOUNT.to_owned();
                }
                // Published to the provider, but nothing has confirmed that the
                // public DNS answers yet — that is what verify is for.
                verification_message = Some(RECORD_UNVERIFIED_MESSAGE.to_owned());
            }
            Err(error) => {
                // Keep the record; say what the vendor said. A refused publish
                // the operator can fix must not cost them the typed values.
                verification_status = dns_verification_status::MISMATCHED.to_owned();
                verification_message = Some(
                    crate::domain_dns_verification::clamp_verification_message(&format!(
                        "provider refused to publish the record: {}",
                        describe_dns_error(&error)
                    )),
                );
            }
        }
    }

    repository
        .insert_domain_zone_dns_record(
            tenant_id,
            owner,
            zone_id,
            &DomainDnsRecordUpsert {
                record_name,
                record_type: change.record_type.clone(),
                record_value,
                ttl_seconds,
                priority,
                record_line: change.record_line.clone(),
                domain_id,
                dns_provider: provider,
                provider_account_id: account_id,
                provider_record_ref,
                verification_status,
                verification_message,
            },
        )
        .await
}

/// The provider literal a row carries while no cloud account is bound.
///
/// Matches the account-id shape rule so the column stays uniform, and is
/// deliberately not a resolvable reference — it is metadata saying "nobody is
/// publishing this yet".
pub const UNASSIGNED_PROVIDER: &str = "UNASSIGNED";

/// Why a stored record is unverified: no provider is bound to its zone.
pub const UNASSIGNED_PROVIDER_MESSAGE: &str =
    "no DNS provider is bound to this zone, so the record is stored but not published";

/// Why a published record is still unverified: nobody has read it back yet.
pub const RECORD_UNVERIFIED_MESSAGE: &str =
    "published to the provider; run verify to confirm public DNS answers with it";

/// The absolute owner name a zone-relative host folds to.
///
/// `@` is the apex itself; anything else is one label chain beneath it. A value
/// that is already absolute is left alone, so a caller that sends
/// `www.example.com` for `example.com` does not produce `www.example.com.example.com`.
pub(crate) fn qualify_record_name(host: &str, zone_apex: &str) -> String {
    let host = host.trim().trim_end_matches('.');
    let apex = zone_apex.trim().trim_end_matches('.');
    let host_lower = host.to_ascii_lowercase();
    let apex_lower = apex.to_ascii_lowercase();
    if host_lower.is_empty() || host == "@" {
        return apex.to_owned();
    }
    if host_lower == apex_lower || host_lower.ends_with(&format!(".{apex_lower}")) {
        return host_lower;
    }
    format!("{host_lower}.{apex_lower}")
}

/// A short, operator-readable form of a provider failure.
pub(crate) fn describe_dns_error(
    error: &sdkwork_webserver_acme_service::AcmeServiceError,
) -> String {
    match error {
        sdkwork_webserver_acme_service::AcmeServiceError::Config(detail) => detail.clone(),
        other => other.to_string(),
    }
}

/// Replaces one stored record, and the provider's copy when one is bound.
///
/// Same ordering rule as [`create_zone_dns_record`]: the stored row is what the
/// operator edited and must survive, so a missing provider or a provider refusal
/// changes the row's verification state instead of rejecting the request. The
/// row's `dns_provider` keeps whatever publishing end is actually in play.
pub(crate) async fn update_zone_dns_record(
    repository: &Arc<dyn DeployRepositoryPort>,
    dns01: &Arc<dyn crate::certificate_issuance::CertificateDns01PresenterPort>,
    tenant_id: i64,
    owner: OwnershipReach,
    zone_id: &str,
    record_id: &str,
    request: &sdkwork_deploy_contract::UpdateDomainDnsRecordRequest,
) -> DeployServiceResult<sdkwork_deploy_contract::DomainDnsRecordResponse> {
    use sdkwork_deploy_contract::dns_verification_status;

    let target = repository
        .domain_zone_dns_sync_target(tenant_id, owner, zone_id)
        .await?
        .ok_or_else(|| DeployServiceError::NotFound("domain zone not found".to_string()))?;
    // The stored row must exist before anything else: an edit to a missing
    // record is a 404, not a create.
    let existing = repository
        .retrieve_domain_zone_dns_record(tenant_id, owner, zone_id, record_id)
        .await?;
    let change = normalize_dns_record_change(request, &target.apex_hostname)?;
    let record_name = qualify_record_name(&change.relative_owner, &target.apex_hostname);
    let domain_id = matched_domain(
        &repository
            .list_domain_hostname_assets(tenant_id, owner, zone_id)
            .await?,
        &record_name,
    );

    // The same rule the create path follows: a credential-chain failure must not
    // reject the edit. The operator's corrected values are the part worth
    // keeping, and publishing can be retried once the credential works.
    let mut credential_error = None;
    let resolved = match dns01
        .resolve(CertificateDns01Selector {
            tenant_id,
            certificate_provider_account_id: target.provider_account_id.as_deref(),
            hostname: &target.apex_hostname,
        })
        .await
    {
        Ok(resolved) => resolved,
        Err(error) => {
            credential_error = Some(
                crate::domain_dns_verification::clamp_verification_message(&format!(
                    "the DNS credential chain could not be resolved, so the edit is stored but \
                     not published: {error}"
                )),
            );
            None
        }
    };

    let mut provider = resolved
        .as_ref()
        .and_then(|resolved| resolved.presenter.provider_kind())
        .map(|kind| kind.as_str().to_owned())
        .unwrap_or_else(|| existing.dns_provider.clone());
    let mut account_id = resolved
        .as_ref()
        .and_then(|resolved| resolved.provider_account_id.clone())
        .unwrap_or_else(|| existing.provider_account_id.clone());
    let mut record_value = change.record_value.clone();
    let mut ttl_seconds = change
        .ttl_seconds
        .and_then(|value| i32::try_from(value).ok());
    let mut priority = change.priority.and_then(|value| i32::try_from(value).ok());
    let mut provider_record_ref = existing.provider_record_ref.clone();
    // An edit changes the owner or the value, so a prior "verified" is stale by
    // definition — the new pair has not been observed anywhere yet.
    let mut verification_status = dns_verification_status::UNVERIFIED.to_owned();
    let mut verification_message =
        Some(credential_error.unwrap_or_else(|| UNASSIGNED_PROVIDER_MESSAGE.to_owned()));

    match resolved.as_ref() {
        None => {
            provider = UNASSIGNED_PROVIDER.to_owned();
            account_id = UNASSIGNED_PROVIDER.to_owned();
            provider_record_ref = None;
        }
        Some(resolved) => {
            // A record stored before a provider was bound has no vendor id yet;
            // the first edit after binding is what publishes it, so it is a
            // create rather than an update at the vendor.
            let vendor_result = match provider_record_ref.as_deref() {
                Some(record_ref) => {
                    resolved
                        .presenter
                        .update_record(&resolved.zone_apex, record_ref, &change)
                        .await
                }
                None => {
                    resolved
                        .presenter
                        .create_record(&resolved.zone_apex, &change)
                        .await
                }
            };
            match vendor_result {
                Ok(record) => {
                    record_value = record.record_value.clone();
                    ttl_seconds = record
                        .ttl_seconds
                        .and_then(|value| i32::try_from(value).ok());
                    priority = record.priority.and_then(|value| i32::try_from(value).ok());
                    provider_record_ref = record.provider_record_ref.clone();
                    if let Some(kind) = resolved.presenter.provider_kind() {
                        provider = kind.as_str().to_owned();
                    }
                    account_id = resolved
                        .provider_account_id
                        .clone()
                        .unwrap_or_else(|| DEPLOYMENT_CONFIG_ACCOUNT.to_owned());
                    verification_message = Some(RECORD_UNVERIFIED_MESSAGE.to_owned());
                }
                Err(error) => {
                    verification_status = dns_verification_status::MISMATCHED.to_owned();
                    verification_message =
                        Some(crate::domain_dns_verification::clamp_verification_message(
                            &format!("provider refused the edit: {}", describe_dns_error(&error)),
                        ));
                }
            }
        }
    }

    repository
        .update_domain_zone_dns_record(
            tenant_id,
            owner,
            zone_id,
            record_id,
            &DomainDnsRecordUpsert {
                record_name,
                record_type: change.record_type.clone(),
                record_value,
                ttl_seconds,
                priority,
                record_line: change.record_line.clone(),
                domain_id,
                dns_provider: provider,
                provider_account_id: account_id,
                provider_record_ref,
                verification_status,
                verification_message,
            },
        )
        .await
}

/// Maps an inventory read's failure to the error an operator can act on.
///
/// A configuration mistake (no account on the deployment, an account that
/// cannot see the zone) is fixed by configuration, so it surfaces as a
/// validation error naming the fix; a provider refusal or a vendor outage
/// stays an internal failure carrying the provider's own words.
pub(crate) fn map_dns_sync_error(
    error: sdkwork_webserver_acme_service::AcmeServiceError,
) -> DeployServiceError {
    match &error {
        sdkwork_webserver_acme_service::AcmeServiceError::Config(detail) => {
            DeployServiceError::validation(format!("dns record sync refused: {detail}"))
        }
        other => DeployServiceError::Internal(format!("dns record sync failed: {other}")),
    }
}

#[cfg(test)]
mod tests {
    use super::{hostname_matches_record, matched_domain, qualify_record_name};
    use crate::repository::DomainHostnameAsset;

    #[test]
    fn a_relative_owner_folds_onto_the_zone_apex() {
        assert_eq!(qualify_record_name("@", "example.com"), "example.com");
        assert_eq!(qualify_record_name("www", "example.com"), "www.example.com");
        assert_eq!(
            qualify_record_name("api.eu", "Example.COM."),
            "api.eu.example.com"
        );
    }

    #[test]
    fn an_already_absolute_owner_is_not_doubled() {
        // Each spelling of "this name is already in the zone" must fold to the
        // same absolute owner; the doubled "www.example.com.example.com" that
        // providers actually receive is what this prevents.
        assert_eq!(
            qualify_record_name("www.example.com", "example.com"),
            "www.example.com"
        );
        assert_eq!(
            qualify_record_name("WWW.Example.com.", "example.com"),
            "www.example.com"
        );
        assert_eq!(
            qualify_record_name("example.com", "example.com"),
            "example.com"
        );
    }

    #[test]
    fn a_blank_owner_folds_to_the_apex_rather_than_a_bare_dot() {
        assert_eq!(qualify_record_name("", "example.com"), "example.com");
        assert_eq!(qualify_record_name("   ", "example.com"), "example.com");
    }

    #[test]
    fn an_exact_hostname_matches_only_its_own_owner() {
        assert!(hostname_matches_record(
            "www.example.com",
            "www.example.com"
        ));
        assert!(!hostname_matches_record("www.example.com", "example.com"));
        assert!(!hostname_matches_record(
            "www.example.com",
            "api.www.example.com"
        ));
    }

    #[test]
    fn a_wildcard_hostname_matches_its_star_record_base_and_one_label_beneath() {
        // The literal star record a provider stores for the wildcard owner.
        assert!(hostname_matches_record(
            "*.dev.example.com",
            "*.dev.example.com"
        ));
        assert!(hostname_matches_record(
            "*.dev.example.com",
            "dev.example.com"
        ));
        assert!(hostname_matches_record(
            "*.dev.example.com",
            "api.dev.example.com"
        ));
        // Two labels beneath the base is a name of its own, not the
        // single-label wildcard's answer.
        assert!(!hostname_matches_record(
            "*.dev.example.com",
            "api.staging.dev.example.com"
        ));
        assert!(!hostname_matches_record(
            "*.dev.example.com",
            "www.example.com"
        ));
    }

    fn asset(id: i64, hostname: &str, hostname_type: &str) -> DomainHostnameAsset {
        DomainHostnameAsset {
            domain_id: id,
            hostname_ascii: hostname.to_owned(),
            hostname_type: hostname_type.to_owned(),
        }
    }

    #[test]
    fn an_exact_row_wins_over_the_wildcard_that_also_covers_it() {
        let assets = vec![
            asset(1, "*.example.com", "WILDCARD"),
            asset(2, "api.example.com", "EXACT"),
        ];
        assert_eq!(matched_domain(&assets, "api.example.com"), Some(2));
        // The names only the wildcard answers still stamp with the wildcard.
        assert_eq!(matched_domain(&assets, "www.example.com"), Some(1));
        assert_eq!(matched_domain(&assets, "example.com"), Some(1));
        // A name under the zone nobody registered matches nothing.
        assert_eq!(
            matched_domain(&assets, "a.b.example.com"),
            None,
            "a two-label descendant is not the single-label wildcard's answer"
        );
    }
}
