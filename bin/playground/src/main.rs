//! A small Web UI for testing the Kanlo S3 Gateway.

mod app;
mod client;
mod server;

#[cfg(not(target_arch = "wasm32"))]
mod http;

#[cfg(not(target_arch = "wasm32"))]
mod shell;

#[cfg(not(target_arch = "wasm32"))]
use std::net::{Ipv4Addr, SocketAddr};

#[cfg(not(target_arch = "wasm32"))]
use leptos::config::LeptosOptions;

#[cfg(not(target_arch = "wasm32"))]
use crate::http::playground_app;

#[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
use crate::app::App;
#[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
use leptos::view;

/// Hydrate the application when running in the browser with the "hydrate" feature enabled.
#[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    console_error_panic_hook::set_once();
    leptos::mount::hydrate_body(|| view! { <App/> });
}

#[cfg(not(target_arch = "wasm32"))]
#[tokio::main]
async fn main() -> std::io::Result<()> {
    tracing_subscriber::fmt::init();

    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, 12345));

    let options = LeptosOptions::builder()
        .output_name("kanlo-s3-playground")
        .site_root("pkg")
        .site_pkg_dir("pkg")
        .site_addr(addr)
        .build();

    let router = playground_app(options);
    let listener = tokio::net::TcpListener::bind(addr).await?;

    tracing::info!("Kanlo S3 Playground listening on {addr}");

    axum::serve(listener, router).await
}

#[cfg(target_arch = "wasm32")]
fn main() {}