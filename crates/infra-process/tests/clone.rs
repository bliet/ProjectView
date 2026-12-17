use application::{CloneError, CredentialPrompter, RepositoryCloner};
use domain::CredentialPrompt;
use infra_process::GitCloner;
use std::process::Command;

/// Fails the test if Git asks anything.
struct NoQuestions;

impl CredentialPrompter for NoQuestions {
    fn ask(&self, prompt: &CredentialPrompt) -> Option<String> {
        panic!("unexpected question: {}", prompt.text);
    }
}

/// An empty repository created with the `git` command line.
fn source_repository(dir: &std::path::Path) -> std::path::PathBuf {
    let source = dir.join("source");
    let status = Command::new("git")
        .args(["init", "--quiet"])
        .arg(&source)
        .status()
        .unwrap();
    assert!(status.success());
    source
}

#[test]
fn clones_a_local_repository() {
    let dir = tempfile::tempdir().unwrap();
    let source = source_repository(dir.path());
    let target = dir.path().join("copy");
    GitCloner::default()
        .clone_repository(source.to_str().unwrap(), &target, &NoQuestions)
        .unwrap();
    assert!(target.join(".git").is_dir());
}

#[test]
fn reports_why_cloning_failed_and_leaves_nothing_behind() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("missing");
    let target = dir.path().join("copy");
    let err = GitCloner::default()
        .clone_repository(missing.to_str().unwrap(), &target, &NoQuestions)
        .unwrap_err();
    let CloneError::Failed(message) = err else {
        panic!("expected a failure, got {err:?}");
    };
    assert!(!message.is_empty());
    assert!(!target.exists());
}
