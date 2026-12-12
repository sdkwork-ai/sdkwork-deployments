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
//! Ingress (client → edge) has no Aliyun API at all.

use std::collections::BTreeMap;

use async_trait::async_trait;
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde_json::Value;

use sdkwork_deploy_contract::{
    usage::{
        USAGE_DIMENSION_CDN_EGRESS_BYTES, USAGE_DIMENSION_CDN_ORIGIN_BYTES,
        USAGE_DIMENSION_CDN_REQUESTS,
    },
    DeployServiceError, DeployServiceResult, UsageEventIngestItem,
};

use crate::signing::hmac_sha1;
use crate::{dedup_key, fact, invalid_window, CdnPullTarget, CdnUsagePullPort, PullWindow};

const ACTION_TRAFFIC: &str = "DescribeDomainTrafficData";
const ACTION_USAGE: &str = "DescribeDomainUsageData";
const ACTION_SRC_TRAFFIC: &str = "DescribeDomainSrcTrafficData";
const API_VERSION: &str = "2018-05-10";

#[derive(Clone)]
pub struct AliyunCdnPullAdapter {
    client: reqwest::Client,
    base_url: String,
}

impl Default for AliyunCdnPullAdapter {
    fn default() -> Self {
        Self {
            client: reqwest::Client::new(),
            base_url: "https://cdn.aliyuncs.com/".to_owned(),
        }
    }
}

impl AliyunCdnPullAdapter {
    pub fn with_client(client: reqwest::Client, base_url: impl Into<String>) -> Self {
        Self {
            client,
            base_url: base_url.into(),
        }
    }

    async fn call(
        &self,
        target: &CdnPullTarget,
        action: &str,
        extra: &[(String, String)],
        window: &PullWindow,
        interval: &str,
    ) -> DeployServiceResult<Value> {
        let timestamp = chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
        let nonce = format!(
            "{}-{}",
            target.cdn_domain_uuid,
            chrono::Utc::now().timestamp_millis()
        );
        let mut params: Vec<(String, String)> = vec![
            ("Action".to_owned(), action.to_owned()),
            ("Version".to_owned(), API_VERSION.to_owned()),
            ("Format".to_owned(), "JSON".to_owned()),
            (
                "AccessKeyId".to_owned(),
                target.credential.access_key_id.clone(),
            ),
            ("SignatureMethod".to_owned(), "HMAC-SHA1".to_owned()),
            ("SignatureVersion".to_owned(), "1.0".to_owned()),
            ("SignatureNonce".to_owned(), nonce),
            ("Timestamp".to_owned(), timestamp),
            ("DomainName".to_owned(), target.hostname.clone()),
            ("StartTime".to_owned(), window.start.clone()),
            ("EndTime".to_owned(), window.end.clone()),
            ("Interval".to_owned(), interval.to_owned()),
        ];
        params.extend(extra.iter().cloned());
        let (url, _) = signed_url(
            &self.base_url,
            &target.credential.secret_access_key,
            &params,
        );
        let response = self
            .client
            .get(&url)
            .timeout(std::time::Duration::from_secs(30))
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
        if !status.is_success() || parsed.get("Code").is_some() {
            let code = parsed
                .get("Code")
                .and_then(Value::as_str)
                .unwrap_or("Unknown");
            let message = parsed
                .get("Message")
                .and_then(Value::as_str)
                .unwrap_or("no message");
            return Err(provider_error(
                action,
                format!("{code}: {message} (status {status})"),
            ));
        }
        Ok(parsed)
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
        let mut items = Vec::new();

        let traffic = self
            .call(target, ACTION_TRAFFIC, &[], window, interval)
            .await?;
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

        let usage_extra = vec![
            ("Field".to_owned(), "acc".to_owned()),
            ("Area".to_owned(), "all".to_owned()),
        ];
        let usage = self
            .call(target, ACTION_USAGE, &usage_extra, window, interval)
            .await?;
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

        let src = self
            .call(target, ACTION_SRC_TRAFFIC, &[], window, interval)
            .await?;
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

/// Interval (seconds, as Aliyun spells it) for a window span: the finest
/// granularity whose maximum single-query span covers the window
/// (300 s → 3 d, 3600 s → 31 d, 86400 s → 366 d).
pub(crate) fn interval_for_span(span_seconds: i64) -> &'static str {
    const DAY: i64 = 86_400;
    if span_seconds <= 3 * DAY {
        "300"
    } else if span_seconds <= 31 * DAY {
        "3600"
    } else {
        "86400"
    }
}

/// Aliyun RPC percent-encoding: unreserved `[A-Za-z0-9-_.~]` pass through,
/// everything else becomes uppercase `%XX` (space → `%20`, never `+`).
pub(crate) fn percent_encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// Builds the signed GET URL and returns it with the string-to-sign (the
/// latter so tests can pin canonicalization without a network).
pub(crate) fn signed_url(
    base_url: &str,
    secret: &str,
    params: &[(String, String)],
) -> (String, String) {
    let canonical = canonical_query(params);
    let string_to_sign = format!("GET&%2F&{}", percent_encode(&canonical));
    let signature = BASE64.encode(hmac_sha1(
        format!("{secret}&").as_bytes(),
        string_to_sign.as_bytes(),
    ));
    let separator = if base_url.contains('?') { "&" } else { "?" };
    (
        format!(
            "{base_url}{separator}{canonical}&Signature={}",
            percent_encode(&signature)
        ),
        string_to_sign,
    )
}

fn canonical_query(params: &[(String, String)]) -> String {
    let sorted: BTreeMap<&str, &str> = params
        .iter()
        .filter(|(key, _)| key != "Signature")
        .map(|(key, value)| (key.as_str(), value.as_str()))
        .collect();
    sorted
        .iter()
        .map(|(key, value)| format!("{}={}", percent_encode(key), percent_encode(value)))
        .collect::<Vec<_>>()
        .join("&")
}

/// Parses a `*PerInterval.DataModule[]` series of `{TimeStamp, Value}` string
/// pairs. Malformed rows are skipped rather than failing the whole pull —
/// one bad slice must not discard the window (the ledger records coverage).
pub(crate) fn parse_series(root: &Value, interval_key: &str) -> Vec<(String, i64)> {
    let Some(modules) = root
        .get(interval_key)
        .and_then(|interval| interval.get("DataModule"))
        .and_then(Value::as_array)
    else {
        return Vec::new();
    };
    modules
        .iter()
        .filter_map(|module| {
            let ts = module.get("TimeStamp")?.as_str()?.to_owned();
            let raw = module.get("Value")?.as_str()?;
            let value: i64 = raw.trim().parse().ok()?;
            (value >= 0).then_some((ts, value))
        })
        .collect()
}

fn provider_error(action: &str, detail: String) -> DeployServiceError {
    DeployServiceError::Internal(format!("aliyun cdn {action} failed: {detail}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interval_choice_matches_documented_spans() {
        assert_eq!(interval_for_span(3 * 86_400), "300");
        assert_eq!(interval_for_span(3 * 86_400 + 1), "3600");
        assert_eq!(interval_for_span(31 * 86_400), "3600");
        assert_eq!(interval_for_span(31 * 86_400 + 1), "86400");
    }

    #[test]
    fn percent_encoding_follows_aliyun_rules() {
        assert_eq!(percent_encode("a b:c/d~e_f-1.2"), "a%20b%3Ac%2Fd~e_f-1.2");
    }

    /// Known-answer: the canonical string and signature for the fixed input
    /// set were computed independently (Python hmac/hashlib) — this pins both
    /// sorting/encoding and the HMAC-SHA1 wiring.
    #[test]
    fn signed_url_matches_known_answer() {
        let params: Vec<(String, String)> = [
            ("Version", "2018-05-10"),
            ("Action", "DescribeDomainTrafficData"),
            ("DomainName", "cdn.example.com"),
            ("StartTime", "2026-11-26T00:00:00Z"),
            ("EndTime", "2026-11-26T01:00:00Z"),
            ("Interval", "300"),
            ("Format", "JSON"),
            ("AccessKeyId", "testid"),
            ("SignatureMethod", "HMAC-SHA1"),
            ("SignatureVersion", "1.0"),
            ("SignatureNonce", "fixednonce123"),
            ("Timestamp", "2026-11-26T02:00:00Z"),
        ]
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
        let (url, string_to_sign) = signed_url("https://cdn.aliyuncs.com/", "testsecret", &params);
        assert_eq!(
            string_to_sign,
            "GET&%2F&AccessKeyId%3Dtestid%26Action%3DDescribeDomainTrafficData%26DomainName%3Dcdn.example.com%26EndTime%3D2026-11-26T01%253A00%253A00Z%26Format%3DJSON%26Interval%3D300%26SignatureMethod%3DHMAC-SHA1%26SignatureNonce%3Dfixednonce123%26SignatureVersion%3D1.0%26StartTime%3D2026-11-26T00%253A00%253A00Z%26Timestamp%3D2026-11-26T02%253A00%253A00Z%26Version%3D2018-05-10"
        );
        assert!(
            url.contains("&Signature=cugLFdZSEgWH4iFYj2lUQycQKNw%3D"),
            "unexpected url: {url}"
        );
    }

    #[test]
    fn parse_series_reads_modules_and_skips_bad_rows() {
        let root: Value = serde_json::json!({
            "TrafficDataPerInterval": {"DataModule": [
                {"TimeStamp": "2026-11-26T00:00:00Z", "Value": "423304182"},
                {"TimeStamp": "2026-11-26T00:05:00Z", "Value": "-1"},
                {"TimeStamp": "2026-11-26T00:10:00Z", "Value": "oops"}
            ]}
        });
        assert_eq!(
            parse_series(&root, "TrafficDataPerInterval"),
            [("2026-11-26T00:00:00Z".to_owned(), 423_304_182)]
        );
    }
}
