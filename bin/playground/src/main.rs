//! A small Web UI for testing the Kanlo S3 Gateway.

use std::net::{Ipv4Addr, SocketAddr};

use axum::Router;
use leptos::prelude::*;
use leptos_axum::{LeptosRoutes, generate_route_list};

#[component]
fn App() -> impl IntoView {
    view! {
        <main>
            <h1>"Kanlo S3 Playground"</h1>
        </main>
    }
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    tracing_subscriber::fmt::init();

    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, 12345));

    let options = LeptosOptions::builder()
        .output_name("kanlo-s3-playground")
        .site_addr(addr)
        .build();

    let routes = generate_route_list(App);

    let router = Router::new()
        .leptos_routes(&options, routes, App)
        .with_state(options);

    let listener = tokio::net::TcpListener::bind(addr).await?;

    tracing::info!("Kanlo S3 Playground listening on {addr}");

    axum::serve(listener, router).await
}