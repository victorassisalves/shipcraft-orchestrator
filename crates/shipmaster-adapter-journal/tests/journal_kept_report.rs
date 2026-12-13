use shipmaster_adapter_journal::JournalFiles;
use shipmaster_core::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
struct Case {
    root: PathBuf,
}
impl Case {
    fn new(name: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "item012-{name}-{}-{stamp}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).unwrap();
        Self {
            root: root.canonicalize().unwrap(),
        }
    }
    fn dir(&self, name: &str) -> PathBuf {
        let p = self.root.join(name);
        fs::create_dir(&p).unwrap();
        p
    }
}
impl Drop for Case {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).expect("remove only this case's folder");
    }
}

#[test] // criterion 12
fn kept_report_finds_exact_attempt_without_writes_and_rejects_unsafe_ids() {
    let c = Case::new("038-kept");
    let common = c.dir("common");
    let j = JournalFiles::new();
    assert_eq!(j.kept_report(&common, "002", 1), Ok(None));
    assert_eq!(fs::read_dir(&common).unwrap().count(), 0);
    let target = common.join("orq/items/002/wrong-test/green-1.json");
    fs::create_dir_all(target.parent().unwrap()).unwrap();
    fs::write(&target, b"any\0bytes").unwrap();
    assert_eq!(j.kept_report(&common, "002", 1), Ok(Some(target.clone())));
    assert_eq!(j.kept_report(&common, "002", 2), Ok(None));
    assert_eq!(fs::read(&target).unwrap(), b"any\0bytes");
    let root = c.dir("checkout");
    fs::write(root.join(WRONG_TEST_FILE), "report").unwrap();
    let kept = j.keep_report(&root, &common, "002", 3).unwrap();
    assert_eq!(j.kept_report(&common, "002", 3), Ok(Some(kept)));
    for id in ["../x", "", ".", "..", "a/b", "a\\b", "a\nb"] {
        assert_eq!(
            j.kept_report(&common, id, 1),
            Err(ToolError::Failed {
                what: WRONG_TEST_FILE.into(),
                detail: format!(
                    "item id {} cannot name a folder",
                    id.chars().filter(|c| !c.is_control()).collect::<String>()
                )
            })
        );
    }
    // symlink_metadata must see a dangling symlink, too.
    let link = common.join("orq/items/002/wrong-test/green-4.json");
    std::os::unix::fs::symlink("missing", &link).unwrap();
    assert_eq!(j.kept_report(&common, "002", 4), Ok(Some(link)));
    // A regular file in an ancestor is a read error, not absence.
    fs::write(common.join("orq/items/blocked"), "file").unwrap();
    let blocked = common.join("orq/items/blocked/wrong-test/green-1.json");
    let error = fs::symlink_metadata(&blocked).unwrap_err();
    assert_eq!(
        j.kept_report(&common, "blocked", 1),
        Err(ToolError::Failed {
            what: WRONG_TEST_FILE.into(),
            detail: format!("cannot read {}: {error}", blocked.display())
        })
    );
}
