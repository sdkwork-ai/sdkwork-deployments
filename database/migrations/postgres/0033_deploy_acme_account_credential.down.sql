-- sdkwork:migration
-- id: 0033_deploy_acme_account_credential
-- engine: postgres
-- module: deploy
-- purpose: Reverses 0033_deploy_acme_account_credential.
--
--   Dropping the table discards the CA account credentials, so the next issuance
--   registers a new account with the CA. That is exactly the failure the table
--   exists to prevent; run this only when the CA accounts are expendable.
-- reversible: true
-- rollback: down-migration

DROP TABLE IF EXISTS deploy_acme_account_credential;
