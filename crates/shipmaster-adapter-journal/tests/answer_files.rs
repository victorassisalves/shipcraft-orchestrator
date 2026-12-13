//! Item 069: the append-only answers file.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use serde_json::{Value, json};
use shipmaster_adapter_journal::AnswerFiles;
use shipmaster_core::*;
use std::{
    fs::{self, OpenOptions},
    io::Write,
    os::unix::fs::{PermissionsExt, symlink},
    path::PathBuf,
    process::Command,
    sync::{
        atomic::{AtomicUsize, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};
struct Case(PathBuf);
impl Case {
    fn new() -> Self {
        static N: AtomicUsize = AtomicUsize::new(0);
        let p = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "069-answers-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&p).unwrap();
        Self(p.canonicalize().unwrap())
    }
    fn folder(&self) -> PathBuf {
        self.0.join("q.toml.orq")
    }
}
impl Drop for Case {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
fn t(s: &str) -> Timestamp {
    Timestamp::parse(s).unwrap()
}
const T1: &str = "2026-01-05T10:05:00.000Z";
const A: &str = "2026-01-05T11:00:00.000Z";
const A1: &str = "2026-01-05T11:01:00.000Z";
fn a1() -> PendingAnswer {
    PendingAnswer::new(
        "p1/901/refused/red-1",
        Some(t(T1)),
        PendingChoice::Retry,
        t(A),
    )
}
fn a2() -> PendingAnswer {
    PendingAnswer::new("p1/905/no_rows", None, PendingChoice::Hold, t(A1))
}
fn fail(detail: String) -> ToolError {
    ToolError::Failed {
        what: "answers".into(),
        detail,
    }
}
fn value(a: &PendingAnswer, choice: &str) -> Value {
    json!({"v":1,"id":a.id(),"at_row":a.at_row().map(|t| t.to_string()),"choice":choice,"at":a.at().to_string()})
}
#[test]
fn answers_append_one_line_each_and_reads_skip_what_they_cannot_read() {
    let c = Case::new();
    let f = c.folder();
    let p = f.join(PENDING_ANSWERS_FILE);
    let store = AnswerFiles::new(&f);
    assert_eq!(store.answers(), Ok(vec![]));
    assert!(!f.exists());
    assert_eq!(store.append(&a1()), Ok(()));
    assert_eq!(store.append(&a2()), Ok(()));
    assert!(f.is_dir());
    assert_eq!(
        fs::metadata(&f).unwrap().permissions().mode() & 0o777,
        0o700
    );
    let m = fs::symlink_metadata(&p).unwrap();
    assert!(m.is_file());
    assert_eq!(m.permissions().mode() & 0o777, 0o600);
    let bytes = fs::read_to_string(&p).unwrap();
    assert!(bytes.ends_with('\n'));
    let lines: Vec<_> = bytes.lines().collect();
    assert_eq!(lines.len(), 2);
    assert_eq!(
        serde_json::from_str::<Value>(lines[0]).unwrap(),
        value(&a1(), "retry")
    );
    assert_eq!(
        serde_json::from_str::<Value>(lines[1]).unwrap(),
        value(&a2(), "hold")
    );
    assert_eq!(store.answers(), Ok(vec![a1(), a2()]));
    let mut file = OpenOptions::new().append(true).open(&p).unwrap();
    writeln!(file, "not json").unwrap();
    for (k, v) in [
        ("v", json!(2)),
        ("id", json!("p1-901")),
        ("choice", json!("keep")),
        ("at", json!("yesterday")),
        ("at_row", json!(5)),
    ] {
        let mut line = value(&a1(), "retry");
        line[k] = v;
        writeln!(file, "{line}").unwrap();
    }
    writeln!(file, "{}", value(&a1(), "hold")).unwrap();
    let torn = "{\"v\":1,\"id\":\"p1/9";
    write!(file, "{torn}").unwrap();
    drop(file);
    let a3 = PendingAnswer::new(a1().id(), Some(t(T1)), PendingChoice::Hold, t(A));
    assert_eq!(store.answers(), Ok(vec![a1(), a2(), a3.clone()]));
    let a4 = PendingAnswer::new(
        "p1/902/failed/green-1",
        Some(t(T1)),
        PendingChoice::Hold,
        t("2026-01-05T11:02:00.000Z"),
    );
    assert_eq!(store.append(&a4), Ok(()));
    let bytes = fs::read_to_string(&p).unwrap();
    let tail = &bytes[bytes.find(torn).unwrap()..];
    assert!(tail.starts_with(&format!("{torn}\n")));
    assert!(tail.ends_with('\n'));
    let tail: Vec<_> = tail.lines().collect();
    assert_eq!(tail.len(), 2);
    assert_eq!(
        serde_json::from_str::<Value>(tail[1]).unwrap(),
        value(&a4, "hold")
    );
    assert_eq!(store.answers(), Ok(vec![a1(), a2(), a3, a4]));
}
#[test]
fn an_unterminated_complete_answer_never_becomes_readable() {
    let c = Case::new();
    let f = c.folder();
    let p = f.join(PENDING_ANSWERS_FILE);
    let store = AnswerFiles::new(&f);
    let a1 = PendingAnswer::new("p1/901/no_rows", None, PendingChoice::Retry, t(A));
    let a2 = PendingAnswer::new("p1/902/no_rows", None, PendingChoice::Hold, t(A1));
    fs::create_dir(&f).unwrap();
    fs::write(&p, value(&a1, "retry").to_string()).unwrap();
    assert_eq!(store.answers(), Ok(vec![]));

    assert_eq!(store.append(&a2), Ok(()));
    assert_eq!(store.answers(), Ok(vec![a2]));
    let bytes = fs::read(&p).unwrap();
    assert!(bytes.ends_with(b"\n"));
    assert!(
        !bytes
            .windows(a1.id().len())
            .any(|part| part == a1.id().as_bytes())
    );
}
#[test]
fn append_refuses_while_another_holds_the_lock() {
    let c = Case::new();
    let f = c.folder();
    let p = f.join(PENDING_ANSWERS_FILE);
    let store = AnswerFiles::new(&f);
    store.append(&a1()).unwrap();
    let before = fs::read(&p).unwrap();
    let file = OpenOptions::new().read(true).write(true).open(&p).unwrap();
    file.try_lock().unwrap();
    assert_eq!(
        store.append(&a2()),
        Err(fail(format!(
            "{} is locked by another {me} answer",
            p.display(),
            me = me!()
        )))
    );
    assert_eq!(fs::read(&p).unwrap(), before);
    assert_eq!(store.answers(), Ok(vec![a1()]));
    drop(file);
    assert_eq!(store.append(&a2()), Ok(()));
    assert_eq!(store.answers(), Ok(vec![a1(), a2()]));
}
fn within<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
    let (tx, rx) = mpsc::channel();
    let join = thread::spawn(move || {
        tx.send(work()).ok();
    });
    let result = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("answers file operation blocked");
    join.join().unwrap();
    result
}
#[test]
fn append_refuses_symlinks_and_reads_only_a_regular_file() {
    {
        let c = Case::new();
        let f = c.folder();
        let outside = c.0.join("elsewhere");
        fs::create_dir(&outside).unwrap();
        symlink(&outside, &f).unwrap();
        assert_eq!(
            AnswerFiles::new(&f).append(&a1()),
            Err(fail(format!("{} is a symlink", f.display())))
        );
        assert_eq!(fs::read_dir(outside).unwrap().count(), 0);
    }
    {
        let c = Case::new();
        let f = c.folder();
        fs::create_dir(&f).unwrap();
        let p = f.join(PENDING_ANSWERS_FILE);
        let outside = c.0.join("outside.jsonl");
        fs::write(&outside, "keep\n").unwrap();
        symlink("../outside.jsonl", &p).unwrap();
        assert_eq!(
            AnswerFiles::new(&f).append(&a1()),
            Err(fail(format!(
                "cannot open {}: answers.jsonl is a symlink",
                p.display()
            )))
        );
        assert_eq!(fs::read_to_string(outside).unwrap(), "keep\n");
    }
    {
        let c = Case::new();
        let f = c.folder();
        fs::create_dir(&f).unwrap();
        let p = f.join(PENDING_ANSWERS_FILE);
        assert!(
            Command::new("/usr/bin/mkfifo")
                .arg(&p)
                .status()
                .unwrap()
                .success()
        );
        let folder = f.clone();
        assert_eq!(
            within(move || AnswerFiles::new(&folder).answers()),
            Err(fail(format!("{} is not a regular file", p.display())))
        );
        assert_eq!(
            within(move || AnswerFiles::new(&f).append(&a1())),
            Err(fail(format!(
                "cannot open {}: not a regular file",
                p.display()
            )))
        );
    }
}
