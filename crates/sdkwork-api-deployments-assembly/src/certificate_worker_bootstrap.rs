//! Starts the certificate issuance loop inside the API process.
//!
//! # Why this lives here
//!
//! `sdkwork-deploy-certificate-worker` is a separate binary because a split
//! deployment runs it on its own host. An all-in-one gateway image embeds this
//! assembly instead — it serves `sdkwork-deploy-app-api` and configures the
//! certificate issuance engine, but it ships no worker binary. The result was a
//! gateway that could *create* a certificate order and then never advance it:
//! engine configured, nothing ticking, orders resting until they timed out.
//!
//! Spawning the same worker from the assembly closes that gap without changing the
//! image or the container topology. The split deployment is unaffected: its worker
//! binary constructs `CertificateIssuanceWorker` itself and never calls this.
//!
//! # Guard rails
//!
//! * **At most one loop per process.** `assemble_*` runs once per embedded
//!   surface, and a second loop would double-claim the same orders (harmless
//!   thanks to leases, but wasteful) — a `OnceLock` makes it impossible.
//! * **Only when the deployment asks.** The loop reads the same configuration the
//!   worker binary does. Without an issuance engine the pass would fail on every
//!   tick, so an unconfigured deployment gets no task and one log line.
//! * **Never fatal.** A missing or invalid configuration is reported and skipped:
//!   the API surface must come up even when background issuance is misconfigured,
//!   or a typo in one variable would take the whole control plane down.

use std::sync::{Arc, OnceLock};

use sdkwork_deploy_certificate_worker::{
    CertificateIssuanceWorker, CertificateIssuanceWorkerConfig,
};
use sdkwork_intelligence_deploy_service::DeployService;
use tokio::task::JoinHandle;
use tracing::{info, warn};

/// The one loop this process may run.
static STARTED: OnceLock<()> = OnceLock::new();

/// Spawns the issuance loop for this process, if it is configured.
///
/// Returns the task handle for the first caller and `None` for every later call —
/// including the case where the loop was already started or the deployment is not
/// configured for background issuance.
#[must_use]
pub fn spawn_in_process_certificate_worker(
    service: Arc<DeployService>,
) -> Option<JoinHandle<()>> {
    if STARTED.set(()).is_err() {
        return None;
    }
    let config = match CertificateIssuanceWorkerConfig::from_env_with_default_worker_id(
        &process_worker_id(),
    ) {
        Ok(config) => config,
        Err(error) => {
            // The worker binary treats this as fatal because background issuance is
            // its entire job. Here it is one capability among hundreds, so the API
            // keeps serving and the reason is logged once.
            warn!(
                error = %error,
                "certificate issuance loop is not started: its configuration is incomplete"
            );
            return None;
        }
    };
    if !service.certificate_archive_configured() {
        // Not a failure: a deployment may legitimately not archive. The loop still
        // runs — it issues certificates — but the operator should know the archive
        // half of the pipeline is off.
        info!(
            "certificate issuance loop started without a Drive archive store; \
             issued versions will not be archived"
        );
    } else {
        info!(
            worker = %config.worker_id,
            poll_interval_ms = config.poll_interval.as_millis(),
            batch_size = config.batch_size,
            "certificate issuance loop started in-process"
        );
    }
    let worker = CertificateIssuanceWorker::new(service, config);
    Some(tokio::spawn(async move {
        // The loop lives as long as the process: this future never resolves, so
        // the worker keeps polling until the runtime is torn down.
        worker
            .run_until_shutdown(std::future::pending::<()>())
            .await;
    }))
}

/// The identity this process lends the loop.
///
/// Stable for the process's lifetime and distinct per replica, which is exactly
/// what a lease owner must be: the same value across ticks (so the loop keeps the
/// orders it claimed) and different across replicas (so two hosts never present
/// the same owner). A configured worker id still wins — this is only the fallback
/// for an embedded loop.
fn process_worker_id() -> String {
    let host = std::env::var("HOSTNAME")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "unknown-host".to_owned());
    format!("in-process:{host}:{}", std::process::id())
}

#[cfg(test)]
mod tests {
    use super::process_worker_id;

    /// The lease owner must be stable within a process and distinct between them.
    ///
    /// Stability is what lets the loop keep the orders it claimed across ticks;
    /// being per-process is what keeps two replicas from presenting one owner.
    #[test]
    fn the_process_identity_is_stable_and_process_scoped() {
        let first = process_worker_id();
        let second = process_worker_id();
        assert_eq!(first, second, "one process must present one identity");
        assert!(first.starts_with("in-process:"), "got {first}");
        assert!(
            first.ends_with(&std::process::id().to_string()),
            "the identity must carry this process id, got {first}"
        );
        assert!(first.len() <= 128, "worker ids are bounded to 128 bytes");
    }
}
