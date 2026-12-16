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
