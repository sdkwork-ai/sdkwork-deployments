-- sdkwork:migration
-- id: 0036_deploy_ca_profile_custom_authority
-- engine: postgres
-- module: deploy
-- purpose: Reverses 0036_deploy_ca_profile_custom_authority.
--
--   Re-narrowing the profile set fails if any row already names a custom authority, so
--   the accounts and certificates using one must be retired first. That is deliberate:
--   silently rewriting their profile would misreport which CA issued them.
-- reversible: true
-- rollback: down-migration

ALTER TABLE deploy_acme_account
    DROP CONSTRAINT IF EXISTS chk_deploy_acme_account_profile;

ALTER TABLE deploy_acme_account
    ADD CONSTRAINT chk_deploy_acme_account_profile
    CHECK (ca_profile IN ('LETS_ENCRYPT_STAGING', 'LETS_ENCRYPT_PRODUCTION'));

ALTER TABLE deploy_certificate
    DROP CONSTRAINT IF EXISTS chk_deploy_certificate_ca_profile;

ALTER TABLE deploy_certificate
    ADD CONSTRAINT chk_deploy_certificate_ca_profile
    CHECK (ca_profile IN ('LETS_ENCRYPT_STAGING', 'LETS_ENCRYPT_PRODUCTION'));
