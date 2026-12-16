use application::{ProjectFiles, ProjectScanner};
use infra_fs::{FsProjectFiles, FsProjectScanner};
use std::fs;

#[test]
fn scanner_lists_only_folders() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("alpha")).unwrap();
    fs::create_dir(root.path().join(".hidden")).unwrap();
    fs::write(root.path().join("file.txt"), "x").unwrap();
    let mut names: Vec<String> = FsProjectScanner
        .scan(root.path())
        .unwrap()
        .iter()
        .map(|p| p.name().to_owned())
        .collect();
    names.sort();
    assert_eq!(names, [".hidden", "alpha"]);
}

#[cfg(unix)]
#[test]
fn scanner_follows_links_to_folders() {
    let root = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(elsewhere.path(), root.path().join("linked")).unwrap();
    let projects = FsProjectScanner.scan(root.path()).unwrap();
    assert_eq!(projects.len(), 1);
    assert_eq!(projects[0].name(), "linked");
}

#[test]
fn scanner_reports_a_missing_root() {
    let root = tempfile::tempdir().unwrap();
    assert!(FsProjectScanner.scan(&root.path().join("missing")).is_err());
}

#[test]
fn reads_files_inside_the_project() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("docs")).unwrap();
    fs::write(dir.path().join("docs/shot.png"), [1, 2, 3]).unwrap();
    assert_eq!(
        FsProjectFiles.read(dir.path(), "./docs/shot.png").unwrap(),
        [1, 2, 3]
    );
}

#[test]
fn refuses_files_outside_the_project() {
    let parent = tempfile::tempdir().unwrap();
    let project = parent.path().join("project");
    fs::create_dir(&project).unwrap();
    fs::write(parent.path().join("secret.txt"), "x").unwrap();
    assert!(FsProjectFiles.read(&project, "../secret.txt").is_err());
    let absolute = parent.path().join("secret.txt");
    assert!(
        FsProjectFiles
            .read(&project, &absolute.to_string_lossy())
            .is_err()
    );
}

#[cfg(unix)]
#[test]
fn refuses_links_that_point_outside_the_project() {
    let parent = tempfile::tempdir().unwrap();
    let project = parent.path().join("project");
    fs::create_dir(&project).unwrap();
    fs::write(parent.path().join("secret.txt"), "x").unwrap();
    std::os::unix::fs::symlink(parent.path().join("secret.txt"), project.join("link.txt")).unwrap();
    assert!(FsProjectFiles.read(&project, "link.txt").is_err());
}

#[test]
fn lists_only_files_in_the_top_level() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("README.md"), "x").unwrap();
    fs::write(dir.path().join("CLAUDE.md"), "x").unwrap();
    fs::create_dir(dir.path().join("docs.md")).unwrap();
    fs::create_dir(dir.path().join("docs")).unwrap();
    fs::write(dir.path().join("docs/guide.md"), "x").unwrap();
    let mut names = FsProjectFiles.list(dir.path()).unwrap();
    names.sort();
    assert_eq!(names, ["CLAUDE.md", "README.md"]);
}

#[test]
fn reads_a_document() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("CLAUDE.md"), "# Guide").unwrap();
    assert_eq!(
        FsProjectFiles.read(dir.path(), "CLAUDE.md").unwrap(),
        b"# Guide"
    );
}
