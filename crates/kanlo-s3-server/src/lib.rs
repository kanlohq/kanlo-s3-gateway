//! Kanlo S3 Server library providing functionality to start the server.

mod app;
use kanlo_s3_bootstrap::{Provider, load_config::load_config};

use crate::app::S3Server;

/// Starts the Kanlo S3 server.
///
/// # Errors
///
/// Returns an error if the server fails to start or if the configuration cannot be loaded.
pub async fn start_server(provider: Provider) -> Result<(), Box<dyn std::error::Error>> {
    let config = load_config(provider)?;

    let address = format!("{}:{}", config.server.host, config.server.port);
    let listener = tokio::net::TcpListener::bind(&address).await?;

    let provider_routes = match provider {
        Provider::Azure => kanlo_s3_azure::routes(),
        Provider::GCP => kanlo_s3_gcp::routes(),
    };

    let app = S3Server::new().with_routes(provider_routes);

    tracing::info!("S3 Gateway listening on {}", listener.local_addr()?);

    axum::serve(listener, app).await?;

    Ok(())
}
