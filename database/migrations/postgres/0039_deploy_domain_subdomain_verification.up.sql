-- sdkwork:migration
-- id: 0039_deploy_domain_subdomain_verification
-- engine: postgres
-- module: deploy
-- purpose: Scope verification files to a hostname while preserving existing zone-level rows.
-- reversible: true
-- rollback: down-migration removes subdomain-only rows and the publication metadata.
-- transactional: true
-- lock: access-exclusive on deploy_dns_zone_verification_file
-- lock_timeout: 2s
-- statement_timeout: 30s

ALTER TABLE deploy_dns_zone_verification_file
    DROP CONSTRAINT IF EXISTS uk_deploy_dns_zone_verification_file_name;
ALTER TABLE deploy_dns_zone_verification_file
    ADD COLUMN IF NOT EXISTS hostname_id BIGINT,
    ADD COLUMN IF NOT EXISTS hostname_key BIGINT NOT NULL DEFAULT 0,
    ADD COLUMN IF NOT EXISTS hostname_ascii VARCHAR(253);

-- Existing rows are zone-wide (key 0), and all of them remain readable.
CREATE UNIQUE INDEX IF NOT EXISTS uk_deploy_dns_zone_verification_host_file
    ON deploy_dns_zone_verification_file (zone_id, hostname_key, file_name);
CREATE INDEX IF NOT EXISTS idx_deploy_dns_zone_verification_hostname
    ON deploy_dns_zone_verification_file (hostname_id) WHERE hostname_id IS NOT NULL;

COMMENT ON COLUMN deploy_dns_zone_verification_file.hostname_key IS
    'Bound domain id, -1 for DNS-only subdomain, 0 for legacy zone-level publication.';
COMMENT ON COLUMN deploy_dns_zone_verification_file.hostname_ascii IS
    'Exact lower-case publication owner for DNS rows independent of deploy_domain.';

CREATE TABLE IF NOT EXISTS deploy_domain_verification_file (
    file_id BIGINT NOT NULL PRIMARY KEY,
    tenant_id BIGINT NOT NULL,
    hostname_id BIGINT NOT NULL,
    token VARCHAR(64) NOT NULL,
    owner_txt VARCHAR(253) NOT NULL,
    expires_at TIMESTAMPTZ NOT NULL,
    created_by BIGINT,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
