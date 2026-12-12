//! CDN usage pull worker: periodically pulls every ACTIVE CDN subdomain's
//! trailing window from its provider and lands the facts in the Deploy
//! usage ledger (REQ-2026-0003, PLAN-2026-0005 phase 7).
//!
//! Window discipline: each tick pulls `[now - window_hours, now]`. Ticks
//! overlap deliberately — provider data delays run 15 minutes to 4 hours,
//! and restated slices are corrected by re-pull — while deduplication keys
//! make every replay a reported duplicate instead of a double count. The
//! pull-run ledger is the coverage evidence: a missing SUCCEEDED/PARTIAL
//! row for a window is a gap to investigate, never a silent zero.
//!
//! One domain's failure never stops the sweep: credential resolution or a
//! provider outage is logged per domain and the loop moves on.

use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use sdkwork_deploy_cdn_port::{CdnUsagePullAdapter, CdnUsagePullPort, PullWindow};
use sdkwork_intelligence_deploy_service::DeployService;

/// Environment names follow the deployment's `SDKWORK_DEPLOY_*` convention.
pub const ENV_POLL_INTERVAL_SECS: &str = "SDKWORK_DEPLOY_CDN_USAGE_POLL_INTERVAL_SECS";
pub const ENV_WINDOW_HOURS: &str = "SDKWORK_DEPLOY_CDN_USAGE_WINDOW_HOURS";

#[derive(Clone, Debug)]
pub struct CdnUsageWorkerConfig {
    pub poll_interval: Duration,
    pub window_hours: i64,
}

impl CdnUsageWorkerConfig {
    pub fn from_env() -> Result<Self, String> {
        let poll_interval_secs = env_u64(ENV_POLL_INTERVAL_SECS, 3600);
        let window_hours = env_u64(ENV_WINDOW_HOURS, 3);
        if window_hours == 0 {
            return Err(format!("{ENV_WINDOW_HOURS} must be greater than 0"));
        }
        Ok(Self {
            poll_interval: Duration::from_secs(poll_interval_secs.max(1)),
            window_hours: window_hours as i64,
        })
    }
}

impl Default for CdnUsageWorkerConfig {
    fn default() -> Self {
        Self {
            poll_interval: Duration::from_secs(3600),
            window_hours: 3,
        }
    }
}

fn env_u64(name: &str, default: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|value| value.trim().parse::<u64>().ok())
        .unwrap_or(default)
}

pub struct CdnUsageWorker {
    service: Arc<DeployService>,
    config: CdnUsageWorkerConfig,
}

impl CdnUsageWorker {
    pub fn new(service: Arc<DeployService>, config: CdnUsageWorkerConfig) -> Self {
        Self { service, config }
    }

    /// One sweep over every ACTIVE CDN domain. Returns the number of domains
    /// pulled successfully; per-domain failures are logged and counted out,
    /// never propagated — one tenant's broken credential must not starve
    /// every other tenant's metering.
    pub async fn sweep_once(&self) -> usize {
        let domains = match self.service.list_active_cdn_domains_for_pull().await {
            Ok(domains) => domains,
            Err(error) => {
                tracing::error!(event = "deploy.cdn_usage.sweep_failed", %error, "listing active cdn domains failed");
                return 0;
            }
        };
        let end = chrono::Utc::now();
        let start = end
            .checked_sub_signed(chrono::Duration::hours(self.config.window_hours))
            .unwrap_or(end);
        let window = PullWindow::new(
            start.to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
            end.to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        );
        let mut succeeded = 0usize;
        for domain in &domains {
            let adapter = CdnUsagePullAdapter::for_provider(&domain.cdn_provider);
            match self
                .service
                .pull_cdn_domain_usage(&adapter, &domain.id, &window)
                .await
            {
                Ok(outcome) => {
                    succeeded += 1;
                    tracing::info!(
                        event = "deploy.cdn_usage.pulled",
                        cdn_domain_uuid = %domain.id,
                        hostname = %domain.hostname,
                        provider = %domain.cdn_provider,
                        facts_ingested = outcome.facts_ingested,
                        facts_duplicated = outcome.facts_duplicated,
                        facts_rejected = outcome.facts_rejected,
                        "cdn usage window pulled"
                    );
                }
                Err(error) => {
                    tracing::warn!(
                        event = "deploy.cdn_usage.pull_failed",
                        cdn_domain_uuid = %domain.id,
                        hostname = %domain.hostname,
                        provider = %domain.cdn_provider,
                        %error,
                        "cdn usage pull failed for domain; sweep continues"
                    );
                }
            }
        }
        succeeded
    }

    pub async fn run_until_shutdown<F>(self, shutdown: F)
    where
        F: Future<Output = ()>,
    {
        tokio::pin!(shutdown);
        loop {
            self.sweep_once().await;
            tokio::select! {
                biased;
                _ = &mut shutdown => {
                    tracing::info!(event = "deploy.cdn_usage.shutdown", "cdn usage worker shutting down");
                    return;
                }
                _ = tokio::time::sleep(self.config.poll_interval) => {}
            }
        }
    }
}

// Keep the trait in scope for callers holding the adapter enum generically.
#[allow(dead_code)]
fn _assert_port(adapter: &CdnUsagePullAdapter) -> &dyn CdnUsagePullPort {
    adapter
}
