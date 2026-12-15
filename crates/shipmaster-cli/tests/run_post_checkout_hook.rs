//! Item 059: real git can fail after making a branch or worktree.
include!("fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
#[allow(dead_code)]
#[path = "fixtures/write_set.rs"]
mod write_set;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Output;
use support::*;
const B: &str = "item/002-rounds-and-sha";
fn script(path: &Path, body: &str) {
    fs::write(path, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}
fn prepare(c: &Case) {
    c.init();
    for (path, content) in [
        (".shipcraft.toml", include_str!("fixtures/shipcraft.toml")),
        (
            "docs/items/item-002-rounds-and-sha.md",
            include_str!("fixtures/item-002-rounds-and-sha.md"),
        ),
        (
            "docs/items/item-901-readme-word.md",
            include_str!("fixtures/item-901-readme-word.md"),
        ),
        (
            ".shipcraft/briefs/red.md",
            include_str!("fixtures/brief-red.md"),
        ),
        (
            ".shipcraft/briefs/green.md",
            include_str!("fixtures/brief-green.md"),
        ),
        ("README.md", "teh word\n"),
    ] {
        c.write(path, content);
    }
    c.git(&["add", "--all"]);
    c.git(&["commit", "-m", "init"]);
    script(
        &c.root.join("bin/shipcraft"),
        "if [ \"$1\" = status ]; then\necho \"shipcraft: branch main\"\necho \"shipcraft: open locks: none\"\nfi\nexit 0",
    );
    for agent in ["codex", "claude"] {
        script(
            &c.root.join("bin").join(agent),
            &format!("echo {agent} >> {}\nexit 97", quote(&c.root.join("ran"))),
        );
    }
    script(
        &c.root.join("hooks/post-checkout"),
        "echo \"post-checkout: lfs smudge failed\" >&2\nexit 1",
    );
    fs::create_dir(c.root.join("tmp")).unwrap();
}
fn invoke(c: &Case, args: &[&str]) -> Output {
    let mut cmd = c.clean_command(
        Path::new(env!(concat!("CARGO_BIN_EXE_", me!()))),
        &c.project,
    );
    cmd.env(
        "PATH",
        format!(
            "{}:{}",
            c.root.join("bin").display(),
            c.root.join("tools").display()
        ),
    )
    .env("TMPDIR", c.root.join("tmp"))
    .env_remove("ORQ_SESSION")
    .env_remove("SHIPMASTER_SESSION")
    .args(args);
    write_set::prepare(&mut cmd, &c.root);
    let snap = write_set::before(&cmd, &c.root, &["ran"]);
    let out = cmd.output().unwrap();
    snap.after();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    assert_eq!(text(&out.stderr).lines().count(), 3, "{out:?}");
    assert!(!c.root.join("ran").exists());
    let journal = c.project.join(".git/orq/journal.jsonl");
    assert!(!journal.exists() || fs::read(journal).unwrap().is_empty());
    out
}
fn recovery(branch: &str) -> String {
    format!(
        "Next: set aside the session's files (git stash push --include-untracked), then git switch main && git branch -D {branch} to start over (this drops any commit on {branch}), or finish the item by hand on {branch}"
    )
}
#[test]
fn failing_hook_after_switch_gives_the_after_branch_next_on_both_lanes() {
    // Each sub-case has its own repository and hook; no real agent is on PATH.
    let mut failures = vec![];
    for (item, branch, nothing) in [
        ("002", B, false),
        ("901", "item/901-readme-word", false),
        ("901", "item/901-readme-word", true),
    ] {
        let c = Case::new("059-cli-switch");
        prepare(&c);
        if nothing {
            c.git(&["branch", "item"]);
        }
        let out = invoke(&c, &["run", c.project.to_str().unwrap(), item]);
        assert_eq!(
            c.git(&["branch", "--show-current"]),
            if nothing { "main" } else { branch }
        );
        if nothing {
            let lines: Vec<_> = text(&out.stderr).lines().collect();
            assert_eq!(lines[0], concat!(me!(), " refused: git switch failed"));
            assert!(lines[1].starts_with("Why: exit 128: "), "{out:?}");
            assert_eq!(
                lines[2],
                "Next: fix what git switch reported, then run again"
            );
        } else {
            let expected = format!(
                "{me} refused: git switch failed\nWhy: exit 1: post-checkout: lfs smudge failed\n{}\n",
                recovery(branch),
                me = me!()
            );
            if text(&out.stderr) != expected {
                failures.push((item.to_owned(), text(&out.stderr).to_owned(), expected));
            }
        }
    }
    assert!(failures.is_empty(), "refusals differ: {failures:#?}");
}
#[test]
fn failing_hook_after_worktree_add_names_what_git_made() {
    let c = Case::new("059-cli-add");
    prepare(&c);
    let project = c.project.to_str().unwrap();
    let w = c.root.join("project with spaces.orq/item-002");
    let w = w.to_str().unwrap();
    let out = invoke(&c, &["run", project, "002", "--worktree"]);
    assert_eq!(c.git(&["branch", "--show-current"]), "main");
    assert!(
        c.git(&["worktree", "list", "--porcelain"])
            .lines()
            .any(|s| s == format!("branch refs/heads/{B}"))
    );
    assert_eq!(
        text(&out.stderr),
        format!(
            "{me} refused: git worktree add failed\nWhy: exit 1: post-checkout: lfs smudge failed\nNext: git made the worktree {w} for {B} before it failed; fix what git worktree add reported, then run {me} run {project} 002 --worktree again to go on in {w}, or, to undo it: git worktree remove {w} && git branch -D {B} (this drops every commit on {B})\n",
            me = me!()
        )
    );
}
