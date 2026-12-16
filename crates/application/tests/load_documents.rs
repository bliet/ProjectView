use application::{LoadDocuments, PortError, ProjectFiles};
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

/// A project folder in memory: file name → content.
struct FakeFiles(HashMap<&'static str, &'static [u8]>);

impl ProjectFiles for FakeFiles {
    fn list(&self, _project: &Path) -> Result<Vec<String>, PortError> {
        Ok(self.0.keys().map(|name| (*name).to_owned()).collect())
    }

    fn read(&self, _project: &Path, relative: &str) -> Result<Vec<u8>, PortError> {
        self.0
            .get(relative)
            .map(|bytes| bytes.to_vec())
            .ok_or_else(|| PortError::new(relative, std::io::Error::other("missing")))
    }
}

fn load(files: &[(&'static str, &'static [u8])]) -> Vec<(String, String)> {
    let files = FakeFiles(files.iter().copied().collect());
    LoadDocuments::new(Arc::new(files))
        .load(Path::new("/git/p"))
        .unwrap()
        .into_iter()
        .map(|doc| (doc.file_name, doc.content))
        .collect()
}

#[test]
fn loads_every_markdown_file_in_tab_order() {
    let docs = load(&[
        ("ROADMAP.md", b"road"),
        ("main.rs", b"fn main() {}"),
        ("CLAUDE.md", b"claude"),
        ("README.md", b"readme"),
    ]);
    let expected = [
        ("README.md", "readme"),
        ("CLAUDE.md", "claude"),
        ("ROADMAP.md", "road"),
    ];
    assert_eq!(
        docs,
        expected.map(|(name, content)| (name.to_owned(), content.to_owned()))
    );
}

#[test]
fn replaces_invalid_utf8() {
    let docs = load(&[("notes.md", b"a\xffb")]);
    assert_eq!(docs[0].1, "a\u{fffd}b");
}

#[test]
fn a_project_without_markdown_has_no_documents() {
    assert!(load(&[("LICENSE", b"MIT")]).is_empty());
}
