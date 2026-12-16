use domain::select_documents;

#[test]
fn readme_first_then_claude_md_then_the_rest_by_name() {
    let files = [
        "ROADMAP.md",
        "Cargo.toml",
        "CLAUDE.md",
        "changelog.md",
        "README.md",
        "notes.markdown",
        "LICENSE",
    ];
    assert_eq!(
        select_documents(&files),
        [
            "README.md",
            "CLAUDE.md",
            "changelog.md",
            "notes.markdown",
            "ROADMAP.md"
        ]
    );
}

#[test]
fn extensions_and_names_match_ignoring_case() {
    assert_eq!(
        select_documents(&["Guide.MD", "readme.Md", "Claude.md"]),
        ["readme.Md", "Claude.md", "Guide.MD"]
    );
}

#[test]
fn a_plain_readme_is_shown_without_a_markdown_readme() {
    assert_eq!(
        select_documents(&["notes.md", "README.txt", "other.txt"]),
        ["README.txt", "notes.md"]
    );
    assert_eq!(select_documents(&["README"]), ["README"]);
}

#[test]
fn a_plain_readme_is_hidden_next_to_a_markdown_readme() {
    assert_eq!(
        select_documents(&["README", "README.txt", "README.md"]),
        ["README.md"]
    );
}

#[test]
fn no_markdown_files_no_documents() {
    assert!(select_documents(&["main.rs", "LICENSE"]).is_empty());
    assert!(select_documents::<&str>(&[]).is_empty());
}
