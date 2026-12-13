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
    "mkdir -p 'crates/demo/src'\nprintf 'green body 9431\\n' > 'crates/demo/src/green.rs'\n"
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
fn prepare_repair(c: &Case, refuse: bool) {
    prepare(c, "codex");
    c.script(
        "codex",
        &format!(
            r#"{}{}
last=
for arg do last=$arg; done
case "$last" in
*'repairing a locked test'*)
 [ ! -e 'crates/demo/src/green.rs' ] && [ ! -e 'orq-wrong-test.json' ] || exit 97
 printf '%s' "$last" > {}
 printf 'RED test repaired\n' > 'crates/demo/tests/red case.rs'
 {};;
*'You are the GREEN session.'*)
 if [ ! -e {} ]; then
  {}
  printf '%s' '{{"test":"demo::red_case","reason":"The item says 4."}}' > orq-wrong-test.json
  touch {}
 else
  [ -f 'crates/demo/src/green.rs' ] && [ ! -e orq-wrong-test.json ] || exit 97
 fi
 {};;
*)
 mkdir -p 'crates/demo/tests'
 printf 'RED test\n' > 'crates/demo/tests/red case.rs'
 {};;
esac
"#,
            git_guard(c),
            agent_record(c, "codex"),
            quote(&c.root.join("repair.prompt")),
            codex_result(),
            quote(&c.root.join("green1")),
            green_file(),
            quote(&c.root.join("green1")),
            codex_result(),
            codex_result()
        ),
    );
    let redo = if refuse {
        format!(
            "printf '%s\\n' {} >&2\nexit 1\n",
            shell_quote(&redo_refusal())
        )
    } else {
        format!(
            "/bin/cp {} '{}'\nprintf '%s\\n' {}\n",
            quote(&fixture("lock-redone.json")),
            LOCK,
            shell_quote(&redo_output())
        )
    };
    c.script(
        "shipcraft",
        &format!(
            r#"{}case "$1" in
status)
 if [ -f '{}' ] && ! /usr/bin/cmp -s '{}' {}; then /bin/cat {}; else /bin/cat {}; fi ;;
red)
 if [ "${{2:-}}" = --redo ]; then
  {}
 else
  mkdir -p '.shipcraft/locks'
  /bin/cp {} '{}'
  /bin/cat {}
  /bin/cat {} >&2
 fi ;;
*) exit 97 ;;
esac
"#,
            record(c, "shipcraft"),
            LOCK,
            LOCK,
            quote(&fixture("lock-closed.json")),
            quote(&fixture("status-open-lock.txt")),
            quote(&fixture("status.txt")),
            redo,
            quote(&fixture("lock-open.json")),
            LOCK,
            quote(&fixture("red-stdout.txt")),
            quote(&fixture("red-stderr.txt"))
        ),
    );
    let hook = c.root.join("hooks/post-commit");
    fs::write(
        &hook,
        format!(
            r#"#!/bin/sh
{}[ "$(git log -1 --format=%s)" = 'feat: GREEN for item 002' ] || exit 0
/usr/bin/cmp -s '{}' {} && exit 0
/bin/cp {} '{}' || exit 97
git add -- '{}' || exit 97
git commit -q -m 'chore(shipcraft): close lock 66a3beb6a1da' || exit 97
"#,
            git_guard(c),
            LOCK,
            quote(&fixture("lock-closed.json")),
            quote(&fixture("lock-closed.json")),
            LOCK,
            LOCK
        ),
    )
    .unwrap();
    fs::set_permissions(hook, fs::Permissions::from_mode(0o755)).unwrap();
}
fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}
fn redo_refusal() -> String {
    format!(
        "shipcraft refused: the suite no longer has case(s) of lock {LOCK}: t::b\nWhy: a redo repairs the RED's tests and keeps its contract: every case it locked stays locked\nNext: keep every locked case in the suite and run `shipcraft red --redo` again; a repair that drops or renames a case means rewriting the branch's history"
    )
}
fn redo_output() -> String {
    format!(
        "shipcraft: red compared with main (origin/HEAD is missing)\nshipcraft: red ran every suite: case without file\nshipcraft: controls: 0 passing case(s) of the changed test files; the hook runs them too\nshipcraft: RED redone at {LOCK}: 2 file(s), 2 case(s), 2 failing: t::a, t::b\nshipcraft: cases added: none\nshipcraft: cases no longer failing at RED: none\nshipcraft: cases newly failing at RED: none\nshipcraft: commit the lock with the repaired tests, and nothing else; the hook checks the redo commit.\nshipcraft: next: the GREEN, in a new session ([roles] green not set)"
    )
}
fn report_path(c: &Case) -> String {
    c.project
        .join(".git/orq/items/002/wrong-test/green-1.json")
        .display()
        .to_string()
}
fn journal(c: &Case) -> Vec<serde_json::Value> {
    fs::read_to_string(c.project.join(".git/orq/journal.jsonl"))
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}
fn stash_id(stdout: &str) -> String {
    let line = stdout
        .lines()
        .find(|l| l.starts_with(concat!(me!(), ": set aside: stash ")))
        .expect("set-aside progress line");
    let id = line
        .strip_prefix(concat!(me!(), ": set aside: stash "))
        .unwrap()
        .split(';')
        .next()
        .unwrap();
    assert_eq!(id.len(), 40);
    assert!(id.bytes().all(|b| b.is_ascii_hexdigit()));
    id.into()
}
#[test] // criterion 20
fn cli_runs_repair_without_green_code_and_restores_only_its_own_stash() {
    let c = Case::new("037-cli-repair");
    prepare_repair(&c, false);
    c.write("mine.txt", "mine\n");
    c.git(&["stash", "push", "-u", "-m", "mine"]);
    let mine = c.git(&["rev-parse", "stash@{0}"]);
    let out = invoke(&c);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(
        text(&out.stderr),
        format!(
            "{me} refused: shipcraft pr failed\nWhy: exit 97\nNext: check gh pr view {BRANCH} (shipcraft pr may have pushed the branch and opened its PR), fix what failed, then run shipcraft pr on {BRANCH} again and merge the PR yourself\n",
            me = me!()
        )
    );
    let stdout = text(&out.stdout);
    let stash = stash_id(stdout);
    assert_ne!(stash, mine);
    let repair = c.git(&["rev-parse", "HEAD~2"]);
    let kept = report_path(&c);
    let role = "codex (gpt-6.1-sol, effort medium)";
    let mut p = red_lines();
    p.extend([format!("{me}: green started: {role}", me = me!()),concat!(me!(), ": green ended: exit 0").into(),concat!(me!(), ": green reported a wrong test: demo::red_case").into(),format!("{me}: set aside: stash {stash}; report kept at {kept}", me = me!()),format!("{me}: repair red started: {role}", me = me!()),concat!(me!(), ": repair red ended: exit 0").into(),format!("{me}: shipcraft red --redo: redone {LOCK}", me = me!()),concat!(me!(), ": commit: test: repair the RED for item 002").into(),format!("{me}: red repaired: lock {LOCK} at {repair}", me = me!()),format!("{me}: restored: stash {stash}", me = me!()),format!("{me}: green started: {role}", me = me!()),concat!(me!(), ": green ended: exit 0").into(),concat!(me!(), ": commit: feat: GREEN for item 002").into(),format!("{me}: green committed: lock {LOCK} closed", me = me!()),concat!(me!(), ": shipcraft pr started: feat: item 002, CI and review rounds, tied to the commit SHA (0.1 Pilot)").into()]);
    assert_eq!(stdout, format!("{}\n", p.join("\n")));
    assert_eq!(
        c.git(&["log", "--format=%s", "main..HEAD"]),
        "chore(shipcraft): close lock 66a3beb6a1da\nfeat: GREEN for item 002\ntest: repair the RED for item 002\ntest: RED for item 002"
    );
    assert_eq!(
        c.git(&["show", "HEAD~1:crates/demo/src/green.rs"]),
        "green body 9431"
    );
    for commit in c.git(&["rev-list", "main..HEAD"]).lines() {
        let files = c.git(&["ls-tree", "-r", "--name-only", commit]);
        assert!(
            !files
                .lines()
                .any(|p| p == "orq-wrong-test.json" || p == "mine.txt")
        );
    }
    assert_eq!(c.git(&["stash", "list"]), "stash@{0}: On main: mine");
    assert_eq!(
        fs::read_to_string(&kept).unwrap(),
        r#"{"test":"demo::red_case","reason":"The item says 4."}"#
    );
    let prompt = fs::read_to_string(c.root.join("repair.prompt")).unwrap();
    assert!(prompt.contains("Test: demo::red_case"));
    assert!(!prompt.contains("green body 9431"));
    assert_eq!(
        fs::read_to_string(c.root.join("codex.runs")).unwrap(),
        "run\nrun\nrun\nrun\n"
    );
    let rows = journal(&c);
    let shapes: Vec<_> = rows
        .iter()
        .map(|r| {
            (
                r["phase"].as_str().unwrap(),
                r["attempt"].as_u64().unwrap(),
                r["kind"].as_str().unwrap(),
                r["result"].as_str().unwrap_or(""),
            )
        })
        .collect();
    assert_eq!(
        shapes,
        vec![
            ("red", 1, "start", ""),
            ("red", 1, "end", "ok"),
            ("green", 1, "start", ""),
            ("green", 1, "end", "wrong_test"),
            ("red", 2, "start", ""),
            ("red", 2, "end", "ok"),
            ("green", 2, "start", ""),
            ("green", 2, "end", "ok")
        ]
    );
    assert_eq!(
        rows[3]["wrong_test"],
        serde_json::json!({"test":"demo::red_case","report":kept})
    );
    assert_eq!(rows[4]["repair"], serde_json::json!({"stash":stash}));
    assert_eq!(rows[5]["red_commit"], repair);
    assert_eq!(c.git(&["status", "--porcelain"]), "");
}
#[test] // criterion 21
fn cli_redo_refusal_keeps_stash_report_and_uncommitted_repaired_test() {
    let c = Case::new("037-cli-stop");
    prepare_repair(&c, true);
    let out = invoke(&c);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let stdout = text(&out.stdout);
    let stash = stash_id(stdout);
    let p = report_path(&c);
    let sub = concat!(
        "On item/002-rounds-and-sha: ",
        me!(),
        ": item 002 green 1 set aside for a wrong-test repair"
    );
    let after = stdout
        .split(concat!(me!(), ": repair red ended: exit 0\n"))
        .nth(1)
        .unwrap();
    let quoted = redo_refusal()
        .lines()
        .map(|l| format!("{me}: > {l}\n", me = me!()))
        .collect::<String>();
    assert!(after.starts_with(&format!(
        "{me}: shipcraft refused the repair:\n{quoted}",
        me = me!()
    )));
    let next = format!(
        "the GREEN's work is in stash {stash} (\"{sub}\" in git stash list), and its report in {p}; finish the repair by hand on {BRANCH} as AGENTS.md says: fix the test from the report, never from the GREEN's code, run shipcraft red --redo and commit the test with the lock (a repair that renames or drops a case, or changes a stub, takes shipcraft red --replace --reason '<why>' instead: git add both lock paths it prints with the tests and stubs, and put the line it prints in the commit body; a report that the interface is wrong needs the item file's interface fixed first, and the corrected interface in the new RED's and GREEN's prompts); then either git stash apply {stash} (it works wherever the entry is in git stash list), git stash drop that entry and finish the GREEN by hand (its commit closes the lock) and open the PR with shipcraft pr, or run {me} run again: it restores {stash} and starts a new GREEN from the repair commit",
        me = me!()
    );
    assert_eq!(
        text(&out.stderr),
        format!(
            "{me} refused: Shipcraft refused the repair of lock {LOCK}\nWhy: shipcraft red --redo refused it, in the lines above; a redo keeps every locked case under its name, leaves at least one failing, and its commit holds only the tests and the lock\nNext: {next}\n",
            me = me!()
        )
    );
    assert_eq!(
        c.git(&["stash", "list", "--format=%H%x09%gs"]),
        format!("{stash}\t{sub}")
    );
    assert_eq!(
        c.git(&["status", "--porcelain"]),
        " M \"crates/demo/tests/red case.rs\""
    );
    assert_eq!(
        c.git(&["log", "-1", "--format=%s"]),
        "test: RED for item 002"
    );
    let rows = journal(&c);
    assert_eq!(rows.last().unwrap()["phase"], "red");
    assert_eq!(rows.last().unwrap()["attempt"], 2);
    assert_eq!(rows.last().unwrap()["result"], "refused");
}
