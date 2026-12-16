use sdkwork_deploy_contract::{
    CreateDomainHostnameRequest, CreateDomainZoneRequest, DeployServiceError, DeployServiceResult,
    DomainHostnamePage, DomainHostnameResponse, DomainZoneFiling, DomainZonePage,
    DomainZonePoliceFiling, DomainZoneResponse, ListDomainZonesQuery, OwnershipReach,
    UpdateDomainHostnameRequest, UpdateDomainZoneRequest, ZoneProviderAccountFilter, ZoneScope,
};
use sdkwork_intelligence_deploy_service::{
    dns_txt_record_name, dns_txt_record_value, dns_txt_relative_name, DomainVerificationChallenge,
    VerificationCheckTarget, VerificationFileDriveRef, VerificationFileRecord,
};
use sdkwork_utils_rust::crypto::sha256_hash;
use sqlx::{postgres::PgRow, AssertSqlSafe, Row};

use crate::support::{
    datetime_from_row, new_uuid, next_id, optional_datetime_from_row, pagination, store_error,
};
use crate::DeployRepository;

const ZONE_SELECT: &str =
    "z.uuid, z.apex_hostname, z.display_name, z.dns_provider, z.provider_account_id, z.status,
     z.icp_record_number, z.icp_entity_name, z.icp_website_name, z.icp_review_date::text,
     z.police_record_number, z.police_record_url,
     z.user_id, z.updated_at, z.version,
     (SELECT COUNT(*) FROM deploy_domain d WHERE d.zone_id = z.id AND d.deleted_at IS NULL) AS hostname_count,
     (SELECT COUNT(*) FROM deploy_domain d WHERE d.zone_id = z.id AND d.verification_status = 'VERIFIED' AND d.deleted_at IS NULL) AS verified_hostname_count,
     (SELECT COUNT(DISTINCT ci.certificate_id) FROM deploy_certificate_identifier ci JOIN deploy_domain d ON d.id = ci.domain_id WHERE d.zone_id = z.id AND d.deleted_at IS NULL) AS certificate_count,
     (SELECT COUNT(*) FROM deploy_app_binding b JOIN deploy_domain d ON d.id = b.domain_id WHERE d.zone_id = z.id AND d.deleted_at IS NULL AND b.deleted_at IS NULL) AS binding_count";

const HOSTNAME_SELECT: &str =
    "d.uuid, z.uuid AS zone_uuid, z.apex_hostname, d.hostname_ascii, d.hostname_type,
     d.verification_status, d.verified_at, d.status, d.created_at, d.updated_at, d.version,
     (SELECT COUNT(DISTINCT ci.certificate_id) FROM deploy_certificate_identifier ci WHERE ci.domain_id = d.id) AS certificate_count,
     (SELECT COUNT(*) FROM deploy_app_binding b WHERE b.domain_id = d.id AND b.deleted_at IS NULL) AS binding_count";

/// The owner gate every caller-facing zone query carries.
///
/// A zone created through the console belongs to the user who created it, so a
/// caller only ever reaches the zones it owns. `user_id IS NULL` marks a zone
/// that is not user-private but tenant-level - the platform-owned
/// `app.<suffix>` inventory the deployment provisions for the whole tenant -
/// and it stays visible to every member of the tenant.
///
/// A caller with no user subject therefore reads exactly those tenant-level
/// zones and nothing else, because `user_id = NULL` is never true. That is the
/// honest answer for a service principal, and it needs no separate branch.
///
/// [`OwnershipReach::can_manage_all_ownership`] is the one thing that widens
/// this: the admin console carries `deploy.ownership.manage_all` (the platform
/// administrator's `*` grant matches it), and the inventory it presents is the
/// tenant's whole domain and certificate estate rather than one operator's
/// share of it. When that flag is set the per-user half of the predicate is
/// replaced by a literal `TRUE`; the `tenant_id` half the caller always binds is
/// untouched, so the reach it opens stops at the tenant boundary.
///
/// This gate answers "may the caller reach this row". It deliberately does not
/// answer "does this row belong on the page being asked for" - that is the
/// separate `scope` facet in `list_domain_zones_repo`, and the two stay apart
/// because the console's root-domain list wants only root domains while the
/// certificate coverage picker still needs the tenant-level platform zones.
fn zone_owner_gate(parameter: usize, owner: OwnershipReach) -> String {
    if owner.can_manage_all_ownership() {
        return "TRUE".to_owned();
    }
    format!("(z.user_id IS NULL OR z.user_id = ${parameter})")
}

/// The same gate for a predicate written directly against `deploy_dns_zone`
/// rather than through the `z` alias.
fn zone_row_owner_gate(parameter: usize, owner: OwnershipReach) -> String {
    if owner.can_manage_all_ownership() {
        return "TRUE".to_owned();
    }
    format!("(user_id IS NULL OR user_id = ${parameter})")
}

/// Maps one `deploy_dns_zone_verification_file` row to the service record.
fn verification_file_from_row(row: &PgRow) -> DeployServiceResult<VerificationFileRecord> {
    let text = |column: &str| -> DeployServiceResult<String> {
        row.try_get(column)
            .map_err(|error| DeployServiceError::Internal(format!("map {column}: {error}")))
    };
    // The Drive reference is absent for rows written before Drive storage
    // existed, and for a write that fell back to the inline copy. Its presence
    // is what tells the control plane the bytes have a durable home.
    let drive_node_id: Option<String> = row
        .try_get("drive_node_id")
        .map_err(|error| DeployServiceError::Internal(format!("map drive_node_id: {error}")))?;
    let drive = match drive_node_id {
        Some(node_id) => Some(VerificationFileDriveRef {
            node_id,
            space_id: row.try_get("drive_space_id").map_err(|error| {
                DeployServiceError::Internal(format!("map drive_space_id: {error}"))
            })?,
            content_sha256: row
                .try_get::<Option<String>, _>("content_sha256")
                .map_err(|error| {
                    DeployServiceError::Internal(format!("map content_sha256: {error}"))
                })?
                .unwrap_or_default(),
            content_bytes: row
                .try_get::<Option<i64>, _>("content_bytes")
                .map_err(|error| {
                    DeployServiceError::Internal(format!("map content_bytes: {error}"))
                })?
                .unwrap_or_default(),
            content_type: row
                .try_get::<Option<String>, _>("content_type")
                .map_err(|error| {
                    DeployServiceError::Internal(format!("map content_type: {error}"))
                })?
                .unwrap_or_default(),
        }),
        None => None,
    };
    Ok(VerificationFileRecord {
        id: text("uuid")?,
        hostname_id: row.try_get("hostname_uuid").map_err(|error| {
            DeployServiceError::Internal(format!("map verification hostname: {error}"))
        })?,
        platform: text("platform")?,
        file_name: text("file_name")?,
        content: text("content")?,
        drive,
        created_at: datetime_from_row(row, "created_at")
            .map_err(|error| DeployServiceError::Internal(format!("map created_at: {error}")))?,
        updated_at: datetime_from_row(row, "updated_at")
            .map_err(|error| DeployServiceError::Internal(format!("map updated_at: {error}")))?,
    })
}

impl DeployRepository {
    pub(super) async fn list_domain_zones_repo(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        query: &ListDomainZonesQuery,
    ) -> DeployServiceResult<DomainZonePage> {
        let (page, page_size, offset) = pagination(query.page, query.page_size);
        let status = query.status.as_deref().unwrap_or("");
        // The ownership level as the literal the predicate compares against.
        // Absent maps to the empty string, which the predicate reads as "both
        // levels" — that keeps every caller that never sends `scope` on the
        // answer it had before the parameter existed.
        let scope = query.scope.map(ZoneScope::as_str).unwrap_or("");
        // The pinned cloud account, resolved through the shared three-state
        // reading so this statement and the contract cannot disagree about what
        // the reserved literal means. `Unassigned` is a *restriction* rather than
        // an omission, so it binds as `NULL` against a column that is `NULL` for
        // every unpinned zone; `Any` is the omission, and an empty-string
        // parameter keeps it that way.
        let (provider_account_scoped, provider_account) = match query.provider_account_filter() {
            ZoneProviderAccountFilter::Any => ("", None),
            ZoneProviderAccountFilter::Unassigned => ("1", None),
            ZoneProviderAccountFilter::Assigned(account_id) => ("1", Some(account_id)),
        };
        let provider_account = provider_account.as_deref().unwrap_or("");
        let keyword = query
            .keyword
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| format!("%{}%", value.to_ascii_lowercase()))
            .unwrap_or_default();
        // Conjunctive with the owner gate, not a replacement for it: the gate
        // decides *which rows the caller may reach*, the scope narrows that set
        // to one ownership level, and the account narrows it to one pin. A caller
        // asking for PLATFORM sees only the tenant-level zones it could already
        // reach; asking for USER sees only its own, which is what the root-domain
        // list wants. The platform inventory is `app.<suffix>`, so it is never a
        // root domain and never belongs on that list.
        //
        // `IS NOT DISTINCT FROM` rather than `=` on the account: it is the form
        // that reads the same for `NULL` (the unassigned arm) as for a value, so
        // the two arms share one predicate instead of an `=` that would silently
        // match nothing when the parameter is `NULL`.
        let predicate = format!(
            "z.tenant_id = $1 AND {} AND z.deleted_at IS NULL
            AND ($3 = '' OR z.status = $3)
            AND ($4 = '' OR LOWER(z.apex_hostname) LIKE $4 OR LOWER(COALESCE(z.display_name, '')) LIKE $4)
            AND ($5 = '' OR ($5 = 'USER' AND z.user_id IS NOT NULL)
                        OR ($5 = 'PLATFORM' AND z.user_id IS NULL))
            AND ($6 = '' OR (z.provider_account_id IS NOT DISTINCT FROM NULLIF($7, '')))",
            zone_owner_gate(2, owner)
        );
        let total: i64 = sqlx::query_scalar(AssertSqlSafe(format!(
            "SELECT COUNT(*) FROM deploy_dns_zone z WHERE {predicate}"
        )))
        .bind(tenant_id)
        .bind(owner.actor_id())
        .bind(status)
        .bind(&keyword)
        .bind(scope)
        .bind(provider_account_scoped)
        .bind(provider_account)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| store_error("count deploy_dns_zone", error))?;
        let rows = sqlx::query(AssertSqlSafe(format!(
            "SELECT {ZONE_SELECT} FROM deploy_dns_zone z WHERE {predicate}
             ORDER BY (z.user_id IS NULL) ASC, z.updated_at DESC, z.id DESC LIMIT $8 OFFSET $9"
        )))
        .bind(tenant_id)
        .bind(owner.actor_id())
        .bind(status)
        .bind(keyword)
        .bind(scope)
        .bind(provider_account_scoped)
        .bind(provider_account)
        .bind(page_size)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| store_error("list deploy_dns_zone", error))?;
        let items = rows
            .iter()
            .map(map_zone_row)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| {
                DeployServiceError::Internal(format!("map deploy_dns_zone: {error}"))
            })?;
        Ok(DomainZonePage {
            items,
            total,
            page,
            page_size,
        })
    }

    pub(super) async fn create_domain_zone_repo(
        &self,
        tenant_id: i64,
        organization_id: Option<i64>,
        actor_id: Option<i64>,
        request: &CreateDomainZoneRequest,
    ) -> DeployServiceResult<DomainZoneResponse> {
        let apex = request.apex_hostname.as_str();
        // A zone is one namespace, and the three probes below are the three
        // ways a second zone could claim part of an existing one. All three are
        // global, matching the global unique indexes they guard
        // (`uk_deploy_dns_zone_active_apex` and
        // `uk_deploy_domain_active_hostname`): another tenant's apex is not free
        // either, and answering "free" for it would die later as a masked
        // unique violation instead of a diagnosable conflict.
        //
        // 1. The apex is already a zone: the exact same namespace twice.
        // 2. The apex is already a hostname: the name is owned somewhere below,
        //    and every zone apex carries its own `deploy_domain` row (the create
        //    path below writes it), so the insert would violate the hostname
        //    index rather than refuse in words the operator can act on.
        // 3. The apex is nested inside an existing zone: a zone carved out of
        //    another zone's namespace. Refused, because the enclosing zone owns
        //    that namespace and the platform must never mint `VERIFIED` names
        //    inside a domain an operator controls.
        //
        // The reverse containment - the new apex *containing* existing zones -
        // is deliberately allowed, and it is the case this surface exists for:
        // the deployment pre-provisions `app.<suffix>` for every publishing
        // suffix, so the tenant that owns the registrable `<suffix>` must still
        // be able to register it. Nothing becomes ambiguous, because a hostname
        // resolves to its zone through its own `deploy_domain` row
        // (`retrieve_dns_challenge_zone_repo`) and never by suffix matching: the
        // platform zone keeps every name declared beneath it, and the new zone
        // owns only the names declared beneath the new apex.
        let probes: (bool, bool, Option<String>) = sqlx::query_as(
            "SELECT
                EXISTS (SELECT 1 FROM deploy_dns_zone
                        WHERE deleted_at IS NULL AND apex_hostname = $1),
                EXISTS (SELECT 1 FROM deploy_domain
                        WHERE deleted_at IS NULL AND hostname_ascii = $1),
                (SELECT apex_hostname FROM deploy_dns_zone
                  WHERE deleted_at IS NULL AND $1 LIKE '%.' || apex_hostname
                  ORDER BY LENGTH(apex_hostname) DESC
                  LIMIT 1)",
        )
        .bind(apex)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| store_error("check deploy_dns_zone conflicts", error))?;
        let (apex_taken, hostname_taken, enclosing_apex) = probes;
        if apex_taken {
            return Err(DeployServiceError::conflict(format!(
                "domain zone {apex} already exists"
            )));
        }
        if hostname_taken {
            return Err(DeployServiceError::conflict(format!(
                "apex hostname {apex} is already registered as a hostname"
            )));
        }
        if let Some(enclosing) = enclosing_apex {
            return Err(DeployServiceError::conflict(format!(
                "domain zone {apex} is nested inside the existing domain zone {enclosing}"
            )));
        }
        let zone_id = next_id(self.id_generator())?;
        let zone_uuid = new_uuid();
        let hostname_id = next_id(self.id_generator())?;
        let hostname_uuid = new_uuid();
        let organization_id = organization_id.unwrap_or_default();
        let mut transaction = self
            .pool
            .begin()
            .await
            .map_err(|error| store_error("begin create deploy_dns_zone", error))?;
        sqlx::query(
            "INSERT INTO deploy_dns_zone (
                id, uuid, tenant_id, organization_id, apex_hostname, display_name, dns_provider,
                provider_zone_ref, provider_account_id, status, user_id, created_by, updated_by
             ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, 'ACTIVE', $10, $11, $11)",
        )
        .bind(zone_id)
        .bind(&zone_uuid)
        .bind(tenant_id)
        .bind(organization_id)
        .bind(&request.apex_hostname)
        .bind(request.display_name.as_deref())
        .bind(request.dns_provider.as_deref())
        .bind(request.provider_zone_ref.as_deref())
        .bind(request.provider_account_id.as_deref())
        // The creator is the owner: this row is the caller's own domain from
        // here on, and `created_by` stays the audit half of the same fact.
        .bind(actor_id)
        .bind(actor_id)
        .execute(&mut *transaction)
        .await
        .map_err(|error| store_error("insert deploy_dns_zone", error))?;
        sqlx::query(
            "INSERT INTO deploy_domain (
                id, uuid, tenant_id, organization_id, zone_id, hostname_ascii, hostname_type,
                verification_status, status, created_by, updated_by
             ) VALUES ($1, $2, $3, $4, $5, $6, 'EXACT', 'PENDING', 'ACTIVE', $7, $7)",
        )
        .bind(hostname_id)
        .bind(hostname_uuid)
        .bind(tenant_id)
        .bind(organization_id)
        .bind(zone_id)
        .bind(&request.apex_hostname)
        .bind(actor_id)
        .execute(&mut *transaction)
        .await
        .map_err(|error| store_error("insert apex deploy_domain", error))?;
        transaction
            .commit()
            .await
            .map_err(|error| store_error("commit create deploy_dns_zone", error))?;
        // Returned as the owner sees it, so a zone the caller cannot reach is
        // never echoed back from the create path either. The creator's own reach
        // is enough here: the row just written is theirs.
        self.retrieve_domain_zone_repo(
            tenant_id,
            OwnershipReach::new(actor_id, None, false),
            &zone_uuid,
        )
        .await
    }

    pub(super) async fn retrieve_domain_zone_repo(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
    ) -> DeployServiceResult<DomainZoneResponse> {
        let row = sqlx::query(AssertSqlSafe(format!(
            "SELECT {ZONE_SELECT} FROM deploy_dns_zone z
             WHERE z.tenant_id = $1 AND z.uuid = $2 AND {} AND z.deleted_at IS NULL",
            zone_owner_gate(3, owner)
        )))
        .bind(tenant_id)
        .bind(zone_id)
        .bind(owner.actor_id())
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| store_error("retrieve deploy_dns_zone", error))?;
        row.as_ref()
            .map(map_zone_row)
            .transpose()
            .map_err(|error| DeployServiceError::Internal(format!("map deploy_dns_zone: {error}")))?
            .ok_or_else(|| DeployServiceError::not_found("domain zone not found"))
    }

    /// `owner.actor_id()` is both the audit actor and the owner this write must belong
    /// to: the service resolves it from the caller's own session, so a zone the
    /// caller does not own never matches and answers `not found`.
    pub(super) async fn update_domain_zone_repo(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        request: &UpdateDomainZoneRequest,
    ) -> DeployServiceResult<DomainZoneResponse> {
        // "Leave the pin alone" and "unpin it" are different requests, and
        // `COALESCE` cannot express the second: it treats NULL as "keep". A
        // deliberate empty string therefore arrives as its own flag and writes
        // NULL, while an omitted field keeps whatever is pinned.
        let clear_provider_account = matches!(
            request.provider_account_id.as_deref(),
            Some(value) if value.trim().is_empty()
        );
        let provider_account_id = request
            .provider_account_id
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty());
        // The outer Option is the PATCH three-state flag. A null filing and an
        // empty normalized filing both replace the whole object with NULLs.
        let replace_filing = request.filing.is_some();
        let filing = match &request.filing {
            Some(Some(filing)) => filing,
            _ => &sdkwork_deploy_contract::DomainZoneFiling::default(),
        };
        let filing_record_number = filing.record_number.as_deref();
        let filing_entity_name = filing.entity_name.as_deref();
        let filing_website_name = filing.website_name.as_deref();
        let filing_review_date = filing.review_date.as_deref();
        // Police filing uses the same whole-object replacement semantics, but an
        // independent flag so changing one filing never overwrites the other.
        let replace_police_filing = request.police_filing.is_some();
        let police_filing = match &request.police_filing {
            Some(Some(filing)) => filing,
            _ => &DomainZonePoliceFiling::default(),
        };
        let police_record_number = police_filing.record_number.as_deref();
        let police_record_url = police_filing.record_url.as_deref();
        let result = sqlx::query(AssertSqlSafe(format!(
            "UPDATE deploy_dns_zone SET
                display_name = COALESCE($3, display_name), dns_provider = COALESCE($4, dns_provider),
                provider_zone_ref = COALESCE($5, provider_zone_ref), status = COALESCE($6, status),
                provider_account_id = CASE WHEN $8 THEN NULL
                    ELSE COALESCE($9, provider_account_id) END,
                icp_record_number = CASE WHEN $10 THEN $11 ELSE icp_record_number END,
                icp_entity_name = CASE WHEN $10 THEN $12 ELSE icp_entity_name END,
                icp_website_name = CASE WHEN $10 THEN $13 ELSE icp_website_name END,
                icp_review_date = CASE WHEN $10 THEN $14::date ELSE icp_review_date END,
                police_record_number = CASE WHEN $15 THEN $16 ELSE police_record_number END,
                police_record_url = CASE WHEN $15 THEN $17 ELSE police_record_url END,
                updated_by = $7, updated_at = CURRENT_TIMESTAMP, version = version + 1
             WHERE tenant_id = $1 AND uuid = $2
               AND {} AND deleted_at IS NULL",
            zone_row_owner_gate(18, owner)
        )))
        .bind(tenant_id)
        .bind(zone_id)
        .bind(request.display_name.as_deref())
        .bind(request.dns_provider.as_deref())
        .bind(request.provider_zone_ref.as_deref())
        .bind(request.status.as_deref())
        .bind(owner.actor_id())
        .bind(clear_provider_account)
        .bind(provider_account_id)
        .bind(replace_filing)
        .bind(filing_record_number)
        .bind(filing_entity_name)
        .bind(filing_website_name)
        .bind(filing_review_date)
        .bind(replace_police_filing)
        .bind(police_record_number)
        .bind(police_record_url)
        .bind(owner.actor_id())
        .execute(&self.pool)
        .await
        .map_err(|error| store_error("update deploy_dns_zone", error))?;
        if result.rows_affected() != 1 {
            return Err(DeployServiceError::not_found("domain zone not found"));
        }
        self.retrieve_domain_zone_repo(tenant_id, owner, zone_id)
            .await
    }

    pub(super) async fn resolve_verification_file_hostname_repo(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        explicit_id: Option<&str>,
        requested_name: Option<&str>,
    ) -> DeployServiceResult<Option<(i64, String)>> {
        let zone: i64 = sqlx::query_scalar::<_, i64>(AssertSqlSafe(format!(
            "SELECT z.id FROM deploy_dns_zone z WHERE z.tenant_id = $1 AND z.uuid = $2
             AND z.deleted_at IS NULL AND {}",
            zone_owner_gate(3, owner)
        )))
        .bind(tenant_id)
        .bind(zone_id)
        .bind(owner.actor_id())
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| store_error("resolve verification zone", e))?
        .ok_or_else(|| DeployServiceError::not_found("domain zone not found"))?;
        if let Some(id) = explicit_id.map(str::trim).filter(|id| !id.is_empty()) {
            return sqlx::query_as::<_, (i64, String)>(
                "SELECT id, hostname_ascii FROM deploy_domain WHERE zone_id = $1
                 AND uuid = $2 AND deleted_at IS NULL AND hostname_type = 'EXACT'",
            )
            .bind(zone)
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| store_error("resolve verification hostname", e))?
            .map(Some)
            .ok_or_else(|| DeployServiceError::not_found("domain hostname not found"));
        }
        let Some(requested) = requested_name
            .map(str::trim)
            .filter(|name| !name.is_empty())
        else {
            return Ok(None);
        };
        let apex: String =
            sqlx::query_scalar("SELECT apex_hostname FROM deploy_dns_zone WHERE id = $1")
                .bind(zone)
                .fetch_one(&self.pool)
                .await
                .map_err(|e| store_error("load zone apex", e))?;
        let apex = sdkwork_intelligence_deploy_service::normalize_domain_hostname(&apex)?;
        let owner_name =
            sdkwork_intelligence_deploy_service::normalize_domain_hostname(if requested == "@" {
                &apex
            } else {
                requested
            })?;
        if !owner_name.ends_with(&format!(".{apex}")) {
            return Err(DeployServiceError::validation(
                "verification hostname must remain inside the selected zone",
            ));
        }
        if owner_name == apex {
            return Ok(Some((0, apex)));
        }
        if owner_name.starts_with('*') {
            return Err(DeployServiceError::validation(
                "verification requires an exact hostname",
            ));
        }
        if let Some(found) = sqlx::query_as::<_, (i64, String)>(
            "SELECT id, hostname_ascii FROM deploy_domain WHERE zone_id = $1 AND hostname_ascii = $2
             AND hostname_type = 'EXACT' AND deleted_at IS NULL"
        ).bind(zone).bind(&owner_name).fetch_optional(&self.pool).await.map_err(|e| store_error("find existing verification hostname", e))? {
            return Ok(Some(found));
        }
        // A DNS row is sufficient authority for a host-bound file. Do not create
        // a hostname ownership claim (which has a separate TXT challenge mode).
        Ok((owner_name != apex).then_some((-1, owner_name)))
    }

    pub(super) async fn retrieve_domain_verification_target_repo(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        file_id: &str,
        issue: bool,
    ) -> DeployServiceResult<Option<VerificationCheckTarget>> {
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|error| store_error("begin file check target", error))?;
        let zone: i64 = sqlx::query_scalar::<_, i64>(AssertSqlSafe(format!(
            "SELECT z.id FROM deploy_dns_zone z WHERE z.tenant_id = $1 AND z.uuid = $2
             AND z.deleted_at IS NULL AND {}",
            zone_owner_gate(3, owner)
        )))
        .bind(tenant_id)
        .bind(zone_id)
        .bind(owner.actor_id())
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| store_error("resolve verification zone", e))?
        .ok_or_else(|| DeployServiceError::not_found("domain zone not found"))?;
        let row: Option<(
            i64,
            String,
            String,
            Option<i64>,
            Option<i64>,
            Option<String>,
            Option<String>,
        )> = sqlx::query_as(AssertSqlSafe(format!(
            "SELECT v.id, v.file_name, z.apex_hostname, d.id, v.hostname_key,
               v.hostname_ascii, d.hostname_type
                 FROM deploy_dns_zone_verification_file v JOIN deploy_dns_zone z ON z.id = v.zone_id
                 LEFT JOIN deploy_domain d ON d.id = v.hostname_id AND d.zone_id = z.id
                    AND d.tenant_id = v.tenant_id AND d.deleted_at IS NULL
                 WHERE v.zone_id = $1 AND z.uuid = $2 AND v.uuid = $3 AND v.tenant_id = $4 AND {}",
            zone_owner_gate(4, owner)
        )))
        .bind(zone)
        .bind(zone_id)
        .bind(file_id)
        .bind(tenant_id)
        .bind(owner.actor_id())
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| store_error("resolve verification target", e))?;
        let Some((_, name, apex, bound_id, bound_key, bound_name, bound_type)) = row else {
            return Ok(None);
        };
        if bound_id.is_none() && bound_key.is_some_and(|id| id > 0) {
            return Err(DeployServiceError::not_found(
                "bound verification hostname is no longer registered",
            ));
        }
        if bound_id.is_some_and(|_| bound_key != Some(0))
            && bound_type.as_deref() == Some("WILDCARD")
        {
            return Err(DeployServiceError::validation(
                "wildcard hostnames cannot carry a verification file",
            ));
        }
        let mut target = VerificationCheckTarget {
            apex_hostname: apex.clone(),
            publication_hostname: if bound_id.is_some_and(|_| bound_key == Some(0)) {
                // Legacy zone-wide rows publish on the apex, not a later hostname.
                apex.clone()
            } else {
                bound_name.unwrap_or(apex)
            },
            txt_record_name: None,
            txt_record_value: None,
            txt_expires_at: None,
        };
        // Fill apex from the same owned zone lookup; DNS-only always has a name.
        // Self-check is an HTTP read at the publication hostname, not another
        // issuance of domain-ownership TXT records. A registered PENDING name
        // is valid to probe; the old file-proof TXT predates host-scoped rows
        // and must not block checking an independently uploaded file.
        tx.commit()
            .await
            .map_err(|error| store_error("commit file check target", error))?;
        Ok(Some(target))
    }

    pub(super) async fn list_dns_zone_verification_files_repo(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
    ) -> DeployServiceResult<Vec<VerificationFileRecord>> {
        let rows = sqlx::query(AssertSqlSafe(format!(
            "SELECT v.uuid, d.uuid AS hostname_uuid, v.platform, v.file_name, v.content, v.drive_node_id, v.drive_space_id,
                    v.content_sha256, v.content_bytes, v.content_type, v.created_at, v.updated_at
             FROM deploy_dns_zone_verification_file v JOIN deploy_dns_zone z ON z.id = v.zone_id
             LEFT JOIN deploy_domain d ON d.id = v.hostname_id AND d.deleted_at IS NULL
             WHERE z.tenant_id = $1 AND z.uuid = $2 AND z.deleted_at IS NULL AND {}
             ORDER BY v.platform, v.file_name", zone_owner_gate(3, owner)
        ))).bind(tenant_id).bind(zone_id).bind(owner.actor_id()).fetch_all(&self.pool).await
            .map_err(|error| store_error("list deploy_dns_zone_verification_file", error))?;
        rows.iter().map(verification_file_from_row).collect()
    }

    pub(super) async fn retrieve_dns_zone_verification_file_repo(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        file_id: &str,
    ) -> DeployServiceResult<VerificationFileRecord> {
        let rows = sqlx::query(AssertSqlSafe(format!(
            "SELECT v.uuid, d.uuid AS hostname_uuid, v.platform, v.file_name, v.content, v.drive_node_id, v.drive_space_id,
                    v.content_sha256, v.content_bytes, v.content_type, v.created_at, v.updated_at
             FROM deploy_dns_zone_verification_file v JOIN deploy_dns_zone z ON z.id = v.zone_id
             LEFT JOIN deploy_domain d ON d.id = v.hostname_id AND d.deleted_at IS NULL
             WHERE z.tenant_id = $1 AND z.uuid = $2 AND z.deleted_at IS NULL AND {} AND v.uuid = $4",
            zone_owner_gate(3, owner)
        ))).bind(tenant_id).bind(zone_id).bind(owner.actor_id()).bind(file_id).fetch_optional(&self.pool).await
            .map_err(|error| store_error("retrieve deploy_dns_zone_verification_file", error))?
            .ok_or_else(|| DeployServiceError::not_found("verification file not found"))?;
        verification_file_from_row(&rows)
    }

    /// Resolves the zone that owns `hostname` and the account pinned to it.
    ///
    /// The lookup walks the hostname's own `deploy_domain` row up to its zone
    /// instead of matching `apex_hostname` by suffix, so a name that is a suffix of
    /// another zone's apex (`notexample.com` against `example.com`) is not
    /// misattributed, and a claim that was never declared here answers `None`.
    pub(super) async fn retrieve_dns_challenge_zone_repo(
        &self,
        tenant_id: i64,
        hostname: &str,
    ) -> DeployServiceResult<Option<sdkwork_intelligence_deploy_service::DnsChallengeZone>> {
        let normalized = hostname.trim().trim_end_matches('.').to_ascii_lowercase();
        let row = sqlx::query(
            "SELECT z.apex_hostname, z.dns_provider, z.provider_zone_ref, z.provider_account_id
             FROM deploy_domain d
             JOIN deploy_dns_zone z ON z.id = d.zone_id
             WHERE d.tenant_id = $1 AND d.hostname_ascii = $2
               AND d.deleted_at IS NULL AND z.deleted_at IS NULL
             ORDER BY d.id DESC
             LIMIT 1",
        )
        .bind(tenant_id)
        .bind(&normalized)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| store_error("retrieve deploy_dns_zone for hostname", error))?;
        let Some(row) = row else {
            return Ok(None);
        };
        let zone_apex: String = row.try_get("apex_hostname").map_err(|error| {
            DeployServiceError::Internal(format!("map deploy_dns_zone apex: {error}"))
        })?;
        let dns_provider: Option<String> = row.try_get("dns_provider").map_err(|error| {
            DeployServiceError::Internal(format!("map deploy_dns_zone provider: {error}"))
        })?;
        let provider_zone_ref: Option<String> =
            row.try_get("provider_zone_ref").map_err(|error| {
                DeployServiceError::Internal(format!("map deploy_dns_zone zone ref: {error}"))
            })?;
        let provider_account_id: Option<String> =
            row.try_get("provider_account_id").map_err(|error| {
                DeployServiceError::Internal(format!("map deploy_dns_zone account: {error}"))
            })?;
        Ok(Some(
            sdkwork_intelligence_deploy_service::DnsChallengeZone {
                zone_apex,
                dns_provider,
                provider_zone_ref,
                provider_account_id,
            },
        ))
    }

    /// Every verification file registered on the zone, platform order first.
    pub(super) async fn list_dns_zone_verification_files_all_repo(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
    ) -> DeployServiceResult<Vec<VerificationFileRecord>> {
        let rows = sqlx::query(AssertSqlSafe(format!(
            "SELECT v.uuid, d.uuid AS hostname_uuid, v.platform, v.file_name, v.content, v.drive_node_id, v.drive_space_id,
                     v.content_sha256, v.content_bytes, v.content_type, v.created_at, v.updated_at
             FROM deploy_dns_zone_verification_file v
             JOIN deploy_dns_zone z ON z.id = v.zone_id
             LEFT JOIN deploy_domain d ON d.id = v.hostname_id AND d.deleted_at IS NULL
             WHERE z.tenant_id = $1 AND z.uuid = $2 AND z.deleted_at IS NULL
               AND {}
             ORDER BY v.platform, v.file_name",
            zone_owner_gate(3, owner)
        )))
        .bind(tenant_id)
        .bind(zone_id)
        .bind(owner.actor_id())
        .fetch_all(&self.pool)
        .await
        .map_err(|error| store_error("list deploy_dns_zone_verification_file", error))?;
        rows.iter().map(verification_file_from_row).collect()
    }

    pub(super) async fn retrieve_dns_zone_verification_file_full_repo(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        file_id: &str,
    ) -> DeployServiceResult<VerificationFileRecord> {
        let rows = sqlx::query(AssertSqlSafe(format!(
            "SELECT v.uuid, d.uuid AS hostname_uuid, v.platform, v.file_name, v.content, v.drive_node_id, v.drive_space_id,
                    v.content_sha256, v.content_bytes, v.content_type, v.created_at, v.updated_at
             FROM deploy_dns_zone_verification_file v JOIN deploy_dns_zone z ON z.id = v.zone_id
             LEFT JOIN deploy_domain d ON d.id = v.hostname_id AND d.deleted_at IS NULL
             WHERE z.tenant_id = $1 AND z.uuid = $2 AND z.deleted_at IS NULL AND {} AND v.uuid = $4",
            zone_owner_gate(3, owner)
        )))
        .bind(tenant_id).bind(zone_id).bind(owner.actor_id()).bind(file_id)
        .fetch_optional(&self.pool).await
        .map_err(|error| store_error("retrieve deploy_dns_zone_verification_file", error))?
        .ok_or_else(|| DeployServiceError::not_found("verification file not found"))?;
        verification_file_from_row(&rows)
    }

    /// Registers a verification file, replacing the row with the same
    /// `(zone, file_name)`: a platform that reissues its file replaces the
    /// previous one whole, because the old name and content stop being valid
    /// together.
    pub(super) async fn upsert_dns_zone_verification_file_repo(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        platform: &str,
        file_name: &str,
        content: &str,
        drive: Option<&VerificationFileDriveRef>,
        hostname_id: Option<i64>,
    ) -> DeployServiceResult<VerificationFileRecord> {
        if let Some(hostname_id) = hostname_id.filter(|id| *id < 0) {
            // DNS-only markers are the only negative keys today; reserve -1 for
            // exact host scopes so a malformed negative key cannot become a root.
            if hostname_id != -1 {
                return Err(DeployServiceError::validation(
                    "verification host scope key is invalid",
                ));
            }
            let zone_internal_id: i64 = sqlx::query_scalar(AssertSqlSafe(format!(
                "SELECT z.id FROM deploy_dns_zone z WHERE z.tenant_id = $1 AND z.uuid = $2
                 AND z.deleted_at IS NULL AND {}",
                zone_owner_gate(3, owner)
            )))
            .bind(tenant_id)
            .bind(zone_id)
            .bind(owner.actor_id())
            .fetch_optional(&self.pool)
            .await
            .map_err(|error| store_error("resolve bound verification zone", error))?
            .ok_or_else(|| DeployServiceError::not_found("domain zone not found"))?;
            // This legacy API receives only a numeric scope key. Do not guess
            // a hostname or convert a malformed negative key into root scope.
            return Err(DeployServiceError::validation(
                "an exact verification host is required",
            ));
        }
        let zone = sqlx::query(AssertSqlSafe(format!(
            "SELECT id, organization_id, apex_hostname FROM deploy_dns_zone z
             WHERE z.tenant_id = $1 AND z.uuid = $2 AND z.deleted_at IS NULL
               AND {}",
            zone_owner_gate(3, owner)
        )))
        .bind(tenant_id)
        .bind(zone_id)
        .bind(owner.actor_id())
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| store_error("resolve deploy_dns_zone for verification file", error))?
        .ok_or_else(|| DeployServiceError::not_found("domain zone not found"))?;
        let zone_internal_id: i64 = zone
            .try_get("id")
            .map_err(|error| store_error("map deploy_dns_zone id", error))?;
        let organization_id: i64 = zone
            .try_get::<i64, _>("organization_id")
            .unwrap_or_default();
        let apex: String = zone
            .try_get("apex_hostname")
            .map_err(|error| store_error("map verification zone apex", error))?;
        let stored_hostname: Option<String> = match hostname_id.filter(|id| *id > 0) {
            Some(id) => sqlx::query_scalar(
                "SELECT hostname_ascii FROM deploy_domain WHERE id = $1 AND zone_id = $2 AND tenant_id = $3 AND hostname_type = 'EXACT' AND deleted_at IS NULL"
            ).bind(id).bind(zone_internal_id).bind(tenant_id).fetch_optional(&self.pool).await
                .map_err(|error| store_error("resolve file hostname", error))?
                .map(Some).ok_or_else(|| DeployServiceError::not_found("domain hostname not found"))?,
            None => None,
        };
        let publication = stored_hostname.clone().unwrap_or_else(|| apex.clone());
        let bound_host = stored_hostname.as_ref().map(|_| publication.clone());
        let hostname_key = hostname_id.unwrap_or_else(|| if publication == apex { 0 } else { -1 });
        let row_id = next_id(self.id_generator())?;
        let row_uuid = new_uuid();
        let row = sqlx::query(
            "INSERT INTO deploy_dns_zone_verification_file (
                id, uuid, tenant_id, organization_id, zone_id, platform, file_name, content,
                drive_node_id, drive_space_id, content_sha256, content_bytes, content_type,
                user_id, created_by, updated_by, hostname_id, hostname_ascii, hostname_key
             ) VALUES (
                $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12,
                $13::BIGINT, $14::BIGINT, $15::BIGINT, $15::BIGINT, $16::BIGINT,
                $17::TEXT, $18::BIGINT
             )
             ON CONFLICT (zone_id, hostname_key, file_name) DO UPDATE
               SET platform = EXCLUDED.platform,
                   content = EXCLUDED.content,
                    drive_node_id = EXCLUDED.drive_node_id,
                    drive_space_id = EXCLUDED.drive_space_id,
                    content_sha256 = EXCLUDED.content_sha256,
                    content_bytes = EXCLUDED.content_bytes,
                    content_type = EXCLUDED.content_type,
                   user_id = EXCLUDED.user_id,
                   updated_by = EXCLUDED.updated_by,
                   updated_at = CASE WHEN EXCLUDED.content IS DISTINCT FROM deploy_dns_zone_verification_file.content OR EXCLUDED.platform IS DISTINCT FROM deploy_dns_zone_verification_file.platform THEN NOW() ELSE deploy_dns_zone_verification_file.updated_at END,
                   hostname_id = EXCLUDED.hostname_id, hostname_ascii = EXCLUDED.hostname_ascii,
                   hostname_key = EXCLUDED.hostname_key,
                   version = deploy_dns_zone_verification_file.version + 1
             RETURNING uuid, (SELECT d.uuid::text FROM deploy_domain d WHERE d.id = deploy_dns_zone_verification_file.hostname_id) AS hostname_uuid,
                       platform, file_name, content, drive_node_id, drive_space_id,
                       content_sha256, content_bytes, content_type, created_at, updated_at",
        )
        .bind(row_id)
        .bind(&row_uuid)
        .bind(tenant_id)
        .bind(organization_id)
        .bind(zone_internal_id)
        .bind(platform)
        .bind(file_name)
        .bind(content)
        // The Drive reference describes the object the service just wrote; a
        // deployment without a store (or a failed write) binds NULLs and the row
        // keeps answering from its inline copy.
        .bind(drive.map(|drive| drive.node_id.as_str()))
        .bind(drive.and_then(|drive| drive.space_id.as_deref()))
        .bind(drive.map(|drive| drive.content_sha256.as_str()))
        .bind(drive.map(|drive| drive.content_bytes))
        .bind(drive.map(|drive| drive.content_type.as_str()))
        // $14 is the row's owner and $15 the audit pair; both are the acting
        // caller here, which is why the actor is bound twice. Binding it once
        // left the statement one parameter short and every create/upsert of a
        // verification file failed with a bind-count error.
        .bind(owner.actor_id())
        .bind(owner.actor_id())
        .bind(if hostname_id.is_some_and(|id| id > 0) { hostname_id } else { None })
        .bind(bound_host.as_deref())
        .bind(hostname_id.map_or(0, |id| id))
        .fetch_one(&self.pool)
        .await
        .map_err(|error| store_error("upsert deploy_dns_zone_verification_file", error))?;
        verification_file_from_row(&row)
    }

    /// Persists an exact hostname for a DNS-only marker. The hostname is an
    /// input to this write, not an inference from a previous or bulk lookup.
    pub(super) async fn upsert_bound_verification_file_repo(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        platform: &str,
        file_name: &str,
        content: &str,
        drive: Option<&VerificationFileDriveRef>,
        hostname: String,
    ) -> DeployServiceResult<VerificationFileRecord> {
        let hostname = sdkwork_intelligence_deploy_service::normalize_domain_hostname(&hostname)?;
        let zone_internal_id: i64 = sqlx::query_scalar(AssertSqlSafe(format!(
            "SELECT z.id FROM deploy_dns_zone z WHERE z.tenant_id = $1 AND z.uuid = $2
             AND z.deleted_at IS NULL AND {}",
            zone_owner_gate(3, owner)
        )))
        .bind(tenant_id)
        .bind(zone_id)
        .bind(owner.actor_id())
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| store_error("resolve bound verification zone", error))?
        .ok_or_else(|| DeployServiceError::not_found("domain zone not found"))?;
        let zone_row = sqlx::query(
            "SELECT organization_id, apex_hostname FROM deploy_dns_zone WHERE id = $1
             AND tenant_id = $2 AND deleted_at IS NULL",
        )
        .bind(zone_internal_id)
        .bind(tenant_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| store_error("load bound verification zone", error))?;
        let organization_id: i64 = zone_row
            .try_get("organization_id")
            .map_err(|error| store_error("map bound verification organization", error))?;
        let apex: String = zone_row
            .try_get("apex_hostname")
            .map_err(|error| store_error("map bound verification apex", error))?;
        let apex = sdkwork_intelligence_deploy_service::normalize_domain_hostname(&apex)?;
        if hostname == apex {
            return Err(DeployServiceError::validation(
                "use an exact subdomain for a DNS-only verification marker",
            ));
        }
        let hostname_key = -1i64;
        // Registration is independent of optional DNS proof publication. The
        // ownership boundary is the exact uploaded hostname, not a TXT record.
        let row_id = next_id(self.id_generator())?;
        let row_uuid = new_uuid();
        let content_bytes = i64::try_from(content.len()).map_err(|error| {
            DeployServiceError::Internal(format!("map verification content length: {error}"))
        })?;
        let row = sqlx::query(
            "INSERT INTO deploy_dns_zone_verification_file (
                id, uuid, tenant_id, organization_id, zone_id, platform, file_name, content,
                drive_node_id, drive_space_id, content_sha256, content_bytes, content_type,
                user_id, created_by, updated_by, hostname_id, hostname_ascii, hostname_key
             ) VALUES (
                $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12,
                $13, $14::BIGINT, $15::BIGINT, $16::BIGINT, $17::BIGINT, $18::TEXT, $19::BIGINT
             )
             ON CONFLICT (zone_id, hostname_key, file_name) DO UPDATE
               SET platform = EXCLUDED.platform,
                   content = EXCLUDED.content,
                   drive_node_id = EXCLUDED.drive_node_id,
                   drive_space_id = EXCLUDED.drive_space_id,
                   content_sha256 = EXCLUDED.content_sha256,
                   content_bytes = EXCLUDED.content_bytes,
                   content_type = EXCLUDED.content_type,
                   user_id = EXCLUDED.user_id,
                   updated_by = EXCLUDED.updated_by,
                   hostname_id = EXCLUDED.hostname_id,
                   hostname_ascii = EXCLUDED.hostname_ascii,
                   hostname_key = EXCLUDED.hostname_key,
                   updated_at = NOW(),
                   version = deploy_dns_zone_verification_file.version + 1
             RETURNING uuid, (SELECT d.uuid::text FROM deploy_domain d
                               WHERE d.id = deploy_dns_zone_verification_file.hostname_id) AS hostname_uuid,
                       platform, file_name, content, drive_node_id, drive_space_id,
                       content_sha256, content_bytes, content_type, created_at, updated_at",
        )
        .bind(row_id)
        .bind(&row_uuid)
        .bind(tenant_id)
        .bind(organization_id)
        .bind(zone_internal_id)
        .bind(platform)
        .bind(file_name)
        .bind(content)
        .bind(drive.map(|drive| drive.node_id.as_str()))
        .bind(drive.and_then(|drive| drive.space_id.as_deref()))
        .bind(drive.map(|drive| drive.content_sha256.as_str()))
        .bind(drive.map(|drive| drive.content_bytes))
        .bind(drive.map(|drive| drive.content_type.as_str()))
        .bind(owner.actor_id())
        .bind(owner.actor_id())
        .bind(owner.actor_id())
        .bind(Option::<i64>::None)
        .bind(&hostname)
        .bind(hostname_key)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| store_error("upsert bound deploy_dns_zone_verification_file", error))?;
        verification_file_from_row(&row)
    }

    /// Reads one verification file by its own id, gated to the caller's zones.
    pub(super) async fn retrieve_dns_zone_verification_file_existing_repo(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        file_id: &str,
    ) -> DeployServiceResult<VerificationFileRecord> {
        let row = sqlx::query(AssertSqlSafe(format!(
            "SELECT v.uuid, d.uuid AS hostname_uuid, v.platform, v.file_name, v.content, v.drive_node_id, v.drive_space_id,
                     v.content_sha256, v.content_bytes, v.content_type, v.created_at, v.updated_at
             FROM deploy_dns_zone_verification_file v
             JOIN deploy_dns_zone z ON z.id = v.zone_id
             LEFT JOIN deploy_domain d ON d.id = v.hostname_id AND d.deleted_at IS NULL
             WHERE z.tenant_id = $1 AND z.uuid = $2 AND z.deleted_at IS NULL
               AND {} AND v.uuid = $4",
            zone_owner_gate(3, owner)
        )))
        .bind(tenant_id)
        .bind(zone_id)
        .bind(owner.actor_id())
        .bind(file_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| store_error("retrieve deploy_dns_zone_verification_file", error))?
        .ok_or_else(|| DeployServiceError::not_found("verification file not found"))?;
        verification_file_from_row(&row)
    }

    /// Deletes one verification file; `false` when the zone had no such file.
    pub(super) async fn delete_dns_zone_verification_file_repo(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        file_id: &str,
    ) -> DeployServiceResult<bool> {
        let deleted = sqlx::query(AssertSqlSafe(format!(
            "DELETE FROM deploy_dns_zone_verification_file v
             USING deploy_dns_zone z
             WHERE v.zone_id = z.id
               AND z.tenant_id = $1 AND z.uuid = $2 AND z.deleted_at IS NULL
               AND {} AND v.uuid = $4",
            zone_owner_gate(3, owner)
        )))
        .bind(tenant_id)
        .bind(zone_id)
        .bind(owner.actor_id())
        .bind(file_id)
        .execute(&self.pool)
        .await
        .map_err(|error| store_error("delete deploy_dns_zone_verification_file", error))?
        .rows_affected();
        Ok(deleted > 0)
    }

    pub(super) async fn delete_domain_zone_repo(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
    ) -> DeployServiceResult<()> {
        // The apex hostname row belongs to the zone itself (created together
        // with the zone), so only user-added hostnames block the deletion.
        let hostname_count: i64 = sqlx::query_scalar(AssertSqlSafe(format!(
            "SELECT COUNT(*) FROM deploy_domain d JOIN deploy_dns_zone z ON z.id = d.zone_id
             WHERE z.tenant_id = $1 AND z.uuid = $2 AND {} AND z.deleted_at IS NULL
               AND d.deleted_at IS NULL AND d.hostname_ascii <> z.apex_hostname",
            zone_owner_gate(3, owner)
        )))
        .bind(tenant_id)
        .bind(zone_id)
        .bind(owner.actor_id())
        .fetch_one(&self.pool)
        .await
        .map_err(|error| store_error("count deploy_dns_zone hostnames", error))?;
        if hostname_count > 0 {
            return Err(DeployServiceError::conflict(
                "domain zone still contains hostnames",
            ));
        }
        // Any hostname (including the apex) referenced by an app binding or a
        // certificate identifier must be released before the zone is removed.
        let reference_count: i64 = sqlx::query_scalar(AssertSqlSafe(format!(
            "SELECT COUNT(*) FROM deploy_domain d JOIN deploy_dns_zone z ON z.id = d.zone_id
             WHERE z.tenant_id = $1 AND z.uuid = $2 AND {} AND z.deleted_at IS NULL AND d.deleted_at IS NULL
               AND ((SELECT COUNT(*) FROM deploy_app_binding b
                     WHERE b.domain_id = d.id AND b.deleted_at IS NULL) > 0
                 OR (SELECT COUNT(*) FROM deploy_certificate_identifier ci
                     WHERE ci.domain_id = d.id) > 0)",
            zone_owner_gate(3, owner)
        )))
        .bind(tenant_id)
        .bind(zone_id)
        .bind(owner.actor_id())
        .fetch_one(&self.pool)
        .await
        .map_err(|error| store_error("count deploy_dns_zone references", error))?;
        if reference_count > 0 {
            return Err(DeployServiceError::conflict(
                "domain zone hostnames are still bound to an application or certificate",
            ));
        }
        let mut transaction = self
            .pool
            .begin()
            .await
            .map_err(|error| store_error("begin delete deploy_dns_zone", error))?;
        let result = sqlx::query(AssertSqlSafe(format!(
            "UPDATE deploy_dns_zone
             SET deleted_at = CURRENT_TIMESTAMP, updated_at = CURRENT_TIMESTAMP, version = version + 1
             WHERE tenant_id = $1 AND uuid = $2
               AND {} AND deleted_at IS NULL",
            zone_row_owner_gate(3, owner)
        )))
        .bind(tenant_id)
        .bind(zone_id)
        .bind(owner.actor_id())
        .execute(&mut *transaction)
        .await
        .map_err(|error| store_error("delete deploy_dns_zone", error))?;
        if result.rows_affected() != 1 {
            return Err(DeployServiceError::not_found("domain zone not found"));
        }
        // The apex hostname row is removed together with its zone so it cannot
        // linger as a dangling domain asset after the zone is gone.
        sqlx::query(AssertSqlSafe(format!(
            "UPDATE deploy_domain d
             SET deleted_at = CURRENT_TIMESTAMP, updated_at = CURRENT_TIMESTAMP, version = d.version + 1
             FROM deploy_dns_zone z
             WHERE d.zone_id = z.id AND z.tenant_id = $1 AND z.uuid = $2 AND {}
               AND d.hostname_ascii = z.apex_hostname AND d.deleted_at IS NULL",
            zone_owner_gate(3, owner)
        )))
        .bind(tenant_id)
        .bind(zone_id)
        .bind(owner.actor_id())
        .execute(&mut *transaction)
        .await
        .map_err(|error| store_error("delete deploy_dns_zone apex hostname", error))?;
        // Verification files are published at this zone's hostnames, so the edge
        // must stop answering them the moment the zone is gone. The table has no
        // soft-delete column: the row is the publication, and an orphan would sit
        // there invisible until the same apex is registered again under a new id.
        sqlx::query(AssertSqlSafe(format!(
            "DELETE FROM deploy_dns_zone_verification_file v
             USING deploy_dns_zone z
             WHERE v.zone_id = z.id AND z.tenant_id = $1 AND z.uuid = $2 AND {}",
            zone_owner_gate(3, owner)
        )))
        .bind(tenant_id)
        .bind(zone_id)
        .bind(owner.actor_id())
        .execute(&mut *transaction)
        .await
        .map_err(|error| store_error("delete deploy_dns_zone verification files", error))?;
        transaction
            .commit()
            .await
            .map_err(|error| store_error("commit delete deploy_dns_zone", error))?;
        Ok(())
    }
}

impl DeployRepository {
    pub(super) async fn domain_hostname_verification_challenge_repo(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        hostname_id: &str,
    ) -> DeployServiceResult<DomainVerificationChallenge> {
        let row = sqlx::query(AssertSqlSafe(format!(
            "SELECT d.id, d.hostname_ascii, d.verification_status, z.apex_hostname
             FROM deploy_domain d JOIN deploy_dns_zone z ON z.id = d.zone_id
             WHERE z.tenant_id = $1 AND z.uuid = $2 AND d.uuid = $3 AND {}
               AND z.deleted_at IS NULL AND d.deleted_at IS NULL",
            zone_owner_gate(4, owner)
        )))
        .bind(tenant_id)
        .bind(zone_id)
        .bind(hostname_id)
        .bind(owner.actor_id())
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| store_error("load deploy_domain verification target", error))?
        .ok_or_else(|| DeployServiceError::not_found("domain hostname not found"))?;
        let domain_id: i64 = row.try_get("id").map_err(|error| {
            DeployServiceError::Internal(format!("map deploy_domain id: {error}"))
        })?;
        let hostname: String = row.try_get("hostname_ascii").map_err(|error| {
            DeployServiceError::Internal(format!("map deploy_domain hostname: {error}"))
        })?;
        let status: String = row.try_get("verification_status").map_err(|error| {
            DeployServiceError::Internal(format!("map deploy_domain verification: {error}"))
        })?;
        let apex_hostname: String = row.try_get("apex_hostname").map_err(|error| {
            DeployServiceError::Internal(format!("map deploy_dns_zone apex: {error}"))
        })?;
        if status == "VERIFIED" {
            return Ok(DomainVerificationChallenge {
                verification_id: None,
                hostname,
                record_name: None,
                record_relative_name: None,
                verified: true,
                proof_sha256: None,
                token: None,
                expires_at: None,
                created: false,
            });
        }

        let now = chrono::Utc::now();

        // 并发防重：同一 domain 的 challenge 创建必须串行化。事务内先对
        // domain 行加 `FOR UPDATE` 锁，再检查/创建 challenge，避免并发
        // 请求同时通过 check-then-insert 产生多个活跃 challenge（对齐
        // Web repository 的 domains.rs 行锁语义）。
        let mut transaction = self.pool.begin().await.map_err(|error| {
            store_error(
                "begin deploy_domain_verification challenge transaction",
                error,
            )
        })?;
        sqlx::query(
            "SELECT id FROM deploy_domain
             WHERE id = $1 AND tenant_id = $2 FOR UPDATE",
        )
        .bind(domain_id)
        .bind(tenant_id)
        .execute(&mut *transaction)
        .await
        .map_err(|error| store_error("lock deploy_domain for verification", error))?;

        let active = sqlx::query(
            "SELECT uuid, record_name, proof_sha256, expires_at
             FROM deploy_domain_verification
             WHERE tenant_id = $1 AND domain_id = $2 AND status IN ('PENDING', 'CHECKING')
             ORDER BY id DESC LIMIT 1",
        )
        .bind(tenant_id)
        .bind(domain_id)
        .fetch_optional(&mut *transaction)
        .await
        .map_err(|error| store_error("load active deploy_domain_verification", error))?;
        if let Some(active) = active {
            let expires_at: chrono::DateTime<chrono::Utc> =
                active.try_get("expires_at").map_err(|error| {
                    DeployServiceError::Internal(format!("map verification expiry: {error}"))
                })?;
            if expires_at > now {
                let active_record_name: String =
                    active.try_get("record_name").map_err(|error| {
                        DeployServiceError::Internal(format!("map verification record: {error}"))
                    })?;
                let active_uuid: String = active.try_get("uuid").map_err(|error| {
                    DeployServiceError::Internal(format!("map verification uuid: {error}"))
                })?;
                // The value the operator publishes is `dns_txt_record_value(uuid)`,
                // which is deterministic: only its digest is persisted, but the
                // plaintext is re-derivable from the attempt's own id. Returning
                // `None` here meant the record value was shown exactly once — on the
                // call that created the attempt — and every later `verify` (a second
                // click, or the same page reloaded) handed the operator a record
                // *name* with nothing to put in it, which is an unbreakable
                // `PENDING` domain and therefore a certificate that can never be
                // ordered. Re-deriving restores the missing half of the instructions.
                let token = dns_txt_record_value(&active_uuid);
                let result = DomainVerificationChallenge {
                    verification_id: Some(active_uuid),
                    hostname,
                    record_relative_name: dns_txt_relative_name(
                        &active_record_name,
                        &apex_hostname,
                    ),
                    record_name: Some(active_record_name),
                    verified: false,
                    proof_sha256: Some(active.try_get("proof_sha256").map_err(|error| {
                        DeployServiceError::Internal(format!("map verification proof: {error}"))
                    })?),
                    token: Some(token),
                    expires_at: Some(expires_at.to_rfc3339()),
                    created: false,
                };
                transaction.commit().await.map_err(|error| {
                    store_error("commit deploy_domain_verification challenge", error)
                })?;
                return Ok(result);
            }
            sqlx::query(
                "UPDATE deploy_domain_verification
                 SET status = 'EXPIRED', updated_at = $3, version = version + 1
                 WHERE tenant_id = $1 AND domain_id = $2 AND status IN ('PENDING', 'CHECKING')",
            )
            .bind(tenant_id)
            .bind(domain_id)
            .bind(now)
            .execute(&mut *transaction)
            .await
            .map_err(|error| store_error("expire deploy_domain_verification", error))?;
        }

        let verification_id = new_uuid();
        // The operator publishes exactly this string, so it has to be the
        // RFC 8555 §8.4 shape: base64url(sha256(secret)), 43 characters, no
        // padding, no brand prefix. The secret stays server-side — only the
        // digest is persisted, and the verifier recomputes it from whatever the
        // TXT record actually contains.
        let token = dns_txt_record_value(&verification_id);
        let proof_sha256 = sha256_hash(token.as_bytes());
        let record_name = dns_txt_record_name(&hostname)?;
        let record_relative_name = dns_txt_relative_name(&record_name, &apex_hostname);
        let expires_at = now + chrono::Duration::minutes(30);
        sqlx::query(
            "INSERT INTO deploy_domain_verification (
                id, uuid, tenant_id, domain_id, method, record_name, proof_sha256, status,
                attempt_count, next_attempt_at, expires_at, created_at, updated_at, version
             ) VALUES ($1, $2, $3, $4, 'DNS_TXT', $5, $6, 'PENDING', 0, $7, $8, $7, $7, 1)",
        )
        .bind(next_id(self.id_generator())?)
        .bind(&verification_id)
        .bind(tenant_id)
        .bind(domain_id)
        .bind(&record_name)
        .bind(&proof_sha256)
        .bind(now)
        .bind(expires_at)
        .execute(&mut *transaction)
        .await
        .map_err(|error| store_error("insert deploy_domain_verification", error))?;
        transaction
            .commit()
            .await
            .map_err(|error| store_error("commit deploy_domain_verification challenge", error))?;
        Ok(DomainVerificationChallenge {
            verification_id: Some(verification_id),
            hostname,
            record_name: Some(record_name),
            record_relative_name,
            verified: false,
            proof_sha256: Some(proof_sha256),
            token: Some(token),
            expires_at: Some(expires_at.to_rfc3339()),
            created: true,
        })
    }

    pub(super) async fn confirm_domain_hostname_verification_repo(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        hostname_id: &str,
        verification_id: &str,
        observed_sha256: &str,
        verifier_identity: &str,
    ) -> DeployServiceResult<bool> {
        let now = chrono::Utc::now();
        let mut transaction = self
            .pool
            .begin()
            .await
            .map_err(|error| store_error("begin domain hostname verification", error))?;
        let verification = sqlx::query(AssertSqlSafe(format!(
            "UPDATE deploy_domain_verification v
             SET status = 'VERIFIED', observed_sha256 = $5, verifier_identity = $6,
                 checked_at = $7, verified_at = $7, attempt_count = attempt_count + 1,
                 updated_at = $7, version = version + 1
             WHERE v.tenant_id = $1 AND v.uuid = $4 AND v.domain_id = (
                 SELECT d.id FROM deploy_domain d JOIN deploy_dns_zone z ON z.id = d.zone_id
                 WHERE z.tenant_id = $1 AND z.uuid = $2 AND d.uuid = $3 AND {}
                   AND d.verification_status <> 'VERIFIED'
                   AND z.deleted_at IS NULL AND d.deleted_at IS NULL
             ) AND v.proof_sha256 = $5 AND v.status IN ('PENDING', 'CHECKING') AND v.expires_at > $7",
            zone_owner_gate(8, owner)
        )))
        .bind(tenant_id)
        .bind(zone_id)
        .bind(hostname_id)
        .bind(verification_id)
        .bind(observed_sha256)
        .bind(verifier_identity)
        .bind(now)
        .bind(owner.actor_id())
        .execute(&mut *transaction)
        .await
        .map_err(|error| store_error("confirm deploy_domain_verification", error))?;
        if verification.rows_affected() != 1 {
            transaction
                .rollback()
                .await
                .map_err(|error| store_error("rollback rejected domain verification", error))?;
            return Ok(false);
        }
        let domain = sqlx::query(AssertSqlSafe(format!(
            "UPDATE deploy_domain d
             SET verification_status = 'VERIFIED', verified_at = $4,
                 updated_at = $4, version = d.version + 1
             FROM deploy_dns_zone z
             WHERE d.zone_id = z.id AND z.tenant_id = $1 AND z.uuid = $2 AND d.uuid = $3 AND {}
               AND d.verification_status <> 'VERIFIED'
               AND z.deleted_at IS NULL AND d.deleted_at IS NULL",
            zone_owner_gate(5, owner)
        )))
        .bind(tenant_id)
        .bind(zone_id)
        .bind(hostname_id)
        .bind(now)
        .bind(owner.actor_id())
        .execute(&mut *transaction)
        .await
        .map_err(|error| store_error("activate verified deploy_domain", error))?;
        if domain.rows_affected() != 1 {
            transaction
                .rollback()
                .await
                .map_err(|error| store_error("rollback domain activation", error))?;
            return Ok(false);
        }
        transaction
            .commit()
            .await
            .map_err(|error| store_error("commit domain hostname verification", error))?;
        Ok(true)
    }
}

impl DeployRepository {
    pub(super) async fn list_domain_hostnames_repo(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        page: i32,
        page_size: i32,
    ) -> DeployServiceResult<DomainHostnamePage> {
        let (page, page_size, offset) = pagination(page, page_size);
        // The zone is resolved before the page is built so an unreachable zone
        // answers "not found" rather than an empty page: an empty page would
        // claim the caller owns a zone that simply has no hostnames yet, which
        // is a different fact and the one the console renders as "nothing here".
        let reachable = sqlx::query_scalar::<_, i64>(AssertSqlSafe(format!(
            "SELECT z.id FROM deploy_dns_zone z
             WHERE z.tenant_id = $1 AND z.uuid = $2 AND {} AND z.deleted_at IS NULL",
            zone_owner_gate(3, owner)
        )))
        .bind(tenant_id)
        .bind(zone_id)
        .bind(owner.actor_id())
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| store_error("resolve deploy_dns_zone for hostnames", error))?;
        if reachable.is_none() {
            return Err(DeployServiceError::not_found("domain zone not found"));
        }
        let total: i64 = sqlx::query_scalar(AssertSqlSafe(format!(
            "SELECT COUNT(*) FROM deploy_domain d JOIN deploy_dns_zone z ON z.id = d.zone_id
             WHERE z.tenant_id = $1 AND z.uuid = $2 AND {} AND z.deleted_at IS NULL AND d.deleted_at IS NULL",
            zone_owner_gate(3, owner)
        )))
        .bind(tenant_id)
        .bind(zone_id)
        .bind(owner.actor_id())
        .fetch_one(&self.pool)
        .await
        .map_err(|error| store_error("count deploy_domain by zone", error))?;
        let rows = sqlx::query(AssertSqlSafe(format!(
            "SELECT {HOSTNAME_SELECT} FROM deploy_domain d
             JOIN deploy_dns_zone z ON z.id = d.zone_id
             WHERE z.tenant_id = $1 AND z.uuid = $2 AND {} AND z.deleted_at IS NULL AND d.deleted_at IS NULL
             ORDER BY CASE WHEN d.hostname_ascii = z.apex_hostname THEN 0 ELSE 1 END,
                      d.hostname_ascii, d.id LIMIT $4 OFFSET $5",
            zone_owner_gate(3, owner)
        )))
        .bind(tenant_id)
        .bind(zone_id)
        .bind(owner.actor_id())
        .bind(page_size)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| store_error("list deploy_domain by zone", error))?;
        let items = rows
            .iter()
            .map(map_hostname_row)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| DeployServiceError::Internal(format!("map deploy_domain: {error}")))?;
        Ok(DomainHostnamePage {
            items,
            total,
            page,
            page_size,
        })
    }

    /// Declares `relative_name` in the zone, or returns the row that already
    /// holds it.
    ///
    /// [`Self::create_domain_hostname_repo`] is deliberately strict — "this
    /// hostname already exists" is the right answer when an operator adds a name
    /// by hand. A certificate order needs the opposite: the wizard states the
    /// hostnames it is about to cover and must land on the rows it already owns
    /// (the apex row ships with the zone, so it always pre-exists) without
    /// treating that as an error. Only collisions **outside** this zone stay
    /// refusals, because a hostname belongs to exactly one zone.
    pub(super) async fn ensure_domain_hostname_repo(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        relative_name: &str,
    ) -> DeployServiceResult<DomainHostnameResponse> {
        let zone = sqlx::query(AssertSqlSafe(format!(
            "SELECT id, organization_id, apex_hostname FROM deploy_dns_zone
             WHERE tenant_id = $1 AND uuid = $2
               AND {}
               AND status = 'ACTIVE' AND deleted_at IS NULL",
            zone_row_owner_gate(3, owner)
        )))
        .bind(tenant_id)
        .bind(zone_id)
        .bind(owner.actor_id())
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| store_error("resolve deploy_dns_zone", error))?
        .ok_or_else(|| DeployServiceError::not_found("domain zone not found"))?;
        let zone_internal_id: i64 = zone.try_get("id").map_err(|error| {
            DeployServiceError::Internal(format!("map deploy_dns_zone id: {error}"))
        })?;
        let organization_id: i64 = zone.try_get("organization_id").map_err(|error| {
            DeployServiceError::Internal(format!("map deploy_dns_zone organization: {error}"))
        })?;
        let apex_hostname: String = zone.try_get("apex_hostname").map_err(|error| {
            DeployServiceError::Internal(format!("map deploy_dns_zone apex: {error}"))
        })?;
        let hostname = hostname_from_relative_name(relative_name, &apex_hostname)?;

        if let Some(uuid) = self
            .find_domain_hostname_uuid(tenant_id, zone_internal_id, &hostname)
            .await?
        {
            return self
                .retrieve_domain_hostname_repo(tenant_id, owner, zone_id, &uuid)
                .await;
        }

        let conflicts: (bool, bool) = sqlx::query_as(
            "SELECT
                EXISTS (SELECT 1 FROM deploy_dns_zone
                        WHERE deleted_at IS NULL AND apex_hostname = $1),
                EXISTS (SELECT 1 FROM deploy_domain
                        WHERE deleted_at IS NULL AND hostname_ascii = $1)",
        )
        .bind(&hostname)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| store_error("check deploy_domain hostname conflicts", error))?;
        if conflicts.0 {
            return Err(DeployServiceError::conflict(
                "hostname is already registered as a domain zone apex",
            ));
        }
        if conflicts.1 {
            return Err(DeployServiceError::conflict(
                "hostname already exists in another domain zone",
            ));
        }

        let hostname_type = if hostname.starts_with("*.") {
            "WILDCARD"
        } else {
            "EXACT"
        };
        let id = next_id(self.id_generator())?;
        let uuid = new_uuid();
        let insert = sqlx::query(
            "INSERT INTO deploy_domain (
                id, uuid, tenant_id, organization_id, zone_id, hostname_ascii, hostname_type,
                verification_status, status, created_by, updated_by
             ) VALUES ($1, $2, $3, $4, $5, $6, $7, 'PENDING', 'ACTIVE', $8, $8)",
        )
        .bind(id)
        .bind(&uuid)
        .bind(tenant_id)
        .bind(organization_id)
        .bind(zone_internal_id)
        .bind(&hostname)
        .bind(hostname_type)
        .bind(owner.actor_id())
        .execute(&self.pool)
        .await;
        if let Err(error) = insert {
            // A concurrent claim of the same hostname can slip between the reuse
            // lookup above and this insert; the global unique index turns that
            // race into a duplicate-key error rather than a duplicate row. Since
            // the caller asked for exactly "make sure I own this", reporting the
            // row the other writer just created is the honest answer — and if the
            // failure was anything else, nothing is found here and the original
            // error is returned untouched.
            if let Some(existing) = self
                .find_domain_hostname_uuid(tenant_id, zone_internal_id, &hostname)
                .await?
            {
                return self
                    .retrieve_domain_hostname_repo(tenant_id, owner, zone_id, &existing)
                    .await;
            }
            return Err(store_error("insert deploy_domain hostname", error));
        }
        self.retrieve_domain_hostname_repo(tenant_id, owner, zone_id, &uuid)
            .await
    }

    async fn find_domain_hostname_uuid(
        &self,
        tenant_id: i64,
        zone_internal_id: i64,
        hostname_ascii: &str,
    ) -> DeployServiceResult<Option<String>> {
        let uuid: Option<String> = sqlx::query_scalar(
            "SELECT uuid FROM deploy_domain
             WHERE tenant_id = $1 AND zone_id = $2 AND hostname_ascii = $3 AND deleted_at IS NULL",
        )
        .bind(tenant_id)
        .bind(zone_internal_id)
        .bind(hostname_ascii)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| store_error("find deploy_domain hostname", error))?;
        Ok(uuid)
    }

    pub(super) async fn create_domain_hostname_repo(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        request: &CreateDomainHostnameRequest,
    ) -> DeployServiceResult<DomainHostnameResponse> {
        let zone = sqlx::query(AssertSqlSafe(format!(
            "SELECT id, organization_id, apex_hostname FROM deploy_dns_zone
             WHERE tenant_id = $1 AND uuid = $2
               AND {}
               AND status = 'ACTIVE' AND deleted_at IS NULL",
            zone_row_owner_gate(3, owner)
        )))
        .bind(tenant_id)
        .bind(zone_id)
        .bind(owner.actor_id())
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| store_error("resolve deploy_dns_zone", error))?
        .ok_or_else(|| DeployServiceError::not_found("domain zone not found"))?;
        let zone_internal_id: i64 = zone.try_get("id").map_err(|error| {
            DeployServiceError::Internal(format!("map deploy_dns_zone id: {error}"))
        })?;
        let organization_id: i64 = zone.try_get("organization_id").map_err(|error| {
            DeployServiceError::Internal(format!("map deploy_dns_zone organization: {error}"))
        })?;
        let apex_hostname: String = zone.try_get("apex_hostname").map_err(|error| {
            DeployServiceError::Internal(format!("map deploy_dns_zone apex: {error}"))
        })?;
        let hostname = hostname_from_relative_name(&request.relative_name, &apex_hostname)?;
        if request.relative_name == "@" {
            // The apex hostname row is created together with the zone, so a
            // relative name of "@" can never be added a second time.
            return Err(DeployServiceError::conflict(
                "the apex hostname already belongs to this zone",
            ));
        }
        // The full hostname must not collide with an existing zone apex or an
        // existing hostname; the global unique index backs this up for
        // concurrent writers.
        let conflicts: (bool, bool) = sqlx::query_as(
            "SELECT
                EXISTS (SELECT 1 FROM deploy_dns_zone
                        WHERE deleted_at IS NULL AND apex_hostname = $1),
                EXISTS (SELECT 1 FROM deploy_domain
                        WHERE deleted_at IS NULL AND hostname_ascii = $1)",
        )
        .bind(&hostname)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| store_error("check deploy_domain hostname conflicts", error))?;
        if conflicts.0 {
            return Err(DeployServiceError::conflict(
                "hostname is already registered as a domain zone apex",
            ));
        }
        if conflicts.1 {
            return Err(DeployServiceError::conflict(
                "hostname already exists in a domain zone",
            ));
        }
        // A registered exact host succeeds the DNS-only scope. Keep the
        // transition and the new registration atomic: if either fails, the
        // pre-existing proof remains readable under its original scope.
        let id = next_id(self.id_generator())?;
        let mut transaction = self
            .pool
            .begin()
            .await
            .map_err(|error| store_error("begin verification host transition", error))?;
        sqlx::query(
            "UPDATE deploy_dns_zone_verification_file
             SET hostname_id = $1, hostname_key = $1, hostname_ascii = $2,
                 updated_at = CURRENT_TIMESTAMP, version = version + 1
             WHERE zone_id = $3 AND tenant_id = $4 AND hostname_id IS NULL
               AND hostname_key = -1 AND hostname_ascii = $2",
        )
        .bind(id)
        .bind(&hostname)
        .bind(zone_internal_id)
        .bind(tenant_id)
        .execute(&mut *transaction)
        .await
        .map_err(|error| store_error("transfer DNS-only verification host", error))?;
        let hostname_type = if hostname.starts_with("*.") {
            "WILDCARD"
        } else {
            "EXACT"
        };
        let uuid = new_uuid();
        sqlx::query(
            "INSERT INTO deploy_domain (
                id, uuid, tenant_id, organization_id, zone_id, hostname_ascii, hostname_type,
                verification_status, status, created_by, updated_by
             ) VALUES ($1, $2, $3, $4, $5, $6, $7, 'PENDING', 'ACTIVE', $8, $8)",
        )
        .bind(id)
        .bind(&uuid)
        .bind(tenant_id)
        .bind(organization_id)
        .bind(zone_internal_id)
        .bind(hostname)
        .bind(hostname_type)
        .bind(owner.actor_id())
        .execute(&mut *transaction)
        .await
        .map_err(|error| store_error("insert deploy_domain hostname", error))?;
        transaction
            .commit()
            .await
            .map_err(|error| store_error("commit verification host transition", error))?;
        self.retrieve_domain_hostname_repo(tenant_id, owner, zone_id, &uuid)
            .await
    }

    pub(super) async fn retrieve_domain_hostname_repo(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        hostname_id: &str,
    ) -> DeployServiceResult<DomainHostnameResponse> {
        let row = sqlx::query(AssertSqlSafe(format!(
            "SELECT {HOSTNAME_SELECT} FROM deploy_domain d JOIN deploy_dns_zone z ON z.id = d.zone_id
             WHERE z.tenant_id = $1 AND z.uuid = $2 AND d.uuid = $3 AND {}
               AND z.deleted_at IS NULL AND d.deleted_at IS NULL",
            zone_owner_gate(4, owner)
        )))
        .bind(tenant_id)
        .bind(zone_id)
        .bind(hostname_id)
        .bind(owner.actor_id())
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| store_error("retrieve deploy_domain hostname", error))?;
        row.as_ref()
            .map(map_hostname_row)
            .transpose()
            .map_err(|error| DeployServiceError::Internal(format!("map deploy_domain: {error}")))?
            .ok_or_else(|| DeployServiceError::not_found("domain hostname not found"))
    }

    pub(super) async fn delete_domain_hostname_repo(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        hostname_id: &str,
    ) -> DeployServiceResult<()> {
        let (references, is_apex): (i64, bool) = sqlx::query_as(AssertSqlSafe(format!(
            "SELECT
                (SELECT COUNT(*) FROM deploy_app_binding b WHERE b.domain_id = d.id AND b.deleted_at IS NULL)
                + (SELECT COUNT(*) FROM deploy_certificate_identifier ci WHERE ci.domain_id = d.id),
                d.hostname_ascii = z.apex_hostname
             FROM deploy_domain d JOIN deploy_dns_zone z ON z.id = d.zone_id
             WHERE z.tenant_id = $1 AND z.uuid = $2 AND d.uuid = $3 AND {}
               AND z.deleted_at IS NULL AND d.deleted_at IS NULL",
            zone_owner_gate(4, owner)
        )))
        .bind(tenant_id)
        .bind(zone_id)
        .bind(hostname_id)
        .bind(owner.actor_id())
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| store_error("count deploy_domain references", error))?
        .ok_or_else(|| DeployServiceError::not_found("domain hostname not found"))?;
        if is_apex {
            return Err(DeployServiceError::conflict(
                "the apex hostname belongs to the zone and cannot be deleted independently",
            ));
        }
        if references > 0 {
            return Err(DeployServiceError::conflict(
                "domain hostname is still bound to an application or certificate",
            ));
        }
        let result = sqlx::query(AssertSqlSafe(format!(
            "UPDATE deploy_domain d
             SET deleted_at = CURRENT_TIMESTAMP, updated_at = CURRENT_TIMESTAMP, version = d.version + 1
             FROM deploy_dns_zone z
             WHERE d.zone_id = z.id AND z.tenant_id = $1 AND z.uuid = $2 AND d.uuid = $3 AND {}
               AND z.deleted_at IS NULL AND d.deleted_at IS NULL",
            zone_owner_gate(4, owner)
        )))
        .bind(tenant_id)
        .bind(zone_id)
        .bind(hostname_id)
        .bind(owner.actor_id())
        .execute(&self.pool)
        .await
        .map_err(|error| store_error("delete deploy_domain hostname", error))?;
        if result.rows_affected() != 1 {
            return Err(DeployServiceError::not_found("domain hostname not found"));
        }
        Ok(())
    }

    pub(super) async fn update_domain_hostname_repo(
        &self,
        tenant_id: i64,
        owner: OwnershipReach,
        zone_id: &str,
        hostname_id: &str,
        request: &UpdateDomainHostnameRequest,
    ) -> DeployServiceResult<DomainHostnameResponse> {
        // The apex hostname is owned by the zone itself and cannot be
        // renamed; referenced hostnames keep their name so certificate
        // coverage and application bindings stay valid.
        let (apex_hostname, is_apex, references): (String, bool, i64) = sqlx::query_as(AssertSqlSafe(format!(
            "SELECT
                z.apex_hostname,
                d.hostname_ascii = z.apex_hostname,
                (SELECT COUNT(*) FROM deploy_app_binding b WHERE b.domain_id = d.id AND b.deleted_at IS NULL)
                + (SELECT COUNT(*) FROM deploy_certificate_identifier ci WHERE ci.domain_id = d.id)
             FROM deploy_domain d JOIN deploy_dns_zone z ON z.id = d.zone_id
             WHERE z.tenant_id = $1 AND z.uuid = $2 AND d.uuid = $3 AND {}
               AND z.deleted_at IS NULL AND d.deleted_at IS NULL",
            zone_owner_gate(4, owner)
        )))
        .bind(tenant_id)
        .bind(zone_id)
        .bind(hostname_id)
        .bind(owner.actor_id())
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| store_error("resolve deploy_domain for rename", error))?
        .ok_or_else(|| DeployServiceError::not_found("domain hostname not found"))?;
        if is_apex {
            return Err(DeployServiceError::conflict(
                "the apex hostname belongs to the zone and cannot be renamed",
            ));
        }
        if references > 0 {
            return Err(DeployServiceError::conflict(
                "domain hostname is still bound to an application or certificate",
            ));
        }
        let hostname = hostname_from_relative_name(&request.relative_name, &apex_hostname)?;
        if hostname == apex_hostname {
            return Err(DeployServiceError::conflict(
                "the apex hostname belongs to the zone and cannot be recreated",
            ));
        }
        // The renamed hostname must not collide with another zone apex or an
        // existing hostname; the global unique index backs this up for
        // concurrent writers.
        let conflicts: (bool, bool) = sqlx::query_as(
            "SELECT
                EXISTS (SELECT 1 FROM deploy_dns_zone
                        WHERE deleted_at IS NULL AND apex_hostname = $1),
                EXISTS (SELECT 1 FROM deploy_domain
                        WHERE deleted_at IS NULL AND hostname_ascii = $1)",
        )
        .bind(&hostname)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| store_error("check deploy_domain hostname conflicts", error))?;
        if conflicts.0 {
            return Err(DeployServiceError::conflict(
                "hostname is already registered as a domain zone apex",
            ));
        }
        if conflicts.1 {
            return Err(DeployServiceError::conflict(
                "hostname already exists in a domain zone",
            ));
        }
        let hostname_type = if hostname.starts_with("*.") {
            "WILDCARD"
        } else {
            "EXACT"
        };
        // Renaming changes the DNS name: the ownership proof for the old
        // name is invalidated (verification resets to PENDING and any active
        // challenge expires), so the new name must be verified again.
        let mut transaction = self
            .pool
            .begin()
            .await
            .map_err(|error| store_error("begin rename deploy_domain transaction", error))?;
        let result = sqlx::query(AssertSqlSafe(format!(
            "UPDATE deploy_domain d SET
                hostname_ascii = $4, hostname_type = $5,
                verification_status = 'PENDING', verified_at = NULL,
                updated_by = $6, updated_at = CURRENT_TIMESTAMP, version = d.version + 1
             FROM deploy_dns_zone z
             WHERE d.zone_id = z.id AND z.tenant_id = $1 AND z.uuid = $2 AND d.uuid = $3 AND {}
               AND z.deleted_at IS NULL AND d.deleted_at IS NULL",
            zone_owner_gate(7, owner)
        )))
        .bind(tenant_id)
        .bind(zone_id)
        .bind(hostname_id)
        .bind(&hostname)
        .bind(hostname_type)
        .bind(owner.actor_id())
        .bind(owner.actor_id())
        .execute(&mut *transaction)
        .await
        .map_err(|error| store_error("rename deploy_domain hostname", error))?;
        if result.rows_affected() != 1 {
            transaction
                .rollback()
                .await
                .map_err(|error| store_error("rollback rename deploy_domain", error))?;
            return Err(DeployServiceError::not_found("domain hostname not found"));
        }
        sqlx::query(AssertSqlSafe(format!(
            "UPDATE deploy_domain_verification v SET
                status = 'EXPIRED', updated_at = CURRENT_TIMESTAMP, version = v.version + 1
             FROM deploy_domain d JOIN deploy_dns_zone z ON z.id = d.zone_id
             WHERE v.domain_id = d.id AND v.status IN ('PENDING', 'CHECKING')
               AND z.tenant_id = $1 AND z.uuid = $2 AND d.uuid = $3 AND {}
               AND z.deleted_at IS NULL AND d.deleted_at IS NULL",
            zone_owner_gate(4, owner)
        )))
        .bind(tenant_id)
        .bind(zone_id)
        .bind(hostname_id)
        .bind(owner.actor_id())
        .execute(&mut *transaction)
        .await
        .map_err(|error| store_error("expire deploy_domain_verification on rename", error))?;
        transaction
            .commit()
            .await
            .map_err(|error| store_error("commit rename deploy_domain", error))?;
        self.retrieve_domain_hostname_repo(tenant_id, owner, zone_id, hostname_id)
            .await
    }
}

fn hostname_from_relative_name(
    relative_name: &str,
    apex_hostname: &str,
) -> DeployServiceResult<String> {
    let relative_name = relative_name.trim().to_ascii_lowercase();
    if relative_name == "@" {
        return Ok(apex_hostname.to_owned());
    }
    if relative_name.is_empty()
        || relative_name.ends_with('.')
        || relative_name.contains("..")
        || relative_name.split('.').enumerate().any(|(index, label)| {
            if label == "*" {
                // A wildcard label is permitted only as the leftmost label
                // (e.g. *.a.example.com); it cannot appear deeper in the path.
                return index != 0;
            }
            label.is_empty()
                || label.len() > 63
                || label.starts_with('-')
                || label.ends_with('-')
                || !label
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        })
    {
        return Err(DeployServiceError::validation(
            "relative domain name is invalid",
        ));
    }
    let hostname = format!("{relative_name}.{apex_hostname}");
    if hostname.len() > 253 {
        return Err(DeployServiceError::validation("hostname is too long"));
    }
    Ok(hostname)
}

fn map_zone_row(row: &PgRow) -> Result<DomainZoneResponse, sqlx::Error> {
    // `user_id` is the only thing that separates an operator's root domain from
    // the tenant-level `app.<suffix>` zones, so the scope is derived from it
    // here rather than being stored twice.
    let user_id: Option<i64> = row.try_get("user_id").ok().flatten();
    let filing = DomainZoneFiling {
        record_number: row.try_get("icp_record_number")?,
        entity_name: row.try_get("icp_entity_name")?,
        website_name: row.try_get("icp_website_name")?,
        review_date: row.try_get("icp_review_date")?,
    };
    let filing = (filing.record_number.is_some()
        || filing.entity_name.is_some()
        || filing.website_name.is_some()
        || filing.review_date.is_some())
    .then_some(filing);
    let police_filing = DomainZonePoliceFiling {
        record_number: row.try_get("police_record_number")?,
        record_url: row.try_get("police_record_url")?,
    };
    let police_filing = (police_filing.record_number.is_some()
        || police_filing.record_url.is_some())
    .then_some(police_filing);
    Ok(DomainZoneResponse {
        id: row.try_get("uuid")?,
        apex_hostname: row.try_get("apex_hostname")?,
        scope: ZoneScope::for_owner(user_id),
        display_name: row.try_get("display_name").ok(),
        dns_provider: row.try_get("dns_provider").ok(),
        provider_account_id: row.try_get("provider_account_id").ok(),
        filing,
        police_filing,
        status: row.try_get("status")?,
        hostname_count: row.try_get("hostname_count")?,
        verified_hostname_count: row.try_get("verified_hostname_count")?,
        certificate_count: row.try_get("certificate_count")?,
        binding_count: row.try_get("binding_count")?,
        updated_at: datetime_from_row(row, "updated_at")?,
        version: row.try_get::<i64, _>("version")?.to_string(),
    })
}

fn map_hostname_row(row: &PgRow) -> Result<DomainHostnameResponse, sqlx::Error> {
    let hostname: String = row.try_get("hostname_ascii")?;
    let apex: String = row.try_get("apex_hostname")?;
    let relative_name = if hostname == apex {
        "@".to_owned()
    } else {
        hostname
            .strip_suffix(&format!(".{apex}"))
            .unwrap_or(&hostname)
            .to_owned()
    };
    Ok(DomainHostnameResponse {
        id: row.try_get("uuid")?,
        zone_id: row.try_get("zone_uuid")?,
        hostname,
        relative_name,
        hostname_type: row.try_get("hostname_type")?,
        verification_status: row.try_get("verification_status")?,
        verified_at: optional_datetime_from_row(row, "verified_at")?,
        status: row.try_get("status")?,
        certificate_count: row.try_get("certificate_count")?,
        binding_count: row.try_get("binding_count")?,
        created_at: datetime_from_row(row, "created_at")?,
        updated_at: datetime_from_row(row, "updated_at")?,
        version: row.try_get::<i64, _>("version")?.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::hostname_from_relative_name;

    #[test]
    fn relative_names_are_scoped_to_the_zone() {
        assert_eq!(
            hostname_from_relative_name("@", "example.com").unwrap(),
            "example.com"
        );
        assert_eq!(
            hostname_from_relative_name("docs", "example.com").unwrap(),
            "docs.example.com"
        );
        assert_eq!(
            hostname_from_relative_name("api.eu", "example.com").unwrap(),
            "api.eu.example.com"
        );
        assert_eq!(
            hostname_from_relative_name("*", "example.com").unwrap(),
            "*.example.com"
        );
        assert_eq!(
            hostname_from_relative_name("*.a", "example.com").unwrap(),
            "*.a.example.com"
        );
        for name in ["", "foo..bar", "foo.*", "a.*.b", "*.", "-bad", "bad-", "*x"] {
            assert!(
                hostname_from_relative_name(name, "example.com").is_err(),
                "{name}"
            );
        }
    }
}

impl DeployRepository {
    /// Resolves every verification file published under `hostname`.
    ///
    /// Walks `deploy_domain` rather than suffix-matching `apex_hostname`: a zone's
    /// apex holds its own row there (which is what `create_domain_zone_repo`'s
    /// overlap check is built on), so this path covers the apex *and* the names
    /// under it while still refusing to attribute `notexample.com` to
    /// `example.com`.
    ///
    /// Returns the zone's whole set, in file-name order. The edge matches the
    /// request path's exact file name against it: a zone can publish several
    /// platform files at once, so "the file for this hostname" is not a single
    /// row any more.
    ///
    /// No `tenant_id` filter: active `hostname_ascii` values are globally unique
    /// (`uk_deploy_domain_active_hostname`), and these files are content the
    /// operator deliberately publishes to platform crawlers — they are not
    /// anyone's private data, so there is no owner predicate to apply and none is
    /// invented.
    pub async fn verification_files_by_hostname_lookup(
        &self,
        hostname: &str,
    ) -> DeployServiceResult<Vec<(String, String)>> {
        let normalized = hostname.trim().trim_end_matches('.').to_ascii_lowercase();
        let rows = sqlx::query(
            "SELECT v.file_name, v.content
             FROM deploy_dns_zone_verification_file v
             JOIN deploy_dns_zone z ON z.id = v.zone_id
             LEFT JOIN deploy_domain d ON d.id = v.hostname_id
             WHERE z.deleted_at IS NULL AND (
                 (v.hostname_id IS NULL AND v.hostname_key = 0 AND z.apex_hostname = $1)
                 OR (v.hostname_id IS NOT NULL AND v.hostname_id = d.id AND d.hostname_type = 'EXACT' AND d.zone_id = z.id
                     AND d.tenant_id = v.tenant_id AND d.deleted_at IS NULL AND d.hostname_ascii = $1)
                 OR (v.hostname_id IS NULL AND v.hostname_key = $2 AND v.hostname_ascii = $1
                     AND EXISTS (SELECT 1 FROM deploy_domain_dns_record r
                         WHERE r.zone_id = v.zone_id AND r.tenant_id = v.tenant_id
                         AND r.record_type = 'TXT' AND r.deleted_at IS NULL
                         AND r.record_name = '_sdkwork-domain-proof.' || v.file_name || '.' || v.hostname_ascii
                         AND r.record_value = 'sdkwork-verification=' || v.file_name))
             )
             ORDER BY z.id DESC, v.file_name ASC
             FETCH FIRST 33 ROWS ONLY",
        )
        .bind(&normalized)
        .bind(-1_i64)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| store_error("retrieve deploy_dns_zone_verification_file", error))?;
        rows.iter()
            .map(|row| {
                let file_name: String = row.try_get("file_name").map_err(|error| {
                    DeployServiceError::Internal(format!("map verification file name: {error}"))
                })?;
                let content: String = row.try_get("content").map_err(|error| {
                    DeployServiceError::Internal(format!("map verification file content: {error}"))
                })?;
                Ok((file_name, content))
            })
            .collect()
    }
}
