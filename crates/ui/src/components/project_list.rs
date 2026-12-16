use crate::view::projects::{GitInfo, ProjectList};
use dioxus::prelude::*;
use domain::Head;

/// The left column: the filter and the projects.
#[component]
pub fn ProjectListView() -> Element {
    let mut projects = use_context::<Signal<ProjectList>>();
    let list = projects.read();
    let visible = list.visible();
    let filter = list.filter().to_owned();
    let count = if visible.len() == list.len() {
        format!("{} Projekte", list.len())
    } else {
        format!("{} von {} Projekten", visible.len(), list.len())
    };

    rsx! {
        aside { class: "sidebar",
            input {
                id: "filter",
                class: "filter",
                r#type: "search",
                placeholder: "Projekte filtern… (Strg+F)",
                value: "{filter}",
                oninput: move |e| projects.write().set_filter(e.value()),
            }
            ul { class: "project-list", role: "listbox",
                for entry in visible {
                    {
                        let path = entry.project.path().to_path_buf();
                        let selected = list.is_selected(&path);
                        let name = entry.project.name().to_owned();
                        let title = entry.project.path().display().to_string();
                        rsx! {
                            li {
                                key: "{title}",
                                class: if selected { "project selected" } else { "project" },
                                role: "option",
                                aria_selected: "{selected}",
                                title: "{title}",
                                // Scrolls the selection into view when the
                                // arrow keys move it.
                                onmounted: move |e| async move {
                                    if selected {
                                        let _ = e.scroll_to(ScrollBehavior::Instant).await;
                                    }
                                },
                                onclick: move |_| projects.write().select(&path),
                                span { class: "name", "{name}" }
                                GitBadge { git: entry.git.clone() }
                            }
                        }
                    }
                }
            }
            div { class: "list-footer", "{count}" }
        }
    }
}

/// The Git state next to a project name.
#[component]
pub fn GitBadge(git: GitInfo) -> Element {
    match git {
        GitInfo::Loading => rsx! { span { class: "git muted", "…" } },
        GitInfo::NoRepository => rsx! { span { class: "git muted", "kein Git" } },
        GitInfo::Failed(message) => rsx! {
            span { class: "git failed", title: "{message}", "Fehler" }
        },
        GitInfo::Status(status) => {
            let (label, title) = match &status.head {
                Head::Branch(name) => (name.clone(), format!("Branch {name}")),
                Head::Detached(id) => (format!("@{id}"), format!("Detached HEAD bei {id}")),
                Head::Unborn(name) => (name.clone(), format!("Branch {name} ohne Commits")),
            };
            rsx! {
                span { class: "git",
                    span { class: "branch", title: "{title}", "{label}" }
                    if status.dirty {
                        span { class: "dirty", title: "Uncommittete Änderungen", "●" }
                    }
                }
            }
        }
    }
}
