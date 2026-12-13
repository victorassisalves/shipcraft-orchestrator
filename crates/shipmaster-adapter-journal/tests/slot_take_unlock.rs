//! Item 042, criterion 5: discarded slot files unlock before close, including at fork.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_adapter_journal::SlotFiles;
use shipmaster_core::{LiveSession, SessionProbe, SlotKind, Slots, ToolError};
use std::fs::{self, OpenOptions, TryLockError};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

struct NoSession;
impl SessionProbe for NoSession {
    fn running(&self, _git_dir: &Path) -> Result<Option<LiveSession>, ToolError> {
        Ok(None)
    }
}
struct Case(PathBuf);
impl Case {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "042-slot-unlock-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(root.join("q.toml.orq")).unwrap();
        Self(root.canonicalize().unwrap())
    }
    fn path(&self) -> PathBuf {
        self.0.join("q.toml.orq/session-1.lock")
    }
    fn slots(&self) -> SlotFiles {
        SlotFiles::new(&self.0.join("q.toml.orq"), Arc::new(NoSession))
    }
}
impl Drop for Case {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
struct Spawner {
    stop: Arc<AtomicBool>,
    children: Arc<AtomicUsize>,
    thread: Option<JoinHandle<()>>,
}
impl Spawner {
    fn new() -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let children = Arc::new(AtomicUsize::new(0));
        let thread_stop = stop.clone();
        let thread_children = children.clone();
        let handle = thread::spawn(move || {
            while !thread_stop.load(Ordering::Relaxed) {
                let status = Command::new("/usr/bin/true")
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status()
                    .unwrap();
                assert!(status.success());
                thread_children.fetch_add(1, Ordering::Relaxed);
            }
        });
        let spawner = Self {
            stop,
            children,
            thread: Some(handle),
        };
        let deadline = Instant::now() + Duration::from_secs(10);
        while spawner.children.load(Ordering::Relaxed) == 0 {
            assert!(Instant::now() < deadline, "spawner did not start a child");
            thread::yield_now();
        }
        spawner
    }
    fn finish(&mut self) -> usize {
        self.stop.store(true, Ordering::Relaxed);
        self.thread.take().unwrap().join().unwrap();
        self.children.load(Ordering::Relaxed)
    }
}
impl Drop for Spawner {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
    }
}
struct Group(Child);
impl Group {
    fn new() -> Self {
        Self(
            Command::new("/bin/sleep")
                .arg("30")
                .process_group(0)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap(),
        )
    }
}
impl Drop for Group {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn check_discarded(c: &Case, malformed: bool) {
    let s = c.slots();
    let p = c.path();
    let expected = ToolError::Failed {
        what: "slot".into(),
        detail: format!(
            "cannot read {}: not a slot holder {me} wrote; empty it once no {me} run holds it",
            p.display(),
            me = me!()
        ),
    };
    let mut spawner = Spawner::new();
    let deadline = Instant::now() + Duration::from_secs(2);
    let mut turns = 0;
    let mut blocked = 0;
    let mut skipped = 0;
    while Instant::now() < deadline {
        let result = s.try_take(SlotKind::Session, 1, &c.0);
        if malformed {
            match result {
                Err(error) => assert_eq!(error, expected),
                // An inherited lock can also make the next take skip the file.
                // Check this after the direct lock count, so RED reports the defect itself.
                Ok(None) => skipped += 1,
                Ok(Some(_)) => panic!("a malformed slot was kept"),
            }
        } else {
            assert!(matches!(result, Ok(None)), "live holder result: {result:?}");
        }
        let file = OpenOptions::new().read(true).write(true).open(&p).unwrap();
        match file.try_lock() {
            Ok(()) => file.unlock().unwrap(),
            Err(TryLockError::WouldBlock) => blocked += 1,
            Err(error) => panic!("fresh lock failed: {error}"),
        }
        turns += 1;
    }
    let children = spawner.finish();
    assert!(turns >= 100, "only {turns} turns");
    assert!(children >= 100, "only {children} children");
    assert_eq!(
        blocked, 0,
        "WouldBlock after discarded slot: {turns} turns, {children} children"
    );
    assert_eq!(
        skipped, 0,
        "malformed slot must return its error on every take"
    );
}

#[test] // 5 (a): return before parsing
fn torn_holder_is_unlocked_before_close_while_children_start() {
    let c = Case::new();
    fs::write(c.path(), "garbage").unwrap();
    check_discarded(&c, true);
}
#[test] // 5 (b): live orphan group
fn live_group_slot_is_unlocked_before_close_while_children_start() {
    let c = Case::new();
    let group = Group::new();
    fs::write(
        c.path(),
        format!(
            "{{\"v\":1,\"pid\":{},\"session_dir\":\"/x\"}}\n",
            group.0.id()
        ),
    )
    .unwrap();
    check_discarded(&c, false);
}
#[test] // 5 (d): left() error propagation
fn invalid_whole_holder_is_unlocked_before_close_while_children_start() {
    let c = Case::new();
    fs::write(c.path(), "garbage\n").unwrap();
    check_discarded(&c, true);
}
#[test] // 5 (c): a kept slot retains its lock
fn kept_slot_stays_locked_until_guard_drops_while_children_start() {
    let c = Case::new();
    let mut spawner = Spawner::new();
    fs::write(c.path(), "").unwrap();
    let guard = c
        .slots()
        .try_take(SlotKind::Session, 1, &c.0)
        .unwrap()
        .unwrap();
    assert_eq!(guard.index(), 1);
    for _ in 0..200 {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(c.path())
            .unwrap();
        assert!(matches!(file.try_lock(), Err(TryLockError::WouldBlock)));
    }
    drop(guard);
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .open(c.path())
        .unwrap();
    file.try_lock().unwrap();
    file.unlock().unwrap();
    assert!(spawner.finish() >= 1);
}
