-- sdkwork:migration
-- id: 0035_deploy_acme_account_ownership
-- engine: postgres
-- module: deploy
-- purpose: Give every CA account an owner, at the three levels a multi-tenant SaaS
--          actually has: the platform, an organization, or one user.
--
--   Until now a tenant's accounts were interchangeable: order creation picked "the
--   production-profile active account, then the most recently updated one". That is
--   wrong for a multi-tenant cloud in three visible ways.
--
--   * An administrator issuing from the console, an organization issuing for a shared
--     domain, and an end user issuing for their own domain ended up on whichever row
--     sorted first. Three different responsibilities shared one residency rule.
--   * A customer could never be *required* to register an account, because having none
--     still worked: the platform silently answered for them.
--   * Rate limits and expiry notices are attributed per CA account. Sharing one row means
--     one customer's retry storm spends another's quota, and every customer's renewal
--     warning lands in the operator's mailbox.
--
--   The model below makes ownership explicit and enforceable:
--
--   * `PLATFORM` — the deployment's own account; exactly one is the default per
--     authority, and it is what administration-surface issuance uses.
--   * `ORGANIZATION` — belongs to one organization; shared by that organization's members.
--   * `USER` — belongs to one user.
--
-- reversible: true
-- rollback: 0035_deploy_acme_account_ownership.down.sql
-- transactional: true
-- lock: ACCESS EXCLUSIVE on deploy_acme_account
-- lock_timeout: 2s
-- statement_timeout: 30s

ALTER TABLE deploy_acme_account
    ADD COLUMN IF NOT EXISTS owner_kind VARCHAR(16) NOT NULL DEFAULT 'PLATFORM',
    ADD COLUMN IF NOT EXISTS owner_organization_id BIGINT,
    ADD COLUMN IF NOT EXISTS owner_user_id BIGINT,
    ADD COLUMN IF NOT EXISTS is_default BOOLEAN NOT NULL DEFAULT FALSE;

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint WHERE conname = 'chk_deploy_acme_account_owner_kind'
    ) THEN
        ALTER TABLE deploy_acme_account
            ADD CONSTRAINT chk_deploy_acme_account_owner_kind
            CHECK (owner_kind IN ('PLATFORM', 'ORGANIZATION', 'USER'));
    END IF;
END $$;

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint WHERE conname = 'chk_deploy_acme_account_owner_pairing'
    ) THEN
        -- Exactly one owner column is populated, and it matches the kind. A half-set
        -- owner is unreachable (no one can look it up) or over-shared (everyone can).
        ALTER TABLE deploy_acme_account
            ADD CONSTRAINT chk_deploy_acme_account_owner_pairing
            CHECK (
                (owner_kind = 'PLATFORM'
                    AND owner_organization_id IS NULL AND owner_user_id IS NULL)
                OR (owner_kind = 'ORGANIZATION'
                    AND owner_organization_id IS NOT NULL AND owner_user_id IS NULL)
                OR (owner_kind = 'USER'
                    AND owner_user_id IS NOT NULL AND owner_organization_id IS NULL)
            );
    END IF;
END $$;

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint WHERE conname = 'chk_deploy_acme_account_default_kind'
    ) THEN
        -- "The default account" is a platform concept: an organization or user row being
        -- the default would make administration issuance depend on a customer's record.
        ALTER TABLE deploy_acme_account
            ADD CONSTRAINT chk_deploy_acme_account_default_kind
            CHECK (NOT is_default OR owner_kind = 'PLATFORM');
    END IF;
END $$;

-- Backfill: every account that exists today is the deployment's, and it is the default,
-- because that is exactly how it was being used.
UPDATE deploy_acme_account
   SET owner_kind = 'PLATFORM',
       owner_organization_id = NULL,
       owner_user_id = NULL,
       is_default = TRUE
 WHERE owner_kind = 'PLATFORM'
   AND deleted_at IS NULL;

-- One default per authority. A second default reintroduces the ambiguity this removes.
CREATE UNIQUE INDEX IF NOT EXISTS uk_deploy_acme_account_default
    ON deploy_acme_account (tenant_id, ca_profile)
    WHERE is_default AND deleted_at IS NULL;

-- One ACTIVE account per owner per authority. Two rows for one owner is the same
-- ambiguity one level down, and it is what made "which account signs" unknowable.
CREATE UNIQUE INDEX IF NOT EXISTS uk_deploy_acme_account_org_owner
    ON deploy_acme_account (tenant_id, ca_profile, owner_organization_id)
    WHERE owner_kind = 'ORGANIZATION' AND status = 'ACTIVE' AND deleted_at IS NULL;

CREATE UNIQUE INDEX IF NOT EXISTS uk_deploy_acme_account_user_owner
    ON deploy_acme_account (tenant_id, ca_profile, owner_user_id)
    WHERE owner_kind = 'USER' AND status = 'ACTIVE' AND deleted_at IS NULL;

CREATE INDEX IF NOT EXISTS ix_deploy_acme_account_owner
    ON deploy_acme_account (tenant_id, owner_kind, owner_organization_id, owner_user_id)
    WHERE deleted_at IS NULL;
