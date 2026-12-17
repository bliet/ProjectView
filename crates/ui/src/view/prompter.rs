//! Hands the questions of a running clone to the UI and the answers back.

use application::CredentialPrompter;
use domain::{CredentialPrompt, PromptKind};
use tokio::sync::{mpsc, oneshot};

/// A question waiting for the user.
#[derive(Debug)]
pub struct PromptRequest {
    pub prompt: CredentialPrompt,
    reply: oneshot::Sender<Option<String>>,
}

impl PromptRequest {
    /// Hands the answer to the waiting clone; `None` cancels.
    pub fn answer(self, answer: Option<String>) {
        // The clone may have ended meanwhile; then nobody waits.
        let _ = self.reply.send(answer);
    }
}

/// The [`CredentialPrompter`] of the UI: `ask` blocks the clone's thread
/// until the UI answers the [`PromptRequest`] it received. If the UI drops
/// the request or the receiver, the question counts as cancelled.
#[derive(Debug, Clone)]
pub struct ChannelPrompter {
    requests: mpsc::UnboundedSender<PromptRequest>,
}

impl ChannelPrompter {
    pub fn new() -> (Self, mpsc::UnboundedReceiver<PromptRequest>) {
        let (requests, receiver) = mpsc::unbounded_channel();
        (Self { requests }, receiver)
    }
}

impl CredentialPrompter for ChannelPrompter {
    fn ask(&self, prompt: &CredentialPrompt) -> Option<String> {
        let (reply, answer) = oneshot::channel();
        let request = PromptRequest {
            prompt: prompt.clone(),
            reply,
        };
        self.requests.send(request).ok()?;
        answer.blocking_recv().ok().flatten()
    }
}

/// The labels of the cancel and the confirm button.
pub fn button_labels(kind: PromptKind) -> (&'static str, &'static str) {
    match kind {
        PromptKind::YesNo => ("Nein", "Ja"),
        PromptKind::Text | PromptKind::Secret | PromptKind::Confirm => ("Abbrechen", "OK"),
    }
}

/// What the confirm button answers, given the text field's content.
pub fn confirmed_answer(kind: PromptKind, input: &str) -> String {
    match kind {
        PromptKind::YesNo => "yes".to_owned(),
        PromptKind::Confirm => String::new(),
        PromptKind::Text | PromptKind::Secret => input.to_owned(),
    }
}

/// What the cancel button answers: a host key is refused with "no",
/// everything else is cancelled.
pub fn cancelled_answer(kind: PromptKind) -> Option<String> {
    (kind == PromptKind::YesNo).then(|| "no".to_owned())
}

/// A hint below the question, e.g. that GitHub wants a token.
pub fn hint(prompt: &CredentialPrompt) -> Option<&'static str> {
    if prompt.is_http_password() {
        Some(
            "GitHub, GitLab und viele andere Dienste erwarten hier ein Access Token statt des Passworts.",
        )
    } else if prompt.kind == PromptKind::YesNo {
        Some(
            "Der Host ist noch nicht bekannt. Mit „Ja“ wird sein Schlüssel in known_hosts gespeichert.",
        )
    } else {
        None
    }
}
