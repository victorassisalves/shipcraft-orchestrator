include!("fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use std::fs;
use std::path::Path;
use std::process::Output;
use support::*;
const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));
const ITEM: &str = "docs/items/item-002-rounds-and-sha.md";
const BRANCH: &str = "item/002-rounds-and-sha";
const LOCK: &str = ".shipcraft/locks/66a3beb6a1da.json";
fn prepare(c: &Case, agent: &str) {
    c.init();
    let config = include_str!("fixtures/shipcraft.toml");
    let config = if agent == "claude" {
        config
            .lines()
            .map(|l| {
                if l.starts_with("red = ") {
                    "red = \"claude\""
                } else {
                    l
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        config.into()
    };
    c.write(".shipcraft.toml", &config);
    c.write(ITEM, include_str!("fixtures/item-002-rounds-and-sha.md"));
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
    c.script(
        "shipcraft",
        &format!(
            r#"{}case "$1" in
status)
  if [ -f '{}' ]; then /bin/cat {}; else /bin/cat {}; fi ;;
red)
  mkdir -p '.shipcraft/locks'
  /bin/cp {} '{}'
  /bin/cat {}
  /bin/cat {} >&2 ;;
*) exit 97 ;;
esac"#,
            record("shipcraft"),
            LOCK,
            quote(&fixture("status-open-lock.txt")),
            quote(&fixture("status.txt")),
            quote(&fixture("lock-open.json")),
            LOCK,
            quote(&fixture("red-stdout.txt")),
            quote(&fixture("red-stderr.txt"))
        ),
    );
    for name in ["codex", "claude"] {
        let mut body = record(name);
        if name != agent {
            body.push_str("exit 97\n");
        } else {
            body.push_str("mkdir -p 'crates/demo/tests'\nprintf 'RED test\\n' > 'crates/demo/tests/red case.rs'\n");
            if name == "codex" {
                body.push_str(&format!(
                    r#"out=
while [ $# -gt 0 ]; do if [ "$1" = -o ] && [ $# -gt 1 ]; then out=$2; fi; shift; done
[ -n "$out" ] || exit 97
/bin/cat {} > "$out"
/bin/cat {}
"#,
                    quote(&fixture("codex-red-last-message.txt")),
                    quote(&fixture("codex-red-events.jsonl"))
                ));
            } else {
                body.push_str(&format!("mkdir -p '.shipcraft/locks'\n/bin/cp {} '{}'\ngit add --all || exit 97\ngit commit -q -m 'test: RED by the fake claude' || exit 97\n/bin/cat {}\n",quote(&fixture("lock-open.json")),LOCK,quote(&fixture("claude-green-result.json"))));
            }
            body.push_str("exit 0\n");
        }
        c.script(name, &body);
    }
}
fn invoke(c: &Case, args: &[&str]) -> Output {
    c.clean_command(Path::new(BIN), &c.project)
        .env("PATH", c.child_path())
        .args(args)
        .output()
        .unwrap()
}
fn expected(agent: &str) -> String {
    let mut lines = vec![
        concat!(
            me!(),
            ": item 002: CI and review rounds, tied to the commit SHA (0.1 Pilot)"
        )
        .into(),
        format!("{me}: branch {BRANCH} created from main", me = me!()),
        format!(
            "{me}: red started: {}",
            if agent == "codex" {
                "codex (gpt-6.1-sol, effort medium)"
            } else {
                "claude"
            },
            me = me!()
        ),
        concat!(me!(), ": red ended: exit 0").into(),
    ];
    if agent == "codex" {
        lines.extend([
            format!("{me}: shipcraft red: locked {LOCK}", me = me!()),
            concat!(me!(), ": commit: test: RED for item 002").into(),
        ]);
    }
    lines.extend([
        format!("{me}: red committed: lock {LOCK}", me = me!()),
        concat!(me!(), ": green started: claude").into(),
        concat!(me!(), ": green ended: exit 97").into(),
    ]);
    format!("{}\n", lines.join("\n"))
}
fn success(c: &Case, agent: &str) {
    let output = invoke(c, &["run", c.project.to_str().unwrap(), "002"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let refusal: Vec<_> = text(&output.stderr).lines().collect();
    assert_eq!(refusal.len(), 3, "{output:?}");
    assert_eq!(
        refusal[0],
        concat!(
            me!(),
            " refused: the green session changed nothing (claude, exit 97)"
        )
    );
    assert_eq!(text(&output.stdout), expected(agent));
    assert_eq!(c.git(&["branch", "--show-current"]), BRANCH);
    assert_eq!(c.git(&["rev-list", "--count", "main..HEAD"]), "1");
    assert_eq!(
        c.git(&["log", "-1", "--format=%s"]),
        if agent == "codex" {
            "test: RED for item 002"
        } else {
            "test: RED by the fake claude"
        }
    );
    let tree = c.git_at(&c.project, &["ls-tree", "-r", "--name-only", "-z", "HEAD"]);
    assert!(tree.status.success());
    let tree: Vec<_> = text(&tree.stdout).split('\0').collect();
    assert!(tree.contains(&"crates/demo/tests/red case.rs"));
    assert!(tree.contains(&LOCK));
    assert_eq!(
        fs::read(c.project.join(LOCK)).unwrap(),
        fs::read(fixture("lock-open.json")).unwrap()
    );
    assert!(
        c.git(&["status", "--porcelain=v1", "--untracked-files=all"])
            .is_empty()
    );
    assert_eq!(
        fs::read_to_string(c.root.join("shipcraft.calls")).unwrap(),
        if agent == "codex" {
            "status\nred\nstatus\n"
        } else {
            "status\nstatus\n"
        }
    );
    assert!(c.root.join(format!("{agent}.calls")).exists());
    assert!(c.root.join("claude.calls").exists());
    if agent == "claude" {
        assert!(!c.root.join("codex.calls").exists());
    }
}
#[test] // AC 26
fn codex_files_are_locked_and_committed_then_stop_at_green() {
    let c = Case::new("cli-codex");
    prepare(&c, "codex");
    success(&c, "codex");
}
#[test] // AC 27
fn claude_commit_is_observed_without_red_or_extra_commit() {
    let c = Case::new("cli-claude");
    prepare(&c, "claude");
    success(&c, "claude");
}
#[test] // AC 28
fn dirty_tree_refuses_without_branch_or_agent_and_incomplete_run_is_usage() {
    let c = Case::new("cli-dirty");
    prepare(&c, "codex");
    c.write("untracked", "untracked\n");
    let head = c.git(&["rev-parse", "HEAD"]);
    let output = invoke(&c, &["run", c.project.to_str().unwrap(), "002"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(output.stdout.is_empty());
    let lines: Vec<_> = text(&output.stderr).lines().collect();
    assert_eq!(lines.len(), 3);
    assert_eq!(
        lines[0],
        concat!(me!(), " refused: the working tree has changes")
    );
    assert!(lines[2].contains("stash"));
    assert_eq!(c.git(&["branch", "--show-current"]), "main");
    assert_eq!(c.git(&["rev-parse", "HEAD"]), head);
    assert_eq!(
        c.git_at(
            &c.project,
            &[
                "show-ref",
                "--verify",
                "--quiet",
                &format!("refs/heads/{BRANCH}")
            ]
        )
        .status
        .code(),
        Some(1)
    );
    for agent in ["codex", "claude"] {
        assert!(!c.root.join(format!("{agent}.calls")).exists());
    }
    let output = invoke(&c, &["run", c.project.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert_eq!(
        text(&output.stderr),
        concat!(
            me!(),
            ": usage: ",
            me!(),
            " run <project> <item> [--dry-run] | ",
            me!(),
            " --version\n"
        )
    );
}
