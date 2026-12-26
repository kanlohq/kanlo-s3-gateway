//! Upload files to S3-compatible storage.

use leptos::prelude::*;

#[server(Upload)]
pub(crate) async fn upload_file(object_key: String, data: Vec<u8>) -> Result<(), ServerFnError> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        use crate::state::AppState;
        use aws_sdk_s3::primitives::ByteStream;
        use std::sync::Arc;

        let state = expect_context::<Arc<AppState>>();

        state
            .s3
            .put_object()
            .bucket(&state.bucket)
            .key(&object_key)
            .body(ByteStream::from(data))
            .send()
            .await
            .map_err(|error| ServerFnError::new(error.to_string()))?;
    }

    Ok(())
}
