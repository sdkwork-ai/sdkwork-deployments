//! CDN usage-statistics pull port: one normalized contract over the Aliyun
//! CDN, Tencent CDN, and Cloudflare statistics APIs.
//!
//! A pull turns one provider window for one accelerated subdomain into
//! `UsageEventIngestItem` facts under the canonical `cdn.*` dimensions
//! (see `sdkwork-deploy-contract::usage`). Providers report different
//! subsets — no vendor covers all five dimensions natively (REVIEW-20261212)
//! — so adapters emit only what their API actually returns: an absent metric
//! is an absent fact, never a zero.
//!
//! Credentials never enter this crate's inputs beyond the account-center
//! resolution the caller already performed (`CdnPullTarget::credential`);
//! secrets are used to sign/authorize the provider call and then dropped.

pub mod aliyun;
pub mod cloudflare;
pub mod memory;
#[cfg(test)]
mod signing;
pub mod tencent;

use async_trait::async_trait;
use sdkwork_deploy_cloud_account_port::CdnAccountCredential;
use sdkwork_deploy_contract::{
    DeployServiceError, DeployServiceResult, UsageEventAttribution, UsageEventIngestItem,
    UsageIngestResult,
};

pub use aliyun::AliyunCdnPullAdapter;
pub use cloudflare::CloudflareCdnPullAdapter;
pub use memory::{MemoryCdnUsagePullAdapter, UnconfiguredCdnUsagePullAdapter};
pub use tencent::TencentCdnPullAdapter;

/// One CDN subdomain mapping resolved for a pull (from `deploy_cdn_domain`
/// plus its IAM credential). `provider_domain_ref` is the provider-side
/// domain identity: the accelerated domain name for Aliyun/Tencent, the
/// Cloudflare zone id for Cloudflare.
pub struct CdnPullTarget {
    pub tenant_id: i64,
    pub cdn_domain_uuid: String,
    pub hostname: String,
    pub cdn_provider: String,
    pub provider_domain_ref: Option<String>,
    pub credential: CdnAccountCredential,
}

impl std::fmt::Debug for CdnPullTarget {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CdnPullTarget")
            .field("tenant_id", &self.tenant_id)
            .field("cdn_domain_uuid", &self.cdn_domain_uuid)
            .field("hostname", &self.hostname)
            .field("cdn_provider", &self.cdn_provider)
            .field("provider_domain_ref", &self.provider_domain_ref)
            .finish_non_exhaustive()
    }
}

/// Half-open pull window `[start, end)` as RFC 3339 instants.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PullWindow {
    pub start: String,
    pub end: String,
}

impl PullWindow {
    pub fn new(start: impl Into<String>, end: impl Into<String>) -> Self {
        Self {
            start: start.into(),
            end: end.into(),
        }
    }

    /// Window span in seconds, `None` when either bound does not parse
    /// (providers reject malformed windows; the caller sees one error here
    /// rather than three provider-shaped ones).
    pub fn span_seconds(&self) -> Option<i64> {
        let start = chrono::DateTime::parse_from_rfc3339(&self.start).ok()?;
        let end = chrono::DateTime::parse_from_rfc3339(&self.end).ok()?;
        let span = end.signed_duration_since(start).num_seconds();
        (span > 0).then_some(span)
    }
}

/// Pulls one window of CDN statistics for one subdomain from one provider.
#[async_trait]
pub trait CdnUsagePullPort: Send + Sync {
    async fn pull(
        &self,
        target: &CdnPullTarget,
        window: &PullWindow,
    ) -> DeployServiceResult<Vec<UsageEventIngestItem>>;
}

/// The adapter matching a mapping row's provider family. An unconfigured
/// deployment gets the honest-absence adapter, never a silent no-op.
#[derive(Clone)]
pub enum CdnUsagePullAdapter {
    Aliyun(AliyunCdnPullAdapter),
    Tencent(TencentCdnPullAdapter),
    Cloudflare(CloudflareCdnPullAdapter),
    Memory(MemoryCdnUsagePullAdapter),
    Unconfigured(UnconfiguredCdnUsagePullAdapter),
}

impl CdnUsagePullAdapter {
    pub fn for_provider(provider: &str) -> Self {
        match provider.trim() {
            sdkwork_deploy_contract::cdn_provider::ALIYUN_CDN => {
                Self::Aliyun(AliyunCdnPullAdapter::default())
            }
            sdkwork_deploy_contract::cdn_provider::TENCENT_CDN => {
                Self::Tencent(TencentCdnPullAdapter::default())
            }
            sdkwork_deploy_contract::cdn_provider::CLOUDFLARE => {
                Self::Cloudflare(CloudflareCdnPullAdapter::default())
            }
            _ => Self::Unconfigured(UnconfiguredCdnUsagePullAdapter),
        }
    }
}

#[async_trait]
impl CdnUsagePullPort for CdnUsagePullAdapter {
    async fn pull(
        &self,
        target: &CdnPullTarget,
        window: &PullWindow,
    ) -> DeployServiceResult<Vec<UsageEventIngestItem>> {
        match self {
            Self::Aliyun(adapter) => adapter.pull(target, window).await,
            Self::Tencent(adapter) => adapter.pull(target, window).await,
            Self::Cloudflare(adapter) => adapter.pull(target, window).await,
            Self::Memory(adapter) => adapter.pull(target, window).await,
            Self::Unconfigured(adapter) => adapter.pull(target, window).await,
        }
    }
}

/// Where pulled facts go: the Deploy usage ledger plus the coverage ledger.
/// Implemented by the Deploy service (repository-backed) in the worker host;
/// kept as a port here so orchestration is testable without a database.
#[async_trait]
pub trait CdnUsageSink: Send + Sync {
    async fn ingest(
        &self,
        items: &[UsageEventIngestItem],
    ) -> DeployServiceResult<UsageIngestResult>;

    #[allow(clippy::too_many_arguments)]
    async fn record_pull_run(
        &self,
        target: &CdnPullTarget,
        window: &PullWindow,
        status: &str,
        result: Option<&UsageIngestResult>,
        provider_request_ref: Option<&str>,
        error: Option<&str>,
    ) -> DeployServiceResult<()>;
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PullOutcome {
    pub facts_ingested: i64,
    pub facts_duplicated: i64,
    pub facts_rejected: i64,
}

/// Pulls one window through `port`, ingests the facts, and ledgers the run.
///
/// Provider failure is recorded as a `FAILED` (or `PARTIAL` when some facts
/// were rejected) run row and then returned as the error, so a sweep over
/// many domains isolates one domain's outage without losing the evidence.
/// Re-pulling a window is safe: facts deduplicate on their keys.
pub async fn pull_and_ingest<P: CdnUsagePullPort + ?Sized, S: CdnUsageSink + ?Sized>(
    port: &P,
    sink: &S,
    target: &CdnPullTarget,
    window: &PullWindow,
) -> DeployServiceResult<PullOutcome> {
    match port.pull(target, window).await {
        Ok(items) => {
            let result = sink.ingest(&items).await?;
            let status = if result.rejected > 0 {
                "PARTIAL"
            } else {
                "SUCCEEDED"
            };
            sink.record_pull_run(target, window, status, Some(&result), None, None)
                .await?;
            Ok(PullOutcome {
                facts_ingested: result.ingested as i64,
                facts_duplicated: result.duplicates as i64,
                facts_rejected: result.rejected as i64,
            })
        }
        Err(error) => {
            let message = error.to_string();
            let _ = sink
                .record_pull_run(target, window, "FAILED", None, None, Some(message.as_str()))
                .await;
            Err(error)
        }
    }
}

/// Builds one canonical fact for a pull. Attribution carries hostname,
/// provider, and account so ingest resolution (mapping row by hostname) and
/// audit both work even before the structured columns exist.
pub(crate) fn fact(
    target: &CdnPullTarget,
    period_start: &str,
    dimension: &str,
    quantity: i64,
    unit: &str,
    deduplication_key: String,
) -> UsageEventIngestItem {
    UsageEventIngestItem {
        tenant_id: target.tenant_id,
        organization_id: 0,
        app_uuid: None,
        binding_uuid: None,
        period_start: period_start.to_owned(),
        dimension: dimension.to_owned(),
        quantity,
        unit: unit.to_owned(),
        deduplication_key,
        attribution: UsageEventAttribution {
            hostname: Some(target.hostname.clone()),
            cdn_provider: Some(target.cdn_provider.clone()),
            provider_account_id: Some(target.credential.account_id.clone()),
            ..Default::default()
        },
        observed_at: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
    }
}

/// Deduplication key shared by all providers:
/// `cdn:<provider>:<yyyymmddHHMMSS slice start>:<hostname>:<dimension>`.
/// The measuring account is deliberately absent — rotating the credential
/// must not double-count a window.
pub(crate) fn dedup_key(
    provider: &str,
    slice_start_rfc3339: &str,
    hostname: &str,
    dimension: &str,
) -> String {
    let compact = slice_start_rfc3339
        .chars()
        .filter(|ch| ch.is_ascii_digit())
        .take(14)
        .collect::<String>();
    format!("cdn:{provider}:{compact}:{hostname}:{dimension}")
}

pub(crate) fn invalid_window() -> DeployServiceError {
    DeployServiceError::validation("pull window bounds must be RFC 3339 with end after start")
}

#[cfg(test)]
mod tests {
    use super::*;
    use sdkwork_deploy_cloud_account_port::CdnAccountCredential;
    use std::sync::Mutex;

    struct FakePort;
    #[async_trait]
    impl CdnUsagePullPort for FakePort {
        async fn pull(
            &self,
            target: &CdnPullTarget,
            window: &PullWindow,
        ) -> DeployServiceResult<Vec<UsageEventIngestItem>> {
            Ok(vec![fact(
                target,
                &window.start,
                "cdn.egress_bytes",
                42,
                "BYTE",
                dedup_key(
                    &target.cdn_provider,
                    &window.start,
                    &target.hostname,
                    "cdn.egress_bytes",
                ),
            )])
        }
    }

    #[derive(Default)]
    struct RecordingSink {
        runs: Mutex<Vec<String>>,
    }
    #[async_trait]
    impl CdnUsageSink for RecordingSink {
        async fn ingest(
            &self,
            _items: &[UsageEventIngestItem],
        ) -> DeployServiceResult<UsageIngestResult> {
            Ok(UsageIngestResult {
                ingested: 1,
                duplicates: 0,
                rejected: 0,
            })
        }
        #[allow(clippy::too_many_arguments)]
        async fn record_pull_run(
            &self,
            _target: &CdnPullTarget,
            _window: &PullWindow,
            status: &str,
            _result: Option<&UsageIngestResult>,
            _provider_request_ref: Option<&str>,
            _error: Option<&str>,
        ) -> DeployServiceResult<()> {
            self.runs.lock().expect("runs lock").push(status.to_owned());
            Ok(())
        }
    }

    fn target() -> CdnPullTarget {
        CdnPullTarget {
            tenant_id: 7,
            cdn_domain_uuid: "domain-uuid".to_owned(),
            hostname: "cdn.example.com".to_owned(),
            cdn_provider: "ALIYUN_CDN".to_owned(),
            provider_domain_ref: None,
            credential: CdnAccountCredential {
                account_id: "acct-1".to_owned(),
                cdn_provider: "ALIYUN_CDN".to_owned(),
                access_key_id: "ak".to_owned(),
                secret_access_key: "sk".to_owned(),
            },
        }
    }

    #[tokio::test]
    async fn pull_and_ingest_ledgers_success() {
        let sink = RecordingSink::default();
        let window = PullWindow::new("2026-11-26T00:00:00Z", "2026-11-26T01:00:00Z");
        let outcome = pull_and_ingest(&FakePort, &sink, &target(), &window)
            .await
            .expect("pull");
        assert_eq!(outcome.facts_ingested, 1);
        assert_eq!(*sink.runs.lock().expect("lock"), ["SUCCEEDED"]);
    }
}
