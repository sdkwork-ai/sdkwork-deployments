//! In-process Deploy service and runtime-publication composition.

use std::sync::Arc;

use sdkwork_database_id::{NodeLease, SnowflakeIdGenerator, SnowflakeNodeAllocator};
use sdkwork_database_sqlx::DatabasePool;
use sdkwork_deploy_certificate_archive_port::{
    certificate_archive_config_from_env, certificate_archive_store_from_selection,
};
use sdkwork_deploy_certificate_material::{
    FileKeyProvider, MaterialKeyProvider, TrustAnchorBundle,
};
use sdkwork_deploy_cloud_account_port::cloud_account_port_from_env;
use sdkwork_deploy_content_provider_port::{
    content_provider_port_from_env, website_provider_event_delivery_port_from_env,
};
use sdkwork_deploy_database_host::bootstrap_deploy_database_from_env;
use sdkwork_deploy_drive_port::{deploy_drive_port_from_env, deploy_verification_store_from_env};
use sdkwork_deploy_identity_lifecycle_port::{
    resolve_lifecycle_mode, DeployInstallationLifecyclePort, HttpInstallationLifecycleAdapter,
    InProcessInstallationLifecycleAdapter, InstallationLifecycleMode,
};
use sdkwork_deploy_identity_provisioning_port::{
    resolve_identity_provisioning_mode, DeployIdentityProvisioningPort,
    HttpIdentityProvisioningAdapter, IdentityProvisioningMode,
    InProcessIdentityProvisioningAdapter,
};
use sdkwork_deploy_web_port::{
    DeployWebRuntimePort, SdkWebRuntimeFacade, UnconfiguredWebRuntimePort,
};
use sdkwork_intelligence_deploy_repository_sqlx::DeployRepository;
use sdkwork_intelligence_deploy_service::{
    AccountBackedDns01PresenterResolver, BoundedChannelCiRunner, BoundedGitRepositoryProbe,
    CertificateAuthorityAuthorizationPort, CertificateDns01PresenterPort, ChannelCiRunner,
    ChannelReleaseProvider, DeployRepositoryPort, DeployRuntimeAssignmentRepositoryPort,
    DeployService, DirectUploadPolicy, IamChannelCapabilityChannelReleaseProvider,
    IamChannelCapabilityClient, ReqwestChannelCapabilityTransport, RuntimePublicationService,
    StaticChannelCapabilityBearerAuth, TokioChannelCiProcess,
    UnconfiguredCertificateAuthorityAuthorization, UnconfiguredCertificateDns01Presenter,
};

mod acme_account_store_db;
mod certificate_caa;
mod tenant_scoped_account_store;
pub use tenant_scoped_account_store::TenantScopedAccountStore;
mod certificate_issuance;
mod certificate_presentation;
mod dns_record_verification;
mod domain_verification;
mod verification_file_probe;

pub use acme_account_store_db::DatabaseAcmeAccountStore;
use certificate_caa::HickoryCaaResolver;
use certificate_issuance::{certificate_issuance_from_env, EnvDns01PresenterResolver};
use domain_verification::DnsTxtDomainOwnershipVerifier;

// Exported so an integration test can install the *same* object the host installs.
// A test that assembled its own engine would prove the engine works and say nothing
// about whether this wiring reaches it — which is exactly the failure mode a
// configuration bug produces.
pub use certificate_issuance::{
    certificate_issuance_from_env as acme_issuance_from_env, AcmeCertificateIssuance,
    EnvDns01PresenterResolver as EnvCertificateDns01Presenter,
};

pub struct DeployServiceHost {
    pub service: Arc<DeployService>,
}

pub mod publication_router;

pub async fn bootstrap_existing_pool_service_for_runtime(
    pool: DatabasePool,
) -> Result<Arc<DeployService>, String> {
    Ok(bootstrap_deploy_service_host_with_pool(pool).await?.service)
}

pub struct RuntimePublicationHost {
    pub publication: Arc<RuntimePublicationService>,
}

async fn snowflake_from_env() -> Result<(SnowflakeIdGenerator, Option<NodeLease>), String> {
    if sdkwork_deploy_core::deploy_is_production_like_environment() {
        if std::env::var("SDKWORK_DEPLOY_SNOWFLAKE_NODE_ID").is_ok() {
            return Err(
                "static SDKWORK_DEPLOY_SNOWFLAKE_NODE_ID is forbidden in production-like environments"
                    .to_owned(),
            );
        }
        let (generator, lease) =
            SnowflakeNodeAllocator::allocate_generator_from_env("sdkwork-deploy", "DEPLOY")
                .await
                .map_err(|error| {
                    format!("allocate Deploy Snowflake database node lease failed: {error}")
                })?;
        return Ok((generator, Some(lease)));
    }

    let node_id = match std::env::var("SDKWORK_DEPLOY_SNOWFLAKE_NODE_ID") {
        Ok(value) => value
            .parse::<u16>()
            .map_err(|error| format!("invalid SDKWORK_DEPLOY_SNOWFLAKE_NODE_ID: {error}"))?,
        Err(_) => 1,
    };
    SnowflakeIdGenerator::new(node_id)
        .map(|generator| (generator, None))
        .map_err(|error| error.to_string())
}

async fn repository_from_env() -> Result<Arc<DeployRepository>, String> {
    let database = bootstrap_deploy_database_from_env().await?;
    repository_from_pool(database.pool().clone()).await
}

/// Build the Deploy repository against a caller-provided database pool so the
/// platform cloud gateway can share its process-wide PostgreSQL pool.
pub async fn repository_from_pool(pool: DatabasePool) -> Result<Arc<DeployRepository>, String> {
    let pool = pool
        .as_postgres()
        .cloned()
        .ok_or_else(|| "Deploy authoritative database must use PostgreSQL".to_owned())?;
    let (id_generator, node_lease) = snowflake_from_env().await?;
    let secret_key = secret_key_from_env()?;
    Ok(Arc::new(match node_lease {
        Some(node_lease) => {
            DeployRepository::new_with_node_lease(pool, id_generator, node_lease, secret_key)
        }
        None => DeployRepository::new(pool, id_generator, secret_key),
    }))
}

/// AES-256 key derivation for secrets at rest, aligned with the Web Server
/// repository contract: production-like environments require
/// `SDKWORK_DEPLOY_SECRET_ENCRYPTION_KEY`; development falls back to a
/// derived constant with a warning so local runs stay functional.
fn secret_key_from_env() -> Result<[u8; 32], String> {
    let production_like = sdkwork_deploy_core::deploy_is_production_like_environment();
    let raw = match std::env::var("SDKWORK_DEPLOY_SECRET_ENCRYPTION_KEY") {
        Ok(value) => value,
        Err(_) if !production_like => {
            tracing::warn!(
                "SDKWORK_DEPLOY_SECRET_ENCRYPTION_KEY missing; using development-only derived key"
            );
            "sdkwork-deploy-development-secret-key".to_string()
        }
        Err(_) => {
            return Err(
                "SDKWORK_DEPLOY_SECRET_ENCRYPTION_KEY is required in production-like environments"
                    .to_string(),
            );
        }
    };
    Ok(sdkwork_utils_rust::crypto::derive_aes_256_key(
        raw.as_bytes(),
        b"sdkwork-deploy-env",
        b"env-variable-encryption",
    ))
}

fn web_runtime_from_env() -> Result<Arc<dyn DeployWebRuntimePort>, String> {
    match SdkWebRuntimeFacade::from_env() {
        Ok(facade) => Ok(Arc::new(facade)),
        Err(error) if sdkwork_deploy_core::deploy_is_production_like_environment() => {
            Err(format!("configure Web runtime publication failed: {error}"))
        }
        Err(_) => Ok(Arc::new(UnconfiguredWebRuntimePort)),
    }
}

/// Builds the port that mints an IAM installation for every created application.
///
/// Selection is explicit and fail-closed:
///
/// - `SDKWORK_DEPLOY_IAM_PROVISIONING_MODE=http` builds the split-deployment HTTP
///   adapter and aborts the boot when its endpoint or credential file is missing.
/// - Otherwise the in-process adapter is used, which calls IAM's own
///   provisioning service on this deployment's PostgreSQL pool.
///
/// There is no third, "provisioning is not configured" state: the installation is
/// derived from the deploy application (IAM's application templates are retired),
/// so the only remaining configuration is the adapter choice and its endpoint.
fn identity_provisioning_from_env(
    pool: &sqlx::PgPool,
) -> Result<Arc<dyn DeployIdentityProvisioningPort>, String> {
    let mode = resolve_identity_provisioning_mode()
        .map_err(|error| format!("configure IAM application provisioning failed: {error}"))?;
    if mode == IdentityProvisioningMode::Http {
        let adapter = HttpIdentityProvisioningAdapter::from_env().map_err(|error| {
            format!("configure IAM application provisioning (split deployment) failed: {error}")
        })?;
        tracing::info!("IAM application provisioning uses the split-deployment HTTP adapter");
        return Ok(Arc::new(adapter));
    }
    let adapter = InProcessIdentityProvisioningAdapter::from_env(pool.clone())
        .map_err(|error| format!("configure IAM application provisioning failed: {error}"))?;
    tracing::info!("IAM application provisioning uses the in-process IAM adapter");
    Ok(Arc::new(adapter))
}

/// The uninstall sequence's identity port, selected by the same switch as
/// provisioning.
///
/// In-process is the default. The split-deployment adapter posts to IAM's
/// anchor-addressed disable operation
/// (`tenantApplications.disableByDeployApplication`, `bootstrap_body` auth) with
/// the deployment's backend token, so a split deployment can complete the
/// sequence without holding the IAM row id.
fn identity_lifecycle_from_env(
    pool: &sqlx::PgPool,
) -> Result<Arc<dyn DeployInstallationLifecyclePort>, String> {
    let mode = resolve_lifecycle_mode()
        .map_err(|error| format!("configure IAM installation lifecycle failed: {error}"))?;
    if mode == InstallationLifecycleMode::Http {
        let adapter = HttpInstallationLifecycleAdapter::from_env().map_err(|error| {
            format!("configure IAM installation lifecycle (split deployment) failed: {error}")
        })?;
        tracing::info!(
            "IAM installation lifecycle uses the split-deployment anchor-addressed disable adapter"
        );
        return Ok(Arc::new(adapter));
    }
    let adapter = InProcessInstallationLifecycleAdapter::from_env(pool.clone())
        .map_err(|error| format!("configure IAM installation lifecycle failed: {error}"))?;
    tracing::info!("IAM installation lifecycle uses the in-process IAM adapter");
    Ok(Arc::new(adapter))
}

/// CAA resolver from the host's DNS configuration.
///
/// A host that cannot load a resolver keeps serving: CAA observations are then
/// recorded as unevaluable and enforcement stays with the CA. That is a
/// deliberate degradation, not an authorization — the alternative is refusing
/// every certificate order on a machine whose resolver configuration is
/// unreadable, which is a far larger outage than the CA-side check it replaces.
/// Production-like environments still fail closed on the configuration itself so
/// a broken deployment cannot hide behind the fallback.
fn certificate_caa_from_env() -> Result<Arc<dyn CertificateAuthorityAuthorizationPort>, String> {
    match HickoryCaaResolver::from_system_config() {
        Ok(resolver) => Ok(Arc::new(resolver)),
        Err(error) if sdkwork_deploy_core::deploy_is_production_like_environment() => {
            Err(format!("configure CAA resolver failed: {error}"))
        }
        Err(error) => {
            tracing::warn!(
                %error,
                "CAA resolver unavailable; CAA checks will be recorded as unevaluable"
            );
            Ok(Arc::new(UnconfiguredCertificateAuthorityAuthorization))
        }
    }
}

pub async fn bootstrap_runtime_publication_host_from_env() -> Result<RuntimePublicationHost, String>
{
    // The Drive provider-event registration runs in-process on the same pool, so
    // the pool is bootstrapped first and the repository is built from it instead
    // of opening a second one.
    let database = bootstrap_deploy_database_from_env().await?;
    let pool = database.pool().clone();
    let repository = repository_from_pool(pool.clone()).await?;
    let runtime_repository = repository as Arc<dyn DeployRuntimeAssignmentRepositoryPort>;
    Ok(RuntimePublicationHost {
        publication: Arc::new(RuntimePublicationService::new_with_provider_event_delivery(
            runtime_repository,
            web_runtime_from_env()?,
            website_provider_event_delivery_port_from_env(host_postgres_pool(&pool)?)?,
        )),
    })
}

/// The shared PostgreSQL pool, or the startup error a non-PostgreSQL
/// deployment would otherwise hit at its first in-process sibling call.
fn host_postgres_pool(pool: &DatabasePool) -> Result<&sqlx::PgPool, String> {
    pool.as_postgres()
        .ok_or_else(|| "Deploy sibling ports require the PostgreSQL database".to_owned())
}

/// Master key for certificate material at rest, loaded from a protected file.
///
/// Only the **path** is configuration. The key material itself is read off disk
/// and never passes through an environment variable, a command line, or the
/// database — `ADR-20260723` §4 forbids all three, and for good reason: an
/// environment value is visible to every process listing and container inspect,
/// and a key stored in the database it protects protects nothing.
///
/// Returns `None` when no path is configured, which leaves the service unable to
/// store certificate material at all. That is the honest outcome: the alternative
/// is keeping private keys in the clear. Production-like environments refuse to
/// start instead, so a misconfigured deployment cannot hide behind the fallback.
fn certificate_material_key_from_env() -> Result<Option<Arc<dyn MaterialKeyProvider>>, String> {
    let path = match std::env::var("SDKWORK_DEPLOY_CERTIFICATE_MASTER_KEY_FILE") {
        Ok(path) if !path.trim().is_empty() => path,
        Ok(_) => {
            return if sdkwork_deploy_core::deploy_is_production_like_environment() {
                Err("SDKWORK_DEPLOY_CERTIFICATE_MASTER_KEY_FILE must name a key file".to_owned())
            } else {
                warn_certificate_material_unavailable("the master key path is empty");
                Ok(None)
            };
        }
        Err(_) => {
            return if sdkwork_deploy_core::deploy_is_production_like_environment() {
                Err(
                    "SDKWORK_DEPLOY_CERTIFICATE_MASTER_KEY_FILE is required in production-like \
                     environments"
                        .to_owned(),
                )
            } else {
                warn_certificate_material_unavailable(
                    "SDKWORK_DEPLOY_CERTIFICATE_MASTER_KEY_FILE is not set",
                );
                Ok(None)
            };
        }
    };
    match FileKeyProvider::from_file(&path) {
        Ok(provider) => Ok(Some(Arc::new(provider))),
        // A configured-but-unusable key is never a degradation: the operator
        // asked for custody and would otherwise get a silently weaker service.
        Err(error) => Err(format!("load certificate master key failed: {error}")),
    }
}

/// Builds the WeChat channel provider from the IAM capability client when both
/// the endpoint and the service bearer are configured.
fn channel_release_provider_from_env() -> Result<Option<Arc<dyn ChannelReleaseProvider>>, String> {
    let base = std::env::var("SDKWORK_DEPLOY_IAM_CAPABILITY_BASE_URL").unwrap_or_default();
    let bearer = std::env::var("SDKWORK_DEPLOY_IAM_CAPABILITY_BEARER").unwrap_or_default();
    if base.trim().is_empty() || bearer.trim().is_empty() {
        tracing::info!(
            "WeChat channel provider is not configured; publish commands will fail closed"
        );
        return Ok(None);
    }
    let transport = ReqwestChannelCapabilityTransport::new()
        .map_err(|error| format!("build channel capability transport failed: {error}"))?;
    let client = IamChannelCapabilityClient::new(
        base.trim(),
        Arc::new(StaticChannelCapabilityBearerAuth::new(bearer.trim())),
        Arc::new(transport),
    );
    tracing::info!("WeChat channel provider configured through IAM capability invocations");
    Ok(Some(Arc::new(
        IamChannelCapabilityChannelReleaseProvider::new(client),
    )))
}

/// Builds the direct-mode CI runner when both sandbox roots are configured.
fn channel_ci_runner_from_env() -> Result<Option<Arc<dyn ChannelCiRunner>>, String> {
    let project_root = std::env::var("SDKWORK_DEPLOY_CI_PROJECT_ROOT").unwrap_or_default();
    let key_root = std::env::var("SDKWORK_DEPLOY_CI_KEY_ROOT").unwrap_or_default();
    if project_root.trim().is_empty() || key_root.trim().is_empty() {
        tracing::info!(
            "direct-mode channel upload is not configured; self-managed publish commands fail closed"
        );
        return Ok(None);
    }
    for (label, path) in [("project root", &project_root), ("key root", &key_root)] {
        let canonical = std::fs::canonicalize(path.trim())
            .map_err(|error| format!("{label} {path} is not readable: {error}"))?;
        if !canonical.is_dir() {
            return Err(format!("{label} {path} is not a directory"));
        }
    }
    tracing::info!("direct-mode channel upload configured");
    Ok(Some(Arc::new(BoundedChannelCiRunner::new(
        TokioChannelCiProcess::new(),
        DirectUploadPolicy::new(project_root.trim(), key_root.trim()),
    ))))
}

fn warn_certificate_material_unavailable(reason: &str) {
    tracing::warn!(
        reason,
        "certificate material custody is not configured; storing an issued certificate version \
         will fail with an internal error until a master key is provided"
    );
}

/// Local trust anchors, used to resolve the root of a chain that stops at an
/// intermediate.
///
/// Optional even in production: a chain that already ends at a self-signed
/// certificate needs no bundle. But when an operator points at a file, a file
/// that cannot be read is a startup failure — silently running without anchors
/// would turn every Let's Encrypt issuance into a request-time refusal with no
/// hint as to why.
fn certificate_trust_anchors_from_env() -> Result<Option<Arc<TrustAnchorBundle>>, String> {
    let path = match std::env::var("SDKWORK_DEPLOY_TRUST_ANCHOR_FILE") {
        Ok(path) if !path.trim().is_empty() => path,
        _ => return Ok(None),
    };
    let pem = std::fs::read(&path)
        .map_err(|error| format!("read trust anchor bundle {path} failed: {error}"))?;
    let anchors = TrustAnchorBundle::from_pem(&pem)
        .map_err(|error| format!("parse trust anchor bundle {path} failed: {error}"))?;
    tracing::info!(
        path,
        anchors = anchors.len(),
        "loaded certificate trust anchors"
    );
    Ok(Some(Arc::new(anchors)))
}

pub async fn bootstrap_deploy_service_host_from_env() -> Result<DeployServiceHost, String> {
    let database = bootstrap_deploy_database_from_env().await?;
    bootstrap_deploy_service_host_with_pool(database.pool().clone()).await
}

/// Assemble the Deploy service host against a caller-provided database pool so
/// the platform cloud gateway can share its process-wide PostgreSQL pool.
pub async fn bootstrap_deploy_service_host_with_pool(
    pool: DatabasePool,
) -> Result<DeployServiceHost, String> {
    // Read before `repository_from_pool` consumes the handle. The account center
    // lives in the same schema the platform gateway already owns, so the port takes
    // the pool rather than a URL — and it takes a *clone* because the repository
    // needs the original to keep its own connections.
    let account_pool = pool.as_postgres().cloned();
    let content_provider_pool = host_postgres_pool(&pool)?.clone();
    // The Drive upload port runs in-process on the same pool by default, so the
    // handle is read before `repository_from_pool` consumes it.
    let drive_pool = host_postgres_pool(&pool)?.clone();
    // The IAM installation port also runs in-process on this pool by default.
    let identity_pool = host_postgres_pool(&pool)?.clone();
    // CA account credentials live in this same schema, keyed by CA directory, so a
    // replica restart restores the account instead of registering a new one.
    let acme_account_pool = host_postgres_pool(&pool)?.clone();
    let repository = repository_from_pool(pool).await?;
    let service_repository = repository.clone() as Arc<dyn DeployRepositoryPort>;
    let runtime_repository = repository as Arc<dyn DeployRuntimeAssignmentRepositoryPort>;
    let runtime_publication = Arc::new(RuntimePublicationService::new(
        runtime_repository,
        web_runtime_from_env()?,
    ));
    let cloud_accounts = cloud_account_port_from_env(account_pool)?;
    let mut service = DeployService::new_with_runtime_publication(
        service_repository.clone(),
        deploy_drive_port_from_env(&drive_pool)?,
        content_provider_port_from_env(&content_provider_pool)?,
        Arc::new(DnsTxtDomainOwnershipVerifier::from_system_config()?),
        runtime_publication,
    )
    .with_certificate_caa_authorization(certificate_caa_from_env()?)
    .with_cloud_accounts(cloud_accounts.clone());
    // Verification files live in sdkwork-drive whenever this deployment has an
    // in-process Drive. The split facade has no object store, and a verification
    // file is then registered from its inline copy exactly as before.
    if let Some(verification_store) = deploy_verification_store_from_env(&drive_pool)? {
        service = service.with_verification_store(verification_store);
    } else {
        // The split Drive facade has no in-process object store. Say so at
        // startup: the flow still works, but the file is registered from its
        // inline copy instead of being written to Drive, and an operator
        // wondering why no Drive object appears should not have to read the
        // source to find out.
        tracing::warn!(
            "sdkwork-drive is configured as an external facade (SDKWORK_DEPLOY_DRIVE_MODE=http): domain verification files are registered from their inline copy only; set SDKWORK_DEPLOY_DRIVE_MODE=in-process to store them in sdkwork-drive"
        );
    } // WeChat channel publishing runs through IAM capability invocations. Both
      // values are optional: an installation without them keeps the fail-closed
      // provider, so a publish command reports "not configured" instead of
      // pretending a release happened.
    if let Some(provider) = channel_release_provider_from_env()? {
        service = service.with_channel_release_provider(provider);
    }
    if let Some(runner) = channel_ci_runner_from_env()? {
        service = service.with_channel_ci_runner(runner);
    }
    // Creating an application also mints its IAM installation (migration 0008).
    // The port is built from the environment once, at startup: a split
    // deployment that names an unusable endpoint or credential must fail here
    // rather than on the first `apps.create`.
    let identity_provisioning = identity_provisioning_from_env(&identity_pool)?;
    service = service.with_identity_provisioning(identity_provisioning);
    // Uninstall disables the IAM installation before anything is archived. The
    // adapter is built from the same switch as provisioning so a split deployment
    // cannot provision in-process and uninstall over HTTP.
    service = service.with_identity_lifecycle(identity_lifecycle_from_env(&identity_pool)?);
    // The verification-file self-check shares the crawler's bounds: a probe
    // that could read more than the platform's fetcher would endorse nothing.
    if let Ok(probe) = verification_file_probe::BoundedVerificationFileProbe::new() {
        service = service.with_verification_file_probe(std::sync::Arc::new(probe));
    }
    // The Git source probe is the only way `apps.source.validate` can move a
    // repository from PENDING to VALIDATED. A deployment whose client cannot be
    // built keeps the operation honest instead of unavailable: it reports
    // `GIT_VALIDATION_PROBE_UNAVAILABLE` and leaves the source PENDING rather than
    // endorsing a repository nobody checked.
    match BoundedGitRepositoryProbe::new() {
        Ok(probe) => {
            service = service.with_git_repository_probe(std::sync::Arc::new(probe));
        }
        Err(error) => {
            tracing::warn!(
                "git source validation probe unavailable; apps.source.validate will report \
                 GIT_VALIDATION_PROBE_UNAVAILABLE: {error}"
            );
        }
    }
    if let Some(key_provider) = certificate_material_key_from_env()? {
        service = service.with_certificate_material_key_provider(key_provider);
    }
    if let Some(anchors) = certificate_trust_anchors_from_env()? {
        service = service.with_certificate_trust_anchors(anchors);
    }
    // The issuance engine and the DNS-01 resolver are separate decisions, and both
    // are allowed to be absent. A deployment can host certificates without owning a
    // DNS zone (HTTP-01 only, exact names), and it can own a zone while not issuing.
    // Wiring them independently keeps "no DNS provider configured" from reading as
    // "certificates are unsupported here".
    if let Some(issuance) = certificate_issuance_from_env(&acme_account_pool)? {
        service = service.with_certificate_issuance(issuance);
    }
    // Verifying a stored resolution record asks public DNS, not the provider:
    // a zone with no bound account still gets its records checked, which is the
    // case where the answer matters most. A host that cannot build a resolver
    // keeps the honest `UNREACHABLE` default rather than calling records wrong.
    match dns_record_verification::HickoryDnsRecordVerifier::from_system_config() {
        Ok(verifier) => {
            service = service.with_dns_record_verifier(std::sync::Arc::new(verifier));
        }
        Err(error) => {
            tracing::warn!(
                "DNS record verifier unavailable; domain_zones.dns_records.verify will report \
                 UNREACHABLE until system DNS resolution is available: {error}"
            );
        }
    }

    // Manual DNS-01 release requires a positive TXT lookup. A host that cannot
    // build the system inspector cannot provide that evidence, so release fails
    // closed instead of forwarding an unverified order to the CA.
    match certificate_presentation::HickoryPresentationInspector::from_system_config() {
        Ok(inspector) => {
            service =
                service.with_certificate_presentation_inspector(std::sync::Arc::new(inspector));
        }
        Err(error) => {
            tracing::warn!(
                "DNS presentation inspector unavailable; manual DNS-01 releases will be \
                 refused until system DNS resolution is available: {error}"
            );
        }
    }

    // Archiving issued certificate material into sdkwork-drive is its own switch,
    // not a consequence of having an in-process Drive: writing a tenant's
    // certificates into a space is a product decision, and the design fixes the
    // default as off (SDKWORK_DEPLOY_CERTIFICATE_ARCHIVE unset = off). Off is not a
    // failure: the service records every version's archive row as SKIPPED, which is
    // the honest report. A misconfigured value — an unknown mode, an unsupported
    // bundle policy, an attempt ceiling outside its bounds — fails the boot here
    // rather than at the first issuance.
    let archive_config = certificate_archive_config_from_env()?;
    match certificate_archive_store_from_selection(&drive_pool, &archive_config.selection)? {
        Some(store) => {
            tracing::info!(
                mode = ?archive_config.selection,
                max_attempts = archive_config.retry.max_attempts,
                attempt_timeout_millis = archive_config.attempt_timeout_millis,
                "issued certificate material is archived into sdkwork-drive"
            );
            service = service.with_certificate_archive_store(
                store,
                archive_config.retry,
                archive_config.attempt_timeout_millis,
            );
        }
        None => {
            tracing::info!(
                "certificate archiving is switched off (SDKWORK_DEPLOY_CERTIFICATE_ARCHIVE); \
                 stored versions report archive status SKIPPED"
            );
        }
    }

    // The DNS-01 chain, in the order an issuance falls through it: the certificate's
    // account pin, its zone's pin, the account the center picks for the zone's
    // declared provider, then this deployment's own credential. The deployment-level
    // resolver is built first because it is the one that is allowed to be absent;
    // wrapping it keeps the single-zone installation that never registered a cloud
    // account working unchanged, while giving every installation that did register
    // one the narrower answer. An `Unconfigured` account port is not an error here:
    // it makes the middle two steps decline, which is exactly what an installation
    // with no account center should do.
    let deployment_dns01: Arc<dyn CertificateDns01PresenterPort> =
        match EnvDns01PresenterResolver::from_env()? {
            Some(presenter) => Arc::new(presenter),
            None => Arc::new(UnconfiguredCertificateDns01Presenter),
        };
    service = service.with_certificate_dns01_presenter(Arc::new(
        AccountBackedDns01PresenterResolver::new(
            service_repository,
            cloud_accounts,
            deployment_dns01,
        ),
    ));
    Ok(DeployServiceHost {
        service: Arc::new(service),
    })
}

/// Bootstraps the Deploy repository for executor-style workers (build runner)
/// that need direct repository port access without the full service host.
pub async fn bootstrap_deploy_repository_from_env() -> Result<Arc<DeployRepository>, String> {
    repository_from_env().await
}
