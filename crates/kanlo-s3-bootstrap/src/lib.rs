//! Kanlo S3 Bootstrap library
//!
//! Provides functionality to bootstrap S3 resources for different cloud providers.

use crate::{
    config::{AzureConfig, Config, S3Config, ServerConfig},
    utils::generates_keys::{generate_access_key, generate_secret_key},
};

pub mod config;
mod utils;

/// Represents a cloud provider for which S3 resources can be bootstrapped.
pub enum Provider {
    /// Google Cloud Platform provider.
    GCP,
    /// Microsoft Azure provider.
    Azure,
}

/// Bootstraps S3 resources for the specified cloud provider.
///
/// # Arguments
///
/// * `provider` - The cloud provider for which to bootstrap S3 resources.
pub fn bootstrap(provider: Provider) -> Result<(), Box<dyn std::error::Error>> {
    match provider {
        Provider::GCP => bootstrap_gcp(),
        Provider::Azure => bootstrap_azure(),
    }
}

fn bootstrap_gcp() -> Result<(), Box<dyn std::error::Error>> {
    // Implement GCP bootstrap logic here
    Ok(())
}

fn bootstrap_azure() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config {
        server: ServerConfig {
            host: "0.0.0.0".into(),
            port: 9000,
        },
        s3: S3Config {
            region: "us-east-1".into(),
            access_key: generate_access_key(),
            secret_key: generate_secret_key(),
        },
        azure: Some(AzureConfig {
            storage_account: String::new(),
            storage_key: String::new(),
            container: "kanlo".into(),
        }),
        gcp: None,
    };

    let contents = toml::to_string_pretty(&config)?;
    Ok(())
}
