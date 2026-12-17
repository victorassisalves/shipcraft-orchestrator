//! Item 149: message state through the real CLI and git.
#![allow(dead_code)]
include!("fixtures/me.rs");

#[path = "fixtures/run_support.rs"]
#[allow(dead_code)]
mod support;
use serde_json::{Value, json};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Output},
};
use support::{Case, quote, text};
const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));
const T0: &str = "2026-01-05T10:00:00.000Z";
const T1: &str = "2026-01-05T10:05:00.000Z";
fn start(i: &str, p: &str, n: u32, at: &str) -> Value {
    let mut r = json!({"v":1,"kind":"start","item":i,"phase":p,"attempt":n,"agent":"codex","model":null,"effort":null,"at":at,"pack":"none","red_commit":null,"lock":null});
    if p == "fix" {
        r["reason"] = json!("review");
        r["head"] = json!("68d2538787714139583150e290eeaac5d4742506");
    }
    r
}
fn end(i: &str, p: &str, n: u32, at: &str, result: &str) -> Value {
    json!({"v":1,"kind":"end","item":i,"phase":p,"attempt":n,"at":at,"result":result,"exit":null,"timed_out":false,"session":null,"tokens":{"input":0,"cache_read":0,"cache_write":0,"output":0,"reasoning":0},"cost_usd":null,"red_commit":null,"lock":null})
}
fn pair(i: &str, p: &str, result: &str) -> Vec<Value> {
    vec![start(i, p, 1, T0), end(i, p, 1, T1, result)]
}
fn ok(out: &Output) {
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
}
struct Fixture {
    c: Case,
    p1: PathBuf,
    q: PathBuf,
    f: PathBuf,
}
impl Fixture {
    fn new(name: &str) -> Self {
        let c = Case::new(&format!("item149-{name}"));
        let p1 = c.root.join("p1");
        c.init_at(&p1);
        c.write_at(&p1, "README.md", "baseline\n");
        c.git_ok(&p1, &["add", "--all"]);
        c.git_ok(&p1, &["commit", "-m", "baseline"]);
        fs::create_dir(c.root.join("queues")).unwrap();
        fs::create_dir(c.root.join("tmp")).unwrap();
        for name in ["git", "gh"] {
            let tail = if name == "git" {
                format!("exec {} \"$@\"", quote(&c.git_program))
            } else {
                "exit 1".into()
            };
            let shim = c.root.join(format!("bin/{name}"));
            fs::write(&shim, format!("#!/bin/sh\n{tail}\n")).unwrap();
            fs::set_permissions(shim, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let q = c.root.join("queues/q.toml");
        let f = c.root.join("queues/q.toml.orq");
        Self { c, p1, q, f }
    }
    fn queue(
        &self,
        projects: &[(&str, &Path)],
        now: &[&str],
        next: &[&str],
        later: &[&str],
        flags: &[&str],
    ) {
        let mut s = String::new();
        for (name, path) in projects {
            s += &format!("[projects.{name}]\npath = {}\n", json!(path));
        }
        if !flags.is_empty() {
            s += &format!("[run]\nflags = {}\n", json!(flags));
        }
        s += &format!(
            "[queue]\nnow = {}\nnext = {}\nlater = {}\n",
            json!(now),
            json!(next),
            json!(later)
        );
        fs::write(&self.q, s).unwrap();
    }
    fn one(&self, now: &[&str]) {
        self.queue(&[("p1", &self.p1)], now, &[], &[], &[]);
    }
    fn item(&self, p: &Path, i: &str) {
        self.c.write_at(
            p,
            &format!("docs/items/item-{i}-w.md"),
            &format!("# Item {i}: w\n\nLane: mechanical\n"),
        );
        self.c.git_ok(p, &["add", "--all"]);
        self.c.git_ok(p, &["commit", "-m", "item"]);
    }
    fn wt(&self, p: &Path, i: &str) -> PathBuf {
        let wt = PathBuf::from(format!("{}.orq/item-{i}", p.display()));
        self.c.git_ok(
            p,
            &[
                "worktree",
                "add",
                wt.to_str().unwrap(),
                "-b",
                &format!("item/{i}-w"),
            ],
        );
        wt
    }
    fn rows(&self, p: &Path, rows: &[Value]) {
        self.c.write_at(
            p,
            ".git/orq/journal.jsonl",
            &rows.iter().map(|r| format!("{r}\n")).collect::<String>(),
        );
    }
    fn command(&self, args: &[&str]) -> Command {
        let mut cmd = self
            .c
            .clean_command(Path::new(BIN), self.q.parent().unwrap());
        cmd.env(
            "PATH",
            format!(
                "{}:{}",
                self.c.root.join("bin").display(),
                self.c.child_path()
            ),
        )
        .env("TMPDIR", self.c.root.join("tmp"))
        .env("LC_ALL", "C")
        .env_remove("ORQ_SESSION")
        .env_remove("SHIPMASTER_SESSION")
        .args(args);
        cmd
    }
    fn pending(&self, json: bool) -> Output {
        let mut args = vec!["pending", self.q.to_str().unwrap()];
        if json {
            args.push("--json");
        }
        let out = self.command(&args).output().unwrap();
        ok(&out);
        out
    }
    fn json(&self) -> Value {
        serde_json::from_slice(&self.pending(true).stdout).unwrap()
    }
}
const ID: &str = "p1/901/refused/red-1";
impl Fixture {
    fn refused(name: &str) -> Self {
        let f = Self::new(name);
        f.item(&f.p1, "901");
        f.wt(&f.p1, "901");
        f.rows(&f.p1, &pair("901", "red", "refused"));
        f.one(&["p1 901"]);
        f
    }
    fn answer(&self, id: &str, choice: &str) -> Output {
        self.command(&["answer", self.q.to_str().unwrap(), id, choice])
            .output()
            .unwrap()
    }
    fn view(&self, sub: &str, json: bool) -> Output {
        let mut args = vec![sub, self.q.to_str().unwrap()];
        if json {
            args.push("--json");
        }
        let out = self.command(&args).output().unwrap();
        ok(&out);
        out
    }
}
use std::{
    io::Write,
    process::{Child, Stdio},
    thread,
    time::{Duration, Instant},
};
fn bounded(child: &mut Child) -> Output {
    let end = Instant::now() + Duration::from_secs(30);
    loop {
        if child.try_wait().unwrap().is_some() {
            break;
        }
        if Instant::now() > end {
            child.kill().ok();
            panic!("command blocked");
        }
        thread::sleep(Duration::from_millis(20));
    }
    let mut stdout = vec![];
    let mut stderr = vec![];
    use std::io::Read;
    if let Some(mut out) = child.stdout.take() {
        out.read_to_end(&mut stdout).unwrap();
    }
    if let Some(mut err) = child.stderr.take() {
        err.read_to_end(&mut stderr).unwrap();
    }
    Output {
        status: child.wait().unwrap(),
        stdout,
        stderr,
    }
}
fn input(f: &Fixture, id: &str, choice: &str, bytes: &[u8], json: bool) -> Output {
    let mut args = vec!["answer", "--note", f.q.to_str().unwrap(), id, choice];
    if json {
        args.push("--json");
    }
    let mut child = f
        .command(&args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(bytes).ok();
    bounded(&mut child)
}

use std::fs::{File, OpenOptions};
fn status(f: &Fixture) -> Value {
    serde_json::from_slice(&f.view("status", true).stdout).unwrap()
}
fn saved(f: &Fixture) -> Value {
    let rows = fs::read_to_string(f.f.join("answers.jsonl")).unwrap();
    serde_json::from_str(rows.lines().last().unwrap()).unwrap()
}
fn lock(f: &Fixture, at: &str, held: bool) -> Option<File> {
    let path = f.f.join("items/p1-901.lock");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(
        &path,
        format!(
            "{}\n",
            json!({"v":1,"pid":4242,"project":"p1","id":"901","areas":"*","since":at})
        ),
    )
    .unwrap();
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .unwrap();
    if held {
        file.try_lock().unwrap();
        Some(file)
    } else {
        None
    }
}
fn expect_message(
    f: &Fixture,
    answer: &Value,
    note: Value,
    state: &str,
    phase: Value,
    attempt: Value,
    result: Value,
) {
    let document = status(f);
    let entry = &document["entries"][0];
    assert!(
        entry.as_object().unwrap().contains_key("message"),
        "message is always present"
    );
    assert_eq!(
        entry["message"],
        json!({"at":answer["at"],"attempt":attempt,"choice":"retry","id":answer["id"],"note":note,"phase":phase,"result":result,"state":state,"to":"agent"})
    );
    let text = text(&f.view("status", false).stdout).to_owned();
    assert!(!text.contains("ZEBRA149_MESSAGE"));
}
#[test]
fn status_shows_each_state_of_a_message() {
    let f = Fixture::refused("states");
    ok(&input(&f, ID, "retry", b"ZEBRA149_MESSAGE", true));
    let a = saved(&f);
    expect_message(
        &f,
        &a,
        json!("ZEBRA149_MESSAGE"),
        "queued",
        Value::Null,
        Value::Null,
        Value::Null,
    );
    assert!(f.json()["entries"].as_array().unwrap().is_empty());
    let at = a["at"].as_str().unwrap();
    let held = lock(&f, at, true);
    let mut rows = pair("901", "red", "refused");
    let mut carried = start("901", "green", 2, at);
    carried["answer"] = json!({"at":at,"choice":"retry","note":true});
    rows.push(carried);
    f.rows(&f.p1, &rows);
    expect_message(
        &f,
        &a,
        json!("ZEBRA149_MESSAGE"),
        "working",
        json!("green"),
        json!(2),
        Value::Null,
    );
    rows.push(end("901", "green", 2, at, "refused"));
    f.rows(&f.p1, &rows);
    drop(held);
    expect_message(
        &f,
        &a,
        json!("ZEBRA149_MESSAGE"),
        "done",
        json!("green"),
        json!(2),
        json!("refused"),
    );
    let pending = f.json();
    assert_eq!(pending["entries"][0]["id"], "p1/901/refused/green-2");
    ok(&f.answer("p1/901/refused/green-2", "retry"));
    let second = saved(&f);
    lock(&f, second["at"].as_str().unwrap(), false);
    expect_message(
        &f,
        &second,
        Value::Null,
        "not_delivered",
        Value::Null,
        Value::Null,
        Value::Null,
    );
    assert_eq!(f.json()["entries"][0]["id"], "p1/901/refused/green-2");

    let plain = Fixture::refused("plain");
    ok(&plain.answer(ID, "retry"));
    expect_message(
        &plain,
        &saved(&plain),
        Value::Null,
        "queued",
        Value::Null,
        Value::Null,
        Value::Null,
    );
    let untouched = Fixture::refused("no-message");
    let entry = &status(&untouched)["entries"][0];
    assert!(entry.as_object().unwrap().contains_key("message"));
    assert_eq!(entry["message"], Value::Null);
}
#[test]
fn the_note_is_masked_in_status_only() {
    let large = "key:x ".repeat(1366)[..8192].to_owned();
    let large_mask = format!("{}ke", "key:[masked] ".repeat(1365));
    for (raw, clean, masked) in [
        (
            "before ghp_12345678901234567890 after x_token=abc rest author: x end".to_owned(),
            "before ghp_12345678901234567890 after x_token=abc rest author: x end".to_owned(),
            "before [masked] after x_token=[masked] rest author: [masked] end".to_owned(),
        ),
        (
            "before\n-----BEGIN PRIVATE KEY-----\nabc\n-----END PRIVATE KEY-----\nafter".to_owned(),
            "before\n-----BEGIN PRIVATE KEY-----\nabc\n-----END PRIVATE KEY-----\nafter".to_owned(),
            "before\n[masked]\nafter".to_owned(),
        ),
        (
            "before\n-----BEGIN PRIVATE KEY-----\nabc\nafter".to_owned(),
            "before\n-----BEGIN PRIVATE KEY-----\nabc\nafter".to_owned(),
            "before\n[masked]".to_owned(),
        ),
        (
            "say \"hello\" \\ path\ttwo\nlines\x1b!".to_owned(),
            "say \"hello\" \\ path\ttwo\nlines!".to_owned(),
            "say \"hello\" \\ path\ttwo\nlines!".to_owned(),
        ),
        (large.clone(), large, large_mask),
    ] {
        let f = Fixture::refused("mask");
        ok(&input(&f, ID, "retry", raw.as_bytes(), true));
        let answer = saved(&f);
        assert_eq!(answer["note"], clean);
        expect_message(
            &f,
            &answer,
            json!(masked),
            "queued",
            Value::Null,
            Value::Null,
            Value::Null,
        );
        assert_eq!(saved(&f), answer, "status must not mask the file");
    }
}

// Snapshot bytes and metadata so a read that rewrites identical bytes is caught too.
fn snapshot(path: &Path) -> Vec<(PathBuf, Vec<u8>, std::time::SystemTime)> {
    fn walk(path: &Path, out: &mut Vec<(PathBuf, Vec<u8>, std::time::SystemTime)>) {
        if path.is_symlink() {
            return;
        }
        if path.is_dir() {
            let mut entries: Vec<_> = fs::read_dir(path)
                .unwrap()
                .map(|e| e.unwrap().path())
                .collect();
            entries.sort();
            for entry in entries {
                walk(&entry, out);
            }
        } else {
            out.push((
                path.to_owned(),
                fs::read(path).unwrap(),
                fs::metadata(path).unwrap().modified().unwrap(),
            ));
        }
    }
    let mut out = vec![];
    walk(path, &mut out);
    out
}
// Only durable product paths: macOS Git may create an xcrun cache in TMPDIR.
fn product_files(f: &Fixture) -> Vec<(PathBuf, Vec<u8>, std::time::SystemTime)> {
    snapshot(&f.p1)
        .into_iter()
        .chain(snapshot(&PathBuf::from(format!("{}.orq", f.p1.display()))))
        .chain(snapshot(f.q.parent().unwrap()))
        .collect()
}
#[test]
fn what_cannot_be_read_gives_null() {
    for mode in [
        "answers-folder",
        "journal",
        "journal-held",
        "future",
        "ordinary",
    ] {
        let f = Fixture::refused(mode);
        if mode == "future" {
            fs::create_dir_all(&f.f).unwrap();
            fs::write(f.f.join("answers.jsonl"),format!("{}\n",json!({"v":2,"id":ID,"at_row":T1,"choice":"retry","at":"9999-01-01T00:00:00.000Z","note":"ZEBRA149_MESSAGE"}))).unwrap();
        } else if mode == "answers-folder" {
            fs::create_dir_all(f.f.join("answers.jsonl")).unwrap();
        } else {
            ok(&input(&f, ID, "retry", b"ZEBRA149_MESSAGE", true));
        }
        if mode.starts_with("journal") {
            f.c.write_at(&f.p1, ".git/orq/journal.jsonl", "unreadable journal row\n");
        }
        let held = if mode == "journal-held" {
            lock(&f, "2026-12-16T12:00:00.000Z", true)
        } else {
            None
        };
        let before = product_files(&f);
        let out = f.view("status", true);
        let v: Value = serde_json::from_slice(&out.stdout).unwrap();
        if mode != "ordinary" {
            assert_eq!(v["entries"][0]["message"], Value::Null);
        }
        let text_out = f.view("status", false);
        let shown = text(&text_out.stdout);
        assert!(!shown.contains("ZEBRA149_MESSAGE"));
        if mode == "ordinary" {
            assert!(shown.contains("901"));
        }
        let after = product_files(&f);
        let changes: Vec<_> = before
            .iter()
            .filter(|old| !after.contains(old))
            .map(|old| &old.0)
            .chain(
                after
                    .iter()
                    .filter(|new| !before.contains(new))
                    .map(|new| &new.0),
            )
            .collect();
        assert!(changes.is_empty(), "status changed paths: {changes:?}");
        drop(held);
    }
}
