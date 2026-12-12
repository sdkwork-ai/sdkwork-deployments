# REVIEW-20261212 CDN Provider Statistics API Regression Check

Status: complete
Owner: SDKWork Deploy maintainers
Related: REQ-2026-0003, ADR-20261212, TECH-app-resource-usage-metering §2,
PLAN-2026-0005 (phase 7 pull workers)

## Question

Do Aliyun CDN, Tencent CDN, and Cloudflare each *fully* support API calls that
return the traffic records our canonical dimensions need (`cdn.requests`,
`cdn.egress_bytes`, `cdn.ingress_bytes`, `cdn.origin_bytes`,
`cdn.cache_hit_bytes`), per accelerated subdomain?

## Method

Verified against official API references (no live credentials exist in this
workspace, so no call was executed; every statement below is doc-backed):

- Aliyun: `DescribeDomainTrafficData`, `DescribeDomainUsageData`,
  `DescribeDomainSrcTrafficData`, `DescribeDomainHitRateData` (Cdn 2018-05-10).
- Tencent: `DescribeCdnData`, `DescribeOriginData` (cdn 2018-06-06).
- Cloudflare: GraphQL Analytics datasets/limits/migration guides
  (`httpRequests1mGroups`, `httpRequestsAdaptiveGroups`).

## Verdict matrix

✓ native metric · △ partial/derived/sampled · ✗ no API

| Canonical dimension | Aliyun CDN | Tencent CDN | Cloudflare |
| --- | --- | --- | --- |
| `cdn.requests` | ✓ `DescribeDomainUsageData` `Field=acc` | ✓ `DescribeCdnData` `Metric=request` | ✓ `requests` / adaptive `count` |
| `cdn.egress_bytes` | ✓ `DescribeDomainTrafficData.Value` (monitoring) or `DescribeDomainUsageData Field=traf` (billing, Area-split) | ✓ `DescribeCdnData Metric=flux` | ✓ `bytes` (1mGroups) / `edgeResponseBytes` (adaptive) |
| `cdn.ingress_bytes` | ✗ no upstream-traffic API | ✗ `fluxIn` is **ecdn-only**; standard CDN has no ingress metric | △ `edgeRequestBytes` exists only on sampled `httpRequestsAdaptiveGroups` |
| `cdn.origin_bytes` | ✓ `DescribeDomainSrcTrafficData` | ✓ `DescribeOriginData Metric=flux` | ✗ no `originResponseBytes` in GraphQL groups (deprecated in log datasets too; Logpush-only) |
| `cdn.cache_hit_bytes` | △ only hit **rate %** (`DescribeDomainHitRateData`); bytes would be derived from a rounded percentage | ✓ `DescribeCdnData Metric=hitFlux` | ✓ `cachedBytes` (1mGroups, plan-gated retention) / adaptive `cacheStatus=hit` filter |

**No provider covers all five dimensions natively.** That is exactly what the
canonical model was designed for (absent metric ⇒ absent fact), but three
statements in the original TECH §2 matrix were wrong and are corrected there:

1. Tencent's API is `DescribeCdnData`, not `DescribeDomainTrafficData`;
   egress is `Metric=flux` (`fluxOut` is ecdn-only, like `fluxIn`).
2. Aliyun ingress does not exist as "traffic in series"; and Aliyun requests
   come from the *usage* API (`Field=acc`), not the monitoring traffic API.
3. Cloudflare has no `originResponseBytes` GraphQL field; origin bytes are
   Logpush-only and therefore out of scope for the pull adapters.

## Adapter-facing constraints discovered

- **Aliyun**: one `Field` per `DescribeDomainUsageData` call and 10 req/s;
  `traf` needs per-Area queries summed (CN/OverSeas/…), `acc` only with
  `Area=all`; monitoring `DescribeDomainTrafficData.Value` is already the
  all-area total. Span/interval coupling: 5 min → ≤3 d span (15 min delay),
  1 h → ≤31 d (3–4 h delay), 1 d → ≤366 d.
- **Tencent**: one `Metric` per `DescribeCdnData`/`DescribeOriginData` call
  (20 req/s) ⇒ a full pull is 4 calls/domain/window (flux, request, hitFlux,
  origin flux). Intervals: `min` ≤24 h (mainland only), `5min`/`hour` ≤31 d,
  `day` >31 d; span ≤90 d. `Area` defaults to mainland — overseas pulls are a
  **separate call** that must be summed, or overseas traffic silently vanishes.
- **Cloudflare**: one GraphQL query can fetch every metric for a zone+window
  (cheapest adapter), but per-hostname slicing needs
  `httpRequestsAdaptiveGroups` + `clientRequestHTTPHost` dimension/filter.
  Adaptive datasets are **sampled** (scaled estimates) and retain ≥31 d on all
  plans; `httpRequests1mGroups` (with `cachedBytes`) has per-plan retention.
  User quota: 300 queries / 5 min. Zone-scoped pulls ≤10 zones/request.

## Impact on the pull-worker design (PLAN phase 7)

1. Canonical dimensions stay as-is; providers emit subsets. Console coverage
   must be read from pull runs per (domain, dimension), which the ledger
   already supports via `facts_ingested` + dimension presence.
2. Aliyun `cdn.cache_hit_bytes`: **omit by default**. Deriving bytes from a
   one-decimal hit-rate percentage would fabricate billing-grade numbers; if
   product later wants it, it must be a separate, clearly-labelled derived
   dimension — never mixed into `cdn.cache_hit_bytes`.
3. Cloudflare ingress/origin stay absent (adaptive-sampled ingress is not
   billing truth; origin needs Logpush). Documented, not silently zeroed.
4. Tencent/Aliyun pulls must query both service areas where applicable
   (Tencent `Area=mainland|overseas`; Aliyun billing `Area` split when using
   `DescribeDomainUsageData traf`).
