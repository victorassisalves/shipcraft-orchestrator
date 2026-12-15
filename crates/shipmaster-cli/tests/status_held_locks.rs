//! Item 064: status and pending gather the held item locks that queue gathers.
include!("fixtures/me.rs");

#[path = "fixtures/run_support.rs"]
#[allow(dead_code)]
mod support;
use serde_json::{Value, json};
use std::{
    fs::{self, File, OpenOptions},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Output, Stdio},
    thread,
    time::{Duration, Instant},
};
use support::{Case, quote, text};
const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));
const SB: &str = concat!("stale base: not checked; ", me!(), " status never fetches");
const DONE: &str = concat!(
    me!(),
    " queue: done (--once): every child this ",
    me!(),
    " queue started has ended"
);
const UNKNOWN: &str = "waits: overall work in progress unknown, item locks cannot be listed";
struct Fixture {
    c: Case,
    p1: PathBuf,
    p2: PathBuf,
    q: PathBuf,
    f: PathBuf,
}
impl Fixture {
    fn new(name: &str) -> Self {
        let c = Case::new(&format!("064-{name}"));
        let p1 = c.root.join("p1");
        let p2 = c.root.join("p2");
        c.init_at(&p1);
        c.write_at(
            &p1,
            ".shipcraft.toml",
            include_str!("fixtures/shipcraft.toml"),
        );
        c.write_at(&p1, "README.md", "baseline\n");
        c.git_ok(&p1, &["add", "--all"]);
        c.git_ok(&p1, &["commit", "-m", "baseline"]);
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
        let f = c.root.join("queues/q.toml.orq");
        Self { c, p1, p2, q, f }
    }
    fn item(&self, id: &str, area: &str) {
        self.c.write_at(
            &self.p1,
            &format!("docs/items/item-{id}-w.md"),
            &format!("# Item {id}: w\n\nArea: {area}\n"),
        );
        self.c.git_ok(&self.p1, &["add", "--all"]);
        self.c.git_ok(&self.p1, &["commit", "-m", "item"]);
    }
    fn queue(&self, wip: u32, now: &[&str]) {
        fs::write(
            &self.q,
            format!(
                "[limits]\nwip = {wip}\n[projects.p1]\npath = {}\n[queue]\nnow = {}\n",
                json!(self.p1),
                json!(now)
            ),
        )
        .unwrap();
    }
    fn lock_file(&self, project: &str, id: &str, areas: &str) -> PathBuf {
        fs::create_dir_all(self.f.join("items")).unwrap();
        let path = self.f.join(format!("items/{project}-{id}.lock"));
        fs::write(&path, format!("{}\n", json!({"v":1,"pid":4242,"project":project,"id":id,"areas":areas,"since":"2026-12-06T14:03:07.120Z"}))).unwrap();
        path
    }
    fn hold(&self, project: &str, id: &str, areas: &str) -> File {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(self.lock_file(project, id, areas))
            .unwrap();
        file.try_lock().unwrap();
        file
    }
    fn failed_listing(&self) {
        fs::create_dir_all(self.f.join("items/p1-950.lock")).unwrap();
    }
    fn detail(&self) -> String {
        format!(
            "item lock failed: cannot read {}: not a regular file",
            self.f.join("items/p1-950.lock").display()
        )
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
    fn lines(&self, command: &str, flags: &[&str]) -> Vec<String> {
        let out = self.orq(command, flags);
        text(&out.stdout)
            .strip_suffix('\n')
            .expect("final newline")
            .split('\n')
            .map(str::to_owned)
            .collect()
    }
    fn json(&self, command: &str) -> Value {
        serde_json::from_slice(&self.orq(command, &["--json"]).stdout).unwrap()
    }
    fn expected_status(&self, middle: &[&str]) -> Vec<String> {
        let mut lines = vec![format!("{me} status of {}", self.q.display(), me = me!())];
        lines.extend(middle.iter().map(|s| {
            s.replace("<P1>", self.p1.to_str().unwrap())
                .replace("<P2>", self.p2.to_str().unwrap())
                .replace("<D>", &self.detail())
        }));
        lines.push(SB.into());
        lines
    }
    fn status_is(&self, middle: &[&str]) {
        assert_eq!(self.lines("status", &[]), self.expected_status(middle));
    }
    fn none(&self) -> Vec<String> {
        vec![
            format!("{me} pending of {}", self.q.display(), me = me!()),
            format!(
                "pending: 0 waiting for a person; {me} status {} shows the rest",
                self.q.display(),
                me = me!()
            ),
        ]
    }
    fn ordinary(name: &str) -> Self {
        let f = Self::new(name);
        f.item("001", "cli");
        f.queue(1, &["p1 001"]);
        f
    }
}
fn problem(ids: &str) -> String {
    format!(
        "the queue file does not name it, but it holds the item lock of {ids}, so its work in progress cannot be gathered"
    )
}
fn item_ids(project: &Value) -> Vec<&str> {
    project["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["id"].as_str().unwrap())
        .collect()
}
fn no_listing_error(v: &Value) {
    assert_eq!(v.get("item_locks_error"), Some(&Value::Null));
}
#[test]
fn held_lock_of_item_not_in_file_holds_whole_project() {
    let f = Fixture::ordinary("whole");
    let _held_950 = f.hold("p1", "950", "*");
    f.status_is(&[
        "limits: work in progress 1 of 1, sessions 0 of 2, runners 0 of 1",
        "project p1 <P1>: work in progress 1 of 2: 950 (*)",
        "now p1 001: waits: shares the whole project with item 950; areas cli",
    ]);
    assert_eq!(
        f.lines("queue", &["--once"]),
        [
            concat!(
                me!(),
                " queue: p1 001 waits: shares the whole project with item 950"
            ),
            DONE
        ]
    );
    assert_eq!(f.lines("pending", &[]), f.none());
}
#[test]
fn held_lock_areas_count_and_name_the_holder() {
    let f = Fixture::ordinary("areas");
    f.item("002", "docs");
    f.queue(2, &["p1 001", "p1 002"]);
    let _held_950 = f.hold("p1", "950", "docs");
    f.status_is(&[
        "limits: work in progress 1 of 2, sessions 0 of 2, runners 0 of 1",
        "project p1 <P1>: work in progress 1 of 2: 950 (docs)",
        "now p1 001: can start (fresh); areas cli",
        "now p1 002: waits: shares area docs with item 950; areas docs",
    ]);
}
#[test]
fn held_lock_json_names_holder_and_counts() {
    let f = Fixture::ordinary("json");
    let _held_950 = f.hold("p1", "950", "*");
    let v = f.json("status");
    assert_eq!(v["limits"]["wip"], json!({"used":1,"allowed":1}));
    let projects = v["projects"].as_array().unwrap();
    assert_eq!(projects.len(), 1);
    assert_eq!(projects[0]["in_progress"], json!(["950"]));
    assert_eq!(projects[0]["wip"]["used"], 1);
    assert_eq!(item_ids(&projects[0]), ["001", "950"]);
    let lock = &projects[0]["items"][1]["item_lock"];
    assert_eq!(lock["held"], true);
    assert_eq!(lock["pid"], 4242);
    for (key, want) in [
        ("state", "waits"),
        ("reason", "area_held"),
        ("holder", "950"),
        ("area", "*"),
        ("text", "waits: shares the whole project with item 950"),
    ] {
        assert_eq!(v["entries"][0][key], want, "{key}");
    }
    no_listing_error(&v);
}
#[test]
fn released_lock_counts_nothing() {
    let f = Fixture::ordinary("released");
    f.lock_file("p1", "950", "*");
    f.status_is(&[
        "limits: work in progress 0 of 1, sessions 0 of 2, runners 0 of 1",
        "project p1 <P1>: work in progress 0 of 2",
        "now p1 001: can start (fresh); areas cli",
    ]);
    assert_eq!(item_ids(&f.json("status")["projects"][0]), ["001"]);
}
#[test]
fn held_lock_of_now_entry_counts_once() {
    let f = Fixture::ordinary("now");
    let _held_001 = f.hold("p1", "001", "cli");
    f.status_is(&[
        "limits: work in progress 1 of 1, sessions 0 of 2, runners 0 of 1",
        "project p1 <P1>: work in progress 1 of 2: 001 (cli)",
        "now p1 001: running (pid 4242); areas cli",
    ]);
}
#[test]
fn held_lock_of_unnamed_project_makes_wip_unknown() {
    let f = Fixture::ordinary("unlisted");
    let _held_950 = f.hold("p9", "950", "*");
    f.status_is(&[
        "limits: work in progress ? of 1, sessions 0 of 2, runners 0 of 1",
        "project p1 <P1>: work in progress 0 of 2",
        &format!("project p9: cannot be read: {}", problem("item 950")),
        "now p1 001: waits: overall work in progress unknown, project p9 cannot be read; areas cli",
    ]);
}
#[test]
fn two_held_locks_of_unnamed_project_in_json() {
    let f = Fixture::ordinary("unlisted-two");
    let _held_950 = f.hold("p9", "950", "*");
    let _held_951 = f.hold("p9", "951", "*");
    let problem = problem("items 950, 951");
    assert_eq!(
        f.lines("status", &[])[3],
        format!("project p9: cannot be read: {problem}")
    );
    let v = f.json("status");
    assert_eq!(v["limits"]["wip"]["used"], Value::Null);
    no_listing_error(&v);
    assert_eq!(v["projects"].as_array().unwrap().len(), 2);
    let p = &v["projects"][1];
    assert_eq!(p["name"], "p9");
    assert_eq!(p["path"], "");
    assert_eq!(p["problem"], problem);
    assert_eq!(p["stale_base"], "not_checked");
    assert_eq!(p["wip"], json!({"used":null,"allowed":0}));
    assert_eq!(p["in_progress"], json!([]));
    assert_eq!(item_ids(p), ["950", "951"]);
    for item in p["items"].as_array().unwrap() {
        for key in [
            "id",
            "areas",
            "held_areas",
            "item_file_error",
            "worktree",
            "old_layout",
            "branches",
            "item_lock",
            "item_lock_error",
            "run_lock",
            "run_lock_error",
            "last_row",
        ] {
            assert!(item.get(key).is_some(), "missing {key}");
        }
        assert_eq!(item["areas"], "*");
        assert_eq!(item["worktree"], Value::Null);
        assert_eq!(item["item_lock"]["held"], true);
    }
    assert_eq!(v["entries"][0]["reason"], "overall_unknown");
    assert_eq!(
        v["entries"][0]["text"],
        "waits: overall work in progress unknown, project p9 cannot be read"
    );
}
#[test]
fn queue_line_for_unnamed_project_is_unchanged() {
    let f = Fixture::ordinary("queue-unlisted");
    let _held_950 = f.hold("p9", "950", "*");
    assert_eq!(
        f.lines("queue", &["--once"]),
        [
            format!(
                "{me} queue: project p9 cannot be read: {}; nothing fresh starts while it cannot",
                problem("item 950"),
                me = me!()
            ),
            DONE.into()
        ]
    );
}
#[test]
fn pending_lists_unnamed_project_holding_a_lock() {
    let f = Fixture::ordinary("pending-unlisted");
    let _held_950 = f.hold("p9", "950", "*");
    assert_eq!(f.lines("pending", &[]), [
        format!("{me} pending of {}", f.q.display(), me = me!()),
        format!("p9/project_unread: cannot be read: {}", problem("item 950")),
        "  next: fix what the line above says; while a project of the file cannot be read, nothing fresh starts in any project of the file".into(),
        format!("pending: 1 waiting for a person; {me} status {} shows the rest", f.q.display(), me = me!()),
    ]);
}
#[test]
fn failed_listing_fails_closed() {
    let f = Fixture::ordinary("failed");
    f.failed_listing();
    assert_eq!(
        f.lines("queue", &["--once"]),
        [
            format!(
                "{me} queue: item locks cannot be listed: {}; nothing fresh starts and this {me} queue does not end while they cannot",
                f.detail(),
                me = me!()
            ),
            DONE.into()
        ]
    );
    f.status_is(&[
        "limits: work in progress ? of 1, sessions 0 of 2, runners 0 of 1",
        "item locks cannot be listed: <D>",
        "project p1 <P1>: work in progress ? of 2",
        &format!("now p1 001: {UNKNOWN}; areas cli"),
    ]);
    let v = f.json("status");
    assert_eq!(v["item_locks_error"], f.detail());
    assert_eq!(v["limits"]["wip"]["used"], Value::Null);
    assert_eq!(v["projects"][0]["wip"]["used"], Value::Null);
    assert_eq!(v["entries"][0]["state"], "waits");
    assert_eq!(v["entries"][0]["reason"], "overall_unknown");
    assert_eq!(v["entries"][0]["text"], UNKNOWN);
    assert_eq!(f.lines("pending", &[]), f.none());
}
#[test]
fn failed_listing_keeps_running_entry_and_unknown_project_wip() {
    let f = Fixture::ordinary("failed-running");
    f.item("002", "docs");
    f.queue(2, &["p1 001", "p1 002"]);
    let _held_001 = f.hold("p1", "001", "cli");
    f.failed_listing();
    f.status_is(&[
        "limits: work in progress ? of 2, sessions 0 of 2, runners 0 of 1",
        "item locks cannot be listed: <D>",
        "project p1 <P1>: work in progress ? of 2: 001 (cli)",
        "now p1 001: running (pid 4242); areas cli",
        &format!("now p1 002: {UNKNOWN}; areas docs"),
    ]);
    let v = f.json("status");
    assert_eq!(v["limits"]["wip"]["used"], Value::Null);
    assert_eq!(v["projects"][0]["wip"]["used"], Value::Null);
    assert_eq!(v["projects"][0]["in_progress"], json!(["001"]));
    assert_eq!(v["entries"][0]["state"], "running");
    assert_eq!(v["entries"][1]["reason"], "overall_unknown");
}
#[test]
fn failed_listing_with_unread_project_keeps_its_text() {
    let f = Fixture::ordinary("failed-unread");
    fs::create_dir(&f.p2).unwrap();
    f.queue(1, &["p1 001", "p2 951"]);
    let queue =
        fs::read_to_string(&f.q).unwrap() + &format!("[projects.p2]\npath = {}\n", json!(f.p2));
    fs::write(&f.q, queue).unwrap();
    f.failed_listing();
    let lines = f.lines("status", &[]);
    assert_eq!(lines.len(), 8);
    let mut expected = f.expected_status(&[
        "limits: work in progress ? of 1, sessions 0 of 2, runners 0 of 1",
        "item locks cannot be listed: <D>",
        "project p1 <P1>: work in progress ? of 2",
        "",
        "now p1 001: waits: overall work in progress unknown, project p2 cannot be read; areas cli",
        "now p2 951: waits: project p2 cannot be read",
    ]);
    assert!(lines[4].starts_with(&format!("project p2 {}: cannot be read: git rev-parse failed: {} is not the top folder of a git checkout: ", f.p2.display(), f.p2.display())));
    expected[4] = lines[4].clone();
    assert_eq!(lines, expected);
    let v = f.json("status");
    assert_eq!(v["item_locks_error"], f.detail());
    assert_eq!(v["entries"][0]["reason"], "overall_unknown");
    let pending = f.json("pending");
    assert_eq!(
        pending["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["id"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["p2/project_unread"]
    );
    assert!(fs::read_dir(&f.p2).unwrap().next().is_none());
}
