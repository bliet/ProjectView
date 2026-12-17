use application::{PortError, ProjectFolders};
use std::fs;
use std::path::Path;

/// Creates and removes project folders.
#[derive(Debug, Clone, Copy, Default)]
pub struct FsProjectFolders;

impl ProjectFolders for FsProjectFolders {
    fn exists(&self, path: &Path) -> bool {
        // `symlink_metadata` also sees broken links, which would block the
        // name as well.
        fs::symlink_metadata(path).is_ok()
    }

    fn create(&self, path: &Path) -> Result<(), PortError> {
        // `create_dir`, not `create_dir_all`: fails if the folder exists or
        // the root folder is gone.
        fs::create_dir(path)
            .map_err(|err| PortError::new(format!("Ordner {} nicht angelegt", path.display()), err))
    }

    fn remove_empty(&self, path: &Path) -> Result<(), PortError> {
        // `remove_dir` only removes empty folders.
        fs::remove_dir(path)
            .map_err(|err| PortError::new(format!("Ordner {} nicht entfernt", path.display()), err))
    }
}
