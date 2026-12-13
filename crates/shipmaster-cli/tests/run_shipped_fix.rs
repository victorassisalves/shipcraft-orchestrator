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
fn prepare(c: &Case, agent: &str, item: &str) {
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
    c.write(ITEM, item);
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

const PATH: &str = ITEM;

const CMD: &str = "shipcraft red --fix --reported-at 2026-12-08T10:00-03:00 --fixes-release v0.1.0";
fn line(cmd: &str) -> String {
    format!(
        "This item fixes behavior a release already shipped, so its lock must record that: lock it with exactly `{cmd}`, never with plain `shipcraft red`, or leave the tests and stubs uncommitted with no lock, and {me} runs that command and commits them. If Shipcraft refuses that command, do not change its arguments or the item file: leave the tests and stubs uncommitted with no lock, and say why.",
        me = me!()
    )
}

fn missing_tag() -> String {
    format!(
        "{me} refused: item 002 names release v0.1.0 in its Fixes release: line, and this clone has no tag v0.1.0\nWhy: the lock records that release, and a release with no tag in this clone is a typo or a tag not fetched yet\nNext: fetch the project's tags (git fetch --tags), or write in the Fixes release: line of {PATH} the tag of the release that shipped the defect, or unknown, and commit it on main, then run again",
        me = me!()
    )
}
fn d2(n: usize, v: &str) -> String {
    format!(
        "line {n}: time `{v}` is not a time like 2026-10-31T00:36-03:00: a real date, `T`, hours and minutes, optional seconds, then `Z` or an offset like `-03:00`; remove the line when the time is not known"
    )
}
const TAGERR: &str = "shipcraft: --fixes-release v0.1.0 is not a release tag of this project (release tags: foo-v*)\nWhy: report counts a fix only against a release it reads, so this lock would name a release report never counts.\nNext: pass the tag of the release that shipped the defect, or set [report] release_tags in .shipcraft.toml, then run red again.\n";

fn fixed_item(extra: &str) -> String {
    let (title, rest) = include_str!("fixtures/item-002-rounds-and-sha.md")
        .split_once('\n')
        .unwrap();
    format!("{title}\n{extra}{rest}")
}
fn fixed() -> String {
    fixed_item("Fixes release: v0.1.0\nReported at: 2026-12-08T10:00-03:00\n")
}
fn fix_calls() -> &'static str {
    "status\nred\n--fix\n--reported-at\n2026-12-08T10:00-03:00\n--fixes-release\nv0.1.0\n"
}
fn recovery() -> String {
    format!(
        "Next: set aside the session's files (git stash push --include-untracked), then git switch main && git branch -D {BRANCH} to start over (this drops any commit on {BRANCH}), or finish the item by hand on {BRANCH}"
    )
}
#[test] // 15
fn binary_locks_fix_and_exposes_command_in_prompt_progress_and_plan() {
    let c = Case::new("040-cli-fix");
    prepare(&c, "codex", &fixed());
    c.git(&["tag", "v0.1.0"]);
    let o = invoke(&c, &["run", c.project.to_str().unwrap(), "002"]);
    assert_eq!(o.status.code(), Some(1), "{o:?}");
    assert_eq!(
        text(&o.stderr).lines().next(),
        Some(concat!(
            me!(),
            " refused: the green session changed nothing (claude, exit 97)"
        ))
    );
    assert_eq!(
        text(&o.stdout),
        expected("codex").replace(
            &format!("{me}: shipcraft red: locked {LOCK}", me = me!()),
            &format!("{me}: {CMD}: locked {LOCK}", me = me!())
        )
    );
    assert_eq!(
        fs::read_to_string(c.root.join("shipcraft.calls")).unwrap(),
        format!("{}status\n", fix_calls())
    );
    assert!(
        fs::read_to_string(c.root.join("codex.calls"))
            .unwrap()
            .contains(&format!("{}\n", line(CMD)))
    );
    assert_eq!(
        c.git(&["log", "-1", "--format=%s"]),
        "test: RED for item 002"
    );
    assert_eq!(
        fs::read(c.project.join(LOCK)).unwrap(),
        fs::read(fixture("lock-open.json")).unwrap()
    );
    assert!(
        c.git(&["ls-tree", "-r", "--name-only", "HEAD"])
            .lines()
            .any(|p| p == LOCK)
    );
    let c = Case::new("040-cli-plan");
    prepare(&c, "codex", &fixed());
    c.git(&["tag", "v0.1.0"]);
    let o = invoke(
        &c,
        &["run", c.project.to_str().unwrap(), "002", "--dry-run"],
    );
    assert_eq!(o.status.code(), Some(0), "{o:?}");
    assert!(text(&o.stdout).contains(&format!(
        "{me}: lane behavior\n{me}: fixes a shipped release: {CMD}\n{me}: red: ",
        me = me!()
    )));
}
#[test] // 16
fn binary_refuses_missing_tag_and_invalid_time_before_branch_or_session() {
    for invalid_time in [false, true] {
        let c = Case::new("040-cli-preflight");
        let item = if invalid_time {
            fixed_item("Fixes release: v0.1.0\nReported at: 2026-02-30T10:00-03:00\n")
        } else {
            fixed()
        };
        prepare(&c, "codex", &item);
        if invalid_time {
            c.git(&["tag", "v0.1.0"]);
        }
        let o = invoke(&c, &["run", c.project.to_str().unwrap(), "002"]);
        assert_eq!(o.status.code(), Some(1), "{o:?}");
        let want = if invalid_time {
            format!(
                "{me} refused: item file {ITEM} cannot be read\nWhy: {}\nNext: fix the item file and run again",
                d2(3, "2026-02-30T10:00-03:00"),
                me = me!()
            )
        } else {
            missing_tag()
        };
        assert_eq!(text(&o.stderr), format!("{want}\n"));
        assert!(o.stdout.is_empty());
        assert!(c.git(&["branch", "--list", "item/*"]).is_empty());
        for name in ["codex", "claude"] {
            assert!(!c.root.join(format!("{name}.calls")).exists());
        }
        assert_eq!(
            fs::read_to_string(c.root.join("shipcraft.calls")).unwrap(),
            "status\n"
        );
    }
}
#[test] // 17
fn binary_preserves_files_and_shipcraft_error_after_red_refusal() {
    let c = Case::new("040-cli-shipcraft-refusal");
    prepare(&c, "codex", &fixed());
    c.git(&["tag", "v0.1.0"]);
    c.script(
        "shipcraft",
        &format!(
            r#"printf '%s\n' "$@" >> {}
case "$1" in
status) if [ -f '{}' ]; then /bin/cat {}; else /bin/cat {}; fi ;;
red) printf '%s' '{}' >&2; exit 2 ;;
*) exit 97 ;;
esac"#,
            quote(&c.root.join("shipcraft.calls")),
            LOCK,
            quote(&fixture("status-open-lock.txt")),
            quote(&fixture("status.txt")),
            TAGERR
        ),
    );
    let o = invoke(&c, &["run", c.project.to_str().unwrap(), "002"]);
    assert_eq!(o.status.code(), Some(1), "{o:?}");
    assert_eq!(
        text(&o.stdout),
        format!(
            "{}\n",
            expected("codex")
                .lines()
                .take(4)
                .collect::<Vec<_>>()
                .join("\n")
        )
    );
    assert_eq!(
        text(&o.stderr),
        format!(
            "{me} refused: shipcraft red --fix failed\nWhy: exited with 2; stderr: {}\n{}\n",
            TAGERR.lines().collect::<Vec<_>>().join(" "),
            recovery(),
            me = me!()
        )
    );
    assert_eq!(c.git(&["branch", "--show-current"]), BRANCH);
    assert_eq!(c.git(&["rev-list", "--count", "main..HEAD"]), "0");
    assert!(
        c.git(&["ls-files", "--others", "--exclude-standard"])
            .lines()
            .any(|p| p == "crates/demo/tests/red case.rs")
    );
    assert!(!c.project.join(LOCK).exists());
    assert_eq!(
        fs::read_to_string(c.root.join("shipcraft.calls")).unwrap(),
        fix_calls()
    );
}
