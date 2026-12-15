//! Item 070: queue notices through the real binary.
include!("fixtures/me.rs");

#[path = "fixtures/run_support.rs"]
#[allow(dead_code)]
mod support;
use serde_json::{Value, json};
use shipmaster_core::queue_session_refusal;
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
fn lines(out: &Output) -> Vec<String> {
    text(&out.stdout)
        .strip_suffix('\n')
        .expect("final newline")
        .split('\n')
        .map(str::to_owned)
        .collect()
}
struct Fixture {
    c: Case,
    p1: PathBuf,
    q: PathBuf,
    f: PathBuf,
}
impl Fixture {
    fn new(name: &str) -> Self {
        let c = Case::new(&format!("070-{name}"));
        let p1 = c.root.join("p1");
        c.init_at(&p1);
        c.write_at(&p1, "README.md", "baseline\n");
        c.git_ok(&p1, &["add", "--all"]);
        c.git_ok(&p1, &["commit", "-m", "baseline"]);
        fs::create_dir(c.root.join("queues")).unwrap();
        fs::create_dir(c.root.join("tmp")).unwrap();
        for name in ["git", "gh"] {
            fs::write(c.root.join(format!("{name}-calls")), "").unwrap();
            let tail = if name == "git" {
                format!("exec {} \"$@\"", quote(&c.git_program))
            } else {
                "exit 1".into()
            };
            let shim = c.root.join(format!("bin/{name}"));
            fs::write(
                &shim,
                format!(
                    "#!/bin/sh\nprintf '%s\\n' \"$*\" >> {}\n{tail}\n",
                    quote(&c.root.join(format!("{name}-calls")))
                ),
            )
            .unwrap();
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
}
impl Fixture {
    fn ans(&self, rows: &[(&str, Option<&str>, &str, &str)]) {
        fs::create_dir_all(&self.f).unwrap();
        fs::write(
            self.f.join("answers.jsonl"),
            rows.iter()
                .map(|(id, row, c, at)| {
                    format!(
                        "{}\n",
                        json!({"v":1,"id":id,"at_row":row,"choice":c,"at":at})
                    )
                })
                .collect::<String>(),
        )
        .unwrap();
    }
}
const ID1: &str = "p1/901/refused/red-1";
const ID2: &str = "p1/903/branch_exists";
const ID3: &str = "p1/902/wrong_test/green-1";
impl Fixture {
    fn waits(name: &str, held: bool) -> Self {
        let f = Self::new(name);
        for i in ["901", "902", "903"] {
            f.item(&f.p1, i);
            if i != "903" {
                f.wt(&f.p1, i);
            }
        }
        f.c.git_ok(&f.p1, &["branch", "item/903-w"]);
        f.rows(
            &f.p1,
            &[
                pair("901", "red", "refused"),
                pair("902", "green", "wrong_test"),
            ]
            .concat(),
        );
        if held {
            f.ans(&[(ID3, Some(T1), "hold", "2026-01-05T11:00:00.000Z")]);
        }
        f
    }
    fn notify(&self, code: u32) -> PathBuf {
        let p = self.c.root.join("bin/notify");
        fs::write(
            &p,
            format!(
                "#!/bin/sh\nprintf '%s:%s\\n' \"$#\" \"$*\" >> {}\nexit {code}\n",
                quote(&self.c.root.join("notified"))
            ),
        )
        .unwrap();
        fs::set_permissions(&p, fs::Permissions::from_mode(0o755)).unwrap();
        p
    }
    fn configure(&self, flags: &[&str]) {
        self.queue(
            &[("p1", &self.p1)],
            &["p1 901", "p1 902", "p1 903"],
            &[],
            &[],
            flags,
        );
    }
    fn run(&self) -> Output {
        self.command(&["queue", self.q.to_str().unwrap()])
            .output()
            .unwrap()
    }
    fn done(&self) -> String {
        format!(
            "{me} queue: done: no child runs, no item lock is held, and nothing in Now can start that this {me} queue has not started already; {me} status {} says why the others wait",
            self.q.display(),
            me = me!()
        )
    }
    fn recorded(&self) -> String {
        fs::read_to_string(self.c.root.join("notified")).unwrap_or_default()
    }
}
fn expected_notices() -> String {
    format!("2:pending {ID1}\n2:pending {ID2}\n")
}
#[test]
fn orq_queue_notifies_each_listed_wait_once_and_skips_held_ones() {
    let f = Fixture::waits("success", true);
    let n = f.notify(0);
    f.configure(&[&format!("--notify={}", n.display())]);
    let out = f.run();
    ok(&out);
    assert_eq!(f.recorded(), expected_notices());
    let ls = lines(&out);
    assert_eq!(
        ls.iter()
            .filter(|s| s.starts_with(concat!(me!(), " queue: notif")))
            .cloned()
            .collect::<Vec<_>>(),
        [
            format!("{me} queue: notified pending {ID1}", me = me!()),
            format!("{me} queue: notified pending {ID2}", me = me!())
        ]
    );
    assert_eq!(ls.last(), Some(&f.done()));
    assert!(
        !ls.iter()
            .any(|s| s.contains("p1/902") || s.starts_with(concat!(me!(), " queue: started ")))
    );
    let pending = f
        .command(&["pending", f.q.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    ok(&pending);
    let json: Value = serde_json::from_slice(&pending.stdout).unwrap();
    let entries = json["entries"].as_array().unwrap();
    for (held, want) in [(false, vec![ID1, ID2]), (true, vec![ID3])] {
        assert_eq!(
            entries
                .iter()
                .filter(|e| e["held"] == held)
                .map(|e| e["id"].as_str().unwrap())
                .collect::<Vec<_>>(),
            want
        );
    }
    ok(&f.run());
    assert_eq!(f.recorded(), expected_notices().repeat(2));
}
#[test]
fn a_failing_notify_program_is_one_line_and_the_queue_ends_as_today() {
    let f = Fixture::waits("failed", true);
    let n = f.notify(3);
    f.configure(&[&format!("--notify={}", n.display())]);
    let out = f.run();
    ok(&out);
    assert_eq!(
        lines(&out),
        [
            format!(
                "{me} queue: notify of {ID1} failed: {} exited with code 3",
                n.display(),
                me = me!()
            ),
            format!(
                "{me} queue: notify of {ID2} failed: {} exited with code 3",
                n.display(),
                me = me!()
            ),
            f.done()
        ]
    );
    assert_eq!(f.recorded(), expected_notices());
}
#[test]
fn an_unusable_notify_program_refuses_orq_queue_before_its_lock() {
    let f = Fixture::waits("refused", false);
    assert!(!f.f.exists());
    let plain = f.c.root.join("bin/plain");
    fs::write(&plain, "not executable\n").unwrap();
    fs::set_permissions(&plain, fs::Permissions::from_mode(0o644)).unwrap();
    let next = "give --notify the absolute path of an executable file outside the project and its .orq folder, or leave --notify out";
    for (path, why, session) in [
        (
            "rel/n".to_owned(),
            "rel/n is not an absolute path".to_owned(),
            false,
        ),
        (
            plain.display().to_string(),
            format!("{} is not an executable regular file", plain.display()),
            false,
        ),
        ("rel/n".to_owned(), String::new(), true),
    ] {
        f.configure(&[&format!("--notify={path}")]);
        let mut cmd = f.command(&["queue", f.q.to_str().unwrap()]);
        if session {
            cmd.env("ORQ_SESSION", "070");
        }
        let out = cmd.output().unwrap();
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        assert!(out.stdout.is_empty(), "{out:?}");
        let want = if session {
            format!("{}\n", queue_session_refusal("SHIPMASTER_SESSION").text())
        } else {
            format!(
                "{me} refused: --notify names no program {me} can run\nWhy: {why}\nNext: {next}\n",
                me = me!()
            )
        };
        assert_eq!(text(&out.stderr), want);
        assert!(!f.f.exists());
    }
}
#[test]
fn without_notify_the_queue_prints_what_it_printed() {
    let f = Fixture::waits("control", true);
    f.configure(&[]);
    let out = f.run();
    ok(&out);
    assert_eq!(text(&out.stdout), format!("{}\n", f.done()));
    assert!(!f.c.root.join("notified").exists());
}
