use crate::error::PortError;
use crate::ports::GitStatusReader;
use domain::GitStatus;
use std::path::Path;
use std::sync::Arc;

/// Loads the branch and dirty state of a project.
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
}
