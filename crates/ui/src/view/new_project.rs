//! The dialog that creates a project: what the user entered and where the
//! project will be created.

use domain::NewProject;
use std::path::{Path, PathBuf};

/// How the new project is created.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NewProjectKind {
    #[default]
    Clone,
    GitRepository,
    Folder,
}

impl NewProjectKind {
    /// In the order the dialog offers them.
    pub const ALL: [Self; 3] = [Self::Clone, Self::GitRepository, Self::Folder];

    pub fn label(self) -> &'static str {
        match self {
            Self::Clone => "Git-Repository klonen",
            Self::GitRepository => "Neues Git-Repository",
            Self::Folder => "Leerer Ordner",
        }
    }

    /// Shown while the project is being created.
    pub fn busy_label(self) -> &'static str {
        match self {
            Self::Clone => "Klone …",
            Self::GitRepository | Self::Folder => "Lege an …",
        }
    }
}

/// Where the project would be created, shown below the input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Preview {
    /// Nothing entered yet.
    Empty,
    Target(PathBuf),
    /// Why the input cannot become a project.
    Invalid(String),
}

/// The input of the dialog. URL and name are kept apart, so switching the
/// kind loses nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NewProjectDraft {
    pub kind: NewProjectKind,
    pub url: String,
    pub name: String,
}

impl NewProjectDraft {
    /// The text field the kind needs: the URL for a clone, else the name.
    pub fn input(&self) -> &str {
        match self.kind {
            NewProjectKind::Clone => &self.url,
            NewProjectKind::GitRepository | NewProjectKind::Folder => &self.name,
        }
    }

    pub fn set_input(&mut self, value: impl Into<String>) {
        match self.kind {
            NewProjectKind::Clone => self.url = value.into(),
            NewProjectKind::GitRepository | NewProjectKind::Folder => self.name = value.into(),
        }
    }

    pub fn request(&self) -> NewProject {
        match self.kind {
            NewProjectKind::Clone => NewProject::Clone {
                url: self.url.clone(),
            },
            NewProjectKind::GitRepository => NewProject::GitRepository {
                name: self.name.clone(),
            },
            NewProjectKind::Folder => NewProject::Folder {
                name: self.name.clone(),
            },
        }
    }

    /// Where the project would be created in `root`. Whether that folder
    /// exists already is only checked when creating it.
    pub fn preview(&self, root: &Path) -> Preview {
        if self.input().trim().is_empty() {
            return Preview::Empty;
        }
        match self.request().name() {
            Ok(name) => Preview::Target(root.join(name.as_str())),
            Err(err) => Preview::Invalid(err.to_string()),
        }
    }
}
