use crate::error::PortError;
use crate::ports::ProjectScanner;
use domain::Project;
use std::path::Path;
use std::sync::Arc;

/// Lists the projects in the root folder.
#[derive(Clone)]
pub struct ListProjects {
    scanner: Arc<dyn ProjectScanner>,
}

impl ListProjects {
    pub fn new(scanner: Arc<dyn ProjectScanner>) -> Self {
        Self { scanner }
    }

    /// The visible subfolders of `root`, sorted by name, ignoring case.
    pub fn list(&self, root: &Path) -> Result<Vec<Project>, PortError> {
        let mut projects: Vec<Project> = self
            .scanner
            .scan(root)?
            .into_iter()
            .filter(|project| !project.is_hidden())
            .collect();
        projects.sort_by_cached_key(|project| {
            (project.name().to_lowercase(), project.name().to_owned())
        });
        Ok(projects)
    }
}
