use axum::{Router, routing::get};

pub(crate) async fn app() -> Router {
    Router::new().route("/health", get(|| async { "OK" }))
}
