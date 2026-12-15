//! Item 082: JSON refusals, usage and answer contracts.
include!("fixtures/me.rs");

#[path = "fixtures/run_support.rs"]
#[allow(dead_code)]
mod support;
use serde_json::{Value, json};
use shipmaster_adapter_item_files::QueueFile;
use shipmaster_core::{QueueSource, Timestamp};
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
fn success(out: &Output, id: &str, choice: &str) {
    ok(out);
    let tail = if choice == "retry" {
        concat!(
            me!(),
            " queue starts it once, within its limits and areas, and ",
            me!(),
            " status names the answer"
        )
    } else {
        concat!(
            me!(),
            " pending lists it as held until a new journal row gives it a new id"
        )
    };
    assert_eq!(
        text(&out.stdout),
        format!("{me}: answered {id} with {choice}; {tail}\n", me = me!())
    );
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
fn mixed(name: &str) -> Fixture {
    let f = Fixture::refused(name);
    for id in ["902", "905"] {
        f.item(&f.p1, id);
        f.wt(&f.p1, id);
    }
    let mut rows = pair("901", "red", "refused");
    rows.extend(pair("902", "green", "wrong_test"));
    rows.extend(pair("905", "red", "ok"));
    rows.extend(pair("905", "green", "ok"));
    f.rows(&f.p1, &rows);
    f.item(&f.p1, "903");
    f.c.git_ok(&f.p1, &["branch", "item/903-w"]);
    f.item(&f.p1, "904");
    f.one(&["p1 901", "p1 902", "p1 903", "p1 904", "p1 905"]);
    f
}
fn saved(f: &Fixture) -> Value {
    let bytes = fs::read_to_string(f.f.join("answers.jsonl")).unwrap();
    assert!(bytes.ends_with('\n'));
    assert_eq!(bytes.lines().count(), 1);
    let mut v: Value = serde_json::from_str(bytes.trim_end()).unwrap();
    assert_eq!(v.as_object_mut().unwrap().remove("v"), Some(json!(1)));
    v
}
#[test]
fn answer_json_prints_the_answer_document_and_writes_the_same_line() {
    for choice in ["retry", "hold"] {
        let f = Fixture::refused(&format!("document-{choice}"));
        let file = f.json()["file"].clone();
        let out = if choice == "retry" {
            f.command(&["answer", f.q.to_str().unwrap(), ID, choice, "--json"])
                .output()
                .unwrap()
        } else {
            f.command(&[
                "answer",
                "--json",
                f.q.to_str().unwrap(),
                ID,
                choice,
                "--json",
            ])
            .output()
            .unwrap()
        };
        let v = document(&out, 0);
        assert_eq!(v.as_object().unwrap().len(), 5);
        assert_eq!(v["schema"], concat!(json_name!(), "-answer"));
        assert_eq!(v["version"], 1);
        assert_eq!(v["file"], file);
        assert_eq!(v["answer"], saved(&f));
        assert_eq!(v["answer"].as_object().unwrap().len(), 4);
        assert_eq!(v["answer"]["id"], ID);
        assert_eq!(v["answer"]["choice"], choice);
        assert_eq!(v["answer"]["at_row"], T1);
        Timestamp::parse(v["answer"]["at"].as_str().unwrap()).unwrap();
        let tail = if choice == "retry" {
            concat!(
                me!(),
                " queue starts it once, within its limits and areas, and ",
                me!(),
                " status names the answer"
            )
        } else {
            concat!(
                me!(),
                " pending lists it as held until a new journal row gives it a new id"
            )
        };
        assert_eq!(
            v["text"],
            format!("{me}: answered {ID} with {choice}; {tail}", me = me!())
        );
        if choice == "retry" {
            let status: Value = serde_json::from_slice(&f.view("status", true).stdout).unwrap();
            assert_eq!(status["entries"][0]["answer"], "retry");
            assert!(f.json()["entries"].as_array().unwrap().is_empty());
        } else {
            let pending = f.json();
            assert_eq!(pending["entries"][0]["answer"], v["answer"]);
            assert_eq!(pending["entries"][0]["held"], true);
            let plain = Fixture::refused("plain-hold");
            success(&plain.answer(ID, "hold"), ID, "hold");
            let mut a = saved(&plain);
            let mut b = saved(&f);
            a.as_object_mut().unwrap().remove("at");
            b.as_object_mut().unwrap().remove("at");
            assert_eq!(a, b);
        }
    }
    // A wait without a journal row uses null, not an absent or empty at_row.
    let f = Fixture::new("null-row");
    f.item(&f.p1, "905");
    f.wt(&f.p1, "905");
    f.one(&["p1 905"]);
    let v = document(
        &f.command(&[
            "answer",
            "--json",
            f.q.to_str().unwrap(),
            "p1/905/no_rows",
            "hold",
        ])
        .output()
        .unwrap(),
        0,
    );
    assert_eq!(v["answer"]["at_row"], Value::Null);
    assert_eq!(v["answer"], saved(&f));
}
#[test]
fn answer_json_refusals_print_the_error_document() {
    let f = mixed("answer-errors");
    let q = f.q.to_str().unwrap();
    let session = f
        .command(&["answer", q, ID, "retry"])
        .env("ORQ_SESSION", "053")
        .output()
        .unwrap();
    let r = text_refusal(&session);
    error(
        &f.command(&["answer", q, ID, "retry", "--json"])
            .env("ORQ_SESSION", "053")
            .output()
            .unwrap(),
        "answer",
        "answer_in_agent_session",
        &r,
        json!({}),
    );
    assert!(!f.f.join("answers.jsonl").exists());
    for (id, choice, code, args) in [
        (
            "p1/904/no_rows",
            "retry",
            "answer_id_unknown",
            json!({"id":"p1/904/no_rows","file":f.q}),
        ),
        (
            "p1/903/branch_exists",
            "hold",
            "answer_choice_not_taken",
            json!({"id":"p1/903/branch_exists","choice":"hold","action":"clean_branch","file":f.q}),
        ),
        (
            "p1/904/no_rows\nmissing",
            "retry",
            "answer_id_unknown",
            json!({"id":"p1/904/no_rows missing","file":f.q}),
        ),
    ] {
        let r = text_refusal(&f.answer(id, choice));
        error(
            &f.command(&["answer", q, id, choice, "--json"])
                .output()
                .unwrap(),
            "answer",
            code,
            &r,
            args,
        );
        assert!(!f.f.join("answers.jsonl").exists());
    }
    let missing = f.q.with_file_name("none.toml");
    let r = QueueFile::new()
        .read(&missing)
        .unwrap_err()
        .refusal()
        .clone();
    error(
        &f.command(&["answer", missing.to_str().unwrap(), ID, "retry", "--json"])
            .output()
            .unwrap(),
        "answer",
        "queue_file_missing",
        &r,
        json!({"file":missing}),
    );
    fs::create_dir_all(f.f.join("answers.jsonl")).unwrap();
    let r = text_refusal(&f.answer(ID, "retry"));
    assert!(r.text().contains(&format!(
        "Why: answers failed: {} is not a regular file",
        f.f.join("answers.jsonl").display()
    )));
    error(
        &f.command(&["answer", q, ID, "retry", "--json"])
            .output()
            .unwrap(),
        "answer",
        "answers_unusable",
        &r,
        json!({"file":f.q}),
    );
    assert_eq!(fs::read_dir(f.f.join("answers.jsonl")).unwrap().count(), 0);
}
#[test]
fn pending_entries_list_the_answers_orq_answer_takes() {
    let f = mixed("choices");
    let pending = f.json();
    let entries = pending["entries"].as_array().unwrap();
    for (id, action, choices) in [
        (ID, "rerun", json!(["retry", "hold"])),
        (
            "p1/905/ok_end/green-1",
            "pr_stage",
            json!(["retry", "hold"]),
        ),
        ("p1/902/wrong_test/green-1", "judge_test", json!(["hold"])),
        ("p1/903/branch_exists", "clean_branch", json!([])),
    ] {
        let e = entries.iter().find(|e| e["id"] == id).unwrap();
        assert_eq!(e["action"], action);
        assert_eq!(e.get("answers"), Some(&choices));
        for choice in ["retry", "hold"] {
            if !choices.as_array().unwrap().contains(&json!(choice)) {
                let r = text_refusal(&f.answer(id, choice));
                error(
                    &f.command(&["answer", f.q.to_str().unwrap(), id, choice, "--json"])
                        .output()
                        .unwrap(),
                    "answer",
                    "answer_choice_not_taken",
                    &r,
                    json!({"id":id,"choice":choice,"action":action,"file":f.q}),
                );
                assert!(!f.f.join("answers.jsonl").exists());
            }
        }
    }
    for e in entries {
        assert!(
            e["answers"]
                .as_array()
                .unwrap()
                .iter()
                .all(Value::is_string)
        );
    }
    // Every advertised choice succeeds on a fresh view, including hold on judge_test.
    for (id, choices) in [
        (ID, vec!["retry", "hold"]),
        ("p1/905/ok_end/green-1", vec!["retry", "hold"]),
        ("p1/902/wrong_test/green-1", vec!["hold"]),
    ] {
        for choice in choices {
            let fresh = mixed(&format!("accepted-{id}-{choice}"));
            document(
                &fresh
                    .command(&["answer", fresh.q.to_str().unwrap(), id, choice, "--json"])
                    .output()
                    .unwrap(),
                0,
            );
            if choice == "hold" {
                let p = fresh.json();
                let held = p["entries"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|e| e["id"] == id)
                    .unwrap();
                assert_eq!(held["held"], true);
                assert_eq!(
                    held["answers"],
                    entries.iter().find(|e| e["id"] == id).unwrap()["answers"]
                );
            }
        }
    }
}
