//! Criteria 13–14: real slot files, locks, groups and a session port.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use SlotKind::{Runner, Session};
use shipmaster_adapter_journal::SlotFiles;
use shipmaster_core::{
    LiveSession, SessionProbe, SlotKind, SlotProbe, SlotState, Slots, ToolError,
};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};

use std::fs::{self, File, OpenOptions};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
struct Case {
    root: PathBuf,
}
impl Case {
    fn new(name: &str) -> Self {
        let p = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "028-{name}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&p).unwrap();
        Self {
            root: p.canonicalize().unwrap(),
        }
    }
}
impl Drop for Case {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).unwrap();
    }
}
struct UnlockedOnDrop(File);
impl Drop for UnlockedOnDrop {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}
fn hold(p: &Path) -> UnlockedOnDrop {
    let f = OpenOptions::new().read(true).write(true).open(p).unwrap();
    f.try_lock().unwrap();
    UnlockedOnDrop(f)
}
fn read_lock(p: &Path) -> UnlockedOnDrop {
    let f = File::open(p).unwrap();
    f.try_lock_shared().unwrap();
    UnlockedOnDrop(f)
}
#[derive(Debug, PartialEq, Eq)]
struct Stamp {
    path: PathBuf,
    mode: u32,
    kind: &'static str,
    bytes: Vec<u8>,
    modified: std::time::SystemTime,
}
fn snap(root: &Path) -> Vec<Stamp> {
    fn walk(p: &Path, out: &mut Vec<Stamp>) {
        let m = fs::symlink_metadata(p).unwrap();
        let (kind, bytes) = if m.file_type().is_symlink() {
            (
                "link",
                fs::read_link(p)
                    .unwrap()
                    .as_os_str()
                    .as_encoded_bytes()
                    .to_vec(),
            )
        } else if m.is_dir() {
            ("dir", vec![])
        } else {
            ("file", fs::read(p).unwrap())
        };
        out.push(Stamp {
            path: p.into(),
            mode: m.permissions().mode(),
            kind,
            bytes,
            modified: m.modified().unwrap(),
        });
        if m.is_dir() {
            for e in fs::read_dir(p).unwrap() {
                walk(&e.unwrap().path(), out);
            }
        }
    }
    let mut out = vec![];
    walk(root, &mut out);
    out.sort_by(|a, b| a.path.cmp(&b.path));
    out
}

struct FakeSession(Mutex<Result<Option<LiveSession>, ToolError>>);
impl SessionProbe for FakeSession {
    fn running(&self, _: &Path) -> Result<Option<LiveSession>, ToolError> {
        self.0.lock().unwrap().clone()
    }
}
fn line(pid: u32, dir: &Path) -> String {
    format!(
        "{}\n",
        serde_json::json!({"v":1,"pid":pid,"session_dir":dir})
    )
}
fn probe(s: &SlotFiles, c: &Case, kind: SlotKind, want: SlotState) {
    let before = snap(&c.root);
    let p = c
        .root
        .join("q.toml.orq")
        .join(format!("{}-1.lock", kind.name()));
    assert_eq!(s.probe_slot(kind, 1), want.with_path(&p));
    assert_eq!(snap(&c.root), before);
}
struct Group(Child);
impl Drop for Group {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
#[test] // 13
fn missing_empty_and_live_slots_are_read_without_changes() {
    let c = Case::new("slot-free-held");
    let f = c.root.join("q.toml.orq");
    let d = c.root.join("gd");
    fs::create_dir(&d).unwrap();
    let fake = Arc::new(FakeSession(Mutex::new(Ok(None))));
    let s = SlotFiles::new(&f, fake.clone());
    probe(&s, &c, Session, SlotState::free());
    assert!(!f.exists());
    fs::create_dir(&f).unwrap();
    probe(&s, &c, Session, SlotState::free());
    let p = f.join("session-1.lock");
    assert!(!p.exists());
    fs::write(&p, "").unwrap();
    probe(&s, &c, Session, SlotState::free());
    {
        let _held = hold(&p);
        probe(&s, &c, Session, SlotState::free());
    }
    let other = SlotFiles::new(&f, fake);
    let sg = other.try_take(Session, 1, &d).unwrap().unwrap();
    let rg = other.try_take(Runner, 1, &d).unwrap().unwrap();
    for kind in [Session, Runner] {
        probe(
            &s,
            &c,
            kind,
            SlotState::held(Some(std::process::id())).with_session_dir(d.to_str().unwrap()),
        );
    }
    drop(sg);
    drop(rg);
    for kind in [Session, Runner] {
        probe(&s, &c, kind, SlotState::free());
    }
}
#[test] // 14
fn ended_run_texts_distinguish_groups_sessions_readers_and_unknowns() {
    let c = Case::new("slot-orphan");
    let f = c.root.join("q.toml.orq");
    let d = c.root.join("gd");
    fs::create_dir(&d).unwrap();
    fs::create_dir(&f).unwrap();
    let p = f.join("session-1.lock");
    let fake = Arc::new(FakeSession(Mutex::new(Ok(None))));
    let s = SlotFiles::new(&f, fake.clone());
    let group = Group(
        Command::new("/bin/sleep")
            .arg("30")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0)
            .spawn()
            .unwrap(),
    );
    let pid = group.0.id();
    fs::write(&p, line(pid, &d)).unwrap();
    probe(
        &s,
        &c,
        Session,
        SlotState::orphan_group(pid).with_session_dir(d.to_str().unwrap()),
    );
    drop(group);
    probe(&s, &c, Session, SlotState::free());
    *fake.0.lock().unwrap() = Ok(Some(LiveSession::new(77, "x")));
    probe(
        &s,
        &c,
        Session,
        SlotState::orphan_session(pid).with_session_dir(d.to_str().unwrap()),
    );
    *fake.0.lock().unwrap() = Ok(None);
    {
        let _shared = read_lock(&p);
        probe(&s, &c, Session, SlotState::free());
    }
    {
        let _held = hold(&p);
        probe(
            &s,
            &c,
            Session,
            SlotState::held(Some(pid)).with_session_dir(d.to_str().unwrap()),
        );
    }
    for (text, why) in [
        (
            "garbage",
            concat!(
                "not a slot holder ",
                me!(),
                " wrote; empty it once no ",
                me!(),
                " run holds it"
            ),
        ),
        (
            r#"{"v":2,"pid":4242,"session_dir":"/x"}"#,
            concat!("written by a newer ", me!(), " (v 2)"),
        ),
    ] {
        fs::write(&p, text).unwrap();
        probe(
            &s,
            &c,
            Session,
            SlotState::unjudged(&format!("cannot read {}: {why}", p.display())),
        );
        drop(hold(&p));
    }
    fs::remove_file(&p).unwrap();
    fs::create_dir(&p).unwrap();
    probe(
        &s,
        &c,
        Session,
        SlotState::unjudged(&format!("cannot read {}: not a regular file", p.display())),
    );
}
