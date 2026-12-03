//! Application update target persistence.
//!
//! Two tables behind the update ports: `deploy_app_update_target` (the
//! `(app, platform, architecture)` ledger an operator maintains) and
//! `deploy_app_update_release` (the append-only publication ledger a client
//! reads).
//!
//! Upgrade semantics mirror the download catalog: every upsert reads the current
//! row first and then either inserts or applies only the supplied fields, so a
//! console form that renders half the fields cannot clear the other half.
//!
//! Publication semantics are deliberately not an upsert. Publishing appends a
//! release row, marks the previous current row of the same channel `superseded`,
//! and copies the published facts onto the target so the console reads the current
//! state without replaying history. All of it happens in one transaction, because
//! a publication that marked the previous row and then failed to insert would
//! leave a channel with no current release — a client would then see "no update"
//! for a version it was just told about.
//!
//! Tenancy: operator reads bind `Option<i64>` where `None` is the cross-tenant
//! scope; writes always bind a concrete tenant. Public reads never return tenant
//! identifiers.

use sdkwork_deploy_contract::{
    default_delivery_kind, DeployServiceError, DeployServiceResult, PublishUpdateReleaseRequest,
    RollbackUpdateReleaseRequest, UpdateReleaseDto, UpdateReleasePage, UpdateRolloutRequest,
    UpdateTargetDto, UpdateTargetPage, UpsertUpdateTargetRequest, UPDATE_RELEASE_STATUSES,
};
use sqlx::postgres::PgRow;
use sqlx::{AssertSqlSafe, Row};

use crate::support::{
    datetime_from_row, new_uuid, next_id, optional_datetime_from_row, store_error,
    string_list_from_row, string_list_to_json,
};
use crate::DeployRepository;
use sdkwork_intelligence_deploy_service::repository::PublishedUpdateTargetRecord;

const TARGET_SELECT: &str = "t.uuid, a.uuid AS app_uuid, t.platform, t.architecture, t.label,
    t.supported, t.enabled, t.coming_soon, t.coming_soon_note, t.delivery_kind,
    t.update_standard, t.provider, t.manifest_url,
    t.channel_key, t.allowed_channels, t.current_version, t.version_code, t.download_url,
    t.store_url, t.min_os_version, t.sha256, t.sha512, t.size_bytes,
    t.minimum_supported_version, t.force_update, t.allow_prerelease, t.allow_downgrade,
    t.require_signature, t.check_interval_minutes, t.rollout_percentage, t.rollout_state,
    t.release_notes_url, t.published_at, t.updated_at, t.version";

const RELEASE_SELECT: &str = "r.uuid, r.version, r.version_code, r.channel_key,
    r.release_notes, r.release_notes_url, r.download_url, r.manifest_url, r.sha256, r.sha512,
    r.size_bytes, r.rollout_percentage, r.minimum_supported_version, r.mandatory, r.status,
    r.published_at, r.published_by";

fn map_target(row: &PgRow) -> Result<UpdateTargetDto, sqlx::Error> {
    Ok(UpdateTargetDto {
        id: row.try_get("uuid")?,
        app_id: row.try_get("app_uuid")?,
        platform: row.try_get("platform")?,
        architecture: row.try_get("architecture")?,
        label: row.try_get("label")?,
        supported: row.try_get("supported")?,
        enabled: row.try_get("enabled")?,
        coming_soon: row.try_get("coming_soon")?,
        coming_soon_note: row.try_get("coming_soon_note")?,
        delivery_kind: row.try_get("delivery_kind")?,
        update_standard: row.try_get("update_standard")?,
        provider: row.try_get("provider")?,
        manifest_url: row.try_get("manifest_url")?,
        channel: row.try_get("channel_key")?,
        allowed_channels: string_list_from_row(row, "allowed_channels")?.unwrap_or_default(),
        current_version: row.try_get("current_version")?,
        version_code: row.try_get("version_code")?,
        download_url: row.try_get("download_url")?,
        store_url: row.try_get("store_url")?,
        min_os_version: row.try_get("min_os_version")?,
        sha256: row.try_get("sha256")?,
        sha512: row.try_get("sha512")?,
        size_bytes: row
            .try_get::<Option<i64>, _>("size_bytes")?
            .map(|size| size.to_string()),
        minimum_supported_version: row.try_get("minimum_supported_version")?,
        force_update: row.try_get("force_update")?,
        allow_prerelease: row.try_get("allow_prerelease")?,
        allow_downgrade: row.try_get("allow_downgrade")?,
        require_signature: row.try_get("require_signature")?,
        check_interval_minutes: row.try_get("check_interval_minutes")?,
        rollout_percentage: row.try_get("rollout_percentage")?,
        rollout_state: row.try_get("rollout_state")?,
        release_notes_url: row.try_get("release_notes_url")?,
        published_at: optional_datetime_from_row(row, "published_at")?,
        updated_at: datetime_from_row(row, "updated_at")?,
        version: row.try_get::<i64, _>("version")?.to_string(),
    })
}

fn map_release(row: &PgRow) -> Result<UpdateReleaseDto, sqlx::Error> {
    Ok(UpdateReleaseDto {
        id: row.try_get("uuid")?,
        version: row.try_get("version")?,
        version_code: row.try_get("version_code")?,
        channel: row.try_get("channel_key")?,
        release_notes: row.try_get("release_notes")?,
        release_notes_url: row.try_get("release_notes_url")?,
        download_url: row.try_get("download_url")?,
        manifest_url: row.try_get("manifest_url")?,
        sha256: row.try_get("sha256")?,
        sha512: row.try_get("sha512")?,
        size_bytes: row
            .try_get::<Option<i64>, _>("size_bytes")?
            .map(|size| size.to_string()),
        rollout_percentage: row.try_get("rollout_percentage")?,
        minimum_supported_version: row.try_get("minimum_supported_version")?,
        mandatory: row.try_get("mandatory")?,
        status: row.try_get("status")?,
        published_at: datetime_from_row(row, "published_at")?,
        // The operator identity belongs to IAM; this module stores the internal
        // id the write was attributed to and never joins another module's table.
        published_by: row
            .try_get::<Option<i64>, _>("published_by")?
            .map(|id| id.to_string()),
    })
}

fn parse_size(value: Option<&String>) -> DeployServiceResult<Option<i64>> {
    match value
        .map(|entry| entry.trim())
        .filter(|entry| !entry.is_empty())
    {
        None => Ok(None),
        Some(raw) => {
            let size: i64 = raw.parse().map_err(|_| {
                DeployServiceError::validation("sizeBytes must be an int64 decimal string")
            })?;
            if size < 0 {
                return Err(DeployServiceError::validation(
                    "sizeBytes must not be negative",
                ));
            }
            Ok(Some(size))
        }
    }
}

/// Already-parsed scalar facts shared by the insert and patch statements.
struct TargetColumns {
    label: Option<String>,
    supported: Option<bool>,
    enabled: Option<bool>,
    coming_soon: Option<bool>,
    coming_soon_note: Option<String>,
    delivery_kind: Option<String>,
    update_standard: Option<String>,
    provider: Option<String>,
    manifest_url: Option<String>,
    channel: Option<String>,
    allowed_channels: Option<serde_json::Value>,
    current_version: Option<String>,
    version_code: Option<String>,
    download_url: Option<String>,
    store_url: Option<String>,
    min_os_version: Option<String>,
    sha256: Option<String>,
    sha512: Option<String>,
    size_bytes: Option<i64>,
    minimum_supported_version: Option<String>,
    force_update: Option<bool>,
    allow_prerelease: Option<bool>,
    allow_downgrade: Option<bool>,
    require_signature: Option<bool>,
    check_interval_minutes: Option<i32>,
    rollout_percentage: Option<i32>,
    release_notes_url: Option<String>,
}

impl TargetColumns {
    fn from_request(request: &UpsertUpdateTargetRequest) -> DeployServiceResult<Self> {
        Ok(Self {
            label: request.label.clone(),
            supported: request.supported,
            enabled: request.enabled,
            coming_soon: request.coming_soon,
            coming_soon_note: request.coming_soon_note.clone(),
            delivery_kind: request.delivery_kind.clone(),
            update_standard: request.update_standard.clone(),
            provider: request.provider.clone(),
            manifest_url: request.manifest_url.clone(),
            channel: request.channel.clone(),
            allowed_channels: string_list_to_json(request.allowed_channels.as_ref()),
            current_version: request.current_version.clone(),
            version_code: request.version_code.clone(),
            download_url: request.download_url.clone(),
            store_url: request.store_url.clone(),
            min_os_version: request.min_os_version.clone(),
            sha256: request.sha256.clone(),
            sha512: request.sha512.clone(),
            size_bytes: parse_size(request.size_bytes.as_ref())?,
            minimum_supported_version: request.minimum_supported_version.clone(),
            force_update: request.force_update,
            allow_prerelease: request.allow_prerelease,
            allow_downgrade: request.allow_downgrade,
            require_signature: request.require_signature,
            check_interval_minutes: request.check_interval_minutes,
            rollout_percentage: request.rollout_percentage,
            release_notes_url: request.release_notes_url.clone(),
        })
    }
}

impl DeployRepository {
    /// Resolves an application uuid to its internal id in the caller's scope.
    ///
    /// `None` is the cross-tenant operator scope; a concrete tenant fences the
    /// lookup, so a uuid from another tenant reads as "not found".
    pub(crate) async fn update_app_internal_id(
        &self,
        tenant_id: Option<i64>,
        app_id: &str,
    ) -> DeployServiceResult<i64> {
        let row = sqlx::query(
            "SELECT id FROM deploy_app
             WHERE uuid = $1 AND deleted_at IS NULL
               AND ($2 = 0 OR tenant_id = $2)
             LIMIT 1",
        )
        .bind(app_id)
        .bind(tenant_id.unwrap_or(0))
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| store_error("resolve application for update target", error))?;
        let Some(row) = row else {
            return Err(DeployServiceError::not_found("application not found"));
        };
        row.try_get("id")
            .map_err(|error| store_error("read application id", error))
    }

    /// Resolves an update target uuid to its internal id.
    pub(crate) async fn update_target_internal_id_by_uuid(
        &self,
        target_uuid: &str,
    ) -> DeployServiceResult<i64> {
        let row = sqlx::query(
            "SELECT id FROM deploy_app_update_target WHERE uuid = $1 AND deleted_at IS NULL",
        )
        .bind(target_uuid)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| store_error("resolve update target by uuid", error))?;
        let Some(row) = row else {
            return Err(DeployServiceError::not_found("update target not found"));
        };
        row.try_get("id")
            .map_err(|error| store_error("read update target id", error))
    }

    async fn update_target_internal_id(
        &self,
        tenant_id: i64,
        app_id: i64,
        platform: &str,
        architecture: &str,
    ) -> DeployServiceResult<i64> {
        let row = sqlx::query(
            "SELECT id FROM deploy_app_update_target
             WHERE tenant_id = $1 AND app_id = $2 AND platform = $3 AND architecture = $4
               AND deleted_at IS NULL",
        )
        .bind(tenant_id)
        .bind(app_id)
        .bind(platform)
        .bind(architecture)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| store_error("resolve update target", error))?;
        let Some(row) = row else {
            return Err(DeployServiceError::not_found("update target not found"));
        };
        row.try_get("id")
            .map_err(|error| store_error("read update target id", error))
    }

    /// Resolves one target row to its DTO.
    async fn update_target_row(&self, target_id: i64) -> DeployServiceResult<UpdateTargetDto> {
        let row = sqlx::query(AssertSqlSafe(format!(
            "SELECT {TARGET_SELECT} FROM deploy_app_update_target t
             JOIN deploy_app a ON a.id = t.app_id
             WHERE t.id = $1"
        )))
        .bind(target_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| store_error("read update target", error))?;
        map_target(&row).map_err(|error| store_error("map update target", error))
    }

    /// Lists one application's live targets.
    pub(crate) async fn list_update_targets_repo(
        &self,
        tenant_id: Option<i64>,
        app_id: i64,
        platform: Option<&str>,
        limit: i64,
        offset: i64,
    ) -> DeployServiceResult<UpdateTargetPage> {
        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM deploy_app_update_target t
             WHERE t.app_id = $1
               AND t.deleted_at IS NULL
               AND ($2 = 0 OR t.tenant_id = $2)
               AND ($3::text IS NULL OR t.platform = $3)",
        )
        .bind(app_id)
        .bind(tenant_id.unwrap_or(0))
        .bind(platform)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| store_error("count update targets", error))?;
        let rows = sqlx::query(AssertSqlSafe(format!(
            "SELECT {TARGET_SELECT} FROM deploy_app_update_target t
             JOIN deploy_app a ON a.id = t.app_id
             WHERE t.app_id = $1
               AND t.deleted_at IS NULL
               AND ($2 = 0 OR t.tenant_id = $2)
               AND ($3::text IS NULL OR t.platform = $3)
             ORDER BY t.platform, t.architecture, t.id
             LIMIT $4 OFFSET $5"
        )))
        .bind(app_id)
        .bind(tenant_id.unwrap_or(0))
        .bind(platform)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| store_error("list update targets", error))?;
        let items: Vec<UpdateTargetDto> = rows
            .iter()
            .map(|row| map_target(row).map_err(|error| store_error("map update target", error)))
            .collect::<DeployServiceResult<_>>()?;
        Ok(UpdateTargetPage { items, total })
    }

    /// Creates the target when absent and patches the supplied fields otherwise.
    pub(crate) async fn upsert_update_target_repo(
        &self,
        tenant_id: i64,
        operator_id: Option<i64>,
        app_id: i64,
        platform: &str,
        architecture: &str,
        request: &UpsertUpdateTargetRequest,
    ) -> DeployServiceResult<UpdateTargetDto> {
        let columns = TargetColumns::from_request(request)?;
        let existing = sqlx::query(
            "SELECT id FROM deploy_app_update_target
             WHERE tenant_id = $1 AND app_id = $2 AND platform = $3 AND architecture = $4
               AND deleted_at IS NULL",
        )
        .bind(tenant_id)
        .bind(app_id)
        .bind(platform)
        .bind(architecture)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| store_error("read update target for upsert", error))?;
        let target_id = if let Some(row) = existing {
            let id: i64 = row
                .try_get("id")
                .map_err(|error| store_error("read update target id", error))?;
            sqlx::query(
                "UPDATE deploy_app_update_target
                 SET label = COALESCE($2, label),
                     supported = COALESCE($3, supported),
                     enabled = COALESCE($4, enabled),
                     delivery_kind = COALESCE($5, delivery_kind),
                     update_standard = COALESCE($6, update_standard),
                     provider = COALESCE($7, provider),
                     manifest_url = COALESCE($8, manifest_url),
                     channel_key = COALESCE($9, channel_key),
                     allowed_channels = COALESCE($10, allowed_channels),
                     current_version = COALESCE($11, current_version),
                     version_code = COALESCE($12, version_code),
                     download_url = COALESCE($13, download_url),
                     store_url = COALESCE($14, store_url),
                     min_os_version = COALESCE($15, min_os_version),
                     sha256 = COALESCE($16, sha256),
                     sha512 = COALESCE($17, sha512),
                     size_bytes = COALESCE($18, size_bytes),
                     minimum_supported_version = COALESCE($19, minimum_supported_version),
                     force_update = COALESCE($20, force_update),
                     allow_prerelease = COALESCE($21, allow_prerelease),
                     allow_downgrade = COALESCE($22, allow_downgrade),
                     require_signature = COALESCE($23, require_signature),
                     check_interval_minutes = COALESCE($24, check_interval_minutes),
                     rollout_percentage = COALESCE($25, rollout_percentage),
                     release_notes_url = COALESCE($26, release_notes_url),
                     coming_soon = COALESCE($27, coming_soon),
                     coming_soon_note = COALESCE($28, coming_soon_note),
                     updated_by = $29,
                     updated_at = NOW(),
                     version = version + 1
                 WHERE id = $1",
            )
            .bind(id)
            .bind(columns.label.as_deref())
            .bind(columns.supported)
            .bind(columns.enabled)
            .bind(columns.delivery_kind.as_deref())
            .bind(columns.update_standard.as_deref())
            .bind(columns.provider.as_deref())
            .bind(columns.manifest_url.as_deref())
            .bind(columns.channel.as_deref())
            .bind(columns.allowed_channels.clone())
            .bind(columns.current_version.as_deref())
            .bind(columns.version_code.as_deref())
            .bind(columns.download_url.as_deref())
            .bind(columns.store_url.as_deref())
            .bind(columns.min_os_version.as_deref())
            .bind(columns.sha256.as_deref())
            .bind(columns.sha512.as_deref())
            .bind(columns.size_bytes)
            .bind(columns.minimum_supported_version.as_deref())
            .bind(columns.force_update)
            .bind(columns.allow_prerelease)
            .bind(columns.allow_downgrade)
            .bind(columns.require_signature)
            .bind(columns.check_interval_minutes)
            .bind(columns.rollout_percentage)
            .bind(columns.release_notes_url.as_deref())
            .bind(columns.coming_soon)
            .bind(columns.coming_soon_note.as_deref())
            .bind(operator_id)
            .execute(&self.pool)
            .await
            .map_err(|error| store_error("update update target", error))?;
            id
        } else {
            let id = next_id(&self.id_generator)?;
            let uuid = new_uuid();
            let default_label = format!("{platform}-{architecture}");
            sqlx::query(
                "INSERT INTO deploy_app_update_target
                    (id, uuid, tenant_id, organization_id, app_id, platform, architecture, label,
                     supported, enabled, delivery_kind, update_standard, provider, manifest_url,
                     channel_key, allowed_channels, current_version, version_code, download_url,
                     store_url, min_os_version, sha256, sha512, size_bytes,
                     minimum_supported_version, force_update, allow_prerelease, allow_downgrade,
                     require_signature, check_interval_minutes, rollout_percentage,
                     release_notes_url, created_by, updated_by, coming_soon,
                     coming_soon_note)
                 VALUES ($1, $2, $3, 0, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15,
                         $16, $17, $18, $19, $20, $21, $22, $23, $24, $25, $26, $27, $28, $29,
                         $30, $31, $32, $32, $33, $34)",
            )
            .bind(id)
            .bind(uuid)
            .bind(tenant_id)
            .bind(app_id)
            .bind(platform)
            .bind(architecture)
            .bind(columns.label.clone().unwrap_or(default_label))
            .bind(columns.supported.unwrap_or(true))
            .bind(columns.enabled.unwrap_or(true))
            .bind(
                columns
                    .delivery_kind
                    .clone()
                    .unwrap_or_else(|| default_delivery_kind(platform).to_owned()),
            )
            .bind(columns.update_standard.clone().unwrap_or_default())
            .bind(
                columns
                    .provider
                    .clone()
                    .unwrap_or_else(|| "deployments".to_owned()),
            )
            .bind(columns.manifest_url.clone().unwrap_or_default())
            .bind(
                columns
                    .channel
                    .clone()
                    .unwrap_or_else(|| "stable".to_owned()),
            )
            .bind(columns.allowed_channels.clone())
            .bind(columns.current_version.clone().unwrap_or_default())
            .bind(columns.version_code.clone())
            .bind(columns.download_url.clone().unwrap_or_default())
            .bind(columns.store_url.clone().unwrap_or_default())
            .bind(columns.min_os_version.clone().unwrap_or_default())
            .bind(columns.sha256.clone().unwrap_or_default())
            .bind(columns.sha512.clone().unwrap_or_default())
            .bind(columns.size_bytes)
            .bind(
                columns
                    .minimum_supported_version
                    .clone()
                    .unwrap_or_default(),
            )
            .bind(columns.force_update.unwrap_or(false))
            .bind(columns.allow_prerelease.unwrap_or(false))
            .bind(columns.allow_downgrade.unwrap_or(false))
            .bind(columns.require_signature.unwrap_or(true))
            .bind(columns.check_interval_minutes.unwrap_or(240))
            .bind(columns.rollout_percentage.unwrap_or(100))
            .bind(columns.release_notes_url.clone().unwrap_or_default())
            .bind(operator_id)
            .bind(columns.coming_soon.unwrap_or(false))
            .bind(columns.coming_soon_note.clone().unwrap_or_default())
            .execute(&self.pool)
            .await
            .map_err(|error| store_error("insert update target", error))?;
            id
        };
        self.update_target_row(target_id).await
    }

    /// Soft-deletes one target and its release ledger.
    pub(crate) async fn delete_update_target_repo(
        &self,
        tenant_id: i64,
        app_id: i64,
        platform: &str,
        architecture: &str,
    ) -> DeployServiceResult<()> {
        let target_id = self
            .update_target_internal_id(tenant_id, app_id, platform, architecture)
            .await?;
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|error| store_error("begin update target delete", error))?;
        sqlx::query(
            "UPDATE deploy_app_update_release SET status = 'rolled_back' WHERE target_id = $1",
        )
        .bind(target_id)
        .execute(&mut *tx)
        .await
        .map_err(|error| store_error("retire update releases", error))?;
        sqlx::query(
            "UPDATE deploy_app_update_target SET deleted_at = NOW(), updated_at = NOW()
             WHERE id = $1",
        )
        .bind(target_id)
        .execute(&mut *tx)
        .await
        .map_err(|error| store_error("delete update target", error))?;
        tx.commit()
            .await
            .map_err(|error| store_error("commit update target delete", error))?;
        Ok(())
    }

    /// The target's release history, newest first.
    pub(crate) async fn list_update_releases_repo(
        &self,
        tenant_id: Option<i64>,
        target_id: i64,
        limit: i64,
        offset: i64,
    ) -> DeployServiceResult<UpdateReleasePage> {
        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM deploy_app_update_release r
             WHERE r.target_id = $1 AND ($2 = 0 OR r.tenant_id = $2)",
        )
        .bind(target_id)
        .bind(tenant_id.unwrap_or(0))
        .fetch_one(&self.pool)
        .await
        .map_err(|error| store_error("count update releases", error))?;
        let rows = sqlx::query(AssertSqlSafe(format!(
            "SELECT {RELEASE_SELECT} FROM deploy_app_update_release r
             WHERE r.target_id = $1
               AND ($2 = 0 OR r.tenant_id = $2)
             ORDER BY r.published_at DESC, r.id DESC
             LIMIT $3 OFFSET $4"
        )))
        .bind(target_id)
        .bind(tenant_id.unwrap_or(0))
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| store_error("list update releases", error))?;
        let items: Vec<UpdateReleaseDto> = rows
            .iter()
            .map(|row| map_release(row).map_err(|error| store_error("map update release", error)))
            .collect::<DeployServiceResult<_>>()?;
        Ok(UpdateReleasePage { items, total })
    }

    /// Appends one publication and makes it the channel's current release.
    pub(crate) async fn publish_update_release_repo(
        &self,
        tenant_id: i64,
        operator_id: Option<i64>,
        app_id: i64,
        platform: &str,
        architecture: &str,
        channel: &str,
        request: &PublishUpdateReleaseRequest,
        status: &str,
        manifest_override: Option<String>,
    ) -> DeployServiceResult<UpdateReleaseDto> {
        debug_assert!(
            UPDATE_RELEASE_STATUSES.contains(&status),
            "publish status must be a contract status"
        );
        let target_id = self
            .update_target_internal_id(tenant_id, app_id, platform, architecture)
            .await?;
        let size_bytes = parse_size(request.size_bytes.as_ref())?;
        let release_notes = request.release_notes.clone().unwrap_or_default();
        let release_notes_url = request.release_notes_url.clone().unwrap_or_default();
        let download_url = request.download_url.clone().unwrap_or_default();
        let manifest_url = manifest_override
            .or_else(|| request.manifest_url.clone())
            .unwrap_or_default();
        let sha256 = request.sha256.clone().unwrap_or_default();
        let sha512 = request.sha512.clone().unwrap_or_default();
        let version_code = request.version_code.clone();
        let rollout_percentage = request.rollout_percentage.unwrap_or(100);
        let minimum_supported_version = request
            .minimum_supported_version
            .clone()
            .unwrap_or_default();
        let mandatory = request.mandatory.unwrap_or(false);
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|error| store_error("begin publish update release", error))?;
        // The previous current row of the same channel becomes history. Rows on
        // other channels are untouched: channels are independent streams.
        sqlx::query(
            "UPDATE deploy_app_update_release SET status = 'superseded'
             WHERE target_id = $1 AND channel_key = $2 AND status = 'published'",
        )
        .bind(target_id)
        .bind(channel)
        .execute(&mut *tx)
        .await
        .map_err(|error| store_error("supersede previous update release", error))?;
        let id = next_id(&self.id_generator)?;
        let uuid = new_uuid();
        sqlx::query(
            "INSERT INTO deploy_app_update_release
                (id, uuid, tenant_id, organization_id, target_id, app_id, platform, architecture,
                 version, version_code, channel_key, release_notes, release_notes_url,
                 download_url, manifest_url, sha256, sha512, size_bytes, rollout_percentage,
                 minimum_supported_version, mandatory, status, published_by)
             VALUES ($1, $2, $3, 0, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16,
                     $17, $18, $19, $20, $21, $22)",
        )
        .bind(id)
        .bind(&uuid)
        .bind(tenant_id)
        .bind(target_id)
        .bind(app_id)
        .bind(platform)
        .bind(architecture)
        .bind(request.version.trim())
        .bind(version_code.as_deref())
        .bind(channel)
        .bind(&release_notes)
        .bind(&release_notes_url)
        .bind(&download_url)
        .bind(&manifest_url)
        .bind(&sha256)
        .bind(&sha512)
        .bind(size_bytes)
        .bind(rollout_percentage)
        .bind(&minimum_supported_version)
        .bind(mandatory)
        .bind(status)
        .bind(operator_id)
        .execute(&mut *tx)
        .await
        .map_err(|error| store_error("insert update release", error))?;
        // Mirror the publication onto the target so the console reads current
        // state without replaying history, and stamp the publication time.
        sqlx::query(
            "UPDATE deploy_app_update_target
             SET current_version = $2,
                 version_code = COALESCE($3, version_code),
                 download_url = $4,
                 manifest_url = CASE WHEN $5 = '' THEN manifest_url ELSE $5 END,
                 sha256 = $6,
                 sha512 = $7,
                 size_bytes = COALESCE($8, size_bytes),
                 rollout_percentage = $9,
                 minimum_supported_version = $10,
                 force_update = $11,
                 release_notes_url = CASE WHEN $12 = '' THEN release_notes_url ELSE $12 END,
                 published_at = NOW(),
                 updated_by = $13,
                 updated_at = NOW(),
                 version = version + 1
             WHERE id = $1",
        )
        .bind(target_id)
        .bind(request.version.trim())
        .bind(version_code.as_deref())
        .bind(&download_url)
        .bind(&manifest_url)
        .bind(&sha256)
        .bind(&sha512)
        .bind(size_bytes)
        .bind(rollout_percentage)
        .bind(&minimum_supported_version)
        .bind(mandatory)
        .bind(&release_notes_url)
        .bind(operator_id)
        .execute(&mut *tx)
        .await
        .map_err(|error| store_error("mirror update release onto target", error))?;
        tx.commit()
            .await
            .map_err(|error| store_error("commit publish update release", error))?;
        let row = sqlx::query(AssertSqlSafe(format!(
            "SELECT {RELEASE_SELECT} FROM deploy_app_update_release r
                          WHERE r.uuid = $1"
        )))
        .bind(&uuid)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| store_error("read published update release", error))?;
        map_release(&row).map_err(|error| store_error("map update release", error))
    }

    /// Marks an earlier release rolled back and republishes it as current.
    pub(crate) async fn rollback_update_release_repo(
        &self,
        tenant_id: i64,
        operator_id: Option<i64>,
        app_id: i64,
        platform: &str,
        architecture: &str,
        version: &str,
        request: &RollbackUpdateReleaseRequest,
    ) -> DeployServiceResult<UpdateReleaseDto> {
        let target_id = self
            .update_target_internal_id(tenant_id, app_id, platform, architecture)
            .await?;
        let row = sqlx::query(AssertSqlSafe(format!(
            "SELECT {RELEASE_SELECT}, r.version AS rollback_version FROM deploy_app_update_release r
                          WHERE r.target_id = $1 AND r.version = $2
             ORDER BY r.published_at DESC, r.id DESC
             LIMIT 1"
        )))
        .bind(target_id)
        .bind(version.trim())
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| store_error("read update release for rollback", error))?;
        let Some(source) = row else {
            return Err(DeployServiceError::not_found(
                "no release with that version is recorded for this target",
            ));
        };
        let source =
            map_release(&source).map_err(|error| store_error("map rollback source", error))?;
        // Withdraw whatever is current, then republish the earlier facts through
        // the same append path so history stays a straight ledger.
        sqlx::query(
            "UPDATE deploy_app_update_release SET status = 'rolled_back'
             WHERE target_id = $1 AND channel_key = $2 AND status = 'published'",
        )
        .bind(target_id)
        .bind(&source.channel)
        .execute(&self.pool)
        .await
        .map_err(|error| store_error("withdraw current update release", error))?;
        let publish = PublishUpdateReleaseRequest {
            version: source.version.clone(),
            version_code: source.version_code.clone(),
            channel: Some(source.channel.clone()),
            release_notes: Some(
                request
                    .release_notes
                    .clone()
                    .unwrap_or_else(|| format!("Rolled back to {}", source.version)),
            ),
            release_notes_url: Some(source.release_notes_url.clone()),
            download_url: Some(source.download_url.clone()),
            manifest_url: Some(source.manifest_url.clone()),
            sha256: Some(source.sha256.clone()),
            sha512: Some(source.sha512.clone()),
            size_bytes: source.size_bytes.clone(),
            rollout_percentage: Some(source.rollout_percentage),
            minimum_supported_version: Some(source.minimum_supported_version.clone()),
            mandatory: Some(source.mandatory),
        };
        self.publish_update_release_repo(
            tenant_id,
            operator_id,
            app_id,
            platform,
            architecture,
            &source.channel,
            &publish,
            "published",
            Some(source.manifest_url.clone()),
        )
        .await
    }

    /// Changes rollout percentage or state without publishing a version.
    pub(crate) async fn update_update_rollout_repo(
        &self,
        tenant_id: i64,
        operator_id: Option<i64>,
        app_id: i64,
        platform: &str,
        architecture: &str,
        request: &UpdateRolloutRequest,
    ) -> DeployServiceResult<UpdateTargetDto> {
        let target_id = self
            .update_target_internal_id(tenant_id, app_id, platform, architecture)
            .await?;
        sqlx::query(
            "UPDATE deploy_app_update_target
             SET rollout_percentage = COALESCE($2, rollout_percentage),
                 rollout_state = COALESCE($3, rollout_state),
                 updated_by = $4,
                 updated_at = NOW(),
                 version = version + 1
             WHERE id = $1",
        )
        .bind(target_id)
        .bind(request.rollout_percentage)
        .bind(request.state.as_deref())
        .bind(operator_id)
        .execute(&self.pool)
        .await
        .map_err(|error| store_error("update update rollout", error))?;
        self.update_target_row(target_id).await
    }

    /// Counts the live targets of one application per platform, and the ones
    /// that actually publish, so the console can show coverage gaps.
    pub(crate) async fn update_target_counts_repo(
        &self,
        tenant_id: Option<i64>,
        app_id: i64,
    ) -> DeployServiceResult<Vec<(String, i64, i64, i64)>> {
        let rows: Vec<PgRow> = sqlx::query(
            "SELECT t.platform,
                    COUNT(*) AS target_count,
                    COUNT(*) FILTER (WHERE t.current_version <> '') AS published_count,
                    COUNT(*) FILTER (WHERE t.supported) AS supported_count
             FROM deploy_app_update_target t
             WHERE t.app_id = $1
               AND t.deleted_at IS NULL
               AND ($2 = 0 OR t.tenant_id = $2)
             GROUP BY t.platform
             ORDER BY t.platform",
        )
        .bind(app_id)
        .bind(tenant_id.unwrap_or(0))
        .fetch_all(&self.pool)
        .await
        .map_err(|error| store_error("count update targets", error))?;
        rows.iter()
            .map(|row| {
                Ok((
                    row.try_get::<String, _>("platform")
                        .map_err(|error| store_error("read update platform", error))?,
                    row.try_get::<i64, _>("target_count")
                        .map_err(|error| store_error("read update target count", error))?,
                    row.try_get::<i64, _>("published_count")
                        .map_err(|error| store_error("read published count", error))?,
                    row.try_get::<i64, _>("supported_count")
                        .map_err(|error| store_error("read supported count", error))?,
                ))
            })
            .collect()
    }

    /// Resolves the update target an anonymous client asks for.
    ///
    /// The public key is `(product_key, platform, architecture)`. A product key
    /// is only unambiguous when one tenant claims it, so a duplicate is refused
    /// as ambiguous rather than serving one tenant's target to another tenant's
    /// client. Targets that were never published are still returned: a client
    /// must learn "not supported / nothing published" instead of a bare 404 it
    /// cannot tell from an outage.
    pub(crate) async fn public_update_target_repo(
        &self,
        product_key: &str,
        platform: &str,
        architecture: &str,
    ) -> DeployServiceResult<PublishedUpdateTargetRecord> {
        let rows = sqlx::query(AssertSqlSafe(format!(
            "SELECT {TARGET_SELECT}, c.product_key AS catalog_product_key
             FROM deploy_app_update_target t
             JOIN deploy_app a ON a.id = t.app_id
             JOIN deploy_download_catalog c ON c.app_id = t.app_id
                  AND c.status = $4 AND c.deleted_at IS NULL
             WHERE c.product_key = $1 AND t.platform = $2 AND t.architecture = $3
               AND t.deleted_at IS NULL
             ORDER BY c.id"
        )))
        .bind(product_key)
        .bind(platform)
        .bind(architecture)
        .bind(sdkwork_deploy_contract::DOWNLOAD_CATALOG_STATUS_PUBLISHED)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| store_error("resolve public update target", error))?;
        let mut matching = Vec::new();
        for row in rows.iter() {
            let product_key: String = row
                .try_get("catalog_product_key")
                .map_err(|error| store_error("read update product key", error))?;
            let target =
                map_target(row).map_err(|error| store_error("map update target", error))?;
            matching.push((product_key, target));
        }
        if matching.len() > 1 {
            return Err(DeployServiceError::conflict(
                "more than one tenant publishes this product key; update targets are ambiguous",
            ));
        }
        let Some((product_key, target)) = matching.pop() else {
            return Err(DeployServiceError::not_found(
                "no published update target for this product, platform and architecture",
            ));
        };
        let revision = format!("{}:{}", target.app_id, target.version);
        Ok(PublishedUpdateTargetRecord {
            target,
            product_key,
            revision,
        })
    }
}
