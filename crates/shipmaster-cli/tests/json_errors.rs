//! Item 082: JSON refusals, usage and answer contracts.
include!("fixtures/me.rs");

#[path = "fixtures/run_support.rs"]
#[allow(dead_code)]
mod support;
use serde_json::{Value, json};
use shipmaster_adapter_item_files::QueueFile;
use shipmaster_core::QueueSource;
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
    out.retain(|s| s.path != root.join("git-calls") && s.path != root.join("gh-calls"));
    out.sort_by(|a, b| a.path.cmp(&b.path));
    out
}
struct Fixture {
    c: Case,
    p1: PathBuf,
    q: PathBuf,
}
impl Fixture {
    fn new(name: &str) -> Self {
        let c = Case::new(&format!("item082-{name}"));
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
        Self { c, p1, q }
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
const USAGE: &str = concat!(
    me!(),
    ": usage: ",
    me!(),
    " answer <file> <id> <choice> [--note] [--json]\n"
);
fn rejected(out: &Output, code: i32, want: &str) {
    assert_eq!(out.status.code(), Some(code), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    assert_eq!(text(&out.stderr), want);
}

fn document(out: &Output, code: i32) -> Value {
    assert_eq!(out.status.code(), Some(code), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    assert!(out.stdout.ends_with(b"\n"), "{out:?}");
    assert!(!out.stdout.ends_with(b"\n\n"), "{out:?}");
    serde_json::from_slice(&out.stdout).expect("exactly one JSON document")
}
fn error_document(command: &str, code: &str, r: &shipmaster_core::Refusal, args: Value) -> Value {
    let lines: Vec<_> = r.text().split('\n').collect();
    let why = r
        .text()
        .lines()
        .find_map(|l| l.strip_prefix("Why: "))
        .unwrap();
    let next = r
        .text()
        .lines()
        .skip_while(|l| !l.starts_with("Why: "))
        .skip(1)
        .find_map(|l| l.strip_prefix("Next: "))
        .unwrap();
    json!({"schema":concat!(json_name!(), "-error"),"version":1,"command":command,"code":code,"by":if r.by() == me!() { json_name!() } else { r.by() },"what":r.what(),"why":why,"next":next,"text":r.text(),"lines":lines,"args":args})
}
fn error(out: &Output, command: &str, code: &str, r: &shipmaster_core::Refusal, args: Value) {
    let v = document(out, 1);
    assert_eq!(v, error_document(command, code, r, args));
    for value in v["args"].as_object().unwrap().values() {
        assert!(r.text().contains(value.as_str().unwrap()));
    }
}
fn text_refusal(out: &Output) -> shipmaster_core::Refusal {
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stdout.is_empty());
    shipmaster_core::Refusal::verbatim(text(&out.stderr)).unwrap()
}

#[test]
fn status_and_pending_json_print_the_error_document_on_stdout() {
    let f = Fixture::new("reader-errors");
    f.one(&[]);
    let missing = f.q.with_file_name("none.toml");
    let folder = f.q.with_file_name("dir.toml");
    fs::create_dir(&folder).unwrap();
    fs::write(&f.q, "[limits]\nsessions = 3\n").unwrap();
    for command in ["status", "pending"] {
        for (path, code) in [
            (&missing, "queue_file_missing"),
            (&folder, "queue_file_unreadable"),
            (&f.q, "queue_file_invalid"),
        ] {
            let r = QueueFile::new().read(path).unwrap_err().refusal().clone();
            let before = snap(&f.c.root);
            for args in [
                vec![command, "--json", path.to_str().unwrap()],
                vec![command, path.to_str().unwrap(), "--json", "--json"],
            ] {
                let out = f.command(&args).output().unwrap();
                error(
                    &out,
                    command,
                    code,
                    &r,
                    json!({"file":path.display().to_string()}),
                );
            }
            let out = f
                .command(&[command, path.to_str().unwrap()])
                .output()
                .unwrap();
            assert_eq!(text_refusal(&out).text(), r.text());
            assert_eq!(snap(&f.c.root), before);
        }
    }
}
#[test]
fn report_json_prints_the_error_document_on_stdout() {
    let f = Fixture::new("report-errors");
    let journal = f.p1.join(".git/orq/journal.jsonl");
    let r = shipmaster_core::Refusal::new(
        me!(),
        &format!("no attempt journal at {}", journal.display()),
        concat!(
            me!(),
            " run writes the journal when it starts an item in this repository, and no ",
            me!(),
            " run has started one here"
        ),
        &format!(
            "start an item with {me} run, then run {me} report {} again",
            f.p1.display(),
            me = me!()
        ),
    );
    let before = snap(&f.c.root);
    error(
        &f.command(&["report", f.p1.to_str().unwrap(), "--json"])
            .output()
            .unwrap(),
        "report",
        "journal_missing",
        &r,
        json!({"journal":journal}),
    );
    assert_eq!(snap(&f.c.root), before);
    assert!(!journal.parent().unwrap().exists());
    let mut rows = pair("901", "red", "ok");
    rows.extend(pair("902", "green", "ok"));
    f.rows(&f.p1, &rows);
    let r = shipmaster_core::Refusal::new(
        me!(),
        &format!("no attempt of item 17 in {}", journal.display()),
        "the journal holds attempts of items 901, 902",
        concat!(
            "give an item id as the journal writes it, or start that item with ",
            me!(),
            " run"
        ),
    );
    let before = snap(&f.c.root);
    error(
        &f.command(&["report", f.p1.to_str().unwrap(), "17", "--json"])
            .output()
            .unwrap(),
        "report",
        "report_item_unknown",
        &r,
        json!({"item":"17","journal":journal}),
    );
    assert_eq!(snap(&f.c.root), before);
    let folder = f.c.root.join("empty");
    fs::create_dir(&folder).unwrap();
    let r = text_refusal(
        &f.command(&["report", folder.to_str().unwrap()])
            .output()
            .unwrap(),
    );
    assert_eq!(r.what(), "git rev-parse failed");
    let before = snap(&f.c.root);
    error(
        &f.command(&["report", folder.to_str().unwrap(), "--json"])
            .output()
            .unwrap(),
        "report",
        "git_failed",
        &r,
        json!({}),
    );
    assert_eq!(snap(&f.c.root), before);
    assert!(!folder.join(".orq").exists());
}
#[test]
fn a_non_utf8_argument_under_json_prints_the_error_document() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let f = Fixture::new("utf8");
    for (command, args, shown) in [
        (
            "status",
            vec![b"q\xff.toml".as_slice(), b"--json"],
            "q�.toml",
        ),
        (
            "pending",
            vec![b"--json".as_slice(), b"q\xff.toml"],
            "q�.toml",
        ),
        ("report", vec![b"proj\xff".as_slice(), b"--json"], "proj�"),
        (
            "answer",
            vec![b"q\xff.toml".as_slice(), b"p1/901", b"retry", b"--json"],
            "q�.toml",
        ),
    ] {
        let r = shipmaster_core::Refusal::new(
            me!(),
            &format!("argument {shown} is not UTF-8"),
            concat!(
                me!(),
                " reads paths and item ids as UTF-8 text, and its journal, queue and slot files hold them as UTF-8"
            ),
            concat!(
                "give that argument in UTF-8 (rename the file or folder if its name is not), then run ",
                me!(),
                " again"
            ),
        );
        let before = snap(&f.c.root);
        let out = f
            .command(&[command])
            .args(args.iter().map(|a| OsStr::from_bytes(a)))
            .output()
            .unwrap();
        error(
            &out,
            command,
            "argument_not_utf8",
            &r,
            json!({"argument":shown}),
        );
        assert_eq!(snap(&f.c.root), before);
    }
    let out = f
        .command(&["status"])
        .arg(OsStr::from_bytes(b"q\xff.toml"))
        .output()
        .unwrap();
    let r = text_refusal(&out);
    assert_eq!(r.what(), "argument q�.toml is not UTF-8");
}
#[test]
fn the_error_document_to_a_closed_stdout_keeps_its_exit_code() {
    use std::process::Stdio;
    let f = Fixture::new("closed");
    for (args, code) in [
        (vec!["status", "none.toml", "--json"], 1),
        (vec!["pending", "none.toml", "--json"], 1),
        (vec!["report", f.c.root.to_str().unwrap(), "--json"], 1),
        (vec!["status", "--json"], 2),
    ] {
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        let before = snap(&f.c.root);
        let out = f
            .command(&args)
            .stdout(Stdio::from(writer))
            .stderr(Stdio::piped())
            .spawn()
            .unwrap()
            .wait_with_output()
            .unwrap();
        assert_eq!(out.status.code(), Some(code), "{out:?}");
        assert!(out.stderr.is_empty(), "{out:?}");
        assert_eq!(snap(&f.c.root), before);
    }
}
#[test]
fn usage_under_json_prints_the_usage_document() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let f = Fixture::new("usage");
    let q = f.q.to_str().unwrap();
    let before = snap(&f.c.root);
    for args in [
        vec!["status", "--json", "--x", q],
        vec!["pending", q, "--json", "-j"],
        vec!["report", "--json"],
        vec!["answer", q, "p1/901", "--json"],
        vec!["answer", "--json", q, "p1/901", "retry", "extra"],
        vec!["answer", q, "p1/901", "maybe", "--json"],
        vec!["answer", q, "-x", "retry", "--json"],
    ] {
        let usage = match args[0] {
            "status" => concat!(me!(), " status <file> [--json]"),
            "pending" => concat!(me!(), " pending <file> [--json]"),
            "report" => concat!(me!(), " report <project> [<item>] [--json]"),
            _ => concat!(me!(), " answer <file> <id> <choice> [--note] [--json]"),
        };
        let line = format!("{me}: usage: {usage}", me = me!());
        let want = json!({"schema":concat!(json_name!(), "-error"),"version":1,"command":args[0],"code":"usage","by":json_name!(),"what":usage,"why":"","next":"","text":line,"lines":[line],"args":{}});
        assert_eq!(document(&f.command(&args).output().unwrap(), 2), want);
    }
    let out = f
        .command(&["status"])
        .arg(OsStr::from_bytes(b"--x\xff"))
        .args(["--json", q])
        .output()
        .unwrap();
    let line = concat!(me!(), ": usage: ", me!(), " status <file> [--json]");
    assert_eq!(
        document(&out, 2),
        json!({"schema":concat!(json_name!(), "-error"),"version":1,"command":"status","code":"usage","by":json_name!(),"what":concat!(me!(), " status <file> [--json]"),"why":"","next":"","text":line,"lines":[line],"args":{}})
    );
    let out = f
        .command(&["status"])
        .arg(OsStr::from_bytes(b"--js\xffon"))
        .arg(q)
        .output()
        .unwrap();
    rejected(&out, 2, &format!("{line}\n"));
    rejected(
        &f.command(&["frobnicate", "--json"]).output().unwrap(),
        2,
        concat!(
            me!(),
            ": usage: ",
            me!(),
            " run <project> <item> [--dry-run] | ",
            me!(),
            " --version\n"
        ),
    );
    rejected(
        &f.command(&["answer", q, "p1/901", "maybe"])
            .output()
            .unwrap(),
        2,
        USAGE,
    );
    assert_eq!(snap(&f.c.root), before);
}
