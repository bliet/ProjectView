//! The app-wide state: settings, which screen is shown, and the error
//! banner.

use domain::Settings;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// The project list and the README.
    Main,
    /// The main screen with the dialog that creates a project on top.
    NewProject,
    Settings,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AppState {
    pub settings: Settings,
    /// The root folder given on the command line, which wins over the
    /// stored one until the user picks another in the settings.
    pub root_override: Option<PathBuf>,
    pub screen: Screen,
    pub error: Option<String>,
    /// Whether a project is being created; the dialog stays open until it
    /// is done.
    pub creating_project: bool,
}

impl AppState {
    pub fn new(settings: Settings, root_override: Option<PathBuf>) -> Self {
        Self {
            settings,
            root_override,
            screen: Screen::Main,
            error: None,
            creating_project: false,
        }
    }

    pub fn open_new_project(&mut self) {
        if self.screen == Screen::Main {
            self.screen = Screen::NewProject;
        }
    }

    /// Closes the dialog that creates a project, unless it is busy.
    pub fn close_new_project(&mut self) {
        if self.screen == Screen::NewProject && !self.creating_project {
            self.screen = Screen::Main;
        }
    }

    /// The folder whose subfolders are listed, if there is one.
    pub fn root(&self) -> Option<&Path> {
        self.root_override
            .as_deref()
            .or(self.settings.root_dir.as_deref())
    }

    /// Takes saved settings over. A newly chosen root folder replaces the
    /// one from the command line.
    pub fn settings_saved(&mut self, settings: Settings) {
        if settings.root_dir != self.settings.root_dir {
            self.root_override = None;
        }
        self.settings = settings;
        self.screen = Screen::Main;
    }
}
