//! Item 024: real queue files; no external tools.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_adapter_item_files::QueueFile;
use shipmaster_core::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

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

#[test] // 8
fn per_project_boolean_is_opt_in() {
    let t = Temp::new("052-queue");
    for p in ["p1", "p2", "p3"] {
        fs::create_dir(t.p(p)).unwrap();
    }
    let s=t.read("[projects.p1]\npath = \"../p1\"\nwip = 1\ncard_gate = true\n[projects.p2]\npath = \"../p2\"\nwip = 1\ncard_gate = false\n[projects.p3]\npath = \"../p3\"\n").unwrap();
    assert_eq!(s.projects().len(), 3);
    for (p, (name, wip, gate)) in
        s.projects()
            .iter()
            .zip([("p1", 1, true), ("p2", 1, false), ("p3", 2, false)])
    {
        assert_eq!((p.name(), p.wip(), p.card_gate()), (name, wip, gate));
        assert_eq!(p.path(), Some(t.p(name).as_path()));
    }
}
#[test] // 9
fn wrong_types_and_unknown_key_refusals() {
    let t = Temp::new("052-types");
    for value in ["\"yes\"", "1"] {
        assert_eq!(
            refused(
                &t,
                &format!("[projects.p1]\npath = \"../orq\"\ncard_gate = {value}\n")
            ),
            invalid(&t, "projects.p1.card_gate must be a boolean")
        );
    }
    assert_eq!(
        refused(&t, "[projects.p1]\npath = \"../orq\"\ncrad_gate = true\n"),
        invalid(&t, "unknown key projects.p1.crad_gate")
    );
}
