include!("fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use serde_json::Value;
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
fn value(out: &Output, stderr: &str) -> Value {
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(text(&out.stderr), stderr);
    assert!(out.stdout.ends_with(b"\n"));
    serde_json::from_slice(&out.stdout).expect("one JSON document")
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

const REAL_OUTSIDE: &str = concat!(
    r#"{"median_ms":1289769,"median_items":1,"left_out_open":0,"left_out_merge_wait_unknown":0,"effort_not_measured":""#,
    me!(),
    r#" knows when an item stopped and when it moved again, not when a person worked","items":[{"item":"017","waits":[{"kind":"stop","phase":"fix","attempt":1,"result":"refused","lock":null,"from":"2026-12-06T23:15:09.231Z","until":"2026-12-06T23:36:39.000Z","ended_by":"merge","ms":1289769},{"kind":"merge","phase":null,"attempt":null,"result":null,"lock":"2f681901527c","from":"2026-12-06T23:33:06.000Z","until":"2026-12-06T23:36:39.000Z","ended_by":"merge","ms":213000}],"waited_ms":1289769,"open":0,"merge_waits_unknown":0,"outside_actions":{"merges":1,"reruns":0,"hand_repairs":0},"orq_actions":{"sessions":3,"repairs":0}}]}"#
);
const EDGE_OUTSIDE: &str = concat!(
    r#"{"median_ms":null,"median_items":0,"left_out_open":0,"left_out_merge_wait_unknown":0,"effort_not_measured":""#,
    me!(),
    r#" knows when an item stopped and when it moved again, not when a person worked","items":[{"item":"901","waits":[{"kind":"stop","phase":"fix","attempt":1,"result":"failed","lock":null,"from":"2026-12-06T10:12:30.500Z","until":"2026-12-06T10:20:00.000Z","ended_by":"rerun","ms":449500}],"waited_ms":449500,"open":0,"merge_waits_unknown":0,"outside_actions":{"merges":0,"reruns":1,"hand_repairs":0},"orq_actions":{"sessions":6,"repairs":0}}]}"#
);
const OPEN_OUTSIDE: &str = concat!(
    r#"{"median_ms":null,"median_items":0,"left_out_open":1,"left_out_merge_wait_unknown":0,"effort_not_measured":""#,
    me!(),
    r#" knows when an item stopped and when it moved again, not when a person worked","items":[{"item":"017","waits":[{"kind":"stop","phase":"fix","attempt":1,"result":"refused","lock":null,"from":"2026-12-06T23:15:09.231Z","until":null,"ended_by":"open","ms":null}],"waited_ms":0,"open":1,"merge_waits_unknown":0,"outside_actions":{"merges":0,"reruns":0,"hand_repairs":0},"orq_actions":{"sessions":3,"repairs":0}}]}"#
);
#[test] // AC 6: actual item 017 rows, joined only to its recorded lock.
fn real_item_json_measures_latency_and_keeps_effort_null() {
    let c = Case::new("054-real-outside");
    c.baseline();
    config(&c);
    fixture_fake(&c);
    put(&c, REAL);
    let p = c.project.to_str().unwrap();
    let v = value(&report(&c, &[p, "017", "--json"]), SN);
    assert_eq!(
        v["outside_waits"],
        serde_json::from_str::<Value>(REAL_OUTSIDE).unwrap()
    );
    assert!(v["items"][0]["human_minutes"].is_null());
}
#[test] // AC 7: edge, open, no-entry and unmeasured reads.
fn edge_and_open_wait_json_and_absent_key_gates() {
    let c = Case::new("054-edge-outside");
    c.baseline();
    config(&c);
    fixture_fake(&c);
    let j = put(&c, E);
    let p = c.project.to_str().unwrap();
    let stderr = notices(&j) + SN;
    let v = value(&report(&c, &[p, "--json"]), &stderr);
    assert_eq!(
        v["outside_waits"],
        serde_json::from_str::<Value>(EDGE_OUTSIDE).unwrap()
    );
    for i in v["items"].as_array().unwrap() {
        assert!(i["human_minutes"].is_null());
    }
    let v = value(&report(&c, &[p, "902", "--json"]), &stderr);
    assert!(v.get("outside_waits").is_none());

    let c = Case::new("054-open-outside");
    c.baseline();
    config(&c);
    fixture_fake(&c);
    put(&c, REAL);
    let f: Vec<_> = FX.lines().collect();
    let changed = f[2]
        .replace("\"state\":\"merged\"", "\"state\":\"closed\"")
        .replace("\"merge_at\":1796600199", "\"merge_at\":null");
    let mut f = f;
    f[2] = &changed;
    fs::write(c.root.join("fx.jsonl"), f.join("\n") + "\n").unwrap();
    let p = c.project.to_str().unwrap();
    let v = value(&report(&c, &[p, "017", "--json"]), SN);
    assert_eq!(
        v["outside_waits"],
        serde_json::from_str::<Value>(OPEN_OUTSIDE).unwrap()
    );

    for configured in [false, true] {
        let c = Case::new("054-unmeasured-outside");
        c.baseline();
        if configured {
            config(&c);
        }
        put(&c, REAL);
        let p = c.project.to_str().unwrap();
        let out = report(&c, &[p, "017", "--json"]);
        let v = value(&out, "");
        assert!(v.get("outside_waits").is_none());
        assert!(!text(&out.stdout).contains("outside_waits"));
    }
}
