# REQ-2026-0003 App Resource Usage Metering (Storage + Origin Traffic + CDN Traffic)

```yaml
id: REQ-2026-0003
title: Know every deployment application's resource consumption — Drive storage, origin (Web Server) traffic, and per-subdomain CDN traffic by provider
owner: SDKWork Deploy maintainers
status: ready
source: product
problem: >
  A deployment application consumes three independent resources that today land in three
  disconnected places: Drive bytes (summarized only per tenant), Web Server origin traffic
  (append-only facts in deploy_usage_event), and CDN traffic (not collected at all). An
  operator opening one application cannot answer "how much storage does this app hold, what
  did its origin serve, what did its CDN subdomain serve, and which provider billed it"
  without hand-joining three systems.
users:
  - tenant application administrators
  - platform operators / SRE
  - billing administrators
goals:
  - per-application storage footprint sourced from Drive (authoritative) and fixed as a
    daily snapshot in Deploy for history, trend, and reconciliation
  - origin traffic remains the existing deploy_usage_event traffic.* facts attributed per
    app / binding / hostname
  - CDN traffic collected per CDN subdomain from Aliyun CDN, Tencent CDN, and Cloudflare,
    normalized into the same usage ledger under cdn.* dimensions
  - each application deployment's CDN subdomain(s) mapped explicitly (app + binding +
    hostname + provider + provider account) so ingest resolves attribution without guessing
  - every pulled CDN window recorded in a sync ledger so gaps are detectable and replays are
    idempotent end to end
non_goals:
  - pricing, invoicing, or tax (Commerce remains the billing authority)
  - storing CDN/DNS credentials in Deploy (IAM provider account center remains custody)
  - replacing Web Server origin metering
  - CDN domain provisioning itself (create/refresh/purge stays with the provider adapters'
    own roadmap; this requirement covers usage statistics for bound domains)
affected_surfaces:
  - database (deploy + drive)
  - api
  - sdk
  - pc
  - observability
  - security
```

Specs: REQUIREMENTS_SPEC.md, ARCHITECTURE_DECISION_SPEC.md, DOMAIN_SPEC.md, DATABASE_SPEC.md,
DATABASE_FRAMEWORK_SPEC.md, DRIVE_SPEC.md, API_SPEC.md, SDK_SPEC.md, APP_SDK_INTEGRATION_SPEC.md,
SECURITY_SPEC.md, PRIVACY_SPEC.md, OBSERVABILITY_SPEC.md, TEST_SPEC.md, MIGRATION_SPEC.md

## Current Deficiencies

1. **Storage is tenant-only.** Drive summarizes `dr_drive_storage_object` by `tenant_id`
   (`SqlQuotaStore::summarize_tenant_quota`). There is no query by deployment application:
   `dr_drive_space_app_upload_profile(app_id, app_resource_type, app_resource_id)` binds
   spaces to *caller* apps generically, but nothing aggregates a Deploy app's spaces
   (deployment artifacts, website roots, packages) into one footprint, and Deploy keeps only
   the registration-time `package_storage_bytes` flow — which is not resident bytes and must
   never be summed as such.
2. **CDN traffic is not collected.** `deploy_usage_event` dimensions today are the Web
   Server origin facts (`traffic.requests`, `traffic.ingress_bytes`,
   `traffic.egress_bytes`) plus control-plane counters (`build_minutes`,
   `package_storage_bytes`, `deployment_count`). No CDN provider pull, no per-subdomain
   attribution, no sync ledger: a CDN-fronted deployment's dominant egress is invisible.
3. **Hostname attribution lives in JSON.** Serving hostname is stored inside
   `attribution_json`; per-hostname reads (`->>'hostname'`) cannot use an index and the
   dimension is only recovered by parsing deduplication keys in clients.
4. **No provider-account binding for CDN.** DNS automation already resolves accounts through
   the IAM account center (`cdn` is a registered capability there), but Deploy has no CDN
   provider vocabulary, no `provider_account_id` pin per CDN domain, and no pull-run ledger.

## Acceptance Criteria

- Given a deployment application, the console/API reports: resident Drive storage (latest
  snapshot + daily trend), origin traffic totals, and CDN traffic totals per dimension and
  per CDN subdomain, each labeled with provider and completeness.
- CDN facts ingest idempotently: replaying the same provider window yields duplicates, never
  double-counted quantities; the daily rebuild includes `cdn.*` exactly once.
- A CDN pull window that was never pulled is visible as a gap in `deploy_cdn_usage_pull_run`,
  not as a silent zero.
- Drive can answer "storage of app X (resource type/id Y) in tenant Z" from its own database
  with supporting indexes, without scanning the tenant's whole object catalog.
- Storage snapshots are gauges: trend reads take the day's snapshot, never a sum over days.
- No credential material enters Deploy tables; `provider_account_id` is an IAM account-center
  reference validated on write through the existing cloud-account port.

## Linked Documents

- [TECH-app-resource-usage-metering.md](../../architecture/tech/TECH-app-resource-usage-metering.md)
- [ADR-20261212-app-resource-usage-and-cdn-metering.md](../../architecture/decisions/ADR-20261212-app-resource-usage-and-cdn-metering.md)
- [PLAN-2026-0005-app-resource-usage-metering.md](../../engineering/plans/PLAN-2026-0005-app-resource-usage-metering.md)
