//! Server-side application state.

use crate::config::Config;

/// Shared application state.
pub(crate) struct AppState {
    /// Application configuration.
    pub config: Config,
}