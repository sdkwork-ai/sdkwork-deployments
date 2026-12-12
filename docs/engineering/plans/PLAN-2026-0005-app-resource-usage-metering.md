# PLAN-2026-0005 App Resource Usage Metering (Storage + CDN)

Status: active (phases 0–7 implemented; live provider calls pending real account credentials)
Owner: SDKWork Deploy maintainers / SDKWork Drive maintainers
Related: REQ-2026-0003, ADR-20261212, TECH-app-resource-usage-metering.md

---

## 1. Outcome

One deployment application answers, from one console page and one API family:

- **resident storage** — latest Drive-backed gauge per scope + daily trend;
- **origin traffic** — existing `traffic.*` facts (unchanged);
- **CDN traffic** — `cdn.*` facts per CDN subdomain, per provider (Aliyun / Tencent /
  Cloudflare), with a pull ledger proving window coverage.

## 2. Phases

| Phase | Surface | Deliverable | Status |
| --- | --- | --- | --- |
| 0 | Docs | REQ-2026-0003, ADR-20261212, TECH-app-resource-usage-metering, this plan | done |
| 1 | Deploy DB | migration `0037` + baseline fold: `deploy_cdn_domain`, `deploy_cdn_usage_pull_run`, `deploy_app_storage_snapshot`, structured attribution columns on `deploy_usage_event`; contract registry materialized | done |
| 2 | Deploy contract/port | `cdn.*` dimensions + attribution fields + CDN/storage DTOs; `cdn_provider` vocabulary + `CAPABILITY_CDN` in cloud-account port | done |
| 3 | Deploy service/repo | hostname→CDN-domain resolution in batch ingest; CDN domain CRUD; pull-run ledger writes; storage snapshot upsert/list/latest | done |
| 4 | Deploy API | app-api `cdn_domains` create/list/update + `storage_snapshots` list (`?latest=true`); OpenAPI materialize + SDK regen; envelope/operation checks | done |
| 5 | Drive DB/service | migration `0014`: app-aggregation indexes + `dr_drive_app_storage_daily`; `summarize_app_storage`/`summarize_space_storage` port+service | done |
| 6 | PC console | CDN dimensions + plane in `application-usage` read model (types/service/i18n/page strip + tests) | done |
| 7 | Pull workers | `sdkwork-deploy-cdn-port` adapters (Aliyun RPC-SHA1 / Tencent TC3 / Cloudflare GraphQL, KAT-verified signing) + `sdkwork-deploy-cdn-usage-worker` sweep; organization rollup (migration `0038`) for SaaS per-org billing; server-resolved organization attribution | done (live calls gated on real provider credentials; Drive internal-API exposure of app storage summary remains follow-up) |

## 3. Invariants carried through every phase

1. Facts are append-only and tenant-deduplicated; replays report duplicates, never doubles.
2. Gauges (snapshots) are never summed across days or added to flows.
3. Absent vendor metric ⇒ absent fact; coverage is read from pull runs, not from zeros.
4. `SUM(app) + unattributed = tenant` holds on every plane (Drive storage, origin, CDN).
5. Provider credentials never enter Deploy/Drive tables — IAM account references only.

## 4. Verification matrix

| Boundary | Evidence |
| --- | --- |
| Deploy DB | `pnpm db:validate`, `pnpm db:drift:check`, folded-baseline parity |
| Drive DB | drive `db:validate` equivalent + contract materialization diff |
| Rust contract/port | `cargo test -p sdkwork-deploy-contract -p sdkwork-deploy-cloud-account-port` |
| Repository | `cargo check` touched crates; PG-gated `cdn_storage_metering_postgres` test |
| API/SDK | `pnpm api:materialize`, envelope + operation-pattern validators, SDK generation |
| Drive service | `cargo test -p sdkwork-drive-workspace-service` (validation unit tests) |
| PC | targeted typecheck of the app-detail package |
