//! Tencent Cloud CDN statistics adapter (cdn 2018-06-06, TC3-HMAC-SHA256).
//!
//! Access metrics come from `DescribeCdnData`, origin metrics from
//! `DescribeOriginData`. Each call carries exactly one `Metric`, and `Area`
//! defaults to mainland — so a complete pull is
//! (flux, request, hitFlux, origin-flux) × (mainland, overseas) = 8 calls,
//! merged per time slice. Ingress (`fluxIn`) is ECDN-only and therefore
//! never emitted for standard CDN domains.

use std::collections::BTreeMap;

use async_trait::async_trait;
use serde_json::{json, Value};

use sdkwork_deploy_contract::{
    usage::{
        USAGE_DIMENSION_CDN_CACHE_HIT_BYTES, USAGE_DIMENSION_CDN_EGRESS_BYTES,
        USAGE_DIMENSION_CDN_ORIGIN_BYTES, USAGE_DIMENSION_CDN_REQUESTS,
    },
    DeployServiceError, DeployServiceResult, UsageEventIngestItem,
};

use crate::signing::{hmac_sha256, sha256_hex};
use crate::{dedup_key, fact, invalid_window, CdnPullTarget, CdnUsagePullPort, PullWindow};

const HOST: &str = "cdn.tencentcloudapi.com";
const SERVICE: &str = "cdn";
const VERSION: &str = "2018-06-06";
const ACTION_ACCESS: &str = "DescribeCdnData";
const ACTION_ORIGIN: &str = "DescribeOriginData";

#[derive(Clone)]
pub struct TencentCdnPullAdapter {
    client: reqwest::Client,
    base_url: String,
}

impl Default for TencentCdnPullAdapter {
    fn default() -> Self {
        Self {
            client: reqwest::Client::new(),
            base_url: format!("https://{HOST}/"),
        }
    }
}

impl TencentCdnPullAdapter {
    pub fn with_client(client: reqwest::Client, base_url: impl Into<String>) -> Self {
        Self {
            client,
            base_url: base_url.into(),
        }
    }

    async fn call_metric(
        &self,
        target: &CdnPullTarget,
        action: &str,
        metric: &str,
        area: &str,
        window: &PullWindow,
        interval: &str,
    ) -> DeployServiceResult<Vec<(String, i64)>> {
        let payload = json!({
            "StartTime": format_tencent_time(&window.start)?,
            "EndTime": format_tencent_time(&window.end)?,
            "Metric": metric,
            "Domains": [target.hostname],
            "Interval": interval,
            "Detail": true,
            "Area": area,
            "TimeZone": "UTC+00:00",
        });
        let payload_text = payload.to_string();
        let timestamp = chrono::Utc::now().timestamp();
        let headers = tc3_headers(
            &target.credential.access_key_id,
            &target.credential.secret_access_key,
            action,
            &payload_text,
            timestamp,
        );
        let mut request = self
            .client
            .post(&self.base_url)
            .header("Content-Type", "application/json; charset=utf-8")
            .header("X-TC-Action", action)
            .header("X-TC-Version", VERSION)
            .header("X-TC-Timestamp", timestamp.to_string())
            .timeout(std::time::Duration::from_secs(30));
        for (name, value) in headers {
            request = request.header(name, value);
        }
        let response = request
            .body(payload_text)
            .send()
            .await
            .map_err(|error| provider_error(action, format!("request failed: {error}")))?;
        let status = response.status();
        let text = response
            .text()
            .await
            .map_err(|error| provider_error(action, format!("body read failed: {error}")))?;
        let parsed: Value = serde_json::from_str(&text).map_err(|error| {
            provider_error(action, format!("invalid JSON (status {status}): {error}"))
        })?;
        let envelope = parsed.get("Response").cloned().unwrap_or(Value::Null);
        if let Some(error) = envelope.get("Error") {
            let code = error
                .get("Code")
                .and_then(Value::as_str)
                .unwrap_or("Unknown");
            let message = error
                .get("Message")
                .and_then(Value::as_str)
                .unwrap_or("no message");
            return Err(provider_error(action, format!("{code}: {message}")));
        }
        if !status.is_success() {
            return Err(provider_error(
                action,
                format!("unexpected status {status}"),
            ));
        }
        Ok(parse_detail_data(&envelope, &target.hostname))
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
        // (action, metric, dimension, unit)
        let plan: [(&str, &str, &str, &str); 4] = [
            (
                ACTION_ACCESS,
                "flux",
                USAGE_DIMENSION_CDN_EGRESS_BYTES,
                "BYTE",
            ),
            (
                ACTION_ACCESS,
                "request",
                USAGE_DIMENSION_CDN_REQUESTS,
                "REQUEST",
            ),
            (
                ACTION_ACCESS,
                "hitFlux",
                USAGE_DIMENSION_CDN_CACHE_HIT_BYTES,
                "BYTE",
            ),
            (
                ACTION_ORIGIN,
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
                for (time, value) in self
                    .call_metric(target, action, metric, area, window, interval)
                    .await?
                {
                    *by_time.entry(time).or_insert(0) += value;
                }
            }
            for (time, quantity) in by_time {
                let period_start = tencent_time_to_rfc3339(&time);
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

/// Interval by window span, within Tencent's documented couplings
/// (`5min` ≤31 d, `hour` ≤31 d, `day` >31 d; `min` ≤24 h is intentionally
/// not used — 5-minute slices are the finest billing-safe grain here).
pub(crate) fn interval_for_span(span_seconds: i64) -> &'static str {
    const DAY: i64 = 86_400;
    if span_seconds <= DAY {
        "5min"
    } else if span_seconds <= 31 * DAY {
        "hour"
    } else {
        "day"
    }
}

/// RFC 3339 → Tencent `yyyy-MM-dd HH:mm:ss` (UTC; paired with
/// `TimeZone=UTC+00:00` in the payload so the vendor does not reinterpret
/// the wall clock in UTC+8).
pub(crate) fn format_tencent_time(rfc3339: &str) -> DeployServiceResult<String> {
    let parsed = chrono::DateTime::parse_from_rfc3339(rfc3339).map_err(|_| invalid_window())?;
    Ok(parsed
        .with_timezone(&chrono::Utc)
        .format("%Y-%m-%d %H:%M:%S")
        .to_string())
}

/// Tencent `yyyy-MM-dd HH:mm:ss` (UTC, per our `TimeZone` pin) → RFC 3339.
pub(crate) fn tencent_time_to_rfc3339(value: &str) -> String {
    match chrono::NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S") {
        Ok(parsed) => parsed
            .and_utc()
            .to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        Err(_) => value.to_owned(),
    }
}

/// Parses `Response.Data[].CdnData[].DetailData[]` for one domain resource.
/// Rows for other resources or malformed rows are skipped.
pub(crate) fn parse_detail_data(envelope: &Value, hostname: &str) -> Vec<(String, i64)> {
    let Some(resources) = envelope.get("Data").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for resource in resources {
        if resource.get("Resource").and_then(Value::as_str) != Some(hostname) {
            continue;
        }
        let Some(groups) = resource.get("CdnData").and_then(Value::as_array) else {
            continue;
        };
        for group in groups {
            let Some(points) = group.get("DetailData").and_then(Value::as_array) else {
                continue;
            };
            for point in points {
                let (Some(time), Some(value)) = (
                    point.get("Time").and_then(Value::as_str),
                    point.get("Value").and_then(Value::as_i64),
                ) else {
                    continue;
                };
                if value >= 0 {
                    out.push((time.to_owned(), value));
                }
            }
        }
    }
    out
}

/// TC3-HMAC-SHA256 authorization headers for one JSON payload.
/// `timestamp` is injected so the signature is testable against a
/// known-answer vector.
pub(crate) fn tc3_headers(
    secret_id: &str,
    secret_key: &str,
    action: &str,
    payload: &str,
    timestamp: i64,
) -> Vec<(String, String)> {
    let date = chrono::DateTime::from_timestamp(timestamp, 0)
        .map(|moment| moment.format("%Y-%m-%d").to_string())
        .unwrap_or_default();
    let scope = format!("{date}/{SERVICE}/tc3_request");
    let canonical_headers = format!("content-type:application/json; charset=utf-8\nhost:{HOST}\n");
    let signed_headers = "content-type;host";
    let canonical_request = format!(
        "POST\n/\n\n{canonical_headers}\n{signed_headers}\n{}",
        sha256_hex(payload.as_bytes())
    );
    let string_to_sign = format!(
        "TC3-HMAC-SHA256\n{timestamp}\n{scope}\n{}",
        sha256_hex(canonical_request.as_bytes())
    );
    let k_date = hmac_sha256(format!("TC3{secret_key}").as_bytes(), date.as_bytes());
    let k_service = hmac_sha256(&k_date, SERVICE.as_bytes());
    let k_signing = hmac_sha256(&k_service, b"tc3_request");
    let signature = hmac_sha256(&k_signing, string_to_sign.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    vec![
        (
            "Authorization".to_owned(),
            format!(
                "TC3-HMAC-SHA256 Credential={secret_id}/{scope}, SignedHeaders={signed_headers}, Signature={signature}"
            ),
        ),
        ("Host".to_owned(), HOST.to_owned()),
        ("X-TC-Action".to_owned(), action.to_owned()),
        ("X-TC-Version".to_owned(), VERSION.to_owned()),
        ("X-TC-Timestamp".to_owned(), timestamp.to_string()),
    ]
}

fn provider_error(action: &str, detail: String) -> DeployServiceError {
    DeployServiceError::Internal(format!("tencent cdn {action} failed: {detail}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interval_choice_matches_documented_couplings() {
        assert_eq!(interval_for_span(86_400), "5min");
        assert_eq!(interval_for_span(86_401), "hour");
        assert_eq!(interval_for_span(31 * 86_400), "hour");
        assert_eq!(interval_for_span(31 * 86_400 + 1), "day");
    }

    #[test]
    fn time_conversion_round_trips_in_utc() {
        assert_eq!(
            format_tencent_time("2026-11-26T01:00:00Z").expect("format"),
            "2026-11-26 01:00:00"
        );
        assert_eq!(
            tencent_time_to_rfc3339("2026-11-26 01:00:00"),
            "2026-11-26T01:00:00Z"
        );
    }

    /// Known-answer (computed independently with Python hmac/hashlib):
    /// secret AKIDEXAMPLE/TestSecretKey, payload as in the KAT script,
    /// timestamp 2026-11-26T02:00:00Z (unix seconds in the string-to-sign,
    /// per the TC3 spec).
    #[test]
    fn tc3_signature_matches_known_answer() {
        let payload = "{\"Domains\":[\"cdn.example.com\"],\"EndTime\":\"2026-11-26 01:00:00\",\"Interval\":\"5min\",\"Metric\":\"flux\",\"StartTime\":\"2026-11-26 00:00:00\"}";
        let timestamp = chrono::DateTime::parse_from_rfc3339("2026-11-26T02:00:00Z")
            .expect("timestamp")
            .timestamp();
        let headers = tc3_headers(
            "AKIDEXAMPLE",
            "TestSecretKey",
            ACTION_ACCESS,
            payload,
            timestamp,
        );
        let authorization = headers
            .iter()
            .find(|(name, _)| name == "Authorization")
            .map(|(_, value)| value.as_str())
            .unwrap_or_default();
        assert_eq!(
            authorization,
            "TC3-HMAC-SHA256 Credential=AKIDEXAMPLE/2026-11-26/cdn/tc3_request, SignedHeaders=content-type;host, Signature=8d07c97633c1b745a7c73c8ec7bf035224e4814030483ca0d6f022ecd667865f"
        );
    }

    #[test]
    fn parse_detail_data_reads_matching_resource_only() {
        let envelope: Value = serde_json::json!({
            "Data": [
                {"Resource": "other.example.com", "CdnData": [{"DetailData": [{"Time": "2026-11-26 00:00:00", "Value": 1}]}]},
                {"Resource": "cdn.example.com", "CdnData": [{"Metric": "flux", "DetailData": [
                    {"Time": "2026-11-26 00:00:00", "Value": 10},
                    {"Time": "2026-11-26 00:05:00", "Value": 20}
                ]}]}
            ]
        });
        assert_eq!(
            parse_detail_data(&envelope, "cdn.example.com"),
            [
                ("2026-11-26 00:00:00".to_owned(), 10),
                ("2026-11-26 00:05:00".to_owned(), 20)
            ]
        );
    }
}
