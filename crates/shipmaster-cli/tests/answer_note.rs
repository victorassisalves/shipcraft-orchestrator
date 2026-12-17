//! Item 145: the noted answer through the real CLI and git.
#![allow(dead_code)]
include!("fixtures/me.rs");

#[path = "fixtures/run_support.rs"]
#[allow(dead_code)]
mod support;
use serde_json::{Value, json};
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
use std::{
    io::Write,
    process::{Child, Stdio},
    thread,
    time::{Duration, Instant},
};
fn bounded(child: &mut Child) -> Output {
    let end = Instant::now() + Duration::from_secs(30);
    loop {
        if child.try_wait().unwrap().is_some() {
            break;
        }
        if Instant::now() > end {
            child.kill().ok();
            panic!("command blocked");
        }
        thread::sleep(Duration::from_millis(20));
    }
    let mut stdout = vec![];
    let mut stderr = vec![];
    use std::io::Read;
    if let Some(mut out) = child.stdout.take() {
        out.read_to_end(&mut stdout).unwrap();
    }
    if let Some(mut err) = child.stderr.take() {
        err.read_to_end(&mut stderr).unwrap();
    }
    Output {
        status: child.wait().unwrap(),
        stdout,
        stderr,
    }
}
fn input(f: &Fixture, id: &str, choice: &str, bytes: &[u8], json: bool) -> Output {
    let mut args = vec!["answer", "--note", f.q.to_str().unwrap(), id, choice];
    if json {
        args.push("--json");
    }
    let mut child = f
        .command(&args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(bytes).ok();
    bounded(&mut child)
}
fn refusal(out: &Output, code: &str, args: Value, what: &str, why: &str, next: &str, json: bool) {
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let expected = format!("shipmaster refused: {what}\nWhy: {why}\nNext: {next}");
    if json {
        assert!(out.stderr.is_empty());
        let v: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(v["code"], code);
        assert_eq!(v["args"], args);
        assert_eq!(v["text"], expected);
    } else {
        assert!(out.stdout.is_empty());
        assert_eq!(text(&out.stderr), format!("{expected}\n"));
    }
}
fn script(f: &Fixture, name: &str, body: &str) {
    let path = f.c.root.join("bin").join(name);
    fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}
fn run_tools(f: &Fixture) {
    // Fixed paths are embedded: the session allowlist carries no test variables.
    let agent = format!(
        "printf '%s\\n' \"$@\" >> {}\n/bin/cat >> {}\nprintf 'called\\n' >> {}\nexit 1",
        quote(&f.c.root.join("agent-argv")),
        quote(&f.c.root.join("agent-input")),
        quote(&f.c.root.join("agent-count"))
    );
    for name in ["codex", "claude"] {
        script(f, name, &agent);
    }
    script(
        f,
        "shipcraft",
        r#"case "$1" in
status) printf 'shipcraft: branch item/901-w\nshipcraft: open locks: none\n';;
report) printf '{"schema":"shipcraft-report","version":1,"locks":[],"prs":[],"fixes":[]}\n';;
*) exit 1;;
esac"#,
    );
    // A mechanical run chooses the GREEN role from committed configuration.
    f.c.write_at(
        &f.p1,
        ".shipcraft.toml",
        "[roles]\ngreen = { agent = \"codex\" }\n",
    );
    f.c.git_ok(&f.p1, &["add", ".shipcraft.toml"]);
    f.c.git_ok(&f.p1, &["commit", "-m", "roles"]);
}
fn run(f: &Fixture, queue: bool) -> Output {
    let args = if queue {
        vec![
            "queue".to_owned(),
            f.q.to_str().unwrap().into(),
            "--once".into(),
        ]
    } else {
        vec![
            "run".into(),
            f.p1.to_str().unwrap().into(),
            "901".into(),
            "--worktree".into(),
            format!("--queue={}", f.q.display()),
        ]
    };
    let refs: Vec<_> = args.iter().map(String::as_str).collect();
    let mut child = f
        .command(&refs)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    bounded(&mut child)
}
fn files(root: &Path) -> Vec<PathBuf> {
    let mut result = vec![];
    for e in fs::read_dir(root).unwrap() {
        let p = e.unwrap().path();
        let meta = fs::symlink_metadata(&p).unwrap();
        if meta.is_dir() {
            result.extend(files(&p));
        } else if meta.is_file() {
            result.push(p);
        }
    }
    result
}
#[test]
fn a_note_goes_from_standard_input_to_one_session() {
    for json in [false, true] {
        let f = Fixture::new("145-one-session");
        f.item(&f.p1, "901");
        run_tools(&f);
        f.wt(&f.p1, "901");
        f.rows(&f.p1, &pair("901", "green", "refused"));
        f.queue(&[("p1", &f.p1)], &["p1 901"], &[], &[], &["--pack"]);
        let id = "p1/901/refused/green-1";
        let note = "author: ZEBRA145_UNIQUE key=retained\nsecond é line";
        let out = input(&f, id, "retry", note.as_bytes(), json);
        ok(&out);
        let suffix = format!(
            "; its note of {} bytes goes to the next session of the item",
            note.len()
        );
        if json {
            let v: Value = serde_json::from_slice(&out.stdout).unwrap();
            assert_eq!(v["schema"], "shipmaster-answer");
            assert_eq!(v["version"], 1);
            assert!(v["answer"].get("note").is_none());
            assert!(v["text"].as_str().unwrap().ends_with(&suffix));
            assert!(!text(&out.stdout).contains("ZEBRA145"));
        } else {
            assert_eq!(
                text(&out.stdout),
                format!(
                    "shipmaster: answered {id} with retry; shipmaster queue starts it once, within its limits and areas, and shipmaster status names the answer{suffix}\n"
                )
            );
        }
        let p = f.f.join("answers.jsonl");
        assert_eq!(
            fs::metadata(&p).unwrap().permissions().mode() & 0o777,
            0o600
        );
        let saved: Value = serde_json::from_str(fs::read_to_string(&p).unwrap().trim()).unwrap();
        assert_eq!(saved["note"], note);
        assert_eq!(saved["v"], 2);
        assert!(!text(&f.pending(true).stdout).contains("ZEBRA145"));
        let out = run(&f, true);
        assert!(!text(&out.stderr).contains("ZEBRA145"));
        assert_eq!(
            fs::read_to_string(f.c.root.join("agent-count")).unwrap(),
            "called\n"
        );
        let stdin = fs::read_to_string(f.c.root.join("agent-input")).unwrap();
        assert!(stdin.ends_with(&shipmaster_core::PendingNote::new(note).unwrap().block()));
        assert!(stdin.starts_with("You are the MECHANICAL session."));
        let rows = fs::read_to_string(f.p1.join(".git/orq/journal.jsonl")).unwrap();
        let start: Value = rows
            .lines()
            .map(|s| serde_json::from_str::<Value>(s).unwrap())
            .find(|v| v["kind"] == "start" && v["attempt"] == 2)
            .unwrap();
        assert_eq!(
            start["answer"],
            json!({"at":saved["at"],"choice":"retry","note":true})
        );
        for file in files(&f.c.root) {
            if file == p || file == f.c.root.join("agent-input") {
                continue;
            }
            assert!(
                !fs::read(&file)
                    .unwrap()
                    .windows(b"ZEBRA145_UNIQUE".len())
                    .any(|w| w == b"ZEBRA145_UNIQUE"),
                "note leaked in {}",
                file.display()
            );
        }
    }
}
#[test]
fn a_note_that_cannot_be_used_is_refused() {
    note_reader_contract();
    for json in [false, true] {
        let f = Fixture::refused("145-invalid");
        for (choice, bytes, why) in [
            ("retry", vec![], "it is empty"),
            ("retry", vec![b'x'; 8193], "it is over 8192 bytes"),
            (
                "retry",
                [vec![b'x'; 8191], vec![0xc3, 0xa9]].concat(),
                "it is over 8192 bytes",
            ),
            ("retry", vec![0xff], "it is not UTF-8"),
            ("hold", vec![], "it is empty"),
        ] {
            refusal(
                &input(&f, ID, choice, &bytes, json),
                "answer_note_invalid",
                json!({"id":ID}),
                &format!("the note for {ID} cannot be used"),
                why,
                "give the note on standard input, 1 to 8192 bytes of text, then run shipmaster answer again",
                json,
            );
            assert!(!f.f.join("answers.jsonl").exists());
        }
        refusal(
            &input(&f, ID, "hold", b"good", json),
            "answer_note_not_taken",
            json!({"id":ID,"choice":"hold"}),
            &format!("{ID} takes no note with the answer hold"),
            "a hold starts no session, so no session would read the note",
            "run shipmaster answer again without --note",
            json,
        );
        for layout in ["old", "branch"] {
            let f = Fixture::new(layout);
            f.item(&f.p1, "901");
            if layout == "old" {
                f.c.git_ok(&f.p1, &["checkout", "-b", "item/901-w"]);
            } else {
                f.c.git_ok(&f.p1, &["branch", "item/901-w"]);
            }
            f.rows(&f.p1, &pair("901", "red", "refused"));
            f.one(&["p1 901"]);
            let why = if layout == "old" {
                "its branch is checked out in the project checkout"
            } else {
                "its branch has no worktree"
            };
            refusal(
                &input(&f, ID, "retry", b"good", json),
                "answer_note_not_taken",
                json!({"id":ID,"choice":"retry"}),
                &format!("{ID} takes no note with the answer retry"),
                &format!(
                    "{why}, and shipmaster queue starts no such item, so no session would read the note"
                ),
                &format!(
                    "run the command that shipmaster pending gives for {ID}; it goes on with the item by hand, without this note, or refuses and says why"
                ),
                json,
            );
            assert!(!f.f.join("answers.jsonl").exists());
        }
    }
    let f = Fixture::refused("145-usage");
    for flags in [vec!["--note", "--note"], vec!["--note=x"]] {
        let mut args = vec!["answer", f.q.to_str().unwrap(), ID, "retry"];
        args.extend(flags);
        let out = f.command(&args).output().unwrap();
        assert_eq!(out.status.code(), Some(2));
        assert_eq!(
            text(&out.stderr),
            "shipmaster: usage: shipmaster answer <file> <id> <choice> [--note] [--json]\n"
        );
    }
    for marker in ["ORQ_SESSION", "SHIPMASTER_SESSION"] {
        let mut child = f
            .command(&["answer", f.q.to_str().unwrap(), ID, "retry", "--note"])
            .env(marker, "901")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let open = child.stdin.take().unwrap();
        let out = bounded(&mut child);
        drop(open);
        assert_eq!(out.status.code(), Some(1));
        assert!(
            text(&out.stderr).contains("inside an agent session"),
            "{out:?}"
        );
    }
    let unknown = "p1/999/no_rows";
    for json in [false, true] {
        let out = input(&f, unknown, "retry", b"good", json);
        assert_eq!(out.status.code(), Some(1));
        if json {
            let v: Value = serde_json::from_slice(&out.stdout).unwrap();
            assert_eq!(v["code"], "answer_id_unknown");
        } else {
            assert!(text(&out.stderr).contains("is not a wait shipmaster pending lists"));
        }
    }
    let wrong = Fixture::refused("145-wrong-choice");
    wrong.rows(&wrong.p1, &pair("901", "green", "wrong_test"));
    let wrong_id = "p1/901/wrong_test/green-1";
    for json in [false, true] {
        let out = input(&wrong, wrong_id, "retry", b"good", json);
        assert_eq!(out.status.code(), Some(1));
        if json {
            let v: Value = serde_json::from_slice(&out.stdout).unwrap();
            assert_eq!(v["code"], "answer_choice_not_taken");
        } else {
            assert_eq!(out.stderr, wrong.answer(wrong_id, "retry").stderr);
        }
    }
    assert!(!wrong.f.join("answers.jsonl").exists());
    assert!(!f.f.join("answers.jsonl").exists());
    // Without --note a pipe that stays open must never be read.
    let mut child = f
        .command(&["answer", f.q.to_str().unwrap(), ID, "retry"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let open = child.stdin.take().unwrap();
    let out = bounded(&mut child);
    drop(open);
    ok(&out);
}
#[test]
fn changes_in_the_worktree_refuse_a_note() {
    for staged in [false, true] {
        let f = Fixture::new("145-dirty");
        let p = f.c.root.join("project with space");
        f.c.init_at(&p);
        f.item(&p, "901");
        let wt = f.wt(&p, "901");
        f.rows(&p, &pair("901", "red", "refused"));
        f.queue(&[("p1", &p)], &["p1 901"], &[], &[], &[]);
        f.c.write_at(&wt, "dirty file", "keep\n");
        if staged {
            f.c.git_ok(&wt, &["add", "dirty file"]);
        }
        let folder = quote(&wt);
        let why = "a session of this item starts only from a clean tree, and shipmaster never sets this work aside by itself (1 changed path(s), the first dirty file)";
        let next = format!(
            "look at git -C {folder} status; keep the changes with git -C {folder} stash push --include-untracked, and clear by hand what it leaves; then run shipmaster answer again"
        );
        for json in [false, true] {
            refusal(
                &input(&f, ID, "retry", b"use this", json),
                "answer_checkout_dirty",
                json!({"id":ID,"path":wt}),
                &format!("{folder} has changes"),
                why,
                &next,
                json,
            );
        }
        assert!(!f.f.join("answers.jsonl").exists());
        // Run the exact suggested stash command from a different directory.
        let command = next
            .split("keep the changes with ")
            .nth(1)
            .unwrap()
            .split(", and clear")
            .next()
            .unwrap();
        let out =
            f.c.clean_command(Path::new("/bin/sh"), f.q.parent().unwrap())
                .args(["-c", command])
                .output()
                .unwrap();
        assert!(out.status.success(), "{out:?}");
        ok(&input(&f, ID, "retry", b"use this", false));
    }
    for mode in ["plain", "project-dirty", "gone"] {
        let f = Fixture::new(mode);
        f.item(&f.p1, "901");
        f.one(&["p1 901"]);
        f.rows(&f.p1, &pair("901", "red", "refused"));
        if mode == "project-dirty" {
            f.c.write_at(&f.p1, "unrelated", "keep");
        } else {
            let wt = f.wt(&f.p1, "901");
            if mode == "gone" {
                fs::remove_dir_all(wt).unwrap();
            } else {
                f.c.write_at(&wt, "dirty", "keep");
            }
        }
        let out = if mode == "plain" {
            f.answer(ID, "retry")
        } else {
            input(&f, ID, "retry", b"good", false)
        };
        ok(&out);
    }
    answer_rechecks_entry();
}
#[test]
fn a_run_that_refuses_keeps_the_note() {
    for state in ["refused", "two-interrupts", "killed"] {
        let f = Fixture::new(state);
        f.item(&f.p1, "901");
        run_tools(&f);
        let wt = f.wt(&f.p1, "901");
        f.one(&["p1 901"]);
        let mut rows = pair("901", "green", "refused");
        let id = "p1/901/refused/green-1";
        if state == "two-interrupts" {
            rows = vec![
                start("901", "green", 1, T0),
                end("901", "green", 1, T1, "interrupted"),
                start("901", "green", 2, "2026-01-05T10:06:00.000Z"),
                end("901", "green", 2, "2026-01-05T10:07:00.000Z", "interrupted"),
                start("901", "green", 3, "2026-01-05T10:08:00.000Z"),
            ];
        }
        f.rows(&f.p1, &rows);
        let id = if state == "two-interrupts" {
            "p1/901/two_interrupts/green-3"
        } else {
            id
        };
        ok(&input(&f, id, "retry", b"carry ZEBRA145_KEPT", false));
        let saved: Value = serde_json::from_str(
            fs::read_to_string(f.f.join("answers.jsonl"))
                .unwrap()
                .trim(),
        )
        .unwrap();
        if state == "killed" {
            let mut open = start("901", "green", 2, "2026-01-05T12:00:00.000Z");
            open["answer"] = json!({"at":saved["at"],"choice":"retry","note":true});
            rows.push(open);
            f.rows(&f.p1, &rows);
        }
        f.c.write_at(&wt, "dirty", "unknown work\n");
        let _out = run(&f, true);
        assert!(!f.c.root.join("agent-count").exists());
        fs::remove_file(wt.join("dirty")).unwrap();
        let _out = run(&f, false);
        assert_eq!(
            fs::read_to_string(f.c.root.join("agent-count")).unwrap(),
            "called\n"
        );
        assert!(
            fs::read_to_string(f.c.root.join("agent-input"))
                .unwrap()
                .contains("> carry ZEBRA145_KEPT")
        );
        let rows = fs::read_to_string(f.p1.join(".git/orq/journal.jsonl")).unwrap();
        let last = rows
            .lines()
            .map(|l| serde_json::from_str::<Value>(l).unwrap())
            .rfind(|v| v["kind"] == "start")
            .unwrap();
        assert_eq!(last["answer"]["at"], saved["at"]);
    }
}

fn note_reader_contract() {
    use shipmaster_app::{read::answer_with_note, rules::Environment};
    use shipmaster_core::PendingChoice;
    use std::io::{self, Read};
    struct Broken;
    impl Read for Broken {
        fn read(&mut self, _bytes: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other("note input broke"))
        }
    }
    struct Unread;
    impl Read for Unread {
        fn read(&mut self, _bytes: &mut [u8]) -> io::Result<usize> {
            panic!("a session must refuse before it reads")
        }
    }
    let f = Fixture::new("145-read-bound");
    let missing = f.q.with_file_name("missing.toml");
    let error = answer_with_note(
        &missing,
        ID,
        PendingChoice::Retry,
        &mut Broken,
        Path::new(BIN),
        &Environment::default(),
    )
    .unwrap_err();
    assert_eq!(error.code(), "answer_note_invalid");
    assert_eq!(
        error.why(),
        "standard input cannot be read: note input broke"
    );
    let mut bytes = io::Cursor::new(vec![0xff; 16384]);
    let error = answer_with_note(
        &missing,
        ID,
        PendingChoice::Hold,
        &mut bytes,
        Path::new(BIN),
        &Environment::default(),
    )
    .unwrap_err();
    assert_eq!(error.code(), "answer_note_invalid");
    assert_eq!(error.why(), "it is over 8192 bytes");
    assert_eq!(
        bytes.position(),
        8193,
        "read only one byte beyond the limit"
    );
    let error = answer_with_note(
        &missing,
        ID,
        PendingChoice::Retry,
        &mut Unread,
        Path::new(BIN),
        &Environment {
            agent_session: true,
        },
    )
    .unwrap_err();
    assert_eq!(error.code(), "answer_in_agent_session");
    assert!(!f.f.exists());
}

fn answer_rechecks_entry() {
    for interrupted in [false, true] {
        let f = Fixture::refused("145-second-read");
        let wt = PathBuf::from(format!("{}.orq/item-901", f.p1.display()));
        let mut rows = if interrupted {
            vec![
                start("901", "green", 1, T0),
                end("901", "green", 1, T1, "interrupted"),
                start("901", "green", 2, "2026-01-05T10:06:00.000Z"),
                end("901", "green", 2, "2026-01-05T10:07:00.000Z", "interrupted"),
                start("901", "green", 3, "2026-01-05T10:08:00.000Z"),
            ]
        } else {
            pair("901", "red", "refused")
        };
        f.rows(&f.p1, &rows);
        let before = f.json();
        let id = before["entries"][0]["id"].as_str().unwrap();
        let at = "2026-01-05T10:09:00.000Z";
        if interrupted {
            rows.push(end("901", "green", 3, at, "interrupted"));
        } else {
            rows.extend([
                start("901", "red", 2, "2026-01-05T10:08:00.000Z"),
                end("901", "red", 2, at, "refused"),
            ]);
        }
        let replacement = f.c.root.join("new-rows");
        fs::write(
            &replacement,
            rows.iter().map(|r| format!("{r}\n")).collect::<String>(),
        )
        .unwrap();
        let marker = f.c.root.join("status-read");
        script(
            &f,
            "git",
            &format!(
                r#"if [ "$1" = status ] && [ "$(pwd -P)" = {} ] && [ ! -f {} ]; then
/bin/cp {} {}
: > {}
fi
exec {} "$@"
"#,
                quote(&wt),
                quote(&marker),
                quote(&replacement),
                quote(&f.p1.join(".git/orq/journal.jsonl")),
                quote(&marker),
                quote(&f.c.git_program)
            ),
        );
        let out = input(&f, id, "retry", b"second read", true);
        assert!(marker.exists(), "the note must check the worktree");
        if interrupted {
            ok(&out);
            let saved: Value = serde_json::from_str(
                fs::read_to_string(f.f.join("answers.jsonl"))
                    .unwrap()
                    .trim(),
            )
            .unwrap();
            assert_eq!(saved["at_row"], at);
            let document: Value = serde_json::from_slice(&out.stdout).unwrap();
            assert_eq!(document["answer"]["at_row"], at);
        } else {
            assert_eq!(out.status.code(), Some(1));
            let document: Value = serde_json::from_slice(&out.stdout).unwrap();
            assert_eq!(document["code"], "answer_id_unknown");
            assert!(!f.f.join("answers.jsonl").exists());
        }
    }
}
