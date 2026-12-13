#![cfg(unix)]
use shipmaster_adapter_journal::ItemLockFiles;
use shipmaster_core::{
    Areas, ItemHolder, ItemLockGuard, ItemLockTake, ItemLocks, RunStep, Timestamp, ToolError,
};
use std::{
    fs,
    path::{Path, PathBuf},
};
struct Case(PathBuf);
impl Case {
    fn new(name: &str) -> Self {
        let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("orq-101-{name}-{}", std::process::id()));
        assert!(!path.exists(), "case folder must be fresh");
        fs::create_dir_all(&path).unwrap();
        Self(path.canonicalize().unwrap())
    }
    fn locks(&self) -> ItemLockFiles {
        ItemLockFiles::new(&self.0)
    }
    fn path(&self) -> PathBuf {
        self.0.join("steps/p1-901.step")
    }
    fn steps(&self) {
        fs::create_dir(self.0.join("steps")).unwrap();
    }
}
impl Drop for Case {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
fn take(locks: &ItemLockFiles) -> ItemLockGuard {
    match locks
        .take(
            "p1",
            "901",
            &Areas::named(&["a"]),
            Timestamp::parse("2026-01-05T10:00:00.000Z").unwrap(),
        )
        .unwrap()
    {
        ItemLockTake::Taken(guard) => guard,
        other => panic!("expected Taken: {other:?}"),
    }
}
fn holder(locks: &ItemLockFiles) -> ItemHolder {
    locks
        .probe("p1", "901")
        .unwrap()
        .unwrap()
        .holder()
        .unwrap()
        .clone()
}
fn line(step: &str) -> String {
    format!(
        "{{\"v\":1,\"pid\":{},\"step\":\"{step}\"}}\n",
        std::process::id()
    )
}

fn mkfifo(path: &Path) {
    assert!(
        std::process::Command::new("/usr/bin/mkfifo")
            .arg(path)
            .status()
            .unwrap()
            .success()
    );
}
fn within<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
    let (tx, rx) = std::sync::mpsc::channel();
    let join = std::thread::spawn(move || {
        tx.send(work()).ok();
    });
    let result = rx
        .recv_timeout(std::time::Duration::from_secs(10))
        .expect("the step file operation blocked");
    join.join().unwrap();
    result
}
#[test]
fn a_fifo_at_the_step_file_reads_as_no_step() {
    let c = Case::new("read-fifo");
    let locks = c.locks();
    let _guard = take(&locks);
    let h = holder(&locks);
    c.steps();
    mkfifo(&c.path());
    assert_eq!(within(move || locks.step("p1", "901", &h)), None);
}
#[test]
fn writing_a_step_clears_a_fifo_left_at_its_temp_file() {
    let c = Case::new("temp-fifo");
    let locks = c.locks();
    let _guard = take(&locks);
    c.steps();
    let tmp = c.0.join("steps/p1-901.step.tmp");
    mkfifo(&tmp);
    assert_eq!(
        within(move || locks.write_step("p1", "901", RunStep::Draft)),
        Ok(())
    );
    assert!(fs::symlink_metadata(c.path()).unwrap().is_file());
    assert_eq!(fs::read_to_string(c.path()).unwrap(), line("draft"));
    assert!(!tmp.exists());
    let locks = c.locks();
    assert_eq!(
        locks.step("p1", "901", &holder(&locks)),
        Some(RunStep::Draft)
    );
}
#[test]
fn writing_a_step_refuses_a_folder_at_its_temp_file() {
    let c = Case::new("temp-folder");
    let locks = c.locks();
    let _guard = take(&locks);
    c.steps();
    let tmp = c.0.join("steps/p1-901.step.tmp");
    fs::create_dir(&tmp).unwrap();
    assert_eq!(
        within(move || locks.write_step("p1", "901", RunStep::Red)),
        Err(ToolError::Failed {
            what: "item step".into(),
            detail: format!(
                "cannot write {}: {} is not a regular file",
                c.path().display(),
                tmp.display()
            ),
        })
    );
    assert!(tmp.is_dir());
    assert!(!c.path().exists());
}
#[test]
fn writing_a_step_replaces_a_fifo_at_its_file() {
    let c = Case::new("replace-fifo");
    let locks = c.locks();
    let _guard = take(&locks);
    c.steps();
    mkfifo(&c.path());
    assert_eq!(
        within(move || locks.write_step("p1", "901", RunStep::Pr)),
        Ok(())
    );
    assert!(fs::symlink_metadata(c.path()).unwrap().is_file());
    assert_eq!(fs::read_to_string(c.path()).unwrap(), line("pr"));
}
