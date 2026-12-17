//! Pure types and rules of projectView. No I/O.

mod args;
mod credentials;
mod document;
mod filter;
mod git_status;
mod new_project;
mod pins;
mod project;
mod settings;
mod tool;

pub use args::{ArgsError, join_args, split_args};
pub use credentials::{CredentialPrompt, PromptKind};
pub use document::{Document, DocumentFormat, select_documents};
pub use filter::matches_filter;
pub use git_status::{ChangeCounts, CommitSummary, GitDetails, GitStatus, Head, Upstream};
pub use new_project::{
    NewProject, NewProjectError, ProjectName, ProjectNameError, name_from_clone_url,
};
pub use pins::{arrange_pinned, move_pin, pin_index, toggle_pin};
pub use project::Project;
pub use settings::Settings;
pub use tool::{LaunchCommand, NAME_PLACEHOLDER, PATH_PLACEHOLDER, Tool, ToolError};
