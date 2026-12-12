-- sdkwork:migration
-- id: 0038_deploy_organization_usage_daily
-- engine: postgres
-- module: deploy
-- purpose: Organization-granular daily usage rollup for SaaS independent
--   billing (REQ-2026-0003 extension).
--
--   Facts already carry organization_id (server-resolved from the owning
--   app / CDN mapping since the attribution hardening that accompanies this
--   migration), and deploy_app_usage_daily is per-app — but the tenant
--   rollup (deploy_tenant_usage_daily) collapses every organization of the
--   tenant into one row per dimension/day via MAX(organization_id). An
--   organization-scoped invoice, quota, or cost allocation cannot be read
--   from that. This table mirrors the tenant rollup with organization in
--   the unique scope, rebuilt from the same append-only facts by the same
--   reconcile job:
--     tenant daily  = SUM over organizations (incl. the tenant-owned
--                     organization_id = 0 bucket)
--     app daily     = leaf grain (app belongs to exactly one organization)
--
-- reversible: true
-- rollback: down-migration (drops the rollup table; facts and the other
--   rollups are untouched and the table rebuilds from facts)
-- transactional: true
-- lock: ACCESS EXCLUSIVE on the new table only (creation)
-- lock_timeout: 2s
-- statement_timeout: 30s

CREATE TABLE IF NOT EXISTS deploy_organization_usage_daily (
    id                  BIGINT       NOT NULL,
    uuid                VARCHAR(36)  NOT NULL,
    tenant_id           BIGINT       NOT NULL,
    organization_id     BIGINT       NOT NULL DEFAULT 0,
    usage_date          DATE         NOT NULL,
    dimension           VARCHAR(64)  NOT NULL,
    quantity            BIGINT       NOT NULL DEFAULT 0,
    unit                VARCHAR(32)  NOT NULL,
    source_revision     VARCHAR(64),
    finalization_status VARCHAR(16)  NOT NULL DEFAULT 'PENDING',
    finalized_at        TIMESTAMPTZ,
    created_at          TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    version             BIGINT       NOT NULL DEFAULT 1,
    CONSTRAINT pk_deploy_organization_usage_daily PRIMARY KEY (id),
    CONSTRAINT ck_deploy_organization_usage_daily_quantity CHECK (quantity >= 0),
    CONSTRAINT ck_deploy_organization_usage_daily_status
        CHECK (finalization_status IN ('PENDING', 'FINALIZED'))
);

COMMENT ON TABLE deploy_organization_usage_daily IS '组织粒度每日用量汇总（SaaS 独立计费）：由 deploy_usage_event 重建，organization_id=0 为租户自有应用桶';

CREATE UNIQUE INDEX IF NOT EXISTS uk_deploy_organization_usage_daily_uuid
    ON deploy_organization_usage_daily (uuid);

CREATE UNIQUE INDEX IF NOT EXISTS uk_deploy_organization_usage_daily_scope
    ON deploy_organization_usage_daily (tenant_id, organization_id, dimension, usage_date, unit);

CREATE INDEX IF NOT EXISTS idx_deploy_organization_usage_daily_tenant_org_date
    ON deploy_organization_usage_daily (tenant_id, organization_id, usage_date DESC);

CREATE INDEX IF NOT EXISTS idx_deploy_organization_usage_daily_org_date
    ON deploy_organization_usage_daily (organization_id, usage_date DESC)
    WHERE organization_id > 0;
