use domain::{Project, Tool, ToolError};
use std::path::PathBuf;

fn project() -> Project {
    Project::new("/home/me/git/my app")
}

#[test]
fn replaces_placeholders_in_arguments() {
    let tool = Tool::new(
        "Editor",
        "code",
        &["--new-window", "{path}", "--title={name}"],
    );
    let command = tool.command_for(&project());
    assert_eq!(command.program, "code");
    assert_eq!(
        command.args,
        ["--new-window", "/home/me/git/my app", "--title=my app"]
    );
    assert_eq!(command.working_dir, PathBuf::from("/home/me/git/my app"));
}

#[test]
fn a_tool_without_arguments_gets_the_path() {
    let command = Tool::new("Editor", "code", &[]).command_for(&project());
    assert_eq!(command.args, ["/home/me/git/my app"]);
}

#[test]
fn arguments_without_placeholder_are_kept_as_they_are() {
    let command = Tool::new("Terminal", "konsole", &["--hold"]).command_for(&project());
    assert_eq!(command.args, ["--hold"]);
}

#[test]
fn the_program_is_trimmed() {
    let command = Tool::new("Editor", "  code ", &[]).command_for(&project());
    assert_eq!(command.program, "code");
}

#[test]
fn a_tool_needs_a_name_and_a_program() {
    assert_eq!(
        Tool::new(" ", "code", &[]).validate(),
        Err(ToolError::EmptyName)
    );
    assert_eq!(
        Tool::new("Editor", "", &[]).validate(),
        Err(ToolError::EmptyProgram)
    );
    assert_eq!(Tool::new("Editor", "code", &[]).validate(), Ok(()));
}
