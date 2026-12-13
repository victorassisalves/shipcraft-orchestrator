#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_git::GitCli;
use shipmaster_core::{ToolError, VcsRead, VcsWrite};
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
fn changed() -> Vec<String> {
    [
        "a.txt",
        "b c.txt",
        "new dir/sub/t 1.rs",
        "nl\nname",
        "old.txt",
        "renamed.txt",
    ]
    .map(String::from)
    .into()
}
#[test] // AC 18
fn repository_root_branches_subfolder_noncheckout_and_detached_head() {
    let c = Case::new("git-root");
    c.baseline();
    let git = adapter(&c, &c.project);
    assert_eq!(git.root().unwrap(), c.project);
    assert_eq!(git.current_branch().unwrap(), "main");
    assert!(git.branch_exists("main").unwrap());
    assert!(!git.branch_exists("item/x").unwrap());
    let sub = c.project.join("sub");
    fs::create_dir(&sub).unwrap();
    failed(
        adapter(&c, &sub).root(),
        "git rev-parse",
        Some(sub.to_str().unwrap()),
    );
    let empty = c.root.join("not a checkout");
    fs::create_dir(&empty).unwrap();
    failed(
        adapter(&c, &empty).root(),
        "git rev-parse",
        Some("not a git repository"),
    );
    c.git(&["checkout", "--detach"]);
    failed(git.current_branch(), "git symbolic-ref", None);
}
#[test] // AC 19
fn dirty_paths_include_both_rename_sides_spaces_newlines_and_untracked_descendants() {
    let c = Case::new("git-dirty");
    c.baseline();
    let git = adapter(&c, &c.project);
    assert!(git.changed_paths().unwrap().is_empty());
    c.changes();
    assert_eq!(git.changed_paths().unwrap(), changed());
}
#[test] // AC 20
fn committed_diff_and_blob_membership_exclude_index_and_working_tree() {
    let c = Case::new("git-committed");
    c.baseline();
    let git = adapter(&c, &c.project);
    assert!(git.changed_since("main").unwrap().is_empty());
    c.git(&["switch", "-c", "item/x"]);
    c.write("t/a b.rs", "test\n");
    c.git(&["add", "--all"]);
    c.git(&["commit", "-m", "first"]);
    c.write("a.txt", "second\n");
    c.git(&["add", "--all"]);
    c.git(&["commit", "-m", "second"]);
    assert_eq!(git.changed_since("main").unwrap(), ["a.txt", "t/a b.rs"]);
    c.write("a.txt", "dirty\n");
    c.write("staged.json", "staged\n");
    c.git(&["add", "staged.json"]);
    c.write("untracked", "untracked\n");
    c.write("ignored/f", "ignored\n");
    assert_eq!(git.changed_since("main").unwrap(), ["a.txt", "t/a b.rs"]);
    assert!(git.is_committed("b c.txt").unwrap());
    for path in ["untracked", "ignored/f", "absent", "t", "staged.json"] {
        assert!(!git.is_committed(path).unwrap(), "{path}");
    }
}
#[test] // AC 21
fn create_branch_checks_out_at_head_and_duplicate_is_a_switch_failure() {
    let c = Case::new("git-switch");
    c.baseline();
    let git = adapter(&c, &c.project);
    let head = c.git(&["rev-parse", "HEAD"]);
    git.create_branch("item/002-x").unwrap();
    assert_eq!(git.current_branch().unwrap(), "item/002-x");
    assert_eq!(c.git(&["rev-parse", "HEAD"]), head);
    failed(git.create_branch("item/002-x"), "git switch", None);
    assert_eq!(git.current_branch().unwrap(), "item/002-x");
}
#[test] // AC 22
fn stage_all_and_commit_preserve_literal_paths_deletions_and_ignore_rules() {
    let c = Case::new("git-commit");
    c.baseline();
    c.changes();
    let git = adapter(&c, &c.project);
    git.stage_all().unwrap();
    git.commit("test: RED for item 002").unwrap();
    assert!(git.changed_paths().unwrap().is_empty());
    assert_eq!(
        c.git(&["log", "-1", "--format=%s"]),
        "test: RED for item 002"
    );
    let tree = c.git_at(&c.project, &["ls-tree", "-r", "--name-only", "-z", "HEAD"]);
    assert!(tree.status.success());
    let tree: Vec<_> = text(&tree.stdout).split('\0').collect();
    for p in ["renamed.txt", "new dir/sub/t 1.rs", "nl\nname"] {
        assert!(tree.contains(&p), "{p:?}");
    }
    for p in ["old.txt", "b c.txt", "ignored/f"] {
        assert!(!tree.contains(&p), "{p:?}");
    }
}
#[test] // AC 23
fn commit_hook_refusal_is_verbatim_and_other_hook_failure_keeps_head() {
    let c = Case::new("git-hook");
    c.baseline();
    c.write("a.txt", "change\n");
    let git = adapter(&c, &c.project);
    git.stage_all().unwrap();
    let head = c.git(&["rev-parse", "HEAD"]);
    for refused in [true, false] {
        let body = if refused {
            format!(
                "printf 'hook preamble\\n' >&2\n/bin/cat {} >&2\nexit 1",
                quote(&fixture("refusal.txt"))
            )
        } else {
            "printf 'boom\\n' >&2\nexit 1".into()
        };
        let hook = c.script("commit-msg", &body);
        c.git(&[
            "config",
            "core.hooksPath",
            hook.parent().unwrap().to_str().unwrap(),
        ]);
        let got = git.commit("test: RED for item 002");
        if refused {
            match got {
                Err(ToolError::Refused(e)) => {
                    assert_eq!(e.text(), include_str!("fixtures/refusal.txt").trim_end())
                }
                other => panic!("{other:?}"),
            }
        } else {
            failed(got, "git commit", Some("boom"));
        }
        assert_eq!(c.git(&["rev-parse", "HEAD"]), head);
    }
}
#[test] // AC 24
fn inherited_git_overrides_cannot_touch_another_repository_or_its_index() {
    let c = Case::new("git-environment");
    c.baseline();
    let second = c.root.join("other repository");
    c.init_at(&second);
    c.write_at(&second, "other", "other\n");
    c.git_ok(&second, &["add", "--all"]);
    c.git_ok(&second, &["commit", "-m", "other"]);
    let head = c.git_ok(&second, &["rev-parse", "HEAD"]);
    let branches = c.git_ok(&second, &["branch", "--list"]);
    let index = fs::read(second.join(".git/index")).unwrap();
    let dir = second.join(".git");
    let idx = dir.join("index");
    let git = GitCli::new(&c.project).with_environment(&[
        ("PATH", "/usr/bin:/bin"),
        ("HOME", c.home.to_str().unwrap()),
        ("XDG_CONFIG_HOME", c.home.to_str().unwrap()),
        ("GIT_DIR", dir.to_str().unwrap()),
        ("GIT_WORK_TREE", second.to_str().unwrap()),
        ("GIT_INDEX_FILE", idx.to_str().unwrap()),
    ]);
    assert_eq!(git.root().unwrap(), c.project);
    assert!(git.changed_paths().unwrap().is_empty());
    let old = c.git(&["rev-parse", "HEAD"]);
    git.create_branch("item/002-x").unwrap();
    c.write("new", "new\n");
    assert_eq!(git.changed_paths().unwrap(), ["new"]);
    git.stage_all().unwrap();
    git.commit("test: RED for item 002").unwrap();
    assert_eq!(c.git(&["branch", "--show-current"]), "item/002-x");
    assert_ne!(c.git(&["rev-parse", "HEAD"]), old);
    assert_eq!(c.git_ok(&second, &["rev-parse", "HEAD"]), head);
    assert_eq!(c.git_ok(&second, &["branch", "--list"]), branches);
    assert_eq!(fs::read(idx).unwrap(), index);
}
#[test] // AC 25
fn explicit_program_missing_and_sanitized_environment_with_project_parent_ceiling() {
    let c = Case::new("git-program");
    let missing = c.root.join("missing git");
    let git = GitCli::with_program(&c.project, &missing).with_environment(&[
        ("PATH", "/usr/bin:/bin"),
        ("HOME", c.home.to_str().unwrap()),
        ("XDG_CONFIG_HOME", c.home.to_str().unwrap()),
    ]);
    assert!(
        matches!(git.current_branch(),Err(ToolError::Missing{program}) if program==missing.to_str().unwrap())
    );
    let record = c.root.join("environment");
    let args = c.root.join("arguments");
    let fake = c.script(
        "git",
        &format!(
            "/usr/bin/env > {}\nprintf '%s\\n' \"$@\" > {}\nprintf 'refs/heads/main\\n'",
            quote(&record),
            quote(&args)
        ),
    );
    let git = GitCli::with_program(&c.project, &fake).with_environment(&[
        ("PATH", "/usr/bin:/bin"),
        ("HOME", c.home.to_str().unwrap()),
        ("XDG_CONFIG_HOME", c.home.to_str().unwrap()),
        ("GIT_DIR", "/nowhere"),
        ("GIT_CEILING_DIRECTORIES", "/"),
    ]);
    assert_eq!(git.current_branch().unwrap(), "main");
    let env = fs::read_to_string(record).unwrap();
    let vars: Vec<_> = env.lines().filter(|s| s.starts_with("GIT_")).collect();
    assert_eq!(
        vars,
        [format!(
            "GIT_CEILING_DIRECTORIES={}",
            c.project
                .parent()
                .unwrap()
                .canonicalize()
                .unwrap()
                .display()
        )]
    );
    assert_eq!(
        fs::read_to_string(args).unwrap(),
        "symbolic-ref\n--quiet\nHEAD\n"
    );
}
