use domain::{NewProject, NewProjectError, ProjectName, ProjectNameError, name_from_clone_url};

#[test]
fn accepts_ordinary_names_and_trims_them() {
    assert_eq!(ProjectName::parse("my-app").unwrap().as_str(), "my-app");
    assert_eq!(ProjectName::parse("  my app ").unwrap().as_str(), "my app");
    assert_eq!(ProjectName::parse("app.v2").unwrap().as_str(), "app.v2");
    assert_eq!(ProjectName::parse("Ärger").unwrap().as_str(), "Ärger");
}

#[test]
fn rejects_empty_names() {
    assert_eq!(ProjectName::parse(""), Err(ProjectNameError::Empty));
    assert_eq!(ProjectName::parse("   "), Err(ProjectNameError::Empty));
}

#[test]
fn rejects_hidden_and_relative_names() {
    assert_eq!(
        ProjectName::parse(".config"),
        Err(ProjectNameError::LeadingDot)
    );
    assert_eq!(ProjectName::parse("."), Err(ProjectNameError::LeadingDot));
    assert_eq!(ProjectName::parse(".."), Err(ProjectNameError::LeadingDot));
}

#[test]
fn rejects_a_trailing_dot() {
    assert_eq!(
        ProjectName::parse("app."),
        Err(ProjectNameError::TrailingDot)
    );
}

#[test]
fn rejects_path_separators_and_characters_windows_forbids() {
    for (name, c) in [
        ("a/b", '/'),
        ("a\\b", '\\'),
        ("a:b", ':'),
        ("a*", '*'),
        ("a?", '?'),
        ("\"a\"", '"'),
        ("a<b>", '<'),
        ("a|b", '|'),
    ] {
        assert_eq!(
            ProjectName::parse(name),
            Err(ProjectNameError::ForbiddenChar(c)),
            "{name}"
        );
    }
}

#[test]
fn rejects_control_characters() {
    assert_eq!(
        ProjectName::parse("a\tb"),
        Err(ProjectNameError::ControlChar)
    );
}

#[test]
fn rejects_names_windows_reserves() {
    for name in ["CON", "nul", "Com1", "lpt9", "aux.txt"] {
        assert!(
            matches!(ProjectName::parse(name), Err(ProjectNameError::Reserved(_))),
            "{name}"
        );
    }
    assert!(ProjectName::parse("console").is_ok());
    assert!(ProjectName::parse("com10").is_ok());
}

#[test]
fn error_messages_are_german() {
    assert_eq!(
        ProjectNameError::ForbiddenChar('/').to_string(),
        "Der Name darf das Zeichen „/“ nicht enthalten"
    );
}

#[test]
fn derives_the_name_from_clone_urls_like_git() {
    for (url, name) in [
        ("https://github.com/user/repo.git", "repo"),
        ("https://github.com/user/repo", "repo"),
        ("https://github.com/user/repo/", "repo"),
        ("git@github.com:user/repo.git", "repo"),
        ("git@github.com:repo.git", "repo"),
        ("ssh://git@host:22/group/sub/repo.git", "repo"),
        ("file:///srv/git/repo.git", "repo"),
        ("/home/me/src/repo", "repo"),
        ("/home/me/src/repo/.git", "repo"),
        ("C:\\src\\repo", "repo"),
        ("  https://host/my.project.git  ", "my.project"),
        ("https://github.com", "github.com"),
    ] {
        assert_eq!(name_from_clone_url(url).as_deref(), Some(name), "{url}");
    }
}

#[test]
fn no_name_without_a_path() {
    assert_eq!(name_from_clone_url(""), None);
    assert_eq!(name_from_clone_url("  "), None);
    assert_eq!(name_from_clone_url("host:"), None);
    assert_eq!(name_from_clone_url(".git"), None);
}

#[test]
fn a_new_project_is_named_by_its_name_or_its_url() {
    let clone = NewProject::Clone {
        url: " git@github.com:user/repo.git ".into(),
    };
    assert_eq!(clone.name().unwrap().as_str(), "repo");
    let repo = NewProject::GitRepository { name: "app".into() };
    assert_eq!(repo.name().unwrap().as_str(), "app");
    let folder = NewProject::Folder {
        name: "notes".into(),
    };
    assert_eq!(folder.name().unwrap().as_str(), "notes");
}

#[test]
fn a_new_project_without_a_usable_name_is_refused() {
    let empty_url = NewProject::Clone { url: " ".into() };
    assert_eq!(empty_url.name(), Err(NewProjectError::EmptyUrl));
    let no_name = NewProject::Clone {
        url: "host:".into(),
    };
    assert_eq!(no_name.name(), Err(NewProjectError::NoNameInUrl));
    let bad = NewProject::Folder { name: "a/b".into() };
    assert_eq!(
        bad.name(),
        Err(NewProjectError::InvalidName(
            ProjectNameError::ForbiddenChar('/')
        ))
    );
}
