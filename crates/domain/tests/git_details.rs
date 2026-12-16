use domain::{ChangeCounts, Upstream};

#[test]
fn no_changes_is_clean() {
    assert!(ChangeCounts::default().is_clean());
    let untracked = ChangeCounts {
        untracked: 1,
        ..ChangeCounts::default()
    };
    assert!(!untracked.is_clean());
}

#[test]
fn upstream_in_sync_without_divergence() {
    let upstream = |ahead, behind| Upstream {
        name: "origin/main".into(),
        ahead,
        behind,
    };
    assert!(upstream(0, 0).in_sync());
    assert!(!upstream(1, 0).in_sync());
    assert!(!upstream(0, 2).in_sync());
}
