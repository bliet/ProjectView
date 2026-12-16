mod common;

use application::ListProjects;
use common::FakeScanner;
use std::path::Path;
use std::sync::Arc;

#[test]
fn lists_visible_folders_sorted_ignoring_case() {
    let scanner = FakeScanner(vec!["mail", ".cache", "MyGitTool", "crybrow", "HourRec"]);
    let projects = ListProjects::new(Arc::new(scanner))
        .list(Path::new("/git"))
        .unwrap();
    let names: Vec<&str> = projects.iter().map(|p| p.name()).collect();
    assert_eq!(names, ["crybrow", "HourRec", "mail", "MyGitTool"]);
    assert_eq!(projects[0].path(), Path::new("/git/crybrow"));
}
