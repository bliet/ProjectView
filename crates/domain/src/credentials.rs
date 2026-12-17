/// What kind of answer a credential prompt of Git or SSH expects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptKind {
    /// Visible text, e.g. a user name.
    Text,
    /// Hidden text: a password, token or key passphrase.
    Secret,
    /// `yes` or `no`, e.g. whether to trust an unknown SSH host key.
    YesNo,
    /// Only OK or cancel, e.g. a confirmation the SSH agent asks for.
    Confirm,
}

/// A question Git or SSH asks while cloning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CredentialPrompt {
    /// The question as Git or SSH words it, e.g. "Username for
    /// 'https://github.com': ". May span several lines.
    pub text: String,
    pub kind: PromptKind,
}

impl CredentialPrompt {
    /// Classifies a prompt. `ssh_hint` is the `SSH_ASKPASS_PROMPT` value SSH
    /// passes along. Anything not recognized as harmless to show is asked
    /// for hidden.
    pub fn new(text: impl Into<String>, ssh_hint: Option<&str>) -> Self {
        let text = text.into();
        let kind = if ssh_hint == Some("confirm") {
            PromptKind::Confirm
        } else if text.contains("(yes/no") {
            PromptKind::YesNo
        } else if text.trim_start().to_lowercase().starts_with("username") {
            PromptKind::Text
        } else {
            PromptKind::Secret
        };
        Self { text, kind }
    }

    /// The prompt without the trailing colon and whitespace Git adds.
    pub fn label(&self) -> &str {
        self.text.trim_end().trim_end_matches(':').trim_end()
    }

    /// Whether Git asks for the password of an HTTP(S) remote, where many
    /// hosts (GitHub, GitLab …) want an access token instead.
    pub fn is_http_password(&self) -> bool {
        self.kind == PromptKind::Secret && self.text.trim_start().starts_with("Password for 'http")
    }
}
