//! Item 069: the answer command and its readers.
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
fn lines(out: &Output) -> Vec<String> {
    text(&out.stdout)
        .strip_suffix('\n')
        .expect("final newline")
        .split('\n')
        .map(str::to_owned)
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
    f: PathBuf,
}
impl Fixture {
    fn new(name: &str) -> Self {
        let c = Case::new(&format!("069-{name}"));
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
}
const T2: &str = "2026-01-05T10:10:00.000Z";
const A: &str = "2026-01-05T11:00:00.000Z";
const A1: &str = "2026-01-05T11:01:00.000Z";
const ID: &str = "p1/901/refused/red-1";
const USAGE: &str = concat!(
    me!(),
    ": usage: ",
    me!(),
    " answer <file> <id> <choice> [--note] [--json]\n"
);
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
    fn status_line(&self, id: &str) -> String {
        lines(&self.view("status", false))
            .into_iter()
            .find(|s| s.starts_with(&format!("now p1 {id}: ")))
            .unwrap()
    }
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
    fn lock_since(&self, id: &str, since: &str) {
        fs::create_dir_all(self.f.join("items")).unwrap();
        fs::write(
            self.f.join(format!("items/p1-{id}.lock")),
            format!(
                "{}\n",
                json!({"v":1,"pid":4242,"project":"p1","id":id,"areas":"*","since":since})
            ),
        )
        .unwrap();
    }
    fn held_last(&self, n: usize) -> String {
        format!(
            "pending: 0 waiting for a person, {n} held by an answer; {me} status {} shows the rest",
            self.q.display(),
            me = me!()
        )
    }
    fn full_wait(&self, id: &str) {
        let b = block(&lines(&self.pending(false)), id);
        assert!(b.len() > 1, "{b:?}");
        assert!(b.iter().any(|s| s.starts_with("  run: ")), "{b:?}");
    }
    fn unknown(&self, id: &str) -> String {
        let q = self.q.display();
        refusal(
            &format!("{id} is not a wait {me} pending lists for {q}", me = me!()),
            &format!(
                "{me} pending {q} lists no entry with this id now; an entry leaves the list when its wait ends, and a new journal row gives it a new id",
                me = me!()
            ),
            &format!("run {me} pending {q} and answer an id it lists", me = me!()),
        )
    }
}
fn refusal(what: &str, why: &str, next: &str) -> String {
    format!(
        "{me} refused: {what}\nWhy: {why}\nNext: {next}\n",
        me = me!()
    )
}
fn rejected(out: &Output, code: i32, want: &str) {
    assert_eq!(out.status.code(), Some(code), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    assert_eq!(text(&out.stderr), want);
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
#[test]
fn usage_errors_read_and_write_nothing() {
    let f = Fixture::refused("usage");
    let q = f.q.to_str().unwrap();
    for args in [
        vec!["answer"],
        vec!["answer", q],
        vec!["answer", q, ID],
        vec!["answer", q, ID, "retry", "extra"],
        vec!["answer", q, "-x", "retry"],
        vec!["answer", q, ID, "--json"],
        vec!["answer", q, ID, "maybe"],
        vec!["answer", q, ID, "Retry"],
    ] {
        let out = f.command(&args).output().unwrap();
        if args.contains(&"--json") {
            assert_eq!(out.status.code(), Some(2));
            assert!(out.stderr.is_empty(), "{out:?}");
            let v: Value = serde_json::from_slice(&out.stdout).unwrap();
            assert_eq!(v["schema"], concat!(json_name!(), "-error"));
            assert_eq!(v["command"], "answer");
            assert_eq!(v["code"], "usage");
            assert_eq!(v["text"], USAGE.trim_end_matches('\n'));
        } else {
            rejected(&out, 2, USAGE);
        }
        assert!(!f.f.exists());
    }
    rejected(
        &f.command(&[]).output().unwrap(),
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
    for name in ["git-calls", "gh-calls"] {
        assert!(fs::read(f.c.root.join(name)).unwrap().is_empty());
    }
}
#[test]
fn inside_a_session_nothing_is_read_or_written() {
    let f = Fixture::refused("session");
    let want = refusal(
        concat!(
            me!(),
            " answer does not run inside an agent session that ",
            me!(),
            " started"
        ),
        concat!(
            "SHIPMASTER_SESSION or ORQ_SESSION is set, and ",
            me!(),
            " sets both in every agent session it starts; a session never answers for a person"
        ),
        concat!(
            "answer from your own shell, outside every agent session; if this shell is not one, run unset SHIPMASTER_SESSION ORQ_SESSION, then run ",
            me!(),
            " answer again"
        ),
    );
    for file in [&f.q, &f.q.parent().unwrap().join("none.toml")] {
        rejected(
            &f.command(&["answer", file.to_str().unwrap(), ID, "retry"])
                .env("ORQ_SESSION", "053")
                .output()
                .unwrap(),
            1,
            &want,
        );
        assert!(!f.f.exists());
    }
    for name in ["git-calls", "gh-calls"] {
        assert!(fs::read(f.c.root.join(name)).unwrap().is_empty());
    }
}
#[test]
fn retry_lets_the_queue_resume_the_item_and_status_names_it() {
    let f = Fixture::refused("retry");
    let j = f.json();
    assert_eq!(j["entries"].as_array().unwrap().len(), 1);
    assert_eq!(j["entries"][0]["id"], ID);
    assert_eq!(j["entries"][0].get("answer"), Some(&Value::Null));
    assert_eq!(j["entries"][0]["held"], false);
    assert_eq!(j["held"], 0);
    let clock = || {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64
    };
    let before = clock() / 1000 * 1000;
    success(&f.answer(ID, "retry"), ID, "retry");
    let after = clock();
    let bytes = fs::read_to_string(f.f.join("answers.jsonl")).unwrap();
    assert!(bytes.ends_with('\n'));
    assert_eq!(bytes.lines().count(), 1);
    let v: Value = serde_json::from_str(bytes.trim_end()).unwrap();
    assert_eq!(v.as_object().unwrap().len(), 5);
    assert_eq!(v["v"], 1);
    assert_eq!(v["id"], ID);
    assert_eq!(v["at_row"], T1);
    assert_eq!(v["choice"], "retry");
    let at = Timestamp::parse(v["at"].as_str().unwrap())
        .unwrap()
        .unix_millis();
    assert!((before..=after).contains(&at));
    assert!(
        f.status_line("901")
            .starts_with("now p1 901: can start (resume); answered retry; ")
    );
    let j: Value = serde_json::from_slice(&f.view("status", true).stdout).unwrap();
    let e = &j["entries"][0];
    assert_eq!(e["state"], "can_start");
    assert_eq!(e["start"], "resume");
    assert_eq!(e["answer"], "retry");
    assert!(!e["text"].as_str().unwrap().contains("answered"));
    assert_eq!(lines(&f.pending(false)), [f.header(), f.last(0)]);
    f.item(&f.p1, "905");
    f.wt(&f.p1, "905");
    f.one(&["p1 905"]);
    success(
        &f.answer("p1/905/no_rows", "retry"),
        "p1/905/no_rows",
        "retry",
    );
    let bytes = fs::read_to_string(f.f.join("answers.jsonl")).unwrap();
    assert_eq!(bytes.lines().count(), 2);
    let v: Value = serde_json::from_str(bytes.lines().nth(1).unwrap()).unwrap();
    assert_eq!(v["id"], "p1/905/no_rows");
    assert_eq!(v["at_row"], Value::Null);
    assert!(
        f.status_line("905")
            .starts_with("now p1 905: can start (resume); answered retry")
    );
}
#[test]
fn hold_folds_the_wait_until_a_new_row() {
    let f = Fixture::new("hold");
    for i in ["901", "902"] {
        f.item(&f.p1, i);
        f.wt(&f.p1, i);
    }
    let mut rows = pair("901", "red", "ok");
    rows.extend(pair("901", "green", "ok"));
    rows.extend(pair("902", "green", "wrong_test"));
    f.rows(&f.p1, &rows);
    f.one(&["p1 901", "p1 902"]);
    let i1 = "p1/901/ok_end/green-1";
    let i2 = "p1/902/wrong_test/green-1";
    for id in [i1, i2] {
        success(&f.answer(id, "hold"), id, "hold");
    }
    let l1 = format!("{i1}: waits for a person: green ended ok; answered hold");
    let l2 = format!("{i2}: waits for a person: green ended wrong_test; answered hold");
    assert_eq!(
        lines(&f.pending(false)),
        [f.header(), l1, l2.clone(), f.held_last(2)]
    );
    let j = f.json();
    assert_eq!(j["count"], 2);
    assert_eq!(j["held"], 2);
    for e in j["entries"].as_array().unwrap() {
        assert_eq!(e["held"], true);
        assert_eq!(e["answer"]["choice"], "hold");
        assert_eq!(e["answer"]["at_row"], T1);
    }
    assert!(
        f.status_line("901")
            .starts_with("now p1 901: waits for a person: green ended ok; answered hold; ")
    );
    success(&f.answer(i1, "retry"), i1, "retry");
    assert!(
        f.status_line("901")
            .starts_with("now p1 901: can start (resume); answered retry; ")
    );
    assert_eq!(lines(&f.pending(false)), [f.header(), l2, f.held_last(1)]);
    rows.extend([
        start("902", "green", 2, T2),
        end("902", "green", 2, T2, "refused"),
    ]);
    f.rows(&f.p1, &rows);
    let ls = lines(&f.pending(false));
    assert!(!ls.iter().any(|s| s.contains("answered")));
    let b = block(&ls, "p1/902/refused/green-2");
    assert_eq!(
        b[0],
        "p1/902/refused/green-2: waits for a person: green ended refused"
    );
    assert!(b.iter().any(|s| s.starts_with("  run: ")));
    assert_eq!(ls.last(), Some(&f.last(1)));
    rejected(&f.answer(i2, "retry"), 1, &f.unknown(i2));
}
#[test]
fn answers_that_do_not_fit_are_refused_and_write_nothing() {
    let f = Fixture::refused("refusals");
    f.item(&f.p1, "902");
    f.wt(&f.p1, "902");
    let mut rows = pair("901", "red", "refused");
    rows.extend(pair("902", "green", "wrong_test"));
    f.rows(&f.p1, &rows);
    f.item(&f.p1, "903");
    f.c.git_ok(&f.p1, &["branch", "item/903-w"]);
    f.item(&f.p1, "904");
    f.one(&["p1 901", "p1 902", "p1 903", "p1 904"]);
    for (id, choice, action) in [
        ("p1/902/wrong_test/green-1", "retry", "judge_test"),
        ("p1/903/branch_exists", "hold", "clean_branch"),
    ] {
        let want = refusal(
            &format!("{id} takes no answer {choice}"),
            &format!(
                "its action is {action}; retry answers only a rerun or pr_stage entry, and hold only a rerun, pr_stage or judge_test entry"
            ),
            &format!(
                "do what its next line in {me} pending {} says",
                f.q.display(),
                me = me!()
            ),
        );
        rejected(&f.answer(id, choice), 1, &want);
    }
    for id in ["p1/904/no_rows", "p1/901/refused/red-2", "p1/901/refused"] {
        rejected(&f.answer(id, "retry"), 1, &f.unknown(id));
    }
    let absent = f.q.parent().unwrap().join("none.toml");
    let want = format!(
        "{}\n",
        QueueFile::new().read(&absent).unwrap_err().refusal()
    );
    rejected(
        &f.command(&["answer", absent.to_str().unwrap(), ID, "retry"])
            .output()
            .unwrap(),
        1,
        &want,
    );
    assert!(!f.f.join("answers.jsonl").exists());
}
#[test]
fn the_answers_file_is_locked_linked_or_unreadable() {
    use std::{fs::OpenOptions, os::unix::fs::symlink};
    let f = Fixture::refused("store");
    fs::create_dir(&f.f).unwrap();
    let p = f.f.join("answers.jsonl");
    fs::write(&p, "").unwrap();
    let check = |why: String| {
        let q = f.q.display();
        let want = refusal(
            &format!("{me} answer cannot use the answers of {q}", me = me!()),
            &format!("answers failed: {why}"),
            &format!(
                "fix what the Why line says ({me} keeps the answers of {q} in {}), then run {me} answer again",
                p.display(),
                me = me!()
            ),
        );
        rejected(&f.answer(ID, "retry"), 1, &want);
    };
    let file = OpenOptions::new().read(true).write(true).open(&p).unwrap();
    file.try_lock().unwrap();
    check(format!(
        "{} is locked by another {me} answer",
        p.display(),
        me = me!()
    ));
    assert!(fs::read(&p).unwrap().is_empty());
    drop(file);
    fs::remove_dir_all(&f.f).unwrap();
    let elsewhere = f.c.root.join("elsewhere");
    fs::create_dir(&elsewhere).unwrap();
    symlink(&elsewhere, &f.f).unwrap();
    check(format!("{} is a symlink", f.f.display()));
    assert_eq!(fs::read_dir(elsewhere).unwrap().count(), 0);
    fs::remove_file(&f.f).unwrap();
    fs::create_dir(&f.f).unwrap();
    fs::create_dir(&p).unwrap();
    check(format!("{} is not a regular file", p.display()));
    let s = f.status_line("901");
    assert!(s.starts_with("now p1 901: waits for a person: red ended refused; "));
    assert!(!s.contains("answered"));
    f.full_wait(ID);
}
#[test]
fn a_retry_is_spent_once_a_run_takes_the_item_lock() {
    let f = Fixture::refused("spent");
    f.ans(&[(ID, Some(T1), "retry", A)]);
    assert!(
        f.status_line("901")
            .starts_with("now p1 901: can start (resume); answered retry; ")
    );
    f.lock_since("901", A);
    let s = f.status_line("901");
    assert!(s.starts_with("now p1 901: waits for a person: red ended refused; "));
    assert!(!s.contains("answered"));
    f.full_wait(ID);
    let j = f.json();
    assert_eq!(j["entries"][0].get("answer"), Some(&Value::Null));
    assert_eq!(j["entries"][0]["held"], false);
    f.lock_since("901", "2026-01-05T10:59:59.999Z");
    assert!(
        f.status_line("901")
            .starts_with("now p1 901: can start (resume); answered retry; ")
    );
}
fn bounded_output(mut cmd: Command) -> Output {
    use std::{
        process::Stdio,
        thread,
        time::{Duration, Instant},
    };
    let mut child = cmd
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if child.try_wait().unwrap().is_some() {
            return child.wait_with_output().unwrap();
        }
        if Instant::now() >= deadline {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("FIFO reader blocked");
        }
        thread::sleep(Duration::from_millis(50));
    }
}
#[test]
fn readers_skip_bad_lines_and_write_nothing() {
    let f = Fixture::refused("readers");
    for sub in ["status", "pending"] {
        for json in [false, true] {
            f.view(sub, json);
            assert!(!f.f.exists());
        }
    }
    f.ans(&[(ID, Some(T1), "hold", A)]);
    let p = f.f.join("answers.jsonl");
    let hold = fs::read_to_string(&p).unwrap();
    let bad = json!({"v":2,"id":ID,"at_row":T1,"choice":"retry","at":A});
    let torn = json!({"v":1,"id":ID,"at_row":T1,"choice":"retry","at":A1});
    fs::write(&p, format!("garbage\n{bad}\n{hold}{torn}")).unwrap();
    let before = snap(&f.c.root);
    assert_eq!(
        lines(&f.pending(false)),
        [
            f.header(),
            format!("{ID}: waits for a person: red ended refused; answered hold"),
            f.held_last(1)
        ]
    );
    f.view("status", false);
    f.view("status", true);
    f.view("pending", true);
    assert_eq!(snap(&f.c.root), before);
    f.ans(&[(ID, Some(T1), "retry", "2999-01-01T00:00:00.000Z")]);
    let s = f.status_line("901");
    assert!(s.starts_with("now p1 901: waits for a person: red ended refused; "));
    assert!(!s.contains("answered"));
    f.full_wait(ID);
    fs::remove_file(&p).unwrap();
    assert!(
        Command::new("/usr/bin/mkfifo")
            .arg(&p)
            .status()
            .unwrap()
            .success()
    );
    for sub in ["status", "pending"] {
        let out = bounded_output(f.command(&[sub, f.q.to_str().unwrap()]));
        ok(&out);
        if sub == "pending" {
            let b = block(&lines(&out), ID);
            assert!(b.len() > 1);
            assert!(b.iter().any(|s| s.starts_with("  run: ")));
        }
    }
}
