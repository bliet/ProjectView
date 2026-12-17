use thiserror::Error;

/// A new project to create in the root folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NewProject {
    /// Clone the repository at `url`; the folder is named after it.
    Clone { url: String },
    /// An empty folder with a new Git repository in it.
    GitRepository { name: String },
    /// An empty folder.
    Folder { name: String },
}

/// Why no folder name follows from a [`NewProject`].
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum NewProjectError {
    #[error("Die URL fehlt")]
    EmptyUrl,
    #[error("Aus der URL lässt sich kein Projektname ableiten")]
    NoNameInUrl,
    #[error(transparent)]
    InvalidName(#[from] ProjectNameError),
}

impl NewProject {
    /// The name of the project folder: the given name, or for a clone the
    /// one `git clone` derives from the URL.
    pub fn name(&self) -> Result<ProjectName, NewProjectError> {
        match self {
            Self::Clone { url } => {
                if url.trim().is_empty() {
                    return Err(NewProjectError::EmptyUrl);
                }
                let name = name_from_clone_url(url).ok_or(NewProjectError::NoNameInUrl)?;
                Ok(ProjectName::parse(&name)?)
            }
            Self::GitRepository { name } | Self::Folder { name } => Ok(ProjectName::parse(name)?),
        }
    }
}

/// Why a name cannot be the folder name of a project.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ProjectNameError {
    #[error("Der Name fehlt")]
    Empty,
    #[error("Der Name darf nicht mit einem Punkt beginnen")]
    LeadingDot,
    #[error("Der Name darf nicht mit einem Punkt enden")]
    TrailingDot,
    #[error("Der Name darf das Zeichen „{0}“ nicht enthalten")]
    ForbiddenChar(char),
    #[error("Der Name darf keine Steuerzeichen enthalten")]
    ControlChar,
    #[error("„{0}“ ist unter Windows ein reservierter Name")]
    Reserved(String),
}

/// Characters that are not allowed in file names on Windows, path
/// separators included.
const FORBIDDEN: &[char] = &['/', '\\', '<', '>', ':', '"', '|', '?', '*'];

/// Device names Windows reserves, also with any extension (`nul.txt`).
const RESERVED: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// The folder name of a project: valid on Linux and Windows, and not hidden,
/// so the project shows up in the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectName(String);

impl ProjectName {
    /// Checks `name`. Leading and trailing whitespace is removed.
    pub fn parse(name: &str) -> Result<Self, ProjectNameError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(ProjectNameError::Empty);
        }
        if name.starts_with('.') {
            return Err(ProjectNameError::LeadingDot);
        }
        if name.ends_with('.') {
            return Err(ProjectNameError::TrailingDot);
        }
        if let Some(forbidden) = name.chars().find(|c| FORBIDDEN.contains(c)) {
            return Err(ProjectNameError::ForbiddenChar(forbidden));
        }
        if name.chars().any(char::is_control) {
            return Err(ProjectNameError::ControlChar);
        }
        let stem = name.split('.').next().unwrap_or(name).trim_end();
        if RESERVED.iter().any(|r| r.eq_ignore_ascii_case(stem)) {
            return Err(ProjectNameError::Reserved(name.to_owned()));
        }
        Ok(Self(name.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for ProjectName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// The folder name `git clone` would choose for `url`: the last part of the
/// path, without `.git`. `None` if nothing is left.
pub fn name_from_clone_url(url: &str) -> Option<String> {
    let mut rest = url.trim().trim_end_matches(['/', '\\']);
    // A local work tree given by its `.git` folder.
    for suffix in ["/.git", "\\.git"] {
        if let Some(stripped) = rest.strip_suffix(suffix) {
            rest = stripped.trim_end_matches(['/', '\\']);
        }
    }
    let rest = rest.strip_suffix(".git").unwrap_or(rest);
    let name = rest.rsplit(['/', '\\', ':']).next().unwrap_or(rest).trim();
    (!name.is_empty()).then(|| name.to_owned())
}
