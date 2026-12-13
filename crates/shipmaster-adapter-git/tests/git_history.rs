#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_git::GitCli;
use shipmaster_core::{ToolError, VcsHistory};
use support::*;
fn adapter(c: &Case) -> GitCli {
    GitCli::new(&c.project).with_environment(&[
        ("PATH", "/usr/bin:/bin"),
        ("HOME", c.home.to_str().unwrap()),
        ("XDG_CONFIG_HOME", c.home.to_str().unwrap()),
    ])
}
fn failed<T: std::fmt::Debug>(r: Result<T, ToolError>, command: &str) {
    assert!(
        matches!(r, Err(ToolError::Failed { ref what, .. }) if what == command),
        "{r:?}"
    );
}
#[test] // AC 10
fn head_reads_full_commit_id_before_and_after_commit_and_refuses_unborn() {
    let c = Case::new("history-head");
    c.init();
    let git = adapter(&c);
    failed(git.head(), "git rev-parse");
    for n in 0..2 {
        c.write("a.txt", &format!("commit {n}\n"));
        c.git(&["add", "--all"]);
        c.git(&["commit", "-m", "next"]);
        let want = c.git(&["rev-parse", "HEAD"]);
        assert_eq!(want.len(), 40, "commit {n}");
        assert!(want.bytes().all(|b| b.is_ascii_hexdigit()), "commit {n}");
        assert_eq!(git.head().unwrap(), want, "commit {n}");
    }
}
#[test] // AC 11
fn contains_distinguishes_ancestors_side_branch_invalid_and_unknown_ids() {
    let c = Case::new("history-contains");
    c.baseline();
    let c1 = c.git(&["rev-parse", "HEAD"]);
    c.write("second", "second\n");
    c.git(&["add", "--all"]);
    c.git(&["commit", "-m", "second"]);
    let c2 = c.git(&["rev-parse", "HEAD"]);
    c.git(&["switch", "-c", "side", &c1]);
    c.write("side", "side\n");
    c.git(&["add", "--all"]);
    c.git(&["commit", "-m", "side"]);
    let side = c.git(&["rev-parse", "HEAD"]);
    c.git(&["switch", "main"]);
    let git = adapter(&c);
    for (id, want) in [(&c1, true), (&c2, true), (&side, false)] {
        assert_eq!(git.contains(id).unwrap(), want, "{id}");
    }
    for invalid in ["main", "-x", ""] {
        assert!(!git.contains(invalid).unwrap(), "invalid {invalid:?}");
    }
    failed(git.contains(&"0".repeat(40)), "git merge-base");
}
#[test] // AC 12
fn changed_by_head_lists_root_files_then_only_the_latest_commit_paths() {
    let c = Case::new("history-paths");
    c.init();
    c.write("a.txt", "a\n");
    c.write("b c.txt", "b\n");
    c.git(&["add", "--all"]);
    c.git(&["commit", "-m", "root"]);
    let git = adapter(&c);
    assert_eq!(git.changed_by_head().unwrap(), ["a.txt", "b c.txt"], "root");
    c.write("a.txt", "changed\n");
    c.write("s/n 1.rs", "new\n");
    c.git(&["add", "--all"]);
    c.git(&["commit", "-m", "second"]);
    assert_eq!(
        git.changed_by_head().unwrap(),
        ["a.txt", "s/n 1.rs"],
        "second"
    );
}
