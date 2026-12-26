//! Kanlo S3 Azure integration providing Azure-specific routes.
use axum::Router;

/// Returns the Azure-specific routes for the Kanlo S3 server.
pub fn routes() -> Router {
    Router::new().route("/", axum::routing::get(|| async { "Hello, Azure!" }))
}
