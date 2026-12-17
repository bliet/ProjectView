use super::blocking;
use crate::launch::Services;
use crate::view::app_state::AppState;
use crate::view::new_project::{NewProjectDraft, NewProjectKind, Preview};
use crate::view::prompter::{
    ChannelPrompter, PromptRequest, button_labels, cancelled_answer, confirmed_answer, hint,
};
use dioxus::prelude::*;
use domain::{CredentialPrompt, PromptKind};
use std::path::{Path, PathBuf};

/// The dialog that creates a project in the root folder: a clone, a new
/// Git repository or an empty folder. `on_created` gets the new project's
/// folder. While cloning, it asks for the credentials Git wants.
#[component]
pub fn NewProjectDialog(on_created: Callback<PathBuf>) -> Element {
    let services = use_context::<Services>();
    let mut state = use_context::<Signal<AppState>>();
    let mut draft = use_signal(NewProjectDraft::default);
    let mut problem = use_signal(|| None::<String>);
    // The question of the running clone, and how many there were, so each
    // gets a fresh form.
    let mut pending = use_signal(|| None::<PromptRequest>);
    let mut asked = use_signal(|| 0u32);

    let submit = use_callback(move |()| {
        if state.peek().creating_project {
            return;
        }
        let Some(root) = state.peek().root().map(Path::to_path_buf) else {
            return;
        };
        let request = draft.peek().request();
        let create = services.create_project.clone();
        problem.set(None);
        state.write().creating_project = true;
        let (prompter, mut requests) = ChannelPrompter::new();
        spawn(async move {
            // Ends when the clone is done and the prompter dropped.
            while let Some(request) = requests.recv().await {
                if let Some(unanswered) = pending.write().replace(request) {
                    unanswered.answer(None);
                }
                *asked.write() += 1;
            }
        });
        spawn(async move {
            let result = blocking(move || create.create(&root, &request, &prompter)).await;
            if let Some(unanswered) = pending.write().take() {
                unanswered.answer(None);
            }
            state.write().creating_project = false;
            match result {
                Ok(Ok(project)) => {
                    on_created.call(project.path().to_path_buf());
                    state.write().close_new_project();
                }
                Ok(Err(err)) => problem.set(Some(err.to_string())),
                Err(message) => problem.set(Some(message)),
            }
        });
    });

    let creating = state.read().creating_project;
    let kind = draft.read().kind;
    let input = draft.read().input().to_owned();
    let preview = state
        .read()
        .root()
        .map_or(Preview::Empty, |root| draft.read().preview(root));
    let can_create = !creating && matches!(preview, Preview::Target(_));
    let question = pending
        .read()
        .as_ref()
        .map(|request| request.prompt.clone());
    let answer = use_callback(move |answer: Option<String>| {
        if let Some(request) = pending.write().take() {
            request.answer(answer);
        }
    });
    let (field_label, placeholder) = match kind {
        NewProjectKind::Clone => ("URL", "https://github.com/user/repo.git oder git@…"),
        NewProjectKind::GitRepository | NewProjectKind::Folder => ("Name", "mein-projekt"),
    };

    rsx! {
        div { class: "modal-backdrop",
            div {
                class: "dialog",
                role: "dialog",
                aria_modal: "true",
                aria_labelledby: "new-project-title",
                h2 { id: "new-project-title", "Neues Projekt" }
                if let Some(prompt) = question {
                    CredentialForm { key: "{asked}", prompt, on_answer: answer }
                } else {
                div { class: "kinds", role: "radiogroup",
                    for option in NewProjectKind::ALL {
                        label { class: if option == kind { "kind active" } else { "kind" },
                            input {
                                r#type: "radio",
                                name: "new-project-kind",
                                checked: option == kind,
                                disabled: creating,
                                onchange: move |_| {
                                    draft.write().kind = option;
                                    problem.set(None);
                                },
                            }
                            "{option.label()}"
                        }
                    }
                }
                label { class: "field",
                    span { class: "field-label", "{field_label}" }
                    input {
                        // A new element per kind, so it takes the focus.
                        key: "{field_label}",
                        r#type: "text",
                        spellcheck: "false",
                        placeholder,
                        value: "{input}",
                        disabled: creating,
                        onmounted: move |e| async move {
                            let _ = e.set_focus(true).await;
                        },
                        oninput: move |e| {
                            draft.write().set_input(e.value());
                            problem.set(None);
                        },
                        onkeydown: move |e| {
                            if e.key() == Key::Enter {
                                submit.call(());
                            }
                        },
                    }
                }
                match preview {
                    Preview::Empty => rsx! {
                        p { class: "preview hint",
                            if kind == NewProjectKind::Clone {
                                "Der Ordner wird nach dem Repository benannt."
                            } else {
                                "Der Ordner wird im Wurzelordner angelegt."
                            }
                        }
                    },
                    Preview::Target(target) => rsx! {
                        p { class: "preview hint",
                            "Wird angelegt als "
                            span { class: "selectable path", "{target.display()}" }
                        }
                    },
                    Preview::Invalid(message) => rsx! {
                        p { class: "preview invalid", "{message}" }
                    },
                }
                if let Some(message) = problem() {
                    div { class: "error-banner inline dialog-error selectable", role: "alert", "{message}" }
                }
                div { class: "dialog-buttons",
                    if creating {
                        span { class: "busy", "{kind.busy_label()}" }
                    }
                    span { class: "spacer" }
                    button {
                        disabled: creating,
                        onclick: move |_| state.write().close_new_project(),
                        "Abbrechen"
                    }
                    button {
                        class: "primary",
                        disabled: !can_create,
                        onclick: move |_| submit.call(()),
                        "Anlegen"
                    }
                }
                }
            }
        }
    }
}

/// A question of Git or SSH while cloning: user name, password or token,
/// key passphrase, or whether to trust an unknown host.
#[component]
fn CredentialForm(prompt: CredentialPrompt, on_answer: Callback<Option<String>>) -> Element {
    let mut input = use_signal(String::new);
    let kind = prompt.kind;
    let (cancel_label, confirm_label) = button_labels(kind);
    let mut confirm = move || {
        let answer = confirmed_answer(kind, &input.peek());
        // The secret stays no longer than needed.
        input.set(String::new());
        on_answer.call(Some(answer));
    };
    let title = match kind {
        PromptKind::YesNo => "Unbekannter Host",
        PromptKind::Confirm => "Bestätigung erforderlich",
        PromptKind::Text | PromptKind::Secret => "Anmeldung erforderlich",
    };
    let label = prompt.label().to_owned();
    let hint = hint(&prompt);

    rsx! {
        div { class: "credential",
            h3 { "{title}" }
            p { class: "prompt selectable", "{label}" }
            if matches!(kind, PromptKind::Text | PromptKind::Secret) {
                input {
                    r#type: if kind == PromptKind::Secret { "password" } else { "text" },
                    autocomplete: "off",
                    spellcheck: "false",
                    aria_label: "{label}",
                    value: "{input}",
                    onmounted: move |e| async move {
                        let _ = e.set_focus(true).await;
                    },
                    oninput: move |e| input.set(e.value()),
                    onkeydown: move |e| {
                        if e.key() == Key::Enter {
                            confirm();
                        }
                    },
                }
            }
            if let Some(hint) = hint {
                p { class: "hint", "{hint}" }
            }
            div { class: "dialog-buttons",
                span { class: "spacer" }
                button {
                    onclick: move |_| {
                        input.set(String::new());
                        on_answer.call(cancelled_answer(kind));
                    },
                    "{cancel_label}"
                }
                button {
                    class: "primary",
                    onclick: move |_| confirm(),
                    "{confirm_label}"
                }
            }
        }
    }
}
