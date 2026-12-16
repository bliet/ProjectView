mod common;

use application::{ManageSettings, SaveSettingsError, default_tools};
use common::MemorySettingsStore;
use domain::{Settings, Tool, ToolError};
use std::path::PathBuf;
use std::sync::Arc;

#[test]
fn without_stored_settings_the_defaults_apply() {
    let settings = ManageSettings::new(Arc::new(MemorySettingsStore::default()))
        .load()
        .unwrap();
    assert_eq!(settings.root_dir, None);
    assert_eq!(settings.tools, default_tools());
    let programs: Vec<&str> = settings.tools.iter().map(|t| t.program.as_str()).collect();
    assert_eq!(programs, ["code", "mygittool"]);
}

#[test]
fn saved_settings_are_loaded_again() {
    let manage = ManageSettings::new(Arc::new(MemorySettingsStore::default()));
    let settings = Settings {
        root_dir: Some(PathBuf::from("/git")),
        tools: vec![Tool::new("Terminal", "konsole", &["--workdir", "{path}"])],
        pinned: vec![PathBuf::from("/git/b"), PathBuf::from("/git/a")],
    };
    manage.save(&settings).unwrap();
    assert_eq!(manage.load().unwrap(), settings);
}

#[test]
fn invalid_tools_are_not_saved() {
    let store = Arc::new(MemorySettingsStore::default());
    let manage = ManageSettings::new(store.clone());
    let settings = Settings {
        root_dir: None,
        tools: vec![Tool::new("OK", "ok", &[]), Tool::new("", "x", &[])],
        ..Settings::default()
    };
    let err = manage.save(&settings).unwrap_err();
    assert!(matches!(
        err,
        SaveSettingsError::InvalidTool {
            position: 2,
            error: ToolError::EmptyName
        }
    ));
    assert!(store.stored.lock().unwrap().is_none());
}
