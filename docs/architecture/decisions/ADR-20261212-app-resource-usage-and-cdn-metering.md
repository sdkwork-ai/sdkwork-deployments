# ADR-20261212: Per-Application Resource Usage — Drive Storage Snapshots + CDN Metering

Status: accepted
Date: 2026-12-12
Owners: SDKWork Deploy and SDKWork Drive maintainers
Related: REQ-2026-0003, TECH-app-resource-usage-metering.md, PLAN-2026-0005,
ADR-20260917 (DNS credentials from IAM cloud account center)

## Context

Deploy already meters origin traffic as append-only facts (`deploy_usage_event`,
dimensions `traffic.*`) with tenant-scoped deduplication and rebuildable daily rollups
(`deploy_app_usage_daily`, `deploy_tenant_usage_daily`). Two resource planes are missing:

- **Storage.** Drive is authoritative for bytes but summarizes only per tenant. Deploy
  knows which spaces/nodes belong to an application (artifact refs, package registry,
  `deploy_app_resource.provider_resource_uuid` website roots) yet cannot state the app's
  resident bytes historically — `package_storage_bytes` is a registration flow, not a gauge.
- **CDN traffic.** Applications are fronted by CDN subdomains served by Aliyun CDN, Tencent
  CDN, or Cloudflare. No provider statistics are pulled, so the largest egress plane is
  unmeasured and unattributed.

## Options

### CDN subdomain mapping

| Option | Attribution | Migration handling | Verdict |
| --- | --- | --- | --- |
| A. Columns on `deploy_app_binding` | binding-coupled | provider switch rewrites history rows' meaning | rejected: one binding, many providers over its life |
| B. Dedicated `deploy_cdn_domain` mapping table | app + binding + hostname + provider + account, lifecycle states | old row archives, new row activates; history stays truthful | **accepted** |
| C. Hostname-only resolution at ingest | hostname → binding guess | ambiguous during provider migration | rejected as sole mechanism; kept as fallback |

### Storage statistics authority

| Option | Freshness | History | Cross-service coupling | Verdict |
| --- | --- | --- | --- | --- |
| A. Deploy-side sums over known Drive refs | snapshot only | yes | low, but coverage limited to refs Deploy knows | partial |
| B. Drive app-scoped query authoritative + Deploy daily snapshot | query on demand | snapshot series in Deploy | one bounded Drive query per app/window | **accepted** |
| C. Real-time Drive query only | live | none | every report hits Drive | rejected: no trend, no billing evidence |

### CDN fact storage

| Option | Verdict |
| --- | --- |
| A. Reuse `deploy_usage_event` with `cdn.*` dimensions + structured attribution columns | **accepted**: inherits dedup, daily rebuild, entitlement surface, and the existing statistics read model |
| B. Separate `deploy_cdn_usage_daily` fact table | rejected: forks dedup/rollup/reconciliation for no gain; providers differ in *source API*, not in fact shape |

## Decision

1. **CDN domains are first-class mappings** (`deploy_cdn_domain`): one row binds a tenant
   application (+ optional binding, environment) to a normalized `hostname_ascii`, a CDN
   provider (`ALIYUN_CDN`, `TENCENT_CDN`, `CLOUDFLARE`), an IAM provider account
   (`provider_account_id`, `cdn` capability, reference only), and the provider-side domain
   reference. Lifecycle: `PENDING → ACTIVE → PAUSED/FAILED/ARCHIVED`.
2. **CDN traffic lands in `deploy_usage_event`** under canonical dimensions `cdn.requests`,
   `cdn.egress_bytes`, `cdn.ingress_bytes`, `cdn.origin_bytes`, `cdn.cache_hit_bytes`.
   Structured columns (`hostname_ascii`, `cdn_domain_id`, `cdn_provider`,
   `provider_account_id`) sit beside the legacy `attribution_json` so per-subdomain reads
   are indexed; legacy JSON stays for origin facts.
3. **Attribution resolution order** at ingest: explicit binding UUID → CDN domain by
   hostname → origin binding by hostname → app UUID → submitted tenant (unchanged
   semantics otherwise). The mapping row, when present, is authoritative for tenant/app.
4. **Every provider pull is ledgered** (`deploy_cdn_usage_pull_run`): domain, window,
   status, facts ingested/duplicated/rejected. Missing windows are gaps, never zeros.
5. **Storage is a gauge, captured daily** (`deploy_app_storage_snapshot`): Drive answers
   app-scoped sums (new Drive indexes + `summarize_app_storage` / per-space queries over
   `dr_drive_space_app_upload_profile` spaces); Deploy fixes one snapshot per
   app/environment/scope/day. Snapshot quantities are never summed across days.
6. **Credentials stay in IAM.** Deploy's cloud-account port gains a `cdn_provider`
   vocabulary mirroring `dns_provider` (same vendor-code discipline, incl. the Tencent
   split: CDN is driven by CAM `tencent`/`qcloud` keys, never the DNSPod token).
   `provider_account_id` writes validate the account advertises the `cdn` capability.

## Consequences

- Provider adapters are the only vendor-specific code; everything downstream (dedup,
  rollups, statistics, console) is provider-neutral.
- `package_storage_bytes` remains a flow fact; resident-byte reporting reads snapshots.
  The two must never be added together.
- Drive serves app-scoped storage summaries through the live `summarize_app_storage` query.
  The planned materialized daily gauge `dr_drive_app_storage_daily` was retired by Drive
  migration `0017_drive_retire_unwired_app_storage_daily` before any producer was wired; the
  live query remains the authoritative app footprint path.
- Follow-ups (tracked in PLAN-2026-0005): scheduled pull worker per provider, Drive internal
  API exposure for app storage summary, console CDN card.
