use domain::{Project, arrange_pinned, move_pin, toggle_pin};
use std::path::{Path, PathBuf};

fn paths(names: &[&str]) -> Vec<PathBuf> {
    names
        .iter()
        .map(|n| PathBuf::from(format!("/git/{n}")))
        .collect()
}

fn names(projects: &[Project]) -> Vec<&str> {
    projects.iter().map(Project::name).collect()
}

#[test]
fn pinned_projects_come_first_in_pin_order() {
    let projects: Vec<Project> = paths(&["a", "b", "c", "d"])
        .into_iter()
        .map(Project::new)
        .collect();
    let arranged = arrange_pinned(projects, &paths(&["d", "gone", "b"]), Project::path);
    assert_eq!(names(&arranged), ["d", "b", "a", "c"]);
}

#[test]
fn toggling_pins_appends_and_removes() {
    let mut pinned = paths(&["a"]);
    assert!(toggle_pin(&mut pinned, Path::new("/git/b")));
    assert_eq!(pinned, paths(&["a", "b"]));
    assert!(!toggle_pin(&mut pinned, Path::new("/git/a")));
    assert_eq!(pinned, paths(&["b"]));
}

#[test]
fn moving_down_goes_after_the_target_and_up_before_it() {
    let mut pinned = paths(&["a", "b", "c"]);
    assert!(move_pin(
        &mut pinned,
        Path::new("/git/a"),
        Path::new("/git/c")
    ));
    assert_eq!(pinned, paths(&["b", "c", "a"]));
    assert!(move_pin(
        &mut pinned,
        Path::new("/git/a"),
        Path::new("/git/b")
    ));
    assert_eq!(pinned, paths(&["a", "b", "c"]));
    assert!(move_pin(
        &mut pinned,
        Path::new("/git/b"),
        Path::new("/git/a")
    ));
    assert_eq!(pinned, paths(&["b", "a", "c"]));
}

#[test]
fn moving_needs_two_different_pins() {
    let mut pinned = paths(&["a", "b"]);
    assert!(!move_pin(
        &mut pinned,
        Path::new("/git/a"),
        Path::new("/git/a")
    ));
    assert!(!move_pin(
        &mut pinned,
        Path::new("/git/x"),
        Path::new("/git/a")
    ));
    assert!(!move_pin(
        &mut pinned,
        Path::new("/git/a"),
        Path::new("/git/x")
    ));
    assert_eq!(pinned, paths(&["a", "b"]));
}
