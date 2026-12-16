/// How a document is written, which decides how it is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentFormat {
    Markdown,
    PlainText,
}

impl DocumentFormat {
    /// The format for a file name: Markdown for `.md` and `.markdown`, plain
    /// text for everything else.
    pub fn from_file_name(file_name: &str) -> Self {
        if is_markdown(file_name) {
            Self::Markdown
        } else {
            Self::PlainText
        }
    }
}

/// A document in the top level of a project folder, shown as a tab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    pub file_name: String,
    pub content: String,
    pub format: DocumentFormat,
}

impl Document {
    pub fn new(file_name: impl Into<String>, content: impl Into<String>) -> Self {
        let file_name = file_name.into();
        let format = DocumentFormat::from_file_name(&file_name);
        Self {
            file_name,
            content: content.into(),
            format,
        }
    }
}

/// README files without Markdown extension. They are shown only when the
/// project has no Markdown README.
const PLAIN_READMES: [&str; 2] = ["readme", "readme.txt"];

/// The documents to show among the files in a project's top level, in tab
/// order: every Markdown file (`.md`, `.markdown`, ignoring case), the
/// README first, then `CLAUDE.md`, then the others by name, ignoring case.
/// A plain `README` or `README.txt` is shown when there is no Markdown
/// README.
pub fn select_documents<S: AsRef<str>>(file_names: &[S]) -> Vec<String> {
    let names: Vec<&str> = file_names.iter().map(AsRef::as_ref).collect();
    let has_markdown_readme = names.iter().any(|name| is_markdown_readme(name));
    let mut selected: Vec<String> = names
        .iter()
        .filter(|name| {
            is_markdown(name)
                || (!has_markdown_readme && PLAIN_READMES.contains(&name.to_lowercase().as_str()))
        })
        .map(|&name| name.to_owned())
        .collect();
    selected.sort_by_cached_key(|name| (tab_rank(name), name.to_lowercase(), name.clone()));
    selected
}

/// 0 for README files, 1 for `CLAUDE.md`, 2 for everything else.
fn tab_rank(file_name: &str) -> u8 {
    let lower = file_name.to_lowercase();
    if is_markdown_readme(file_name) || PLAIN_READMES.contains(&lower.as_str()) {
        0
    } else if lower == "claude.md" {
        1
    } else {
        2
    }
}

fn is_markdown(file_name: &str) -> bool {
    let lower = file_name.to_lowercase();
    lower.ends_with(".md") || lower.ends_with(".markdown")
}

fn is_markdown_readme(file_name: &str) -> bool {
    matches!(
        file_name.to_lowercase().as_str(),
        "readme.md" | "readme.markdown"
    )
}
