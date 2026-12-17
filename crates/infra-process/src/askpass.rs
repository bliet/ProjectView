//! Lets Git and SSH ask the user for credentials while cloning.
//!
//! Git and SSH run an "askpass" program with the question as argument and
//! read the answer from its standard output. That program is projectView
//! itself: started with [`ADDR_VAR`] set, it is a short-lived helper
//! ([`run_askpass`]) that hands the question to the running app over a
//! local TCP connection and prints the answer. The app answers on a
//! [`Bridge`] it opened for the clone. A random token keeps other local
//! processes from asking questions through it.

use application::CredentialPrompter;
use domain::CredentialPrompt;
use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::process::{Command, ExitCode};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// Where the helper finds the bridge, e.g. `127.0.0.1:41234`.
const ADDR_VAR: &str = "PROJECTVIEW_ASKPASS_ADDR";
/// The secret the helper must send first.
const TOKEN_VAR: &str = "PROJECTVIEW_ASKPASS_TOKEN";
/// How long the bridge waits for the helper to send its question.
const READ_TIMEOUT: Duration = Duration::from_secs(10);
/// How often the bridge looks whether the clone is done.
const POLL_INTERVAL: Duration = Duration::from_millis(50);
/// Upper bound for a question, which is a line or a few.
const MAX_REQUEST: u64 = 64 * 1024;

/// Runs the askpass helper if this process was started as one, and returns
/// its exit code; `None` in a normal start. Call it first in `main`.
pub fn run_askpass() -> Option<ExitCode> {
    let addr = std::env::var(ADDR_VAR).ok()?;
    let hint = std::env::var("SSH_ASKPASS_PROMPT").unwrap_or_default();
    // SSH only shows a notice (e.g. "touch your security key") and ends
    // the helper itself; there is nothing to answer.
    if hint == "none" {
        return Some(ExitCode::SUCCESS);
    }
    let token = std::env::var(TOKEN_VAR).unwrap_or_default();
    let question = std::env::args_os()
        .nth(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .unwrap_or_default();
    Some(match ask_app(&addr, &token, &hint, &question) {
        Ok(Some(answer)) => {
            println!("{answer}");
            ExitCode::SUCCESS
        }
        Ok(None) => ExitCode::FAILURE,
        Err(err) => {
            eprintln!("projectview: Frage an die App fehlgeschlagen: {err}");
            ExitCode::FAILURE
        }
    })
}

/// Sends the question to the app and waits for the answer. `None` if the
/// user cancelled.
fn ask_app(addr: &str, token: &str, hint: &str, question: &str) -> io::Result<Option<String>> {
    let mut stream = TcpStream::connect(addr)?;
    stream.write_all(format!("{token}\n{hint}\n{question}").as_bytes())?;
    stream.shutdown(Shutdown::Write)?;
    let mut reply = String::new();
    stream.read_to_string(&mut reply)?;
    Ok(reply.strip_prefix("ok\n").map(str::to_owned))
}

/// The app's end: answers the questions of the helpers of one clone.
pub(crate) struct Bridge {
    listener: TcpListener,
    addr: String,
    token: String,
}

impl Bridge {
    /// Listens on a free port of the loopback interface.
    pub(crate) fn bind() -> io::Result<Self> {
        let listener = TcpListener::bind(("127.0.0.1", 0))?;
        // Accepting must not block, so `serve` notices the end of the clone.
        listener.set_nonblocking(true)?;
        let addr = listener.local_addr()?.to_string();
        let mut bytes = [0u8; 16];
        getrandom::fill(&mut bytes).map_err(|err| io::Error::other(err.to_string()))?;
        let token = bytes.iter().map(|b| format!("{b:02x}")).collect();
        Ok(Self {
            listener,
            addr,
            token,
        })
    }

    /// Makes Git and SSH started by `command` ask through `askpass`, the
    /// path of this program, and the helper find this bridge.
    pub(crate) fn configure(&self, command: &mut Command, askpass: &std::path::Path) {
        command
            .env("GIT_ASKPASS", askpass)
            .env("SSH_ASKPASS", askpass)
            // Also when a terminal is there, and without DISPLAY
            // (OpenSSH 8.4 and later).
            .env("SSH_ASKPASS_REQUIRE", "force")
            .env(ADDR_VAR, &self.addr)
            .env(TOKEN_VAR, &self.token);
    }

    /// Answers questions, one at a time, until `done` is set.
    pub(crate) fn serve(&self, prompter: &dyn CredentialPrompter, done: &AtomicBool) {
        while !done.load(Ordering::Acquire) {
            match self.listener.accept() {
                // A helper that breaks off has failed already; Git reports it.
                Ok((stream, _)) => drop(self.answer(stream, prompter)),
                Err(_) => std::thread::sleep(POLL_INTERVAL),
            }
        }
    }

    fn answer(&self, mut stream: TcpStream, prompter: &dyn CredentialPrompter) -> io::Result<()> {
        // On Windows an accepted socket inherits the listener's mode.
        stream.set_nonblocking(false)?;
        stream.set_read_timeout(Some(READ_TIMEOUT))?;
        let mut request = Vec::new();
        (&mut stream).take(MAX_REQUEST).read_to_end(&mut request)?;
        let request = String::from_utf8_lossy(&request);
        let mut parts = request.splitn(3, '\n');
        let (Some(token), Some(hint), Some(question)) = (parts.next(), parts.next(), parts.next())
        else {
            return Ok(());
        };
        if token != self.token {
            return Ok(());
        }
        let hint = (!hint.is_empty()).then_some(hint);
        let prompt = CredentialPrompt::new(question, hint);
        let reply = match prompter.ask(&prompt) {
            // Git and SSH read a single line.
            Some(answer) => format!("ok\n{}", answer.lines().next().unwrap_or_default()),
            None => "cancel".to_owned(),
        };
        stream.write_all(reply.as_bytes())
    }
}
