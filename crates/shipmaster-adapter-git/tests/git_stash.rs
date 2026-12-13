include!("../../shipmaster-cli/tests/fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_git::GitCli;
use shipmaster_core::{Sha, ToolError, VcsStash};
use std::fs;
use support::Case;
const MSG: &str = concat!(
    me!(),
    ": item 002 green 1 set aside for a wrong-test repair"
);
#[test] // criterion 7
fn own_stash_restores_by_id_under_newer_entries_and_conflict_keeps_it() {
    let c = Case::new("037-stash");
    c.baseline();
    let path = std::env::var("PATH").unwrap();
    let git = GitCli::new(&c.project).with_environment(&[
        ("LC_ALL", "C"),
        ("PATH", &path),
        ("HOME", c.home.to_str().unwrap()),
    ]);
    assert_eq!(git.stash_entries().unwrap(), vec![]);
    c.write("mine.txt", "mine\n");
    c.git(&["stash", "push", "-u", "-m", "mine"]);
    c.write("a.txt", "GREEN\n");
    c.write("new.txt", "untracked\n");
    git.stash_push(MSG).unwrap();
    let own = Sha::parse(&c.git(&["rev-parse", "stash@{0}"])).unwrap();
    let mine = Sha::parse(&c.git(&["rev-parse", "stash@{1}"])).unwrap();
    let entries = vec![
        (own, format!("On main: {MSG}")),
        (mine, "On main: mine".into()),
    ];
    assert_eq!(git.stash_entries().unwrap(), entries);
    assert_eq!(c.git(&["status", "--porcelain"]), "");
    git.stash_push(MSG).unwrap();
    assert_eq!(git.stash_entries().unwrap(), entries);
    c.write("later.txt", "later\n");
    c.git(&["stash", "push", "-u", "-m", "later"]);
    let later = Sha::parse(&c.git(&["rev-parse", "stash@{0}"])).unwrap();
    git.stash_restore(&own).unwrap();
    assert_eq!(
        fs::read_to_string(c.project.join("a.txt")).unwrap(),
        "GREEN\n"
    );
    assert_eq!(
        fs::read_to_string(c.project.join("new.txt")).unwrap(),
        "untracked\n"
    );
    assert_eq!(
        git.stash_entries().unwrap(),
        vec![
            (later, "On main: later".into()),
            (mine, "On main: mine".into())
        ]
    );
    assert!(!c.project.join("mine.txt").exists());
    assert!(!c.project.join("later.txt").exists());
    // Fresh repository: conflicting apply keeps the exact entry.
    let c2 = Case::new("037-conflict");
    c2.baseline();
    let git = GitCli::new(&c2.project).with_environment(&[
        ("LC_ALL", "C"),
        ("PATH", &path),
        ("HOME", c2.home.to_str().unwrap()),
    ]);
    c2.write("a.txt", "stash\n");
    git.stash_push(MSG).unwrap();
    let own = git.stash_entries().unwrap()[0].0;
    c2.write("a.txt", "committed\n");
    c2.git(&["add", "a.txt"]);
    c2.git(&["commit", "-m", "conflicting change"]);
    assert!(
        matches!(git.stash_restore(&own),Err(ToolError::Failed{what,detail}) if what=="git stash apply" && detail.starts_with("exit 1"))
    );
    assert_eq!(
        git.stash_entries().unwrap(),
        vec![(own, format!("On main: {MSG}"))]
    );
}
