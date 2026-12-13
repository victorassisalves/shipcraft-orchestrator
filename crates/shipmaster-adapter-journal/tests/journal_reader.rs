include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_adapter_journal::JournalFiles;
use shipmaster_core::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
const E: &str = include_str!("../../shipmaster-cli/tests/fixtures/journal-numbers.jsonl");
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
            "item019-reader-{name}-{}-{stamp}-{}",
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
        fs::remove_dir_all(&self.root).expect("remove only this reader case");
    }
}
fn put(d: &Path, bytes: &str) -> PathBuf {
    fs::create_dir_all(d.join("orq")).unwrap();
    let p = d.join("orq/journal.jsonl");
    fs::write(&p, bytes).unwrap();
    p
}
fn names(d: &Path) -> Vec<String> {
    let mut names = fs::read_dir(d.join("orq"))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect::<Vec<_>>();
    names.sort();
    names
}
#[test] // 7: no folder and empty folder are both absent, without writes.
fn missing_journal_does_not_create_anything() {
    let c = Case::new("missing");
    let d = c.dir("common");
    let j = JournalFiles::new();
    assert_eq!(j.read(&d), Ok(None));
    assert!(!d.join("orq").exists());
    fs::create_dir(d.join("orq")).unwrap();
    assert_eq!(j.read(&d), Ok(None));
    assert!(names(&d).is_empty());
}
#[test] // 7: real parser output, active lock, and subsequent open/append on the reader.
fn reads_like_open_while_locked_without_writing_or_changing_instance_state() {
    let c = Case::new("locked");
    let d = c.dir("common");
    let p = put(&d, E);
    let copy = c.dir("copy");
    put(&copy, E);
    let parsed = JournalFiles::new().open(&copy).unwrap();
    assert_eq!(parsed.rows().len(), 14);
    assert_eq!(parsed.skipped(), [4, 9]);
    let red2 = parsed
        .rows()
        .iter()
        .find_map(|row| match row {
            JournalRow::End(e) if e.key() == &AttemptKey::new("901", Phase::Red, 2) => Some(e),
            _ => None,
        })
        .unwrap();
    assert_eq!(red2.result(), AttemptResult::Ok);
    let expected = JournalRead::new(p.to_str().unwrap(), parsed.rows().to_vec(), vec![4, 9]);
    let reader = JournalFiles::new();
    assert_eq!(reader.read(&d), Ok(Some(expected.clone())));
    assert_eq!(fs::read(&p).unwrap(), E.as_bytes());
    assert_eq!(names(&d), ["journal.jsonl"]);
    let holder = JournalFiles::new();
    let at = Timestamp::parse("2026-12-06T10:00:00.000Z").unwrap();
    assert_eq!(holder.acquire(&d, "901", at), Ok(None));
    let lock = d.join("orq/run.lock");
    let lock_bytes = fs::read(&lock).unwrap();
    assert_eq!(reader.read(&d), Ok(Some(expected.clone())));
    assert_eq!(fs::read(&p).unwrap(), E.as_bytes());
    assert_eq!(names(&d), ["journal.jsonl", "run.lock"]);
    assert_eq!(fs::read(&lock).unwrap(), lock_bytes);
    assert_eq!(reader.open(&d).unwrap(), expected);
    let row = JournalRow::Start(AttemptStart::new(
        AttemptKey::new("903", Phase::Red, 1),
        &Role {
            agent: "codex".into(),
            model: None,
            effort: None,
        },
        at,
        "none",
    ));
    reader.append(&row).unwrap();
    let after = fs::read_to_string(&p).unwrap();
    assert!(after.starts_with(E));
    assert_eq!(after[E.len()..].lines().count(), 1);
    assert_eq!(
        JournalFiles::new().open(&d).unwrap().rows().last(),
        Some(&row)
    );
    holder.release();
}
#[test] // 8: directory instead of file; newer version must refuse even a duplicate key.
fn unreadable_file_and_newer_row_are_read_failures() {
    let c = Case::new("errors");
    let d = c.dir("directory");
    let p = d.join("orq/journal.jsonl");
    fs::create_dir_all(&p).unwrap();
    match JournalFiles::new().read(&d) {
        Err(ToolError::Failed { what, detail }) => {
            assert_eq!(what, "journal");
            assert!(
                detail.starts_with(&format!("cannot read {}", p.display())),
                "{detail}"
            );
        }
        other => panic!("expected journal read failure, got {other:?}"),
    }
    let d = c.dir("newer");
    let first = E.lines().next().unwrap();
    let bytes = format!("{first}\n{}\n", first.replace("\"v\":1", "\"v\":2"));
    let p = put(&d, &bytes);
    assert_eq!(
        JournalFiles::new().read(&d),
        Err(ToolError::Failed {
            what: "journal".into(),
            detail: format!(
                "line 2 of {} was written by a newer {me} (v 2)",
                p.display(),
                me = me!()
            )
        })
    );
    assert_eq!(fs::read_to_string(&p).unwrap(), bytes);
}
#[test] // 8 boundary: torn tail is skipped, never repaired by a read.
fn torn_last_line_is_skipped_without_adding_a_newline() {
    let c = Case::new("torn");
    let d = c.dir("common");
    let bytes = format!("{}\n{{\"v\":1,\"kind\":\"en", E.lines().next().unwrap());
    let p = put(&d, &bytes);
    let got = JournalFiles::new().read(&d).unwrap().unwrap();
    assert_eq!(got.path(), p.to_str().unwrap());
    assert_eq!(got.rows().len(), 1);
    assert_eq!(got.skipped(), [2]);
    assert_eq!(fs::read_to_string(&p).unwrap(), bytes);
    assert_eq!(names(&d), ["journal.jsonl"]);
}
