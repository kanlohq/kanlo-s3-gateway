//! Kanlo S3 Bootstrap library
//!
//! Provides functionality to bootstrap S3 resources for different cloud providers.

pub mod config;
pub mod bootstrap;
mod utils;

/// Represents a cloud provider for which S3 resources can be bootstrapped.
pub enum Provider {
    /// Google Cloud Platform provider.
    GCP,
    /// Microsoft Azure provider.
    Azure,
}
