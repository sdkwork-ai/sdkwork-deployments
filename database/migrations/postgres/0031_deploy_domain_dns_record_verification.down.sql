-- sdkwork:migration
-- id: 0031_deploy_domain_dns_record_verification
-- engine: postgres
-- module: deploy
-- reversible: true
-- rollback: down-migration drops verification_status, verification_at, and verification_message
-- transactional: true
-- lock: access-exclusive
-- lock_timeout: 5s
-- statement_timeout: 120s

ALTER TABLE deploy_domain_dns_record
    DROP CONSTRAINT IF EXISTS chk_deploy_domain_dns_record_verification_status;

ALTER TABLE deploy_domain_dns_record
    DROP COLUMN IF EXISTS verification_message;

ALTER TABLE deploy_domain_dns_record
    DROP COLUMN IF EXISTS verification_at;

ALTER TABLE deploy_domain_dns_record
    DROP COLUMN IF EXISTS verification_status;
