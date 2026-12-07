//! Per-tenant scoping for CA account credentials.
//!
//! # The constraint this exists to remove
//!
//! The issuance engine's account-store contract is keyed by CA directory alone:
//! `load(directory_url)`. One deployment therefore had exactly **one** CA account per
//! authority, shared by every tenant — and its contact address was the deployment's,
//! so expiry notices for every customer went to one operator mailbox.
//!
//! Scoping the key is what makes "each tenant registers its own CA account" true. The
//! wrapper rewrites the directory into a tenant-qualified key before it reaches the
//! durable store, so:
//!
//! * each tenant's credentials live in their own row;
//! * two tenants configured for the same authority never overwrite each other;
//! * a CA that attributes rate limits and abuse reports to an account now attributes
//!   them to the tenant that actually caused them.
//!
//! The engine still sees a directory and still builds its config from it — nothing
//! about the wire protocol changes, only the identity of the stored account.

use std::sync::Arc;

use sdkwork_webserver_acme_service::{
    AccountCredentials, AcmeAccountStore, AcmeServiceError, AcmeServiceResult,
};

/// Prefix that namespaces a tenant's credentials inside the shared store.
///
/// A prefix rather than a composite struct because the store's key is an opaque
/// string: `tenant-<id>:<directory>` is stable, human-readable in a database row, and
/// cannot collide with a directory URL (which always starts with `https://`).
const TENANT_KEY_PREFIX: &str = "tenant-";

/// Wraps a durable store so one tenant's account credentials cannot be read as
/// another's.
pub struct TenantScopedAccountStore {
    inner: Arc<dyn AcmeAccountStore>,
    tenant_id: i64,
}

impl TenantScopedAccountStore {
    /// Binds `inner` to `tenant_id`.
    #[must_use]
    pub fn new(inner: Arc<dyn AcmeAccountStore>, tenant_id: i64) -> Arc<Self> {
        Arc::new(Self { inner, tenant_id })
    }

    /// The key this tenant's account for `directory_url` is stored under.
    ///
    /// Exposed so an operator tool can inspect a row without re-deriving the format:
    /// a key that cannot be predicted is a row that cannot be audited.
    #[must_use]
    pub fn scoped_key(&self, directory_url: &str) -> String {
        format!(
            "{TENANT_KEY_PREFIX}{}:{}",
            self.tenant_id,
            directory_url
                .trim()
                .trim_end_matches('/')
                .to_ascii_lowercase()
        )
    }
}

#[async_trait::async_trait]
impl AcmeAccountStore for TenantScopedAccountStore {
    async fn load(&self, directory_url: &str) -> AcmeServiceResult<Option<AccountCredentials>> {
        self.inner.load(&self.scoped_key(directory_url)).await
    }

    async fn save(
        &self,
        directory_url: &str,
        credentials: &AccountCredentials,
    ) -> AcmeServiceResult<()> {
        self.inner
            .save(&self.scoped_key(directory_url), credentials)
            .await
            .map_err(|error| {
                // Keep the tenant visible in the failure: an unscoped message would
                // leave an operator unable to tell whose account failed to persist.
                AcmeServiceError::Internal(format!(
                    "persist ACME account credentials for tenant {}: {error}",
                    self.tenant_id
                ))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::TenantScopedAccountStore;
    use sdkwork_webserver_acme_service::{AcmeAccountStore, MemoryAcmeAccountStore};
    use std::sync::Arc;

    const PRODUCTION: &str = "https://acme-v02.api.letsencrypt.org/directory";

    /// Two tenants on the same authority must not share a key: sharing one means one
    /// CA account, which is exactly what per-tenant registration is meant to end.
    #[test]
    fn two_tenants_never_share_a_key() {
        let inner: Arc<dyn AcmeAccountStore> = Arc::new(MemoryAcmeAccountStore::default());
        let first = TenantScopedAccountStore::new(Arc::clone(&inner), 100001);
        let second = TenantScopedAccountStore::new(inner, 100002);
        assert_ne!(first.scoped_key(PRODUCTION), second.scoped_key(PRODUCTION));
    }

    /// Cosmetic differences in the directory must not create a second CA account for
    /// the same tenant — that would spend the authority's account quota.
    #[test]
    fn one_tenant_has_one_key_per_authority() {
        let inner: Arc<dyn AcmeAccountStore> = Arc::new(MemoryAcmeAccountStore::default());
        let store = TenantScopedAccountStore::new(inner, 100001);
        assert_eq!(
            store.scoped_key(PRODUCTION),
            store.scoped_key(&format!("{}/", PRODUCTION.to_ascii_uppercase()))
        );
        assert!(store.scoped_key(PRODUCTION).starts_with("tenant-100001:"));
    }

    /// The wrapper must actually redirect the engine's call, not merely name a key.
    ///
    /// Checked with a recording store rather than by saving real credentials: the
    /// engine's credential type cannot be constructed without an ACME round trip, and
    /// a test that had to fabricate one would be testing the fabrication. What matters
    /// here is that `load(directory)` reaches the inner store under the tenant-qualified
    /// key — that is the whole mechanism.
    #[tokio::test]
    async fn the_engine_call_is_redirected_under_the_tenant_key() {
        use sdkwork_webserver_acme_service::AcmeServiceResult;
        use std::sync::Mutex;

        #[derive(Default)]
        struct RecordingStore {
            observed: Mutex<Vec<String>>,
        }

        #[async_trait::async_trait]
        impl AcmeAccountStore for RecordingStore {
            async fn load(
                &self,
                directory_url: &str,
            ) -> AcmeServiceResult<Option<sdkwork_webserver_acme_service::AccountCredentials>>
            {
                self.observed
                    .lock()
                    .expect("lock")
                    .push(directory_url.to_owned());
                Ok(None)
            }

            async fn save(
                &self,
                _directory_url: &str,
                _credentials: &sdkwork_webserver_acme_service::AccountCredentials,
            ) -> AcmeServiceResult<()> {
                Ok(())
            }
        }

        let recording = Arc::new(RecordingStore::default());
        let inner: Arc<dyn AcmeAccountStore> = recording.clone();
        let store = TenantScopedAccountStore::new(inner, 100001);
        store.load(PRODUCTION).await.expect("load");

        let observed = recording.observed.lock().expect("lock").clone();
        assert_eq!(
            observed,
            vec![store.scoped_key(PRODUCTION)],
            "the engine's directory must reach the store qualified by tenant"
        );
        assert!(
            !observed.iter().any(|key| key == PRODUCTION),
            "an unscoped key would fall back to the deployment-wide account"
        );
    }
}
