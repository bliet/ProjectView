use application::default_tools;
use domain::{Settings, Tool};
use std::path::PathBuf;
use ui::view::app_state::AppState;
use ui::view::settings_draft::SettingsDraft;

fn settings() -> Settings {
    Settings {
        root_dir: Some(PathBuf::from("/git")),
        tools: vec![
            Tool::new("A", "a", &["--title", "my {name}", "{path}"]),
            Tool::new("B", "b", &[]),
        ],
        pinned: vec![PathBuf::from("/git/x")],
    }
}

#[test]
fn round_trips_unchanged_settings() {
    let draft = SettingsDraft::from_settings(&settings());
    assert_eq!(draft.tools[0].args, "--title \"my {name}\" {path}");
    assert_eq!(draft.to_settings().unwrap(), settings());
}

#[test]
fn edits_the_tool_list() {
    let mut draft = SettingsDraft::from_settings(&settings());
    draft.move_down(0);
    assert_eq!(draft.tools[0].name, "B");
    draft.move_up(1);
    assert_eq!(draft.tools[0].name, "A");
    draft.move_up(0);
    draft.move_down(1);
    assert_eq!(draft.tools[0].name, "A");
    draft.add_tool();
    assert_eq!(draft.tools.len(), 3);
    assert_eq!(draft.tools[2].args, "{path}");
    draft.remove_tool(0);
    draft.remove_tool(99);
    assert_eq!(draft.tools.len(), 2);
}

#[test]
fn reports_invalid_rows_by_position() {
    let mut draft = SettingsDraft::from_settings(&settings());
    draft.add_tool();
    assert_eq!(draft.to_settings().unwrap_err(), "Tool 3: Der Name fehlt");
    draft.tools[2].name = "C".into();
    draft.tools[2].program = "c".into();
    draft.tools[2].args = "\"open".into();
    assert_eq!(
        draft.to_settings().unwrap_err(),
        "Tool 3: Ein Anführungszeichen wird nicht geschlossen"
    );
}

#[test]
fn trims_names_and_programs() {
    let mut draft = SettingsDraft::default();
    draft.add_tool();
    draft.tools[0].name = "  Editor ".into();
    draft.tools[0].program = " code ".into();
    let tool = &draft.to_settings().unwrap().tools[0];
    assert_eq!(
        (tool.name.as_str(), tool.program.as_str()),
        ("Editor", "code")
    );
}

#[test]
fn restores_the_default_tools() {
    let mut draft = SettingsDraft::from_settings(&settings());
    draft.restore_default_tools();
    let restored = draft.to_settings().unwrap();
    assert_eq!(restored.tools, default_tools());
    assert_eq!(restored.root_dir, Some(PathBuf::from("/git")));
}

#[test]
fn the_command_line_root_wins_until_a_new_root_is_saved() {
    let mut state = AppState::new(settings(), Some(PathBuf::from("/cli")));
    assert_eq!(state.root(), Some(PathBuf::from("/cli").as_path()));
    // Saving other changes keeps the command-line root.
    let mut changed = settings();
    changed.tools.clear();
    state.settings_saved(changed.clone());
    assert_eq!(state.root(), Some(PathBuf::from("/cli").as_path()));
    changed.root_dir = Some(PathBuf::from("/new"));
    state.settings_saved(changed);
    assert_eq!(state.root(), Some(PathBuf::from("/new").as_path()));
}

#[test]
fn saving_keeps_the_pins() {
    let draft = SettingsDraft::from_settings(&settings());
    assert_eq!(
        draft.to_settings().unwrap().pinned,
        [PathBuf::from("/git/x")]
    );
}
