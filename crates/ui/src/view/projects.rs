//! The project list: entries, their Git state, the filter and the
//! selection.

use domain::{GitStatus, Project, matches_filter};
use std::path::{Path, PathBuf};

/// What is known about a project's Git state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GitInfo {
    Loading,
    /// The folder is not a Git repository.
    NoRepository,
    Status(GitStatus),
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectEntry {
    pub project: Project,
    pub git: GitInfo,
}

/// The list on the left.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProjectList {
    entries: Vec<ProjectEntry>,
    filter: String,
    selected: Option<PathBuf>,
    /// Counts the loads of the list. Git results of an older load are
    /// dropped.
    generation: u64,
}

impl ProjectList {
    /// Replaces the projects after a (re)load and returns the new
    /// generation. The selection stays if the project still exists.
    pub fn set_projects(&mut self, projects: Vec<Project>) -> u64 {
        self.generation += 1;
        self.entries = projects
            .into_iter()
            .map(|project| ProjectEntry {
                project,
                git: GitInfo::Loading,
            })
            .collect();
        if let Some(selected) = &self.selected
            && !self.entries.iter().any(|e| e.project.path() == selected)
        {
            self.selected = None;
        }
        self.generation
    }

    /// Empties the list, e.g. when the root folder cannot be read.
    pub fn clear(&mut self) {
        self.set_projects(Vec::new());
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// Records the Git state of a project, unless the list was reloaded
    /// since the state was requested.
    pub fn set_git(&mut self, generation: u64, path: &Path, git: GitInfo) {
        if generation != self.generation {
            return;
        }
        if let Some(entry) = self.entries.iter_mut().find(|e| e.project.path() == path) {
            entry.git = git;
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn filter(&self) -> &str {
        &self.filter
    }

    pub fn set_filter(&mut self, filter: impl Into<String>) {
        self.filter = filter.into();
    }

    /// The entries that match the filter, in list order.
    pub fn visible(&self) -> Vec<&ProjectEntry> {
        self.entries
            .iter()
            .filter(|e| matches_filter(e.project.name(), &self.filter))
            .collect()
    }

    pub fn selected(&self) -> Option<&ProjectEntry> {
        let selected = self.selected.as_ref()?;
        self.entries.iter().find(|e| e.project.path() == selected)
    }

    pub fn is_selected(&self, path: &Path) -> bool {
        self.selected.as_deref() == Some(path)
    }

    pub fn select(&mut self, path: &Path) {
        if self.entries.iter().any(|e| e.project.path() == path) {
            self.selected = Some(path.to_path_buf());
        }
    }

    /// Moves the selection by `step` within the visible entries. Without a
    /// visible selection it starts at the first (down) or last (up) entry.
    pub fn move_selection(&mut self, step: isize) {
        let visible = self.visible();
        if visible.is_empty() {
            return;
        }
        let last = visible.len() - 1;
        let current = self
            .selected
            .as_ref()
            .and_then(|s| visible.iter().position(|e| e.project.path() == s));
        let next = match current {
            Some(index) => index.saturating_add_signed(step).min(last),
            None if step < 0 => last,
            None => 0,
        };
        self.selected = Some(visible[next].project.path().to_path_buf());
    }
}
