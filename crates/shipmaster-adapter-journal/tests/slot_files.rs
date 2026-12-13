include!("../../shipmaster-cli/tests/fixtures/me.rs");

use SlotKind::{Runner, Session};
use serde_json::{Value, json};
use shipmaster_adapter_journal::SlotFiles;
use shipmaster_core::{LiveSession, SessionProbe, SlotGuard, SlotKind, Slots, ToolError};
use std::ffi::OsStr;
use std::fs::{self, OpenOptions, TryLockError};
use std::os::unix::{
    ffi::OsStrExt,
    fs::{PermissionsExt, symlink},
    process::CommandExt,
};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{
    Arc, Barrier, Mutex,
    atomic::{AtomicUsize, Ordering},
};
use std::time::{Duration, Instant};

const NOT: &str = concat!(
    "not a slot holder ",
    me!(),
    " wrote; empty it once no ",
    me!(),
    " run holds it"
);
struct Case {
    root: PathBuf,
    f: PathBuf,
    d: PathBuf,
    r: PathBuf,
}
impl Case {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "item025-{}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).unwrap();
        let root = root.canonicalize().unwrap();
        Self {
            f: root.join("q.toml.orq"),
            d: root.join("p/.git"),
            r: root.join("w/.git"),
            root,
        }
    }
    fn slots(&self, answer: Result<Option<LiveSession>, ToolError>) -> (SlotFiles, Arc<FakeProbe>) {
        let probe = Arc::new(FakeProbe {
            calls: Mutex::new(vec![]),
            answer,
        });
        (SlotFiles::new(&self.f, probe.clone()), probe)
    }
    fn empty(&self) -> (SlotFiles, Arc<FakeProbe>) {
        self.slots(Ok(None))
    }
    fn path(&self, kind: SlotKind, index: u32) -> PathBuf {
        self.f.join(format!("{}-{index}.lock", kind.name()))
    }
}
impl Drop for Case {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).unwrap();
    }
}
struct FakeProbe {
    calls: Mutex<Vec<PathBuf>>,
    answer: Result<Option<LiveSession>, ToolError>,
}
impl SessionProbe for FakeProbe {
    fn running(&self, git_dir: &Path) -> Result<Option<LiveSession>, ToolError> {
        self.calls.lock().unwrap().push(git_dir.into());
        self.answer.clone()
    }
}
impl FakeProbe {
    fn calls(&self, expected: &[PathBuf]) {
        assert_eq!(*self.calls.lock().unwrap(), expected);
    }
}
fn fail(detail: impl Into<String>) -> ToolError {
    ToolError::Failed {
        what: "slot".into(),
        detail: detail.into(),
    }
}
fn take(s: &SlotFiles, kind: SlotKind, limit: u32, dir: &Path, index: u32) -> SlotGuard {
    let guard = s
        .try_take(kind, limit, dir)
        .expect("slot acquisition succeeds")
        .expect("a slot is free");
    assert_eq!(guard.index(), index);
    assert_eq!(guard.kind(), kind);
    assert_eq!(
        guard.path(),
        s.folder().join(format!("{}-{index}.lock", kind.name()))
    );
    guard
}
fn none(result: Result<Option<SlotGuard>, ToolError>) {
    assert!(matches!(result, Ok(None)), "{result:?}");
}
fn error(result: Result<Option<SlotGuard>, ToolError>, detail: impl Into<String>) {
    assert_eq!(result.err(), Some(fail(detail)));
}
fn prefix(result: Result<Option<SlotGuard>, ToolError>, start: String) {
    match result {
        Err(ToolError::Failed { what, detail }) => {
            assert_eq!(what, "slot");
            assert!(detail.starts_with(&start), "{detail}");
        }
        other => panic!("expected {start}: {other:?}"),
    }
}
fn text(pid: u32, dir: &Path) -> String {
    format!("{}\n", json!({"v":1,"pid":pid,"session_dir":dir}))
}
fn holder(path: &Path, pid: u32, dir: &Path) {
    let bytes = fs::read(path).unwrap();
    assert_eq!(bytes.first(), Some(&b'{'));
    assert_eq!(bytes.last(), Some(&b'\n'));
    assert_eq!(bytes.iter().filter(|b| **b == b'\n').count(), 1);
    assert!(!bytes.contains(&b'\r'));
    assert_eq!(
        serde_json::from_slice::<Value>(&bytes).unwrap(),
        json!({"v":1,"pid":pid,"session_dir":dir})
    );
}
struct Process(Child);
impl Process {
    fn group() -> Self {
        Self(
            Command::new("/bin/sleep")
                .arg("30")
                .process_group(0)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap(),
        )
    }
    fn end(&mut self) {
        let _ = self.0.kill();
        self.0.wait().unwrap();
    }
}
impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
fn gone(pid: u32) {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let status = Command::new("/bin/kill")
            .args(["-s", "0", "--", &format!("-{pid}")])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .unwrap();
        if !status.success() {
            assert!(status.code().is_some());
            return;
        }
        assert!(Instant::now() < deadline, "group {pid} still alive");
        std::thread::sleep(Duration::from_millis(50));
    }
}
fn dead_pid() -> u32 {
    let mut p = Process::group();
    let pid = p.0.id();
    p.end();
    gone(pid);
    pid
}

#[test]
fn invalid_paths_and_zero_limit_touch_nothing() {
    let c = Case::new();
    let (s, p) = c.empty();
    assert_eq!(s.folder(), c.f);
    assert!(!c.f.exists());
    let relative = Path::new("q.toml.orq");
    assert!(!relative.exists());
    let rel = SlotFiles::new(relative, p.clone());
    error(
        rel.try_take(Session, 1, &c.d),
        "slot folder q.toml.orq is not absolute",
    );
    assert!(!relative.exists());
    for dir in [
        Path::new("p/.git"),
        Path::new("/p/\u{1b}x"),
        Path::new(OsStr::from_bytes(b"/p/\xff")),
    ] {
        let shown: String = dir
            .display()
            .to_string()
            .chars()
            .filter(|c| !c.is_control())
            .collect();
        error(
            s.try_take(Session, 1, dir),
            format!("session dir {shown} is not an absolute UTF-8 path without control characters"),
        );
    }
    none(s.try_take(Session, 0, &c.d));
    assert!(!c.f.exists());
    p.calls(&[]);
}
#[test]
fn creates_private_folder_but_never_creates_missing_parents() {
    let c = Case::new();
    let (s, p) = c.empty();
    let _g = take(&s, Session, 1, &c.d, 1);
    assert_eq!(
        fs::metadata(&c.f).unwrap().permissions().mode() & 0o777,
        0o700
    );
    let f = c.root.join("none/q.toml.orq");
    let nested = SlotFiles::new(&f, p.clone());
    prefix(
        nested.try_take(Session, 1, &c.d),
        format!("cannot create {}: ", f.display()),
    );
    assert!(!c.root.join("none").exists());
    p.calls(&[]);
}
#[test]
fn folder_that_is_a_file_is_preserved() {
    let c = Case::new();
    fs::write(&c.f, b"keep").unwrap();
    let (s, p) = c.empty();
    prefix(
        s.try_take(Session, 1, &c.d),
        format!("cannot take {}: ", c.path(Session, 1).display()),
    );
    assert_eq!(fs::read(&c.f).unwrap(), b"keep");
    p.calls(&[]);
}
#[test]
fn fills_in_order_and_kinds_have_independent_limits() {
    fn thread_safe<T: Send + Sync>() {}
    thread_safe::<SlotFiles>();
    let c = Case::new();
    let (s, p) = c.empty();
    let _one = take(&s, Session, 2, &c.d, 1);
    let _two = take(&s, Session, 2, &c.d, 2);
    none(s.try_take(Session, 2, &c.d));
    let _runner = take(&s, Runner, 1, &c.d, 1);
    for (kind, index) in [(Session, 1), (Session, 2), (Runner, 1)] {
        holder(&c.path(kind, index), std::process::id(), &c.d);
    }
    let mut names: Vec<_> = fs::read_dir(&c.f)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    names.sort();
    assert_eq!(names, ["runner-1.lock", "session-1.lock", "session-2.lock"]);
    assert!(!c.d.exists());
    p.calls(&[]);
}
#[test]
fn kernel_lock_excludes_other_instances_without_probing_or_rewriting() {
    let c = Case::new();
    let (a, pa) = c.empty();
    let (b, pb) = c.empty();
    let _one = take(&a, Session, 1, &c.d, 1);
    let path = c.path(Session, 1);
    let before = fs::read(&path).unwrap();
    none(b.try_take(Session, 1, &c.r));
    assert_eq!(fs::read(&path).unwrap(), before);
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .open(&path)
        .unwrap();
    assert!(matches!(file.try_lock(), Err(TryLockError::WouldBlock)));
    let _two = take(&b, Session, 2, &c.r, 2);
    holder(&c.path(Session, 2), std::process::id(), &c.r);
    pa.calls(&[]);
    pb.calls(&[]);
}
#[test]
fn release_empties_without_removing_and_reuses_lowest_slot() {
    let c = Case::new();
    let (a, pa) = c.empty();
    let (b, pb) = c.empty();
    let one = take(&a, Session, 2, &c.d, 1);
    let two = take(&a, Session, 2, &c.d, 2);
    drop(one);
    assert_eq!(fs::read(c.path(Session, 1)).unwrap(), b"");
    holder(&c.path(Session, 2), std::process::id(), &c.d);
    let reused = take(&b, Session, 2, &c.r, 1);
    holder(&c.path(Session, 1), std::process::id(), &c.r);
    drop((two, reused));
    for k in 1..=2 {
        assert_eq!(fs::read(c.path(Session, k)).unwrap(), b"");
    }
    pa.calls(&[]);
    pb.calls(&[]);
}
#[test]
fn lowered_limit_never_reads_or_creates_higher_indexes() {
    let c = Case::new();
    let (a, _) = c.empty();
    let (b, p) = c.empty();
    let one = take(&a, Session, 2, &c.d, 1);
    fs::write(c.path(Session, 2), b"garbage").unwrap();
    none(b.try_take(Session, 1, &c.d));
    assert_eq!(fs::read(c.path(Session, 2)).unwrap(), b"garbage");
    error(
        b.try_take(Session, 2, &c.d),
        format!("cannot read {}: {NOT}", c.path(Session, 2).display()),
    );
    assert!(!c.path(Session, 3).exists());
    drop(one);
    let _reused = take(&b, Session, 1, &c.d, 1);
    p.calls(&[]);
}
#[test]
fn live_orphan_group_blocks_until_dead_then_probes_recorded_session() {
    let c = Case::new();
    fs::create_dir(&c.f).unwrap();
    let mut group = Process::group();
    let bytes = text(group.0.id(), &c.r);
    fs::write(c.path(Session, 1), &bytes).unwrap();
    let (s, p) = c.empty();
    none(s.try_take(Session, 1, &c.d));
    assert_eq!(fs::read(c.path(Session, 1)).unwrap(), bytes.as_bytes());
    p.calls(&[]);
    let _two = take(&s, Session, 2, &c.d, 2);
    group.end();
    gone(group.0.id());
    let _one = take(&s, Session, 1, &c.d, 1);
    p.calls(std::slice::from_ref(&c.r));
    holder(&c.path(Session, 1), std::process::id(), &c.d);
}
#[test]
fn dead_orphan_is_held_by_live_session_and_reclaimed_when_session_ends() {
    let c = Case::new();
    fs::create_dir(&c.f).unwrap();
    let bytes = text(dead_pid(), &c.r);
    fs::write(c.path(Runner, 1), &bytes).unwrap();
    let (live, p) = c.slots(Ok(Some(LiveSession::new(4242, "x"))));
    none(live.try_take(Runner, 1, &c.d));
    p.calls(std::slice::from_ref(&c.r));
    assert_eq!(fs::read(c.path(Runner, 1)).unwrap(), bytes.as_bytes());
    let (dead, p) = c.empty();
    let _guard = take(&dead, Runner, 1, &c.d, 1);
    p.calls(std::slice::from_ref(&c.r));
    holder(&c.path(Runner, 1), std::process::id(), &c.d);
}
#[test]
fn own_pid_is_not_a_live_orphan_and_extra_holder_keys_are_accepted() {
    let c = Case::new();
    fs::create_dir(&c.f).unwrap();
    fs::write(c.path(Session, 1), text(std::process::id(), &c.r)).unwrap();
    let (s, p) = c.empty();
    let _one = take(&s, Session, 1, &c.d, 1);
    p.calls(std::slice::from_ref(&c.r));
    holder(&c.path(Session, 1), std::process::id(), &c.d);
    fs::write(
        c.path(Session, 2),
        format!(
            "{}\n",
            json!({"v":1,"pid":dead_pid(),"session_dir":c.r,"item":"x"})
        ),
    )
    .unwrap();
    p.calls.lock().unwrap().clear();
    let _two = take(&s, Session, 2, &c.d, 2);
    p.calls(std::slice::from_ref(&c.r));
    holder(&c.path(Session, 2), std::process::id(), &c.d);
}
#[test]
fn probe_error_preserves_holder_but_does_not_hide_later_free_slot() {
    let c = Case::new();
    fs::create_dir(&c.f).unwrap();
    let bytes = text(dead_pid(), &c.r);
    fs::write(c.path(Session, 1), &bytes).unwrap();
    let (s, p) = c.slots(Err(ToolError::Failed {
        what: "session file".into(),
        detail: "boom".into(),
    }));
    error(
        s.try_take(Session, 1, &c.d),
        format!(
            "cannot probe the session of {}: session file: boom",
            c.path(Session, 1).display()
        ),
    );
    assert_eq!(fs::read(c.path(Session, 1)).unwrap(), bytes.as_bytes());
    let _two = take(&s, Session, 2, &c.d, 2);
    assert_eq!(fs::read(c.path(Session, 1)).unwrap(), bytes.as_bytes());
    p.calls(&[c.r.clone(), c.r.clone()]);
}
fn rejected(c: &Case, s: &SlotFiles, bytes: &[u8], reason: &str) {
    fs::write(c.path(Session, 1), bytes).unwrap();
    error(
        s.try_take(Session, 1, &c.d),
        format!("cannot read {}: {reason}", c.path(Session, 1).display()),
    );
    assert_eq!(fs::read(c.path(Session, 1)).unwrap(), bytes);
    let two = take(s, Session, 2, &c.d, 2);
    assert_eq!(fs::read(c.path(Session, 1)).unwrap(), bytes);
    drop(two);
}
#[test]
fn malformed_shapes_are_preserved_and_skipped_without_probing() {
    let c = Case::new();
    fs::create_dir(&c.f).unwrap();
    let (s, p) = c.empty();
    let line = text(4242, &c.r);
    for bytes in [
        b"garbage".to_vec(),
        b"\n".to_vec(),
        line.trim_end().as_bytes().to_vec(),
        format!("{line}{{}}\n").into_bytes(),
        line.replace('\n', "\r\n").into_bytes(),
        format!(" {line}").into_bytes(),
        b"[1]\n".to_vec(),
        b"\xff\xfe\n".to_vec(),
        vec![b'a'; 5000],
    ] {
        rejected(&c, &s, &bytes, NOT);
    }
    p.calls(&[]);
}
#[test]
fn invalid_holder_values_fail_closed_including_newer_versions() {
    let c = Case::new();
    fs::create_dir(&c.f).unwrap();
    let (s, p) = c.empty();
    let good = json!({"v":1,"pid":4242,"session_dir":c.r});
    let mut values = vec![];
    for key in ["v", "session_dir"] {
        let mut v = good.clone();
        v.as_object_mut().unwrap().remove(key);
        values.push(v);
    }
    for (key, val) in [
        ("v", json!(0)),
        ("pid", json!(1)),
        ("pid", json!(0)),
        ("pid", json!(2147483648_u64)),
        ("pid", json!("4242")),
        ("session_dir", json!("w/.git")),
        ("session_dir", json!("")),
        ("session_dir", json!("/w/\u{7}")),
    ] {
        let mut v = good.clone();
        v[key] = val;
        values.push(v);
    }
    for v in values {
        rejected(&c, &s, format!("{v}\n").as_bytes(), NOT);
    }
    let mut newer = good;
    newer["v"] = json!(2);
    rejected(
        &c,
        &s,
        format!("{newer}\n").as_bytes(),
        concat!("written by a newer ", me!(), " (v 2)"),
    );
    p.calls(&[]);
}
#[test]
fn first_unjudged_index_is_reported_only_if_no_slot_is_free() {
    let c = Case::new();
    fs::create_dir(&c.f).unwrap();
    fs::write(c.path(Session, 1), "garbage").unwrap();
    fs::create_dir(c.path(Session, 2)).unwrap();
    let (s, p) = c.empty();
    let detail = format!("cannot read {}: {NOT}", c.path(Session, 1).display());
    error(s.try_take(Session, 2, &c.d), &detail);
    let _three = take(&s, Session, 3, &c.d, 3);
    error(s.try_take(Session, 3, &c.d), &detail);
    assert_eq!(fs::read(c.path(Session, 1)).unwrap(), b"garbage");
    assert!(c.path(Session, 2).is_dir());
    p.calls(&[]);
}
#[test]
fn concurrent_threads_keep_both_results_alive_and_only_one_wins() {
    let c = Case::new();
    let barrier = Arc::new(Barrier::new(2));
    let threads: Vec<_> = (0..2)
        .map(|_| {
            let (s, _) = c.empty();
            let barrier = barrier.clone();
            let d = c.d.clone();
            std::thread::spawn(move || {
                barrier.wait();
                s.try_take(Session, 1, &d)
            })
        })
        .collect();
    let results: Vec<_> = threads.into_iter().map(|t| t.join().unwrap()).collect();
    assert_eq!(
        results
            .iter()
            .filter(|r| matches!(r, Ok(Some(g)) if g.index() == 1))
            .count(),
        1,
        "{results:?}"
    );
    assert_eq!(
        results.iter().filter(|r| matches!(r, Ok(None))).count(),
        1,
        "{results:?}"
    );
    drop(results);
    assert_eq!(fs::read(c.path(Session, 1)).unwrap(), b"");
}
#[test]
fn killed_holder_keeps_slot_while_its_group_lives() {
    if let Some(root) = std::env::var_os("ORQ_SLOT_HOLDER") {
        let root = PathBuf::from(root);
        let p = Arc::new(FakeProbe {
            calls: Mutex::new(vec![]),
            answer: Ok(None),
        });
        let s = SlotFiles::new(&root.join("q.toml.orq"), p);
        let _guard = take(&s, Session, 1, &root.join("p/.git"), 1);
        fs::write(root.join("ready.tmp"), b"ready").unwrap();
        fs::rename(root.join("ready.tmp"), root.join("ready")).unwrap();
        std::thread::sleep(Duration::from_secs(300));
        return;
    }
    let c = Case::new();
    let (s, p) = c.empty();
    drop(take(&s, Session, 1, &c.d, 1));
    let mut child = Process(
        Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "killed_holder_keeps_slot_while_its_group_lives",
                "--nocapture",
            ])
            .env("ORQ_SLOT_HOLDER", &c.root)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0)
            .spawn()
            .unwrap(),
    );
    let deadline = Instant::now() + Duration::from_secs(30);
    while !c.root.join("ready").exists() {
        assert!(
            child.0.try_wait().unwrap().is_none(),
            "holder exited before ready"
        );
        assert!(Instant::now() < deadline, "holder not ready");
        std::thread::sleep(Duration::from_millis(50));
    }
    let pid = child.0.id();
    let mut sleep = Process(
        Command::new("/bin/sleep")
            .arg("30")
            .process_group(pid as i32)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    none(s.try_take(Session, 1, &c.d));
    let before = fs::read(c.path(Session, 1)).unwrap();
    child.end();
    none(s.try_take(Session, 1, &c.d));
    holder(&c.path(Session, 1), pid, &c.d);
    assert_eq!(fs::read(c.path(Session, 1)).unwrap(), before);
    p.calls(&[]);
    sleep.end();
    gone(pid);
    let _guard = take(&s, Session, 1, &c.d, 1);
    p.calls(std::slice::from_ref(&c.d));
    holder(&c.path(Session, 1), std::process::id(), &c.d);
}
#[test]
fn symlinks_are_never_followed_even_when_target_is_empty() {
    let c = Case::new();
    fs::create_dir(&c.f).unwrap();
    let (s, p) = c.empty();
    for (name, exists) in [("elsewhere", false), ("e", true)] {
        let target = c.root.join(name);
        if exists {
            fs::write(&target, b"").unwrap();
        }
        symlink(&target, c.path(Session, 1)).unwrap();
        error(
            s.try_take(Session, 1, &c.d),
            format!(
                "cannot take {}: not a regular file",
                c.path(Session, 1).display()
            ),
        );
        let two = take(&s, Session, 2, &c.d, 2);
        drop(two);
        if exists {
            assert_eq!(fs::read(&target).unwrap(), b"");
        } else {
            assert!(!target.exists());
        }
        assert!(
            fs::symlink_metadata(c.path(Session, 1))
                .unwrap()
                .file_type()
                .is_symlink()
        );
        fs::remove_file(c.path(Session, 1)).unwrap();
    }
    p.calls(&[]);
}
