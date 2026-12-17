//! Use cases of projectView and the port traits the adapters implement.
//!
//! Ports are synchronous; the UI runs use cases off its thread.

mod create;
mod documents;
mod error;
mod git_status;
mod launch;
mod ports;
mod projects;
mod settings;

pub use create::{CloneError, CreateProject, CreateProjectError};
pub use documents::LoadDocuments;
pub use error::PortError;
pub use git_status::LoadGitStatus;
pub use launch::{LaunchError, LaunchTool, LaunchToolError};
pub use ports::{
    CredentialPrompter, GitRepositories, GitStatusReader, ProjectFiles, ProjectFolders,
    ProjectScanner, RepositoryCloner, SettingsStore, SystemLauncher,
};
pub use projects::ListProjects;
pub use settings::{ManageSettings, SaveSettingsError, default_tools};
