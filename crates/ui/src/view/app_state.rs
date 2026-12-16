//! The app-wide state: settings, which screen is shown, and the error
//! banner.

use domain::Settings;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// The project list and the README.
    Main,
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
}

impl AppState {
    pub fn new(settings: Settings, root_override: Option<PathBuf>) -> Self {
        Self {
            settings,
            root_override,
            screen: Screen::Main,
            error: None,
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
