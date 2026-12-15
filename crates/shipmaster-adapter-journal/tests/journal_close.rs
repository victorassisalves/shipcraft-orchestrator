//! Item 134: the close writer rechecks delivery and refuses unsafe journal bytes.
use serde_json::{Value, json};
use shipmaster_adapter_journal::JournalFiles;
use shipmaster_core::*;
use std::{
    fs,
    os::unix::fs::symlink,
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
};
struct Case(PathBuf);
impl Case {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let p = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "close134-{}-{stamp}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&p).unwrap();
        Self(p)
    }
    fn common(&self, name: &str) -> PathBuf {
        let p = self.0.join(name);
        fs::create_dir(&p).unwrap();
        p
    }
}
impl Drop for Case {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
fn at() -> Timestamp {
    Timestamp::parse("2026-12-16T12:00:00.000Z").unwrap()
}
fn row(id: &str) -> ClosedRow {
    ClosedRow::new(id, at(), ClosedSource::ShipcraftReport, "66a3beb6a1da").unwrap()
}
fn closed(id: &str) -> Value {
    json!({"v":1,"kind":"closed","item":id,"at":at().to_string(),"by":"migration","evidence":{"source":"shipcraft-report","ref":"66a3beb6a1da"}})
}
fn start(id: &str, phase: &str) -> Value {
    json!({"v":1,"kind":"start","item":id,"phase":phase,"attempt":1,"agent":"codex","model":null,"effort":null,"at":at().to_string(),"pack":"none","red_commit":null,"lock":null})
}
fn merged(id: &str) -> Value {
    let sha = "b".repeat(40);
    json!({"v":1,"kind":"merged","item":id,"at":at().to_string(),"pr":21,"head":sha,"merge_commit":sha,"branch":format!("item/{id}-w"),"lock":null})
}
fn write(d: &Path, rows: &[Value]) -> Vec<u8> {
    fs::create_dir_all(d.join("orq")).unwrap();
    let bytes = rows
        .iter()
        .map(|r| format!("{r}\n"))
        .collect::<String>()
        .into_bytes();
    fs::write(d.join("orq/journal.jsonl"), &bytes).unwrap();
    bytes
}
#[test]
fn append_closed_writes_one_line_for_each_item_not_delivered() {
    let c = Case::new();
    let d = c.common("common");
    let before = write(
        &d,
        &[
            merged("902"),
            closed("903"),
            closed("904"),
            start("904", "green"),
        ],
    );
    let result = JournalFiles::new()
        .append_closed(
            &d,
            &[
                (row("901"), 0),
                (row("902"), 0),
                (row("903"), 0),
                (row("901"), 0),
                (row("904"), 1),
            ],
        )
        .unwrap();
    assert_eq!(
        result,
        ClosedAppend::Written(vec![true, false, false, false, true])
    );
    let mut want = before;
    for id in ["901", "904"] {
        want.extend(format!("{{\"at\":\"2026-12-16T12:00:00.000Z\",\"by\":\"migration\",\"evidence\":{{\"ref\":\"66a3beb6a1da\",\"source\":\"shipcraft-report\"}},\"item\":\"{id}\",\"kind\":\"closed\",\"v\":1}}\n").bytes());
    }
    assert_eq!(fs::read(d.join("orq/journal.jsonl")).unwrap(), want);
    let read = JournalFiles::new().read(&d).unwrap().unwrap();
    assert!(read.skipped().is_empty());
    assert_eq!(read.closures().len(), 4);
    let d = c.common("pr");
    write(&d, &[]);
    let pr = ClosedRow::new("905", at(), ClosedSource::Pr, "21").unwrap();
    assert_eq!(
        JournalFiles::new().append_closed(&d, &[(pr, 0)]).unwrap(),
        ClosedAppend::Written(vec![true])
    );
    let line: Value =
        serde_json::from_slice(&fs::read(d.join("orq/journal.jsonl")).unwrap()).unwrap();
    assert_eq!(
        line,
        json!({"at":at().to_string(),"by":"migration","evidence":{"ref":"21","source":"pr"},"item":"905","kind":"closed","v":1})
    );
}
#[test]
fn append_closed_refuses_a_journal_it_cannot_trust() {
    let c = Case::new();
    for name in ["no_folder", "no_file"] {
        let d = c.common(name);
        if name == "no_file" {
            fs::create_dir(d.join("orq")).unwrap();
        }
        assert!(
            JournalFiles::new()
                .append_closed(&d, &[(row("901"), 0)])
                .is_err(),
            "{name}"
        );
        assert!(!d.join("orq/journal.jsonl").exists());
        assert_eq!(d.join("orq").exists(), name == "no_file");
    }
    for (n, bytes) in [
        b"not json\n".to_vec(),
        b"{\"v\":1".to_vec(),
        closed("901").to_string().into_bytes(),
        b"{\"v\":2,\"kind\":\"closed\"}\n".to_vec(),
    ]
    .into_iter()
    .enumerate()
    {
        let d = c.common(&format!("bad{n}"));
        write(&d, &[]);
        let p = d.join("orq/journal.jsonl");
        fs::write(&p, &bytes).unwrap();
        assert!(
            JournalFiles::new()
                .append_closed(&d, &[(row("902"), 0)])
                .is_err(),
            "{n}"
        );
        assert_eq!(fs::read(&p).unwrap(), bytes);
    }
    for folder in [false, true] {
        let d = c.common(if folder { "folder_link" } else { "file_link" });
        let target = c.common(if folder {
            "folder_target"
        } else {
            "file_target"
        });
        let bytes = write(&target, &[]);
        if folder {
            symlink(target.join("orq"), d.join("orq")).unwrap();
        } else {
            fs::create_dir(d.join("orq")).unwrap();
            symlink(
                target.join("orq/journal.jsonl"),
                d.join("orq/journal.jsonl"),
            )
            .unwrap();
        }
        assert!(
            JournalFiles::new()
                .append_closed(&d, &[(row("901"), 0)])
                .is_err()
        );
        assert_eq!(fs::read(target.join("orq/journal.jsonl")).unwrap(), bytes);
        assert!(
            fs::symlink_metadata(if folder {
                d.join("orq")
            } else {
                d.join("orq/journal.jsonl")
            })
            .unwrap()
            .is_symlink()
        );
    }
}
#[test]
fn append_closed_writes_nothing_when_an_item_has_new_rows() {
    let c = Case::new();
    let d = c.common("changed");
    let before = write(&d, &[start("901", "green"), start("902", "green")]);
    assert_eq!(
        JournalFiles::new()
            .append_closed(&d, &[(row("902"), 0), (row("901"), 1)])
            .unwrap(),
        ClosedAppend::Changed(vec!["902".into()])
    );
    assert_eq!(fs::read(d.join("orq/journal.jsonl")).unwrap(), before);
    for extra in [
        start("901", "draft"),
        start("other", "green"),
        merged("901"),
        closed("901"),
    ] {
        let delivered = extra["kind"] == "merged" || extra["kind"] == "closed";
        write(&d, &[start("901", "green"), extra]);
        assert_eq!(
            JournalFiles::new()
                .append_closed(&d, &[(row("901"), 1), (row("902"), 0)])
                .unwrap(),
            ClosedAppend::Written(vec![!delivered, true])
        );
    }
}
