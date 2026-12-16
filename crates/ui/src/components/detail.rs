use super::blocking;
use super::git_line::GitStatusLine;
use crate::launch::Services;
use crate::view::app_state::AppState;
use crate::view::assets::asset_base;
use crate::view::documents::{RenderedDocument, active_document, shows_tabs};
use crate::view::markdown::{LOCAL_LINK_PREFIX, render_document};
use crate::view::projects::ProjectList;
use dioxus::prelude::*;
use domain::{Project, Tool};
use std::path::{Component, Path, PathBuf};

/// What the document pane shows.
#[derive(Debug, Clone, PartialEq)]
pub enum DocumentsView {
    /// No project is selected.
    Empty,
    Loading,
    /// The project has no Markdown file.
    Missing,
    Loaded(Vec<RenderedDocument>),
    Failed(String),
}

/// Intercepts clicks on document links: anchors scroll inside the pane,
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

/// The right column: the selected project, its actions and its documents.
#[component]
pub fn Detail() -> Element {
    let services = use_context::<Services>();
    let mut state = use_context::<Signal<AppState>>();
    let projects = use_context::<Signal<ProjectList>>();
    let mut documents = use_context::<Signal<DocumentsView>>();
    let mut shown = use_signal(|| 0_u64);

    let selected = use_memo(move || {
        projects
            .read()
            .selected()
            .map(|entry| entry.project.clone())
    });

    // Loads the documents whenever the selection changes.
    use_effect({
        let services = services.clone();
        move || {
            let Some(project) = selected() else {
                documents.set(DocumentsView::Empty);
                return;
            };
            let n = *shown.peek() + 1;
            shown.set(n);
            documents.set(DocumentsView::Loading);
            let load = services.load_documents.clone();
            spawn(async move {
                let result = blocking(move || {
                    let base = asset_base(n);
                    load.load(project.path()).map(|found| {
                        found
                            .iter()
                            .map(|doc| RenderedDocument {
                                file_name: doc.file_name.clone(),
                                html: render_document(doc, &base),
                            })
                            .collect::<Vec<_>>()
                    })
                })
                .await;
                // A newer selection has taken over.
                if *shown.peek() != n {
                    return;
                }
                documents.set(match result {
                    Ok(Ok(found)) if found.is_empty() => DocumentsView::Missing,
                    Ok(Ok(found)) => DocumentsView::Loaded(found),
                    Ok(Err(err)) => DocumentsView::Failed(err.to_string()),
                    Err(message) => DocumentsView::Failed(message),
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
            GitStatusLine { project: project.clone() }
            DocumentPane {}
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
fn DocumentPane() -> Element {
    let documents = use_context::<Signal<DocumentsView>>();
    // The tab the user picked last; it stays across projects.
    let mut preferred = use_signal(|| None::<String>);
    let view = documents.read().clone();
    match view {
        DocumentsView::Empty => rsx! {},
        DocumentsView::Loading => {
            rsx! { div { class: "readme-status", "Dokumente werden geladen…" } }
        }
        DocumentsView::Missing => rsx! {
            div { class: "readme-status", "Keine Markdown-Dateien im Projektordner gefunden." }
        },
        DocumentsView::Failed(message) => rsx! {
            div { class: "readme-status failed selectable", "Dokumente nicht lesbar: {message}" }
        },
        DocumentsView::Loaded(docs) => {
            let Some(active) = active_document(&docs, preferred.read().as_deref()).cloned() else {
                return rsx! {};
            };
            rsx! {
                if shows_tabs(&docs) {
                    div { class: "doc-tabs", role: "tablist",
                        for doc in docs.iter() {
                            {
                                let name = doc.file_name.clone();
                                let is_active = name == active.file_name;
                                rsx! {
                                    button {
                                        key: "{name}",
                                        class: if is_active { "doc-tab active" } else { "doc-tab" },
                                        role: "tab",
                                        aria_selected: "{is_active}",
                                        onclick: {
                                            let name = name.clone();
                                            move |_| preferred.set(Some(name.clone()))
                                        },
                                        "{name}"
                                    }
                                }
                            }
                        }
                    }
                }
                {
                    // A new key per document starts it scrolled to the top.
                    rsx! { DocumentBody {
                            key: "{active.file_name}",
                            document: active,
                            // The tab already names the file.
                            show_name: !shows_tabs(&docs),
                        } }
                }
            }
        }
    }
}

#[component]
fn DocumentBody(document: RenderedDocument, show_name: bool) -> Element {
    rsx! {
        div { class: "readme-scroll",
            if show_name {
                div { class: "readme-file", "{document.file_name}" }
            }
            article { class: "readme selectable", dangerous_inner_html: "{document.html}" }
        }
    }
}

/// The file a document link points to, if it stays inside the project folder.
fn inside(project: &Path, relative: &str) -> Option<PathBuf> {
    let relative = Path::new(relative.strip_prefix(LOCAL_LINK_PREFIX).unwrap_or(relative));
    let plain = relative
        .components()
        .all(|c| matches!(c, Component::Normal(_) | Component::CurDir));
    plain.then(|| project.join(relative))
}
