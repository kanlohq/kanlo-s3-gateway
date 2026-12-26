//! Kanlo S3 Bootstrap configuration structures
//!
//! Defines the configuration structures for bootstrapping S3 resources across different cloud providers.
use serde::{Deserialize, Serialize};

/// Kanlo S3 Bootstrap configuration module
#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    /// Server configuration for the bootstrap process.
    pub server: ServerConfig,
    /// S3 configuration for the bootstrap process.
    pub s3: S3Config,

    /// Azure-specific configuration for the bootstrap process.
    pub azure: Option<AzureConfig>,
    /// GCP-specific configuration for the bootstrap process.
    pub gcp: Option<GcpConfig>,
}

/// Server configuration for the bootstrap process.
#[derive(Debug, Serialize, Deserialize)]
pub struct ServerConfig {
    /// Host for the server to bind to.
    pub host: String,
    /// Port for the server to listen on.
    pub port: u16,
}

/// S3 configuration for the bootstrap process.
#[derive(Debug, Serialize, Deserialize)]
pub struct S3Config {
    /// AWS region for the S3 bucket.
    pub region: String,
    /// Access key for the S3 bucket.
    pub access_key: String,
    /// Secret key for the S3 bucket.
    pub secret_key: String,
}

/// Azure-specific configuration for the bootstrap process.
#[derive(Debug, Serialize, Deserialize)]
pub struct AzureConfig {
    /// Azure storage account name.
    pub storage_account: String,
    /// Azure storage account key.
    pub storage_key: String,
    /// Azure container name.
    pub container: String,
}

/// GCP-specific configuration for the bootstrap process.
#[derive(Debug, Serialize, Deserialize)]
pub struct GcpConfig {
    /// GCP project ID.
    pub project_id: String,
    /// GCP bucket name.
    pub bucket: String,
    /// Path to the GCP credentials file.
    pub credentials_file: String,
}
