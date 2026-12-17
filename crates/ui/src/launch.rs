use crate::components::App;
use crate::view::app_state::AppState;
use application::{
    CreateProject, LaunchTool, ListProjects, LoadDocuments, LoadGitStatus, ManageSettings,
};
use dioxus::desktop::{Config, LogicalSize, WindowBuilder, icon_from_memory};
use domain::Settings;
use std::path::PathBuf;

const STYLE: &str = include_str!("../assets/style.css");

/// The use cases the UI needs, built by the composition root.
#[derive(Clone)]
pub struct Services {
    pub list_projects: ListProjects,
    pub load_documents: LoadDocuments,
    pub load_git_status: LoadGitStatus,
    pub launch_tool: LaunchTool,
    pub manage_settings: ManageSettings,
    pub create_project: CreateProject,
}

/// Opens the main window and runs the UI until it is closed.
/// `root_override` is the root folder from the command line.
pub fn launch(services: Services, root_override: Option<PathBuf>) {
    let mut error = None;
    let settings = services.manage_settings.load().unwrap_or_else(|err| {
        error = Some(format!("Einstellungen: {err}"));
        Settings::default()
    });
    let mut state = AppState::new(settings, root_override);
    state.error = error;

    let window = WindowBuilder::new()
        .with_title("projectView")
        .with_inner_size(LogicalSize::new(1200.0, 800.0))
        .with_min_inner_size(LogicalSize::new(640.0, 400.0))
        .with_window_icon(icon_from_memory(include_bytes!("../assets/icon.png")).ok());
    let config = Config::new()
        .with_window(window)
        .with_menu(None)
        .with_custom_head(format!("<style>{STYLE}</style>"));

    dioxus::LaunchBuilder::desktop()
        .with_cfg(config)
        .with_context(services)
        .with_context(state)
        .launch(App);
}
