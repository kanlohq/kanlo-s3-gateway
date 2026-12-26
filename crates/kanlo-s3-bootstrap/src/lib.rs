//! Kanlo S3 Bootstrap library
//!
//! Provides functionality to bootstrap S3 resources for different cloud providers.

pub mod bootstrap;
pub mod load_config;
pub mod types;
mod utils;

/// Represents a cloud provider for which S3 resources can be bootstrapped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Provider {
    /// Google Cloud Platform provider.
    GCP,
    /// Microsoft Azure provider.
    Azure,
}
