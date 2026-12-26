//! Main entry point for the Kanlo S3 Azure Gateway.
use kanlo_s3_bootstrap::{Provider::Azure, bootstrap::bootstrap, load_config::load_config};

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

    if let Err(error) = run().await {
        tracing::error!("Gateway failed: {error}");
        std::process::exit(1);
    }
}

async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let config = load_config(Azure)?;

    let address = format!("{}:{}", config.server.host, config.server.port);

    let listener = tokio::net::TcpListener::bind(&address).await?;

    tracing::info!("S3 Gateway listening on {address}");

    let app = axum::Router::new();

    axum::serve(listener, app).await?;

    Ok(())
}
