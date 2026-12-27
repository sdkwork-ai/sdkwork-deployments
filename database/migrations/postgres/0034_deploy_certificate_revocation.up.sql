-- sdkwork:migration
-- id: 0034_deploy_certificate_revocation
-- engine: postgres
-- module: deploy
-- purpose: Record when and why a certificate was revoked.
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
-- reversible: true
-- rollback: 0034_deploy_certificate_revocation.down.sql
-- transactional: true
-- lock: ACCESS EXCLUSIVE on deploy_certificate
-- lock_timeout: 2s
-- statement_timeout: 30s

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
