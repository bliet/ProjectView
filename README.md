# projectView

A desktop overview of all your Git projects, written in Rust with Dioxus.

> [!WARNING]
> **This tool is developed by AI.** The code, tests and documentation are written by [Claude Code](https://claude.com/claude-code).

Point it at a folder (e.g. `~/git`): every subfolder is a project.

- **Left:** all projects with their current branch and a dot (●) when tracked files have uncommitted changes. A filter field narrows the list. Pin a project with the pin button (shown on hover) to keep it at the top; drag pinned projects to change their order. Pins and their order are saved. The **+** below the list creates a project in the root folder: clone a Git repository (the folder is named after it), start a new Git repository or create an empty folder.
- **Right:** every Markdown file in the project folder (`README.md`, `CLAUDE.md`, `ROADMAP.md` …) as a tab, rendered like on GitHub (tables, task lists, alerts, images from the repository), and the actions for the project. The README comes first, then `CLAUDE.md`, then the rest by name; the tab you pick stays open while you move through projects that have the same file.
- **Git status line** above the documents: branch, upstream with commits ahead (↑) and behind (↓), staged / changed / new files and conflicts, stashes, and the last commit (author in the tooltip).
- **Actions:** one button per configured tool, e.g. "In Visual Studio Code öffnen" or "In MyGitTool öffnen", plus "Im Dateimanager öffnen".
- **Einstellungen:** the root folder and the tools (name, program, arguments).

The interface is in German.

## Usage

```sh
projectview            # uses the root folder from the settings (asks on first start)
projectview ~/git      # uses ~/git for this session
```

| Key | Action |
|---|---|
| `↑` / `↓` | Select the previous / next project |
| `Strg+F` | Focus the filter |
| `Esc` | Clear the filter, or leave the settings |
| `F5` | Reload the project list |

### Tools

A tool is a program that gets the project as argument. In the arguments, `{path}` is replaced by the project's full path and `{name}` by its folder name; a tool without arguments gets the path. Put arguments with spaces in quotes. The program starts in the project folder. It is looked up in `PATH` (on Windows `code` finds `code.cmd`), or give its full path.

Examples:

| Name | Program | Arguments |
|---|---|---|
| In Visual Studio Code öffnen | `code` | `{path}` |
| In MyGitTool öffnen | `mygittool` | `{path}` |
| Terminal hier öffnen (KDE) | `konsole` | `--workdir {path}` |
| Terminal hier öffnen (Windows) | `wt` | `-d {path}` |

Settings are stored in `~/.config/projectview/settings.json` (Linux) or `%APPDATA%\projectView\config\settings.json` (Windows).

## Download

Each tagged version is published as a [GitHub release](https://github.com/bliet/ProjectView/releases) with a Linux tarball, a Windows zip and an Arch Linux package (`sudo pacman -U projectview-*.pkg.tar.zst`).

## Building

Requires the latest stable Rust.

- **Arch Linux:** `sudo pacman -S --needed webkit2gtk-4.1 gtk3 xdotool`
- **Windows 11:** WebView2 is part of the system; nothing else is needed.

Cloning runs the `git` command line, so your SSH keys, credential helpers and proxy settings apply. What they don't provide (user name, password or access token, key passphrase, an unknown host key) projectView asks for in a dialog. It needs Git in `PATH` (on Windows [Git for Windows](https://gitforwindows.org/)); everything else works without it.

```sh
cargo run -p app -- ~/git
scripts/package-arch.sh   # Arch package into dist/, install with sudo pacman -U dist/projectview-*.pkg.tar.zst
scripts/package.sh        # tar.gz (Linux) or zip (Windows, from Git Bash) into dist/
```

See [CLAUDE.md](CLAUDE.md) for the architecture.

## License

MIT, see [LICENSE](LICENSE).
