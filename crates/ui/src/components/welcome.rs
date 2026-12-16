use super::blocking;
use crate::launch::Services;
use crate::view::app_state::AppState;
use dioxus::prelude::*;

/// Shown while no root folder is set.
#[component]
pub fn Welcome() -> Element {
    let services = use_context::<Services>();
    let mut state = use_context::<Signal<AppState>>();
    let pick = move |_| {
        let manage = services.manage_settings.clone();
        spawn(async move {
            let Some(folder) = rfd::AsyncFileDialog::new()
                .set_title("Wurzelordner wählen")
                .pick_folder()
                .await
            else {
                return;
            };
            let mut settings = state.peek().settings.clone();
            settings.root_dir = Some(folder.path().to_path_buf());
            let saved = settings.clone();
            match blocking(move || manage.save(&saved)).await {
                Ok(Ok(())) => state.write().settings_saved(settings),
                Ok(Err(err)) => state.write().error = Some(err.to_string()),
                Err(message) => state.write().error = Some(message),
            }
        });
    };
    rsx! {
        div { class: "welcome",
            h1 { "Willkommen bei projectView" }
            p { "Wähle den Ordner, dessen Unterordner deine Projekte sind, z. B. deinen git-Ordner." }
            button { class: "primary", onclick: pick, "Wurzelordner wählen…" }
        }
    }
}
