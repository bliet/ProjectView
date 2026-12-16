//! Pure types and rules of projectView. No I/O.

mod args;
mod filter;
mod git_status;
mod project;
mod readme;
mod settings;
mod tool;

pub use args::{ArgsError, join_args, split_args};
pub use filter::matches_filter;
pub use git_status::{GitStatus, Head};
pub use project::Project;
pub use readme::{Readme, ReadmeFormat};
pub use settings::Settings;
pub use tool::{LaunchCommand, NAME_PLACEHOLDER, PATH_PLACEHOLDER, Tool, ToolError};
