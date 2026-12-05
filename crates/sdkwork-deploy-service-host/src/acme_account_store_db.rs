//! Durable ACME CA account credentials, stored in the control plane's database.
//!
//! # Why the database and not a file
//!
//! The engine's account-store contract is keyed by `directory_url` only — it has no
//! tenant dimension — so a CA account is **deployment-wide**: one per CA directory,
//! shared by every certificate that directory signs. A filesystem store is wrong for
//! that shape in two ways that both show up in production:
//!
//! * **Replicas multiply the account.** Container-local storage is not shared, so N
//!   replicas register N accounts with the CA. Let's Encrypt allows 50 account
//!   registrations per IP per three hours, and the account is what its rate limits
//!   and abuse history are attributed to.
//! * **The account does not follow the data.** A backup, restore, or migration moves
//!   the database; it does not move a container's disk. Disaster recovery would
//!   quietly produce a different CA account.
//!
//! # Why the ciphertext, not the key
//!
//! Backups, read replicas, and operator queries all reach a table. A plaintext
//! account key there is equivalent to handing the CA account to anyone who can run a
//! `SELECT`. The plaintext never leaves this process: the key is derived from the
//! deployment's certificate master key — which already lives in the secret channel —
//! and only the sealed bytes are written.

use std::sync::Arc;

use sdkwork_utils_rust::{aes_gcm_decrypt, aes_gcm_encrypt, derive_aes_256_key};
use sdkwork_webserver_acme_service::{
    AccountCredentials, AcmeAccountStore, AcmeServiceError, AcmeServiceResult,
};
use sqlx::PgPool;

/// Domain separation for the account-credential key.
///
/// Distinct from the material-encryption key so a compromise of one derived key does
/// not hand over the other, even though both derive from the same master secret.
const ACCOUNT_CREDENTIAL_SALT: &[u8] = b"sdkwork-deploy-acme-account";
const ACCOUNT_CREDENTIAL_INFO: &[u8] = b"sdkwork-deploy-acme-account-credentials";

/// Serialized credentials larger than this are refused rather than written.
///
/// The real value is a few hundred bytes; the ceiling exists so a corrupted or
/// hostile serialization cannot bloat every backup of the table.
const MAX_CREDENTIAL_PLAINTEXT_BYTES: usize = 8 * 1024;

/// ACME account credentials persisted per CA directory.
pub struct DatabaseAcmeAccountStore {
    pool: PgPool,
    encryption_key: [u8; 32],
}

impl DatabaseAcmeAccountStore {
    /// Builds a store over `pool`, deriving its encryption key from `master_key`.
    ///
    /// `master_key` is the deployment's existing certificate master key. Passing it
    /// in rather than reading the environment here keeps the secret handling in one
    /// place and lets a test build a store without touching process state.
    pub fn new(pool: PgPool, master_key: &[u8]) -> Arc<Self> {
        Arc::new(Self {
            pool,
            encryption_key: derive_aes_256_key(
                master_key,
                ACCOUNT_CREDENTIAL_SALT,
                ACCOUNT_CREDENTIAL_INFO,
            ),
        })
    }

    /// Seals a credential payload for storage.
    ///
    /// Public so operational tooling can verify that a row it is about to write is
    /// readable under the current master key, without needing the engine's account
    /// type. The trait implementation uses the same function, so the two cannot
    /// disagree.
    pub fn seal(&self, plaintext: &[u8]) -> Result<String, String> {
        if plaintext.len() > MAX_CREDENTIAL_PLAINTEXT_BYTES {
            return Err("ACME account credentials exceed the serialized size limit".to_owned());
        }
        aes_gcm_encrypt(&self.encryption_key, plaintext)
    }

    /// Opens a credential payload previously sealed by [`Self::seal`].
    pub fn unseal(&self, sealed: &str) -> Result<Vec<u8>, String> {
        aes_gcm_decrypt(&self.encryption_key, sealed)
    }
}

#[async_trait::async_trait]
impl AcmeAccountStore for DatabaseAcmeAccountStore {
    async fn load(&self, directory_url: &str) -> AcmeServiceResult<Option<AccountCredentials>> {
        let row: Option<String> = sqlx::query_scalar(
            "SELECT credentials_ciphertext FROM deploy_acme_account_credential
              WHERE directory_url = $1",
        )
        .bind(directory_url)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| {
            AcmeServiceError::Internal(format!(
                "read ACME account credentials for {directory_url}: {error}"
            ))
        })?;
        let Some(sealed) = row else {
            return Ok(None);
        };
        let plaintext = self.unseal(&sealed).map_err(|error| {
            // A row that cannot be decrypted almost always means the master key
            // changed. Saying so is what stops an operator from chasing the CA.
            AcmeServiceError::Internal(format!(
                "decrypt ACME account credentials for {directory_url}: {error}; \
                 the certificate master key may have changed since this row was written"
            ))
        })?;
        serde_json::from_slice(&plaintext)
            .map(Some)
            .map_err(|error| {
                AcmeServiceError::Internal(format!(
                    "decode ACME account credentials for {directory_url}: {error}"
                ))
            })
    }

    async fn save(
        &self,
        directory_url: &str,
        credentials: &AccountCredentials,
    ) -> AcmeServiceResult<()> {
        let plaintext = serde_json::to_vec(credentials).map_err(|error| {
            AcmeServiceError::Internal(format!("serialize ACME account credentials: {error}"))
        })?;
        let sealed = self.seal(&plaintext).map_err(AcmeServiceError::Internal)?;
        // Upsert: the engine calls `save` once after creating the account, but a
        // retry (or a re-created account after manual deletion) must converge rather
        // than fail on the primary key.
        sqlx::query(
            "INSERT INTO deploy_acme_account_credential
                (directory_url, credentials_ciphertext, created_at, updated_at)
             VALUES ($1, $2, NOW(), NOW())
             ON CONFLICT (directory_url) DO UPDATE
                SET credentials_ciphertext = EXCLUDED.credentials_ciphertext,
                    updated_at = NOW(),
                    version = deploy_acme_account_credential.version + 1",
        )
        .bind(directory_url)
        .bind(&sealed)
        .execute(&self.pool)
        .await
        .map_err(|error| {
            AcmeServiceError::Internal(format!(
                "persist ACME account credentials for {directory_url}: {error}"
            ))
        })?;
        Ok(())
    }
}
