-- sdkwork:migration
-- id: 0047_deploy_application_resource_link_sdkwork_im
-- engine: postgres
-- module: deploy
-- purpose: Revert the `sdkwork_im` resource kind.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: ACCESS EXCLUSIVE on deploy_application_resource_link
-- lock_timeout: 3s
-- statement_timeout: 30s

BEGIN;

DELETE FROM deploy_application_resource_link
WHERE resource_kind = 'sdkwork_im';

ALTER TABLE deploy_application_resource_link
    DROP CONSTRAINT IF EXISTS chk_deploy_application_resource_link_kind;
ALTER TABLE deploy_application_resource_link
    ADD CONSTRAINT chk_deploy_application_resource_link_kind
    CHECK (resource_kind IN ('official_account', 'mini_program'));

DROP INDEX IF EXISTS uk_deploy_application_resource_link_single;
CREATE UNIQUE INDEX uk_deploy_application_resource_link_single
    ON deploy_application_resource_link (app_id, env_key, resource_kind)
    WHERE resource_kind IN ('official_account', 'mini_program')
      AND deleted_at IS NULL;

COMMENT ON COLUMN deploy_application_resource_link.resource_kind IS
    '应用账号绑定类型：official_account（公众号）、mini_program（小程序）；支付账号由 payment 域维护';

COMMIT;
