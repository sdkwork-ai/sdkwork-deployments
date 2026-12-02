//! Backend application update target routes.
//!
//! Operator surface for the application update maintenance dialog: maintain one
//! `(platform, architecture)` target per application, publish and roll back
//! versions, and control the rollout without publishing. Every handler requires
//! the backend request context, so the tenant scope comes from the authenticated
//! operator and never from the request body.
//!
//! The collection and the summary are declared before the parameterised
//! `{platform}/{architecture}` route: Axum matches in declaration order, and
//! `summary` would otherwise be captured as a platform name.

use axum::{
    extract::{Path, Query, State},
    response::Response,
    routing::{get, post},
    Extension, Json, Router,
};
use sdkwork_deploy_contract::{
    DeployBackendRequestContext, DeployUpdateTargetsApi, ListUpdateTargetsQuery,
    PublishUpdateReleaseRequest, RollbackUpdateReleaseRequest, UpdateRolloutRequest,
    UpsertUpdateTargetRequest,
};
use sdkwork_routes_deploy_common::{
    envelope, finish_api_json, finish_no_content, ok_json, ApiProblem,
};
use sdkwork_web_core::WebRequestContext;
use std::sync::Arc;

use crate::{auth::require_backend_context, paths};

/// State for the backend update target router.
#[derive(Clone)]
pub struct UpdateTargetsBackendState {
    pub api: Arc<dyn DeployUpdateTargetsApi>,
}

/// Mounts the backend application update target endpoints.
pub fn build_update_targets_backend_router(api: Arc<dyn DeployUpdateTargetsApi>) -> Router {
    Router::new()
        .route(paths::APP_UPDATE_TARGETS, get(list_update_targets))
        .route(
            paths::APP_UPDATE_TARGETS_SUMMARY,
            get(retrieve_update_targets_summary),
        )
        .route(
            paths::APP_UPDATE_TARGET,
            get(retrieve_update_target)
                .put(upsert_update_target)
                .delete(delete_update_target),
        )
        .route(paths::APP_UPDATE_TARGET_RELEASES, get(list_update_releases))
        .route(
            paths::APP_UPDATE_TARGET_RELEASE_PUBLISH,
            post(publish_update_release),
        )
        .route(
            paths::APP_UPDATE_TARGET_RELEASE_ROLLBACK,
            post(rollback_update_release),
        )
        .route(
            paths::APP_UPDATE_TARGET_ROLLOUT,
            post(update_update_rollout),
        )
        .with_state(UpdateTargetsBackendState { api })
}

async fn list_update_targets(
    ctx: WebRequestContext,
    State(state): State<UpdateTargetsBackendState>,
    context: Option<Extension<DeployBackendRequestContext>>,
    Path(app_id): Path<String>,
    Query(query): Query<ListUpdateTargetsQuery>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = context_from(context)?;
            // `envelope::offset_page` normalizes the page itself, so the handler
            // does not need the pagination crate.
            let (page, page_size) = (query.page, query.page_size);
            let result = state
                .api
                .list_update_targets(&context, &app_id, &query)
                .await?;
            ok_json(envelope::offset_page(
                result.items,
                page,
                page_size,
                result.total,
            ))
        }
        .await,
    )
}

async fn retrieve_update_targets_summary(
    ctx: WebRequestContext,
    State(state): State<UpdateTargetsBackendState>,
    context: Option<Extension<DeployBackendRequestContext>>,
    Path(app_id): Path<String>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = context_from(context)?;
            let summary = state
                .api
                .retrieve_update_targets_summary(&context, &app_id)
                .await?;
            ok_json(summary)
        }
        .await,
    )
}

async fn retrieve_update_target(
    ctx: WebRequestContext,
    State(state): State<UpdateTargetsBackendState>,
    context: Option<Extension<DeployBackendRequestContext>>,
    Path((app_id, platform, architecture)): Path<(String, String, String)>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = context_from(context)?;
            let target = state
                .api
                .retrieve_update_target(&context, &app_id, &platform, &architecture)
                .await?;
            ok_json(target)
        }
        .await,
    )
}

async fn upsert_update_target(
    ctx: WebRequestContext,
    State(state): State<UpdateTargetsBackendState>,
    context: Option<Extension<DeployBackendRequestContext>>,
    Path((app_id, platform, architecture)): Path<(String, String, String)>,
    Json(request): Json<UpsertUpdateTargetRequest>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = context_from(context)?;
            let target = state
                .api
                .upsert_update_target(&context, &app_id, &platform, &architecture, &request)
                .await?;
            ok_json(target)
        }
        .await,
    )
}

async fn delete_update_target(
    ctx: WebRequestContext,
    State(state): State<UpdateTargetsBackendState>,
    context: Option<Extension<DeployBackendRequestContext>>,
    Path((app_id, platform, architecture)): Path<(String, String, String)>,
) -> Response {
    finish_no_content(
        &ctx,
        async {
            let context = context_from(context)?;
            state
                .api
                .delete_update_target(&context, &app_id, &platform, &architecture)
                .await?;
            Ok(())
        }
        .await,
    )
}

async fn list_update_releases(
    ctx: WebRequestContext,
    State(state): State<UpdateTargetsBackendState>,
    context: Option<Extension<DeployBackendRequestContext>>,
    Path((app_id, platform, architecture)): Path<(String, String, String)>,
    Query(query): Query<ListUpdateTargetsQuery>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = context_from(context)?;
            let (page, page_size) = (query.page, query.page_size);
            let result = state
                .api
                .list_update_releases(&context, &app_id, &platform, &architecture, &query)
                .await?;
            ok_json(envelope::offset_page(
                result.items,
                page,
                page_size,
                result.total,
            ))
        }
        .await,
    )
}

async fn publish_update_release(
    ctx: WebRequestContext,
    State(state): State<UpdateTargetsBackendState>,
    context: Option<Extension<DeployBackendRequestContext>>,
    Path((app_id, platform, architecture)): Path<(String, String, String)>,
    Json(request): Json<PublishUpdateReleaseRequest>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = context_from(context)?;
            let release = state
                .api
                .publish_update_release(&context, &app_id, &platform, &architecture, &request)
                .await?;
            ok_json(release)
        }
        .await,
    )
}

async fn rollback_update_release(
    ctx: WebRequestContext,
    State(state): State<UpdateTargetsBackendState>,
    context: Option<Extension<DeployBackendRequestContext>>,
    Path((app_id, platform, architecture, version)): Path<(String, String, String, String)>,
    Json(request): Json<RollbackUpdateReleaseRequest>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = context_from(context)?;
            let release = state
                .api
                .rollback_update_release(
                    &context,
                    &app_id,
                    &platform,
                    &architecture,
                    &version,
                    &request,
                )
                .await?;
            ok_json(release)
        }
        .await,
    )
}

async fn update_update_rollout(
    ctx: WebRequestContext,
    State(state): State<UpdateTargetsBackendState>,
    context: Option<Extension<DeployBackendRequestContext>>,
    Path((app_id, platform, architecture)): Path<(String, String, String)>,
    Json(request): Json<UpdateRolloutRequest>,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let context = context_from(context)?;
            let target = state
                .api
                .update_update_rollout(&context, &app_id, &platform, &architecture, &request)
                .await?;
            ok_json(target)
        }
        .await,
    )
}

fn context_from(
    context: Option<Extension<DeployBackendRequestContext>>,
) -> Result<DeployBackendRequestContext, ApiProblem> {
    require_backend_context(context)
}
