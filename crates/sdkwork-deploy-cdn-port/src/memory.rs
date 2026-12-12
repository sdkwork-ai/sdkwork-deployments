//! In-memory and unconfigured pull adapters.
//!
//! The memory adapter serves tests and local development with canned facts;
//! the unconfigured adapter is the honest absence (mirrors the cloud-account
//! port's `Unconfigured`): a deployment without adapters wired reports the
//! fault instead of answering "no traffic".

use async_trait::async_trait;

use sdkwork_deploy_contract::{DeployServiceError, DeployServiceResult, UsageEventIngestItem};

use crate::{CdnPullTarget, CdnUsagePullPort, PullWindow};

#[derive(Clone, Debug, Default)]
pub struct MemoryCdnUsagePullAdapter {
    items: Vec<UsageEventIngestItem>,
}

impl MemoryCdnUsagePullAdapter {
    pub fn new(items: Vec<UsageEventIngestItem>) -> Self {
        Self { items }
    }
}

#[async_trait]
impl CdnUsagePullPort for MemoryCdnUsagePullAdapter {
    async fn pull(
        &self,
        _target: &CdnPullTarget,
        _window: &PullWindow,
    ) -> DeployServiceResult<Vec<UsageEventIngestItem>> {
        Ok(self.items.clone())
    }
}

#[derive(Clone, Debug, Default)]
pub struct UnconfiguredCdnUsagePullAdapter;

#[async_trait]
impl CdnUsagePullPort for UnconfiguredCdnUsagePullAdapter {
    async fn pull(
        &self,
        target: &CdnPullTarget,
        _window: &PullWindow,
    ) -> DeployServiceResult<Vec<UsageEventIngestItem>> {
        Err(DeployServiceError::Internal(format!(
            "no CDN usage pull adapter is configured for provider `{}` (domain {}); \
             wire Aliyun/Tencent/Cloudflare adapters in the worker host",
            target.cdn_provider, target.hostname
        )))
    }
}
