use crate::error::PortError;
use crate::ports::GitStatusReader;
use domain::{GitDetails, GitStatus};
use std::path::Path;
use std::sync::Arc;

/// Loads the Git state of a project: the short state for the list, the
/// details for the selected project.
#[derive(Clone)]
pub struct LoadGitStatus {
    reader: Arc<dyn GitStatusReader>,
}

impl LoadGitStatus {
    pub fn new(reader: Arc<dyn GitStatusReader>) -> Self {
        Self { reader }
    }

    /// The state, or `None` if the project is not a Git repository.
    pub fn load(&self, project: &Path) -> Result<Option<GitStatus>, PortError> {
        self.reader.status(project)
    }

    /// The details, or `None` if the project is not a Git repository.
    pub fn details(&self, project: &Path) -> Result<Option<GitDetails>, PortError> {
        self.reader.details(project)
    }
}
