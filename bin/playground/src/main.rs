//! A small Web UI for testing the Kanlo S3 Gateway.

mod app;
mod client;
mod server;

#[cfg(not(target_arch = "wasm32"))]
mod http;

#[cfg(not(target_arch = "wasm32"))]
mod config;

#[cfg(not(target_arch = "wasm32"))]
mod state;

#[cfg(not(target_arch = "wasm32"))]
mod shell;

#[cfg(not(target_arch = "wasm32"))]
use std::net::{Ipv4Addr, SocketAddr};

#[cfg(not(target_arch = "wasm32"))]
use std::sync::Arc;

#[cfg(not(target_arch = "wasm32"))]
use aws_config::{BehaviorVersion, Region};
#[cfg(not(target_arch = "wasm32"))]
use aws_credential_types::Credentials;
#[cfg(not(target_arch = "wasm32"))]
use aws_sdk_s3::Client;

#[cfg(not(target_arch = "wasm32"))]
use aws_sdk_s3::config::Builder;
#[cfg(not(target_arch = "wasm32"))]
use leptos::config::LeptosOptions;

#[cfg(not(target_arch = "wasm32"))]
use crate::config::Config;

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
use crate::state::AppState;

#[cfg(not(target_arch = "wasm32"))]
#[tokio::main]
async fn main() -> std::io::Result<()> {
    tracing_subscriber::fmt::init();

    let config_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("config.toml");

    let config: Config = toml::from_str(&std::fs::read_to_string(config_path)?)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;

    let s3_client: Client = create_s3_client(&config.s3).await;

    let state = Arc::new(AppState {
        s3: s3_client,
        bucket: config.s3.bucket,
    });

    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, 12345));

    let options = LeptosOptions::builder()
        .output_name("kanlo-s3-playground")
        .site_root("pkg")
        .site_pkg_dir("pkg")
        .site_addr(addr)
        .build();

    let router = playground_app(options, state);
    let listener = tokio::net::TcpListener::bind(addr).await?;

    tracing::info!("Kanlo S3 Playground listening on {addr}");

    axum::serve(listener, router).await
}

#[cfg(target_arch = "wasm32")]
fn main() {}

#[cfg(not(target_arch = "wasm32"))]
async fn create_s3_client(config: &crate::config::S3Config) -> Client {
    let shared_config = aws_config::defaults(BehaviorVersion::latest())
        .region(Region::new(config.region.clone()))
        .credentials_provider(Credentials::new(
            config.access_key.clone(),
            config.secret_key.clone(),
            None,
            None,
            "kanlo-s3-playground",
        ))
        .endpoint_url(&config.endpoint)
        .load()
        .await;

    let s3_config = Builder::from(&shared_config).force_path_style(true).build();

    Client::from_conf(s3_config)
}
