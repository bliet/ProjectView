use domain::{ChangeCounts, CommitSummary, GitDetails, Head, Upstream};
use ui::view::git_line::{GitLine, relative_time};

const NOW: i64 = 1_800_000_000;

fn details() -> GitDetails {
    GitDetails {
        head: Head::Branch("main".into()),
        upstream: Some(Upstream {
            name: "origin/main".into(),
            ahead: 0,
            behind: 0,
        }),
        changes: ChangeCounts::default(),
        last_commit: Some(CommitSummary {
            short_id: "abc1234".into(),
            summary: "Fix it".into(),
            author: "Ada".into(),
            time: NOW - 2 * 3600,
        }),
        stashes: 0,
    }
}

fn chip_texts(line: &GitLine) -> Vec<&str> {
    line.changes.iter().map(|c| c.text.as_str()).collect()
}

#[test]
fn a_clean_branch_in_sync() {
    let line = GitLine::new(&details(), NOW);
    assert_eq!(line.head, "main");
    assert_eq!(line.upstream.as_deref(), Some("origin/main"));
    assert_eq!(line.sync, "aktuell");
    assert!(!line.diverged);
    assert_eq!(chip_texts(&line), ["✓ sauber"]);
    assert_eq!(line.stashes, None);
    let commit = line.commit.unwrap();
    assert_eq!(commit.short_id, "abc1234");
    assert_eq!(commit.summary, "Fix it");
    assert_eq!(commit.when, "vor 2 Stunden");
    assert_eq!(commit.title, "Fix it\nAda, vor 2 Stunden");
}

#[test]
fn divergence_and_changes() {
    let mut d = details();
    d.upstream = Some(Upstream {
        name: "origin/main".into(),
        ahead: 2,
        behind: 1,
    });
    d.changes = ChangeCounts {
        staged: 1,
        modified: 3,
        untracked: 0,
        conflicted: 1,
    };
    d.stashes = 2;
    let line = GitLine::new(&d, NOW);
    assert_eq!(line.sync, "↑2 ↓1");
    assert!(line.diverged);
    assert_eq!(
        chip_texts(&line),
        ["1 Konflikt", "1 gestaged", "3 geändert"]
    );
    assert_eq!(line.stashes.as_deref(), Some("2 Stashes"));
}

#[test]
fn only_behind() {
    let mut d = details();
    d.upstream.as_mut().unwrap().behind = 4;
    assert_eq!(GitLine::new(&d, NOW).sync, "↓4");
}

#[test]
fn without_upstream_or_detached() {
    let mut d = details();
    d.upstream = None;
    assert_eq!(GitLine::new(&d, NOW).sync, "kein Upstream");
    d.head = Head::Detached("abc1234".into());
    let line = GitLine::new(&d, NOW);
    assert_eq!(line.head, "@abc1234");
    assert_eq!(line.sync, "detached");
}

#[test]
fn relative_times_in_german() {
    assert_eq!(relative_time(NOW - 30, NOW), "gerade eben");
    assert_eq!(relative_time(NOW + 500, NOW), "gerade eben");
    assert_eq!(relative_time(NOW - 60, NOW), "vor 1 Minute");
    assert_eq!(relative_time(NOW - 5 * 60, NOW), "vor 5 Minuten");
    assert_eq!(relative_time(NOW - 3600, NOW), "vor 1 Stunde");
    assert_eq!(relative_time(NOW - 86_400, NOW), "vor 1 Tag");
    assert_eq!(relative_time(NOW - 3 * 86_400, NOW), "vor 3 Tagen");
    assert_eq!(relative_time(NOW - 65 * 86_400, NOW), "vor 2 Monaten");
    assert_eq!(relative_time(NOW - 400 * 86_400, NOW), "vor 1 Jahr");
    assert_eq!(relative_time(NOW - 800 * 86_400, NOW), "vor 2 Jahren");
}
