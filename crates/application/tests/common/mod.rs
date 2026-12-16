//! Hand-written fakes of the ports.
#![allow(dead_code)]

use application::{LaunchError, PortError, ProjectScanner, SettingsStore, SystemLauncher};
use domain::{LaunchCommand, Project, Settings};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub struct FakeScanner(pub Vec<&'static str>);

impl ProjectScanner for FakeScanner {
    fn scan(&self, root: &Path) -> Result<Vec<Project>, PortError> {
        Ok(self
            .0
            .iter()
            .map(|name| Project::new(root.join(name)))
            .collect())
    }
}

#[derive(Default)]
pub struct MemorySettingsStore {
    pub stored: Mutex<Option<Settings>>,
}

impl SettingsStore for MemorySettingsStore {
    fn load(&self) -> Result<Option<Settings>, PortError> {
        Ok(self.stored.lock().unwrap().clone())
    }

    fn save(&self, settings: &Settings) -> Result<(), PortError> {
        *self.stored.lock().unwrap() = Some(settings.clone());
        Ok(())
    }
}

#[derive(Default)]
pub struct RecordingLauncher {
    pub launched: Mutex<Vec<LaunchCommand>>,
    pub opened: Mutex<Vec<PathBuf>>,
    pub missing_program: bool,
}

impl SystemLauncher for RecordingLauncher {
    fn launch(&self, command: &LaunchCommand) -> Result<(), LaunchError> {
        if self.missing_program {
            return Err(LaunchError::NotFound(command.program.clone()));
        }
        self.launched.lock().unwrap().push(command.clone());
        Ok(())
    }

    fn open_default(&self, path: &Path) -> Result<(), LaunchError> {
        self.opened.lock().unwrap().push(path.to_path_buf());
        Ok(())
    }
}
