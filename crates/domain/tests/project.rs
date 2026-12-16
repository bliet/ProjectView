use domain::{
    Document, DocumentFormat, GitStatus, Head, Project, Settings, Tool, ToolError, matches_filter,
};

#[test]
fn a_project_is_named_after_its_folder() {
    let project = Project::new("/home/me/git/MyGitTool");
    assert_eq!(project.name(), "MyGitTool");
    assert!(!project.is_hidden());
    assert!(Project::new("/home/me/git/.cache").is_hidden());
}

#[test]
fn the_filter_is_a_case_insensitive_substring() {
    assert!(matches_filter("MyGitTool", "gitt"));
    assert!(matches_filter("MyGitTool", "  "));
    assert!(matches_filter("Übersicht", "üBER"));
    assert!(!matches_filter("MyGitTool", "mail"));
}

#[test]
fn head_label_is_the_branch_or_commit() {
    let status = GitStatus {
        head: Head::Detached("abc1234".into()),
        dirty: false,
    };
    assert_eq!(status.head.label(), "abc1234");
    assert_eq!(Head::Branch("main".into()).label(), "main");
}

#[test]
fn document_format_follows_the_extension() {
    let format = |name: &str| Document::new(name, "").format;
    assert_eq!(format("README.md"), DocumentFormat::Markdown);
    assert_eq!(format("readme.MARKDOWN"), DocumentFormat::Markdown);
    assert_eq!(format("README"), DocumentFormat::PlainText);
    assert_eq!(format("README.txt"), DocumentFormat::PlainText);
}

#[test]
fn settings_validation_names_the_first_invalid_tool() {
    let settings = Settings {
        root_dir: None,
        tools: vec![
            Tool::new("A", "a", &[]),
            Tool::new("B", "", &[]),
            Tool::new("", "c", &[]),
        ],
        ..Settings::default()
    };
    assert_eq!(settings.validate(), Err((2, ToolError::EmptyProgram)));
}
