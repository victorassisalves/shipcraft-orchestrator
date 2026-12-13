//! Item 123: queue evidence survives the command's rename for one release.
use shipmaster_core::pending_log_facts;

fn log(name: &str, pr: u64) -> String {
    format!(
        "{name} queue: starting /bin/x run /r/p1 901 --worktree --queue=/q.toml\n{name}: pr #{pr} https://github.com/o/r/pull/{pr} at aaaaaaa\n{name}: waiting for your merge of PR #{pr} (shipcraft merge {pr}, or the button on https://github.com/o/r/pull/{pr}); {name} never merges\n"
    )
}

#[test]
fn a_log_written_under_shipmaster_gives_its_pr_and_merge_wait() {
    let current = log("shipmaster", 12);
    let facts = pending_log_facts(&current);
    assert_eq!(facts.pr(), Some((12, "https://github.com/o/r/pull/12")));
    assert!(facts.merge_wait());
    assert!(!pending_log_facts(&format!("{current}shipmaster: merged aaaaaaa\n")).merge_wait());
    let mixed = format!("{}{}", log("orq", 12), log("shipmaster", 13));
    let facts = pending_log_facts(&mixed);
    assert_eq!(facts.pr(), Some((13, "https://github.com/o/r/pull/13")));
    assert!(facts.merge_wait());
    assert!(
        !pending_log_facts(&format!(
            "{mixed}shipmaster queue: pid 41 ended with exit 1\n"
        ))
        .merge_wait()
    );
    // A new run with no PR must not inherit the older name's PR or merge wait.
    let empty = format!(
        "{}shipmaster queue: starting /bin/x run /r/p1 901 --worktree --queue=/q.toml\n",
        log("orq", 12)
    );
    let facts = pending_log_facts(&empty);
    assert_eq!(facts.pr(), None);
    assert!(!facts.merge_wait());
    let reverse = format!("{}{}", log("shipmaster", 13), log("orq", 12));
    let facts = pending_log_facts(&reverse);
    assert_eq!(facts.pr(), Some((12, "https://github.com/o/r/pull/12")));
    assert!(facts.merge_wait());
}

#[test]
fn a_log_an_older_run_wrote_under_orq_is_still_read() {
    let legacy = log("orq", 12);
    let facts = pending_log_facts(&legacy);
    assert_eq!(facts.pr(), Some((12, "https://github.com/o/r/pull/12")));
    assert!(facts.merge_wait());
    assert!(!pending_log_facts(&format!("{legacy}orq: merged aaaaaaa\n")).merge_wait());
    for name in ["shipmasterx", "xorq", "other"] {
        let facts = pending_log_facts(&log(name, 12));
        assert_eq!(facts.pr(), None, "{name}");
        assert!(!facts.merge_wait(), "{name}");
    }
}
