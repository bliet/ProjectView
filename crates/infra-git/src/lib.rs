//! Adapter that reads the Git state of project folders with `git2`.

use application::{GitStatusReader, PortError};
use domain::{GitStatus, Head};
use git2::{ErrorCode, Repository, StatusOptions};
use std::path::Path;

const BRANCH_PREFIX: &str = "refs/heads/";

/// Reads branch and dirty state with libgit2.
#[derive(Debug, Clone, Copy, Default)]
pub struct Git2StatusReader;

impl GitStatusReader for Git2StatusReader {
    fn status(&self, folder: &Path) -> Result<Option<GitStatus>, PortError> {
        let context = || format!("Git-Status von {} nicht lesbar", folder.display());
        // `open`, unlike `discover`, does not search the parent folders: a
        // plain folder inside a repository is not a repository itself.
        let repo = match Repository::open(folder) {
            Ok(repo) => repo,
            Err(err) if err.code() == ErrorCode::NotFound => return Ok(None),
            Err(err) => return Err(PortError::new(context(), err)),
        };
        if repo.is_bare() {
            return Ok(None);
        }
        let head = read_head(&repo).map_err(|err| PortError::new(context(), err))?;
        let dirty = is_dirty(&repo).map_err(|err| PortError::new(context(), err))?;
        Ok(Some(GitStatus { head, dirty }))
    }
}

fn read_head(repo: &Repository) -> Result<Head, git2::Error> {
    match repo.head() {
        Ok(head) if repo.head_detached()? => {
            let commit = head.peel_to_commit()?;
            let short = commit.as_object().short_id()?;
            Ok(Head::Detached(
                short.as_str().unwrap_or_default().to_owned(),
            ))
        }
        Ok(head) => Ok(Head::Branch(head.shorthand()?.to_owned())),
        Err(err) if err.code() == ErrorCode::UnbornBranch => {
            let head = repo.find_reference("HEAD")?;
            let target = head.symbolic_target()?.unwrap_or("HEAD");
            Ok(Head::Unborn(
                target
                    .strip_prefix(BRANCH_PREFIX)
                    .unwrap_or(target)
                    .to_owned(),
            ))
        }
        Err(err) => Err(err),
    }
}

/// Tracked files with staged or unstaged changes. Untracked files don't
/// count.
fn is_dirty(repo: &Repository) -> Result<bool, git2::Error> {
    let mut options = StatusOptions::new();
    options
        .include_untracked(false)
        .include_ignored(false)
        .exclude_submodules(true);
    Ok(!repo.statuses(Some(&mut options))?.is_empty())
}
