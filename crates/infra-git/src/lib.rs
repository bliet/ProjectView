//! Adapter that reads the Git state of project folders with `git2`.

use application::{GitRepositories, GitStatusReader, PortError};
use domain::{ChangeCounts, CommitSummary, GitDetails, GitStatus, Head, Upstream};
use git2::{BranchType, ErrorCode, Repository, Status, StatusOptions};
use std::path::Path;

const BRANCH_PREFIX: &str = "refs/heads/";

/// Reads branch and dirty state with libgit2.
#[derive(Debug, Clone, Copy, Default)]
pub struct Git2StatusReader;

impl GitStatusReader for Git2StatusReader {
    fn status(&self, folder: &Path) -> Result<Option<GitStatus>, PortError> {
        let context = || format!("Git-Status von {} nicht lesbar", folder.display());
        let Some(repo) = open(folder).map_err(|err| PortError::new(context(), err))? else {
            return Ok(None);
        };
        let head = read_head(&repo).map_err(|err| PortError::new(context(), err))?;
        let dirty = is_dirty(&repo).map_err(|err| PortError::new(context(), err))?;
        Ok(Some(GitStatus { head, dirty }))
    }

    fn details(&self, folder: &Path) -> Result<Option<GitDetails>, PortError> {
        let context = || format!("Git-Details von {} nicht lesbar", folder.display());
        let Some(mut repo) = open(folder).map_err(|err| PortError::new(context(), err))? else {
            return Ok(None);
        };
        read_details(&mut repo)
            .map(Some)
            .map_err(|err| PortError::new(context(), err))
    }
}

/// Creates repositories with libgit2, which follows `init.defaultBranch`
/// from the user's Git configuration.
#[derive(Debug, Clone, Copy, Default)]
pub struct Git2Repositories;

impl GitRepositories for Git2Repositories {
    fn init(&self, folder: &Path) -> Result<(), PortError> {
        Repository::init(folder).map(drop).map_err(|err| {
            PortError::new(
                format!("Git-Repository in {} nicht angelegt", folder.display()),
                err,
            )
        })
    }
}

/// The repository whose work tree is `folder`, or `None` if there is none.
/// `open`, unlike `discover`, does not search the parent folders: a plain
/// folder inside a repository is not a repository itself.
fn open(folder: &Path) -> Result<Option<Repository>, git2::Error> {
    match Repository::open(folder) {
        Ok(repo) if repo.is_bare() => Ok(None),
        Ok(repo) => Ok(Some(repo)),
        Err(err) if err.code() == ErrorCode::NotFound => Ok(None),
        Err(err) => Err(err),
    }
}

fn read_details(repo: &mut Repository) -> Result<GitDetails, git2::Error> {
    let head = read_head(repo)?;
    let upstream = match &head {
        Head::Branch(name) => read_upstream(repo, name)?,
        Head::Detached(_) | Head::Unborn(_) => None,
    };
    let last_commit = match &head {
        Head::Unborn(_) => None,
        Head::Branch(_) | Head::Detached(_) => Some(read_last_commit(repo)?),
    };
    let changes = count_changes(repo)?;
    let stashes = count_stashes(repo)?;
    Ok(GitDetails {
        head,
        upstream,
        changes,
        last_commit,
        stashes,
    })
}

/// The upstream of the local branch `name`. A branch that tracks nothing,
/// or whose upstream no longer exists, has none.
fn read_upstream(repo: &Repository, name: &str) -> Result<Option<Upstream>, git2::Error> {
    let local = repo.find_branch(name, BranchType::Local)?;
    let upstream = match local.upstream() {
        Ok(upstream) => upstream,
        Err(err) if err.code() == ErrorCode::NotFound => return Ok(None),
        Err(err) => return Err(err),
    };
    let (Some(local_id), Some(upstream_id)) = (local.get().target(), upstream.get().target())
    else {
        return Ok(None);
    };
    let (ahead, behind) = repo.graph_ahead_behind(local_id, upstream_id)?;
    Ok(Some(Upstream {
        name: upstream.name()?.unwrap_or_default().to_owned(),
        ahead,
        behind,
    }))
}

fn read_last_commit(repo: &Repository) -> Result<CommitSummary, git2::Error> {
    let commit = repo.head()?.peel_to_commit()?;
    let short_id = commit.as_object().short_id()?;
    let author = commit.author();
    Ok(CommitSummary {
        short_id: short_id.as_str().unwrap_or_default().to_owned(),
        summary: String::from_utf8_lossy(commit.summary_bytes().unwrap_or_default()).into_owned(),
        author: String::from_utf8_lossy(author.name_bytes()).into_owned(),
        time: commit.time().seconds(),
    })
}

fn count_changes(repo: &Repository) -> Result<ChangeCounts, git2::Error> {
    let mut options = StatusOptions::new();
    options
        .include_untracked(true)
        // An untracked folder counts once, which also keeps this fast.
        .recurse_untracked_dirs(false)
        // Like `git status`: a staged rename counts once, not as a
        // deletion plus a new file.
        .renames_head_to_index(true)
        .include_ignored(false)
        .exclude_submodules(true);
    let staged_flags = Status::INDEX_NEW
        | Status::INDEX_MODIFIED
        | Status::INDEX_DELETED
        | Status::INDEX_RENAMED
        | Status::INDEX_TYPECHANGE;
    let modified_flags =
        Status::WT_MODIFIED | Status::WT_DELETED | Status::WT_RENAMED | Status::WT_TYPECHANGE;
    let mut counts = ChangeCounts::default();
    for entry in repo.statuses(Some(&mut options))?.iter() {
        let status = entry.status();
        if status.contains(Status::CONFLICTED) {
            counts.conflicted += 1;
            continue;
        }
        if status.intersects(staged_flags) {
            counts.staged += 1;
        }
        if status.intersects(modified_flags) {
            counts.modified += 1;
        }
        if status.contains(Status::WT_NEW) {
            counts.untracked += 1;
        }
    }
    Ok(counts)
}

fn count_stashes(repo: &mut Repository) -> Result<usize, git2::Error> {
    let mut count = 0;
    repo.stash_foreach(|_, _, _| {
        count += 1;
        true
    })?;
    Ok(count)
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
