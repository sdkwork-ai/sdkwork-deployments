-- sdkwork:migration
-- id: 0034_deploy_certificate_revocation
-- engine: postgres
-- module: deploy
-- purpose: Reverses 0034_deploy_certificate_revocation.
--
--   Dropping these columns discards the revocation record. The certificates stay
--   `REVOKED` and remain out of the list, but "when and why" is lost — so run this
--   only when the audit trail is expendable.
-- reversible: true
-- rollback: down-migration

DROP INDEX IF EXISTS ix_deploy_certificate_revoked;

ALTER TABLE deploy_certificate
    DROP CONSTRAINT IF EXISTS chk_deploy_certificate_revocation_reason;

ALTER TABLE deploy_certificate
    DROP CONSTRAINT IF EXISTS chk_deploy_certificate_revocation;

ALTER TABLE deploy_certificate
    DROP COLUMN IF EXISTS revocation_reason,
    DROP COLUMN IF EXISTS revoked_at;
