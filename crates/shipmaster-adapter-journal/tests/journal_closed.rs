//! Item 133: closed rows are side records, with strict evidence.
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
            "item133-{name}-{}-{stamp}-{}",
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

fn at() -> Timestamp {
    Timestamp::parse("2026-12-16T12:00:00.000Z").unwrap()
}
fn closed(id: &str, source: &str, reference: &str) -> Value {
    json!({"v":1,"kind":"closed","item":id,"at":at().to_string(),"by":"migration","evidence":{"source":source,"ref":reference}})
}
fn write(d: &Path, lines: &[Value]) {
    fs::create_dir_all(d.join("orq")).unwrap();
    fs::write(
        d.join("orq/journal.jsonl"),
        lines.iter().map(|v| format!("{v}\n")).collect::<String>(),
    )
    .unwrap();
}
#[test]
fn closed_rows_are_read_beside_the_rows() {
    let c = Case::new("positions");
    let d = c.dir("common");
    let j = JournalFiles::new();
    j.open(&d).unwrap();
    j.append(&JournalRow::Start(AttemptStart::new(
        AttemptKey::new("901", Phase::Green, 1),
        &Role {
            agent: "claude".into(),
            model: None,
            effort: None,
        },
        at(),
        "none",
    )))
    .unwrap();
    let start: Value = serde_json::from_str(
        fs::read_to_string(d.join("orq/journal.jsonl"))
            .unwrap()
            .trim(),
    )
    .unwrap();
    let sha = "b".repeat(40);
    let merge = json!({"v":1,"kind":"merged","item":"903","at":at().to_string(),"pr":21,"head":sha,"merge_commit":sha,"branch":"item/903-w","lock":null});
    let mut first = closed("901", "shipcraft-report", "a");
    first["future"] = json!({"ignored":true});
    let last = closed("901", "pr", "999999999");
    write(
        &d,
        &[
            start.clone(),
            merge.clone(),
            json!({"v":1,"kind":"unknown"}),
        ],
    );
    let baseline = JournalFiles::new().read(&d).unwrap().unwrap();
    write(
        &d,
        &[
            first,
            start,
            merge,
            json!({"v":1,"kind":"unknown"}),
            last.clone(),
            last,
        ],
    );
    let read = JournalFiles::new().read(&d).unwrap().unwrap();
    let opened = JournalFiles::new().open(&d).unwrap();
    assert_eq!(opened, read);
    assert_eq!(read.rows(), baseline.rows());
    assert_eq!(read.merges(), baseline.merges());
    assert_eq!(read.skipped(), [4]);
    assert_eq!(
        read.closures(),
        [
            (
                0,
                ClosedRow::new("901", at(), ClosedSource::ShipcraftReport, "a").unwrap()
            ),
            (
                1,
                ClosedRow::new("901", at(), ClosedSource::Pr, "999999999").unwrap()
            ),
            (
                1,
                ClosedRow::new("901", at(), ClosedSource::Pr, "999999999").unwrap()
            ),
        ]
    );
}
#[test]
fn a_malformed_closed_line_is_skipped() {
    let c = Case::new("malformed");
    let d = c.dir("common");
    let good = closed("901", "pr", "21");
    let mut lines = Vec::new();
    for (key, value) in [
        ("by", json!("person")),
        ("evidence", json!({"source":"unknown","ref":"21"})),
        ("evidence", json!({"source":"pr","ref":21})),
        ("evidence", json!({"source":"pr","ref":"021"})),
        ("item", json!("")),
        ("item", json!("9\n01")),
        ("at", json!("yesterday")),
    ] {
        let mut bad = good.clone();
        bad[key] = value;
        lines.push(bad);
    }
    for key in ["evidence", "item", "v"] {
        let mut bad = good.clone();
        bad.as_object_mut().unwrap().remove(key);
        lines.push(bad);
    }
    write(&d, &lines);
    for read in [
        JournalFiles::new().open(&d).unwrap(),
        JournalFiles::new().read(&d).unwrap().unwrap(),
    ] {
        assert!(read.closures().is_empty());
        assert!(read.rows().is_empty());
        assert!(read.merges().is_empty());
        assert_eq!(read.skipped(), (1..=10).collect::<Vec<_>>());
    }
}
