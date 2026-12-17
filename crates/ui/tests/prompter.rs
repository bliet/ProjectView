use application::CredentialPrompter;
use domain::{CredentialPrompt, PromptKind};
use ui::view::prompter::{
    ChannelPrompter, button_labels, cancelled_answer, confirmed_answer, hint,
};

fn password() -> CredentialPrompt {
    CredentialPrompt::new("Password for 'https://me@github.com': ", None)
}

#[test]
fn ask_waits_for_the_answer_of_the_ui() {
    let (prompter, mut requests) = ChannelPrompter::new();
    let ui = std::thread::spawn(move || {
        let request = requests.blocking_recv().unwrap();
        assert_eq!(request.prompt, password());
        request.answer(Some("token".into()));
    });
    assert_eq!(prompter.ask(&password()).as_deref(), Some("token"));
    ui.join().unwrap();
}

#[test]
fn a_dropped_request_or_receiver_cancels() {
    let (prompter, mut requests) = ChannelPrompter::new();
    let ui = std::thread::spawn(move || drop(requests.blocking_recv().unwrap()));
    assert_eq!(prompter.ask(&password()), None);
    ui.join().unwrap();

    let (prompter, requests) = ChannelPrompter::new();
    drop(requests);
    assert_eq!(prompter.ask(&password()), None);
}

#[test]
fn a_host_key_is_answered_with_yes_or_no() {
    assert_eq!(button_labels(PromptKind::YesNo), ("Nein", "Ja"));
    assert_eq!(confirmed_answer(PromptKind::YesNo, ""), "yes");
    assert_eq!(cancelled_answer(PromptKind::YesNo).as_deref(), Some("no"));
}

#[test]
fn text_and_secrets_answer_the_input_or_cancel() {
    assert_eq!(button_labels(PromptKind::Secret), ("Abbrechen", "OK"));
    assert_eq!(confirmed_answer(PromptKind::Secret, "pw"), "pw");
    assert_eq!(confirmed_answer(PromptKind::Text, "me"), "me");
    assert_eq!(confirmed_answer(PromptKind::Confirm, "x"), "");
    assert_eq!(cancelled_answer(PromptKind::Secret), None);
    assert_eq!(cancelled_answer(PromptKind::Confirm), None);
}

#[test]
fn http_passwords_mention_access_tokens() {
    assert!(hint(&password()).unwrap().contains("Access Token"));
    let user = CredentialPrompt::new("Username for 'https://github.com': ", None);
    assert_eq!(hint(&user), None);
}
