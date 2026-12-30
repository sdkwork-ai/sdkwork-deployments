-- sdkwork:migration
-- id: 0045_deploy_retire_domain_verification_file
-- engine: postgres
-- module: deploy
-- purpose: Retire deploy_domain_verification_file. Verification file
--   publication is owned by deploy_dns_zone_verification_file (scoped by
--   hostname through migration 0039); no runtime reader or writer ever used
--   the parallel domain-level table.
-- reversible: false
-- rollback: forward-fix
-- transactional: true
-- lock: exclusive
-- lock_timeout: 2s
-- statement_timeout: 30s

BEGIN;

DROP TABLE IF EXISTS deploy_domain_verification_file;

COMMIT;
