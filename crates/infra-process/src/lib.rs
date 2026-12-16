//! Adapter that starts external programs.

use application::{LaunchError, SystemLauncher};
use domain::LaunchCommand;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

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
