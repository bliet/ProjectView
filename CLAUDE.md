# CLAUDE.md

Guidance for Claude (and humans) working on this repository.

## Project

projectView is a desktop app written in Rust with Dioxus 0.7 (desktop). It lists every subfolder of a root folder as a project (left; pinned projects first, reordered by dragging), creates new projects there (clone, new Git repository or empty folder), shows the selected project's Markdown files rendered in tabs (right; README first, then CLAUDE.md, then the rest by name) and offers actions per project: configurable external tools ("In Visual Studio Code öffnen", "In MyGitTool öffnen" …) and "Im Dateimanager öffnen". The list shows the current branch and whether tracked files have changes; a Git status line above the tabs shows branch, upstream (ahead/behind), changes by kind, stashes and the last commit of the selected project. Targets: Arch Linux and Windows 11. The feature scope and its status live in [ROADMAP.md](ROADMAP.md).

UI texts are German. Code, comments, commit messages and docs are English.

## Architecture: Clean Architecture

Dependencies point **inward only**:

```
app (binary "projectview", composition root)
 ├── ui            (Dioxus, pulldown-cmark, ammonia, rfd)  ─┐
 ├── infra-fs      (std::fs)                                ─┤
 ├── infra-git     (git2)                                   ─┼──> application ──> domain
 ├── infra-process (std::process, which, open)              ─┤
 └── infra-config  (settings.json, directories)             ─┘
```

| Crate | Responsibility | May depend on |
|---|---|---|
| `crates/domain` | Pure types and rules: `Project`, `GitStatus`/`Head`, `GitDetails` (`Upstream`, `ChangeCounts`, `CommitSummary`), pins (`arrange_pinned`, `toggle_pin`, `move_pin`; pins are project paths), `Document`/`DocumentFormat`, `select_documents` (which top-level files become tabs, in which order), `Tool` (+ `command_for` with the `{path}`/`{name}` placeholders), `LaunchCommand`, `Settings`, `split_args`/`join_args`, `matches_filter`, `NewProject` (+ `name`), `ProjectName` (folder names valid on Linux and Windows, not hidden), `name_from_clone_url` (like `git clone`), `CredentialPrompt`/`PromptKind` (what Git or SSH asks while cloning) | `std`, `thiserror`. **No I/O.** |
| `crates/application` | Use cases (`ListProjects`, `LoadDocuments`, `LoadGitStatus`, `LaunchTool`, `ManageSettings`, `CreateProject`, `default_tools`) and the **port traits** (`ProjectScanner`, `ProjectFiles`, `GitStatusReader`, `SettingsStore`, `SystemLauncher`, `ProjectFolders`, `GitRepositories`, `RepositoryCloner`, `CredentialPrompter`), `PortError` | `domain` |
| `crates/infra-fs` | `FsProjectScanner`, `FsProjectFiles` (lists the project's top-level files and reads files, never outside the project folder), `FsProjectFolders` (creates a project folder, never over an existing one) | `application`, `domain` |
| `crates/infra-git` | `Git2StatusReader`: `status` for the list (branch / detached / unborn head, dirty = tracked changes; untracked files don't count) and `details` for the selected project (upstream ahead/behind, change counts with rename detection like `git status`, last commit, stashes). Uses `Repository::open`, never `discover`. `Git2Repositories`: `git init` for new projects | `application`, `domain`, `git2` |
| `crates/infra-process` | `ProcessLauncher`: resolves programs with `which` (PATHEXT on Windows, so `code` → `code.cmd`), starts them detached in the project folder, hides the console window on Windows; opens files/folders with `open`. `GitCloner`: runs `git clone` and waits for it; `run_askpass` + the askpass bridge pass Git's and SSH's credential questions to the app | `application`, `domain`, `which`, `open`, `getrandom` |
| `crates/infra-config` | `JsonSettingsStore` (`settings.json` in the user config dir: root folder, tools, pinned project paths), `config_dir()` | `application`, `domain`, `serde`, `directories` |
| `crates/ui` | Dioxus components (`src/components`) and Dioxus-free view logic (`src/view`: app state, project list, Git status line texts, document tabs, settings draft, new project draft, `ChannelPrompter` (credential questions from the clone thread to the dialog), Markdown rendering and sanitizing, README asset URLs) | `application`, `domain`, `dioxus` |
| `crates/app` | `main`: CLI (`projectview [ROOT]`), builds the adapters, injects them into the use cases, launches the UI | everything |

Hard rules:
- **No `git2` types outside `infra-git`. No Dioxus types outside `ui`'s `components` and `launch`.**
- Port traits are **synchronous**. The UI runs use cases via `tokio::task::spawn_blocking` (`components::blocking`).
- Document HTML is always sanitized with `ammonia` before it reaches the web view. Relative images are served by the `readme-file` asset handler through `LoadDocuments::file`, which refuses paths outside the project folder.
- The list must appear before the Git states are known: they load afterwards, a few at a time, and results of an older load are dropped (`ProjectList::generation`).
- The root folder from the command line is a session override; it is never written to the settings.
- Repositories are cloned with the `git` command line (`GitCloner`), not git2: it is built without HTTPS/SSH, and the CLI brings the user's SSH agent, credential helpers and proxies. New repositories are created with git2.
- Credentials while cloning: what Git's credential helpers and the SSH agent don't provide, Git and SSH ask through `GIT_ASKPASS`/`SSH_ASKPASS` (with `SSH_ASKPASS_REQUIRE=force`). The askpass program is projectview itself: `main` calls `infra_process::run_askpass()` first, which, when `PROJECTVIEW_ASKPASS_ADDR` is set, sends the question over a loopback TCP connection (guarded by a random token) to the app and prints the answer. The app asks the user through the `CredentialPrompter` port. `GIT_TERMINAL_PROMPT=0` and a null stdin keep Git from ever waiting on a terminal. Answers are never logged or stored.
- Creating a project never touches an existing file or folder (`CreateProject` checks, `ProjectFolders::create` uses `create_dir`).
- Pinned projects are reordered with mouse events (mousedown / mouseenter / mouseup), not HTML5 drag and drop, which the web views on Linux and Windows handle unreliably. The order is saved when the drag ends.

## Commands

```sh
cargo build                                  # build all crates
cargo run -p app -- ~/git                    # run the app (binary: projectview)
cargo test --workspace                       # all tests
cargo fmt --all --check                      # formatting (CI enforced)
cargo clippy --workspace --all-targets -- -D warnings   # lints (CI enforced)
scripts/package.sh                           # release package for this platform into dist/
scripts/package-arch.sh                      # pacman package (.pkg.tar.zst) into dist/, on Arch
```

CI (`.github/workflows/ci.yml`) runs fmt on Linux and clippy and the tests on Linux and Windows for every push to `main` and every pull request.

Pushing a `v*` tag runs `.github/workflows/release.yml`: it checks that the tag matches the version in `Cargo.toml`, runs fmt, clippy and the tests, builds the Linux tarball, the Windows zip and the Arch package, and publishes them as a GitHub release with generated notes. The packages are named after the version in `Cargo.toml`, so bump it (and commit the updated `Cargo.lock`) before tagging. Versions with `-alpha` or `-beta` are published as pre-releases.

```sh
# bump version in Cargo.toml, then:
cargo build && git commit -am "Release v0.2.0" && git tag v0.2.0 && git push origin main v0.2.0
```

Run fmt, clippy and the tests before you consider a change done.

## Testing

**Source and tests live in separate places.** `crates/<crate>/src/` holds production code only; every test goes in `crates/<crate>/tests/`. No `#[cfg(test)] mod tests` blocks, no test-only visibility: tests use the public API.

- **domain / application:** unit tests, TDD style; use cases are tested against hand-written fakes in `tests/common/`.
- **infra-\*:** integration tests against temporary folders and repositories (`tempfile`, `git2`).
- **ui:** logic lives in `ui::view` and is unit-tested there; components stay thin.

## Conventions

- Rust edition 2024, latest stable toolchain.
- Errors: `thiserror` enums or `PortError` in domain, application and infra. `anyhow` only in `app`. No `unwrap()`/`expect()` outside tests unless an invariant makes failure impossible; document it.
- Dependency versions are declared once in `[workspace.dependencies]`.
