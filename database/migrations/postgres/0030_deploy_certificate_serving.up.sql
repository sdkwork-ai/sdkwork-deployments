-- sdkwork:migration
-- id: 0030_deploy_certificate_serving
-- engine: postgres
-- module: deploy
-- purpose: Record whether the edge serves a certificate, so one name can be
--          covered by several certificates without guessing which one answers.
--
--   Until now the edge ranked every published certificate by expiry and served
--   the newest. That cannot express intent: an operator may publish a
--   replacement for a staging name, or hold one until its DNS settles, without
--   wanting it to answer the moment it is signed. It also let a long-lived older
--   certificate keep outranking a newer one indefinitely.
--
--   `enabled` is the switch. It lives on the served version's archive row
--   because that is the row the archive wrote and the same row the edge's
--   `state.json` describes. `NULL` means "never switched" and reads as enabled,
--   so every row that exists today keeps serving exactly as it does now.
--
-- reversible: true
-- rollback: 0030_deploy_certificate_serving.down.sql
-- transactional: true
-- lock: ACCESS EXCLUSIVE on deploy_certificate_archive
-- lock_timeout: 2s
-- statement_timeout: 30s

ALTER TABLE deploy_certificate_archive
    ADD COLUMN IF NOT EXISTS enabled BOOLEAN;

-- The list read model filters and projects on the served version's row, so the
-- covering index keeps that lookup from scanning the archive table.
CREATE INDEX IF NOT EXISTS ix_deploy_certificate_archive_certificate_version
    ON deploy_certificate_archive (tenant_id, certificate_version_id);
