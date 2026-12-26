//! Owner snapshot adapter; admission policy remains with its framework consumer.

use async_trait::async_trait;
use sdkwork_deploy_core::{GatewayAdmission, GatewayAdmissionSource};
use crate::DeployRepository;

#[async_trait]
impl GatewayAdmissionSource for DeployRepository {
    async fn admission_snapshot(&self, tenant: &str, app: &str) -> Result<Option<GatewayAdmission>, String> {
        self.gateway_admission_repo(tenant, app).await.map_err(|error| error.to_string())
    }
}
