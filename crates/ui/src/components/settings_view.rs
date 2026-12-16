use super::blocking;
use crate::launch::Services;
use crate::view::app_state::{AppState, Screen};
use crate::view::settings_draft::SettingsDraft;
use dioxus::prelude::*;

/// The settings: root folder and tools. Changes apply on save.
#[component]
pub fn SettingsView() -> Element {
    let services = use_context::<Services>();
    let mut state = use_context::<Signal<AppState>>();
    let mut draft = use_signal(|| SettingsDraft::from_settings(&state.peek().settings));
    let mut problem = use_signal(|| None::<String>);
    let mut saving = use_signal(|| false);

    let pick_root = move |_| {
        spawn(async move {
            let mut dialog = rfd::AsyncFileDialog::new().set_title("Wurzelordner wählen");
            if let Some(dir) = draft.peek().root_dir.clone() {
                dialog = dialog.set_directory(dir);
            }
            if let Some(folder) = dialog.pick_folder().await {
                draft.write().root_dir = Some(folder.path().to_path_buf());
            }
        });
    };
    let save = move |_| {
        let settings = match draft.peek().to_settings() {
            Ok(settings) => settings,
            Err(message) => {
                problem.set(Some(message));
                return;
            }
        };
        let manage = services.manage_settings.clone();
        saving.set(true);
        spawn(async move {
            let saved = settings.clone();
            let result = blocking(move || manage.save(&saved)).await;
            saving.set(false);
            match result {
                Ok(Ok(())) => state.write().settings_saved(settings),
                Ok(Err(err)) => problem.set(Some(err.to_string())),
                Err(message) => problem.set(Some(message)),
            }
        });
    };

    let root = draft
        .read()
        .root_dir
        .as_ref()
        .map(|dir| dir.display().to_string())
        .unwrap_or_else(|| "(nicht gewählt)".to_owned());
    let count = draft.read().tools.len();

    rsx! {
        div { class: "settings",
            header { class: "toolbar",
                span { class: "app-name", "Einstellungen" }
                span { class: "spacer" }
                button { onclick: move |_| state.write().screen = Screen::Main, "Abbrechen" }
                button { class: "primary", disabled: saving(), onclick: save, "Speichern" }
            }
            div { class: "settings-body",
                if let Some(message) = problem() {
                    div { class: "error-banner inline", role: "alert", "{message}" }
                }
                section {
                    h2 { "Wurzelordner" }
                    p { class: "hint", "Jeder Unterordner dieses Ordners wird als Projekt angezeigt." }
                    div { class: "row",
                        span { class: "root-value selectable", "{root}" }
                        button { onclick: pick_root, "Ändern…" }
                    }
                }
                section {
                    h2 { "Tools" }
                    p { class: "hint",
                        "Jedes Tool erscheint als Aktion beim ausgewählten Projekt. In den Argumenten wird "
                        code { "{{path}}" }
                        " durch den Projektpfad und "
                        code { "{{name}}" }
                        " durch den Ordnernamen ersetzt; ohne Argumente wird der Pfad übergeben. "
                        "Argumente mit Leerzeichen in Anführungszeichen setzen."
                    }
                    table { class: "tools",
                        thead {
                            tr {
                                th { "Name" }
                                th { "Programm" }
                                th { "Argumente" }
                                th {}
                            }
                        }
                        tbody {
                            for index in 0..count {
                                ToolRow { key: "{index}", draft, index, count }
                            }
                        }
                    }
                    div { class: "row",
                        button { onclick: move |_| draft.write().add_tool(), "Tool hinzufügen" }
                        button {
                            class: "secondary",
                            onclick: move |_| draft.write().restore_default_tools(),
                            "Standard-Tools wiederherstellen"
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ToolRow(draft: Signal<SettingsDraft>, index: usize, count: usize) -> Element {
    let tool = draft.read().tools.get(index).cloned().unwrap_or_default();
    let browse = move |_| {
        spawn(async move {
            if let Some(file) = rfd::AsyncFileDialog::new()
                .set_title("Programm wählen")
                .pick_file()
                .await
                && let Some(row) = draft.write().tools.get_mut(index)
            {
                row.program = file.path().display().to_string();
            }
        });
    };
    rsx! {
        tr {
            td {
                input {
                    value: "{tool.name}",
                    placeholder: "In … öffnen",
                    oninput: move |e| {
                        if let Some(row) = draft.write().tools.get_mut(index) {
                            row.name = e.value();
                        }
                    },
                }
            }
            td { class: "program",
                input {
                    value: "{tool.program}",
                    placeholder: "code",
                    oninput: move |e| {
                        if let Some(row) = draft.write().tools.get_mut(index) {
                            row.program = e.value();
                        }
                    },
                }
                button { title: "Programm suchen", onclick: browse, "…" }
            }
            td {
                input {
                    value: "{tool.args}",
                    placeholder: "{{path}}",
                    oninput: move |e| {
                        if let Some(row) = draft.write().tools.get_mut(index) {
                            row.args = e.value();
                        }
                    },
                }
            }
            td { class: "row-actions",
                button {
                    class: "icon",
                    title: "Nach oben",
                    disabled: index == 0,
                    onclick: move |_| draft.write().move_up(index),
                    "↑"
                }
                button {
                    class: "icon",
                    title: "Nach unten",
                    disabled: index + 1 >= count,
                    onclick: move |_| draft.write().move_down(index),
                    "↓"
                }
                button {
                    class: "icon danger",
                    title: "Entfernen",
                    onclick: move |_| draft.write().remove_tool(index),
                    "✕"
                }
            }
        }
    }
}
