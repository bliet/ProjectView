use application::{PortError, ReadmeSource};
use domain::Readme;
use std::fs;
use std::io;
use std::path::{Component, Path};

/// README file names in the order they are preferred, in lower case.
const README_NAMES: [&str; 4] = ["readme.md", "readme.markdown", "readme", "readme.txt"];

/// Finds and reads READMEs in project folders.
#[derive(Debug, Clone, Copy, Default)]
pub struct FsReadmeSource;

impl ReadmeSource for FsReadmeSource {
    fn find(&self, project: &Path) -> Result<Option<Readme>, PortError> {
        let entries = fs::read_dir(project).map_err(|err| {
            PortError::new(format!("Ordner {} nicht lesbar", project.display()), err)
        })?;
        let mut candidates: Vec<(usize, String)> = entries
            .filter_map(Result::ok)
            .filter(|entry| entry.path().is_file())
            .filter_map(|entry| {
                let name = entry.file_name().to_string_lossy().into_owned();
                let rank = README_NAMES
                    .iter()
                    .position(|&readme| name.to_lowercase() == readme)?;
                Some((rank, name))
            })
            .collect();
        // Sorting by name as well makes the choice stable when the file
        // system holds both `README.md` and `readme.md`.
        candidates.sort();
        let Some((_, name)) = candidates.into_iter().next() else {
            return Ok(None);
        };
        let file = project.join(&name);
        let bytes = fs::read(&file)
            .map_err(|err| PortError::new(format!("{} nicht lesbar", file.display()), err))?;
        let content = String::from_utf8_lossy(&bytes).into_owned();
        Ok(Some(Readme::new(name, content)))
    }

    fn read_file(&self, project: &Path, relative: &str) -> Result<Vec<u8>, PortError> {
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
