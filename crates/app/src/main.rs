//! Composition root: parses the command line, builds the adapters, injects
//! them into the use cases and launches the UI.

// Release builds on Windows are GUI apps without a console window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use anyhow::Context;
use application::{
    CreateProject, LaunchTool, ListProjects, LoadDocuments, LoadGitStatus, ManageSettings,
};
use infra_config::JsonSettingsStore;
use infra_fs::{FsProjectFiles, FsProjectFolders, FsProjectScanner};
use infra_git::{Git2Repositories, Git2StatusReader};
use infra_process::{GitCloner, ProcessLauncher};
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

const USAGE: &str = "Usage: projectview [ROOT]

Lists every subfolder of ROOT as a project and shows its Markdown
files (README, CLAUDE.md …) in tabs. Without
ROOT, uses the root folder from the settings.";

fn main() -> anyhow::Result<ExitCode> {
    // Git and SSH start this program to ask for credentials while cloning.
    if let Some(code) = infra_process::run_askpass() {
        return Ok(code);
    }
    let root = match parse_args(std::env::args_os().skip(1)) {
        Args::Help => {
            println!("{USAGE}");
            return Ok(ExitCode::SUCCESS);
        }
        Args::Version => {
            println!("projectview {}", env!("CARGO_PKG_VERSION"));
            return Ok(ExitCode::SUCCESS);
        }
        Args::Invalid(message) => {
            eprintln!("{message}\n\n{USAGE}");
            return Ok(ExitCode::from(2));
        }
        Args::Run(root) => root,
    };
    let root = match root {
        Some(root) => Some(
            std::path::absolute(&root)
                .with_context(|| format!("invalid root folder {}", root.display()))?,
        ),
        None => None,
    };

    let config_dir = infra_config::config_dir().context("cannot locate the config directory")?;
    let services = ui::Services {
        list_projects: ListProjects::new(Arc::new(FsProjectScanner)),
        load_documents: LoadDocuments::new(Arc::new(FsProjectFiles)),
        load_git_status: LoadGitStatus::new(Arc::new(Git2StatusReader)),
        launch_tool: LaunchTool::new(Arc::new(ProcessLauncher)),
        manage_settings: ManageSettings::new(Arc::new(JsonSettingsStore::in_config_dir(
            &config_dir,
        ))),
        create_project: CreateProject::new(
            Arc::new(FsProjectFolders),
            Arc::new(Git2Repositories),
            // Without its own path, a clone cannot ask for credentials.
            Arc::new(GitCloner::new(std::env::current_exe().ok())),
        ),
    };
    ui::launch(services, root);
    Ok(ExitCode::SUCCESS)
}

enum Args {
    Run(Option<PathBuf>),
    Help,
    Version,
    Invalid(String),
}

fn parse_args(mut args: impl Iterator<Item = OsString>) -> Args {
    let Some(first) = args.next() else {
        return Args::Run(None);
    };
    if let Some(extra) = args.next() {
        return Args::Invalid(format!("unexpected argument: {}", extra.to_string_lossy()));
    }
    match first.to_str() {
        Some("-h" | "--help") => Args::Help,
        Some("-V" | "--version") => Args::Version,
        Some(flag) if flag.starts_with('-') && flag.len() > 1 => {
            Args::Invalid(format!("unknown option: {flag}"))
        }
        _ => Args::Run(Some(PathBuf::from(first))),
    }
}
