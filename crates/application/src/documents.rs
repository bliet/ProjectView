use crate::error::PortError;
use crate::ports::ProjectFiles;
use domain::{Document, select_documents};
use std::path::Path;
use std::sync::Arc;

/// Loads a project's documents (its Markdown files) and the files they
/// refer to.
#[derive(Clone)]
pub struct LoadDocuments {
    files: Arc<dyn ProjectFiles>,
}

impl LoadDocuments {
    pub fn new(files: Arc<dyn ProjectFiles>) -> Self {
        Self { files }
    }

    /// The documents in the top level of the project, in tab order (see
    /// [`select_documents`]). Bytes that are not UTF-8 are replaced.
    pub fn load(&self, project: &Path) -> Result<Vec<Document>, PortError> {
        let names = self.files.list(project)?;
        select_documents(&names)
            .into_iter()
            .map(|name| {
                let bytes = self.files.read(project, &name)?;
                let content = String::from_utf8_lossy(&bytes).into_owned();
                Ok(Document::new(name, content))
            })
            .collect()
    }

    /// A file inside the project, such as an image in a document.
    pub fn file(&self, project: &Path, relative: &str) -> Result<Vec<u8>, PortError> {
        self.files.read(project, relative)
    }
}
