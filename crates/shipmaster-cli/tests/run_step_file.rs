#![cfg(unix)]
#![allow(dead_code)]
include!("fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use support::*;
const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));
const ITEM: &str = "docs/items/item-002-rounds-and-sha.md";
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

#[test]
fn a_queue_run_records_red_then_green_and_reads_null_once_ended() {
    let c = Case::new("098-run-steps");
    prepare(&c, "closed", false);
    let q = c.root.join("queues/q.toml");
    fs::create_dir_all(q.parent().unwrap()).unwrap();
    fs::write(
        &q,
        format!(
            "[projects.p1]\npath = {}\n[queue]\nnow = [\"p1 002\"]\n",
            serde_json::json!(c.project)
        ),
    )
    .unwrap();
    let step_path = c.root.join("queues/q.toml.orq/steps/p1-002.step");
    let capture = format!(
        "if [ -f {} ]; then /bin/cat {} >> {}; else printf 'none\\n' >> {}; fi\n",
        quote(&step_path),
        quote(&step_path),
        quote(&c.root.join("steps")),
        quote(&c.root.join("steps"))
    );
    for agent in ["codex", "claude"] {
        let path = c.root.join("bin").join(agent);
        let body = fs::read_to_string(&path).unwrap();
        let guard = git_guard(&c);
        assert!(body.contains(&guard));
        fs::write(path, body.replacen(&guard, &format!("{guard}{capture}"), 1)).unwrap();
    }
    let out = c
        .clean_command(Path::new(BIN), &c.project)
        .env("PATH", c.child_path())
        .env_remove("ORQ_SESSION")
        .env_remove("SHIPMASTER_SESSION")
        .args(["run", c.project.to_str().unwrap(), "002"])
        .arg(format!("--queue={}", q.display()))
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(1),
        "{}\n{}",
        text(&out.stdout),
        text(&out.stderr)
    );
    assert!(
        text(&out.stderr).starts_with(concat!(me!(), " refused: shipcraft pr failed")),
        "{}",
        text(&out.stderr)
    );
    let holder: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(c.root.join("queues/q.toml.orq/items/p1-002.lock")).unwrap(),
    )
    .unwrap();
    let pid = holder["pid"].as_u64().unwrap();
    let recorded = fs::read_to_string(c.root.join("steps")).unwrap();
    let lines = recorded.lines().collect::<Vec<_>>();
    assert!(lines.len() >= 2, "two sessions recorded: {recorded}");
    assert_eq!(
        lines[..2],
        [
            format!("{{\"v\":1,\"pid\":{pid},\"step\":\"red\"}}"),
            format!("{{\"v\":1,\"pid\":{pid},\"step\":\"green\"}}")
        ]
    );
    let out = c
        .clean_command(Path::new(BIN), &c.project)
        .env_remove("ORQ_SESSION")
        .env_remove("SHIPMASTER_SESSION")
        .arg("status")
        .arg(&q)
        .arg("--json")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let item = v["projects"][0]["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["id"] == "002")
        .unwrap();
    assert_eq!(item.get("step"), Some(&serde_json::Value::Null));
    assert!(step_path.is_file());
}
