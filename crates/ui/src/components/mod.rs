mod detail;
mod git_line;
mod new_project;
mod project_list;
mod settings_view;
mod welcome;

use crate::launch::Services;
use crate::view::app_state::{AppState, Screen};
use crate::view::assets::{ASSET_HANDLER, mime_type, requested_file};
use crate::view::projects::{GitInfo, ProjectList};
use detail::{Detail, DocumentsView};
use dioxus::desktop::use_asset_handler;
use dioxus::desktop::wry::http::{HeaderValue, Response, StatusCode, header};
use dioxus::prelude::*;
use new_project::NewProjectDialog;
use project_list::ProjectListView;
use settings_view::SettingsView;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Semaphore;
use welcome::Welcome;

/// How many Git states are read at the same time.
const GIT_PARALLELISM: usize = 8;

/// Global keys: F5 reloads, Escape clears the filter or closes the
/// settings, the arrow keys move the selection (unless a text field other
/// than the filter has the focus), Ctrl+F focuses the filter.
const KEY_LISTENER: &str = r#"
    window.__projectViewKeys?.abort();
    const controller = new AbortController();
    window.__projectViewKeys = controller;
    window.addEventListener("keydown", (event) => {
        if (event.key === "F5" || event.key === "Escape") {
            event.preventDefault();
            dioxus.send(event.key);
        } else if (event.key === "ArrowUp" || event.key === "ArrowDown") {
            const active = document.activeElement;
            const typing = active && active.id !== "filter"
                && (active.tagName === "INPUT" || active.tagName === "TEXTAREA");
            if (!typing) {
                event.preventDefault();
                dioxus.send(event.key);
            }
        } else if (event.key === "f" && (event.ctrlKey || event.metaKey)) {
            const filter = document.getElementById("filter");
            if (filter && !document.querySelector(".modal-backdrop")) {
                event.preventDefault();
                filter.focus();
                filter.select();
            }
        }
    }, { signal: controller.signal });
    await new Promise(() => {});
"#;

#[component]
pub fn App() -> Element {
    let services = use_context::<Services>();
    let initial = use_context::<AppState>();
    let pinned = initial.settings.pinned.clone();
    let mut state = use_context_provider(|| Signal::new(initial));
    let mut projects = use_context_provider(|| Signal::new(ProjectList::with_pinned(pinned)));
    use_context_provider(|| Signal::new(DocumentsView::Empty));

    let root = use_memo(move || state.read().root().map(PathBuf::from));
    // Reloads the list; then selects the given project, if any.
    let reload = use_callback({
        let services = services.clone();
        move |select: Option<PathBuf>| {
            if let Some(root) = root.peek().clone() {
                reload_projects(services.clone(), state, projects, root, select);
            }
        }
    });
    // A new project: shown and selected, even if the filter would hide it.
    let created = use_callback(move |path: PathBuf| {
        projects.write().set_filter("");
        reload.call(Some(path));
    });
    use_effect(move || {
        // Subscribes to the root folder: a new root reloads the list.
        if root.read().is_some() {
            reload.call(None);
        } else {
            projects.write().clear();
        }
    });

    // Images in the documents are loaded from the selected project.
    use_asset_handler(ASSET_HANDLER, {
        let services = services.clone();
        move |request, responder| {
            let file = requested_file(request.uri().path());
            let project = projects
                .peek()
                .selected()
                .map(|entry| entry.project.path().to_path_buf());
            let (Some(file), Some(project)) = (file, project) else {
                responder.respond(not_found());
                return;
            };
            let load = services.load_documents.clone();
            spawn(async move {
                let mime = mime_type(&file);
                let response = match blocking(move || load.file(&project, &file)).await {
                    Ok(Ok(bytes)) => file_response(bytes, mime),
                    _ => not_found(),
                };
                responder.respond(response);
            });
        }
    });

    use_hook(move || {
        spawn(async move {
            let mut keys = document::eval(KEY_LISTENER);
            while let Ok(key) = keys.recv::<String>().await {
                let screen = state.peek().screen;
                match (key.as_str(), screen) {
                    ("F5", Screen::Main) => reload.call(None),
                    ("Escape", Screen::Settings) => state.write().screen = Screen::Main,
                    ("Escape", Screen::NewProject) => state.write().close_new_project(),
                    ("Escape", Screen::Main) => projects.write().set_filter(""),
                    ("ArrowUp", Screen::Main) => projects.write().move_selection(-1),
                    ("ArrowDown", Screen::Main) => projects.write().move_selection(1),
                    _ => {}
                }
            }
        });
    });

    let screen = state.read().screen;
    let has_root = root.read().is_some();
    rsx! {
        div { class: "app",
            ErrorBanner {}
            match (screen, has_root) {
                (Screen::Settings, _) => rsx! { SettingsView {} },
                (Screen::Main | Screen::NewProject, false) => rsx! { Welcome {} },
                (Screen::Main | Screen::NewProject, true) => rsx! {
                    Toolbar { on_reload: move |()| reload.call(None) }
                    div { class: "main",
                        ProjectListView {}
                        Detail {}
                    }
                    if screen == Screen::NewProject {
                        NewProjectDialog { on_created: created }
                    }
                },
            }
        }
    }
}

#[component]
fn Toolbar(on_reload: Callback<()>) -> Element {
    let mut state = use_context::<Signal<AppState>>();
    let root = state
        .read()
        .root()
        .map(|root| root.display().to_string())
        .unwrap_or_default();
    rsx! {
        header { class: "toolbar",
            span { class: "app-name", "projectView" }
            span { class: "root selectable", title: "Wurzelordner", "{root}" }
            span { class: "spacer" }
            button {
                title: "Projektliste neu laden (F5)",
                onclick: move |_| on_reload.call(()),
                "Aktualisieren"
            }
            button {
                onclick: move |_| state.write().screen = Screen::Settings,
                "Einstellungen"
            }
        }
    }
}

#[component]
fn ErrorBanner() -> Element {
    let mut state = use_context::<Signal<AppState>>();
    let error = state.read().error.clone();
    rsx! {
        if let Some(message) = error {
            div { class: "error-banner", role: "alert",
                span { class: "message selectable", "{message}" }
                button {
                    class: "icon",
                    title: "Schließen",
                    onclick: move |_| state.write().error = None,
                    "✕"
                }
            }
        }
    }
}

/// Lists the projects of `root`, selects `select` if it is one of them,
/// then reads their Git states in the background, a few at a time.
fn reload_projects(
    services: Services,
    mut state: Signal<AppState>,
    mut projects: Signal<ProjectList>,
    root: PathBuf,
    select: Option<PathBuf>,
) {
    spawn(async move {
        let list = services.list_projects.clone();
        let found = match blocking(move || list.list(&root)).await {
            Ok(Ok(found)) => found,
            Ok(Err(err)) => {
                projects.write().clear();
                state.write().error = Some(err.to_string());
                return;
            }
            Err(message) => {
                state.write().error = Some(message);
                return;
            }
        };
        let paths: Vec<PathBuf> = found.iter().map(|p| p.path().to_path_buf()).collect();
        let generation = projects.write().set_projects(found);
        if let Some(path) = select {
            projects.write().select(&path);
        }
        let limit = Arc::new(Semaphore::new(GIT_PARALLELISM));
        for path in paths {
            let limit = limit.clone();
            let load = services.load_git_status.clone();
            spawn(async move {
                // The semaphore is never closed, so acquiring only fails if
                // it were; then the state is read without a limit.
                let _permit = limit.acquire_owned().await.ok();
                if projects.peek().generation() != generation {
                    return;
                }
                let folder = path.clone();
                let info = match blocking(move || load.load(&folder)).await {
                    Ok(Ok(Some(status))) => GitInfo::Status(status),
                    Ok(Ok(None)) => GitInfo::NoRepository,
                    Ok(Err(err)) => GitInfo::Failed(err.to_string()),
                    Err(message) => GitInfo::Failed(message),
                };
                projects.write().set_git(generation, &path, info);
            });
        }
    });
}

fn file_response(bytes: Vec<u8>, mime: &'static str) -> Response<Vec<u8>> {
    let mut response = Response::new(bytes);
    let headers = response.headers_mut();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(mime));
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

fn not_found() -> Response<Vec<u8>> {
    let mut response = Response::new(Vec::new());
    *response.status_mut() = StatusCode::NOT_FOUND;
    response
}

/// Runs a synchronous use case off the UI thread.
pub(crate) async fn blocking<T, F>(task: F) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce() -> T + Send + 'static,
{
    tokio::task::spawn_blocking(task)
        .await
        .map_err(|err| format!("Interner Fehler: {err}"))
}
