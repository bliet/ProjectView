use domain::{GitStatus, Head, Project};
use std::path::{Path, PathBuf};
use ui::view::projects::{GitInfo, ProjectList};

fn list(names: &[&str]) -> ProjectList {
    let mut list = ProjectList::default();
    list.set_projects(
        names
            .iter()
            .map(|n| Project::new(format!("/git/{n}")))
            .collect(),
    );
    list
}

fn visible_names(list: &ProjectList) -> Vec<String> {
    list.visible()
        .iter()
        .map(|e| e.project.name().to_owned())
        .collect()
}

#[test]
fn the_filter_narrows_the_list() {
    let mut list = list(&["crybrow", "mail", "MyGitTool"]);
    list.set_filter("MY");
    assert_eq!(visible_names(&list), ["MyGitTool"]);
    list.set_filter("");
    assert_eq!(list.visible().len(), 3);
}

#[test]
fn arrow_keys_move_within_the_visible_entries() {
    let mut list = list(&["a1", "b", "a2", "a3"]);
    list.set_filter("a");
    list.move_selection(1);
    assert_eq!(list.selected().unwrap().project.name(), "a1");
    list.move_selection(1);
    assert_eq!(list.selected().unwrap().project.name(), "a2");
    list.move_selection(5);
    assert_eq!(list.selected().unwrap().project.name(), "a3");
    list.move_selection(-9);
    assert_eq!(list.selected().unwrap().project.name(), "a1");
}

#[test]
fn up_without_selection_starts_at_the_end() {
    let mut list = list(&["a", "b"]);
    list.move_selection(-1);
    assert_eq!(list.selected().unwrap().project.name(), "b");
}

#[test]
fn reloading_keeps_an_existing_selection() {
    let mut list = list(&["a", "b"]);
    list.select(Path::new("/git/b"));
    list.set_projects(vec![Project::new("/git/b"), Project::new("/git/c")]);
    assert!(list.is_selected(Path::new("/git/b")));
    list.set_projects(vec![Project::new("/git/c")]);
    assert!(list.selected().is_none());
}

#[test]
fn git_results_of_an_old_load_are_dropped() {
    let mut list = list(&["a"]);
    let old = list.generation();
    let new = list.set_projects(vec![Project::new("/git/a")]);
    let status = GitInfo::Status(GitStatus {
        head: Head::Branch("main".into()),
        dirty: true,
    });
    list.set_git(old, Path::new("/git/a"), status.clone());
    assert_eq!(list.visible()[0].git, GitInfo::Loading);
    list.set_git(new, Path::new("/git/a"), status.clone());
    assert_eq!(list.visible()[0].git, status);
}

#[test]
fn selecting_an_unknown_path_does_nothing() {
    let mut list = list(&["a"]);
    list.select(Path::new("/elsewhere"));
    assert!(list.selected().is_none());
}

#[test]
fn pinned_projects_come_first_and_follow_the_filter() {
    let mut list = list(&["alpha", "beta", "gamma", "delta"]);
    list.toggle_pin(Path::new("/git/gamma"));
    list.toggle_pin(Path::new("/git/alpha"));
    assert_eq!(visible_names(&list), ["gamma", "alpha", "beta", "delta"]);
    list.set_filter("a");
    assert_eq!(visible_names(&list), ["gamma", "alpha", "beta", "delta"]);
    list.set_filter("ta");
    assert_eq!(visible_names(&list), ["beta", "delta"]);
}

#[test]
fn reordering_pins_changes_the_list() {
    let mut list = ProjectList::with_pinned(vec![PathBuf::from("/git/a"), PathBuf::from("/git/b")]);
    list.set_projects(vec![
        Project::new("/git/a"),
        Project::new("/git/b"),
        Project::new("/git/c"),
    ]);
    assert!(list.move_pin(Path::new("/git/b"), Path::new("/git/a")));
    assert_eq!(visible_names(&list), ["b", "a", "c"]);
    assert!(!list.move_pin(Path::new("/git/c"), Path::new("/git/a")));
    assert!(list.is_pinned(Path::new("/git/a")));
    assert!(!list.is_pinned(Path::new("/git/c")));
}

#[test]
fn arrow_keys_follow_the_pinned_order() {
    let mut list = list(&["a", "b", "c"]);
    list.toggle_pin(Path::new("/git/c"));
    list.move_selection(1);
    assert_eq!(list.selected().unwrap().project.name(), "c");
    list.move_selection(1);
    assert_eq!(list.selected().unwrap().project.name(), "a");
}
