//! Protected download publication command.
//!
//! A release/download job publishes one complete catalog snapshot: upsert the
//! catalog, its card, each installer and its optional update configuration, then
//! publish the catalog. The command reuses the operator download service so the
//! validation rules and persistence stay in one place. Tenant and operator are
//! derived from the verified app request context, never from the request body.

use axum::{
    extract::{Path, State},
    response::Response,
    routing::post,
    Extension, Json, Router,
};
use sdkwork_deploy_contract::{
    DeployAppRequestContext, DeployBackendRequestContext, DeployDownloadsApi,
    DownloadPublicationRequest,
};
use sdkwork_routes_deploy_common::{envelope, finish_created_api_json, ok_json, ApiProblem};
use sdkwork_web_core::WebRequestContext;
use std::sync::Arc;

use crate::{auth::require_app_context, paths};

const DOWNLOAD_WRITE_PERMISSION: &str = "deploy.downloads.write";

/// State for the protected download publication router.
#[derive(Clone)]
pub struct DownloadPublicationsAppState {
    pub api: Arc<dyn DeployDownloadsApi>,
}

/// Mounts the protected download publication command.
pub fn build_download_publications_app_router(api: Arc<dyn DeployDownloadsApi>) -> Router {
    Router::new()
        .route(
            paths::DOWNLOAD_PUBLICATION,
            post(publish_download_publication),
        )
        .with_state(DownloadPublicationsAppState { api })
}

/// Maps the verified app-plane principal onto the operator write context the
/// shared download service takes. Scope never comes from the path or body.
fn write_context(context: &DeployAppRequestContext) -> DeployBackendRequestContext {
    DeployBackendRequestContext {
        operator_id: context.actor_id,
        tenant_id: Some(context.tenant_id),
        organization_id: context.organization_id,
    }
}

/// The Web Framework skips the manifest permission gate on the app-api surface
/// (tier 0-2 consumer policy), so this operator-grade command checks the
/// verified permission itself instead of relying on the manifest entry alone.
fn require_download_write(context: &DeployAppRequestContext) -> Result<(), ApiProblem> {
    if context.has_permission(DOWNLOAD_WRITE_PERMISSION) {
        Ok(())
    } else {
        Err(ApiProblem::forbidden(
            "deploy.downloads.write permission is required to publish download catalogs",
        ))
    }
}

async fn publish_download_publication(
    ctx: WebRequestContext,
    State(state): State<DownloadPublicationsAppState>,
    context: Option<Extension<DeployAppRequestContext>>,
    Path(catalog_key): Path<String>,
    Json(request): Json<DownloadPublicationRequest>,
) -> Response {
    finish_created_api_json(
        &ctx,
        async {
            let app_context = require_app_context(context)?;
            require_download_write(&app_context)?;
            let context = write_context(&app_context);
            // Best-effort sequence: each call keeps the operator service's own
            // validation and transaction. A failure stops before publication, so
            // a partial draft is never exposed to anonymous readers.
            let _ = state
                .api
                .upsert_download_catalog(&context, &catalog_key, &request.catalog)
                .await?;
            let _ = state
                .api
                .upsert_download_card(&context, &catalog_key, &request.card_key, &request.card)
                .await?;
            for item in &request.items {
                let _ = state
                    .api
                    .upsert_download_item(
                        &context,
                        &catalog_key,
                        &request.card_key,
                        &item.item_key,
                        &item.item,
                    )
                    .await?;
                if let Some(update) = &item.update {
                    let _ = state
                        .api
                        .upsert_download_update(
                            &context,
                            &catalog_key,
                            &request.card_key,
                            &item.item_key,
                            update,
                        )
                        .await?;
                }
            }
            let catalog = state
                .api
                .publish_download_catalog(&context, &catalog_key)
                .await?;
            ok_json(envelope::resource(catalog))
        }
        .await,
    )
}
