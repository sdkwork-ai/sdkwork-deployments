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
use serde_json::{json, Value};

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
            endpoint: "https://api.cloudflare.com/client/v4/graphql".to_owned(),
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
        let query = build_hostname_query(zone_id, &target.hostname, window);
        let body = json!({
            "query": query,
            "variables": {
                "zoneTag": zone_id,
                "start": window.start,
                "end": window.end,
                "host": target.hostname,
            }
        });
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
        if let Some(errors) = parsed.get("errors").and_then(Value::as_array) {
            let first = errors
                .first()
                .and_then(|error| error.get("message"))
                .and_then(Value::as_str)
                .unwrap_or("unknown graphql error");
            return Err(provider_error(first.to_owned()));
        }
        if !status.is_success() {
            return Err(provider_error(format!("unexpected status {status}")));
        }
        let groups = parse_groups(&parsed);
        let mut items = Vec::new();
        for (timeslot, egress, requests, cache_hit) in groups {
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

/// The per-hostname timeseries query. Variables keep host/zone/window out of
/// the document text; the filter keys follow the documented
/// `datetime_geq`/`datetime_lt`/`clientRequestHTTPHost` spellings.
pub(crate) fn build_hostname_query(zone_id: &str, hostname: &str, window: &PullWindow) -> String {
    let _ = (zone_id, hostname, window);
    "query PullCdnUsage($zoneTag: string, $start: Time, $end: Time, $host: string) {\n\
     viewer {\n\
     zones(filter: { zoneTag: $zoneTag }) {\n\
     httpRequestsAdaptiveGroups(\n\
     filter: { datetime_geq: $start, datetime_lt: $end, clientRequestHTTPHost: $host },\n\
     limit: 10000\n\
     ) {\n\
     count\n\
     dimensions { datetime cacheStatus }\n\
     sum { edgeResponseBytes }\n\
     }\n\
     }\n\
     }\n\
     }"
    .to_owned()
}

/// Aggregates adaptive groups into per-timeslot (egress, requests,
/// cache-hit bytes). Malformed rows are skipped; `cacheStatus=hit` rows sum
/// into cache-hit bytes.
pub(crate) fn parse_groups(root: &Value) -> Vec<(String, i64, i64, i64)> {
    let Some(groups) = root
        .pointer("/data/viewer/zones/0/httpRequestsAdaptiveGroups")
        .and_then(Value::as_array)
    else {
        return Vec::new();
    };
    let mut by_time: std::collections::BTreeMap<String, (i64, i64, i64)> =
        std::collections::BTreeMap::new();
    for group in groups {
        let Some(timeslot) = group
            .pointer("/dimensions/datetime")
            .and_then(Value::as_str)
        else {
            continue;
        };
        let egress = group
            .pointer("/sum/edgeResponseBytes")
            .and_then(Value::as_i64)
            .unwrap_or(0);
        let requests = group.get("count").and_then(Value::as_i64).unwrap_or(0);
        let is_hit = group
            .pointer("/dimensions/cacheStatus")
            .and_then(Value::as_str)
            == Some("hit");
        let entry = by_time.entry(timeslot.to_owned()).or_insert((0, 0, 0));
        entry.0 += egress.max(0);
        entry.1 += requests.max(0);
        if is_hit {
            entry.2 += egress.max(0);
        }
    }
    by_time
        .into_iter()
        .map(|(timeslot, (egress, requests, cache_hit))| (timeslot, egress, requests, cache_hit))
        .collect()
}

fn provider_error(detail: String) -> DeployServiceError {
    DeployServiceError::Internal(format!("cloudflare cdn graphql failed: {detail}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_names_hostname_filter_and_cache_dimension() {
        let window = PullWindow::new("2026-11-26T00:00:00Z", "2026-11-26T01:00:00Z");
        let query = build_hostname_query("zone123", "cdn.example.com", &window);
        assert!(query.contains("httpRequestsAdaptiveGroups"), "{query}");
        assert!(query.contains("clientRequestHTTPHost: $host"), "{query}");
        assert!(query.contains("edgeResponseBytes"), "{query}");
        assert!(query.contains("cacheStatus"), "{query}");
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
        assert_eq!(
            parse_groups(&root),
            [
                ("2026-11-26T00:00:00Z".to_owned(), 1500, 15, 1000),
                ("2026-11-26T01:00:00Z".to_owned(), 250, 2, 0)
            ]
        );
    }
}
