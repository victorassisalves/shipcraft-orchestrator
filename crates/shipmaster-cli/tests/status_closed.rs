//! Item 133: migration closure evidence in status and its readers.
include!("fixtures/me.rs");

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
const SB: &str = concat!("stale base: not checked; ", me!(), " status never fetches");
struct Fixture {
    c: Case,
    p1: PathBuf,
    q: PathBuf,
}
impl Fixture {
    fn new(name: &str, ids: &[&str]) -> Self {
        let c = Case::new(&format!("133-{name}"));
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

    fn status_is(&self, wip: u32, entries: &[&str]) {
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
fn closed(id: &str, source: &str, reference: &str) -> Value {
    json!({"v":1,"kind":"closed","item":id,"at":"2026-12-16T12:00:00.000Z","by":"migration","evidence":{"source":source,"ref":reference}})
}
fn closure(source: &str, reference: &str) -> Value {
    json!({"at":"2026-12-16T12:00:00.000Z","by":"migration","evidence":{"source":source,"ref":reference}})
}
fn entry<'a>(v: &'a Value, id: &str) -> &'a Value {
    v["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["item"] == id)
        .unwrap()
}
fn no_closure(e: &Value) {
    assert_eq!(e.get("closure"), Some(&Value::Null));
}
#[test]
fn a_closed_item_is_done_with_its_evidence() {
    let f = Fixture::new("done", &["901", "902", "903"]);
    let mut rows = Vec::new();
    for (id, result, source, reference) in [
        ("901", "refused", "shipcraft-report", "66a3beb6a1da"),
        ("902", "ok", "pr", "21"),
        ("903", "wrong_test", "pr", "22"),
    ] {
        let mut a = attempt(id, "green", 1);
        a[1]["result"] = json!(result);
        rows.extend(a);
        rows.push(closed(id, source, reference));
    }
    f.journal(&rows);
    f.status_is(0,&[
        "now p1 901: done, closed by migration (shipcraft-report 66a3beb6a1da); areas a901; last green 1 refused",
        "now p1 902: done, closed by migration (pr 21); areas a902; last green 1 ok",
        "now p1 903: done, closed by migration (pr 22); areas a903; last green 1 wrong_test",
    ]);
    let v = f.json("status");
    assert_eq!(v["projects"][0]["problem"], Value::Null);
    for (id, source, reference) in [
        ("901", "shipcraft-report", "66a3beb6a1da"),
        ("902", "pr", "21"),
        ("903", "pr", "22"),
    ] {
        let e = entry(&v, id);
        assert_eq!(e["state"], "done");
        assert_eq!(e["reason"], Value::Null);
        assert_eq!(e.get("closure"), Some(&closure(source, reference)));
    }
}
#[test]
fn a_closed_item_that_is_checked_out_or_held_is_not_done() {
    let f = Fixture::new("kept", &["907", "908"]);
    let mut rows = attempt("907", "green", 1);
    rows.extend([closed("907", "pr", "21"), closed("908", "pr", "22")]);
    f.journal(&rows);
    let w = PathBuf::from(format!("{}.orq/item-907", f.p1.display()));
    f.c.git_ok(
        &f.p1,
        &["worktree", "add", "-b", "item/907-w", w.to_str().unwrap()],
    );
    let path = f.c.root.join("queues/q.toml.orq/items/p1-908.lock");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path,format!("{}\n",json!({"v":1,"pid":4242,"project":"p1","id":"908","areas":"a908","since":"2026-12-16T12:00:00.000Z"}))).unwrap();
    let held = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&path)
        .unwrap();
    held.try_lock().unwrap();
    let v = f.json("status");
    assert_eq!(v["projects"][0]["problem"], Value::Null);
    assert_eq!(entry(&v, "907")["state"], "waits_for_person");
    assert_eq!(
        entry(&v, "907")["text"],
        "waits for a person: green ended ok"
    );
    assert_eq!(entry(&v, "908")["state"], "running");
    for id in ["907", "908"] {
        no_closure(entry(&v, id));
    }
}
#[test]
fn an_attempt_after_the_closing_cancels_it() {
    let f = Fixture::new("later", &["901"]);
    let rows = attempt("901", "green", 2);
    f.journal(&rows);
    let baseline = f.json("status");
    let mut after = vec![closed("901", "pr", "21")];
    after.extend(rows);
    f.journal(&after);
    let v = f.json("status");
    assert_eq!(v["projects"][0]["problem"], Value::Null);
    assert_eq!(entry(&v, "901"), entry(&baseline, "901"));
    no_closure(entry(&v, "901"));
    f.status_is(
        0,
        &["now p1 901: waits for a person: green ended ok; areas a901; last green 2 ok"],
    );
}
#[test]
fn a_merged_row_hides_the_closure() {
    let f = Fixture::new("merge", &["901", "902"]);
    let mut rows = attempt("901", "green", 1);
    rows.extend([
        closed("901", "pr", "21"),
        merged("901"),
        merged("902"),
        closed("902", "pr", "22"),
    ]);
    f.journal(&rows);
    f.status_is(
        0,
        &[
            "now p1 901: done; areas a901; last green 1 ok",
            "now p1 902: done; areas a902",
        ],
    );
    let v = f.json("status");
    for id in ["901", "902"] {
        assert_eq!(entry(&v, id)["state"], "done");
        no_closure(entry(&v, id));
    }
}
#[test]
fn the_queue_and_pending_treat_a_closed_item_as_done() {
    let f = Fixture::new("queue", &["901"]);
    f.journal(&[closed("901", "pr", "21")]);
    assert_eq!(
        f.lines("queue", &["--once"]),
        [concat!(
            me!(),
            " queue: done (--once): every child this ",
            me!(),
            " queue started has ended"
        )]
    );
    assert_eq!(f.lines("pending", &[]), f.none());
    assert_eq!(f.json("pending")["entries"], json!([]));
}
fn snapshot(root: &Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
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
fn unchanged(root: &Path, before: &std::collections::BTreeMap<PathBuf, Vec<u8>>) {
    let after = snapshot(root);
    assert_eq!(
        after.keys().collect::<Vec<_>>(),
        before.keys().collect::<Vec<_>>(),
        "paths changed"
    );
    for (path, bytes) in before {
        assert!(
            after.get(path) == Some(bytes),
            "bytes changed in {}",
            path.display()
        );
    }
}
#[test]
fn status_writes_nothing_with_a_closed_row() {
    let f = Fixture::new("readonly", &["901"]);
    f.journal(&[closed("901", "shipcraft-report", "66a3beb6a1da")]);
    // macOS's /usr/bin/git launcher populates xcrun_db in TMPDIR on first use.
    // Warm that OS cache before measuring the command's write set.
    let warm =
        f.c.clean_command(&f.c.git_program, &f.p1)
            .env("TMPDIR", f.c.root.join("tmp"))
            .arg("--version")
            .output()
            .unwrap();
    assert!(warm.status.success(), "{warm:?}");
    let before = snapshot(&f.c.root);
    for _ in 0..2 {
        f.orq("status", &[]);
        unchanged(&f.c.root, &before);
        let v = f.json("status");
        unchanged(&f.c.root, &before);
        assert_eq!(v["projects"][0].get("problem"), Some(&Value::Null));
    }
}
#[test]
fn report_reads_a_closed_row_without_a_notice() {
    let f = Fixture::new("report", &["901"]);
    let mut rows = attempt("901", "green", 1);
    rows.push(closed("901", "pr", "21"));
    f.journal(&rows);
    fs::remove_file(f.p1.join(".shipcraft.toml")).unwrap();
    let out =
        f.c.clean_command(Path::new(BIN), &f.p1)
            .env(
                "PATH",
                format!("{}:/usr/bin:/bin", f.c.root.join("bin").display()),
            )
            .env("TMPDIR", f.c.root.join("tmp"))
            .args(["report", f.p1.to_str().unwrap(), "--json"])
            .output()
            .unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    assert!(!f.c.root.join("ran").exists());
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["skipped_lines"], json!([]));
    assert_eq!(v["items"][0]["attempts"].as_array().unwrap().len(), 1);
}
