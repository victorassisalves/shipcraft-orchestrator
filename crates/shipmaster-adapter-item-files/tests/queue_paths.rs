//! Item 142: the home list is bounded, private, and serialized between writers.
use shipmaster_adapter_item_files::QueuePaths;
use shipmaster_core::ToolError;
use std::fs::{self, File, OpenOptions};
use std::os::unix::ffi::OsStringExt;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Barrier, mpsc};
use std::time::Duration;

struct Home(PathBuf);
impl Home {
    fn new(label: &str) -> Self {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "item142-{label}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).unwrap();
        Self(root.canonicalize().unwrap())
    }
    fn paths(&self) -> QueuePaths {
        QueuePaths::new(&self.0)
    }
    fn list(&self, bytes: &[u8]) {
        fs::create_dir_all(self.0.join(".shipmaster")).unwrap();
        fs::write(self.paths().file(), bytes).unwrap();
    }
}
impl Drop for Home {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
fn error<T: std::fmt::Debug>(result: Result<T, ToolError>, expected: &str) {
    match result {
        Err(ToolError::Failed { what, detail }) => {
            assert_eq!(what, "queue list");
            assert_eq!(detail, expected);
        }
        other => panic!("expected queue list failure {expected:?}, got {other:?}"),
    }
}
// A FIFO regression must fail rather than hang the test runner. Opening it read/write
// on timeout releases a mistaken blocking open, as in queue_file_fifo.rs.
fn bounded(paths: QueuePaths, add: bool) -> Result<String, String> {
    let (tx, rx) = mpsc::channel();
    let file = paths.file().to_owned();
    let worker = std::thread::spawn(move || {
        let r = if add {
            paths
                .add(Path::new("/queue/new.toml"))
                .map(|v| format!("{v:?}"))
        } else {
            paths.read().map(|v| format!("{v:?}"))
        };
        tx.send(match r {
            Err(ToolError::Failed { what, detail }) => {
                assert_eq!(what, "queue list");
                Ok(detail)
            }
            other => Err(format!("{other:?}")),
        })
        .unwrap();
    });
    match rx.recv_timeout(Duration::from_secs(5)) {
        Ok(r) => {
            worker.join().unwrap();
            r
        }
        Err(_) => {
            let _unblock = OpenOptions::new()
                .read(true)
                .write(true)
                .open(file)
                .unwrap();
            let _ = rx.recv_timeout(Duration::from_secs(5));
            panic!("queue list operation blocked on a FIFO");
        }
    }
}
#[test]
fn the_first_add_makes_a_private_list_and_the_second_writes_nothing() {
    let h = Home::new("first");
    let paths = h.paths();
    assert_eq!(paths.file(), h.0.join(".shipmaster/queues"));
    assert!(!h.0.join(".shipmaster").exists());
    assert!(paths.read().unwrap().is_empty());
    let first = h.0.join("first.toml");
    assert!(paths.add(&first).unwrap());
    let bytes = format!("{}\n", first.display()).into_bytes();
    assert_eq!(fs::read(paths.file()).unwrap(), bytes);
    assert_eq!(
        fs::metadata(h.0.join(".shipmaster"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o700
    );
    assert_eq!(
        fs::metadata(paths.file()).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert_eq!(paths.read().unwrap(), std::slice::from_ref(&first));
    let modified = fs::metadata(paths.file()).unwrap().modified().unwrap();
    assert!(!paths.add(&first).unwrap());
    let held = File::open(paths.file()).unwrap();
    held.lock().unwrap();
    assert!(!paths.add(&first).unwrap());
    assert_eq!(
        fs::metadata(paths.file()).unwrap().modified().unwrap(),
        modified
    );
    assert_eq!(fs::read(paths.file()).unwrap(), bytes);
    drop(held);
    let second = h.0.join("second.toml");
    assert!(paths.add(&second).unwrap());
    assert_eq!(paths.read().unwrap(), [first, second]);
    let existing = Home::new("existing");
    existing.list(b"");
    fs::set_permissions(
        existing.0.join(".shipmaster"),
        fs::Permissions::from_mode(0o755),
    )
    .unwrap();
    fs::set_permissions(existing.paths().file(), fs::Permissions::from_mode(0o644)).unwrap();
    assert!(existing.paths().add(Path::new("/q.toml")).unwrap());
    assert_eq!(
        fs::metadata(existing.0.join(".shipmaster"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o755
    );
    assert_eq!(
        fs::metadata(existing.paths().file())
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o644
    );
}
#[test]
fn adds_at_once_keep_every_line() {
    let h = Home::new("parallel");
    h.list(b"/first.toml");
    let barrier = Arc::new(Barrier::new(8));
    let workers: Vec<_> = (0..8)
        .map(|n| {
            let b = barrier.clone();
            let p = h.paths();
            std::thread::spawn(move || {
                b.wait();
                p.add(Path::new(&format!("/q{n}.toml"))).unwrap()
            })
        })
        .collect();
    let results: Vec<_> = workers.into_iter().map(|w| w.join().unwrap()).collect();
    assert_eq!(results, vec![true; 8]);
    let paths = h.paths();
    let before = fs::read(paths.file()).unwrap();
    assert!(before.ends_with(b"\n"));
    let lines = paths.read().unwrap();
    assert_eq!(lines[0], Path::new("/first.toml"));
    let mut sorted = lines.clone();
    sorted.sort();
    let mut expected = vec![PathBuf::from("/first.toml")];
    expected.extend((0..8).map(|n| PathBuf::from(format!("/q{n}.toml"))));
    expected.sort();
    assert_eq!(sorted, expected);
    let held = File::open(paths.file()).unwrap();
    held.lock().unwrap();
    error(
        paths.add(Path::new("/new.toml")),
        &format!(
            "another process holds the lock of {}",
            paths.file().display()
        ),
    );
    assert_eq!(paths.read().unwrap(), lines);
    assert_eq!(fs::read(paths.file()).unwrap(), before);
    drop(held);
    h.list(b"\n/first.toml\r\n/first.toml\n /untrimmed \n\r\n");
    assert_eq!(
        paths.read().unwrap(),
        [
            PathBuf::from("/first.toml"),
            PathBuf::from("/first.toml"),
            PathBuf::from(" /untrimmed ")
        ]
    );
}
#[test]
fn a_list_that_is_no_plain_file_is_an_error() {
    let mut failures = vec![];
    for kind in [
        "folder-link",
        "folder-file",
        "link",
        "dangling",
        "fifo",
        "directory",
        "hardlink",
        "large",
        "utf8",
    ] {
        let h = Home::new(kind);
        let paths = h.paths();
        let folder = h.0.join(".shipmaster");
        let target = h.0.join("target");
        fs::create_dir(&target).unwrap();
        let saved = target.join("saved");
        fs::write(&saved, b"unchanged").unwrap();
        let why = match kind {
            "folder-link" => {
                symlink(&target, &folder).unwrap();
                format!("{} is a symlink", folder.display())
            }
            "folder-file" => {
                fs::write(&folder, b"unchanged").unwrap();
                format!("{} is not a folder", folder.display())
            }
            _ => {
                fs::create_dir(&folder).unwrap();
                let suffix = match kind {
                    "link" => {
                        symlink(&saved, paths.file()).unwrap();
                        "is a symlink"
                    }
                    "dangling" => {
                        symlink(target.join("missing"), paths.file()).unwrap();
                        "is a symlink"
                    }
                    "fifo" => {
                        assert!(
                            Command::new("/usr/bin/mkfifo")
                                .arg(paths.file())
                                .status()
                                .unwrap()
                                .success()
                        );
                        "is not a regular file"
                    }
                    "directory" => {
                        fs::create_dir(paths.file()).unwrap();
                        "is not a regular file"
                    }
                    "hardlink" => {
                        fs::hard_link(&saved, paths.file()).unwrap();
                        "has 2 hard links"
                    }
                    "large" => {
                        fs::write(paths.file(), vec![b'x'; 65_537]).unwrap();
                        "is larger than 64 KiB"
                    }
                    "utf8" => {
                        fs::write(paths.file(), [0xff]).unwrap();
                        "is not UTF-8 text"
                    }
                    _ => unreachable!(),
                };
                format!("{} {suffix}", paths.file().display())
            }
        };
        let before = fs::symlink_metadata(paths.file())
            .ok()
            .filter(|m| m.file_type().is_file())
            .map(|_| fs::read(paths.file()).unwrap());
        for add in [false, true] {
            let result = if kind == "fifo" {
                bounded(paths.clone(), add)
            } else {
                let r = if add {
                    paths.add(Path::new("/queue/new.toml")).map(|_| ())
                } else {
                    paths.read().map(|_| ())
                };
                match r {
                    Err(ToolError::Failed { what, detail }) if what == "queue list" => Ok(detail),
                    other => Err(format!("{other:?}")),
                }
            };
            if result != Ok(why.clone()) {
                failures.push(format!("{kind} add={add}: {result:?}, expected {why}"));
            }
        }
        if let Some(before) = before {
            assert_eq!(fs::read(paths.file()).unwrap(), before);
        }
        assert_eq!(fs::read(saved).unwrap(), b"unchanged");
        if kind == "folder-link" {
            assert!(!target.join("queues").exists());
        }
    }
    let h = Home::new("bad-path");
    for (p, why) in [
        (
            PathBuf::from("/tab\t.toml"),
            "the path holds a control character",
        ),
        (
            PathBuf::from(std::ffi::OsString::from_vec(b"/bad\xff".to_vec())),
            "the path is not UTF-8",
        ),
    ] {
        // Invalid paths take precedence even over an invalid list.
        h.list(&[0xff]);
        if std::panic::catch_unwind(|| error(h.paths().add(&p), why)).is_err() {
            failures.push(why.into());
        }
    }
    let p = Path::new("/new.toml");
    let line_len = p.as_os_str().len() + 1;
    for extra in [0, 1] {
        let h = Home::new(&format!("full-{extra}"));
        let mut bytes = vec![b'x'; 65_536 - line_len + extra];
        *bytes.last_mut().unwrap() = b'\n';
        h.list(&bytes);
        let result = h.paths().add(p);
        if extra == 0 {
            if !matches!(result, Ok(true)) {
                failures.push(format!("exact fit: {result:?}"));
            } else {
                assert_eq!(fs::metadata(h.paths().file()).unwrap().len(), 65_536);
                bytes.extend_from_slice(b"/new.toml\n");
                assert_eq!(fs::read(h.paths().file()).unwrap(), bytes);
            }
        } else {
            let why = format!(
                "{} is full, it holds at most 64 KiB",
                h.paths().file().display()
            );
            if std::panic::catch_unwind(|| error(result, &why)).is_err() {
                failures.push(why);
            }
            assert_eq!(fs::read(h.paths().file()).unwrap(), bytes);
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
