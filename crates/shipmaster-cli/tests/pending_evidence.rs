//! Item 066: pending evidence, acceptance criteria 4–12.
include!("fixtures/me.rs");

#[path = "fixtures/run_support.rs"]
#[allow(dead_code)]
mod support;
use serde_json::{Value, json};
use shipmaster_adapter_item_files::QueueFile;
use shipmaster_core::{QueueSource, pending_shell_quote as q};
use std::{
    collections::BTreeSet,
    fs::{self, File, OpenOptions},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    thread,
    time::{Duration, Instant, UNIX_EPOCH},
};
use support::{Case, quote, text};
const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));
const T0: &str = "2026-01-05T10:00:00.000Z";
const T1: &str = "2026-01-05T10:05:00.000Z";
const RERUN: &str = "  next: read the evidence below; once the cause is fixed, run the command, which resumes the item or refuses again";
const OK_NO_PR: &str = concat!(
    "  next: the PR stage stopped and no queue log names its PR; merge the item's PR yourself once its checks pass (",
    me!(),
    " never merges), then run the command, which sees the merge, ends the item and removes its worktree; run it before the merge and it waits for the merge again, starts a paid fix or review, or refuses again"
);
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
fn ids(v: &Value) -> Vec<&str> {
    v["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["id"].as_str().unwrap())
        .collect()
}
fn block(ls: &[String], id: &str) -> Vec<String> {
    let first = ls
        .iter()
        .position(|s| s.starts_with(&format!("{id}: ")))
        .unwrap();
    let count = 1 + ls[first + 1..]
        .iter()
        .take_while(|s| s.starts_with("  "))
        .count();
    ls[first..first + count].to_vec()
}
struct Fixture {
    c: Case,
    p1: PathBuf,
    q: PathBuf,
    f: PathBuf,
}
impl Fixture {
    fn new(name: &str) -> Self {
        let c = Case::new(name);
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
        QueueFile::new().read(&self.q).expect("valid queue fixture");
    }
    fn one(&self, now: &[&str]) {
        self.queue(&[("p1", &self.p1)], now, &[], &[], &[]);
    }
    fn item(&self, p: &Path, i: &str, extra: &str) {
        self.c.write_at(
            p,
            &format!("docs/items/item-{i}-w.md"),
            &format!("# Item {i}: w\n\nLane: mechanical\n{extra}"),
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
        .arg("pending")
        .args(args);
        cmd
    }
    fn pending(&self, json: bool) -> Output {
        let mut args = vec![self.q.to_str().unwrap()];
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
    fn header(&self) -> String {
        format!("{me} pending of {}", self.q.display(), me = me!())
    }
    fn last(&self, n: usize) -> String {
        format!(
            "pending: {n} waiting for a person; {me} status {} shows the rest",
            self.q.display(),
            me = me!()
        )
    }
    fn run(&self, p: &Path, i: &str) -> String {
        format!(
            "  run: {} run {} {i} --worktree {}",
            q(BIN.canonical().to_str().unwrap()),
            q(p.to_str().unwrap()),
            q(&format!("--queue={}", self.q.display()))
        )
    }
}
trait Canonical {
    fn canonical(&self) -> PathBuf;
}
impl Canonical for str {
    fn canonical(&self) -> PathBuf {
        Path::new(self).canonicalize().unwrap()
    }
}

// Schema rows are data: extra fields remain compatible with version 1.
fn check_schema(v: &Value, kind: &'static str, visited: &mut BTreeSet<&'static str>) {
    let table: &[(&str, &[(&str, &str)])] = &[
        (
            "document",
            &[
                ("schema", "str"),
                ("version", "int"),
                ("file", "str"),
                ("count", "int"),
                ("entries", "[entry]"),
            ],
        ),
        (
            "entry",
            &[
                ("id", "str"),
                ("project", "str"),
                ("item", "str?"),
                ("list", "str?"),
                ("reason", "str"),
                ("phase", "str?"),
                ("attempt", "int?"),
                ("why", "str"),
                ("action", "str"),
                ("next", "str"),
                ("command", "command?"),
                ("wrong_test", "str?"),
                ("branches", "[str]"),
                ("evidence", "evidence"),
                ("pr", "pr?"),
                ("refusal", "[str]?"),
                ("decisions", "[decision]"),
            ],
        ),
        ("command", &[("argv", "[str]"), ("text", "str")]),
        ("pr", &[("number", "int"), ("url", "str")]),
        ("decision", &[("label", "str"), ("text", "str")]),
        (
            "evidence",
            &[
                ("item_file", "str?"),
                ("journal", "str?"),
                ("log", "str?"),
                ("worktree", "str?"),
                ("wrong_test_report", "str?"),
            ],
        ),
    ];
    visited.insert(kind);
    let obj = v.as_object().unwrap();
    let row = table.iter().find(|r| r.0 == kind).unwrap().1;
    for (key, ty) in row {
        let x = obj
            .get(*key)
            .unwrap_or_else(|| panic!("{kind}.{key} missing"));
        if ty.ends_with('?') && x.is_null() {
            continue;
        }
        match ty.trim_end_matches('?') {
            "str" => assert!(x.is_string(), "{kind}.{key}: {x}"),
            "int" => assert!(x.is_u64(), "{kind}.{key}: {x}"),
            "[str]" => assert!(x.as_array().unwrap().iter().all(Value::is_string)),
            "[entry]" => {
                for e in x.as_array().unwrap() {
                    check_schema(e, "entry", visited);
                }
            }
            "command" => check_schema(x, "command", visited),
            "evidence" => check_schema(x, "evidence", visited),
            "pr" => check_schema(x, "pr", visited),
            "[decision]" => {
                for decision in x.as_array().unwrap() {
                    check_schema(decision, "decision", visited);
                }
            }
            _ => panic!("unknown schema type"),
        }
    }
}
const S: &str = "68d2538787714139583150e290eeaac5d4742506";
const TL: u64 = 1_767_607_560;
const OLD: u64 = 1_767_603_600;
const DEC: &str = "\nOpen decisions for Victor, raised in the PR:\n- (a) keep the first way.\n- (b) take the second way\n   - with a sub-point.\n\nBody.\n";
const REF: &str = include_str!("fixtures/refusal.txt");
const OK_PR: &str = concat!(
    "  next: the PR stage stopped; merge PR #80 yourself once its checks pass (shipcraft merge 80; ",
    me!(),
    " never merges), then run the command, which sees the merge, ends the item and removes its worktree; run it before the merge and it waits for the merge again, starts a paid fix or review, or refuses again"
);
const PR: &str = "  pr: #80 https://github.com/o/r/pull/80";
const WAIT_REFUSAL: &str = concat!(
    me!(),
    " refused: gh pr view failed 5 times in a row while ",
    me!(),
    " waited\nWhy: w\nNext: n\n"
);
fn refs() -> Vec<&'static str> {
    REF.trim_end_matches('\n').split('\n').collect()
}
fn decisions() -> Value {
    json!([{"label":"a","text":"keep the first way."},{"label":"b","text":"take the second way\n   - with a sub-point."}])
}
fn set_modified(path: &Path, seconds: u64) {
    File::open(path)
        .unwrap()
        .set_modified(UNIX_EPOCH + Duration::from_secs(seconds))
        .unwrap();
}
fn refused_lines(ls: &[String]) -> Vec<String> {
    ls.iter()
        .filter_map(|s| s.strip_prefix("  refused: ").map(str::to_owned))
        .collect()
}
impl Fixture {
    fn log(&self, project: &str, id: &str, text: &str) -> PathBuf {
        fs::create_dir_all(self.f.join("logs")).unwrap();
        let path = self.f.join(format!("logs/{project}-{id}.log"));
        fs::write(&path, text).unwrap();
        set_modified(&path, TL);
        path
    }
    fn beginning(&self, id: &str) -> String {
        format!(
            "{me} queue: starting /bin/orq run {} {id} --worktree --queue={}\n",
            self.p1.display(),
            self.q.display(),
            me = me!()
        )
    }
    fn log1(&self) -> String {
        let start = self.beginning("901");
        format!(
            "{start}{me}: pr #7 https://github.com/o/r/pull/7 at {S}\n{me} refused: old\nWhy: old why\nNext: old next\n{me} queue: pid 11 ended with exit 1\n{start}{me}: red started: codex\n{me}: a progress line\n{REF}{me} queue: pid 12 ended with exit 1\n",
            me = me!()
        )
    }
    fn first_three(&self, id: &str) -> String {
        format!(
            "{}{me}: pr #80 https://github.com/o/r/pull/80 at {S}\n{me}: waiting for your merge of PR #80 (shipcraft merge 80, or the button on https://github.com/o/r/pull/80); {me} never merges\n",
            self.beginning(id),
            me = me!()
        )
    }
    fn log2(&self, id: &str) -> String {
        format!(
            "{}{WAIT_REFUSAL}{me} queue: pid 13 ended with exit 1\n",
            self.first_three(id),
            me = me!()
        )
    }
    fn wait(&self, id: &str) -> String {
        format!(
            "{}{me}: gh pr view failed: exit 1: check your internet connection; reading again in 30 s\n",
            self.first_three(id),
            me = me!()
        )
    }
    fn hold(&self, id: &str) -> File {
        fs::create_dir_all(self.f.join("items")).unwrap();
        let path = self.f.join(format!("items/p1-{id}.lock"));
        fs::write(&path, format!("{}\n", json!({"v":1,"pid":4242,"project":"p1","id":id,"areas":"*","since":"2026-12-06T14:03:07.120Z"}))).unwrap();
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)
            .unwrap();
        file.try_lock().unwrap();
        file
    }
    fn item_path(&self, id: &str) -> String {
        format!(
            "  item file: {}/docs/items/item-{id}-w.md",
            self.p1.display()
        )
    }
    fn journal_line(&self) -> String {
        format!("  journal: {}/.git/orq/journal.jsonl", self.p1.display())
    }
    fn log_line(&self, id: &str) -> String {
        format!("  log: {}/logs/p1-{id}.log", self.f.display())
    }
    fn worktree_line(&self, id: &str) -> String {
        format!("  worktree: {}.orq/item-{id}", self.p1.display())
    }
    fn merge_setup(name: &str, extra: &str) -> Self {
        let f = Self::new(name);
        f.item(&f.p1, "901", extra);
        f.wt(&f.p1, "901");
        f.rows(&f.p1, &pair("901", "green", "ok"));
        f.log("p1", "901", &f.wait("901"));
        f.one(&["p1 901"]);
        f
    }
}
#[test]
fn refusal_comes_from_the_last_run_of_a_log_not_older_than_the_last_row() {
    let f = Fixture::new("066-refusal-age");
    f.item(&f.p1, "901", "");
    f.rows(&f.p1, &pair("901", "red", "refused"));
    let path = f.log("p1", "901", &f.log1());
    f.one(&["p1 901"]);
    let mut expected = vec![
        f.header(),
        "p1/901/refused/red-1: waits for a person: red ended refused".into(),
        RERUN.into(),
        f.run(&f.p1, "901"),
    ];
    expected.extend(refs().iter().map(|s| format!("  refused: {s}")));
    expected.extend([
        f.item_path("901"),
        f.journal_line(),
        f.log_line("901"),
        f.last(1),
    ]);
    assert_eq!(lines(&f.pending(false)), expected);
    let v = f.json();
    assert_eq!(v["entries"][0]["refusal"], json!(refs()));
    assert!(v["entries"][0]["pr"].is_null());
    set_modified(&path, OLD);
    expected.retain(|s| !s.starts_with("  refused: "));
    assert_eq!(lines(&f.pending(false)), expected);
    let v = f.json();
    assert!(v["entries"][0]["refusal"].is_null());
    assert_eq!(v["entries"][0]["evidence"]["log"], json!(path));
    f.rows(
        &f.p1,
        &[
            start("901", "red", 1, T0),
            end("901", "red", 1, "2026-01-05T10:05:00.900Z", "refused"),
        ],
    );
    set_modified(&path, TL - 60);
    assert_eq!(refused_lines(&lines(&f.pending(false))), refs());
    assert_eq!(f.json()["entries"][0]["refusal"], json!(refs()));
    f.wt(&f.p1, "903");
    let path = f.log("p1", "903", &f.log1());
    set_modified(&path, OLD);
    f.one(&["p1 901", "p1 903"]);
    assert_eq!(
        refused_lines(&block(&lines(&f.pending(false)), "p1/903/no_rows")),
        refs()
    );
    let v = f.json();
    let entry = v["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["id"] == "p1/903/no_rows")
        .unwrap();
    assert_eq!(entry["refusal"], json!(refs()));
}
#[test]
fn open_decisions_show_only_on_an_entry_that_waits() {
    let f = Fixture::new("066-decisions");
    for id in ["901", "902"] {
        f.item(&f.p1, id, DEC);
    }
    f.rows(&f.p1, &pair("901", "red", "refused"));
    f.one(&["p1 901", "p1 902"]);
    let ls = lines(&f.pending(false));
    assert_eq!(
        block(&ls, "p1/901/refused/red-1").last().unwrap(),
        "  decisions: (a), (b)"
    );
    assert_eq!(
        &ls[ls.len() - 2..],
        ["  decisions: (a), (b)".to_owned(), f.last(1)]
    );
    let v = f.json();
    assert_eq!(ids(&v), ["p1/901/refused/red-1"]);
    assert_eq!(v["entries"][0]["decisions"], decisions());
}
#[test]
fn pr_stage_names_the_pr_its_queue_log_names() {
    let f = Fixture::new("066-pr");
    for id in ["901", "902"] {
        f.item(&f.p1, id, "");
        f.wt(&f.p1, id);
    }
    let mut rows = pair("901", "red", "ok");
    rows.extend(pair("901", "green", "ok"));
    rows.extend(pair("902", "fix", "ok"));
    f.rows(&f.p1, &rows);
    f.log("p1", "901", &f.log2("901"));
    f.queue(&[("p1", &f.p1)], &["p1 901"], &["p1 902"], &[], &[]);
    let ls = lines(&f.pending(false));
    assert_eq!(
        block(&ls, "p1/901/ok_end/green-1"),
        [
            "p1/901/ok_end/green-1: waits for a person: green ended ok".into(),
            OK_PR.into(),
            f.run(&f.p1, "901"),
            PR.into(),
            format!("  refused: {}", WAIT_REFUSAL.lines().next().unwrap()),
            "  refused: Why: w".into(),
            "  refused: Next: n".into(),
            "  branches: item/901-w".into(),
            f.item_path("901"),
            f.journal_line(),
            f.log_line("901"),
            f.worktree_line("901")
        ]
    );
    let b = block(&ls, "p1/902/ok_end/fix-1");
    assert_eq!(b[1], OK_NO_PR);
    assert!(!b.iter().any(|s| s.starts_with("  pr: ")));
    let v = f.json();
    assert_eq!(
        v["entries"][0]["pr"],
        json!({"number":80,"url":"https://github.com/o/r/pull/80"})
    );
    assert_eq!(v["entries"][0]["list"], "now");
    assert_eq!(v["entries"][0]["action"], "pr_stage");
    assert!(v["entries"][1]["pr"].is_null());
    assert_eq!(v["entries"][1]["list"], "next");
}
#[test]
fn live_merge_wait_is_listed_until_the_log_shows_the_merge() {
    let f = Fixture::merge_setup("066-live", DEC);
    let h = f.hold("901");
    assert_eq!(lines(&f.pending(false)), [f.header(), concat!("p1/901/merge_wait: running (pid 4242); ", me!(), " run waits for your merge of PR #80").into(), concat!("  next: merge PR #80 yourself once you checked it (shipcraft merge 80, or the button on its page; ", me!(), " never merges); the ", me!(), " run that waits sees the merge, ends the item and removes its worktree").into(), PR.into(), "  branches: item/901-w".into(), f.item_path("901"), f.journal_line(), f.log_line("901"), f.worktree_line("901"), "  decisions: (a), (b)".into(), f.last(1)]);
    let v = f.json();
    assert_eq!(v["count"], 1);
    let e = &v["entries"][0];
    for (key, value) in [
        ("reason", json!("merge_wait")),
        ("action", json!("merge")),
        ("command", Value::Null),
        ("phase", Value::Null),
        ("attempt", Value::Null),
        ("list", json!("now")),
        ("refusal", Value::Null),
        ("decisions", decisions()),
    ] {
        assert_eq!(e[key], value, "{key}");
    }
    f.log(
        "p1",
        "901",
        &format!("{}{me}: merged {S}\n", f.wait("901"), me = me!()),
    );
    assert_eq!(lines(&f.pending(false)), [f.header(), f.last(0)]);
    f.log("p1", "901", &f.wait("901"));
    drop(h);
    let ls = lines(&f.pending(false));
    assert_eq!(ls.last(), Some(&f.last(1)));
    let b = block(&ls, "p1/901/ok_end/green-1");
    assert_eq!(b[1], OK_PR);
    assert!(b.contains(&PR.to_owned()));
}
#[test]
fn merge_wait_needs_the_lock_and_a_log_not_older_than_the_last_row() {
    let f = Fixture::merge_setup("066-lock-age", "");
    let h = f.hold("901");
    set_modified(&f.f.join("logs/p1-901.log"), OLD);
    assert_eq!(lines(&f.pending(false)), [f.header(), f.last(0)]);
    f.log("p1", "901", &f.log2("901"));
    assert_eq!(lines(&f.pending(false)), [f.header(), f.last(0)]);
    drop(h);
    let ls = lines(&f.pending(false));
    assert_eq!(ls.last(), Some(&f.last(1)));
    let b = block(&ls, "p1/901/ok_end/green-1");
    assert_eq!(b[1], OK_PR);
    assert_eq!(refused_lines(&b), WAIT_REFUSAL.lines().collect::<Vec<_>>());
}
#[test]
fn json_gains_pr_refusal_and_decisions_under_version_1() {
    let f = Fixture::new("066-json");
    f.item(&f.p1, "901", DEC);
    f.item(&f.p1, "902", "");
    f.wt(&f.p1, "902");
    let mut rows = pair("901", "red", "refused");
    rows.extend(pair("902", "red", "ok"));
    rows.extend(pair("902", "green", "ok"));
    f.rows(&f.p1, &rows);
    f.log("p1", "901", &f.log1());
    f.log("p1", "902", &f.log2("902"));
    f.one(&["p1 901", "p1 902"]);
    let v = f.json();
    let mut visited = BTreeSet::new();
    check_schema(&v, "document", &mut visited);
    assert_eq!(
        visited,
        BTreeSet::from(["document", "entry", "command", "pr", "evidence", "decision"])
    );
    assert_eq!(v["schema"], concat!(json_name!(), "-pending"));
    assert_eq!(v["version"], 1);
    assert_eq!(v["count"], 2);
    let e = &v["entries"][0];
    assert!(e["pr"].is_null());
    assert_eq!(e["refusal"], json!(refs()));
    assert_eq!(e["decisions"], decisions());
    let e = &v["entries"][1];
    assert_eq!(e["pr"]["number"], 80);
    assert_eq!(
        e["refusal"],
        json!(WAIT_REFUSAL.lines().collect::<Vec<_>>())
    );
    assert_eq!(e["decisions"], json!([]));
}
#[test]
fn refusal_lines_drop_control_characters_only_in_the_text() {
    let f = Fixture::new("066-control");
    f.item(&f.p1, "901", "");
    f.rows(&f.p1, &pair("901", "red", "refused"));
    f.one(&["p1 901"]);
    let refusal = concat!(me!(), " refused: bad \u{1b}[31mred\u{1b}[0m");
    f.log(
        "p1",
        "901",
        &format!("{}{refusal}\nWhy: w\nNext: n\n", f.beginning("901")),
    );
    assert_eq!(
        refused_lines(&lines(&f.pending(false)))
            .first()
            .map(String::as_str),
        Some(concat!(me!(), " refused: bad [31mred[0m"))
    );
    assert_eq!(f.json()["entries"][0]["refusal"][0], refusal);
}
#[test]
fn fifo_log_is_never_opened() {
    let f = Fixture::new("066-fifo");
    f.item(&f.p1, "901", "");
    f.rows(&f.p1, &pair("901", "red", "refused"));
    f.one(&["p1 901"]);
    fs::create_dir_all(f.f.join("logs")).unwrap();
    assert!(
        Command::new("/usr/bin/mkfifo")
            .arg(f.f.join("logs/p1-901.log"))
            .status()
            .unwrap()
            .success()
    );
    for json in [false, true] {
        let mut args = vec![f.q.to_str().unwrap()];
        if json {
            args.push("--json");
        }
        let mut child = f
            .command(&args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let started = Instant::now();
        loop {
            if child.try_wait().unwrap().is_some() {
                break;
            }
            if started.elapsed() >= Duration::from_secs(10) {
                child.kill().unwrap();
                child.wait().unwrap();
                panic!("pending opened a FIFO");
            }
            thread::sleep(Duration::from_millis(50));
        }
        let out = child.wait_with_output().unwrap();
        ok(&out);
        if json {
            let v: Value = serde_json::from_slice(&out.stdout).unwrap();
            assert!(v["entries"][0]["evidence"]["log"].is_null());
            assert!(v["entries"][0]["refusal"].is_null());
        } else {
            let ls = lines(&out);
            assert!(
                !ls.iter()
                    .any(|s| s.starts_with("  log: ") || s.starts_with("  refused: "))
            );
        }
    }
}
#[test]
fn log_is_read_from_its_end_under_the_limit() {
    let f = Fixture::new("066-tail");
    f.item(&f.p1, "901", "");
    f.rows(&f.p1, &pair("901", "red", "refused"));
    f.one(&["p1 901"]);
    let beginning = format!(
        "{}{me} refused: early\nWhy: a\nNext: b\n",
        f.beginning("901"),
        me = me!()
    );
    let path = f.log(
        "p1",
        "901",
        &format!(
            "{beginning}{}",
            concat!(me!(), ": a filler line of the queue log\n").repeat(20_000)
        ),
    );
    assert!(refused_lines(&lines(&f.pending(false))).is_empty());
    let v = f.json();
    assert!(v["entries"][0]["refusal"].is_null());
    assert_eq!(v["entries"][0]["evidence"]["log"], json!(path));
    f.log(
        "p1",
        "901",
        &format!(
            "{beginning}{}",
            concat!(me!(), ": a filler line of the queue log\n").repeat(2_000)
        ),
    );
    assert_eq!(
        refused_lines(&lines(&f.pending(false))),
        [concat!(me!(), " refused: early"), "Why: a", "Next: b"]
    );
}
