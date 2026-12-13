//! Item 035, criterion 13: take requires a whole line while the probe keeps item 028.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use SlotKind::Session;
use serde_json::json;
use shipmaster_adapter_journal::SlotFiles;
use shipmaster_core::{
    LiveSession, SessionProbe, SlotGuard, SlotKind, SlotProbe, SlotState, Slots, ToolError,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};
const NOT: &str = concat!(
    "not a slot holder ",
    me!(),
    " wrote; empty it once no ",
    me!(),
    " run holds it"
);
struct Case {
    root: PathBuf,
    f: PathBuf,
    d: PathBuf,
    r: PathBuf,
}
impl Case {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "item025-{}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).unwrap();
        let root = root.canonicalize().unwrap();
        Self {
            f: root.join("q.toml.orq"),
            d: root.join("p/.git"),
            r: root.join("w/.git"),
            root,
        }
    }
    fn slots(&self, answer: Result<Option<LiveSession>, ToolError>) -> (SlotFiles, Arc<FakeProbe>) {
        let probe = Arc::new(FakeProbe {
            calls: Mutex::new(vec![]),
            answer,
        });
        (SlotFiles::new(&self.f, probe.clone()), probe)
    }
    fn empty(&self) -> (SlotFiles, Arc<FakeProbe>) {
        self.slots(Ok(None))
    }
    fn path(&self, kind: SlotKind, index: u32) -> PathBuf {
        self.f.join(format!("{}-{index}.lock", kind.name()))
    }
}
impl Drop for Case {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).unwrap();
    }
}
struct FakeProbe {
    calls: Mutex<Vec<PathBuf>>,
    answer: Result<Option<LiveSession>, ToolError>,
}
impl SessionProbe for FakeProbe {
    fn running(&self, git_dir: &Path) -> Result<Option<LiveSession>, ToolError> {
        self.calls.lock().unwrap().push(git_dir.into());
        self.answer.clone()
    }
}
impl FakeProbe {
    fn calls(&self, expected: &[PathBuf]) {
        assert_eq!(*self.calls.lock().unwrap(), expected);
    }
}
fn fail(detail: impl Into<String>) -> ToolError {
    ToolError::Failed {
        what: "slot".into(),
        detail: detail.into(),
    }
}
fn take(s: &SlotFiles, kind: SlotKind, limit: u32, dir: &Path, index: u32) -> SlotGuard {
    let guard = s
        .try_take(kind, limit, dir)
        .expect("slot acquisition succeeds")
        .expect("a slot is free");
    assert_eq!(guard.index(), index);
    assert_eq!(guard.kind(), kind);
    assert_eq!(
        guard.path(),
        s.folder().join(format!("{}-{index}.lock", kind.name()))
    );
    guard
}
fn error(result: Result<Option<SlotGuard>, ToolError>, detail: impl Into<String>) {
    assert_eq!(result.err(), Some(fail(detail)));
}
#[test] // AC 13
fn take_rejects_torn_newer_text_without_changing_probe_or_later_slot_selection() {
    let c = Case::new();
    fs::create_dir(&c.f).unwrap();
    let (s, probe) = c.empty();
    let p1 = c.path(Session, 1);
    let v2 = json!({"v":2,"pid":4242,"session_dir":c.r});
    let newer = SlotState::unjudged(&format!(
        "cannot read {}: written by a newer {me} (v 2)",
        p1.display(),
        me = me!()
    ))
    .with_path(&p1);
    for (i, text) in [
        v2.to_string(),
        serde_json::to_string_pretty(&v2).unwrap(),
        format!(" {v2}"),
        json!({"v":3,"pid":4242,"session_dir":c.r}).to_string(),
    ]
    .iter()
    .enumerate()
    {
        fs::write(&p1, text).unwrap();
        error(
            s.try_take(Session, 1, &c.d),
            format!("cannot read {}: {NOT}", p1.display()),
        );
        assert_eq!(fs::read(&p1).unwrap(), text.as_bytes());
        let two = take(&s, Session, 2, &c.d, 2);
        assert_eq!(fs::read(&p1).unwrap(), text.as_bytes());
        drop(two);
        assert_eq!(fs::read(&p1).unwrap(), text.as_bytes());
        if i == 0 {
            assert_eq!(s.probe_slot(Session, 1), newer);
        }
    }
    fs::write(&p1, format!("{v2}\n")).unwrap();
    error(
        s.try_take(Session, 1, &c.d),
        format!(
            "cannot read {}: written by a newer {me} (v 2)",
            p1.display(),
            me = me!()
        ),
    );
    assert_eq!(s.probe_slot(Session, 1), newer);
    probe.calls(&[]);
}
