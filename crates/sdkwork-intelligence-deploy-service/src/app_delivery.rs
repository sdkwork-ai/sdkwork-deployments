//! Unified application delivery service surface (REQ-2026-0002): validation
//! of app-kind/platform rules, semantic versions, package formats and size
//! ceilings, then delegation to the repository port.

use async_trait::async_trait;
use sdkwork_deploy_contract::{
    AppDatabaseMigrationPage, AppDatabaseMigrationResponse, AppDatabaseProfilePage,
    AppDatabaseProfileResponse, AppDomainPage, AppEnvironmentPage, AppEnvironmentResponse, AppKind,
    AppOwnerType, AppPage, AppReleasePage, AppReleaseResponse, AppResponse, AppStorageSnapshotPage,
    AppStorageSnapshotResponse, BuildPage, BuildResponse, BuildTemplatePage, BuildTemplateResponse,
    CdnDomainPage, CdnDomainResponse, ChannelKey, ChannelPage, ChannelResponse, ChannelRolloutPage,
    ChannelRolloutResponse, CreateAppDatabaseMigrationRequest, CreateAppDatabaseProfileRequest,
    CreateAppDeploymentRequest, CreateAppEnvironmentRequest, CreateAppReleaseRequest,
    CreateAppRequest, CreateBuildRequest, CreateBuildTemplateRequest, CreateCdnDomainRequest,
    CreatePlatformTargetRequest, CreateSigningIdentityRequest, CreateSourceRepositoryRequest,
    DeployAppRequestContext, DeployServiceError, DeployServiceResult, DeploymentStatus,
    ENTITLEMENT_DIMENSION_ACTIVE_APPS, ENTITLEMENT_DIMENSION_BUILD_CONCURRENCY,
    ENTITLEMENT_DIMENSION_DEPLOYMENT_COUNT, ENTITLEMENT_DIMENSION_PACKAGE_STORAGE_BYTES,
    ENTITLEMENT_DIMENSION_PLATFORM_TARGETS, ENTITLEMENT_DIMENSION_RELEASE_COUNT,
    EnvironmentPromotionPage, EnvironmentPromotionResponse, ListAppsQuery, PackagePage,
    PackageResponse, PlatformTargetPage, PlatformTargetResponse, PromoteChannelRequest,
    PromoteEnvironmentRequest, RegisterPackageRequest, ReleaseStatus, SigningIdentityPage,
    SigningIdentityResponse, SourceRepositoryPage, SourceRepositoryResponse,
    USAGE_DIMENSION_BUILD_MINUTES, USAGE_DIMENSION_DEPLOYMENT_COUNT,
    USAGE_DIMENSION_PACKAGE_STORAGE_BYTES, UpdateAppDatabaseProfileRequest,
    UpdateAppEnvironmentRequest, UpdateAppRequest, UpdateBuildStateRequest, UpdateCdnDomainRequest,
    UsageEventPage, UsageEventQuery, VmArtifactReadDelegation, VmArtifactReadDelegationClaims,
    VmDeploymentArtifactTarget, VmDeploymentDispatchRequest, VmDeploymentDispatchResponse,
    VmDeploymentObservationRequest, VmDeploymentObservationResponse, VmRuntimeProfile,
};
use sdkwork_deploy_core::{
    RequiredIdentityField, SemanticVersion, required_identity_field, validate_app_kind_platform,
    validate_catalog_name, validate_database_engine, validate_migration_name,
    validate_migration_strategy, validate_migration_version, validate_package_format_for_platform,
    validate_package_size, validate_platform_identity, validate_profile_key,
    validate_profile_status, validate_sha256_hex,
};
use sdkwork_deploy_identity_provisioning_port::{
    DeployApplicationProvisioningCommand, ProvisioningOutcome,
};

use crate::DeployService;
use crate::repository::{
    CdnUsagePullRunRecord, InsertAuditLogCommand, InsertUsageEventCommand,
    RecordCdnUsagePullRunCommand, UpsertAppStorageSnapshotCommand,
};

const CHANNEL_KEYS: &[&str] = &["stable", "beta", "alpha", "qa"];
const REPO_PROVIDERS: &[&str] = &["GITHUB", "GITEE", "GITLAB", "SELF_HOSTED"];
const CLONE_MODES: &[&str] = &["FULL", "SHALLOW"];
/// `deploy_app.identity_status` values (migration 0008).
const IDENTITY_STATUS_PENDING: &str = "pending_identity";
const IDENTITY_STATUS_ACTIVE: &str = "active";
const IDENTITY_STATUS_FAILED: &str = "failed";

/// Injected production signer for short-lived VM artifact-read delegations.
///
/// Deployments deliberately owns no private signing key or token algorithm.
/// Hosts must provide an issuer backed by the platform key-management and key
/// rotation contract before VM dispatch can be enabled.
#[async_trait]
pub trait VmArtifactDelegationIssuer: Send + Sync {
    /// Signs one already-authorized immutable package/operation claim.
    ///
    /// Implementations must reserve `replay_id` durably and return the same
    /// delegation for an exact replay. Reusing a replay id with different claims
    /// must fail with a conflict.
    async fn issue(
        &self,
        claims: VmArtifactReadDelegationClaims,
    ) -> DeployServiceResult<VmArtifactReadDelegation>;
}

/// What one provisioning attempt is allowed to do, decided from the status the
/// row already reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum IdentityProvisioningAction {
    /// The IAM installation already exists. The call returns the stored status
    /// and touches nothing: a second installation for one application is the
    /// failure this short-circuit exists to make impossible.
    AlreadyActive,
    /// Replay the stored idempotency key against IAM.
    Provision,
}

/// One provisioning call, reduced to the status it implies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum IdentityProvisioningAttempt {
    /// IAM answered — a fresh installation or the replay of it.
    Installed,
    /// No adapter is wired, so nothing was attempted and nothing may change.
    Skipped,
    /// IAM rejected the call, timed out, or was unreachable.
    Failed,
}

/// Maps a stored status onto the closed set the column's CHECK constraint
/// accepts, defaulting to `pending_identity`.
///
/// The default is deliberately "nothing has happened yet" rather than `failed`:
/// an unrecognised value must not be turned into a failure accusation by a
/// read-modify-write, and re-attempting a row whose state this code cannot read
/// is the safer of the two interpretations.
fn normalize_identity_status(status: &str) -> &'static str {
    match status {
        IDENTITY_STATUS_ACTIVE => IDENTITY_STATUS_ACTIVE,
        IDENTITY_STATUS_FAILED => IDENTITY_STATUS_FAILED,
        _ => IDENTITY_STATUS_PENDING,
    }
}

/// Whether an attempt may call IAM at all, decided before the provisioning key
/// is claimed.
fn identity_provisioning_action(status: &str) -> IdentityProvisioningAction {
    if normalize_identity_status(status) == IDENTITY_STATUS_ACTIVE {
        IdentityProvisioningAction::AlreadyActive
    } else {
        IdentityProvisioningAction::Provision
    }
}

/// The status `deploy_app` must report after one attempt.
///
/// A failure always lands on `failed`, including when the row was already
/// `failed`: the status describes the latest attempt, and re-recording it moves
/// `updated_at`, which is the operator's evidence that a retry actually ran.
fn identity_status_after_attempt(
    status_before: &str,
    attempt: IdentityProvisioningAttempt,
) -> &'static str {
    match attempt {
        IdentityProvisioningAttempt::Installed => IDENTITY_STATUS_ACTIVE,
        IdentityProvisioningAttempt::Skipped => normalize_identity_status(status_before),
        IdentityProvisioningAttempt::Failed => IDENTITY_STATUS_FAILED,
    }
}

/// IAM's `applicationType` view of a deploy app kind.
///
/// IAM's vocabulary is `api` | `h5` | `pc` | `flutter` | `miniprogram` | `ios` |
/// `android` | `harmonyos` | `desktop` | `other`, which is not the deploy app kind
/// set (`AppKind::as_str`). Every endpoint-accurate kind maps onto its IAM
/// counterpart (`H5_WEB` → `h5`, `PC_WEB` → `pc`, `WECHAT_MINIPROGRAM`/
/// `DOUYIN_MINIPROGRAM` → `miniprogram`, `IOS_APP`/`ANDROID_APP`/`HARMONYOS_APP`
/// → their native types, `FLUTTER_APP` → `flutter`, `DESKTOP_APP` → `desktop`).
/// The legacy web kinds stay `pc`, an API service is `api`, and an unrecognised
/// or empty kind is `other` rather than a value IAM would have to reinterpret.
fn identity_application_type(app_kind: &str) -> String {
    let application_type = match app_kind.trim().to_ascii_uppercase().as_str() {
        "API_SERVICE" => "api",
        "H5_WEB" => "h5",
        "PC_WEB" | "STATIC_WEB" | "SPA_WEB" => "pc",
        "FLUTTER_APP" => "flutter",
        "WECHAT_MINIPROGRAM" | "DOUYIN_MINIPROGRAM" => "miniprogram",
        "IOS_APP" => "ios",
        "ANDROID_APP" => "android",
        "HARMONYOS_APP" => "harmonyos",
        "DESKTOP_APP" => "desktop",
        _ => "other",
    };
    application_type.to_owned()
}

/// Guards one `apps.update` kind correction.
///
/// The endpoint kind owns its token audience, package formats, and store
/// identity, so a released application must never change it; the correction is
/// limited to a draft the operator has not published yet. The legacy `SPA_WEB`
/// value is refused because a new assignment must name the endpoint
/// (`H5_WEB`/`PC_WEB`), while `STATIC_WEB` stays valid for a static content site.
fn validate_app_kind_correction(
    current_kind: &str,
    current_status: &str,
    platform_targets: i64,
    releases: i64,
    requested: AppKind,
) -> DeployServiceResult<()> {
    if current_kind.trim().eq_ignore_ascii_case(requested.as_str()) {
        return Ok(());
    }
    if matches!(requested, AppKind::SpaWeb) {
        return Err(DeployServiceError::validation(
            "SPA_WEB is a legacy kind and cannot be assigned; choose H5_WEB or PC_WEB",
        ));
    }
    if !current_status.trim().eq_ignore_ascii_case("DRAFT") {
        return Err(DeployServiceError::conflict(format!(
            "the endpoint kind can only be corrected while the application is DRAFT; it is {}",
            current_status.trim()
        )));
    }
    if platform_targets > 0 {
        return Err(DeployServiceError::conflict(format!(
            "the application records {platform_targets} platform target(s); a different endpoint \
             kind is a new application once a platform target exists"
        )));
    }
    if releases > 0 {
        return Err(DeployServiceError::conflict(format!(
            "the application has {releases} release(s); a released endpoint kind is immutable"
        )));
    }
    Ok(())
}

impl DeployService {
    pub(crate) fn tenant_id(context: &DeployAppRequestContext) -> DeployServiceResult<i64> {
        if context.tenant_id <= 0 {
            return Err(DeployServiceError::forbidden(
                "app delivery operations require tenant authorization",
            ));
        }
        Ok(context.tenant_id)
    }

    pub(crate) async fn audit_app_action(
        &self,
        context: &DeployAppRequestContext,
        action: &str,
        target_uuid: &str,
    ) -> DeployServiceResult<()> {
        self.repository
            .insert_audit_log(InsertAuditLogCommand {
                tenant_id: context.tenant_id,
                organization_id: context.organization_id.unwrap_or(0),
                operator_id: context.actor_id.unwrap_or(0),
                action: action.to_owned(),
                target_type: "app".to_owned(),
                target_id: None,
                target_uuid: Some(target_uuid.to_owned()),
            })
            .await
    }

    /// Binds one dispatchable App deployment to a Compute operation and issues
    /// the short-lived artifact read delegation needed by VM.
    pub async fn dispatch_vm_deployment(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        deployment_id: &str,
        request: &VmDeploymentDispatchRequest,
    ) -> DeployServiceResult<VmDeploymentDispatchResponse> {
        let tenant_id = Self::tenant_id(context)?;
        if !context.service_principal
            || context.credential_kind != sdkwork_deploy_contract::DeployCredentialKind::Application
            || !context.has_permission("deploy.vm.dispatch")
        {
            return Err(DeployServiceError::forbidden(
                "VM dispatch requires an authorized Deployments service credential",
            ));
        }
        validate_vm_dispatch_request(request)?;
        let candidate = self
            .repository
            .resolve_vm_deployment_dispatch(tenant_id, app_id, deployment_id)
            .await?;
        let binding = candidate.dispatch_binding.as_ref();
        if let Some(binding) = binding {
            validate_existing_dispatch_binding(binding, request)?;
        }
        let Some(issuer) = self.vm_artifact_delegation_issuer.as_ref() else {
            return Err(DeployServiceError::forbidden(
                "VM artifact delegation issuer is not configured",
            ));
        };
        let target = vm_dispatch_target(&candidate, request.runtime_profile)?;
        self.repository
            .bind_vm_deployment_dispatch(tenant_id, app_id, deployment_id, request)
            .await?;
        self.audit_app_action(context, "deployment.vmDispatch", deployment_id)
            .await?;
        let now = chrono::Utc::now().timestamp_millis();
        let claims = VmArtifactReadDelegationClaims {
            tenant_id: tenant_id.to_string(),
            subject_id: request.subject_id.clone(),
            project_id: request.project_id.clone(),
            app_id: target.app_id.clone(),
            platform_target_id: target.platform_target_id.clone(),
            deployment_id: target.deployment_id.clone(),
            release_id: target.release_id.clone(),
            package_id: target.package_id.clone(),
            drive_node_id: target.drive_node_id.clone(),
            drive_node_version_id: target.drive_node_version_id.clone(),
            format: target.package_format.clone(),
            runtime_reference: target.runtime_reference.clone(),
            digest_sha256: target.digest_sha256.clone(),
            manifest_sha256: Some(target.manifest_sha256.clone()),
            operation_id: request.workload_operation_id.clone(),
            audience: "sdkwork-vm".to_owned(),
            issued_at_unix_ms: now,
            expires_at_unix_ms: request.deadline_unix_ms.min(now.saturating_add(300_000)),
            replay_id: format!("{}:{}", deployment_id, request.workload_operation_id),
            content_length_bytes: target.content_length_bytes,
        };
        let delegation = issuer.issue(claims).await?;
        Ok(VmDeploymentDispatchResponse {
            accepted: true,
            tenant_id: tenant_id.to_string(),
            subject_id: request.subject_id.clone(),
            project_id: request.project_id.clone(),
            task_id: request.task_id.clone(),
            compute_operation_id: request.compute_operation_id.clone(),
            compute_idempotency_key: request.compute_idempotency_key.clone(),
            workload_operation_id: request.workload_operation_id.clone(),
            workload_idempotency_key: request.workload_idempotency_key.clone(),
            fencing_generation: request.fencing_generation,
            deadline_unix_ms: request.deadline_unix_ms,
            target,
            artifact_delegation: delegation,
        })
    }

    /// Applies one idempotent, fenced VM execution observation to the
    /// Deployments-owned deployment row.
    pub async fn report_vm_deployment_observation(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        deployment_id: &str,
        request: &VmDeploymentObservationRequest,
    ) -> DeployServiceResult<VmDeploymentObservationResponse> {
        let tenant_id = Self::tenant_id(context)?;
        if !context.service_principal
            || context.credential_kind != sdkwork_deploy_contract::DeployCredentialKind::Application
            || !context.has_permission("deploy.vm.observe")
        {
            return Err(DeployServiceError::forbidden(
                "VM observation requires an authorized Deployments service credential",
            ));
        }
        validate_vm_observation_request(request)?;
        let state = self
            .repository
            .vm_deployment_observation_state(tenant_id, app_id, deployment_id)
            .await?;
        if state.binding.subject_id != request.subject_id
            || state.binding.project_id != request.project_id
            || state.binding.task_id != request.task_id
            || state.binding.compute_operation_id != request.compute_operation_id
            || state.binding.compute_idempotency_key != request.compute_idempotency_key
            || state.binding.workload_operation_id != request.workload_operation_id
            || state.binding.workload_idempotency_key != request.workload_idempotency_key
            || state.binding.fencing_generation != request.fencing_generation
        {
            return Err(DeployServiceError::forbidden(
                "VM observation does not match the bound Compute operation",
            ));
        }
        if state
            .sequence
            .is_some_and(|sequence| request.sequence < sequence)
        {
            return Err(DeployServiceError::conflict(
                "VM observation sequence is stale",
            ));
        }
        if state.sequence == Some(request.sequence) {
            let exact_replay = state.observation_idempotency_key.as_deref()
                == Some(request.observation_idempotency_key.as_str())
                && state.status.as_deref() == Some(request.status.as_str())
                && state.execution_ref.as_deref() == Some(request.execution_ref.as_str())
                && state.result_digest_sha256.as_deref()
                    == Some(request.result_digest_sha256.as_str())
                && state
                    .observed_at
                    .as_deref()
                    .and_then(|value| chrono::DateTime::parse_from_rfc3339(value).ok())
                    == chrono::DateTime::parse_from_rfc3339(&request.observed_at).ok();
            if !exact_replay {
                return Err(DeployServiceError::conflict(
                    "VM observation sequence was already used by a different result",
                ));
            }
            let deployment = self
                .repository
                .retrieve_app_deployment(tenant_id, app_id, deployment_id)
                .await?;
            return Ok(VmDeploymentObservationResponse {
                accepted: true,
                deployment,
                sequence: request.sequence,
                execution_ref: request.execution_ref.clone(),
                result_digest_sha256: request.result_digest_sha256.clone(),
                observed_at: request.observed_at.clone(),
            });
        }
        if state.observation_idempotency_key.as_deref()
            == Some(request.observation_idempotency_key.as_str())
        {
            return Err(DeployServiceError::conflict(
                "VM observation idempotency key was already used",
            ));
        }
        let deployment = self
            .repository
            .report_vm_deployment_observation(tenant_id, app_id, deployment_id, request)
            .await?;
        self.audit_app_action(context, "deployment.vmObservation", deployment_id)
            .await?;
        Ok(VmDeploymentObservationResponse {
            accepted: true,
            deployment,
            sequence: request.sequence,
            execution_ref: request.execution_ref.clone(),
            result_digest_sha256: request.result_digest_sha256.clone(),
            observed_at: request.observed_at.clone(),
        })
    }

    /// Emits a usage fact without blocking the primary operation: metering
    /// failures are logged and swallowed (TECH §4.6 fire-and-warn semantics).
    /// The deduplication key makes retried flows idempotent per fact.
    pub(crate) async fn record_usage(&self, command: InsertUsageEventCommand) {
        if let Err(error) = self.repository.insert_usage_event(&command).await {
            tracing::warn!(
                "usage metering skipped tenant={} dimension={}: {error}",
                command.tenant_id,
                command.dimension
            );
        }
    }

    /// UTC month-start used as the metering period boundary; falls back to
    /// the current month when the source timestamp is missing or malformed.
    pub(crate) fn billing_period_start(at: Option<&str>) -> String {
        use chrono::Datelike;
        let instant = at
            .and_then(|value| chrono::DateTime::parse_from_rfc3339(value).ok())
            .map(|value| value.with_timezone(&chrono::Utc))
            .unwrap_or_else(chrono::Utc::now);
        chrono::NaiveDate::from_ymd_opt(instant.year(), instant.month(), 1)
            .and_then(|date| date.and_hms_opt(0, 0, 0))
            .map(|naive| chrono::DateTime::from_naive_utc_and_offset(naive, chrono::Utc))
            .unwrap_or(instant)
            .to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
    }

    // -- apps -----------------------------------------------------------------

    pub async fn create_app(
        &self,
        context: &DeployAppRequestContext,
        idempotency_key: Option<&str>,
        request: &CreateAppRequest,
    ) -> DeployServiceResult<AppResponse> {
        let tenant_id = Self::tenant_id(context)?;
        self.enforce_entitlement(tenant_id, ENTITLEMENT_DIMENSION_ACTIVE_APPS)
            .await?;
        if request.name.trim().is_empty() {
            return Err(DeployServiceError::validation("app name is required"));
        }
        if let Some(slug) = request.slug.as_deref() {
            if !is_bounded_slug(slug) {
                return Err(DeployServiceError::validation(
                    "app slug must be 1..=120 lowercase ascii letters, digits, and hyphens",
                ));
            }
        }
        let app = self
            .repository
            .create_app(
                tenant_id,
                context.organization_id,
                context.actor_id,
                idempotency_key,
                request,
            )
            .await?;
        // `sourceSpecs` on create is materialized on the app's own default
        // environment. It runs as a step of its own rather than inside the app
        // INSERT because the app row is already committed by then; the
        // declaration itself is one transaction, so a failure here leaves an app
        // whose spec set can still be authored through the source-spec
        // endpoints rather than a half-written spec table.
        if let Some(definitions) = request.source_specs.as_deref() {
            if !definitions.is_empty() {
                self.declare_app_source_specs(
                    context,
                    &app.id,
                    &app.default_environment,
                    definitions,
                )
                .await?;
            }
        }
        self.audit_app_action(context, "app.create", &app.id)
            .await?;
        // Every app is a publishable surface: reconcile the app's default
        // publishing domains (`<appDomainLabel>.app[-<env>].<suffix>`) for
        // **all** lifecycle environments so `*.app-dev.*`, `*.app-test.*`,
        // `*.app-staging.*` and `*.app-demo.*` resolve from the moment the app
        // exists — not only the app's `defaultEnvironment`.
        self.provision_app_default_domains_all_environments(context, &app.id)
            .await?;
        // The IAM installation is the last step, after every deploy-owned side
        // effect has run. It is a cross-module call with its own failure mode:
        // it never rolls the created application back, it records the outcome on
        // the row.
        self.provision_app_identity(context, &app).await;
        Ok(app)
    }

    /// Provisions the IAM installation that turns a created application into a
    /// runtime identity (migration 0008).
    ///
    /// Deliberately infallible: the `deploy_app` row is already committed and the
    /// caller's create succeeded. A cross-module failure is recorded on the row
    /// (`identity_status = failed`) and logged at `warn`, because deleting the
    /// application because its identity could not be minted would also destroy
    /// the domains, source specs, and audit trail the operator can still use.
    ///
    /// The retry entry (`apps.identityProvision`) shares
    /// [`Self::attempt_app_identity_provisioning`] with this path, so the replay
    /// key and the status transitions cannot drift between the two callers.
    async fn provision_app_identity(&self, context: &DeployAppRequestContext, app: &AppResponse) {
        if let Err(error) = self
            .attempt_app_identity_provisioning(context.tenant_id, &app.id)
            .await
        {
            // The error is logged in full and never returned, because the
            // application itself was created.
            tracing::warn!(
                app = %app.id,
                %error,
                "IAM installation provisioning could not be completed; the application was kept"
            );
        }
    }

    /// The single IAM provisioning entry point, shared by `apps.create` and
    /// `apps.identityProvision`.
    ///
    /// It reads the current status first and answers `active` without calling
    /// IAM or claiming anything — including for the `active` + `NULL` key row
    /// the reconciliation runbook reports as an anomaly rather than a state to
    /// repair. Otherwise it claims the row's stable replay key
    /// (`deploy:{id}`) and calls the port once.
    ///
    /// Returns the status the application now reports. A rejected attempt is not
    /// an error here: the row records `failed`, and the retry caller reads that
    /// as the outcome of the command it asked for.
    pub(crate) async fn attempt_app_identity_provisioning(
        &self,
        tenant_id: i64,
        app_id: &str,
    ) -> DeployServiceResult<String> {
        self.provision_app_identity_status(tenant_id, app_id, false)
            .await
    }

    /// The same provisioning call, optionally re-running for an already `active`
    /// row.
    ///
    /// A corrected `app_kind` must reach IAM, because the installation's
    /// `application_type` is the endpoint IAM resolves and the same provisioning
    /// key updates that row in place. The normal `apps.identityProvision` command
    /// short-circuits `active` rows (a second installation is the failure it
    /// prevents), so the correction passes `force = true`; the row is otherwise
    /// reconciled by exactly the same code path.
    async fn provision_app_identity_status(
        &self,
        tenant_id: i64,
        app_id: &str,
        force: bool,
    ) -> DeployServiceResult<String> {
        let status_before = self
            .repository
            .retrieve_app_identity_status(tenant_id, app_id)
            .await?;
        if !force
            && identity_provisioning_action(&status_before)
                == IdentityProvisioningAction::AlreadyActive
        {
            return Ok(IDENTITY_STATUS_ACTIVE.to_owned());
        }
        let target = self
            .repository
            .begin_app_identity_provisioning(tenant_id, app_id)
            .await?;
        let command = DeployApplicationProvisioningCommand {
            tenant_id: target.tenant_id.clone(),
            organization_id: target.organization_id.clone(),
            instance_key: target.instance_key.clone(),
            display_name: target.display_name.clone(),
            environment: target.environment.clone(),
            application_type: identity_application_type(&target.app_kind),
            // The installation mirrors the application's own ownership so the
            // two scopes cannot disagree; the port normalises the deploy-only
            // `PLATFORM` level onto IAM's tenant scope.
            ownership_scope: target.ownership_scope.clone(),
            owner_user_id: target.owner_user_id.clone(),
            deploy_application_id: target.deploy_application_id.clone(),
            provisioning_idempotency_key: target.provisioning_idempotency_key.clone(),
        };
        let attempt = match self
            .identity_provisioning
            .provision_tenant_application(&command)
            .await
        {
            Ok(ProvisioningOutcome::Installed(receipt)) => {
                tracing::info!(
                    app = %app_id,
                    deploy_application_id = %target.deploy_application_id,
                    tenant_application_id = receipt.tenant_application_id.as_deref().unwrap_or(""),
                    runtime_app_id = receipt.runtime_app_id.as_deref().unwrap_or(""),
                    "IAM installation provisioned"
                );
                IdentityProvisioningAttempt::Installed
            }
            Ok(ProvisioningOutcome::Skipped) => {
                // Not a failure: provisioning is not configured on this
                // deployment, so the identity stays `pending_identity` until an
                // operator wires it.
                tracing::debug!(
                    app = %app_id,
                    "IAM installation provisioning is not configured; identity stays pending"
                );
                IdentityProvisioningAttempt::Skipped
            }
            Err(error) => {
                // The error is logged in full and recorded on the row.
                tracing::warn!(
                    app = %app_id,
                    deploy_application_id = %target.deploy_application_id,
                    provisioning_key = %target.provisioning_idempotency_key,
                    %error,
                    "IAM installation provisioning failed; application identity marked failed"
                );
                IdentityProvisioningAttempt::Failed
            }
        };
        let status_after = identity_status_after_attempt(&status_before, attempt);
        // A skipped attempt changes nothing, so it writes nothing — not even
        // `updated_at`. Everything else is persisted, including `failed` over
        // `failed`: the re-record is what marks the retry as having happened.
        if attempt != IdentityProvisioningAttempt::Skipped {
            self.repository
                .record_app_identity_status(tenant_id, app_id, status_after)
                .await?;
        }
        Ok(status_after.to_owned())
    }

    pub async fn list_apps(
        &self,
        context: &DeployAppRequestContext,
        query: &ListAppsQuery,
    ) -> DeployServiceResult<AppPage> {
        let tenant_id = Self::tenant_id(context)?;
        // The subject travels with the query, not inside it: `actor_id` and
        // `organization_id` decide *which rows the caller may reach*, while
        // `query` fields only narrow the page. Collapsing the two would let a
        // client widen its own reach by naming an owner in the request.
        self.repository
            .list_apps(tenant_id, context.actor_id, context.organization_id, query)
            .await
    }

    pub async fn retrieve_app(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
    ) -> DeployServiceResult<AppResponse> {
        let tenant_id = Self::tenant_id(context)?;
        let app = self.repository.retrieve_app(tenant_id, app_id).await?;
        assert_app_reachable(context, &app)?;
        Ok(app)
    }

    pub async fn update_app(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        request: &UpdateAppRequest,
    ) -> DeployServiceResult<AppResponse> {
        let tenant_id = Self::tenant_id(context)?;
        let current = self.repository.retrieve_app(tenant_id, app_id).await?;
        assert_app_reachable(context, &current)?;
        if let Some(name) = request.name.as_deref() {
            if name.trim().is_empty() {
                return Err(DeployServiceError::validation("app name must not be empty"));
            }
        }
        // Changing the publishing-domain configuration must reconcile the
        // provisioned hostnames, otherwise the app keeps answering on the old
        // `<label>.app[-<env>].<suffix>` rows while the console advertises the
        // new ones. `reconcile` also retires the stale `appd-*` bindings, so
        // this is a rename rather than an addition.
        let domain_config_changed =
            request.app_domain_label.is_some() || request.app_domain_suffixes.is_some();
        // A kind correction is a guarded maintenance path, not a rename: the
        // endpoint identity belongs to the kind, so only a never-published draft
        // may take a different one.
        let requested_kind = request.app_kind;
        let kind_changes = requested_kind
            .is_some_and(|kind| !current.app_kind.trim().eq_ignore_ascii_case(kind.as_str()));
        if let Some(kind) = requested_kind {
            if kind_changes {
                let targets = self
                    .repository
                    .list_platform_targets(tenant_id, app_id)
                    .await?;
                let releases = self
                    .repository
                    .list_app_releases(tenant_id, app_id, 1, 1)
                    .await?;
                validate_app_kind_correction(
                    &current.app_kind,
                    &current.app_status,
                    targets.total,
                    releases.total,
                    kind,
                )?;
            }
        }
        let app = self
            .repository
            .update_app(
                tenant_id,
                context.actor_id,
                context.organization_id,
                app_id,
                request,
            )
            .await?;
        if domain_config_changed {
            self.provision_app_default_domains_all_environments(context, &app.id)
                .await?;
        }
        if kind_changes {
            // IAM stores the endpoint as `application_type`; re-provisioning the
            // same anchor updates that row in place, so the corrected kind cannot
            // leave login/cashier resolving the old endpoint.
            self.provision_app_identity_status(tenant_id, &app.id, true)
                .await?;
            self.audit_app_action(context, "app.kind_correct", &app.id)
                .await?;
        } else {
            self.audit_app_action(context, "app.update", &app.id)
                .await?;
        }
        Ok(app)
    }

    pub(crate) async fn assert_app_access(
        &self,
        context: &DeployAppRequestContext,
        tenant_id: i64,
        app_id: &str,
    ) -> DeployServiceResult<()> {
        let app = self.repository.retrieve_app(tenant_id, app_id).await?;
        assert_app_reachable(context, &app)
    }

    /// The app's publishing domains: default hostnames plus bound custom ones.
    pub async fn list_app_domains(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
    ) -> DeployServiceResult<AppDomainPage> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        self.repository.list_app_domains(tenant_id, app_id).await
    }

    // -- platform targets ------------------------------------------------------

    pub async fn create_platform_target(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        request: &CreatePlatformTargetRequest,
    ) -> DeployServiceResult<PlatformTargetResponse> {
        let tenant_id = Self::tenant_id(context)?;
        self.enforce_entitlement(tenant_id, ENTITLEMENT_DIMENSION_PLATFORM_TARGETS)
            .await?;
        if request.target_key.trim().is_empty() || request.target_key.len() > 120 {
            return Err(DeployServiceError::validation(
                "targetKey must be 1..=120 characters",
            ));
        }
        if let Some(channels) = request.allowed_channels.as_deref() {
            validate_channel_keys(channels)?;
        }
        // app-kind/platform compatibility requires the app's kind.
        let app = self.repository.retrieve_app(tenant_id, app_id).await?;
        assert_app_reachable(context, &app)?;
        let Some(app_kind) = AppKind::parse(&app.app_kind) else {
            return Err(DeployServiceError::validation(format!(
                "app kind {} is unknown",
                app.app_kind
            )));
        };
        validate_app_kind_platform(app_kind.as_str(), request.platform.as_str())
            .map_err(DeployServiceError::validation)?;

        // Platform identity is mandatory for platforms that require one.
        let identity = match request.platform.as_str() {
            "IOS" => request.bundle_id.as_deref(),
            "ANDROID" => request.package_name.as_deref(),
            "WECHAT" | "DOUYIN" => request.app_id.as_deref(),
            "HARMONYOS" => request.bundle_name.as_deref(),
            _ => None,
        };
        if required_identity_field(request.platform.as_str()) != RequiredIdentityField::None {
            let identity = identity.ok_or_else(|| {
                DeployServiceError::validation(format!(
                    "platform {} requires {}",
                    request.platform.as_str(),
                    required_identity_field(request.platform.as_str()).as_str()
                ))
            })?;
            validate_platform_identity(request.platform.as_str(), identity)
                .map_err(DeployServiceError::validation)?;
        }

        let target = self
            .repository
            .create_platform_target(tenant_id, app_id, context.actor_id, request)
            .await?;
        self.audit_app_action(context, "platformTarget.create", &target.id)
            .await?;
        Ok(target)
    }

    pub async fn list_platform_targets(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
    ) -> DeployServiceResult<PlatformTargetPage> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        self.repository
            .list_platform_targets(tenant_id, app_id)
            .await
    }

    pub async fn retrieve_platform_target(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        target_id: &str,
    ) -> DeployServiceResult<PlatformTargetResponse> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        self.repository
            .retrieve_platform_target(tenant_id, app_id, target_id)
            .await
    }

    // -- source repositories ----------------------------------------------------

    pub async fn create_source_repository(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        request: &CreateSourceRepositoryRequest,
    ) -> DeployServiceResult<SourceRepositoryResponse> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        if request.repo_key.trim().is_empty() || request.repo_key.len() > 120 {
            return Err(DeployServiceError::validation(
                "repoKey must be 1..=120 characters",
            ));
        }
        if !REPO_PROVIDERS.contains(&request.repo_provider.as_str()) {
            return Err(DeployServiceError::validation(format!(
                "repoProvider must be one of {}",
                REPO_PROVIDERS.join(", ")
            )));
        }
        if !CLONE_MODES
            .iter()
            .any(|mode| Some(*mode) == request.clone_mode.as_deref())
        {
            return Err(DeployServiceError::validation(
                "cloneMode must be FULL or SHALLOW",
            ));
        }
        validate_repo_url(&request.repo_url)?;

        let repo = self
            .repository
            .create_source_repository(tenant_id, app_id, context.actor_id, request)
            .await?;
        self.audit_app_action(context, "sourceRepository.create", &repo.id)
            .await?;
        Ok(repo)
    }

    pub async fn list_source_repositories(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
    ) -> DeployServiceResult<SourceRepositoryPage> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        self.repository
            .list_source_repositories(tenant_id, app_id)
            .await
    }

    pub async fn retrieve_source_repository(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        repo_id: &str,
    ) -> DeployServiceResult<SourceRepositoryResponse> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        self.repository
            .retrieve_source_repository(tenant_id, app_id, repo_id)
            .await
    }

    // -- build templates ---------------------------------------------------------

    pub async fn create_build_template(
        &self,
        context: &DeployAppRequestContext,
        request: &CreateBuildTemplateRequest,
    ) -> DeployServiceResult<BuildTemplateResponse> {
        let tenant_id = Self::tenant_id(context)?;
        if request.template_name.trim().is_empty() || request.template_name.len() > 200 {
            return Err(DeployServiceError::validation(
                "templateName must be 1..=200 characters",
            ));
        }
        if request.template_version.trim().is_empty() || request.template_version.len() > 64 {
            return Err(DeployServiceError::validation(
                "templateVersion must be 1..=64 characters",
            ));
        }
        if let Some(commands) = request.commands.as_deref() {
            if commands.len() > 64 {
                return Err(DeployServiceError::validation(
                    "commands must contain at most 64 entries",
                ));
            }
            for command in commands {
                if command.trim().is_empty() || command.len() > 500 {
                    return Err(DeployServiceError::validation(
                        "each command must be 1..=500 characters",
                    ));
                }
            }
        }
        let template = self
            .repository
            .create_build_template(tenant_id, context.actor_id, request)
            .await?;
        self.audit_app_action(context, "buildTemplate.create", &template.id)
            .await?;
        Ok(template)
    }

    pub async fn list_build_templates(
        &self,
        context: &DeployAppRequestContext,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<BuildTemplatePage> {
        let tenant_id = Self::tenant_id(context)?;
        self.repository
            .list_build_templates(tenant_id, page, page_size)
            .await
    }

    pub async fn retrieve_build_template(
        &self,
        context: &DeployAppRequestContext,
        template_id: &str,
    ) -> DeployServiceResult<BuildTemplateResponse> {
        let tenant_id = Self::tenant_id(context)?;
        self.repository
            .retrieve_build_template(tenant_id, template_id)
            .await
    }

    // -- builds --------------------------------------------------------------------

    pub async fn create_build(
        &self,
        context: &DeployAppRequestContext,
        request: &CreateBuildRequest,
    ) -> DeployServiceResult<BuildResponse> {
        let tenant_id = Self::tenant_id(context)?;
        self.enforce_entitlement(tenant_id, ENTITLEMENT_DIMENSION_BUILD_CONCURRENCY)
            .await?;
        if request.idempotency_key.trim().is_empty() {
            return Err(DeployServiceError::validation("idempotencyKey is required"));
        }
        if let Some(version) = request.semantic_version.as_deref() {
            SemanticVersion::parse(version).map_err(|error| {
                DeployServiceError::validation(format!("semanticVersion: {error}"))
            })?;
        }
        let build = self
            .repository
            .create_build(tenant_id, context.actor_id, request)
            .await?;
        self.audit_app_action(context, "build.create", &build.id)
            .await?;
        Ok(build)
    }

    pub async fn list_builds(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<BuildPage> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        self.repository
            .list_builds(tenant_id, app_id, page, page_size)
            .await
    }

    pub async fn retrieve_build(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        build_id: &str,
    ) -> DeployServiceResult<BuildResponse> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        self.repository
            .retrieve_build(tenant_id, app_id, build_id)
            .await
    }

    /// Runner-reported state transition (typed executor contract).
    pub async fn update_build_state(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        build_id: &str,
        request: &UpdateBuildStateRequest,
    ) -> DeployServiceResult<BuildResponse> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        if request.runner_node_uuid.trim().is_empty() {
            return Err(DeployServiceError::validation("runnerNodeUuid is required"));
        }
        let build = self
            .repository
            .update_build_state(tenant_id, app_id, build_id, request)
            .await?;
        self.audit_app_action(context, "build.stateUpdate", &build.id)
            .await?;
        if matches!(
            build.build_status.as_str(),
            "SUCCEEDED" | "FAILED" | "CANCELLED" | "TIMED_OUT"
        ) {
            // Terminal builds bill wall-clock compute minutes, floored at one
            // minute; the build uuid keys the dedup so replay never double-bills.
            let duration_ms = build.duration_ms.unwrap_or(0).max(0);
            let minutes = if duration_ms == 0 {
                1
            } else {
                (duration_ms + 59_999) / 60_000
            };
            let period_start = Self::billing_period_start(build.started_at.as_deref());
            self.record_usage(InsertUsageEventCommand {
                tenant_id: context.tenant_id,
                organization_id: context.organization_id.unwrap_or(0),
                app_id: None,
                binding_id: None,
                attribution: None,
                period_start,
                dimension: USAGE_DIMENSION_BUILD_MINUTES.to_owned(),
                quantity: minutes,
                unit: "MINUTES".to_owned(),
                source_target_uuid: Some(build.platform_target_id.clone()),
                source_window_id: Some(format!("build:{}", build.id)),
                deduplication_key: format!("build:{}", build.id),
                hostname_ascii: None,
                cdn_domain_id: None,
                cdn_provider: None,
                provider_account_id: None,
            })
            .await;
        }
        Ok(build)
    }

    // -- packages --------------------------------------------------------------------

    pub async fn register_package(
        &self,
        context: &DeployAppRequestContext,
        request: &RegisterPackageRequest,
    ) -> DeployServiceResult<PackageResponse> {
        let tenant_id = Self::tenant_id(context)?;
        self.enforce_entitlement(tenant_id, ENTITLEMENT_DIMENSION_PACKAGE_STORAGE_BYTES)
            .await?;
        validate_sha256(&request.checksum_sha256, "checksumSha256")?;
        validate_sha256(&request.manifest_sha256, "manifestSha256")?;
        if request.package_format == sdkwork_deploy_contract::PackageFormat::OciImage
            && !request
                .runtime_reference
                .as_deref()
                .is_some_and(valid_oci_runtime_reference)
        {
            return Err(DeployServiceError::validation(
                "OCI_IMAGE packages require a digest-pinned runtimeReference",
            ));
        }
        SemanticVersion::parse(&request.semantic_version)
            .map_err(|error| DeployServiceError::validation(format!("semanticVersion: {error}")))?;

        // Platform/format compatibility and size ceilings are enforced here
        // and again by the package validator on the byte boundary.
        let (app_uuid, target_uuid, platform) = self
            .repository
            .resolve_build_platform(tenant_id, &request.build_id)
            .await?;
        if target_uuid != request.platform_target_id {
            return Err(DeployServiceError::validation(
                "platform target does not match the build platform target",
            ));
        }
        validate_package_format_for_platform(&platform, request.package_format.as_str())
            .map_err(DeployServiceError::validation)?;
        validate_package_size(
            &platform,
            request.package_format.as_str(),
            request.package_size_bytes as u64,
        )
        .map_err(DeployServiceError::validation)?;

        let package = self
            .repository
            .register_package(tenant_id, context.actor_id, request)
            .await?;
        self.audit_app_action(context, "package.register", &package.id)
            .await?;
        // Stored package bytes bill storage; the package uuid keys dedup.
        self.record_usage(InsertUsageEventCommand {
            tenant_id: context.tenant_id,
            organization_id: context.organization_id.unwrap_or(0),
            app_id: None,
            binding_id: None,
            attribution: None,
            period_start: Self::billing_period_start(None),
            dimension: USAGE_DIMENSION_PACKAGE_STORAGE_BYTES.to_owned(),
            quantity: package.package_size_bytes.max(0),
            unit: "BYTES".to_owned(),
            source_target_uuid: Some(app_uuid),
            source_window_id: Some(format!("package:{}", package.id)),
            deduplication_key: format!("package:{}", package.id),
            hostname_ascii: None,
            cdn_domain_id: None,
            cdn_provider: None,
            provider_account_id: None,
        })
        .await;
        Ok(package)
    }

    pub async fn list_packages(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<PackagePage> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        self.repository
            .list_packages(tenant_id, app_id, page, page_size)
            .await
    }

    pub async fn retrieve_package(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        package_id: &str,
    ) -> DeployServiceResult<PackageResponse> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        self.repository
            .retrieve_package(tenant_id, app_id, package_id)
            .await
    }

    // -- releases ----------------------------------------------------------------------

    pub async fn create_app_release(
        &self,
        context: &DeployAppRequestContext,
        request: &CreateAppReleaseRequest,
    ) -> DeployServiceResult<AppReleaseResponse> {
        let tenant_id = Self::tenant_id(context)?;
        self.enforce_entitlement(tenant_id, ENTITLEMENT_DIMENSION_RELEASE_COUNT)
            .await?;
        if request.idempotency_key.trim().is_empty() {
            return Err(DeployServiceError::validation("idempotencyKey is required"));
        }
        SemanticVersion::parse(&request.semantic_version)
            .map_err(|error| DeployServiceError::validation(format!("semanticVersion: {error}")))?;
        let release = self
            .repository
            .create_app_release(tenant_id, context.actor_id, request)
            .await?;
        self.audit_app_action(context, "release.create", &release.id)
            .await?;
        Ok(release)
    }

    pub async fn list_app_releases(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<AppReleasePage> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        self.repository
            .list_app_releases(tenant_id, app_id, page, page_size)
            .await
    }

    pub async fn retrieve_app_release(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        release_id: &str,
    ) -> DeployServiceResult<AppReleaseResponse> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        self.repository
            .retrieve_app_release(tenant_id, app_id, release_id)
            .await
    }

    pub async fn update_app_release_status(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        release_id: &str,
        release_status: ReleaseStatus,
    ) -> DeployServiceResult<AppReleaseResponse> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        let release = self
            .repository
            .update_app_release_status(tenant_id, app_id, release_id, release_status)
            .await?;
        self.audit_app_action(context, "release.statusUpdate", &release.id)
            .await?;
        Ok(release)
    }

    // -- channels -----------------------------------------------------------------------

    pub async fn list_channels(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
    ) -> DeployServiceResult<ChannelPage> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        self.repository.list_channels(tenant_id, app_id).await
    }

    pub async fn retrieve_channel(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        channel_id: &str,
    ) -> DeployServiceResult<ChannelResponse> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        self.repository
            .retrieve_channel(tenant_id, app_id, channel_id)
            .await
    }

    pub async fn promote_channel(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        channel_id: &str,
        request: &PromoteChannelRequest,
    ) -> DeployServiceResult<ChannelRolloutResponse> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        let rollout = self
            .repository
            .promote_channel(tenant_id, app_id, channel_id, context.actor_id, request)
            .await?;
        self.audit_app_action(context, "channel.promote", &rollout.id)
            .await?;
        Ok(rollout)
    }

    pub async fn list_channel_rollouts(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        channel_id: &str,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<ChannelRolloutPage> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        self.repository
            .list_channel_rollouts(tenant_id, app_id, channel_id, page, page_size)
            .await
    }

    // -- deployments ----------------------------------------------------------------------

    pub async fn create_app_deployment(
        &self,
        context: &DeployAppRequestContext,
        request: &CreateAppDeploymentRequest,
    ) -> DeployServiceResult<sdkwork_deploy_contract::AppDeploymentResponse> {
        let tenant_id = Self::tenant_id(context)?;
        self.enforce_entitlement(tenant_id, ENTITLEMENT_DIMENSION_DEPLOYMENT_COUNT)
            .await?;
        if request.idempotency_key.trim().is_empty() {
            return Err(DeployServiceError::validation("idempotencyKey is required"));
        }
        validate_deployment_pair(request)?;
        let deployment = self
            .repository
            .create_app_deployment(tenant_id, context.actor_id, request)
            .await?;
        self.audit_app_action(context, "deployment.create", &deployment.id)
            .await?;
        // Idempotency replay returns the existing deployment, so the
        // deployment uuid keys dedup and never over-counts.
        self.record_usage(InsertUsageEventCommand {
            tenant_id: context.tenant_id,
            organization_id: context.organization_id.unwrap_or(0),
            app_id: None,
            binding_id: None,
            attribution: None,
            period_start: Self::billing_period_start(None),
            dimension: USAGE_DIMENSION_DEPLOYMENT_COUNT.to_owned(),
            quantity: 1,
            unit: "COUNT".to_owned(),
            source_target_uuid: Some(deployment.app_id.clone()),
            source_window_id: Some(format!("deployment:{}", deployment.id)),
            deduplication_key: format!("deployment:{}", deployment.id),
            hostname_ascii: None,
            cdn_domain_id: None,
            cdn_provider: None,
            provider_account_id: None,
        })
        .await;
        Ok(deployment)
    }

    pub async fn list_app_deployments(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<sdkwork_deploy_contract::AppDeploymentPage> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        self.repository
            .list_app_deployments(tenant_id, app_id, page, page_size)
            .await
    }

    pub async fn retrieve_app_deployment(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        deployment_id: &str,
    ) -> DeployServiceResult<sdkwork_deploy_contract::AppDeploymentResponse> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        self.repository
            .retrieve_app_deployment(tenant_id, app_id, deployment_id)
            .await
    }

    pub async fn update_app_deployment_state(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        deployment_id: &str,
        deployment_status: DeploymentStatus,
        platform_review_ref: Option<&str>,
    ) -> DeployServiceResult<sdkwork_deploy_contract::AppDeploymentResponse> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        let deployment = self
            .repository
            .update_app_deployment_state(
                tenant_id,
                app_id,
                deployment_id,
                deployment_status,
                platform_review_ref,
            )
            .await?;
        self.audit_app_action(context, "deployment.stateUpdate", &deployment.id)
            .await?;
        Ok(deployment)
    }

    // -- signing identities -----------------------------------------------------------------

    pub async fn create_signing_identity(
        &self,
        context: &DeployAppRequestContext,
        request: &CreateSigningIdentityRequest,
    ) -> DeployServiceResult<SigningIdentityResponse> {
        let tenant_id = Self::tenant_id(context)?;
        if request.identity_name.trim().is_empty() || request.identity_name.len() > 200 {
            return Err(DeployServiceError::validation(
                "identityName must be 1..=200 characters",
            ));
        }
        let identity = self
            .repository
            .create_signing_identity(tenant_id, context.actor_id, request)
            .await?;
        self.audit_app_action(context, "signingIdentity.create", &identity.id)
            .await?;
        Ok(identity)
    }

    pub async fn list_signing_identities(
        &self,
        context: &DeployAppRequestContext,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<SigningIdentityPage> {
        let tenant_id = Self::tenant_id(context)?;
        self.repository
            .list_signing_identities(tenant_id, page, page_size)
            .await
    }

    pub async fn retrieve_signing_identity(
        &self,
        context: &DeployAppRequestContext,
        identity_id: &str,
    ) -> DeployServiceResult<SigningIdentityResponse> {
        let tenant_id = Self::tenant_id(context)?;
        self.repository
            .retrieve_signing_identity(tenant_id, identity_id)
            .await
    }

    // -- usage metering (read-only tenant surface, TECH §4.6) ------------------

    pub async fn list_usage_events(
        &self,
        context: &DeployAppRequestContext,
        query: &UsageEventQuery,
    ) -> DeployServiceResult<UsageEventPage> {
        let tenant_id = Self::tenant_id(context)?;
        self.repository.list_usage_events(tenant_id, query).await
    }

    // -- CDN subdomain mappings & storage snapshots (REQ-2026-0003) ------------

    /// Binds a CDN subdomain to the application. Validates the provider family
    /// and that the pinned IAM account can actually measure that family
    /// (`cdn` capability + matching vendor family — a DNSPod token pins for
    /// DNS but must never pin for Tencent CDN). The account-center check runs
    /// before any write, so an unusable pin fails this request, not the first
    /// pull.
    pub async fn create_cdn_domain(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        request: &CreateCdnDomainRequest,
    ) -> DeployServiceResult<CdnDomainResponse> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        let family = sdkwork_deploy_contract::cdn_provider::ALL
            .iter()
            .copied()
            .find(|provider| provider.eq_ignore_ascii_case(request.cdn_provider.trim()))
            .ok_or_else(|| {
                DeployServiceError::validation(format!(
                    "cdnProvider `{}` is not one of {}",
                    request.cdn_provider,
                    sdkwork_deploy_contract::cdn_provider::ALL.join(", ")
                ))
            })?;
        let hostname = crate::domain_verification::normalize_domain_hostname(&request.hostname)?;
        if hostname.starts_with("*.") {
            return Err(DeployServiceError::validation(
                "cdn domain hostname must be an exact accelerated domain, not a wildcard",
            ));
        }
        let account = self
            .cloud_accounts
            .ensure_bindable(
                tenant_id,
                context.actor_id,
                request.provider_account_id.trim(),
            )
            .await?;
        if account.cdn_provider() != Some(family)
            || !account.serves_capability(sdkwork_deploy_cloud_account_port::CAPABILITY_CDN)
        {
            return Err(DeployServiceError::conflict(format!(
                "cloud account `{}` cannot measure {family} CDN usage: it must resolve to the \
                 {family} vendor family and advertise the `cdn` capability",
                account.id
            )));
        }
        let mut normalized = request.clone();
        normalized.hostname = hostname;
        normalized.cdn_provider = family.to_owned();
        normalized.provider_account_id = request.provider_account_id.trim().to_owned();
        let domain = self
            .repository
            .create_cdn_domain(tenant_id, context.actor_id, app_id, &normalized)
            .await?;
        self.audit_app_action(context, "cdnDomain.create", &domain.id)
            .await?;
        Ok(domain)
    }

    pub async fn list_cdn_domains(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<CdnDomainPage> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        self.repository
            .list_cdn_domains(tenant_id, app_id, page, page_size)
            .await
    }

    pub async fn update_cdn_domain(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        cdn_domain_id: &str,
        request: &UpdateCdnDomainRequest,
    ) -> DeployServiceResult<CdnDomainResponse> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        if let Some(status) = request.status.as_deref() {
            match status.trim() {
                "PENDING" | "ACTIVE" | "PAUSED" | "FAILED" | "ARCHIVED" => {}
                other => {
                    return Err(DeployServiceError::validation(format!(
                        "cdn domain status `{other}` is not supported"
                    )));
                }
            }
        }
        let domain = self
            .repository
            .update_cdn_domain(tenant_id, context.actor_id, app_id, cdn_domain_id, request)
            .await?;
        self.audit_app_action(context, "cdnDomain.update", &domain.id)
            .await?;
        Ok(domain)
    }

    pub async fn list_app_storage_snapshots(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<AppStorageSnapshotPage> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        self.repository
            .list_app_storage_snapshots(tenant_id, app_id, page, page_size)
            .await
    }

    /// Latest gauge per scope — the console storage card. Returns an empty
    /// list (not fabricated zeroes) until the first snapshot capture runs.
    pub async fn latest_app_storage_snapshots(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
    ) -> DeployServiceResult<Vec<AppStorageSnapshotResponse>> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        self.repository
            .latest_app_storage_snapshots(tenant_id, app_id)
            .await
    }

    /// Worker-facing: fixes one daily storage gauge captured from Drive.
    /// Tenant/app ownership is re-resolved inside the repository transaction.
    pub async fn upsert_app_storage_snapshot(
        &self,
        command: &UpsertAppStorageSnapshotCommand,
    ) -> DeployServiceResult<AppStorageSnapshotResponse> {
        self.repository.upsert_app_storage_snapshot(command).await
    }

    /// Worker-facing: ledgers one CDN statistics pull window.
    pub async fn record_cdn_usage_pull_run(
        &self,
        command: &RecordCdnUsagePullRunCommand,
    ) -> DeployServiceResult<CdnUsagePullRunRecord> {
        self.repository.record_cdn_usage_pull_run(command).await
    }

    /// Worker-facing sweep input: every ACTIVE CDN domain, all tenants.
    pub async fn list_active_cdn_domains_for_pull(
        &self,
    ) -> DeployServiceResult<Vec<CdnDomainResponse>> {
        self.repository.list_active_cdn_domains().await
    }

    /// Worker-facing: pull one CDN domain's window through `port`, ingest the
    /// facts, and ledger the run. The credential is resolved from the IAM
    /// account center here (never stored); attribution of the facts is
    /// re-resolved by hostname inside ingest, so the pull path cannot become
    /// a second tenant/organization authority.
    pub async fn pull_cdn_domain_usage(
        &self,
        port: &dyn sdkwork_deploy_cdn_port::CdnUsagePullPort,
        cdn_domain_id: &str,
        window: &sdkwork_deploy_cdn_port::PullWindow,
    ) -> DeployServiceResult<sdkwork_deploy_cdn_port::PullOutcome> {
        let domain = self
            .repository
            .retrieve_cdn_domain_by_uuid(cdn_domain_id)
            .await?
            .ok_or_else(|| DeployServiceError::not_found("cdn domain not found"))?;
        if domain.status != "ACTIVE" {
            return Err(DeployServiceError::conflict(format!(
                "cdn domain `{}` is {}; only ACTIVE domains are pulled",
                domain.id, domain.status
            )));
        }
        let credential = self
            .cloud_accounts
            .resolve_cdn_credential(
                domain.tenant_id,
                &domain.provider_account_id,
                Some(&domain.cdn_provider),
            )
            .await?;
        let target = sdkwork_deploy_cdn_port::CdnPullTarget {
            tenant_id: domain.tenant_id,
            cdn_domain_uuid: domain.id.clone(),
            hostname: domain.hostname.clone(),
            cdn_provider: domain.cdn_provider.clone(),
            provider_domain_ref: domain.provider_domain_ref.clone(),
            credential,
        };
        let sink = RepositoryCdnUsageSink {
            repository: &self.repository,
        };
        sdkwork_deploy_cdn_port::pull_and_ingest(port, &sink, &target, window).await
    }

    // -- application database structure contract -------------------------------

    pub async fn create_app_database_profile(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        request: &CreateAppDatabaseProfileRequest,
    ) -> DeployServiceResult<AppDatabaseProfileResponse> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        validate_database_engine(&request.db_engine).map_err(DeployServiceError::validation)?;
        validate_catalog_name(&request.catalog_name).map_err(DeployServiceError::validation)?;
        validate_profile_key(&request.profile_key).map_err(DeployServiceError::validation)?;
        if let Some(strategy) = request.migration_strategy.as_deref() {
            validate_migration_strategy(strategy).map_err(DeployServiceError::validation)?;
        }
        let profile = self
            .repository
            .create_app_database_profile(tenant_id, context.actor_id, app_id, request)
            .await?;
        self.audit_app_action(context, "databaseProfile.create", &profile.id)
            .await?;
        Ok(profile)
    }

    pub async fn list_app_database_profiles(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<AppDatabaseProfilePage> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        self.repository
            .list_app_database_profiles(tenant_id, app_id, page, page_size)
            .await
    }

    pub async fn retrieve_app_database_profile(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        profile_id: &str,
    ) -> DeployServiceResult<AppDatabaseProfileResponse> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        self.repository
            .retrieve_app_database_profile(tenant_id, app_id, profile_id)
            .await
    }

    pub async fn update_app_database_profile(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        profile_id: &str,
        request: &UpdateAppDatabaseProfileRequest,
    ) -> DeployServiceResult<AppDatabaseProfileResponse> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        if let Some(strategy) = request.migration_strategy.as_deref() {
            validate_migration_strategy(strategy).map_err(DeployServiceError::validation)?;
        }
        if let Some(status) = request.profile_status.as_deref() {
            validate_profile_status(status).map_err(DeployServiceError::validation)?;
        }
        let profile = self
            .repository
            .update_app_database_profile(tenant_id, context.actor_id, app_id, profile_id, request)
            .await?;
        self.audit_app_action(context, "databaseProfile.update", &profile.id)
            .await?;
        Ok(profile)
    }

    pub async fn create_app_database_migration(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        profile_id: &str,
        request: &CreateAppDatabaseMigrationRequest,
    ) -> DeployServiceResult<AppDatabaseMigrationResponse> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        validate_migration_version(&request.migration_version)
            .map_err(DeployServiceError::validation)?;
        validate_migration_name(&request.migration_name).map_err(DeployServiceError::validation)?;
        validate_sha256(&request.checksum_sha256, "checksumSha256")?;
        let migration = self
            .repository
            .create_app_database_migration(tenant_id, context.actor_id, app_id, profile_id, request)
            .await?;
        self.audit_app_action(context, "databaseMigration.create", &migration.id)
            .await?;
        Ok(migration)
    }

    pub async fn list_app_database_migrations(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        profile_id: &str,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<AppDatabaseMigrationPage> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        self.repository
            .list_app_database_migrations(tenant_id, app_id, profile_id, page, page_size)
            .await
    }

    pub async fn retrieve_app_database_migration(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        profile_id: &str,
        migration_id: &str,
    ) -> DeployServiceResult<AppDatabaseMigrationResponse> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        self.repository
            .retrieve_app_database_migration(tenant_id, app_id, profile_id, migration_id)
            .await
    }
    // -- application environments and promotion chain -----------------------------

    pub async fn create_app_environment(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        request: &CreateAppEnvironmentRequest,
    ) -> DeployServiceResult<AppEnvironmentResponse> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        validate_environment_key(&request.env_key)?;
        if request.env_name.trim().is_empty() || request.env_name.len() > 100 {
            return Err(DeployServiceError::validation(
                "envName must be 1..=100 characters",
            ));
        }
        if !matches!(
            request.env_level.as_str(),
            "DEVELOPMENT" | "STAGING" | "PRODUCTION"
        ) {
            return Err(DeployServiceError::validation(
                "envLevel must be DEVELOPMENT, STAGING, or PRODUCTION",
            ));
        }
        let environment = self
            .repository
            .create_app_environment(tenant_id, context.actor_id, app_id, request)
            .await?;
        self.audit_app_action(context, "environment.create", &environment.id)
            .await?;
        Ok(environment)
    }

    pub async fn list_app_environments(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<AppEnvironmentPage> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        self.repository
            .list_app_environments(tenant_id, app_id, page, page_size)
            .await
    }

    pub async fn retrieve_app_environment(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        environment_id: &str,
    ) -> DeployServiceResult<AppEnvironmentResponse> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        self.repository
            .retrieve_app_environment(tenant_id, app_id, environment_id)
            .await
    }

    pub async fn update_app_environment(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        environment_id: &str,
        request: &UpdateAppEnvironmentRequest,
    ) -> DeployServiceResult<AppEnvironmentResponse> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        if let Some(status) = request.env_status.as_deref() {
            if !matches!(status, "DRAFT" | "ACTIVE" | "ARCHIVED") {
                return Err(DeployServiceError::validation(
                    "envStatus must be DRAFT, ACTIVE, or ARCHIVED",
                ));
            }
        }
        if let Some(name) = request.env_name.as_deref() {
            if name.trim().is_empty() || name.len() > 100 {
                return Err(DeployServiceError::validation(
                    "envName must be 1..=100 characters",
                ));
            }
        }
        let environment = self
            .repository
            .update_app_environment(tenant_id, context.actor_id, app_id, environment_id, request)
            .await?;
        self.audit_app_action(context, "environment.update", &environment.id)
            .await?;
        Ok(environment)
    }

    pub async fn promote_environment(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        environment_id: &str,
        request: &PromoteEnvironmentRequest,
    ) -> DeployServiceResult<EnvironmentPromotionResponse> {
        let tenant_id = Self::tenant_id(context)?;
        self.assert_app_access(context, tenant_id, app_id).await?;
        if request.release_id.trim().is_empty() {
            return Err(DeployServiceError::validation("releaseId is required"));
        }
        if let Some(note) = request.note.as_deref() {
            if note.len() > 500 {
                return Err(DeployServiceError::validation(
                    "note must be at most 500 characters",
                ));
            }
        }
        // Recording an approval asserts another party's sign-off; it needs the
        // narrower `deploy.apps.approve` grant on top of the route's
        // `deploy.apps.write`. Fail closed before any row is written.
        if request.approve {
            context.require_promotion_approval()?;
        }
        let promotion = self
            .repository
            .promote_environment(tenant_id, context.actor_id, app_id, environment_id, request)
            .await?;
        self.audit_app_action(context, "environment.promote", &promotion.id)
            .await?;
        Ok(promotion)
    }

    pub async fn list_environment_promotions(
        &self,
        context: &DeployAppRequestContext,
        app_id: &str,
        environment_id: &str,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<EnvironmentPromotionPage> {
        let tenant_id = Self::tenant_id(context)?;
        self.repository
            .list_environment_promotions(tenant_id, app_id, environment_id, page, page_size)
            .await
    }
} // ---------------------------------------------------------------------------
// Validation helpers
// ---------------------------------------------------------------------------

fn validate_environment_key(key: &str) -> DeployServiceResult<()> {
    if key.is_empty() || key.len() > 32 {
        return Err(DeployServiceError::validation(
            "envKey must be 1..=32 characters",
        ));
    }
    if !key
        .bytes()
        .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    {
        return Err(DeployServiceError::validation(
            "envKey must be lowercase letters, digits, and hyphens",
        ));
    }
    Ok(())
}

fn validate_vm_dispatch_request(request: &VmDeploymentDispatchRequest) -> DeployServiceResult<()> {
    if request.subject_id.trim().is_empty()
        || request.subject_id.len() > 256
        || request
            .project_id
            .as_deref()
            .is_some_and(|value| value.len() > 256)
        || request.task_id.trim().is_empty()
        || request.compute_operation_id.trim().is_empty()
        || request.compute_idempotency_key.trim().is_empty()
        || request.workload_operation_id.trim().is_empty()
        || request.workload_idempotency_key.trim().is_empty()
        || request.fencing_generation < 0
        || request.deadline_unix_ms <= chrono::Utc::now().timestamp_millis()
    {
        return Err(DeployServiceError::validation(
            "VM dispatch identity and deadline are invalid",
        ));
    }
    Ok(())
}

fn validate_existing_dispatch_binding(
    binding: &crate::repository::VmDeploymentDispatchBinding,
    request: &VmDeploymentDispatchRequest,
) -> DeployServiceResult<()> {
    if binding.subject_id != request.subject_id
        || binding.project_id != request.project_id
        || binding.task_id != request.task_id
        || binding.compute_operation_id != request.compute_operation_id
        || binding.compute_idempotency_key != request.compute_idempotency_key
        || binding.workload_operation_id != request.workload_operation_id
        || binding.workload_idempotency_key != request.workload_idempotency_key
        || binding.fencing_generation != request.fencing_generation
        || binding.deadline_unix_ms != request.deadline_unix_ms
        || binding.runtime_profile != request.runtime_profile.as_str()
    {
        return Err(DeployServiceError::conflict(
            "deployment is already bound to a different Compute operation",
        ));
    }
    Ok(())
}

fn vm_dispatch_target(
    candidate: &crate::repository::VmDeploymentDispatchCandidate,
    requested_profile: VmRuntimeProfile,
) -> DeployServiceResult<VmDeploymentArtifactTarget> {
    if !matches!(candidate.deployment_status.as_str(), "PENDING")
        || !matches!(candidate.release_status.as_str(), "ACTIVE")
        || !matches!(candidate.package_status.as_str(), "VALIDATED" | "READY")
    {
        return Err(DeployServiceError::conflict(
            "deployment, release, and package must be dispatchable",
        ));
    }
    let (expected_format, expected_kind, expected_target) = match requested_profile {
        VmRuntimeProfile::LinuxOciContainerV1 => ("OCI_IMAGE", "CONTAINER_ROLLOUT", "CONTAINER"),
        VmRuntimeProfile::LinuxStaticSiteV1 => ("TAR_GZ", "ARTIFACT_RELEASE", "WEB_NODE"),
    };
    if candidate.package_format != expected_format
        || candidate.deployment_kind != expected_kind
        || candidate.deployment_target != expected_target
    {
        return Err(DeployServiceError::validation(
            "deployment target and VM runtime profile are incompatible",
        ));
    }
    let drive_node_id = candidate
        .drive_node_id
        .clone()
        .ok_or_else(|| DeployServiceError::conflict("package has no Drive node identity"))?;
    let drive_node_version_id = candidate.drive_node_version_id.clone().ok_or_else(|| {
        DeployServiceError::conflict("package has no immutable Drive node version")
    })?;
    if requested_profile == VmRuntimeProfile::LinuxOciContainerV1
        && candidate.runtime_reference.is_none()
    {
        return Err(DeployServiceError::conflict(
            "OCI package has no immutable runtime reference",
        ));
    }
    Ok(VmDeploymentArtifactTarget {
        app_id: candidate.app_id.clone(),
        platform_target_id: candidate.platform_target_id.clone(),
        deployment_id: candidate.deployment_id.clone(),
        release_id: candidate.release_id.clone(),
        package_id: candidate.package_id.clone(),
        package_format: candidate.package_format.clone(),
        runtime_profile: requested_profile,
        drive_node_id,
        drive_node_version_id,
        drive_space_id: candidate.drive_space_id.clone(),
        digest_sha256: candidate.checksum_sha256.clone(),
        manifest_sha256: candidate.manifest_sha256.clone(),
        runtime_reference: candidate.runtime_reference.clone(),
        content_length_bytes: candidate.package_size_bytes,
    })
}

fn validate_vm_observation_request(
    request: &VmDeploymentObservationRequest,
) -> DeployServiceResult<()> {
    if request.subject_id.trim().is_empty()
        || request.task_id.trim().is_empty()
        || request.compute_operation_id.trim().is_empty()
        || request.compute_idempotency_key.trim().is_empty()
        || request.workload_operation_id.trim().is_empty()
        || request.workload_idempotency_key.trim().is_empty()
        || request.observation_idempotency_key.trim().is_empty()
        || request.sequence <= 0
        || request.fencing_generation < 0
        || request.execution_ref.trim().is_empty()
        || request.result_digest_sha256.len() != 64
        || !request
            .result_digest_sha256
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit())
        || chrono::DateTime::parse_from_rfc3339(&request.observed_at).is_err()
    {
        return Err(DeployServiceError::validation(
            "VM observation identity, digest, sequence, or timestamp is invalid",
        ));
    }
    Ok(())
}

fn valid_oci_runtime_reference(value: &str) -> bool {
    let Some((reference, digest)) = value.rsplit_once("@sha256:") else {
        return false;
    };
    !reference.trim().is_empty()
        && reference.len() <= 1024
        && digest.len() == 64
        && digest.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn is_bounded_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug.len() <= 120
        && slug
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

fn validate_channel_keys(channels: &[String]) -> DeployServiceResult<()> {
    if channels.is_empty() || channels.len() > 8 {
        return Err(DeployServiceError::validation(
            "allowedChannels must contain 1..=8 channel keys",
        ));
    }
    for channel in channels {
        if ChannelKey::parse(channel).is_none() {
            return Err(DeployServiceError::validation(format!(
                "channel key {channel} must be one of {}",
                CHANNEL_KEYS.join(", ")
            )));
        }
    }
    Ok(())
}

fn validate_repo_url(url: &str) -> DeployServiceResult<()> {
    if url.is_empty() || url.len() > 1000 {
        return Err(DeployServiceError::validation(
            "repoUrl must be 1..=1000 characters",
        ));
    }
    if url.contains("://") {
        if !(url.starts_with("https://") || url.starts_with("http://")) {
            return Err(DeployServiceError::validation(
                "repoUrl must use https:// or http://",
            ));
        }
        if let Some(credentials_end) = url.find("://") {
            let scheme = &url[..credentials_end + 3];
            let rest = &url[credentials_end + 3..];
            if rest.contains('@') && !rest.starts_with("git@") {
                return Err(DeployServiceError::validation(
                    "repoUrl must not embed credentials",
                ));
            }
            let _ = scheme;
        }
    } else if !url.starts_with("git@") {
        return Err(DeployServiceError::validation(
            "repoUrl must be an https://, http://, or git@ scp-style URL",
        ));
    }
    Ok(())
}

fn validate_sha256(value: &str, field: &str) -> DeployServiceResult<()> {
    validate_sha256_hex(value, field).map_err(DeployServiceError::validation)
}

fn validate_deployment_pair(request: &CreateAppDeploymentRequest) -> DeployServiceResult<()> {
    let compatible = matches!(
        (
            request.deployment_kind.as_str(),
            request.deployment_target.as_str()
        ),
        ("MINIPROGRAM_REVIEW", "WECHAT_REVIEW" | "DOUYIN_REVIEW")
            | (
                "STORE_SUBMISSION",
                "APP_STORE_CONNECT" | "TESTFLIGHT" | "HARMONYOS_STORE"
            )
            | ("OTA_DISTRIBUTION", "OTA")
            | ("ENTERPRISE_DISTRIBUTION", "ENTERPRISE")
            | ("CONTAINER_ROLLOUT", "CONTAINER")
            | ("ARTIFACT_RELEASE", "WEB_NODE")
            | ("SITE_CONFIG", "WEB_NODE")
            | ("TLS_CONFIG", "WEB_NODE")
    );
    if !compatible {
        return Err(DeployServiceError::validation(format!(
            "deployment kind {} is not compatible with target {}",
            request.deployment_kind.as_str(),
            request.deployment_target.as_str()
        )));
    }
    Ok(())
}

pub(crate) fn assert_app_reachable(
    context: &DeployAppRequestContext,
    app: &AppResponse,
) -> DeployServiceResult<()> {
    // A machine credential acts as exactly one application. Its claim carries the
    // deploy application **anchor** (`deploy_app.id`, decimal) while every wire
    // address is the uuid, so the binding is decided here, against the row, not
    // by the string comparison the path gate can make. An interactive user
    // session has no such binding (`enforced_app_scope` is `None`) and is decided
    // by the owner gate below.
    if let Some(scope) = context.enforced_app_scope() {
        let anchor = app.deploy_application_id.to_string();
        if scope != app.id && scope != anchor {
            return Err(DeployServiceError::forbidden(
                "a credential bound to one application cannot act on another application",
            ));
        }
    }
    // The verified login scope is the outer boundary for row reach. A tenant
    // session (sentinel `0`) reaches tenant-wide and its own personal rows; an
    // organization session reaches only its own organization's rows. Shared
    // tenant rows never widen an organization session.
    let organization_scope = context.organization_id.unwrap_or(0).max(0);
    if organization_scope > 0 {
        let caller_org = organization_scope.to_string();
        return if app.owner_type == AppOwnerType::Organization && app.organization_id == caller_org
        {
            Ok(())
        } else {
            Err(DeployServiceError::not_found("app not found"))
        };
    }
    match app.owner_type {
        AppOwnerType::Platform | AppOwnerType::Tenant => Ok(()),
        AppOwnerType::Organization => Err(DeployServiceError::not_found("app not found")),
        AppOwnerType::User => {
            let caller_user = context.actor_id.map(|value| value.to_string());
            if caller_user.is_some() && caller_user == app.owner_user_id {
                Ok(())
            } else {
                Err(DeployServiceError::not_found("app not found"))
            }
        }
    }
}

/// Repository-backed sink for CDN pulls: facts go through the same
/// deduplicating batch ingest as Web Server traffic, and every window lands
/// in the pull-run ledger with its outcome counts.
struct RepositoryCdnUsageSink<'a> {
    repository: &'a std::sync::Arc<dyn crate::repository::DeployRepositoryPort>,
}

#[async_trait]
impl sdkwork_deploy_cdn_port::CdnUsageSink for RepositoryCdnUsageSink<'_> {
    async fn ingest(
        &self,
        items: &[sdkwork_deploy_contract::UsageEventIngestItem],
    ) -> DeployServiceResult<sdkwork_deploy_contract::UsageIngestResult> {
        self.repository.insert_usage_events_batch(items).await
    }

    #[allow(clippy::too_many_arguments)]
    async fn record_pull_run(
        &self,
        target: &sdkwork_deploy_cdn_port::CdnPullTarget,
        window: &sdkwork_deploy_cdn_port::PullWindow,
        status: &str,
        result: Option<&sdkwork_deploy_contract::UsageIngestResult>,
        provider_request_ref: Option<&str>,
        error: Option<&str>,
    ) -> DeployServiceResult<()> {
        let counts = result.cloned().unwrap_or_default();
        self.repository
            .record_cdn_usage_pull_run(&RecordCdnUsagePullRunCommand {
                tenant_id: target.tenant_id,
                cdn_domain_id: target.cdn_domain_uuid.clone(),
                window_start: window.start.clone(),
                window_end: window.end.clone(),
                pull_status: status.to_owned(),
                facts_ingested: counts.ingested as i64,
                facts_duplicated: counts.duplicates as i64,
                facts_rejected: counts.rejected as i64,
                provider_request_ref: provider_request_ref.map(str::to_owned),
                error_code: None,
                error_message: error.map(|message| message.chars().take(1000).collect::<String>()),
            })
            .await?;
        Ok(())
    }
}

#[cfg(test)]
mod usage_metering_tests {
    use chrono::{Datelike, Timelike};

    use super::DeployService;

    fn period_start(at: Option<&str>) -> String {
        DeployService::billing_period_start(at)
    }

    #[test]
    fn billing_period_start_truncates_to_utc_month_start() {
        assert_eq!(
            period_start(Some("2026-08-15T13:45:30.123Z")),
            "2026-08-01T00:00:00.000Z"
        );
        assert_eq!(
            period_start(Some("2026-01-01T00:00:00.000Z")),
            "2026-01-01T00:00:00.000Z"
        );
    }

    #[test]
    fn billing_period_start_falls_back_to_current_month() {
        let now = chrono::Utc::now();
        let period = period_start(None);
        let parsed = chrono::DateTime::parse_from_rfc3339(&period)
            .expect("fallback period is a valid timestamp");
        assert_eq!(parsed.day(), 1);
        assert_eq!(parsed.hour(), 0);
        assert_eq!(parsed.minute(), 0);
        assert_eq!(parsed.year(), now.year());
        assert_eq!(parsed.month(), now.month());
        // Malformed input behaves like missing input.
        let fallback = period_start(Some("not-a-date"));
        assert_eq!(fallback, period);
    }
}

#[cfg(test)]
mod kind_correction_tests {
    use sdkwork_deploy_contract::AppKind;

    use super::validate_app_kind_correction;

    #[test]
    fn a_draft_without_releases_or_targets_may_be_corrected() {
        assert!(
            validate_app_kind_correction("API_SERVICE", "DRAFT", 0, 0, AppKind::FlutterApp).is_ok()
        );
        assert!(
            validate_app_kind_correction(
                "WECHAT_MINIPROGRAM",
                "DRAFT",
                0,
                0,
                AppKind::HarmonyosApp
            )
            .is_ok()
        );
        // Idempotent: naming the stored kind is not a correction.
        assert!(
            validate_app_kind_correction("FLUTTER_APP", "ACTIVE", 3, 2, AppKind::FlutterApp)
                .is_ok()
        );
    }

    #[test]
    fn a_released_or_legacy_kind_is_refused() {
        assert!(
            validate_app_kind_correction("API_SERVICE", "ACTIVE", 0, 0, AppKind::FlutterApp)
                .is_err()
        );
        assert!(
            validate_app_kind_correction("API_SERVICE", "DRAFT", 1, 0, AppKind::FlutterApp)
                .is_err()
        );
        assert!(
            validate_app_kind_correction("API_SERVICE", "DRAFT", 0, 2, AppKind::FlutterApp)
                .is_err()
        );
        assert!(
            validate_app_kind_correction("API_SERVICE", "DRAFT", 0, 0, AppKind::SpaWeb).is_err()
        );
        // STATIC_WEB is a valid static-content kind, not a legacy refusal.
        assert!(
            validate_app_kind_correction("API_SERVICE", "DRAFT", 0, 0, AppKind::StaticWeb).is_ok()
        );
    }
}

#[cfg(test)]
mod identity_provisioning_tests {
    use super::{
        IdentityProvisioningAction, IdentityProvisioningAttempt, identity_application_type,
        identity_provisioning_action, identity_status_after_attempt, normalize_identity_status,
    };

    #[test]
    fn app_kinds_map_onto_the_iam_application_type_vocabulary() {
        for (kind, expected) in [
            ("API_SERVICE", "api"),
            ("H5_WEB", "h5"),
            ("PC_WEB", "pc"),
            ("STATIC_WEB", "pc"),
            ("SPA_WEB", "pc"),
            ("DESKTOP_APP", "desktop"),
            ("FLUTTER_APP", "flutter"),
            ("WECHAT_MINIPROGRAM", "miniprogram"),
            ("DOUYIN_MINIPROGRAM", "miniprogram"),
            ("IOS_APP", "ios"),
            ("ANDROID_APP", "android"),
            ("HARMONYOS_APP", "harmonyos"),
            // IAM requires the field now that templates are retired, so even an
            // empty kind must resolve to a member of the closed set.
            ("", "other"),
            ("   ", "other"),
            ("NOT_A_KIND", "other"),
        ] {
            assert_eq!(identity_application_type(kind), expected, "{kind}");
        }
    }

    #[test]
    fn mapping_is_case_and_padding_insensitive() {
        assert_eq!(identity_application_type(" api_service "), "api");
        assert_eq!(identity_application_type("spa_web"), "pc");
    }

    #[test]
    fn active_is_short_circuited_before_the_port_is_consulted() {
        // The retry entry must answer an already-provisioned application
        // without calling IAM and without claiming a provisioning key: the
        // decision is taken from the stored status alone.
        assert_eq!(
            identity_provisioning_action("active"),
            IdentityProvisioningAction::AlreadyActive
        );
        for retryable in ["pending_identity", "failed", "", "not-a-status"] {
            assert_eq!(
                identity_provisioning_action(retryable),
                IdentityProvisioningAction::Provision,
                "{retryable}"
            );
        }
    }

    #[test]
    fn a_rejected_retry_stays_failed() {
        // `failed` over `failed` is the persisted outcome of a retry that IAM
        // rejected again; it must not fall through to `pending_identity`, which
        // would erase the evidence that anything was attempted.
        assert_eq!(
            identity_status_after_attempt("failed", IdentityProvisioningAttempt::Failed),
            "failed"
        );
        assert_eq!(
            identity_status_after_attempt("pending_identity", IdentityProvisioningAttempt::Failed),
            "failed"
        );
        assert_eq!(
            identity_status_after_attempt("active", IdentityProvisioningAttempt::Failed),
            "failed"
        );
    }

    #[test]
    fn a_successful_retry_activates_a_failed_application() {
        assert_eq!(
            identity_status_after_attempt("failed", IdentityProvisioningAttempt::Installed),
            "active"
        );
        assert_eq!(
            identity_status_after_attempt(
                "pending_identity",
                IdentityProvisioningAttempt::Installed
            ),
            "active"
        );
    }

    #[test]
    fn a_skipped_attempt_preserves_the_previous_status() {
        // "No adapter is wired" is a fact about the deployment, not a verdict on
        // the application, so it must not rewrite the row.
        assert_eq!(
            identity_status_after_attempt("failed", IdentityProvisioningAttempt::Skipped),
            "failed"
        );
        assert_eq!(
            identity_status_after_attempt("pending_identity", IdentityProvisioningAttempt::Skipped),
            "pending_identity"
        );
        // An unrecognised stored value normalises to `pending_identity`; it is
        // never turned into a failure accusation.
        assert_eq!(
            identity_status_after_attempt("unexpected", IdentityProvisioningAttempt::Skipped),
            "pending_identity"
        );
    }

    #[test]
    fn statuses_normalise_onto_the_closed_column_vocabulary() {
        assert_eq!(normalize_identity_status("active"), "active");
        assert_eq!(normalize_identity_status("failed"), "failed");
        assert_eq!(
            normalize_identity_status("pending_identity"),
            "pending_identity"
        );
        assert_eq!(normalize_identity_status("ACTIVE"), "pending_identity");
        assert_eq!(normalize_identity_status(""), "pending_identity");
    }
}

/// The row-level half of the application-scope binding: the credential claim is
/// the decimal deploy application anchor while the wire address is the uuid, so
/// only a row can decide whether they name the same application.
#[cfg(test)]
mod app_scope_row_tests {
    use super::assert_app_reachable;
    use sdkwork_deploy_contract::{
        AppOwnerType, AppResponse, DeployAppRequestContext, DeployCredentialKind,
        DeployServiceErrorKind,
    };

    const APP_UUID: &str = "ef45ca0e-0093-4eaf-ab03-964d8ef6227c";
    const APP_ANCHOR: i64 = 381_764_687_714_324_480;
    const OTHER_ANCHOR: &str = "382429273660592128";
    const OTHER_UUID: &str = "10e8c045-f2fc-41c4-bdfe-48fb2344a9a6";

    fn app() -> AppResponse {
        AppResponse {
            id: APP_UUID.to_owned(),
            deploy_application_id: APP_ANCHOR,
            owner_type: AppOwnerType::Tenant,
            ..AppResponse::default()
        }
    }

    fn context(kind: DeployCredentialKind, app_id: &str) -> DeployAppRequestContext {
        DeployAppRequestContext {
            tenant_id: 7,
            actor_id: Some(11),
            organization_id: Some(0),
            app_id: Some(app_id.to_owned()),
            credential_kind: kind,
            ..DeployAppRequestContext::default()
        }
    }

    fn organization_app(organization_id: &str) -> AppResponse {
        AppResponse {
            id: APP_UUID.to_owned(),
            deploy_application_id: APP_ANCHOR,
            owner_type: AppOwnerType::Organization,
            organization_id: organization_id.to_owned(),
            ..AppResponse::default()
        }
    }

    /// The machine credential of the addressed application may read its own row in
    /// either identity form — this is what the path string comparison could never
    /// do (decimal claim versus uuid address).
    #[test]
    fn machine_credential_matches_its_anchor_or_uuid() {
        assert!(
            assert_app_reachable(
                &context(DeployCredentialKind::Application, &APP_ANCHOR.to_string()),
                &app()
            )
            .is_ok()
        );
        assert!(
            assert_app_reachable(
                &context(DeployCredentialKind::Application, APP_UUID),
                &app()
            )
            .is_ok()
        );
    }

    /// A machine credential of another application is refused at the row, before
    /// any owner check, whichever identity form it carries.
    #[test]
    fn machine_credential_for_another_application_is_refused() {
        for foreign in [OTHER_ANCHOR.to_owned(), OTHER_UUID.to_owned()] {
            let error = assert_app_reachable(
                &context(DeployCredentialKind::Application, &foreign),
                &app(),
            )
            .expect_err("a machine credential must not address another application");
            assert_eq!(error.kind(), DeployServiceErrorKind::Forbidden);
        }
    }

    /// The console user session is not an application binding: its claim names the
    /// console application, and the tenant/owner gate decides reach.
    #[test]
    fn user_session_is_decided_by_the_owner_gate() {
        assert!(
            assert_app_reachable(
                &context(DeployCredentialKind::UserSession, OTHER_ANCHOR),
                &app()
            )
            .is_ok()
        );
    }

    #[test]
    fn organization_session_reaches_only_its_own_organization_app() {
        let mut organization_context = context(DeployCredentialKind::UserSession, OTHER_ANCHOR);
        organization_context.organization_id = Some(42);

        assert!(assert_app_reachable(&organization_context, &organization_app("42")).is_ok());
        assert_eq!(
            assert_app_reachable(&organization_context, &organization_app("43"))
                .expect_err("another organization's app must not be reachable")
                .kind(),
            DeployServiceErrorKind::NotFound
        );
        assert_eq!(
            assert_app_reachable(&organization_context, &app())
                .expect_err("tenant-wide rows must not widen an organization session")
                .kind(),
            DeployServiceErrorKind::NotFound
        );
    }

    #[test]
    fn tenant_session_does_not_reach_organization_apps() {
        let tenant_context = context(DeployCredentialKind::UserSession, OTHER_ANCHOR);

        assert!(assert_app_reachable(&tenant_context, &app()).is_ok());
        assert_eq!(
            assert_app_reachable(&tenant_context, &organization_app("42"))
                .expect_err("organization rows are not tenant-global rows")
                .kind(),
            DeployServiceErrorKind::NotFound
        );
    }
}
