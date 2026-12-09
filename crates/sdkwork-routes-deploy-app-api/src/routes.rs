use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, HeaderValue},
    response::Response,
    routing::{get, patch, post, put},
    Extension, Json, Router,
};
use sdkwork_deploy_contract::{
    CompleteDeployUploadSessionRequest, CreateAcmeAccountRequest, CreateArtifactRequest,
    CreateCertificateRequest, CreateCloudAccountRequest, CreateDeployUploadSessionRequest,
    CreateDomainDnsRecordRequest, CreateDomainHostnameRequest, CreateDomainVerificationFileRequest,
    CreateDomainZoneRequest, CreateEnvVariableRequest, CreateHealthCheckRequest, DeployAppApi,
    DeployAppRequestContext, DomainDnsRecordStatusRequest, EnsureDomainHostnameClaimsRequest,
    ListCloudAccountsQuery, ListDomainDnsRecordsQuery, ListDomainZonesQuery,
    RebindCertificateAccountRequest, RevokeCertificateRequest, UpdateAcmeAccountRequest,
    UpdateAppCompositionRequest, UpdateCertificateActivationRequest, UpdateCertificateRequest,
    UpdateDomainDnsRecordRequest, UpdateDomainHostnameRequest, UpdateDomainZoneRequest,
};
use sdkwork_routes_deploy_common::{
    envelope, finish_api_json, finish_created_api_json, finish_no_content, ok_json, service_result,
};
use sdkwork_web_core::WebRequestContext;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::Arc;

use crate::{auth::require_app_context, paths};

pub(crate) fn required_header(
    headers: &HeaderMap,
    name: &str,
) -> Result<String, sdkwork_deploy_contract::DeployServiceError> {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(|value| value.to_owned())
        .ok_or_else(|| {
            sdkwork_deploy_contract::DeployServiceError::validation(format!(
                "{name} header is required"
            ))
        })
}

#[derive(Clone)]
pub struct AppState {
    pub api: Arc<dyn DeployAppApi>,
}

pub fn build_router_with_app_api<A>(api: A) -> Router
where
    A: DeployAppApi + 'static,
{
    build_router_with_shared_app_api(Arc::new(api))
}

/// Composable domain management block: root-zone and hostname routes. The
/// block is mounted by the Deployments standalone gateway as part of the full
/// app API and by consuming hosts (for example the Web Server standalone
/// gateway) as an independent same-origin dependency contribution.
pub fn build_domain_management_router() -> Router<AppState> {
    Router::<AppState>::new()
        .route(
            paths::DOMAIN_ZONES,
            get(list_domain_zones).post(create_domain_zone),
        )
        .route(
            paths::DOMAIN_ZONE,
            get(retrieve_domain_zone)
                .patch(update_domain_zone)
                .delete(delete_domain_zone),
        )
        .route(
            paths::DOMAIN_ZONE_HOSTNAMES,
            get(list_domain_hostnames).post(create_domain_hostname),
        )
        .route(
            paths::DOMAIN_ZONE_HOSTNAME,
            get(retrieve_domain_hostname)
                .patch(update_domain_hostname)
                .delete(delete_domain_hostname),
        )
        .route(
            paths::DOMAIN_ZONE_HOSTNAME_VERIFY,
            post(verify_domain_hostname),
        )
        .route(
            paths::DOMAIN_ZONE_HOSTNAME_CLAIMS,
            post(ensure_domain_hostname_claims),
        )
        .route(
            paths::DOMAIN_ZONE_DNS_RECORDS,
            get(list_domain_zone_dns_records).post(create_domain_zone_dns_record),
        )
        .route(
            paths::DOMAIN_ZONE_DNS_RECORD,
            axum::routing::patch(update_domain_zone_dns_record)
                .delete(delete_domain_zone_dns_record),
        )
        .route(
            paths::DOMAIN_ZONE_DNS_RECORD_STATUS,
            axum::routing::patch(set_domain_zone_dns_record_status),
        )
        .route(
            paths::DOMAIN_ZONE_DNS_RECORD_VERIFY,
            post(verify_domain_zone_dns_record),
        )
        .route(
            paths::DOMAIN_ZONE_VERIFICATION_FILES,
            get(list_domain_zone_verification_files).post(create_domain_zone_verification_file),
        )
        .route(
            paths::DOMAIN_ZONE_VERIFICATION_FILE,
            axum::routing::delete(delete_domain_zone_verification_file),
        )
        .route(
            paths::DOMAIN_ZONE_VERIFICATION_FILE_CHECK,
            post(check_domain_zone_verification_file),
        )
        .route(
            paths::DOMAIN_ZONE_DNS_RECORDS_SYNC,
            post(sync_domain_zone_dns_records),
        )
        .layer(axum::middleware::from_fn(
            sdkwork_routes_deploy_common::pagination::validate_pagination_query,
        ))
}

/// Composable certificate management block: certificate and renewal routes.
pub fn build_certificate_management_router() -> Router<AppState> {
    Router::<AppState>::new()
        .route(
            paths::CERTIFICATES,
            get(list_certificates).post(create_certificate),
        )
        .route(
            paths::CERTIFICATE,
            get(retrieve_certificate)
                .patch(update_certificate)
                .delete(delete_certificate),
        )
        .route(
            paths::CERTIFICATE_ARTIFACT,
            get(retrieve_certificate_artifact),
        )
        .route(paths::CERTIFICATE_RENEW, post(renew_certificate))
        .route(paths::CERTIFICATE_REFRESH, post(refresh_certificate))
        .route(
            paths::CERTIFICATE_ACTIVATION,
            patch(update_certificate_activation),
        )
        .route(
            paths::ACME_ACCOUNTS,
            get(list_acme_accounts).post(create_acme_account),
        )
        .route(paths::ACME_ACCOUNT, patch(update_acme_account))
        .route(
            paths::ACME_ACCOUNT_ENVIRONMENT,
            get(read_acme_account_environment),
        )
        .route(
            paths::CERTIFICATE_ACCOUNT,
            patch(rebind_certificate_account),
        )
        .route(paths::CERTIFICATE_REVOKE, post(revoke_certificate))
        .route(paths::CERTIFICATES_REVOKED, get(list_revoked_certificates))
        .route(
            paths::CERTIFICATE_CHALLENGES,
            get(list_certificate_challenges),
        )
        .route(
            paths::CERTIFICATE_CHALLENGE_VERIFY,
            post(verify_certificate_challenge),
        )
        .route(
            paths::CERTIFICATE_CHALLENGE_CHECK,
            post(check_certificate_challenge),
        )
        .route(paths::CERTIFICATE_RENEWALS, get(list_certificate_renewals))
        .route(
            paths::CERTIFICATE_ARCHIVE_RETRY,
            post(retry_certificate_archive),
        )
        .layer(axum::middleware::from_fn(
            sdkwork_routes_deploy_common::pagination::validate_pagination_query,
        ))
}

/// Composable cloud account block: the collection a zone or certificate binds to.
///
/// Mounted alongside the domain and certificate blocks rather than under either,
/// because both use it: a zone pins an account for every hostname it owns, and a
/// certificate may override that pin for itself. Keeping it a sibling means the
/// consuming hosts that mount only one of the two still get the picker's backing
/// endpoint instead of a 404 from a route that lives in the other block.
pub fn build_cloud_account_router() -> Router<AppState> {
    Router::<AppState>::new()
        .route(
            paths::CLOUD_ACCOUNTS,
            get(list_cloud_accounts).post(create_cloud_account),
        )
        .layer(axum::middleware::from_fn(
            sdkwork_routes_deploy_common::pagination::validate_pagination_query,
        ))
}

pub fn build_router_with_shared_app_api(api: Arc<dyn DeployAppApi>) -> Router {
    Router::<AppState>::new()
        .merge(build_domain_management_router())
        .merge(build_certificate_management_router())
        .merge(build_cloud_account_router())
        .merge(crate::app_delivery_routes::build_app_delivery_router())
        .merge(crate::scaffold_market_routes::build_scaffold_market_router())
        .route(paths::UPLOAD_SESSIONS, post(create_upload_session))
        .route(paths::UPLOAD_SESSION, get(retrieve_upload_session))
        .route(
            paths::UPLOAD_SESSION_COMPLETE,
            post(complete_upload_session),
        )
        .route(paths::UPLOAD_SESSION_CANCEL, post(cancel_upload_session))
        .route(paths::ARTIFACTS, get(list_artifacts).post(create_artifact))
        .route(
            paths::ARTIFACT,
            get(retrieve_artifact).delete(retain_artifact),
        )
        .route(paths::APP_COMPOSITION, put(update_app_composition))
        .route(paths::APP_ACTIVATE, post(activate_app))
        .route(paths::APP_PAUSE, post(pause_app))
        .route(paths::APP_READINESS, get(app_factory_readiness))
        .route(paths::APP_UNINSTALL, post(uninstall_app))
        .route(
            paths::APP_ENV_VARIABLES,
            get(list_env_variables).post(create_env_variable),
        )
        .route(
            paths::APP_HEALTH_CHECKS,
            get(list_health_checks).post(create_health_check),
        )
        .layer(axum::middleware::from_fn(
            sdkwork_routes_deploy_common::pagination::validate_pagination_query,
        ))
        .with_state(AppState { api })
}

#[derive(Debug, Deserialize)]
struct PageQuery {
    #[serde(default = "default_page")]
    page: i32,
    #[serde(default = "default_page_size")]
    page_size: i32,
}

#[derive(Debug, Deserialize)]
struct EnvVariableListQuery {
    environment: Option<String>,
}

fn default_page() -> i32 {
    1
}

fn default_page_size() -> i32 {
    20
}

/// Lists the cloud accounts the caller may bind a zone or certificate to.
///
/// Doubles as the console's "已存在则复用" pre-check: queried with the family the
/// form is configuring, a non-empty page means the credential fields can be skipped
/// in favour of pinning an account that already exists.
async fn list_cloud_accounts(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Query(query): Query<ListCloudAccountsQuery>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let page = state.api.list_cloud_accounts(&context, &query).await?;
            ok_json(envelope::cloud_account_page(
                page,
                query.page,
                query.page_size,
            ))
        }
        .await,
    )
}

/// Registers a DNS cloud account, or reuses the caller's existing one.
///
/// Answers `201` either way, because the endpoint is idempotent and the caller's
/// next step is identical. The body's `reused` flag is what the console reports
/// ("已存在，直接复用" versus "已创建"), so a `201` here never claims a row was
/// inserted when one was merely found.
async fn create_cloud_account(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Json(request): Json<CreateCloudAccountRequest>,
) -> Response {
    finish_created_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let registration = state.api.create_cloud_account(&context, &request).await?;
            ok_json(envelope::resource(registration))
        }
        .await,
    )
}

async fn list_domain_zones(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Query(query): Query<ListDomainZonesQuery>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let page = state.api.list_domain_zones(&context, &query).await?;
            ok_json(envelope::domain_zone_page(page))
        }
        .await,
    )
}

async fn create_domain_zone(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Json(request): Json<CreateDomainZoneRequest>,
) -> Response {
    finish_created_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state.api.create_domain_zone(&context, &request).await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

async fn retrieve_domain_zone(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(zone_id): Path<String>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state.api.retrieve_domain_zone(&context, &zone_id).await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

async fn update_domain_zone(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(zone_id): Path<String>,
    Json(request): Json<UpdateDomainZoneRequest>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state
                .api
                .update_domain_zone(&context, &zone_id, &request)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

async fn delete_domain_zone(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(zone_id): Path<String>,
) -> Response {
    finish_no_content(
        &ctx,
        async {
            let context = require_app_context(context)?;
            service_result(state.api.delete_domain_zone(&context, &zone_id).await)
        }
        .await,
    )
}

async fn list_domain_zone_verification_files(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(zone_id): Path<String>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let page = state
                .api
                .list_domain_zone_verification_files(&context, &zone_id)
                .await?;
            ok_json(envelope::verification_file_page(page))
        }
        .await,
    )
}

async fn create_domain_zone_verification_file(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(zone_id): Path<String>,
    Json(request): Json<CreateDomainVerificationFileRequest>,
) -> Response {
    finish_created_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state
                .api
                .create_domain_zone_verification_file(&context, &zone_id, &request)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

async fn delete_domain_zone_verification_file(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((zone_id, file_id)): Path<(String, String)>,
) -> Response {
    finish_no_content(
        &ctx,
        async {
            let context = require_app_context(context)?;
            service_result(
                state
                    .api
                    .delete_domain_zone_verification_file(&context, &zone_id, &file_id)
                    .await,
            )
        }
        .await,
    )
}

async fn check_domain_zone_verification_file(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((zone_id, file_id)): Path<(String, String)>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state
                .api
                .check_domain_zone_verification_file(&context, &zone_id, &file_id)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

async fn list_domain_hostnames(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(zone_id): Path<String>,
    Query(query): Query<PageQuery>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let page = state
                .api
                .list_domain_hostnames(&context, &zone_id, query.page, query.page_size)
                .await?;
            ok_json(envelope::domain_hostname_page(page))
        }
        .await,
    )
}

/// Reads the Zone's synced resolution records, optionally restricted to one
/// hostname. Store-only: the page renders the last sync's snapshot and never
/// waits on a provider.
async fn list_domain_zone_dns_records(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(zone_id): Path<String>,
    Query(query): Query<ListDomainDnsRecordsQuery>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let page = state
                .api
                .list_domain_zone_dns_records(&context, &zone_id, &query)
                .await?;
            ok_json(envelope::domain_dns_record_page(
                page,
                query.page,
                query.page_size,
            ))
        }
        .await,
    )
}

/// Creates one resolution record of any managed type through the Zone's cloud
/// account and joins it to the snapshot.
async fn create_domain_zone_dns_record(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(zone_id): Path<String>,
    Json(request): Json<CreateDomainDnsRecordRequest>,
) -> Response {
    finish_created_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state
                .api
                .create_domain_zone_dns_record(&context, &zone_id, &request)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

/// Replaces one record in place on the provider, then in the snapshot.
async fn update_domain_zone_dns_record(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((zone_id, record_id)): Path<(String, String)>,
    Json(request): Json<UpdateDomainDnsRecordRequest>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state
                .api
                .update_domain_zone_dns_record(&context, &zone_id, &record_id, &request)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

/// Deletes one record on the provider and removes the stored row.
async fn delete_domain_zone_dns_record(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((zone_id, record_id)): Path<(String, String)>,
) -> Response {
    finish_no_content(
        &ctx,
        async {
            let context = require_app_context(context)?;
            service_result(
                state
                    .api
                    .delete_domain_zone_dns_record(&context, &zone_id, &record_id)
                    .await,
            )
        }
        .await,
    )
}

/// Pauses one record (暂停解析) or resumes it.
async fn set_domain_zone_dns_record_status(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((zone_id, record_id)): Path<(String, String)>,
    Json(request): Json<DomainDnsRecordStatusRequest>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state
                .api
                .set_domain_zone_dns_record_status(&context, &zone_id, &record_id, &request)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

/// Asks public DNS whether one stored record actually answers.
///
/// A command rather than a read: it has a side effect (the row's verification
/// state and timestamp are stored), and it deliberately does not require a
/// cloud account — a zone with no bound provider can still have its stored
/// record checked against the public DNS, which is exactly the case where the
/// operator most needs the answer.
async fn verify_domain_zone_dns_record(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((zone_id, record_id)): Path<(String, String)>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state
                .api
                .verify_domain_zone_dns_record(&context, &zone_id, &record_id)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

/// Re-reads the Zone's inventory through its cloud account and replaces the
/// stored snapshot. Idempotent in effect — two syncs replace the snapshot with
/// equivalent answers — so the route carries the same contract as the other
/// idempotent writes.
async fn sync_domain_zone_dns_records(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(zone_id): Path<String>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state
                .api
                .sync_domain_zone_dns_records(&context, &zone_id)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

async fn create_domain_hostname(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(zone_id): Path<String>,
    Json(request): Json<CreateDomainHostnameRequest>,
) -> Response {
    finish_created_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state
                .api
                .create_domain_hostname(&context, &zone_id, &request)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

/// Declares whatever hostnames are missing and reports each one's ownership
/// state, so an order covering `N` names costs one round trip instead of `2N`.
///
/// This is the answer-shaped half of the domain API: the caller states the SAN
/// list it wants to be issued for and reads back what is proven, rather than
/// driving `create` + `verify` per name and assembling the result itself.
async fn ensure_domain_hostname_claims(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(zone_id): Path<String>,
    Json(request): Json<EnsureDomainHostnameClaimsRequest>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let claims = state
                .api
                .ensure_domain_hostname_claims(&context, &zone_id, &request)
                .await?;
            // The batch DTO already is the wire shape (`data.items`), so this
            // endpoint needs no envelope mapping — unlike the item/page helpers
            // above, there is no domain concept to translate here.
            ok_json(claims)
        }
        .await,
    )
}

async fn retrieve_domain_hostname(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((zone_id, hostname_id)): Path<(String, String)>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state
                .api
                .retrieve_domain_hostname(&context, &zone_id, &hostname_id)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

async fn update_domain_hostname(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((zone_id, hostname_id)): Path<(String, String)>,
    Json(request): Json<UpdateDomainHostnameRequest>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state
                .api
                .update_domain_hostname(&context, &zone_id, &hostname_id, &request)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

async fn delete_domain_hostname(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((zone_id, hostname_id)): Path<(String, String)>,
) -> Response {
    finish_no_content(
        &ctx,
        async {
            let context = require_app_context(context)?;
            service_result(
                state
                    .api
                    .delete_domain_hostname(&context, &zone_id, &hostname_id)
                    .await,
            )
        }
        .await,
    )
}

async fn verify_domain_hostname(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((zone_id, hostname_id)): Path<(String, String)>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state
                .api
                .verify_domain_hostname(&context, &zone_id, &hostname_id)
                .await?;
            ok_json(envelope::domain_verify(item))
        }
        .await,
    )
}

/// Parse the `If-Match` header as a strong entity tag carrying a decimal
/// version number. Rejects wildcards (`*`) and weak entity tags (`W/"..."`).
pub(crate) fn parse_if_match(
    headers: &HeaderMap,
) -> Result<i64, sdkwork_deploy_contract::DeployServiceError> {
    let raw = required_header(headers, "if-match")?;
    let tagged = raw
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .ok_or_else(|| {
            sdkwork_deploy_contract::DeployServiceError::validation(
                "If-Match must be a strong entity tag (quoted decimal version)",
            )
        })?;
    tagged.parse::<i64>().map_err(|_| {
        sdkwork_deploy_contract::DeployServiceError::validation(
            "If-Match must be a decimal version number",
        )
    })
}

async fn update_app_composition(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(params): Path<HashMap<String, String>>,
    headers: HeaderMap,
    Json(request): Json<UpdateAppCompositionRequest>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let app_id = params.get("appId").cloned().ok_or_else(|| {
                sdkwork_deploy_contract::DeployServiceError::validation("appId is required")
            })?;
            let expected_version = parse_if_match(&headers)?;
            let idempotency_key = required_header(&headers, "idempotency-key")?;
            let result = state
                .api
                .update_app_composition(
                    &context,
                    &app_id,
                    expected_version,
                    &idempotency_key,
                    &request,
                )
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn activate_app(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(params): Path<HashMap<String, String>>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let app_id = params.get("appId").cloned().ok_or_else(|| {
                sdkwork_deploy_contract::DeployServiceError::validation("appId is required")
            })?;
            let item = state.api.activate_app(&context, &app_id).await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

async fn pause_app(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(params): Path<HashMap<String, String>>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let app_id = params.get("appId").cloned().ok_or_else(|| {
                sdkwork_deploy_contract::DeployServiceError::validation("appId is required")
            })?;
            let item = state.api.pause_app(&context, &app_id).await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

/// `GET /app/v3/api/apps/{appId}/readiness` — derived per-stage readiness.
async fn app_factory_readiness(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(params): Path<HashMap<String, String>>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let app_id = params.get("appId").cloned().ok_or_else(|| {
                sdkwork_deploy_contract::DeployServiceError::validation("appId is required")
            })?;
            let item = state.api.app_factory_readiness(&context, &app_id).await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

/// `POST /app/v3/api/apps/{appId}/uninstall` — forward-only uninstall.
///
/// The `Idempotency-Key` header is required for the same reason every other
/// command requires one (`API_SPEC.md` section 15.4): a retried uninstall must be
/// recognisable as the same request. The durable stage column makes the replay
/// land on the same state even when the key is fresh.
async fn uninstall_app(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(params): Path<HashMap<String, String>>,
    headers: HeaderMap,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let app_id = params.get("appId").cloned().ok_or_else(|| {
                sdkwork_deploy_contract::DeployServiceError::validation("appId is required")
            })?;
            let idempotency_key = required_header(&headers, "idempotency-key")?;
            let item = state
                .api
                .uninstall_app(&context, &app_id, &idempotency_key)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

async fn list_artifacts(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Query(query): Query<PageQuery>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let page = state
                .api
                .list_artifacts(&context, query.page, query.page_size)
                .await?;
            ok_json(envelope::artifact_page(page, query.page, query.page_size))
        }
        .await,
    )
}

async fn create_artifact(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Json(request): Json<CreateArtifactRequest>,
) -> Response {
    finish_created_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state.api.create_artifact(&context, &request).await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

async fn retrieve_artifact(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(artifact_id): Path<String>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state.api.retrieve_artifact(&context, &artifact_id).await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

async fn retain_artifact(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(artifact_id): Path<String>,
) -> Response {
    finish_no_content(
        &ctx,
        async {
            let context = require_app_context(context)?;
            service_result(state.api.retain_artifact(&context, &artifact_id).await)
        }
        .await,
    )
}

async fn list_env_variables(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
    Query(query): Query<EnvVariableListQuery>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let page = state
                .api
                .list_env_variables(&context, &app_id, query.environment.as_deref())
                .await?;
            ok_json(envelope::env_variable_page(page))
        }
        .await,
    )
}

async fn create_env_variable(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
    Json(request): Json<CreateEnvVariableRequest>,
) -> Response {
    finish_created_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state
                .api
                .create_env_variable(&context, &app_id, &request)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

async fn list_certificates(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Query(query): Query<PageQuery>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let page = state
                .api
                .list_certificates(&context, query.page, query.page_size)
                .await?;
            ok_json(envelope::certificate_page(
                page,
                query.page,
                query.page_size,
            ))
        }
        .await,
    )
}

async fn create_certificate(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    headers: HeaderMap,
    Json(request): Json<CreateCertificateRequest>,
) -> Response {
    finish_created_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let idempotency_key = required_header(&headers, "idempotency-key")?;
            let item = state
                .api
                .create_certificate(&context, &idempotency_key, &request)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

async fn retrieve_certificate(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(certificate_id): Path<String>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state
                .api
                .retrieve_certificate(&context, &certificate_id)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

/// Changes the operator-editable settings of a managed certificate.
///
/// A PATCH rather than a PUT: every member is optional and an omitted one keeps
/// its stored value, so a console form that edits one field cannot silently reset
/// the others. The editable set lives in the contract
/// ([`UpdateCertificateRequest`]); the handler only transports it.
async fn update_certificate(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(certificate_id): Path<String>,
    Json(request): Json<UpdateCertificateRequest>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state
                .api
                .update_certificate(&context, &certificate_id, &request)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

/// The tenant's CA accounts.
///
/// Tenant-level, not per user: every certificate of the tenant is issued under one
/// of these, which is why the console shows them as a shared prerequisite rather
/// than "my account".
async fn list_acme_accounts(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Query(query): Query<PageQuery>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let page = state
                .api
                .list_acme_accounts(&context, query.page, query.page_size)
                .await?;
            ok_json(envelope::offset_page(
                page.items,
                query.page,
                query.page_size,
                page.total,
            ))
        }
        .await,
    )
}

/// Registers one CA account for the tenant.
///
/// Refused when the tenant already has an active account for the same CA profile:
/// order creation prefers one of them by profile and recency, so a second active
/// row would make the effective account depend on insertion order.
async fn create_acme_account(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Json(request): Json<CreateAcmeAccountRequest>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state.api.create_acme_account(&context, &request).await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

/// The tenant's revoked certificates, newest revocation first.
async fn list_revoked_certificates(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Query(query): Query<PageQuery>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let page = state
                .api
                .list_revoked_certificates(&context, query.page, query.page_size)
                .await?;
            ok_json(envelope::offset_page(
                page.items,
                query.page,
                query.page_size,
                page.total,
            ))
        }
        .await,
    )
}

/// Revokes a certificate at its authority, then retires it here.
///
/// The authority is told first: a refusal leaves the certificate serving, so the
/// operator can retry instead of discovering later that a row claims a revocation the
/// CA never performed.
async fn revoke_certificate(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(certificate_id): Path<String>,
    Json(request): Json<RevokeCertificateRequest>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state
                .api
                .revoke_certificate(&context, &certificate_id, &request)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

/// What the deployment's issuance engine is configured to do.
async fn read_acme_account_environment(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state.api.acme_account_environment(&context).await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

/// Moves one certificate onto another CA account.
///
/// Refused while an order is in flight (it belongs to the old account), when the
/// target is not this tenant's active account, and when nothing would change.
async fn rebind_certificate_account(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(certificate_id): Path<String>,
    Json(request): Json<RebindCertificateAccountRequest>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state
                .api
                .rebind_certificate_account(&context, &certificate_id, &request)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

/// Changes one CA account's status or contact address.
///
/// Disabling is how an operator retires a wrong profile; re-activating is refused
/// while another account of the same profile is active, because order creation
/// would then have two candidates and pick by recency.
async fn update_acme_account(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(account_id): Path<String>,
    Json(request): Json<UpdateAcmeAccountRequest>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state
                .api
                .update_acme_account(&context, &account_id, &request)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

/// Turns a certificate's name resolution on or off.
///
/// The response is the state that was persisted, not an echo of the request: the
/// edge obeys what `state.json` says, and a console that rendered the request
/// would show a switch position nobody stored.
async fn update_certificate_activation(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(certificate_id): Path<String>,
    Json(request): Json<UpdateCertificateActivationRequest>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state
                .api
                .update_certificate_activation(&context, &certificate_id, &request)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

/// Downloads the public certificate bundle. The response is JSON because the
/// generated SDK transports the bounded ZIP as base64; `no-store` keeps the
/// certificate snapshot out of shared HTTP caches.
async fn retrieve_certificate_artifact(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(certificate_id): Path<String>,
) -> Response {
    let mut response = finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state
                .api
                .retrieve_certificate_artifact(&context, &certificate_id)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    );
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

async fn delete_certificate(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(certificate_id): Path<String>,
) -> Response {
    finish_no_content(
        &ctx,
        async {
            let context = require_app_context(context)?;
            service_result(
                state
                    .api
                    .delete_certificate(&context, &certificate_id)
                    .await,
            )
        }
        .await,
    )
}

/// Manual DNS-01 instructions for the certificate's current order.
///
/// The values are public ACME proofs, so returning them here exposes nothing DNS
/// itself does not; the console renders them for copy-and-paste and for the
/// operator's own visibility check.
async fn list_certificate_challenges(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(certificate_id): Path<String>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state
                .api
                .list_certificate_challenges(&context, &certificate_id)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

/// Releases a parked manual presentation so the worker validates it.
///
/// A command rather than a state write: the operator asserts "the records are
/// published", the durable release is recorded once, and repeating the call is a
/// retry that answers `accepted: false` instead of failing.
async fn verify_certificate_challenge(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(certificate_id): Path<String>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state
                .api
                .verify_certificate_challenge(&context, &certificate_id)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

/// Reports whether the operator's TXT values are visible, without releasing.
///
/// Read-only: it records nothing and never asks the CA to validate, so the
/// console can offer a "check DNS" action that costs no validation allowance.
async fn check_certificate_challenge(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(certificate_id): Path<String>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state
                .api
                .check_certificate_challenge(&context, &certificate_id)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

/// Re-arms the Drive archive of one certificate's served version.
///
/// An idempotent command: `Idempotency-Key` is required for the same reason every
/// other command here requires it — a retried request must not produce a second
/// effect — and the header is not inspected further because re-arming is itself
/// idempotent (the handler answers `accepted: false` when there is nothing to
/// retry). No request body: which certificate is the only input, and where its
/// material belongs is decided by the control plane, not by the caller.
async fn retry_certificate_archive(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    headers: HeaderMap,
    Path(certificate_id): Path<String>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            required_header(&headers, "idempotency-key")?;
            let item = state
                .api
                .retry_certificate_archive(&context, &certificate_id)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

async fn renew_certificate(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(certificate_id): Path<String>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state
                .api
                .renew_certificate(&context, &certificate_id)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

/// Re-reads one certificate's current state.
///
/// A command (`POST`) rather than a `GET` because the console calls it as an
/// explicit "refresh" action and because it is the place a later revision will
/// reconcile CA-side state; it changes nothing today, which is why it answers
/// with the same resource envelope as `retrieve`.
async fn refresh_certificate(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(certificate_id): Path<String>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state
                .api
                .refresh_certificate(&context, &certificate_id)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

/// Renewal history for one certificate.///
/// Returns the paged SDKWork envelope rather than a bare payload, so no
/// `ok_json` passthrough is involved here and nothing needs an envelope mapping
/// exemption.
async fn list_certificate_renewals(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(certificate_id): Path<String>,
    Query(query): Query<PageQuery>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let page = state
                .api
                .list_certificate_renewals(&context, &certificate_id, query.page, query.page_size)
                .await?;
            ok_json(envelope::certificate_renewal_page(
                page,
                query.page,
                query.page_size,
            ))
        }
        .await,
    )
}

async fn list_health_checks(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let page = state.api.list_health_checks(&context, &app_id).await?;
            ok_json(envelope::health_check_page(page))
        }
        .await,
    )
}

async fn create_health_check(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
    Json(request): Json<CreateHealthCheckRequest>,
) -> Response {
    finish_created_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state
                .api
                .create_health_check(&context, &app_id, &request)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

async fn create_upload_session(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Json(request): Json<CreateDeployUploadSessionRequest>,
) -> Response {
    finish_created_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state.api.create_upload_session(&context, &request).await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

async fn retrieve_upload_session(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(upload_session_id): Path<String>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state
                .api
                .retrieve_upload_session(&context, &upload_session_id)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

async fn complete_upload_session(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(upload_session_id): Path<String>,
    Json(request): Json<CompleteDeployUploadSessionRequest>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state
                .api
                .complete_upload_session(&context, &upload_session_id, &request)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

async fn cancel_upload_session(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(upload_session_id): Path<String>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state
                .api
                .cancel_upload_session(&context, &upload_session_id)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn if_match_accepts_decimal_strong_entity_tag() {
        let mut headers = HeaderMap::new();
        headers.insert("if-match", "\"42\"".parse().unwrap());
        assert_eq!(parse_if_match(&headers).unwrap(), 42);
    }

    #[test]
    fn if_match_rejects_wildcard_and_weak_entity_tags() {
        for value in ["*", "W/\"42\"", "not-a-version"] {
            let mut headers = HeaderMap::new();
            headers.insert("if-match", value.parse().unwrap());
            assert!(parse_if_match(&headers).is_err());
        }
    }

    #[test]
    fn composition_precondition_headers_are_required() {
        let headers = HeaderMap::new();
        assert!(parse_if_match(&headers)
            .expect_err("If-Match must be required")
            .to_string()
            .contains("if-match header is required"));
        assert!(required_header(&headers, "idempotency-key")
            .expect_err("Idempotency-Key must be required")
            .to_string()
            .contains("idempotency-key header is required"));
    }
}
