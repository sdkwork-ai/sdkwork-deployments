-- sdkwork:migration
-- id: 0029_app_update_target_coming_soon
-- engine: postgres
-- module: deploy
-- description: Reverts the coming-soon columns of the application update target ledger.
-- reversible: false
-- rollback: forward-fix (this file is the rollback of 0029)
-- transactional: true
-- lock: access-exclusive
-- lock_timeout: 2s
-- statement_timeout: 30s

BEGIN;

ALTER TABLE deploy_app_update_target
    DROP COLUMN IF EXISTS coming_soon_note,
    DROP COLUMN IF EXISTS coming_soon;

COMMIT;
