use serde_json::{Value, json};
use shipmaster_adapter_journal::JournalFiles;
use shipmaster_core::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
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

fn start(n: u32) -> AttemptStart {
    AttemptStart::new(
        AttemptKey::new("002", Phase::Red, n),
        &Role {
            agent: "codex".into(),
            model: None,
            effort: None,
        },
        Timestamp::from_unix_millis(0),
        "none",
    )
}
fn end(n: u32) -> AttemptEnd {
    AttemptEnd::new(
        AttemptKey::new("002", Phase::Green, n),
        Timestamp::from_unix_millis(0),
        AttemptResult::WrongTest,
    )
}
const S: &str = "5555555555555555555555555555555555555555";
const KEPT: &str = "/work/project/.git/orq/items/002/wrong-test/green-1.json";
#[test] // criterion 4
fn repair_keys_roundtrip_and_malformed_present_keys_are_skipped() {
    let c = Case::new("037-keys");
    let d = c.dir("common");
    let j = JournalFiles::new();
    j.open(&d).unwrap();
    let rows = vec![
        JournalRow::Start(start(1).with_repair(Some(Sha::parse(S).unwrap()))),
        JournalRow::Start(start(2).with_repair(None)),
        JournalRow::Start(start(3)),
        JournalRow::End(end(1).with_wrong_test("t::b", KEPT)),
        JournalRow::End(end(2)),
    ];
    for row in &rows {
        j.append(row).unwrap();
    }
    let p = d.join("orq/journal.jsonl");
    let raw = fs::read_to_string(&p).unwrap();
    let values: Vec<Value> = raw
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(values[0]["repair"], json!({"stash":S}));
    assert_eq!(values[1]["repair"], json!({"stash":null}));
    assert!(values[2].get("repair").is_none());
    assert_eq!(values[3]["result"], "wrong_test");
    assert_eq!(
        values[3]["wrong_test"],
        json!({"test":"t::b","report":KEPT})
    );
    assert!(values[3].get("reason").is_none());
    assert!(values[4].get("wrong_test").is_none());
    assert_eq!(JournalFiles::new().open(&d).unwrap().rows(), rows);
    let mut bad = vec![];
    for key in [json!({"stash":"xyz"}), json!(1), json!({}), json!(null)] {
        let mut v = values[2].clone();
        v["repair"] = key;
        bad.push(v);
    }
    for key in [
        json!({"test":"","report":"p"}),
        json!({"test":"t"}),
        json!({"test":"t\n","report":"p"}),
        json!({"test":"a".repeat(1025),"report":"p"}),
        json!({"test":"t","report":""}),
        json!(null),
    ] {
        let mut v = values[4].clone();
        v["wrong_test"] = key;
        bad.push(v);
    }
    let count = bad.len();
    bad.push(values[2].clone());
    fs::write(
        &p,
        bad.iter()
            .map(Value::to_string)
            .collect::<Vec<_>>()
            .join("\n")
            + "\n",
    )
    .unwrap();
    let got = JournalFiles::new().open(&d).unwrap();
    assert_eq!(got.skipped(), (1..=count as u64).collect::<Vec<_>>());
    assert_eq!(got.rows(), &rows[2..3]);
    // SHA-256 stash ids are accepted too.
    let mut v = values[0].clone();
    v["repair"]["stash"] = json!("a".repeat(64));
    fs::write(&p, v.to_string() + "\n").unwrap();
    let read = JournalFiles::new().open(&d).unwrap();
    assert!(read.skipped().is_empty());
    assert!(
        matches!(&read.rows()[0],JournalRow::Start(s) if s.stash()==Sha::parse(&"a".repeat(64)))
    );
}
#[test] // criterion 5
fn keep_report_moves_exact_bytes_replaces_and_rejects_unsafe_item_ids() {
    let c = Case::new("037-keep");
    let d = c.dir("checkout");
    let common = c.dir("common");
    let j = JournalFiles::new();
    let source = d.join(WRONG_TEST_FILE);
    let target = common.join("orq/items/002/wrong-test/green-3.json");
    for bytes in [b"raw report\n".as_slice(), b"replacement\0"] {
        fs::write(&source, bytes).unwrap();
        assert_eq!(j.keep_report(&d, &common, "002", 3).unwrap(), target);
        assert_eq!(fs::read(&target).unwrap(), bytes);
        assert!(!source.exists());
    }
    let empty = c.dir("empty-common");
    fs::write(&source, b"kept").unwrap();
    for id in ["../x", "", ".", "..", "a/b", "a\\b", "a\nb"] {
        assert_eq!(
            j.keep_report(&d, &empty, id, 1),
            Err(ToolError::Failed {
                what: WRONG_TEST_FILE.into(),
                detail: format!(
                    "item id {} cannot name a folder",
                    id.chars().filter(|c| !c.is_control()).collect::<String>()
                )
            })
        );
        assert_eq!(fs::read(&source).unwrap(), b"kept");
        assert_eq!(fs::read_dir(&empty).unwrap().count(), 0);
    }
    fs::remove_file(source).unwrap();
    assert!(
        matches!(j.keep_report(&d,&common,"002",3),Err(ToolError::Failed{what,detail}) if what==WRONG_TEST_FILE && detail.starts_with("cannot move it to "))
    );
}
