//! API assembly for sdkwork-deployments.
//! Application bootstrap lives in `bootstrap.rs`; route inventory is in `assembly-manifest.json`.
// SDKWORK-ASSEMBLY-LIB-CUSTOM: exports beyond the canonical materializer template.

mod bootstrap;
mod certificate_worker_bootstrap;
mod deploy_admission;
mod generated;

use sdkwork_database_sqlx::DatabasePool;
use std::sync::Arc;

pub use sdkwork_deploy_core::GatewayAdmissionSource;

/// Owner-assembly adapter for gateway deploy-app admission.
///
/// The gateway consumes only the owner projection port; the repository
/// implementation remains private to the Deployments assembly.
pub async fn gateway_admission_source_with_pool(
    pool: DatabasePool,
) -> Result<Arc<dyn GatewayAdmissionSource>, String> {
    let repository = sdkwork_deploy_service_host::repository_from_pool(pool)
        .await
        .map_err(|error| format!("bootstrap gateway admission source: {error}"))?;
    Ok(repository)
}

pub use bootstrap::{
    assemble_api_router, assemble_api_router_with_pool, assemble_business_routes,
    assemble_domain_certificate_blocks, assemble_same_origin_contribution_with_pool,
    ensure_database_lifecycle_from_env, migrate_database_from_env,
    public_domain_verification_file_live_router_with_pool,
    public_domain_verification_file_router_with_pool,
    public_domain_verification_file_static_router, web_module, web_module_with_pool, ApiAssembly,
    DomainCertificateBlocks,
};
pub use deploy_admission::DeploymentsAdmissionSource;

// SDKWORK-ASSEMBLY-LIB-CUSTOM: gateway hosts mount the public domain
// verification file router (exported in the bootstrap block above) ahead
// of the API contribution.

// SDKWORK-ASSEMBLY-LIB-CUSTOM: hosts that embed this assembly in one process
// (an all-in-one gateway) have no certificate worker binary, so they start the
// issuance loop through this entry point instead of a container.
pub use certificate_worker_bootstrap::spawn_in_process_certificate_worker;

// SDKWORK-ASSEMBLY-LIB-CUSTOM: the domain/certificate route manifest is part
// of the assembly integration surface. Host applications (for example
// sdkwork-webserver) compose their served OpenAPI and router inventory from
// this manifest through the assembly boundary (API_ASSEMBLY_SPEC §4/§6.1) and
// must not reach past the assembly into `sdkwork-routes-deploy-app-api`.
pub use sdkwork_routes_deploy_app_api::domain_certificate_route_manifest;

pub fn assembly_route_count() -> usize {
    generated::ROUTE_CRATE_COUNT
}
