-- sdkwork:migration
-- id: 0038_deploy_organization_usage_daily
-- engine: postgres
-- module: deploy
-- purpose: Reverses 0038_deploy_organization_usage_daily.
--
-- reversible: true
-- rollback: down-migration

DROP TABLE IF EXISTS deploy_organization_usage_daily;
