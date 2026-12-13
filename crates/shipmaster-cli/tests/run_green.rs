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
const LOCK: &str = ".shipcraft/locks/66a3beb6a1da.json";
fn record(c: &Case, name: &str) -> String {
    format!(
        "printf '%s\\n' \"$@\" >> {}\n",
        quote(&c.root.join(format!("{name}.calls")))
    )
}
fn agent_record(c: &Case, name: &str) -> String {
    format!(
        "{}printf 'run\\n' >> {}\n",
        record(c, name),
        quote(&c.root.join(format!("{name}.runs")))
    )
}
fn git_guard(c: &Case) -> String {
    format!(
        "[ \"$(git rev-parse --show-toplevel)\" = {} ] || exit 97\n",
        quote(&c.project)
    )
}
fn codex_result() -> String {
    format!(
        r#"out=
while [ $# -gt 0 ]; do if [ "$1" = -o ] && [ $# -gt 1 ]; then out=$2; fi; shift; done
[ -n "$out" ] || exit 97
/bin/cat {} > "$out"
/bin/cat {}
exit 0
"#,
        quote(&fixture("codex-red-last-message.txt")),
        quote(&fixture("codex-red-events.jsonl"))
    )
}
fn green_file() -> &'static str {
    "mkdir -p 'crates/demo/src'\nprintf 'GREEN code\\n' > 'crates/demo/src/green.rs'\n"
}
fn prepare(c: &Case, kind: &str) {
    c.init();
    c.script("gh", &format!("{}exit 97\n", record(c, "gh")));
    let config = include_str!("fixtures/shipcraft.toml");
    let config = if kind == "codex" {
        config
            .lines()
            .map(|l| {
                if l.starts_with("green = ") {
                    "green = { agent = \"codex\", model = \"gpt-6.1-sol\", effort = \"medium\" }"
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
    c.script(
        "shipcraft",
        &format!(
            r#"{}case "$1" in
status)
  if [ -f '{}' ] && /usr/bin/cmp -s '{}' {}; then /bin/cat {}; else /bin/cat {}; fi ;;
red)
  mkdir -p '.shipcraft/locks'
  /bin/cp {} '{}'
  /bin/cat {}
  /bin/cat {} >&2 ;;
*) exit 97 ;;
esac
"#,
            record(c, "shipcraft"),
            LOCK,
            LOCK,
            quote(&fixture("lock-open.json")),
            quote(&fixture("status-open-lock.txt")),
            quote(&fixture("status.txt")),
            quote(&fixture("lock-open.json")),
            LOCK,
            quote(&fixture("red-stdout.txt")),
            quote(&fixture("red-stderr.txt"))
        ),
    );
    let codex_green = if kind == "codex" {
        format!("{}{}", green_file(), codex_result())
    } else {
        "exit 97\n".into()
    };
    c.script(
        "codex",
        &format!(
            r#"{}{}case "$*" in
*'You are the GREEN session.'*)
{};;
esac
mkdir -p 'crates/demo/tests'
printf 'RED test\n' > 'crates/demo/tests/red case.rs'
{}
"#,
            git_guard(c),
            agent_record(c, "codex"),
            codex_green,
            codex_result()
        ),
    );
    let mut claude = agent_record(c, "claude");
    if kind == "codex" {
        claude.push_str("exit 97\n");
    } else {
        claude = format!("{}{}", git_guard(c), claude);
        if kind != "nothing" {
            claude.push_str(green_file());
            claude.push_str("git add --all || exit 97\ngit commit -q -m 'feat: GREEN by the fake claude' || exit 97\n");
            if kind == "closed" {
                claude.push_str(&format!("/bin/cp {} '{}'\ngit add -- '{}' || exit 97\ngit commit -q -m 'chore(shipcraft): close lock 66a3beb6a1da' || exit 97\n",quote(&fixture("lock-closed.json")),LOCK,LOCK));
            }
        }
        claude.push_str(&format!(
            "/bin/cat {}\nexit 0\n",
            quote(&fixture("claude-green-result.json"))
        ));
    }
    c.script("claude", &claude);
    if kind == "codex" {
        let hook = c.root.join("hooks/post-commit");
        fs::write(
            &hook,
            format!(
                r#"#!/bin/sh
[ "$(pwd -P)" = {} ] || exit 97
{}[ "$(git log -1 --format=%s)" = 'feat: GREEN for item 002' ] || exit 0
/usr/bin/cmp -s '{}' {} || exit 0
/bin/cp {} '{}' || exit 97
git add -- '{}' || exit 97
git commit -q -m 'chore(shipcraft): close lock 66a3beb6a1da' || exit 97
"#,
                quote(&c.project),
                git_guard(c),
                LOCK,
                quote(&fixture("lock-open.json")),
                quote(&fixture("lock-closed.json")),
                LOCK,
                LOCK
            ),
        )
        .unwrap();
        fs::set_permissions(hook, fs::Permissions::from_mode(0o755)).unwrap();
    }
}
fn invoke(c: &Case) -> Output {
    c.clean_command(Path::new(BIN), &c.project)
        .env("PATH", c.child_path())
        .args(["run", c.project.to_str().unwrap(), "002"])
        .output()
        .unwrap()
}
fn red_lines() -> Vec<String> {
    vec![
        concat!(
            me!(),
            ": item 002: CI and review rounds, tied to the commit SHA (0.1 Pilot)"
        )
        .into(),
        format!("{me}: branch {BRANCH} created from main", me = me!()),
        concat!(me!(), ": red started: codex (gpt-6.1-sol, effort medium)").into(),
        concat!(me!(), ": red ended: exit 0").into(),
        format!("{me}: shipcraft red: locked {LOCK}", me = me!()),
        concat!(me!(), ": commit: test: RED for item 002").into(),
        format!("{me}: red committed: lock {LOCK}", me = me!()),
    ]
}
fn expected(codex: bool) -> String {
    let mut p = red_lines();
    p.push(
        if codex {
            concat!(me!(), ": green started: codex (gpt-6.1-sol, effort medium)")
        } else {
            concat!(me!(), ": green started: claude")
        }
        .into(),
    );
    p.push(concat!(me!(), ": green ended: exit 0").into());
    if codex {
        p.push(concat!(me!(), ": commit: feat: GREEN for item 002").into());
    }
    p.extend([
        format!("{me}: green committed: lock {LOCK} closed", me = me!()),
        concat!(me!(), ": shipcraft pr started: feat: item 002, CI and review rounds, tied to the commit SHA (0.1 Pilot)").into(),
    ]);
    format!("{}\n", p.join("\n"))
}
fn clean(c: &Case) {
    assert!(
        c.git(&["status", "--porcelain=v1", "--untracked-files=all"])
            .is_empty()
    );
}
fn closed(c: &Case, codex: bool) {
    let out = invoke(c);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(
        text(&out.stderr),
        format!(
            "{me} refused: shipcraft pr failed\nWhy: exit 97\nNext: check gh pr view {BRANCH} (shipcraft pr may have pushed the branch and opened its PR), fix what failed, then run shipcraft pr on {BRANCH} again and merge the PR yourself\n",
            me = me!()
        )
    );
    assert_eq!(text(&out.stdout), expected(codex));
    assert_eq!(c.git(&["branch", "--show-current"]), BRANCH);
    assert_eq!(c.git(&["rev-list", "--count", "main..HEAD"]), "3");
    assert_eq!(
        c.git(&["log", "--format=%s", "main..HEAD"]),
        format!(
            "chore(shipcraft): close lock 66a3beb6a1da\n{}\ntest: RED for item 002",
            if codex {
                "feat: GREEN for item 002"
            } else {
                "feat: GREEN by the fake claude"
            }
        )
    );
    assert_eq!(
        fs::read(c.project.join(LOCK)).unwrap(),
        fs::read(fixture("lock-closed.json")).unwrap()
    );
    clean(c);
    assert!(fs::read_to_string(c.root.join("shipcraft.calls")).unwrap().starts_with("status\nred\nstatus\nstatus\npr\n--title\nfeat: item 002, CI and review rounds, tied to the commit SHA (0.1 Pilot)\n--body\n"));
    assert!(!c.root.join("gh.calls").exists());
    assert_eq!(
        fs::read_to_string(c.root.join("codex.runs")).unwrap(),
        if codex { "run\nrun\n" } else { "run\n" }
    );
    if codex {
        assert!(!c.root.join("claude.runs").exists());
        let tree = c.git_at(
            &c.project,
            &["ls-tree", "-r", "--name-only", "-z", "HEAD~1"],
        );
        assert!(tree.status.success());
        assert!(
            text(&tree.stdout)
                .split('\0')
                .any(|p| p == "crates/demo/src/green.rs")
        );
    } else {
        assert_eq!(
            fs::read_to_string(c.root.join("claude.runs")).unwrap(),
            "run\n"
        );
    }
}
// The seven lines decoded from the recorded Claude result, deliberately not believed.
fn final_lines() -> Vec<String> {
    vec![concat!(me!(), ": green final message:").into(),
    concat!(me!(), ": > The GREEN for item 900 is committed, and its lock is closed.").into(),
    concat!(me!(), ": >").into(),
    concat!(me!(), ": > I changed only `crates/orq-core/src/lib.rs`: `gate_echo(x)` now returns `x.saturating_add(1)`, so `gate_echo(255)` stays 255. `cargo nextest run -p orq-core` passed 44 of 44 tests. The commit hook then ran all 52 locked cases, and they all passed.").into(),
    concat!(me!(), ": >").into(),
    concat!(me!(), ": > There are two commits. `6b8aa31` is the GREEN commit (`feat(core): gate_echo for item 900`). The post-commit hook added `041569d` on top of it to close `.shipcraft/locks/66a3beb6a1da.json`, and that is where the branch now points.").into(),
    concat!(me!(), ": >").into(),
    concat!(me!(), ": > 6b8aa31 (lock closed in 041569d, now HEAD) — shipcraft: open locks: none").into()]
}
#[test] // AC 13
fn claude_green_commits_and_closes_lock_then_stops_at_pr() {
    let c = Case::new("green-claude");
    prepare(&c, "closed");
    closed(&c, false);
}
#[test] // AC 14
fn codex_green_files_are_committed_and_hook_closes_lock_then_stops_at_pr() {
    let c = Case::new("green-codex");
    prepare(&c, "codex");
    closed(&c, true);
}
#[test] // AC 16
fn committed_green_with_open_lock_shows_final_message_and_refuses() {
    let c = Case::new("green-open");
    prepare(&c, "open");
    let out = invoke(&c);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let mut p = red_lines();
    p.extend([
        concat!(me!(), ": green started: claude").into(),
        concat!(me!(), ": green ended: exit 0").into(),
    ]);
    p.extend(final_lines());
    assert_eq!(text(&out.stdout), format!("{}\n", p.join("\n")));
    let e: Vec<_> = text(&out.stderr).lines().collect();
    assert_eq!(e.len(), 3);
    assert_eq!(
        e[0],
        format!(
            "{me} refused: lock {LOCK} is still open after the green commit",
            me = me!()
        )
    );
    assert_eq!(c.git(&["rev-list", "--count", "main..HEAD"]), "2");
    assert_eq!(
        fs::read(c.project.join(LOCK)).unwrap(),
        fs::read(fixture("lock-open.json")).unwrap()
    );
}
#[test] // AC 17
fn unchanged_green_final_message_cannot_claim_a_commit_or_closed_lock() {
    let c = Case::new("green-nothing");
    prepare(&c, "nothing");
    let out = invoke(&c);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(text(&out.stdout).ends_with(&format!("{}\n", final_lines().join("\n"))));
    let e: Vec<_> = text(&out.stderr).lines().collect();
    assert_eq!(e.len(), 3);
    assert_eq!(
        e[0],
        concat!(
            me!(),
            " refused: the green session changed nothing (claude, exit 0)"
        )
    );
    assert!(e[2].starts_with("Next: read the green session's final message above"));
    assert_eq!(c.git(&["rev-list", "--count", "main..HEAD"]), "1");
    clean(&c);
}
