-- sdkwork:migration
-- id: 0031_deploy_domain_dns_record_verification
-- engine: postgres
-- module: deploy
-- description: Records whether public DNS actually answers with a stored
--   resolution record.
--
--   Until now creation went straight to the provider, so a zone with no bound
--   cloud account could not store a record at all: the request failed with
--   40001 before anything was written, and an operator who had not yet
--   attached a provider lost the record they had just typed. Storage and
--   publication are two different capabilities, and the row is the durable
--   one.
--
--   `verification_status` is the second axis. `record_status` (0003) says
--   whether the provider's own pause switch is on; it says nothing about
--   whether the outside world can resolve the name. This column is filled by
--   an explicit check against public DNS and defaults to 'UNVERIFIED', so
--   every row that exists today keeps reading as "not checked yet" and no
--   backfill is required.
--
--   `verification_at` is the instant of the last check and
--   `verification_message` is the resolver's own words when a check found
--   nothing, kept apart from the status so a transient resolver failure is
--   not recorded as "the record is wrong".
-- reversible: true
-- rollback: down-migration drops verification_status, verification_at, and verification_message
-- transactional: true
-- lock: access-exclusive on deploy_domain_dns_record
-- lock_timeout: 2s
-- statement_timeout: 30s

ALTER TABLE deploy_domain_dns_record
    ADD COLUMN IF NOT EXISTS verification_status VARCHAR(16) NOT NULL DEFAULT 'UNVERIFIED';

ALTER TABLE deploy_domain_dns_record
    ADD COLUMN IF NOT EXISTS verification_at TIMESTAMPTZ;

ALTER TABLE deploy_domain_dns_record
    ADD COLUMN IF NOT EXISTS verification_message VARCHAR(512);

COMMENT ON COLUMN deploy_domain_dns_record.verification_status IS
    '公共 DNS 验证状态：UNVERIFIED / VERIFIED / MISMATCHED / UNREACHABLE';

COMMENT ON COLUMN deploy_domain_dns_record.verification_at IS
    '最近一次公共 DNS 验证时间；从未验证时为 NULL';

COMMENT ON COLUMN deploy_domain_dns_record.verification_message IS
    '最近一次验证未通过时解析器返回的原因摘要';

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1
        FROM pg_constraint
        WHERE conrelid = 'deploy_domain_dns_record'::regclass
          AND conname = 'chk_deploy_domain_dns_record_verification_status'
    ) THEN
        ALTER TABLE deploy_domain_dns_record
            ADD CONSTRAINT chk_deploy_domain_dns_record_verification_status
            CHECK (verification_status IN ('UNVERIFIED', 'VERIFIED', 'MISMATCHED', 'UNREACHABLE'));
    END IF;
END
$$;
