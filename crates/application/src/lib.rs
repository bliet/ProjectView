//! Use cases of projectView and the port traits the adapters implement.
//!
//! Ports are synchronous; the UI runs use cases off its thread.

mod error;
mod git_status;
mod launch;
mod ports;
mod projects;
mod readme;
mod settings;

pub use error::PortError;
pub use git_status::LoadGitStatus;
pub use launch::{LaunchError, LaunchTool, LaunchToolError};
pub use ports::{GitStatusReader, ProjectScanner, ReadmeSource, SettingsStore, SystemLauncher};
pub use projects::ListProjects;
pub use readme::LoadReadme;
pub use settings::{ManageSettings, SaveSettingsError, default_tools};
