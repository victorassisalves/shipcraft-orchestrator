//! Item 067: a git status read must preserve the main index.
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
use std::time::{Duration, SystemTime};
use support::*;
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
    fs::create_dir(c.root.join("tmp")).unwrap();
}
fn touch_later(path: &Path) {
    fs::OpenOptions::new()
        .write(true)
        .open(path)
        .unwrap()
        .set_modified(SystemTime::now() + Duration::from_secs(10))
        .unwrap();
}
fn index(c: &Case) -> (Vec<u8>, SystemTime) {
    let path = c.project.join(".git/index");
    (
        fs::read(&path).unwrap(),
        fs::metadata(path).unwrap().modified().unwrap(),
    )
}
fn invoke(c: &Case, path: &str, args: &[&str]) -> Output {
    let mut cmd = c.clean_command(
        Path::new(env!(concat!("CARGO_BIN_EXE_", me!()))),
        &c.project,
    );
    cmd.env("PATH", path)
        .env("TMPDIR", c.root.join("tmp"))
        .env_remove("ORQ_SESSION")
        .env_remove("SHIPMASTER_SESSION")
        .args(args);
    write_set::prepare(&mut cmd, &c.root);
    let snap = write_set::before(&cmd, &c.root, &[]);
    let out = cmd.output().unwrap();
    snap.after();
    out
}
#[test]
fn worktree_read_leaves_the_main_index_untouched() {
    let c = Case::new("067-worktree");
    prepare(&c);
    touch_later(&c.project.join("README.md"));
    let before = index(&c);
    let p = c.project.to_str().unwrap();
    let out = invoke(
        &c,
        c.root.join("tools").to_str().unwrap(),
        &["run", p, "002", "--worktree"],
    );
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(
        text(&out.stderr),
        concat!(
            me!(),
            " refused: shipcraft is not installed or not on PATH\nWhy: ",
            me!(),
            " reads the project's state through Shipcraft and could not start it\nNext: install Shipcraft or put it on PATH, then run again\n"
        )
    );
    let w = c.root.join("project with spaces.orq/item-002");
    let w = w.display();
    assert_eq!(
        text(&out.stdout),
        format!(
            "{me}: worktree {w} created for item/002-rounds-and-sha from main\n{me}: worktree {w} removed and item/002-rounds-and-sha deleted: the run left no commit there; follow the refusal's Next on main, not on item/002-rounds-and-sha, then run {me} run {p} 002 --worktree\n",
            me = me!()
        )
    );
    assert_eq!(index(&c), before, "git status changed the main index");
    assert!(!c.project.join(".git/index.lock").exists());
}
#[test]
fn main_lane_refusal_before_the_branch_leaves_the_index_untouched() {
    let c = Case::new("067-main");
    prepare(&c);
    touch_later(&c.project.join("README.md"));
    c.write("notes.txt", "n\n");
    let before = index(&c);
    let out = invoke(
        &c,
        &c.child_path(),
        &["run", c.project.to_str().unwrap(), "002"],
    );
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    assert_eq!(
        text(&out.stderr),
        concat!(
            me!(),
            " refused: the working tree has changes\nWhy: ",
            me!(),
            " commits every change the RED session leaves, so the tree must be clean before it starts (1 changed path(s), the first notes.txt)\nNext: commit the changes (the item file included) or stash them on main, then run again\n"
        )
    );
    assert_eq!(c.git(&["branch", "--show-current"]), "main");
    assert!(!c.root.join("ran").exists());
    assert_eq!(index(&c), before, "git status changed the main index");
    assert!(!c.project.join(".git/index.lock").exists());
}
