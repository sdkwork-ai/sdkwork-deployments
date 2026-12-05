-- sdkwork:migration
-- id: 0033_deploy_acme_account_credential
-- engine: postgres
-- module: deploy
-- purpose: Durable ACME CA account credentials, keyed by CA directory.
--
--   The engine's account-store contract is keyed by `directory_url` only — no
--   tenant — so a CA account is deployment-wide, one per CA directory. That shape
--   makes a filesystem store wrong twice over:
--
--   * N replicas would each register their own account with the CA, spending its
--     account-creation limit (Let's Encrypt allows 50 per IP per three hours) and
--     splitting the account history it uses for rate limiting.
--   * The account identity would not follow the database through backup,
--     restore, or migration — a disaster recovery would silently become "a
--     different CA account".
--
--   Credentials are stored encrypted, never in clear text: backups, read
--   replicas, and operator queries all reach this row, and a plaintext account
--   key is equivalent to handing the CA account to anyone who can select it. The
--   key stays in the secret channel, the ciphertext goes here.
--
-- reversible: true
-- rollback: 0033_deploy_acme_account_credential.down.sql
-- transactional: true
-- lock: none (new table)
-- statement_timeout: 30s

CREATE TABLE IF NOT EXISTS deploy_acme_account_credential (
    directory_url           TEXT        NOT NULL,
    -- AES-256-GCM over the serialized ACME account credentials. The key is
    -- derived from the deployment's certificate master key, so this column alone
    -- is useless to whoever reads it.
    credentials_ciphertext  TEXT        NOT NULL,
    created_at              TIMESTAMPTZ NOT NULL,
    updated_at              TIMESTAMPTZ NOT NULL,
    version                 BIGINT      NOT NULL DEFAULT 1,
    CONSTRAINT pk_deploy_acme_account_credential PRIMARY KEY (directory_url),
    CONSTRAINT chk_deploy_acme_account_credential_ciphertext
        CHECK (length(credentials_ciphertext) > 0)
);
