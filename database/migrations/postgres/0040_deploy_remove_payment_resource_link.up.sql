-- sdkwork:migration
-- id: 0040_deploy_remove_payment_resource_link
-- engine: postgres
-- module: sdkwork-deployments
-- purpose: Remove `payment_account` from the Deploy application resource link.
--   Payment merchants are owned by the payment domain and related to payment
--   application identities many-to-many; they are no longer an application
--   environment binding. Historical payment rows are deleted because the
--   application is not released and their replacement cannot be inferred.
-- reversible: true
-- rollback: down-migration - restores the legacy kind constraint and payment
--   default index; deleted payment rows are not restored.
-- transactional: true
-- lock: ACCESS EXCLUSIVE on deploy_application_resource_link while the CHECK
--   constraint and unused default index are replaced.
-- lock_timeout: 3s
-- statement_timeout: 30s
-- backfill: none - obsolete pre-release payment rows are removed.

BEGIN;

DELETE FROM deploy_application_resource_link
WHERE resource_kind = 'payment_account';

DROP INDEX IF EXISTS uk_deploy_application_resource_link_default;

ALTER TABLE deploy_application_resource_link
    DROP CONSTRAINT IF EXISTS chk_deploy_application_resource_link_kind;
ALTER TABLE deploy_application_resource_link
    ADD CONSTRAINT chk_deploy_application_resource_link_kind
    CHECK (resource_kind IN ('official_account', 'mini_program'));

ALTER TABLE deploy_application_resource_link
    DROP CONSTRAINT IF EXISTS chk_deploy_application_resource_link_default_kind;
ALTER TABLE deploy_application_resource_link
    ADD CONSTRAINT chk_deploy_application_resource_link_default_kind
    CHECK (NOT is_default);

COMMENT ON COLUMN deploy_application_resource_link.resource_kind IS
    '渠道账号类型：official_account（公众号）| mini_program（小程序）；支付账号由 payment 域维护';
COMMENT ON COLUMN deploy_application_resource_link.is_default IS
    '已废弃：Deploy 的渠道绑定为单实例；支付关联的默认/优先级由 payment 域维护；恒为 FALSE';
COMMENT ON TABLE deploy_application_resource_link IS
    '部署应用在某环境下的公众号/小程序绑定；支付应用身份、支付商户和支付产品关联由 payment 域维护';

COMMIT;
