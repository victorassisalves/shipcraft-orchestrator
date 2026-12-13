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
            "item018-{name}-{}-{stamp}-{}",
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

fn pk() -> Pack {
    Pack::new(
        PackKind::Green,
        &ItemSpec::new("002", "A title", Lane::Behavior, Some("fn run();")),
        "docs/items/item-002-rounds-and-sha.md",
    )
    .with_rules("# rules\n")
}
#[test] // 17: repeat write and a planted destination symlink.
fn keep_writes_exact_pack_atomically_and_replaces_link_without_following() {
    let c = Case::new("store");
    let d = c.dir("common");
    let p = pk();
    let j = JournalFiles::new();
    let expected = d.join(format!("orq/items/002/packs/{}.txt", p.version()));
    assert_eq!(j.keep(&d, "002", &p), Ok(expected.clone()));
    let bytes = fs::read(&expected).unwrap();
    assert_eq!(bytes, p.text().as_bytes());
    assert_eq!(j.keep(&d, "002", &p), Ok(expected.clone()));
    assert_eq!(fs::read(&expected).unwrap(), bytes);
    assert_eq!(fs::read_dir(expected.parent().unwrap()).unwrap().count(), 1);
    let e = c.dir("link");
    let target = e.join("target");
    fs::write(&target, b"T").unwrap();
    let dest = e.join(format!("orq/items/002/packs/{}.txt", p.version()));
    fs::create_dir_all(dest.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(&target, &dest).unwrap();
    assert_eq!(j.keep(&e, "002", &p), Ok(dest.clone()));
    assert_eq!(fs::read(&target).unwrap(), b"T");
    assert!(fs::symlink_metadata(&dest).unwrap().file_type().is_file());
    assert_eq!(fs::read(&dest).unwrap(), p.text().as_bytes());
    assert_eq!(fs::read_dir(dest.parent().unwrap()).unwrap().count(), 1);
}
#[test] // 17 boundary: unwritable place is a regular file, never chmod.
fn keep_rejects_bad_ids_and_reports_write_error() {
    let c = Case::new("store-errors");
    let d = c.dir("common");
    let j = JournalFiles::new();
    let p = pk();
    for id in ["", ".", "..", "a/b", "a\\b", "a\nb"] {
        let label: String = id.chars().filter(|c| !c.is_control()).collect();
        assert_eq!(
            j.keep(&d, id, &p),
            Err(ToolError::Failed {
                what: "pack".into(),
                detail: format!("item id {label} cannot name a folder")
            })
        );
    }
    assert!(!d.join("orq").exists());
    fs::create_dir(d.join("orq")).unwrap();
    fs::write(d.join("orq/items"), b"blocked").unwrap();
    failed(j.keep(&d, "002", &p), "pack", "cannot write ", ".txt");
}
#[test] // 18: exact schema, old rows, skipped malformed start guides, ignored end guides.
fn start_guides_roundtrip_and_invalid_guides_are_skipped_only_on_starts() {
    let c = Case::new("guides");
    let d = c.dir("common");
    let j = JournalFiles::new();
    j.open(&d).unwrap();
    let base = AttemptStart::new(
        AttemptKey::new("002", Phase::Green, 1),
        &role(false),
        t(1),
        "c760600c8920",
    )
    .with_red_commit(Sha::parse(R).unwrap())
    .with_lock(L);
    let s = JournalRow::Start(base.clone().with_guides(&[
        ("AGENTS.md", "c760600c8920"),
        (".shipcraft/briefs/green.md", "620a1b74df7b"),
    ]));
    j.append(&s).unwrap();
    let v = json!({"v":1,"kind":"start","item":"002","phase":"green","attempt":1,"agent":"claude","model":null,"effort":null,"at":t(1).to_string(),"pack":"c760600c8920","red_commit":R,"lock":L,"guides":{".shipcraft/briefs/green.md":"620a1b74df7b","AGENTS.md":"c760600c8920"}});
    assert_eq!(read_values(&path(&d)), vec![v.clone()]);
    let got = JournalFiles::new().open(&d).unwrap();
    assert_eq!(got.rows(), std::slice::from_ref(&s));
    assert!(got.skipped().is_empty());
    let d2 = c.dir("old");
    let old = JournalRow::Start(base);
    let oldj = JournalFiles::new();
    oldj.open(&d2).unwrap();
    oldj.append(&old).unwrap();
    assert!(read_values(&path(&d2))[0].get("guides").is_none());
    assert_eq!(JournalFiles::new().open(&d2).unwrap().rows(), [old]);
    let mut string = v.clone();
    string["guides"] = json!("x");
    let mut number = v.clone();
    number["guides"] = json!({"AGENTS.md":1});
    let mut end = end_json("002", "green", 2, "ok");
    end["guides"] = json!(false);
    write_lines(
        &d,
        &[
            v.to_string(),
            string.to_string(),
            number.to_string(),
            end.to_string(),
            String::new(),
        ],
    );
    let got = JournalFiles::new().open(&d).unwrap();
    assert_eq!(got.skipped(), [2, 3]);
    assert_eq!(
        got.rows(),
        [
            s,
            JournalRow::End(AttemptEnd::new(
                AttemptKey::new("002", Phase::Green, 1),
                t(2),
                AttemptResult::Ok
            ))
        ]
    );
}
