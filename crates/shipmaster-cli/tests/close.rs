//! Item 134: a person closes explicit ids, with an atomic preflight and a read-only report.
include!("fixtures/me.rs");
#[path = "fixtures/run_support.rs"]
#[allow(dead_code)]
mod support;
use serde_json::{Value, json};
use shipmaster_core::Timestamp;
use std::{
    collections::BTreeMap,
    ffi::{OsStr, OsString},
    fs,
    os::unix::{ffi::OsStrExt, fs::PermissionsExt},
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    thread,
    time::{Duration, Instant},
};
use support::{Case, quote, text};
const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));
const USAGE: &str = concat!(
    me!(),
    ": usage: ",
    me!(),
    " close <file> <project> <id>... --from-report|--pr=<number>\n"
);
const L: &str = ".shipcraft/locks/66a3beb6a1da.json";
const PR: &str = "close each item alone with --pr=<number>, the pull request that merged it";
const AGAIN: &str = "fix what the Why line says, then run shipmaster close again";
const AT: &str = "2026-12-16T12:00:00.000Z";
struct Fixture {
    c: Case,
    p: PathBuf,
    q: PathBuf,
}
impl Fixture {
    fn new(name: &str, ids: &[&str]) -> Self {
        let c = Case::new(&format!("134-{name}"));
        let p = c.project.clone();
        c.init();
        c.write(".shipcraft.toml", include_str!("fixtures/shipcraft.toml"));
        for id in ids {
            c.write(
                &format!("docs/items/item-{id}-w.md"),
                &format!("# Item {id}: w\n\nArea: a\n"),
            );
        }
        c.git(&["add", "--all"]);
        c.git(&["commit", "-m", "items"]);
        for d in ["queues", "tmp"] {
            fs::create_dir(c.root.join(d)).unwrap();
        }
        let q = c.root.join("queues/q.toml");
        let now: Vec<_> = ids.iter().map(|id| format!("p1 {id}")).collect();
        fs::write(
            &q,
            format!(
                "[limits]\nwip = 4\n[projects.p1]\npath = {}\n[queue]\nnow = {}\n",
                json!(p),
                json!(now)
            ),
        )
        .unwrap();
        let f = Self { c, p, q };
        f.script("git", &format!("exec {} \"$@\"", quote(&f.c.git_program)));
        for tool in ["shipcraft", "gh", "codex", "claude"] {
            f.script(
                tool,
                &format!(
                    "printf '%s\\n' '{tool}' >> {}\nexit 97",
                    quote(&f.c.root.join("unexpected"))
                ),
            );
        }
        f.journal(&[]);
        // Warm the OS's git launcher cache inside the fixture's TMPDIR before snapshots.
        let warm =
            f.c.clean_command(&f.c.git_program, &f.p)
                .env("TMPDIR", f.c.root.join("tmp"))
                .arg("--version")
                .output()
                .unwrap();
        assert!(warm.status.success());
        f
    }
    fn script(&self, name: &str, body: &str) {
        let p = self.c.root.join("bin").join(name);
        fs::write(&p, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(p, fs::Permissions::from_mode(0o755)).unwrap();
    }
    fn path(&self) -> PathBuf {
        self.p.join(".git/orq/journal.jsonl")
    }
    fn journal(&self, rows: &[Value]) {
        fs::create_dir_all(self.path().parent().unwrap()).unwrap();
        fs::write(
            self.path(),
            rows.iter().map(|r| format!("{r}\n")).collect::<String>(),
        )
        .unwrap();
    }
    fn bytes(&self) -> Vec<u8> {
        fs::read(self.path()).unwrap()
    }
    fn rows(&self) -> Vec<Value> {
        text(&self.bytes())
            .lines()
            .map(|s| serde_json::from_str(s).unwrap())
            .collect()
    }
    fn command(&self) -> Command {
        let mut c = self
            .c
            .clean_command(Path::new(BIN), self.q.parent().unwrap());
        c.env(
            "PATH",
            format!("{}:/usr/bin:/bin", self.c.root.join("bin").display()),
        )
        .env("TMPDIR", self.c.root.join("tmp"));
        c
    }
    fn args(&self, ids: &[&str], flag: &str) -> Vec<OsString> {
        let mut v = vec!["close".into(), self.q.as_os_str().to_owned(), "p1".into()];
        v.extend(ids.iter().map(OsString::from));
        v.push(flag.into());
        v
    }
    fn run(&self, ids: &[&str], flag: &str) -> Output {
        let mut cmd = self.command();
        cmd.args(self.args(ids, flag));
        output(cmd)
    }
    fn report(&self, before: &str) {
        let mut lines = include_str!(
            "../../shipmaster-adapter-shipcraft/tests/fixtures/shipcraft-report.jsonl"
        )
        .lines();
        let meta = lines.next().unwrap();
        let mut row: Value = serde_json::from_str(lines.next().unwrap()).unwrap();
        row["state"] = json!("merged");
        self.script("shipcraft",&format!("[ \"$*\" = 'report --json' ] || exit 96\n[ \"$(pwd -P)\" = {} ] || exit 95\nprintf '%s\\n' report >> {}\n{before}\nprintf '%s\\n' '{meta}' '{}'",quote(&self.p),quote(&self.c.root.join("reports")),row));
    }
    fn no_tools(&self) {
        assert!(!self.c.root.join("reports").exists());
        assert!(!self.c.root.join("unexpected").exists());
    }
    fn item_lock(&self, id: &str) -> PathBuf {
        let p = self
            .c
            .root
            .join(format!("queues/q.toml.orq/items/p1-{id}.lock"));
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(
            &p,
            format!(
                "{}\n",
                json!({"v":1,"pid":4242,"project":"p1","id":id,"areas":"a","since":AT})
            ),
        )
        .unwrap();
        p
    }
    fn worktree(&self, id: &str) -> PathBuf {
        let w = PathBuf::from(format!("{}.orq/item-{id}", self.p.display()));
        self.c.git(&[
            "worktree",
            "add",
            "-b",
            &format!("item/{id}-w"),
            w.to_str().unwrap(),
        ]);
        w
    }
    fn refused(&self, out: Output, why: &str, next: &str) {
        refused(
            out,
            &format!("{} close closed nothing in project p1", me!()),
            why,
            next,
        );
    }
    fn unchanged_refusal(&self, ids: &[&str], why: &str, next: &str) {
        let before = snapshot(&self.c.root);
        let out = self.run(ids, "--pr=21");
        self.refused(out, why, next);
        assert_eq!(snapshot(&self.c.root), before);
        self.no_tools();
    }
}
fn output(mut cmd: Command) -> Output {
    let mut child = cmd
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let started = Instant::now();
    while child.try_wait().unwrap().is_none() {
        if started.elapsed() > Duration::from_secs(30) {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("close timed out");
        }
        thread::sleep(Duration::from_millis(10));
    }
    child.wait_with_output().unwrap()
}
fn success(out: Output, want: &str) {
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    assert_eq!(text(&out.stdout), want);
}
fn refused(out: Output, what: &str, why: &str, next: &str) {
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    assert_eq!(
        text(&out.stderr),
        format!("{} refused: {what}\nWhy: {why}\nNext: {next}\n", me!())
    );
}
fn start(id: &str, phase: &str, n: u32) -> Value {
    json!({"v":1,"kind":"start","item":id,"phase":phase,"attempt":n,"agent":"codex","model":null,"effort":null,"at":AT,"pack":"none","red_commit":null,"lock":null})
}
fn attempt(id: &str, n: u32) -> Vec<Value> {
    let mut s = start(id, "green", n);
    s["lock"] = json!(L);
    vec![
        s,
        json!({"v":1,"kind":"end","item":id,"phase":"green","attempt":n,"at":AT,"result":"ok","exit":0,"timed_out":false,"session":null,"tokens":{"input":0,"cache_read":0,"cache_write":0,"output":0,"reasoning":0},"cost_usd":null,"red_commit":null,"lock":L}),
    ]
}
fn closed(id: &str) -> Value {
    json!({"v":1,"kind":"closed","item":id,"at":AT,"by":"migration","evidence":{"source":"pr","ref":"21"}})
}
fn merged(id: &str) -> Value {
    let sha = "b".repeat(40);
    json!({"v":1,"kind":"merged","item":id,"at":AT,"pr":21,"head":sha,"merge_commit":sha,"branch":format!("item/{id}-w"),"lock":null})
}
fn close_line(id: &str, source: &str, reference: &str) -> String {
    format!(
        "{}: closed p1 {id} by migration ({source} {reference})\n",
        me!()
    )
}
fn count(closed: usize, done: usize) -> String {
    format!("{}: close: {closed} closed, {done} already done\n", me!())
}
fn already(id: &str) -> String {
    format!("{}: p1 {id} is already done; nothing written\n", me!())
}
fn assert_closures(f: &Fixture, ids: &[&str], source: &str, reference: &str) {
    let rows = f.rows();
    let got: Vec<_> = rows.iter().filter(|r| r["kind"] == "closed").collect();
    assert_eq!(got.len(), ids.len());
    let at = got[0]["at"].as_str().unwrap();
    assert!(Timestamp::parse(at).is_some());
    for (row, id) in got.iter().zip(ids) {
        assert_eq!(
            **row,
            json!({"v":1,"kind":"closed","item":id,"at":at,"by":"migration","evidence":{"source":source,"ref":reference}})
        );
    }
}
fn snapshot(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn walk(root: &Path, p: &Path, out: &mut BTreeMap<PathBuf, Vec<u8>>) {
        let m = fs::symlink_metadata(p).unwrap();
        let bytes = if m.is_symlink() {
            fs::read_link(p)
                .unwrap()
                .as_os_str()
                .as_encoded_bytes()
                .to_vec()
        } else if m.is_file() {
            fs::read(p).unwrap()
        } else {
            vec![]
        };
        out.insert(p.strip_prefix(root).unwrap().to_path_buf(), bytes);
        if m.is_dir() {
            for e in fs::read_dir(p).unwrap() {
                walk(root, &e.unwrap().path(), out);
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, root, &mut out);
    out
}
#[test]
fn closes_items_from_shipcraft_report() {
    let f = Fixture::new("report", &["901"]);
    f.report("");
    let rows: Vec<_> = attempt("901", 1)
        .into_iter()
        .chain(attempt("902", 1))
        .collect();
    f.journal(&rows);
    f.item_lock("901");
    let mut before = snapshot(&f.c.root);
    success(
        f.run(&["902", "901", "902"], "--from-report"),
        &(close_line("902", "shipcraft-report", "66a3beb6a1da")
            + &close_line("901", "shipcraft-report", "66a3beb6a1da")
            + &count(2, 0)),
    );
    assert_eq!(f.rows()[..4], rows);
    assert_closures(&f, &["902", "901"], "shipcraft-report", "66a3beb6a1da");
    let mut after = snapshot(&f.c.root);
    before.remove(Path::new("project with spaces/.git/orq/journal.jsonl"));
    after.remove(Path::new("project with spaces/.git/orq/journal.jsonl"));
    after.remove(Path::new("reports"));
    assert_eq!(before, after);
    assert_eq!(
        fs::read_to_string(f.c.root.join("reports")).unwrap(),
        "report\n"
    );
    let mut cmd = f.command();
    cmd.arg("status").arg(&f.q).arg("--json");
    let out = output(cmd);
    assert!(out.status.success(), "{out:?}");
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["entries"][0]["state"], "done");
    assert_eq!(
        v["entries"][0]["closure"]["evidence"],
        json!({"source":"shipcraft-report","ref":"66a3beb6a1da"})
    );
}
#[test]
fn closes_one_item_with_a_pull_request() {
    for position in 1..=5 {
        let f = Fixture::new(&format!("pr{position}"), &["901"]);
        let mut args = f.args(&["901", "901"], "--pr=21");
        let flag = args.pop().unwrap();
        args.insert(position, flag);
        let mut cmd = f.command();
        cmd.args(args);
        success(output(cmd), &(close_line("901", "pr", "21") + &count(1, 0)));
        assert_closures(&f, &["901"], "pr", "21");
        f.no_tools();
    }
    // Both lexical maxima are accepted, and a single-character id is valid.
    for id in ["a".to_owned(), "a".repeat(40)] {
        let f = Fixture::new("pr-boundary", &[&id]);
        success(
            f.run(&[&id], "--pr=999999999"),
            &(close_line(&id, "pr", "999999999") + &count(1, 0)),
        );
        f.no_tools();
    }
}
#[test]
fn an_item_with_no_row_needs_its_item_file_and_a_pull_request() {
    for kind in ["valid", "missing", "invalid", "duplicate"] {
        for flag in ["--pr=21", "--from-report"] {
            let f = Fixture::new(kind, &["901"]);
            f.report("");
            match kind {
                "missing" => {
                    fs::remove_file(f.p.join("docs/items/item-901-w.md")).unwrap();
                }
                "invalid" => {
                    fs::write(f.p.join("docs/items/item-901-w.md"), "not an item").unwrap();
                }
                "duplicate" => {
                    f.c.write("docs/items/item-901-other.md", "# Item 901: other\n");
                }
                _ => {}
            }
            let before = f.bytes();
            let out = f.run(&["901"], flag);
            if kind == "valid" && flag == "--pr=21" {
                success(out, &(close_line("901", "pr", "21") + &count(1, 0)));
                f.no_tools();
            } else {
                let (why, next) = if kind == "valid" {
                    (
                        "the journal holds no Shipcraft lock for the latest work of: 901",
                        PR,
                    )
                } else {
                    (
                        "no journal row and no item file shipmaster can read in docs/items for: 901",
                        "write each id as its item file does, or fix that file, then run shipmaster close again",
                    )
                };
                f.refused(out, why, next);
                assert_eq!(f.bytes(), before);
            }
        }
    }
}
#[test]
fn closing_again_writes_nothing() {
    let f = Fixture::new("repeat", &["901", "902"]);
    f.journal(&[closed("901"), closed("902")]);
    let before = f.bytes();
    success(
        f.run(&["902", "901", "902"], "--from-report"),
        &(already("902") + &already("901") + &count(0, 2)),
    );
    assert_eq!(f.bytes(), before);
    f.no_tools();
    // Already-done ids retain their place among newly closed ids.
    f.journal(&[closed("901")]);
    f.report("");
    let mut rows = vec![closed("901")];
    rows.extend(attempt("902", 1));
    f.journal(&rows);
    success(
        f.run(&["901", "902"], "--from-report"),
        &(already("901") + &close_line("902", "shipcraft-report", "66a3beb6a1da") + &count(1, 1)),
    );
    assert_eq!(f.rows().len(), 4);
}
#[test]
fn an_item_that_ran_again_can_be_closed_again() {
    for phase in ["red", "green"] {
        let f = Fixture::new(phase, &["901"]);
        let mut rows = vec![closed("901")];
        let mut a = attempt("901", 2);
        for r in &mut a {
            r["phase"] = json!(phase);
        }
        rows.extend(a);
        f.journal(&rows);
        let before = f.bytes();
        success(
            f.run(&["901"], "--pr=22"),
            &(close_line("901", "pr", "22") + &count(1, 0)),
        );
        assert!(f.bytes().starts_with(&before));
        assert_eq!(f.rows().len(), 4);
        assert_eq!(f.rows()[3]["evidence"]["ref"], "22");
        f.no_tools();
    }
}
#[test]
fn wrong_arguments_print_the_usage_line() {
    let f = Fixture::new("usage", &[]);
    fs::remove_file(&f.q).unwrap();
    f.script(
        "git",
        &format!("touch {}\nexit 97", quote(&f.c.root.join("unexpected"))),
    );
    let long = "a".repeat(41);
    let mut cases = vec![
        vec![],
        vec!["missing"],
        vec!["missing", "p1", "901"],
        vec!["missing", "p1", "901", "--from-report", "--pr=21"],
        vec!["missing", "p1", "901", "--from-report", "--from-report"],
        vec!["missing", "p1", "901", "--pr=21", "--pr=21"],
        vec!["missing", "p1", "901", "--pr", "21"],
        vec!["missing", "p1", "901", "902", "--pr=21"],
        vec!["missing", "p1", "--from-report"],
        vec!["missing", "p1", "901", "--json", "--from-report"],
    ];
    for flag in [
        "--pr=0",
        "--pr=021",
        "--pr=",
        "--pr=+21",
        "--pr=1234567890",
        "--pr=١",
    ] {
        cases.push(vec!["missing", "p1", "901", flag]);
    }
    for id in ["Bad", "_bad", "bad-id", "bad/id", "é", "", long.as_str()] {
        cases.push(vec!["missing", "p1", id, "--from-report"]);
    }
    for args in cases {
        let before = snapshot(&f.c.root);
        let mut cmd = f.command();
        cmd.arg("close").args(&args);
        let out = output(cmd);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {out:?}");
        assert!(out.stdout.is_empty());
        assert_eq!(text(&out.stderr), USAGE, "{args:?}");
        assert_eq!(snapshot(&f.c.root), before);
        f.no_tools();
    }
}
#[test]
fn inside_a_session_nothing_is_read_or_written() {
    let f = Fixture::new("session", &[]);
    fs::remove_file(&f.q).unwrap();
    for variable in ["SHIPMASTER_SESSION", "ORQ_SESSION"] {
        for value in ["", "134"] {
            let before = snapshot(&f.c.root);
            let mut cmd = f.command();
            cmd.args(f.args(&["901"], "--pr=21")).env(variable, value);
            refused(
                output(cmd),
                "shipmaster close does not run inside an agent session that shipmaster started",
                "SHIPMASTER_SESSION or ORQ_SESSION is set, and shipmaster sets both in every agent session it starts; a session never closes an item for a person",
                "run shipmaster close from your own shell, outside every agent session; if this shell is not one, run unset SHIPMASTER_SESSION ORQ_SESSION, then run shipmaster close again",
            );
            assert_eq!(snapshot(&f.c.root), before);
            f.no_tools();
        }
    }
}
#[test]
fn a_running_item_is_refused() {
    for kind in ["held", "unread", "run"] {
        let f = Fixture::new(kind, &["901"]);
        let held;
        if kind == "held" {
            held = Some(
                fs::OpenOptions::new()
                    .read(true)
                    .write(true)
                    .open(f.item_lock("901"))
                    .unwrap(),
            );
            held.as_ref().unwrap().try_lock().unwrap();
        } else if kind == "unread" {
            let path = f.item_lock("901");
            fs::remove_file(&path).unwrap();
            fs::create_dir(path).unwrap();
            held = None;
        } else {
            let w = f.worktree("901");
            let gd = PathBuf::from(f.c.git_ok(&w, &["rev-parse", "--absolute-git-dir"]));
            let path = gd.join("orq/run.lock");
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(
                &path,
                format!("{}\n", json!({"pid":4242,"item":"901","since":AT})),
            )
            .unwrap();
            held = Some(
                fs::OpenOptions::new()
                    .read(true)
                    .write(true)
                    .open(path)
                    .unwrap(),
            );
            held.as_ref().unwrap().try_lock().unwrap();
        }
        f.unchanged_refusal(
            &["901"],
            "running, or with a lock that cannot be read: 901",
            "wait until their shipmaster run ends, then run shipmaster close again",
        );
        drop(held);
    }
}
#[test]
fn a_checked_out_item_is_refused() {
    for old in [false, true] {
        let f = Fixture::new("checkout", &["901"]);
        if old {
            f.c.git(&["checkout", "-b", "item/901-w"]);
        } else {
            f.worktree("901");
        }
        f.unchanged_refusal(&["901"],"still checked out, in a worktree or in the project checkout: 901","check that checkout for unmerged work, remove it yourself, then run shipmaster close again");
    }
}
#[test]
fn a_merged_item_is_refused() {
    let f = Fixture::new("merged", &["901"]);
    f.journal(&[merged("901")]);
    f.unchanged_refusal(
        &["901"],
        "the journal already shows as merged: 901",
        "leave these ids out, then run shipmaster close again",
    );
    let mut rows = vec![merged("901")];
    rows.extend(attempt("901", 2));
    f.journal(&rows);
    success(
        f.run(&["901"], "--pr=22"),
        &(close_line("901", "pr", "22") + &count(1, 0)),
    );
    assert_eq!(f.rows().len(), 4);
    f.no_tools();
}
#[test]
fn one_bad_id_stops_every_id() {
    for ids in [["901", "902"], ["902", "901"]] {
        let f = Fixture::new("all", &["901", "902"]);
        let held = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(f.item_lock("902"))
            .unwrap();
        held.try_lock().unwrap();
        let before = snapshot(&f.c.root);
        f.refused(
            f.run(&ids, "--from-report"),
            "running, or with a lock that cannot be read: 902",
            "wait until their shipmaster run ends, then run shipmaster close again",
        );
        assert_eq!(snapshot(&f.c.root), before);
        f.no_tools();
    }
}
#[test]
fn a_project_that_cannot_be_used_is_refused() {
    let f = Fixture::new("project", &["901"]);
    let before = snapshot(&f.c.root);
    let mut cmd = f.command();
    cmd.arg("close").arg(&f.q).args(["other", "901", "--pr=21"]);
    refused(
        output(cmd),
        &format!("project other is not in queue file {}", f.q.display()),
        "shipmaster close closes items of a project the queue file names, and it names p1",
        "name one of its projects, or add other to the queue file",
    );
    assert_eq!(snapshot(&f.c.root), before);
    fs::write(f.path(), "not json\n").unwrap();
    f.unchanged_refusal(&["901"],&format!("project p1 cannot be read: the attempt journal {} has lines shipmaster cannot read: 1; once no shipmaster run is going, a person fixes or removes those lines",f.path().display()),AGAIN);
    fs::write(&f.q, "not toml = [").unwrap();
    let before = snapshot(&f.c.root);
    let mut status = f.command();
    status.arg("status").arg(&f.q);
    let expected = output(status);
    assert_eq!(expected.status.code(), Some(1));
    let out = f.run(&["901"], "--pr=21");
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stdout.is_empty());
    assert_eq!(out.stderr, expected.stderr);
    assert_eq!(snapshot(&f.c.root), before);
    f.no_tools();
}
#[test]
fn a_missing_journal_is_not_created() {
    for folder in [false, true] {
        let f = Fixture::new("missing-journal", &["901"]);
        fs::remove_file(f.path()).unwrap();
        if !folder {
            fs::remove_dir(f.path().parent().unwrap()).unwrap();
        }
        let before = snapshot(&f.c.root);
        let out = f.run(&["901"], "--pr=21");
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        assert!(out.stdout.is_empty());
        let err = text(&out.stderr);
        assert!(err.starts_with("shipmaster refused: shipmaster close could not write the journal of project p1\nWhy: "),"{err}");
        assert!(err.ends_with("\nNext: fix what the Why line says, then run shipmaster close again; items already closed stay closed\n"),"{err}");
        assert_eq!(snapshot(&f.c.root), before);
        assert!(!f.path().exists());
        assert_eq!(f.path().parent().unwrap().exists(), folder);
        f.no_tools();
    }
}
#[test]
fn an_argument_that_is_not_utf8_is_refused() {
    let f = Fixture::new("utf8", &[]);
    fs::remove_file(&f.q).unwrap();
    for (word, shown, code) in [
        (b"--pr=\xff".as_slice(), "", 2),
        (b"q\xff.toml".as_slice(), "q�.toml", 1),
        (b"p\xff1".as_slice(), "p�1", 1),
        (b"9\xff01".as_slice(), "9�01", 1),
    ] {
        let mut args: Vec<OsString> = vec![
            "close".into(),
            "q.toml".into(),
            "p1".into(),
            "901".into(),
            "--pr=21".into(),
        ];
        let pos = if code == 2 {
            4
        } else if shown.starts_with('q') {
            1
        } else if shown.starts_with('p') {
            2
        } else {
            3
        };
        args[pos] = OsStr::from_bytes(word).to_owned();
        let before = snapshot(&f.c.root);
        let mut cmd = f.command();
        cmd.args(args);
        let out = output(cmd);
        if code == 2 {
            assert_eq!(out.status.code(), Some(2), "{out:?}");
            assert_eq!(text(&out.stderr), USAGE);
            assert!(out.stdout.is_empty());
        } else {
            refused(
                out,
                &format!("argument {shown} is not UTF-8"),
                "shipmaster reads paths and item ids as UTF-8 text, and its journal, queue and slot files hold them as UTF-8",
                "give that argument in UTF-8 (rename the file or folder if its name is not), then run shipmaster again",
            );
        }
        assert_eq!(snapshot(&f.c.root), before);
        f.no_tools();
    }
}
#[test]
fn a_run_that_starts_meanwhile_stops_the_command() {
    for changed in ["901", "902"] {
        let f = Fixture::new("race", &["901", "902"]);
        let rows: Vec<_> = attempt("901", 1)
            .into_iter()
            .chain(attempt("902", 1))
            .collect();
        f.journal(&rows);
        let row = start(changed, "red", 2);
        f.report(&format!("printf '%s\\n' '{}' >> {}", row, quote(&f.path())));
        f.refused(
            f.run(&["901", "902"], "--from-report"),
            &format!("the journal got new rows while shipmaster close was checking: {changed}"),
            "run shipmaster close again; it checks every id again",
        );
        let mut want = rows;
        want.push(row);
        assert_eq!(f.rows(), want);
        assert_eq!(
            fs::read_to_string(f.c.root.join("reports")).unwrap(),
            "report\n"
        );
    }
}
/// Review of item 134: an id that was already closed is checked again before the write.
#[test]
fn a_closed_item_that_runs_again_meanwhile_stops_the_command() {
    let f = Fixture::new("closed-race", &["901", "902"]);
    let mut rows = attempt("901", 1);
    rows.push(closed("901"));
    rows.extend(attempt("902", 1));
    f.journal(&rows);
    let row = start("901", "red", 2);
    f.report(&format!("printf '%s\\n' '{}' >> {}", row, quote(&f.path())));
    f.refused(
        f.run(&["901", "902"], "--from-report"),
        "the journal got new rows while shipmaster close was checking: 901",
        "run shipmaster close again; it checks every id again",
    );
    rows.push(row);
    assert_eq!(f.rows(), rows);
}
/// Review of item 134: the item's branch counts wherever git has it checked out.
#[test]
fn an_item_branch_in_a_worktree_elsewhere_is_refused() {
    let f = Fixture::new("custom-worktree", &["901"]);
    let elsewhere = f.c.root.join("elsewhere");
    f.c.git(&[
        "worktree",
        "add",
        "-b",
        "item/901-other-name",
        elsewhere.to_str().unwrap(),
    ]);
    f.unchanged_refusal(
        &["901"],
        "still checked out, in a worktree or in the project checkout: 901",
        "check that checkout for unmerged work, remove it yourself, then run shipmaster close again",
    );
}
