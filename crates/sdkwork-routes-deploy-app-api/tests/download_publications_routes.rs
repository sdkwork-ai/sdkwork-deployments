//! Protected download publication command: manifest contract, ordered service
//! delegation and server-resolved tenant/operator scope.

use async_trait::async_trait;
use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use http_body_util::BodyExt;
use sdkwork_deploy_contract::{
    DeployBackendRequestContext, DeployDownloadsApi, DeployServiceResult, DownloadCardDto,
    DownloadCatalogDto, DownloadCatalogSummaryDto, DownloadItemDto, DownloadUpdateDto,
    UpsertDownloadCardRequest, UpsertDownloadCatalogRequest, UpsertDownloadItemRequest,
    UpsertDownloadUpdateRequest,
};
use sdkwork_routes_deploy_app_api::{
    app_route_manifest, build_download_publications_app_router,
    deploy_app_api_public_path_prefixes, web_bootstrap::wrap_router_with_web_framework,
};
use sdkwork_web_core::{
    access_token_jwt, auth_token_jwt_with_permissions, DefaultWebRequestContextResolver,
    HttpMethod, RouteAuth,
};
use std::sync::{Arc, Mutex};
use tower::util::ServiceExt;

const PUBLICATION_PATH: &str = "/app/v3/api/download_publications/{catalogKey}";

#[derive(Clone, Debug)]
struct RecordedCall {
    operation: String,
    context: DeployBackendRequestContext,
    catalog_key: String,
    card_key: Option<String>,
    item_key: Option<String>,
    body: Option<serde_json::Value>,
}

#[derive(Default)]
struct RecordingDownloads {
    calls: Mutex<Vec<RecordedCall>>,
}

impl RecordingDownloads {
    fn record(
        &self,
        operation: &str,
        context: &DeployBackendRequestContext,
        catalog_key: &str,
        card_key: Option<&str>,
        item_key: Option<&str>,
        body: Option<serde_json::Value>,
    ) {
        self.calls.lock().expect("calls lock").push(RecordedCall {
            operation: operation.to_owned(),
            context: context.clone(),
            catalog_key: catalog_key.to_owned(),
            card_key: card_key.map(str::to_owned),
            item_key: item_key.map(str::to_owned),
            body,
        });
    }

    fn calls(&self) -> Vec<RecordedCall> {
        self.calls.lock().expect("calls lock").clone()
    }
}

fn published_catalog() -> DownloadCatalogDto {
    DownloadCatalogDto {
        id: "cat-1".to_owned(),
        catalog_key: "demo".to_owned(),
        product_key: "app.demo".to_owned(),
        product_name: "Demo".to_owned(),
        product_version: "1.2.3".to_owned(),
        default_channel_key: "stable".to_owned(),
        status: "PUBLISHED".to_owned(),
        revision: "4".to_owned(),
        created_at: "2026-01-01T00:00:00.000Z".to_owned(),
        updated_at: "2026-01-01T00:00:00.000Z".to_owned(),
        version: "3".to_owned(),
        ..Default::default()
    }
}

#[async_trait]
impl DeployDownloadsApi for RecordingDownloads {
    async fn list_download_catalogs(
        &self,
        _context: &DeployBackendRequestContext,
    ) -> DeployServiceResult<Vec<DownloadCatalogSummaryDto>> {
        Ok(Vec::new())
    }

    async fn retrieve_download_catalog(
        &self,
        context: &DeployBackendRequestContext,
        catalog_key: &str,
    ) -> DeployServiceResult<DownloadCatalogDto> {
        self.record("retrieve", context, catalog_key, None, None, None);
        Ok(published_catalog())
    }

    async fn upsert_download_catalog(
        &self,
        context: &DeployBackendRequestContext,
        catalog_key: &str,
        request: &UpsertDownloadCatalogRequest,
    ) -> DeployServiceResult<DownloadCatalogDto> {
        self.record(
            "catalog",
            context,
            catalog_key,
            None,
            None,
            Some(serde_json::to_value(request).expect("catalog request serializes")),
        );
        Ok(published_catalog())
    }

    async fn publish_download_catalog(
        &self,
        context: &DeployBackendRequestContext,
        catalog_key: &str,
    ) -> DeployServiceResult<DownloadCatalogDto> {
        self.record("publish", context, catalog_key, None, None, None);
        Ok(published_catalog())
    }

    async fn upsert_download_card(
        &self,
        context: &DeployBackendRequestContext,
        catalog_key: &str,
        card_key: &str,
        request: &UpsertDownloadCardRequest,
    ) -> DeployServiceResult<DownloadCardDto> {
        self.record(
            "card",
            context,
            catalog_key,
            Some(card_key),
            None,
            Some(serde_json::to_value(request).expect("card request serializes")),
        );
        Ok(DownloadCardDto::default())
    }

    async fn delete_download_card(
        &self,
        context: &DeployBackendRequestContext,
        catalog_key: &str,
        card_key: &str,
    ) -> DeployServiceResult<()> {
        self.record(
            "delete_card",
            context,
            catalog_key,
            Some(card_key),
            None,
            None,
        );
        Ok(())
    }

    async fn upsert_download_item(
        &self,
        context: &DeployBackendRequestContext,
        catalog_key: &str,
        card_key: &str,
        item_key: &str,
        request: &UpsertDownloadItemRequest,
    ) -> DeployServiceResult<DownloadItemDto> {
        self.record(
            "item",
            context,
            catalog_key,
            Some(card_key),
            Some(item_key),
            Some(serde_json::to_value(request).expect("item request serializes")),
        );
        Ok(DownloadItemDto::default())
    }

    async fn delete_download_item(
        &self,
        context: &DeployBackendRequestContext,
        catalog_key: &str,
        card_key: &str,
        item_key: &str,
    ) -> DeployServiceResult<()> {
        self.record(
            "delete_item",
            context,
            catalog_key,
            Some(card_key),
            Some(item_key),
            None,
        );
        Ok(())
    }

    async fn upsert_download_update(
        &self,
        context: &DeployBackendRequestContext,
        catalog_key: &str,
        card_key: &str,
        item_key: &str,
        request: &UpsertDownloadUpdateRequest,
    ) -> DeployServiceResult<DownloadUpdateDto> {
        self.record(
            "update",
            context,
            catalog_key,
            Some(card_key),
            Some(item_key),
            Some(serde_json::to_value(request).expect("update request serializes")),
        );
        Ok(DownloadUpdateDto::default())
    }
}

fn publication_payload() -> serde_json::Value {
    serde_json::json!({
        "catalog": {
            "product_key": "app.demo",
            "product_name": "Demo",
            "product_version": "1.2.3",
            "default_channel_key": "stable"
        },
        "cardKey": "desktop",
        "card": {
            "title": "Desktop",
            "description": "Installers",
            "primary_strategy": "detected-platform",
            "sort_order": 1
        },
        "items": [
            {
                "itemKey": "win-x64",
                "item": {
                    "platform": "windows",
                    "architecture": "x64",
                    "label": "Windows",
                    "file_name": "Demo.exe",
                    "size_bytes": "12345",
                    "primary_action": true,
                    "sort_order": 1
                },
                "update": {
                    "enabled": true,
                    "provider": "generic",
                    "feed_url": "https://cdn.example.com/feed.yml",
                    "channel_key": "stable"
                }
            },
            {
                "itemKey": "mac-arm64",
                "item": {
                    "platform": "macos",
                    "architecture": "arm64",
                    "label": "macOS",
                    "file_name": "Demo.dmg",
                    "primary_action": false,
                    "sort_order": 2
                }
            }
        ]
    })
}

fn authorized_request(
    permission: &str,
    idempotency_key: &str,
    payload: &serde_json::Value,
) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri("/app/v3/api/download_publications/demo")
        .header(header::CONTENT_TYPE, "application/json")
        .header(
            header::AUTHORIZATION,
            format!(
                "Bearer {}",
                auth_token_jwt_with_permissions("7001", "4242", "session-1", "web", permission)
            ),
        )
        .header(
            "access-token",
            access_token_jwt("7001", "4242", "session-1", "web"),
        )
        .header("Idempotency-Key", idempotency_key)
        .body(Body::from(payload.to_string()))
        .expect("request must build")
}

fn router(downloads: Arc<RecordingDownloads>) -> axum::Router {
    wrap_router_with_web_framework(
        DefaultWebRequestContextResolver::default(),
        build_download_publications_app_router(downloads),
    )
}

#[test]
fn publication_route_is_protected_dual_token_write_idempotent_and_outside_public_prefixes() {
    let manifest = app_route_manifest();
    let route = manifest
        .match_route("POST", "/app/v3/api/download_publications/demo")
        .expect("downloadPublications.create must be materialized into the app route manifest");
    assert_eq!(route.path, PUBLICATION_PATH);
    assert_eq!(route.method, HttpMethod::Post);
    assert_eq!(route.operation_id, "downloadPublications.create");
    assert_eq!(route.auth, RouteAuth::DualToken);
    assert_eq!(route.required_permission, Some("deploy.downloads.write"));
    assert!(route.idempotent);

    let public_prefixes = deploy_app_api_public_path_prefixes();
    assert!(
        public_prefixes
            .iter()
            .any(|prefix| "/app/v3/api/downloads/catalog/demo".starts_with(prefix)),
        "the public download catalog must keep its anonymous prefix"
    );
    assert!(
        public_prefixes
            .iter()
            .all(|prefix| !route.path.starts_with(prefix)),
        "the protected publication route must not be covered by an anonymous prefix"
    );
    manifest
        .validate_public_path_prefixes(&public_prefixes)
        .expect("the protected publication route must pass public-prefix validation");
}

#[tokio::test]
async fn publication_upserts_catalog_card_items_and_updates_then_publishes() {
    let downloads = Arc::new(RecordingDownloads::default());
    let response = router(downloads.clone())
        .oneshot(authorized_request(
            "deploy.downloads.write",
            "publication-demo-1",
            &publication_payload(),
        ))
        .await
        .expect("the publication route must answer");
    assert_eq!(response.status(), StatusCode::CREATED);

    let body = response.into_body().collect().await.unwrap().to_bytes();
    let payload: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(payload["code"], 0);
    assert_eq!(payload["data"]["item"]["catalogKey"], "demo");
    assert_eq!(payload["data"]["item"]["status"], "PUBLISHED");
    assert_eq!(payload["data"]["item"]["revision"], "4");

    let calls = downloads.calls();
    let operations: Vec<&str> = calls.iter().map(|call| call.operation.as_str()).collect();
    assert_eq!(
        operations,
        vec!["catalog", "card", "item", "update", "item", "publish"]
    );
    for call in &calls {
        assert_eq!(call.context.tenant_id, Some(7001));
        assert_eq!(call.context.operator_id, Some(4242));
        assert_eq!(call.catalog_key, "demo");
    }
    assert_eq!(calls[1].card_key.as_deref(), Some("desktop"));
    assert_eq!(calls[2].item_key.as_deref(), Some("win-x64"));
    assert_eq!(calls[3].item_key.as_deref(), Some("win-x64"));
    assert_eq!(calls[4].item_key.as_deref(), Some("mac-arm64"));
    assert_eq!(calls[5].card_key, None);

    let catalog = calls[0].body.as_ref().expect("catalog payload recorded");
    assert_eq!(catalog["product_key"], "app.demo");
    assert_eq!(catalog["default_channel_key"], "stable");

    let card = calls[1].body.as_ref().expect("card payload recorded");
    assert_eq!(card["title"], "Desktop");
    assert_eq!(card["primary_strategy"], "detected-platform");
    assert_eq!(card["sort_order"], 1);

    let item = calls[2].body.as_ref().expect("item payload recorded");
    assert_eq!(item["file_name"], "Demo.exe");
    assert_eq!(item["size_bytes"], "12345");
    assert_eq!(item["primary_action"], true);
    assert_eq!(calls[4].body.as_ref().unwrap()["file_name"], "Demo.dmg");

    let update = calls[3].body.as_ref().expect("update payload recorded");
    assert_eq!(update["provider"], "generic");
    assert_eq!(update["feed_url"], "https://cdn.example.com/feed.yml");
    assert_eq!(update["channel_key"], "stable");
}

#[tokio::test]
async fn tenant_and_operator_come_from_the_verified_context_not_the_body() {
    let mut payload = publication_payload();
    payload["tenantId"] = serde_json::json!(999_999);
    payload["operatorId"] = serde_json::json!(888_888);
    payload["catalog"]["tenantId"] = serde_json::json!(555_555);
    payload["items"][0]["item"]["operatorId"] = serde_json::json!(777_777);

    let downloads = Arc::new(RecordingDownloads::default());
    let response = router(downloads.clone())
        .oneshot(authorized_request(
            "deploy.downloads.write",
            "publication-spoof-scope-1",
            &payload,
        ))
        .await
        .expect("the publication route must answer");
    assert_eq!(response.status(), StatusCode::CREATED);

    let calls = downloads.calls();
    assert!(!calls.is_empty());
    for call in &calls {
        assert_eq!(
            call.context,
            DeployBackendRequestContext {
                operator_id: Some(4242),
                tenant_id: Some(7001),
                organization_id: Some(0),
            },
            "write context must come from the verified credential"
        );
    }
    let catalog = calls[0].body.as_ref().unwrap();
    assert!(catalog.get("tenantId").is_none());
}

#[tokio::test]
async fn publication_requires_deploy_downloads_write_before_calling_the_service() {
    let downloads = Arc::new(RecordingDownloads::default());
    let response = router(downloads.clone())
        .oneshot(authorized_request(
            "deploy.downloads.read",
            "publication-denied-1",
            &publication_payload(),
        ))
        .await
        .expect("the publication route must answer");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert!(
        downloads.calls().is_empty(),
        "a caller without deploy.downloads.write must not reach the service"
    );
}

#[tokio::test]
async fn publication_rejects_unauthenticated_requests() {
    let downloads = Arc::new(RecordingDownloads::default());
    let request = Request::builder()
        .method("POST")
        .uri("/app/v3/api/download_publications/demo")
        .header(header::CONTENT_TYPE, "application/json")
        .header("Idempotency-Key", "publication-anonymous-1")
        .body(Body::from(publication_payload().to_string()))
        .unwrap();
    let response = router(downloads.clone())
        .oneshot(request)
        .await
        .expect("the publication route must answer");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert!(downloads.calls().is_empty());
}
