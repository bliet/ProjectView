use application::ProjectFolders;
use infra_fs::FsProjectFolders;
use std::fs;

#[test]
fn creates_a_folder_once() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("app");
    assert!(!FsProjectFolders.exists(&path));
    FsProjectFolders.create(&path).unwrap();
    assert!(path.is_dir());
    assert!(FsProjectFolders.exists(&path));
    assert!(FsProjectFolders.create(&path).is_err());
}

#[test]
fn a_file_counts_as_existing() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("app");
    fs::write(&path, "x").unwrap();
    assert!(FsProjectFolders.exists(&path));
    assert!(FsProjectFolders.create(&path).is_err());
}

#[test]
fn does_not_create_a_missing_root_folder() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("gone").join("app");
    assert!(FsProjectFolders.create(&path).is_err());
    assert!(!root.path().join("gone").exists());
}

#[test]
fn removes_only_empty_folders() {
    let root = tempfile::tempdir().unwrap();
    let empty = root.path().join("empty");
    let full = root.path().join("full");
    fs::create_dir(&empty).unwrap();
    fs::create_dir(&full).unwrap();
    fs::write(full.join("keep.txt"), "x").unwrap();
    FsProjectFolders.remove_empty(&empty).unwrap();
    assert!(!empty.exists());
    assert!(FsProjectFolders.remove_empty(&full).is_err());
    assert!(full.join("keep.txt").exists());
}
