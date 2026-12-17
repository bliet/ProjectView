use super::blocking;
use crate::launch::Services;
use crate::view::app_state::AppState;
use crate::view::projects::{GitInfo, ProjectEntry, ProjectList};
use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use domain::Head;
use std::path::PathBuf;

/// A pinned project being dragged to a new place.
#[derive(Debug, Clone, PartialEq)]
struct Drag {
    path: PathBuf,
    /// Whether the order changed, which is saved when the drag ends.
    moved: bool,
}

/// The left column: the filter and the projects, the pinned ones first.
/// Pinned projects are reordered by dragging them with the mouse: the list
/// reorders live while the mouse moves over the other pinned projects, and
/// the order is saved when the button is released.
#[component]
pub fn ProjectListView() -> Element {
    let services = use_context::<Services>();
    let mut state = use_context::<Signal<AppState>>();
    let mut projects = use_context::<Signal<ProjectList>>();
    let mut drag = use_signal(|| None::<Drag>);

    let end_drag = use_callback(move |()| {
        let ended = drag.write().take();
        if ended.is_some_and(|d| d.moved) {
            save_pins(&services, state, projects);
        }
    });

    let list = projects.read();
    let visible = list.visible();
    let filter = list.filter().to_owned();
    let count = if visible.len() == list.len() {
        format!("{} Projekte", list.len())
    } else {
        format!("{} von {} Projekten", visible.len(), list.len())
    };
    let (pinned, others): (Vec<_>, Vec<_>) = visible
        .into_iter()
        .partition(|e| list.is_pinned(e.project.path()));
    let row = |entry: &ProjectEntry, is_pinned: bool| {
        let selected = list.is_selected(entry.project.path());
        rsx! {
            ProjectRow {
                key: "{entry.project.path().display()}",
                entry: entry.clone(),
                selected,
                pinned: is_pinned,
                drag,
            }
        }
    };
    let dragging = drag.read().is_some();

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
            ul {
                class: if dragging { "project-list dragging" } else { "project-list" },
                role: "listbox",
                onmouseup: move |_| end_drag.call(()),
                onmouseleave: move |_| end_drag.call(()),
                for entry in pinned.iter() {
                    {row(entry, true)}
                }
                if !pinned.is_empty() && !others.is_empty() {
                    li { class: "pin-separator", role: "separator" }
                }
                for entry in others.iter() {
                    {row(entry, false)}
                }
            }
            div { class: "list-footer",
                span { class: "count", "{count}" }
                button {
                    class: "icon add",
                    title: "Neues Projekt anlegen…",
                    aria_label: "Neues Projekt anlegen",
                    onclick: move |_| state.write().open_new_project(),
                    "+"
                }
            }
        }
    }
}

#[component]
fn ProjectRow(
    entry: ProjectEntry,
    selected: bool,
    pinned: bool,
    drag: Signal<Option<Drag>>,
) -> Element {
    let services = use_context::<Services>();
    let state = use_context::<Signal<AppState>>();
    let mut projects = use_context::<Signal<ProjectList>>();
    let path = entry.project.path().to_path_buf();
    let name = entry.project.name().to_owned();
    let is_dragged = drag.read().as_ref().is_some_and(|d| d.path == path);
    let mut class = String::from("project");
    if selected {
        class.push_str(" selected");
    }
    if pinned {
        class.push_str(" pinned");
    }
    if is_dragged {
        class.push_str(" dragged");
    }
    let title = if pinned {
        format!("{}\nZum Umsortieren ziehen", path.display())
    } else {
        path.display().to_string()
    };

    rsx! {
        li {
            class: "{class}",
            role: "option",
            aria_selected: "{selected}",
            title: "{title}",
            // Scrolls the selection into view when the arrow keys move it.
            onmounted: move |e| async move {
                if selected {
                    let _ = e.scroll_to(ScrollBehavior::Instant).await;
                }
            },
            onclick: {
                let path = path.clone();
                move |_| projects.write().select(&path)
            },
            onmousedown: {
                let path = path.clone();
                move |e: MouseEvent| {
                    if pinned && e.trigger_button() == Some(MouseButton::Primary) {
                        drag.set(Some(Drag { path: path.clone(), moved: false }));
                    }
                }
            },
            onmouseenter: {
                let path = path.clone();
                move |_| {
                    let Some(from) = drag.peek().as_ref().map(|d| d.path.clone()) else {
                        return;
                    };
                    if pinned && projects.write().move_pin(&from, &path)
                        && let Some(d) = drag.write().as_mut()
                    {
                        d.moved = true;
                    }
                }
            },
            span { class: "name", "{name}" }
            GitBadge { git: entry.git.clone() }
            button {
                class: if pinned { "pin active" } else { "pin" },
                title: if pinned { "Lösen" } else { "Anheften" },
                // Neither selects the project nor starts a drag.
                onmousedown: move |e| e.stop_propagation(),
                onclick: move |e| {
                    e.stop_propagation();
                    projects.write().toggle_pin(&path);
                    save_pins(&services, state, projects);
                },
                svg {
                    view_box: "0 0 16 16",
                    width: "14",
                    height: "14",
                    path {
                        fill: "currentColor",
                        d: "M10.2 1.3 14.7 5.8 13.6 6.9 12.9 6.2 10.3 8.8 10.7 12 9.6 13.1 6.8 10.3 2.6 14.5 1.5 13.4 5.7 9.2 2.9 6.4 4 5.3 7.2 5.7 9.8 3.1 9.1 2.4Z",
                    }
                }
            }
        }
    }
}

/// Writes the pins of the list into the settings and saves them in the
/// background.
fn save_pins(services: &Services, mut state: Signal<AppState>, projects: Signal<ProjectList>) {
    let pinned = projects.peek().pinned().to_vec();
    state.write().settings.pinned = pinned;
    let settings = state.peek().settings.clone();
    let manage = services.manage_settings.clone();
    spawn(async move {
        let failure = match blocking(move || manage.save(&settings)).await {
            Ok(Ok(())) => return,
            Ok(Err(err)) => err.to_string(),
            Err(message) => message,
        };
        state.write().error = Some(format!("Angeheftete Projekte nicht gespeichert: {failure}"));
    });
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
