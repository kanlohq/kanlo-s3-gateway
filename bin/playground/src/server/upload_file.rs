//! Server functions for the S3 Playground.

use leptos::prelude::*;

#[server(Upload)]
pub(crate) async fn upload_file(
    object_key: String,
    data: Vec<u8>,
) -> Result<(), ServerFnError> {
    // TODO: S3 Gateway aufrufen
    println!("Uploading file with key: {}", object_key);
    println!("File data length: {}", data.len());

    Ok(())
}