// Test-only answer fixtures reused for item 145.
include!("../../../shipmaster-cli/tests/fixtures/me.rs");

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
