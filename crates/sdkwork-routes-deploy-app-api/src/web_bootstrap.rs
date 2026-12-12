use std::sync::Arc;

use axum::Router;
use sdkwork_deploy_contract::{DeployAppRequestContext, DeployCredentialKind};
use sdkwork_iam_web_adapter::IamWebRequestContextResolver;
use sdkwork_routes_deploy_common::{
    deploy_web_auth_mode_from_env, with_problem_correlation, DeployWebAuthMode,
    ProductionFailClosedResolver,
};
use sdkwork_web_axum::{with_web_request_context, WebFrameworkLayer};
use sdkwork_web_core::{
    DefaultWebRequestContextResolver, DomainContextInjector, WebAuthMode, WebRequestContext,
    WebRequestContextProfile, WebSubjectType,
};

use crate::http_route_manifest::app_route_manifest;
use crate::paths;

pub fn deploy_app_api_public_path_prefixes() -> Vec<String> {
    // The download catalog, update configuration, feed and artifact endpoints
    // are read by anonymous visitors and by desktop clients without a session.
    // The application update surface is anonymous for the same reason: an
    // installed client checks for and downloads updates before any user session
    // exists.
    vec![
        "/app/v3/api/downloads/".to_owned(),
        "/app/v3/api/updates/".to_owned(),
    ]
}

pub fn deploy_app_api_prefixes() -> Vec<String> {
    vec![paths::PREFIX.to_owned()]
}

#[derive(Clone, Default)]
pub struct DeployAppContextInjector;

impl DomainContextInjector for DeployAppContextInjector {
    fn inject(&self, request: &mut axum::extract::Request, context: &WebRequestContext) {
        if let Some(app_context) = deploy_app_context_from_request(request, context) {
            request.extensions_mut().insert(app_context);
        }
    }
}

/// Domain context injectors registered by hosts that mount Deployments
/// app-API blocks (for example the Web Server standalone gateway composing
/// the domain/certificate blocks). The injector derives the Deployments
/// request context from the host Web Framework principal.
pub fn deploy_app_api_domain_context_injectors() -> Vec<std::sync::Arc<dyn DomainContextInjector>> {
    vec![std::sync::Arc::new(DeployAppContextInjector)]
}

fn deploy_app_context_from_web_request(
    context: &WebRequestContext,
) -> Option<DeployAppRequestContext> {
    let principal = context.principal.as_ref()?;
    let tenant_id = principal.tenant_id().parse().ok()?;
    let actor_id = principal.user_id().parse().ok();
    // Canonical numeric organization scope: IAM string-plane ids
    // (`iamorg-<uuid>`) project deterministically instead of collapsing
    // enterprise sessions to the tenant sentinel (which also mis-scoped
    // certificate issuance to the user lane).
    let organization_id = sdkwork_utils_rust::organization_scope_id(principal.organization_id())
        .and_then(|value| i64::try_from(value).ok());
    let session_id = principal.session_id().map(str::to_owned);
    // The deploy application identity the token was issued for
    // (`APPLICATION_IDENTITY_SPEC.md` §4). Carried on the domain context so the
    // service layer can narrow application-scoped reads instead of trusting a
    // path/body `appId`.
    let app_id = principal.app_id().trim();
    Some(DeployAppRequestContext {
        tenant_id,
        actor_id,
        organization_id,
        session_id,
        app_id: (!app_id.is_empty()).then(|| app_id.to_owned()),
        // A dual-token request authenticated by a **user** session is the
        // console operator: its `app_id` is the console application the user
        // signed in through, not a machine binding. Every other credential
        // family (service account, API key, application access token) acts as
        // the application named in `app_id`.
        credential_kind: deploy_credential_kind(context),
        service_principal: principal.subject.subject_type == WebSubjectType::Service,
        permissions: principal.scopes.permission_scope.clone(),
        auth_token: None,
        access_token: None,
    })
}

/// Classifies the verified credential so the service layer knows whether `app_id`
/// binds data access (`DeployCredentialKind`).
///
/// Deliberately keyed on **both** the authentication mode and the subject type:
/// an interactive user session arrives as a dual token with a user subject,
/// while a service-account session shares the dual-token mode but is a machine
/// credential and keeps the binding. Any credential resolved on another channel
/// (API key, application access token) is a machine credential whatever subject
/// it projects.
fn deploy_credential_kind(context: &WebRequestContext) -> DeployCredentialKind {
    let is_user_subject = context
        .principal
        .as_ref()
        .is_some_and(|principal| principal.subject.subject_type == WebSubjectType::User);
    if context.auth_mode == WebAuthMode::DualToken && is_user_subject {
        DeployCredentialKind::UserSession
    } else {
        DeployCredentialKind::Application
    }
}

fn deploy_app_context_from_request(
    request: &axum::extract::Request,
    context: &WebRequestContext,
) -> Option<DeployAppRequestContext> {
    let mut app_context = deploy_app_context_from_web_request(context)?;
    app_context.auth_token = sdkwork_web_core::extractors::bearer_token(request.headers());
    app_context.access_token = sdkwork_web_core::extractors::access_token(request.headers());
    Some(app_context)
}

pub fn wrap_router_with_web_framework(
    resolver: DefaultWebRequestContextResolver,
    router: Router,
) -> Router {
    with_web_request_context(
        with_problem_correlation(router),
        build_deploy_app_api_framework_layer(resolver),
    )
}

pub fn wrap_router_with_iam_database_web_framework(
    resolver: IamWebRequestContextResolver,
    router: Router,
) -> Router {
    with_web_request_context(
        with_problem_correlation(router),
        build_deploy_app_api_framework_layer(resolver),
    )
}

fn build_deploy_app_api_framework_layer<R>(resolver: R) -> WebFrameworkLayer<R>
where
    R: sdkwork_web_core::WebRequestContextResolver + Clone,
{
    let route_manifest = app_route_manifest();
    route_manifest
        .validate_public_path_prefixes(&deploy_app_api_public_path_prefixes())
        .expect("deploy app-api public prefixes must not cover protected manifest routes");

    WebFrameworkLayer::new(resolver)
        .with_profile(WebRequestContextProfile {
            app_api_prefix: paths::PREFIX.to_owned(),
            public_path_prefixes: deploy_app_api_public_path_prefixes(),
            ..WebRequestContextProfile::default()
        })
        .with_route_manifest(route_manifest)
        .with_domain_injector(Arc::new(DeployAppContextInjector))
}

pub async fn wrap_router_with_web_framework_from_env(router: Router) -> Router {
    match deploy_web_auth_mode_from_env().await {
        DeployWebAuthMode::DevInline => {
            wrap_router_with_web_framework(DefaultWebRequestContextResolver::default(), router)
        }
        DeployWebAuthMode::ProductionFailClosed => with_web_request_context(
            with_problem_correlation(router),
            build_deploy_app_api_framework_layer(ProductionFailClosedResolver),
        ),
        DeployWebAuthMode::IamDatabase(resolver) => {
            wrap_router_with_iam_database_web_framework(*resolver, router)
        }
    }
}
