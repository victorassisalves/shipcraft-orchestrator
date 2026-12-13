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

fn queue_prepare(c: &Case, sessions: u32) -> std::path::PathBuf {
    prepare(c, "closed", true);
    claude_with_draft(c);
    let program = c.root.join("bin/codex");
    let body = fs::read_to_string(&program).unwrap();
    let slot2 = c.root.join("queues/q.toml.orq/session-2.lock");
    let capture = format!(
        "if [ -f {} ]; then /bin/cp {} {}; fi\n",
        quote(&slot2),
        quote(&slot2),
        quote(&c.root.join("slot-2"))
    );
    fs::write(
        &program,
        body.replacen(
            "mkdir -p 'crates/demo/tests'",
            &format!("{capture}mkdir -p 'crates/demo/tests'"),
            1,
        ),
    )
    .unwrap();
    let program = c.root.join("bin/claude");
    let body = fs::read_to_string(&program).unwrap();
    let session = c.project.join(".git/worktrees/draft-002/orq/session.json");
    let capture = format!(
        "printf '%s\\n' \"$$\" > {}\n/bin/cp {} {}\ni=0; while [ ! -s {} ]; do i=$((i + 1)); [ \"$i\" -lt 200 ] || exit 97; /bin/sleep 0.05; done\n/bin/cp {} {}\n",
        quote(&c.root.join("draft.pid")),
        quote(&c.root.join("queues/q.toml.orq/session-1.lock")),
        quote(&c.root.join("slot-1")),
        quote(&session),
        quote(&session),
        quote(&c.root.join("draft.session"))
    );
    fs::write(
        &program,
        body.replacen(
            "mkdir -p crates/demo/src",
            &format!("{capture}mkdir -p crates/demo/src"),
            1,
        ),
    )
    .unwrap();
    let q = c.root.join("queues/q.toml");
    fs::create_dir_all(q.parent().unwrap()).unwrap();
    fs::write(
        &q,
        format!(
            "[limits]\nsessions = {sessions}\n\n[projects.p]\npath = \"{}\"\n",
            c.project.display()
        ),
    )
    .unwrap();
    q.canonicalize().unwrap()
}
#[test] // 15
fn queued_draft_uses_own_slot_and_session_file_and_one_slot_falls_back_with_journal_facts() {
    for sessions in [2, 1] {
        let c = Case::new(&format!("050-queue-{sessions}"));
        let q = queue_prepare(&c, sessions);
        let flag = format!("--queue={}", q.display());
        let out = run(&c, &[&flag, "--draft"]);
        let stdout = text(&out.stdout);
        let stderr = text(&out.stderr);
        assert_eq!(out.status.code(), Some(1), "{stdout}\n{stderr}");
        assert!(
            stderr.starts_with(concat!(me!(), " refused: shipcraft pr failed")),
            "{stderr}"
        );
        if sessions == 2 {
            let start = format!(
                "{me}: draft started: claude in {}",
                draft_path(&c).display(),
                me = me!()
            );
            let join = concat!(
                me!(),
                ": join: 1 path(s) laid over the RED commit, 0 left marked as a conflict, 2 left out"
            );
            assert!(stdout.find(&start).expect("draft started") < stdout.find(join).expect("join"));
            for (slot, expected) in [
                ("slot-1", c.project.join(".git/worktrees/draft-002")),
                ("slot-2", c.project.join(".git")),
            ] {
                let value: serde_json::Value =
                    serde_json::from_str(&fs::read_to_string(c.root.join(slot)).unwrap()).unwrap();
                assert!(value["pid"].is_u64());
                assert_eq!(
                    fs::canonicalize(value["session_dir"].as_str().unwrap()).unwrap(),
                    fs::canonicalize(expected).unwrap()
                );
            }
            let pid = fs::read_to_string(c.root.join("draft.pid")).unwrap();
            let pid: u32 = pid.trim().parse().unwrap();
            assert_eq!(
                fs::read_to_string(c.root.join("draft.session")).unwrap(),
                format!("{{\"v\":1,\"pgid\":{pid},\"phase\":\"green\"}}\n")
            );
        } else {
            let reason = format!(
                "a draft takes a session slot only when a second one is free for the RED, and {} (limit 1) has fewer free",
                q.display()
            );
            let expected = format!(
                "{me}: branch {BRANCH} created from main\n{me}: draft: removed {}\n{me}: draft: not started: {reason}; the GREEN starts after the RED, as without --draft\n",
                draft_path(&c).display(),
                me = me!()
            );
            assert!(stdout.contains(&expected), "{stdout}");
            assert!(!c.root.join("draft.pid").exists());
            assert!(!draft_path(&c).exists());
            let rows: Vec<serde_json::Value> =
                fs::read_to_string(c.project.join(".git/orq/journal.jsonl"))
                    .unwrap()
                    .lines()
                    .map(|line| serde_json::from_str(line).unwrap())
                    .filter(|r: &serde_json::Value| r["phase"] == "draft")
                    .collect();
            assert_eq!(rows.len(), 2);
            assert_eq!(rows[0]["kind"], "start");
            assert_eq!(rows[1]["kind"], "end");
            assert_eq!(rows[1]["result"], "failed");
            assert_eq!(rows[1]["join"]["outcome"], "not_started");
            assert_eq!(rows[1]["join"]["reason"], reason);
        }
        for entry in fs::read_dir(c.root.join("queues/q.toml.orq")).unwrap() {
            let entry = entry.unwrap();
            if entry.file_name().to_string_lossy().starts_with("session-") {
                assert!(fs::read(entry.path()).unwrap().is_empty());
            }
        }
    }
}
