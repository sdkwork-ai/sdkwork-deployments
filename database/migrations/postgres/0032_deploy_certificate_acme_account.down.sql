-- sdkwork:migration
-- id: 0032_deploy_certificate_acme_account
-- engine: postgres
-- module: deploy
-- purpose: Reverses 0032_deploy_certificate_acme_account.
--
--   Dropping the pin returns every order to resolving "the tenant's active
--   account" on demand. Orders keep their own `acme_account_id`, so the account
--   each past order used stays recorded; only the certificate-level binding goes.
-- reversible: true
-- rollback: down-migration

DROP INDEX IF EXISTS ix_deploy_certificate_acme_account;

ALTER TABLE deploy_certificate
    DROP CONSTRAINT IF EXISTS fk_deploy_certificate_acme_account;

ALTER TABLE deploy_certificate
    DROP COLUMN IF EXISTS acme_account_id;
