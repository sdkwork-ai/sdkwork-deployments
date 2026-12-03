//! Application update targets: the ledger Deploy maintains so one application
//! can publish updates for every platform and architecture it ships.
//!
//! An **update target** is one `(application, platform, architecture)` triple.
//! It owns the installer facts, the channel policy and the rollout state, and it
//! is the unit a client resolves and an operator maintains. Release records are
//! append-only: a version is published once, superseded by a newer publication,
//! or marked rolled back — never rewritten.
//!
//! Two traits split the surface, mirroring the download catalog:
//!
//! - [`DeployUpdateTargetsApi`] is the operator-facing backend surface (write),
//!   used by the Deploy console's application update maintenance dialog.
//! - [`DeployUpdateTargetsReadApi`] is the anonymous public surface (read), used
//!   by a client resolving its own target before checking for updates.
//!
//! The vocabularies below are closed. A new platform, architecture, channel,
//! delivery kind or provider is added by extending the constant and bumping the
//! published document schema token, so an older client refuses a document it does
//! not understand instead of misreading it. See
//! `docs/domains/APP_UPDATE_STANDARD.md` for the normative standard.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::{DeployBackendRequestContext, DeployServiceResult};

/// Platform identifiers an update target can publish.
///
/// The set is closed: a client reporting anything else is answered with a
/// validation problem rather than silently falling back to another platform.
pub const UPDATE_PLATFORMS: [&str; 9] = [
    "windows",
    "macos",
    "linux",
    "android",
    "ios",
    "harmonyos",
    "docker",
    "helm",
    "generic",
];

/// Platforms whose updates a shipped application must keep configured.
///
/// Removing the last supported target of a mandatory platform is refused, so an
/// application can never silently stop updating a platform it ships.
pub const UPDATE_MANDATORY_PLATFORMS: [&str; 5] =
    ["windows", "macos", "android", "ios", "harmonyos"];

/// Architecture identifiers. `universal` runs on every architecture of its
/// platform, which is how a single Apple universal binary or a portable
/// container image is expressed.
pub const UPDATE_ARCHITECTURES: [&str; 4] = ["x64", "arm64", "x86", "universal"];

/// Release channels, ordered `internal < nightly < beta < stable < ltc`.
///
/// Channels are independent: publishing `beta` never moves a `stable` client.
pub const UPDATE_CHANNELS: [&str; 5] = ["internal", "nightly", "beta", "stable", "ltc"];

/// Delivery kinds describe how a device obtains the update.
pub const UPDATE_DELIVERY_KINDS: [&str; 6] = [
    "installer",
    "store",
    "in_app",
    "container_image",
    "remote_config",
    "unclassified",
];

/// Update standards: the vendor protocol Deploy emits for a target.
pub const UPDATE_STANDARDS: [&str; 18] = [
    "electron-updater",
    "nsis",
    "msi",
    "sparkle",
    "appimage-update",
    "deb-apt",
    "rpm-yum",
    "flatpak",
    "oci-registry",
    "helm-repository",
    "play-store",
    "apk-direct",
    "huawei-appgallery",
    "app-store",
    "testflight",
    "appgallery",
    "hap-direct",
    "generic-in-app",
];

/// Update providers.
///
/// `deployments` generates the manifest here, `external` serves an operator
/// supplied manifest URL verbatim, `store` publishes only store metadata, and
/// `none` pauses updates for the target without removing its installer.
pub const UPDATE_PROVIDERS: [&str; 4] = ["deployments", "external", "store", "none"];

/// Rollout states. `paused` stops new automatic offers, `halted` also tells
/// already-offered clients to stop adopting the release.
pub const UPDATE_ROLLOUT_STATES: [&str; 3] = ["active", "paused", "halted"];

/// Release record statuses.
pub const UPDATE_RELEASE_STATUSES: [&str; 3] = ["published", "superseded", "rolled_back"];

/// Maximum length of the operator-authored coming-soon note.
///
/// The note is public copy (`comingSoonNote`) shown beside an announced but
/// unreleased platform, so it is bounded to keep the document small and the
/// console field reasonable.
pub const UPDATE_COMING_SOON_NOTE_MAX_LEN: usize = 160;

/// Version token of the public target document. Bumped whenever a field changes
/// meaning; clients refuse an unknown token and fall back to their packaged
/// manifest.
pub const UPDATE_TARGET_DOCUMENT_SCHEMA_VERSION: &str = "2026-12-02.sdkwork-app-update-target.v1";

/// Whether `value` is a platform identifier this contract publishes.
pub fn is_update_platform(value: &str) -> bool {
    UPDATE_PLATFORMS.contains(&value)
}

/// Whether `value` is an architecture identifier this contract publishes.
pub fn is_update_architecture(value: &str) -> bool {
    UPDATE_ARCHITECTURES.contains(&value)
}

/// Whether `value` is a release channel this contract publishes.
pub fn is_update_channel(value: &str) -> bool {
    UPDATE_CHANNELS.contains(&value)
}

/// Whether `value` is a delivery kind this contract publishes.
pub fn is_update_delivery_kind(value: &str) -> bool {
    UPDATE_DELIVERY_KINDS.contains(&value)
}

/// Whether `value` is an update standard this contract publishes.
pub fn is_update_standard(value: &str) -> bool {
    UPDATE_STANDARDS.contains(&value)
}

/// Whether `value` is an update provider this contract publishes.
pub fn is_update_provider(value: &str) -> bool {
    UPDATE_PROVIDERS.contains(&value)
}

/// Whether `value` is a rollout state this contract publishes.
pub fn is_update_rollout_state(value: &str) -> bool {
    UPDATE_ROLLOUT_STATES.contains(&value)
}

/// The update standards Deploy can emit for one `(platform, delivery kind)`.
///
/// This is the table the console offers and the service validates against, so an
/// operator cannot pick a protocol the platform cannot carry (a Sparkle appcast
/// for an Android target, for example). An empty slice means the pairing is not
/// publishable.
pub fn update_standards_for(platform: &str, delivery_kind: &str) -> &'static [&'static str] {
    match (platform, delivery_kind) {
        ("windows", "installer") | ("windows", "in_app") => &["electron-updater", "nsis", "msi"],
        ("macos", "installer") | ("macos", "in_app") => &["electron-updater", "sparkle"],
        ("linux", "installer") | ("linux", "in_app") => &[
            "electron-updater",
            "appimage-update",
            "deb-apt",
            "rpm-yum",
            "flatpak",
        ],
        ("android", "store") => &["play-store", "huawei-appgallery"],
        ("android", "in_app") => &["apk-direct"],
        ("ios", "store") => &["app-store", "testflight"],
        // HarmonyOS has two distinct routes: the AppGallery store, and a
        // side-loaded signed `hap` that only a device carrying the matching
        // signing profile accepts.
        ("harmonyos", "store") => &["appgallery"],
        ("harmonyos", "in_app") => &["hap-direct"],
        ("docker", "container_image") => &["oci-registry"],
        ("helm", "container_image") => &["helm-repository"],
        ("generic", "in_app") | ("generic", "remote_config") => &["generic-in-app", "oci-registry"],
        _ => &[],
    }
}

/// The delivery kind a platform uses when the operator does not choose one.
pub fn default_delivery_kind(platform: &str) -> &'static str {
    match platform {
        "windows" | "macos" | "linux" => "installer",
        "android" | "ios" | "harmonyos" => "store",
        "docker" | "helm" => "container_image",
        _ => "unclassified",
    }
}

/// Whether `channel` may be offered to a client whose allowed list is `allowed`.
///
/// An empty allowed list means the client may only stay on the target's
/// selected channel.
pub fn channel_is_offered(allowed: &[String], channel: &str) -> bool {
    allowed.is_empty() || allowed.iter().any(|entry| entry == channel)
}

/// One update target as the operator console reads it.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UpdateTargetDto {
    pub id: String,
    #[serde(rename = "appId")]
    pub app_id: String,
    pub platform: String,
    pub architecture: String,
    pub label: String,
    /// `false` records that the application does not ship this platform, which
    /// is what allows a mandatory platform to have no published target.
    pub supported: bool,
    pub enabled: bool,
    /// `true` announces the platform without offering a package. A coming-soon
    /// target is always disabled (`enabled = false`, `provider = none`) and
    /// cannot publish a release until the flag is cleared.
    #[serde(rename = "comingSoon", default)]
    pub coming_soon: bool,
    /// Operator-authored public note (release window, availability hint).
    #[serde(
        rename = "comingSoonNote",
        default,
        skip_serializing_if = "String::is_empty"
    )]
    pub coming_soon_note: String,
    #[serde(rename = "deliveryKind")]
    pub delivery_kind: String,
    #[serde(rename = "updateStandard")]
    pub update_standard: String,
    pub provider: String,
    #[serde(
        rename = "manifestUrl",
        default,
        skip_serializing_if = "String::is_empty"
    )]
    pub manifest_url: String,
    pub channel: String,
    #[serde(rename = "allowedChannels", default)]
    pub allowed_channels: Vec<String>,
    #[serde(
        rename = "currentVersion",
        default,
        skip_serializing_if = "String::is_empty"
    )]
    pub current_version: String,
    #[serde(
        rename = "versionCode",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub version_code: Option<String>,
    #[serde(
        rename = "downloadUrl",
        default,
        skip_serializing_if = "String::is_empty"
    )]
    pub download_url: String,
    #[serde(rename = "storeUrl", default, skip_serializing_if = "String::is_empty")]
    pub store_url: String,
    #[serde(
        rename = "minOsVersion",
        default,
        skip_serializing_if = "String::is_empty"
    )]
    pub min_os_version: String,
    #[serde(rename = "sha256", default, skip_serializing_if = "String::is_empty")]
    pub sha256: String,
    #[serde(rename = "sha512", default, skip_serializing_if = "String::is_empty")]
    pub sha512: String,
    #[serde(rename = "sizeBytes", default, skip_serializing_if = "Option::is_none")]
    pub size_bytes: Option<String>,
    #[serde(
        rename = "minimumSupportedVersion",
        default,
        skip_serializing_if = "String::is_empty"
    )]
    pub minimum_supported_version: String,
    #[serde(rename = "forceUpdate")]
    pub force_update: bool,
    #[serde(rename = "allowPrerelease")]
    pub allow_prerelease: bool,
    #[serde(rename = "allowDowngrade")]
    pub allow_downgrade: bool,
    #[serde(rename = "requireSignature")]
    pub require_signature: bool,
    #[serde(rename = "checkIntervalMinutes")]
    pub check_interval_minutes: i32,
    #[serde(rename = "rolloutPercentage")]
    pub rollout_percentage: i32,
    #[serde(rename = "rolloutState")]
    pub rollout_state: String,
    #[serde(
        rename = "releaseNotesUrl",
        default,
        skip_serializing_if = "String::is_empty"
    )]
    pub release_notes_url: String,
    #[serde(
        rename = "publishedAt",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub published_at: Option<String>,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
    pub version: String,
}

/// One published version of a target.
///
/// Records are append-only: a newer publication marks the previous record
/// `superseded`, and a rollback marks the rolled-back record `rolled_back`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UpdateReleaseDto {
    pub id: String,
    pub version: String,
    #[serde(
        rename = "versionCode",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub version_code: Option<String>,
    pub channel: String,
    #[serde(
        rename = "releaseNotes",
        default,
        skip_serializing_if = "String::is_empty"
    )]
    pub release_notes: String,
    #[serde(
        rename = "releaseNotesUrl",
        default,
        skip_serializing_if = "String::is_empty"
    )]
    pub release_notes_url: String,
    #[serde(
        rename = "downloadUrl",
        default,
        skip_serializing_if = "String::is_empty"
    )]
    pub download_url: String,
    #[serde(
        rename = "manifestUrl",
        default,
        skip_serializing_if = "String::is_empty"
    )]
    pub manifest_url: String,
    #[serde(rename = "sha256", default, skip_serializing_if = "String::is_empty")]
    pub sha256: String,
    #[serde(rename = "sha512", default, skip_serializing_if = "String::is_empty")]
    pub sha512: String,
    #[serde(rename = "sizeBytes", default, skip_serializing_if = "Option::is_none")]
    pub size_bytes: Option<String>,
    #[serde(rename = "rolloutPercentage")]
    pub rollout_percentage: i32,
    #[serde(
        rename = "minimumSupportedVersion",
        default,
        skip_serializing_if = "String::is_empty"
    )]
    pub minimum_supported_version: String,
    pub mandatory: bool,
    pub status: String,
    #[serde(rename = "publishedAt")]
    pub published_at: String,
    #[serde(
        rename = "publishedBy",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub published_by: Option<String>,
}

/// Create or replace one update target. Absent fields keep their stored value on
/// a patch of an existing target, and take the documented default on a create.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UpsertUpdateTargetRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supported: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(
        rename = "comingSoon",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub coming_soon: Option<bool>,
    #[serde(
        rename = "comingSoonNote",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub coming_soon_note: Option<String>,
    #[serde(
        rename = "deliveryKind",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub delivery_kind: Option<String>,
    #[serde(
        rename = "updateStandard",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub update_standard: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    #[serde(
        rename = "manifestUrl",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub manifest_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel: Option<String>,
    #[serde(
        rename = "allowedChannels",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub allowed_channels: Option<Vec<String>>,
    #[serde(
        rename = "currentVersion",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub current_version: Option<String>,
    #[serde(
        rename = "versionCode",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub version_code: Option<String>,
    #[serde(
        rename = "downloadUrl",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub download_url: Option<String>,
    #[serde(rename = "storeUrl", default, skip_serializing_if = "Option::is_none")]
    pub store_url: Option<String>,
    #[serde(
        rename = "minOsVersion",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub min_os_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha512: Option<String>,
    #[serde(rename = "sizeBytes", default, skip_serializing_if = "Option::is_none")]
    pub size_bytes: Option<String>,
    #[serde(
        rename = "minimumSupportedVersion",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub minimum_supported_version: Option<String>,
    #[serde(
        rename = "forceUpdate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub force_update: Option<bool>,
    #[serde(
        rename = "allowPrerelease",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub allow_prerelease: Option<bool>,
    #[serde(
        rename = "allowDowngrade",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub allow_downgrade: Option<bool>,
    #[serde(
        rename = "requireSignature",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub require_signature: Option<bool>,
    #[serde(
        rename = "checkIntervalMinutes",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub check_interval_minutes: Option<i32>,
    #[serde(
        rename = "rolloutPercentage",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub rollout_percentage: Option<i32>,
    #[serde(
        rename = "releaseNotesUrl",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub release_notes_url: Option<String>,
}

/// Publish one version of a target's current channel.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PublishUpdateReleaseRequest {
    pub version: String,
    #[serde(
        rename = "versionCode",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub version_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel: Option<String>,
    #[serde(
        rename = "releaseNotes",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub release_notes: Option<String>,
    #[serde(
        rename = "releaseNotesUrl",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub release_notes_url: Option<String>,
    #[serde(
        rename = "downloadUrl",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub download_url: Option<String>,
    #[serde(
        rename = "manifestUrl",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub manifest_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha512: Option<String>,
    #[serde(rename = "sizeBytes", default, skip_serializing_if = "Option::is_none")]
    pub size_bytes: Option<String>,
    #[serde(
        rename = "rolloutPercentage",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub rollout_percentage: Option<i32>,
    #[serde(
        rename = "minimumSupportedVersion",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub minimum_supported_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mandatory: Option<bool>,
}

/// Roll one target back to an earlier published version.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct RollbackUpdateReleaseRequest {
    /// Target version to republish; omitted rolls back to the previous release.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(
        rename = "releaseNotes",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub release_notes: Option<String>,
}

/// Change rollout control without publishing a new version.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UpdateRolloutRequest {
    /// New rollout percentage; omitted keeps the current one.
    #[serde(
        rename = "rolloutPercentage",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub rollout_percentage: Option<i32>,
    /// `active`, `paused`, or `halted`; omitted keeps the current state.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
}

/// One platform's rollup, rendered on the application list row.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UpdatePlatformSummaryDto {
    pub platform: String,
    #[serde(rename = "targetCount")]
    pub target_count: i32,
    #[serde(rename = "publishedCount")]
    pub published_count: i32,
    #[serde(
        rename = "currentVersion",
        default,
        skip_serializing_if = "String::is_empty"
    )]
    pub current_version: String,
    #[serde(rename = "rolloutState")]
    pub rollout_state: String,
    #[serde(rename = "rolloutPercentage")]
    pub rollout_percentage: i32,
    pub supported: bool,
}

/// The application-level update rollup.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UpdateAppSummaryDto {
    #[serde(rename = "appId")]
    pub app_id: String,
    #[serde(rename = "targetCount")]
    pub target_count: i32,
    #[serde(rename = "publishedCount")]
    pub published_count: i32,
    /// Mandatory platforms with no supported target, so the console can show a
    /// gap an operator must close before claiming update coverage.
    #[serde(rename = "missingPlatforms", default)]
    pub missing_platforms: Vec<String>,
    #[serde(rename = "platforms", default)]
    pub platforms: Vec<UpdatePlatformSummaryDto>,
}

/// Query for one application's update targets.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ListUpdateTargetsQuery {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,
    pub page: i32,
    pub page_size: i32,
}

/// One page of update targets, newest-first ordering fixed by the store.
///
/// A page rather than a bare list so the console can render "load more" and an
/// operator can tell an empty page from a page past the end.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UpdateTargetPage {
    pub items: Vec<UpdateTargetDto>,
    pub total: i64,
}

/// One page of a target's release history.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UpdateReleasePage {
    pub items: Vec<UpdateReleaseDto>,
    pub total: i64,
}

/// Public lookup of one client's update target.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PublicUpdateTargetQuery {
    pub product_key: String,
    pub platform: String,
    pub architecture: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_version: Option<String>,
    /// Absolute origin for generated manifest URLs; filled by the route from the
    /// request, never by the client.
    #[serde(skip)]
    pub base_url: Option<String>,
}

/// Public lookup of the manifest the updater protocol fetches.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PublicUpdateFeedQuery {
    pub product_key: String,
    pub platform: String,
    pub architecture: String,
    /// `internal` | `nightly` | `beta` | `stable` | `ltc`.
    pub channel: String,
    /// Absolute origin the artifact link is built from; filled by the route.
    #[serde(skip)]
    pub base_url: Option<String>,
}

/// Public lookup of the installer a client downloads for one channel.
///
/// Resolved to an HTTP redirect so the artifact's real location (a CDN, a store
/// URL, or a signed link) never has to be stable, and so the download surface
/// can count or rotate it without changing what clients call.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PublicUpdateDownloadQuery {
    pub product_key: String,
    pub platform: String,
    pub architecture: String,
    pub channel: String,
}

/// Resolved download target the route turns into an HTTP redirect.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UpdateDownloadTarget {
    pub url: String,
    #[serde(rename = "fileName", default, skip_serializing_if = "String::is_empty")]
    pub file_name: String,
}

/// The document a client reads before checking for updates.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UpdateTargetDocument {
    #[serde(rename = "schemaVersion")]
    pub schema_version: String,
    #[serde(rename = "productKey")]
    pub product_key: String,
    #[serde(rename = "appId")]
    pub app_id: String,
    pub platform: String,
    pub architecture: String,
    pub supported: bool,
    pub enabled: bool,
    /// `true` when the platform is announced but has no package yet; a client
    /// renders its `comingSoonNote` instead of a download action.
    #[serde(rename = "comingSoon", default)]
    pub coming_soon: bool,
    #[serde(
        rename = "comingSoonNote",
        default,
        skip_serializing_if = "String::is_empty"
    )]
    pub coming_soon_note: String,
    #[serde(rename = "deliveryKind")]
    pub delivery_kind: String,
    #[serde(rename = "updateStandard")]
    pub update_standard: String,
    pub provider: String,
    pub channel: String,
    #[serde(rename = "allowedChannels", default)]
    pub allowed_channels: Vec<String>,
    #[serde(
        rename = "currentVersion",
        default,
        skip_serializing_if = "String::is_empty"
    )]
    pub current_version: String,
    #[serde(
        rename = "versionCode",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub version_code: Option<String>,
    #[serde(
        rename = "releaseNotes",
        default,
        skip_serializing_if = "String::is_empty"
    )]
    pub release_notes: String,
    #[serde(
        rename = "releaseNotesUrl",
        default,
        skip_serializing_if = "String::is_empty"
    )]
    pub release_notes_url: String,
    #[serde(
        rename = "downloadUrl",
        default,
        skip_serializing_if = "String::is_empty"
    )]
    pub download_url: String,
    #[serde(
        rename = "manifestUrl",
        default,
        skip_serializing_if = "String::is_empty"
    )]
    pub manifest_url: String,
    #[serde(rename = "storeUrl", default, skip_serializing_if = "String::is_empty")]
    pub store_url: String,
    #[serde(
        rename = "minOsVersion",
        default,
        skip_serializing_if = "String::is_empty"
    )]
    pub min_os_version: String,
    #[serde(rename = "sha256", default, skip_serializing_if = "String::is_empty")]
    pub sha256: String,
    #[serde(rename = "sizeBytes", default, skip_serializing_if = "Option::is_none")]
    pub size_bytes: Option<String>,
    #[serde(
        rename = "minimumSupportedVersion",
        default,
        skip_serializing_if = "String::is_empty"
    )]
    pub minimum_supported_version: String,
    #[serde(rename = "forceUpdate")]
    pub force_update: bool,
    #[serde(rename = "allowPrerelease")]
    pub allow_prerelease: bool,
    #[serde(rename = "allowDowngrade")]
    pub allow_downgrade: bool,
    #[serde(rename = "checkIntervalMinutes")]
    pub check_interval_minutes: i32,
    #[serde(rename = "rolloutPercentage")]
    pub rollout_percentage: i32,
    #[serde(rename = "rolloutState")]
    pub rollout_state: String,
    #[serde(
        rename = "publishedAt",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub published_at: Option<String>,
    pub revision: String,
}

/// Operator-facing update target surface, mounted under one application.
#[async_trait]
pub trait DeployUpdateTargetsApi: Send + Sync {
    /// Lists one application's targets, optionally narrowed to one platform.
    async fn list_update_targets(
        &self,
        context: &DeployBackendRequestContext,
        app_id: &str,
        query: &ListUpdateTargetsQuery,
    ) -> DeployServiceResult<UpdateTargetPage>;

    /// Reads one target.
    async fn retrieve_update_target(
        &self,
        context: &DeployBackendRequestContext,
        app_id: &str,
        platform: &str,
        architecture: &str,
    ) -> DeployServiceResult<UpdateTargetDto>;

    /// Creates the target when absent and patches the supplied fields otherwise.
    async fn upsert_update_target(
        &self,
        context: &DeployBackendRequestContext,
        app_id: &str,
        platform: &str,
        architecture: &str,
        request: &UpsertUpdateTargetRequest,
    ) -> DeployServiceResult<UpdateTargetDto>;

    /// Removes one target; refused when it is the last supported target of a
    /// mandatory platform.
    async fn delete_update_target(
        &self,
        context: &DeployBackendRequestContext,
        app_id: &str,
        platform: &str,
        architecture: &str,
    ) -> DeployServiceResult<()>;

    /// The target's release history, newest first.
    async fn list_update_releases(
        &self,
        context: &DeployBackendRequestContext,
        app_id: &str,
        platform: &str,
        architecture: &str,
        query: &ListUpdateTargetsQuery,
    ) -> DeployServiceResult<UpdateReleasePage>;

    /// Publishes one version on the target's current or stated channel.
    async fn publish_update_release(
        &self,
        context: &DeployBackendRequestContext,
        app_id: &str,
        platform: &str,
        architecture: &str,
        request: &PublishUpdateReleaseRequest,
    ) -> DeployServiceResult<UpdateReleaseDto>;

    /// Republishes an earlier version with the rollback flag set.
    async fn rollback_update_release(
        &self,
        context: &DeployBackendRequestContext,
        app_id: &str,
        platform: &str,
        architecture: &str,
        version: &str,
        request: &RollbackUpdateReleaseRequest,
    ) -> DeployServiceResult<UpdateReleaseDto>;

    /// Changes rollout percentage or state without publishing a version.
    async fn update_update_rollout(
        &self,
        context: &DeployBackendRequestContext,
        app_id: &str,
        platform: &str,
        architecture: &str,
        request: &UpdateRolloutRequest,
    ) -> DeployServiceResult<UpdateTargetDto>;

    /// Per-platform rollup for the application list row.
    async fn retrieve_update_targets_summary(
        &self,
        context: &DeployBackendRequestContext,
        app_id: &str,
    ) -> DeployServiceResult<UpdateAppSummaryDto>;
}

/// Anonymous update target surface consumed by clients.
#[async_trait]
pub trait DeployUpdateTargetsReadApi: Send + Sync {
    /// The target document a client applies before checking.
    async fn public_update_target(
        &self,
        query: &PublicUpdateTargetQuery,
    ) -> DeployServiceResult<UpdateTargetDocument>;

    /// The electron-updater manifest for one target channel.
    ///
    /// Anonymous by necessity: a client checks for updates before any user
    /// session exists. It carries the same facts the target document does, in
    /// the shape the installed updater already understands.
    async fn public_update_feed(
        &self,
        query: &PublicUpdateFeedQuery,
    ) -> DeployServiceResult<crate::DownloadFeedDocument>;

    /// The installer a client downloads, as a redirect target.
    async fn public_update_download(
        &self,
        query: &PublicUpdateDownloadQuery,
    ) -> DeployServiceResult<UpdateDownloadTarget>;
}
