use crate::error::PortError;
use crate::ports::{CredentialPrompter, GitRepositories, ProjectFolders, RepositoryCloner};
use domain::{NewProject, NewProjectError, Project};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use thiserror::Error;

/// Why a repository could not be cloned.
#[derive(Debug, Error)]
pub enum CloneError {
    #[error("Git ist nicht installiert: Programm „git“ nicht gefunden")]
    GitNotFound,
    #[error("Klonen fehlgeschlagen: {0}")]
    Failed(String),
}

#[derive(Debug, Error)]
pub enum CreateProjectError {
    #[error(transparent)]
    Name(#[from] NewProjectError),
    #[error("„{}“ existiert bereits", .0.display())]
    AlreadyExists(PathBuf),
    #[error(transparent)]
    Clone(#[from] CloneError),
    #[error(transparent)]
    Failed(#[from] PortError),
}

/// Creates a project in the root folder: a clone, a new Git repository or
/// an empty folder.
#[derive(Clone)]
pub struct CreateProject {
    folders: Arc<dyn ProjectFolders>,
    repositories: Arc<dyn GitRepositories>,
    cloner: Arc<dyn RepositoryCloner>,
}

impl CreateProject {
    pub fn new(
        folders: Arc<dyn ProjectFolders>,
        repositories: Arc<dyn GitRepositories>,
        cloner: Arc<dyn RepositoryCloner>,
    ) -> Self {
        Self {
            folders,
            repositories,
            cloner,
        }
    }

    /// Creates the project as a direct subfolder of `root`. Refuses to
    /// touch anything that exists already. A clone may take long and asks
    /// `prompter` for credentials Git does not have.
    pub fn create(
        &self,
        root: &Path,
        request: &NewProject,
        prompter: &dyn CredentialPrompter,
    ) -> Result<Project, CreateProjectError> {
        let name = request.name()?;
        let target = root.join(name.as_str());
        if self.folders.exists(&target) {
            return Err(CreateProjectError::AlreadyExists(target));
        }
        match request {
            NewProject::Folder { .. } => self.folders.create(&target)?,
            NewProject::GitRepository { .. } => {
                self.folders.create(&target)?;
                if let Err(err) = self.repositories.init(&target) {
                    // The folder is still empty; without the repository it
                    // is not what was asked for. If removing fails, the
                    // init error is the one that matters.
                    let _ = self.folders.remove_empty(&target);
                    return Err(err.into());
                }
            }
            NewProject::Clone { url } => {
                self.cloner
                    .clone_repository(url.trim(), &target, prompter)?
            }
        }
        Ok(Project::new(target))
    }
}
