//! Item 068: refuse links below trusted roots before writing.
use shipmaster_adapter_journal::{ItemLockFiles, JournalFiles, QueueLockFile, SlotFiles};
use shipmaster_core::*;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
fn t() -> Timestamp {
    Timestamp::from_unix_millis(1796565787120)
}
struct Case {
    root: PathBuf,
}
impl Case {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "item068-{}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).unwrap();
        Self {
            root: root.canonicalize().unwrap(),
        }
    }
    fn dir(&self, name: &str) -> PathBuf {
        let p = self.root.join(name);
        fs::create_dir_all(&p).unwrap();
        p
    }
    fn linked(&self, part: &str) -> (PathBuf, PathBuf) {
        let g = self.dir("g");
        let elsewhere = self.dir("elsewhere");
        let link = g.join(part);
        fs::create_dir_all(link.parent().unwrap()).unwrap();
        symlink(&elsewhere, link).unwrap();
        (g, elsewhere)
    }
}
impl Drop for Case {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).unwrap();
    }
}
fn empty(p: &Path) {
    assert_eq!(fs::read_dir(p).unwrap().count(), 0, "{}", p.display());
}
fn fail(what: &str, detail: impl Into<String>) -> ToolError {
    ToolError::Failed {
        what: what.into(),
        detail: detail.into(),
    }
}
fn refusal(what: &str, action: &str, path: &Path, part: &str) -> ToolError {
    fail(
        what,
        format!("cannot {action} {}: {part} is a symlink", path.display()),
    )
}
fn pk() -> Pack {
    Pack::new(
        PackKind::Green,
        &ItemSpec::new("002", "A title", Lane::Behavior, Some("fn run();")),
        "docs/items/item-002-rounds-and-sha.md",
    )
    .with_rules("# rules\n")
}
#[test]
fn run_lock_refuses_a_symlinked_leaf_and_never_touches_its_target() {
    let c = Case::new();
    let g = c.dir("g");
    let outside = c.root.join("outside.txt");
    fs::write(&outside, "keep\n").unwrap();
    fs::create_dir(g.join("orq")).unwrap();
    symlink("../../outside.txt", g.join("orq/run.lock")).unwrap();
    let j = JournalFiles::new();
    let want = refusal("run lock", "take", &g.join("orq/run.lock"), "orq/run.lock");
    let got = j.acquire(&g, "901", t());
    j.release();
    assert_eq!(fs::read(&outside).unwrap(), b"keep\n");
    assert_eq!(got, Err(want.clone()));
    fs::remove_file(&outside).unwrap();
    assert_eq!(j.acquire(&g, "901", t()), Err(want));
    assert!(!outside.exists());
}
#[test]
fn run_lock_refuses_a_symlinked_orq_folder() {
    let c = Case::new();
    let (g, elsewhere) = c.linked("orq");
    let j = JournalFiles::new();
    let got = j.acquire(&g, "901", t());
    j.release();
    assert_eq!(
        got,
        Err(refusal("run lock", "take", &g.join("orq/run.lock"), "orq"))
    );
    empty(&elsewhere);
}
#[test]
fn a_git_dir_given_through_a_symlink_is_trusted() {
    let c = Case::new();
    let real = c.dir("real");
    let g = c.root.join("g");
    symlink(&real, &g).unwrap();
    let j = JournalFiles::new();
    assert_eq!(j.acquire(&g, "901", t()), Ok(None));
    j.release();
    assert!(j.open(&g).is_ok());
    for name in ["run.lock", "journal.jsonl"] {
        assert!(
            fs::symlink_metadata(real.join("orq").join(name))
                .unwrap()
                .is_file()
        );
    }
}
#[test]
fn journal_refuses_a_symlinked_orq_folder_or_leaf() {
    for part in ["orq", "orq/journal.jsonl"] {
        let c = Case::new();
        let g = c.dir("g");
        let elsewhere = c.dir("elsewhere");
        if part == "orq" {
            symlink("../elsewhere", g.join(part)).unwrap();
        } else {
            fs::create_dir(g.join("orq")).unwrap();
            symlink("../../outside.jsonl", g.join(part)).unwrap();
        }
        assert_eq!(
            JournalFiles::new().open(&g).err(),
            Some(refusal(
                "journal",
                "open",
                &g.join("orq/journal.jsonl"),
                part
            ))
        );
        empty(&elsewhere);
        assert!(fs::symlink_metadata(c.root.join("outside.jsonl")).is_err());
    }
}
#[test]
fn packs_and_readings_refuse_a_symlinked_folder_below_the_git_dir() {
    for part in ["orq/items", "orq/items/002", "orq/items/002/packs"] {
        let c = Case::new();
        let (g, elsewhere) = c.linked(part);
        let path = g.join(format!("orq/items/002/packs/{}.txt", pk().version()));
        assert_eq!(
            JournalFiles::new().keep(&g, "002", &pk()),
            Err(refusal("pack", "write", &path, part))
        );
        empty(&elsewhere);
    }
    let c = Case::new();
    let part = "orq/items/002/draft";
    let (g, elsewhere) = c.linked(part);
    assert_eq!(
        JournalFiles::new().keep_readings(&g, "002", 1, "r\n"),
        Err(refusal(
            READINGS_FILE,
            "write",
            &g.join("orq/items/002/draft/readings-1.md"),
            part
        ))
    );
    empty(&elsewhere);
}
#[test]
fn wrong_test_move_refuses_a_symlinked_folder_and_keeps_the_report() {
    // The fallback control runs first so a failing refusal cannot hide it.
    let c = Case::new();
    let w = c.dir("w");
    let g = c.dir("g");
    let path = g.join("orq/items/002/wrong-test/green-1.json");
    fs::create_dir_all(&path).unwrap();
    fs::write(w.join(WRONG_TEST_FILE), "{}\n").unwrap();
    let got = JournalFiles::new().keep_report(&w, &g, "002", 1);
    assert!(
        matches!(got, Err(ToolError::Failed { what, detail }) if what == WRONG_TEST_FILE && detail.starts_with(&format!("cannot move it to {}: ", path.display())))
    );
    assert_eq!(fs::read(w.join(WRONG_TEST_FILE)).unwrap(), b"{}\n");
    assert_eq!(
        fs::read_dir(path.parent().unwrap())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect::<Vec<_>>(),
        ["green-1.json"]
    );
    let c = Case::new();
    let w = c.dir("w");
    let part = "orq/items/002/wrong-test";
    let (g, elsewhere) = c.linked(part);
    fs::write(w.join(WRONG_TEST_FILE), "{}\n").unwrap();
    assert_eq!(
        JournalFiles::new().keep_report(&w, &g, "002", 1),
        Err(refusal(
            WRONG_TEST_FILE,
            "move it to",
            &g.join("orq/items/002/wrong-test/green-1.json"),
            part
        ))
    );
    assert_eq!(fs::read(w.join(WRONG_TEST_FILE)).unwrap(), b"{}\n");
    empty(&elsewhere);
}
#[test]
fn a_symlinked_leaf_name_is_replaced_and_a_link_outside_the_walk_is_ignored() {
    let c = Case::new();
    let w = c.dir("w");
    let g = c.dir("g");
    let parked = c.dir("parked");
    let outside = c.root.join("outside.json");
    fs::write(&outside, "keep\n").unwrap();
    fs::write(w.join(WRONG_TEST_FILE), "{}\n").unwrap();
    let path = g.join("orq/items/002/wrong-test/green-1.json");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    symlink(&outside, &path).unwrap();
    symlink(parked, g.join("orq/items/other")).unwrap();
    assert_eq!(
        JournalFiles::new().keep_report(&w, &g, "002", 1),
        Ok(path.clone())
    );
    assert!(fs::symlink_metadata(&path).unwrap().is_file());
    assert_eq!(fs::read(path).unwrap(), b"{}\n");
    assert_eq!(fs::read(outside).unwrap(), b"keep\n");
}
#[test]
fn queue_lock_refuses_a_symlinked_queue_folder() {
    let c = Case::new();
    let f = c.dir("q.toml.orq");
    let outside = c.root.join("outside.txt");
    fs::write(&outside, "keep\n").unwrap();
    symlink(&outside, f.join("queue.lock")).unwrap();
    assert_eq!(
        QueueLockFile::new(&f).take(t()).err(),
        Some(fail(
            "queue lock",
            format!("cannot take {}/queue.lock: not a regular file", f.display())
        ))
    );
    assert_eq!(fs::read(outside).unwrap(), b"keep\n");
    let c = Case::new();
    let elsewhere = c.dir("elsewhere");
    let f = c.root.join("q.toml.orq");
    symlink(&elsewhere, &f).unwrap();
    assert_eq!(
        QueueLockFile::new(&f).take(t()).err(),
        Some(fail("queue lock", format!("{} is a symlink", f.display())))
    );
    empty(&elsewhere);
}
#[test]
fn item_locks_refuse_a_symlinked_queue_folder_or_items_folder() {
    for items in [false, true] {
        let c = Case::new();
        let elsewhere = c.dir("elsewhere");
        let f = c.root.join("q.toml.orq");
        let link = if items {
            fs::create_dir(&f).unwrap();
            f.join("items")
        } else {
            f.clone()
        };
        symlink(&elsewhere, &link).unwrap();
        assert_eq!(
            ItemLockFiles::new(&f)
                .take("p1", "901", &Areas::named(&["a"]), t())
                .err(),
            Some(fail(
                "item lock",
                format!("{} is a symlink", link.display())
            ))
        );
        empty(&elsewhere);
    }
}
struct NoSession;
impl SessionProbe for NoSession {
    fn running(&self, _git_dir: &Path) -> Result<Option<LiveSession>, ToolError> {
        Ok(None)
    }
}
#[test]
fn slots_refuse_a_symlinked_queue_folder() {
    let c = Case::new();
    let elsewhere = c.dir("elsewhere");
    let f = c.root.join("q.toml.orq");
    symlink(&elsewhere, &f).unwrap();
    assert_eq!(
        SlotFiles::new(&f, Arc::new(NoSession))
            .try_take(SlotKind::Session, 1, &c.root)
            .err(),
        Some(fail("slot", format!("{} is a symlink", f.display())))
    );
    empty(&elsewhere);
}
