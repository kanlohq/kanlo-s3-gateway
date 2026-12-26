//! Main entry point for the Kanlo S3 Azure Gateway.

use kanlo_s3_bootstrap::{Provider::Azure, bootstrap::bootstrap};

fn main() {
    tracing_subscriber::fmt::init();

    match bootstrap(Azure) {
        Ok(true) => {
            tracing::info!("Configuration completed successfully.");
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

    tracing::info!("Bootstrap completed successfully.");
}
