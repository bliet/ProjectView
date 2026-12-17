use application::{GitRepositories, GitStatusReader};
use domain::Head;
use infra_git::{Git2Repositories, Git2StatusReader};

#[test]
fn creates_an_empty_repository_in_the_folder() {
    let dir = tempfile::tempdir().unwrap();
    Git2Repositories.init(dir.path()).unwrap();
    assert!(dir.path().join(".git").is_dir());
    let status = Git2StatusReader.status(dir.path()).unwrap().unwrap();
    assert!(matches!(status.head, Head::Unborn(_)));
    assert!(!status.dirty);
}
