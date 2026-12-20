//! App API route boundary for SDKWork Deploy.

pub mod app_delivery_routes;
pub mod auth;
pub mod domain_certificate_manifest;
pub mod download_publications_routes;
pub mod downloads_routes;
pub mod http_route_manifest;
pub mod paths;
pub mod routes;
pub mod scaffold_market_routes;
pub mod update_targets_routes;
pub mod updates_routes;
pub mod web_bootstrap;

pub use domain_certificate_manifest::domain_certificate_route_manifest;
pub use download_publications_routes::{
    build_download_publications_app_router, DownloadPublicationsAppState,
};
pub use downloads_routes::{build_downloads_public_router, DownloadsReadState};
pub use http_route_manifest::app_route_manifest;
pub use routes::{
    build_certificate_management_router, build_cloud_account_router,
    build_domain_management_router, build_router_with_app_api, build_router_with_shared_app_api,
    AppState,
};
pub use scaffold_market_routes::build_scaffold_market_router;
pub use sdkwork_deploy_contract::{DeployAppApi, DeployAppRequestContext};
pub use update_targets_routes::{build_update_targets_app_router, UpdateTargetsAppState};
pub use updates_routes::{build_updates_public_router, UpdatesReadState};
pub use web_bootstrap::{
    deploy_app_api_domain_context_injectors, deploy_app_api_prefixes,
    deploy_app_api_public_path_prefixes, wrap_router_with_web_framework_from_env,
};

use sdkwork_web_core::HttpRouteManifest;
use std::sync::Arc;

pub fn gateway_route_manifest() -> HttpRouteManifest {
    app_route_manifest()
}

pub fn gateway_mount(api: Arc<dyn DeployAppApi>) -> axum::Router {
    build_router_with_shared_app_api(api)
}
