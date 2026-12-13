#![allow(dead_code)] // Locked item 012 helpers copied unchanged.
use serde_json::{Value, json};
use shipmaster_adapter_journal::JournalFiles;
use shipmaster_core::*;
use std::fs;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
const R: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const L: &str = ".shipcraft/locks/66a3beb6a1da.json";
const ID: &str = "00000000-0000-0000-0000-000000000000";
struct Case {
    root: PathBuf,
}
impl Case {
    fn new(name: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "item012-{name}-{}-{stamp}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).unwrap();
        Self {
            root: root.canonicalize().unwrap(),
        }
    }
    fn dir(&self, name: &str) -> PathBuf {
        let p = self.root.join(name);
        fs::create_dir(&p).unwrap();
        p
    }
}
impl Drop for Case {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).expect("remove only this case's folder");
    }
}
fn t(n: u64) -> Timestamp {
    Timestamp::from_unix_millis(1796565787119 + n)
}
fn role(codex: bool) -> Role {
    Role {
        agent: if codex { "codex" } else { "claude" }.into(),
        model: codex.then(|| "gpt-6.1-sol".into()),
        effort: codex.then(|| "medium".into()),
    }
}
fn start(item: &str, phase: Phase, at: u64) -> JournalRow {
    JournalRow::Start(AttemptStart::new(
        AttemptKey::new(item, phase, 1),
        &role(phase == Phase::Red),
        t(at),
        "none",
    ))
}
fn rows() -> Vec<JournalRow> {
    vec![
        start("002", Phase::Red, 1),
        JournalRow::End(
            AttemptEnd::new(
                AttemptKey::new("002", Phase::Red, 1),
                t(2),
                AttemptResult::Ok,
            )
            .with_session(
                &SessionEnd::new(Some(0), false)
                    .with_session_id(ID)
                    .with_tokens(Tokens::new(181037, 154368, 0, 868, 143)),
            )
            .with_lock(L)
            .with_red_commit(Sha::parse(R).unwrap()),
        ),
        start("901", Phase::Green, 3),
        JournalRow::End(
            AttemptEnd::new(
                AttemptKey::new("901", Phase::Green, 1),
                t(4),
                AttemptResult::Failed,
            )
            .with_session(&SessionEnd::new(None, true).with_cost_usd(0.5826468)),
        ),
        JournalRow::Start(
            AttemptStart::new(
                AttemptKey::new("002", Phase::Green, 1),
                &role(false),
                t(5),
                "none",
            )
            .with_red_commit(Sha::parse(R).unwrap())
            .with_lock(L),
        ),
    ]
}
fn start_json(item: &str, phase: &str, at: u64) -> Value {
    let codex = phase == "red";
    json!({"v":1,"kind":"start","item":item,"phase":phase,"attempt":1,"agent":if codex{"codex"}else{"claude"},"model":if codex{Some("gpt-6.1-sol")}else{None},"effort":if codex{Some("medium")}else{None},"at":t(at).to_string(),"pack":"none","red_commit":null,"lock":null})
}
fn end_json(item: &str, phase: &str, at: u64, result: &str) -> Value {
    json!({"v":1,"kind":"end","item":item,"phase":phase,"attempt":1,"at":t(at).to_string(),"result":result,"exit":null,"timed_out":false,"session":null,"tokens":{"input":0,"cache_read":0,"cache_write":0,"output":0,"reasoning":0},"cost_usd":null,"red_commit":null,"lock":null})
}
fn values() -> Vec<Value> {
    let mut red = end_json("002", "red", 2, "ok");
    red["exit"] = json!(0);
    red["session"] = json!(ID);
    red["tokens"] =
        json!({"input":181037,"cache_read":154368,"cache_write":0,"output":868,"reasoning":143});
    red["red_commit"] = json!(R);
    red["lock"] = json!(L);
    let mut failed = end_json("901", "green", 4, "failed");
    failed["timed_out"] = json!(true);
    failed["cost_usd"] = json!(0.5826468);
    let mut green = start_json("002", "green", 5);
    green["red_commit"] = json!(R);
    green["lock"] = json!(L);
    vec![
        start_json("002", "red", 1),
        red,
        start_json("901", "green", 3),
        failed,
        green,
    ]
}
fn path(d: &Path) -> PathBuf {
    d.join("orq/journal.jsonl")
}
fn read_values(p: &Path) -> Vec<Value> {
    let text = fs::read_to_string(p).unwrap();
    assert!(text.is_empty() || text.ends_with('\n'));
    text.lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect()
}
fn write_lines(d: &Path, lines: &[String]) -> PathBuf {
    fs::create_dir_all(d.join("orq")).unwrap();
    let p = path(d);
    fs::write(&p, lines.join("\n")).unwrap();
    p
}
fn failed<T: std::fmt::Debug>(r: Result<T, ToolError>, what: &str, prefix: &str, contains: &str) {
    match r {
        Err(ToolError::Failed { what: w, detail }) => {
            assert_eq!(w, what);
            assert!(detail.starts_with(prefix), "{detail:?}");
            assert!(detail.contains(contains), "{detail:?}");
        }
        other => panic!("expected {what} failure, got {other:?}"),
    }
}

#[test] // criterion 17
fn fix_rows_write_exact_optional_keys_roundtrip_and_skip_bad_values() {
    let c = Case::new("fix-schema");
    let d = c.dir("common");
    let j = JournalFiles::new();
    j.open(&d).unwrap();
    let h = Sha::parse(&"b".repeat(40)).unwrap();
    let f = Sha::parse(&"f".repeat(40)).unwrap();
    let start = AttemptStart::new(
        AttemptKey::new("002", Phase::Fix, 1),
        &role(false),
        t(1),
        "none",
    )
    .with_lock(L)
    .with_fix(FixReason::Ci, h);
    let end = AttemptEnd::new(
        AttemptKey::new("002", Phase::Fix, 1),
        t(2),
        AttemptResult::Ok,
    )
    .with_fix_commit(f);
    let rows = vec![
        JournalRow::Start(start),
        JournalRow::End(end),
        rows()[0].clone(),
    ];
    for row in &rows {
        j.append(row).unwrap();
    }
    let mut vs = start_json("002", "fix", 1);
    vs["lock"] = json!(L);
    vs["reason"] = json!("ci");
    vs["head"] = json!(h.as_str());
    let mut ve = end_json("002", "fix", 2, "ok");
    ve["fix_commit"] = json!(f.as_str());
    assert_eq!(
        read_values(&path(&d)),
        vec![vs.clone(), ve.clone(), values()[0].clone()]
    );
    assert_eq!(JournalFiles::new().open(&d).unwrap().rows(), rows);
    let d2 = c.dir("bad");
    let mut missing = vs.clone();
    missing.as_object_mut().unwrap().remove("reason");
    let mut lint = vs.clone();
    lint["reason"] = json!("lint");
    let mut head = vs;
    head["head"] = json!("zz");
    let mut commit = ve.clone();
    commit["fix_commit"] = json!("zz");
    ve["fix_commit"] = Value::Null;
    write_lines(
        &d2,
        &[
            missing.to_string(),
            lint.to_string(),
            head.to_string(),
            commit.to_string(),
            ve.to_string(),
            String::new(),
        ],
    );
    let got = JournalFiles::new().open(&d2).unwrap();
    assert_eq!(got.skipped(), [1, 2, 3, 4]);
    assert_eq!(got.rows().len(), 1);
    let JournalRow::End(end) = &got.rows()[0] else {
        panic!("end")
    };
    assert_eq!(end.fix_commit(), None);
}
