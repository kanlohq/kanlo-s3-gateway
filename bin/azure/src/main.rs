//! Main entry point for the Kanlo S3 Azure Gateway.
use kanlo_s3_bootstrap::{Provider::Azure, bootstrap::bootstrap};
use kanlo_s3_server::start_server;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    match bootstrap(Azure) {
        Ok(true) => {
            tracing::info!(
                "Configuration created. Please configure Azure credentials and restart."
            );
            std::process::exit(0);
        }
        Ok(false) => {
            tracing::info!("Configuration found. Starting gateway...");
        }
        Err(error) => {
            tracing::error!("Bootstrap failed: {error}");
            std::process::exit(1);
        }
    }

    if let Err(error) = start_server(Azure).await {
        tracing::error!("Gateway failed: {error}");
        std::process::exit(1);
    }
}
