use crate::tool::{Tool, ToolError};
use std::path::PathBuf;

/// The user's settings.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Settings {
    /// The folder whose subfolders are the projects. `None` until the user
    /// picks one.
    pub root_dir: Option<PathBuf>,
    /// The tools offered for every project, in the order shown.
    pub tools: Vec<Tool>,
    /// The paths of the pinned projects, in the order they are listed.
    pub pinned: Vec<PathBuf>,
}

impl Settings {
    /// Checks every tool. The error names the position (counted from 1) of
    /// the first invalid tool.
    pub fn validate(&self) -> Result<(), (usize, ToolError)> {
        for (index, tool) in self.tools.iter().enumerate() {
            tool.validate().map_err(|err| (index + 1, err))?;
        }
        Ok(())
    }
}
