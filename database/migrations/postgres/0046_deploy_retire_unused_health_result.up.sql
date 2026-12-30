-- sdkwork:migration
-- id: 0046_deploy_retire_unused_health_result
-- engine: postgres
-- module: deployments
-- purpose: Retire deploy_health_result. Health checks are persisted on
--   deploy_health_check and served directly from that table; no runtime reader
--   or writer ever used the per-probe result child table.
-- reversible: false
-- rollback: forward-fix
-- transactional: true
-- lock: exclusive
-- lock_timeout: 2s
-- statement_timeout: 30s

BEGIN;

DROP TABLE IF EXISTS deploy_health_result;

COMMIT;
