//! Upload files to S3-compatible storage.

use leptos::prelude::*;

#[cfg(not(target_arch = "wasm32"))]
use aws_config::{BehaviorVersion, Region};

#[cfg(not(target_arch = "wasm32"))]
use aws_credential_types::Credentials;

#[cfg(not(target_arch = "wasm32"))]
use aws_sdk_s3::{config::Builder, primitives::ByteStream, Client};

#[cfg(not(target_arch = "wasm32"))]
use crate::state::AppState;

#[cfg(not(target_arch = "wasm32"))]
async fn create_s3_client(
    config: &crate::config::S3Config,
) -> Client {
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

    let s3_config = Builder::from(&shared_config)
        .force_path_style(true)
        .build();

    Client::from_conf(s3_config)
}

#[server(Upload)]
pub(crate) async fn upload_file(
    object_key: String,
    data: Vec<u8>,
) -> Result<(), ServerFnError> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let state = expect_context::<std::sync::Arc<AppState>>();
        let client = create_s3_client(&state.config.s3).await;

        client
            .put_object()
            .bucket(&state.config.s3.bucket)
            .key(&object_key)
            .body(ByteStream::from(data))
            .send()
            .await
            .map_err(|error| ServerFnError::new(error.to_string()))?;
    }

    Ok(())
}