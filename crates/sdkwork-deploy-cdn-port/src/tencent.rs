//! Tencent Cloud CDN statistics adapter (cdn 2018-06-06, TC3-HMAC-SHA256).
//!
//! Access metrics come from `DescribeCdnData`, origin metrics from
//! `DescribeOriginData`. Each call carries exactly one `Metric`, and `Area`
//! defaults to mainland — so a complete pull is
//! (flux, request, hitFlux, origin-flux) × (mainland, overseas) = 8 calls,
//! merged per time slice. Ingress (`fluxIn`) is ECDN-only and therefore
//! never emitted for standard CDN domains.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use sdkwork_open_core::transport::ReqwestTransport;
use sdkwork_open_core::HttpTransport;
use sdkwork_open_tencentcloud::cdn::{
    cdn_time_to_rfc3339, interval_for_span, TencentCdnClient, ACTION_CDN_DATA, CDN_ENDPOINT,
};
use sdkwork_open_tencentcloud::TencentCloudCredentials;

use sdkwork_deploy_contract::{
    usage::{
        USAGE_DIMENSION_CDN_CACHE_HIT_BYTES, USAGE_DIMENSION_CDN_EGRESS_BYTES,
        USAGE_DIMENSION_CDN_ORIGIN_BYTES, USAGE_DIMENSION_CDN_REQUESTS,
    },
    DeployServiceError, DeployServiceResult, UsageEventIngestItem,
};

use crate::{dedup_key, fact, invalid_window, CdnPullTarget, CdnUsagePullPort, PullWindow};

#[derive(Clone)]
pub struct TencentCdnPullAdapter {
    transport: Arc<dyn HttpTransport>,
    base_url: String,
}

impl Default for TencentCdnPullAdapter {
    fn default() -> Self {
        let transport: Arc<dyn HttpTransport> = Arc::new(
            ReqwestTransport::new(Duration::from_secs(30)).expect("build Tencent CDN HTTP client"),
        );
        Self {
            transport,
            base_url: CDN_ENDPOINT.to_owned(),
        }
    }
}

impl TencentCdnPullAdapter {
    pub fn with_client(client: reqwest::Client, base_url: impl Into<String>) -> Self {
        Self {
            transport: Arc::new(ReqwestTransport::from_client(client)),
            base_url: base_url.into(),
        }
    }
}

#[async_trait]
impl CdnUsagePullPort for TencentCdnPullAdapter {
    async fn pull(
        &self,
        target: &CdnPullTarget,
        window: &PullWindow,
    ) -> DeployServiceResult<Vec<UsageEventIngestItem>> {
        let span = window.span_seconds().ok_or_else(invalid_window)?;
        let interval = interval_for_span(span);
        let client = TencentCdnClient::with_endpoint(
            &self.base_url,
            TencentCloudCredentials::new(
                target.credential.access_key_id.clone(),
                target.credential.secret_access_key.clone(),
            ),
            self.transport.clone(),
        );
        // (action, metric, dimension, unit)
        let plan: [(&str, &str, &str, &str); 4] = [
            (
                ACTION_CDN_DATA,
                "flux",
                USAGE_DIMENSION_CDN_EGRESS_BYTES,
                "BYTE",
            ),
            (
                ACTION_CDN_DATA,
                "request",
                USAGE_DIMENSION_CDN_REQUESTS,
                "REQUEST",
            ),
            (
                ACTION_CDN_DATA,
                "hitFlux",
                USAGE_DIMENSION_CDN_CACHE_HIT_BYTES,
                "BYTE",
            ),
            (
                sdkwork_open_tencentcloud::cdn::ACTION_ORIGIN_DATA,
                "flux",
                USAGE_DIMENSION_CDN_ORIGIN_BYTES,
                "BYTE",
            ),
        ];
        let mut items = Vec::new();
        for (action, metric, dimension, unit) in plan {
            // Merge mainland + overseas per slice; a single-area miss must
            // not discard the other area's measured traffic.
            let mut by_time: BTreeMap<String, i64> = BTreeMap::new();
            for area in ["mainland", "overseas"] {
                let samples = if action == ACTION_CDN_DATA {
                    client
                        .describe_cdn_metric(
                            metric,
                            &target.hostname,
                            area,
                            &window.start,
                            &window.end,
                            interval,
                        )
                        .await
                } else {
                    client
                        .describe_origin_metric(
                            metric,
                            &target.hostname,
                            area,
                            &window.start,
                            &window.end,
                            interval,
                        )
                        .await
                }
                .map_err(|error| provider_error(action, error.to_string()))?;
                for (time, value) in samples {
                    *by_time.entry(time).or_insert(0) += value;
                }
            }
            for (time, quantity) in by_time {
                let period_start = cdn_time_to_rfc3339(&time);
                items.push(fact(
                    target,
                    &period_start,
                    dimension,
                    quantity,
                    unit,
                    dedup_key(
                        &target.cdn_provider,
                        &period_start,
                        &target.hostname,
                        dimension,
                    ),
                ));
            }
        }
        Ok(items)
    }
}

fn provider_error(action: &str, detail: String) -> DeployServiceError {
    DeployServiceError::Internal(format!("tencent cdn {action} failed: {detail}"))
}
