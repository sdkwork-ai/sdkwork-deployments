//! Aliyun CDN statistics adapter (Cdn 2018-05-10, RPC signed GET).
//!
//! Three calls per pull, because no single Aliyun API reports all metrics:
//! - egress: `DescribeDomainTrafficData` (`Value`, all-area monitoring total)
//! - requests: `DescribeDomainUsageData` (`Field=acc`, billing usage)
//! - origin: `DescribeDomainSrcTrafficData`
//!
//! Cache-hit **bytes** are deliberately not emitted: Aliyun reports only the
//! byte hit *rate percentage* (`DescribeDomainHitRateData`), and deriving
//! bytes from a one-decimal percentage would fabricate billing numbers.
//! Ingress (client -> edge) has no Aliyun API at all.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use sdkwork_open_aliyun::cdn::{
    interval_for_span, parse_series, AliyunCdnClient, ACTION_SRC_TRAFFIC, ACTION_TRAFFIC,
    ACTION_USAGE, CDN_ENDPOINT,
};
use sdkwork_open_aliyun::AliyunCredentials;
use sdkwork_open_core::transport::ReqwestTransport;
use sdkwork_open_core::HttpTransport;

use sdkwork_deploy_contract::{
    usage::{
        USAGE_DIMENSION_CDN_EGRESS_BYTES, USAGE_DIMENSION_CDN_ORIGIN_BYTES,
        USAGE_DIMENSION_CDN_REQUESTS,
    },
    DeployServiceError, DeployServiceResult, UsageEventIngestItem,
};

use crate::{dedup_key, fact, invalid_window, CdnPullTarget, CdnUsagePullPort, PullWindow};

#[derive(Clone)]
pub struct AliyunCdnPullAdapter {
    transport: Arc<dyn HttpTransport>,
    base_url: String,
}

impl Default for AliyunCdnPullAdapter {
    fn default() -> Self {
        let transport: Arc<dyn HttpTransport> = Arc::new(
            ReqwestTransport::new(Duration::from_secs(30)).expect("build Aliyun CDN HTTP client"),
        );
        Self {
            transport,
            base_url: CDN_ENDPOINT.to_owned(),
        }
    }
}

impl AliyunCdnPullAdapter {
    pub fn with_client(client: reqwest::Client, base_url: impl Into<String>) -> Self {
        Self {
            transport: Arc::new(ReqwestTransport::from_client(client)),
            base_url: base_url.into(),
        }
    }
}

#[async_trait]
impl CdnUsagePullPort for AliyunCdnPullAdapter {
    async fn pull(
        &self,
        target: &CdnPullTarget,
        window: &PullWindow,
    ) -> DeployServiceResult<Vec<UsageEventIngestItem>> {
        let span = window.span_seconds().ok_or_else(invalid_window)?;
        let interval = interval_for_span(span);
        let client = AliyunCdnClient::with_endpoint(
            &self.base_url,
            AliyunCredentials::new(
                target.credential.access_key_id.clone(),
                target.credential.secret_access_key.clone(),
            ),
            self.transport.clone(),
        );
        let mut items = Vec::new();

        let traffic = client
            .describe_domain_traffic_data(&target.hostname, &window.start, &window.end, interval)
            .await
            .map_err(|error| provider_error(ACTION_TRAFFIC, error.to_string()))?;
        for (ts, value) in parse_series(&traffic, "TrafficDataPerInterval") {
            items.push(fact(
                target,
                &ts,
                USAGE_DIMENSION_CDN_EGRESS_BYTES,
                value,
                "BYTE",
                dedup_key(
                    &target.cdn_provider,
                    &ts,
                    &target.hostname,
                    USAGE_DIMENSION_CDN_EGRESS_BYTES,
                ),
            ));
        }

        let usage = client
            .describe_domain_usage_data(&target.hostname, &window.start, &window.end, interval)
            .await
            .map_err(|error| provider_error(ACTION_USAGE, error.to_string()))?;
        for (ts, value) in parse_series(&usage, "UsageDataPerInterval") {
            items.push(fact(
                target,
                &ts,
                USAGE_DIMENSION_CDN_REQUESTS,
                value,
                "REQUEST",
                dedup_key(
                    &target.cdn_provider,
                    &ts,
                    &target.hostname,
                    USAGE_DIMENSION_CDN_REQUESTS,
                ),
            ));
        }

        let src = client
            .describe_domain_src_traffic_data(
                &target.hostname,
                &window.start,
                &window.end,
                interval,
            )
            .await
            .map_err(|error| provider_error(ACTION_SRC_TRAFFIC, error.to_string()))?;
        for (ts, value) in parse_series(&src, "SrcTrafficDataPerInterval") {
            items.push(fact(
                target,
                &ts,
                USAGE_DIMENSION_CDN_ORIGIN_BYTES,
                value,
                "BYTE",
                dedup_key(
                    &target.cdn_provider,
                    &ts,
                    &target.hostname,
                    USAGE_DIMENSION_CDN_ORIGIN_BYTES,
                ),
            ));
        }

        Ok(items)
    }
}

fn provider_error(action: &str, detail: String) -> DeployServiceError {
    DeployServiceError::Internal(format!("aliyun cdn {action} failed: {detail}"))
}
