//! Item 024: bare queue file path, isolated because cwd is process-wide.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_adapter_item_files::QueueFile;
use shipmaster_core::QueueSource;
use std::fs;
use std::os::unix::fs::symlink;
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
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).expect("remove only this test's temporary folder");
    }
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

#[test] // AC 19
fn bare_filename_still_checks_the_symlink_place_inside_a_project() {
    let t = Temp::new("bare-name");
    fs::write(
        t.p("queues/real.toml"),
        "[projects.orq]\npath = \"../orq\"\n",
    )
    .unwrap();
    symlink(t.p("queues/real.toml"), t.p("orq/queue.toml")).unwrap();
    struct Restore(PathBuf);
    impl Drop for Restore {
        fn drop(&mut self) {
            std::env::set_current_dir(&self.0).unwrap();
        }
    }
    let restore = Restore(std::env::current_dir().unwrap());
    std::env::set_current_dir(t.p("orq")).unwrap();
    let result = QueueFile::new().read(Path::new("queue.toml"));
    drop(restore);
    assert_eq!(
        result.unwrap_err().refusal().text(),
        inside(
            Path::new("queue.toml"),
            &t.p("orq/queue.toml"),
            &t.p("orq"),
            "orq"
        )
    );
}
