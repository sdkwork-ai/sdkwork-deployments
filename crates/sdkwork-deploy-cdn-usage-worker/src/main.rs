use sdkwork_deploy_cdn_usage_worker::{CdnUsageWorker, CdnUsageWorkerConfig};
use sdkwork_deploy_service_host::bootstrap_deploy_service_host_from_env;
use tokio::signal;

fn init_tracing() {
    let env_filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(env_filter).init();
}

#[tokio::main]
async fn main() {
    init_tracing();
    let config = CdnUsageWorkerConfig::from_env().expect("cdn usage worker configuration failed");
    // The full service host: pulls resolve credentials through the same IAM
    // account-center port and ingest through the same repository a request
    // would, so metering cannot drift from the control plane's rules.
    let host = bootstrap_deploy_service_host_from_env()
        .await
        .expect("cdn usage worker bootstrap failed");
    CdnUsageWorker::new(host.service, config)
        .run_until_shutdown(shutdown_signal())
        .await;
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
