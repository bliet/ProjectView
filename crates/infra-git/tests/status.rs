use application::GitStatusReader;
use domain::Head;
use git2::{Repository, Signature};
use infra_git::Git2StatusReader;
use std::fs;
use std::path::Path;

fn commit(repo: &Repository, file: &str, content: &str) -> git2::Oid {
    let root = repo.workdir().unwrap();
    fs::write(root.join(file), content).unwrap();
    let mut index = repo.index().unwrap();
    index.add_path(Path::new(file)).unwrap();
    index.write().unwrap();
    let tree = repo.find_tree(index.write_tree().unwrap()).unwrap();
    let sig = Signature::now("Test", "test@example.com").unwrap();
    let parents: Vec<git2::Commit> = repo
        .head()
        .ok()
        .and_then(|h| h.peel_to_commit().ok())
        .into_iter()
        .collect();
    let parents: Vec<&git2::Commit> = parents.iter().collect();
    repo.commit(Some("HEAD"), &sig, &sig, "msg", &tree, &parents)
        .unwrap()
}

fn init(dir: &Path) -> Repository {
    let mut options = git2::RepositoryInitOptions::new();
    options.initial_head("main");
    Repository::init_opts(dir, &options).unwrap()
}

#[test]
fn a_plain_folder_is_no_repository() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(Git2StatusReader.status(dir.path()).unwrap(), None);
}

#[test]
fn a_subfolder_of_a_repository_is_no_repository() {
    let dir = tempfile::tempdir().unwrap();
    init(dir.path());
    fs::create_dir(dir.path().join("sub")).unwrap();
    assert_eq!(
        Git2StatusReader.status(&dir.path().join("sub")).unwrap(),
        None
    );
}

#[test]
fn a_new_repository_has_an_unborn_branch() {
    let dir = tempfile::tempdir().unwrap();
    init(dir.path());
    let status = Git2StatusReader.status(dir.path()).unwrap().unwrap();
    assert_eq!(status.head, Head::Unborn("main".into()));
    assert!(!status.dirty);
}

#[test]
fn reports_the_branch_and_clean_state() {
    let dir = tempfile::tempdir().unwrap();
    let repo = init(dir.path());
    commit(&repo, "a.txt", "1");
    let status = Git2StatusReader.status(dir.path()).unwrap().unwrap();
    assert_eq!(status.head, Head::Branch("main".into()));
    assert!(!status.dirty);
}

#[test]
fn untracked_files_do_not_make_it_dirty() {
    let dir = tempfile::tempdir().unwrap();
    let repo = init(dir.path());
    commit(&repo, "a.txt", "1");
    fs::write(dir.path().join("new.txt"), "x").unwrap();
    assert!(!Git2StatusReader.status(dir.path()).unwrap().unwrap().dirty);
}

#[test]
fn changed_tracked_files_make_it_dirty() {
    let dir = tempfile::tempdir().unwrap();
    let repo = init(dir.path());
    commit(&repo, "a.txt", "1");
    fs::write(dir.path().join("a.txt"), "2").unwrap();
    assert!(Git2StatusReader.status(dir.path()).unwrap().unwrap().dirty);
}

#[test]
fn a_detached_head_shows_the_short_id() {
    let dir = tempfile::tempdir().unwrap();
    let repo = init(dir.path());
    let first = commit(&repo, "a.txt", "1");
    commit(&repo, "a.txt", "2");
    repo.set_head_detached(first).unwrap();
    let status = Git2StatusReader.status(dir.path()).unwrap().unwrap();
    let Head::Detached(short) = status.head else {
        panic!("expected a detached head, got {:?}", status.head);
    };
    assert!(first.to_string().starts_with(&short));
}
