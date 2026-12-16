use crate::ports::SystemLauncher;
use domain::{Project, Tool, ToolError};
use std::path::Path;
use std::sync::Arc;
use thiserror::Error;

/// Why a program could not be started.
#[derive(Debug, Error)]
pub enum LaunchError {
    #[error("Programm „{0}“ nicht gefunden")]
    NotFound(String),
    #[error("„{program}“ konnte nicht gestartet werden: {source}")]
    Failed {
        program: String,
        #[source]
        source: std::io::Error,
    },
}

#[derive(Debug, Error)]
pub enum LaunchToolError {
    #[error("Das Tool ist ungültig: {0}")]
    InvalidTool(#[from] ToolError),
    #[error(transparent)]
    Launch(#[from] LaunchError),
}

/// Opens a project with a tool or with the system's default applications.
#[derive(Clone)]
pub struct LaunchTool {
    launcher: Arc<dyn SystemLauncher>,
}

impl LaunchTool {
    pub fn new(launcher: Arc<dyn SystemLauncher>) -> Self {
        Self { launcher }
    }

    /// Starts `tool` for `project`.
    pub fn launch(&self, tool: &Tool, project: &Project) -> Result<(), LaunchToolError> {
        tool.validate()?;
        self.launcher.launch(&tool.command_for(project))?;
        Ok(())
    }

    /// Opens the project folder in the file manager.
    pub fn open_folder(&self, project: &Project) -> Result<(), LaunchError> {
        self.launcher.open_default(project.path())
    }

    /// Opens a file with its default application, e.g. a document linked
    /// from the README.
    pub fn open_file(&self, path: &Path) -> Result<(), LaunchError> {
        self.launcher.open_default(path)
    }
}
