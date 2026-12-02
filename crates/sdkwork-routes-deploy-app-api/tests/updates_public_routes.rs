//! The application update surface is anonymous, and stays anonymous.
//!
//! An installed client checks for and downloads updates on its own schedule,
//! before any user session exists. This suite pins that decision at the routing
//! layer, because the failure mode is silent: a route that quietly joined the
//! authenticated prefix set would answer `401` to every real client, and nothing
//! in a unit test of the service would notice.
//!
//! It also pins the two responses that are deliberately not JSON envelopes — the
//! electron-updater manifest and the download redirect — since a middleware that
//! "helpfully" wrapped them would break the updater without breaking any JSON
//! test.

use async_trait::async_trait;
use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use sdkwork_deploy_contract::{
    DeployServiceResult, DeployUpdateTargetsReadApi, DownloadFeedDocument, DownloadFeedFile,
    PublicUpdateDownloadQuery, PublicUpdateFeedQuery, PublicUpdateTargetQuery,
    UpdateDownloadTarget, UpdateTargetDocument, UPDATE_TARGET_DOCUMENT_SCHEMA_VERSION,
};
use sdkwork_routes_deploy_app_api::{
    build_updates_public_router, deploy_app_api_public_path_prefixes,
    web_bootstrap::wrap_router_with_web_framework,
};
use sdkwork_web_core::DefaultWebRequestContextResolver;
use std::sync::Arc;
use tower::util::ServiceExt;

/// Answers every lookup with a documented-shape document.
struct StubUpdates;

#[async_trait]
impl DeployUpdateTargetsReadApi for StubUpdates {
    async fn public_update_target(
        &self,
        query: &PublicUpdateTargetQuery,
    ) -> DeployServiceResult<UpdateTargetDocument> {
        Ok(UpdateTargetDocument {
            schema_version: UPDATE_TARGET_DOCUMENT_SCHEMA_VERSION.to_owned(),
            product_key: query.product_key.clone(),
            app_id: "app-uuid".to_owned(),
            platform: query.platform.clone(),
            architecture: query.architecture.clone(),
            supported: true,
            enabled: true,
            delivery_kind: "installer".to_owned(),
            update_standard: "electron-updater".to_owned(),
            provider: "deployments".to_owned(),
            channel: "stable".to_owned(),
            allowed_channels: vec!["stable".to_owned()],
            current_version: "1.4.0".to_owned(),
            rollout_state: "active".to_owned(),
            published_at: Some("2026-12-02T08:50:16.272Z".to_owned()),
            revision: "rev-1".to_owned(),
            ..UpdateTargetDocument::default()
        })
    }

    async fn public_update_feed(
        &self,
        query: &PublicUpdateFeedQuery,
    ) -> DeployServiceResult<DownloadFeedDocument> {
        Ok(DownloadFeedDocument {
            version: "1.4.0".to_owned(),
            files: vec![DownloadFeedFile {
                url: format!(
                    "https://api.birdcoder.com/app/v3/api/updates/download/{}/{}/{}/{}",
                    query.product_key, query.platform, query.architecture, query.channel
                ),
                sha512: "digest".to_owned(),
                size: 1024,
            }],
            path: String::new(),
            release_date: "2026-12-02T08:50:16.272Z".to_owned(),
            staging_percentage: Some(20),
        })
    }

    async fn public_update_download(
        &self,
        query: &PublicUpdateDownloadQuery,
    ) -> DeployServiceResult<UpdateDownloadTarget> {
        Ok(UpdateDownloadTarget {
            url: format!("https://cdn.example.com/{}.exe", query.architecture),
            file_name: format!("BirdCoder-{}.exe", query.architecture),
        })
    }
}

fn router() -> axum::Router {
    // The framework layer is part of the surface under test: it is what decides
    // whether a credential is required, so probing the bare router would prove
    // nothing about anonymity.
    wrap_router_with_web_framework(
        DefaultWebRequestContextResolver::default(),
        build_updates_public_router(Arc::new(StubUpdates)),
    )
}

async fn send(method: Method, uri: &str) -> axum::http::Response<Body> {
    router()
        .oneshot(
            Request::builder()
                .method(method)
                .uri(uri)
                .body(Body::empty())
                .expect("probe request must build"),
        )
        .await
        .expect("the public update surface must answer every request")
}

#[tokio::test]
async fn the_update_surface_is_registered_as_an_anonymous_prefix() {
    let prefixes = deploy_app_api_public_path_prefixes();
    assert!(
        prefixes
            .iter()
            .any(|prefix| prefix == "/app/v3/api/updates/"),
        "the update surface must be an anonymous prefix; otherwise a client with no \
         session is rejected before it can check for updates: {prefixes:?}",
    );
}

#[tokio::test]
async fn the_configuration_document_answers_without_credentials() {
    let response = send(
        Method::GET,
        "/app/v3/api/updates/config?product_key=birdcoder-desktop&platform=windows&architecture=x64",
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body readable");
    let text = String::from_utf8(body.to_vec()).expect("body is UTF-8");
    assert!(
        text.contains(UPDATE_TARGET_DOCUMENT_SCHEMA_VERSION),
        "the document must carry its schema token so a client can refuse an \
         unknown shape instead of misreading it: {text}",
    );
}

#[tokio::test]
async fn the_manifest_is_yaml_with_a_public_cache_policy() {
    let response = send(
        Method::GET,
        "/app/v3/api/updates/feed/birdcoder-desktop/windows/x64/stable.yml",
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let content_type = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    assert!(
        content_type.starts_with("text/yaml"),
        "electron-updater parses YAML, so the content type must say so: {content_type}",
    );
    let cache = response
        .headers()
        .get(header::CACHE_CONTROL)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    assert!(
        cache.contains("max-age"),
        "the manifest is served through a CDN; without a cache policy every client \
         check reaches the origin: {cache}",
    );
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body readable");
    let text = String::from_utf8(body.to_vec()).expect("body is UTF-8");
    assert!(
        text.contains("version:") && text.contains("files:"),
        "the manifest must be the electron-updater schema, not a JSON envelope: {text}",
    );
}

#[tokio::test]
async fn the_macos_channel_file_resolves_to_the_same_channel() {
    // electron-updater asks for `<channel>-mac.yml` on macOS; the route strips
    // the suffix so one handler serves both platforms.
    let response = send(
        Method::GET,
        "/app/v3/api/updates/feed/birdcoder-desktop/macos/arm64/stable-mac.yml",
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body readable");
    let text = String::from_utf8(body.to_vec()).expect("body is UTF-8");
    assert!(
        text.contains("/download/birdcoder-desktop/macos/arm64/stable"),
        "the manifest's artifact link must name the resolved channel, not the \
         file's platform suffix: {text}",
    );
}

#[tokio::test]
async fn the_download_is_an_uncached_redirect() {
    let response = send(
        Method::GET,
        "/app/v3/api/updates/download/birdcoder-desktop/windows/x64/stable",
    )
    .await;
    assert_eq!(response.status(), StatusCode::FOUND);
    let location = response
        .headers()
        .get(header::LOCATION)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    assert_eq!(location, "https://cdn.example.com/x64.exe");
    let disposition = response
        .headers()
        .get(header::CONTENT_DISPOSITION)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    assert!(
        disposition.contains("BirdCoder-x64.exe"),
        "the redirect must name the file a browser saves: {disposition}",
    );
    let cache = response
        .headers()
        .get(header::CACHE_CONTROL)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    assert_eq!(
        cache, "no-cache",
        "a cached redirect keeps handing clients the version an operator withdrew",
    );
}
