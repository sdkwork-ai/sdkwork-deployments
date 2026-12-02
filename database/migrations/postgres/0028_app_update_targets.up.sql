-- sdkwork:migration
-- id: 0028_app_update_targets
-- engine: postgres
-- module: deploy
-- description: Adds the per-application update target ledger. An update target
--   is one (application, platform, architecture) triple: the unit an operator
--   maintains in the application update dialog and the unit a client resolves
--   before checking for updates. It carries the installer facts, the channel
--   policy, the rollout control and the delivery standard Deploy emits. Release
--   records are a separate append-only ledger, so a version is published once
--   and corrected by another publication rather than by rewriting history.
--   Standards and vocabularies are documented in
--   docs/domains/APP_UPDATE_STANDARD.md.
-- reversible: true
-- rollback: down-migration drops the release ledger, then the target table
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 60s

BEGIN;

-- One update target per (application, platform, architecture). The application
-- is the aggregate: the console maintains targets under one app, and a target
-- can never outlive its application.
CREATE TABLE IF NOT EXISTS deploy_app_update_target (
    id                          BIGINT       NOT NULL,
    uuid                        VARCHAR(36)  NOT NULL,
    tenant_id                   BIGINT       NOT NULL,
    organization_id             BIGINT       NOT NULL DEFAULT 0,
    app_id                      BIGINT       NOT NULL,
    platform                    VARCHAR(16)  NOT NULL,
    architecture                VARCHAR(16)  NOT NULL,
    label                       VARCHAR(120) NOT NULL DEFAULT '',
    supported                   BOOLEAN      NOT NULL DEFAULT TRUE,
    enabled                     BOOLEAN      NOT NULL DEFAULT TRUE,
    delivery_kind               VARCHAR(24)  NOT NULL DEFAULT 'unclassified',
    update_standard             VARCHAR(32)  NOT NULL DEFAULT '',
    provider                    VARCHAR(16)  NOT NULL DEFAULT 'deployments',
    manifest_url                VARCHAR(500) NOT NULL DEFAULT '',
    channel_key                 VARCHAR(24)  NOT NULL DEFAULT 'stable',
    allowed_channels            JSONB        NOT NULL DEFAULT '[]',
    current_version             VARCHAR(64)  NOT NULL DEFAULT '',
    version_code                VARCHAR(64)  NULL,
    download_url                VARCHAR(500) NOT NULL DEFAULT '',
    store_url                   VARCHAR(500) NOT NULL DEFAULT '',
    min_os_version              VARCHAR(32)  NOT NULL DEFAULT '',
    sha256                      VARCHAR(128) NOT NULL DEFAULT '',
    sha512                      VARCHAR(128) NOT NULL DEFAULT '',
    size_bytes                  BIGINT       NULL,
    minimum_supported_version   VARCHAR(64)  NOT NULL DEFAULT '',
    force_update                BOOLEAN      NOT NULL DEFAULT FALSE,
    allow_prerelease            BOOLEAN      NOT NULL DEFAULT FALSE,
    allow_downgrade             BOOLEAN      NOT NULL DEFAULT FALSE,
    require_signature           BOOLEAN      NOT NULL DEFAULT TRUE,
    check_interval_minutes      INTEGER      NOT NULL DEFAULT 240,
    rollout_percentage          INTEGER      NOT NULL DEFAULT 100,
    rollout_state               VARCHAR(16)  NOT NULL DEFAULT 'active',
    release_notes_url           VARCHAR(500) NOT NULL DEFAULT '',
    published_at                TIMESTAMPTZ  NULL,
    created_by                  BIGINT       NULL,
    updated_by                  BIGINT       NULL,
    created_at                  TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at                  TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    deleted_at                  TIMESTAMPTZ  NULL,
    version                     BIGINT       NOT NULL DEFAULT 1,
    CONSTRAINT pk_deploy_app_update_target PRIMARY KEY (id),
    CONSTRAINT uk_deploy_app_update_target_uuid UNIQUE (uuid),
    CONSTRAINT fk_deploy_app_update_target_app FOREIGN KEY (app_id) REFERENCES deploy_app(id),
    CONSTRAINT chk_deploy_app_update_target_platform CHECK (platform IN ('windows', 'macos', 'linux', 'android', 'ios', 'harmonyos', 'docker', 'helm', 'generic')),
    CONSTRAINT chk_deploy_app_update_target_arch CHECK (architecture IN ('x64', 'arm64', 'x86', 'universal')),
    CONSTRAINT chk_deploy_app_update_target_delivery CHECK (delivery_kind IN ('installer', 'store', 'in_app', 'container_image', 'remote_config', 'unclassified')),
    CONSTRAINT chk_deploy_app_update_target_channel CHECK (channel_key IN ('internal', 'nightly', 'beta', 'stable', 'ltc')),
    CONSTRAINT chk_deploy_app_update_target_provider CHECK (provider IN ('deployments', 'external', 'store', 'none')),
    CONSTRAINT chk_deploy_app_update_target_rollout_state CHECK (rollout_state IN ('active', 'paused', 'halted')),
    CONSTRAINT chk_deploy_app_update_target_rollout CHECK (rollout_percentage BETWEEN 0 AND 100),
    CONSTRAINT chk_deploy_app_update_target_interval CHECK (check_interval_minutes BETWEEN 15 AND 1440)
);

CREATE UNIQUE INDEX IF NOT EXISTS uk_deploy_app_update_target_scope
    ON deploy_app_update_target (app_id, platform, architecture)
    WHERE deleted_at IS NULL;

CREATE INDEX IF NOT EXISTS idx_deploy_app_update_target_app
    ON deploy_app_update_target (tenant_id, app_id, platform)
    WHERE deleted_at IS NULL;

COMMENT ON TABLE deploy_app_update_target IS 'Per-application update target: one (app, platform, architecture) triple';
COMMENT ON COLUMN deploy_app_update_target.supported IS 'FALSE records that the application does not ship this platform; a mandatory platform may then hold no target';
COMMENT ON COLUMN deploy_app_update_target.update_standard IS 'Vendor protocol Deploy emits: electron-updater, sparkle, play-store, app-store, oci-registry, ...';
COMMENT ON COLUMN deploy_app_update_target.provider IS 'deployments = manifest generated here; external = served verbatim; store = store metadata only; none = paused';
COMMENT ON COLUMN deploy_app_update_target.minimum_supported_version IS 'Current floor; a release records the floor it enforced when published';
COMMENT ON COLUMN deploy_app_update_target.rollout_state IS 'active offers the release, paused stops new offers, halted also stops adoption by already-offered clients';

-- Append-only release ledger. One row per publication: a newer publication
-- marks the previous row superseded; a rollback marks the rolled-back row and
-- inserts a new row carrying the rollback flag.
CREATE TABLE IF NOT EXISTS deploy_app_update_release (
    id                          BIGINT       NOT NULL,
    uuid                        VARCHAR(36)  NOT NULL,
    tenant_id                   BIGINT       NOT NULL,
    organization_id             BIGINT       NOT NULL DEFAULT 0,
    target_id                   BIGINT       NOT NULL,
    app_id                      BIGINT       NOT NULL,
    platform                    VARCHAR(16)  NOT NULL,
    architecture                VARCHAR(16)  NOT NULL,
    version                     VARCHAR(64)  NOT NULL,
    version_code                VARCHAR(64)  NULL,
    channel_key                 VARCHAR(24)  NOT NULL,
    release_notes               TEXT         NOT NULL DEFAULT '',
    release_notes_url           VARCHAR(500) NOT NULL DEFAULT '',
    download_url                VARCHAR(500) NOT NULL DEFAULT '',
    manifest_url                VARCHAR(500) NOT NULL DEFAULT '',
    sha256                      VARCHAR(128) NOT NULL DEFAULT '',
    sha512                      VARCHAR(128) NOT NULL DEFAULT '',
    size_bytes                  BIGINT       NULL,
    rollout_percentage          INTEGER      NOT NULL DEFAULT 100,
    minimum_supported_version   VARCHAR(64)  NOT NULL DEFAULT '',
    mandatory                   BOOLEAN      NOT NULL DEFAULT FALSE,
    status                      VARCHAR(16)  NOT NULL DEFAULT 'published',
    published_at                TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    published_by                BIGINT       NULL,
    created_at                  TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_deploy_app_update_release PRIMARY KEY (id),
    CONSTRAINT uk_deploy_app_update_release_uuid UNIQUE (uuid),
    CONSTRAINT fk_deploy_app_update_release_target FOREIGN KEY (target_id) REFERENCES deploy_app_update_target(id),
    CONSTRAINT fk_deploy_app_update_release_app FOREIGN KEY (app_id) REFERENCES deploy_app(id),
    CONSTRAINT chk_deploy_app_update_release_channel CHECK (channel_key IN ('internal', 'nightly', 'beta', 'stable', 'ltc')),
    CONSTRAINT chk_deploy_app_update_release_status CHECK (status IN ('published', 'superseded', 'rolled_back')),
    CONSTRAINT chk_deploy_app_update_release_rollout CHECK (rollout_percentage BETWEEN 0 AND 100)
);

CREATE INDEX IF NOT EXISTS idx_deploy_app_update_release_target
    ON deploy_app_update_release (target_id, channel_key, published_at DESC);

CREATE INDEX IF NOT EXISTS idx_deploy_app_update_release_current
    ON deploy_app_update_release (target_id, channel_key)
    WHERE status = 'published';

COMMENT ON TABLE deploy_app_update_release IS 'Append-only per-target publication ledger; operators correct a mistake by publishing again';
COMMENT ON COLUMN deploy_app_update_release.minimum_supported_version IS 'Floor this release enforced at publish time, so raising a later floor never retroactively forces old releases';
COMMENT ON COLUMN deploy_app_update_release.status IS 'published = current, superseded = replaced, rolled_back = explicitly withdrawn';

COMMIT;
