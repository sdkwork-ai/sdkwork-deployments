-- sdkwork:migration
-- id: 0037_deploy_app_resource_usage_metering
-- engine: postgres
-- module: deploy
-- purpose: Per-application resource usage metering — Drive storage snapshots and
--   per-subdomain CDN traffic (REQ-2026-0003, ADR-20261212,
--   TECH-app-resource-usage-metering).
--
--   Three additive changes, no rewrites:
--   1. deploy_cdn_domain — the mapping authority binding one deployment
--      application's CDN subdomain (hostname_ascii) to a provider
--      (ALIYUN_CDN / TENCENT_CDN / CLOUDFLARE), an IAM provider account
--      (reference only — credentials stay in the account center), and the
--      provider-side domain identity. Ingest resolves tenant/app/binding
--      through this row, so a pull worker cannot become a second tenant
--      authority by submitting foreign ids.
--   2. Structured attribution columns on deploy_usage_event
--      (hostname_ascii, cdn_domain_id, cdn_provider, provider_account_id).
--      The serving hostname previously lived only inside attribution_json,
--      where per-hostname reads cannot use an index; legacy rows keep NULL
--      and attribution_json stays populated for origin facts.
--   3. deploy_cdn_usage_pull_run (coverage ledger: a window without a
--      SUCCEEDED/PARTIAL row is a gap, never a silent zero) and
--      deploy_app_storage_snapshot (resident-byte gauges fixed daily from
--      Drive's authoritative app-scoped sums; gauges are never summed
--      across days, unlike the flow facts in deploy_usage_event).
--
-- reversible: true
-- rollback: down-migration (the paired down migration drops the three new
--   tables and the four structured attribution columns; deploy_usage_event
--   facts themselves are untouched)
-- transactional: true
-- lock: ACCESS EXCLUSIVE on the three new tables (creation) and a brief
--   share lock on deploy_usage_event for the four nullable column adds
-- lock_timeout: 2s
-- statement_timeout: 30s

CREATE TABLE IF NOT EXISTS deploy_cdn_domain (
    id                  BIGINT       NOT NULL,
    uuid                VARCHAR(36)  NOT NULL,
    tenant_id           BIGINT       NOT NULL,
    organization_id     BIGINT       NOT NULL DEFAULT 0,
    app_id              BIGINT       NOT NULL,
    binding_id          BIGINT,
    hostname_ascii      VARCHAR(253) NOT NULL,
    cdn_provider        VARCHAR(32)  NOT NULL,
    provider_account_id VARCHAR(128) NOT NULL,
    provider_domain_ref VARCHAR(512),
    cname_target        VARCHAR(512),
    environment         VARCHAR(16)  NOT NULL DEFAULT 'production',
    status              VARCHAR(16)  NOT NULL DEFAULT 'PENDING',
    verified_at         TIMESTAMPTZ,
    last_sync_at        TIMESTAMPTZ,
    metadata            JSONB        NOT NULL DEFAULT '{}',
    created_by          BIGINT,
    updated_by          BIGINT,
    created_at          TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    version             BIGINT       NOT NULL DEFAULT 1,
    deleted_at          TIMESTAMPTZ,
    CONSTRAINT pk_deploy_cdn_domain PRIMARY KEY (id),
    CONSTRAINT fk_deploy_cdn_domain_app
        FOREIGN KEY (app_id) REFERENCES deploy_app(id),
    CONSTRAINT fk_deploy_cdn_domain_binding
        FOREIGN KEY (binding_id) REFERENCES deploy_app_binding(id),
    CONSTRAINT chk_deploy_cdn_domain_provider CHECK (
        cdn_provider IN ('ALIYUN_CDN', 'TENCENT_CDN', 'CLOUDFLARE')
    ),
    CONSTRAINT chk_deploy_cdn_domain_status CHECK (
        status IN ('PENDING', 'ACTIVE', 'PAUSED', 'FAILED', 'ARCHIVED')
    ),
    CONSTRAINT chk_deploy_cdn_domain_environment CHECK (
        environment IN ('development', 'test', 'staging', 'demo', 'production')
    ),
    CONSTRAINT chk_deploy_cdn_domain_hostname CHECK (
        hostname_ascii = lower(hostname_ascii)
        AND char_length(hostname_ascii) BETWEEN 1 AND 253
        AND btrim(hostname_ascii) <> ''
    ),
    -- Same shape rule the DNS provider-account column uses, so an account id
    -- valid for DNS automation is valid for a CDN pull.
    CONSTRAINT chk_deploy_cdn_domain_provider_account CHECK (
        provider_account_id ~ '^[A-Za-z0-9][A-Za-z0-9_.:-]{1,127}$'
    )
);

COMMENT ON TABLE deploy_cdn_domain IS '应用 CDN 子域名映射权威：hostname + provider + IAM 账号引用 + 应用/绑定归因；凭证不在此表';
COMMENT ON COLUMN deploy_cdn_domain.provider_account_id IS 'IAM 云账号中心引用（须广告 cdn capability）；仅引用不存凭证';
COMMENT ON COLUMN deploy_cdn_domain.provider_domain_ref IS '服务商侧域名标识（域名或 Cloudflare zone id）';

CREATE UNIQUE INDEX IF NOT EXISTS uk_deploy_cdn_domain_uuid
    ON deploy_cdn_domain (uuid);

-- A hostname may be mid-migration between two providers, so uniqueness is per
-- (tenant, hostname, provider); attribution prefers ACTIVE rows.
CREATE UNIQUE INDEX IF NOT EXISTS uk_deploy_cdn_domain_active_host_provider
    ON deploy_cdn_domain (tenant_id, hostname_ascii, cdn_provider)
    WHERE deleted_at IS NULL;

CREATE INDEX IF NOT EXISTS idx_deploy_cdn_domain_app_status
    ON deploy_cdn_domain (tenant_id, app_id, status, updated_at DESC, id DESC)
    WHERE deleted_at IS NULL;

CREATE INDEX IF NOT EXISTS idx_deploy_cdn_domain_hostname_status
    ON deploy_cdn_domain (tenant_id, hostname_ascii, status, updated_at DESC)
    WHERE deleted_at IS NULL;

CREATE INDEX IF NOT EXISTS idx_deploy_cdn_domain_provider_account
    ON deploy_cdn_domain (provider_account_id)
    WHERE deleted_at IS NULL;

ALTER TABLE deploy_usage_event
    ADD COLUMN IF NOT EXISTS hostname_ascii VARCHAR(253),
    ADD COLUMN IF NOT EXISTS cdn_domain_id BIGINT,
    ADD COLUMN IF NOT EXISTS cdn_provider VARCHAR(32),
    ADD COLUMN IF NOT EXISTS provider_account_id VARCHAR(128);

DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'fk_deploy_usage_event_cdn_domain') THEN
        ALTER TABLE deploy_usage_event ADD CONSTRAINT fk_deploy_usage_event_cdn_domain FOREIGN KEY (cdn_domain_id) REFERENCES deploy_cdn_domain(id);
    END IF;
END $$;

DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'ck_deploy_usage_event_cdn_provider') THEN
        ALTER TABLE deploy_usage_event ADD CONSTRAINT ck_deploy_usage_event_cdn_provider
            CHECK (cdn_provider IS NULL OR cdn_provider IN ('ALIYUN_CDN', 'TENCENT_CDN', 'CLOUDFLARE'));
    END IF;
END $$;

COMMENT ON COLUMN deploy_usage_event.hostname_ascii IS '规范化服务/CDN 主机名（结构化归因列，attribution_json.hostname 的索引镜像；存量行为 NULL）';
COMMENT ON COLUMN deploy_usage_event.cdn_domain_id IS '经 deploy_cdn_domain 解析归因的 CDN 事实指向映射行';
COMMENT ON COLUMN deploy_usage_event.cdn_provider IS 'CDN 事实的服务商（ALIYUN_CDN/TENCENT_CDN/CLOUDFLARE），源站事实为 NULL';
COMMENT ON COLUMN deploy_usage_event.provider_account_id IS '产生本次统计的 IAM 云账号引用（审计口径：哪把凭证量的）';

CREATE INDEX IF NOT EXISTS idx_deploy_usage_event_hostname_period
    ON deploy_usage_event (tenant_id, hostname_ascii, period_start DESC)
    WHERE hostname_ascii IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_deploy_usage_event_cdn_domain_period
    ON deploy_usage_event (cdn_domain_id, period_start DESC)
    WHERE cdn_domain_id IS NOT NULL;

CREATE TABLE IF NOT EXISTS deploy_cdn_usage_pull_run (
    id                  BIGINT       NOT NULL,
    uuid                VARCHAR(36)  NOT NULL,
    tenant_id           BIGINT       NOT NULL,
    organization_id     BIGINT       NOT NULL DEFAULT 0,
    cdn_domain_id       BIGINT       NOT NULL,
    cdn_provider        VARCHAR(32)  NOT NULL,
    provider_account_id VARCHAR(128) NOT NULL,
    window_start        TIMESTAMPTZ  NOT NULL,
    window_end          TIMESTAMPTZ  NOT NULL,
    pull_status         VARCHAR(16)  NOT NULL DEFAULT 'PENDING',
    facts_ingested      BIGINT       NOT NULL DEFAULT 0,
    facts_duplicated    BIGINT       NOT NULL DEFAULT 0,
    facts_rejected      BIGINT       NOT NULL DEFAULT 0,
    provider_request_ref VARCHAR(512),
    error_code          VARCHAR(64),
    error_message       VARCHAR(1000),
    attempted_at        TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    completed_at        TIMESTAMPTZ,
    created_at          TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_deploy_cdn_usage_pull_run PRIMARY KEY (id),
    CONSTRAINT fk_deploy_cdn_usage_pull_run_domain
        FOREIGN KEY (cdn_domain_id) REFERENCES deploy_cdn_domain(id),
    CONSTRAINT chk_deploy_cdn_usage_pull_run_provider CHECK (
        cdn_provider IN ('ALIYUN_CDN', 'TENCENT_CDN', 'CLOUDFLARE')
    ),
    CONSTRAINT chk_deploy_cdn_usage_pull_run_status CHECK (
        pull_status IN ('PENDING', 'SUCCEEDED', 'FAILED', 'PARTIAL')
    ),
    CONSTRAINT chk_deploy_cdn_usage_pull_run_window CHECK (window_end > window_start),
    CONSTRAINT chk_deploy_cdn_usage_pull_run_counts CHECK (
        facts_ingested >= 0 AND facts_duplicated >= 0 AND facts_rejected >= 0
    ),
    CONSTRAINT chk_deploy_cdn_usage_pull_run_completed CHECK (
        pull_status <> 'PENDING' OR completed_at IS NULL
    )
);

COMMENT ON TABLE deploy_cdn_usage_pull_run IS 'CDN 用量拉取台账：每个 (域名, 窗口) 一行；无 SUCCEEDED/PARTIAL 行的窗口是缺口而非零值';

CREATE UNIQUE INDEX IF NOT EXISTS uk_deploy_cdn_usage_pull_run_uuid
    ON deploy_cdn_usage_pull_run (uuid);

CREATE INDEX IF NOT EXISTS idx_deploy_cdn_usage_pull_run_domain_window
    ON deploy_cdn_usage_pull_run (cdn_domain_id, window_start DESC, id DESC);

CREATE INDEX IF NOT EXISTS idx_deploy_cdn_usage_pull_run_due
    ON deploy_cdn_usage_pull_run (pull_status, attempted_at, id)
    WHERE pull_status IN ('PENDING', 'FAILED');

CREATE TABLE IF NOT EXISTS deploy_app_storage_snapshot (
    id                      BIGINT       NOT NULL,
    uuid                    VARCHAR(36)  NOT NULL,
    tenant_id               BIGINT       NOT NULL,
    organization_id         BIGINT       NOT NULL DEFAULT 0,
    app_id                  BIGINT       NOT NULL,
    environment             VARCHAR(16)  NOT NULL DEFAULT 'production',
    snapshot_date           DATE         NOT NULL,
    drive_space_id          VARCHAR(128),
    provider_resource_uuid  VARCHAR(128),
    storage_scope           VARCHAR(32)  NOT NULL,
    used_bytes              BIGINT       NOT NULL DEFAULT 0,
    object_count            BIGINT       NOT NULL DEFAULT 0,
    file_count              BIGINT       NOT NULL DEFAULT 0,
    source                  VARCHAR(32)  NOT NULL DEFAULT 'DRIVE_QUERY',
    source_revision         VARCHAR(64),
    captured_at             TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    metadata                JSONB        NOT NULL DEFAULT '{}',
    created_by              BIGINT,
    updated_by              BIGINT,
    created_at              TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at              TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    version                 BIGINT       NOT NULL DEFAULT 1,
    CONSTRAINT pk_deploy_app_storage_snapshot PRIMARY KEY (id),
    CONSTRAINT fk_deploy_app_storage_snapshot_app
        FOREIGN KEY (app_id) REFERENCES deploy_app(id),
    CONSTRAINT chk_deploy_app_storage_snapshot_scope CHECK (
        storage_scope IN ('DEPLOYMENT_SPACE', 'WEBSITE_SPACE', 'APP_UPLOAD', 'PACKAGE_REGISTRY', 'TOTAL')
    ),
    CONSTRAINT chk_deploy_app_storage_snapshot_source CHECK (
        source IN ('DRIVE_QUERY', 'DRIVE_SNAPSHOT', 'DEPLOY_PACKAGE_REGISTRY')
    ),
    CONSTRAINT chk_deploy_app_storage_snapshot_environment CHECK (
        environment IN ('development', 'test', 'staging', 'demo', 'production')
    ),
    CONSTRAINT chk_deploy_app_storage_snapshot_counts CHECK (
        used_bytes >= 0 AND object_count >= 0 AND file_count >= 0
    )
);

COMMENT ON TABLE deploy_app_storage_snapshot IS '应用常驻存储量规（gauge）：每日一行，趋势读当日值，禁止跨日求和';
COMMENT ON COLUMN deploy_app_storage_snapshot.used_bytes IS '该 scope 常驻字节数（Drive 权威口径）';
COMMENT ON COLUMN deploy_app_storage_snapshot.source IS 'DRIVE_QUERY 实时汇总 / DRIVE_SNAPSHOT Drive 日表 / DEPLOY_PACKAGE_REGISTRY 包注册表汇总';

CREATE UNIQUE INDEX IF NOT EXISTS uk_deploy_app_storage_snapshot_uuid
    ON deploy_app_storage_snapshot (uuid);

CREATE UNIQUE INDEX IF NOT EXISTS uk_deploy_app_storage_snapshot_scope_day
    ON deploy_app_storage_snapshot (tenant_id, app_id, environment, COALESCE(drive_space_id, ''), storage_scope, snapshot_date);

CREATE INDEX IF NOT EXISTS idx_deploy_app_storage_snapshot_app_date
    ON deploy_app_storage_snapshot (tenant_id, app_id, snapshot_date DESC, id DESC);

CREATE INDEX IF NOT EXISTS idx_deploy_app_storage_snapshot_day
    ON deploy_app_storage_snapshot (tenant_id, snapshot_date DESC, id DESC);
