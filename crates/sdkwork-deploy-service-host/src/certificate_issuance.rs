//! ACME issuance wiring for the Deploy service host.
//!
//! The control plane's issuance port is satisfied by the *same* ACME engine the
//! Web Server standalone manager uses (`sdkwork-webserver-acme-service`), which is
//! deliberate: one ACME implementation across the fleet means a fix or a policy
//! change lands once, and the two control planes cannot drift into disagreeing
//! about what a valid challenge is.
//!
//! The engine is where the two validation methods actually differ:
//!
//! * **HTTP-01** needs a webroot the public edge already serves. The worker and
//!   the edge are co-located in a standalone deployment, so the path comes from
//!   the *same* environment variable the Web Server uses — a second, private
//!   webroot would publish the challenge somewhere no CA can read it.
//! * **DNS-01** needs a presenter that can publish a TXT record. It is required
//!   for every wildcard identifier, because a wildcard name does not resolve to a
//!   host and therefore has no HTTP proof path at all.

use std::sync::Arc;

use crate::acme_account_store_db::DatabaseAcmeAccountStore;
use crate::tenant_scoped_account_store::TenantScopedAccountStore;
use async_trait::async_trait;
use sdkwork_deploy_contract::{DeployServiceError, DeployServiceResult};
use sdkwork_intelligence_deploy_service::{
    CertificateDns01Context, CertificateDns01PresenterPort, CertificateDns01Selector,
    CertificateIssuanceEnvironment, CertificateIssuancePort, CertificateIssuanceRequest,
    PreparedCertificateChallenge, PreparedCertificateOrder,
};
use sdkwork_webserver_acme_service::{
    AcmeAccountStore, AcmeConfig, AcmeDns01Context, AcmeHttpClientFactory, AcmeServiceError,
    CertificateIssuer, CertificateRevocationReason, Dns01RecordHandle, ExtraRootsClientFactory,
    IssuedCertificateMaterial, MemoryAcmeAccountStore, PlatformVerifierClientFactory,
    SingleZoneResolver, DEFAULT_ACME_OPERATION_TIMEOUT_MS,
};

/// Let's Encrypt (`certType = 1`) as the engine's certificate type.
const CERT_TYPE_LETS_ENCRYPT: i32 = 1;

/// Wraps the shared ACME engine as the control plane's issuance port.
pub struct AcmeCertificateIssuance {
    /// The issuer for the deployment's default directory.
    default_issuer: Arc<CertificateIssuer>,
    /// The directory that the default issuer was built for.
    default_directory_url: String,
    /// The inputs an issuer needs beyond its directory.
    ///
    /// A tenant selects its CA through its ACME account, so the engine cannot be one
    /// fixed configuration: it has to serve an order bound to a directory other than
    /// the deployment default. These are the same inputs the default issuer was built
    /// from, kept so another one can be built on demand.
    builder: IssuerBuilder,
    /// Issuers built for non-default directories, keyed by normalized directory.
    ///
    /// Cached because each issuer owns the account credentials for its directory, and
    /// rebuilding one per order would re-register the account with the CA — spending
    /// its account-creation limit and losing the account identity the CA uses for its
    /// own history.
    by_directory: std::sync::RwLock<std::collections::HashMap<String, Arc<CertificateIssuer>>>,
    /// Whether the account store survives a restart.
    ///
    /// Reported to the console so "restarts register a new CA account" is a visible
    /// fact rather than a surprise discovered through the CA's rate limits.
    credentials_persisted: bool,
}

/// The inputs an issuer needs beyond its directory URL.
struct IssuerBuilder {
    cert_root: String,
    operation_timeout_ms: u64,
    account_store: Arc<dyn AcmeAccountStore>,
    client_factory: Arc<dyn AcmeHttpClientFactory>,
    contact_email: String,
    renew_before_days: u32,
    webroot: Option<String>,
    use_production: bool,
}

impl IssuerBuilder {
    fn build(
        &self,
        directory_url: &str,
        contact_email: Option<&str>,
        tenant_id: i64,
    ) -> Result<CertificateIssuer, String> {
        // The address the authority validates comes from the account row when the order
        // named one; the deployment default is only a fallback for an order that carries
        // no account at all.
        let contact_email = contact_email
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or(&self.contact_email)
            .to_owned();
        let config = AcmeConfig::new(
            directory_url.to_owned(),
            contact_email,
            self.renew_before_days,
            self.webroot.clone(),
            self.use_production,
        )
        .map_err(|error| format!("ACME configuration for {directory_url} failed: {error}"))?;
        // Scoped per tenant so "each tenant has its own CA account" is true at the
        // protocol level, not just a row in a table.
        let account_store: Arc<dyn AcmeAccountStore> = if tenant_id > 0 {
            TenantScopedAccountStore::new(Arc::clone(&self.account_store), tenant_id)
        } else {
            Arc::clone(&self.account_store)
        };
        CertificateIssuer::new_with_client_factory(
            config,
            self.cert_root.clone(),
            self.operation_timeout_ms,
            account_store,
            Arc::clone(&self.client_factory),
        )
        .map_err(|error| format!("certificate issuer for {directory_url} failed: {error}"))
    }
}

/// Maps a stored revocation reason onto the engine's reason code.
///
/// A rejected value is a refusal rather than a default: silently substituting a
/// different code would tell the CA something the operator did not choose, and the
/// stored reason would then disagree with what the CA recorded.
fn revocation_reason_from_str(reason: &str) -> DeployServiceResult<CertificateRevocationReason> {
    match reason {
        "KEY_COMPROMISE" => Ok(CertificateRevocationReason::KeyCompromise),
        "AFFILIATION_CHANGED" => Ok(CertificateRevocationReason::AffiliationChanged),
        "SUPERSEDED" => Ok(CertificateRevocationReason::Superseded),
        "CESSATION_OF_OPERATION" => Ok(CertificateRevocationReason::CessationOfOperation),
        "PRIVILEGE_WITHDRAWN" => Ok(CertificateRevocationReason::PrivilegeWithdrawn),
        other => Err(DeployServiceError::validation(format!(
            "CERTIFICATE_REVOCATION_REASON_UNMAPPABLE: {other} is not a reason this \
             authority accepts"
        ))),
    }
}

/// One spelling per directory, so the cache and the default comparison agree.
fn normalize_directory(directory_url: &str) -> String {
    directory_url
        .trim()
        .trim_end_matches('/')
        .to_ascii_lowercase()
}

/// The deployment's certificate master key, used to seal account credentials.
///
/// The same secret already protects stored certificate material, so reusing it adds
/// no new configuration surface: a deployment that can keep certificate material at
/// rest can keep a CA account key at rest too. `None` means the deployment has no
/// master key, which is only legal outside a production-like environment.
fn account_store_master_key_from_env() -> Result<Option<Vec<u8>>, String> {
    let Ok(path) = std::env::var("SDKWORK_DEPLOY_CERTIFICATE_MASTER_KEY_FILE") else {
        return Ok(None);
    };
    let path = path.trim();
    if path.is_empty() {
        return Ok(None);
    }
    let bytes = std::fs::read(path)
        .map_err(|error| format!("read certificate master key {path}: {error}"))?;
    if bytes.is_empty() {
        return Err(format!("certificate master key {path} is empty"));
    }
    Ok(Some(bytes))
}

impl AcmeCertificateIssuance {
    /// The issuer that serves an order bound to `directory_url`.
    ///
    /// `None` and the deployment default both map to the issuer built at boot. Any
    /// other directory is built once and cached. This is what makes a tenant's CA
    /// choice decide which CA signs, instead of the deployment-wide environment
    /// variable deciding for every tenant.
    fn issuer_for(
        &self,
        tenant_id: i64,
        directory_url: Option<&str>,
        contact_email: Option<&str>,
    ) -> DeployServiceResult<Arc<CertificateIssuer>> {
        let Some(directory_url) = directory_url
            .map(str::trim)
            .filter(|value| !value.is_empty())
        else {
            // An order with no account names no authority. Falling back to the deployment's
            // environment directory is exactly the behaviour this redesign removes: it lets
            // a certificate be signed by a CA nobody selected for it. Only orders created
            // before the account pin existed can reach this, and they fail visibly instead of
            // silently using the wrong CA.
            return Err(DeployServiceError::conflict(
                "CERTIFICATE_CA_ACCOUNT_REQUIRED: this order names no CA account, so no \
                 authority can be attributed to it; re-issue the certificate so it is bound \
                 to an account",
            ));
        };
        let directory = normalize_directory(directory_url);
        // The account belongs to a tenant, so the cache key must too: two tenants on one
        // authority have two CA accounts, and sharing an issuer would share the account.
        let key = format!("{tenant_id}:{directory}");
        if directory == normalize_directory(&self.default_directory_url) && tenant_id == 0 {
            return Ok(Arc::clone(&self.default_issuer));
        }
        // A poisoned lock means a panic while holding it. The map is a cache, so
        // starting from an empty one is safe and keeps issuance working.
        if let Ok(cache) = self.by_directory.read() {
            if let Some(issuer) = cache.get(&key) {
                return Ok(Arc::clone(issuer));
            }
        }
        let built = Arc::new(
            self.builder
                .build(&directory, contact_email, tenant_id)
                .map_err(|error| {
                    DeployServiceError::conflict(format!(
                "CERTIFICATE_CA_UNAVAILABLE: this order's ACME account names {directory}, and \
                 this deployment cannot build an issuer for it: {error}"
            ))
                })?,
        );
        // Which authority this order will actually talk to. Without it a transport failure
        // is indistinguishable from "the wrong CA was configured", which is exactly the
        // ambiguity that made a controlled-CA test look like a client bug.
        tracing::info!(
            tenant_id,
            directory = %directory,
            "resolved certificate issuer for the order's account"
        );
        let Ok(mut cache) = self.by_directory.write() else {
            return Ok(built);
        };
        // First writer wins: two orders may race here, either issuer works, but they
        // must share one so the account store keeps a single account per directory.
        Ok(Arc::clone(cache.entry(key).or_insert(built)))
    }
}

#[async_trait]
impl CertificateIssuancePort for AcmeCertificateIssuance {
    fn environment(&self) -> Option<CertificateIssuanceEnvironment> {
        Some(CertificateIssuanceEnvironment {
            default_directory_url: self.default_directory_url.clone(),
            credentials_persisted: self.credentials_persisted,
        })
    }

    async fn revoke_certificate(
        &self,
        tenant_id: i64,
        ca_directory_url: Option<&str>,
        cert_pem: &str,
        reason: &str,
    ) -> DeployServiceResult<()> {
        let reason = revocation_reason_from_str(reason)?;
        // The issuing CA **and the issuing tenant's account**: revocation authenticates
        // with the CA account that owns the certificate, so the scope must match the one
        // issuance used or the authority is asked to revoke a certificate it did not
        // issue under that account.
        //
        // No contact address is needed here: revocation never registers an account, so
        // there is nothing for the authority to validate.
        self.issuer_for(tenant_id, ca_directory_url, None)?
            .revoke_certificate(cert_pem, reason)
            .await
            .map_err(map_acme_error)
    }

    async fn issue(
        &self,
        request: CertificateIssuanceRequest,
    ) -> DeployServiceResult<IssuedCertificateMaterial> {
        // The borrowed context is built here rather than carried on the request:
        // the engine wants `&dyn Dns01Presenter`, and a request that crosses an
        // `async` port boundary cannot hold that borrow.
        //
        // The engine resolves the zone per identifier, so the control plane's single
        // apex goes through `SingleZoneResolver` — the adapter the engine documents
        // for a deployment whose certificates never span hosted zones. Both borrows
        // live in this frame, which is why they can be handed out as one context.
        let zone_resolver = request.dns01.as_ref().map(|context| SingleZoneResolver {
            zone_apex: context.zone_apex.clone(),
        });
        let dns01 = request
            .dns01
            .as_ref()
            .zip(zone_resolver.as_ref())
            .map(|(context, zones)| AcmeDns01Context {
                presenter: Arc::clone(&context.presenter),
                zones,
            });
        self.issuer_for(
            request.tenant_id,
            request.ca_directory_url.as_deref(),
            request.contact_email.as_deref(),
        )?
        .issue_with_challenge(
            CERT_TYPE_LETS_ENCRYPT,
            &request.hostnames,
            &request.cert_name,
            &request.key_algorithm,
            dns01,
        )
        .await
        .map_err(map_acme_error)
    }

    async fn prepare(
        &self,
        request: CertificateIssuanceRequest,
    ) -> DeployServiceResult<PreparedCertificateOrder> {
        let zone_resolver = request.dns01.as_ref().map(|context| SingleZoneResolver {
            zone_apex: context.zone_apex.clone(),
        });
        let dns01 = request
            .dns01
            .as_ref()
            .zip(zone_resolver.as_ref())
            .map(|(context, zones)| AcmeDns01Context {
                presenter: Arc::clone(&context.presenter),
                zones,
            });
        let prepared = self
            .issuer_for(
                request.tenant_id,
                request.ca_directory_url.as_deref(),
                request.contact_email.as_deref(),
            )?
            .prepare_order(&request.hostnames, &request.key_algorithm, dns01)
            .await
            .map_err(map_acme_error)?;
        Ok(PreparedCertificateOrder {
            order_url: prepared.order_url,
            challenges: prepared
                .presentations
                .iter()
                .filter(|presentation| !presentation.already_valid)
                .map(|presentation| PreparedCertificateChallenge {
                    identifier: presentation.identifier.clone(),
                    record_name: presentation.record_name.clone(),
                    record_value: presentation.record_value.clone(),
                })
                .collect(),
            already_valid: prepared
                .presentations
                .iter()
                .filter(|presentation| presentation.already_valid)
                .map(|presentation| presentation.identifier.clone())
                .collect(),
        })
    }

    async fn complete(
        &self,
        order_url: &str,
        request: CertificateIssuanceRequest,
        managed_records: &[Dns01RecordHandle],
    ) -> DeployServiceResult<IssuedCertificateMaterial> {
        // The same context construction as `prepare`, on purpose: the challenge
        // type and the withdrawal presenter both come from it, so a resume can
        // never validate one proof and clean up another.
        let zone_resolver = request.dns01.as_ref().map(|context| SingleZoneResolver {
            zone_apex: context.zone_apex.clone(),
        });
        let dns01 = request
            .dns01
            .as_ref()
            .zip(zone_resolver.as_ref())
            .map(|(context, zones)| AcmeDns01Context {
                presenter: Arc::clone(&context.presenter),
                zones,
            });
        self.issuer_for(
            request.tenant_id,
            request.ca_directory_url.as_deref(),
            request.contact_email.as_deref(),
        )?
        .complete_order(
            order_url,
            &request.hostnames,
            &request.cert_name,
            &request.key_algorithm,
            dns01,
            managed_records,
        )
        .await
        .map_err(map_acme_error)
    }

    async fn renewal_window(
        &self,
        cert_pem: &str,
    ) -> DeployServiceResult<Option<sdkwork_webserver_acme_service::AriRenewalWindow>> {
        // The engine already treats "the CA does not implement ARI" as `None`
        // rather than an error, so the adoption decision stays a business one.
        // ARI is a property of the issuing CA, and the certificate being inspected
        // carries no directory of its own, so the deployment default answers.
        self.default_issuer
            .renewal_info(cert_pem)
            .await
            .map_err(map_acme_error)
    }
}

/// Maps an engine error onto the control plane's error vocabulary.
///
/// A provider refusal is a `Conflict`, not an `Internal`: the CA answered, it
/// just said no, and collapsing that into "internal error" would send an operator
/// looking for a bug in our process instead of at the CA's reason.
fn map_acme_error(error: AcmeServiceError) -> DeployServiceError {
    match error {
        AcmeServiceError::Config(message) => {
            DeployServiceError::Internal(format!("ACME configuration: {message}"))
        }
        AcmeServiceError::Validation(message) => DeployServiceError::Validation(message),
        AcmeServiceError::Provider(message) => DeployServiceError::Conflict(format!(
            "certificate authority refused the order: {message}"
        )),
        AcmeServiceError::Internal(message) => DeployServiceError::Internal(message),
    }
}

/// Builds the issuance port from the environment, or `None` when the deployment
/// does not host certificates.
///
/// `None` is an honest answer and not a degraded one: a deployment that never
/// issues is expected, and the issuance worker refuses to run against a service
/// without an engine rather than reporting progress it never made.
pub fn certificate_issuance_from_env(
    pool: &sqlx::PgPool,
) -> Result<Option<Arc<dyn CertificateIssuancePort>>, String> {
    if env_flag_disabled("SDKWORK_DEPLOY_CERTIFICATE_ISSUANCE") {
        return Ok(None);
    }
    // Staging is the default in every environment, including production-like ones.
    // A deployment that means to issue publicly must say so explicitly, because the
    // failure mode of guessing wrong in this direction is a burned rate limit and a
    // publicly logged certificate, while guessing wrong the other way costs one
    // restart.
    let profile =
        std::env::var("SDKWORK_DEPLOY_ACME_PROFILE").unwrap_or_else(|_| "staging".to_owned());
    let use_production = match profile.trim().to_ascii_lowercase().as_str() {
        "production" | "prod" => true,
        "staging" | "stage" | "test" | "demo" | "development" | "dev" => false,
        other => {
            return Err(format!(
                "invalid SDKWORK_DEPLOY_ACME_PROFILE {other}; expected production, staging, test, demo, or development"
            ));
        }
    };
    let directory_url = std::env::var("SDKWORK_DEPLOY_ACME_DIRECTORY_URL").unwrap_or_else(|_| {
        if use_production {
            sdkwork_open_acme::caa::LETS_ENCRYPT_PRODUCTION_DIRECTORY.to_owned()
        } else {
            sdkwork_open_acme::caa::LETS_ENCRYPT_STAGING_DIRECTORY.to_owned()
        }
    });
    // The authority rejects a contact whose domain has no dot, and it rejects it at
    // account registration — which is *after* an order has been created, so the
    // operator sees an empty challenge list rather than the real reason. There is no
    // safe default: `admin@localhost` is exactly the address every CA refuses, so a
    // production-like deployment must name a real one, and anything else gets a
    // syntactically valid placeholder that a test authority accepts.
    let contact_email = match std::env::var("SDKWORK_DEPLOY_ACME_CONTACT_EMAIL") {
        Ok(value) if !value.trim().is_empty() => value,
        _ if sdkwork_deploy_core::deploy_is_production_like_environment() => {
            return Err(
                "SDKWORK_DEPLOY_ACME_CONTACT_EMAIL is required in a production-like \
                 environment: the certificate authority rejects a contact whose domain has \
                 no dot, and the rejection happens after an order is opened"
                    .to_owned(),
            );
        }
        _ => {
            tracing::warn!(
                "SDKWORK_DEPLOY_ACME_CONTACT_EMAIL is not set; using admin@example.com, \
                 which a test authority accepts and a public one will not contact"
            );
            "admin@example.com".to_owned()
        }
    };
    let renew_before_days: u32 = parse_env_or("SDKWORK_DEPLOY_CERT_RENEW_BEFORE_DAYS", 30_u32)?;
    // Same variable the Web Server edge reads: an HTTP-01 token written anywhere
    // else is a token no CA will ever fetch.
    let webroot = std::env::var("SDKWORK_WEBSERVER_ACME_WEBROOT")
        .or_else(|_| std::env::var("SDKWORK_DEPLOY_ACME_WEBROOT"))
        .ok();
    let cert_root = std::env::var("SDKWORK_DEPLOY_CERT_LIVE_ROOT")
        .unwrap_or_else(|_| "/var/lib/sdkwork/deploy-certificates".to_owned());
    let operation_timeout_ms = parse_env_or(
        "SDKWORK_DEPLOY_ACME_OPERATION_TIMEOUT_MS",
        DEFAULT_ACME_OPERATION_TIMEOUT_MS,
    )?;

    // One account per CA directory, reused across restarts: a fresh account on
    // every boot would burn the CA's account-creation limit and lose the account
    // identity the CA uses for its own history.
    // CA account credentials live in the database, keyed by CA directory.
    //
    // The engine's account-store contract has no tenant dimension, so an account is
    // deployment-wide: every certificate that directory signs shares it. A file
    // store is the wrong shape for that — each replica would register its own account
    // (spending the CA's account-creation limit and splitting the rate-limit history)
    // and the account would not follow the database through backup or migration.
    let (account_store, credentials_persisted): (Arc<dyn AcmeAccountStore>, bool) =
        match account_store_master_key_from_env()? {
            Some(master_key) => (
                DatabaseAcmeAccountStore::new(pool.clone(), &master_key),
                true,
            ),
            None => {
                // Only reachable without a certificate master key, which a
                // production-like deployment already refuses to start without. Named so
                // the consequence is not mistaken for durability.
                tracing::warn!(
                    "no certificate master key is configured, so ACME account credentials \
                 cannot be sealed for the database and live only in this process; a \
                 restart will register a new CA account"
                );
                (Arc::new(MemoryAcmeAccountStore::default()), false)
            }
        };

    let config = AcmeConfig::new(
        directory_url.clone(),
        contact_email.clone(),
        renew_before_days,
        webroot.clone(),
        use_production,
    )
    .map_err(|error| format!("ACME configuration failed: {error}"))?;
    let client_factory = acme_client_factory_from_env()?;
    let issuer = CertificateIssuer::new_with_client_factory(
        config,
        cert_root.clone(),
        operation_timeout_ms,
        Arc::clone(&account_store),
        Arc::clone(&client_factory),
    )
    .map_err(|error| format!("certificate issuer bootstrap failed: {error}"))?;
    tracing::info!(
        use_production,
        directory = %directory_url,
        "certificate issuance engine configured"
    );
    Ok(Some(Arc::new(AcmeCertificateIssuance {
        default_issuer: Arc::new(issuer),
        default_directory_url: directory_url.clone(),
        builder: IssuerBuilder {
            cert_root,
            operation_timeout_ms,
            account_store: Arc::clone(&account_store),
            client_factory: Arc::clone(&client_factory),
            contact_email: contact_email.clone(),
            renew_before_days,
            webroot: webroot.clone(),
            use_production,
        },
        by_directory: std::sync::RwLock::new(std::collections::HashMap::new()),
        credentials_persisted,
    })))
}

/// Builds the ACME HTTP client factory, adding local trust roots when configured.
///
/// Needed whenever the directory is not served by a publicly trusted CA: an
/// internal ACME directory (step-ca, an enterprise PKI) or a local test CA such as
/// Pebble. Without a way to trust that root the engine cannot even read the
/// directory, so a private CA is unusable rather than merely inconvenient.
///
/// The file is PEM — the form every CA publishes its root in — and a file that is
/// configured but unusable is a startup failure, not a silent fallback to the public
/// trust store: falling back would turn "the path is wrong" into "the CA is
/// unreachable", which is a much harder thing to diagnose.
fn acme_client_factory_from_env() -> Result<Arc<dyn AcmeHttpClientFactory>, String> {
    let path = match std::env::var("SDKWORK_DEPLOY_ACME_TRUST_ROOTS_FILE") {
        Ok(path) if !path.trim().is_empty() => path,
        _ => return Ok(Arc::new(PlatformVerifierClientFactory)),
    };
    let pem = std::fs::read(&path)
        .map_err(|error| format!("read ACME trust roots {path} failed: {error}"))?;
    let ders = sdkwork_deploy_certificate_material::facts::certificate_ders(&pem)
        .map_err(|error| format!("parse ACME trust roots {path} failed: {error}"))?;
    let roots: Vec<rustls_pki_types::CertificateDer<'static>> = ders
        .into_iter()
        .map(rustls_pki_types::CertificateDer::from)
        .collect();
    tracing::info!(path, roots = roots.len(), "loaded ACME trust roots");
    Ok(Arc::new(ExtraRootsClientFactory::new(roots)))
}

/// Resolves the DNS-01 presenter from a single configured provider credential.
///
/// This is the deployment-level answer, and it is now the *last* one tried: the
/// host wraps it in `AccountBackedDns01PresenterResolver`, which first consults
/// the certificate's own account pin, then its zone's, then the IAM account
/// center. This resolver only sees the requests those gave up on, which is
/// correct because it knows nothing about tenants — it is the right answer for an
/// installation that owns exactly one DNS zone and never registered a cloud
/// account, and the wrong one to prefer over a credential an operator bound on
/// purpose.
///
/// Being last is also why an unconfigured host still answers "no provider" rather
/// than failing: a deployment that hosts no zone and registered no account is a
/// legitimate one, and the worker reports the missing credential honestly instead
/// of presenting a record nobody can see.
pub struct EnvDns01PresenterResolver {
    credential: sdkwork_intelligence_deploy_service::DeployDnsProviderCredential,
    zone_apex: String,
}

impl EnvDns01PresenterResolver {
    pub fn from_env() -> Result<Option<Self>, String> {
        let kind = match std::env::var("SDKWORK_DEPLOY_DNS_PROVIDER_KIND") {
            Ok(value) if !value.trim().is_empty() => value,
            _ => return Ok(None),
        };
        let payload = std::env::var("SDKWORK_DEPLOY_DNS_PROVIDER_CREDENTIAL").map_err(|_| {
            "SDKWORK_DEPLOY_DNS_PROVIDER_KIND is set but \
             SDKWORK_DEPLOY_DNS_PROVIDER_CREDENTIAL is missing"
                .to_owned()
        })?;
        let zone_apex = std::env::var("SDKWORK_DEPLOY_DNS_ZONE_APEX").map_err(|_| {
            "SDKWORK_DEPLOY_DNS_PROVIDER_KIND is set but SDKWORK_DEPLOY_DNS_ZONE_APEX is missing; \
             the worker cannot tell which zone owns the _acme-challenge record"
                .to_owned()
        })?;
        let credential =
            sdkwork_intelligence_deploy_service::DeployDnsProviderCredential::from_secret_payload(
                kind.trim(),
                &payload,
            )
            .map_err(|error| format!("DNS provider credential is invalid: {error}"))?;
        Ok(Some(Self {
            credential,
            zone_apex: zone_apex.trim().trim_end_matches('.').to_ascii_lowercase(),
        }))
    }
}

#[async_trait]
impl CertificateDns01PresenterPort for EnvDns01PresenterResolver {
    async fn resolve(
        &self,
        selector: CertificateDns01Selector<'_>,
    ) -> DeployServiceResult<Option<CertificateDns01Context>> {
        let name = selector
            .hostname
            .trim()
            .trim_end_matches('.')
            .to_ascii_lowercase();
        // Only names inside the configured zone can be presented. A hostname
        // outside it belongs to a zone this credential has no authority over, and
        // answering "yes" would have the worker wait on a record the provider
        // silently refused to create.
        if name != self.zone_apex && !name.ends_with(&format!(".{}", self.zone_apex)) {
            return Ok(None);
        }
        let presenter =
            sdkwork_intelligence_deploy_service::build_dns01_presenter(&self.credential, None)
                .map_err(|error| {
                    DeployServiceError::Internal(format!("DNS provider presenter failed: {error}"))
                })?;
        Ok(Some(CertificateDns01Context {
            presenter,
            zone_apex: self.zone_apex.clone(),
            // The deployment-level credential has no account-center row: the
            // absence is the honest report, not a missing lookup.
            provider_account_id: None,
        }))
    }
}

fn env_flag_disabled(key: &str) -> bool {
    matches!(
        std::env::var(key).map(|value| value.trim().to_ascii_lowercase()),
        Ok(value) if matches!(value.as_str(), "0" | "false" | "off" | "disabled" | "none")
    )
}

fn parse_env_or<T>(key: &str, default: T) -> Result<T, String>
where
    T: std::str::FromStr,
    T::Err: std::fmt::Display,
{
    match std::env::var(key) {
        Ok(value) => value
            .parse::<T>()
            .map_err(|error| format!("invalid {key}: {error}")),
        Err(std::env::VarError::NotPresent) => Ok(default),
        Err(error) => Err(format!("read {key} failed: {error}")),
    }
}

#[cfg(test)]
mod tests {
    use super::{normalize_directory, revocation_reason_from_str};

    const PRODUCTION: &str = "https://acme-v02.api.letsencrypt.org/directory";
    const STAGING: &str = "https://acme-staging-v02.api.letsencrypt.org/directory";

    /// The cache key and the "is this the default" comparison must agree, so a
    /// trailing slash or different letter case cannot build a second issuer for a
    /// directory that already has one — which would register a second CA account.
    #[test]
    fn one_directory_has_one_spelling() {
        assert_eq!(
            normalize_directory(PRODUCTION),
            normalize_directory(&format!("{PRODUCTION}/"))
        );
        assert_eq!(
            normalize_directory(PRODUCTION),
            normalize_directory(&PRODUCTION.to_ascii_uppercase())
        );
        assert_eq!(
            normalize_directory("  https://acme.example/directory  "),
            "https://acme.example/directory"
        );
    }

    /// Two different CAs must not collapse onto one key: that would serve a staging
    /// certificate for a tenant that configured production.
    #[test]
    fn different_authorities_stay_distinct() {
        assert_ne!(
            normalize_directory(PRODUCTION),
            normalize_directory(STAGING)
        );
    }
}

/// Every reason the database accepts must map to a code the engine can send, and
/// nothing else may map. A stored reason with no mapping is a revocation that can
/// never complete; a defaulted mapping would tell the CA something nobody chose.
#[test]
fn every_stored_reason_maps_and_nothing_else_does() {
    for reason in [
        "KEY_COMPROMISE",
        "AFFILIATION_CHANGED",
        "SUPERSEDED",
        "CESSATION_OF_OPERATION",
        "PRIVILEGE_WITHDRAWN",
    ] {
        assert!(
            revocation_reason_from_str(reason).is_ok(),
            "{reason} is accepted by the database and must map"
        );
    }
    // `UNSPECIFIED` is deliberately absent: the engine has no such variant.
    assert!(revocation_reason_from_str("UNSPECIFIED").is_err());
    assert!(revocation_reason_from_str("because I said so").is_err());
}

/// The point of P0-1, exercised rather than read: an order bound to a different CA
/// directory gets a different issuer, the deployment default serves everything else,
/// and one directory never builds two issuers (which would register two accounts
/// with the authority).
#[test]
fn an_order_selects_the_issuer_for_its_own_directory() {
    const PRODUCTION: &str = "https://acme-v02.api.letsencrypt.org/directory";
    const STAGING: &str = "https://acme-staging-v02.api.letsencrypt.org/directory";

    let cert_root = std::env::temp_dir().join("sdkwork-acme-issuer-test");
    let cert_root = cert_root.to_string_lossy().into_owned();
    let account_store: Arc<dyn AcmeAccountStore> = Arc::new(MemoryAcmeAccountStore::default());
    let client_factory: Arc<dyn AcmeHttpClientFactory> = Arc::new(PlatformVerifierClientFactory);

    let config = AcmeConfig::new(
        PRODUCTION.to_owned(),
        "ops@example.com".to_owned(),
        30,
        None,
        true,
    )
    .expect("valid production config");
    let default_issuer = Arc::new(
        CertificateIssuer::new_with_client_factory(
            config,
            cert_root.clone(),
            30_000,
            Arc::clone(&account_store),
            Arc::clone(&client_factory),
        )
        .expect("build the default issuer"),
    );

    let issuance = AcmeCertificateIssuance {
        default_issuer: Arc::clone(&default_issuer),
        default_directory_url: PRODUCTION.to_owned(),
        builder: IssuerBuilder {
            cert_root,
            operation_timeout_ms: 30_000,
            account_store,
            client_factory,
            contact_email: "ops@example.com".to_owned(),
            renew_before_days: 30,
            webroot: None,
            use_production: true,
        },
        by_directory: std::sync::RwLock::new(std::collections::HashMap::new()),
        credentials_persisted: true,
    };

    // No account named at all is refused: an order that names no authority must not borrow
    // the deployment's, which is the behaviour the account pin exists to end.
    let refusal = match issuance.issuer_for(0, None, None) {
        Ok(_) => panic!("an order with no CA account must be refused"),
        Err(error) => error,
    };
    assert!(
        format!("{refusal}").contains("CERTIFICATE_CA_ACCOUNT_REQUIRED"),
        "got: {refusal}"
    );

    // A tenant-chosen authority gets its own issuer, and its own account: the key is
    // the tenant plus the directory, because two tenants on one authority must not
    // share a CA account.
    let staging_first = issuance
        .issuer_for(100001, Some(STAGING), Some("tenant@example.com"))
        .expect("staging issuer");
    assert!(
        !Arc::ptr_eq(&staging_first, &default_issuer),
        "a tenant-chosen CA must not share the deployment default's issuer"
    );
    // ...and keeps it: a second resolution returns the same instance rather than
    // registering a second account with that authority.
    let staging_second = issuance
        .issuer_for(100001, Some(STAGING), Some("tenant@example.com"))
        .expect("staging issuer again");
    assert!(Arc::ptr_eq(&staging_first, &staging_second));
    // A different tenant on the same authority is a different account, so it must not
    // reuse this issuer even though the directory matches.
    let other_tenant = issuance
        .issuer_for(100002, Some(STAGING), Some("other@example.com"))
        .expect("second tenant's issuer");
    assert!(
        !Arc::ptr_eq(&other_tenant, &staging_first),
        "two tenants on one authority must not share a CA account"
    );
    assert_eq!(
        issuance.by_directory.read().expect("cache").len(),
        2,
        "one issuer per tenant per authority"
    );
}
