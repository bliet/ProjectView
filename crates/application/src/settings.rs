use crate::error::PortError;
use crate::ports::SettingsStore;
use domain::{Settings, Tool, ToolError};
use std::sync::Arc;
use thiserror::Error;

/// The tools offered before the user changes anything.
pub fn default_tools() -> Vec<Tool> {
    vec![
        Tool::new("In Visual Studio Code öffnen", "code", &["{path}"]),
        Tool::new("In MyGitTool öffnen", "mygittool", &["{path}"]),
    ]
}

#[derive(Debug, Error)]
pub enum SaveSettingsError {
    #[error("Tool {position}: {error}")]
    InvalidTool { position: usize, error: ToolError },
    #[error(transparent)]
    Storage(#[from] PortError),
}

/// Loads and saves the user's settings.
#[derive(Clone)]
pub struct ManageSettings {
    store: Arc<dyn SettingsStore>,
}

impl ManageSettings {
    pub fn new(store: Arc<dyn SettingsStore>) -> Self {
        Self { store }
    }

    /// The stored settings, or the defaults (no root folder, the default
    /// tools) if nothing is stored yet.
    pub fn load(&self) -> Result<Settings, PortError> {
        Ok(self.store.load()?.unwrap_or_else(|| Settings {
            tools: default_tools(),
            ..Settings::default()
        }))
    }

    /// Saves the settings if every tool is valid.
    pub fn save(&self, settings: &Settings) -> Result<(), SaveSettingsError> {
        settings
            .validate()
            .map_err(|(position, error)| SaveSettingsError::InvalidTool { position, error })?;
        self.store.save(settings)?;
        Ok(())
    }
}
