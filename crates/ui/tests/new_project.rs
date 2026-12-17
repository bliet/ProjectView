use domain::{NewProject, Settings};
use std::path::{Path, PathBuf};
use ui::view::app_state::{AppState, Screen};
use ui::view::new_project::{NewProjectDraft, NewProjectKind, Preview};

fn root() -> &'static Path {
    Path::new("/git")
}

#[test]
fn starts_with_cloning_and_nothing_entered() {
    let draft = NewProjectDraft::default();
    assert_eq!(draft.kind, NewProjectKind::Clone);
    assert_eq!(draft.preview(root()), Preview::Empty);
}

#[test]
fn a_clone_is_named_after_the_url() {
    let mut draft = NewProjectDraft::default();
    draft.set_input("https://github.com/user/repo.git");
    assert_eq!(draft.url, "https://github.com/user/repo.git");
    assert_eq!(draft.preview(root()), Preview::Target(root().join("repo")));
    assert_eq!(
        draft.request(),
        NewProject::Clone {
            url: "https://github.com/user/repo.git".into()
        }
    );
}

#[test]
fn a_repository_and_a_folder_are_named_by_the_user() {
    for kind in [NewProjectKind::GitRepository, NewProjectKind::Folder] {
        let mut draft = NewProjectDraft {
            kind,
            ..Default::default()
        };
        draft.set_input(" app ");
        assert_eq!(draft.input(), " app ");
        assert_eq!(draft.preview(root()), Preview::Target(root().join("app")));
    }
}

#[test]
fn switching_the_kind_keeps_url_and_name() {
    let mut draft = NewProjectDraft::default();
    draft.set_input("git@host:repo.git");
    draft.kind = NewProjectKind::Folder;
    assert_eq!(draft.input(), "");
    draft.set_input("notes");
    draft.kind = NewProjectKind::Clone;
    assert_eq!(draft.input(), "git@host:repo.git");
    assert_eq!(draft.name, "notes");
}

#[test]
fn shows_why_a_name_is_invalid() {
    let draft = NewProjectDraft {
        kind: NewProjectKind::Folder,
        name: "a/b".into(),
        ..Default::default()
    };
    assert_eq!(
        draft.preview(root()),
        Preview::Invalid("Der Name darf das Zeichen „/“ nicht enthalten".into())
    );
}

#[test]
fn every_kind_has_labels() {
    let labels: Vec<_> = NewProjectKind::ALL.iter().map(|k| k.label()).collect();
    assert_eq!(
        labels,
        [
            "Git-Repository klonen",
            "Neues Git-Repository",
            "Leerer Ordner"
        ]
    );
    assert_eq!(NewProjectKind::Clone.busy_label(), "Klone …");
}

#[test]
fn the_dialog_opens_from_the_main_screen_and_stays_open_while_busy() {
    let mut state = AppState::new(Settings::default(), Some(PathBuf::from("/git")));
    state.open_new_project();
    assert_eq!(state.screen, Screen::NewProject);
    state.creating_project = true;
    state.close_new_project();
    assert_eq!(state.screen, Screen::NewProject);
    state.creating_project = false;
    state.close_new_project();
    assert_eq!(state.screen, Screen::Main);
}

#[test]
fn the_dialog_does_not_open_over_the_settings() {
    let mut state = AppState::new(Settings::default(), None);
    state.screen = Screen::Settings;
    state.open_new_project();
    assert_eq!(state.screen, Screen::Settings);
    state.close_new_project();
    assert_eq!(state.screen, Screen::Settings);
}
