use crate::project::Project;
use std::path::PathBuf;
use thiserror::Error;

/// Replaced by the project's full path in a tool's arguments.
pub const PATH_PLACEHOLDER: &str = "{path}";
/// Replaced by the project's folder name in a tool's arguments.
pub const NAME_PLACEHOLDER: &str = "{name}";

/// An external program the user can open a project with, e.g. an editor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tool {
    /// The label of the action, e.g. "In Visual Studio Code öffnen".
    pub name: String,
    /// The program: a name looked up in `PATH` or a full path.
    pub program: String,
    /// The arguments, which may contain [`PATH_PLACEHOLDER`] and
    /// [`NAME_PLACEHOLDER`].
    pub args: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ToolError {
    #[error("Der Name fehlt")]
    EmptyName,
    #[error("Das Programm fehlt")]
    EmptyProgram,
}

/// A fully resolved program call for one project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchCommand {
    pub program: String,
    pub args: Vec<String>,
    /// The project folder, which the program starts in.
    pub working_dir: PathBuf,
}

impl Tool {
    pub fn new(name: impl Into<String>, program: impl Into<String>, args: &[&str]) -> Self {
        Self {
            name: name.into(),
            program: program.into(),
            args: args.iter().map(|&arg| arg.to_owned()).collect(),
        }
    }

    /// A tool needs a name and a program.
    pub fn validate(&self) -> Result<(), ToolError> {
        if self.name.trim().is_empty() {
            return Err(ToolError::EmptyName);
        }
        if self.program.trim().is_empty() {
            return Err(ToolError::EmptyProgram);
        }
        Ok(())
    }

    /// The call that opens `project` with this tool. The placeholders in the
    /// arguments are replaced; a tool without arguments gets the project
    /// path as its only argument.
    pub fn command_for(&self, project: &Project) -> LaunchCommand {
        let path = project.path().display().to_string();
        let args = if self.args.is_empty() {
            vec![path]
        } else {
            self.args
                .iter()
                .map(|arg| {
                    arg.replace(PATH_PLACEHOLDER, &path)
                        .replace(NAME_PLACEHOLDER, project.name())
                })
                .collect()
        };
        LaunchCommand {
            program: self.program.trim().to_owned(),
            args,
            working_dir: project.path().to_path_buf(),
        }
    }
}
