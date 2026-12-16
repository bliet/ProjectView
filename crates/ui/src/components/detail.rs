use super::blocking;
use crate::launch::Services;
use crate::view::app_state::AppState;
use crate::view::assets::asset_base;
use crate::view::markdown::{LOCAL_LINK_PREFIX, render_readme};
use crate::view::projects::ProjectList;
use dioxus::prelude::*;
use domain::{Project, Tool};
use std::path::{Component, Path, PathBuf};

/// What the README pane shows.
#[derive(Debug, Clone, PartialEq)]
pub enum ReadmeView {
    /// No project is selected.
    Empty,
    Loading,
    Missing,
    Html {
        file_name: String,
        html: String,
    },
    Failed(String),
}

/// Intercepts clicks on README links: anchors scroll inside the pane,
/// links to project files are sent to Rust to open them. Web links are
/// opened in the browser by the web view itself.
const LINK_LISTENER: &str = r##"
    window.__projectViewLinks?.abort();
    const controller = new AbortController();
    window.__projectViewLinks = controller;
    document.addEventListener("click", (event) => {
        const link = event.target.closest?.(".readme a[href]");
        if (!link) return;
        const href = link.getAttribute("href");
        if (href.startsWith("#local:")) {
            event.preventDefault();
            dioxus.send(href.slice("#local:".length));
        } else if (href.startsWith("#")) {
            event.preventDefault();
            document.getElementById(href.slice(1))?.scrollIntoView({ behavior: "smooth" });
        }
    }, { signal: controller.signal });
    await new Promise(() => {});
"##;

/// The right column: the selected project, its actions and its README.
#[component]
pub fn Detail() -> Element {
    let services = use_context::<Services>();
    let mut state = use_context::<Signal<AppState>>();
    let projects = use_context::<Signal<ProjectList>>();
    let mut readme = use_context::<Signal<ReadmeView>>();
    let mut shown = use_signal(|| 0_u64);

    let selected = use_memo(move || {
        projects
            .read()
            .selected()
            .map(|entry| entry.project.clone())
    });

    // Loads the README whenever the selection changes.
    use_effect({
        let services = services.clone();
        move || {
            let Some(project) = selected() else {
                readme.set(ReadmeView::Empty);
                return;
            };
            let n = *shown.peek() + 1;
            shown.set(n);
            readme.set(ReadmeView::Loading);
            let load = services.load_readme.clone();
            spawn(async move {
                let result = blocking(move || {
                    load.load(project.path()).map(|found| {
                        found.map(|r| (r.file_name.clone(), render_readme(&r, &asset_base(n))))
                    })
                })
                .await;
                // A newer selection has taken over.
                if *shown.peek() != n {
                    return;
                }
                readme.set(match result {
                    Ok(Ok(Some((file_name, html)))) => ReadmeView::Html { file_name, html },
                    Ok(Ok(None)) => ReadmeView::Missing,
                    Ok(Err(err)) => ReadmeView::Failed(err.to_string()),
                    Err(message) => ReadmeView::Failed(message),
                });
            });
        }
    });

    use_hook({
        let services = services.clone();
        move || {
            spawn(async move {
                let mut links = document::eval(LINK_LISTENER);
                while let Ok(relative) = links.recv::<String>().await {
                    let Some(project) = selected.peek().clone() else {
                        continue;
                    };
                    let Some(file) = inside(project.path(), &relative) else {
                        continue;
                    };
                    let launch = services.launch_tool.clone();
                    if let Ok(Err(err)) = blocking(move || launch.open_file(&file)).await {
                        state.write().error = Some(err.to_string());
                    }
                }
            });
        }
    });

    let Some(project) = selected() else {
        return rsx! {
            section { class: "detail empty",
                p { class: "hint", "Wähle links ein Projekt aus." }
            }
        };
    };
    let tools = state.read().settings.tools.clone();
    let path = project.path().display().to_string();

    rsx! {
        section { class: "detail",
            div { class: "detail-header",
                h1 { class: "selectable", "{project.name()}" }
                div { class: "path selectable", "{path}" }
                div { class: "actions",
                    for (index, tool) in tools.into_iter().enumerate() {
                        ToolButton { key: "{index}", tool, project: project.clone() }
                    }
                    button {
                        class: "secondary",
                        onclick: {
                            let project = project.clone();
                            let services = services.clone();
                            move |_| {
                                let launch = services.launch_tool.clone();
                                let project = project.clone();
                                spawn(async move {
                                    if let Ok(Err(err)) =
                                        blocking(move || launch.open_folder(&project)).await
                                    {
                                        state.write().error = Some(err.to_string());
                                    }
                                });
                            }
                        },
                        "Im Dateimanager öffnen"
                    }
                }
            }
            ReadmePane {}
        }
    }
}

#[component]
fn ToolButton(tool: Tool, project: Project) -> Element {
    let services = use_context::<Services>();
    let mut state = use_context::<Signal<AppState>>();
    let command = tool.command_for(&project);
    let title = format!("{} {}", command.program, domain::join_args(&command.args));
    rsx! {
        button {
            class: "primary",
            title: "{title}",
            onclick: move |_| {
                let launch = services.launch_tool.clone();
                let tool = tool.clone();
                let project = project.clone();
                spawn(async move {
                    match blocking(move || launch.launch(&tool, &project)).await {
                        Ok(Ok(())) => {}
                        Ok(Err(err)) => state.write().error = Some(err.to_string()),
                        Err(message) => state.write().error = Some(message),
                    }
                });
            },
            "{tool.name}"
        }
    }
}

#[component]
fn ReadmePane() -> Element {
    let readme = use_context::<Signal<ReadmeView>>();
    let view = readme.read().clone();
    match view {
        ReadmeView::Empty => rsx! {},
        ReadmeView::Loading => rsx! { div { class: "readme-status", "README wird geladen…" } },
        ReadmeView::Missing => rsx! { div { class: "readme-status", "Keine README gefunden." } },
        ReadmeView::Failed(message) => rsx! {
            div { class: "readme-status failed selectable", "README nicht lesbar: {message}" }
        },
        ReadmeView::Html { file_name, html } => rsx! {
            div { class: "readme-scroll",
                div { class: "readme-file", "{file_name}" }
                article { class: "readme selectable", dangerous_inner_html: "{html}" }
            }
        },
    }
}

/// The file a README link points to, if it stays inside the project folder.
fn inside(project: &Path, relative: &str) -> Option<PathBuf> {
    let relative = Path::new(relative.strip_prefix(LOCAL_LINK_PREFIX).unwrap_or(relative));
    let plain = relative
        .components()
        .all(|c| matches!(c, Component::Normal(_) | Component::CurDir));
    plain.then(|| project.join(relative))
}
