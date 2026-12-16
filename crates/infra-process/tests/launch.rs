use application::{LaunchError, SystemLauncher};
use domain::LaunchCommand;
use infra_process::ProcessLauncher;
use std::time::{Duration, Instant};

#[test]
fn a_missing_program_is_not_found() {
    let dir = tempfile::tempdir().unwrap();
    let command = LaunchCommand {
        program: "projectview-no-such-program".into(),
        args: vec![],
        working_dir: dir.path().to_path_buf(),
    };
    assert!(matches!(
        ProcessLauncher.launch(&command),
        Err(LaunchError::NotFound(_))
    ));
}

#[test]
fn starts_the_program_in_the_working_folder() {
    let dir = tempfile::tempdir().unwrap();
    // Creates `marker` in the current folder, which must be the project.
    let command = if cfg!(windows) {
        LaunchCommand {
            program: "cmd".into(),
            args: vec!["/C".into(), "type nul > marker".into()],
            working_dir: dir.path().to_path_buf(),
        }
    } else {
        LaunchCommand {
            program: "sh".into(),
            args: vec!["-c".into(), "touch marker".into()],
            working_dir: dir.path().to_path_buf(),
        }
    };
    ProcessLauncher.launch(&command).unwrap();
    let marker = dir.path().join("marker");
    let deadline = Instant::now() + Duration::from_secs(10);
    while !marker.exists() {
        assert!(Instant::now() < deadline, "the program did not run");
        std::thread::sleep(Duration::from_millis(20));
    }
}
