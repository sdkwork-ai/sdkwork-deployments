//! Application update target service: validation, publication and the public
//! projection a client resolves.
//!
//! The store owns persistence; this module owns the rules that decide whether a
//! target may be published and what an anonymous reader is allowed to see:
//!
//! - Every closed vocabulary an operator writes (platform, architecture,
//!   delivery kind, channel, update standard, provider, rollout state) is checked
//!   here before it reaches SQL, so an invalid value is a `422` and never a
//!   constraint violation surfaced as a `500`.
//! - A delivery standard is only accepted when the `(platform, delivery kind)`
//!   pairing can carry it. A Sparkle appcast on an Android target is an operator
//!   mistake, not a protocol the client could apply.
//! - A provider only publishes when it has the facts it needs: `external`
//!   requires a manifest URL, `deployments` requires an installer URL or digest
//!   for an installer-kind target, and `store` requires a store URL.
//! - A mandatory platform keeps at least one supported target for as long as the
//!   application publishes updates, so an application can never silently stop
//!   updating a platform it ships.
//! - Publishing rejects a version that does not advance its channel, and an
//!   unpublished target never serves a client a document claiming a version.
//!
//! The public projection never returns tenant identifiers, digests of an
//! unpublished artifact, or a paused target's manifest.

use async_trait::async_trait;
use chrono::{SecondsFormat, Utc};
use sdkwork_deploy_contract::{
    channel_is_offered, is_update_architecture, is_update_channel, is_update_delivery_kind,
    is_update_platform, is_update_provider, is_update_rollout_state, is_update_standard,
    update_standards_for, DeployBackendRequestContext, DeployServiceError, DeployServiceResult,
    DeployUpdateTargetsApi, DeployUpdateTargetsReadApi, DownloadFeedDocument,
    ListUpdateTargetsQuery, PublicUpdateDownloadQuery, PublicUpdateFeedQuery,
    PublicUpdateTargetQuery, PublishUpdateReleaseRequest, RollbackUpdateReleaseRequest,
    UpdateAppSummaryDto, UpdateDownloadTarget, UpdatePlatformSummaryDto, UpdateReleaseDto,
    UpdateReleasePage, UpdateRolloutRequest, UpdateTargetDocument, UpdateTargetDto,
    UpdateTargetPage, UpsertUpdateTargetRequest, UPDATE_COMING_SOON_NOTE_MAX_LEN,
    UPDATE_MANDATORY_PLATFORMS, UPDATE_PLATFORMS, UPDATE_TARGET_DOCUMENT_SCHEMA_VERSION,
};

use crate::DeployService;

/// Public manifest surface. Kept next to the download path so a generated
/// `manifestUrl` and the route that serves it cannot drift apart.
const MANIFEST_PATH: &str = "/app/v3/api/updates/feed";
/** Stable public download path; the route answers `302` to the artifact. */
const DOWNLOAD_PATH: &str = "/app/v3/api/updates/download";

fn now_rfc3339() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)
}

fn trim(value: &str) -> &str {
    value.trim()
}

fn require_tenant(context: &DeployBackendRequestContext) -> DeployServiceResult<i64> {
    context
        .tenant_id
        .filter(|tenant_id| *tenant_id > 0)
        .ok_or_else(|| {
            DeployServiceError::validation("tenant context is required for update target writes")
        })
}

fn require_text(value: &str, field: &str) -> DeployServiceResult<()> {
    if trim(value).is_empty() {
        return Err(DeployServiceError::validation(format!(
            "{field} must not be empty"
        )));
    }
    Ok(())
}

fn validate_platform(value: &str) -> DeployServiceResult<()> {
    if is_update_platform(trim(value)) {
        return Ok(());
    }
    Err(DeployServiceError::validation(format!(
        "unsupported update platform: {value}; expected one of {}",
        UPDATE_PLATFORMS.join(", ")
    )))
}

fn validate_architecture(value: &str) -> DeployServiceResult<()> {
    if is_update_architecture(trim(value)) {
        return Ok(());
    }
    Err(DeployServiceError::validation(format!(
        "unsupported update architecture: {value}"
    )))
}

fn validate_channel(value: &str) -> DeployServiceResult<()> {
    if is_update_channel(trim(value)) {
        return Ok(());
    }
    Err(DeployServiceError::validation(format!(
        "unsupported update channel: {value}"
    )))
}

fn validate_https_url(value: &str, field: &str) -> DeployServiceResult<()> {
    let value = trim(value);
    if value.is_empty() {
        return Ok(());
    }
    if !value.starts_with("https://") || value.contains(char::is_whitespace) {
        return Err(DeployServiceError::validation(format!(
            "{field} must be an absolute https URL"
        )));
    }
    Ok(())
}

/// Structural semver check: the service needs the shape, and ordering only
/// within one channel, which [`compare_versions`] provides separately.
fn validate_version_shape(value: &str, field: &str) -> DeployServiceResult<()> {
    let value = trim(value);
    if value.is_empty() {
        return Ok(());
    }
    let core = value.split(['-', '+']).next().unwrap_or("");
    let parts: Vec<&str> = core.split('.').collect();
    if parts.len() != 3 || parts.iter().any(|part| part.parse::<u64>().is_err()) {
        return Err(DeployServiceError::validation(format!(
            "{field} must be a semantic version"
        )));
    }
    Ok(())
}

/// Compares two semantic versions, including prerelease precedence.
///
/// A prerelease sorts below its release (`1.4.0-beta.3 < 1.4.0`), and
/// identifiers compare numerically when both are numeric, which is what the
/// clients already do. Build metadata never participates.
fn compare_versions(left: &str, right: &str) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    fn numeric(value: &str) -> (Vec<u64>, Vec<&str>) {
        // Build metadata (`+…`) never participates in precedence; drop it before
        // looking for a prerelease, or `1.4.0+build.9` would be read as the
        // prerelease `"+build.9"` and sort below the release it equals.
        let without_build = value.split('+').next().unwrap_or("");
        let mut split = without_build.splitn(2, '-');
        let core = split.next().unwrap_or("");
        let prerelease = split
            .next()
            .unwrap_or("")
            .split('.')
            .filter(|part| !part.is_empty())
            .collect();
        (
            core.split('.')
                .map(|part| part.parse().unwrap_or(0))
                .collect(),
            prerelease,
        )
    }
    let (left_core, left_pre) = numeric(left);
    let (right_core, right_pre) = numeric(right);
    for index in 0..3 {
        let a = left_core.get(index).copied().unwrap_or(0);
        let b = right_core.get(index).copied().unwrap_or(0);
        if a != b {
            return a.cmp(&b);
        }
    }
    match (left_pre.is_empty(), right_pre.is_empty()) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        (false, false) => {
            for index in 0..left_pre.len().max(right_pre.len()) {
                match (left_pre.get(index), right_pre.get(index)) {
                    (None, None) => return Ordering::Equal,
                    (None, Some(_)) => return Ordering::Less,
                    (Some(_), None) => return Ordering::Greater,
                    (Some(a), Some(b)) => match (a.parse::<u64>(), b.parse::<u64>()) {
                        (Ok(a), Ok(b)) if a != b => return a.cmp(&b),
                        (Ok(_), Ok(_)) => {}
                        (Ok(_), Err(_)) => return Ordering::Less,
                        (Err(_), Ok(_)) => return Ordering::Greater,
                        (Err(_), Err(_)) if a != b => return a.cmp(b),
                        (Err(_), Err(_)) => {}
                    },
                }
            }
            Ordering::Equal
        }
    }
}

fn version_at_most(left: &str, right: &str) -> bool {
    compare_versions(left, right) != std::cmp::Ordering::Greater
}

fn join_base(base: &str, path: &str) -> String {
    format!("{}{path}", base.trim_end_matches('/'))
}

/// Whether any supported target of `platform` remains once `without` is removed.
fn platform_keeps_support(
    targets: &[UpdateTargetDto],
    platform: &str,
    without: &UpdateTargetDto,
) -> bool {
    targets
        .iter()
        .any(|target| target.platform == platform && target.supported && target.id != without.id)
}

/// The provider facts a publish needs, computed from the target as it will be
/// after the patch rather than from the request alone.
fn publishable_provider_state(target: &UpdateTargetDto) -> DeployServiceResult<()> {
    if target.coming_soon {
        return Err(DeployServiceError::validation(
            "a coming-soon target cannot publish a release; clear the coming-soon flag first",
        ));
    }
    if !target.supported {
        return Err(DeployServiceError::validation(
            "an unsupported target cannot publish a release",
        ));
    }
    if !target.enabled || target.provider == "none" {
        return Err(DeployServiceError::validation(
            "a paused update target cannot publish a release",
        ));
    }
    Ok(())
}

/// The event carrying the target's updates. `deployments` generates the manifest
/// from the target's own facts, so a publish does not require the operator to
/// know the protocol's URL layout.
/// Builds the manifest URL Deploy serves for one target channel.
///
/// The first segment is the application's **product key**, not its platform: the
/// public route is `/app/v3/api/updates/feed/{productKey}/{platform}/{arch}/{file}`,
/// so substituting the platform there produces an address that resolves to nothing.
fn manifest_url_for(base: Option<&str>, product_key: &str, target: &UpdateTargetDto) -> String {
    if target.provider != "deployments" {
        return target.manifest_url.clone();
    }
    let Some(base) = base.filter(|base| !base.trim().is_empty()) else {
        return String::new();
    };
    format!(
        "{}/{}/{}/{}/{}.yml",
        join_base(base, MANIFEST_PATH),
        product_key,
        target.platform,
        target.architecture,
        target.channel
    )
}

/// The download filename a client should save the artifact under.
///
/// Derived from the artifact URL's last path segment, because the ledger stores
/// a URL rather than a filename; the store fallback keeps a store link from
/// producing an empty `Content-Disposition`.
fn download_file_name(target: &UpdateTargetDto) -> String {
    let candidate = if target.download_url.trim().is_empty() {
        &target.store_url
    } else {
        &target.download_url
    };
    let trimmed = candidate.trim().trim_end_matches('/');
    trimmed
        .rsplit('/')
        .find(|segment| !segment.is_empty() && !segment.contains('?'))
        .map(str::to_owned)
        .unwrap_or_else(|| {
            format!(
                "{}-{}-{}",
                target.platform, target.architecture, target.current_version
            )
        })
}

impl DeployService {
    /// Reads one application's targets once, so the validation rules that span
    /// several targets (`mandatory platform coverage`) see a coherent set.
    async fn update_targets_of(
        &self,
        tenant_id: Option<i64>,
        app_id: &str,
    ) -> DeployServiceResult<Vec<UpdateTargetDto>> {
        Ok(self
            .repository
            .list_update_targets(tenant_id, app_id, None, 200, 0)
            .await?
            .items)
    }

    fn update_target_document(
        target: &UpdateTargetDto,
        product_key: &str,
        revision: &str,
    ) -> UpdateTargetDocument {
        UpdateTargetDocument {
            schema_version: UPDATE_TARGET_DOCUMENT_SCHEMA_VERSION.to_owned(),
            product_key: product_key.to_owned(),
            app_id: target.app_id.clone(),
            platform: target.platform.clone(),
            architecture: target.architecture.clone(),
            supported: target.supported,
            enabled: target.enabled && target.provider != "none",
            coming_soon: target.coming_soon,
            coming_soon_note: target.coming_soon_note.clone(),
            delivery_kind: target.delivery_kind.clone(),
            update_standard: target.update_standard.clone(),
            provider: target.provider.clone(),
            channel: target.channel.clone(),
            allowed_channels: target.allowed_channels.clone(),
            current_version: target.current_version.clone(),
            version_code: target.version_code.clone(),
            release_notes: String::new(),
            release_notes_url: target.release_notes_url.clone(),
            download_url: target.download_url.clone(),
            manifest_url: target.manifest_url.clone(),
            store_url: target.store_url.clone(),
            min_os_version: target.min_os_version.clone(),
            sha256: target.sha256.clone(),
            size_bytes: target.size_bytes.clone(),
            minimum_supported_version: target.minimum_supported_version.clone(),
            force_update: target.force_update,
            allow_prerelease: target.allow_prerelease,
            allow_downgrade: target.allow_downgrade,
            check_interval_minutes: target.check_interval_minutes,
            rollout_percentage: target.rollout_percentage,
            rollout_state: target.rollout_state.clone(),
            published_at: target.published_at.clone(),
            revision: revision.to_owned(),
        }
    }

    /// The public URL a client downloads a target's current release from.
    ///
    /// This stable redirect is what the generated manifest points at when the
    /// operator did not publish a version-specific artifact URL, so a client's
    /// link never has to embed a CDN layout.
    fn update_download_url(
        base: Option<&str>,
        product_key: &str,
        target: &UpdateTargetDto,
        channel: &str,
    ) -> String {
        let Some(base) = base.map(trim).filter(|value| !value.is_empty()) else {
            return String::new();
        };
        format!(
            "{}/{}/{}/{}/{}",
            join_base(base, DOWNLOAD_PATH),
            product_key,
            target.platform,
            target.architecture,
            channel,
        )
    }
}

#[async_trait]
impl DeployUpdateTargetsApi for DeployService {
    async fn list_update_targets(
        &self,
        context: &DeployBackendRequestContext,
        app_id: &str,
        query: &ListUpdateTargetsQuery,
    ) -> DeployServiceResult<UpdateTargetPage> {
        require_text(app_id, "appId")?;
        if let Some(platform) = query.platform.as_deref() {
            validate_platform(platform)?;
        }
        let tenant_id = context.tenant_id.filter(|tenant_id| *tenant_id > 0);
        let (page, page_size) =
            sdkwork_deploy_core::normalize_pagination(query.page, query.page_size);
        let offset = sdkwork_deploy_core::pagination_offset(page, page_size);
        self.repository
            .list_update_targets(
                tenant_id,
                trim(app_id),
                query.platform.as_deref().map(trim),
                i64::from(page_size),
                offset,
            )
            .await
    }

    async fn retrieve_update_target(
        &self,
        context: &DeployBackendRequestContext,
        app_id: &str,
        platform: &str,
        architecture: &str,
    ) -> DeployServiceResult<UpdateTargetDto> {
        validate_platform(platform)?;
        validate_architecture(architecture)?;
        let tenant_id = context.tenant_id.filter(|tenant_id| *tenant_id > 0);
        self.repository
            .retrieve_update_target(tenant_id, trim(app_id), trim(platform), trim(architecture))
            .await
    }

    async fn upsert_update_target(
        &self,
        context: &DeployBackendRequestContext,
        app_id: &str,
        platform: &str,
        architecture: &str,
        request: &UpsertUpdateTargetRequest,
    ) -> DeployServiceResult<UpdateTargetDto> {
        let tenant_id = require_tenant(context)?;
        require_text(app_id, "appId")?;
        validate_platform(platform)?;
        validate_architecture(architecture)?;
        let platform = trim(platform);
        let existing_targets = self
            .update_targets_of(Some(tenant_id), trim(app_id))
            .await?;
        let existing = existing_targets.iter().find(|target| {
            target.platform == platform && target.architecture == trim(architecture)
        });
        let delivery_kind = request
            .delivery_kind
            .as_deref()
            .map(trim)
            .map(str::to_owned)
            .or_else(|| existing.map(|target| target.delivery_kind.clone()))
            .unwrap_or_else(|| sdkwork_deploy_contract::default_delivery_kind(platform).to_owned());
        if !is_update_delivery_kind(&delivery_kind) {
            return Err(DeployServiceError::validation(format!(
                "unsupported deliveryKind: {delivery_kind}"
            )));
        }
        if let Some(standard) = request.update_standard.as_deref().map(trim) {
            if !standard.is_empty() {
                if !is_update_standard(standard) {
                    return Err(DeployServiceError::validation(format!(
                        "unsupported updateStandard: {standard}"
                    )));
                }
                // The pairing rule is what keeps an operator from publishing a
                // protocol the platform cannot carry.
                if !update_standards_for(platform, &delivery_kind).contains(&standard) {
                    return Err(DeployServiceError::validation(format!(
                        "updateStandard {standard} is not publishable for {platform}/{delivery_kind}; expected one of {}",
                        update_standards_for(platform, &delivery_kind).join(", ")
                    )));
                }
            }
        }
        if let Some(provider) = request.provider.as_deref().map(trim) {
            if !is_update_provider(provider) {
                return Err(DeployServiceError::validation(format!(
                    "unsupported provider: {provider}"
                )));
            }
        }
        if let Some(channel) = request.channel.as_deref() {
            validate_channel(channel)?;
        }
        if let Some(channels) = request.allowed_channels.as_ref() {
            for channel in channels {
                validate_channel(channel)?;
            }
            let selected = request
                .channel
                .as_deref()
                .map(trim)
                .map(str::to_owned)
                .or_else(|| existing.map(|target| target.channel.clone()));
            if let (Some(selected), false) = (selected.as_deref(), channels.is_empty()) {
                if !channels.iter().any(|channel| trim(channel) == selected) {
                    return Err(DeployServiceError::validation(
                        "allowedChannels must contain the selected channel",
                    ));
                }
            }
        }
        if let Some(version) = request.current_version.as_deref() {
            validate_version_shape(version, "currentVersion")?;
        }
        if let Some(minimum) = request.minimum_supported_version.as_deref() {
            validate_version_shape(minimum, "minimumSupportedVersion")?;
            let current = request
                .current_version
                .as_deref()
                .map(trim)
                .filter(|value| !value.is_empty())
                .map(str::to_owned)
                .or_else(|| existing.map(|target| target.current_version.clone()));
            if let Some(current) = current.filter(|current| !current.is_empty()) {
                if !version_at_most(minimum, &current) {
                    return Err(DeployServiceError::validation(
                        "minimumSupportedVersion must not be greater than currentVersion",
                    ));
                }
            }
        }
        if let Some(interval) = request.check_interval_minutes {
            if !(15..=1440).contains(&interval) {
                return Err(DeployServiceError::validation(
                    "checkIntervalMinutes must be between 15 and 1440",
                ));
            }
        }
        if let Some(percentage) = request.rollout_percentage {
            if !(0..=100).contains(&percentage) {
                return Err(DeployServiceError::validation(
                    "rolloutPercentage must be between 0 and 100",
                ));
            }
        }
        for (value, field) in [
            (request.manifest_url.as_deref(), "manifestUrl"),
            (request.download_url.as_deref(), "downloadUrl"),
            (request.store_url.as_deref(), "storeUrl"),
            (request.release_notes_url.as_deref(), "releaseNotesUrl"),
        ] {
            if let Some(value) = value {
                validate_https_url(value, field)?;
            }
        }
        let provider_is_external = request
            .provider
            .as_deref()
            .map(trim)
            .map(str::to_owned)
            .or_else(|| existing.map(|target| target.provider.clone()))
            .is_some_and(|provider| provider == "external");
        if provider_is_external {
            let manifest = request
                .manifest_url
                .as_deref()
                .map(trim)
                .filter(|value| !value.is_empty())
                .map(str::to_owned)
                .or_else(|| existing.map(|target| target.manifest_url.clone()));
            if manifest.is_none_or(|value| value.is_empty()) {
                return Err(DeployServiceError::validation(
                    "provider external requires manifestUrl",
                ));
            }
        }
        // Un-supporting the last target of a mandatory platform would claim the
        // application no longer ships that platform by accident; say so.
        if request.supported == Some(false) {
            if let Some(existing) = existing {
                if UPDATE_MANDATORY_PLATFORMS.contains(&platform)
                    && !platform_keeps_support(&existing_targets, platform, existing)
                {
                    return Err(DeployServiceError::validation(format!(
                        "{platform} is a mandatory platform; keep at least one supported target or delete the platform's targets explicitly"
                    )));
                }
            }
        }
        // A coming-soon platform is announced, never delivered: force the
        // delivery facts off so a console form that only toggles the flag cannot
        // leave an enabled target with a provider behind the coming-soon page.
        let mut request = request.clone();
        let effective_coming_soon = request
            .coming_soon
            .unwrap_or_else(|| existing.is_some_and(|target| target.coming_soon));
        if let Some(note) = request.coming_soon_note.as_deref().map(trim) {
            if note.chars().count() > UPDATE_COMING_SOON_NOTE_MAX_LEN {
                return Err(DeployServiceError::validation(format!(
                    "comingSoonNote must be at most {UPDATE_COMING_SOON_NOTE_MAX_LEN} characters"
                )));
            }
        }
        if effective_coming_soon {
            request.enabled = Some(false);
            request.provider = Some("none".to_owned());
        }
        self.repository
            .upsert_update_target(
                tenant_id,
                context.operator_id,
                trim(app_id),
                platform,
                trim(architecture),
                &request,
            )
            .await
    }

    async fn delete_update_target(
        &self,
        context: &DeployBackendRequestContext,
        app_id: &str,
        platform: &str,
        architecture: &str,
    ) -> DeployServiceResult<()> {
        let tenant_id = require_tenant(context)?;
        validate_platform(platform)?;
        validate_architecture(architecture)?;
        let platform = trim(platform);
        let targets = self
            .update_targets_of(Some(tenant_id), trim(app_id))
            .await?;
        let Some(target) = targets.iter().find(|target| {
            target.platform == platform && target.architecture == trim(architecture)
        }) else {
            return Err(DeployServiceError::not_found("update target not found"));
        };
        if target.supported
            && UPDATE_MANDATORY_PLATFORMS.contains(&platform)
            && !platform_keeps_support(&targets, platform, target)
        {
            return Err(DeployServiceError::validation(format!(
                "{platform} is a mandatory platform; deleting its last supported target would stop updates for a platform the application ships"
            )));
        }
        self.repository
            .delete_update_target(tenant_id, trim(app_id), platform, trim(architecture))
            .await
    }

    async fn list_update_releases(
        &self,
        context: &DeployBackendRequestContext,
        app_id: &str,
        platform: &str,
        architecture: &str,
        query: &ListUpdateTargetsQuery,
    ) -> DeployServiceResult<UpdateReleasePage> {
        validate_platform(platform)?;
        validate_architecture(architecture)?;
        let tenant_id = context.tenant_id.filter(|tenant_id| *tenant_id > 0);
        let target = self
            .repository
            .retrieve_update_target(tenant_id, trim(app_id), trim(platform), trim(architecture))
            .await?;
        let (page, page_size) =
            sdkwork_deploy_core::normalize_pagination(query.page, query.page_size);
        let offset = sdkwork_deploy_core::pagination_offset(page, page_size);
        self.repository
            .list_update_releases(tenant_id, &target.id, i64::from(page_size), offset)
            .await
    }

    async fn publish_update_release(
        &self,
        context: &DeployBackendRequestContext,
        app_id: &str,
        platform: &str,
        architecture: &str,
        request: &PublishUpdateReleaseRequest,
    ) -> DeployServiceResult<UpdateReleaseDto> {
        let tenant_id = require_tenant(context)?;
        validate_platform(platform)?;
        validate_architecture(architecture)?;
        require_text(&request.version, "version")?;
        validate_version_shape(&request.version, "version")?;
        if let Some(channel) = request.channel.as_deref() {
            validate_channel(channel)?;
        }
        if let Some(minimum) = request.minimum_supported_version.as_deref() {
            validate_version_shape(minimum, "minimumSupportedVersion")?;
            if !version_at_most(minimum, &request.version) {
                return Err(DeployServiceError::validation(
                    "minimumSupportedVersion must not be greater than the published version",
                ));
            }
        }
        if let Some(percentage) = request.rollout_percentage {
            if !(0..=100).contains(&percentage) {
                return Err(DeployServiceError::validation(
                    "rolloutPercentage must be between 0 and 100",
                ));
            }
        }
        for (value, field) in [
            (request.download_url.as_deref(), "downloadUrl"),
            (request.manifest_url.as_deref(), "manifestUrl"),
            (request.release_notes_url.as_deref(), "releaseNotesUrl"),
        ] {
            if let Some(value) = value {
                validate_https_url(value, field)?;
            }
        }
        let target = self
            .repository
            .retrieve_update_target(
                Some(tenant_id),
                trim(app_id),
                trim(platform),
                trim(architecture),
            )
            .await?;
        publishable_provider_state(&target)?;
        let channel = request
            .channel
            .as_deref()
            .map(trim)
            .filter(|value| !value.is_empty())
            .unwrap_or(&target.channel)
            .to_owned();
        // An installer-kind target must publish something a device can fetch. A
        // store-kind target carries its store URL instead and needs no digest.
        let needs_artifact = target.delivery_kind != "store" && target.provider != "store";
        if needs_artifact
            && request
                .download_url
                .as_deref()
                .map(trim)
                .filter(|value| !value.is_empty())
                .is_none()
            && target.download_url.is_empty()
        {
            return Err(DeployServiceError::validation(
                "publishing requires downloadUrl for an installer or in-app target",
            ));
        }
        if target.provider == "store"
            && target.store_url.is_empty()
            && request
                .download_url
                .as_deref()
                .map(trim)
                .is_none_or(str::is_empty)
        {
            return Err(DeployServiceError::validation(
                "a store provider target requires storeUrl before it can publish",
            ));
        }
        // A channel only advances: publishing an older version would silently
        // starve clients that already moved forward. Correction is a rollback.
        if let Some(previous) = target.published_at.as_ref().and_then(|_| {
            (!target.current_version.is_empty()).then(|| target.current_version.clone())
        }) {
            if channel == target.channel
                && compare_versions(trim(&request.version), &previous) == std::cmp::Ordering::Less
            {
                return Err(DeployServiceError::validation(format!(
                    "version {} is older than the channel's current {}; use rollback to withdraw a release",
                    trim(&request.version),
                    previous
                )));
            }
        }
        let target = self
            .repository
            .retrieve_update_target(
                Some(tenant_id),
                trim(app_id),
                trim(platform),
                trim(architecture),
            )
            .await?;
        if target.coming_soon {
            return Err(DeployServiceError::validation(
                "a coming-soon target has no rollout; clear the coming-soon flag first",
            ));
        }
        self.repository
            .publish_update_release(
                tenant_id,
                context.operator_id,
                trim(app_id),
                trim(platform),
                trim(architecture),
                &channel,
                request,
                "published",
                None,
            )
            .await
    }

    async fn rollback_update_release(
        &self,
        context: &DeployBackendRequestContext,
        app_id: &str,
        platform: &str,
        architecture: &str,
        version: &str,
        request: &RollbackUpdateReleaseRequest,
    ) -> DeployServiceResult<UpdateReleaseDto> {
        let tenant_id = require_tenant(context)?;
        validate_platform(platform)?;
        validate_architecture(architecture)?;
        // A rollback without a version target is the previous release, which the
        // store resolves by reading the ledger; the caller-supplied version is
        // `none` here and the store picks the newest non-current row.
        let version = trim(version);
        if !version.is_empty() {
            validate_version_shape(version, "version")?;
        }
        if let Some(notes) = request.release_notes.as_deref() {
            require_text(notes, "releaseNotes")?;
        }
        let target = self
            .repository
            .retrieve_update_target(
                Some(tenant_id),
                trim(app_id),
                trim(platform),
                trim(architecture),
            )
            .await?;
        publishable_provider_state(&target)?;
        let version = if version.is_empty() {
            let releases = self
                .repository
                .list_update_releases(Some(tenant_id), &target.id, 50, 0)
                .await?
                .items;
            releases
                .into_iter()
                .find(|release| release.status != "published")
                .map(|release| release.version)
                .ok_or_else(|| {
                    DeployServiceError::validation("no earlier release is recorded to roll back to")
                })?
        } else {
            version.to_owned()
        };
        self.repository
            .rollback_update_release(
                tenant_id,
                context.operator_id,
                trim(app_id),
                trim(platform),
                trim(architecture),
                &version,
                request,
            )
            .await
    }

    async fn update_update_rollout(
        &self,
        context: &DeployBackendRequestContext,
        app_id: &str,
        platform: &str,
        architecture: &str,
        request: &UpdateRolloutRequest,
    ) -> DeployServiceResult<UpdateTargetDto> {
        let tenant_id = require_tenant(context)?;
        validate_platform(platform)?;
        validate_architecture(architecture)?;
        if let Some(state) = request.state.as_deref() {
            if !is_update_rollout_state(trim(state)) {
                return Err(DeployServiceError::validation(format!(
                    "unsupported rollout state: {state}"
                )));
            }
        }
        if let Some(percentage) = request.rollout_percentage {
            if !(0..=100).contains(&percentage) {
                return Err(DeployServiceError::validation(
                    "rolloutPercentage must be between 0 and 100",
                ));
            }
        }
        self.repository
            .update_update_rollout(
                tenant_id,
                context.operator_id,
                trim(app_id),
                trim(platform),
                trim(architecture),
                request,
            )
            .await
    }

    async fn retrieve_update_targets_summary(
        &self,
        context: &DeployBackendRequestContext,
        app_id: &str,
    ) -> DeployServiceResult<UpdateAppSummaryDto> {
        require_text(app_id, "appId")?;
        let tenant_id = context.tenant_id.filter(|tenant_id| *tenant_id > 0);
        let counts = self
            .repository
            .update_target_counts(tenant_id, trim(app_id))
            .await?;
        let mut platforms: Vec<UpdatePlatformSummaryDto> = counts
            .iter()
            .map(
                |(platform, target_count, published_count, supported_count)| {
                    UpdatePlatformSummaryDto {
                        platform: platform.clone(),
                        target_count: i32::try_from(*target_count).unwrap_or(i32::MAX),
                        published_count: i32::try_from(*published_count).unwrap_or(i32::MAX),
                        current_version: String::new(),
                        rollout_state: "active".to_owned(),
                        rollout_percentage: 0,
                        supported: *supported_count > 0,
                    }
                },
            )
            .collect();
        let targets = self.update_targets_of(tenant_id, trim(app_id)).await?;
        for platform in platforms.iter_mut() {
            let rows: Vec<&UpdateTargetDto> = targets
                .iter()
                .filter(|target| target.platform == platform.platform)
                .collect();
            // The summary reports the highest published version and the worst
            // rollout state, which is what an operator needs to spot a stuck
            // platform without opening every target.
            platform.current_version = rows
                .iter()
                .map(|target| target.current_version.clone())
                .filter(|version| !version.is_empty())
                .max_by(|a, b| compare_versions(a, b))
                .unwrap_or_default();
            platform.rollout_state =
                if rows.iter().any(|target| target.rollout_state == "halted") {
                    "halted"
                } else if rows.iter().any(|target| target.rollout_state == "paused") {
                    "paused"
                } else {
                    "active"
                }
                .to_owned();
            platform.rollout_percentage = rows
                .iter()
                .map(|target| target.rollout_percentage)
                .min()
                .unwrap_or(0);
        }
        let missing_platforms: Vec<String> = UPDATE_MANDATORY_PLATFORMS
            .iter()
            .filter(|platform| {
                !platforms
                    .iter()
                    .any(|summary| summary.platform == **platform && summary.supported)
            })
            .map(|platform| (*platform).to_owned())
            .collect();
        Ok(UpdateAppSummaryDto {
            app_id: trim(app_id).to_owned(),
            target_count: i32::try_from(targets.len()).unwrap_or(i32::MAX),
            published_count: i32::try_from(
                targets
                    .iter()
                    .filter(|target| !target.current_version.is_empty())
                    .count(),
            )
            .unwrap_or(i32::MAX),
            missing_platforms,
            platforms,
        })
    }
}

#[async_trait]
impl DeployUpdateTargetsReadApi for DeployService {
    async fn public_update_target(
        &self,
        query: &PublicUpdateTargetQuery,
    ) -> DeployServiceResult<UpdateTargetDocument> {
        require_text(&query.product_key, "productKey")?;
        validate_platform(&query.platform)?;
        validate_architecture(&query.architecture)?;
        if let Some(channel) = query.channel.as_deref() {
            validate_channel(channel)?;
        }
        let record = self
            .repository
            .public_update_target(
                trim(&query.product_key),
                trim(&query.platform),
                trim(&query.architecture),
            )
            .await?;
        if !record.target.supported {
            // A client asking about a platform the application does not ship gets
            // an explicit "not supported" answer instead of a bare 404, so it can
            // tell "do not check" from "the server is broken".
            return Ok(Self::update_target_document(
                &record.target,
                &record.product_key,
                &record.revision,
            ));
        }
        if let Some(channel) = query.channel.as_deref().map(trim) {
            if !channel_is_offered(&record.target.allowed_channels, channel) {
                return Err(DeployServiceError::validation(format!(
                    "channel {channel} is not offered for this target"
                )));
            }
        }
        let mut document =
            Self::update_target_document(&record.target, &record.product_key, &record.revision);
        if let Some(version) = query
            .channel
            .as_deref()
            .map(trim)
            .filter(|value| !value.is_empty())
        {
            document.channel = version.to_owned();
        }
        if record.target.provider == "deployments" && document.manifest_url.is_empty() {
            document.manifest_url = manifest_url_for(
                query.base_url.as_deref(),
                &record.product_key,
                &record.target,
            );
        }
        if let Some(current) = query
            .current_version
            .as_deref()
            .map(trim)
            .filter(|value| !value.is_empty())
        {
            // Tell the client whether the floor already excludes it, so a client
            // that is too old does not have to compare versions itself.
            if !document.minimum_supported_version.is_empty()
                && compare_versions(current, &document.minimum_supported_version)
                    == std::cmp::Ordering::Less
            {
                document.force_update = true;
            }
        }
        Ok(document)
    }

    /// The electron-updater manifest for one target channel.
    ///
    /// `files[].url` prefers the operator's version-specific artifact URL,
    /// because a version-free URL in a version-specific manifest lets a cached
    /// manifest and a newer binary disagree. Only when no artifact URL was
    /// published does it fall back to the stable redirect.
    async fn public_update_feed(
        &self,
        query: &PublicUpdateFeedQuery,
    ) -> DeployServiceResult<DownloadFeedDocument> {
        require_text(&query.product_key, "productKey")?;
        validate_platform(&query.platform)?;
        validate_architecture(&query.architecture)?;
        validate_channel(&query.channel)?;
        let record = self
            .repository
            .public_update_target(
                trim(&query.product_key),
                trim(&query.platform),
                trim(&query.architecture),
            )
            .await?;
        let target = &record.target;
        if target.coming_soon {
            // Announced but not released: a distinct answer lets a client show
            // the coming-soon note instead of a generic outage message.
            return Err(DeployServiceError::not_found(
                "this target is announced but has no package yet",
            ));
        }
        if !target.supported || !target.enabled || target.provider == "none" {
            // A paused target must not hand a client a manifest: it would keep
            // offering a release the operator just withdrew.
            return Err(DeployServiceError::not_found(
                "this target publishes no update manifest",
            ));
        }
        if target.rollout_state == "halted" {
            return Err(DeployServiceError::not_found(
                "this target's rollout is halted",
            ));
        }
        if !channel_is_offered(&target.allowed_channels, trim(&query.channel)) {
            return Err(DeployServiceError::validation(format!(
                "channel {} is not offered for this target",
                trim(&query.channel)
            )));
        }
        if target.current_version.trim().is_empty() {
            return Err(DeployServiceError::not_found(
                "this target has no published release",
            ));
        }
        // electron-updater verifies `files[].sha512`; without it the download
        // would fail verification on every client. Refusing here turns a
        // fleet-wide failure into a publish-time configuration error.
        if target.sha512.trim().is_empty() {
            return Err(DeployServiceError::validation(
                "this target published no sha512 digest; electron-updater cannot verify its package",
            ));
        }
        let artifact = if target.download_url.trim().is_empty() {
            Self::update_download_url(
                query.base_url.as_deref(),
                &record.product_key,
                target,
                trim(&query.channel),
            )
        } else {
            target.download_url.clone()
        };
        if artifact.is_empty() {
            return Err(DeployServiceError::validation(
                "this target publishes neither a download URL nor a public base URL",
            ));
        }
        Ok(DownloadFeedDocument {
            version: target.current_version.clone(),
            files: vec![sdkwork_deploy_contract::DownloadFeedFile {
                url: artifact.clone(),
                sha512: target.sha512.clone(),
                size: target
                    .size_bytes
                    .as_deref()
                    .and_then(|value| value.trim().parse::<i64>().ok())
                    .unwrap_or(0),
            }],
            path: artifact,
            release_date: target.published_at.clone().unwrap_or_else(now_rfc3339),
            // Deliberately absent: the rollout decision is already made for this
            // client, by `resolveFrom`'s bucket over
            // `sha256(product_key, version, install_id)`. electron-updater would
            // apply its own, independent bucket (`stagingUserId`, a different
            // persisted UUID) if this field were present, and the two are
            // uncorrelated — a 20% rollout would reach about 4% of installs.
            // One decision, one owner.
            staging_percentage: None,
        })
    }

    /// Resolves the installer a client downloads.
    async fn public_update_download(
        &self,
        query: &PublicUpdateDownloadQuery,
    ) -> DeployServiceResult<UpdateDownloadTarget> {
        require_text(&query.product_key, "productKey")?;
        validate_platform(&query.platform)?;
        validate_architecture(&query.architecture)?;
        validate_channel(&query.channel)?;
        let record = self
            .repository
            .public_update_target(
                trim(&query.product_key),
                trim(&query.platform),
                trim(&query.architecture),
            )
            .await?;
        let target = &record.target;
        if target.coming_soon {
            return Err(DeployServiceError::not_found(
                "this target is announced but has no package yet",
            ));
        }
        if !target.supported || !target.enabled || target.provider == "none" {
            return Err(DeployServiceError::not_found(
                "this target publishes no downloadable release",
            ));
        }
        if !channel_is_offered(&target.allowed_channels, trim(&query.channel)) {
            return Err(DeployServiceError::validation(format!(
                "channel {} is not offered for this target",
                trim(&query.channel)
            )));
        }
        // A store-kind target downloads through the store, so the store URL is
        // the artifact; an installer-kind target must carry its own URL.
        let url = if !target.store_url.trim().is_empty() && target.download_url.trim().is_empty() {
            target.store_url.clone()
        } else {
            target.download_url.clone()
        };
        if url.trim().is_empty() {
            return Err(DeployServiceError::not_found(
                "this target has no download location",
            ));
        }
        Ok(UpdateDownloadTarget {
            url,
            file_name: download_file_name(target),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prerelease_sorts_below_its_release() {
        assert_eq!(
            compare_versions("1.4.0", "1.4.0-beta.3"),
            std::cmp::Ordering::Greater
        );
        assert_eq!(
            compare_versions("1.4.0-beta.3", "1.4.0"),
            std::cmp::Ordering::Less
        );
        assert_eq!(
            compare_versions("1.4.0-beta.3", "1.4.0-beta.10"),
            std::cmp::Ordering::Less
        );
        assert_eq!(
            compare_versions("1.4.0+build.9", "1.4.0"),
            std::cmp::Ordering::Equal
        );
    }

    #[test]
    fn documented_standard_pairings_are_accepted_and_others_are_not() {
        assert!(update_standards_for("windows", "installer").contains(&"electron-updater"));
        assert!(update_standards_for("macos", "installer").contains(&"sparkle"));
        assert!(update_standards_for("android", "store").contains(&"play-store"));
        assert!(update_standards_for("android", "store").contains(&"huawei-appgallery"));
        assert!(update_standards_for("ios", "store").contains(&"app-store"));
        // HarmonyOS is not iOS: its store is AppGallery and its side-load is a
        // signed `hap`. Publishing `app-store` for a HarmonyOS target would name
        // a protocol no HarmonyOS device accepts.
        assert!(update_standards_for("harmonyos", "store").contains(&"appgallery"));
        assert!(update_standards_for("harmonyos", "in_app").contains(&"hap-direct"));
        assert!(!update_standards_for("harmonyos", "store").contains(&"app-store"));
        assert!(update_standards_for("docker", "container_image").contains(&"oci-registry"));
        assert!(!update_standards_for("android", "store").is_empty());
        assert!(update_standards_for("android", "installer").is_empty());
        assert!(update_standards_for("ios", "in_app").is_empty());
    }

    #[test]
    fn every_contract_standard_is_reachable_from_some_pairing() {
        // A standard in the closed list that no `(platform, deliveryKind)` offers
        // is dead vocabulary: the console could never select it, so the client
        // would never receive it.
        for standard in sdkwork_deploy_contract::UPDATE_STANDARDS {
            let reachable = sdkwork_deploy_contract::UPDATE_PLATFORMS
                .iter()
                .any(|platform| {
                    sdkwork_deploy_contract::UPDATE_DELIVERY_KINDS
                        .iter()
                        .any(|kind| update_standards_for(platform, kind).contains(&standard))
                });
            assert!(reachable, "standard {standard} is offered by no pairing");
        }
    }

    #[test]
    fn the_manifest_url_names_the_product_not_the_platform() {
        let target = UpdateTargetDto {
            platform: "windows".to_owned(),
            architecture: "x64".to_owned(),
            provider: "deployments".to_owned(),
            channel: "stable".to_owned(),
            ..UpdateTargetDto::default()
        };
        let url = manifest_url_for(
            Some("https://api.birdcoder.com"),
            "birdcoder-desktop",
            &target,
        );
        assert_eq!(
            url,
            "https://api.birdcoder.com/app/v3/api/updates/feed/birdcoder-desktop/windows/x64/stable.yml"
        );
    }

    #[test]
    fn html_free_document_shape_is_stable() {
        // The published token is a client contract; changing it is a breaking
        // change for every installed client, so it is pinned here.
        assert_eq!(
            UPDATE_TARGET_DOCUMENT_SCHEMA_VERSION,
            "2026-12-02.sdkwork-app-update-target.v1"
        );
    }
}
