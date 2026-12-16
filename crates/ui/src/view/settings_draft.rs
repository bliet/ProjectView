//! The settings while the user edits them.

use application::default_tools;
use domain::{Settings, Tool, join_args, split_args};
use std::path::PathBuf;

/// One tool row in the settings, with the arguments as one editable line.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ToolDraft {
    pub name: String,
    pub program: String,
    pub args: String,
}

impl From<&Tool> for ToolDraft {
    fn from(tool: &Tool) -> Self {
        Self {
            name: tool.name.clone(),
            program: tool.program.clone(),
            args: join_args(&tool.args),
        }
    }
}

/// The settings dialog's state, applied only on save.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SettingsDraft {
    pub root_dir: Option<PathBuf>,
    pub tools: Vec<ToolDraft>,
    /// Not edited here, but kept when the settings are saved.
    pub pinned: Vec<PathBuf>,
}

impl SettingsDraft {
    pub fn from_settings(settings: &Settings) -> Self {
        Self {
            root_dir: settings.root_dir.clone(),
            tools: settings.tools.iter().map(ToolDraft::from).collect(),
            pinned: settings.pinned.clone(),
        }
    }

    /// Adds an empty tool at the end.
    pub fn add_tool(&mut self) {
        self.tools.push(ToolDraft {
            args: "{path}".to_owned(),
            ..ToolDraft::default()
        });
    }

    pub fn remove_tool(&mut self, index: usize) {
        if index < self.tools.len() {
            self.tools.remove(index);
        }
    }

    /// Swaps the tool with the one before it.
    pub fn move_up(&mut self, index: usize) {
        if index > 0 && index < self.tools.len() {
            self.tools.swap(index - 1, index);
        }
    }

    /// Swaps the tool with the one after it.
    pub fn move_down(&mut self, index: usize) {
        if index + 1 < self.tools.len() {
            self.tools.swap(index, index + 1);
        }
    }

    /// Replaces the tools with the defaults; the root folder stays.
    pub fn restore_default_tools(&mut self) {
        self.tools = default_tools().iter().map(ToolDraft::from).collect();
    }

    /// The settings to save, or a message for the user. Names and programs
    /// are trimmed.
    pub fn to_settings(&self) -> Result<Settings, String> {
        let tools = self
            .tools
            .iter()
            .enumerate()
            .map(|(index, draft)| {
                let args =
                    split_args(&draft.args).map_err(|err| format!("Tool {}: {err}", index + 1))?;
                let tool = Tool {
                    name: draft.name.trim().to_owned(),
                    program: draft.program.trim().to_owned(),
                    args,
                };
                tool.validate()
                    .map_err(|err| format!("Tool {}: {err}", index + 1))?;
                Ok(tool)
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok(Settings {
            root_dir: self.root_dir.clone(),
            tools,
            pinned: self.pinned.clone(),
        })
    }
}
