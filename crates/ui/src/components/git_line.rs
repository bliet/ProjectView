use super::blocking;
use crate::launch::Services;
use crate::view::git_line::GitLine;
use crate::view::projects::ProjectList;
use dioxus::prelude::*;
use domain::Project;

/// The Git status of the selected project, between the actions and the
/// documents. Loads again when another project is selected and whenever
/// the project list is reloaded (F5). `project` is a signal so the loader
/// sees a new project: the component itself stays mounted.
#[component]
pub fn GitStatusLine(project: ReadSignal<Project>) -> Element {
    let services = use_context::<Services>();
    let projects = use_context::<Signal<ProjectList>>();
    // Only the generation, so Git states arriving for the list do not
    // reload the details.
    let generation = use_memo(move || projects.read().generation());

    let details = use_resource(move || {
        let load = services.load_git_status.clone();
        let path = project.read().path().to_path_buf();
        let _reload = generation();
        async move {
            match blocking(move || load.details(&path)).await {
                Ok(Ok(details)) => Ok(details),
                Ok(Err(err)) => Err(err.to_string()),
                Err(message) => Err(message),
            }
        }
    });

    let content = match &*details.read() {
        None => rsx! { span { class: "muted", "Git-Status wird geladen…" } },
        Some(Ok(None)) => rsx! { span { class: "muted", "Kein Git-Repository" } },
        Some(Err(message)) => rsx! {
            span { class: "failed selectable", "Git-Status nicht lesbar: {message}" }
        },
        Some(Ok(Some(details))) => {
            let line = GitLine::new(details, now_seconds());
            rsx! {
                span { class: "git-head", title: "{line.head_title}", "⎇ {line.head}" }
                if let Some(upstream) = &line.upstream {
                    span { class: "muted", title: "Upstream", "→ {upstream}" }
                }
                span {
                    class: if line.diverged { "git-sync diverged" } else { "git-sync muted" },
                    title: "Commits voraus (↑) und zurück (↓) gegenüber dem Upstream",
                    "{line.sync}"
                }
                span { class: "sep" }
                for chip in line.changes.iter() {
                    span { key: "{chip.class}", class: "chip {chip.class}", "{chip.text}" }
                }
                if let Some(stashes) = &line.stashes {
                    span { class: "muted nowrap", "· {stashes}" }
                }
                if let Some(commit) = &line.commit {
                    // A line of its own; a long summary is shortened.
                    span { class: "commit selectable", title: "{commit.title}",
                        code { "{commit.short_id}" }
                        span { class: "muted nowrap", "{commit.when}" }
                        span { class: "summary", "{commit.summary}" }
                    }
                }
            }
        }
    };
    rsx! {
        div { class: "git-line", {content} }
    }
}

/// The current time in seconds since the Unix epoch.
fn now_seconds() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
}
