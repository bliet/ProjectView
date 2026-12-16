use crate::error::PortError;
use crate::ports::ReadmeSource;
use domain::Readme;
use std::path::Path;
use std::sync::Arc;

/// Loads a project's README and the files it refers to.
#[derive(Clone)]
pub struct LoadReadme {
    source: Arc<dyn ReadmeSource>,
}

impl LoadReadme {
    pub fn new(source: Arc<dyn ReadmeSource>) -> Self {
        Self { source }
    }

    pub fn load(&self, project: &Path) -> Result<Option<Readme>, PortError> {
        self.source.find(project)
    }

    /// A file inside the project, such as an image in the README.
    pub fn file(&self, project: &Path, relative: &str) -> Result<Vec<u8>, PortError> {
        self.source.read_file(project, relative)
    }
}
