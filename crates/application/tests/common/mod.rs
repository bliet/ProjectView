//! Hand-written fakes of the ports.
#![allow(dead_code)]

use application::{
    CloneError, CredentialPrompter, GitRepositories, LaunchError, PortError, ProjectFolders,
    ProjectScanner, RepositoryCloner, SettingsStore, SystemLauncher,
};
use domain::{CredentialPrompt, LaunchCommand, Project, Settings};
use std::collections::BTreeSet;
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

/// Folders, a repository and clones in memory. Records what was done.
#[derive(Default)]
pub struct FakeDisk {
    pub folders: Mutex<BTreeSet<PathBuf>>,
    pub repositories: Mutex<Vec<PathBuf>>,
    pub clones: Mutex<Vec<(String, PathBuf)>>,
    pub fail_init: bool,
    pub clone_error: Option<&'static str>,
    /// A question the clone asks before it succeeds; a clone without an
    /// answer fails.
    pub clone_asks: Option<&'static str>,
}

impl FakeDisk {
    pub fn with_folder(path: &str) -> Self {
        let disk = Self::default();
        disk.folders.lock().unwrap().insert(PathBuf::from(path));
        disk
    }

    pub fn has_folder(&self, path: &str) -> bool {
        self.folders.lock().unwrap().contains(Path::new(path))
    }
}

impl ProjectFolders for FakeDisk {
    fn exists(&self, path: &Path) -> bool {
        self.folders.lock().unwrap().contains(path)
    }

    fn create(&self, path: &Path) -> Result<(), PortError> {
        if !self.folders.lock().unwrap().insert(path.to_path_buf()) {
            return Err(PortError::new("create", "exists"));
        }
        Ok(())
    }

    fn remove_empty(&self, path: &Path) -> Result<(), PortError> {
        self.folders.lock().unwrap().remove(path);
        Ok(())
    }
}

impl GitRepositories for FakeDisk {
    fn init(&self, folder: &Path) -> Result<(), PortError> {
        if self.fail_init {
            return Err(PortError::new("Git-Repository nicht angelegt", "kaputt"));
        }
        self.repositories.lock().unwrap().push(folder.to_path_buf());
        Ok(())
    }
}

impl RepositoryCloner for FakeDisk {
    fn clone_repository(
        &self,
        url: &str,
        target: &Path,
        prompter: &dyn CredentialPrompter,
    ) -> Result<(), CloneError> {
        if let Some(question) = self.clone_asks
            && prompter
                .ask(&CredentialPrompt::new(question, None))
                .is_none()
        {
            return Err(CloneError::Failed("cancelled".to_owned()));
        }
        if let Some(message) = self.clone_error {
            return Err(CloneError::Failed(message.to_owned()));
        }
        self.clones
            .lock()
            .unwrap()
            .push((url.to_owned(), target.to_path_buf()));
        self.folders.lock().unwrap().insert(target.to_path_buf());
        Ok(())
    }
}

/// Answers every prompt with the same answer and records the prompts.
#[derive(Default)]
pub struct FixedPrompter {
    pub answer: Option<&'static str>,
    pub asked: Mutex<Vec<CredentialPrompt>>,
}

impl CredentialPrompter for FixedPrompter {
    fn ask(&self, prompt: &CredentialPrompt) -> Option<String> {
        self.asked.lock().unwrap().push(prompt.clone());
        self.answer.map(str::to_owned)
    }
}
