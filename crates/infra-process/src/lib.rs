//! Adapters that start external programs: tools and `git clone`.

mod askpass;

pub use askpass::run_askpass;

use application::{CloneError, CredentialPrompter, LaunchError, RepositoryCloner, SystemLauncher};
use askpass::Bridge;
use domain::LaunchCommand;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};

/// Starts programs as independent processes, without waiting for them.
#[derive(Debug, Clone, Copy, Default)]
pub struct ProcessLauncher;

impl SystemLauncher for ProcessLauncher {
    fn launch(&self, command: &LaunchCommand) -> Result<(), LaunchError> {
        let program = resolve(&command.program, &command.working_dir)?;
        let mut process = Command::new(&program);
        process
            .args(&command.args)
            .current_dir(&command.working_dir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        hide_console_window(&mut process);
        let mut child = process.spawn().map_err(|source| LaunchError::Failed {
            program: command.program.clone(),
            source,
        })?;
        // Wait in the background, so the finished process does not linger
        // as a zombie on Unix. The result does not matter: the program runs
        // on its own.
        std::thread::spawn(move || {
            let _ = child.wait();
        });
        Ok(())
    }

    fn open_default(&self, path: &Path) -> Result<(), LaunchError> {
        open::that_detached(path).map_err(|source| LaunchError::Failed {
            program: path.display().to_string(),
            source,
        })
    }
}

/// Clones with the `git` command line, so the user's Git configuration
/// applies: SSH agent, credential helpers, proxies. What these do not
/// provide, Git and SSH ask through the askpass program, which hands the
/// question to the [`CredentialPrompter`].
#[derive(Debug, Clone, Default)]
pub struct GitCloner {
    askpass: Option<PathBuf>,
}

impl GitCloner {
    /// `askpass` is this program, which [`run_askpass`] turns into the
    /// askpass helper. Without it, a clone that needs credentials fails.
    pub fn new(askpass: Option<PathBuf>) -> Self {
        Self { askpass }
    }
}

impl RepositoryCloner for GitCloner {
    fn clone_repository(
        &self,
        url: &str,
        target: &Path,
        prompter: &dyn CredentialPrompter,
    ) -> Result<(), CloneError> {
        let git = which::which("git").map_err(|_| CloneError::GitNotFound)?;
        let mut process = Command::new(git);
        // `--quiet` leaves only warnings and errors on stderr; `--` keeps a
        // URL starting with `-` from being read as an option.
        process
            .args(["clone", "--quiet", "--"])
            .arg(url)
            .arg(target)
            // Git must never wait for a password typed in a terminal; it
            // asks through askpass instead. Credential helpers still work.
            .env("GIT_TERMINAL_PROMPT", "0")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        if let Some(parent) = target.parent() {
            process.current_dir(parent);
        }
        hide_console_window(&mut process);
        // Without a bridge Git cannot ask; a clone that needs credentials
        // then fails with Git's message.
        let bridge = self
            .askpass
            .as_ref()
            .and_then(|askpass| Bridge::bind().ok().map(|bridge| (bridge, askpass)));
        if let Some((bridge, askpass)) = &bridge {
            bridge.configure(&mut process, askpass);
        }
        let child = process.spawn().map_err(|err| {
            CloneError::Failed(format!("„git“ konnte nicht gestartet werden: {err}"))
        })?;
        let done = AtomicBool::new(false);
        let output = std::thread::scope(|scope| {
            if let Some((bridge, _)) = &bridge {
                scope.spawn(|| bridge.serve(prompter, &done));
            }
            let output = child.wait_with_output();
            done.store(true, Ordering::Release);
            output
        })
        .map_err(|err| CloneError::Failed(format!("Warten auf „git“ fehlgeschlagen: {err}")))?;
        if output.status.success() {
            return Ok(());
        }
        let message = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        Err(CloneError::Failed(if message.is_empty() {
            format!("git wurde mit {} beendet", output.status)
        } else {
            message
        }))
    }
}

/// The full path of `program`: looked up in `PATH` (with `PATHEXT` on
/// Windows, so `code` finds `code.cmd`), or relative to the working folder
/// if it contains a path separator.
fn resolve(program: &str, working_dir: &Path) -> Result<PathBuf, LaunchError> {
    which::which_in(program, std::env::var_os("PATH"), working_dir)
        .map_err(|_| LaunchError::NotFound(program.to_owned()))
}

/// Batch files such as `code.cmd` run in a console; without this flag a
/// console window flashes up on Windows.
#[cfg(windows)]
fn hide_console_window(process: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    process.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn hide_console_window(_process: &mut Command) {}
