//! Kanlo S3 Server library providing functionality to start the server.

mod app;

use app::app;
use kanlo_s3_bootstrap::{Provider, load_config::load_config};

/// Starts the Kanlo S3 server.
///
/// # Errors
///
/// Returns an error if the server fails to start or if the configuration cannot be loaded.
pub async fn start_server(provider: Provider) -> Result<(), Box<dyn std::error::Error>> {
    let config = load_config(provider)?;

    let address = format!("{}:{}", config.server.host, config.server.port);

    let listener = tokio::net::TcpListener::bind(&address).await?;

    tracing::info!("S3 Gateway listening on {}", listener.local_addr()?);

    axum::serve(listener, app().await).await?;

    Ok(())
}
