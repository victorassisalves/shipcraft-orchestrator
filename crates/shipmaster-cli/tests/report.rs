include!("fixtures/me.rs");

// Literal acceptance examples from item 019.
const TEXT_E: &str = concat!(
    me!(),
    r#" report: journal <path>
"#,
    me!(),
    r#" report: items 2, attempts 8, skipped lines 4, 9
item 901: red attempts 2, green attempts 2, fix attempts 3; "#,
    me!(),
    r#" fix rounds: ci 1, review 1
  red 1: codex (gpt-6.1-sol, effort medium); interrupted; attempt time unknown; cost unknown; tokens not reported
  red 2: codex (gpt-6.1-sol, effort medium); ok; attempt time 1m 00s; cost unknown; tokens input 100, cache_read 40, cache_write 0, output 10, reasoning 2
  green 1: claude; ok; attempt time unknown; cost $0.25; tokens input 5, cache_read 1000, cache_write 200, output 50, reasoning 7
  fix 1 (ci at bbbbbbbbbbbb): claude; failed; attempt time 2m 30s; cost $0.20; tokens input 3, cache_read 300, cache_write 30, output 20, reasoning 4
  fix 2 (ci at bbbbbbbbbbbb): claude; ok; attempt time 1m 00s; cost $0.10; tokens input 2, cache_read 200, cache_write 20, output 10, reasoning 1
  fix 3 (review at cccccccccccc): claude; open since 2026-12-06T10:30:00.000Z
  green 2: no start row; ok; attempt time unknown; cost unknown; tokens input 1, cache_read 10, cache_write 1, output 1, reasoning 0
  phase red: attempts 2 (ok 1, interrupted 1); attempt time 1m 00s for 1 of 2 attempts; cost unknown for 0 of 2 attempts; tokens codex input 100, cache_read 40, cache_write 0, output 10, reasoning 2
  phase green: attempts 2 (ok 2); attempt time unknown for 0 of 2 attempts; cost $0.25 for 1 of 2 attempts; tokens claude input 5, cache_read 1000, cache_write 200, output 50, reasoning 7; unknown input 1, cache_read 10, cache_write 1, output 1, reasoning 0
  phase fix: attempts 3 (ok 1, failed 1, open 1); attempt time 3m 30s for 2 of 2 attempts; cost $0.30 for 2 of 2 attempts; tokens claude input 5, cache_read 500, cache_write 50, output 30, reasoning 5
  ci fix round at bbbbbbbbbbbb: fix attempts 2, last fix ok, fix commit cccccccccccc
  review fix round at cccccccccccc: fix attempts 1, last fix open
  locks "#,
    me!(),
    r#" recorded: .shipcraft/locks/66a3beb6a1da.json
  total: attempts 7 (ok 4, failed 1, interrupted 1, open 1); attempt time 4m 30s for 3 of 6 attempts; cost $0.55 for 3 of 6 attempts; tokens codex input 100, cache_read 40, cache_write 0, output 10, reasoning 2; claude input 10, cache_read 1500, cache_write 250, output 80, reasoning 12; unknown input 1, cache_read 10, cache_write 1, output 1, reasoning 0
  human minutes: not measured
item 902: red attempts 0, green attempts 1, fix attempts 0; "#,
    me!(),
    r#" fix rounds: ci 0, review 0
  green 1: claude; ok; attempt time 2m 20s; cost $0.50; tokens input 4, cache_read 400, cache_write 40, output 40, reasoning 4
  phase green: attempts 1 (ok 1); attempt time 2m 20s for 1 of 1 attempts; cost $0.50 for 1 of 1 attempts; tokens claude input 4, cache_read 400, cache_write 40, output 40, reasoning 4
  locks "#,
    me!(),
    r#" recorded: none
  total: attempts 1 (ok 1); attempt time 2m 20s for 1 of 1 attempts; cost $0.50 for 1 of 1 attempts; tokens claude input 4, cache_read 400, cache_write 40, output 40, reasoning 4
  human minutes: not measured
not measured: human minutes: the journal records no person's action; the merge, a round run by hand and the time between runs have no row
not measured: sessions with no row: the review sessions shipcraft pr starts ("#,
    me!(),
    r#" runs shipcraft pr but writes no row for it), CI, and a RED, GREEN or fix run by hand, so their time, tokens and cost are in none of these sums
not measured: items delivered without "#,
    me!(),
    r#" run: they have no row and are not listed, unless a person recorded them with shipmaster close
not measured: rounds outside "#,
    me!(),
    r#": a CI or review return handled by hand, and a shipcraft red run by hand (a new lock or --redo), write no row; shipcraft report counts review rounds per PR and redos per lock
not measured: a round that reached its cap: "#,
    me!(),
    r#" starts no session for it and writes no row
not measured: cost of attempts with no cost_usd: codex reports none, and "#,
    me!(),
    r#" keeps no price table; claude's cost_usd is claude's own estimate at list price, not a bill
not measured: tokens across agents, and tokens "#,
    me!(),
    r#" could not read: codex's input includes its cache reads and claude's does not, so the report sums tokens per agent only; a session that timed out, failed before its result or never started is recorded with 0 tokens, so a 0 may mean not reported
not measured: lead time and finished items: the journal has no row for the PR, CI, review or the waits for them, and this report does not use the time of a merged row"#
);

const TEXT_REAL_017: &str = concat!(
    me!(),
    r#" report: journal <path>
"#,
    me!(),
    r#" report: items 1, attempts 3, skipped lines none
item 017: red attempts 1, green attempts 1, fix attempts 1; "#,
    me!(),
    r#" fix rounds: ci 0, review 1
  red 1: codex (gpt-6.1-sol, effort medium); ok; attempt time 9m 22s; cost unknown; tokens input 1732101, cache_read 1653376, cache_write 0, output 19709, reasoning 2726
  green 1: claude; ok; attempt time 11m 45s; cost $7.76; tokens input 76, cache_read 6375154, cache_write 198380, output 30394, reasoning 9902
  fix 1 (review at a199a10cdcee): claude; refused; attempt time 28s; cost $0.63; tokens input 10, cache_read 327145, cache_write 65204, output 2007, reasoning 683
  phase red: attempts 1 (ok 1); attempt time 9m 22s for 1 of 1 attempts; cost unknown for 0 of 1 attempts; tokens codex input 1732101, cache_read 1653376, cache_write 0, output 19709, reasoning 2726
  phase green: attempts 1 (ok 1); attempt time 11m 45s for 1 of 1 attempts; cost $7.76 for 1 of 1 attempts; tokens claude input 76, cache_read 6375154, cache_write 198380, output 30394, reasoning 9902
  phase fix: attempts 1 (refused 1); attempt time 28s for 1 of 1 attempts; cost $0.63 for 1 of 1 attempts; tokens claude input 10, cache_read 327145, cache_write 65204, output 2007, reasoning 683
  review fix round at a199a10cdcee: fix attempts 1, last fix refused
  locks "#,
    me!(),
    r#" recorded: .shipcraft/locks/2f681901527c.json
  total: attempts 3 (ok 2, refused 1); attempt time 21m 36s for 3 of 3 attempts; cost $8.39 for 2 of 3 attempts; tokens codex input 1732101, cache_read 1653376, cache_write 0, output 19709, reasoning 2726; claude input 86, cache_read 6702299, cache_write 263584, output 32401, reasoning 10585
  human minutes: not measured
not measured: human minutes: the journal records no person's action; the merge, a round run by hand and the time between runs have no row
not measured: sessions with no row: the review sessions shipcraft pr starts ("#,
    me!(),
    r#" runs shipcraft pr but writes no row for it), CI, and a RED, GREEN or fix run by hand, so their time, tokens and cost are in none of these sums
not measured: items delivered without "#,
    me!(),
    r#" run: they have no row and are not listed, unless a person recorded them with shipmaster close
not measured: rounds outside "#,
    me!(),
    r#": a CI or review return handled by hand, and a shipcraft red run by hand (a new lock or --redo), write no row; shipcraft report counts review rounds per PR and redos per lock
not measured: a round that reached its cap: "#,
    me!(),
    r#" starts no session for it and writes no row
not measured: cost of attempts with no cost_usd: codex reports none, and "#,
    me!(),
    r#" keeps no price table; claude's cost_usd is claude's own estimate at list price, not a bill
not measured: tokens across agents, and tokens "#,
    me!(),
    r#" could not read: codex's input includes its cache reads and claude's does not, so the report sums tokens per agent only; a session that timed out, failed before its result or never started is recorded with 0 tokens, so a 0 may mean not reported
not measured: lead time and finished items: the journal has no row for the PR, CI, review or the waits for them, and this report does not use the time of a merged row"#
);

const UNMEASURED: &[&str] = &[
    "human minutes: the journal records no person's action; the merge, a round run by hand and the time between runs have no row",
    concat!(
        "sessions with no row: the review sessions shipcraft pr starts (",
        me!(),
        " runs shipcraft pr but writes no row for it), CI, and a RED, GREEN or fix run by hand, so their time, tokens and cost are in none of these sums"
    ),
    concat!(
        "items delivered without ",
        me!(),
        " run: they have no row and are not listed, unless a person recorded them with shipmaster close"
    ),
    concat!(
        "rounds outside ",
        me!(),
        ": a CI or review return handled by hand, and a shipcraft red run by hand (a new lock or --redo), write no row; shipcraft report counts review rounds per PR and redos per lock"
    ),
    concat!(
        "a round that reached its cap: ",
        me!(),
        " starts no session for it and writes no row"
    ),
    concat!(
        "cost of attempts with no cost_usd: codex reports none, and ",
        me!(),
        " keeps no price table; claude's cost_usd is claude's own estimate at list price, not a bill"
    ),
    concat!(
        "tokens across agents, and tokens ",
        me!(),
        " could not read: codex's input includes its cache reads and claude's does not, so the report sums tokens per agent only; a session that timed out, failed before its result or never started is recorded with 0 tokens, so a 0 may mean not reported"
    ),
    "lead time and finished items: the journal has no row for the PR, CI, review or the waits for them, and this report does not use the time of a merged row",
];

#[path = "fixtures/run_support.rs"]
#[allow(dead_code)]
mod support;
use serde_json::{Value, json};
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::Output;
use support::{Case, text};
const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));
const E: &str = include_str!("fixtures/journal-numbers.jsonl");
const REAL: &str = include_str!("fixtures/journal-real.jsonl");
const H: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const F: &str = "cccccccccccccccccccccccccccccccccccccccc";
const L: &str = ".shipcraft/locks/66a3beb6a1da.json";
fn common(c: &Case) -> PathBuf {
    PathBuf::from(c.git_ok(
        &c.project,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    ))
}
fn put(c: &Case, bytes: &str) -> PathBuf {
    let j = common(c).join("orq/journal.jsonl");
    fs::create_dir_all(j.parent().unwrap()).unwrap();
    fs::write(&j, bytes).unwrap();
    j
}
fn invoke(c: &Case, args: &[&str]) -> Output {
    fs::create_dir_all(c.root.join("tmp")).unwrap();
    let mut cmd = c.clean_command(Path::new(BIN), &c.project);
    cmd.args(args)
        .env("PATH", c.root.join("tools"))
        .env("TMPDIR", c.root.join("tmp"));
    for (key, _) in std::env::vars_os() {
        let name = key.to_string_lossy();
        if name.starts_with("GH_") || name.starts_with("GITHUB_") {
            cmd.env_remove(key);
        }
    }
    cmd.output().unwrap()
}
fn report(c: &Case, args: &[&str]) -> Output {
    let mut all = vec!["report"];
    all.extend_from_slice(args);
    invoke(c, &all)
}
fn notices(j: &Path) -> String {
    format!(
        "{me}: journal: skipped line 4 of {}: not a row {me} reads\n{me}: journal: skipped line 9 of {}: not a row {me} reads\n",
        j.display(),
        j.display(),
        me = me!()
    )
}
fn successful(out: &Output, stdout: &str, stderr: &str) {
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(text(&out.stdout), stdout);
    assert_eq!(text(&out.stderr), stderr);
}
fn refused(out: &Output, want: &str) {
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    assert_eq!(text(&out.stderr), format!("{want}\n"));
}
fn names(path: &Path) -> Vec<String> {
    let mut names = fs::read_dir(path)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect::<Vec<_>>();
    names.sort();
    names
}
#[test] // 9: exact text/notices under an exclusive lock and no journal/lock writes.
fn report_text_reads_locked_journal_without_writes() {
    let c = Case::new("019-text");
    c.baseline();
    let j = put(&c, E);
    let lock_path = j.parent().unwrap().join("run.lock");
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(&lock_path)
        .unwrap();
    lock.try_lock().unwrap();
    let out = report(&c, &[c.project.to_str().unwrap()]);
    successful(
        &out,
        &format!("{}\n", TEXT_E.replace("<path>", j.to_str().unwrap())),
        &notices(&j),
    );
    assert_eq!(fs::read(&j).unwrap(), E.as_bytes());
    assert_eq!(names(j.parent().unwrap()), ["journal.jsonl", "run.lock"]);
    assert_eq!(fs::read(&lock_path).unwrap(), b"");
    let second = OpenOptions::new()
        .read(true)
        .write(true)
        .open(&lock_path)
        .unwrap();
    assert!(matches!(
        second.try_lock(),
        Err(std::fs::TryLockError::WouldBlock)
    ));
}
#[test] // 10: real pilot values; linked worktree must resolve the same common journal.
fn report_real_rows_from_main_and_linked_worktree() {
    let c = Case::new("019-real");
    c.baseline();
    let j = put(&c, REAL);
    let want = format!("{}\n", TEXT_REAL_017.replace("<path>", j.to_str().unwrap()));
    successful(
        &report(&c, &[c.project.to_str().unwrap(), "017"]),
        &want,
        "",
    );
    let w = c.root.join("project with spaces.orq/item-017");
    c.git_ok(
        &c.project,
        &["worktree", "add", "-b", "item/017-x", w.to_str().unwrap()],
    );
    successful(&report(&c, &[w.to_str().unwrap(), "017"]), &want, "");
    assert_eq!(fs::read(&j).unwrap(), REAL.as_bytes());
}
fn token(agent: Option<&str>, values: [u64; 5]) -> Value {
    json!({"agent":agent,"input":values[0],"cache_read":values[1],"cache_write":values[2],"output":values[3],"reasoning":values[4]})
}
fn s902() -> Value {
    json!({"attempts":1,"open":0,"closed":1,"results":{"ok":1,"wrong_test":0,"refused":0,"failed":0,"interrupted":0},"timed":1,"wall_ms":140000,"cost_known":1,"cost_usd":0.5,"tokens":[token(Some("claude"),[4,400,40,40,4])]})
}
fn json_result(out: &Output, j: &Path) -> Value {
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(text(&out.stderr), notices(j));
    assert!(out.stdout.ends_with(b"\n"));
    serde_json::from_slice(&out.stdout).expect("stdout must be exactly one JSON document")
}
#[test] // 11: exact JSON examples, nulls, per-agent sums and a repeated flag anywhere.
fn report_json_contains_attempts_sums_rounds_and_filtered_items() {
    let c = Case::new("019-json");
    c.baseline();
    let j = put(&c, E);
    let p = c.project.to_str().unwrap();
    let v = json_result(&report(&c, &[p, "--json"]), &j);
    assert_eq!(v["schema"], concat!(json_name!(), "-report"));
    assert_eq!(v["version"], 1);
    assert_eq!(v["journal"], j.to_str().unwrap());
    assert_eq!(v["skipped_lines"], json!([4, 9]));
    assert_eq!(v["not_measured"], json!(UNMEASURED));
    let items = v["items"].as_array().unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0]["item"], "901");
    let mut green902 = s902();
    green902["phase"] = json!("green");
    assert_eq!(
        items[1],
        json!({"item":"902","delivered":null,"human_minutes":null,"attempts":[{"phase":"green","attempt":1,"agent":"claude","model":null,"effort":null,"pack":"none","guides":null,"reason":null,"head":null,"locks":[],"started":"2026-12-06T10:01:00.000Z","ended":"2026-12-06T10:03:20.000Z","result":"ok","wall_ms":140000,"tokens":{"input":4,"cache_read":400,"cache_write":40,"output":40,"reasoning":4},"cost_usd":0.5,"fix_commit":null}],"phases":[green902],"rounds":[],"ci_fix_rounds":0,"review_fix_rounds":0,"locks":[],"total":s902()})
    );
    let i = &items[0];
    assert_eq!(i["human_minutes"], Value::Null);
    let attempts = i["attempts"].as_array().unwrap();
    assert_eq!(attempts.len(), 7);
    assert_eq!(attempts[0]["phase"], "red");
    assert_eq!(attempts[0]["attempt"], 1);
    assert_eq!(attempts[0]["result"], "interrupted");
    assert_eq!(attempts[0]["agent"], "codex");
    for key in ["wall_ms", "tokens", "cost_usd"] {
        assert_eq!(attempts[0].get(key), Some(&Value::Null), "{key}");
    }
    assert_eq!(attempts[1]["result"], "ok");
    assert_eq!(attempts[1]["locks"], json!([L]));
    assert_eq!(attempts[2]["pack"], "c760600c8920");
    assert_eq!(attempts[2]["guides"], json!({"AGENTS.md":"b063d404f141"}));
    assert_eq!(attempts[2]["locks"], json!([L]));
    assert_eq!(attempts[2].get("wall_ms"), Some(&Value::Null));
    assert_eq!(attempts[2]["cost_usd"], 0.25);
    assert_eq!(attempts[5]["reason"], "review");
    assert_eq!(attempts[5]["head"], F);
    for key in ["result", "ended", "tokens"] {
        assert_eq!(attempts[5].get(key), Some(&Value::Null), "{key}");
    }
    for key in ["agent", "model", "effort", "pack", "guides", "started"] {
        assert_eq!(attempts[6].get(key), Some(&Value::Null), "{key}");
    }
    assert_eq!(attempts[6]["locks"], json!([]));
    assert_eq!(attempts[6]["result"], "ok");
    assert_eq!(
        i["rounds"],
        json!([{"reason":"ci","head":H,"attempts":2,"last":"ok","fix_commit":F},{"reason":"review","head":F,"attempts":1,"last":null,"fix_commit":null}])
    );
    assert_eq!(i["ci_fix_rounds"], 1);
    assert_eq!(i["review_fix_rounds"], 1);
    assert_eq!(i["locks"], json!([L]));
    let phases = i["phases"].as_array().unwrap();
    assert_eq!(phases.len(), 3);
    assert_eq!(
        phases
            .iter()
            .map(|s| s["phase"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["red", "green", "fix"]
    );
    assert_eq!(phases[0]["cost_known"], 0);
    assert_eq!(phases[0].get("cost_usd"), Some(&Value::Null));
    assert_eq!(phases[1]["timed"], 0);
    assert_eq!(phases[1].get("wall_ms"), Some(&Value::Null));
    assert_eq!(
        phases[1]["tokens"],
        json!([
            token(Some("claude"), [5, 1000, 200, 50, 7]),
            token(None, [1, 10, 1, 1, 0])
        ])
    );
    let mut fix = phases[2].clone();
    let cost = fix.as_object_mut().unwrap().remove("cost_usd").unwrap();
    assert!((cost.as_f64().unwrap() - 0.3).abs() < 1e-9);
    assert_eq!(
        fix,
        json!({"phase":"fix","attempts":3,"open":1,"closed":2,"results":{"ok":1,"wrong_test":0,"refused":0,"failed":1,"interrupted":0},"timed":2,"wall_ms":210500,"cost_known":2,"tokens":[token(Some("claude"),[5,500,50,30,5])]})
    );
    let mut total = i["total"].clone();
    let cost = total.as_object_mut().unwrap().remove("cost_usd").unwrap();
    assert!((cost.as_f64().unwrap() - 0.55).abs() < 1e-9);
    assert_eq!(
        total,
        json!({"attempts":7,"open":1,"closed":6,"results":{"ok":4,"wrong_test":0,"refused":0,"failed":1,"interrupted":1},"timed":3,"wall_ms":270500,"cost_known":3,"tokens":[token(Some("codex"),[100,40,0,10,2]),token(Some("claude"),[10,1500,250,80,12]),token(None,[1,10,1,1,0])]})
    );
    let filtered = json_result(&report(&c, &["--json", p, "901", "--json"]), &j);
    assert_eq!(filtered["items"], json!([items[0].clone()]));
    assert_eq!(filtered["skipped_lines"], json!([4, 9]));
}
#[test] // 12: absent journal in text and JSON, without creating the orq folder.
fn missing_journal_refuses_without_creating_it() {
    let c = Case::new("019-missing");
    c.baseline();
    let dir = common(&c).join("orq");
    let j = dir.join("journal.jsonl");
    let p = c.project.to_str().unwrap();
    let want = format!(
        "{me} refused: no attempt journal at {}\nWhy: {me} run writes the journal when it starts an item in this repository, and no {me} run has started one here\nNext: start an item with {me} run, then run {me} report {p} again",
        j.display(),
        me = me!()
    );
    refused(&report(&c, &[p]), &want);
    assert!(!dir.exists());
    let out = report(&c, &[p, "--json"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stderr.is_empty(), "{out:?}");
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["schema"], concat!(json_name!(), "-error"));
    assert_eq!(v["command"], "report");
    assert_eq!(v["code"], "journal_missing");
    assert_eq!(v["text"], want);
    assert!(!dir.exists());
}
#[test] // 12: unknown exact item suppresses skipped notices; non-repository stays empty.
fn unknown_item_and_non_repository_refuse() {
    let c = Case::new("019-refusals");
    c.baseline();
    let j = put(&c, E);
    refused(
        &report(&c, &[c.project.to_str().unwrap(), "17"]),
        &format!(
            "{me} refused: no attempt of item 17 in {}\nWhy: the journal holds attempts of items 901, 902\nNext: give an item id as the journal writes it, or start that item with {me} run",
            j.display(),
            me = me!()
        ),
    );
    let q = c.root.join("not a repo");
    fs::create_dir(&q).unwrap();
    let out = report(&c, &[q.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stdout.is_empty());
    let lines = text(&out.stderr).lines().collect::<Vec<_>>();
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[0], concat!(me!(), " refused: git rev-parse failed"));
    assert!(lines[1].starts_with("Why: "));
    assert_eq!(
        lines[2],
        concat!(
            "Next: give ",
            me!(),
            " report the top folder of a git checkout, then run it again"
        )
    );
    assert!(fs::read_dir(&q).unwrap().next().is_none());
}
#[test] // 13: report's own usage for missing/extra positionals and unsupported flags.
fn report_argument_errors_use_report_usage_without_writes() {
    let c = Case::new("019-usage");
    c.baseline();
    let common = common(&c);
    let before = names(&common);
    let p = c.project.to_str().unwrap();
    for args in [
        vec![],
        vec![p, "901", "extra"],
        vec![p, "--bogus"],
        vec![p, "-j"],
        vec![p, "-"],
    ] {
        let out = report(&c, &args);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {out:?}");
        assert!(out.stdout.is_empty());
        assert_eq!(
            text(&out.stderr),
            concat!(
                me!(),
                ": usage: ",
                me!(),
                " report <project> [<item>] [--json]\n"
            )
        );
        assert_eq!(names(&common), before);
    }
}
#[test] // 13 passing control: the existing usage line stays byte-for-byte unchanged.
fn other_commands_keep_existing_usage() {
    let c = Case::new("019-control");
    c.baseline();
    let p = c.project.to_str().unwrap();
    for args in [vec![], vec!["frobnicate"], vec!["reports", p]] {
        let out = invoke(&c, &args);
        assert_eq!(out.status.code(), Some(2));
        assert!(out.stdout.is_empty());
        assert_eq!(
            text(&out.stderr),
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
}
