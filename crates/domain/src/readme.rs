/// How a README is written, which decides how it is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadmeFormat {
    Markdown,
    PlainText,
}

impl ReadmeFormat {
    /// The format for a README file name: Markdown for `.md` and
    /// `.markdown`, plain text for everything else.
    pub fn from_file_name(file_name: &str) -> Self {
        let lower = file_name.to_lowercase();
        if lower.ends_with(".md") || lower.ends_with(".markdown") {
            Self::Markdown
        } else {
            Self::PlainText
        }
    }
}

/// The README of a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Readme {
    pub file_name: String,
    pub content: String,
    pub format: ReadmeFormat,
}

impl Readme {
    pub fn new(file_name: impl Into<String>, content: impl Into<String>) -> Self {
        let file_name = file_name.into();
        let format = ReadmeFormat::from_file_name(&file_name);
        Self {
            file_name,
            content: content.into(),
            format,
        }
    }
}
