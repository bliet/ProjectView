use domain::{CredentialPrompt, PromptKind};

#[test]
fn a_user_name_is_asked_for_visibly() {
    let prompt = CredentialPrompt::new("Username for 'https://github.com': ", None);
    assert_eq!(prompt.kind, PromptKind::Text);
    assert_eq!(prompt.label(), "Username for 'https://github.com'");
    assert!(!prompt.is_http_password());
}

#[test]
fn passwords_and_passphrases_are_hidden() {
    let password = CredentialPrompt::new("Password for 'https://me@github.com': ", None);
    assert_eq!(password.kind, PromptKind::Secret);
    assert!(password.is_http_password());
    let passphrase = CredentialPrompt::new(
        "Enter passphrase for key '/home/me/.ssh/id_ed25519': ",
        None,
    );
    assert_eq!(passphrase.kind, PromptKind::Secret);
    assert!(!passphrase.is_http_password());
    let unknown = CredentialPrompt::new("(me@host) Verification code: ", None);
    assert_eq!(unknown.kind, PromptKind::Secret);
}

#[test]
fn an_unknown_host_key_is_a_yes_no_question() {
    let prompt = CredentialPrompt::new(
        "The authenticity of host 'example.com' can't be established.\n\
         ED25519 key fingerprint is SHA256:abc.\n\
         Are you sure you want to continue connecting (yes/no/[fingerprint])? ",
        None,
    );
    assert_eq!(prompt.kind, PromptKind::YesNo);
}

#[test]
fn ssh_confirmations_only_need_ok() {
    let prompt = CredentialPrompt::new("Allow use of key id_ed25519?", Some("confirm"));
    assert_eq!(prompt.kind, PromptKind::Confirm);
}
