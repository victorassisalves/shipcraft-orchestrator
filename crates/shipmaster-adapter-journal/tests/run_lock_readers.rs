//! Item 035, criteria 10–12: real run locks, deterministic reader retry clock.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use serde_json::json;
use shipmaster_adapter_journal::JournalFiles;
use shipmaster_core::{Clock, RunHolder, RunLock, Timestamp, ToolError};
use std::fs::{self, File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const DEAD: &str =
    "{\"v\":1,\"pid\":4242,\"item\":\"901\",\"since\":\"2026-12-06T14:03:07.120Z\"}\n";
struct Case {
    root: PathBuf,
}
impl Case {
    fn new(name: &str) -> Self {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "035-{name}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&root).unwrap();
        Self {
            root: root.canonicalize().unwrap(),
        }
    }
    fn git(&self) -> PathBuf {
        self.root.join("git")
    }
    fn lock(&self) -> PathBuf {
        self.git().join("orq/run.lock")
    }
    fn seed(&self) {
        fs::create_dir_all(self.git().join("orq")).unwrap();
        fs::write(self.lock(), DEAD).unwrap();
    }
}
impl Drop for Case {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).unwrap();
    }
}
fn t1() -> Timestamp {
    Timestamp::from_unix_millis(1796565800000)
}
fn read_lock(path: &Path) -> File {
    let f = File::open(path).unwrap();
    f.try_lock_shared().unwrap();
    f
}
fn open(path: &Path) -> File {
    OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .unwrap()
}
fn hold(path: &Path) -> File {
    let f = open(path);
    f.try_lock().unwrap();
    f
}
fn line(path: &Path, pid: u32, item: &str, since: Timestamp) {
    let bytes = fs::read(path).unwrap();
    assert_eq!(bytes.last(), Some(&b'\n'));
    assert_eq!(bytes.iter().filter(|b| **b == b'\n').count(), 1);
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&bytes).unwrap(),
        json!({"v":1,"pid":pid,"item":item,"since":since.to_string()})
    );
}
struct FakeClock {
    log: Mutex<Vec<u128>>,
    reader: Mutex<Option<File>>,
    drop_at: Option<usize>,
}
impl FakeClock {
    fn new(reader: Option<File>, drop_at: Option<usize>) -> Arc<Self> {
        Arc::new(Self {
            log: Mutex::new(vec![]),
            reader: Mutex::new(reader),
            drop_at,
        })
    }
    fn sleeps(&self, n: usize) {
        assert_eq!(*self.log.lock().unwrap(), vec![50; n]);
    }
}
impl Clock for FakeClock {
    fn sleep(&self, duration: Duration) {
        let mut log = self.log.lock().unwrap();
        log.push(duration.as_millis());
        if Some(log.len()) == self.drop_at {
            drop(self.reader.lock().unwrap().take());
        }
    }
}
#[test] // AC 10
fn readers_leaving_after_three_or_nineteen_sleeps_allow_exclusive_acquisition() {
    for drop_at in [3, 19] {
        let c = Case::new(&format!("readers-leave-{drop_at}"));
        c.seed();
        let clock = FakeClock::new(Some(read_lock(&c.lock())), Some(drop_at));
        let j = JournalFiles::new().with_clock(clock.clone());
        assert_eq!(j.acquire(&c.git(), "902", t1()), Ok(None));
        clock.sleeps(drop_at);
        line(&c.lock(), std::process::id(), "902", t1());
        assert!(matches!(
            open(&c.lock()).try_lock(),
            Err(TryLockError::WouldBlock)
        ));
        j.release();
        assert_eq!(fs::read(c.lock()).unwrap(), b"");
    }
}
#[test] // AC 11
fn persistent_readers_exhaust_twenty_tries_without_writing_or_holding_the_lock() {
    let c = Case::new("readers-stay");
    c.seed();
    let r = read_lock(&c.lock());
    let clock = FakeClock::new(None, None);
    let j = JournalFiles::new().with_clock(clock.clone());
    assert_eq!(
        j.acquire(&c.git(), "902", t1()),
        Err(ToolError::Failed {
            what: "run lock".into(),
            detail: format!(
                "cannot take {}: other processes read it at each of {me}'s 20 tries (lsof lists the processes that have it open; a stopped {me} status is one)",
                c.lock().display(),
                me = me!()
            ),
        })
    );
    clock.sleeps(19);
    assert_eq!(fs::read(c.lock()).unwrap(), DEAD.as_bytes());
    drop(r);
    drop(hold(&c.lock()));
    assert_eq!(j.acquire(&c.git(), "902", t1()), Ok(None));
    line(&c.lock(), std::process::id(), "902", t1());
    clock.sleeps(19);
    j.release();
}
#[test] // AC 12, control
fn runs_free_locks_and_missing_files_never_sleep() {
    fn send_sync<T: Send + Sync>() {}
    send_sync::<JournalFiles>();
    let c = Case::new("run-control");
    c.seed();
    let clock = FakeClock::new(None, None);
    let j = JournalFiles::new().with_clock(clock.clone());
    let a = JournalFiles::new();
    assert_eq!(a.acquire(&c.git(), "901", t1()), Ok(None));
    assert_eq!(
        j.acquire(&c.git(), "902", t1()),
        Ok(Some(
            RunHolder::new(c.lock().to_str().unwrap())
                .with_pid(std::process::id())
                .with_item("901")
                .with_since(t1())
        ))
    );
    line(&c.lock(), std::process::id(), "901", t1());
    a.release();
    fs::write(c.lock(), "garbage").unwrap();
    let held = hold(&c.lock());
    assert_eq!(
        j.acquire(&c.git(), "902", t1()),
        Ok(Some(RunHolder::new(c.lock().to_str().unwrap())))
    );
    assert_eq!(fs::read(c.lock()).unwrap(), b"garbage");
    drop(held);
    fs::write(c.lock(), DEAD).unwrap();
    assert_eq!(j.acquire(&c.git(), "902", t1()), Ok(None));
    j.release();
    let c2 = Case::new("missing-control");
    assert!(!c2.git().exists());
    assert_eq!(j.acquire(&c2.git(), "903", t1()), Ok(None));
    clock.sleeps(0);
    j.release();
}
