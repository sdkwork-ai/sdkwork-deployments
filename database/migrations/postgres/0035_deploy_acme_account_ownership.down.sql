-- sdkwork:migration
-- id: 0035_deploy_acme_account_ownership
-- engine: postgres
-- module: deploy
-- purpose: Reverses 0035_deploy_acme_account_ownership.
--
--   Dropping ownership returns every account to the pre-migration state where a
--   tenant's accounts are interchangeable. That means user-initiated issuance can once
--   again silently use the platform account, and the "register your own account first"
--   requirement can no longer be enforced — so run this only while that behaviour is
--   acceptable again.
-- reversible: true
-- rollback: down-migration

DROP INDEX IF EXISTS ix_deploy_acme_account_owner;
DROP INDEX IF EXISTS uk_deploy_acme_account_user_owner;
DROP INDEX IF EXISTS uk_deploy_acme_account_org_owner;
DROP INDEX IF EXISTS uk_deploy_acme_account_default;

ALTER TABLE deploy_acme_account
    DROP CONSTRAINT IF EXISTS chk_deploy_acme_account_default_kind;

ALTER TABLE deploy_acme_account
    DROP CONSTRAINT IF EXISTS chk_deploy_acme_account_owner_pairing;

ALTER TABLE deploy_acme_account
    DROP CONSTRAINT IF EXISTS chk_deploy_acme_account_owner_kind;

ALTER TABLE deploy_acme_account
    DROP COLUMN IF EXISTS is_default,
    DROP COLUMN IF EXISTS owner_user_id,
    DROP COLUMN IF EXISTS owner_organization_id,
    DROP COLUMN IF EXISTS owner_kind;
