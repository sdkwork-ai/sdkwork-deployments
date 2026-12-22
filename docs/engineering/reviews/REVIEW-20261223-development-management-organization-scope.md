# Development Management Organization Scope — Deployments

Date: 2026-12-23

## Scope

The enterprise-admin “部署应用” page consumes the deployments app-api
(`apps.list`, `appEnvironments.list`, `app.resourceLinks.*`). This change makes
the backend enforce the verified login organization scope for that surface.

## Decisions

- `apps.list` binds `tenant_id` and the resolved organization scope before any
  ownership facet. `ORGANIZATION` sessions reach only their own
  `ORGANIZATION`-owned rows; `TENANT` sessions bind the sentinel scope `0` and
  reach only tenant-global rows plus their own personal rows. Shared
  `PLATFORM`/`TENANT` rows no longer widen an organization session.
- `ownership_scope`, `owner_organization_id`, and `app_kind` only narrow the
  scoped page. A facet cannot widen it.
- The row-level app access gate now applies the same scope boundary, so
  environment and resource-link reads/writes inherit the organization binding
  through `assert_app_access`.
- The app-api OpenAPI authority documents the server-resolved scope.

## Files

- `crates/sdkwork-intelligence-deploy-repository-sqlx/src/apps.rs`
- `crates/sdkwork-intelligence-deploy-service/src/app_delivery.rs`
- `crates/sdkwork-intelligence-deploy-repository-sqlx/tests/app_ownership_scope_postgres.rs`
- `crates/sdkwork-intelligence-deploy-repository-sqlx/tests/app_response_deploy_application_id_postgres.rs`
- `apis/app-api/deploy/openapi.yaml` and its generated contract/SDK inputs

## Verification

- `cargo check -p sdkwork-intelligence-deploy-service -p sdkwork-intelligence-deploy-repository-sqlx -p sdkwork-routes-deploy-app-api` — passed.
- `cargo test -p sdkwork-intelligence-deploy-service --lib` — 261 passed.
- `cargo test -p sdkwork-deploy-contract --lib` and
  `cargo test -p sdkwork-routes-deploy-app-api --lib` — passed.
- `cargo test -p sdkwork-intelligence-deploy-repository-sqlx --test app_ownership_scope_postgres organization_scope_binds_raw_rows_before_any_ownership_facet -- --ignored --nocapture`
  against a temporary PostgreSQL 18 database — 1 passed.
- `check-tenant-isolation-sql.mjs --root .` and `check-pagination.mjs --workspace .` — passed.
- `check-api-operation-patterns.mjs --workspace .` still reports pre-existing
  contract violations in unrelated `vm_observations` / `download_publications`
  operations.
- The full `app_ownership_scope_postgres` binary has pre-existing failures in
  its `create_app` fixtures (`runtime_config` NOT NULL) before reaching the
  ownership assertions; the raw-fixture scope regression is green.

## Residual

The legacy operator backend ledger (`backend apps.list`) remains the explicit
platform/tenant operator ledger. The enterprise-admin page uses the app-api
surface changed here.
