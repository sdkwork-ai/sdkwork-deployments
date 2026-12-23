-- sdkwork:migration
-- id: 0040_deploy_remove_payment_resource_link
-- engine: postgres
-- module: sdkwork-deployments
-- purpose: Restore the legacy resource-link shape; deleted payment rows are
--   not restored because the replacement relationship is payment-owned.
-- reversible: true
-- rollback: down-migration - restores the legacy kind constraint and default index.
-- transactional: true

BEGIN;

ALTER TABLE deploy_application_resource_link
    DROP CONSTRAINT IF EXISTS chk_deploy_application_resource_link_default_kind;
ALTER TABLE deploy_application_resource_link
    ADD CONSTRAINT chk_deploy_application_resource_link_default_kind
    CHECK (NOT is_default OR resource_kind = 'payment_account');

ALTER TABLE deploy_application_resource_link
    DROP CONSTRAINT IF EXISTS chk_deploy_application_resource_link_kind;
ALTER TABLE deploy_application_resource_link
    ADD CONSTRAINT chk_deploy_application_resource_link_kind
    CHECK (resource_kind IN ('official_account', 'mini_program', 'payment_account'));

CREATE UNIQUE INDEX IF NOT EXISTS uk_deploy_application_resource_link_default
    ON deploy_application_resource_link (app_id, env_key, COALESCE(provider_code, ''))
    WHERE is_default AND resource_kind = 'payment_account' AND deleted_at IS NULL;

COMMENT ON COLUMN deploy_application_resource_link.resource_kind IS
    '账号类型：official_account（公众号）| mini_program（小程序）| payment_account（支付账号）';

COMMIT;
