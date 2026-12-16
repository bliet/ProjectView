use application::{ProjectScanner, ReadmeSource};
use domain::ReadmeFormat;
use infra_fs::{FsProjectScanner, FsReadmeSource};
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
fn finds_the_markdown_readme_first() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("README.txt"), "plain").unwrap();
    fs::write(dir.path().join("Readme.md"), "# Title").unwrap();
    let readme = FsReadmeSource.find(dir.path()).unwrap().unwrap();
    assert_eq!(readme.file_name, "Readme.md");
    assert_eq!(readme.content, "# Title");
    assert_eq!(readme.format, ReadmeFormat::Markdown);
}

#[test]
fn falls_back_to_a_plain_readme() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("README"), "plain").unwrap();
    let readme = FsReadmeSource.find(dir.path()).unwrap().unwrap();
    assert_eq!(readme.format, ReadmeFormat::PlainText);
}

#[test]
fn a_folder_named_readme_is_ignored() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("README.md")).unwrap();
    assert_eq!(FsReadmeSource.find(dir.path()).unwrap(), None);
}

#[test]
fn reads_files_inside_the_project() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("docs")).unwrap();
    fs::write(dir.path().join("docs/shot.png"), [1, 2, 3]).unwrap();
    assert_eq!(
        FsReadmeSource
            .read_file(dir.path(), "./docs/shot.png")
            .unwrap(),
        [1, 2, 3]
    );
}

#[test]
fn refuses_files_outside_the_project() {
    let parent = tempfile::tempdir().unwrap();
    let project = parent.path().join("project");
    fs::create_dir(&project).unwrap();
    fs::write(parent.path().join("secret.txt"), "x").unwrap();
    assert!(FsReadmeSource.read_file(&project, "../secret.txt").is_err());
    let absolute = parent.path().join("secret.txt");
    assert!(
        FsReadmeSource
            .read_file(&project, &absolute.to_string_lossy())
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
    assert!(FsReadmeSource.read_file(&project, "link.txt").is_err());
}
