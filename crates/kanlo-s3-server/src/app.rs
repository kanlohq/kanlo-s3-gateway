use axum::{Router, routing::get};

pub(crate) struct S3Server;

impl S3Server {
    pub(crate) fn new() -> Self {
        Self
    }

    pub(crate) fn router(&self) -> Router {
        Router::new().route("/health", get(health))
    }

    pub(crate) fn with_routes(&self, routes: Router) -> Router {
        self.router().merge(routes)
    }
}

async fn health() -> &'static str {
    "OK"
}
