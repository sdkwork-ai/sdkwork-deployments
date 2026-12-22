//! Backend request-context injection contract.
//!
//! Every `/backend/v3/api/...` handler takes
//! `Option<Extension<DeployBackendRequestContext>>` and fails closed with
//! `40101 authenticated backend request context is required` when the extension
//! is absent. Nothing in the handler can tell "no credential" apart from "the
//! host forgot to install the injector", so a composing assembly that registers
//! only the **app** injectors answers every backend route with that 401 for a
//! perfectly valid operator session — the production regression this test
//! pins.
//!
//! The assertion is deliberately behavioural: it drives the exported injector
//! against a real request and reads the extension back, so deleting the export,
//! renaming it, or making the injector a no-op all fail here.

use axum::extract::Request;
use axum::Extension;
use sdkwork_deploy_contract::DeployBackendRequestContext;
use sdkwork_routes_deploy_backend_api::{
    deploy_backend_api_domain_context_injectors, DeployBackendContextInjector,
};
use sdkwork_web_core::{DomainContextInjector, WebLoginScope, WebRequestContext};

/// Builds the web context the framework would hand a dual-token operator.
fn operator_context() -> WebRequestContext {
    serde_json::from_value(serde_json::json!({
        "requestId": "00000000-0000-4000-8000-000000000001",
        "apiSurface": "backendApi",
        "authMode": "dualToken",
        "transport": {
            "path": "/backend/v3/api/apps/app-1/update_targets",
            "method": "GET",
            "authTokenPresent": true,
            "accessTokenPresent": true,
            "apiKeyPresent": false,
            "ingressTokenPresent": false,
            "oauthBearerPresent": false,
            "agentTokenPresent": false,
        },
        "principal": {
            "tenancy": { "tenantId": "100001", "organizationId": "0", "loginScope": "tenant" },
            "app": {
                "appId": "sdkwork-cloudrouter",
                "environment": "prod",
                "deploymentMode": "saas",
            },
            "subject": { "userId": "1", "subjectType": "user" },
            "auth": { "authLevel": "password", "apiKeyId": null },
            "scopes": { "dataScope": [], "permissionScope": [] },
        },
    }))
    .expect("operator request context must deserialize")
}

fn anonymous_context() -> WebRequestContext {
    serde_json::from_value(serde_json::json!({
        "requestId": "00000000-0000-4000-8000-000000000002",
        "apiSurface": "backendApi",
        "authMode": "public",
        "transport": {
            "path": "/backend/v3/api/apps/app-1/update_targets",
            "method": "GET",
            "authTokenPresent": false,
            "accessTokenPresent": false,
            "apiKeyPresent": false,
            "ingressTokenPresent": false,
            "oauthBearerPresent": false,
            "agentTokenPresent": false,
        },
    }))
    .expect("anonymous request context must deserialize")
}

fn organization_operator_context() -> WebRequestContext {
    let mut context = operator_context();
    let principal = context
        .principal
        .as_mut()
        .expect("operator context has a principal");
    principal.tenancy.organization_id = Some("910001".to_owned());
    principal.tenancy.login_scope = WebLoginScope::Organization;
    context
}

fn backend_request() -> Request {
    Request::builder()
        .uri("/backend/v3/api/apps/app-1/update_targets")
        .body(axum::body::Body::empty())
        .expect("request must build")
}

#[test]
fn exported_injector_writes_the_backend_request_context() {
    let context = operator_context();
    let mut request = backend_request();

    for injector in deploy_backend_api_domain_context_injectors() {
        injector.inject(&mut request, &context);
    }

    let injected = request
        .extensions()
        .get::<DeployBackendRequestContext>()
        .expect("the exported backend injector must insert DeployBackendRequestContext");

    assert_eq!(injected.tenant_id, Some(100_001));
    assert_eq!(injected.operator_id, Some(1));
    assert_eq!(
        injected.organization_id,
        Some(0),
        "a TENANT login carries the resolved sentinel scope"
    );
}

#[test]
fn exported_injector_projects_the_organization_login_scope() {
    let mut request = backend_request();

    for injector in deploy_backend_api_domain_context_injectors() {
        injector.inject(&mut request, &organization_operator_context());
    }

    let injected = request
        .extensions()
        .get::<DeployBackendRequestContext>()
        .expect("the exported backend injector must insert DeployBackendRequestContext");
    assert_eq!(injected.tenant_id, Some(100_001));
    assert_eq!(injected.organization_id, Some(910_001));
}

#[test]
fn injector_is_silent_without_a_principal() {
    // Anonymous traffic has no principal, so the handler must reach its own
    // fail-closed 401 rather than receiving a fabricated tenant scope.
    let mut request = backend_request();

    DeployBackendContextInjector.inject(&mut request, &anonymous_context());

    assert!(
        request
            .extensions()
            .get::<DeployBackendRequestContext>()
            .is_none(),
        "an anonymous request must not receive a backend request context"
    );
}

#[test]
fn handlers_fail_closed_without_the_extension_and_accept_an_injected_one() {
    // The 401 the regression surfaced: `require_backend_context` is the single
    // gate every backend handler funnels through, so the injectors exist to
    // satisfy exactly this check.
    let problem = sdkwork_routes_deploy_backend_api::auth::require_backend_context(None)
        .expect_err("a missing extension must be rejected");
    assert_eq!(
        problem.message,
        "authenticated backend request context is required"
    );

    let mut request = backend_request();
    DeployBackendContextInjector.inject(&mut request, &operator_context());
    let injected = request
        .extensions()
        .get::<DeployBackendRequestContext>()
        .cloned();

    assert!(
        sdkwork_routes_deploy_backend_api::auth::require_backend_context(injected.map(Extension))
            .is_ok(),
        "an injected context must satisfy the handler gate"
    );
}
