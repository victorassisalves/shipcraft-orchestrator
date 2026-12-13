#![allow(dead_code)]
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
fn prepare(c: &Case, kind: &str, key: bool) {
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
    let config = if key {
        config.replace("[roles]", "[roles]\ngreen_start = \"beside-red\"")
    } else {
        config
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

fn draft_path(c: &Case) -> std::path::PathBuf {
    c.root.join("project with spaces.orq/draft-002")
}
fn claude_with_draft(c: &Case) {
    let program = c.root.join("bin/claude");
    let body = fs::read_to_string(&program).unwrap();
    let mut lines = body.lines();
    assert_eq!(lines.next(), Some("#!/bin/sh"));
    let pwd = lines.next().unwrap();
    let rest = lines.collect::<Vec<_>>().join("\n");
    let record = agent_record(c, "claude");
    let rest = rest.replacen(
        &record,
        &format!(
            "{record}for last in \"$@\"; do :; done\nprintf '%s' \"$last\" > {}\n",
            quote(&c.root.join("green.prompt"))
        ),
        1,
    );
    let draft = draft_path(c);
    let script = format!(
        r#"#!/bin/sh
case "$*" in *'You are a draft GREEN session.'*)
[ "$(pwd -P)" = {} ] || exit 97
printf '%s' "$ORQ_SESSION" > {}
pwd -P > {}
i=0
while [ ! -f {} ]; do i=$((i + 1)); [ "$i" -lt 200 ] || exit 97; /bin/sleep 0.05; done
mkdir -p crates/demo/src
printf 'DRAFT code\n' > crates/demo/src/draft.rs
printf 'draft config\n' > .shipcraft.toml
printf -- '- chose the draft path\n' > orq-readings.md
/bin/cat {}
exit 0
;; esac
{pwd}
{rest}
"#,
        quote(&draft),
        quote(&c.root.join("draft.env")),
        quote(&c.root.join("draft.pwd")),
        quote(&c.project.join("crates/demo/tests/red case.rs")),
        quote(&fixture("claude-green-result.json"))
    );
    fs::write(&program, script).unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
}
fn run(c: &Case, flags: &[&str]) -> Output {
    c.clean_command(Path::new(BIN), &c.project)
        .env("PATH", c.child_path())
        .args(["run", c.project.to_str().unwrap(), "002"])
        .args(flags)
        .output()
        .unwrap()
}
fn no_programs(c: &Case) {
    for entry in fs::read_dir(&c.root).unwrap() {
        let name = entry.unwrap().file_name();
        let name = name.to_string_lossy();
        assert!(
            !name.ends_with(".calls") && !name.ends_with(".runs"),
            "a program ran: {name}"
        );
    }
    assert_eq!(c.git(&["branch", "--show-current"]), "main");
    assert!(!draft_path(c).parent().unwrap().exists());
}
#[test] // 18
fn draft_run_joins_code_keeps_locked_config_and_reports_join_to_fresh_green() {
    let c = Case::new("049-run");
    prepare(&c, "closed", true);
    claude_with_draft(&c);
    let baseline = fs::read(c.project.join(".shipcraft.toml")).unwrap();
    let out = run(&c, &["--draft", "--draft"]);
    let stdout = text(&out.stdout);
    let stderr = text(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{stdout}\n{stderr}");
    assert_eq!(
        stderr,
        concat!(
            me!(),
            " refused: shipcraft pr failed\nWhy: exit 97\nNext: check gh pr view item/002-rounds-and-sha (shipcraft pr may have pushed the branch and opened its PR), fix what failed, then run shipcraft pr on item/002-rounds-and-sha again and merge the PR yourself\n"
        )
    );
    let draft = draft_path(&c);
    let f = draft.display();
    let mut want = red_lines();
    want.insert(2, format!("{me}: draft started: claude in {f}", me = me!()));
    want.extend([
        concat!(me!(), ": draft: waiting for the draft session").into(),
        concat!(me!(), ": draft ended: exit 0").into(),
        concat!(
            me!(),
            ": join: 1 path(s) laid over the RED commit, 0 left marked as a conflict, 2 left out"
        )
        .into(),
    ]);
    let old = expected(false);
    let tail = old.lines().skip(7);
    for line in tail {
        want.push(line.into());
        if line.starts_with(concat!(me!(), ": green committed:")) {
            want.push(format!("{me}: draft: kept {f}: the join left out .shipcraft.toml; remove it with git worktree remove --force {f} once no process works in it and you no longer need its work", me = me!()));
        }
    }
    assert_eq!(stdout, format!("{}\n", want.join("\n")));
    assert_eq!(
        fs::read_to_string(c.root.join("draft.pwd")).unwrap(),
        format!("{f}\n")
    );
    assert_eq!(fs::read_to_string(c.root.join("draft.env")).unwrap(), "002");
    assert_eq!(
        c.git(&["show", "HEAD~1:crates/demo/src/draft.rs"]),
        "DRAFT code"
    );
    assert_eq!(
        fs::read(c.project.join(".shipcraft.toml")).unwrap(),
        baseline
    );
    assert!(!c.project.join("orq-readings.md").exists());
    assert!(
        c.git(&["log", "--all", "--format=", "--", "orq-readings.md"])
            .is_empty()
    );
    clean(&c);
    assert_eq!(
        fs::read_to_string(draft.join(".shipcraft.toml")).unwrap(),
        "draft config\n"
    );
    let list = c.git(&["worktree", "list", "--porcelain"]);
    let records = list
        .split("\n\n")
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>();
    assert_eq!(records.len(), 2);
    assert!(records[1].starts_with(&format!("worktree {f}\n")));
    assert!(records[1].contains("\ndetached"));
    assert_eq!(
        fs::read_to_string(c.root.join("claude.runs")).unwrap(),
        "run\n"
    );
    let prompt = fs::read_to_string(c.root.join("green.prompt")).unwrap();
    for expected in [
        "You start from the RED commit. A draft GREEN session",
        "Laid over the RED commit: crates/demo/src/draft.rs",
        "Left marked as a conflict: none",
        concat!(
            "Left out (locked by the RED, the item file or ",
            me!(),
            "'s own): .shipcraft.toml, orq-readings.md"
        ),
        "| - chose the draft path\nThe RED session's report:\n",
    ] {
        assert!(prompt.contains(expected), "{expected}");
    }
    assert!(prompt.ends_with("----- end of the join -----"));
    let rows: Vec<serde_json::Value> = fs::read_to_string(c.project.join(".git/orq/journal.jsonl"))
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    for row in &rows {
        assert!(
            matches!(row["phase"].as_str(), Some("red" | "green" | "draft")),
            "{row}"
        );
    }
    let drafts: Vec<_> = rows
        .iter()
        .enumerate()
        .filter(|(_, r)| r["phase"] == "draft")
        .collect();
    assert_eq!(drafts.len(), 2);
    let (si, start) = drafts[0];
    let (ei, end) = drafts[1];
    assert_eq!(start["kind"], "start");
    assert_eq!(start["attempt"], 1);
    assert_eq!(start["agent"], "claude");
    assert_eq!(start["pack"], "none");
    let red_start = rows.iter().position(|r| r["phase"] == "red").unwrap();
    let red_end = rows
        .iter()
        .position(|r| r["phase"] == "red" && r["kind"] == "end")
        .unwrap();
    let green_start = rows.iter().position(|r| r["phase"] == "green").unwrap();
    assert!(si < red_start && red_end < ei && ei < green_start);
    assert_eq!(end["kind"], "end");
    assert_eq!(end["attempt"], 1);
    assert_eq!(end["result"], "ok");
    assert_eq!(end["exit"], 0);
    let readings = end["join"]["readings"].as_str().unwrap();
    assert_eq!(
        end["join"],
        serde_json::json!({"outcome":"laid","laid":1,"conflicts":0,"left_out":2,"reason":null,"readings":readings})
    );
    assert_eq!(
        fs::canonicalize(readings).unwrap(),
        fs::canonicalize(c.project.join(".git/orq/items/002/draft/readings-1.md")).unwrap()
    );
    assert_eq!(
        fs::read_to_string(readings).unwrap(),
        "- chose the draft path\n"
    );
    assert_eq!(
        fs::read(c.project.join(".git/worktrees/draft-002/orq/session.json")).unwrap(),
        b""
    );
}
#[test] // 19
// The name is from 049a; now the missing queue file refuses, rather than --draft.
fn draft_with_queue_refuses_before_reading_missing_queue_or_running_any_program() {
    let c = Case::new("050-missing-queue");
    prepare(&c, "closed", true);
    let queue = format!("--queue={}", c.root.join("q.toml").display());
    let baseline = run(&c, &[&queue]);
    assert_eq!(baseline.status.code(), Some(1));
    assert!(baseline.stdout.is_empty());
    no_programs(&c);
    let out = run(&c, &[&queue, "--draft"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    assert_eq!(out.stderr, baseline.stderr);
    no_programs(&c);
    let c2 = Case::new("050-no-key-missing-queue");
    prepare(&c2, "closed", false);
    let queue = format!("--queue={}", c2.root.join("q.toml").display());
    let expected = run(&c2, &["--draft"]);
    let out = run(&c2, &[&queue, "--draft"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    assert_eq!(out.stderr, expected.stderr);
    no_programs(&c2);
}

#[test] // 22
fn draft_without_project_opt_in_refuses_before_any_program_or_branch() {
    let c = Case::new("049-no-key");
    prepare(&c, "closed", false);
    let out = run(&c, &["--draft"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    let p = c.project.display();
    assert_eq!(
        text(&out.stderr),
        format!(
            "{me} refused: --draft needs Shipcraft's [roles] green_start = \"beside-red\" in {p}\nWhy: {p}/.shipcraft.toml does not set [roles] green_start = \"beside-red\", so the AGENTS.md block does not let a GREEN start beside the RED\nNext: set [roles] green_start = \"beside-red\" in .shipcraft.toml on the base branch, run shipcraft init (Shipcraft 2.98.0 or later) and commit what it rewrites, or run {me} run again without --draft\n",
            me = me!()
        )
    );
    no_programs(&c);
}
