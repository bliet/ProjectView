use ui::view::documents::{RenderedDocument, active_document, shows_tabs};

fn doc(file_name: &str) -> RenderedDocument {
    RenderedDocument {
        file_name: file_name.to_owned(),
        html: String::new(),
    }
}

#[test]
fn the_preferred_document_wins_when_present() {
    let docs = [doc("README.md"), doc("CLAUDE.md"), doc("ROADMAP.md")];
    let active = active_document(&docs, Some("claude.md")).unwrap();
    assert_eq!(active.file_name, "CLAUDE.md");
}

#[test]
fn falls_back_to_the_first_document() {
    let docs = [doc("README.md"), doc("ROADMAP.md")];
    assert_eq!(
        active_document(&docs, Some("CLAUDE.md")).unwrap().file_name,
        "README.md"
    );
    assert_eq!(active_document(&docs, None).unwrap().file_name, "README.md");
    assert!(active_document(&[], None).is_none());
}

#[test]
fn tabs_only_for_several_documents() {
    assert!(!shows_tabs(&[doc("README.md")]));
    assert!(shows_tabs(&[doc("README.md"), doc("CLAUDE.md")]));
}
