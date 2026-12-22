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
- The backend operator context now projects the verified organization scope
  (`0` for TENANT, positive for ORGANIZATION). A tenant-bound operator ledger
  binds `tenant_id + organization_id`; only a platform operator context with no
  tenant spans every tenant/organization. The `tenant_id` query is a target
  narrowing for that platform ledger and never overrides a tenant-bound scope.
- The app-api OpenAPI authority documents the server-resolved scope.
- `apps.create` now stores the DDL default `{}` instead of binding NULL over
  `deploy_app.runtime_config NOT NULL`, so both TENANT and ORGANIZATION create
  fixtures and writes work against the committed baseline.

## Files

- `crates/sdkwork-intelligence-deploy-repository-sqlx/src/apps.rs`
- `crates/sdkwork-intelligence-deploy-service/src/app_delivery.rs`
- `crates/sdkwork-intelligence-deploy-service/src/backend.rs`
- `crates/sdkwork-intelligence-deploy-service/src/repository.rs`
- `crates/sdkwork-deploy-contract/src/app_ports.rs`
- `crates/sdkwork-routes-deploy-backend-api/src/web_bootstrap.rs`
- `crates/sdkwork-intelligence-deploy-repository-sqlx/tests/app_ownership_scope_postgres.rs`
- `crates/sdkwork-intelligence-deploy-repository-sqlx/tests/app_response_deploy_application_id_postgres.rs`
- `apis/app-api/deploy/openapi.yaml`, `apis/backend-api/deploy/openapi.yaml`,
  and their generated contract/SDK inputs

## Verification

- `cargo check -p sdkwork-deploy-contract -p sdkwork-intelligence-deploy-service -p sdkwork-intelligence-deploy-repository-sqlx -p sdkwork-routes-deploy-backend-api -p sdkwork-routes-deploy-app-api --lib` — passed after the final changes.
- `cargo test -p sdkwork-intelligence-deploy-service --lib` — 261 passed.
- `cargo test -p sdkwork-deploy-contract --lib` and
  `cargo test -p sdkwork-routes-deploy-app-api --lib` — passed.
- `cargo test -p sdkwork-routes-deploy-backend-api --test backend_context_injection`
  — 4 passed, covering TENANT sentinel `0` and ORGANIZATION positive projection.
- `cargo test -p sdkwork-intelligence-deploy-repository-sqlx --test app_ownership_scope_postgres -- --ignored --nocapture`
  against a temporary PostgreSQL 18 database — 8 passed, covering both login
  scopes, ownership facets, create fixtures, and tenant-bound vs platform
  operator ledgers.
- `check-tenant-isolation-sql.mjs --root .` and `check-pagination.mjs --workspace .` — passed.
- `check-api-operation-patterns.mjs --workspace .` still reports pre-existing
  contract violations in unrelated `vm_observations` / `download_publications`
  operations.

## Residual

The app-center page remains an organization-required PC page, so a TENANT
console session renders the honest organization-login-required state. The
deployments APIs themselves are context-relative and support both verified
login scopes; OAuth account and payment configuration pages continue to query
their owning backends in either scope.
