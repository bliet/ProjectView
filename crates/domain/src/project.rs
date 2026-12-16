use std::path::{Path, PathBuf};

/// A project: one direct subfolder of the root folder.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Project {
    name: String,
    path: PathBuf,
}

impl Project {
    /// A project at `path`, named after the last component of the path.
    pub fn new(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        let name = path.file_name().map_or_else(
            || path.display().to_string(),
            |name| name.to_string_lossy().into_owned(),
        );
        Self { name, path }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Hidden folders (`.git`, `.cache` …) are not projects.
    pub fn is_hidden(&self) -> bool {
        self.name.starts_with('.')
    }
}
