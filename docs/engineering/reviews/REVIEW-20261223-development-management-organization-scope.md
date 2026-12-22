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
- `crates/sdkwork-routes-deploy-app-api/src/app_delivery_routes.rs`
- `crates/sdkwork-routes-deploy-app-api/src/download_publications_routes.rs`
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
- `cargo test -p sdkwork-routes-deploy-app-api --test download_publications_routes`
  — 5 passed after aligning the publication operation with create semantics.
- `cargo test -p sdkwork-intelligence-deploy-repository-sqlx --test app_ownership_scope_postgres -- --ignored --nocapture`
  against a temporary PostgreSQL 18 database — 8 passed, covering both login
  scopes, ownership facets, create fixtures, and tenant-bound vs platform
  operator ledgers.
- `check-tenant-isolation-sql.mjs --root .` and `check-pagination.mjs --workspace .` — passed.
- `check-api-operation-patterns.mjs --workspace .`, response envelope, Rust
  naming/manifest, and agent-skill registry freshness gates — passed.
- Generated TypeScript app/backend SDK publish checks and builds passed; the
  Flutter publish check could not run because the local `dart` executable is
  not installed (no Dart source was hand-edited).

## Create-operation contract closure

`deployments.vmDispatch.create`, `deployments.vmObservations.create`, and
`downloadPublications.create` now return HTTP `201` with the standard
`SdkWorkApiResponse.data.item` resource envelope. The observation idempotency
header now uses the canonical `IdempotencyKeyParam` (1–128 characters). The
download publication operation was renamed from `publish` to `create`; its
route, generated OpenAPI/SDK inputs, TypeScript and Flutter SDK output, and the
agent-skill operation registry were regenerated from the authority.

## Residual

The app-center page remains an organization-required PC page, so a TENANT
console session renders the honest organization-login-required state. The
deployments APIs themselves are context-relative and support both verified
login scopes; OAuth account and payment configuration pages continue to query
their owning backends in either scope.
