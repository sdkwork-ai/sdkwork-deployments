-- sdkwork:migration
-- id: 0036_deploy_ca_profile_custom_authority
-- engine: postgres
-- module: deploy
-- purpose: Allow a CA profile that is not one of the two public authorities.
--
--   The profile columns were constrained to exactly `LETS_ENCRYPT_STAGING` and
--   `LETS_ENCRYPT_PRODUCTION`. That made the platform unable to register any other
--   authority — an internal PKI, an enterprise CA (step-ca), or a controlled test CA —
--   which a multi-tenant product cannot ship with: an on-premises customer's
--   certificates have to come from the customer's own CA.
--
--   The shape is kept rather than the value list: a profile is still a short uppercase
--   identifier, so the row stays readable and indexable, but the set is open. The
--   directory and profile are still validated against each other in code, and only for
--   the two profiles whose canonical directory is known.
--
-- reversible: true
-- rollback: 0036_deploy_ca_profile_custom_authority.down.sql
-- transactional: true
-- lock: ACCESS EXCLUSIVE on deploy_acme_account, deploy_certificate
-- lock_timeout: 2s
-- statement_timeout: 30s

ALTER TABLE deploy_acme_account
    DROP CONSTRAINT IF EXISTS chk_deploy_acme_account_profile;

ALTER TABLE deploy_acme_account
    ADD CONSTRAINT chk_deploy_acme_account_profile
    CHECK (ca_profile ~ '^[A-Z][A-Z0-9_]{1,31}$');

ALTER TABLE deploy_certificate
    DROP CONSTRAINT IF EXISTS chk_deploy_certificate_ca_profile;

ALTER TABLE deploy_certificate
    ADD CONSTRAINT chk_deploy_certificate_ca_profile
    CHECK (ca_profile ~ '^[A-Z][A-Z0-9_]{1,31}$');
