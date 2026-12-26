//! Server-side application state.

use aws_sdk_s3::Client;

/// Shared application state.
pub(crate) struct AppState {
    /// Application configuration.
    pub s3: Client,
    /// S3 bucket name.
    pub bucket: String,
}
