//! Owner snapshot adapter; admission policy remains with its framework consumer.

use crate::DeployRepository;
use async_trait::async_trait;
use sdkwork_deploy_core::{GatewayAdmission, GatewayAdmissionSource};

#[async_trait]
impl GatewayAdmissionSource for DeployRepository {
    async fn admission_snapshot(
        &self,
        tenant: &str,
        app: &str,
    ) -> Result<Option<GatewayAdmission>, String> {
        self.gateway_admission_repo(tenant, app)
            .await
            .map_err(|error| {
                // Preserve the typed owner failure without exposing database
                // detail, identifiers or credentials to the admission layer.
                format!("{:?}", error.kind())
            })
    }
}
