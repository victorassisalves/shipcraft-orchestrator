//! Item 017: real git, restricted to each Case's throwaway repositories.
#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_git::GitCli;
use shipmaster_core::{Sha, ToolError, WorktreeEntry, Worktrees};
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
fn sha(s: &str) -> Sha {
    Sha::parse(s).unwrap()
}
fn failed<T: std::fmt::Debug>(r: Result<T, ToolError>, command: &str) -> String {
    match r {
        Err(ToolError::Failed { what, detail }) => {
            assert_eq!(what, command);
            detail
        }
        other => panic!("expected {command} failure, got {other:?}"),
    }
}
fn add(c: &Case, path: &Path, branch: &str) {
    assert!(
        c.git_at(
            &c.project,
            &[
                "worktree",
                "add",
                "-b",
                branch,
                path.to_str().unwrap(),
                "refs/heads/main"
            ]
        )
        .status
        .success()
    );
}
fn e(path: &Path, head: Sha, branch: Option<&str>) -> WorktreeEntry {
    let e = WorktreeEntry::new(path).with_head(head);
    if let Some(b) = branch {
        e.with_branch(b)
    } else {
        e
    }
}
#[test] // 15
fn list_preserves_main_first_and_detached_prunable_locked_and_spaced_records() {
    let c = Case::new("017-list");
    c.baseline();
    let h = sha(&c.git(&["rev-parse", "refs/heads/main"]));
    let one = c.root.join("wt one");
    add(&c, &one, "side");
    let det = c.root.join("det");
    c.git(&[
        "worktree",
        "add",
        "--detach",
        det.to_str().unwrap(),
        "refs/heads/main",
    ]);
    let gone = c.root.join("gone");
    add(&c, &gone, "gone");
    let lk = c.root.join("lk");
    add(&c, &lk, "lk");
    c.git(&[
        "worktree",
        "lock",
        "--reason",
        "initializing",
        lk.to_str().unwrap(),
    ]);
    fs::remove_dir_all(&gone).unwrap();
    assert_eq!(
        adapter(&c, &c.project).list().unwrap(),
        vec![
            e(&c.project, h, Some("main")),
            e(&det, h, None),
            e(&gone, h, Some("gone")).with_prunable(),
            e(&lk, h, Some("lk")).with_locked("initializing"),
            e(&one, h, Some("side"))
        ]
    );
    c.git(&["worktree", "unlock", lk.to_str().unwrap()]);
    c.git(&["worktree", "lock", lk.to_str().unwrap()]);
    assert_eq!(
        adapter(&c, &c.project).list().unwrap()[3].locked(),
        Some("")
    );
    let non = c.root.join("noncheckout");
    fs::create_dir(&non).unwrap();
    failed(adapter(&c, &non).list(), "git worktree list");
}
#[test] // 16 a,b,c
fn add_creates_branch_from_branch_ref_even_with_same_named_tag_and_attaches_existing_branch() {
    let c = Case::new("017-add");
    c.baseline();
    let git = adapter(&c, &c.project);
    let a = c.root.join("a");
    git.add(&a, "item/1-a", Some("main")).unwrap();
    assert_eq!(
        c.git_ok(&a, &["symbolic-ref", "HEAD"]),
        "refs/heads/item/1-a"
    );
    assert_eq!(
        c.git_ok(&a, &["rev-parse", "HEAD"]),
        c.git(&["rev-parse", "refs/heads/main"])
    );
    c.git(&["branch", "side2"]);
    let b = c.root.join("b");
    git.add(&b, "side2", None).unwrap();
    assert_eq!(c.git_ok(&b, &["symbolic-ref", "HEAD"]), "refs/heads/side2");
    let second = c.root.join("second repository");
    c.init_at(&second);
    c.write_at(&second, "f", "first\n");
    c.git_ok(&second, &["add", "--all"]);
    c.git_ok(&second, &["commit", "-m", "first"]);
    let base = c.git_ok(&second, &["rev-parse", "refs/heads/main"]);
    c.git_ok(&second, &["switch", "-c", "other"]);
    c.write_at(&second, "f", "second\n");
    c.git_ok(&second, &["add", "--all"]);
    c.git_ok(&second, &["commit", "-m", "second"]);
    c.git_ok(&second, &["tag", "main", "refs/heads/other"]);
    assert_ne!(base, c.git_ok(&second, &["rev-parse", "refs/tags/main"]));
    let t = c.root.join("t");
    adapter(&c, &second)
        .add(&t, "item/3-t", Some("main"))
        .unwrap();
    assert_eq!(
        c.git_ok(&t, &["symbolic-ref", "HEAD"]),
        "refs/heads/item/3-t"
    );
    assert_eq!(c.git_ok(&t, &["rev-parse", "HEAD"]), base);
}
#[test] // 16 d,e; empty folders and dangling symlinks also count as existing.
fn add_refuses_existing_paths_before_git_can_leave_a_branch_and_never_overwrites_existing_branch() {
    let c = Case::new("017-add-refuse");
    c.baseline();
    let git = adapter(&c, &c.project);
    for (name, kind) in [("full", 0), ("empty", 1), ("dangling", 2)] {
        let path = c.root.join(name);
        match kind {
            0 => {
                fs::create_dir(&path).unwrap();
                fs::write(path.join("mine"), "mine\n").unwrap();
            }
            1 => fs::create_dir(&path).unwrap(),
            _ => std::os::unix::fs::symlink(c.root.join("missing"), &path).unwrap(),
        }
        let branch = format!("item/2-{name}");
        let detail = failed(git.add(&path, &branch, Some("main")), "git worktree add");
        assert!(detail.contains("already exists"), "{detail}");
        assert!(
            !c.git_at(
                &c.project,
                &["show-ref", "--verify", &format!("refs/heads/{branch}")]
            )
            .status
            .success()
        );
        if kind == 0 {
            assert_eq!(fs::read_to_string(path.join("mine")).unwrap(), "mine\n");
            assert_eq!(fs::read_dir(&path).unwrap().count(), 1);
        }
        if kind == 1 {
            assert_eq!(fs::read_dir(&path).unwrap().count(), 0);
        }
        if kind == 2 {
            assert!(
                fs::symlink_metadata(&path)
                    .unwrap()
                    .file_type()
                    .is_symlink()
            );
        }
    }
    c.git(&["branch", "side2"]);
    let path = c.root.join("c");
    failed(git.add(&path, "side2", Some("main")), "git worktree add");
    assert!(!path.exists());
    assert!(!git.list().unwrap().iter().any(|e| e.path() == path));
}
#[test] // 17 a,b
fn remove_drops_ignored_files_and_only_an_empty_parent() {
    let c = Case::new("017-remove");
    c.baseline();
    let git = adapter(&c, &c.project);
    let p = c.root.join("p.orq/item-1");
    add(&c, &p, "one");
    c.write_at(&p, "ignored/f", "ignored\n");
    git.remove(&p).unwrap();
    assert!(!p.exists());
    assert!(!p.parent().unwrap().exists());
    assert!(!git.list().unwrap().iter().any(|e| e.path() == p));
    let q = c.root.join("q.orq/item-1");
    let q2 = c.root.join("q.orq/item-2");
    add(&c, &q, "two");
    add(&c, &q2, "three");
    git.remove(&q).unwrap();
    assert!(q.parent().unwrap().exists());
    assert!(q2.exists());
}
#[test] // 17 c,d
fn remove_never_forces_modified_or_untracked_files() {
    let c = Case::new("017-remove-dirty");
    c.baseline();
    let git = adapter(&c, &c.project);
    for (name, file) in [("untracked", "mine"), ("modified", "a.txt")] {
        let p = c.root.join(name);
        add(&c, &p, name);
        c.write_at(&p, file, "keep me\n");
        failed(git.remove(&p), "git worktree remove");
        assert_eq!(fs::read_to_string(p.join(file)).unwrap(), "keep me\n");
        assert!(git.list().unwrap().iter().any(|e| e.path() == p));
    }
}
#[test] // 18
fn git_dir_is_queried_for_each_worktree_not_derived_from_its_folder_name() {
    let c = Case::new("017-gitdir");
    c.baseline();
    let git = adapter(&c, &c.project);
    let paths = [c.root.join("x/item-9"), c.root.join("y/item-9")];
    let mut dirs: Vec<PathBuf> = vec![];
    for (i, p) in paths.iter().enumerate() {
        add(&c, p, &format!("side{i}"));
        let actual = git.worktree_git_dir(p).unwrap();
        assert_eq!(
            actual,
            Path::new(&c.git_ok(p, &["rev-parse", "--path-format=absolute", "--git-dir"]))
        );
        assert!(actual.is_absolute());
        assert!(actual.starts_with(c.project.join(".git/worktrees")));
        dirs.push(actual);
    }
    assert_ne!(dirs[0], dirs[1]);
}
#[test] // 19
fn branch_deletion_compares_the_expected_tip_and_leaves_main() {
    let c = Case::new("017-delete");
    c.baseline();
    c.git(&["branch", "d"]);
    let c1 = sha(&c.git(&["rev-parse", "refs/heads/d"]));
    c.write("a.txt", "second\n");
    c.git(&["add", "--all"]);
    c.git(&["commit", "-m", "second"]);
    let c2 = sha(&c.git(&["rev-parse", "refs/heads/main"]));
    let git = adapter(&c, &c.project);
    failed(git.delete_branch("d", &c2), "git update-ref");
    assert_eq!(sha(&c.git(&["rev-parse", "refs/heads/d"])), c1);
    git.delete_branch("d", &c1).unwrap();
    assert!(
        !c.git_at(&c.project, &["show-ref", "--verify", "refs/heads/d"])
            .status
            .success()
    );
    assert_eq!(sha(&c.git(&["rev-parse", "refs/heads/main"])), c2);
}
#[test] // 20
fn holds_reads_literal_file_at_named_branch_and_rejects_folders_and_unsafe_paths() {
    let c = Case::new("017-holds");
    c.baseline();
    c.write("docs/a.md", "a\n");
    c.write("docs/[x].md", "literal\n");
    c.git(&["add", "--all"]);
    c.git(&["commit", "-m", "docs on main"]);
    c.git(&["switch", "-c", "other"]);
    c.write("docs/b.md", "b\n");
    c.git(&["add", "--all"]);
    c.git(&["commit", "-m", "docs on other"]);
    c.git(&["switch", "main"]);
    c.write("docs/c.md", "uncommitted\n");
    let git = adapter(&c, &c.project);
    assert_eq!(git.holds("main", "docs/a.md").unwrap(), true);
    assert_eq!(git.holds("other", "docs/b.md").unwrap(), true);
    assert_eq!(git.holds("main", "docs/[x].md").unwrap(), true);
    for p in [
        "docs/b.md",
        "docs/c.md",
        "docs",
        "/docs/a.md",
        "",
        "docs/../docs/a.md",
        "docs/*.md",
    ] {
        assert_eq!(git.holds("main", p).unwrap(), false, "{p}");
    }
    failed(git.holds("nobranch", "docs/a.md"), "git ls-tree");
}
