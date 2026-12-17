//! Questions while cloning, end to end: a local HTTP server demands a user
//! name and password, Git asks for them through the askpass program, and
//! that program hands them to the prompter. The askpass program is this
//! test binary itself, see `main`.

use application::{CloneError, CredentialPrompter, RepositoryCloner};
use domain::{CredentialPrompt, PromptKind};
use infra_process::{GitCloner, run_askpass};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::ExitCode;
use std::sync::{Arc, Mutex};

fn main() -> ExitCode {
    // Started by Git as the askpass program.
    if let Some(code) = run_askpass() {
        return code;
    }
    let config = tempfile::NamedTempFile::new().unwrap();
    isolate_git(config.path());
    asks_for_user_name_and_password();
    a_cancelled_question_fails_the_clone();
    println!("askpass: 2 tests passed");
    ExitCode::SUCCESS
}

/// Keeps the user's and the system's Git configuration (credential
/// helpers, proxies) out of the test.
fn isolate_git(empty_config: &Path) {
    // SAFETY: nothing else runs yet; the test is single-threaded here.
    unsafe {
        std::env::set_var("GIT_CONFIG_GLOBAL", empty_config);
        std::env::set_var("GIT_CONFIG_NOSYSTEM", "1");
        for proxy in [
            "http_proxy",
            "https_proxy",
            "HTTP_PROXY",
            "HTTPS_PROXY",
            "ALL_PROXY",
            "all_proxy",
        ] {
            std::env::remove_var(proxy);
        }
    }
}

/// Answers user names with "user" and secrets with "secret", or cancels.
struct Answering {
    cancel: bool,
    asked: Mutex<Vec<CredentialPrompt>>,
}

impl Answering {
    fn new(cancel: bool) -> Self {
        Self {
            cancel,
            asked: Mutex::new(Vec::new()),
        }
    }
}

impl CredentialPrompter for Answering {
    fn ask(&self, prompt: &CredentialPrompt) -> Option<String> {
        self.asked.lock().unwrap().push(prompt.clone());
        if self.cancel {
            return None;
        }
        Some(match prompt.kind {
            PromptKind::Text => "user".to_owned(),
            _ => "secret".to_owned(),
        })
    }
}

/// An HTTP server that answers 401 without credentials and 403 with them,
/// and records the `Authorization` headers it got.
fn start_server() -> (String, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let url = format!("http://{}/repo.git", listener.local_addr().unwrap());
    let seen = Arc::new(Mutex::new(Vec::new()));
    let record = seen.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            respond(stream, &record);
        }
    });
    (url, seen)
}

fn respond(mut stream: TcpStream, seen: &Mutex<Vec<String>>) {
    let mut request = Vec::new();
    let mut buf = [0u8; 4096];
    while !request.windows(4).any(|w| w == b"\r\n\r\n") {
        match stream.read(&mut buf) {
            Ok(0) | Err(_) => return,
            Ok(n) => request.extend_from_slice(&buf[..n]),
        }
    }
    let request = String::from_utf8_lossy(&request);
    let auth = request.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        name.eq_ignore_ascii_case("authorization")
            .then(|| value.trim().to_owned())
    });
    let response = match auth {
        Some(auth) => {
            seen.lock().unwrap().push(auth);
            "HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        }
        None => {
            "HTTP/1.1 401 Unauthorized\r\nWWW-Authenticate: Basic realm=\"test\"\r\n\
             Content-Length: 0\r\nConnection: close\r\n\r\n"
        }
    };
    let _ = stream.write_all(response.as_bytes());
}

fn cloner() -> GitCloner {
    GitCloner::new(Some(std::env::current_exe().unwrap()))
}

fn asks_for_user_name_and_password() {
    let (url, seen) = start_server();
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("repo");
    let prompter = Answering::new(false);
    let result = cloner().clone_repository(&url, &target, &prompter);
    assert!(matches!(result, Err(CloneError::Failed(_))), "{result:?}");
    let asked = prompter.asked.lock().unwrap();
    let kinds: Vec<_> = asked.iter().map(|p| p.kind).collect();
    assert_eq!(kinds, [PromptKind::Text, PromptKind::Secret], "{asked:?}");
    assert!(asked[0].text.starts_with("Username for 'http://127.0.0.1:"));
    assert!(asked[1].is_http_password());
    // Base64 of "user:secret".
    assert_eq!(*seen.lock().unwrap(), ["Basic dXNlcjpzZWNyZXQ="]);
    assert!(!target.exists());
}

fn a_cancelled_question_fails_the_clone() {
    let (url, seen) = start_server();
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("repo");
    let prompter = Answering::new(true);
    let result = cloner().clone_repository(&url, &target, &prompter);
    assert!(matches!(result, Err(CloneError::Failed(_))), "{result:?}");
    assert_eq!(prompter.asked.lock().unwrap().len(), 1);
    assert!(seen.lock().unwrap().is_empty());
    assert!(!target.exists());
}
