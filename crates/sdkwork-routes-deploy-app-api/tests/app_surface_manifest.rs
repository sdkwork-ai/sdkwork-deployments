//! Coverage evidence for the composed app API surface (API_ASSEMBLY_SPEC §6.1
//! "a same-origin dependency the host declares as served must not answer 404
//! on an authenticated operator action").
//!
//! The generated manifest (`http_route_manifest.rs`) is the published route
//! inventory: the same list the assembly turns into a route manifest, an
//! OpenAPI document, and a permission catalog. A route that is inventoried but
//! not mounted is invisible to every gate — the inventory still looks complete —
//! and only shows up as an opaque 404 in production. This test closes that gap
//! by probing the executable router with one request per manifest route.
//!
//! Probe semantics (verified against the contract, not assumed):
//! - mounted route → the handler runs. Without a Web Framework layer there is no
//!   `DeployAppRequestContext` extension, so `require_app_context` answers
//!   `401`; a stub service answers `500`; a body-consuming route answers `400`
//!   or `415`. None of these is `404`.
//! - unmounted route → Axum's fallback answers `404`.
//! `DeployServiceError::NotFound` appears zero times in `sdkwork-deploy-contract`
//! `app_ports.rs`, so no default trait body can fake a 404 either.

use async_trait::async_trait;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use sdkwork_deploy_contract::{
    DeployAppApi, DeployBackendRequestContext, DeployDownloadsApi, DeployDownloadsReadApi,
    DeployServiceError, DeployServiceResult, DeployUpdateTargetsApi, DeployUpdateTargetsReadApi,
    DownloadArtifactTarget, DownloadCardDto, DownloadCatalogDto, DownloadCatalogSummaryDto,
    DownloadFeedDocument, DownloadItemDto, DownloadUpdateConfigDocument, DownloadUpdateDto,
    ListUpdateTargetsQuery, PublicDownloadArtifactQuery, PublicDownloadCatalogDocument,
    PublicDownloadCatalogQuery, PublicDownloadFeedQuery, PublicDownloadUpdateQuery,
    PublicUpdateDownloadQuery, PublicUpdateFeedQuery, PublicUpdateTargetQuery,
    PublishUpdateReleaseRequest, RollbackUpdateReleaseRequest, UpdateAppSummaryDto,
    UpdateDownloadTarget, UpdateReleaseDto, UpdateReleasePage, UpdateRolloutRequest,
    UpdateTargetDocument, UpdateTargetDto, UpdateTargetPage, UpsertDownloadCardRequest,
    UpsertDownloadCatalogRequest, UpsertDownloadItemRequest, UpsertDownloadUpdateRequest,
    UpsertUpdateTargetRequest,
};
use sdkwork_routes_deploy_app_api::{
    app_route_manifest, build_download_publications_app_router, build_downloads_public_router,
    build_router_with_shared_app_api, build_update_targets_app_router, build_updates_public_router,
};
use sdkwork_web_core::HttpMethod;
use std::sync::Arc;
use tower::util::ServiceExt;

/// The public download surface is merged by the assembly; the manifest probe
/// must mount it too or it reports a false 404 for the dependency routes.
struct StubDownloads;

#[async_trait]
impl DeployDownloadsReadApi for StubDownloads {
    async fn public_download_catalog(
        &self,
        _query: &PublicDownloadCatalogQuery,
    ) -> DeployServiceResult<PublicDownloadCatalogDocument> {
        Err(DeployServiceError::Internal("download stub".to_owned()))
    }

    async fn public_download_update_config(
        &self,
        _query: &PublicDownloadUpdateQuery,
    ) -> DeployServiceResult<DownloadUpdateConfigDocument> {
        Err(DeployServiceError::Internal("download stub".to_owned()))
    }

    async fn public_download_feed(
        &self,
        _query: &PublicDownloadFeedQuery,
    ) -> DeployServiceResult<DownloadFeedDocument> {
        Err(DeployServiceError::Internal("download stub".to_owned()))
    }

    async fn public_download_artifact(
        &self,
        _query: &PublicDownloadArtifactQuery,
    ) -> DeployServiceResult<DownloadArtifactTarget> {
        Err(DeployServiceError::Internal("download stub".to_owned()))
    }
}

#[async_trait]
impl DeployDownloadsApi for StubDownloads {
    async fn list_download_catalogs(
        &self,
        _context: &DeployBackendRequestContext,
    ) -> DeployServiceResult<Vec<DownloadCatalogSummaryDto>> {
        Err(DeployServiceError::Internal("download stub".to_owned()))
    }

    async fn retrieve_download_catalog(
        &self,
        _context: &DeployBackendRequestContext,
        _catalog_key: &str,
    ) -> DeployServiceResult<DownloadCatalogDto> {
        Err(DeployServiceError::Internal("download stub".to_owned()))
    }

    async fn upsert_download_catalog(
        &self,
        _context: &DeployBackendRequestContext,
        _catalog_key: &str,
        _request: &UpsertDownloadCatalogRequest,
    ) -> DeployServiceResult<DownloadCatalogDto> {
        Err(DeployServiceError::Internal("download stub".to_owned()))
    }

    async fn publish_download_catalog(
        &self,
        _context: &DeployBackendRequestContext,
        _catalog_key: &str,
    ) -> DeployServiceResult<DownloadCatalogDto> {
        Err(DeployServiceError::Internal("download stub".to_owned()))
    }

    async fn upsert_download_card(
        &self,
        _context: &DeployBackendRequestContext,
        _catalog_key: &str,
        _card_key: &str,
        _request: &UpsertDownloadCardRequest,
    ) -> DeployServiceResult<DownloadCardDto> {
        Err(DeployServiceError::Internal("download stub".to_owned()))
    }

    async fn delete_download_card(
        &self,
        _context: &DeployBackendRequestContext,
        _catalog_key: &str,
        _card_key: &str,
    ) -> DeployServiceResult<()> {
        Err(DeployServiceError::Internal("download stub".to_owned()))
    }

    async fn upsert_download_item(
        &self,
        _context: &DeployBackendRequestContext,
        _catalog_key: &str,
        _card_key: &str,
        _item_key: &str,
        _request: &UpsertDownloadItemRequest,
    ) -> DeployServiceResult<DownloadItemDto> {
        Err(DeployServiceError::Internal("download stub".to_owned()))
    }

    async fn delete_download_item(
        &self,
        _context: &DeployBackendRequestContext,
        _catalog_key: &str,
        _card_key: &str,
        _item_key: &str,
    ) -> DeployServiceResult<()> {
        Err(DeployServiceError::Internal("download stub".to_owned()))
    }

    async fn upsert_download_update(
        &self,
        _context: &DeployBackendRequestContext,
        _catalog_key: &str,
        _card_key: &str,
        _item_key: &str,
        _request: &UpsertDownloadUpdateRequest,
    ) -> DeployServiceResult<DownloadUpdateDto> {
        Err(DeployServiceError::Internal("download stub".to_owned()))
    }
}

fn http_method(method: HttpMethod) -> Method {
    match method {
        HttpMethod::Get => Method::GET,
        HttpMethod::Post => Method::POST,
        HttpMethod::Put => Method::PUT,
        HttpMethod::Patch => Method::PATCH,
        HttpMethod::Delete => Method::DELETE,
    }
}

/// Replaces every `{param}` segment with a literal so the request reaches the
/// route instead of being rejected by the path matcher.
fn concrete_path(path: &str) -> String {
    path.split('/')
        .map(|segment| {
            if segment.starts_with('{') && segment.ends_with('}') {
                "probe-id"
            } else {
                segment
            }
        })
        .collect::<Vec<_>>()
        .join("/")
}

async fn probe(method: Method, path: &str) -> StatusCode {
    let router = build_router_with_shared_app_api(Arc::new(StubAppApi))
        .merge(build_downloads_public_router(Arc::new(StubDownloads)))
        .merge(build_download_publications_app_router(Arc::new(
            StubDownloads,
        )))
        // The application update surface is contributed by its own routers, so the
        // probe must mount them too — the same reason the downloads block is
        // merged above. Without this, every update route reports a false 404.
        .merge(build_updates_public_router(Arc::new(StubUpdateTargets)))
        .merge(build_update_targets_app_router(Arc::new(StubUpdateTargets)));
    let request = Request::builder()
        .method(method)
        .uri(path)
        .body(Body::empty())
        .expect("probe request must build");
    router
        .oneshot(request)
        .await
        .expect("the app surface must answer every request")
        .status()
}

/// Guards the probe itself: an unknown path must answer 404, otherwise the
/// coverage assertion below would pass vacuously.
#[tokio::test]
async fn the_404_probe_is_not_vacuous() {
    assert_eq!(
        probe(Method::GET, "/app/v3/api/not_a_deploy_route").await,
        StatusCode::NOT_FOUND,
        "an unmounted path must answer 404 for the coverage probe to mean anything"
    );
}

#[tokio::test]
async fn every_manifest_route_is_mounted_by_the_app_surface() {
    let mut unmounted = Vec::new();
    for route in app_route_manifest().routes() {
        let path = concrete_path(route.path);
        if probe(http_method(route.method), &path).await == StatusCode::NOT_FOUND {
            unmounted.push(format!("{:?} {}", route.method, route.path));
        }
    }

    assert!(
        unmounted.is_empty(),
        "the app API manifest publishes {} route(s) the executable surface does not mount, so a \
         consuming gateway would answer 404 for a dependency it declares as served:\n{:#?}",
        unmounted.len(),
        unmounted,
    );
}

/// The routes whose absence from the same-origin contribution produced the
/// `/app/v3/api/apps` 404. Named individually so a regression reports the
/// operator-facing capability that broke, not just a count.
#[tokio::test]
async fn the_application_lifecycle_routes_are_mounted() {
    for (method, path) in [
        (Method::GET, "/app/v3/api/apps"),
        (Method::POST, "/app/v3/api/apps"),
        (Method::GET, "/app/v3/api/apps/probe-id"),
        (Method::PUT, "/app/v3/api/apps/probe-id/composition"),
        (Method::POST, "/app/v3/api/apps/probe-id/activate"),
        (Method::POST, "/app/v3/api/apps/probe-id/pause"),
        (Method::GET, "/app/v3/api/apps/probe-id/env_variables"),
        (Method::POST, "/app/v3/api/apps/probe-id/env_variables"),
        (Method::GET, "/app/v3/api/apps/probe-id/health_checks"),
        (Method::POST, "/app/v3/api/apps/probe-id/health_checks"),
        // Account bindings: the console replaces the legacy integrations document
        // with these three calls, so a missing mount would silently strand every
        // binding the operator edits.
        (Method::GET, "/app/v3/api/apps/probe-id/resource_links"),
        (Method::PUT, "/app/v3/api/apps/probe-id/resource_links"),
        (
            Method::DELETE,
            "/app/v3/api/apps/probe-id/resource_links/probe-link-id",
        ),
    ] {
        let status = probe(method.clone(), path).await;
        assert_ne!(
            status,
            StatusCode::NOT_FOUND,
            "{method} {path} is unmounted: the console's application surface would 404",
        );
    }
}

struct StubAppApi;

/// The application update surface is mounted by two additional routers; this
/// stub satisfies both, so the probe reaches the handler instead of a 404.
struct StubUpdateTargets;

#[async_trait]
impl DeployUpdateTargetsReadApi for StubUpdateTargets {
    async fn public_update_target(
        &self,
        _query: &PublicUpdateTargetQuery,
    ) -> DeployServiceResult<UpdateTargetDocument> {
        Err(DeployServiceError::Internal("update stub".to_owned()))
    }

    async fn public_update_feed(
        &self,
        _query: &PublicUpdateFeedQuery,
    ) -> DeployServiceResult<DownloadFeedDocument> {
        Err(DeployServiceError::Internal("update stub".to_owned()))
    }

    async fn public_update_download(
        &self,
        _query: &PublicUpdateDownloadQuery,
    ) -> DeployServiceResult<UpdateDownloadTarget> {
        Err(DeployServiceError::Internal("update stub".to_owned()))
    }
}

#[async_trait]
impl DeployUpdateTargetsApi for StubUpdateTargets {
    async fn list_update_targets(
        &self,
        _context: &sdkwork_deploy_contract::DeployBackendRequestContext,
        _app_id: &str,
        _query: &ListUpdateTargetsQuery,
    ) -> DeployServiceResult<UpdateTargetPage> {
        Err(DeployServiceError::Internal("update stub".to_owned()))
    }

    async fn retrieve_update_target(
        &self,
        _context: &sdkwork_deploy_contract::DeployBackendRequestContext,
        _app_id: &str,
        _platform: &str,
        _architecture: &str,
    ) -> DeployServiceResult<UpdateTargetDto> {
        Err(DeployServiceError::Internal("update stub".to_owned()))
    }

    async fn upsert_update_target(
        &self,
        _context: &sdkwork_deploy_contract::DeployBackendRequestContext,
        _app_id: &str,
        _platform: &str,
        _architecture: &str,
        _request: &UpsertUpdateTargetRequest,
    ) -> DeployServiceResult<UpdateTargetDto> {
        Err(DeployServiceError::Internal("update stub".to_owned()))
    }

    async fn delete_update_target(
        &self,
        _context: &sdkwork_deploy_contract::DeployBackendRequestContext,
        _app_id: &str,
        _platform: &str,
        _architecture: &str,
    ) -> DeployServiceResult<()> {
        Err(DeployServiceError::Internal("update stub".to_owned()))
    }

    async fn list_update_releases(
        &self,
        _context: &sdkwork_deploy_contract::DeployBackendRequestContext,
        _app_id: &str,
        _platform: &str,
        _architecture: &str,
        _query: &ListUpdateTargetsQuery,
    ) -> DeployServiceResult<UpdateReleasePage> {
        Err(DeployServiceError::Internal("update stub".to_owned()))
    }

    async fn publish_update_release(
        &self,
        _context: &sdkwork_deploy_contract::DeployBackendRequestContext,
        _app_id: &str,
        _platform: &str,
        _architecture: &str,
        _request: &PublishUpdateReleaseRequest,
    ) -> DeployServiceResult<UpdateReleaseDto> {
        Err(DeployServiceError::Internal("update stub".to_owned()))
    }

    async fn rollback_update_release(
        &self,
        _context: &sdkwork_deploy_contract::DeployBackendRequestContext,
        _app_id: &str,
        _platform: &str,
        _architecture: &str,
        _version: &str,
        _request: &RollbackUpdateReleaseRequest,
    ) -> DeployServiceResult<UpdateReleaseDto> {
        Err(DeployServiceError::Internal("update stub".to_owned()))
    }

    async fn update_update_rollout(
        &self,
        _context: &sdkwork_deploy_contract::DeployBackendRequestContext,
        _app_id: &str,
        _platform: &str,
        _architecture: &str,
        _request: &UpdateRolloutRequest,
    ) -> DeployServiceResult<UpdateTargetDto> {
        Err(DeployServiceError::Internal("update stub".to_owned()))
    }

    async fn retrieve_update_targets_summary(
        &self,
        _context: &sdkwork_deploy_contract::DeployBackendRequestContext,
        _app_id: &str,
    ) -> DeployServiceResult<UpdateAppSummaryDto> {
        Err(DeployServiceError::Internal("update stub".to_owned()))
    }
}

#[async_trait]
impl DeployAppApi for StubAppApi {
    // All trait methods have default "not implemented" (`Internal`) bodies;
    // this stub only needs to exist for router construction.
}
