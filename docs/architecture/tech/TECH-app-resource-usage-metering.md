# SDKWork App Resource Usage Metering — Storage, Origin Traffic, CDN Traffic

Status: active (implementation in progress per PLAN-2026-0005)
Owner: SDKWork Deploy maintainers (Deploy) / SDKWork Drive maintainers (Drive storage plane)
Updated: 2026-12-12
Requirement: REQ-2026-0003
Decisions: ADR-20261212-app-resource-usage-and-cdn-metering
Specs: DATABASE_SPEC.md, DATABASE_FRAMEWORK_SPEC.md, DRIVE_SPEC.md, API_SPEC.md,
SECURITY_SPEC.md, PRIVACY_SPEC.md, OBSERVABILITY_SPEC.md

## 1. The three planes, one ledger

Every deployment application (`deploy_app`) consumes three metered planes. They share one
append-only fact table and one daily rebuild; they differ in *who produces the fact* and in
whether the quantity is a **flow** (summable over time) or a **gauge** (a level at an
instant, never summed).

| Plane | Producer | Fact shape | Dimensions | Summable? |
| --- | --- | --- | --- | --- |
| Origin traffic | Web Server nodes (existing) | `deploy_usage_event` | `traffic.requests`, `traffic.ingress_bytes`, `traffic.egress_bytes` | yes |
| CDN traffic | provider pull workers (this design) | `deploy_usage_event` | `cdn.requests`, `cdn.egress_bytes`, `cdn.ingress_bytes`, `cdn.origin_bytes`, `cdn.cache_hit_bytes` | yes |
| Control-plane service | Deploy service layer (existing) | `deploy_usage_event` | `build_minutes`, `package_storage_bytes`, `deployment_count` | yes (each is an event count/amount) |
| Resident storage | Drive authoritative query → Deploy snapshot | `deploy_app_storage_snapshot` | gauge rows per scope/day | **no — latest/day value only** |

`package_storage_bytes` is a registration *flow*. Resident bytes come only from snapshots.
Adding the two is a category error the read model must prevent structurally (separate
table, separate DTO, separate console card).

## 2. CDN provider capability alignment

First tranche: the same three vendor families Deploy already drives for DNS
(`sdkwork-deploy-cloud-account-port::dns_provider`), because the IAM account center already
carries their accounts with a `cdn` capability. What each vendor can actually report differs
in granularity, delay, and metric availability; the adapter contract (§5) normalizes to the
canonical dimensions and reports *absent* metrics as absent rows, never as zero.

Verified against official API references in REVIEW-20261212 (doc-backed; no
live credential call was possible in the workspace). **No provider covers all
five canonical dimensions natively** — adapters emit the subset each vendor
actually reports:

| Capability | Aliyun CDN (`ALIYUN_CDN`) | Tencent CDN (`TENCENT_CDN`) | Cloudflare (`CLOUDFLARE`) |
| --- | --- | --- | --- |
| Statistics API | `DescribeDomainTrafficData` (monitoring traffic) + `DescribeDomainUsageData` (billing traffic/requests) + `DescribeDomainSrcTrafficData` (origin); 300/3600/86400 s intervals coupled to span (5 min → ≤3 d, delay 15 min) | `DescribeCdnData` (access metrics) + `DescribeOriginData` (origin metrics); `min` ≤24 h, `5min`/`hour` ≤31 d, `day` >31 d; span ≤90 d | GraphQL Analytics: `httpRequestsAdaptiveGroups` (all plans, ≥31 d retention, **sampled**) for per-hostname slicing; `httpRequests1mGroups` (plan-gated retention) for exact rollups |
| Domain identity in API | domain name (the CDN hostname); up to 500 domains/call (monitoring) | domain name; ≤30 domains/call, `Detail=true` for per-domain rows | zone tag (UUID) + `clientRequestHTTPHost` dimension/filter (adaptive groups) |
| `provider_domain_ref` stores | accelerated domain name | accelerated domain name | zone id |
| Requests (`cdn.requests`) | ✓ `DescribeDomainUsageData Field=acc` (only with `Area=all`) | ✓ `DescribeCdnData Metric=request` | ✓ `requests` (1mGroups) / `count` (adaptive) |
| Egress bytes (`cdn.egress_bytes`) | ✓ `DescribeDomainTrafficData.Value` all-area total, or `DescribeDomainUsageData Field=traf` summed over Areas | ✓ `Metric=flux` (downstream traffic; `fluxOut` is ecdn-only) | ✓ `bytes` (1mGroups) / `edgeResponseBytes` (adaptive) |
| Ingress bytes (`cdn.ingress_bytes`) | ✗ no upstream API | ✗ `fluxIn` is **ecdn-only**; standard CDN reports none | △ `edgeRequestBytes` on sampled adaptive groups only — not billing truth, omit by default |
| Origin bytes (`cdn.origin_bytes`) | ✓ `DescribeDomainSrcTrafficData` | ✓ `DescribeOriginData Metric=flux` | ✗ no GraphQL field (`originResponseBytes` deprecated; Logpush-only) → **absent** |
| Cache-hit bytes (`cdn.cache_hit_bytes`) | △ only hit-rate % (`DescribeDomainHitRateData`); bytes would be derived from a rounded percentage → **omit by default** | ✓ `Metric=hitFlux` | ✓ `cachedBytes` (1mGroups) / adaptive `cacheStatus=hit` + `edgeResponseBytes` |
| Data delay | 15 min @5 min granularity; 3–24 h at coarser ones | minutes–hours by interval | minutes–hours by plan tier |
| Call shape limits | one `Field` per usage call, 10 req/s | one `Metric` per call ⇒ 4 calls/domain/window, 20 req/s; `Area` defaults mainland — overseas is a separate call to sum | one query can carry all metrics; 300 queries/5 min/user; ≤10 zones/request |
| Credential (IAM account) | AccessKey pair (`access_key_pair`) — same pair as DNS | CAM SecretId/SecretKey (`tencent`/`qcloud` vendor codes) | bearer token (`bearer_token`), zone-analytics read scope |
| DNSPod token usable? | n/a | **No** — DNSPod Token edits DNS only; CDN needs the CAM pair. This is the same split `dns_provider::vendor_codes_for` documents; CDN vendor codes therefore exclude `dnspod`. | n/a |

Adapter rules that follow from the matrix:

- **Windowed pulls, never cumulative counters.** Each pull requests `[window_start,
  window_end)` at the finest interval the vendor returns for that age, then emits one fact
  per (dimension, interval) — or one fact per (dimension, window) when the vendor only
  returns aggregates. Re-pulling a window is safe: deduplication keys (§4) make it a replay.
- **Late/backfilled data is corrected by re-pull + rebuild.** Providers restate recent
  windows. Facts are append-only, but the daily rebuild re-reduces facts, and a restated
  window re-emitted under the same deduplication key is a duplicate — so corrections travel
  as *new* facts in a new pull run with a new source revision, and the rebuild's
  re-open-on-change rule (quantity changed ⇒ `PENDING` again) keeps billing honest. Pull
  workers own choosing restatement windows conservatively (e.g. re-pull trailing 2 days).
- **Absent ≠ zero.** A metric the vendor/plan does not expose produces no fact for that
  dimension. The statistics read model already omits dimensions with no facts; the console
  labels coverage from pull-run presence, not from zero rows.

## 3. Database planning — Deploy (`deploy_` prefix)

Migration `0037_deploy_app_resource_usage_metering` (folded into the consolidated baseline).

### 3.1 `deploy_cdn_domain` — the subdomain mapping authority

| Column | Contract |
| --- | --- |
| `id`, `uuid`, `tenant_id`, `organization_id` | common columns; tenant-leading |
| `app_id` | FK `deploy_app(id)` — the deployment application this CDN subdomain serves |
| `binding_id` | FK `deploy_app_binding(id)`, nullable — the origin binding when the CDN hostname is also an origin hostname |
| `hostname_ascii` | normalized lowercase ASCII CDN hostname (the accelerated domain). The attribution key for every CDN fact of this domain |
| `cdn_provider` | `ALIYUN_CDN` \| `TENCENT_CDN` \| `CLOUDFLARE` (closed set, mirrors the port vocabulary) |
| `provider_account_id` | IAM provider-account reference (shape-checked like `deploy_dns_zone.provider_account_id`); validated `cdn`-capable on write through `DeployCloudAccountPort`; never credential material |
| `provider_domain_ref` | provider-side domain identity (domain name, or Cloudflare zone id); nullable until provisioning is confirmed |
| `cname_target` | CNAME target the hostname must point at, when the provider assigned one |
| `environment` | lifecycle environment of the deployment this domain fronts |
| `status` | `PENDING` \| `ACTIVE` \| `PAUSED` \| `FAILED` \| `ARCHIVED` |
| `verified_at`, `last_sync_at` | activation / last successful pull observations |
| `metadata`, audit, `version`, soft-delete | common columns |

Uniqueness: partial unique `(tenant_id, hostname_ascii, cdn_provider)` where not deleted —
a hostname may legitimately be mid-migration between two providers, and attribution prefers
`ACTIVE` rows (§4). Indexes: `(tenant_id, app_id, status)`,
`(tenant_id, hostname_ascii, status)` for ingest resolution.

### 3.2 `deploy_usage_event` — structured attribution columns

Four nullable columns land beside `attribution_json` (kept intact for origin facts):

| Column | Contract |
| --- | --- |
| `hostname_ascii` | serving/CDN hostname normalized; partial index `(tenant_id, hostname_ascii, period_start DESC)` |
| `cdn_domain_id` | FK `deploy_cdn_domain(id)` when the fact resolved through a mapping row |
| `cdn_provider` | closed set as above, only for `cdn.*` facts |
| `provider_account_id` | IAM account the pull ran under (audit of *which credential measured it*) |

Reads that used `attribution_json->>'hostname'` keep working for legacy rows; new writes
populate both. The hostname filter in `list_usage_events_repo` accepts either.

### 3.3 `deploy_cdn_usage_pull_run` — the coverage ledger

| Column | Contract |
| --- | --- |
| `cdn_domain_id`, `tenant_id`, `cdn_provider`, `provider_account_id` | pull scope |
| `window_start`, `window_end` | the pulled window (half-open, UTC) |
| `pull_status` | `PENDING` \| `SUCCEEDED` \| `FAILED` \| `PARTIAL` |
| `facts_ingested`, `facts_duplicated`, `facts_rejected` | outcome counters from the batch ingest result |
| `provider_request_ref`, `error_code`, `error_message` | bounded provider correlation / failure evidence |
| `attempted_at`, `completed_at` | timing evidence |

Indexes: `(cdn_domain_id, window_start DESC)`, `(pull_status, attempted_at)` for the sweep.
A window with no `SUCCEEDED`/`PARTIAL` row is a **gap** — the product surface for "CDN
coverage" is these rows, not the absence of facts.

### 3.4 `deploy_app_storage_snapshot` — resident-byte gauges

| Column | Contract |
| --- | --- |
| `app_id` (FK), `tenant_id`, `organization_id`, `environment` | scope |
| `snapshot_date` | UTC calendar day the gauge describes |
| `drive_space_id` | Drive space measured, or NULL for app-total rows |
| `provider_resource_uuid` | WebsiteRoot / KB publication when the scope is a mounted resource |
| `storage_scope` | `DEPLOYMENT_SPACE` \| `WEBSITE_SPACE` \| `APP_UPLOAD` \| `PACKAGE_REGISTRY` \| `TOTAL` |
| `used_bytes`, `object_count`, `file_count` | the gauge (`>= 0`) |
| `source` | `DRIVE_QUERY` \| `DRIVE_SNAPSHOT` \| `DEPLOY_PACKAGE_REGISTRY` |
| `source_revision`, `captured_at`, `metadata`, audit/version | provenance |

Unique `(tenant_id, app_id, environment, COALESCE(drive_space_id,''), storage_scope,
snapshot_date)`. Re-capturing a day upserts (same revision replaces, newer revision wins);
history trends read one row per day. **Never summed across days.**

### 3.5 Rollups

`deploy_app_usage_daily` / `deploy_tenant_usage_daily` need no schema change: `cdn.*`
dimensions flow through the existing rebuild (`dimension` is already open text, scope unique
keys already include dimension+unit). The app rollup's `binding_id` column carries the
resolved binding when the CDN domain maps to one, so per-hostname CDN series remain
answerable from rollups; the structured columns on the fact table remain the authority for
live-window reads.

## 4. Attribution and deduplication

Ingest resolution order (control plane, `resolve_usage_attribution`):

1. explicit `bindingUuid` (unchanged, authoritative);
2. **CDN domain by `hostname_ascii`** — newest `ACTIVE` mapping wins; resolves tenant, app,
   binding (when mapped), `cdn_domain_id`, provider, and account. A `PAUSED`/`FAILED`
   mapping still attributes (the traffic happened) but is flagged by status in reporting;
3. origin binding by `hostname_ascii` (hostname fallback for zones fronted without a CDN
   mapping row);
4. `appUuid`; 5. submitted tenant (unmanaged bucket, unchanged).

Deduplication keys (tenant-scoped unique, as today):

- origin: `traffic:<window>:<tenant>:<app>:<binding>:<host>:<ip>:<dim>` (unchanged);
- CDN: `cdn:<provider>:<window_start>:<hostname>:<dim>` — provider + window + subdomain are
  the natural identity of a vendor stat; account is *not* in the key (rotating the measuring
  account must not double-count), and the pull ledger records which account actually ran.

## 5. Adapter contract and pull workers (implemented)

Implemented in `sdkwork-deploy-cdn-port` with the sweep loop in
`sdkwork-deploy-cdn-usage-worker`; credentials resolve per pull through the IAM
account center (`DeployCloudAccountPort::resolve_cdn_credential`) and never
persist:

```rust
#[async_trait]
pub trait CdnUsagePullPort: Send + Sync {
    async fn pull(&self, target: &CdnPullTarget, window: &PullWindow)
        -> DeployServiceResult<Vec<UsageEventIngestItem>>;
}
```

- **Aliyun** (`aliyun.rs`): RPC HMAC-SHA1 signed GETs — egress via
  `DescribeDomainTrafficData`, requests via `DescribeDomainUsageData
  Field=acc`, origin via `DescribeDomainSrcTrafficData`. No cache-hit bytes
  (rate-only upstream; see §2).
- **Tencent** (`tencent.rs`): TC3-HMAC-SHA256 JSON POSTs — `DescribeCdnData`
  (`flux`/`request`/`hitFlux`) + `DescribeOriginData` (`flux`), each for
  mainland and overseas merged per slice (4 metrics × 2 areas).
- **Cloudflare** (`cloudflare.rs`): one GraphQL `httpRequestsAdaptiveGroups`
  query per zone+hostname, grouped by timeslot × `cacheStatus` (egress,
  requests, cache-hit). Sampled adaptive estimates — documented in
  REVIEW-20261212; origin/ingress deliberately absent.

Orchestration (`pull_and_ingest` + `DeployService::pull_cdn_domain_usage`)
resolves the mapping row and credential, pulls, ingests through the same
repository batch used by Web Server nodes, and ledgers the run
(`SUCCEEDED`/`PARTIAL`/`FAILED` with outcome counts). The worker sweeps every
ACTIVE domain on an interval (`SDKWORK_DEPLOY_CDN_USAGE_POLL_INTERVAL_SECS`,
trailing `SDKWORK_DEPLOY_CDN_USAGE_WINDOW_HOURS`); overlapping windows are
safe because deduplication keys make replays duplicate-reported, and
restatement corrections flow through the daily rebuild's re-open rule.

Attribution is fully server-resolved for billing: tenant, organization, app,
and binding all come from the mapping/app/binding rows (submitted ids are
only the unmanaged fallback), and the rebuild writes three grains — app,
organization (migration `0038`, `deploy_organization_usage_daily`), tenant —
with `tenant = Σ organizations` and each app inside exactly one organization.

## 6. Database planning — Drive (`dr_` prefix)

Drive remains authoritative for bytes. Migration `0014_drive_app_storage_statistics`:

1. **Indexes for app-scoped aggregation** (the query joins
   `dr_drive_space_app_upload_profile → dr_drive_space → dr_drive_node → dr_drive_storage_object`):
   - `ix_dr_drive_storage_object_tenant_node_status (tenant_id, node_id, lifecycle_status)` —
     the hot leg of every summation;
   - `ix_dr_drive_node_space_status (tenant_id, space_id, lifecycle_status, node_type)` —
     per-space file/object walks.
2. **`dr_drive_app_storage_daily`** — materialized gauge per
   `(tenant_id, app_id, app_resource_type, app_resource_id, usage_date)` with
   `used_bytes`, `object_count`, `file_count`, `captured_at`. Populated by the existing
   quota-recalculation maintenance family; the real-time port query remains available for
   fresh values and for tenants too small to materialize.
3. **Port/service surface** (`DriveQuotaStore::summarize_app_storage`,
   `summarize_space_storage`, `DriveQuotaService::get_app_storage_summary`): sums *active*
   storage objects in the app-bound spaces — identical object semantics to the tenant quota
   summary, so app figures always reconcile upward to the tenant total:

   `SUM(app figures) + unattributed spaces = tenant used_bytes` (same invariant the Deploy
   statistics read model uses for its unattributed bucket).

Deploy binds its spaces into Drive's app-profile vocabulary as
`app_id = deploy_app.uuid`, `app_resource_type = deploy_package|deploy_website|deploy_app`
per plane (§3.4 scopes), so the Drive query needs no Deploy-specific schema.

## 7. Read model

- `GET /app/v3/api/usage_events` already returns `cdn.*` facts once ingested (dimension
  filter + hostname filter now indexed).
- `traffic_usage_statistics_lookup` aggregates facts — CDN dimensions appear automatically;
  per-app breakdowns attribute through the resolved `app_id`.
- New read surfaces: `cdn_domains` (create/list per app), `storage_snapshots` (list per app;
  latest-per-scope for the console storage card). The PC console's usage snapshot gains a
  CDN plane alongside traffic/service/storage; unavailable planes report `unavailable` with
  a reason, never a fabricated zero (existing `ApplicationUsageSnapshot` discipline).

## 8. Security and privacy

- No provider secret is ever stored in Deploy or Drive usage tables — `provider_account_id`
  is an opaque IAM reference; credentials are resolved at pull time through the account
  center and never logged (existing `DnsAccountCredential`-style redaction applies).
- Tenant predicates lead every new index; subdomain attribution writes are server-resolved
  from the mapping row, so a pull worker cannot attribute one tenant's domain to another's
  app by submitting a foreign tenant id.
- Hostnames are published identifiers (already operator-visible); no IP/UA/path data enters
  CDN facts.

## 9. Verification

- `pnpm db:validate` (both repos) + drift check after materializing contracts from baselines.
- PostgreSQL-gated repository tests: CDN-domain resolution at ingest, dedup replay, snapshot
  upsert idempotency, pull-run ledger gaps.
- Unit tests: `cdn_provider` vocabulary parity with IAM vendor codes (mirrors the DNS parity
  tests), Drive app-storage service validation.
- API contract checks: `./check-api-operation-patterns` + envelope validator after OpenAPI
  materialization and SDK regeneration.
