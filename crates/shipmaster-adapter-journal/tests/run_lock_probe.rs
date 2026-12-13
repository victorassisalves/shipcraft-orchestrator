//! Criteria 10–12: real run lock probes, read only.
use shipmaster_adapter_journal::JournalFiles;
use shipmaster_core::{RunHolder, RunLock, RunLockProbe, Timestamp, ToolError};

use std::fs::{self, File, OpenOptions};
use std::os::unix::fs::{PermissionsExt, symlink};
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
fn hold(p: &Path) -> File {
    let f = OpenOptions::new().read(true).write(true).open(p).unwrap();
    f.try_lock().unwrap();
    f
}
fn read_lock(p: &Path) -> File {
    let f = File::open(p).unwrap();
    f.try_lock_shared().unwrap();
    f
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

fn probe(j: &JournalFiles, c: &Case, g: &Path, want: Result<Option<RunHolder>, ToolError>) {
    let before = snap(&c.root);
    assert_eq!(j.probe_run_lock(g), want);
    assert_eq!(snap(&c.root), before);
}
#[test] // 10
fn missing_empty_and_exclusively_locked_empty_are_free_without_writes() {
    let c = Case::new("run-empty");
    let g = c.root.join("git");
    let j = JournalFiles::new();
    probe(&j, &c, &g, Ok(None));
    assert!(!g.exists());
    fs::create_dir(&g).unwrap();
    probe(&j, &c, &g, Ok(None));
    assert!(!g.join("orq").exists());
    fs::create_dir(g.join("orq")).unwrap();
    let l = g.join("orq/run.lock");
    fs::write(&l, "").unwrap();
    probe(&j, &c, &g, Ok(None));
    let _held = hold(&l);
    probe(&j, &c, &g, Ok(None));
}
#[test] // 11
fn held_run_parses_holder_but_left_and_shared_texts_are_free() {
    let c = Case::new("run-held");
    let g = c.root.join("git");
    let l = g.join("orq/run.lock");
    let j = JournalFiles::new();
    let other = JournalFiles::new();
    let t = Timestamp::from_unix_millis(1796565787120);
    assert_eq!(other.acquire(&g, "901", t), Ok(None));
    probe(
        &j,
        &c,
        &g,
        Ok(Some(
            RunHolder::new(l.to_str().unwrap())
                .with_pid(std::process::id())
                .with_item("901")
                .with_since(t),
        )),
    );
    other.release();
    probe(&j, &c, &g, Ok(None));
    fs::write(
        &l,
        concat!(
            r#"{"v":1,"pid":4242,"item":"901","since":"2026-12-06T14:03:07.120Z"}"#,
            "\n"
        ),
    )
    .unwrap();
    probe(&j, &c, &g, Ok(None));
    drop(hold(&l));
    {
        let _shared = read_lock(&l);
        probe(&j, &c, &g, Ok(None));
    }
    fs::write(&l, "garbage").unwrap();
    let _held = hold(&l);
    probe(&j, &c, &g, Ok(Some(RunHolder::new(l.to_str().unwrap()))));
}
#[test] // 12
fn symlinks_and_directories_are_refused_before_open() {
    let c = Case::new("run-kind");
    let g = c.root.join("git");
    let l = g.join("orq/run.lock");
    fs::create_dir_all(l.parent().unwrap()).unwrap();
    let elsewhere = c.root.join("elsewhere");
    symlink(&elsewhere, &l).unwrap();
    let j = JournalFiles::new();
    let want = Err(ToolError::Failed {
        what: "run lock".into(),
        detail: format!("cannot read {}: not a regular file", l.display()),
    });
    probe(&j, &c, &g, want.clone());
    assert!(!elsewhere.exists());
    fs::remove_file(&l).unwrap();
    fs::create_dir(&l).unwrap();
    probe(&j, &c, &g, want);
}
