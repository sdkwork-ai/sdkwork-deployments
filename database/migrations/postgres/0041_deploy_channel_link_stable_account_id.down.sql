-- sdkwork:migration
-- id: 0041_deploy_channel_link_stable_account_id
-- engine: postgres
-- module: sdkwork-deployments
-- purpose: Restore metadata.appId as resource_ref for channel links where the
--   snapshot exists. Links without a snapshot are left unchanged.
-- reversible: true
-- rollback: down-migration - restores the copied AppID resource reference.
-- transactional: true

BEGIN;

UPDATE deploy_application_resource_link
SET resource_ref = NULLIF(btrim(metadata ->> 'appId'), ''),
    updated_at = NOW(),
    version = version + 1
WHERE resource_kind IN ('official_account', 'mini_program')
  AND NULLIF(btrim(metadata ->> 'appId'), '') IS NOT NULL;

COMMENT ON COLUMN deploy_application_resource_link.resource_ref IS
    '提供方侧标识：公众号/小程序的 AppID';

COMMIT;
