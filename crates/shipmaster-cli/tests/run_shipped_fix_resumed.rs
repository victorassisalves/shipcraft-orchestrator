//! Item 040 review: a resumed RED checks the release tag too. The journal outlives branches
//! and worktrees, so an earlier RED attempt of the item says nothing about today's tag.
include!("fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Output;
use support::*;
const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));
const ITEM: &str = "docs/items/item-002-rounds-and-sha.md";
const BRANCH: &str = "item/002-rounds-and-sha";

fn item(release: &str) -> String {
    let (title, rest) = include_str!("fixtures/item-002-rounds-and-sha.md")
        .split_once('\n')
        .unwrap();
    format!("{title}\nFixes release: {release}\n{rest}")
}

/// The project at `main`, with the item naming `release`, and fakes for shipcraft (status
/// only), codex (records its call, changes nothing, exits 97) and claude (exits 97).
fn prepare(c: &Case, release: &str) {
    c.init();
    c.write(".shipcraft.toml", include_str!("fixtures/shipcraft.toml"));
    c.write(ITEM, &item(release));
    c.write(
        ".shipcraft/briefs/red.md",
        include_str!("fixtures/brief-red.md"),
    );
    c.write(
        ".shipcraft/briefs/green.md",
        include_str!("fixtures/brief-green.md"),
    );
    c.write(".gitignore", "ignored/\n");
    c.git(&["add", "--all"]);
    c.git(&["commit", "-m", "baseline"]);
    let record = |name: &str| {
        format!(
            "printf '%s\\n' \"$@\" >> {}\n",
            quote(&c.root.join(format!("{name}.calls")))
        )
    };
    script(
        c,
        "shipcraft",
        &format!(
            "{}case \"$1\" in\nstatus) /bin/cat {} ;;\n*) exit 97 ;;\nesac",
            record("shipcraft"),
            quote(&fixture("status.txt"))
        ),
    );
    for name in ["codex", "claude"] {
        script(c, name, &format!("{}exit 97\n", record(name)));
    }
}

/// A fake on the child's PATH. Unlike `Case::script`, it runs in any checkout: the inner run
/// of `--worktree` runs it in the worktree.
fn script(c: &Case, name: &str, body: &str) {
    let path = c.root.join("bin").join(name);
    fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
}

fn invoke(c: &Case, args: &[&str]) -> Output {
    c.clean_command(Path::new(BIN), &c.project)
        .env("PATH", c.child_path())
        .args(args)
        .output()
        .unwrap()
}

fn calls(c: &Case, name: &str) -> Option<String> {
    fs::read_to_string(c.root.join(format!("{name}.calls"))).ok()
}

fn resumed_next(path: &str, branch: &str) -> String {
    format!(
        "Next: fetch the project's tags (git fetch --tags) and run again, or write in the Fixes release: line of {path} the tag of the release that shipped the defect, or unknown, and commit it on main, not on {branch}; then, as {branch} has no commit yet, delete it if it still exists (git switch main && git branch -D {branch}, or, in a worktree, git worktree remove it first), then run again"
    )
}

fn resumed_refusal(tag: &str, path: &str, branch: &str) -> String {
    format!(
        "{me} refused: item 002 names release {tag} in its Fixes release: line, and this clone has no tag {tag}\nWhy: the lock records that release, and a release with no tag in this clone is a typo or a tag not fetched yet\n{}\n",
        resumed_next(path, branch),
        me = me!()
    )
}

#[test]
fn worktree_run_after_a_failed_red_refuses_a_missing_tag_before_any_session() {
    let c = Case::new("040-resumed-worktree");
    prepare(&c, "unknown");
    let project = c.project.to_str().unwrap();
    let w = c.root.join("project with spaces.orq/item-002");

    // Run 1: `unknown` names no tag; the RED session fails, and the outer run removes the
    // worktree and deletes the branch it made. The journal keeps the RED attempt.
    let o = invoke(&c, &["run", project, "002", "--worktree"]);
    assert_eq!(o.status.code(), Some(1), "{o:?}");
    let after_one =
        calls(&c, "codex").unwrap_or_else(|| panic!("run 1 starts a RED session: {o:?}"));
    assert!(!w.exists(), "{o:?}");
    assert!(c.git(&["branch", "--list", "item/*"]).is_empty(), "{o:?}");

    // On main, the line now names a release with no tag in this clone.
    c.write(ITEM, &item("v9.9.9"));
    c.git(&["commit", "-qam", "item 002 fixes v9.9.9"]);

    // Run 2: a fresh worktree whose inner run resumes at red; the tag is checked first.
    let o = invoke(&c, &["run", project, "002", "--worktree"]);
    assert_eq!(o.status.code(), Some(1), "{o:?}");
    assert_eq!(
        text(&o.stderr),
        resumed_refusal("v9.9.9", ITEM, BRANCH),
        "{o:?}"
    );
    assert!(
        !text(&o.stdout).contains(concat!(me!(), ": red started")),
        "{o:?}"
    );
    assert_eq!(calls(&c, "codex"), Some(after_one));
    assert_eq!(calls(&c, "claude"), None);
    assert!(!w.exists(), "{o:?}");
    assert!(c.git(&["branch", "--list", "item/*"]).is_empty(), "{o:?}");
}

#[test]
fn resumed_red_on_the_item_branch_refuses_a_missing_tag_with_the_resumed_next() {
    let c = Case::new("040-resumed-branch");
    prepare(&c, "v9.9.9");
    c.git(&["switch", "-q", "-c", BRANCH]);
    let o = invoke(&c, &["run", c.project.to_str().unwrap(), "002"]);
    assert_eq!(o.status.code(), Some(1), "{o:?}");
    assert_eq!(text(&o.stderr), resumed_refusal("v9.9.9", ITEM, BRANCH));
    assert!(
        !text(&o.stdout).contains(concat!(me!(), ": red started")),
        "{o:?}"
    );
    assert_eq!(calls(&c, "codex"), None);
    assert_eq!(calls(&c, "claude"), None);
    assert_eq!(c.git(&["branch", "--show-current"]), BRANCH);
    assert!(c.git(&["status", "--porcelain"]).is_empty());
}

#[test]
fn resumed_red_on_the_item_branch_with_the_tag_starts_the_session() {
    let c = Case::new("040-resumed-tag");
    prepare(&c, "v9.9.9");
    c.git(&["tag", "v9.9.9"]);
    c.git(&["switch", "-q", "-c", BRANCH]);
    let o = invoke(&c, &["run", c.project.to_str().unwrap(), "002"]);
    assert_eq!(o.status.code(), Some(1), "{o:?}");
    assert!(
        text(&o.stdout).contains(concat!(me!(), ": red started: codex")),
        "{o:?}"
    );
    assert!(!text(&o.stderr).contains("has no tag"), "{o:?}");
    assert!(calls(&c, "codex").is_some(), "{o:?}");
}
