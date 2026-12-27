//! Reusable Deploy-owner source adapter for the framework deploy admission
//! cache. Any independently deployed API host that composes the Deployments
//! assembly can enforce deploy application lifecycle through the shared
//! `sdkwork-web-core` cache, refresh, and invalidation pipeline.

use async_trait::async_trait;
use sdkwork_database_sqlx::DatabasePool;
use sdkwork_intelligence_deploy_repository_sqlx::DeployRepository;
use sdkwork_web_core::{
    AdmissionSnapshot, DeployAppInvalidator, DeployAppSource, DeployApplication,
};
use std::sync::Arc;

/// Deploy-repository owner source for the framework admission cache.
#[derive(Clone)]
pub struct DeploymentsAdmissionSource {
    repository: Arc<DeployRepository>,
}

impl DeploymentsAdmissionSource {
    pub fn from_database_pool(pool: &DatabasePool) -> Result<Self, String> {
        let postgres = pool.as_postgres().cloned().ok_or_else(|| {
            "deploy admission requires the process-shared PostgreSQL pool".to_owned()
        })?;
        Ok(Self {
            repository: Arc::new(DeployRepository::new_lookup(postgres)),
        })
    }
}

#[async_trait]
impl DeployAppSource for DeploymentsAdmissionSource {
    async fn load(&self, tenant: &str, app: &str) -> Result<Option<DeployApplication>, String> {
        Ok(DeployAppSource::snapshot(self, tenant, app)
            .await?
            .application)
    }
    async fn snapshot(&self, tenant: &str, app: &str) -> Result<AdmissionSnapshot, String> {
        let snapshot = self
            .repository
            .gateway_admission_snapshot(tenant, app)
            .await
            .map_err(|error| format!("{:?}", error.kind()))?;
        Ok(match snapshot {
            Some((status, uuid, version)) => AdmissionSnapshot {
                application: Some(DeployApplication {
                    id: app.to_owned(),
                    tenant_id: tenant.to_owned(),
                    app_status: status,
                }),
                revision: version,
                uuid: Some(uuid),
            },
            None => AdmissionSnapshot {
                application: None,
                revision: 0,
                uuid: None,
            },
        })
    }
    async fn listen(&self, invalidator: DeployAppInvalidator) -> Result<(), String> {
        sdkwork_web_bootstrap::listen_for_deploy_app_changes(self.repository.pool(), invalidator)
            .await
    }
}
