use application::{SettingsStore, default_tools};
use domain::{Settings, Tool};
use infra_config::JsonSettingsStore;
use std::fs;
use std::path::PathBuf;

#[test]
fn a_missing_file_has_no_settings() {
    let dir = tempfile::tempdir().unwrap();
    let store = JsonSettingsStore::in_config_dir(dir.path());
    assert_eq!(store.load().unwrap(), None);
}

#[test]
fn saved_settings_load_again() {
    let dir = tempfile::tempdir().unwrap();
    let store = JsonSettingsStore::in_config_dir(&dir.path().join("nested"));
    let settings = Settings {
        root_dir: Some(PathBuf::from("/home/me/git")),
        tools: vec![Tool::new("Terminal", "konsole", &["--workdir", "{path}"])],
        pinned: vec![
            PathBuf::from("/home/me/git/b"),
            PathBuf::from("/home/me/git/a"),
        ],
    };
    store.save(&settings).unwrap();
    assert_eq!(store.load().unwrap(), Some(settings));
}

#[test]
fn an_empty_tool_list_stays_empty() {
    let dir = tempfile::tempdir().unwrap();
    let store = JsonSettingsStore::in_config_dir(dir.path());
    let settings = Settings::default();
    store.save(&settings).unwrap();
    assert_eq!(store.load().unwrap(), Some(settings));
}

#[test]
fn missing_fields_get_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let store = JsonSettingsStore::in_config_dir(dir.path());
    fs::write(store.file(), r#"{ "root_dir": "/x", "unknown": 1 }"#).unwrap();
    let settings = store.load().unwrap().unwrap();
    assert_eq!(settings.root_dir, Some(PathBuf::from("/x")));
    assert_eq!(settings.tools, default_tools());
    assert!(settings.pinned.is_empty());
}

#[test]
fn a_broken_file_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let store = JsonSettingsStore::in_config_dir(dir.path());
    fs::write(store.file(), "{ nope").unwrap();
    assert!(store.load().is_err());
}
