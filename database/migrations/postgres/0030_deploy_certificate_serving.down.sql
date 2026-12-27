-- sdkwork:migration
-- id: 0030_deploy_certificate_serving
-- engine: postgres
-- module: deploy
-- purpose: Reverses 0030_deploy_certificate_serving.
--
--   Dropping `enabled` returns the edge to ranking every certificate by expiry,
--   which is the behaviour that existed before the switch. The archive rows and
--   their files are untouched: the switch is a preference, not stored material.
-- reversible: true
-- rollback: down-migration

DROP INDEX IF EXISTS ix_deploy_certificate_archive_certificate_version;

ALTER TABLE deploy_certificate_archive
    DROP COLUMN IF EXISTS enabled;
