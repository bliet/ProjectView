use crate::error::PortError;
use crate::launch::LaunchError;
use domain::{GitStatus, LaunchCommand, Project, Readme, Settings};
use std::path::Path;

/// Lists the folders inside the root folder.
pub trait ProjectScanner: Send + Sync {
    /// Every direct subfolder of `root`, in any order, hidden ones included.
    fn scan(&self, root: &Path) -> Result<Vec<Project>, PortError>;
}

/// Reads files of a project folder.
pub trait ReadmeSource: Send + Sync {
    /// The project's README, or `None` if it has none.
    fn find(&self, project: &Path) -> Result<Option<Readme>, PortError>;

    /// A file the README refers to, e.g. an image, given relative to the
    /// project folder. Fails for any file outside the project folder.
    fn read_file(&self, project: &Path, relative: &str) -> Result<Vec<u8>, PortError>;
}

/// Reads the Git state of a folder.
pub trait GitStatusReader: Send + Sync {
    /// The state of the repository at `folder`, or `None` if the folder
    /// itself is not the root of a repository.
    fn status(&self, folder: &Path) -> Result<Option<GitStatus>, PortError>;
}

/// Loads and saves the user's settings.
pub trait SettingsStore: Send + Sync {
    /// The stored settings, or `None` if there are none yet.
    fn load(&self) -> Result<Option<Settings>, PortError>;
    fn save(&self, settings: &Settings) -> Result<(), PortError>;
}

/// Starts programs.
pub trait SystemLauncher: Send + Sync {
    /// Starts the program and returns without waiting for it.
    fn launch(&self, command: &LaunchCommand) -> Result<(), LaunchError>;

    /// Opens a file or folder with the system's default application, e.g. a
    /// folder in the file manager.
    fn open_default(&self, path: &Path) -> Result<(), LaunchError>;
}
