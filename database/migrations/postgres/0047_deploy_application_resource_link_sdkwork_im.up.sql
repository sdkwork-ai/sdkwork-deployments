-- sdkwork:migration
-- id: 0047_deploy_application_resource_link_sdkwork_im
-- engine: postgres
-- module: deploy
-- purpose: Add `sdkwork_im` as a single-instance application resource link
--   kind so every deploy_app environment can bind one SDKWork IM Cloud
--   application association (`resource_ref` = IM Cloud application_id) and
--   resolve it directly.
-- reversible: true
-- rollback: down-migration - removes sdkwork_im bindings and restores the two
--   channel kinds.
-- transactional: true
-- lock: ACCESS EXCLUSIVE on deploy_application_resource_link while the CHECK
--   constraint and single-instance index are rebuilt.
-- lock_timeout: 3s
-- statement_timeout: 30s
-- backfill: none - sdkwork_im bindings are created through the resource_link API.

BEGIN;

ALTER TABLE deploy_application_resource_link
    DROP CONSTRAINT IF EXISTS chk_deploy_application_resource_link_kind;
ALTER TABLE deploy_application_resource_link
    ADD CONSTRAINT chk_deploy_application_resource_link_kind
    CHECK (resource_kind IN ('official_account', 'mini_program', 'sdkwork_im'));

DROP INDEX IF EXISTS uk_deploy_application_resource_link_single;
CREATE UNIQUE INDEX uk_deploy_application_resource_link_single
    ON deploy_application_resource_link (app_id, env_key, resource_kind)
    WHERE resource_kind IN ('official_account', 'mini_program', 'sdkwork_im')
      AND deleted_at IS NULL;

COMMENT ON COLUMN deploy_application_resource_link.resource_kind IS
    '应用账号绑定类型：official_account（公众号）、mini_program（小程序）、sdkwork_im（SDKWork IM Cloud 应用关联）；支付账号由 payment 域维护';

COMMIT;
