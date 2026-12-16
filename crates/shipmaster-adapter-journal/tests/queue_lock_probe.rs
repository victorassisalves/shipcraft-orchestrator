//! Item 143: distinguish a queue's exclusive lock from a reader and from stale text.
#![cfg(unix)]
use shipmaster_adapter_journal::{QueueHolder, QueueLockFile};
use shipmaster_core::{QueueLock, QueueLockTake, Timestamp, ToolError};
use std::fs::{self, File};
use std::os::unix::fs::symlink;
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};

struct Folder(PathBuf);
impl Folder {
    fn new(name: &str) -> Self {
        let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "143-{name}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(root.join("home")).unwrap();
        Self(root.canonicalize().unwrap())
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn taken(lock: &QueueLockFile, since: Timestamp) -> shipmaster_core::QueueLockGuard {
    match lock.take(since).unwrap() {
        QueueLockTake::Taken(guard) => guard,
        other => panic!("expected Taken: {other:?}"),
    }
}
#[test]
fn probe_says_whether_a_queue_holds_the_lock() {
    let root = Folder::new("probe");
    let folder = root.0.join("q.orq");
    let path = folder.join("queue.lock");
    let lock = QueueLockFile::new(&folder);
    assert_eq!(lock.probe(), Ok(false));
    assert_eq!(lock.holder(), None);
    assert!(!folder.exists());
    fs::create_dir(&folder).unwrap();
    assert_eq!(lock.probe(), Ok(false));
    assert_eq!(lock.holder(), None);
    assert!(!path.exists());
    let since = Timestamp::from_unix_millis(1796565787120);
    let guard = taken(&lock, since);
    assert_eq!(lock.probe(), Ok(true), "a queue holds an exclusive lock");
    let holder = Some(QueueHolder {
        pid: std::process::id(),
        since,
    });
    assert_eq!(lock.holder(), holder);
    drop(guard);
    assert_eq!(lock.probe(), Ok(false));
    assert_eq!(lock.holder(), holder, "holder reads stale text too");
    let reader = File::open(&path).unwrap();
    reader.lock_shared().unwrap();
    assert_eq!(lock.probe(), Ok(false));
    assert_eq!(lock.holder(), holder);
    drop(reader);
    fs::write(&path, "garbage\n").unwrap();
    let exclusive = File::open(&path).unwrap();
    exclusive.lock().unwrap();
    assert_eq!(lock.probe(), Ok(true));
    assert_eq!(lock.holder(), None);
    drop(exclusive);
    assert_eq!(lock.probe(), Ok(false));
    assert_eq!(lock.holder(), None);
    fs::remove_file(&path).unwrap();
    for kind in ["folder", "link", "fifo"] {
        match kind {
            "folder" => fs::create_dir(&path).unwrap(),
            "link" => symlink(root.0.join("home"), &path).unwrap(),
            _ => assert!(
                Command::new("/usr/bin/mkfifo")
                    .env("HOME", root.0.join("home"))
                    .arg(&path)
                    .status()
                    .unwrap()
                    .success()
            ),
        }
        let before = Instant::now();
        assert_eq!(
            lock.probe(),
            Err(ToolError::Failed {
                what: "queue lock".into(),
                detail: format!("cannot read {}: not a regular file", path.display()),
            })
        );
        assert_eq!(lock.holder(), None);
        assert!(before.elapsed() < Duration::from_secs(1));
        if kind == "folder" {
            fs::remove_dir(&path).unwrap();
        } else {
            fs::remove_file(&path).unwrap();
        }
    }
    fs::remove_dir(&folder).unwrap();
    symlink(root.0.join("home"), &folder).unwrap();
    assert_eq!(
        lock.probe(),
        Err(ToolError::Failed {
            what: "queue lock".into(),
            detail: format!("{} is a symlink", folder.display()),
        })
    );
    assert_eq!(lock.holder(), None);
    assert!(fs::read_dir(root.0.join("home")).unwrap().next().is_none());
}
#[test]
fn take_tells_a_reader_from_a_queue() {
    let root = Folder::new("reader");
    let folder = root.0.join("q.orq");
    let path = folder.join("queue.lock");
    let lock = QueueLockFile::new(&folder);
    let since = Timestamp::from_unix_millis(1796565787120);
    drop(taken(&lock, since));
    let text = fs::read(&path).unwrap();
    let reader = File::open(&path).unwrap();
    reader.lock_shared().unwrap();
    match lock.take(since).unwrap() {
        QueueLockTake::Held {
            path: held,
            pid,
            since,
        } => {
            assert_eq!(held, path);
            assert_eq!(
                (pid, since),
                (None, None),
                "a reader is not the queue named by old text"
            );
        }
        other => panic!("expected Held: {other:?}"),
    }
    assert_eq!(fs::read(&path).unwrap(), text);
    drop(reader);
    drop(taken(&lock, since));
    let exclusive = File::open(&path).unwrap();
    exclusive.lock().unwrap();
    match lock.take(since).unwrap() {
        QueueLockTake::Held {
            pid, since: time, ..
        } => assert_eq!((pid, time), (Some(std::process::id()), Some(since))),
        other => panic!("expected Held: {other:?}"),
    }
}
