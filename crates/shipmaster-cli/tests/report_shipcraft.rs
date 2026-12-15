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

#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use serde_json::{Value, json};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Output,
};
use support::{Case, quote, text};
const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));
const E: &str = include_str!("fixtures/journal-numbers.jsonl");
const REAL: &str = include_str!("fixtures/journal-real.jsonl");
const FX: &str = include_str!("fixtures/shipcraft-report.jsonl");
const CONFIG: &str = include_str!("fixtures/shipcraft.toml");
const SN: &str = concat!(
    me!(),
    ": shipcraft report: skipped line 7: not a line ",
    me!(),
    " reads\n",
    me!(),
    ": shipcraft report: skipped line 8: not a line ",
    me!(),
    " reads\n",
    me!(),
    ": shipcraft report: skipped line 9: not a line ",
    me!(),
    " reads\n"
);
const NO_LOCK: &str = concat!(
    "  shipcraft: not measured: ",
    me!(),
    " recorded no lock for this item"
);
const NO_PR: &str = "  shipcraft pr: not measured: shipcraft report lists no merged pull request with these locks (not merged, or merged where this machine's run log did not see it)";
const E901: &str = "  shipcraft lock 66a3beb6a1da: feature; closed; redos 0; reviews passed 0, refused 0, error 0; first review approved unknown; red to merge unknown";
const USAGE2: &str = "shipcraft: error: invalid arguments: report --json; usage: shipcraft --version | shipcraft init [--lang python|node|go] [--github]";
const USAGE2B: &str =
    "     | shipcraft init --lang other --command <cmd> --glob <glob>... [--github]";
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

fn config(c: &Case) {
    c.write(".shipcraft.toml", CONFIG);
    c.git(&["add", ".shipcraft.toml"]);
    c.git(&["commit", "-m", "config"]);
}
fn fake(c: &Case, body: &str) {
    fs::write(c.root.join("fx.jsonl"), FX).unwrap();
    let path = c.root.join("tools/shipcraft");
    fs::write(
        &path,
        format!(
            "#!/bin/sh\nprintf '%s\\n%s\\n' \"$(pwd -P)\" \"$*\" >> {}\n{body}\n",
            quote(&c.root.join("shipcraft.log"))
        ),
    )
    .unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}
fn fixture_fake(c: &Case) {
    fake(
        c,
        &format!("exec /bin/cat {}", quote(&c.root.join("fx.jsonl"))),
    );
}
fn ins(text: &str, blocks: &[&str]) -> String {
    let mut blocks = blocks.iter();
    let mut out = vec![];
    for l in text.split('\n') {
        out.push(l);
        if l == "  human minutes: not measured" {
            out.push(blocks.next().unwrap());
        }
    }
    assert!(blocks.next().is_none());
    out.join("\n")
}
fn value(out: &Output, stderr: &str) -> Value {
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(text(&out.stderr), stderr);
    assert!(out.stdout.ends_with(b"\n"));
    serde_json::from_slice(&out.stdout).expect("one JSON document")
}
fn log(c: &Case) -> String {
    fs::read_to_string(c.root.join("shipcraft.log")).unwrap()
}
const SC_E: &str = concat!(
    r#"{"used":true,"measured":true,"reason":null,"skipped_lines":[7,8,9],"items":[{"item":"901","not_measured":null,"locks":[{"lock":"66a3beb6a1da","recorded":true,"not_measured":null,"change_kind":"feature","fixes_release":null,"state":"closed","redos":0,"reviews":{"passed":0,"refused":0,"error":0},"first_review_approved":null,"red_to_merge":null,"unobserved":[]}],"prs":[]},{"item":"902","not_measured":""#,
    me!(),
    r#" recorded no lock for this item","locks":[],"prs":[]}]}"#
);
const SC_REAL: &str = r#"{"used":true,"measured":true,"reason":null,"skipped_lines":[7,8,9],"items":[{"item":"017","not_measured":null,"locks":[{"lock":"2f681901527c","recorded":true,"not_measured":null,"change_kind":"feature","fixes_release":null,"state":"merged","redos":0,"reviews":{"passed":1,"refused":2,"error":0},"first_review_approved":false,"red_to_merge":2737,"unobserved":[]},{"lock":"607770c8f440","recorded":false,"not_measured":null,"change_kind":"feature","fixes_release":null,"state":"merged","redos":0,"reviews":{"passed":1,"refused":1,"error":0},"first_review_approved":false,"red_to_merge":1052,"unobserved":[]},{"lock":"dd9d9491528a","recorded":false,"not_measured":null,"change_kind":"feature","fixes_release":null,"state":"merged","redos":0,"reviews":{"passed":1,"refused":0,"error":0},"first_review_approved":true,"red_to_merge":407,"unobserved":[]}],"prs":[{"pr":24,"locks":["2f681901527c","607770c8f440","dd9d9491528a"],"rounds":3,"changes_requested":2,"first_round_approved":false,"red_to_merge":2737}]}]}"#;
const INS_REAL: &str = r#"  shipcraft lock 2f681901527c: feature; merged; redos 0; reviews passed 1, refused 2, error 0; first review approved no; red to merge 45m 37s
  shipcraft lock 607770c8f440 (not recorded for this item): feature; merged; redos 0; reviews passed 1, refused 1, error 0; first review approved no; red to merge 17m 32s
  shipcraft lock dd9d9491528a (not recorded for this item): feature; merged; redos 0; reviews passed 1, refused 0, error 0; first review approved yes; red to merge 6m 47s
  shipcraft pr 24: review rounds 3, changes requested 2, first round approved no; red to merge 45m 37s; locks 2f681901527c, 607770c8f440, dd9d9491528a"#;
fn token(agent: Option<&str>, values: [u64; 5]) -> Value {
    json!({"agent":agent,"input":values[0],"cache_read":values[1],"cache_write":values[2],"output":values[3],"reasoning":values[4]})
}
fn s902() -> Value {
    json!({"attempts":1,"open":0,"closed":1,"results":{"ok":1,"wrong_test":0,"refused":0,"failed":0,"interrupted":0},"timed":1,"wall_ms":140000,"cost_known":1,"cost_usd":0.5,"tokens":[token(Some("claude"),[4,400,40,40,4])]})
}
fn assert_item902(item: &Value) {
    let mut green902 = s902();
    green902["phase"] = json!("green");
    assert_eq!(
        *item,
        json!({"item":"902","delivered":null,"human_minutes":null,"attempts":[{"phase":"green","attempt":1,"agent":"claude","model":null,"effort":null,"pack":"none","guides":null,"reason":null,"head":null,"locks":[],"started":"2026-12-06T10:01:00.000Z","ended":"2026-12-06T10:03:20.000Z","result":"ok","wall_ms":140000,"tokens":{"input":4,"cache_read":400,"cache_write":40,"output":40,"reasoning":4},"cost_usd":0.5,"fix_commit":null}],"phases":[green902],"rounds":[],"ci_fix_rounds":0,"review_fix_rounds":0,"locks":[],"total":s902()})
    );
}
fn with_outside_text(text: &str, median: &str, merged: u32, waits: &str) -> String {
    let mut out = Vec::new();
    let mut inserted = false;
    for line in text.split('\n') {
        if !inserted && line == "  human minutes: not measured" {
            out.push(waits.to_owned());
            inserted = true;
        }
        out.push(line.to_owned());
        if line.starts_with(concat!(me!(), " report: items ")) {
            out.push(format!("{me} report: waits outside {me}: median {median} over {merged} merged items; left out: 0 with an open wait, 0 merged with no wait from Shipcraft (latency, not effort; a merge wait counts from the last passed CI, so it includes the review)", me = me!()));
            out.push(
                concat!(
                    me!(),
                    " report: human minutes: not measured: ",
                    me!(),
                    " knows when an item stopped and when it moved again, not when a person worked"
                )
                .into(),
            );
        }
    }
    assert!(inserted);
    out.join("\n")
}
#[test] // 9: text on main and a linked worktree; reads the same common journal.
fn measured_text_joins_real_item_and_runs_shipcraft_once_in_each_checkout() {
    let c = Case::new("041-text-real");
    c.baseline();
    config(&c);
    fixture_fake(&c);
    let j = put(&c, REAL);
    let p = c.project.to_str().unwrap();
    let expected = with_outside_text(
        &ins(
            &TEXT_REAL_017.replace("<path>", j.to_str().unwrap()),
            &[INS_REAL],
        ),
        "21m 29s",
        1,
        concat!(
            r#"  wait outside "#,
            me!(),
            r#" 1: fix 1 refused at 2026-12-06T23:15:09.231Z, until the merge at 2026-12-06T23:36:39.000Z: 21m 29s
  wait outside "#,
            me!(),
            r#" 2: merge of lock 2f681901527c, from its last passed CI at 2026-12-06T23:33:06.000Z, until the merge at 2026-12-06T23:36:39.000Z: 3m 33s
  waits outside "#,
            me!(),
            r#": 21m 29s in all over 2 waits, overlaps counted once; open 0; merge waits unknown 0; actions outside "#,
            me!(),
            r#": merges 1, reruns 0, hand repairs 0; "#,
            me!(),
            r#" sessions 3, repairs 0"#
        ),
    ) + "\n";
    successful(&report(&c, &[p, "017"]), &expected, SN);
    assert_eq!(
        log(&c),
        format!(
            "{}\nreport --json\n",
            c.project.canonicalize().unwrap().display()
        )
    );
    let w = c.root.join("project with spaces.orq/item-017");
    fs::create_dir_all(w.parent().unwrap()).unwrap();
    let out = c.git_at(
        &c.project,
        &["worktree", "add", "-b", "item/017-x", w.to_str().unwrap()],
    );
    assert!(out.status.success(), "{out:?}");
    successful(&report(&c, &[w.to_str().unwrap(), "017"]), &expected, SN);
    assert_eq!(
        log(&c),
        format!(
            "{}\nreport --json\n{}\nreport --json\n",
            c.project.canonicalize().unwrap().display(),
            w.canonicalize().unwrap().display()
        )
    );
}
#[test] // 10: JSON adds only the top-level shipcraft key; text and notice order exact.
fn measured_edge_json_preserves_item_objects_and_text_inserts_after_human_minutes() {
    let c = Case::new("041-json-edge");
    c.baseline();
    config(&c);
    fixture_fake(&c);
    let j = put(&c, E);
    let p = c.project.to_str().unwrap();
    let stderr = notices(&j) + SN;
    let v = value(&report(&c, &[p, "--json"]), &stderr);
    assert_eq!(v["version"], 1);
    assert_eq!(v["items"].as_array().unwrap().len(), 2);
    let keys = [
        "delivered",
        "item",
        "human_minutes",
        "attempts",
        "phases",
        "rounds",
        "ci_fix_rounds",
        "review_fix_rounds",
        "locks",
        "total",
    ];
    for i in v["items"].as_array().unwrap() {
        let mut got = i
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>();
        got.sort();
        let mut want = keys;
        want.sort();
        assert_eq!(got, want);
    }
    assert_item902(&v["items"][1]);
    assert_eq!(v["shipcraft"], serde_json::from_str::<Value>(SC_E).unwrap());
    successful(
        &report(&c, &[p]),
        &(with_outside_text(
            &ins(
                &TEXT_E.replace("<path>", j.to_str().unwrap()),
                &[&format!("{E901}\n{NO_PR}"), NO_LOCK],
            ),
            "unknown",
            0,
            concat!(
                r#"  wait outside "#,
                me!(),
                r#" 1: fix 1 failed at 2026-12-06T10:12:30.500Z, until the rerun at 2026-12-06T10:20:00.000Z: 7m 29s
  waits outside "#,
                me!(),
                r#": 7m 29s in all over 1 waits, overlaps counted once; open 0; merge waits unknown 0; actions outside "#,
                me!(),
                r#": merges 0, reruns 1, hand repairs 0; "#,
                me!(),
                r#" sessions 6, repairs 0"#
            ),
        ) + "\n"),
        &stderr,
    );
}
#[test] // 10: exact real item JSON, including PR-only locks and nullable values.
fn measured_real_json_contains_all_joined_lock_and_pr_fields() {
    let c = Case::new("041-json-real");
    c.baseline();
    config(&c);
    fixture_fake(&c);
    put(&c, REAL);
    let v = value(
        &report(&c, &[c.project.to_str().unwrap(), "017", "--json"]),
        SN,
    );
    assert_eq!(
        v["shipcraft"],
        serde_json::from_str::<Value>(SC_REAL).unwrap()
    );
}
#[test] // 10 boundaries FXV and FXN: nondefaults, a lock with no row, shifted line numbers.
fn json_and_text_keep_fix_redos_errors_unobserved_and_missing_rows() {
    let c = Case::new("041-json-nondefaults");
    c.baseline();
    config(&c);
    fixture_fake(&c);
    let j = put(&c, E);
    let p = c.project.to_str().unwrap();
    let stderr = notices(&j) + SN;
    let mut f: Vec<String> = FX.lines().map(str::to_owned).collect();
    f[1] = f[1]
        .replace("\"change_kind\":\"feature\"", "\"change_kind\":\"fix\"")
        .replace(
            "\"fixes_release\":null",
            "\"fixes_release\":\"shipcraft-orchestrator-v0.9.0\"",
        )
        .replace("\"redos\":0", "\"redos\":2")
        .replace(
            "\"reviews\":{\"error\":0,\"passed\":0,\"refused\":0}",
            "\"reviews\":{\"error\":1,\"passed\":0,\"refused\":0}",
        )
        .replace("\"unobserved\":[]", "\"unobserved\":[\"red\",\"close\"]");
    fs::write(c.root.join("fx.jsonl"), f.join("\n") + "\n").unwrap();
    let out = report(&c, &[p, "901"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(text(&out.stderr), stderr);
    let text = text(&out.stdout);
    let after = text
        .split("  human minutes: not measured\n")
        .nth(1)
        .unwrap()
        .lines()
        .collect::<Vec<_>>();
    assert_eq!(
        after[..2],
        [
            "  shipcraft lock 66a3beb6a1da: fix of shipcraft-orchestrator-v0.9.0; closed; redos 2; reviews passed 0, refused 0, error 1; first review approved unknown; red to merge unknown; unobserved red, close",
            NO_PR
        ]
    );
    let suffix = TEXT_E.split_once("\nnot measured:").unwrap().1;
    assert_eq!(after[2..].join("\n"), format!("not measured:{suffix}"));
    let v = value(&report(&c, &[p, "901", "--json"]), &stderr);
    assert_eq!(
        v["shipcraft"]["items"][0]["locks"][0],
        json!({"lock":"66a3beb6a1da","recorded":true,"not_measured":null,"change_kind":"fix","fixes_release":"shipcraft-orchestrator-v0.9.0","state":"closed","redos":2,"reviews":{"passed":0,"refused":0,"error":1},"first_review_approved":null,"red_to_merge":null,"unobserved":["red","close"]})
    );
    fs::write(
        c.root.join("fx.jsonl"),
        FX.lines()
            .enumerate()
            .filter(|(i, _)| *i != 1)
            .map(|(_, l)| l)
            .collect::<Vec<_>>()
            .join("\n")
            + "\n",
    )
    .unwrap();
    let sn = concat!(
        me!(),
        ": shipcraft report: skipped line 6: not a line ",
        me!(),
        " reads\n",
        me!(),
        ": shipcraft report: skipped line 7: not a line ",
        me!(),
        " reads\n",
        me!(),
        ": shipcraft report: skipped line 8: not a line ",
        me!(),
        " reads\n"
    );
    let v = value(&report(&c, &[p, "901", "--json"]), &(notices(&j) + sn));
    assert_eq!(v["shipcraft"]["skipped_lines"], json!([6, 7, 8]));
    assert_eq!(
        v["shipcraft"]["items"][0]["locks"][0],
        json!({"lock":"66a3beb6a1da","recorded":true,"not_measured":concat!("shipcraft report has no line ", me!(), " reads for this lock"),"change_kind":null,"fixes_release":null,"state":null,"redos":null,"reviews":null,"first_review_approved":null,"red_to_merge":null,"unobserved":null})
    );
}
#[test] // 11: no real shipcraft can be found on this isolated PATH.
fn missing_shipcraft_leaves_journal_report_successful_with_explicit_reason() {
    let c = Case::new("041-missing");
    c.baseline();
    config(&c);
    let j = put(&c, REAL);
    let p = c.project.to_str().unwrap();
    successful(
        &report(&c, &[p, "017"]),
        &(ins(
            &TEXT_REAL_017.replace("<path>", j.to_str().unwrap()),
            &["  shipcraft: not measured: shipcraft is not installed or not on PATH"],
        ) + "\n"),
        "",
    );
    let v = value(&report(&c, &[p, "017", "--json"]), "");
    assert_eq!(
        v["shipcraft"],
        json!({"used":true,"measured":false,"reason":"shipcraft is not installed or not on PATH","skipped_lines":[],"items":[{"item":"017","not_measured":"shipcraft is not installed or not on PATH","locks":[],"prs":[]}]})
    );
}
#[test] // 11 boundary: a failed exit is a folded per-item reason, not a report failure.
fn failing_shipcraft_exit_is_a_reason_and_does_not_emit_process_stderr() {
    let c = Case::new("041-failed");
    c.baseline();
    config(&c);
    let j = put(&c, REAL);
    let p = c.project.to_str().unwrap();
    fs::write(c.root.join("err"), format!("{USAGE2}\n{USAGE2B}\n")).unwrap();
    fake(
        &c,
        &format!("/bin/cat {} >&2\nexit 2", quote(&c.root.join("err"))),
    );
    let line = format!(
        "  shipcraft: not measured: shipcraft report failed: exited with 2; stderr: {USAGE2} {}",
        USAGE2B.trim()
    );
    successful(
        &report(&c, &[p, "017"]),
        &(ins(
            &TEXT_REAL_017.replace("<path>", j.to_str().unwrap()),
            &[&line],
        ) + "\n"),
        "",
    );
}
#[test] // 12: the text control passes at RED; the new JSON key is still required.
fn no_config_keeps_original_text_and_never_executes_shipcraft() {
    let c = Case::new("041-no-config");
    c.baseline();
    fixture_fake(&c);
    let j = put(&c, REAL);
    let p = c.project.to_str().unwrap();
    successful(
        &report(&c, &[p, "017"]),
        &(TEXT_REAL_017.replace("<path>", j.to_str().unwrap()) + "\n"),
        "",
    );
    assert!(!c.root.join("shipcraft.log").exists());
    let v = value(&report(&c, &[p, "017", "--json"]), "");
    assert!(!c.root.join("shipcraft.log").exists());
    assert_eq!(
        v["shipcraft"],
        json!({"used":false,"measured":false,"reason":concat!("the project has no .shipcraft.toml, so ", me!(), " did not run shipcraft report"),"skipped_lines":[],"items":[]})
    );
}
#[test] // 13 control: both journal refusals happen before any Shipcraft process.
fn journal_refusals_run_no_shipcraft_even_with_config() {
    let c = Case::new("041-refusals");
    c.baseline();
    config(&c);
    fixture_fake(&c);
    let p = c.project.to_str().unwrap();
    let j = common(&c).join("orq/journal.jsonl");
    refused(
        &report(&c, &[p]),
        &format!(
            "{me} refused: no attempt journal at {}\nWhy: {me} run writes the journal when it starts an item in this repository, and no {me} run has started one here\nNext: start an item with {me} run, then run {me} report {p} again",
            j.display(),
            me = me!()
        ),
    );
    assert!(!j.parent().unwrap().exists());
    assert!(!c.root.join("shipcraft.log").exists());
    let j = put(&c, E);
    refused(
        &report(&c, &[p, "17"]),
        &format!(
            "{me} refused: no attempt of item 17 in {}\nWhy: the journal holds attempts of items 901, 902\nNext: give an item id as the journal writes it, or start that item with {me} run",
            j.display(),
            me = me!()
        ),
    );
    assert!(!c.root.join("shipcraft.log").exists());
}
