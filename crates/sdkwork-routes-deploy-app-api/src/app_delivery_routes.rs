//! Unified app delivery route handlers (REQ-2026-0002): apps, platform
//! targets, source repositories, build templates, builds, packages, releases,
//! channels, rollouts, deployments, and signing identities.

use std::collections::HashMap;

use axum::{
    extract::{Path, Query, RawQuery, State},
    http::HeaderMap,
    response::Response,
    routing::{get, patch, post, put},
    Extension, Json, Router,
};
use sdkwork_deploy_contract::{
    BindAppSourceSpecSourceRequest, ChannelReleasePublishCommandRequest,
    CreateAppDatabaseMigrationRequest, CreateAppDatabaseProfileRequest, CreateAppDeploymentRequest,
    CreateAppEnvironmentRequest, CreateAppReleaseRequest, CreateAppRequest,
    CreateAppSourceSpecRequest, CreateBuildRequest, CreateBuildTemplateRequest,
    CreateCdnDomainRequest, CreateChannelDirectUploadPlanRequest, CreateChannelReleaseRequest,
    CreatePlatformTargetRequest, CreateSigningIdentityRequest, CreateSourceRepositoryRequest,
    DecideCapabilityReviewRequest, DeployAppRequestContext, ListAppResourceLinksQuery,
    ListAppsQuery, ListCapabilityReviewsQuery, ListCapabilityRevisionsQuery, PromoteChannelRequest,
    PromoteEnvironmentRequest, RegisterPackageRequest, ReplaceAppCapabilityRequest,
    SubmitCapabilityReviewRequest, TransitionChannelReleaseRequest,
    UpdateAppDatabaseProfileRequest, UpdateAppEnvironmentRequest, UpdateAppReleaseStatusRequest,
    UpdateAppRemixRequest, UpdateAppRequest, UpdateAppSourceRequest, UpdateAppSourceSpecRequest,
    UpdateBuildStateRequest, UpdateCdnDomainRequest, UpsertAppResourceLinkRequest, UsageEventQuery,
    VmDeploymentDispatchRequest, VmDeploymentObservationRequest,
};
use sdkwork_routes_deploy_common::{
    app_kind_filter, envelope, finish_api_json, finish_created_api_json, finish_no_content,
    ok_json, service_result,
};
use sdkwork_web_core::WebRequestContext;
use serde::Deserialize;

use crate::{
    auth::require_app_context,
    paths,
    routes::{parse_if_match, required_header, AppState},
};

#[derive(Deserialize)]
struct PageQuery {
    page: Option<i32>,
    page_size: Option<i32>,
}

#[derive(Deserialize)]
struct ChannelReleaseListQuery {
    page: Option<i32>,
    page_size: Option<i32>,
    environment: Option<String>,
}

fn page_values(query: &PageQuery) -> (i32, i32) {
    (query.page.unwrap_or(1), query.page_size.unwrap_or(20))
}

/// Composable unified app delivery router block.
pub fn build_app_delivery_router() -> Router<AppState> {
    Router::<AppState>::new()
        .route(paths::APPS, get(list_apps).post(create_app))
        .route(paths::APP, get(retrieve_app).patch(update_app))
        .route(paths::APP_DOMAINS, get(list_app_domains))
        .route(
            paths::APP_PLATFORM_TARGETS,
            get(list_platform_targets).post(create_platform_target),
        )
        .route(paths::APP_PLATFORM_TARGET, get(retrieve_platform_target))
        .route(
            paths::APP_SOURCE_REPOSITORIES,
            get(list_source_repositories).post(create_source_repository),
        )
        .route(
            paths::APP_SOURCE_REPOSITORY,
            get(retrieve_source_repository),
        )
        .route(
            paths::BUILD_TEMPLATES,
            get(list_build_templates).post(create_build_template),
        )
        .route(paths::BUILD_TEMPLATE, get(retrieve_build_template))
        .route(paths::APP_BUILDS, get(list_builds).post(create_build))
        .route(paths::APP_BUILD, get(retrieve_build))
        .route(paths::APP_BUILD_STATE, patch(update_build_state))
        .route(
            paths::APP_PACKAGES,
            get(list_packages).post(register_package),
        )
        .route(paths::APP_PACKAGE, get(retrieve_package))
        .route(
            paths::APP_RELEASES,
            get(list_app_releases).post(create_app_release),
        )
        .route(
            paths::APP_RELEASE,
            get(retrieve_app_release).patch(update_app_release_status),
        )
        .route(
            paths::APP_CHANNEL_RELEASES,
            get(list_channel_releases).post(create_channel_release),
        )
        .route(
            paths::APP_CHANNEL_RELEASE,
            get(retrieve_channel_release).patch(transition_channel_release),
        )
        .route(
            paths::APP_CHANNEL_RELEASE_PUBLISH_COMMANDS,
            post(publish_channel_release),
        )
        .route(
            paths::APP_CHANNEL_DIRECT_UPLOAD_PLANS,
            post(plan_channel_direct_upload),
        )
        .route(paths::APP_CHANNELS, get(list_channels))
        .route(paths::APP_CHANNEL, get(retrieve_channel))
        .route(paths::APP_CHANNEL_PROMOTIONS, post(promote_channel))
        .route(paths::APP_CHANNEL_ROLLOUTS, get(list_channel_rollouts))
        .route(
            paths::APP_DEPLOYMENTS,
            get(list_app_deployments).post(create_app_deployment),
        )
        .route(paths::APP_DEPLOYMENT, get(retrieve_app_deployment))
        .route(
            paths::APP_DEPLOYMENT_VM_DISPATCH,
            post(dispatch_vm_deployment),
        )
        .route(
            paths::APP_DEPLOYMENT_VM_OBSERVATIONS,
            post(report_vm_deployment_observation),
        )
        .route(
            paths::SIGNING_IDENTITIES,
            get(list_signing_identities).post(create_signing_identity),
        )
        .route(paths::SIGNING_IDENTITY, get(retrieve_signing_identity))
        .route(paths::USAGE_EVENTS, get(list_usage_events))
        .route(
            paths::APP_CDN_DOMAINS,
            get(list_cdn_domains).post(create_cdn_domain),
        )
        .route(paths::APP_CDN_DOMAIN, patch(update_cdn_domain))
        .route(
            paths::APP_STORAGE_SNAPSHOTS,
            get(list_app_storage_snapshots),
        )
        .route(
            paths::APP_DATABASE_PROFILES,
            get(list_app_database_profiles).post(create_app_database_profile),
        )
        .route(
            paths::APP_DATABASE_PROFILE,
            get(retrieve_app_database_profile).patch(update_app_database_profile),
        )
        .route(
            paths::APP_DATABASE_MIGRATIONS,
            get(list_app_database_migrations).post(create_app_database_migration),
        )
        .route(
            paths::APP_DATABASE_MIGRATION,
            get(retrieve_app_database_migration),
        )
        .route(
            paths::APP_ENVIRONMENTS,
            get(list_app_environments).post(create_app_environment),
        )
        .route(
            paths::APP_ENVIRONMENT,
            get(retrieve_app_environment).patch(update_app_environment),
        )
        .route(
            paths::APP_ENVIRONMENT_PROMOTIONS,
            get(list_environment_promotions).post(promote_environment),
        )
        .route(
            paths::APP_SOURCE_SPECS,
            get(list_app_source_specs).post(create_app_source_spec),
        )
        .route(
            paths::APP_SOURCE_SPEC,
            get(retrieve_app_source_spec)
                .patch(update_app_source_spec)
                .delete(delete_app_source_spec),
        )
        .route(
            paths::APP_SOURCE_SPEC_SOURCE,
            put(bind_app_source_spec_source),
        )
        .route(
            paths::APP_SOURCE,
            get(retrieve_app_source)
                .put(update_app_source)
                .delete(delete_app_source),
        )
        .route(paths::APP_SOURCE_VALIDATE, post(validate_app_source))
        .route(
            paths::APP_REMIX,
            get(retrieve_app_remix).put(update_app_remix),
        )
        .route(
            paths::APP_RESOURCE_LINKS,
            get(list_app_resource_links).put(upsert_app_resource_link),
        )
        .route(
            paths::APP_RESOURCE_LINK,
            axum::routing::delete(delete_app_resource_link),
        )
        .route(
            paths::APP_CAPABILITY,
            get(get_app_capability).put(put_app_capability),
        )
        .route(
            paths::APP_CAPABILITY_REVIEWS,
            get(list_app_capability_reviews),
        )
        .route(
            paths::APP_CAPABILITY_SUBMIT,
            post(submit_app_capability_review),
        )
        .route(
            paths::APP_CAPABILITY_REVIEW_DECISION,
            put(decide_app_capability_review),
        )
        .route(
            paths::APP_CAPABILITY_REVISIONS,
            get(list_app_capability_revisions),
        )
        .route(
            paths::APP_CAPABILITY_REVISION,
            get(get_app_capability_revision),
        )
}

// -- application capability document ---------------------------------------

async fn get_app_capability(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state.api.get_app_capability(&context, &app_id).await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

async fn put_app_capability(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
    Json(request): Json<ReplaceAppCapabilityRequest>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state
                .api
                .put_app_capability(&context, &app_id, &request)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

async fn submit_app_capability_review(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
    Json(request): Json<SubmitCapabilityReviewRequest>,
) -> Response {
    finish_created_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state
                .api
                .submit_app_capability_review(&context, &app_id, &request)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

async fn list_app_capability_reviews(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
    Query(query): Query<ListCapabilityReviewsQuery>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let page = state
                .api
                .list_app_capability_reviews(&context, &app_id, &query)
                .await?;
            ok_json(envelope::app_capability_review_page(page))
        }
        .await,
    )
}

async fn decide_app_capability_review(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(params): Path<HashMap<String, String>>,
    Json(request): Json<DecideCapabilityReviewRequest>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let app_id = params.get("appId").cloned().ok_or_else(|| {
                sdkwork_deploy_contract::DeployServiceError::validation("appId is required")
            })?;
            let review_id = params.get("reviewId").cloned().ok_or_else(|| {
                sdkwork_deploy_contract::DeployServiceError::validation("reviewId is required")
            })?;
            let item = state
                .api
                .decide_app_capability_review(&context, &app_id, &review_id, &request)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

async fn list_app_capability_revisions(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
    Query(query): Query<ListCapabilityRevisionsQuery>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let page = state
                .api
                .list_app_capability_revisions(&context, &app_id, &query)
                .await?;
            ok_json(envelope::app_capability_revision_page(page))
        }
        .await,
    )
}

async fn get_app_capability_revision(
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
            let revision_id = params.get("revisionId").cloned().ok_or_else(|| {
                sdkwork_deploy_contract::DeployServiceError::validation("revisionId is required")
            })?;
            let item = state
                .api
                .get_app_capability_revision(&context, &app_id, &revision_id)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

// -- application account bindings ------------------------------------------

async fn list_app_resource_links(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
    Query(query): Query<ListAppResourceLinksQuery>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let page = state
                .api
                .list_app_resource_links(&context, &app_id, &query)
                .await?;
            ok_json(envelope::app_resource_link_page(page))
        }
        .await,
    )
}

/// Bind an account, or replace the binding this request addresses.
///
/// `PUT` on the collection rather than `POST`, because the operation is an
/// explicit upsert (API_SPEC §15.4: "upsert behavior MUST be explicit and must not
/// be hidden behind a normal create operation"). Repeating the same request
/// converges on the same row, so the operation needs no `Idempotency-Key` — the
/// address is the idempotency key.
async fn upsert_app_resource_link(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
    Json(request): Json<UpsertAppResourceLinkRequest>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let item = state
                .api
                .upsert_app_resource_link(&context, &app_id, &request)
                .await?;
            ok_json(envelope::resource(item))
        }
        .await,
    )
}

async fn delete_app_resource_link(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(params): Path<HashMap<String, String>>,
) -> Response {
    finish_no_content(
        &ctx,
        async {
            let context = require_app_context(context)?;
            // Read by name, like the source-spec handlers: the route table is
            // generated from the OpenAPI path, so a renamed segment is a visible
            // miss instead of a positional shift.
            let app_id = params.get("appId").cloned().ok_or_else(|| {
                sdkwork_deploy_contract::DeployServiceError::validation("appId is required")
            })?;
            let resource_link_id = params.get("resourceLinkId").cloned().ok_or_else(|| {
                sdkwork_deploy_contract::DeployServiceError::validation(
                    "resourceLinkId is required",
                )
            })?;
            service_result(
                state
                    .api
                    .delete_app_resource_link(&context, &app_id, &resource_link_id)
                    .await,
            )
        }
        .await,
    )
}

// -- source specs ----------------------------------------------------------

#[derive(Deserialize)]
struct SourceSpecQuery {
    /// `None` lists every environment; the console passes one when it is
    /// showing a single environment's routing table.
    environment: Option<String>,
}

/// Reads `appId`/`specId` out of the matched path.
///
/// A `HashMap` rather than a tuple extractor for the same reason
/// `update_app_composition` uses one: the route table is generated from the
/// OpenAPI paths, so the parameter names are the contract's and reading them by
/// name keeps a renamed path segment a compile-time-visible miss instead of a
/// silent positional shift.
fn source_spec_path(
    params: &HashMap<String, String>,
) -> Result<(String, String), sdkwork_deploy_contract::DeployServiceError> {
    let app_id = params.get("appId").cloned().ok_or_else(|| {
        sdkwork_deploy_contract::DeployServiceError::validation("appId is required")
    })?;
    let spec_id = params.get("specId").cloned().ok_or_else(|| {
        sdkwork_deploy_contract::DeployServiceError::validation("specId is required")
    })?;
    Ok((app_id, spec_id))
}

async fn list_app_source_specs(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
    Query(query): Query<SourceSpecQuery>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .list_app_source_specs(&context, &app_id, query.environment.as_deref())
                .await?;
            ok_json(envelope::source_spec_page(result))
        }
        .await,
    )
}

async fn create_app_source_spec(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
    headers: HeaderMap,
    Json(request): Json<CreateAppSourceSpecRequest>,
) -> Response {
    finish_created_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            // `apps.sourceSpecs.create` is declared `x-sdkwork-idempotent` and
            // `IdempotencyKeyParam` is `required: true`. Validated here and
            // forwarded to the repository, which replays the row the first
            // attempt wrote; validating without forwarding is what turns a retry
            // into a 409 on `uk_deploy_app_source_spec_key`.
            let idempotency_key = required_header(&headers, "idempotency-key")?;
            let result = state
                .api
                .create_app_source_spec(&context, &app_id, &idempotency_key, &request)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn retrieve_app_source_spec(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(params): Path<HashMap<String, String>>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let (app_id, spec_id) = source_spec_path(&params)?;
            let result = state
                .api
                .retrieve_app_source_spec(&context, &app_id, &spec_id)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn update_app_source_spec(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(params): Path<HashMap<String, String>>,
    headers: HeaderMap,
    Json(request): Json<UpdateAppSourceSpecRequest>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let (app_id, spec_id) = source_spec_path(&params)?;
            // The precondition is the *spec's* version, not the app's: the
            // console reads it from `AppSourceSpecResponse.version`, whereas the
            // app version is only ever observed on a composition response. The
            // parameter is declared inline for exactly that reason — the shared
            // `IfMatchParam` documents itself as the app version.
            let expected_version = parse_if_match(&headers)?;
            let result = state
                .api
                .update_app_source_spec(&context, &app_id, &spec_id, expected_version, &request)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn delete_app_source_spec(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(params): Path<HashMap<String, String>>,
) -> Response {
    finish_no_content(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let (app_id, spec_id) = source_spec_path(&params)?;
            service_result(
                state
                    .api
                    .delete_app_source_spec(&context, &app_id, &spec_id)
                    .await,
            )
        }
        .await,
    )
}

async fn bind_app_source_spec_source(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(params): Path<HashMap<String, String>>,
    Json(request): Json<BindAppSourceSpecSourceRequest>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let (app_id, spec_id) = source_spec_path(&params)?;
            let result = state
                .api
                .bind_app_source_spec_source(&context, &app_id, &spec_id, &request)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

// -- apps ------------------------------------------------------------------

async fn list_apps(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Query(query): Query<ListAppsQuery>,
    RawQuery(raw_query): RawQuery,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            // The query is forwarded whole rather than unpacked into
            // `page`/`page_size` here: the ownership/endpoint facets are part of
            // the caller's request, and `ListAppsQuery` carries the defaulting.
            // `app_kind` is multi-valued, which `serde_urlencoded` cannot bind
            // to a struct field, so it is read from the raw query and filled in
            // here. Note that the *served* `/openapi.json` drops authored
            // parameters from `.list` routes, so this extractor — not the YAML —
            // is what actually accepts the parameters.
            let mut query = query;
            query.app_kind = app_kind_filter(raw_query.as_deref())?;
            let result = state.api.list_apps(&context, &query).await?;
            ok_json(envelope::app_page(result))
        }
        .await,
    )
}

async fn create_app(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    headers: HeaderMap,
    Json(request): Json<CreateAppRequest>,
) -> Response {
    finish_created_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            // `apps.create` is declared `x-sdkwork-idempotent: true` and
            // `IdempotencyKeyParam` is `required: true`, so the header is
            // validated here (422 naming the header) and forwarded to the
            // repository, which replays the original row for a repeated key
            // instead of colliding on `uk_deploy_app_tenant_slug`.
            let idempotency_key = required_header(&headers, "idempotency-key")?;
            let result = state
                .api
                .create_app(&context, Some(&idempotency_key), &request)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn retrieve_app(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state.api.retrieve_app(&context, &app_id).await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn update_app(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
    Json(request): Json<UpdateAppRequest>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state.api.update_app(&context, &app_id, &request).await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn list_app_domains(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state.api.list_app_domains(&context, &app_id).await?;
            ok_json(envelope::app_domain_page(result))
        }
        .await,
    )
}

// -- platform targets ---------------------------------------------------------

async fn list_platform_targets(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state.api.list_platform_targets(&context, &app_id).await?;
            ok_json(envelope::platform_target_page(result))
        }
        .await,
    )
}

async fn create_platform_target(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
    Json(request): Json<CreatePlatformTargetRequest>,
) -> Response {
    finish_created_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .create_platform_target(&context, &app_id, &request)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn retrieve_platform_target(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((app_id, target_id)): Path<(String, String)>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .retrieve_platform_target(&context, &app_id, &target_id)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

// -- remix source ---------------------------------------------------------------

/// `GET /apps/{appId}/source`
///
/// Answers `200` even when nothing is configured: an application without a source
/// is a `MISSING` answer the console renders as an empty form, not a `404`.
async fn retrieve_app_source(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state.api.retrieve_app_source(&context, &app_id).await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

/// `PUT /apps/{appId}/source` — replace the source (Git or archive).
async fn update_app_source(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
    Json(request): Json<UpdateAppSourceRequest>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .update_app_source(&context, &app_id, &request)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn delete_app_source(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
) -> Response {
    finish_no_content(
        &ctx,
        async {
            let context = require_app_context(context)?;
            service_result(state.api.delete_app_source(&context, &app_id).await)
        }
        .await,
    )
}

/// `POST /apps/{appId}/source/validate` — probe the Git repository and record the
/// verdict.
///
/// Answers the updated source resource (the same shape `GET /source` returns), so
/// the console sees the new `repoStatus`, `lastErrorCode` and derived `readiness`
/// from one call. `422` when the configured source is an archive, `404` when there
/// is no source at all.
async fn validate_app_source(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state.api.validate_app_source(&context, &app_id).await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

// -- remix state ----------------------------------------------------------------

async fn retrieve_app_remix(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state.api.retrieve_app_remix(&context, &app_id).await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

/// `PUT /apps/{appId}/remix` — enable/disable; enabling needs a `READY` source
/// (the service answers `409` naming the readiness reason otherwise).
async fn update_app_remix(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
    Json(request): Json<UpdateAppRemixRequest>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .update_app_remix(&context, &app_id, &request)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

// -- source repositories --------------------------------------------------------

async fn list_source_repositories(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .list_source_repositories(&context, &app_id)
                .await?;
            ok_json(envelope::source_repository_page(result))
        }
        .await,
    )
}

async fn create_source_repository(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
    Json(request): Json<CreateSourceRepositoryRequest>,
) -> Response {
    finish_created_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .create_source_repository(&context, &app_id, &request)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn retrieve_source_repository(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((app_id, repo_id)): Path<(String, String)>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .retrieve_source_repository(&context, &app_id, &repo_id)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

// -- build templates ------------------------------------------------------------

async fn list_build_templates(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Query(query): Query<PageQuery>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let (page, page_size) = page_values(&query);
            let result = state
                .api
                .list_build_templates(&context, page, page_size)
                .await?;
            ok_json(envelope::build_template_page(result))
        }
        .await,
    )
}

async fn create_build_template(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Json(request): Json<CreateBuildTemplateRequest>,
) -> Response {
    finish_created_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state.api.create_build_template(&context, &request).await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn retrieve_build_template(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(template_id): Path<String>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .retrieve_build_template(&context, &template_id)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

// -- builds -------------------------------------------------------------------

async fn list_builds(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
    Query(query): Query<PageQuery>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let (page, page_size) = page_values(&query);
            let result = state
                .api
                .list_builds(&context, &app_id, page, page_size)
                .await?;
            ok_json(envelope::build_page(result))
        }
        .await,
    )
}

async fn create_build(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Json(request): Json<CreateBuildRequest>,
) -> Response {
    finish_created_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state.api.create_build(&context, &request).await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn retrieve_build(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((app_id, build_id)): Path<(String, String)>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .retrieve_build(&context, &app_id, &build_id)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn update_build_state(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((app_id, build_id)): Path<(String, String)>,
    Json(request): Json<UpdateBuildStateRequest>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .update_build_state(&context, &app_id, &build_id, &request)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

// -- packages -----------------------------------------------------------------

async fn list_packages(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
    Query(query): Query<PageQuery>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let (page, page_size) = page_values(&query);
            let result = state
                .api
                .list_packages(&context, &app_id, page, page_size)
                .await?;
            ok_json(envelope::package_page(result))
        }
        .await,
    )
}

async fn register_package(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Json(request): Json<RegisterPackageRequest>,
) -> Response {
    finish_created_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state.api.register_package(&context, &request).await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn retrieve_package(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((app_id, package_id)): Path<(String, String)>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .retrieve_package(&context, &app_id, &package_id)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

// -- releases -------------------------------------------------------------------

async fn list_app_releases(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
    Query(query): Query<PageQuery>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let (page, page_size) = page_values(&query);
            let result = state
                .api
                .list_app_releases(&context, &app_id, page, page_size)
                .await?;
            ok_json(envelope::app_release_page(result))
        }
        .await,
    )
}

async fn list_channel_releases(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
    Query(query): Query<ChannelReleaseListQuery>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let page = query.page.unwrap_or(1);
            let page_size = query.page_size.unwrap_or(20);
            let result = state
                .api
                .list_channel_releases(
                    &context,
                    &app_id,
                    query.environment.as_deref(),
                    page,
                    page_size,
                )
                .await?;
            ok_json(envelope::channel_release_page(result))
        }
        .await,
    )
}

async fn retrieve_channel_release(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((app_id, channel_release_id)): Path<(String, String)>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .retrieve_channel_release(&context, &app_id, &channel_release_id)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn create_channel_release(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
    Json(request): Json<CreateChannelReleaseRequest>,
) -> Response {
    finish_created_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .create_channel_release(&context, &app_id, &request)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn transition_channel_release(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((app_id, channel_release_id)): Path<(String, String)>,
    Json(request): Json<TransitionChannelReleaseRequest>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .transition_channel_release(&context, &app_id, &channel_release_id, &request)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn publish_channel_release(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((app_id, channel_release_id)): Path<(String, String)>,
    Json(request): Json<ChannelReleasePublishCommandRequest>,
) -> Response {
    finish_created_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .publish_channel_release(&context, &app_id, &channel_release_id, &request)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn plan_channel_direct_upload(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
    Json(request): Json<CreateChannelDirectUploadPlanRequest>,
) -> Response {
    finish_created_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .plan_channel_direct_upload(&context, &app_id, &request)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn create_app_release(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Json(request): Json<CreateAppReleaseRequest>,
) -> Response {
    finish_created_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state.api.create_app_release(&context, &request).await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn retrieve_app_release(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((app_id, release_id)): Path<(String, String)>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .retrieve_app_release(&context, &app_id, &release_id)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

// -- channels ---------------------------------------------------------------------

async fn update_app_release_status(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(params): Path<HashMap<String, String>>,
    Json(request): Json<UpdateAppReleaseStatusRequest>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let app_id = params.get("appId").cloned().ok_or_else(|| {
                sdkwork_deploy_contract::DeployServiceError::validation("appId is required")
            })?;
            let release_id = params.get("releaseId").cloned().ok_or_else(|| {
                sdkwork_deploy_contract::DeployServiceError::validation("releaseId is required")
            })?;
            let result = state
                .api
                .update_app_release_status(&context, &app_id, &release_id, request.release_status)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn list_channels(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state.api.list_channels(&context, &app_id).await?;
            ok_json(envelope::channel_page(result))
        }
        .await,
    )
}

async fn retrieve_channel(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((app_id, channel_id)): Path<(String, String)>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .retrieve_channel(&context, &app_id, &channel_id)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn promote_channel(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((app_id, channel_id)): Path<(String, String)>,
    Json(request): Json<PromoteChannelRequest>,
) -> Response {
    finish_created_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .promote_channel(&context, &app_id, &channel_id, &request)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn list_channel_rollouts(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((app_id, channel_id)): Path<(String, String)>,
    Query(query): Query<PageQuery>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let (page, page_size) = page_values(&query);
            let result = state
                .api
                .list_channel_rollouts(&context, &app_id, &channel_id, page, page_size)
                .await?;
            ok_json(envelope::channel_rollout_page(result))
        }
        .await,
    )
}

// -- deployments ---------------------------------------------------------------------

async fn list_app_deployments(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
    Query(query): Query<PageQuery>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let (page, page_size) = page_values(&query);
            let result = state
                .api
                .list_app_deployments(&context, &app_id, page, page_size)
                .await?;
            ok_json(envelope::app_deployment_page(result))
        }
        .await,
    )
}

async fn create_app_deployment(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Json(request): Json<CreateAppDeploymentRequest>,
) -> Response {
    finish_created_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state.api.create_app_deployment(&context, &request).await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn retrieve_app_deployment(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((app_id, deployment_id)): Path<(String, String)>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .retrieve_app_deployment(&context, &app_id, &deployment_id)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn dispatch_vm_deployment(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((app_id, deployment_id)): Path<(String, String)>,
    Json(request): Json<VmDeploymentDispatchRequest>,
) -> Response {
    finish_created_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .dispatch_vm_deployment(&context, &app_id, &deployment_id, &request)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn report_vm_deployment_observation(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((app_id, deployment_id)): Path<(String, String)>,
    Json(request): Json<VmDeploymentObservationRequest>,
) -> Response {
    finish_created_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .report_vm_deployment_observation(&context, &app_id, &deployment_id, &request)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

// -- signing identities ----------------------------------------------------------------

async fn list_signing_identities(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Query(query): Query<PageQuery>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let (page, page_size) = page_values(&query);
            let result = state
                .api
                .list_signing_identities(&context, page, page_size)
                .await?;
            ok_json(envelope::signing_identity_page(result))
        }
        .await,
    )
}

async fn create_signing_identity(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Json(request): Json<CreateSigningIdentityRequest>,
) -> Response {
    finish_created_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .create_signing_identity(&context, &request)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn retrieve_signing_identity(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(identity_id): Path<String>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .retrieve_signing_identity(&context, &identity_id)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

// -- usage metering -----------------------------------------------------------

async fn list_usage_events(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Query(query): Query<UsageEventQuery>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state.api.list_usage_events(&context, &query).await?;
            ok_json(envelope::usage_event_page(result))
        }
        .await,
    )
}

// -- CDN subdomain mappings & storage snapshots (REQ-2026-0003) ----------------

async fn create_cdn_domain(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
    Json(request): Json<CreateCdnDomainRequest>,
) -> Response {
    finish_created_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .create_cdn_domain(&context, &app_id, &request)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn list_cdn_domains(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
    Query(query): Query<PageQuery>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let (page, page_size) = page_values(&query);
            let result = state
                .api
                .list_cdn_domains(&context, &app_id, page, page_size)
                .await?;
            ok_json(envelope::cdn_domain_page(result))
        }
        .await,
    )
}

async fn update_cdn_domain(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((app_id, cdn_domain_id)): Path<(String, String)>,
    Json(request): Json<UpdateCdnDomainRequest>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .update_cdn_domain(&context, &app_id, &cdn_domain_id, &request)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

#[derive(Deserialize)]
struct StorageSnapshotListQuery {
    page: Option<i32>,
    page_size: Option<i32>,
    /// `true` returns the newest gauge per (environment, space, scope) — the
    /// console storage card — instead of the paginated daily history.
    latest: Option<bool>,
}

async fn list_app_storage_snapshots(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
    Query(query): Query<StorageSnapshotListQuery>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            if query.latest.unwrap_or(false) {
                let items = state
                    .api
                    .latest_app_storage_snapshots(&context, &app_id)
                    .await?;
                let total = items.len() as i64;
                return ok_json(envelope::app_storage_snapshot_page(
                    sdkwork_deploy_contract::AppStorageSnapshotPage {
                        items,
                        total,
                        page: 1,
                        page_size: total.max(1) as i32,
                    },
                ));
            }
            let (page, page_size) = page_values(&PageQuery {
                page: query.page,
                page_size: query.page_size,
            });
            let result = state
                .api
                .list_app_storage_snapshots(&context, &app_id, page, page_size)
                .await?;
            ok_json(envelope::app_storage_snapshot_page(result))
        }
        .await,
    )
}

// -- application database structure contract ----------------------------------

async fn create_app_database_profile(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
    Json(request): Json<CreateAppDatabaseProfileRequest>,
) -> Response {
    finish_created_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .create_app_database_profile(&context, &app_id, &request)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn list_app_database_profiles(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
    Query(query): Query<PageQuery>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let (page, page_size) = page_values(&query);
            let result = state
                .api
                .list_app_database_profiles(&context, &app_id, page, page_size)
                .await?;
            ok_json(envelope::app_database_profile_page(result))
        }
        .await,
    )
}

async fn retrieve_app_database_profile(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((app_id, profile_id)): Path<(String, String)>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .retrieve_app_database_profile(&context, &app_id, &profile_id)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn update_app_database_profile(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((app_id, profile_id)): Path<(String, String)>,
    Json(request): Json<UpdateAppDatabaseProfileRequest>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .update_app_database_profile(&context, &app_id, &profile_id, &request)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn create_app_database_migration(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((app_id, profile_id)): Path<(String, String)>,
    Json(request): Json<CreateAppDatabaseMigrationRequest>,
) -> Response {
    finish_created_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .create_app_database_migration(&context, &app_id, &profile_id, &request)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn list_app_database_migrations(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((app_id, profile_id)): Path<(String, String)>,
    Query(query): Query<PageQuery>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let (page, page_size) = page_values(&query);
            let result = state
                .api
                .list_app_database_migrations(&context, &app_id, &profile_id, page, page_size)
                .await?;
            ok_json(envelope::app_database_migration_page(result))
        }
        .await,
    )
}

async fn retrieve_app_database_migration(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((app_id, profile_id, migration_id)): Path<(String, String, String)>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .retrieve_app_database_migration(&context, &app_id, &profile_id, &migration_id)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

// -- application environments and promotion chain ------------------------------

async fn create_app_environment(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
    Json(request): Json<CreateAppEnvironmentRequest>,
) -> Response {
    finish_created_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .create_app_environment(&context, &app_id, &request)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn list_app_environments(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(app_id): Path<String>,
    Query(query): Query<PageQuery>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let (page, page_size) = page_values(&query);
            let result = state
                .api
                .list_app_environments(&context, &app_id, page, page_size)
                .await?;
            ok_json(envelope::app_environment_page(result))
        }
        .await,
    )
}

async fn retrieve_app_environment(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((app_id, environment_id)): Path<(String, String)>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .retrieve_app_environment(&context, &app_id, &environment_id)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn update_app_environment(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((app_id, environment_id)): Path<(String, String)>,
    Json(request): Json<UpdateAppEnvironmentRequest>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .update_app_environment(&context, &app_id, &environment_id, &request)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn promote_environment(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((app_id, environment_id)): Path<(String, String)>,
    Json(request): Json<PromoteEnvironmentRequest>,
) -> Response {
    finish_created_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let result = state
                .api
                .promote_environment(&context, &app_id, &environment_id, &request)
                .await?;
            ok_json(envelope::resource(result))
        }
        .await,
    )
}

async fn list_environment_promotions(
    ctx: WebRequestContext,
    State(state): State<AppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path((app_id, environment_id)): Path<(String, String)>,
    Query(query): Query<PageQuery>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = require_app_context(context)?;
            let (page, page_size) = page_values(&query);
            let result = state
                .api
                .list_environment_promotions(&context, &app_id, &environment_id, page, page_size)
                .await?;
            ok_json(envelope::environment_promotion_page(result))
        }
        .await,
    )
}
