#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_git::GitCli;
use shipmaster_core::{ToolError, VcsRead, VcsWrite, Worktrees};
use std::fs;
use std::path::Path;
use support::*;
fn adapter(c: &Case, project: &Path) -> GitCli {
    GitCli::new(project).with_environment(&[
        ("PATH", "/usr/bin:/bin"),
        ("HOME", c.home.to_str().unwrap()),
        ("XDG_CONFIG_HOME", c.home.to_str().unwrap()),
    ])
}
fn failed<T: std::fmt::Debug>(result: Result<T, ToolError>, expected: &str, detail: Option<&str>) {
    match result {
        Err(ToolError::Failed { what, detail: got }) => {
            assert_eq!(what, expected);
            if let Some(s) = detail {
                assert!(got.contains(s), "{got:?}");
            }
        }
        other => panic!("expected {expected} failure, got {other:?}"),
    }
}
fn prepare(c: &Case) {
    use std::os::unix::fs::PermissionsExt;
    c.baseline();
    let hook = c.root.join("hooks/post-checkout");
    fs::write(
        &hook,
        "#!/bin/sh\necho \"post-checkout: lfs smudge failed\" >&2\nexit 1\n",
    )
    .unwrap();
    fs::set_permissions(hook, fs::Permissions::from_mode(0o755)).unwrap();
}
#[test]
fn post_checkout_failure_after_switch_leaves_the_branch_checked_out() {
    let c = Case::new("059-switch");
    prepare(&c);
    let git = adapter(&c, &c.project);
    failed(
        git.create_branch("item/002-x"),
        "git switch",
        Some("post-checkout: lfs smudge failed"),
    );
    assert_eq!(git.current_branch().unwrap(), "item/002-x");
}
#[test]
fn post_checkout_failure_after_worktree_add_leaves_branch_and_record() {
    let c = Case::new("059-add");
    prepare(&c);
    let git = adapter(&c, &c.project);
    let wt = c.root.join("wt");
    failed(
        git.add(&wt, "item/002-x", Some("main")),
        "git worktree add",
        Some("post-checkout: lfs smudge failed"),
    );
    assert!(git.branch_exists("item/002-x").unwrap());
    assert!(
        git.list()
            .unwrap()
            .iter()
            .any(|e| e.branch() == Some("item/002-x")
                && e.path().canonicalize().unwrap() == wt.canonicalize().unwrap())
    );
}
