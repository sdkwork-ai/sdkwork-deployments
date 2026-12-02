-- sdkwork:migration
-- id: 0028_app_update_targets
-- engine: postgres
-- module: deploy
-- description: Rollback for 0028_app_update_targets. Drops the release ledger
--   first, then the target table, so no row survives a missing parent.
-- reversible: true
-- rollback: re-apply 0028_app_update_targets.up.sql
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 60s

BEGIN;

DROP TABLE IF EXISTS deploy_app_update_release;
DROP TABLE IF EXISTS deploy_app_update_target;

COMMIT;
