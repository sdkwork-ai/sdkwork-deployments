-- sdkwork:migration
-- id: 0041_deploy_channel_link_stable_account_id
-- engine: postgres
-- module: sdkwork-deployments
-- purpose: Make the Deploy channel binding reference the IAM resource-account
--   stable id instead of a copied provider AppID. The display snapshot keeps
--   metadata.appId; OAuth resolution reads the live IAM account row.
-- reversible: true
-- rollback: down-migration - restores metadata.appId into resource_ref where
--   available. Rows without a snapshot are not reconstructable.
-- transactional: true
-- lock: ACCESS EXCLUSIVE on deploy_application_resource_link for the rewrite.
-- lock_timeout: 3s
-- statement_timeout: 30s
-- backfill: accountId/sourceAccountId from the binding metadata; rows without
--   an IAM account id are removed because the release has not shipped.

BEGIN;

UPDATE deploy_application_resource_link
SET resource_ref = COALESCE(
        NULLIF(btrim(metadata ->> 'accountId'), ''),
        NULLIF(btrim(metadata ->> 'sourceAccountId'), '')
    ),
    updated_at = NOW(),
    version = version + 1
WHERE resource_kind IN ('official_account', 'mini_program')
  AND COALESCE(
        NULLIF(btrim(metadata ->> 'accountId'), ''),
        NULLIF(btrim(metadata ->> 'sourceAccountId'), '')
    ) IS NOT NULL
  AND resource_ref <> COALESCE(
        NULLIF(btrim(metadata ->> 'accountId'), ''),
        NULLIF(btrim(metadata ->> 'sourceAccountId'), '')
    );

DELETE FROM deploy_application_resource_link
WHERE resource_kind IN ('official_account', 'mini_program')
  AND COALESCE(
        NULLIF(btrim(metadata ->> 'accountId'), ''),
        NULLIF(btrim(metadata ->> 'sourceAccountId'), '')
    ) IS NULL;

COMMENT ON COLUMN deploy_application_resource_link.resource_ref IS
    'IAM 渠道账号稳定 ID（iam_oauth_resource_account.id）；AppID 仅保存在 metadata.appId 展示快照中';
COMMENT ON COLUMN deploy_application_resource_link.metadata IS
    '渠道账号展示快照（含 appId、accountId）与登录授权配置；AppID 的权威来源是 IAM 账号';

COMMIT;
