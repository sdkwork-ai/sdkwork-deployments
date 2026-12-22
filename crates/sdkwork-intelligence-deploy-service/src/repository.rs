//! Repository port consumed by the deploy service layer.

use async_trait::async_trait;
use sdkwork_deploy_certificate_material::SealedCertificateFile;
use sdkwork_deploy_contract::{
    AcmeAccountPage, AcmeAccountResponse, AppDatabaseMigrationPage, AppDatabaseMigrationResponse,
    AppDatabaseProfilePage, AppDatabaseProfileResponse, AppDeploymentPage, AppDeploymentResponse,
    AppDomainPage, AppEnvironmentPage, AppEnvironmentResponse, AppPage, AppReleasePage,
    AppReleaseResponse, AppResponse, AppSourceKind, AppSourceResponse, AppStorageSnapshotPage,
    AppStorageSnapshotResponse, ApplicationScaffoldPage, ApplicationScaffoldResponse,
    ApplicationScaffoldSummaryPage, ApplicationScaffoldVersionPage,
    ApplicationScaffoldVersionResponse, ArtifactPage, ArtifactResponse, AuditLogPage, BuildPage,
    BuildQueuePage, BuildResponse, BuildTemplatePage, BuildTemplateResponse, CdnDomainPage,
    CdnDomainResponse, CertificateChallengePage, CertificateOrderPage, CertificateOrderResponse,
    CertificatePage, CertificateRenewalPage, CertificateResponse, ChannelPage, ChannelResponse,
    ChannelRolloutPage, ChannelRolloutResponse, CreateAcmeAccountRequest,
    CreateAppDatabaseMigrationRequest, CreateAppDatabaseProfileRequest, CreateAppDeploymentRequest,
    CreateAppEnvironmentRequest, CreateAppReleaseRequest, CreateAppRequest,
    CreateApplicationScaffoldRequest, CreateApplicationScaffoldVersionRequest,
    CreateArtifactRequest, CreateBuildRequest, CreateBuildTemplateRequest, CreateCdnDomainRequest,
    CreateCertificateRequest, CreateDeployUploadSessionRequest, CreateDomainHostnameRequest,
    CreateDomainZoneRequest, CreateEnvVariableRequest, CreateHealthCheckRequest,
    CreateNginxConfigRequest, CreateNodeClusterRequest, CreatePlatformTargetRequest,
    CreateScaffoldCategoryRequest, CreateServerRequest, CreateSigningIdentityRequest,
    CreateSourceRepositoryRequest, DeployServiceError, DeployServiceResult,
    DeployUploadSessionResponse, DeploymentStatus, DomainDnsRecordPage, DomainDnsRecordResponse,
    DomainHostnamePage, DomainHostnameResponse, DomainZonePage, DomainZoneResponse,
    EntitlementProjectionPage, EnvVariablePage, EnvVariableResponse, EnvironmentPromotionPage,
    EnvironmentPromotionResponse, HealthCheckPage, HealthCheckResponse,
    ListApplicationScaffoldsAdminQuery, ListApplicationScaffoldsQuery, ListAppsQuery,
    ListDomainZonesQuery, ListMarketplaceScaffoldsQuery, ListNginxConfigsQuery, NginxConfigPage,
    NginxConfigResponse, NginxReloadResponse, NginxStatusResponse, NginxValidateResponse,
    NodeClusterPage, NodeClusterResponse, OwnershipReach, PackagePage, PackageResponse,
    PlatformTargetPage, PlatformTargetResponse, PromoteChannelRequest, PromoteEnvironmentRequest,
    ProvisionAppDomainsResult, RegisterPackageRequest, ReleaseStatus,
    RequestCertificateOrderRequest, ResolvedDeployServer, RetentionRunResponse, RunnerHealthPage,
    ScaffoldCategoryPage, ScaffoldCategoryResponse, ServerPage, ServerResponse,
    SigningIdentityHealthPage, SigningIdentityPage, SigningIdentityResponse, SourceEventPage,
    SourceEventResponse, SourceRepositoryPage, SourceRepositoryResponse, UpdateAcmeAccountRequest,
    UpdateAppDatabaseProfileRequest, UpdateAppEnvironmentRequest, UpdateAppRequest,
    UpdateApplicationScaffoldAdminRequest, UpdateApplicationScaffoldRequest,
    UpdateBuildStateRequest, UpdateCdnDomainRequest, UpdateDomainZoneRequest,
    UpdateNginxConfigRequest, UpdateNodeClusterRequest, UpdateScaffoldCategoryRequest,
    UpdateServerRequest, UsageEventPage, UsageEventResponse, UsageReconciliationResponse,
    VmDeploymentDispatchRequest, VmDeploymentObservationRequest,
};
use sdkwork_deploy_core::{GitRepositoryValidationStatus, GitValidationErrorCode};

use crate::{CertificateOrderCaaSubject, DomainVerificationChallenge};
use sdkwork_deploy_contract::{
    DownloadCardDto, DownloadCatalogDto, DownloadCatalogSummaryDto, DownloadItemDto,
    DownloadUpdateDto, PublishUpdateReleaseRequest, RollbackUpdateReleaseRequest, UpdateReleaseDto,
    UpdateRolloutRequest, UpdateTargetDto, UpsertDownloadCardRequest, UpsertDownloadCatalogRequest,
    UpsertDownloadItemRequest, UpsertDownloadUpdateRequest, UpsertUpdateTargetRequest,
};
use sdkwork_deploy_contract::{UsageEventIngestItem, UsageEventQuery, UsageIngestResult};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InsertAuditLogCommand {
    pub tenant_id: i64,
    pub organization_id: i64,
    pub operator_id: i64,
    pub action: String,
    pub target_type: String,
    pub target_id: Option<i64>,
    pub target_uuid: Option<String>,
}

/// Immutable package/release projection needed to dispatch one Deployments
/// application deployment to a Compute-selected VM target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VmDeploymentDispatchCandidate {
    pub app_id: String,
    pub platform_target_id: String,
    pub deployment_id: String,
    pub release_id: String,
    pub package_id: String,
    pub package_format: String,
    pub package_status: String,
    pub package_size_bytes: i64,
    pub checksum_sha256: String,
    pub manifest_sha256: String,
    pub drive_node_id: Option<String>,
    pub drive_node_version_id: Option<String>,
    pub drive_space_id: Option<String>,
    pub runtime_reference: Option<String>,
    pub release_status: String,
    pub deployment_kind: String,
    pub deployment_target: String,
    pub deployment_status: String,
    pub dispatch_binding: Option<VmDeploymentDispatchBinding>,
    pub dispatch_bound_at_unix_ms: Option<i64>,
}

/// Identity tuple persisted on a Deployments-owned application deployment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VmDeploymentDispatchBinding {
    pub subject_id: String,
    pub project_id: Option<String>,
    pub task_id: String,
    pub compute_operation_id: String,
    pub compute_idempotency_key: String,
    pub workload_operation_id: String,
    pub workload_idempotency_key: String,
    pub runtime_profile: String,
    pub fencing_generation: i64,
    pub deadline_unix_ms: i64,
}

/// Existing VM binding plus the last applied VM execution observation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VmDeploymentObservationState {
    pub binding: VmDeploymentDispatchBinding,
    pub sequence: Option<i64>,
    pub observation_idempotency_key: Option<String>,
    pub status: Option<String>,
    pub execution_ref: Option<String>,
    pub result_digest_sha256: Option<String>,
    pub observed_at: Option<String>,
}

/// The deploy-application facts one IAM provisioning call needs, read back from
/// the committed `deploy_app` row.
///
/// `deploy_application_id` is the row's BIGINT `id` (never the uuid): IAM stores
/// it in `iam_application_installation.deploy_application_id` under a unique index, and
/// the deployment access token's subject is that same value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppIdentityProvisioningTarget {
    /// `deploy_app.id` as a decimal string.
    pub deploy_application_id: String,
    pub tenant_id: String,
    /// `"0"` when the application carries no organization, matching IAM's own
    /// "no organization" convention.
    pub organization_id: String,
    /// Stable IAM `instance_key`: the application uuid, so a slug rename cannot
    /// look like a new installation.
    pub instance_key: String,
    pub display_name: String,
    pub environment: String,
    pub app_kind: String,
    /// `deploy_app.owner_type`: the ownership level the installation must
    /// mirror (`TENANT`, `ORGANIZATION`, `USER`, or the platform-internal
    /// `PLATFORM`).
    pub ownership_scope: String,
    /// `deploy_app.user_id`: the owner for a `USER` application, absent
    /// otherwise.
    pub owner_user_id: Option<String>,
    /// `deploy_app.identity_provisioning_key`, claimed (and persisted) by
    /// [`DeployRepositoryPort::begin_app_identity_provisioning`].
    pub provisioning_idempotency_key: String,
    /// `deploy_app.identity_status` before this attempt.
    pub identity_status: String,
}

/// Usage fact emitted by the service layer. The `deduplication_key` scoped to
/// the tenant makes delivery idempotent (build number, package checksum,
/// deployment uuid based) so retried flows never double-bill.
/// A source repository matched to a webhook payload.
#[derive(Clone, Debug)]
pub struct RepositoryMatch {
    pub tenant_id: i64,
    pub app_id: String,
    pub repository_id: String,
    pub repository_internal_id: i64,
    pub app_internal_id: i64,
    pub default_branch: String,
}

/// A build trigger candidate for a source event (active target with a
/// governed template).
#[derive(Clone, Debug)]
pub struct TriggerTarget {
    pub platform_target_id: String,
    pub template_id: String,
}

#[derive(Clone, Debug)]
pub struct InsertUsageEventCommand {
    pub tenant_id: i64,
    pub organization_id: i64,
    pub app_id: Option<i64>,
    /// Binding public internal id (`deploy_app_binding.id`) for per-domain
    /// traffic attribution.
    pub binding_id: Option<i64>,
    pub period_start: String,
    pub dimension: String,
    pub quantity: i64,
    pub unit: String,
    pub source_target_uuid: Option<String>,
    pub source_window_id: Option<String>,
    pub deduplication_key: String,
    /// Traffic attribution (hostname, server IP, app id, status class, …).
    pub attribution: Option<serde_json::Value>,
    /// Structured serving hostname (normalized) for indexed per-hostname reads;
    /// `None` keeps the legacy JSON-only attribution.
    pub hostname_ascii: Option<String>,
    /// `deploy_cdn_domain.id` when the fact resolved through a CDN mapping.
    pub cdn_domain_id: Option<i64>,
    /// CDN provider family for `cdn.*` facts.
    pub cdn_provider: Option<String>,
    /// IAM provider-account reference the measuring pull ran under.
    pub provider_account_id: Option<String>,
}

/// Fixes one daily resident-storage gauge for an application scope. The app
/// is addressed by public uuid; the repository resolves tenant ownership and
/// the internal id in the same transaction as the upsert.
#[derive(Clone, Debug)]
pub struct UpsertAppStorageSnapshotCommand {
    pub tenant_id: i64,
    pub organization_id: i64,
    pub app_id: String,
    pub environment: String,
    /// UTC calendar day (`YYYY-MM-DD`) the gauge describes.
    pub snapshot_date: String,
    pub drive_space_id: Option<String>,
    pub provider_resource_uuid: Option<String>,
    pub storage_scope: String,
    pub used_bytes: i64,
    pub object_count: i64,
    pub file_count: i64,
    pub source: String,
    pub source_revision: Option<String>,
    pub captured_at: Option<String>,
}

/// Records one CDN statistics pull window in the coverage ledger.
#[derive(Clone, Debug)]
pub struct RecordCdnUsagePullRunCommand {
    pub tenant_id: i64,
    pub cdn_domain_id: String,
    pub window_start: String,
    pub window_end: String,
    pub pull_status: String,
    pub facts_ingested: i64,
    pub facts_duplicated: i64,
    pub facts_rejected: i64,
    pub provider_request_ref: Option<String>,
    pub error_code: Option<String>,
    pub error_message: Option<String>,
}

/// Internal pull-ledger row (worker-facing; not a wire DTO).
#[derive(Clone, Debug)]
pub struct CdnUsagePullRunRecord {
    pub id: String,
    pub cdn_domain_id: String,
    pub cdn_provider: String,
    pub provider_account_id: String,
    pub window_start: String,
    pub window_end: String,
    pub pull_status: String,
    pub facts_ingested: i64,
    pub facts_duplicated: i64,
    pub facts_rejected: i64,
    pub attempted_at: String,
    pub completed_at: Option<String>,
}

/// A certificate the renewal sweep has claimed, with everything needed to open
/// its order and to record what was handed over.
///
/// `previous_*` are captured at claim time on purpose: once the replacement is
/// stored the old version is superseded, and reading its window then would
/// describe the wrong certificate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CertificateRenewalClaim {
    pub tenant_id: i64,
    /// The renewal attempt's uuid, and the idempotency key's basis: retrying the
    /// same attempt must not open a second order.
    pub renewal_uuid: String,
    pub certificate_uuid: String,
    pub attempt_no: i32,
    pub renew_before_days: i32,
    pub previous_version_uuid: Option<String>,
    pub previous_not_before: Option<String>,
    pub previous_not_after: Option<String>,
}

/// The organization and acting user that own a certificate's Drive folders.
///
/// Two nullable ids rather than a join because the folders they select are
/// reserved segments when absent: an automated certification has neither, and
/// `None` is a real answer, not a missing one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CertificateArchiveOwnership {
    pub organization_id: Option<String>,
    pub actor_id: Option<String>,
}

/// A certificate order the issuance worker has claimed.
///
/// Carries the certificate's public uuid rather than its internal id, so the
/// worker reloads everything else through the same surface an HTTP request uses
/// and no part of the executor depends on physical row identity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CertificateOrderClaim {
    pub tenant_id: i64,
    pub order_uuid: String,
    pub certificate_uuid: String,
    /// The order status recorded when the claim was granted. This is the state
    /// machine's `from` value, so a claimed order never has to guess where it
    /// left off — and a reclaimed one resumes from wherever the previous worker
    /// actually stopped rather than from where it was expected to stop.
    pub status: String,
    /// Attempts consumed so far, including the one this claim just charged.
    pub attempt_count: i32,
    pub requested_version_no: i64,
    /// `MANAGED` or `MANUAL`. The executor branches on this: a manual order
    /// without a CA order yet must prepare challenges and park, not issue.
    pub presentation_mode: String,
    /// The CA order URL recorded by the preparation pass. `None` on a manual
    /// order means "challenges not prepared yet"; `Some` means the resume pass.
    pub external_order_url: Option<String>,
    /// Whether this order already carries the operator's release. A manual order
    /// without one is still waiting for a human (or, for a renewal nobody can
    /// click, for the worker's own self-check).
    pub presentation_released: bool,
    /// The ACME directory of the account this order is bound to.
    ///
    /// Carried on the claim so issuance can prove the CA it is about to talk to is
    /// the one the account names. Without it the engine's deployment-wide directory
    /// silently wins, and a tenant configured for the production CA gets staging
    /// certificates that the console still labels as production.
    pub account_directory_url: Option<String>,
    /// The contact address recorded on the account this order is bound to.
    ///
    /// Carried on the claim because the engine registers the CA account with it, and the
    /// registration is what the authority validates: an address the operator entered in
    /// the console must be the address submitted, not a deployment-wide default.
    pub account_contact_email: Option<String>,
}

/// Who is asking for a certificate, in terms of the CA account they may use.
///
/// The distinction is a responsibility boundary, not a convenience: the platform's own
/// account carries the operator's contact address and the platform's rate-limit budget,
/// while a customer's account carries theirs. Resolving one as the other is how an
/// expiry notice for a customer's domain ends up in the operator's mailbox, and how one
/// customer's retry storm spends another's quota.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IssuanceAccountScope {
    /// An administrator operating the platform: uses the profile's default account.
    Platform,
    /// An organization issuing for a shared domain: uses that organization's account.
    Organization { organization_id: i64 },
    /// A tenant user issuing for themselves: must use their own account.
    User { user_id: i64 },
}

/// What one expiry sweep changed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ExpiredCertificateSweep {
    /// Certificates moved from `ACTIVE` to `EXPIRED`.
    pub certificates_expired: i64,
    /// Versions moved from `ACTIVE` to `EXPIRED`.
    pub versions_expired: i64,
    /// Open renewal attempts cancelled because the certificate they were
    /// replacing expired first.
    pub renewals_cancelled: i64,
}

impl ExpiredCertificateSweep {
    /// Whether the sweep changed nothing.
    ///
    /// A sweep runs on a timer for as long as the service is up, so the caller
    /// needs to distinguish "housekeeping ran" from "something retired" before
    /// deciding whether it is worth a log line.
    pub fn is_empty(&self) -> bool {
        self.certificates_expired == 0 && self.versions_expired == 0 && self.renewals_cancelled == 0
    }
}

/// Where a hostname's `_acme-challenge` record has to be published, and which
/// cloud account has authority to publish it.
///
/// Resolved from the hostname because that is what an issuance order carries: the
/// order knows the names it must prove, and the zone that owns them is a lookup
/// away. Looking it up here rather than threading it through the order keeps the
/// order's own rows independent of the domain inventory, which is what lets a
/// certificate be re-issued after its zone was re-pinned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DnsChallengeZone {
    /// The zone apex that owns the record. `_acme-challenge` is published
    /// relative to this, not to the requested hostname.
    pub zone_apex: String,
    /// The DNS family the zone declared when it was created, in the canonical
    /// uppercase spelling. `None` when the zone never recorded one, in which case
    /// the account's own vendor is the only statement of who serves the records.
    pub dns_provider: Option<String>,
    /// The provider-side zone identity, for families that address a zone by an
    /// opaque id instead of by name.
    pub provider_zone_ref: Option<String>,
    /// The cloud account pinned to this zone, if any.
    pub provider_account_id: Option<String>,
}

/// The Zone a resolution-records sync targets.
///
/// The snapshot rows key on the internal id, the provider inventory is read
/// for the apex, and the account binding decides which credential answers —
/// the same three facts the sync operation needs, carried once so the store
/// read and the provider call cannot disagree about which Zone they describe.
#[derive(Clone, Debug)]
pub struct ZoneDnsSyncTarget {
    pub zone_id: i64,
    pub apex_hostname: String,
    pub dns_provider: Option<String>,
    pub provider_account_id: Option<String>,
}

/// One active hostname of a Zone, for the sync's record-to-hostname match.
#[derive(Clone, Debug)]
pub struct DomainHostnameAsset {
    pub domain_id: i64,
    pub hostname_ascii: String,
    pub hostname_type: String,
}

/// One row of a provider inventory read, expressed in store terms.
///
/// The service converts the provider adapter's record type into this row so
/// the repository depends on no DNS adapter: the store writes what it is
/// given, and the vocabulary of providers stops at the service boundary.
#[derive(Clone, Debug)]
pub struct DnsRecordSnapshotRow {
    pub record_name: String,
    pub record_type: String,
    pub record_value: String,
    pub ttl_seconds: Option<i32>,
    pub priority: Option<i32>,
    pub record_line: Option<String>,
    pub provider_record_ref: Option<String>,
    /// The hostname this record resolves, matched by the service before the
    /// write; `None` for a record whose owner matches no registered hostname.
    pub domain_id: Option<i64>,
}

/// One sync run's whole write: the read's metadata plus every row.
///
/// The store replaces the Zone's snapshot in one transaction, so this carries
/// the complete inventory rather than a diff — the truth is "what the provider
/// answered now", not a merge with a previous answer.
#[derive(Clone, Debug)]
pub struct DomainDnsSnapshotWrite {
    pub dns_provider: String,
    pub provider_account_id: String,
    pub synced_at: String,
    pub records: Vec<DnsRecordSnapshotRow>,
}

/// The restrictions of a snapshot read.
///
/// `hostname_id` selects one hostname's rows — the sync already applied the
/// wildcard semantics when it stamped `domain_id`. `host` is the 主机记录
/// keyword filter (substring, case-insensitive) and `record_type` the exact
/// type filter — the pair Aliyun's own 解析设置 page offers. Absent members
/// filter nothing.
#[derive(Clone, Debug, Default)]
pub struct DomainDnsRecordFilter {
    pub hostname_id: Option<String>,
    pub host: Option<String>,
    pub record_type: Option<String>,
}

/// One resolution-record write, expressed in store terms: the snapshot row
/// fields a create/update produces, with the hostname match already applied.
#[derive(Clone, Debug)]
pub struct DomainDnsRecordUpsert {
    pub record_name: String,
    pub record_type: String,
    pub record_value: String,
    pub ttl_seconds: Option<i32>,
    pub priority: Option<i32>,
    pub record_line: Option<String>,
    pub domain_id: Option<i64>,
    pub dns_provider: String,
    pub provider_account_id: String,
    pub provider_record_ref: Option<String>,
    /// Whether public DNS was observed to serve this record at write time.
    ///
    /// A brand-new row is `UNVERIFIED`: storing a record is not evidence that
    /// it resolves, and a create must never claim a verification it did not
    /// perform. The explicit verify operation is the only writer of the other
    /// states.
    pub verification_status: String,
    /// The resolver's words behind a non-`VERIFIED` state, already clamped.
    pub verification_message: Option<String>,
}

/// Ownership and marketplace state of one listing, for the install-flow
/// authorization decision.
///
/// Deliberately metadata only: a caller that may not read the listing still
/// receives no listing body, and a draft's existence stays indistinguishable
/// from a missing row because the service answers both as "not found".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScaffoldReadScope {
    pub author_user_id: i64,
    pub visibility: String,
    pub status: String,
}

// The trait's methods are grouped by the aggregate they read or write.
//
// `AppSourceSpecRepositoryPort` is a supertrait rather than another block of
// methods here because the source-spec aggregate has its own port shape: it is
// implemented by the same repository but its CRUD surface is derived from the
// spec contract, not from the deploy repository's request-level methods.
#[async_trait]
pub trait DeployRepositoryPort:
    crate::AppCompositionRepositoryPort
    + crate::AppResourceLinkRepositoryPort
    + crate::AppSourceSpecRepositoryPort
    + crate::AppCapabilityRepositoryPort
    + Send
    + Sync
{
    async fn ready_check(&self) -> DeployServiceResult<()>;

    /// Resolves the zone that owns `hostname` and the account pinned to it.
    ///
    /// Answers `Ok(None)` for a hostname this tenant has no zone for, which is a
    /// normal state rather than an error: a certificate may cover a name whose zone
    /// rows were never created here, and an issuance then falls back to the
    /// deployment-level provider configuration.
    async fn retrieve_dns_challenge_zone(
        &self,
        tenant_id: i64,
        hostname: &str,
    ) -> DeployServiceResult<Option<DnsChallengeZone>>;

    /// Lists the root domains this caller may reach.
    ///
    /// `owner` carries the caller's own subject and the reach it was granted. The
    /// domain inventory is user-private by default (`IAM_SPEC.md` 5.1: a personal
    /// session's data domain is the authenticated user's own data), so a zone
    /// owned by somebody else is not listed even though it lives in the same
    /// tenant. NULL-owner zones are the platform's `app.<suffix>` inventory, which
    /// is tenant-level by nature and stays visible to every member.
    ///
    /// [`OwnershipReach::can_manage_all_ownership`] is what the administrator
    /// surface carries: it lifts the per-user half of the predicate so the
    /// tenant's whole domain inventory is listed, while the tenant half is always
    /// bound by the caller and the reach never crosses it.
    async fn list_domain_zones(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        query: &ListDomainZonesQuery,
    ) -> DeployServiceResult<DomainZonePage>;

    async fn create_domain_zone(
        &self,
        tenant_id: i64,
        organization_id: Option<i64>,
        actor_id: Option<i64>,
        request: &CreateDomainZoneRequest,
    ) -> DeployServiceResult<DomainZoneResponse>;

    /// owner is the caller's reach; see [Self::list_domain_zones].
    async fn retrieve_domain_zone(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
    ) -> DeployServiceResult<DomainZoneResponse>;

    async fn update_domain_zone(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        request: &UpdateDomainZoneRequest,
    ) -> DeployServiceResult<DomainZoneResponse>;

    /// owner is the caller's reach; see [Self::list_domain_zones].
    async fn delete_domain_zone(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
    ) -> DeployServiceResult<()>;

    /// Every verification file registered on the Zone, platform order first.
    async fn list_dns_zone_verification_files(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
    ) -> DeployServiceResult<Vec<crate::verification_file::VerificationFileRecord>>;

    /// Registers a verification file, replacing the row with the same
    /// `(zone, file_name)` — a platform that reissues its file replaces the
    /// previous one whole.
    async fn upsert_dns_zone_verification_file(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        platform: &str,
        file_name: &str,
        content: &str,
        // Where the bytes were written in sdkwork-drive, when a store is
        // installed; `None` keeps the pre-Drive shape (inline content only).
        drive: Option<&crate::verification_file::VerificationFileDriveRef>,
        hostname_id: Option<i64>,
    ) -> DeployServiceResult<crate::verification_file::VerificationFileRecord>;

    /// Persists a file against the exact host resolved for this upload.
    async fn upsert_bound_verification_file(
        &self,
        _tenant_id: i64,
        _owner: OwnershipReach,
        _zone_id: &str,
        _platform: &str,
        _file_name: &str,
        _content: &str,
        _drive: Option<&crate::verification_file::VerificationFileDriveRef>,
        _hostname: String,
    ) -> DeployServiceResult<crate::verification_file::VerificationFileRecord> {
        Err(DeployServiceError::Internal(
            "bound verification publication is not implemented".into(),
        ))
    }

    /// Resolves an exact publication host using the caller's zone and ownership.
    /// An explicit hostnameId wins; otherwise the hostname is normalized, existing
    /// names reuse their id, and an unregistered exact DNS owner uses its optional
    /// DNS row as the publication owner.
    async fn resolve_verification_file_hostname(
        &self,
        _tenant_id: i64,
        _owner: OwnershipReach,
        _zone_id: &str,
        _hostname_id: Option<&str>,
        _hostname: Option<&str>,
    ) -> DeployServiceResult<Option<(i64, String)>> {
        Err(DeployServiceError::Internal(
            "verification publication host is not implemented".into(),
        ))
    }

    async fn retrieve_domain_verification_target(
        &self,
        _tenant_id: i64,
        _owner: OwnershipReach,
        _zone_id: &str,
        _file_id: &str,
    ) -> DeployServiceResult<Option<crate::verification_file::VerificationCheckTarget>> {
        Err(DeployServiceError::Internal(
            "verification check target is not implemented".into(),
        ))
    }

    /// Stores an internal TXT ownership challenge and returns only its public
    /// projection. It never confirms a hostname from the presence of a file.
    async fn issue_verification_hostname_challenge(
        &self,
        _tenant_id: i64,
        _owner: OwnershipReach,
        _zone_id: &str,
        _file_id: &str,
    ) -> DeployServiceResult<crate::verification_file::VerificationCheckTarget> {
        Err(DeployServiceError::Internal(
            "verification ownership challenge is not implemented".into(),
        ))
    }

    /// Reads one verification file by its own id; `not_found` when the zone has
    /// no such file.
    async fn retrieve_dns_zone_verification_file(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        file_id: &str,
    ) -> DeployServiceResult<crate::verification_file::VerificationFileRecord>;

    /// Deletes one verification file; `false` when the zone had no such file.
    async fn delete_dns_zone_verification_file(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        file_id: &str,
    ) -> DeployServiceResult<bool>;

    /// owner is the caller's reach; see [Self::list_domain_zones].
    async fn list_domain_hostnames(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<DomainHostnamePage>;

    /// The Zone a resolution-records sync targets, or `None` when the id is
    /// unknown (the sync refuses rather than guessing an apex).
    async fn domain_zone_dns_sync_target(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
    ) -> DeployServiceResult<Option<ZoneDnsSyncTarget>>;

    /// Every active hostname of the Zone, for the sync's record match.
    /// Bounded by the Zone's hostname inventory, which is why it is a plain
    /// read rather than a paged one.
    async fn list_domain_hostname_assets(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
    ) -> DeployServiceResult<Vec<DomainHostnameAsset>>;

    /// Replaces the Zone's whole resolution-record snapshot in one
    /// transaction and returns the stored row count. The Zone row is locked
    /// for the write, so a concurrent delete cannot free the zone under the
    /// snapshot.
    async fn replace_domain_zone_dns_records(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        snapshot: &DomainDnsSnapshotWrite,
    ) -> DeployServiceResult<i64>;

    /// Pages the stored snapshot, optionally restricted to one hostname.
    /// Store-level pagination: the page bounds bound the query, not a
    /// post-read slice. `owner` scopes the read to the caller's own
    /// zones; see [`Self::list_domain_zones`].
    async fn list_domain_zone_dns_records(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        filter: &DomainDnsRecordFilter,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<DomainDnsRecordPage>;

    /// Appends one write-through row to the stored snapshot, answered with the
    /// stored row's uuid. The provider write has already happened; this is the
    /// join so the page reads one table.
    async fn insert_domain_zone_dns_record(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        record: &DomainDnsRecordUpsert,
    ) -> DeployServiceResult<DomainDnsRecordResponse>;

    /// Replaces one stored row in place after a provider update.
    async fn update_domain_zone_dns_record(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        record_id: &str,
        record: &DomainDnsRecordUpsert,
    ) -> DeployServiceResult<DomainDnsRecordResponse>;

    /// Flips one stored row's provider-side state after the vendor accepted
    /// the pause/resume.
    async fn set_domain_zone_dns_record_status(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        record_id: &str,
        enabled: bool,
    ) -> DeployServiceResult<DomainDnsRecordResponse>;

    /// Removes one stored row after the provider confirmed the delete.
    async fn delete_domain_zone_dns_record(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        record_id: &str,
    ) -> DeployServiceResult<()>;

    /// Stores the result of one public-DNS verification check and returns the
    /// row as the page renders it.
    ///
    /// Writes the record's own verification state only. It never touches
    /// `record_status`, because whether the provider paused a record and
    /// whether the public DNS serves it are different questions.
    async fn set_domain_zone_dns_record_verification(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        record_id: &str,
        verification_status: &str,
        verification_message: Option<&str>,
    ) -> DeployServiceResult<DomainDnsRecordResponse>;

    /// Loads one stored row, so a verification check can ask about the owner
    /// and value the operator actually saved.
    async fn retrieve_domain_zone_dns_record(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        record_id: &str,
    ) -> DeployServiceResult<DomainDnsRecordResponse>;

    /// Loads one stored row's provider record ref, for the write that has to
    /// address the vendor by its own id.
    async fn domain_zone_dns_record_ref(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        record_id: &str,
    ) -> DeployServiceResult<Option<String>>;

    async fn create_domain_hostname(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        request: &CreateDomainHostnameRequest,
    ) -> DeployServiceResult<DomainHostnameResponse>;

    /// Declare-or-reuse a hostname by relative name; see
    /// [`Self::create_domain_hostname`] for the strict, operator-driven variant.
    async fn ensure_domain_hostname(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        relative_name: &str,
    ) -> DeployServiceResult<DomainHostnameResponse>;

    /// owner is the caller's reach; see [Self::list_domain_zones].
    async fn retrieve_domain_hostname(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        hostname_id: &str,
    ) -> DeployServiceResult<DomainHostnameResponse>;

    async fn update_domain_hostname(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        hostname_id: &str,
        request: &sdkwork_deploy_contract::UpdateDomainHostnameRequest,
    ) -> DeployServiceResult<DomainHostnameResponse>;

    /// owner is the caller's reach; see [Self::list_domain_zones].
    async fn delete_domain_hostname(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        hostname_id: &str,
    ) -> DeployServiceResult<()>;

    /// owner is the caller's reach; see [Self::list_domain_zones].
    async fn domain_hostname_verification_challenge(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        hostname_id: &str,
    ) -> DeployServiceResult<DomainVerificationChallenge>;

    /// owner is the caller's reach; see [Self::list_domain_zones].
    async fn confirm_domain_hostname_verification(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        hostname_id: &str,
        verification_id: &str,
        observed_sha256: &str,
        verifier_identity: &str,
    ) -> DeployServiceResult<bool>;

    async fn set_app_status(
        &self,
        tenant_id: i64,
        app_id: &str,
        status: i32,
    ) -> DeployServiceResult<AppResponse>;

    /// Lists artifacts visible to the caller.
    ///
    /// `app_scope` is the deploy application the caller's credential proves
    /// (`APPLICATION_IDENTITY_SPEC.md` §4.3 — data-plane queries filter by
    /// `(tenant_id, app_id)`). `None` keeps the tenant-wide listing for a caller
    /// whose credential names no application.
    async fn list_artifacts(
        &self,
        tenant_id: i64,
        app_scope: Option<&str>,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<ArtifactPage>;

    /// Registers an artifact, binding its `app_id` to `app_scope` when present.
    async fn create_artifact_from_drive(
        &self,
        tenant_id: i64,
        app_scope: Option<&str>,
        request: &CreateArtifactRequest,
    ) -> DeployServiceResult<ArtifactResponse>;

    async fn retrieve_artifact(
        &self,
        tenant_id: i64,
        app_scope: Option<&str>,
        artifact_id: &str,
    ) -> DeployServiceResult<ArtifactResponse>;

    async fn retain_artifact(
        &self,
        tenant_id: i64,
        app_scope: Option<&str>,
        artifact_id: &str,
    ) -> DeployServiceResult<()>;

    async fn create_artifact_from_upload_session(
        &self,
        tenant_id: i64,
        app_scope: Option<&str>,
        upload_session_id: &str,
        checksum_sha256: &str,
    ) -> DeployServiceResult<ArtifactResponse>;

    async fn list_env_variables(
        &self,
        tenant_id: i64,
        app_id: &str,
        environment: Option<&str>,
    ) -> DeployServiceResult<EnvVariablePage>;

    async fn create_env_variable(
        &self,
        tenant_id: i64,
        app_id: &str,
        request: &CreateEnvVariableRequest,
    ) -> DeployServiceResult<EnvVariableResponse>;

    async fn list_certificates(
        &self,
        tenant_id: i64,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<CertificatePage>;

    /// Lists the tenant's revoked certificates, newest revocation first.
    ///
    /// Defaulted so a repository double keeps compiling; the concrete adapter overrides
    /// it. A double that returned an empty page would let a test claim there were no
    /// revocations when it simply could not answer.
    async fn list_revoked_certificates(
        &self,
        tenant_id: i64,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<CertificatePage> {
        let _ = (tenant_id, page, page_size);
        Err(DeployServiceError::Internal(
            "revoked certificate listing is not implemented by this repository".to_owned(),
        ))
    }

    async fn create_certificate(
        &self,
        tenant_id: i64,
        organization_id: Option<i64>,
        actor_id: Option<i64>,
        idempotency_key: &str,
        request: &CreateCertificateRequest,
    ) -> DeployServiceResult<CertificateResponse>;

    async fn retrieve_certificate(
        &self,
        tenant_id: i64,
        certificate_id: &str,
    ) -> DeployServiceResult<CertificateResponse>;

    async fn delete_certificate(
        &self,
        tenant_id: i64,
        certificate_id: &str,
    ) -> DeployServiceResult<()>;

    async fn renew_certificate(
        &self,
        tenant_id: i64,
        certificate_id: &str,
    ) -> DeployServiceResult<CertificateResponse>;

    /// Applies an operator's change to a certificate's editable settings.
    ///
    /// Defaulted to "not implemented" so a repository double only has to own what
    /// it exercises; a store that can renew but not edit simply leaves the
    /// contract's methods answering the honest refusal.
    async fn update_certificate(
        &self,
        _tenant_id: i64,
        _certificate_id: &str,
        _request: &sdkwork_deploy_contract::UpdateCertificateRequest,
    ) -> DeployServiceResult<CertificateResponse> {
        Err(DeployServiceError::Internal(
            "certificate update is not supported by this repository".to_owned(),
        ))
    }

    /// Removes a just-created certificate row whose first order could not be opened.
    ///
    /// Defaulted to doing nothing, so a store that cannot roll back keeps the old
    /// behaviour (the row stays and the error is reported) instead of failing the
    /// creation twice.
    async fn rollback_certificate_creation(
        &self,
        _tenant_id: i64,
        _certificate_id: &str,
    ) -> DeployServiceResult<()> {
        Ok(())
    }

    /// Stores the CA-suggested renewal window for one certificate.
    ///
    /// Defaulted to a no-op so a repository double keeps compiling: recording an
    /// advisory suggestion is not something every implementation must implement.
    async fn record_certificate_ari_window(
        &self,
        tenant_id: i64,
        certificate_id: &str,
        window_start: &str,
        window_end: &str,
        checked_at: &str,
    ) -> DeployServiceResult<()> {
        let _ = (
            tenant_id,
            certificate_id,
            window_start,
            window_end,
            checked_at,
        );
        Ok(())
    }

    /// Claims one due archive row and marks it `STORING`.
    ///
    /// The archive row is the outbox the version transaction wrote, and claiming it
    /// is what makes two workers — the one finishing an issuance and the one
    /// draining the backlog — unable to upload the same version at once. The claim
    /// is a conditional update on the row's own status and schedule, so a row that
    /// another worker holds, or one whose backoff has not elapsed, is not handed
    /// out. Returns `None` when there is nothing due.
    ///
    /// Defaulted to `None` so a repository double that never archives keeps
    /// compiling; a deployment without an archive store never calls it.
    async fn claim_due_certificate_archive(
        &self,
        now: &str,
        exclude_version_id: Option<&str>,
    ) -> DeployServiceResult<Option<sdkwork_deploy_contract::CertificateArchiveClaim>> {
        let _ = (now, exclude_version_id);
        Ok(None)
    }

    /// The organization and acting user that own a certificate's Drive folders.
    ///
    /// Read separately from the certificate read model because ownership is not
    /// part of a certificate's public shape: it selects folders and is audited,
    /// it is not something a client reads. Defaulted to "no owner" so a
    /// repository double keeps compiling and lands in the reserved segments,
    /// which is exactly where automation belongs.
    async fn certificate_archive_ownership(
        &self,
        tenant_id: i64,
        certificate_id: &str,
    ) -> DeployServiceResult<CertificateArchiveOwnership> {
        let _ = (tenant_id, certificate_id);
        Ok(CertificateArchiveOwnership::default())
    }

    /// Records whether the edge serves a certificate's current version.
    ///
    /// Answers `false` when the certificate has no archived version, which the
    /// caller reports as "not issued yet". Defaulted to `false` so a repository
    /// double that never archives cannot pretend a switch was stored.
    async fn set_certificate_serving(
        &self,
        tenant_id: i64,
        certificate_id: &str,
        enabled: bool,
    ) -> DeployServiceResult<bool> {
        let _ = (tenant_id, certificate_id, enabled);
        Ok(false)
    }

    /// Marks one archive row `ARCHIVED` and records where the files landed.
    ///
    /// Fenced on `STORING` so a worker that lost the row cannot overwrite another
    /// worker's result. Returns whether this call moved the row.
    async fn mark_certificate_archive_archived(
        &self,
        tenant_id: i64,
        certificate_version_uuid: &str,
        outcome: &sdkwork_deploy_contract::CertificateArchiveOutcome,
    ) -> DeployServiceResult<bool> {
        let _ = (tenant_id, certificate_version_uuid, outcome);
        Ok(false)
    }

    /// Records a failed archive attempt: another attempt with a backoff, or
    /// `FAILED` once the budget is spent.
    ///
    /// Addressed by the archive row's internal id, which the claim returned: the
    /// claim is the moment this worker took the row, and only the holder may write
    /// the outcome. Fenced on `STORING` for the same reason as the success path.
    /// Returns the status the row now holds.
    async fn record_certificate_archive_failure(
        &self,
        tenant_id: i64,
        archive_row_id: i64,
        error_code: &str,
        attempt_count: i32,
        next_attempt_at: Option<&str>,
        status: sdkwork_deploy_contract::CertificateArchiveStatus,
    ) -> DeployServiceResult<sdkwork_deploy_contract::CertificateArchiveStatus> {
        let _ = (
            tenant_id,
            archive_row_id,
            error_code,
            attempt_count,
            next_attempt_at,
            status,
        );
        Ok(status)
    }

    /// Re-arms the archive of a certificate's served version after an operator's
    /// explicit retry.
    ///
    /// Clears the backoff and the failure, but does not touch `attempt_count`:
    /// the count is how many times this control plane tried, and resetting it
    /// would misreport that history. Returns `true` when a row was re-armed, and
    /// `false` when there was nothing to retry — already archived, or archiving is
    /// switched off — which is a retry-safe answer rather than an error.
    async fn retry_certificate_archive(
        &self,
        tenant_id: i64,
        certificate_id: &str,
        now: &str,
    ) -> DeployServiceResult<bool> {
        let _ = (tenant_id, certificate_id, now);
        Ok(false)
    }

    /// Marks the archive row of one version `SKIPPED`.
    ///
    /// What a deployment with archiving switched off records instead of a
    /// `PENDING` row it will never attempt. Fenced on a non-final status so a row
    /// that another process already archived is left alone.
    async fn skip_certificate_archive(
        &self,
        tenant_id: i64,
        certificate_version_id: &str,
        reason_code: &str,
    ) -> DeployServiceResult<()> {
        let _ = (tenant_id, certificate_version_id, reason_code);
        Ok(())
    }

    /// Records the manual DNS-01 presentation for one challenge of an order.
    ///
    /// Defaulted to a no-op so repository doubles that never run a manual order
    /// keep compiling.
    #[allow(clippy::too_many_arguments)]
    async fn record_challenge_presentation(
        &self,
        tenant_id: i64,
        order_id: &str,
        hostname: &str,
        record_name: &str,
        record_value: &str,
        expires_at: &str,
        presentation_ref: Option<&str>,
    ) -> DeployServiceResult<()> {
        let _ = (
            tenant_id,
            order_id,
            hostname,
            record_name,
            record_value,
            expires_at,
            presentation_ref,
        );
        Ok(())
    }

    /// Releases a parked manual order, returning whether this call released it.
    async fn mark_order_presentation_ready(
        &self,
        tenant_id: i64,
        order_id: &str,
        ready_at: &str,
    ) -> DeployServiceResult<bool> {
        let _ = (tenant_id, order_id, ready_at);
        Ok(false)
    }

    /// Records the CA order URL produced by a two-phase preparation pass.
    async fn record_certificate_order_external_url(
        &self,
        tenant_id: i64,
        order_id: &str,
        external_order_url: &str,
    ) -> DeployServiceResult<()> {
        let _ = (tenant_id, order_id, external_order_url);
        Ok(())
    }

    /// Releases the parked manual order of one certificate.
    async fn release_manual_order_for_certificate(
        &self,
        tenant_id: i64,
        certificate_id: &str,
        ready_at: &str,
    ) -> DeployServiceResult<bool> {
        let _ = (tenant_id, certificate_id, ready_at);
        Ok(false)
    }

    /// Drops the lease a preparation pass took, once the order is parked.
    ///
    /// A parked manual order has no CA conversation in flight: it waits for a
    /// human to publish a TXT record. Keeping the 15-minute claim lease on it
    /// would make the completion pass wait for the lease to lapse after the
    /// operator releases the record — the release command records the intent but
    /// the claim predicate still sees a live lease. Fenced on `lease_owner` so a
    /// pass can only drop its own claim.
    async fn release_certificate_order_lease(
        &self,
        tenant_id: i64,
        order_id: &str,
        lease_owner: &str,
    ) -> DeployServiceResult<bool> {
        let _ = (tenant_id, order_id, lease_owner);
        Ok(false)
    }

    /// Drops any lease still held by a released manual order.
    ///
    /// Covers the crash window where a preparation pass recorded the challenge
    /// records and the CA order but died before dropping its own lease: the
    /// operator's release is the point at which that order must become claimable.
    /// Restricted to `CHALLENGE_PRESENTING` + `presentation_ready_at` so a worker
    /// already advancing the order is never disturbed.
    async fn clear_released_manual_order_lease(
        &self,
        tenant_id: i64,
        certificate_id: &str,
    ) -> DeployServiceResult<bool> {
        let _ = (tenant_id, certificate_id);
        Ok(false)
    }

    /// Reads the manual presentation instructions of a certificate's latest
    /// manual order.
    async fn list_certificate_presentations(
        &self,
        tenant_id: i64,
        certificate_id: &str,
    ) -> DeployServiceResult<sdkwork_deploy_contract::CertificateChallengePresentationList> {
        let _ = (tenant_id, certificate_id);
        Ok(Default::default())
    }

    async fn list_health_checks(
        &self,
        tenant_id: i64,
        app_id: &str,
    ) -> DeployServiceResult<HealthCheckPage>;

    async fn create_health_check(
        &self,
        tenant_id: i64,
        app_id: &str,
        request: &CreateHealthCheckRequest,
    ) -> DeployServiceResult<HealthCheckResponse>;

    async fn list_nginx_configs(
        &self,
        tenant_id: Option<i64>,
        query: &ListNginxConfigsQuery,
    ) -> DeployServiceResult<NginxConfigPage>;

    async fn create_nginx_config(
        &self,
        tenant_id: i64,
        request: &CreateNginxConfigRequest,
    ) -> DeployServiceResult<NginxConfigResponse>;

    async fn retrieve_nginx_config(
        &self,
        tenant_id: Option<i64>,
        config_id: &str,
    ) -> DeployServiceResult<NginxConfigResponse>;

    async fn update_nginx_config(
        &self,
        tenant_id: Option<i64>,
        config_id: &str,
        request: &UpdateNginxConfigRequest,
    ) -> DeployServiceResult<NginxConfigResponse>;

    async fn validate_nginx_config(
        &self,
        tenant_id: Option<i64>,
        config_id: &str,
    ) -> DeployServiceResult<NginxValidateResponse>;

    async fn deploy_nginx_config(
        &self,
        tenant_id: Option<i64>,
        config_id: &str,
    ) -> DeployServiceResult<NginxConfigResponse>;

    async fn reload_nginx(&self) -> DeployServiceResult<NginxReloadResponse>;

    async fn retrieve_nginx_status(
        &self,
        tenant_id: Option<i64>,
    ) -> DeployServiceResult<NginxStatusResponse>;

    async fn list_servers(
        &self,
        tenant_id: i64,
        page: i32,
        page_size: i32,
        cluster_id: Option<String>,
    ) -> DeployServiceResult<ServerPage>;

    async fn create_server(
        &self,
        tenant_id: i64,
        request: &CreateServerRequest,
    ) -> DeployServiceResult<ServerResponse>;

    async fn update_server(
        &self,
        tenant_id: i64,
        server_id: &str,
        request: &UpdateServerRequest,
    ) -> DeployServiceResult<ServerResponse>;

    async fn list_node_clusters(
        &self,
        tenant_id: i64,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<NodeClusterPage>;

    async fn create_node_cluster(
        &self,
        tenant_id: i64,
        request: &CreateNodeClusterRequest,
    ) -> DeployServiceResult<NodeClusterResponse>;

    async fn update_node_cluster(
        &self,
        tenant_id: i64,
        cluster_id: &str,
        request: &UpdateNodeClusterRequest,
    ) -> DeployServiceResult<NodeClusterResponse>;

    async fn list_audit_logs(
        &self,
        tenant_id: Option<i64>,
        query: &sdkwork_deploy_contract::AuditLogQuery,
        cursor: Option<&str>,
    ) -> DeployServiceResult<AuditLogPage>;

    async fn insert_audit_log(&self, command: InsertAuditLogCommand) -> DeployServiceResult<()>;

    /// Records the Drive-backed upload session, binding its `app_id` to
    /// `app_scope` when the caller's credential proves one.
    async fn create_upload_session_ref(
        &self,
        tenant_id: i64,
        app_scope: Option<&str>,
        request: &CreateDeployUploadSessionRequest,
        drive: &DeployUploadSessionResponse,
    ) -> DeployServiceResult<DeployUploadSessionResponse>;

    /// Idempotency replay lookup, narrowed to the caller's application when the
    /// credential proves one: two applications in a tenant must not observe each
    /// other's sessions through a shared key.
    async fn find_upload_session_by_idempotency_key(
        &self,
        tenant_id: i64,
        app_scope: Option<&str>,
        idempotency_key: &str,
    ) -> DeployServiceResult<Option<DeployUploadSessionResponse>>;

    async fn retrieve_upload_session_ref(
        &self,
        tenant_id: i64,
        app_scope: Option<&str>,
        upload_session_id: &str,
    ) -> DeployServiceResult<DeployUploadSessionResponse>;

    async fn update_upload_session_status(
        &self,
        tenant_id: i64,
        app_scope: Option<&str>,
        upload_session_id: &str,
        status: i32,
        drive_node_id: Option<&str>,
    ) -> DeployServiceResult<DeployUploadSessionResponse>;

    // -- unified app delivery (REQ-2026-0002) --------------------------------

    async fn create_app(
        &self,
        tenant_id: i64,
        organization_id: Option<i64>,
        actor_id: Option<i64>,
        idempotency_key: Option<&str>,
        request: &CreateAppRequest,
    ) -> DeployServiceResult<AppResponse>;

    /// List the apps this subject may reach.
    ///
    /// `actor_id` and `organization_id` are the caller's subject, not filters:
    /// they drive the reachability gate inside the implementation, so a tenant
    /// member sees the shared levels plus their own apps rather than the whole
    /// tenant. `query.ownership_scope` / `query.organization_id` / `query.app_kind`
    /// only narrow further.
    async fn list_apps(
        &self,
        tenant_id: i64,
        actor_id: Option<i64>,
        organization_id: Option<i64>,
        query: &ListAppsQuery,
    ) -> DeployServiceResult<AppPage>;

    /// The operator ledger: optional tenant scope, no app owner gate.
    ///
    /// `tenant_filter` is `None` only for a platform operator context that
    /// carries no tenant; every tenant-bound caller resolves to exactly one
    /// tenant and one organization scope. `organization_filter` is the
    /// verified subject scope for a tenant-bound login (the sentinel `0` for
    /// TENANT, the positive claim for ORGANIZATION), and `None` only for the
    /// cross-tenant platform operator ledger.
    async fn list_apps_admin(
        &self,
        tenant_filter: Option<i64>,
        organization_filter: Option<i64>,
        query: &ListAppsQuery,
    ) -> DeployServiceResult<AppPage>;

    async fn retrieve_app(&self, tenant_id: i64, app_id: &str) -> DeployServiceResult<AppResponse>;

    async fn update_app(
        &self,
        tenant_id: i64,
        actor_id: Option<i64>,
        organization_id: Option<i64>,
        app_id: &str,
        request: &UpdateAppRequest,
    ) -> DeployServiceResult<AppResponse>;

    // -- IAM identity provisioning (migration 0008) ---------------------------

    /// Reads `deploy_app.identity_status` without claiming the provisioning key.
    ///
    /// [`Self::begin_app_identity_provisioning`] claims the key as a side effect.
    /// A retry entry point must decide "already active → do nothing" *before*
    /// that, otherwise a no-op call would write a key onto an `active` row that
    /// has none — the exact anomaly the reconciliation runbook says to report
    /// rather than silently normalise. This read is therefore separate and
    /// side-effect free.
    async fn retrieve_app_identity_status(
        &self,
        tenant_id: i64,
        app_id: &str,
    ) -> DeployServiceResult<String>;

    /// Claims the application's stable IAM provisioning key and reads back the
    /// fields a provisioning call needs.
    ///
    /// The key is `deploy:{deploy_app.id}`: derived from the row's own primary
    /// key, so it is stable across retries and across processes without a
    /// read-modify-write race, and `COALESCE` keeps whatever an earlier attempt
    /// already persisted. `uk_deploy_app_identity_provisioning_key` is what
    /// makes a second, different key for the same application impossible.
    async fn begin_app_identity_provisioning(
        &self,
        tenant_id: i64,
        app_id: &str,
    ) -> DeployServiceResult<AppIdentityProvisioningTarget>;

    /// Records the outcome of one IAM provisioning attempt on `deploy_app`.
    ///
    /// `status` must be one of `pending_identity` | `active` | `failed`; the
    /// column's CHECK constraint rejects anything else, which is the intended
    /// failure mode of a typo here.
    async fn record_app_identity_status(
        &self,
        tenant_id: i64,
        app_id: &str,
        status: &str,
    ) -> DeployServiceResult<()>;

    /// Loads the facts the factory readiness derivation needs for one application
    /// (`sdkwork_deploy_core::derive_factory_readiness`).
    ///
    /// Reads the app row, live platform targets, the optional remix source, the
    /// environment statuses, and whether the deploy-side default-domain plan
    /// exists. Nothing is stored: readiness is derived on every read.
    async fn factory_readiness_facts(
        &self,
        tenant_id: i64,
        app_id: &str,
    ) -> DeployServiceResult<sdkwork_deploy_core::FactoryReadinessFacts>;

    /// Writes one durable uninstall stage marker (`deploy_app.uninstall_status`).
    async fn mark_uninstall_stage(
        &self,
        tenant_id: i64,
        app_id: &str,
        stage: &str,
    ) -> DeployServiceResult<()>;

    /// Archives the application and disables its environments after the
    /// installation was disabled. Forward-only; never deletes a row.
    async fn archive_app(&self, tenant_id: i64, app_id: &str) -> DeployServiceResult<()>;

    /// Reads `(uninstall_status, app_status)` for the uninstall response.
    async fn retrieve_uninstall_state(
        &self,
        tenant_id: i64,
        app_id: &str,
    ) -> DeployServiceResult<(String, String)>;

    /// Reconciles the factory's soft cross-module references for one tenant
    /// (`APPLICATION_FACTORY_DEPLOYMENT_SPEC.md` section 9). Read-only: the report
    /// names dangling references and unavailable authorities, it never repairs.
    async fn reconcile_factory_references(
        &self,
        tenant_id: i64,
    ) -> DeployServiceResult<sdkwork_deploy_contract::AppFactoryReconciliation>;

    async fn list_app_domains(
        &self,
        tenant_id: i64,
        app_id: &str,
    ) -> DeployServiceResult<AppDomainPage>;

    async fn create_platform_target(
        &self,
        tenant_id: i64,
        app_id: &str,
        actor_id: Option<i64>,
        request: &CreatePlatformTargetRequest,
    ) -> DeployServiceResult<PlatformTargetResponse>;

    async fn list_platform_targets(
        &self,
        tenant_id: i64,
        app_id: &str,
    ) -> DeployServiceResult<PlatformTargetPage>;

    async fn retrieve_platform_target(
        &self,
        tenant_id: i64,
        app_id: &str,
        target_id: &str,
    ) -> DeployServiceResult<PlatformTargetResponse>;

    async fn create_source_repository(
        &self,
        tenant_id: i64,
        app_id: &str,
        actor_id: Option<i64>,
        request: &CreateSourceRepositoryRequest,
    ) -> DeployServiceResult<SourceRepositoryResponse>;

    async fn list_source_repositories(
        &self,
        tenant_id: i64,
        app_id: &str,
    ) -> DeployServiceResult<SourceRepositoryPage>;

    async fn retrieve_source_repository(
        &self,
        tenant_id: i64,
        app_id: &str,
        repo_id: &str,
    ) -> DeployServiceResult<SourceRepositoryResponse>;

    async fn create_build_template(
        &self,
        tenant_id: i64,
        actor_id: Option<i64>,
        request: &CreateBuildTemplateRequest,
    ) -> DeployServiceResult<BuildTemplateResponse>;

    async fn list_build_templates(
        &self,
        tenant_id: i64,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<BuildTemplatePage>;

    async fn retrieve_build_template(
        &self,
        tenant_id: i64,
        template_id: &str,
    ) -> DeployServiceResult<BuildTemplateResponse>;

    async fn create_build(
        &self,
        tenant_id: i64,
        actor_id: Option<i64>,
        request: &CreateBuildRequest,
    ) -> DeployServiceResult<BuildResponse>;

    async fn list_builds(
        &self,
        tenant_id: i64,
        app_id: &str,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<BuildPage>;

    async fn retrieve_build(
        &self,
        tenant_id: i64,
        app_id: &str,
        build_id: &str,
    ) -> DeployServiceResult<BuildResponse>;

    async fn update_build_state(
        &self,
        tenant_id: i64,
        app_id: &str,
        build_id: &str,
        request: &UpdateBuildStateRequest,
    ) -> DeployServiceResult<BuildResponse>;

    async fn claim_next_build(
        &self,
        tenant_id: i64,
        runner_node_uuid: &str,
        runner_version: &str,
    ) -> DeployServiceResult<Option<BuildResponse>>;

    /// Resolves (app uuid, platform target uuid, platform) for a build so
    /// package registration can enforce platform/format rules.
    async fn resolve_build_platform(
        &self,
        tenant_id: i64,
        build_id: &str,
    ) -> DeployServiceResult<(String, String, String)>;

    async fn register_package(
        &self,
        tenant_id: i64,
        actor_id: Option<i64>,
        request: &RegisterPackageRequest,
    ) -> DeployServiceResult<PackageResponse>;

    async fn list_packages(
        &self,
        tenant_id: i64,
        app_id: &str,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<PackagePage>;

    async fn retrieve_package(
        &self,
        tenant_id: i64,
        app_id: &str,
        package_id: &str,
    ) -> DeployServiceResult<PackageResponse>;

    async fn create_app_release(
        &self,
        tenant_id: i64,
        actor_id: Option<i64>,
        request: &CreateAppReleaseRequest,
    ) -> DeployServiceResult<AppReleaseResponse>;

    async fn list_app_releases(
        &self,
        tenant_id: i64,
        app_id: &str,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<AppReleasePage>;

    async fn list_channel_releases(
        &self,
        tenant_id: i64,
        app_id: &str,
        environment: Option<&str>,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<sdkwork_deploy_contract::ChannelReleasePage>;

    async fn retrieve_channel_release(
        &self,
        tenant_id: i64,
        app_id: &str,
        release_id: &str,
    ) -> DeployServiceResult<sdkwork_deploy_contract::ChannelReleaseResponse>;

    async fn create_channel_release(
        &self,
        tenant_id: i64,
        actor_id: Option<i64>,
        app_id: &str,
        request: &sdkwork_deploy_contract::CreateChannelReleaseRequest,
    ) -> DeployServiceResult<sdkwork_deploy_contract::ChannelReleaseResponse>;

    async fn transition_channel_release(
        &self,
        tenant_id: i64,
        app_id: &str,
        release_id: &str,
        request: &sdkwork_deploy_contract::TransitionChannelReleaseRequest,
    ) -> DeployServiceResult<sdkwork_deploy_contract::ChannelReleaseResponse>;

    async fn set_channel_release_gray(
        &self,
        tenant_id: i64,
        app_id: &str,
        release_id: &str,
        gray_percentage: u16,
    ) -> DeployServiceResult<()>;
    async fn retrieve_app_release(
        &self,
        tenant_id: i64,
        app_id: &str,
        release_id: &str,
    ) -> DeployServiceResult<AppReleaseResponse>;

    async fn update_app_release_status(
        &self,
        tenant_id: i64,
        app_id: &str,
        release_id: &str,
        release_status: ReleaseStatus,
    ) -> DeployServiceResult<AppReleaseResponse>;

    async fn ensure_release_channel(
        &self,
        tenant_id: i64,
        app_id: &str,
        target_id: &str,
        channel_key: &str,
    ) -> DeployServiceResult<ChannelResponse>;

    async fn retrieve_channel(
        &self,
        tenant_id: i64,
        app_id: &str,
        channel_id: &str,
    ) -> DeployServiceResult<ChannelResponse>;

    async fn list_channels(&self, tenant_id: i64, app_id: &str)
        -> DeployServiceResult<ChannelPage>;

    async fn promote_channel(
        &self,
        tenant_id: i64,
        app_id: &str,
        channel_id: &str,
        actor_id: Option<i64>,
        request: &PromoteChannelRequest,
    ) -> DeployServiceResult<ChannelRolloutResponse>;

    async fn list_channel_rollouts(
        &self,
        tenant_id: i64,
        app_id: &str,
        channel_id: &str,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<ChannelRolloutPage>;

    async fn create_app_deployment(
        &self,
        tenant_id: i64,
        actor_id: Option<i64>,
        request: &CreateAppDeploymentRequest,
    ) -> DeployServiceResult<AppDeploymentResponse>;

    async fn list_app_deployments(
        &self,
        tenant_id: i64,
        app_id: &str,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<AppDeploymentPage>;

    async fn retrieve_app_deployment(
        &self,
        tenant_id: i64,
        app_id: &str,
        deployment_id: &str,
    ) -> DeployServiceResult<AppDeploymentResponse>;

    async fn resolve_vm_deployment_dispatch(
        &self,
        _tenant_id: i64,
        _app_id: &str,
        _deployment_id: &str,
    ) -> DeployServiceResult<VmDeploymentDispatchCandidate> {
        Err(DeployServiceError::Internal(
            "VM deployment dispatch is not implemented".to_owned(),
        ))
    }

    async fn bind_vm_deployment_dispatch(
        &self,
        _tenant_id: i64,
        _app_id: &str,
        _deployment_id: &str,
        _request: &VmDeploymentDispatchRequest,
    ) -> DeployServiceResult<AppDeploymentResponse> {
        Err(DeployServiceError::Internal(
            "VM deployment dispatch is not implemented".to_owned(),
        ))
    }

    async fn vm_deployment_observation_state(
        &self,
        _tenant_id: i64,
        _app_id: &str,
        _deployment_id: &str,
    ) -> DeployServiceResult<VmDeploymentObservationState> {
        Err(DeployServiceError::Internal(
            "VM deployment observation is not implemented".to_owned(),
        ))
    }

    async fn report_vm_deployment_observation(
        &self,
        _tenant_id: i64,
        _app_id: &str,
        _deployment_id: &str,
        _request: &VmDeploymentObservationRequest,
    ) -> DeployServiceResult<AppDeploymentResponse> {
        Err(DeployServiceError::Internal(
            "VM deployment observation is not implemented".to_owned(),
        ))
    }

    /// Lists deployments currently in platform review states for
    /// review-observation polling.
    async fn list_review_pending_deployments(
        &self,
        tenant_id: i64,
        limit: i64,
    ) -> DeployServiceResult<Vec<AppDeploymentResponse>>;

    async fn update_app_deployment_state(
        &self,
        tenant_id: i64,
        app_id: &str,
        deployment_id: &str,
        deployment_status: DeploymentStatus,
        platform_review_ref: Option<&str>,
    ) -> DeployServiceResult<AppDeploymentResponse>;

    async fn create_signing_identity(
        &self,
        tenant_id: i64,
        actor_id: Option<i64>,
        request: &CreateSigningIdentityRequest,
    ) -> DeployServiceResult<SigningIdentityResponse>;

    async fn list_signing_identities(
        &self,
        tenant_id: i64,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<SigningIdentityPage>;

    async fn retrieve_signing_identity(
        &self,
        tenant_id: i64,
        identity_id: &str,
    ) -> DeployServiceResult<SigningIdentityResponse>;

    /// Records one usage fact (idempotent on the tenant deduplication key);
    /// metering failures must never block the primary operation.
    async fn insert_usage_event(
        &self,
        command: &InsertUsageEventCommand,
    ) -> DeployServiceResult<UsageEventResponse>;

    async fn list_usage_events(
        &self,
        tenant_id: i64,
        query: &UsageEventQuery,
    ) -> DeployServiceResult<UsageEventPage>;

    /// Batch-ingest traffic usage events submitted by a Web Server node.
    /// Each event is deduplicated; binding/site uuids are resolved to
    /// internal ids and tenant attribution is derived from the binding when
    /// the node could not attribute it.
    async fn insert_usage_events_batch(
        &self,
        events: &[UsageEventIngestItem],
    ) -> DeployServiceResult<UsageIngestResult>;

    // -- CDN subdomain mappings & storage snapshots (REQ-2026-0003) -----------

    async fn create_cdn_domain(
        &self,
        tenant_id: i64,
        actor_id: Option<i64>,
        app_id: &str,
        request: &CreateCdnDomainRequest,
    ) -> DeployServiceResult<CdnDomainResponse>;

    async fn list_cdn_domains(
        &self,
        tenant_id: i64,
        app_id: &str,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<CdnDomainPage>;

    async fn update_cdn_domain(
        &self,
        tenant_id: i64,
        actor_id: Option<i64>,
        app_id: &str,
        cdn_domain_id: &str,
        request: &UpdateCdnDomainRequest,
    ) -> DeployServiceResult<CdnDomainResponse>;

    /// Fixes (upserts) one daily storage gauge. Re-capturing a day replaces
    /// the row only when the incoming source revision/capture is newer.
    async fn upsert_app_storage_snapshot(
        &self,
        command: &UpsertAppStorageSnapshotCommand,
    ) -> DeployServiceResult<AppStorageSnapshotResponse>;

    async fn list_app_storage_snapshots(
        &self,
        tenant_id: i64,
        app_id: &str,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<AppStorageSnapshotPage>;

    /// Latest gauge per (environment, space, scope) — the console storage card.
    async fn latest_app_storage_snapshots(
        &self,
        tenant_id: i64,
        app_id: &str,
    ) -> DeployServiceResult<Vec<AppStorageSnapshotResponse>>;

    async fn record_cdn_usage_pull_run(
        &self,
        command: &RecordCdnUsagePullRunCommand,
    ) -> DeployServiceResult<CdnUsagePullRunRecord>;

    /// Every ACTIVE CDN domain across tenants, for the usage pull sweep.
    /// Platform-internal: no caller tenant scope (the worker is the caller).
    async fn list_active_cdn_domains(&self) -> DeployServiceResult<Vec<CdnDomainResponse>>;

    /// One CDN domain by public uuid regardless of tenant, for pull target
    /// resolution (the uuid is globally unique; tenant comes from the row).
    async fn retrieve_cdn_domain_by_uuid(
        &self,
        cdn_domain_id: &str,
    ) -> DeployServiceResult<Option<CdnDomainResponse>>;

    async fn create_app_database_profile(
        &self,
        tenant_id: i64,
        actor_id: Option<i64>,
        app_id: &str,
        request: &CreateAppDatabaseProfileRequest,
    ) -> DeployServiceResult<AppDatabaseProfileResponse>;

    async fn list_app_database_profiles(
        &self,
        tenant_id: i64,
        app_id: &str,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<AppDatabaseProfilePage>;

    async fn retrieve_app_database_profile(
        &self,
        tenant_id: i64,
        app_id: &str,
        profile_id: &str,
    ) -> DeployServiceResult<AppDatabaseProfileResponse>;

    async fn update_app_database_profile(
        &self,
        tenant_id: i64,
        actor_id: Option<i64>,
        app_id: &str,
        profile_id: &str,
        request: &UpdateAppDatabaseProfileRequest,
    ) -> DeployServiceResult<AppDatabaseProfileResponse>;

    async fn create_app_database_migration(
        &self,
        tenant_id: i64,
        actor_id: Option<i64>,
        app_id: &str,
        profile_id: &str,
        request: &CreateAppDatabaseMigrationRequest,
    ) -> DeployServiceResult<AppDatabaseMigrationResponse>;

    async fn list_app_database_migrations(
        &self,
        tenant_id: i64,
        app_id: &str,
        profile_id: &str,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<AppDatabaseMigrationPage>;

    async fn retrieve_app_database_migration(
        &self,
        tenant_id: i64,
        app_id: &str,
        profile_id: &str,
        migration_id: &str,
    ) -> DeployServiceResult<AppDatabaseMigrationResponse>;

    /// Current tenant usage for one entitlement dimension (enforcement
    /// evidence; tenant-scoped aggregate).
    async fn entitlement_usage(&self, tenant_id: i64, dimension: &str) -> DeployServiceResult<i64>;

    async fn list_entitlement_projections(
        &self,
        tenant_id: Option<i64>,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<EntitlementProjectionPage>;

    async fn list_build_queue(
        &self,
        tenant_id: Option<i64>,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<BuildQueuePage>;

    async fn list_runner_health(
        &self,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<RunnerHealthPage>;

    async fn create_acme_account(
        &self,
        tenant_id: i64,
        request: &CreateAcmeAccountRequest,
    ) -> DeployServiceResult<AcmeAccountResponse>;

    /// Changes an existing CA account instead of recreating it.
    ///
    /// Defaulted to "unsupported" so a repository double keeps compiling; the
    /// concrete adapter overrides it. Refusing by default is deliberate: a double
    /// that silently accepted the change would let a test claim a status flip that
    /// the product cannot perform.
    async fn update_acme_account(
        &self,
        tenant_id: i64,
        account_id: &str,
        request: &UpdateAcmeAccountRequest,
    ) -> DeployServiceResult<AcmeAccountResponse> {
        let _ = (tenant_id, account_id, request);
        Err(DeployServiceError::Internal(
            "ACME account updates are not implemented by this repository".to_owned(),
        ))
    }

    /// Reads one certificate by id even when it is revoked.
    ///
    /// Needed before revoking: the ordinary read hides revoked rows, so without this
    /// an already-revoked certificate would look absent and the caller would retry the
    /// revocation against the CA instead of reporting "already revoked".
    async fn retrieve_certificate_including_revoked(
        &self,
        tenant_id: i64,
        certificate_id: &str,
    ) -> DeployServiceResult<CertificateResponse> {
        let _ = (tenant_id, certificate_id);
        Err(DeployServiceError::Internal(
            "revoked certificate reads are not implemented by this repository".to_owned(),
        ))
    }

    /// One CA account of the tenant, by uuid.
    ///
    /// Needed when a request names the account it wants to issue under: the account
    /// has to be read before the certificate row exists so an unknown, retired, or
    /// foreign account fails the request instead of being pinned onto a row that no
    /// order can ever use.
    async fn retrieve_acme_account(
        &self,
        tenant_id: i64,
        account_id: &str,
    ) -> DeployServiceResult<AcmeAccountResponse> {
        let _ = (tenant_id, account_id);
        Err(DeployServiceError::Internal(
            "CA account reads are not implemented by this repository".to_owned(),
        ))
    }

    /// The CA account a certificate request must use, chosen by who is asking.
    ///
    /// Refusing here rather than falling back is the whole point: a user with no account
    /// gets `CERTIFICATE_ACME_USER_ACCOUNT_REQUIRED`, which the console turns into "enter
    /// your CA account details first". A silent fallback would issue the certificate under
    /// someone else's account and hide the missing prerequisite until renewal, a year later.
    ///
    /// `ca_profile` narrows the search when the request names one; otherwise the profile's
    /// default (platform) or the user's most recently used account is chosen.
    async fn resolve_issuance_account(
        &self,
        tenant_id: i64,
        scope: IssuanceAccountScope,
        ca_profile: Option<&str>,
    ) -> DeployServiceResult<AcmeAccountResponse> {
        let _ = (tenant_id, scope, ca_profile);
        Err(DeployServiceError::Internal(
            "issuance account resolution is not implemented by this repository".to_owned(),
        ))
    }

    /// Retires a certificate: revoked in the record, out of service at the edge.
    ///
    /// Defaulted to "unsupported" so a repository double keeps compiling; a double
    /// that silently accepted it could report a revocation the CA never heard about.
    async fn revoke_certificate(
        &self,
        tenant_id: i64,
        certificate_id: &str,
        reason: &str,
    ) -> DeployServiceResult<CertificateResponse> {
        let _ = (tenant_id, certificate_id, reason);
        Err(DeployServiceError::Internal(
            "certificate revocation is not implemented by this repository".to_owned(),
        ))
    }

    /// Moves a certificate onto another CA account.
    ///
    /// Defaulted to "unsupported" for the same reason as [`Self::update_acme_account`]:
    /// a double that accepted it could report a rebind the product never performed.
    async fn rebind_certificate_account(
        &self,
        tenant_id: i64,
        certificate_id: &str,
        target_account_id: &str,
    ) -> DeployServiceResult<CertificateResponse> {
        let _ = (tenant_id, certificate_id, target_account_id);
        Err(DeployServiceError::Internal(
            "certificate account rebinding is not implemented by this repository".to_owned(),
        ))
    }

    async fn list_acme_accounts(
        &self,
        tenant_id: i64,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<AcmeAccountPage>;

    async fn request_certificate_order(
        &self,
        tenant_id: i64,
        request: &RequestCertificateOrderRequest,
    ) -> DeployServiceResult<CertificateOrderResponse>;

    /// The identifiers, resolved validation method, and ACME directory a
    /// certificate order would use.
    ///
    /// Feeds the CAA pre-flight, which must run before an order exists. The
    /// directory comes from the same account resolution the order itself uses,
    /// so the CAA check and the CA that will be asked are guaranteed to agree.
    async fn certificate_order_caa_subject(
        &self,
        tenant_id: i64,
        certificate_id: &str,
    ) -> DeployServiceResult<CertificateOrderCaaSubject>;

    /// Records the CAA pre-issuance decision and the instant it was observed on
    /// an order, so a refusal is auditable without re-querying DNS.
    async fn record_certificate_order_caa_decision(
        &self,
        tenant_id: i64,
        order_id: &str,
        decision: &str,
        checked_at: &str,
    ) -> DeployServiceResult<()>;

    async fn advance_certificate_order(
        &self,
        tenant_id: i64,
        order_id: &str,
        from_status: &str,
        to_status: &str,
    ) -> DeployServiceResult<String>;

    async fn fail_certificate_order(
        &self,
        tenant_id: i64,
        order_id: &str,
        error_code: &str,
    ) -> DeployServiceResult<()>;

    async fn record_challenge_result(
        &self,
        tenant_id: i64,
        order_id: &str,
        challenge_id: Option<&str>,
        valid: bool,
        error_code: Option<&str>,
    ) -> DeployServiceResult<()>;

    /// Stores an issued certificate version together with its sealed material.
    ///
    /// `certificate_version_uuid` is supplied by the caller rather than generated
    /// here, because the material was sealed under it: the AAD binds each file to
    /// that uuid, so letting the repository pick a different one would produce
    /// rows that cannot be decrypted.
    #[allow(clippy::too_many_arguments)]
    async fn store_certificate_version(
        &self,
        tenant_id: i64,
        certificate_version_uuid: &str,
        order_id: &str,
        version_no: i64,
        serial_sha256: &str,
        fingerprint_sha256: &str,
        spki_sha256: &str,
        chain_sha256: &str,
        issuer: &str,
        subject: &str,
        key_algorithm: &str,
        not_before: &str,
        not_after: &str,
        secret_bundle_ref: &str,
        material: &[SealedCertificateFile],
    ) -> DeployServiceResult<CertificateOrderResponse>;

    /// Reads back the sealed material of one certificate version.
    ///
    /// Returns the files still sealed; opening them is the service's job, so the
    /// repository never needs to hold, or be trusted with, the custody key.
    async fn retrieve_certificate_material(
        &self,
        tenant_id: i64,
        certificate_version_uuid: &str,
    ) -> DeployServiceResult<Vec<SealedCertificateFile>>;

    async fn retrieve_certificate_order(
        &self,
        tenant_id: i64,
        order_id: &str,
    ) -> DeployServiceResult<CertificateOrderResponse>;

    async fn list_certificate_orders(
        &self,
        tenant_id: i64,
        certificate_id: &str,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<CertificateOrderPage>;

    async fn list_certificate_challenges(
        &self,
        tenant_id: i64,
        order_id: &str,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<CertificateChallengePage>;

    /// Claims due certificates for renewal, opening one renewal attempt each.
    ///
    /// Claiming is where duplicate issuance is prevented, so it is deliberately a
    /// single repository call rather than a read followed by a write: the lease
    /// and the "at most one open attempt per certificate" unique index have to be
    /// taken in the same transaction as the choice of candidates, or two workers
    /// can both believe they own a certificate. A certificate another worker
    /// already holds is skipped silently, not reported as an error.
    ///
    /// The candidates are narrowed by the conditions that are *necessary* for
    /// renewal to be due; whether it actually is due is decided by
    /// [`crate::certificate_renewal`], so the window rule has exactly one
    /// implementation.
    async fn claim_due_certificate_renewals(
        &self,
        worker_id: &str,
        batch_size: i64,
        lease_seconds: i64,
        now: &str,
    ) -> DeployServiceResult<Vec<CertificateRenewalClaim>>;

    /// Claims certificate orders that are ready to make progress.
    ///
    /// Same single-statement discipline as the renewal claim above, for the same
    /// reason: choosing candidates and taking their lease must happen in one
    /// statement, or two workers can both conclude they own the same order and the
    /// CA is asked to issue twice for one intent.
    ///
    /// An order is claimable when it is non-terminal, past its `next_attempt_at`
    /// backoff, inside its deadline, and either unleased or past lease expiry — so
    /// a worker that dies mid-issuance is recovered by a later tick instead of
    /// stranding the order forever. `attempt_count` is charged here rather than by
    /// the caller, which is what makes bounded retries enforceable without a
    /// second read.
    async fn claim_certificate_orders(
        &self,
        worker_id: &str,
        batch_size: i64,
        lease_seconds: i64,
        now: &str,
    ) -> DeployServiceResult<Vec<CertificateOrderClaim>>;

    /// Advances an order, but only while `lease_owner` still holds a live lease
    /// on it.
    ///
    /// This is the fence PLAN-2026-0003 §9 asks for, and it is separate from
    /// [`advance_certificate_order`](Self::advance_certificate_order) because the
    /// two answer different questions. The unfenced form is an operator command:
    /// an authenticated caller may advance an order they are looking at. This one
    /// is a *worker* step, and a worker is only entitled to act on work whose lease
    /// it still holds — otherwise a worker that stalled past its lease would keep
    /// driving an order that a second worker had already taken over, and the CA
    /// would be asked to issue twice for one intent.
    ///
    /// Returns the status the order is in *after* the attempt: `to_status` when the
    /// transition landed, and otherwise whatever the order had already been moved
    /// to. A caller that does not see `to_status` has lost the order and must leave
    /// it alone rather than failing work another worker is actively doing.
    async fn advance_leased_certificate_order(
        &self,
        tenant_id: i64,
        order_id: &str,
        lease_owner: &str,
        from_status: &str,
        to_status: &str,
    ) -> DeployServiceResult<String>;

    /// Fails non-terminal orders whose `deadline_at` has passed.
    ///
    /// Without this an order that is neither claimable (past its deadline) nor
    /// terminal sits in the list forever, and an operator sees a request that never
    /// resolves. The deadline is the promise the control plane made when it accepted
    /// the request, so passing it is a failure to record — bounded per call, and
    /// `FOR UPDATE SKIP LOCKED` so two sweepers do not fight.
    async fn fail_expired_certificate_orders(
        &self,
        now: &str,
        batch_size: i64,
    ) -> DeployServiceResult<i64>;

    /// Records that a claimed renewal now has an order behind it.
    ///
    /// Separates `PLANNED` from `ORDERED` so a worker that dies between claiming
    /// and ordering is distinguishable from one that never claimed anything.
    async fn mark_certificate_renewal_ordered(
        &self,
        tenant_id: i64,
        renewal_uuid: &str,
        order_uuid: &str,
    ) -> DeployServiceResult<()>;

    /// Closes a renewal attempt that could not be ordered, and schedules the
    /// retry.
    ///
    /// The backoff is computed inside from the certificate's failure count rather
    /// than passed in, so the delay and the recorded severity cannot drift apart.
    async fn fail_certificate_renewal(
        &self,
        tenant_id: i64,
        renewal_uuid: &str,
        error_code: &str,
    ) -> DeployServiceResult<()>;

    /// Marks certificates and versions whose validity window has closed.
    ///
    /// A certificate that is still reported `ACTIVE` after `notAfter` is worse
    /// than one reported expired: every reader — the console, an alert rule, an
    /// operator deciding whether to intervene — treats it as working. Open renewal
    /// attempts are cancelled in the same pass, because an attempt to replace a
    /// certificate that expired while the scheduler was down is no longer the
    /// right work.
    async fn sweep_expired_certificates(
        &self,
        batch_size: i64,
        now: &str,
    ) -> DeployServiceResult<ExpiredCertificateSweep>;

    async fn list_certificate_renewals(
        &self,
        tenant_id: i64,
        certificate_id: &str,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<CertificateRenewalPage>;

    async fn run_retention(
        &self,
        dry_run: bool,
        package_retention_days: i64,
        release_retention_days: i64,
        build_log_retention_days: i64,
    ) -> DeployServiceResult<RetentionRunResponse>;

    async fn rebuild_usage_daily(
        &self,
        window_start: Option<&str>,
        window_end: Option<&str>,
    ) -> DeployServiceResult<UsageReconciliationResponse>;

    async fn list_signing_identity_health(
        &self,
        tenant_id: Option<i64>,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<SigningIdentityHealthPage>;

    async fn create_app_environment(
        &self,
        tenant_id: i64,
        actor_id: Option<i64>,
        app_id: &str,
        request: &CreateAppEnvironmentRequest,
    ) -> DeployServiceResult<AppEnvironmentResponse>;

    async fn list_app_environments(
        &self,
        tenant_id: i64,
        app_id: &str,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<AppEnvironmentPage>;

    async fn retrieve_app_environment(
        &self,
        tenant_id: i64,
        app_id: &str,
        environment_id: &str,
    ) -> DeployServiceResult<AppEnvironmentResponse>;

    async fn update_app_environment(
        &self,
        tenant_id: i64,
        actor_id: Option<i64>,
        app_id: &str,
        environment_id: &str,
        request: &UpdateAppEnvironmentRequest,
    ) -> DeployServiceResult<AppEnvironmentResponse>;

    async fn promote_environment(
        &self,
        tenant_id: i64,
        actor_id: Option<i64>,
        app_id: &str,
        environment_id: &str,
        request: &PromoteEnvironmentRequest,
    ) -> DeployServiceResult<EnvironmentPromotionResponse>;

    async fn list_environment_promotions(
        &self,
        tenant_id: i64,
        app_id: &str,
        environment_id: &str,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<EnvironmentPromotionPage>;

    async fn match_repository_by_url(
        &self,
        clone_url: &str,
    ) -> DeployServiceResult<Option<RepositoryMatch>>;

    async fn list_trigger_targets(&self, app_id: &str) -> DeployServiceResult<Vec<TriggerTarget>>;

    #[allow(clippy::too_many_arguments)]
    async fn ingest_source_event(
        &self,
        matched: &RepositoryMatch,
        event_kind: &str,
        source_ref: &str,
        source_commit: &str,
        commit_message: Option<&str>,
        sender_ref: Option<&str>,
        payload_sha256: &str,
    ) -> DeployServiceResult<(SourceEventResponse, bool)>;

    async fn update_source_event_result(
        &self,
        tenant_id: i64,
        event_id: &str,
        processed: bool,
        builds_triggered: i32,
        error_code: Option<&str>,
    ) -> DeployServiceResult<()>;

    async fn list_source_events(
        &self,
        tenant_id: Option<i64>,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<SourceEventPage>;

    // -- app publishing domains -------------------------------------------------

    /// The app's `appDomainSuffixes` override, or `None` when the app uses the
    /// platform catalog.
    async fn app_domain_suffix_override(
        &self,
        tenant_id: i64,
        app_id: &str,
    ) -> DeployServiceResult<Option<Vec<String>>>;

    /// Create the platform app-domain DNS zones for a tenant (idempotent);
    /// returns the number of newly created zones. `suffixes` selects the
    /// catalog to cover (the app's effective suffix set).
    async fn ensure_platform_app_zones(
        &self,
        tenant_id: i64,
        organization_id: i64,
        actor_id: Option<i64>,
        suffixes: &[String],
    ) -> DeployServiceResult<usize>;

    /// Reconcile an app's default publishing domains
    /// (`<appDomainLabel>.app[-<env>].<suffix>` domains + bindings) for one
    /// lifecycle environment. `app_id` is the app's public uuid; the label and
    /// suffix catalog are read from the app row. Auto-provisioned bindings
    /// that fall outside the effective catalog are retired in the same
    /// transaction.
    async fn provision_app_default_domains(
        &self,
        tenant_id: i64,
        organization_id: i64,
        actor_id: Option<i64>,
        app_id: &str,
        environment: &str,
    ) -> DeployServiceResult<ProvisionAppDomainsResult>;

    /// Resolve an active app binding by its exact hostname in one lifecycle
    /// environment and return that environment's newest VALID compiled runtime
    /// descriptor together with the app's nginx configuration (Web Server
    /// fallback lookup).
    async fn resolve_server_by_hostname(
        &self,
        hostname: &str,
        environment: &str,
    ) -> DeployServiceResult<Option<ResolvedDeployServer>>;

    // -- app scaffold marketplace ---------------------------------------------
    //
    // Tenant scoping follows the module-wide rule: app-side callers pass a hard
    // `tenant_id`, admin callers pass `Option<i64>` where `None` is the
    // cross-tenant scope the backend console already uses elsewhere. Optional
    // `author_user_id` / `buyer_user_id` gates are the user-private ownership
    // filters (`IAM_SPEC.md` 5.1); `None` means "no ownership gate", which only
    // the marketplace browse surface and the admin surface may use.

    async fn list_scaffold_categories(
        &self,
        tenant_id: Option<i64>,
        include_disabled: bool,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<ScaffoldCategoryPage>;

    async fn create_scaffold_category(
        &self,
        tenant_id: i64,
        organization_id: Option<i64>,
        actor_id: Option<i64>,
        request: &CreateScaffoldCategoryRequest,
    ) -> DeployServiceResult<ScaffoldCategoryResponse>;

    async fn retrieve_scaffold_category(
        &self,
        tenant_id: Option<i64>,
        category_uuid: &str,
    ) -> DeployServiceResult<ScaffoldCategoryResponse>;

    async fn update_scaffold_category(
        &self,
        tenant_id: i64,
        actor_id: Option<i64>,
        category_uuid: &str,
        request: &UpdateScaffoldCategoryRequest,
    ) -> DeployServiceResult<ScaffoldCategoryResponse>;

    async fn delete_scaffold_category(
        &self,
        tenant_id: i64,
        category_uuid: &str,
    ) -> DeployServiceResult<()>;

    /// The tenant marketplace: `PUBLIC` + `PUBLISHED` listings only. This is
    /// the one surface allowed to read without an ownership gate, and it is
    /// still fenced to one tenant.
    async fn list_marketplace_scaffolds(
        &self,
        tenant_id: i64,
        query: &ListMarketplaceScaffoldsQuery,
    ) -> DeployServiceResult<ApplicationScaffoldSummaryPage>;

    /// The public read of a marketplace listing; refuses non-`PUBLIC` /
    /// non-`PUBLISHED` rows as not found so a private listing is not
    /// distinguishable from a missing one.
    async fn retrieve_marketplace_scaffold(
        &self,
        tenant_id: i64,
        scaffold_uuid: &str,
    ) -> DeployServiceResult<ApplicationScaffoldResponse>;

    /// Ownership/marketplace state of one tenant listing, used to choose
    /// between the author read and the marketplace read *before* any body is
    /// read. `None` when the uuid does not resolve inside the tenant or is
    /// soft-deleted.
    async fn scaffold_read_scope(
        &self,
        tenant_id: i64,
        scaffold_uuid: &str,
    ) -> DeployServiceResult<Option<ScaffoldReadScope>>;

    /// Published versions of a marketplace-visible listing, for a consumer
    /// installing someone else's scaffold.
    ///
    /// The listing must be `PUBLIC` + `PUBLISHED` and not deleted (the same
    /// gate as the marketplace shelf); an invisible listing is refused as not
    /// found rather than answered with an empty page, and draft/withdrawn
    /// versions never appear.
    async fn list_marketplace_scaffold_versions(
        &self,
        tenant_id: i64,
        scaffold_uuid: &str,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<ApplicationScaffoldVersionPage>;

    /// Verifies a paid `commerce_order` for one app-scaffold listing.
    ///
    /// Read-only cross-module check: the order center owns payment/fulfillment;
    /// Deploy only reads the settled order to decide whether install may run.
    /// `false` covers every non-qualifying shape (missing order, other buyer,
    /// unpaid, different scaffold).
    async fn verify_paid_application_scaffold_order(
        &self,
        tenant_id: i64,
        user_id: i64,
        order_id: &str,
        scaffold_uuid: &str,
    ) -> DeployServiceResult<bool>;

    /// Clones a published scaffold artifact under an installed application.
    ///
    /// Returns the new artifact uuid. The source artifact belongs to the
    /// scaffold's author application; the clone keeps the same Drive node and
    /// checksum but attributes the row to the installed app so `apps.source.update`
    /// accepts it.
    async fn clone_marketplace_artifact_for_app(
        &self,
        tenant_id: i64,
        source_artifact_uuid: &str,
        target_app_uuid: &str,
    ) -> DeployServiceResult<String>;

    /// Increments the marketplace install counter after a successful install.
    ///
    /// `app_id` makes the counter idempotent per installed application: a
    /// replay of the same install command returns the same app and must not
    /// count it twice. The audit entry (`app.scaffold.install` on that app) is
    /// the durable marker; the increment is skipped when it already exists.
    async fn record_app_scaffold_install(
        &self,
        tenant_id: i64,
        scaffold_uuid: &str,
        app_id: &str,
    ) -> DeployServiceResult<()>;

    /// Asserts a consumer may read one artifact because a published version of
    /// a marketplace-visible listing references it. Anything else — a draft
    /// version, a private or disabled listing — is refused as not found.
    async fn assert_marketplace_artifact_readable(
        &self,
        tenant_id: i64,
        artifact_uuid: &str,
    ) -> DeployServiceResult<()>;

    async fn list_application_scaffolds(
        &self,
        tenant_id: i64,
        author_user_id: Option<i64>,
        query: &ListApplicationScaffoldsQuery,
    ) -> DeployServiceResult<ApplicationScaffoldPage>;

    async fn list_application_scaffolds_admin(
        &self,
        tenant_id: Option<i64>,
        query: &ListApplicationScaffoldsAdminQuery,
    ) -> DeployServiceResult<ApplicationScaffoldPage>;

    /// `author_user_id = Some` scopes the read to that author's own listing;
    /// `None` is the admin/marketplace shape (tenant-scoped, no owner gate).
    async fn retrieve_application_scaffold(
        &self,
        tenant_id: Option<i64>,
        author_user_id: Option<i64>,
        scaffold_uuid: &str,
    ) -> DeployServiceResult<ApplicationScaffoldResponse>;

    async fn create_application_scaffold(
        &self,
        tenant_id: i64,
        organization_id: Option<i64>,
        actor_id: Option<i64>,
        request: &CreateApplicationScaffoldRequest,
    ) -> DeployServiceResult<ApplicationScaffoldResponse>;

    async fn update_application_scaffold(
        &self,
        tenant_id: i64,
        author_user_id: i64,
        scaffold_uuid: &str,
        request: &UpdateApplicationScaffoldRequest,
    ) -> DeployServiceResult<ApplicationScaffoldResponse>;

    async fn delete_application_scaffold(
        &self,
        tenant_id: Option<i64>,
        author_user_id: Option<i64>,
        scaffold_uuid: &str,
    ) -> DeployServiceResult<()>;

    async fn submit_application_scaffold(
        &self,
        tenant_id: i64,
        author_user_id: i64,
        scaffold_uuid: &str,
    ) -> DeployServiceResult<ApplicationScaffoldResponse>;

    async fn list_application_scaffold_versions(
        &self,
        tenant_id: Option<i64>,
        author_user_id: Option<i64>,
        scaffold_uuid: &str,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<ApplicationScaffoldVersionPage>;

    async fn retrieve_application_scaffold_version(
        &self,
        tenant_id: Option<i64>,
        author_user_id: Option<i64>,
        scaffold_uuid: &str,
        version_uuid: &str,
    ) -> DeployServiceResult<ApplicationScaffoldVersionResponse>;

    async fn create_application_scaffold_version(
        &self,
        tenant_id: i64,
        author_user_id: i64,
        scaffold_uuid: &str,
        request: &CreateApplicationScaffoldVersionRequest,
    ) -> DeployServiceResult<ApplicationScaffoldVersionResponse>;

    /// The version-owned source snapshot captured at publish time.
    async fn retrieve_application_scaffold_version_source_snapshot(
        &self,
        tenant_id: i64,
        version_uuid: &str,
    ) -> DeployServiceResult<Option<serde_json::Value>>;

    /// Backend moderation: moves `status` / `review_note` / `is_featured`. An
    /// approval publishes the newest draft version; see the service layer for
    /// the transition rules.
    async fn review_application_scaffold(
        &self,
        tenant_id: Option<i64>,
        operator_id: Option<i64>,
        scaffold_uuid: &str,
        request: &UpdateApplicationScaffoldAdminRequest,
    ) -> DeployServiceResult<ApplicationScaffoldResponse>;

    // -- download catalog ---------------------------------------------------
    //
    // The catalog, its cards/items and the per-installer update configuration
    // replace the Cloud Router `downloads` site-settings document. Reads use
    // `Option<i64>` where `None` is the operator's cross-tenant scope; writes
    // require a concrete tenant.

    /// Lists the caller's catalogs without their nested documents.
    async fn list_download_catalogs(
        &self,
        tenant_id: Option<i64>,
    ) -> DeployServiceResult<Vec<DownloadCatalogSummaryDto>>;

    /// Reads one catalog with cards, items and update configurations.
    async fn retrieve_download_catalog(
        &self,
        tenant_id: Option<i64>,
        catalog_key: &str,
    ) -> DeployServiceResult<DownloadCatalogDto>;

    /// Creates the catalog when absent and patches the supplied fields otherwise.
    async fn upsert_download_catalog(
        &self,
        tenant_id: i64,
        operator_id: Option<i64>,
        catalog_key: &str,
        request: &UpsertDownloadCatalogRequest,
    ) -> DeployServiceResult<DownloadCatalogDto>;

    /// Bumps the revision and makes the catalog publicly readable.
    async fn publish_download_catalog(
        &self,
        tenant_id: i64,
        operator_id: Option<i64>,
        catalog_key: &str,
    ) -> DeployServiceResult<DownloadCatalogDto>;

    /// Creates or patches one card of a catalog.
    async fn upsert_download_card(
        &self,
        tenant_id: i64,
        operator_id: Option<i64>,
        catalog_key: &str,
        card_key: &str,
        request: &UpsertDownloadCardRequest,
    ) -> DeployServiceResult<DownloadCardDto>;

    /// Soft-deletes one card and its items.
    async fn delete_download_card(
        &self,
        tenant_id: i64,
        catalog_key: &str,
        card_key: &str,
    ) -> DeployServiceResult<()>;

    /// Creates or patches one installer of a card.
    async fn upsert_download_item(
        &self,
        tenant_id: i64,
        operator_id: Option<i64>,
        catalog_key: &str,
        card_key: &str,
        item_key: &str,
        request: &UpsertDownloadItemRequest,
    ) -> DeployServiceResult<DownloadItemDto>;

    /// Soft-deletes one installer and its update configuration.
    async fn delete_download_item(
        &self,
        tenant_id: i64,
        catalog_key: &str,
        card_key: &str,
        item_key: &str,
    ) -> DeployServiceResult<()>;

    /// Creates or replaces one installer's update configuration.
    async fn upsert_download_update(
        &self,
        tenant_id: i64,
        operator_id: Option<i64>,
        catalog_key: &str,
        card_key: &str,
        item_key: &str,
        request: &UpsertDownloadUpdateRequest,
    ) -> DeployServiceResult<DownloadUpdateDto>;

    /// Published catalog for the anonymous download page (unique key enforced by
    /// the service when two tenants publish the same key).
    async fn published_download_catalogs(
        &self,
        catalog_key: &str,
    ) -> DeployServiceResult<Vec<DownloadCatalogDto>>;

    /// Published installer resolved by product/platform/architecture.
    async fn published_download_record(
        &self,
        product_key: &str,
        platform: &str,
        architecture: &str,
    ) -> DeployServiceResult<Option<PublishedDownloadRecord>>;

    /// Published installer resolved by its stable public uuid.
    async fn published_download_record_by_item(
        &self,
        item_uuid: &str,
    ) -> DeployServiceResult<Option<PublishedDownloadRecord>>;

    // -- application update targets ------------------------------------------------

    /// One application's live update targets, optionally narrowed to a platform.
    async fn list_update_targets(
        &self,
        tenant_id: Option<i64>,
        app_id: &str,
        platform: Option<&str>,
        limit: i64,
        offset: i64,
    ) -> DeployServiceResult<sdkwork_deploy_contract::UpdateTargetPage>;

    /// One update target by its `(app, platform, architecture)` identity.
    async fn retrieve_update_target(
        &self,
        tenant_id: Option<i64>,
        app_id: &str,
        platform: &str,
        architecture: &str,
    ) -> DeployServiceResult<UpdateTargetDto>;

    /// Creates the target when absent and patches the supplied fields otherwise.
    async fn upsert_update_target(
        &self,
        tenant_id: i64,
        operator_id: Option<i64>,
        app_id: &str,
        platform: &str,
        architecture: &str,
        request: &UpsertUpdateTargetRequest,
    ) -> DeployServiceResult<UpdateTargetDto>;

    /// Soft-deletes one target and retires its release ledger.
    async fn delete_update_target(
        &self,
        tenant_id: i64,
        app_id: &str,
        platform: &str,
        architecture: &str,
    ) -> DeployServiceResult<()>;

    /// One target's publication ledger, newest first.
    async fn list_update_releases(
        &self,
        tenant_id: Option<i64>,
        target_id: &str,
        limit: i64,
        offset: i64,
    ) -> DeployServiceResult<sdkwork_deploy_contract::UpdateReleasePage>;

    /// Appends a publication and makes it the channel's current release.
    #[allow(clippy::too_many_arguments)]
    async fn publish_update_release(
        &self,
        tenant_id: i64,
        operator_id: Option<i64>,
        app_id: &str,
        platform: &str,
        architecture: &str,
        channel: &str,
        request: &PublishUpdateReleaseRequest,
        status: &str,
        manifest_override: Option<String>,
    ) -> DeployServiceResult<UpdateReleaseDto>;

    /// Withdraws the current release and republishes an earlier version.
    async fn rollback_update_release(
        &self,
        tenant_id: i64,
        operator_id: Option<i64>,
        app_id: &str,
        platform: &str,
        architecture: &str,
        version: &str,
        request: &RollbackUpdateReleaseRequest,
    ) -> DeployServiceResult<UpdateReleaseDto>;

    /// Changes rollout percentage or state without publishing a version.
    async fn update_update_rollout(
        &self,
        tenant_id: i64,
        operator_id: Option<i64>,
        app_id: &str,
        platform: &str,
        architecture: &str,
        request: &UpdateRolloutRequest,
    ) -> DeployServiceResult<UpdateTargetDto>;

    /// Per-platform target, published and supported counts for one application.
    async fn update_target_counts(
        &self,
        tenant_id: Option<i64>,
        app_id: &str,
    ) -> DeployServiceResult<Vec<(String, i64, i64, i64)>>;

    /// The anonymous update target a client resolves for its own identity.
    async fn public_update_target(
        &self,
        product_key: &str,
        platform: &str,
        architecture: &str,
    ) -> DeployServiceResult<PublishedUpdateTargetRecord>;

    /// Reads the application's remix source, with readiness derived from the
    /// current state of the repository/artifact it references.
    ///
    /// Never fails for "no source configured": an application without a source is
    /// a `MISSING` answer, not a missing resource. The application itself must
    /// exist in the tenant, which is where `NotFound` comes from.
    async fn retrieve_app_source(
        &self,
        tenant_id: i64,
        app_id: &str,
    ) -> DeployServiceResult<AppSourceResponse>;

    /// Creates or replaces the application's remix source.
    ///
    /// One transaction: a Git source also writes the reserved `remix`
    /// `deploy_source_repository` row, an archive source binds the artifact. The
    /// command carries already-normalized values — the service validated the
    /// provider, URL, ref, sub-path and clone mode — so this layer never re-decides
    /// what a valid source is.
    async fn update_app_source(
        &self,
        tenant_id: i64,
        actor_id: Option<i64>,
        app_id: &str,
        command: &UpdateAppSourceCommand,
    ) -> DeployServiceResult<AppSourceResponse>;

    /// Retires the application's remix source and turns `remix_enabled` off in the
    /// same transaction.
    ///
    /// Removing the source cannot leave remix enabled: the download would have
    /// nothing to resolve, and the flag would keep advertising a capability the
    /// application no longer has.
    async fn delete_app_source(
        &self,
        tenant_id: i64,
        actor_id: Option<i64>,
        app_id: &str,
    ) -> DeployServiceResult<()>;

    /// Writes `deploy_app.remix_enabled`.
    ///
    /// The caller has already proven the precondition (readiness) against the same
    /// tenant and application; this layer only persists the flag.
    async fn update_app_remix_enabled(
        &self,
        tenant_id: i64,
        actor_id: Option<i64>,
        app_id: &str,
        enabled: bool,
    ) -> DeployServiceResult<()>;

    /// Records the outcome of one Git validation attempt on the reserved `remix`
    /// repository row, and answers the re-read source.
    ///
    /// `repo_status`, `last_validated_at` and `last_error_code` are written
    /// together because they are one fact: `last_validated_at` is set exactly when
    /// the status is `VALIDATED`, and cleared otherwise, so a reader never has to
    /// decide which of two disagreeing columns to believe.
    ///
    /// Fails with `NotFound` when the application has no Git source to validate —
    /// an archive source is not a Git repository, and "nothing to probe" is not a
    /// successful validation.
    async fn record_git_repository_validation(
        &self,
        tenant_id: i64,
        actor_id: Option<i64>,
        app_id: &str,
        write: &GitRepositoryValidationWrite,
    ) -> DeployServiceResult<AppSourceResponse>;
}

/// A validated, normalized remix-source write.
///
/// An internal command rather than the wire request: by the time the repository
/// sees it, the provider is supported, the URL is acceptable, the ref and sub-path
/// are normalized, and the clone mode is defaulted. Keeping the wire DTO out of the
/// port means the repository cannot be handed a half-validated request by any
/// future caller.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateAppSourceCommand {
    pub kind: AppSourceKind,
    /// Present exactly when `kind = GIT`.
    pub git: Option<UpdateAppSourceGitCommand>,
    /// Present exactly when `kind = ARCHIVE`.
    pub archive_artifact_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateAppSourceGitCommand {
    pub repo_provider: String,
    pub repo_url: String,
    /// Normalized ref; `None` means the repository's default branch.
    pub repo_ref: Option<String>,
    /// Normalized repository-relative directory; `None` means the root.
    pub sub_path: Option<String>,
    pub credential_secret_ref: Option<String>,
    /// `FULL` or `SHALLOW`; already defaulted.
    pub clone_mode: String,
}

/// One recorded Git validation attempt.
///
/// The vocabulary comes from `sdkwork_deploy_core` rather than from strings, so a
/// repository cannot persist a status the readiness rule does not understand. The
/// timestamp is not carried: the writer stamps `last_validated_at` exactly for
/// `Validated`, which is what keeps the two columns consistent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GitRepositoryValidationWrite {
    pub repo_status: GitRepositoryValidationStatus,
    pub last_error_code: Option<GitValidationErrorCode>,
}

/// One published installer with the release facts a feed needs.
#[derive(Clone, Debug, Default)]
pub struct PublishedDownloadRecord {
    pub catalog: DownloadCatalogDto,
    pub item: DownloadItemDto,
    pub update: Option<DownloadUpdateDto>,
    pub package: Option<PublishedDownloadPackage>,
}

/// Release-domain package facts joined onto a published installer.
#[derive(Clone, Debug, Default)]
pub struct PublishedDownloadPackage {
    pub version: String,
    pub file_name: String,
    pub size_bytes: i64,
    pub sha512: Option<String>,
    pub drive_node_id: Option<String>,
    pub drive_space_id: Option<String>,
    pub release_notes_url: Option<String>,
}

/// One update target an anonymous client resolved, with the public identity a
/// document needs but the target row does not carry.
#[derive(Clone, Debug, Default)]
pub struct PublishedUpdateTargetRecord {
    pub target: UpdateTargetDto,
    /// Catalog-style product key of the application the target belongs to.
    pub product_key: String,
    /// Opaque revision token clients compare; derived from the target row
    /// version so a changed target is a changed revision.
    pub revision: String,
}
