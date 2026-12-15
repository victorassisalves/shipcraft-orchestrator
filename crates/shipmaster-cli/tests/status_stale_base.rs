//! Item 031: status reads last fetched refs and never writes or fetches.
include!("fixtures/me.rs");

#[path = "fixtures/run_support.rs"]
#[allow(dead_code)]
mod support;
use serde_json::{Value, json};
use std::os::unix::fs::PermissionsExt;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Output,
};
use support::{Case, quote, text};
const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));
const T0: &str = "2026-12-06T14:03:07.120Z";
const SB: &str = concat!("stale base: not checked; ", me!(), " status never fetches");
const CHECKED: &str = concat!(
    "stale base: checked against the last fetched origin/main; ",
    me!(),
    " status never fetches"
);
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
    out.retain(|s| s.path != root.join("git-calls"));
    out.sort_by(|a, b| a.path.cmp(&b.path));
    out
}

fn start(i: &str, p: &str, n: u32, at: &str) -> Value {
    let mut r = json!({"v":1,"kind":"start","item":i,"phase":p,"attempt":n,"agent":if p=="red"{"codex"}else{"claude"},"model":null,"effort":null,"at":at,"pack":"none","red_commit":null,"lock":null});
    if p == "fix" {
        r["reason"] = json!("review");
        r["head"] = json!("68d2538787714139583150e290eeaac5d4742506");
    }
    r
}
fn end(i: &str, p: &str, n: u32, at: &str, result: &str) -> Value {
    json!({"v":1,"kind":"end","item":i,"phase":p,"attempt":n,"at":at,"result":result,"exit":null,"timed_out":false,"session":null,"tokens":{"input":0,"cache_read":0,"cache_write":0,"output":0,"reasoning":0},"cost_usd":null,"red_commit":null,"lock":null})
}
fn ok(out: &Output) {
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
}
fn lines(out: &Output) -> Vec<String> {
    assert!(out.stdout.ends_with(b"\n"));
    text(&out.stdout)
        .strip_suffix('\n')
        .unwrap()
        .split('\n')
        .map(str::to_owned)
        .collect()
}
struct Fixture {
    c: Case,
    p1: PathBuf,
    p2: PathBuf,
    p3: PathBuf,
    q: PathBuf,
    o: PathBuf,
}
impl Fixture {
    fn new(name: &str) -> Self {
        let c = Case::new(name);
        let f = Self {
            p1: c.root.join("p1"),
            p2: c.root.join("p2"),
            p3: c.root.join("p3"),
            q: c.root.join("queues/q.toml"),
            o: c.root.join("origin.git"),
            c,
        };
        fs::create_dir(f.c.root.join("queues")).unwrap();
        fs::create_dir(f.c.root.join("tmp")).unwrap();
        fs::create_dir(&f.o).unwrap();
        f.c.git_ok(&f.o, &["init", "--bare", "-b", "main"]);
        f.c.no_auto_maintenance_at(&f.o);
        f.c.init_at(&f.p1);
        for (id, area) in [("901", "a"), ("902", "b")] {
            f.item(&f.p1, id, area);
        }
        f.commit(&f.p1, "baseline");
        f.c.git_ok(&f.p1, &["push", f.o.to_str().unwrap(), "main"]);
        f.c.git_ok(&f.p1, &["remote", "add", "origin", f.o.to_str().unwrap()]);
        f.fetch();
        let up = f.c.root.join("up");
        f.clone_at(&up);
        for _ in 0..2 {
            f.c.git_ok(&up, &["commit", "--allow-empty", "-m", "up"]);
        }
        f.c.git_ok(&up, &["push", "origin", "main"]);
        f.fetch();
        f.c.init_at(&f.p2);
        f.item(&f.p2, "951", "x");
        f.commit(&f.p2, "p2");
        f.clone_at(&f.p3);
        f.item(&f.p3, "961", "y");
        f.commit(&f.p3, "local only");
        let wt = f.c.root.join("p1.orq/item-902");
        f.c.git_ok(
            &f.p1,
            &[
                "worktree",
                "add",
                "-b",
                "item/902-w",
                wt.to_str().unwrap(),
                "main",
            ],
        );
        f.c.write_at(
            &f.p1,
            ".git/orq/journal.jsonl",
            &format!(
                "{}\n{}\n",
                start("902", "green", 1, T0),
                end("902", "green", 1, T0, "interrupted")
            ),
        );
        fs::write(&f.q, format!("[limits]\nwip = 4\n[projects.p1]\npath = {}\n[projects.p2]\npath = {}\n[projects.p3]\npath = {}\n[queue]\nnow = [\"p1 901\", \"p1 902\", \"p2 951\", \"p3 961\"]\n", json!(f.p1), json!(f.p2), json!(f.p3))).unwrap();
        fs::write(f.c.root.join("git-calls"), "").unwrap();
        let shim = f.c.root.join("bin/git");
        fs::write(
            &shim,
            format!(
                "#!/bin/sh\nprintf '%s\\n' \"$*\" >> {}\nexec {} \"$@\"\n",
                quote(&f.c.root.join("git-calls")),
                quote(&f.c.git_program)
            ),
        )
        .unwrap();
        fs::set_permissions(shim, fs::Permissions::from_mode(0o755)).unwrap();
        f
    }
    fn item(&self, p: &Path, id: &str, area: &str) {
        self.c.write_at(
            p,
            &format!("docs/items/item-{id}-w.md"),
            &format!("# Item {id}: w\n\nArea: {area}\n"),
        );
    }
    fn commit(&self, p: &Path, msg: &str) {
        self.c.git_ok(p, &["add", "--all"]);
        self.c.git_ok(p, &["commit", "-m", msg]);
    }
    fn clone_at(&self, p: &Path) {
        fs::create_dir(p).unwrap();
        self.c.git_ok(p, &["clone", self.o.to_str().unwrap(), "."]);
        self.c.no_auto_maintenance_at(p);
        for (key, value) in [
            ("user.name", "t"),
            ("user.email", "t@example.invalid"),
            ("commit.gpgsign", "false"),
            (
                "core.hooksPath",
                self.c.root.join("hooks").to_str().unwrap(),
            ),
        ] {
            self.c.git_ok(p, &["config", key, value]);
        }
    }
    fn fetch(&self) {
        self.c.git_ok(
            &self.p1,
            &[
                "fetch",
                "--no-write-fetch-head",
                "--no-auto-maintenance",
                "origin",
                "+refs/heads/main:refs/remotes/origin/main",
            ],
        );
    }
    fn status(&self, json: bool) -> Output {
        let mut cmd = self
            .c
            .clean_command(Path::new(BIN), self.q.parent().unwrap());
        cmd.env("PATH", self.c.child_path())
            .env("TMPDIR", self.c.root.join("tmp"))
            .env("LC_ALL", "C")
            .env_remove("ORQ_SESSION")
            .env_remove("SHIPMASTER_SESSION")
            .args(["status", self.q.to_str().unwrap()]);
        if json {
            cmd.arg("--json");
        }
        let out = cmd.output().unwrap();
        ok(&out);
        out
    }
    fn json(&self) -> Value {
        serde_json::from_slice(&self.status(true).stdout).unwrap()
    }
    fn expected(&self) -> Vec<String> {
        vec![
            format!("{me} status of {}", self.q.display(), me = me!()),
            "limits: work in progress 1 of 4, sessions 0 of 2, runners 0 of 1".into(),
            format!(
                "project p1 {}: work in progress 1 of 2: 902 (*); stale base: main is 2 commits behind the last fetched origin/main",
                self.p1.display()
            ),
            format!("project p2 {}: work in progress 0 of 2", self.p2.display()),
            format!("project p3 {}: work in progress 0 of 2", self.p3.display()),
            format!(
                "now p1 901: waits: stale base, main is 2 commits behind the last fetched origin/main; run git -C {} pull --ff-only; areas a",
                self.p1.display()
            ),
            "now p1 902: can start (resume); areas b; last green 1 interrupted".into(),
            "now p2 951: can start (fresh); areas x".into(),
            "now p3 961: can start (fresh); areas y".into(),
            CHECKED.into(),
        ]
    }
}
#[test] // 12 text and JSON
fn status_names_last_fetched_behind_current_and_no_origin_and_allows_resume() {
    let f = Fixture::new("031-status");
    assert_eq!(lines(&f.status(false)), f.expected());
    let j = f.json();
    assert_eq!(j["version"], 1);
    assert_eq!(j["schema"], concat!(json_name!(), "-status"));
    for (i, name, behind, detail) in [
        (0, "behind", json!(2), Value::Null),
        (1, "not_checked", Value::Null, json!("no origin remote")),
        (2, "current", json!(0), Value::Null),
    ] {
        assert_eq!(j["projects"][i]["stale_base"], name);
        assert_eq!(j["projects"][i]["stale_base_behind"], behind);
        assert_eq!(j["projects"][i]["stale_base_detail"], detail);
    }
    assert_eq!(j["entries"][0]["state"], "waits");
    assert_eq!(j["entries"][0]["reason"], "stale_base");
    assert_eq!(
        j["entries"][0]["text"],
        format!(
            "waits: stale base, main is 2 commits behind the last fetched origin/main; run git -C {} pull --ff-only",
            f.p1.display()
        )
    );
}
#[test] // 12 read-error boundary
fn status_base_read_failure_is_unknown_and_holds_only_fresh_items() {
    let f = Fixture::new("031-status-error");
    f.c.git_ok(&f.p3, &["branch", "-m", "main", "trunk"]);
    let ls = lines(&f.status(false));
    assert_eq!(
        ls.iter().find(|l| l.starts_with("project p3 ")),
        Some(&format!(
            "project p3 {}: work in progress 0 of 2; stale base cannot be read: git rev-parse failed: no local branch main",
            f.p3.display()
        ))
    );
    assert_eq!(ls.iter().find(|l| l.starts_with("now p3 961:")), Some(&"now p3 961: waits: stale base, it cannot be read: git rev-parse failed: no local branch main; areas y".into()));
    let j = f.json();
    assert_eq!(j["projects"][2]["stale_base"], "unknown");
    assert_eq!(j["projects"][2]["stale_base_behind"], Value::Null);
    assert_eq!(
        j["projects"][2]["stale_base_detail"],
        "git rev-parse failed: no local branch main"
    );
}
#[test] // 12 unfetched boundary
fn status_never_fetched_origin_stays_not_checked_without_holding_fresh() {
    let mut f = Fixture::new("031-status-unfetched");
    f.c.git_ok(&f.p2, &["remote", "add", "origin", f.o.to_str().unwrap()]);
    f.q = f.c.root.join("queues/q2.toml");
    fs::write(
        &f.q,
        format!(
            "[projects.p2]\npath = {}\n[queue]\nnow = [\"p2 951\"]\n",
            json!(f.p2)
        ),
    )
    .unwrap();
    let ls = lines(&f.status(false));
    assert_eq!(ls.last().unwrap(), SB);
    assert!(ls.contains(&"now p2 951: can start (fresh); areas x".into()));
    let j = f.json();
    assert_eq!(j["projects"][0]["stale_base"], "not_checked");
    assert_eq!(j["projects"][0]["stale_base_behind"], Value::Null);
    assert_eq!(
        j["projects"][0]["stale_base_detail"],
        "origin/main was never fetched"
    );
}
#[test] // 13
fn repeated_status_never_fetches_or_writes_even_when_origin_is_unreachable() {
    let f = Fixture::new("031-status-read-only");
    f.c.git_ok(
        &f.p1,
        &[
            "remote",
            "set-url",
            "origin",
            f.c.root.join("gone.git").to_str().unwrap(),
        ],
    );
    let before = snap(&f.c.root);
    let refs = f.c.git_ok(&f.p1, &["for-each-ref"]);
    let a = f.status(false);
    let b = f.status(false);
    let aj = f.status(true);
    let bj = f.status(true);
    assert_eq!(a.stdout, b.stdout);
    assert_eq!(lines(&a), f.expected());
    assert_eq!(aj.stdout, bj.stdout);
    assert_eq!(snap(&f.c.root), before);
    assert_eq!(f.c.git_ok(&f.p1, &["for-each-ref"]), refs);
    assert!(!f.p1.join(".git/FETCH_HEAD").exists());
    let calls = fs::read_to_string(f.c.root.join("git-calls")).unwrap();
    assert!(
        calls
            .lines()
            .filter(|l| *l == "remote get-url origin")
            .count()
            >= 12,
        "{calls}"
    );
    for call in calls.lines() {
        assert!(
            !matches!(
                call.split_whitespace().next(),
                Some("fetch" | "pull" | "push" | "merge" | "gc" | "update-ref" | "reset")
            ),
            "{call}"
        );
    }
}
