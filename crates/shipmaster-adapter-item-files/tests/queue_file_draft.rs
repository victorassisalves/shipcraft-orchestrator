#![allow(dead_code)]
//! Item 024: real queue files; no external tools.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_adapter_item_files::QueueFile;
use shipmaster_core::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

const ORQ: &str = "[projects.orq]\npath = \"../orq\"\n";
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
            "item024-{name}-{}-{stamp}-{}",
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
    fn read(&self, text: &str) -> Result<QueueSpec, QueueRefused> {
        QueueFile::new().read(&self.write("queues/queue.toml", text))
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).expect("remove only this test's temporary folder");
    }
}
fn invalid(t: &Temp, why: &str) -> String {
    format!(
        "{me} refused: queue file {} is not valid\nWhy: {why}\nNext: fix the queue file and run again",
        t.p("queues/queue.toml").display(),
        me = me!()
    )
}
fn refused(t: &Temp, text: &str) -> String {
    t.read(text).unwrap_err().refusal().text().to_owned()
}
fn unreadable(f: &Path, why: &str) -> String {
    format!(
        "{me} refused: queue file {} cannot be read\nWhy: {why}\nNext: give {me} the path of a queue file it can read",
        f.display(),
        me = me!()
    )
}
fn inside(f: &Path, p: &Path, d: &Path, n: &str) -> String {
    format!(
        "{me} refused: queue file {} is inside {}\nWhy: {} is inside {}, the folder of project {n} or its .orq folder, which agent sessions of {me} run can write; a session could change the queue, its limits or its flags\nNext: move the queue file outside every project folder and every project's .orq folder, then run again",
        f.display(),
        d.display(),
        p.display(),
        d.display(),
        me = me!()
    )
}
fn read_refusal(f: &Path) -> String {
    QueueFile::new()
        .read(f)
        .unwrap_err()
        .refusal()
        .text()
        .to_owned()
}
fn entry(project: &str, item: &str, list: QueueList) -> QueueEntry {
    QueueEntry::new(project, item, list)
}
fn check_invalid(t: &Temp, text: &str, why: &str) {
    assert_eq!(refused(t, text), invalid(t, why), "input: {text:?}");
}

#[test] // 14
fn queue_file_accepts_draft_and_child_passes_it_in_file_order() {
    let t = Temp::new("050-draft");
    let spec = t
        .read(&format!(
            "{ORQ}\n[run]\nflags = [\"--pack\", \"--draft\", \"--ci-cap=3\"]\n"
        ))
        .unwrap();
    assert_eq!(spec.flags(), ["--pack", "--draft", "--ci-cap=3"]);
    let request = ChildRequest::new(
        "p",
        "002",
        &t.p("orq"),
        spec.file(),
        spec.flags(),
        &t.p("log"),
    );
    let args = request.args();
    assert_eq!(
        &args[args.len() - 5..],
        &[
            std::ffi::OsString::from("--worktree"),
            format!("--queue={}", spec.file().display()).into(),
            "--pack".into(),
            "--draft".into(),
            "--ci-cap=3".into()
        ]
    );
}
