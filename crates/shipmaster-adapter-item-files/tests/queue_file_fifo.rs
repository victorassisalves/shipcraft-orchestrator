include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_adapter_item_files::QueueFile;
use shipmaster_core::QueueSource;
use std::fs::{self, OpenOptions};
use std::os::unix::fs::{FileTypeExt, PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    mpsc,
};
use std::thread;
use std::time::Duration;
struct Temp {
    root: PathBuf,
}
impl Temp {
    fn new(name: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "item034-{name}-{}-{stamp}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).unwrap();
        let t = Self {
            root: root.canonicalize().unwrap(),
        };
        for dir in ["orq", "site", "queues"] {
            fs::create_dir_all(t.p(dir)).unwrap();
        }
        t
    }
    fn p(&self, rel: &str) -> PathBuf {
        self.root.join(rel)
    }
    fn write(&self, rel: &str, text: &str) -> PathBuf {
        let path = self.p(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, text).unwrap();
        path
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).expect("remove only this test's temporary folder");
    }
}

fn unreadable(path: &Path) -> String {
    let shown = path.display().to_string().escape_debug().to_string();
    format!(
        "{me} refused: queue file {shown} cannot be read\nWhy: {shown} is not a regular file\nNext: give {me} the path of a queue file it can read",
        me = me!()
    )
}
fn bounded(path: PathBuf) -> Result<(String, bool), String> {
    let (tx, rx) = mpsc::channel();
    let input = path.clone();
    let worker = thread::spawn(move || {
        let result = match QueueFile::new().read(&input) {
            Err(e) => Ok((e.refusal().text().to_owned(), e.content().is_none())),
            Ok(value) => Err(format!("{value:?}")),
        };
        let _ = tx.send(result);
    });
    match rx.recv_timeout(Duration::from_secs(5)) {
        Ok(result) => {
            worker.join().unwrap();
            result
        }
        Err(mpsc::RecvTimeoutError::Timeout) => {
            let unblock = OpenOptions::new()
                .read(true)
                .write(true)
                .open(&path)
                .unwrap();
            let second = rx.recv_timeout(Duration::from_secs(5));
            drop(unblock);
            if second.is_ok() {
                worker.join().unwrap();
            } else {
                drop(worker);
            }
            panic!("QueueFile::read blocked on a FIFO");
        }
        Err(e) => {
            worker.join().unwrap();
            panic!("reader disconnected: {e}");
        }
    }
}
#[test] // criterion 1: ordinary FIFO and symlink boundary
fn fifo_and_its_link_are_refused_without_blocking() {
    let t = Temp::new("fifo");
    let fifo = t.p("q.toml");
    assert!(
        Command::new("/usr/bin/mkfifo")
            .arg(&fifo)
            .status()
            .unwrap()
            .success()
    );
    let link = t.p("link.toml");
    symlink(&fifo, &link).unwrap();
    // Catch each deadline failure so both the ordinary and link case are exercised.
    let mut failures = vec![];
    for path in [fifo.clone(), link] {
        let expected = Ok((unreadable(&path), true));
        match std::panic::catch_unwind(|| bounded(path.clone())) {
            Ok(actual) => assert_eq!(actual, expected),
            Err(_) => failures.push(path),
        }
    }
    assert!(fs::metadata(&fifo).unwrap().file_type().is_fifo());
    assert!(
        failures.is_empty(),
        "QueueFile::read blocked on a FIFO: {failures:?}"
    );
}
#[test] // criterion 1: read-only regular-file control
fn read_only_regular_queue_still_reads() {
    let t = Temp::new("readonly");
    let path = t.write("ro.toml", "[projects.orq]\npath = \"orq\"\n");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o444)).unwrap();
    let result = QueueFile::new().read(&path);
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(
        result.unwrap().projects()[0].path(),
        Some(t.p("orq").as_path())
    );
}
