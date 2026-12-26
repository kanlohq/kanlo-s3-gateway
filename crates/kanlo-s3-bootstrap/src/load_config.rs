//! Loads the configuration for the specified cloud provider.
use crate::{Provider, types::config::Config};

/// Loads the configuration for the specified cloud provider.
///
/// # Arguments
///
/// * `provider` - The cloud provider for which to load the configuration.
pub fn load_config(provider: Provider) -> Result<Config, Box<dyn std::error::Error>> {
    let path = match std::env::var("CONFIG_FILE") {
        Ok(path) => std::path::PathBuf::from(path),
        Err(_) => std::env::current_exe()?
            .parent()
            .ok_or("Could not determine executable directory")?
            .join(format!(
                "config.{}.toml",
                match provider {
                    Provider::GCP => "gcp",
                    Provider::Azure => "azure",
                }
            )),
    };

    let contents = std::fs::read_to_string(&path)?;
    let config: Config = toml::from_str(&contents)?;

    Ok(config)
}
