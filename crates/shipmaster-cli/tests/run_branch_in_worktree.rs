//! Item 141: an existing branch's checkout gives an executable way to resume.
#![allow(dead_code)]
include!("fixtures/me.rs");
include!("fixtures/pending_repaired_support.rs");
fn expected(f: &Fixture) -> String {
    let item = if f.item == "901" { "901" } else { &f.item };
    format!(
        "shipmaster refused: branch {BRANCH} already exists, and main is checked out\nWhy: {BRANCH} is checked out in {}, and git refuses to switch to it or delete it from here\nNext: run shipmaster run {} {} --worktree, with the other flags of this run; it goes on there when that is shipmaster's own worktree for the item, and otherwise says what to do\n",
        f.checkout.display(),
        shipmaster_core::pending_shell_quote(f.c.project.to_str().unwrap()),
        shipmaster_core::pending_shell_quote(item)
    )
}
fn next_command(out: &Output) -> &str {
    text(&out.stderr)
        .split("Next: run ")
        .nth(1)
        .expect("new Next command")
        .split(", with the other flags")
        .next()
        .unwrap()
}
#[test]
fn run_names_the_worktree_command() {
    for path in ["docs/items/item-901-w.md", "specs/item-901-w.md"] {
        let mut f = Fixture::new("refusal-own", "own", path);
        if path.starts_with("docs/") {
            f.item = "901".into();
        }
        let out = f.run();
        assert_eq!(out.status.code(), Some(1));
        assert_eq!(text(&out.stderr), expected(&f));
        assert!(f.agent_starts().is_empty());
        assert!(
            f.calls().contains("shipcraft:status"),
            "main's open-lock check must have run"
        );
        resumed(&f, &f.printed(next_command(&out)));
    }
}
#[test]
fn another_checkout_is_named_too() {
    for mode in ["other", "deleted"] {
        let mut f = Fixture::new(
            mode,
            if mode == "other" { "other" } else { "own" },
            "docs/items/item-901-w.md",
        );
        f.item = "901".into();
        if mode == "deleted" {
            fs::remove_dir_all(&f.checkout).unwrap();
        }
        let out = f.run();
        assert_eq!(out.status.code(), Some(1));
        assert_eq!(text(&out.stderr), expected(&f));
        let again = f.printed(next_command(&out));
        assert_eq!(again.status.code(), Some(1));
        assert!(
            text(&again.stderr).contains(if mode == "other" {
                "is checked out in"
            } else {
                "is gone"
            }),
            "{again:?}"
        );
        assert!(f.agent_starts().is_empty());
    }
}
#[test]
fn when_git_cannot_list_the_worktrees_the_text_is_todays() {
    let mut f = Fixture::new("list-error", "own", "docs/items/item-901-w.md");
    f.item = "901".into();
    f.script(
        "git",
        &format!(
            "case \"$*\" in *'worktree list'*) exit 97 ;; esac\nexec {} \"$@\"",
            quote(&f.c.git_program)
        ),
    );
    let out = f.run();
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        text(&out.stderr),
        format!(
            "shipmaster refused: branch {BRANCH} already exists, and main is checked out\nWhy: shipmaster run resumes an item only on its own branch\nNext: git switch {BRANCH}, then run shipmaster run again; or start over with git branch -D {BRANCH} (this drops any commit on it)\n"
        )
    );
    assert!(f.agent_starts().is_empty());
}
