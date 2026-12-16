/// What `HEAD` of a repository points to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Head {
    /// A checked-out branch.
    Branch(String),
    /// A detached `HEAD`, with the short id of the commit.
    Detached(String),
    /// A branch without commits yet, e.g. right after `git init`.
    Unborn(String),
}

impl Head {
    /// The text shown for the head: the branch name or the short commit id.
    pub fn label(&self) -> &str {
        match self {
            Self::Branch(name) | Self::Detached(name) | Self::Unborn(name) => name,
        }
    }
}

/// The Git state of a project folder that is a repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitStatus {
    pub head: Head,
    /// Tracked files have staged or unstaged changes. Untracked files don't
    /// count.
    pub dirty: bool,
}

/// The branch a local branch tracks, and how far the two have diverged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Upstream {
    /// e.g. `origin/main`.
    pub name: String,
    /// Commits on the local branch that the upstream lacks.
    pub ahead: usize,
    /// Commits on the upstream that the local branch lacks.
    pub behind: usize,
}

impl Upstream {
    pub fn in_sync(&self) -> bool {
        self.ahead == 0 && self.behind == 0
    }
}

/// How many files have changes of each kind. A file that is staged and
/// changed again in the work tree counts as both.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ChangeCounts {
    /// Changes in the index.
    pub staged: usize,
    /// Changes to tracked files in the work tree that are not staged.
    pub modified: usize,
    /// Files Git does not track yet (an untracked folder counts once).
    pub untracked: usize,
    /// Files with merge conflicts.
    pub conflicted: usize,
}

impl ChangeCounts {
    pub fn is_clean(&self) -> bool {
        *self == Self::default()
    }
}

/// The newest commit on `HEAD`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitSummary {
    pub short_id: String,
    /// The first line of the message.
    pub summary: String,
    pub author: String,
    /// Commit time in seconds since the Unix epoch.
    pub time: i64,
}

/// Everything shown about the Git state of the selected project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitDetails {
    pub head: Head,
    /// `None` for a detached head or a branch that tracks nothing.
    pub upstream: Option<Upstream>,
    pub changes: ChangeCounts,
    /// `None` for a branch without commits.
    pub last_commit: Option<CommitSummary>,
    pub stashes: usize,
}
