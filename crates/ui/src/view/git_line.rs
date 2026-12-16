//! The Git status line of the selected project, as texts to show.

use domain::{GitDetails, Head};

/// One part of the change summary, e.g. "3 geändert".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chip {
    /// CSS class for the colour: `conflicted`, `staged`, `modified`,
    /// `untracked` or `clean`.
    pub class: &'static str,
    pub text: String,
}

/// The newest commit, ready to render.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitLine {
    pub short_id: String,
    pub summary: String,
    /// e.g. "vor 2 Stunden".
    pub when: String,
    /// Summary, author and time, for the tooltip.
    pub title: String,
}

/// The status line, ready to render.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitLine {
    /// Branch name, `@<id>` for a detached head.
    pub head: String,
    pub head_title: String,
    /// e.g. `origin/main`; `None` when nothing is tracked.
    pub upstream: Option<String>,
    /// e.g. "↑2 ↓1", "aktuell" or "kein Upstream".
    pub sync: String,
    /// Whether `sync` reports a divergence worth highlighting.
    pub diverged: bool,
    pub changes: Vec<Chip>,
    pub commit: Option<CommitLine>,
    /// e.g. "2 Stashes"; `None` without stashes.
    pub stashes: Option<String>,
}

impl GitLine {
    /// `now` is the current time in seconds since the Unix epoch.
    pub fn new(details: &GitDetails, now: i64) -> Self {
        let (head, head_title) = match &details.head {
            Head::Branch(name) => (name.clone(), format!("Branch {name}")),
            Head::Detached(id) => (format!("@{id}"), format!("Detached HEAD bei {id}")),
            Head::Unborn(name) => (name.clone(), format!("Branch {name} ohne Commits")),
        };
        let (upstream, sync, diverged) = match (&details.upstream, &details.head) {
            (Some(up), _) if up.in_sync() => (Some(up.name.clone()), "aktuell".to_owned(), false),
            (Some(up), _) => {
                let mut parts = Vec::new();
                if up.ahead > 0 {
                    parts.push(format!("↑{}", up.ahead));
                }
                if up.behind > 0 {
                    parts.push(format!("↓{}", up.behind));
                }
                (Some(up.name.clone()), parts.join(" "), true)
            }
            (None, Head::Detached(_)) => (None, "detached".to_owned(), false),
            (None, _) => (None, "kein Upstream".to_owned(), false),
        };
        let commit = details.last_commit.as_ref().map(|c| {
            let when = relative_time(c.time, now);
            CommitLine {
                short_id: c.short_id.clone(),
                summary: c.summary.clone(),
                title: format!("{}\n{}, {when}", c.summary, c.author),
                when,
            }
        });
        let stashes = match details.stashes {
            0 => None,
            1 => Some("1 Stash".to_owned()),
            n => Some(format!("{n} Stashes")),
        };
        Self {
            head,
            head_title,
            upstream,
            sync,
            diverged,
            changes: change_chips(details),
            commit,
            stashes,
        }
    }
}

fn change_chips(details: &GitDetails) -> Vec<Chip> {
    let c = details.changes;
    if c.is_clean() {
        return vec![Chip {
            class: "clean",
            text: "✓ sauber".to_owned(),
        }];
    }
    let conflicts = if c.conflicted == 1 {
        "1 Konflikt".to_owned()
    } else {
        format!("{} Konflikte", c.conflicted)
    };
    [
        (c.conflicted, "conflicted", conflicts),
        (c.staged, "staged", format!("{} gestaged", c.staged)),
        (c.modified, "modified", format!("{} geändert", c.modified)),
        (c.untracked, "untracked", format!("{} neu", c.untracked)),
    ]
    .into_iter()
    .filter(|(count, _, _)| *count > 0)
    .map(|(_, class, text)| Chip { class, text })
    .collect()
}

/// How long ago `time` was, in German, e.g. "vor 3 Tagen". Times in the
/// future (a skewed clock) count as "gerade eben".
pub fn relative_time(time: i64, now: i64) -> String {
    const MINUTE: i64 = 60;
    const HOUR: i64 = 60 * MINUTE;
    const DAY: i64 = 24 * HOUR;
    const MONTH: i64 = 30 * DAY;
    const YEAR: i64 = 365 * DAY;
    let ago = now.saturating_sub(time);
    let (n, one, many) = if ago < MINUTE {
        return "gerade eben".to_owned();
    } else if ago < HOUR {
        (ago / MINUTE, "Minute", "Minuten")
    } else if ago < DAY {
        (ago / HOUR, "Stunde", "Stunden")
    } else if ago < MONTH {
        (ago / DAY, "Tag", "Tagen")
    } else if ago < YEAR {
        (ago / MONTH, "Monat", "Monaten")
    } else {
        (ago / YEAR, "Jahr", "Jahren")
    };
    format!("vor {n} {}", if n == 1 { one } else { many })
}
