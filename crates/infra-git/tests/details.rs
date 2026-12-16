use application::GitStatusReader;
use domain::{ChangeCounts, Head};
use git2::{Repository, Signature};
use infra_git::Git2StatusReader;
use std::fs;
use std::path::Path;

fn commit(repo: &Repository, file: &str, content: &str, message: &str) -> git2::Oid {
    let root = repo.workdir().unwrap();
    fs::write(root.join(file), content).unwrap();
    let mut index = repo.index().unwrap();
    index.add_path(Path::new(file)).unwrap();
    index.write().unwrap();
    let tree = repo.find_tree(index.write_tree().unwrap()).unwrap();
    let sig = Signature::now("Ada", "ada@example.com").unwrap();
    let parent = repo.head().ok().and_then(|h| h.peel_to_commit().ok());
    let parents: Vec<&git2::Commit> = parent.iter().collect();
    repo.commit(Some("HEAD"), &sig, &sig, message, &tree, &parents)
        .unwrap()
}

fn init(dir: &Path) -> Repository {
    let mut options = git2::RepositoryInitOptions::new();
    options.initial_head("main");
    Repository::init_opts(dir, &options).unwrap()
}

#[test]
fn a_plain_folder_has_no_details() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(Git2StatusReader.details(dir.path()).unwrap(), None);
}

#[test]
fn a_new_repository_has_no_commit() {
    let dir = tempfile::tempdir().unwrap();
    init(dir.path());
    let details = Git2StatusReader.details(dir.path()).unwrap().unwrap();
    assert_eq!(details.head, Head::Unborn("main".into()));
    assert_eq!(details.last_commit, None);
    assert_eq!(details.upstream, None);
    assert_eq!(details.stashes, 0);
}

#[test]
fn reports_the_last_commit() {
    let dir = tempfile::tempdir().unwrap();
    let repo = init(dir.path());
    commit(&repo, "a.txt", "1", "First");
    let id = commit(&repo, "a.txt", "2", "Second line one\n\nBody");
    let details = Git2StatusReader.details(dir.path()).unwrap().unwrap();
    let last = details.last_commit.unwrap();
    assert_eq!(last.summary, "Second line one");
    assert_eq!(last.author, "Ada");
    assert!(id.to_string().starts_with(&last.short_id));
    assert!(last.time > 0);
    assert!(details.changes.is_clean());
}

#[test]
fn counts_changes_by_kind() {
    let dir = tempfile::tempdir().unwrap();
    let repo = init(dir.path());
    commit(&repo, "a.txt", "1", "a");
    commit(&repo, "b.txt", "1", "b");
    // a.txt: staged and changed again; b.txt: changed; two untracked
    // entries, one of them a folder with two files.
    fs::write(dir.path().join("a.txt"), "2").unwrap();
    let mut index = repo.index().unwrap();
    index.add_path(Path::new("a.txt")).unwrap();
    index.write().unwrap();
    fs::write(dir.path().join("a.txt"), "3").unwrap();
    fs::write(dir.path().join("b.txt"), "2").unwrap();
    fs::write(dir.path().join("new.txt"), "x").unwrap();
    fs::create_dir(dir.path().join("dir")).unwrap();
    fs::write(dir.path().join("dir/1.txt"), "x").unwrap();
    fs::write(dir.path().join("dir/2.txt"), "x").unwrap();
    let details = Git2StatusReader.details(dir.path()).unwrap().unwrap();
    assert_eq!(
        details.changes,
        ChangeCounts {
            staged: 1,
            modified: 2,
            untracked: 2,
            conflicted: 0
        }
    );
}

#[test]
fn reports_ahead_and_behind_the_upstream() {
    let remote_dir = tempfile::tempdir().unwrap();
    let remote = Repository::init_bare(remote_dir.path()).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let repo = init(dir.path());
    let base = commit(&repo, "a.txt", "1", "base");
    // The remote's main is one commit ahead of base …
    let theirs = {
        let sig = Signature::now("Bob", "bob@example.com").unwrap();
        let base_commit = repo.find_commit(base).unwrap();
        let tree = base_commit.tree().unwrap();
        repo.commit(None, &sig, &sig, "theirs", &tree, &[&base_commit])
            .unwrap()
    };
    repo.reference("refs/remotes/origin/main", theirs, true, "test")
        .unwrap();
    repo.remote("origin", remote_dir.path().to_str().unwrap())
        .unwrap();
    // … and the local main is two commits ahead of base.
    commit(&repo, "a.txt", "2", "mine 1");
    commit(&repo, "a.txt", "3", "mine 2");
    repo.find_branch("main", git2::BranchType::Local)
        .unwrap()
        .set_upstream(Some("origin/main"))
        .unwrap();
    drop(remote);

    let upstream = Git2StatusReader
        .details(dir.path())
        .unwrap()
        .unwrap()
        .upstream
        .unwrap();
    assert_eq!(upstream.name, "origin/main");
    assert_eq!((upstream.ahead, upstream.behind), (2, 1));
}

#[test]
fn a_branch_without_upstream_has_none() {
    let dir = tempfile::tempdir().unwrap();
    let repo = init(dir.path());
    commit(&repo, "a.txt", "1", "a");
    let details = Git2StatusReader.details(dir.path()).unwrap().unwrap();
    assert_eq!(details.upstream, None);
}

#[test]
fn counts_stashes() {
    let dir = tempfile::tempdir().unwrap();
    let mut repo = init(dir.path());
    commit(&repo, "a.txt", "1", "a");
    let sig = Signature::now("Ada", "ada@example.com").unwrap();
    for content in ["2", "3"] {
        fs::write(dir.path().join("a.txt"), content).unwrap();
        repo.stash_save(&sig, "wip", None).unwrap();
    }
    let details = Git2StatusReader.details(dir.path()).unwrap().unwrap();
    assert_eq!(details.stashes, 2);
    assert!(details.changes.is_clean());
}

#[test]
fn a_staged_rename_counts_once() {
    let dir = tempfile::tempdir().unwrap();
    let repo = init(dir.path());
    commit(&repo, "old.txt", "some content that stays the same", "a");
    fs::rename(dir.path().join("old.txt"), dir.path().join("new.txt")).unwrap();
    let mut index = repo.index().unwrap();
    index.remove_path(Path::new("old.txt")).unwrap();
    index.add_path(Path::new("new.txt")).unwrap();
    index.write().unwrap();
    let details = Git2StatusReader.details(dir.path()).unwrap().unwrap();
    assert_eq!(
        details.changes,
        ChangeCounts {
            staged: 1,
            ..ChangeCounts::default()
        }
    );
}
