mod common;

use application::{LaunchError, LaunchTool, LaunchToolError};
use common::RecordingLauncher;
use domain::{Project, Tool};
use std::path::PathBuf;
use std::sync::Arc;

#[test]
fn launches_the_expanded_command() {
    let launcher = Arc::new(RecordingLauncher::default());
    let project = Project::new("/git/mail");
    LaunchTool::new(launcher.clone())
        .launch(&Tool::new("Editor", "code", &["{path}"]), &project)
        .unwrap();
    let launched = launcher.launched.lock().unwrap();
    assert_eq!(launched.len(), 1);
    assert_eq!(launched[0].program, "code");
    assert_eq!(launched[0].args, ["/git/mail"]);
    assert_eq!(launched[0].working_dir, PathBuf::from("/git/mail"));
}

#[test]
fn an_invalid_tool_is_not_launched() {
    let launcher = Arc::new(RecordingLauncher::default());
    let result = LaunchTool::new(launcher.clone())
        .launch(&Tool::new("Editor", " ", &[]), &Project::new("/git/mail"));
    assert!(matches!(result, Err(LaunchToolError::InvalidTool(_))));
    assert!(launcher.launched.lock().unwrap().is_empty());
}

#[test]
fn a_missing_program_is_reported() {
    let launcher = Arc::new(RecordingLauncher {
        missing_program: true,
        ..Default::default()
    });
    let err = LaunchTool::new(launcher)
        .launch(
            &Tool::new("Editor", "nope", &[]),
            &Project::new("/git/mail"),
        )
        .unwrap_err();
    assert!(matches!(err, LaunchToolError::Launch(LaunchError::NotFound(ref p)) if p == "nope"));
    assert_eq!(err.to_string(), "Programm „nope“ nicht gefunden");
}

#[test]
fn opens_the_folder_with_the_default_application() {
    let launcher = Arc::new(RecordingLauncher::default());
    LaunchTool::new(launcher.clone())
        .open_folder(&Project::new("/git/mail"))
        .unwrap();
    assert_eq!(
        *launcher.opened.lock().unwrap(),
        [PathBuf::from("/git/mail")]
    );
}
