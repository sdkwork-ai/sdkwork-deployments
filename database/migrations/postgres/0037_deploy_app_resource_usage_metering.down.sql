-- sdkwork:migration
-- id: 0037_deploy_app_resource_usage_metering
-- engine: postgres
-- module: deploy
-- purpose: Reverses 0037_deploy_app_resource_usage_metering.
--
--   Drops the snapshot and pull-ledger tables first (both are rebuildable
--   evidence, but dropping them is still a data loss — snapshot history and
--   coverage gaps are the product of this migration), then the structured
--   attribution columns, then the mapping table. Facts in deploy_usage_event
--   themselves are untouched: removing the columns only loses the indexed
--   hostname mirror, attribution_json still carries the legacy values.
--
-- reversible: true
-- rollback: down-migration

DROP TABLE IF EXISTS deploy_app_storage_snapshot;
DROP TABLE IF EXISTS deploy_cdn_usage_pull_run;

DROP INDEX IF EXISTS idx_deploy_usage_event_cdn_domain_period;
DROP INDEX IF EXISTS idx_deploy_usage_event_hostname_period;

ALTER TABLE deploy_usage_event
    DROP CONSTRAINT IF EXISTS ck_deploy_usage_event_cdn_provider,
    DROP CONSTRAINT IF EXISTS fk_deploy_usage_event_cdn_domain,
    DROP COLUMN IF EXISTS provider_account_id,
    DROP COLUMN IF EXISTS cdn_provider,
    DROP COLUMN IF EXISTS cdn_domain_id,
    DROP COLUMN IF EXISTS hostname_ascii;

DROP TABLE IF EXISTS deploy_cdn_domain;
