use application::{PortError, ProjectScanner};
use domain::Project;
use std::fs;
use std::path::Path;

/// Lists the subfolders of the root folder. Symbolic links to folders count
/// as folders.
#[derive(Debug, Clone, Copy, Default)]
pub struct FsProjectScanner;

impl ProjectScanner for FsProjectScanner {
    fn scan(&self, root: &Path) -> Result<Vec<Project>, PortError> {
        let entries = fs::read_dir(root).map_err(|err| {
            PortError::new(format!("Ordner {} nicht lesbar", root.display()), err)
        })?;
        Ok(entries
            // An entry that vanished or cannot be read is not a project.
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            // `fs::metadata` follows symbolic links.
            .filter(|path| fs::metadata(path).is_ok_and(|meta| meta.is_dir()))
            .map(Project::new)
            .collect())
    }
}
