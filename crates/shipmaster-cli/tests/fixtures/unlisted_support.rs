//! Item 135 fixtures, following the existing merged/closed status harness.

#[path = "run_support.rs"]
#[allow(dead_code)]
mod support;
use serde_json::{Value, json};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Output, Stdio},
    thread,
    time::{Duration, Instant},
};
use support::{Case, quote, text};
const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));
const H: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const M: &str = "cccccccccccccccccccccccccccccccccccccccc";
const SB: &str = concat!("stale base: not checked; ", me!(), " status never fetches");
pub struct Fixture {
    pub c: Case,
    pub p1: PathBuf,
    pub q: PathBuf,
}
impl Fixture {
    pub fn new(name: &str, ids: &[&str]) -> Self {
        let c = Case::new(&format!("135-{name}"));
        let p1 = c.root.join("p1");
        c.init_at(&p1);
        c.write_at(&p1, ".shipcraft.toml", include_str!("shipcraft.toml"));
        for id in ids {
            c.write_at(
                &p1,
                &format!("docs/items/item-{id}-w.md"),
                &format!("# Item {id}: w\n\nArea: a{id}\n"),
            );
        }
        c.git_ok(&p1, &["add", "--all"]);
        c.git_ok(&p1, &["commit", "-m", "items"]);
        for dir in ["queues", "tmp"] {
            fs::create_dir(c.root.join(dir)).unwrap();
        }
        for name in ["git", "shipcraft", "gh", "codex", "claude"] {
            let body = if name == "git" {
                format!("exec {} \"$@\"", quote(&c.git_program))
            } else {
                format!(
                    "printf '%s\\n' '{name}' >> {}\nexit 97",
                    quote(&c.root.join("ran"))
                )
            };
            let path = c.root.join("bin").join(name);
            fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
            fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let q = c.root.join("queues/q.toml");
        let now: Vec<_> = ids.iter().map(|id| format!("p1 {id}")).collect();
        fs::write(
            &q,
            format!(
                "[limits]\nwip = 4\n[projects.p1]\npath = {}\n[queue]\nnow = {}\n",
                json!(p1),
                json!(now)
            ),
        )
        .unwrap();
        Self { c, p1, q }
    }
    pub fn journal(&self, rows: &[Value]) {
        fs::create_dir_all(self.p1.join(".git/orq")).unwrap();
        fs::write(
            self.p1.join(".git/orq/journal.jsonl"),
            rows.iter().map(|v| format!("{v}\n")).collect::<String>(),
        )
        .unwrap();
    }
    pub fn orq_raw(&self, command: &str, flags: &[&str]) -> Output {
        let mut child = self
            .c
            .clean_command(Path::new(BIN), self.q.parent().unwrap())
            .env(
                "PATH",
                format!("{}:/usr/bin:/bin", self.c.root.join("bin").display()),
            )
            .env("TMPDIR", self.c.root.join("tmp"))
            .env_remove("ORQ_SESSION")
            .env_remove("SHIPMASTER_SESSION")
            .arg(command)
            .arg(&self.q)
            .args(flags)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let started = Instant::now();
        loop {
            if child.try_wait().unwrap().is_some() {
                break;
            }
            if started.elapsed() > Duration::from_secs(30) {
                child.kill().unwrap();
                child.wait().unwrap();
                panic!(
                    "timeout {me} {command} {} {flags:?}",
                    self.q.display(),
                    me = me!()
                );
            }
            thread::sleep(Duration::from_millis(50));
        }
        child.wait_with_output().unwrap()
    }
    pub fn orq(&self, command: &str, flags: &[&str]) -> Output {
        let out = self.orq_raw(command, flags);
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        assert!(out.stderr.is_empty(), "{out:?}");
        assert!(!self.c.root.join("ran").exists(), "an external tool ran");
        out
    }
    pub fn lines(&self, command: &str, flags: &[&str]) -> Vec<String> {
        let out = self.orq(command, flags);
        text(&out.stdout)
            .strip_suffix('\n')
            .expect("final newline")
            .split('\n')
            .map(str::to_owned)
            .collect()
    }
    pub fn json(&self, command: &str) -> Value {
        serde_json::from_slice(&self.orq(command, &["--json"]).stdout).unwrap()
    }
    pub fn none(&self) -> Vec<String> {
        vec![
            format!("{me} pending of {}", self.q.display(), me = me!()),
            format!(
                "pending: 0 waiting for a person; {me} status {} shows the rest",
                self.q.display(),
                me = me!()
            ),
        ]
    }

    pub fn status_is(&self, wip: u32, entries: &[&str]) {
        let mut want = vec![
            format!("{me} status of {}", self.q.display(), me = me!()),
            format!("limits: work in progress {wip} of 4, sessions 0 of 2, runners 0 of 1"),
            format!(
                "project p1 {}: work in progress {wip} of 2{}",
                self.p1.display(),
                if wip == 1 { ": 907 (*)" } else { "" }
            ),
        ];
        want.extend(entries.iter().map(|s| (*s).into()));
        want.push(SB.into());
        assert_eq!(self.lines("status", &[]), want);
    }
}
fn start_row(item: &str, phase: &str, at: &Value) -> Value {
    let red = phase == "red";
    json!({"v":1,"kind":"start","item":item,"phase":phase,"attempt":1,"agent":if red{"codex"}else{"claude"},"model":if red{Some("gpt-6.1-sol")}else{None},"effort":if red{Some("medium")}else{None},"at":at,"pack":"none","red_commit":null,"lock":null})
}
fn end_row(item: &str, phase: &str, at: &Value, interrupted: bool) -> Value {
    let red = phase == "red";
    json!({"v":1,"kind":"end","item":item,"phase":phase,"attempt":1,"at":at,"result":if interrupted{"interrupted"}else{"ok"},"exit":if interrupted{None}else{Some(0)},"timed_out":false,"session":if interrupted{None}else{Some("00000000-0000-0000-0000-000000000000")},"tokens":if interrupted{json!({"input":0,"cache_read":0,"cache_write":0,"output":0,"reasoning":0})}else if red{json!({"input":181037,"cache_read":154368,"cache_write":0,"output":868,"reasoning":143})}else{json!({"input":10,"cache_read":309274,"cache_write":62569,"output":1010,"reasoning":59})},"cost_usd":if interrupted||red{None}else{Some(0.5826468)},"red_commit":null,"lock":null})
}

pub fn attempt(id: &str, phase: &str, n: u32) -> Vec<Value> {
    let at = json!("2026-12-10T10:00:00.000Z");
    let mut rows = vec![start_row(id, phase, &at), end_row(id, phase, &at, false)];
    for r in &mut rows {
        r["attempt"] = json!(n);
    }
    rows
}
pub fn merged(id: &str) -> Value {
    json!({"v":1,"kind":"merged","item":id,"at":"2026-12-10T11:00:00.000Z","pr":7,"head":H,"merge_commit":M,"branch":format!("item/{id}-w"),"lock":null})
}
pub fn closed(id: &str, source: &str, reference: &str) -> Value {
    json!({"v":1,"kind":"closed","item":id,"at":"2026-12-16T12:00:00.000Z","by":"migration","evidence":{"source":source,"ref":reference}})
}
pub fn closure(source: &str, reference: &str) -> Value {
    json!({"at":"2026-12-16T12:00:00.000Z","by":"migration","evidence":{"source":source,"ref":reference}})
}
pub fn entry<'a>(v: &'a Value, id: &str) -> &'a Value {
    let found = v["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["item"] == id);
    assert!(found.is_some(), "status is missing the journal item {id}");
    found.unwrap()
}

fn no_closure(e: &Value) {
    assert_eq!(e.get("closure"), Some(&Value::Null));
}

pub fn queue(f: &Fixture, now: &[&str], wip: u32) {
    let now: Vec<_> = now.iter().map(|id| format!("p1 {id}")).collect();
    let project_wip = wip.min(2);
    fs::write(
        &f.q,
        format!(
            "[limits]\nwip = {wip}\n[projects.p1]\npath = {}\nwip = {project_wip}\n[queue]\nnow = {}\n",
            json!(f.p1),
            json!(now)
        ),
    )
    .unwrap();
}
pub fn kept(f: &Fixture, id: &str) {
    let w = PathBuf::from(format!("{}.orq/item-{id}", f.p1.display()));
    f.c.git_ok(
        &f.p1,
        &[
            "worktree",
            "add",
            "-b",
            &format!("item/{id}-w"),
            w.to_str().unwrap(),
        ],
    );
}
pub fn snapshot(root: &Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    fn walk(root: &Path, p: &Path, out: &mut std::collections::BTreeMap<PathBuf, Vec<u8>>) {
        let meta = fs::symlink_metadata(p).unwrap();
        let bytes = if meta.is_symlink() {
            fs::read_link(p)
                .unwrap()
                .as_os_str()
                .as_encoded_bytes()
                .to_vec()
        } else if meta.is_file() {
            fs::read(p).unwrap()
        } else {
            vec![]
        };
        out.insert(p.strip_prefix(root).unwrap().to_owned(), bytes);
        if meta.is_dir() {
            for e in fs::read_dir(p).unwrap() {
                walk(root, &e.unwrap().path(), out);
            }
        }
    }
    let mut out = std::collections::BTreeMap::new();
    walk(root, root, &mut out);
    out
}
