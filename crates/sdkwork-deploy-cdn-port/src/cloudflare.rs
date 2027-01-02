//! Cloudflare GraphQL Analytics adapter.
//!
//! One query per pull: `httpRequestsAdaptiveGroups` scoped to the zone
//! (`provider_domain_ref` = zone id) and filtered to the accelerated
//! hostname, grouped by timeslot and cache status. Egress is
//! `edgeResponseBytes`, requests are the group `count`, cache-hit bytes are
//! the `cacheStatus=hit` rows.
//!
//! Two deliberate omissions, both documented upstream (REVIEW-20261212):
//! - **origin bytes**: no GraphQL groups field exists
//!   (`originResponseBytes` is deprecated in log datasets too);
//! - **ingress bytes**: `edgeRequestBytes` exists only on these sampled
//!   adaptive groups — an estimate, not billing truth, so it is not emitted.
//!
//! Adaptive datasets are sampled for high-traffic zones; quantities are the
//! vendor's scaled estimates. That is the finest per-hostname grain the
//! GraphQL API exposes (`httpRequests1mGroups` has no hostname dimension).

use async_trait::async_trait;
use sdkwork_open_cloudflare::{
    cdn_usage_request, graphql_error_message, parse_cdn_usage_groups, CLOUDFLARE_GRAPHQL_URL,
};
use serde_json::Value;

use sdkwork_deploy_contract::{
    usage::{
        USAGE_DIMENSION_CDN_CACHE_HIT_BYTES, USAGE_DIMENSION_CDN_EGRESS_BYTES,
        USAGE_DIMENSION_CDN_REQUESTS,
    },
    DeployServiceError, DeployServiceResult, UsageEventIngestItem,
};

use crate::{dedup_key, fact, invalid_window, CdnPullTarget, CdnUsagePullPort, PullWindow};

#[derive(Clone)]
pub struct CloudflareCdnPullAdapter {
    client: reqwest::Client,
    endpoint: String,
}

impl Default for CloudflareCdnPullAdapter {
    fn default() -> Self {
        Self {
            client: reqwest::Client::new(),
            endpoint: CLOUDFLARE_GRAPHQL_URL.to_owned(),
        }
    }
}

impl CloudflareCdnPullAdapter {
    pub fn with_client(client: reqwest::Client, endpoint: impl Into<String>) -> Self {
        Self {
            client,
            endpoint: endpoint.into(),
        }
    }
}

#[async_trait]
impl CdnUsagePullPort for CloudflareCdnPullAdapter {
    async fn pull(
        &self,
        target: &CdnPullTarget,
        window: &PullWindow,
    ) -> DeployServiceResult<Vec<UsageEventIngestItem>> {
        window.span_seconds().ok_or_else(invalid_window)?;
        let zone_id = target
            .provider_domain_ref
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| {
                DeployServiceError::validation(
                    "cloudflare cdn pull requires provider_domain_ref (zone id)",
                )
            })?;
        let body = cdn_usage_request(zone_id, &target.hostname, &window.start, &window.end);
        let response = self
            .client
            .post(&self.endpoint)
            .bearer_auth(&target.credential.secret_access_key)
            .json(&body)
            .timeout(std::time::Duration::from_secs(30))
            .send()
            .await
            .map_err(|error| provider_error(format!("request failed: {error}")))?;
        let status = response.status();
        let text = response
            .text()
            .await
            .map_err(|error| provider_error(format!("body read failed: {error}")))?;
        let parsed: Value = serde_json::from_str(&text)
            .map_err(|error| provider_error(format!("invalid JSON (status {status}): {error}")))?;
        if let Some(error) = graphql_error_message(&parsed) {
            return Err(provider_error(error));
        }
        if !status.is_success() {
            return Err(provider_error(format!("unexpected status {status}")));
        }
        let groups = parse_cdn_usage_groups(&parsed);
        let mut items = Vec::new();
        for group in groups {
            let timeslot = group.timeslot;
            let egress = group.egress_bytes;
            let requests = group.requests;
            let cache_hit = group.cache_hit_bytes;
            for (dimension, unit, quantity) in [
                (USAGE_DIMENSION_CDN_EGRESS_BYTES, "BYTE", egress),
                (USAGE_DIMENSION_CDN_REQUESTS, "REQUEST", requests),
                (USAGE_DIMENSION_CDN_CACHE_HIT_BYTES, "BYTE", cache_hit),
            ] {
                if quantity <= 0 && dimension != USAGE_DIMENSION_CDN_REQUESTS {
                    // Zero-egress slices carry no fact: a hostname that
                    // Cloudflare has not seen yet reports nothing, and the
                    // pull ledger distinguishes that from a failed pull.
                    continue;
                }
                items.push(fact(
                    target,
                    &timeslot,
                    dimension,
                    quantity,
                    unit,
                    dedup_key(&target.cdn_provider, &timeslot, &target.hostname, dimension),
                ));
            }
        }
        Ok(items)
    }
}

fn provider_error(detail: String) -> DeployServiceError {
    DeployServiceError::Internal(format!("cloudflare cdn graphql failed: {detail}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_names_hostname_filter_and_cache_dimension() {
        let window = PullWindow::new("2026-11-26T00:00:00Z", "2026-11-26T01:00:00Z");
        let body = cdn_usage_request("zone123", "cdn.example.com", &window.start, &window.end);
        let query = body["query"].as_str().expect("query");
        assert!(query.contains("httpRequestsAdaptiveGroups"), "{query}");
        assert!(query.contains("clientRequestHTTPHost: $host"), "{query}");
        assert!(query.contains("edgeResponseBytes"), "{query}");
        assert!(query.contains("cacheStatus"), "{query}");
        assert_eq!(body["variables"]["zoneTag"], serde_json::json!("zone123"));
    }

    #[test]
    fn parse_groups_aggregates_by_timeslot_and_hit() {
        let root: Value = serde_json::json!({
            "data": {"viewer": {"zones": [{"httpRequestsAdaptiveGroups": [
                {"count": 10, "dimensions": {"datetime": "2026-11-26T00:00:00Z", "cacheStatus": "hit"}, "sum": {"edgeResponseBytes": 1000}},
                {"count": 5, "dimensions": {"datetime": "2026-11-26T00:00:00Z", "cacheStatus": "miss"}, "sum": {"edgeResponseBytes": 500}},
                {"count": 2, "dimensions": {"datetime": "2026-11-26T01:00:00Z", "cacheStatus": "miss"}, "sum": {"edgeResponseBytes": 250}}
            ]}]}}
        });
        let groups = parse_cdn_usage_groups(&root);
        assert_eq!(
            groups
                .iter()
                .map(|group| (
                    group.timeslot.as_str(),
                    group.egress_bytes,
                    group.requests,
                    group.cache_hit_bytes
                ))
                .collect::<Vec<_>>(),
            [
                ("2026-11-26T00:00:00Z", 1500, 15, 1000),
                ("2026-11-26T01:00:00Z", 250, 2, 0)
            ]
        );
    }
}
