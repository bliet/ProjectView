//! Adapter for the settings file in the user's config directory.

use application::{PortError, SettingsStore, default_tools};
use directories::ProjectDirs;
use domain::{Settings, Tool};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use thiserror::Error;

const FILE_NAME: &str = "settings.json";
const FORMAT_VERSION: u32 = 1;

#[derive(Debug, Error)]
#[error("cannot determine the user config directory (no home directory found)")]
pub struct ConfigDirError;

/// The app's directory inside the platform's user config directory:
/// `~/.config/projectview` on Linux, `%APPDATA%\projectView\config` on
/// Windows.
pub fn config_dir() -> Result<PathBuf, ConfigDirError> {
    ProjectDirs::from("", "", "projectView")
        .map(|dirs| dirs.config_dir().to_path_buf())
        .ok_or(ConfigDirError)
}

/// Stores the settings as a JSON file.
#[derive(Debug, Clone)]
pub struct JsonSettingsStore {
    file: PathBuf,
}

/// Every field has a default, so files written by older or newer versions
/// still load.
#[derive(Serialize, Deserialize)]
#[serde(default)]
struct SettingsFile {
    version: u32,
    root_dir: Option<PathBuf>,
    /// `None` if the file has no tool list, which gives the default tools.
    tools: Option<Vec<ToolEntry>>,
    /// Paths of the pinned projects, in list order.
    pinned: Vec<PathBuf>,
}

impl Default for SettingsFile {
    fn default() -> Self {
        Self {
            version: FORMAT_VERSION,
            root_dir: None,
            tools: None,
            pinned: Vec::new(),
        }
    }
}

#[derive(Serialize, Deserialize)]
struct ToolEntry {
    name: String,
    program: String,
    #[serde(default)]
    args: Vec<String>,
}

impl JsonSettingsStore {
    /// A store that reads and writes `file`.
    pub fn new(file: impl Into<PathBuf>) -> Self {
        Self { file: file.into() }
    }

    /// A store for the file in the app's config directory.
    pub fn in_config_dir(dir: &Path) -> Self {
        Self::new(dir.join(FILE_NAME))
    }

    pub fn file(&self) -> &Path {
        &self.file
    }

    fn context(&self, what: &str) -> String {
        format!("{what} {}", self.file.display())
    }
}

impl SettingsStore for JsonSettingsStore {
    fn load(&self) -> Result<Option<Settings>, PortError> {
        let content = match fs::read_to_string(&self.file) {
            Ok(content) => content,
            Err(err) if err.kind() == ErrorKind::NotFound => return Ok(None),
            Err(err) => return Err(PortError::new(self.context("Kann nicht lesen:"), err)),
        };
        let file: SettingsFile = serde_json::from_str(&content)
            .map_err(|err| PortError::new(self.context("Ungültige Einstellungen in"), err))?;
        let tools = match file.tools {
            Some(entries) => entries
                .into_iter()
                .map(|entry| Tool {
                    name: entry.name,
                    program: entry.program,
                    args: entry.args,
                })
                .collect(),
            None => default_tools(),
        };
        Ok(Some(Settings {
            root_dir: file.root_dir,
            tools,
            pinned: file.pinned,
        }))
    }

    fn save(&self, settings: &Settings) -> Result<(), PortError> {
        let data = SettingsFile {
            version: FORMAT_VERSION,
            root_dir: settings.root_dir.clone(),
            pinned: settings.pinned.clone(),
            tools: Some(
                settings
                    .tools
                    .iter()
                    .map(|tool| ToolEntry {
                        name: tool.name.clone(),
                        program: tool.program.clone(),
                        args: tool.args.clone(),
                    })
                    .collect(),
            ),
        };
        let json = serde_json::to_string_pretty(&data)
            .map_err(|err| PortError::new(self.context("Kann nicht serialisieren:"), err))?;
        if let Some(parent) = self.file.parent() {
            fs::create_dir_all(parent).map_err(|err| {
                PortError::new(self.context("Kann Ordner nicht anlegen für"), err)
            })?;
        }
        // Write a sibling file and rename it, so a crash never leaves a
        // half-written file behind.
        let tmp = self.file.with_extension("json.tmp");
        fs::write(&tmp, json)
            .map_err(|err| PortError::new(self.context("Kann nicht schreiben:"), err))?;
        fs::rename(&tmp, &self.file)
            .map_err(|err| PortError::new(self.context("Kann nicht schreiben:"), err))
    }
}
