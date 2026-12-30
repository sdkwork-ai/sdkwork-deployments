-- sdkwork:migration
-- id: 0044_deploy_baseline_reconcile
-- engine: postgres
-- module: deploy
-- purpose: Reconcile certificate serving/acme/revocation indexes and the ACME account FK skipped by the consolidated baseline.
-- reversible: false
-- rollback: forward-fix (reconciles schema objects skipped by baseline coverage; removing them would restore the drifted schema)
-- transactional: true
-- lock: table
-- lock_timeout: 5s
-- statement_timeout: 60s

BEGIN;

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

ALTER TABLE deploy_certificate_archive
    ADD COLUMN IF NOT EXISTS enabled BOOLEAN;

-- The list read model filters and projects on the served version's row, so the
-- covering index keeps that lookup from scanning the archive table.
CREATE INDEX IF NOT EXISTS ix_deploy_certificate_archive_certificate_version
    ON deploy_certificate_archive (tenant_id, certificate_version_id);

--          later order for it reuses that account.
--
--   Orders already record `acme_account_id`, but the certificate did not: each
--   order re-resolved "the tenant's active account", preferring the production
--   profile and then the most recently updated row. Two consequences:
--
--   * Creating a second account could silently take over the issuance of
--     certificates that already exist, because nothing pinned them.
--   * The CA's per-account rate limits and history became unattributable: a
--     certificate could spend one account's budget while looking like it spent
--     another's.
--
--   The column is nullable: a certificate created before this migration has no
--   pin, resolves once on its next order, and is pinned from then on. Making it
--   NOT NULL would fail on every existing row for no benefit.
--

ALTER TABLE deploy_certificate
    ADD COLUMN IF NOT EXISTS acme_account_id BIGINT;

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint WHERE conname = 'fk_deploy_certificate_acme_account'
    ) THEN
        -- `ON DELETE RESTRICT`: an account still backing certificates must not be
        -- deleted out from under them. Retiring it (`status`) is the supported
        -- path, and it fails renewals loudly instead of silently repointing them.
        ALTER TABLE deploy_certificate
            ADD CONSTRAINT fk_deploy_certificate_acme_account
            FOREIGN KEY (acme_account_id) REFERENCES deploy_acme_account (id)
            ON DELETE RESTRICT;
    END IF;
END $$;

-- Resolution reads the pin per order, and the "which certificates use this
-- account" audit walks it backwards.
CREATE INDEX IF NOT EXISTS ix_deploy_certificate_acme_account
    ON deploy_certificate (tenant_id, acme_account_id)
    WHERE acme_account_id IS NOT NULL;

-- Backfill existing certificates onto the account their latest order used.
--
-- This is what keeps an installation's behaviour unchanged across the migration:
-- a certificate that was being issued under some account keeps issuing under that
-- same account, instead of being re-resolved to whatever row sorts first now.
UPDATE deploy_certificate c
   SET acme_account_id = latest.acme_account_id
  FROM (
        SELECT DISTINCT ON (o.certificate_id)
               o.certificate_id, o.acme_account_id
          FROM deploy_certificate_order o
         WHERE o.acme_account_id IS NOT NULL
         ORDER BY o.certificate_id, o.id DESC
  ) AS latest
 WHERE c.id = latest.certificate_id
   AND c.acme_account_id IS NULL;

--
--   `deploy_certificate.status` already allows `REVOKED`, and the list query already
--   excludes revoked rows. What was missing is the record itself: without a timestamp
--   and a reason, "this certificate is gone from the list" is indistinguishable from
--   "someone deleted it", and an operator cannot answer the one question an audit
--   asks — was it revoked, when, and why.
--
--   The reason is a closed set rather than free text: it is forwarded to the CA as a
--   revocation reason code, and a CA that receives an unknown code rejects the whole
--   revocation.
--

ALTER TABLE deploy_certificate
    ADD COLUMN IF NOT EXISTS revoked_at TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS revocation_reason VARCHAR(32);

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint WHERE conname = 'chk_deploy_certificate_revocation'
    ) THEN
        -- Both columns are set together or neither is: a reason without a timestamp
        -- cannot be ordered in an audit, and a timestamp without a reason cannot be
        -- explained.
        ALTER TABLE deploy_certificate
            ADD CONSTRAINT chk_deploy_certificate_revocation
            CHECK (
                (revoked_at IS NULL AND revocation_reason IS NULL)
                OR (revoked_at IS NOT NULL AND revocation_reason IS NOT NULL)
            );
    END IF;
END $$;

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint WHERE conname = 'chk_deploy_certificate_revocation_reason'
    ) THEN
        -- RFC 5280 reason codes, restricted to the ones a certificate lifecycle here
        -- can honestly claim.
        ALTER TABLE deploy_certificate
            ADD CONSTRAINT chk_deploy_certificate_revocation_reason
            CHECK (
                revocation_reason IS NULL
                OR revocation_reason IN (
                    'KEY_COMPROMISE',
                    'AFFILIATION_CHANGED',
                    'SUPERSEDED',
                    'CESSATION_OF_OPERATION',
                    'PRIVILEGE_WITHDRAWN'
                )
            );
    END IF;
END $$;

-- Revocation is also how a certificate leaves service, so the rows an operator asks
-- about are the revoked ones.
CREATE INDEX IF NOT EXISTS ix_deploy_certificate_revoked
    ON deploy_certificate (tenant_id, revoked_at DESC)
    WHERE revoked_at IS NOT NULL;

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

COMMIT;
