//! Item 030: queue holder text and descriptor lifetime.
use serde_json::{Value, json};
use shipmaster_adapter_journal::QueueLockFile;
use shipmaster_core::{QueueLock, QueueLockTake, Timestamp, ToolError};
use std::fs::{self, OpenOptions};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
fn fail(d: impl Into<String>) -> ToolError {
    ToolError::Failed {
        what: "queue lock".into(),
        detail: d.into(),
    }
}
fn taken(x: Result<QueueLockTake, ToolError>) -> shipmaster_core::QueueLockGuard {
    match x {
        Ok(QueueLockTake::Taken(g)) => g,
        e => panic!("expected Taken, {e:?}"),
    }
}
fn held(x: Result<QueueLockTake, ToolError>, l: &Path, p: Option<u32>, t: Option<Timestamp>) {
    match x {
        Ok(QueueLockTake::Held { path, pid, since }) => {
            assert_eq!(path, l);
            assert_eq!((pid, since), (p, t));
        }
        e => panic!("expected Held, {e:?}"),
    }
}
#[test] // 15
fn queue_lock_is_private_exclusive_preserves_text_and_rejects_untrusted_holders() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "queue-lock-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&root).unwrap();
    let root = root.canonicalize().unwrap();
    struct Cleanup(PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }
    let _cleanup = Cleanup(root.clone());
    let folder = root.join("q.toml.orq");
    let l = folder.join("queue.lock");
    let x = QueueLockFile::new(&folder);
    assert_eq!(x.folder(), folder);
    assert!(!folder.exists());
    let t0 = Timestamp::from_unix_millis(1796565787120);
    let t1 = Timestamp::from_unix_millis(1796565788120);
    let g = taken(x.take(t0));
    assert_eq!(g.path(), l);
    assert_eq!(
        fs::metadata(&folder).unwrap().permissions().mode() & 0o777,
        0o700
    );
    assert_eq!(
        fs::metadata(&l).unwrap().permissions().mode() & 0o777,
        0o600
    );
    let bytes = fs::read(&l).unwrap();
    assert_eq!(bytes.iter().filter(|b| **b == b'\n').count(), 1);
    assert_eq!(bytes.last(), Some(&b'\n'));
    assert_eq!(
        serde_json::from_slice::<Value>(&bytes).unwrap(),
        json!({"v":1,"pid":std::process::id(),"since":t0.to_string()})
    );
    held(
        QueueLockFile::new(&folder).take(t1),
        &l,
        Some(std::process::id()),
        Some(t0),
    );
    assert_eq!(fs::read(&l).unwrap(), bytes);
    drop(g);
    assert_eq!(fs::read(&l).unwrap(), bytes);
    let f = OpenOptions::new().read(true).write(true).open(&l).unwrap();
    f.try_lock().unwrap();
    drop(f);
    drop(taken(x.take(t1)));
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(&l).unwrap()).unwrap()["since"],
        t1.to_string()
    );
    for text in [
        "garbage".to_string(),
        format!("{}\n", json!({"v":2,"pid":4242,"since":t0.to_string()})),
    ] {
        fs::write(&l, text).unwrap();
        let f = OpenOptions::new().read(true).write(true).open(&l).unwrap();
        f.try_lock().unwrap();
        held(x.take(t1), &l, None, None);
        drop(f);
    }
    fs::remove_file(&l).unwrap();
    fs::create_dir(&l).unwrap();
    assert_eq!(
        x.take(t0).err(),
        Some(fail(format!(
            "cannot take {}: not a regular file",
            l.display()
        )))
    );
    fs::remove_dir_all(&folder).unwrap();
    fs::write(&folder, "file").unwrap();
    assert_eq!(
        x.take(t0).err(),
        Some(fail(format!("{} is not a folder", folder.display())))
    );
    assert_eq!(
        QueueLockFile::new(Path::new("rel")).take(t0).err(),
        Some(fail("queue lock folder rel is not absolute"))
    );
}
