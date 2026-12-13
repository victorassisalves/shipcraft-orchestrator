#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_git::GitCli;
use shipmaster_core::{DraftTree, ToolError};
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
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
fn detached_drafts_use_the_given_checkouts_head_and_refuse_existing_paths() {
    let c = Case::new("049-detach");
    let (start, w, second) = setup(&c);
    let git = adapter(&c, &c.project);
    let linked = adapter(&c, &w);
    assert_eq!(git.main_checkout().unwrap(), c.project);
    assert_eq!(linked.main_checkout().unwrap(), c.project);
    for (g, name, head) in [(&git, "draft-x", start), (&linked, "draft-y", second)] {
        let p = c.root.join(format!("project with spaces.orq/{name}"));
        g.add_detached(&p).unwrap();
        assert_eq!(c.git_ok(&p, &["rev-parse", "HEAD"]), head);
        assert!(
            !c.git_at(&p, &["symbolic-ref", "-q", "HEAD"])
                .status
                .success()
        );
        let listing = c.git(&["worktree", "list", "--porcelain"]);
        assert!(listing.contains(&format!("worktree {}\nHEAD {head}\ndetached", p.display())));
        assert_eq!(
            failed(g.add_detached(&p), "git worktree add"),
            format!("{} already exists", p.display())
        );
        assert_eq!(c.git(&["worktree", "list", "--porcelain"]), listing);
    }
    for kind in 0..2 {
        let p = c.root.join(format!("existing-{kind}"));
        if kind == 0 {
            fs::write(&p, "mine").unwrap();
        } else {
            symlink(c.root.join("missing"), &p).unwrap();
        }
        let before = c.git(&["worktree", "list", "--porcelain"]);
        assert_eq!(
            failed(git.add_detached(&p), "git worktree add"),
            format!("{} already exists", p.display())
        );
        assert_eq!(c.git(&["worktree", "list", "--porcelain"]), before);
    }
}
#[test] // 12
fn draft_reads_head_parents_changes_and_bounded_regular_utf8_readings() {
    let c = Case::new("049-reads");
    let (start, w, _) = setup(&c);
    let git = adapter(&c, &c.project);
    let p = c.root.join("draft");
    git.add_detached(&p).unwrap();
    c.write_at(&p, "a.txt", "changed\n");
    fs::remove_file(p.join("old.txt")).unwrap();
    c.write_at(&p, "new/a.txt", "new\n");
    c.write_at(&p, "orq-readings.md", "- r\n");
    assert_eq!(git.head_at(&p).unwrap(), start);
    assert_eq!(git.parents_at(&p).unwrap(), Vec::<String>::new());
    assert_eq!(git.parents_at(&w).unwrap(), vec![start]);
    assert_eq!(
        git.changed_at(&p).unwrap(),
        paths(&["a.txt", "new/a.txt", "old.txt", "orq-readings.md"])
    );
    assert_eq!(git.readings(&p).unwrap(), Some("- r\n".into()));
    let f = p.join("orq-readings.md");
    fs::remove_file(&f).unwrap();
    assert_eq!(git.readings(&p).unwrap(), None);
    fs::create_dir(&f).unwrap();
    assert_eq!(
        failed(git.readings(&p), "orq-readings.md"),
        format!("{} is not a regular file", f.display())
    );
    fs::remove_dir(&f).unwrap();
    symlink(p.join("a.txt"), &f).unwrap();
    assert_eq!(
        failed(git.readings(&p), "orq-readings.md"),
        format!("{} is not a regular file", f.display())
    );
    fs::remove_file(&f).unwrap();
    fs::write(&f, vec![b'a'; 65537]).unwrap();
    assert_eq!(
        failed(git.readings(&p), "orq-readings.md"),
        format!("{} is larger than 65536 bytes", f.display())
    );
    fs::write(&f, vec![b'a'; 65536]).unwrap();
    assert_eq!(git.readings(&p).unwrap(), Some("a".repeat(65536)));
    fs::write(&f, [0xff]).unwrap();
    assert_eq!(
        failed(git.readings(&p), "orq-readings.md"),
        format!("{} is not UTF-8", f.display())
    );
}
fn merge_setup(c: &Case) -> (String, String, PathBuf) {
    c.init();
    c.write("src/lib.rs", "a\nb\nc\nd\ne\nf\ng\n");
    c.write("tests/a.rs", "t\n");
    let bin = c.write("bin/run.sh", "#!/bin/sh\n");
    fs::set_permissions(bin, fs::Permissions::from_mode(0o644)).unwrap();
    c.git(&["add", "-A"]);
    c.git(&["commit", "-m", "start"]);
    let start = c.git(&["rev-parse", "HEAD"]);
    let p = c.root.join("draft");
    adapter(c, &c.project).add_detached(&p).unwrap();
    c.write("src/lib.rs", "A\nb\nc\nd\ne\nf\ng\n");
    c.write("tests/a.rs", "T\n");
    c.git(&["add", "-A"]);
    c.git(&["commit", "-m", "RED"]);
    let red = c.git(&["rev-parse", "HEAD"]);
    (start, red, p)
}
#[test] // 13
fn staged_binary_diff_merges_both_sides_leaves_conflicts_and_excludes_literal_paths() {
    for n in 0..5 {
        let c = Case::new(&format!("049-apply-{n}"));
        let (start, red, p) = merge_setup(&c);
        let git = adapter(&c, &c.project);
        if n == 3 {
            let sub = p.join("sub");
            c.init_at(&sub);
            c.write_at(&sub, "f", "sub\n");
            c.git_ok(&sub, &["add", "-A"]);
            c.git_ok(&sub, &["commit", "-m", "sub"]);
            assert_eq!(
                failed(git.stage_at(&p, &start), "draft"),
                "the draft changed the submodule sub"
            );
            continue;
        }
        c.write_at(
            &p,
            "src/lib.rs",
            if n == 1 {
                "Z\nb\nc\nd\ne\nf\ng\n"
            } else {
                "a\nb\nc\nd\ne\nf\nG\n"
            },
        );
        if n != 1 {
            c.write_at(&p, "tests/a.rs", "draft\n");
            c.write_at(&p, "new/n.txt", "new\n");
            c.write_at(&p, "orq-readings.md", "- r\n");
            fs::set_permissions(p.join("bin/run.sh"), fs::Permissions::from_mode(0o755)).unwrap();
        }
        let staged = git.stage_at(&p, &start).unwrap();
        assert_eq!(
            staged,
            if n == 1 {
                paths(&["src/lib.rs"])
            } else {
                paths(&[
                    "bin/run.sh",
                    "new/n.txt",
                    "orq-readings.md",
                    "src/lib.rs",
                    "tests/a.rs",
                ])
            }
        );
        if n == 4 {
            let non = c.root.join("nonrepo");
            fs::create_dir(&non).unwrap();
            failed(git.lay_over(&p, &start, &non, &[]), "git apply");
            continue;
        }
        let excluded = if n == 2 {
            staged.clone()
        } else {
            paths(&["tests/a.rs", "orq-readings.md"])
        };
        let conflicts = git.lay_over(&p, &start, &c.project, &excluded).unwrap();
        assert_eq!(c.git(&["rev-parse", "HEAD"]), red);
        if n == 1 {
            assert_eq!(conflicts, paths(&["src/lib.rs"]));
            assert_eq!(
                c.git(&["diff", "--name-only", "--diff-filter=U"]),
                "src/lib.rs"
            );
            assert!(
                fs::read_to_string(c.project.join("src/lib.rs"))
                    .unwrap()
                    .lines()
                    .any(|l| l.starts_with("<<<<<<<"))
            );
        } else {
            assert!(conflicts.is_empty());
            if n == 2 {
                assert!(c.git(&["status", "--porcelain"]).is_empty());
            } else {
                assert_eq!(
                    fs::read_to_string(c.project.join("src/lib.rs")).unwrap(),
                    "A\nb\nc\nd\ne\nf\nG\n"
                );
                assert_eq!(
                    fs::read_to_string(c.project.join("tests/a.rs")).unwrap(),
                    "T\n"
                );
                assert_eq!(
                    fs::read_to_string(c.project.join("new/n.txt")).unwrap(),
                    "new\n"
                );
                assert_eq!(
                    fs::metadata(c.project.join("bin/run.sh"))
                        .unwrap()
                        .permissions()
                        .mode()
                        & 0o777,
                    0o755
                );
                assert!(!c.project.join("orq-readings.md").exists());
                assert_eq!(
                    c.git(&["diff", "--cached", "--name-only"]),
                    "bin/run.sh\nnew/n.txt\nsrc/lib.rs"
                );
            }
        }
    }
}
#[test] // 14
fn forced_removal_drops_dirty_draft_and_only_an_empty_parent() {
    for keep_parent in [false, true] {
        let c = Case::new("049-remove");
        c.baseline();
        let git = adapter(&c, &c.project);
        let p = c.root.join("p.orq/draft-x");
        git.add_detached(&p).unwrap();
        c.write_at(&p, "a.txt", "changed\n");
        c.write_at(&p, "new", "new\n");
        if keep_parent {
            fs::write(p.parent().unwrap().join("mine"), "mine").unwrap();
        }
        git.remove_forced(&p).unwrap();
        assert!(!p.exists());
        assert!(
            !c.git(&["worktree", "list", "--porcelain"])
                .contains(&p.display().to_string())
        );
        assert_eq!(p.parent().unwrap().exists(), keep_parent);
    }
}
