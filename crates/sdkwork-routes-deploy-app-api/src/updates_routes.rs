//! Anonymous application update surface: check, manifest and download.
//!
//! These routes are public by design and carry no user session: an installed
//! client checks for updates on its own schedule, long before anyone signs in,
//! and the artifact is fetched by the updater's own HTTP client. They therefore
//! never extract the app request context; the only request fact they use is the
//! public origin the caller reached, which becomes the base of generated links.
//!
//! Two responses are deliberately not JSON envelopes:
//!
//! - the manifest is the electron-updater YAML document, byte-for-byte what the
//!   client parses;
//! - the download is a redirect to wherever the installer actually lives, so a
//!   CDN path, a store URL or a signed link never appears in a client's
//!   configuration.
//!
//! Every response carries a public cache policy. The manifest is short-lived
//! because an operator halting a rollout must reach clients quickly; the
//! redirect is shorter still, because it is the one response that must follow a
//! republication immediately.

use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Router,
};
use sdkwork_deploy_contract::{
    DeployUpdateTargetsReadApi, PublicUpdateDownloadQuery, PublicUpdateFeedQuery,
    PublicUpdateTargetQuery,
};
use sdkwork_deploy_feed::render_yaml;
use sdkwork_routes_deploy_common::finish_api_json;
use sdkwork_web_core::WebRequestContext;
use std::sync::Arc;

use crate::paths;

/// State for the public application update router.
#[derive(Clone)]
pub struct UpdatesReadState {
    pub api: Arc<dyn DeployUpdateTargetsReadApi>,
}

/// Mounts the anonymous application update endpoints.
pub fn build_updates_public_router(api: Arc<dyn DeployUpdateTargetsReadApi>) -> Router {
    Router::new()
        .route(paths::UPDATE_CONFIG, get(public_update_config))
        .route(paths::UPDATE_FEED, get(public_update_feed))
        .route(paths::UPDATE_DOWNLOAD, get(public_update_download))
        .with_state(UpdatesReadState { api })
}

/// The public origin of this request, used to build absolute links.
fn request_base(headers: &HeaderMap) -> Option<String> {
    let host = headers
        .get("x-forwarded-host")
        .or_else(|| headers.get(header::HOST))
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())?;
    let proto = headers
        .get("x-forwarded-proto")
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| *value == "http" || *value == "https")
        .unwrap_or("https");
    Some(format!("{proto}://{host}"))
}

/// Query parameters of the public update check.
///
/// Spellings follow PAGINATION_SPEC §3's wire vocabulary: `lower_snake_case`,
/// with no `camelCase` alias. A client sending `productKey` gets a validation
/// problem rather than a silent miss.
#[derive(Debug, Default, serde::Deserialize)]
struct PublicUpdateConfigQuery {
    product_key: String,
    platform: String,
    architecture: String,
    #[serde(default)]
    channel: Option<String>,
    #[serde(default)]
    current_version: Option<String>,
}

async fn public_update_config(
    ctx: WebRequestContext,
    State(state): State<UpdatesReadState>,
    Query(query): Query<PublicUpdateConfigQuery>,
    headers: HeaderMap,
) -> Response {
    finish_api_json(
        &ctx,
        async {
            let document = state
                .api
                .public_update_target(&PublicUpdateTargetQuery {
                    product_key: query.product_key,
                    platform: query.platform,
                    architecture: query.architecture,
                    channel: query.channel,
                    current_version: query.current_version,
                    base_url: request_base(&headers),
                })
                .await?;
            Ok(document)
        }
        .await,
    )
}

async fn public_update_feed(
    ctx: WebRequestContext,
    State(state): State<UpdatesReadState>,
    Path((product_key, platform, architecture, channel_file)): Path<(
        String,
        String,
        String,
        String,
    )>,
    headers: HeaderMap,
) -> Response {
    // electron-updater asks for `<channel>.yml` on Windows/Linux and
    // `<channel>-mac.yml` on macOS; strip both suffixes so one route serves
    // every platform.
    let channel = channel_file
        .trim_end_matches(".yml")
        .trim_end_matches("-mac")
        .to_owned();
    match state
        .api
        .public_update_feed(&PublicUpdateFeedQuery {
            product_key,
            platform,
            architecture,
            channel,
            base_url: request_base(&headers),
        })
        .await
    {
        Ok(document) => (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, "text/yaml; charset=utf-8"),
                (
                    header::CACHE_CONTROL,
                    "public, max-age=60, stale-while-revalidate=300",
                ),
            ],
            render_yaml(&document),
        )
            .into_response(),
        Err(error) => {
            let problem: sdkwork_routes_deploy_common::ApiProblem = error.into();
            problem.into_response_for(&ctx)
        }
    }
}

async fn public_update_download(
    ctx: WebRequestContext,
    State(state): State<UpdatesReadState>,
    Path((product_key, platform, architecture, channel)): Path<(String, String, String, String)>,
) -> Response {
    match state
        .api
        .public_update_download(&PublicUpdateDownloadQuery {
            product_key,
            platform,
            architecture,
            channel,
        })
        .await
    {
        Ok(target) => {
            let mut response = Response::new(axum::body::Body::empty());
            *response.status_mut() = StatusCode::FOUND;
            let location = HeaderValue::from_str(&target.url)
                .unwrap_or_else(|_| HeaderValue::from_static("/"));
            response.headers_mut().insert(header::LOCATION, location);
            if let Ok(disposition) =
                HeaderValue::from_str(&format!("attachment; filename=\"{}\"", target.file_name))
            {
                response
                    .headers_mut()
                    .insert(header::CONTENT_DISPOSITION, disposition);
            }
            // A redirect must not be cached long: republication has to reach
            // clients on their next check, and a stale redirect would hand them
            // the version the operator just withdrew.
            if let Ok(cache) = HeaderValue::from_str("no-cache") {
                response.headers_mut().insert(header::CACHE_CONTROL, cache);
            }
            response
        }
        Err(error) => {
            let problem: sdkwork_routes_deploy_common::ApiProblem = error.into();
            problem.into_response_for(&ctx)
        }
    }
}
