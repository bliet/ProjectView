mod common;

use application::{CloneError, CreateProject, CreateProjectError};
use common::{FakeDisk, FixedPrompter};
use domain::{NewProject, NewProjectError, Project, ProjectNameError};
use std::path::{Path, PathBuf};
use std::sync::Arc;

fn create(disk: &Arc<FakeDisk>, request: NewProject) -> Result<Project, CreateProjectError> {
    create_asking(disk, request, &FixedPrompter::default())
}

fn create_asking(
    disk: &Arc<FakeDisk>,
    request: NewProject,
    prompter: &FixedPrompter,
) -> Result<Project, CreateProjectError> {
    CreateProject::new(disk.clone(), disk.clone(), disk.clone()).create(
        Path::new("/git"),
        &request,
        prompter,
    )
}

#[test]
fn creates_an_empty_folder() {
    let disk = Arc::new(FakeDisk::default());
    let project = create(
        &disk,
        NewProject::Folder {
            name: " notes ".into(),
        },
    )
    .unwrap();
    assert_eq!(project, Project::new("/git/notes"));
    assert!(disk.has_folder("/git/notes"));
    assert!(disk.repositories.lock().unwrap().is_empty());
}

#[test]
fn creates_a_folder_with_a_new_repository() {
    let disk = Arc::new(FakeDisk::default());
    let project = create(&disk, NewProject::GitRepository { name: "app".into() }).unwrap();
    assert_eq!(project, Project::new("/git/app"));
    assert!(disk.has_folder("/git/app"));
    assert_eq!(
        *disk.repositories.lock().unwrap(),
        [PathBuf::from("/git/app")]
    );
}

#[test]
fn removes_the_folder_again_if_the_repository_cannot_be_created() {
    let disk = Arc::new(FakeDisk {
        fail_init: true,
        ..Default::default()
    });
    let err = create(&disk, NewProject::GitRepository { name: "app".into() }).unwrap_err();
    assert!(matches!(err, CreateProjectError::Failed(_)));
    assert!(!disk.has_folder("/git/app"));
}

#[test]
fn clones_into_a_folder_named_after_the_url() {
    let disk = Arc::new(FakeDisk::default());
    let request = NewProject::Clone {
        url: " git@github.com:user/repo.git ".into(),
    };
    let project = create(&disk, request).unwrap();
    assert_eq!(project, Project::new("/git/repo"));
    assert_eq!(
        *disk.clones.lock().unwrap(),
        [(
            "git@github.com:user/repo.git".to_owned(),
            PathBuf::from("/git/repo")
        )]
    );
}

#[test]
fn reports_a_failed_clone() {
    let disk = Arc::new(FakeDisk {
        clone_error: Some("Repository not found"),
        ..Default::default()
    });
    let err = create(
        &disk,
        NewProject::Clone {
            url: "https://host/repo".into(),
        },
    )
    .unwrap_err();
    assert!(matches!(
        err,
        CreateProjectError::Clone(CloneError::Failed(_))
    ));
    assert_eq!(
        err.to_string(),
        "Klonen fehlgeschlagen: Repository not found"
    );
}

#[test]
fn never_touches_an_existing_folder() {
    for request in [
        NewProject::Folder { name: "app".into() },
        NewProject::GitRepository { name: "app".into() },
        NewProject::Clone {
            url: "https://host/app.git".into(),
        },
    ] {
        let disk = Arc::new(FakeDisk::with_folder("/git/app"));
        let err = create(&disk, request).unwrap_err();
        assert!(matches!(err, CreateProjectError::AlreadyExists(_)));
        let expected = format!(
            "„{}“ existiert bereits",
            Path::new("/git").join("app").display()
        );
        assert_eq!(err.to_string(), expected);
        assert!(disk.repositories.lock().unwrap().is_empty());
        assert!(disk.clones.lock().unwrap().is_empty());
    }
}

#[test]
fn refuses_invalid_names() {
    let disk = Arc::new(FakeDisk::default());
    let err = create(
        &disk,
        NewProject::Folder {
            name: "../x".into(),
        },
    )
    .unwrap_err();
    assert!(matches!(
        err,
        CreateProjectError::Name(NewProjectError::InvalidName(ProjectNameError::LeadingDot))
    ));
    assert!(disk.folders.lock().unwrap().is_empty());
}

#[test]
fn a_clone_asks_the_prompter_for_credentials() {
    let disk = Arc::new(FakeDisk {
        clone_asks: Some("Password for 'https://host': "),
        ..Default::default()
    });
    let request = NewProject::Clone {
        url: "https://host/repo".into(),
    };
    let prompter = FixedPrompter {
        answer: Some("token"),
        ..Default::default()
    };
    create_asking(&disk, request.clone(), &prompter).unwrap();
    assert_eq!(prompter.asked.lock().unwrap().len(), 1);

    let disk = Arc::new(FakeDisk {
        clone_asks: Some("Password for 'https://host': "),
        ..Default::default()
    });
    let cancelled = create_asking(&disk, request, &FixedPrompter::default());
    assert!(matches!(cancelled, Err(CreateProjectError::Clone(_))));
    assert!(!disk.has_folder("/git/repo"));
}
