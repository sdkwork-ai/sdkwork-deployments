//! Deploy business service orchestrating repository ports and HTTP API traits.

pub mod app;
pub mod app_capability;
pub mod verification_publication;
pub use verification_publication::{
    normalize_public_host, verification_file_name, PublishedVerificationFile,
    PublicVerificationRepositoryPort, MAX_PUBLIC_FILE_BYTES,
};
mod app_capability_document;

pub use app_capability::{
    AppCapabilityRepositoryPort, DecideAppCapabilityReviewCommand, ListAppCapabilityReviewsCommand,
    ListAppCapabilityRevisionsCommand, LoadAppCapabilityCommand, ReplaceAppCapabilityCommand,
    RetrieveAppCapabilityRevisionCommand, SubmitAppCapabilityReviewCommand,
    DEPLOY_APP_CAPABILITY_APPROVE_PERMISSION,
};
pub use app_capability_document::snapshot_from_capability_response;
pub mod app_composition;
pub mod app_delivery;
pub mod app_domains;
pub mod app_resource_links;
pub mod app_source_specs;
pub mod app_sources;
pub mod backend;
pub mod certificate_archive;
pub mod certificate_caa;
pub mod certificate_dns;
pub mod certificate_dns_account;
pub mod certificate_issuance;
pub mod certificate_issuance_scope;
pub use certificate_issuance_scope::{issuance_scope_for_caller, ISSUE_AS_PLATFORM_PERMISSION};
pub mod certificate_material;
pub mod certificate_presentation;
pub mod certificate_renewal;
pub mod channel_capability_client;
pub mod channel_capability_provider;
pub mod channel_ci_process;
pub mod channel_ci_runner;
pub mod channel_release;
pub mod channel_release_commands;
pub mod channel_release_direct;
pub mod channel_release_observer;
pub mod channel_release_publisher;
pub mod cloud_accounts;
pub mod domain_dns_records;
pub mod domain_dns_verification;
pub mod domain_verification;
pub mod downloads;
pub mod entitlement;
pub mod factory_ops;
pub mod git_repository_probe;
pub mod repository;
pub mod runtime_publication;
mod scaffold_install;
pub mod scaffold_market_access;
pub mod update_targets;
pub mod verification_file;
pub mod wechat_channel_rules;

pub use app_composition::{AppCompositionRepositoryPort, ReplaceAppCompositionCommand};
pub use app_resource_links::{
    AppResourceLinkRepositoryPort, DeleteAppResourceLinkCommand, ListAppResourceLinksCommand,
    UpsertAppResourceLinkCommand,
};
pub use app_source_specs::{
    AppSourceSpecRepositoryPort, BindAppSourceSpecSourceCommand, CreateAppSourceSpecCommand,
    DeclareAppSourceSpecsCommand, DeleteAppSourceSpecCommand, ListAppSourceSpecsQuery,
    UpdateAppSourceSpecCommand,
};
pub use certificate_caa::{
    caa_base_name, caa_parent_name, combine_order_caa_observations, evaluate_caa_policy,
    issuer_domains_for_directory, observe_identifier_caa, observe_order_caa,
    observe_relevant_caa_rrset, reduce_caa_observation, CaaDecisionObservation,
    CaaIndeterminateReason, CaaPolicyOutcome, CaaRecord, CaaRefusalReason, CaaRrset,
    CaaRrsetObservation, CertificateAuthorityAuthorizationPort, CertificateOrderCaaSubject,
    UnconfiguredCertificateAuthorityAuthorization, ACME_METHOD_DNS_01, ACME_METHOD_HTTP_01,
    CAA_PARAM_ACCOUNT_URI, CAA_PARAM_VALIDATION_METHODS, CAA_SUPPORTED_TAGS, CAA_TAG_IODEF,
    CAA_TAG_ISSUE, CAA_TAG_ISSUEWILD, MAX_CAA_TREE_WALK_LABELS,
};
pub use certificate_dns::{build_dns01_presenter, DeployDnsProviderCredential};
pub use certificate_dns_account::AccountBackedDns01PresenterResolver;
pub use certificate_issuance::{
    resolve_challenge_type, CertificateDns01Context, CertificateDns01PresenterPort,
    CertificateDns01Selector, CertificateIssuanceEnvironment, CertificateIssuancePort,
    CertificateIssuanceRequest, CertificateOrderBatchResult, PreparedCertificateChallenge,
    PreparedCertificateOrder, UnconfiguredCertificateDns01Presenter,
};
pub use certificate_material::{seal_issued_material, DeclaredCertificateEvidence};
pub use certificate_renewal::{
    renewal_retry_delay, validate_renew_before_days, CertificateRenewalBatchResult, ValidityPhase,
    ValidityWindow, DEFAULT_RENEW_BEFORE_DAYS, MAXIMUM_RENEWAL_RETRY_SECONDS,
    MAXIMUM_RENEW_BEFORE_DAYS, MINIMUM_RENEW_BEFORE_DAYS, RENEWAL_OVERDUE_GRACE_DAYS,
    SWEEP_LOOKAHEAD_DAYS,
};
pub use channel_capability_client::{
    ChannelCapabilityBearerAuth, ChannelCapabilityTransport, IamChannelCapabilityClient,
    ReqwestChannelCapabilityTransport, StaticChannelCapabilityBearerAuth,
    UnconfiguredChannelCapabilityBearerAuth,
};
pub use channel_capability_provider::IamChannelCapabilityChannelReleaseProvider;
pub use channel_ci_process::TokioChannelCiProcess;
pub use channel_ci_runner::{
    BoundedChannelCiRunner, ChannelCiOutcome, ChannelCiProcess, ChannelCiRunner,
    DirectUploadPolicy, UnconfiguredChannelCiRunner,
};
pub use channel_release::{
    plan_command_transitions, ChannelReleaseCommand, ChannelReleaseProvider,
    MiniProgramAuditObservation, MiniProgramAuditOutcome, MiniProgramAuditSubmission,
    MiniProgramGrayReleaseRequest, MiniProgramReleaseOutcome, MiniProgramReleaseRequest,
    MiniProgramRollbackRequest, MiniProgramUploadOutcome, MiniProgramUploadRequest,
    UnavailableChannelReleaseProvider,
};
pub use channel_release_commands::PortChannelReleaseStore;
pub use channel_release_direct::{
    command_uses_direct_ci, direct_upload_command, plan_direct_upload, plan_miniprogram_ci_upload,
    MiniProgramCiInvocation, MiniProgramCiUploadRequest, MAX_CI_ROBOT, MAX_PROVIDER_VERSION_CHARS,
    MAX_UPLOAD_DESCRIPTION_CHARS, MIN_CI_ROBOT,
};
pub use channel_release_observer::{ChannelReleaseReviewObserver, ChannelReleaseStore};
pub use channel_release_publisher::ChannelReleasePublisher;
pub use domain_dns_records::hostname_matches_record;
pub use domain_dns_verification::{
    clamp_verification_message, DnsRecordVerificationOutcome, DnsRecordVerificationTarget,
    DnsRecordVerifierPort, UnconfiguredDnsRecordVerifier, MAX_VERIFICATION_MESSAGE_CHARS,
};
pub use domain_verification::{
    dns_txt_record_name, dns_txt_record_value, dns_txt_relative_name, normalize_domain_hostname, DNS_TXT_VERIFICATION_PREFIX,
    normalize_zone_apex, relative_name_for_hostname, DomainOwnershipVerifierPort,
    DomainVerificationChallenge, DomainVerificationObservation,
    UnconfiguredDomainOwnershipVerifier,
};
pub use git_repository_probe::{
    BoundedGitRepositoryProbe, GitRepositoryProbePort, GitRepositoryProbeResult,
    GIT_REPOSITORY_PROBE_REDIRECT_LIMIT, GIT_REPOSITORY_PROBE_TIMEOUT,
};
pub use repository::{
    AppIdentityProvisioningTarget, CertificateOrderClaim, CertificateRenewalClaim,
    DeployRepositoryPort, DnsChallengeZone, DnsRecordSnapshotRow, DomainDnsRecordFilter,
    DomainDnsRecordUpsert, DomainDnsSnapshotWrite, DomainHostnameAsset, ExpiredCertificateSweep,
    GitRepositoryValidationWrite, IssuanceAccountScope, ScaffoldReadScope, UpdateAppSourceCommand,
    UpdateAppSourceGitCommand, ZoneDnsSyncTarget,
};
pub use runtime_publication::{
    DeployRuntimeAssignmentMutationPort, DeployRuntimeAssignmentRepositoryPort,
    RuntimeObservationEvidence, RuntimeObservationPersistenceResult, RuntimeObservationState,
    RuntimePublicationBatchResult, RuntimePublicationService,
};
pub use verification_file::{
    verification_platforms, UnconfiguredVerificationFileProbe, VerificationFileDriveRef,
    VerificationFileProbePort, VerificationFileRecord, VerificationCheckTarget, VerificationProbeOutcome,
    MAX_VERIFICATION_FILES_PER_ZONE, VERIFICATION_FILE_CONTENT_MAX, VERIFICATION_FILE_EXTENSIONS,
    VERIFICATION_FILE_NAME_MAX,
};
pub use wechat_channel_rules::{
    domain_quota_exhausted, normalize_domain, validate_wechat_audit_submission,
    validate_wechat_domain_change, validate_wechat_privacy_setting, WechatAuditCategory,
    WechatAuditSubmission, WechatDomainAction, WechatDomainChange, WechatPrivacySetting,
    WechatPrivacyVersion, MAX_AUDIT_CATEGORIES, MAX_AUDIT_FEEDBACK_CHARS,
    MAX_WECHAT_DOMAINS_PER_KIND, WECHAT_DOMAIN_MONTHLY_CHANGE_LIMIT,
};

use std::sync::Arc;

use sdkwork_deploy_certificate_material::{MaterialKeyProvider, TrustAnchorBundle};
use sdkwork_deploy_cloud_account_port::{DeployCloudAccountPort, DeployCloudAccountPortAdapter};
use sdkwork_deploy_content_provider_port::{ContentProviderPort, MemoryContentProviderPort};
use sdkwork_deploy_contract::DeployServiceResult;
use sdkwork_deploy_drive_port::{DeployDrivePort, DeployVerificationObjectStore};
use sdkwork_deploy_identity_lifecycle_port::{
    DeployInstallationLifecyclePort, UnconfiguredInstallationLifecyclePort,
};
use sdkwork_deploy_identity_provisioning_port::{
    DeployIdentityProvisioningPort, UnconfiguredIdentityProvisioningPort,
};

/// Application service for SDKWork Deploy control plane operations.
pub struct DeployService {
    pub(crate) repository: Arc<dyn DeployRepositoryPort>,
    pub(crate) drive: Arc<dyn DeployDrivePort>,
    /// Durable home for verification-file bytes.
    ///
    /// `Option` because the split (HTTP) Drive facade has no in-process object
    /// store: without it a verification file is registered from its inline copy,
    /// which is exactly the behaviour before Drive storage existed. Installing
    /// it turns "the bytes live in Drive" on.
    pub(crate) verification_store: Option<Arc<dyn DeployVerificationObjectStore>>,
    pub(crate) content_provider: Arc<dyn ContentProviderPort>,
    pub(crate) domain_ownership_verifier: Arc<dyn DomainOwnershipVerifierPort>,
    pub(crate) certificate_caa: Arc<dyn CertificateAuthorityAuthorizationPort>,
    /// Custody root for certificate material at rest.
    ///
    /// `Option`, not a default implementation, because there is no safe default:
    /// storing a private key without a master key is exactly the failure this
    /// exists to prevent. An unconfigured service therefore refuses to store a
    /// version rather than silently keeping key material in the clear.
    pub(crate) certificate_material_key: Option<Arc<dyn MaterialKeyProvider>>,
    /// Local trust anchors, used to resolve the root of a chain that stops at an
    /// intermediate — which is what most CAs return.
    ///
    /// Absent by default, and that is safe: without it the service still resolves
    /// an anchor from the chain itself when the chain ends at a self-signed
    /// certificate, and otherwise refuses the request rather than storing a
    /// bundle whose `root.pem` is empty.
    pub(crate) certificate_trust_anchors: Option<Arc<TrustAnchorBundle>>,
    /// The ACME execution engine (PLAN-2026-0003 §9).
    ///
    /// `Option`, not a default, because there is no honest default: an issuance
    /// worker with no engine must refuse to run rather than pretend an order made
    /// progress. A deployment that does not host certificates simply never
    /// installs one.
    pub(crate) certificate_issuer: Option<Arc<dyn CertificateIssuancePort>>,
    /// Resolves the DNS-01 presenter for a hostname, so wildcard and explicitly
    /// DNS-01 certificates can be validated without an operator pasting records.
    /// The default answers "no provider", which is a fact rather than a failure.
    pub(crate) certificate_dns01: Arc<dyn CertificateDns01PresenterPort>,
    /// Asks public DNS whether a stored resolution record actually answers.
    ///
    /// Separate from `certificate_dns01` on purpose: that one resolves a
    /// *credential* to write records, this one resolves a *name* to read what
    /// the world sees. A deployment with no DNS account can still verify, and
    /// the default reports "no resolver" instead of a false "not published".
    pub(crate) dns_record_verifier: Arc<dyn DnsRecordVerifierPort>,
    /// Looks up the TXT records a manual DNS-01 order asked an operator to publish.
    ///
    /// `Option` because a deployment may have no resolvers it trusts. Absent means
    /// the release command is the operator's assertion alone; present means a
    /// record that is checked-and-absent blocks the release instead of spending
    /// one of the CA's failed-validation allowances.
    pub(crate) certificate_presentation_inspector:
        Option<Arc<dyn crate::certificate_presentation::CertificatePresentationInspectorPort>>,
    /// Durable home for issued certificate material, in sdkwork-drive.
    ///
    /// `None` is a deployment with archiving switched off
    /// (`SDKWORK_DEPLOY_CERTIFICATE_ARCHIVE=off`, which is the default). That is
    /// not a failure: every version's archive row is written `SKIPPED`, which says
    /// "nobody asked for this" instead of an error an operator would chase. The
    /// store is a port of its own rather than a reuse of `drive`: archiving has no
    /// per-request actor, writes into a dedicated `certificate` space, and must be
    /// switchable without changing how package uploads work.
    pub(crate) certificate_archive_store:
        Option<Arc<dyn sdkwork_deploy_certificate_archive_port::CertificateArchiveStore>>,
    /// How many attempts an archive row gets, and the ladder between them.
    pub(crate) certificate_archive_retry:
        sdkwork_deploy_certificate_archive_port::ArchiveRetryPolicy,
    /// Ceiling for the attempt made inside an issuance, in milliseconds.
    ///
    /// A number rather than a `Duration` so the struct stays `Send + Sync` cheaply
    /// and the value is exactly what the environment handed over.
    pub(crate) certificate_archive_attempt_timeout_millis: u64,
    /// The cloud account center, as Deploy consumes it.
    ///
    /// The default reports that no account center is reachable rather than an
    /// empty inventory: "this tenant has no DNS account" and "nobody wired the
    /// account center" look the same to an operator and mean opposite things.
    pub(crate) cloud_accounts: Arc<dyn DeployCloudAccountPort>,
    /// The IAM installation writer for created applications (migration 0008).
    ///
    /// The default answers "not configured" rather than failing: a deployment
    /// that hosts no IAM must still be able to create applications, and marking
    /// every one of them `failed` for a step it never attempted would be a lie.
    pub(crate) identity_provisioning: Arc<dyn DeployIdentityProvisioningPort>,
    /// The IAM installation disabler for uninstall (factory section 3 stage 6).
    ///
    /// The default fails closed: archiving an application whose installation
    /// might still issue credentials is the ordering violation the standard
    /// forbids, so "not configured" keeps the application operable.
    pub(crate) identity_lifecycle: Arc<dyn DeployInstallationLifecyclePort>,
    /// Production probe for the verification-file self-check: bounded to what
    /// the platform crawlers themselves can do (timeouts, body caps), because a
    /// self-check with powers the crawler lacks endorses nothing.
    pub(crate) verification_probe: Arc<dyn crate::verification_file::VerificationFileProbePort>,
    /// The outbound HTTP probe a Git source is validated with.
    ///
    /// `Option` because there is no honest default: a deployment that hosts no
    /// egress must report "not checked" rather than pretend a probe it never made
    /// succeeded. Until one is installed, `apps.source.validate` leaves the
    /// repository `PENDING` with `GIT_VALIDATION_PROBE_UNAVAILABLE`.
    pub(crate) git_repository_probe: Option<Arc<dyn GitRepositoryProbePort>>,
    runtime_publication: Option<Arc<RuntimePublicationService>>,
    /// Provider-side channel execution. Fail-closed until a gateway client is
    /// installed; a deployment can never claim a publish the provider rejected.
    pub(crate) channel_release_provider: Arc<dyn crate::channel_release::ChannelReleaseProvider>,
    /// Direct-mode (`self_managed`) upload execution. Fail-closed until the
    /// worker sandbox roots are configured.
    pub(crate) channel_ci_runner: Arc<dyn crate::channel_ci_runner::ChannelCiRunner>,
    /// Required signer for VM artifact-read delegations. Absent means VM
    /// dispatch is unavailable and fails closed.
    pub(crate) vm_artifact_delegation_issuer:
        Option<Arc<dyn crate::app_delivery::VmArtifactDelegationIssuer>>,
}

impl DeployService {
    pub fn new(repository: Arc<dyn DeployRepositoryPort>, drive: Arc<dyn DeployDrivePort>) -> Self {
        Self {
            repository,
            drive,
            verification_store: None,
            content_provider: Arc::new(MemoryContentProviderPort),
            domain_ownership_verifier: Arc::new(UnconfiguredDomainOwnershipVerifier),
            certificate_caa: Arc::new(UnconfiguredCertificateAuthorityAuthorization),
            certificate_material_key: None,
            certificate_trust_anchors: None,
            certificate_issuer: None,
            certificate_dns01: Arc::new(UnconfiguredCertificateDns01Presenter),
            dns_record_verifier: Arc::new(UnconfiguredDnsRecordVerifier),
            certificate_presentation_inspector: None,
            certificate_archive_store: None,
            certificate_archive_retry:
                sdkwork_deploy_certificate_archive_port::ArchiveRetryPolicy::default(),
            certificate_archive_attempt_timeout_millis:
                sdkwork_deploy_certificate_archive_port::selection::DEFAULT_ATTEMPT_TIMEOUT_MILLIS,
            cloud_accounts: Arc::new(DeployCloudAccountPortAdapter::Unconfigured),
            identity_provisioning: Arc::new(UnconfiguredIdentityProvisioningPort),
            identity_lifecycle: Arc::new(UnconfiguredInstallationLifecyclePort),
            verification_probe: Arc::new(
                crate::verification_file::UnconfiguredVerificationFileProbe,
            ),
            git_repository_probe: None,
            runtime_publication: None,
            channel_release_provider: Arc::new(
                crate::channel_release::UnavailableChannelReleaseProvider,
            ),
            channel_ci_runner: Arc::new(crate::channel_ci_runner::UnconfiguredChannelCiRunner),
            vm_artifact_delegation_issuer: None,
        }
    }

    /// Installs the Drive-backed store verification files are written to.
    ///
    /// Optional by design: a deployment that selected the split (HTTP) Drive
    /// facade has no in-process object store, and a verification file is then
    /// registered from its inline copy exactly as before. Installing the store
    /// is what turns "the bytes live in sdkwork-drive" on.
    pub fn with_verification_store(
        mut self,
        store: Arc<dyn DeployVerificationObjectStore>,
    ) -> Self {
        self.verification_store = Some(store);
        self
    }

    pub fn new_with_runtime_publication(
        repository: Arc<dyn DeployRepositoryPort>,
        drive: Arc<dyn DeployDrivePort>,
        content_provider: Arc<dyn ContentProviderPort>,
        domain_ownership_verifier: Arc<dyn DomainOwnershipVerifierPort>,
        runtime_publication: Arc<RuntimePublicationService>,
    ) -> Self {
        Self {
            repository,
            drive,
            verification_store: None,
            content_provider,
            domain_ownership_verifier,
            certificate_caa: Arc::new(UnconfiguredCertificateAuthorityAuthorization),
            certificate_material_key: None,
            certificate_trust_anchors: None,
            certificate_issuer: None,
            certificate_dns01: Arc::new(UnconfiguredCertificateDns01Presenter),
            dns_record_verifier: Arc::new(UnconfiguredDnsRecordVerifier),
            certificate_presentation_inspector: None,
            certificate_archive_store: None,
            certificate_archive_retry:
                sdkwork_deploy_certificate_archive_port::ArchiveRetryPolicy::default(),
            certificate_archive_attempt_timeout_millis:
                sdkwork_deploy_certificate_archive_port::selection::DEFAULT_ATTEMPT_TIMEOUT_MILLIS,
            cloud_accounts: Arc::new(DeployCloudAccountPortAdapter::Unconfigured),
            identity_provisioning: Arc::new(UnconfiguredIdentityProvisioningPort),
            identity_lifecycle: Arc::new(UnconfiguredInstallationLifecyclePort),
            verification_probe: Arc::new(
                crate::verification_file::UnconfiguredVerificationFileProbe,
            ),
            git_repository_probe: None,
            runtime_publication: Some(runtime_publication),
            channel_release_provider: Arc::new(
                crate::channel_release::UnavailableChannelReleaseProvider,
            ),
            channel_ci_runner: Arc::new(crate::channel_ci_runner::UnconfiguredChannelCiRunner),
            vm_artifact_delegation_issuer: None,
        }
    }

    /// Installs the direct-mode (`self_managed`) CI runner.
    pub fn with_channel_ci_runner(
        mut self,
        runner: Arc<dyn crate::channel_ci_runner::ChannelCiRunner>,
    ) -> Self {
        self.channel_ci_runner = runner;
        self
    }

    /// Installs the provider-side channel execution client.
    ///
    /// Without it every publish command fails closed with a conflict, which is
    /// what keeps a "released" status honest.
    pub fn with_channel_release_provider(
        mut self,
        provider: Arc<dyn crate::channel_release::ChannelReleaseProvider>,
    ) -> Self {
        self.channel_release_provider = provider;
        self
    }

    /// Installs the production key-management-backed VM artifact issuer.
    pub fn with_vm_artifact_delegation_issuer(
        mut self,
        issuer: Arc<dyn crate::app_delivery::VmArtifactDelegationIssuer>,
    ) -> Self {
        self.vm_artifact_delegation_issuer = Some(issuer);
        self
    }

    /// Installs the verification-file self-check probe.
    ///
    /// Without it the self-check answers "probe unavailable" rather than
    /// pretending a fetch it never made succeeded.
    pub fn with_verification_file_probe(
        mut self,
        probe: Arc<dyn crate::verification_file::VerificationFileProbePort>,
    ) -> Self {
        self.verification_probe = probe;
        self
    }

    /// Installs the outbound probe that `apps.source.validate` runs against a Git
    /// repository.
    ///
    /// Without it the operation answers `PENDING` with
    /// `GIT_VALIDATION_PROBE_UNAVAILABLE` and the source stays unusable: "we did
    /// not check" must never be written as `VALIDATED`, because `VALIDATED` is
    /// what enables remix.
    pub fn with_git_repository_probe(mut self, probe: Arc<dyn GitRepositoryProbePort>) -> Self {
        self.git_repository_probe = Some(probe);
        self
    }

    /// Replaces the CAA resolver.
    ///
    /// Until a resolver is supplied, every CAA observation is
    /// [`CaaRrset::Unavailable`](crate::CaaRrset::Unavailable): the check is
    /// recorded as unevaluable and enforcement stays with the CA, rather than
    /// the control plane reporting a permission it never established.
    pub fn with_certificate_caa_authorization(
        mut self,
        port: Arc<dyn CertificateAuthorityAuthorizationPort>,
    ) -> Self {
        self.certificate_caa = port;
        self
    }

    /// Installs the master key that certificate material is sealed under.
    ///
    /// Without it the service refuses to store a certificate version at all: a
    /// version whose private key never reached storage is a broken certificate,
    /// whereas a version stored in the clear is a compromised one. Failing is
    /// the lesser harm, and it fails loudly at the first issuance rather than
    /// being discovered during an incident.
    pub fn with_certificate_material_key_provider(
        mut self,
        provider: Arc<dyn MaterialKeyProvider>,
    ) -> Self {
        self.certificate_material_key = Some(provider);
        self
    }

    /// Installs the local trust anchor bundle.
    ///
    /// Needed whenever a CA's chain stops at an intermediate and the worker did
    /// not send the root — Let's Encrypt being the obvious case. Without it,
    /// issuance still succeeds for self-signed and root-including chains.
    pub fn with_certificate_trust_anchors(mut self, anchors: Arc<TrustAnchorBundle>) -> Self {
        self.certificate_trust_anchors = Some(anchors);
        self
    }

    /// Installs the ACME execution engine (PLAN-2026-0003 §9).
    ///
    /// Until it is supplied the issuance worker refuses to run rather than
    /// reporting an order as progress it never made.
    pub fn with_certificate_issuance(mut self, port: Arc<dyn CertificateIssuancePort>) -> Self {
        self.certificate_issuer = Some(port);
        self
    }

    /// Installs the resolver that turns a hostname into a DNS-01 presenter.
    ///
    /// Without one, wildcard and explicitly DNS-01 certificates cannot be issued
    /// automatically. The worker reports the missing credential and fails the
    /// order; it never downgrades the validation method, because a downgrade
    /// would be refused by the CA only after spending an order against the
    /// tenant's rate-limit budget.
    pub fn with_certificate_dns01_presenter(
        mut self,
        port: Arc<dyn CertificateDns01PresenterPort>,
    ) -> Self {
        self.certificate_dns01 = port;
        self
    }

    /// Installs the public-DNS verifier used by `domain_zones.dns_records.verify`.
    ///
    /// Independent of the DNS-01 presenter: verifying a stored record asks a
    /// resolver what the name answers, which needs no provider credential. Until
    /// one is installed, the check reports `UNREACHABLE` — "nobody could ask" —
    /// rather than falsely marking a record as not published.
    pub fn with_dns_record_verifier(mut self, port: Arc<dyn DnsRecordVerifierPort>) -> Self {
        self.dns_record_verifier = port;
        self
    }

    /// Installs the Drive store issued certificate material is archived to.
    ///
    /// Optional by design. Without it, every stored version gets an archive row in
    /// `SKIPPED` — the deployment genuinely does not archive, and reporting that as
    /// a failure would send an operator to debug a Drive nobody configured.
    ///
    /// The retry ladder and the inline attempt ceiling travel with the store
    /// because they are only meaningful when something can be archived; both are
    /// validated by the caller (the selection loader), so a bad value fails
    /// startup rather than the first issuance.
    pub fn with_certificate_archive_store(
        mut self,
        store: Arc<dyn sdkwork_deploy_certificate_archive_port::CertificateArchiveStore>,
        retry: sdkwork_deploy_certificate_archive_port::ArchiveRetryPolicy,
        attempt_timeout_millis: u64,
    ) -> Self {
        self.certificate_archive_store = Some(store);
        self.certificate_archive_retry = retry;
        self.certificate_archive_attempt_timeout_millis = attempt_timeout_millis;
        self
    }

    /// Installs the cloud account center this deployment reads DNS credentials
    /// from.
    ///
    /// Until it is supplied, listing accounts and resolving a credential both
    /// report that no account center is reachable. That is deliberately not the
    /// same as "no accounts": a zone may be created without one (its DNS-01 then
    /// falls back to the deployment-level provider configuration), and an operator
    /// seeing an empty inventory instead of a wiring error would conclude the
    /// tenant has no credentials when the truth is that nobody configured the
    /// port.
    /// Installs the TXT visibility checker used by the manual DNS-01 release.
    pub fn with_certificate_presentation_inspector(
        mut self,
        inspector: Arc<dyn crate::certificate_presentation::CertificatePresentationInspectorPort>,
    ) -> Self {
        self.certificate_presentation_inspector = Some(inspector);
        self
    }

    pub fn with_cloud_accounts(mut self, port: Arc<dyn DeployCloudAccountPort>) -> Self {
        self.cloud_accounts = port;
        self
    }

    /// Installs the writer that provisions an IAM installation for every created
    /// application.
    ///
    /// Until it is supplied, `apps.create` leaves `identity_status` at its
    /// `pending_identity` default and calls nothing: "no IAM here" must not read
    /// as "IAM failed here".
    pub fn with_identity_provisioning(
        mut self,
        port: Arc<dyn DeployIdentityProvisioningPort>,
    ) -> Self {
        self.identity_provisioning = port;
        self
    }

    /// Installs the IAM installation disabler the uninstall command calls.
    ///
    /// Until it is supplied, `apps.uninstall` refuses to archive: it records the
    /// stage as `failed` and leaves the application operable, because a
    /// deployment that cannot stop issuance has not completed the first step of
    /// the uninstall sequence.
    pub fn with_identity_lifecycle(
        mut self,
        port: Arc<dyn DeployInstallationLifecyclePort>,
    ) -> Self {
        self.identity_lifecycle = port;
        self
    }

    /// Whether an ACME engine is installed.
    ///
    /// Exposed so a worker can decide *not to start* rather than discover the
    /// absence one failed batch at a time: refusing to claim is the only way to
    /// leave the order backlog untouched.
    pub fn certificate_issuance_configured(&self) -> bool {
        self.certificate_issuer.is_some()
    }

    pub fn runtime_publication(&self) -> Option<&Arc<RuntimePublicationService>> {
        self.runtime_publication.as_ref()
    }

    pub async fn ready_check(&self) -> DeployServiceResult<()> {
        self.repository.ready_check().await
    }
}
