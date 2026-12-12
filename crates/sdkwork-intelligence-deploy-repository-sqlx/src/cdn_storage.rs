//! CDN subdomain mappings, CDN pull-run ledger, and per-application storage
//! snapshots (REQ-2026-0003, TECH-app-resource-usage-metering §§3–4).

use sdkwork_deploy_contract::{
    AppStorageSnapshotPage, AppStorageSnapshotResponse, CdnDomainPage, CdnDomainResponse,
    CreateCdnDomainRequest, DeployServiceError, DeployServiceResult, UpdateCdnDomainRequest,
};
use sdkwork_intelligence_deploy_service::repository::{
    CdnUsagePullRunRecord, RecordCdnUsagePullRunCommand, UpsertAppStorageSnapshotCommand,
};
use sqlx::{postgres::PgRow, Row};

use crate::support::{
    datetime_from_row, is_unique_violation, new_uuid, next_id, now_rfc3339, optional_datetime,
    pagination, store_error,
};
use crate::DeployRepository;

/// Attribution resolved for one ingested usage fact. Binding UUID wins, then
/// the CDN mapping by hostname, then the origin binding by hostname, then the
/// app UUID (TECH §4 resolution order).
#[derive(Clone, Debug, Default)]
pub(super) struct ResolvedUsageAttribution {
    pub tenant_id: i64,
    /// Server-resolved owning organization (`deploy_app`/`deploy_cdn_domain`/
    /// `deploy_app_binding.organization_id`); `None` only on the unmanaged
    /// fallback path, where the submitted organization still stands. This is
    /// what makes per-organization billing trustworthy: a pull worker cannot
    /// attribute traffic to another organization by submitting its id.
    pub organization_id: Option<i64>,
    pub app_id: Option<i64>,
    pub app_uuid: Option<String>,
    pub binding_id: Option<i64>,
    pub hostname_ascii: Option<String>,
    pub cdn_domain_id: Option<i64>,
    pub cdn_provider: Option<String>,
    pub provider_account_id: Option<String>,
}

const CDN_DOMAIN_SELECT: &str = "SELECT d.uuid, d.tenant_id, d.organization_id, a.uuid AS app_uuid,
        b.uuid AS binding_uuid, d.hostname_ascii, d.cdn_provider,
        d.provider_account_id, d.provider_domain_ref, d.cname_target,
        d.environment, d.status, d.verified_at, d.last_sync_at,
        d.created_at, d.updated_at, d.version
     FROM deploy_cdn_domain d
     JOIN deploy_app a ON a.id = d.app_id
     LEFT JOIN deploy_app_binding b ON b.id = d.binding_id";

const STORAGE_SNAPSHOT_SELECT: &str = "SELECT s.uuid, a.uuid AS app_uuid, s.environment,
        s.snapshot_date, s.drive_space_id, s.provider_resource_uuid,
        s.storage_scope, s.used_bytes, s.object_count, s.file_count, s.source,
        s.source_revision, s.captured_at, s.created_at, s.updated_at, s.version
     FROM deploy_app_storage_snapshot s
     JOIN deploy_app a ON a.id = s.app_id";

impl DeployRepository {
    pub(super) async fn create_cdn_domain_repo(
        &self,
        tenant_id: i64,
        actor_id: Option<i64>,
        app_id: &str,
        request: &CreateCdnDomainRequest,
    ) -> DeployServiceResult<CdnDomainResponse> {
        let app_internal_id =
            crate::support::resolve_app_internal_id(&self.pool, tenant_id, app_id).await?;
        let organization_id: i64 = sqlx::query_scalar(
            "SELECT organization_id FROM deploy_app WHERE id = $1 AND tenant_id = $2",
        )
        .bind(app_internal_id)
        .bind(tenant_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| store_error("read deploy_app organization", error))?;
        let binding_internal_id = match request.binding_id.as_deref() {
            Some(binding_uuid) if !binding_uuid.trim().is_empty() => Some(
                self.resolve_binding_internal_id(tenant_id, app_internal_id, binding_uuid)
                    .await?,
            ),
            _ => None,
        };
        let domain_id = next_id(self.id_generator())?;
        let domain_uuid = new_uuid();
        let now = now_rfc3339();
        let actor = actor_id.unwrap_or(0);
        let environment = request
            .environment
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or("production");
        sqlx::query(
            "INSERT INTO deploy_cdn_domain
                (id, uuid, tenant_id, organization_id, app_id, binding_id, hostname_ascii,
                 cdn_provider, provider_account_id, provider_domain_ref, cname_target,
                 environment, status, created_by, updated_by, created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, 'PENDING', $13, $13,
                     CAST($14 AS TIMESTAMPTZ), CAST($14 AS TIMESTAMPTZ))",
        )
        .bind(domain_id)
        .bind(&domain_uuid)
        .bind(tenant_id)
        .bind(organization_id)
        .bind(app_internal_id)
        .bind(binding_internal_id)
        .bind(&request.hostname)
        .bind(&request.cdn_provider)
        .bind(&request.provider_account_id)
        .bind(request.provider_domain_ref.as_deref().map(str::trim))
        .bind(request.cname_target.as_deref().map(str::trim))
        .bind(environment)
        .bind(actor)
        .bind(&now)
        .execute(&self.pool)
        .await
        .map_err(|error| {
            if is_unique_violation(&error) {
                DeployServiceError::conflict(
                    "cdn hostname is already bound for this provider in the tenant",
                )
            } else {
                store_error("insert deploy_cdn_domain", error)
            }
        })?;
        self.retrieve_cdn_domain_internal_repo(tenant_id, app_internal_id, &domain_uuid)
            .await
    }

    pub(super) async fn list_cdn_domains_repo(
        &self,
        tenant_id: i64,
        app_id: &str,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<CdnDomainPage> {
        let app_internal_id =
            crate::support::resolve_app_internal_id(&self.pool, tenant_id, app_id).await?;
        let (page, page_size, offset) = pagination(page, page_size);
        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM deploy_cdn_domain
             WHERE tenant_id = $1 AND app_id = $2 AND deleted_at IS NULL",
        )
        .bind(tenant_id)
        .bind(app_internal_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| store_error("count deploy_cdn_domain", error))?;
        let rows = sqlx::query(sqlx::AssertSqlSafe(&*format!(
            "{CDN_DOMAIN_SELECT}
             WHERE d.tenant_id = $1 AND d.app_id = $2 AND d.deleted_at IS NULL
             ORDER BY d.updated_at DESC, d.id DESC LIMIT $3 OFFSET $4"
        )))
        .bind(tenant_id)
        .bind(app_internal_id)
        .bind(page_size)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| store_error("list deploy_cdn_domain", error))?;
        let items = rows
            .iter()
            .map(map_cdn_domain_row)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(CdnDomainPage {
            items,
            total,
            page,
            page_size,
        })
    }

    pub(super) async fn update_cdn_domain_repo(
        &self,
        tenant_id: i64,
        actor_id: Option<i64>,
        app_id: &str,
        cdn_domain_id: &str,
        request: &UpdateCdnDomainRequest,
    ) -> DeployServiceResult<CdnDomainResponse> {
        let app_internal_id =
            crate::support::resolve_app_internal_id(&self.pool, tenant_id, app_id).await?;
        let current = self
            .retrieve_cdn_domain_internal_repo(tenant_id, app_internal_id, cdn_domain_id)
            .await?;
        let now = now_rfc3339();
        let actor = actor_id.unwrap_or(0);
        let next_status = request
            .status
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or(current.status.as_str())
            .to_owned();
        let activating = next_status == "ACTIVE" && current.status != "ACTIVE";
        sqlx::query(
            "UPDATE deploy_cdn_domain
             SET status = $4,
                 provider_domain_ref = COALESCE($5, provider_domain_ref),
                 cname_target = COALESCE($6, cname_target),
                 verified_at = CASE WHEN $7 THEN COALESCE(verified_at, CAST($8 AS TIMESTAMPTZ)) ELSE verified_at END,
                 last_sync_at = CASE WHEN $4 = 'ACTIVE' THEN COALESCE(last_sync_at, CAST($8 AS TIMESTAMPTZ)) ELSE last_sync_at END,
                 updated_by = $9, updated_at = CAST($8 AS TIMESTAMPTZ), version = version + 1
             WHERE tenant_id = $1 AND app_id = $2 AND uuid = $3 AND deleted_at IS NULL",
        )
        .bind(tenant_id)
        .bind(app_internal_id)
        .bind(cdn_domain_id)
        .bind(&next_status)
        .bind(
            request
                .provider_domain_ref
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty()),
        )
        .bind(
            request
                .cname_target
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty()),
        )
        .bind(activating)
        .bind(&now)
        .bind(actor)
        .execute(&self.pool)
        .await
        .map_err(|error| store_error("update deploy_cdn_domain", error))?;
        self.retrieve_cdn_domain_internal_repo(tenant_id, app_internal_id, cdn_domain_id)
            .await
    }

    /// Resolves serving-hostname attribution for ingest: CDN mapping first
    /// (ACTIVE preferred), then the origin binding by hostname. Returns
    /// `None` when neither knows the hostname.
    pub(super) async fn resolve_hostname_attribution_repo(
        &self,
        hostname_ascii: &str,
    ) -> DeployServiceResult<Option<ResolvedUsageAttribution>> {
        let row = sqlx::query(
            "SELECT d.id AS cdn_domain_id, d.tenant_id, d.organization_id, d.app_id, d.binding_id,
                    d.cdn_provider, d.provider_account_id,
                    (SELECT a.uuid FROM deploy_app a WHERE a.id = d.app_id AND a.deleted_at IS NULL LIMIT 1) AS app_uuid
             FROM deploy_cdn_domain d
             WHERE d.hostname_ascii = $1 AND d.deleted_at IS NULL
             ORDER BY (d.status = 'ACTIVE') DESC, d.updated_at DESC, d.id DESC
             LIMIT 1",
        )
        .bind(hostname_ascii)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| store_error("resolve cdn domain by hostname", error))?;
        if let Some(row) = row {
            return Ok(Some(ResolvedUsageAttribution {
                tenant_id: row.try_get("tenant_id").map_err(|error| {
                    DeployServiceError::Internal(format!("read cdn domain tenant: {error}"))
                })?,
                organization_id: row.try_get("organization_id").ok(),
                app_id: row.try_get("app_id").ok(),
                app_uuid: row.try_get("app_uuid").ok(),
                binding_id: row.try_get("binding_id").ok(),
                hostname_ascii: Some(hostname_ascii.to_owned()),
                cdn_domain_id: row.try_get("cdn_domain_id").ok(),
                cdn_provider: row.try_get("cdn_provider").ok(),
                provider_account_id: row.try_get("provider_account_id").ok(),
            }));
        }
        let row = sqlx::query(
            "SELECT b.tenant_id, b.organization_id, b.app_id, b.id AS binding_id,
                    (SELECT a.uuid FROM deploy_app a WHERE a.id = b.app_id AND a.deleted_at IS NULL LIMIT 1) AS app_uuid
             FROM deploy_app_binding b
             WHERE b.hostname_ascii = $1 AND b.deleted_at IS NULL
             ORDER BY (b.status = 'ACTIVE') DESC, b.updated_at DESC, b.id DESC
             LIMIT 1",
        )
        .bind(hostname_ascii)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| store_error("resolve binding by hostname", error))?;
        Ok(row.map(|row| ResolvedUsageAttribution {
            tenant_id: row.try_get("tenant_id").unwrap_or(0),
            organization_id: row.try_get("organization_id").ok(),
            app_id: row.try_get("app_id").ok(),
            app_uuid: row.try_get("app_uuid").ok(),
            binding_id: row.try_get("binding_id").ok(),
            hostname_ascii: Some(hostname_ascii.to_owned()),
            cdn_domain_id: None,
            cdn_provider: None,
            provider_account_id: None,
        }))
    }

    pub(super) async fn upsert_app_storage_snapshot_repo(
        &self,
        command: &UpsertAppStorageSnapshotCommand,
    ) -> DeployServiceResult<AppStorageSnapshotResponse> {
        let app_internal_id =
            crate::support::resolve_app_internal_id(&self.pool, command.tenant_id, &command.app_id)
                .await?;
        let organization_id: i64 = sqlx::query_scalar(
            "SELECT organization_id FROM deploy_app WHERE id = $1 AND tenant_id = $2",
        )
        .bind(app_internal_id)
        .bind(command.tenant_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| store_error("read deploy_app organization", error))?;
        let snapshot_id = next_id(self.id_generator())?;
        let snapshot_uuid = new_uuid();
        let now = now_rfc3339();
        let captured_at = command.captured_at.clone().unwrap_or_else(|| now.clone());
        sqlx::query(
            "INSERT INTO deploy_app_storage_snapshot
                (id, uuid, tenant_id, organization_id, app_id, environment, snapshot_date,
                 drive_space_id, provider_resource_uuid, storage_scope, used_bytes,
                 object_count, file_count, source, source_revision, captured_at,
                 created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, CAST($7 AS DATE), $8, $9, $10, $11, $12, $13,
                     $14, $15, CAST($16 AS TIMESTAMPTZ), CAST($17 AS TIMESTAMPTZ), CAST($17 AS TIMESTAMPTZ))
             ON CONFLICT (tenant_id, app_id, environment, COALESCE(drive_space_id, ''),
                          storage_scope, snapshot_date)
             DO UPDATE SET provider_resource_uuid = EXCLUDED.provider_resource_uuid,
                           used_bytes = EXCLUDED.used_bytes,
                           object_count = EXCLUDED.object_count,
                           file_count = EXCLUDED.file_count,
                           source = EXCLUDED.source,
                           source_revision = EXCLUDED.source_revision,
                           captured_at = EXCLUDED.captured_at,
                           updated_at = NOW(),
                           version = deploy_app_storage_snapshot.version + 1
             RETURNING uuid",
        )
        .bind(snapshot_id)
        .bind(&snapshot_uuid)
        .bind(command.tenant_id)
        .bind(organization_id)
        .bind(app_internal_id)
        .bind(&command.environment)
        .bind(&command.snapshot_date)
        .bind(command.drive_space_id.as_deref().map(str::trim))
        .bind(command.provider_resource_uuid.as_deref().map(str::trim))
        .bind(&command.storage_scope)
        .bind(command.used_bytes)
        .bind(command.object_count)
        .bind(command.file_count)
        .bind(&command.source)
        .bind(command.source_revision.as_deref())
        .bind(&captured_at)
        .bind(&now)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| store_error("upsert deploy_app_storage_snapshot", error))?;
        let row = sqlx::query(sqlx::AssertSqlSafe(&*format!(
            "{STORAGE_SNAPSHOT_SELECT}
             WHERE s.tenant_id = $1 AND s.app_id = $2 AND s.environment = $3
               AND COALESCE(s.drive_space_id, '') = COALESCE($4, '')
               AND s.storage_scope = $5 AND s.snapshot_date = CAST($6 AS DATE)"
        )))
        .bind(command.tenant_id)
        .bind(app_internal_id)
        .bind(&command.environment)
        .bind(command.drive_space_id.as_deref())
        .bind(&command.storage_scope)
        .bind(&command.snapshot_date)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| store_error("retrieve deploy_app_storage_snapshot", error))?;
        map_storage_snapshot_row(&row)
    }

    pub(super) async fn list_app_storage_snapshots_repo(
        &self,
        tenant_id: i64,
        app_id: &str,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<AppStorageSnapshotPage> {
        let app_internal_id =
            crate::support::resolve_app_internal_id(&self.pool, tenant_id, app_id).await?;
        let (page, page_size, offset) = pagination(page, page_size);
        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM deploy_app_storage_snapshot
             WHERE tenant_id = $1 AND app_id = $2",
        )
        .bind(tenant_id)
        .bind(app_internal_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| store_error("count deploy_app_storage_snapshot", error))?;
        let rows = sqlx::query(sqlx::AssertSqlSafe(&*format!(
            "{STORAGE_SNAPSHOT_SELECT}
             WHERE s.tenant_id = $1 AND s.app_id = $2
             ORDER BY s.snapshot_date DESC, s.id DESC LIMIT $3 OFFSET $4"
        )))
        .bind(tenant_id)
        .bind(app_internal_id)
        .bind(page_size)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| store_error("list deploy_app_storage_snapshot", error))?;
        let items = rows
            .iter()
            .map(map_storage_snapshot_row)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(AppStorageSnapshotPage {
            items,
            total,
            page,
            page_size,
        })
    }

    pub(super) async fn latest_app_storage_snapshots_repo(
        &self,
        tenant_id: i64,
        app_id: &str,
    ) -> DeployServiceResult<Vec<AppStorageSnapshotResponse>> {
        let app_internal_id =
            crate::support::resolve_app_internal_id(&self.pool, tenant_id, app_id).await?;
        let rows = sqlx::query(sqlx::AssertSqlSafe(&*format!(
            "WITH latest AS (
                 SELECT DISTINCT ON (environment, COALESCE(drive_space_id, ''), storage_scope) *
                 FROM deploy_app_storage_snapshot
                 WHERE tenant_id = $1 AND app_id = $2
                 ORDER BY environment, COALESCE(drive_space_id, ''), storage_scope,
                          snapshot_date DESC, id DESC
             )
             {STORAGE_SNAPSHOT_SELECT}
             JOIN latest l ON l.id = s.id
             ORDER BY s.storage_scope, s.environment, s.drive_space_id NULLS LAST"
        )))
        .bind(tenant_id)
        .bind(app_internal_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| store_error("latest deploy_app_storage_snapshot", error))?;
        rows.iter().map(map_storage_snapshot_row).collect()
    }

    pub(super) async fn list_active_cdn_domains_repo(
        &self,
    ) -> DeployServiceResult<Vec<CdnDomainResponse>> {
        let rows = sqlx::query(sqlx::AssertSqlSafe(&*format!(
            "{CDN_DOMAIN_SELECT}
             WHERE d.status = 'ACTIVE' AND d.deleted_at IS NULL
             ORDER BY d.tenant_id, d.app_id, d.hostname_ascii, d.id"
        )))
        .fetch_all(&self.pool)
        .await
        .map_err(|error| store_error("list active deploy_cdn_domain", error))?;
        rows.iter().map(map_cdn_domain_row).collect()
    }

    pub(super) async fn retrieve_cdn_domain_by_uuid_repo(
        &self,
        cdn_domain_uuid: &str,
    ) -> DeployServiceResult<Option<CdnDomainResponse>> {
        let row = sqlx::query(sqlx::AssertSqlSafe(&*format!(
            "{CDN_DOMAIN_SELECT}
             WHERE d.uuid = $1 AND d.deleted_at IS NULL"
        )))
        .bind(cdn_domain_uuid)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| store_error("retrieve deploy_cdn_domain by uuid", error))?;
        row.map(|row| map_cdn_domain_row(&row)).transpose()
    }

    pub(super) async fn record_cdn_usage_pull_run_repo(
        &self,
        command: &RecordCdnUsagePullRunCommand,
    ) -> DeployServiceResult<CdnUsagePullRunRecord> {
        let row = sqlx::query(
            "SELECT id, cdn_provider, provider_account_id, organization_id
             FROM deploy_cdn_domain
             WHERE tenant_id = $1 AND uuid = $2 AND deleted_at IS NULL",
        )
        .bind(command.tenant_id)
        .bind(&command.cdn_domain_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| store_error("resolve deploy_cdn_domain for pull run", error))?;
        let Some(row) = row else {
            return Err(DeployServiceError::not_found("cdn domain not found"));
        };
        let cdn_domain_internal_id: i64 = row.try_get("id").map_err(|error| {
            DeployServiceError::Internal(format!("read cdn domain id: {error}"))
        })?;
        let cdn_provider: String = row.try_get("cdn_provider").unwrap_or_default();
        let provider_account_id: String = row.try_get("provider_account_id").unwrap_or_default();
        let organization_id: i64 = row.try_get("organization_id").unwrap_or(0);
        let run_id = next_id(self.id_generator())?;
        let run_uuid = new_uuid();
        let now = now_rfc3339();
        let completed_at = if command.pull_status == "PENDING" {
            None
        } else {
            Some(now.clone())
        };
        sqlx::query(
            "INSERT INTO deploy_cdn_usage_pull_run
                (id, uuid, tenant_id, organization_id, cdn_domain_id, cdn_provider,
                 provider_account_id, window_start, window_end, pull_status,
                 facts_ingested, facts_duplicated, facts_rejected, provider_request_ref,
                 error_code, error_message, attempted_at, completed_at, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, CAST($8 AS TIMESTAMPTZ), CAST($9 AS TIMESTAMPTZ),
                     $10, $11, $12, $13, $14, $15, $16, CAST($17 AS TIMESTAMPTZ),
                     CAST($18 AS TIMESTAMPTZ), CAST($17 AS TIMESTAMPTZ))",
        )
        .bind(run_id)
        .bind(&run_uuid)
        .bind(command.tenant_id)
        .bind(organization_id)
        .bind(cdn_domain_internal_id)
        .bind(&cdn_provider)
        .bind(&provider_account_id)
        .bind(&command.window_start)
        .bind(&command.window_end)
        .bind(&command.pull_status)
        .bind(command.facts_ingested)
        .bind(command.facts_duplicated)
        .bind(command.facts_rejected)
        .bind(command.provider_request_ref.as_deref())
        .bind(command.error_code.as_deref())
        .bind(command.error_message.as_deref())
        .bind(&now)
        .bind(completed_at.as_deref())
        .execute(&self.pool)
        .await
        .map_err(|error| store_error("insert deploy_cdn_usage_pull_run", error))?;
        // Best-effort freshness stamp: pull coverage is ledgered above even if
        // this marker fails to land.
        let _ = sqlx::query(
            "UPDATE deploy_cdn_domain SET last_sync_at = CAST($3 AS TIMESTAMPTZ)
             WHERE id = $1 AND tenant_id = $2",
        )
        .bind(cdn_domain_internal_id)
        .bind(command.tenant_id)
        .bind(&now)
        .execute(&self.pool)
        .await;
        Ok(CdnUsagePullRunRecord {
            id: run_uuid,
            cdn_domain_id: command.cdn_domain_id.clone(),
            cdn_provider,
            provider_account_id,
            window_start: command.window_start.clone(),
            window_end: command.window_end.clone(),
            pull_status: command.pull_status.clone(),
            facts_ingested: command.facts_ingested,
            facts_duplicated: command.facts_duplicated,
            facts_rejected: command.facts_rejected,
            attempted_at: now,
            completed_at,
        })
    }

    async fn resolve_binding_internal_id(
        &self,
        tenant_id: i64,
        app_internal_id: i64,
        binding_uuid: &str,
    ) -> DeployServiceResult<i64> {
        let id: Option<i64> = sqlx::query_scalar(
            "SELECT id FROM deploy_app_binding
             WHERE tenant_id = $1 AND app_id = $2 AND uuid = $3 AND deleted_at IS NULL",
        )
        .bind(tenant_id)
        .bind(app_internal_id)
        .bind(binding_uuid.trim())
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| store_error("resolve deploy_app_binding", error))?;
        id.ok_or_else(|| DeployServiceError::not_found("app binding not found"))
    }

    async fn retrieve_cdn_domain_internal_repo(
        &self,
        tenant_id: i64,
        app_internal_id: i64,
        cdn_domain_uuid: &str,
    ) -> DeployServiceResult<CdnDomainResponse> {
        let row = sqlx::query(sqlx::AssertSqlSafe(&*format!(
            "{CDN_DOMAIN_SELECT}
             WHERE d.tenant_id = $1 AND d.app_id = $2 AND d.uuid = $3
               AND d.deleted_at IS NULL"
        )))
        .bind(tenant_id)
        .bind(app_internal_id)
        .bind(cdn_domain_uuid)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| store_error("retrieve deploy_cdn_domain", error))?;
        let Some(row) = row else {
            return Err(DeployServiceError::not_found("cdn domain not found"));
        };
        map_cdn_domain_row(&row)
    }
}

fn map_cdn_domain_row(row: &PgRow) -> DeployServiceResult<CdnDomainResponse> {
    Ok(CdnDomainResponse {
        id: row.try_get("uuid").map_err(|error| {
            DeployServiceError::Internal(format!("read cdn domain uuid: {error}"))
        })?,
        tenant_id: row.try_get("tenant_id").unwrap_or(0),
        app_id: row.try_get("app_uuid").unwrap_or_default(),
        binding_id: row.try_get("binding_uuid").ok(),
        hostname: row.try_get("hostname_ascii").unwrap_or_default(),
        cdn_provider: row.try_get("cdn_provider").unwrap_or_default(),
        provider_account_id: row.try_get("provider_account_id").unwrap_or_default(),
        provider_domain_ref: row.try_get("provider_domain_ref").ok(),
        cname_target: row.try_get("cname_target").ok(),
        environment: row.try_get("environment").unwrap_or_default(),
        status: row.try_get("status").unwrap_or_default(),
        verified_at: optional_datetime(row, "verified_at")?,
        last_sync_at: optional_datetime(row, "last_sync_at")?,
        created_at: datetime_from_row(row, "created_at").map_err(|error| {
            DeployServiceError::Internal(format!("read cdn domain created_at: {error}"))
        })?,
        updated_at: datetime_from_row(row, "updated_at").map_err(|error| {
            DeployServiceError::Internal(format!("read cdn domain updated_at: {error}"))
        })?,
        version: row
            .try_get::<i64, _>("version")
            .map(|value| value.to_string())
            .unwrap_or_default(),
    })
}

fn map_storage_snapshot_row(row: &PgRow) -> DeployServiceResult<AppStorageSnapshotResponse> {
    Ok(AppStorageSnapshotResponse {
        id: row.try_get("uuid").map_err(|error| {
            DeployServiceError::Internal(format!("read storage snapshot uuid: {error}"))
        })?,
        app_id: row.try_get("app_uuid").unwrap_or_default(),
        environment: row.try_get("environment").unwrap_or_default(),
        snapshot_date: row
            .try_get::<chrono::NaiveDate, _>("snapshot_date")
            .map(|value| value.format("%Y-%m-%d").to_string())
            .unwrap_or_default(),
        drive_space_id: row.try_get("drive_space_id").ok(),
        provider_resource_uuid: row.try_get("provider_resource_uuid").ok(),
        storage_scope: row.try_get("storage_scope").unwrap_or_default(),
        used_bytes: row.try_get("used_bytes").unwrap_or(0),
        object_count: row.try_get("object_count").unwrap_or(0),
        file_count: row.try_get("file_count").unwrap_or(0),
        source: row.try_get("source").unwrap_or_default(),
        source_revision: row.try_get("source_revision").ok(),
        captured_at: datetime_from_row(row, "captured_at").map_err(|error| {
            DeployServiceError::Internal(format!("read snapshot captured_at: {error}"))
        })?,
        created_at: datetime_from_row(row, "created_at").map_err(|error| {
            DeployServiceError::Internal(format!("read snapshot created_at: {error}"))
        })?,
        updated_at: datetime_from_row(row, "updated_at").map_err(|error| {
            DeployServiceError::Internal(format!("read snapshot updated_at: {error}"))
        })?,
        version: row
            .try_get::<i64, _>("version")
            .map(|value| value.to_string())
            .unwrap_or_default(),
    })
}
