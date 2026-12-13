#![cfg(unix)]
use shipmaster_adapter_journal::ItemLockFiles;
use shipmaster_core::{
    Areas, ItemHolder, ItemLockGuard, ItemLockTake, ItemLocks, RunStep, Timestamp,
};
use std::{
    fs,
    os::unix::fs::symlink,
    path::{Path, PathBuf},
};
struct Case(PathBuf);
impl Case {
    fn new(name: &str) -> Self {
        let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("orq-098-{name}-{}", std::process::id()));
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
#[test]
fn a_written_step_reads_back_for_its_holder() {
    let c = Case::new("read-back");
    let locks = c.locks();
    let _guard = take(&locks);
    for (step, name) in [
        (RunStep::Red, "red"),
        (RunStep::Draft, "draft"),
        (RunStep::Green, "green"),
        (RunStep::Fix, "fix"),
        (RunStep::Pr, "pr"),
        (RunStep::MergeWait, "merge_wait"),
    ] {
        locks.write_step("p1", "901", step).unwrap();
        assert_eq!(
            fs::read_to_string(c.path()).expect("write_step creates its record"),
            line(name)
        );
        assert!(!c.0.join("steps/p1-901.step.tmp").exists());
        assert_eq!(locks.step("p1", "901", &holder(&locks)), Some(step));
    }
}
#[test]
fn a_step_orq_did_not_write_for_this_holder_is_not_read() {
    let c = Case::new("refuse");
    let locks = c.locks();
    let _guard = take(&locks);
    c.steps();
    let h = holder(&locks);
    assert_eq!(locks.step("p1", "901", &h), None);
    let valid = line("red");
    let other_pid = if std::process::id() == 4242 {
        4343
    } else {
        4242
    };
    for text in [
        format!("{{\"v\":1,\"pid\":{other_pid},\"step\":\"red\"}}\n"),
        valid.trim_end().into(),
        valid.replace('\n', "\r\n"),
        format!("{valid}{valid}"),
        valid.replace("}\n", ",\"x\":1}\n"),
        valid.replace("\"v\":1", "\"v\":2"),
        line("ci"),
        line("Red"),
        valid.replace(
            &format!("\"pid\":{}", std::process::id()),
            &format!("\"pid\":\"{}\"", std::process::id()),
        ),
        String::new(),
        " ".repeat(4097),
    ] {
        fs::write(c.path(), &text).unwrap();
        assert_eq!(locks.step("p1", "901", &h), None, "record {text:?}");
    }
}
#[test]
fn writing_a_step_replaces_a_link_and_never_follows_it() {
    let c = Case::new("link");
    let locks = c.locks();
    let _guard = take(&locks);
    c.steps();
    let outside = c.0.join("outside");
    fs::write(&outside, "keep\n").unwrap();
    symlink(&outside, c.path()).unwrap();
    locks.write_step("p1", "901", RunStep::Green).unwrap();
    assert_eq!(fs::read_to_string(outside).unwrap(), "keep\n");
    assert!(fs::symlink_metadata(c.path()).unwrap().is_file());
    assert_eq!(fs::read_to_string(c.path()).unwrap(), line("green"));
}
#[test]
fn taking_the_lock_drops_an_earlier_step() {
    let c = Case::new("stale");
    let locks = c.locks();
    c.steps();
    fs::write(c.path(), line("merge_wait")).unwrap();
    let _guard = take(&locks);
    assert!(!c.path().exists());
    assert_eq!(locks.step("p1", "901", &holder(&locks)), None);
}
