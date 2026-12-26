//! Kanlo S3 GCP integration providing GCP-specific routes.
use axum::Router;

/// Returns the GCP-specific routes for the Kanlo S3 server.
pub fn routes() -> Router {
    Router::new().route("/", axum::routing::get(|| async { "Hello, GCP!" }))
}
