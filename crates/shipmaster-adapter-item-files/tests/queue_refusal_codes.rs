//! Item 082: stable codes and cited arguments from the real queue reader.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_adapter_item_files::QueueFile;
use shipmaster_core::*;
use std::fs;
use std::os::unix::fs::symlink;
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
            "item082-{name}-{}-{stamp}-{}",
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
fn invalid(t: &Temp, why: &str) -> String {
    format!(
        "{me} refused: queue file {} is not valid\nWhy: {why}\nNext: fix the queue file and run again",
        t.p("queues/queue.toml").display(),
        me = me!()
    )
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

#[test]
fn queue_file_refusals_carry_their_codes() {
    let t = Temp::new("codes");
    let missing = t.p("queues/none.toml");
    let folder = t.p("queues/dir.toml");
    fs::create_dir(&folder).unwrap();
    let link = t.p("queues/dangling.toml");
    symlink(&missing, &link).unwrap();
    let huge = t.p("queues/huge.toml");
    fs::write(&huge, vec![b' '; (1 << 20) + 1]).unwrap();
    let invalid_limit = t.write(
        "queues/queue.toml",
        &format!("{ORQ}[limits]\nsessions = 3\n"),
    );
    let syntax = t.write("queues/syntax.toml", "not toml");
    let inside_path = t.write("orq/q.toml", "[projects.orq]\npath = \".\"\n");
    let escaped = t.p("queues/a'\n.toml");
    let cases = [
        (
            missing.clone(),
            "queue_file_missing",
            Some(unreadable(
                &missing,
                &format!("{} does not exist", missing.display()),
            )),
        ),
        (link, "queue_file_missing", None),
        (
            folder.clone(),
            "queue_file_unreadable",
            Some(unreadable(
                &folder,
                &format!("{} is not a regular file", folder.display()),
            )),
        ),
        (huge, "queue_file_unreadable", None),
        (
            invalid_limit,
            "queue_file_invalid",
            Some(invalid(&t, "limits.sessions is 3; it must be from 1 to 2")),
        ),
        (syntax, "queue_file_invalid", None),
        (
            inside_path.clone(),
            "queue_file_inside_project",
            Some(inside(&inside_path, &inside_path, &t.p("orq"), "orq")),
        ),
        (escaped, "queue_file_missing", None),
    ];
    for (path, code, want) in cases {
        let r = QueueFile::new().read(&path).unwrap_err().refusal().clone();
        if let Some(want) = want {
            assert_eq!(r.text(), want);
        }
        assert_eq!(r.code(), code);
        let shown = path.display().to_string().escape_debug().to_string();
        assert_eq!(r.args(), &[(refusal_arg::FILE, shown.clone())]);
        assert!(r.text().contains(&shown));
    }
}
