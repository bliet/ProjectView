use application::{PortError, ProjectFiles};
use std::fs;
use std::io;
use std::path::{Component, Path};

/// Lists and reads the files of project folders.
#[derive(Debug, Clone, Copy, Default)]
pub struct FsProjectFiles;

impl ProjectFiles for FsProjectFiles {
    fn list(&self, project: &Path) -> Result<Vec<String>, PortError> {
        let entries = fs::read_dir(project).map_err(|err| {
            PortError::new(format!("Ordner {} nicht lesbar", project.display()), err)
        })?;
        Ok(entries
            // An entry that vanished or cannot be read is left out.
            .filter_map(Result::ok)
            // `Path::is_file` follows symbolic links, so links to files
            // count. They can only be read if they stay inside the project.
            .filter(|entry| entry.path().is_file())
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect())
    }

    fn read(&self, project: &Path, relative: &str) -> Result<Vec<u8>, PortError> {
        let context = || format!("{relative} in {} nicht lesbar", project.display());
        let relative_path = Path::new(relative);
        if relative_path
            .components()
            .any(|c| !matches!(c, Component::Normal(_) | Component::CurDir))
        {
            return Err(PortError::new(context(), outside_project()));
        }
        // Resolve symbolic links on both sides, so a link inside the project
        // cannot point outside of it.
        let root = fs::canonicalize(project).map_err(|err| PortError::new(context(), err))?;
        let file = fs::canonicalize(root.join(relative_path))
            .map_err(|err| PortError::new(context(), err))?;
        if !file.starts_with(&root) {
            return Err(PortError::new(context(), outside_project()));
        }
        fs::read(&file).map_err(|err| PortError::new(context(), err))
    }
}

fn outside_project() -> io::Error {
    io::Error::new(
        io::ErrorKind::PermissionDenied,
        "die Datei liegt außerhalb des Projektordners",
    )
}
