//! Item 117: fixed writer-shaped events and a queue outside a plain project folder.
#[path = "run_support.rs"]
#[allow(dead_code)]
mod run_support;
use run_support::Case;
pub fn text(bytes: &[u8]) -> &str {
    run_support::text(bytes)
}
use serde_json::{Value, json};
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

pub const MODEL: &str = "claude-opus-5-5";
pub const SINCE: &str = "2026-12-13T09:00:00.000Z";
pub const TOOL: &str = "Bash: cargo test -p orq-core --test gate_echo";
pub const USAGE: &str = concat!(
    me!(),
    ": usage: ",
    me!(),
    " watch <file> <project> <id> [--json] [--after=<cursor>] [--limit=<n>] [--follow]"
);

pub struct W {
    pub c: Case,
    pub q: PathBuf,
    pub folder: PathBuf,
    pub dir: PathBuf,
}
impl W {
    pub fn new(name: &str) -> Self {
        let c = Case::new(&format!("117-{name}"));
        fs::create_dir(c.root.join("p1")).unwrap();
        fs::create_dir(c.root.join("queues")).unwrap();
        let q = c.root.join("queues/q.toml");
        fs::write(
            &q,
            format!(
                "[projects.p1]\npath = {}\n[queue]\nnow = [\"p1 901\"]\n",
                json!(c.root.join("p1"))
            ),
        )
        .unwrap();
        let folder = c.root.join("queues/q.toml.orq");
        let dir = folder.join("events/p1-901");
        Self { c, q, folder, dir }
    }
    pub fn file(&self, name: &str, events: &[Value]) {
        fs::create_dir_all(&self.dir).unwrap();
        fs::write(
            self.dir.join(name),
            events.iter().map(|v| format!("{v}\n")).collect::<String>(),
        )
        .unwrap();
    }
    pub fn append(&self, name: &str, event: &Value) {
        writeln!(
            OpenOptions::new()
                .append(true)
                .open(self.dir.join(name))
                .unwrap(),
            "{event}"
        )
        .unwrap();
    }
    pub fn hold(&self) -> File {
        self.hold_with(&format!(
            "{}\n",
            json!({"v":1,"pid":4242,"project":"p1","id":"901","areas":"*","since":SINCE})
        ))
    }
    pub fn hold_with(&self, text: &str) -> File {
        fs::create_dir_all(self.folder.join("items")).unwrap();
        let path = self.folder.join("items/p1-901.lock");
        fs::write(&path, text).unwrap();
        let f = OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)
            .unwrap();
        f.try_lock().unwrap();
        f
    }
    pub fn command(&self, args: &[&str]) -> Command {
        let mut cmd = self.c.clean_command(
            Path::new(env!(concat!("CARGO_BIN_EXE_", me!()))),
            self.q.parent().unwrap(),
        );
        cmd.env("PATH", "/usr/bin:/bin")
            .env_remove("ORQ_SESSION")
            .env_remove("SHIPMASTER_SESSION")
            .arg("watch")
            .args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        cmd
    }
    pub fn orq(&self, args: &[&str]) -> Output {
        finish(self.command(args).spawn().unwrap(), Duration::from_secs(20))
    }
    pub fn watch(&self, flags: &[&str]) -> Output {
        let mut args = vec![self.q.to_str().unwrap(), "p1", "901"];
        args.extend(flags);
        self.orq(&args)
    }
    pub fn json(&self, flags: &[&str]) -> Value {
        let mut flags = flags.to_vec();
        flags.push("--json");
        let out = self.watch(&flags);
        success(&out);
        serde_json::from_slice(&out.stdout).unwrap()
    }
}
pub fn finish(mut child: Child, timeout: Duration) -> Output {
    let began = Instant::now();
    while child.try_wait().unwrap().is_none() {
        if began.elapsed() >= timeout {
            child.kill().unwrap();
            let out = child.wait_with_output().unwrap();
            panic!("watch timed out: {out:?}");
        }
        thread::sleep(Duration::from_millis(20));
    }
    child.wait_with_output().unwrap()
}
pub fn success(out: &Output) {
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
}
pub fn event(seq: u64, kind: &str, summary: &str) -> Value {
    json!({"seq":seq,"at":format!("2026-12-13T10:00:{seq:02}.000Z"),"role":"red","agent":"claude","model":MODEL,"kind":kind,"summary":summary,"truncated":false})
}
pub fn with(mut e: Value, key: &str, value: Value) -> Value {
    e[key] = value;
    e
}
pub fn start(seq: u64) -> Value {
    event(
        seq,
        "session_start",
        "red session started: claude claude-opus-5-5",
    )
}
pub fn message(seq: u64, text: &str) -> Value {
    with(event(seq, "message", text), "text", json!(text))
}
pub fn end(seq: u64, result: &str) -> Value {
    with(
        event(seq, "session_end", &format!("red session ended: {result}")),
        "result",
        json!(result),
    )
}
pub fn seen(e: Value, n: u64) -> Value {
    with(e, "session", json!(n))
}
pub fn seqs(doc: &Value) -> Vec<u64> {
    doc["events"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["seq"].as_u64().unwrap())
        .collect()
}
pub fn sessions_of(doc: &Value) -> Vec<(u64, u64)> {
    doc["events"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| (v["seq"].as_u64().unwrap(), v["session"].as_u64().unwrap()))
        .collect()
}
pub fn session(n: u64, role: &str, model: Option<&str>, state: &str) -> Value {
    json!({"session":n,"role":role,"agent":"claude","model":model,"state":state})
}
pub fn first_three() -> Vec<Value> {
    vec![
        start(1),
        message(2, "I will read the RED brief and item 901."),
        event(3, "tool", TOOL),
    ]
}
pub fn draft(seq: u64) -> Value {
    with(
        with(
            event(seq, "session_start", "draft session started: claude"),
            "role",
            json!("draft"),
        ),
        "model",
        Value::Null,
    )
}
