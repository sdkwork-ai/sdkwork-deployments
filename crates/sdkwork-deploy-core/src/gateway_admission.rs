//! Owner-versioned application admission projection. This port reads no
//! credentials, runtime configuration or deployment environment state.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GatewayAdmission {
    pub tenant_id: String,
    pub app_id: String,
    pub status: String,
    pub version: i64,
    pub uuid: String,
}

#[async_trait::async_trait]
pub trait GatewayAdmissionSource: Send + Sync {
    async fn admission_snapshot(
        &self,
        tenant: &str,
        app: &str,
    ) -> Result<Option<GatewayAdmission>, String>;
}
