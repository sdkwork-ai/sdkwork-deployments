-- sdkwork:migration
-- id: 0032_deploy_certificate_acme_account
-- engine: postgres
-- module: deploy
-- purpose: Bind a certificate to the ACME account it is issued under, so every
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
-- reversible: true
-- rollback: 0031_deploy_certificate_acme_account.down.sql
-- transactional: true
-- lock: ACCESS EXCLUSIVE on deploy_certificate
-- lock_timeout: 2s
-- statement_timeout: 30s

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
