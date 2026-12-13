#![allow(dead_code, unused_imports)]
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use SlotKind::{Runner, Session};
use serde_json::{Value, json};
use shipmaster_adapter_journal::SlotFiles;
use shipmaster_core::{LiveSession, SessionProbe, SlotGuard, SlotKind, Slots, ToolError};
use std::ffi::OsStr;
use std::fs::{self, OpenOptions, TryLockError};
use std::os::unix::{
    ffi::OsStrExt,
    fs::{PermissionsExt, symlink},
    process::CommandExt,
};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{
    Arc, Barrier, Mutex,
    atomic::{AtomicUsize, Ordering},
};
use std::time::{Duration, Instant};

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
#[test]
fn a_cancelled_slot_take_takes_nothing() {
    for kind in [Session, Runner] {
        let c = Case::new();
        fs::create_dir(&c.f).unwrap();
        let (slots, probe) = c.empty();
        let token = shipmaster_platform::Cancel::new();
        token.cancel();
        let slots = slots.with_cancel(token);
        assert!(
            matches!(slots.try_take(kind, 1, &c.d), Err(ToolError::Cancelled { what, detail }) if what == "slot" && detail == "cancelled")
        );
        assert_eq!(fs::read_dir(&c.f).unwrap().count(), 0);
        probe.calls(&[]);
    }
}
