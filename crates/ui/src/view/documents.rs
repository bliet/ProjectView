//! The document tabs of the selected project: one per Markdown file.

/// A document ready to show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderedDocument {
    /// The file name, which is also the tab label.
    pub file_name: String,
    /// Sanitized HTML.
    pub html: String,
}

/// The document to show: the one the user picked last (`preferred`, a file
/// name matched ignoring case) if this project has it, otherwise the first
/// one. Picking `CLAUDE.md` therefore keeps it open while moving through
/// the projects that have one.
pub fn active_document<'a>(
    documents: &'a [RenderedDocument],
    preferred: Option<&str>,
) -> Option<&'a RenderedDocument> {
    preferred
        .and_then(|name| {
            documents
                .iter()
                .find(|doc| doc.file_name.eq_ignore_ascii_case(name))
        })
        .or_else(|| documents.first())
}

/// Tabs are shown only when there is more than one document.
pub fn shows_tabs(documents: &[RenderedDocument]) -> bool {
    documents.len() > 1
}
