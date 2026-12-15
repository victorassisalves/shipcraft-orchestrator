#![cfg(unix)]
include!("fixtures/me.rs");

// Item 122: queue cleanup uses the same merged-item fixture as item 065.
#[path = "fixtures/run_support.rs"]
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
struct Fixture {
    c: Case,
    p1: PathBuf,
    q: PathBuf,
}
impl Fixture {
    fn new(name: &str, ids: &[&str]) -> Self {
        let c = Case::new(name);
        let p1 = c.root.join("p1");
        c.init_at(&p1);
        c.write_at(
            &p1,
            ".shipcraft.toml",
            include_str!("fixtures/shipcraft.toml"),
        );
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
    fn journal(&self, rows: &[Value]) {
        fs::create_dir_all(self.p1.join(".git/orq")).unwrap();
        fs::write(
            self.p1.join(".git/orq/journal.jsonl"),
            rows.iter().map(|v| format!("{v}\n")).collect::<String>(),
        )
        .unwrap();
    }
    fn orq(&self, command: &str, flags: &[&str]) -> Output {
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
        let out = child.wait_with_output().unwrap();
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        assert!(out.stderr.is_empty(), "{out:?}");
        assert!(!self.c.root.join("ran").exists(), "an external tool ran");
        out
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

fn attempt(id: &str, phase: &str, n: u32) -> Vec<Value> {
    let at = json!("2026-12-10T10:00:00.000Z");
    let mut rows = vec![start_row(id, phase, &at), end_row(id, phase, &at, false)];
    for r in &mut rows {
        r["attempt"] = json!(n);
    }
    rows
}
fn merged(id: &str) -> Value {
    json!({"v":1,"kind":"merged","item":id,"at":"2026-12-10T11:00:00.000Z","pr":7,"head":H,"merge_commit":M,"branch":format!("item/{id}-w"),"lock":null})
}

fn setup(name: &str) -> Fixture {
    let f = Fixture::new(name, &["901", "904"]);
    let mut rows = attempt("901", "green", 1);
    rows.extend([merged("901"), merged("904")]);
    f.journal(&rows);
    f
}
fn events(f: &Fixture) -> PathBuf {
    f.c.root.join("queues/q.toml.orq/events")
}
fn session(f: &Fixture, key: &str, days: u64) {
    let path = events(f).join(key).join("1-red.jsonl");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, "session bytes").unwrap();
    fs::File::open(path)
        .unwrap()
        .set_modified(std::time::SystemTime::now() - Duration::from_secs(days * 24 * 3600))
        .unwrap();
}
fn assert_queue_output(f: &Fixture) {
    let out = f.orq("queue", &["--once"]);
    assert_eq!(
        text(&out.stdout),
        concat!(
            me!(),
            " queue: done (--once): every child this ",
            me!(),
            " queue started has ended\n"
        )
    );
}
#[test]
fn a_queue_pass_removes_the_events_of_each_done_item_and_old_session_files() {
    let f = setup("122-cleanup");
    for (key, days) in [("p1-901", 0), ("p1-950", 0), ("p1-951", 8), ("p2-901", 6)] {
        session(&f, key, days);
    }
    assert_queue_output(&f);
    let mut names: Vec<_> = fs::read_dir(events(&f))
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    names.sort();
    assert_eq!(names, ["p1-950", "p2-901"]);
    for key in ["p1-950", "p2-901"] {
        assert_eq!(
            fs::read_to_string(events(&f).join(key).join("1-red.jsonl")).unwrap(),
            "session bytes"
        );
    }
}
#[test]
fn orq_status_and_orq_watch_remove_no_events() {
    let f = setup("122-read-only");
    session(&f, "p1-901", 0);
    session(&f, "p1-951", 8);
    for (command, flags) in [
        ("status", vec![]),
        ("status", vec!["--json"]),
        ("watch", vec!["p1", "901", "--json"]),
    ] {
        f.orq(command, &flags);
        for key in ["p1-901", "p1-951"] {
            assert_eq!(
                fs::read_to_string(events(&f).join(key).join("1-red.jsonl")).unwrap(),
                "session bytes"
            );
        }
    }
}
#[test]
fn a_queue_pass_whose_cleanup_fails_prints_the_same() {
    let f = setup("122-error-control");
    fs::create_dir_all(events(&f).parent().unwrap()).unwrap();
    fs::write(events(&f), "not a directory").unwrap();
    assert_queue_output(&f);
    assert_eq!(fs::read_to_string(events(&f)).unwrap(), "not a directory");
}
