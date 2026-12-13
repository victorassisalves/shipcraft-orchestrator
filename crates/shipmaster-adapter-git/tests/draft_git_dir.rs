#![allow(dead_code)]
#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_git::GitCli;
use shipmaster_core::{DraftTree, ToolError};
use std::fs;
use std::path::{Path, PathBuf};
use support::*;
fn adapter(c: &Case, p: &Path) -> GitCli {
    GitCli::new(p).with_environment(&[
        ("PATH", "/usr/bin:/bin"),
        ("HOME", c.home.to_str().unwrap()),
        ("XDG_CONFIG_HOME", c.home.to_str().unwrap()),
    ])
}
fn paths(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| (*s).into()).collect()
}
fn failed<T: std::fmt::Debug>(r: Result<T, ToolError>, command: &str) -> String {
    match r {
        Err(ToolError::Failed { what, detail }) => {
            assert_eq!(what, command);
            detail
        }
        other => panic!("expected {command} failure: {other:?}"),
    }
}
fn setup(c: &Case) -> (String, PathBuf, String) {
    c.baseline();
    let start = c.git(&["rev-parse", "HEAD"]);
    let w = c.root.join("w");
    c.git(&["worktree", "add", "-b", "item/x", w.to_str().unwrap()]);
    c.write_at(&w, "a.txt", "second\n");
    c.git_ok(&w, &["add", "-A"]);
    c.git_ok(&w, &["commit", "-m", "second"]);
    let second = c.git_ok(&w, &["rev-parse", "HEAD"]);
    (start, w, second)
}

#[test] // 11
fn draft_git_dir_is_worktree_local_and_removed_with_worktree() {
    let c = Case::new("050-git-dir");
    c.baseline();
    let g = adapter(&c, &c.project);
    let p = c.root.join("project with spaces.orq/draft-x");
    g.add_detached(&p).unwrap();
    let d = g.git_dir_at(&p).unwrap().expect("draft git dir");
    assert_eq!(
        d.canonicalize().unwrap(),
        c.project
            .join(".git/worktrees/draft-x")
            .canonicalize()
            .unwrap()
    );
    assert_eq!(
        g.git_dir_at(&c.project)
            .unwrap()
            .unwrap()
            .canonicalize()
            .unwrap(),
        c.project.join(".git").canonicalize().unwrap()
    );
    let empty = c.root.join("empty");
    fs::create_dir(&empty).unwrap();
    failed(g.git_dir_at(&empty), "git rev-parse");
    fs::create_dir_all(d.join("orq")).unwrap();
    fs::write(d.join("orq/session.json"), "session").unwrap();
    g.remove_forced(&p).unwrap();
    assert!(!d.exists());
}
