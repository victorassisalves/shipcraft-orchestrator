//! Item 085: the five v1 JSON documents orq prints, byte for byte, against the golden files
//! in `fixtures/json-v1/`. A v1 document only gains keys (ADR-012): a key is never renamed,
//! removed or given another type. Only a behavior item's RED edits a golden file, by hand, for
//! a key it adds or a value it changes (`fixtures/json-v1/README.md`).
include!("fixtures/me.rs");

#[path = "fixtures/run_support.rs"]
#[allow(dead_code)]
mod support;
use serde_json::{Value, json};
use shipmaster_core::{Timestamp, pending_shell_quote};
use std::fs::{self, OpenOptions};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use support::{Case, quote, text};

const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));
const GOLDEN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/json-v1");
const T0: &str = "2026-01-05T10:00:00.000Z";
const T1: &str = "2026-01-05T10:05:00.000Z";
const T2: &str = "2026-01-05T10:10:00.000Z";
const NUMBERS: &str = include_str!("fixtures/journal-numbers.jsonl");
const REAL: &str = include_str!("fixtures/journal-real.jsonl");
const SHIPCRAFT_ROWS: &str = include_str!("fixtures/shipcraft-report.jsonl");
const SHIPCRAFT_CONFIG: &str = include_str!("fixtures/shipcraft.toml");
const ROOT: &str = "<root>";
const ORQ: &str = "<orq>";
const NOW: &str = "<now>";

fn start(i: &str, p: &str, at: &str) -> Value {
    json!({"v":1,"kind":"start","item":i,"phase":p,"attempt":1,"agent":"codex","model":"gpt-6.1-sol","effort":"medium","at":at,"pack":"none","red_commit":null,"lock":null})
}
fn end(i: &str, p: &str, at: &str, result: &str) -> Value {
    json!({"v":1,"kind":"end","item":i,"phase":p,"attempt":1,"at":at,"result":result,"exit":0,"timed_out":false,"session":null,"tokens":{"input":100,"cache_read":40,"cache_write":0,"output":10,"reasoning":2},"cost_usd":null,"red_commit":null,"lock":null})
}

struct Fixture {
    c: Case,
    p1: PathBuf,
    q: PathBuf,
}
impl Fixture {
    fn new(name: &str) -> Self {
        let c = Case::new(&format!("item085-{name}"));
        let p1 = c.root.join("p1");
        let f = Self {
            q: c.root.join("queues/q.toml"),
            p1,
            c,
        };
        f.c.init_at(&f.p1);
        fs::create_dir_all(f.c.root.join("queues")).unwrap();
        fs::create_dir_all(f.c.root.join("tmp")).unwrap();
        f.commit("README.md", "baseline\n");
        f
    }
    fn git(&self, args: &[&str]) {
        self.c.git_ok(&self.p1, args);
    }
    fn commit(&self, path: &str, content: &str) {
        self.c.write_at(&self.p1, path, content);
        self.git(&["add", "--all"]);
        self.git(&["commit", "-q", "-m", path]);
    }
    fn item(&self, i: &str) {
        self.commit(
            &format!("docs/items/item-{i}-w.md"),
            &format!("# Item {i}: w\n\nLane: mechanical\nArea: cli\n"),
        );
    }
    fn wt(&self, i: &str) {
        let wt = format!("{}.orq/item-{i}", self.p1.display());
        self.git(&["worktree", "add", "-q", &wt, "-b", &format!("item/{i}-w")]);
    }
    fn rows(&self, rows: &[Value]) {
        self.c.write_at(
            &self.p1,
            ".git/orq/journal.jsonl",
            &rows.iter().map(|r| format!("{r}\n")).collect::<String>(),
        );
    }
    fn queue(&self) {
        fs::write(
            &self.q,
            format!(
                "[projects.p1]\npath = {}\n[queue]\nnow = [\"p1 901\", \"p1 902\", \"p1 903\"]\nnext = [\"p1 905\"]\nlater = [\"p1 904\"]\n",
                json!(self.p1)
            ),
        )
        .unwrap();
    }
    fn mixed(name: &str) -> Self {
        let f = Self::new(name);
        for i in ["901", "902", "905"] {
            f.item(i);
            f.wt(i);
        }
        f.item("903");
        f.git(&["branch", "item/903-w"]);
        f.item("904");
        f.rows(&[
            start("901", "red", T0),
            end("901", "red", T1, "refused"),
            start("902", "green", T0),
            end("902", "green", T1, "wrong_test"),
            start("905", "red", T0),
            end("905", "red", T1, "ok"),
            start("905", "green", T1),
            end("905", "green", T2, "ok"),
        ]);
        f.queue();
        fs::create_dir_all(f.c.root.join("queues/q.toml.orq")).unwrap();
        fs::write(
            f.c.root.join("queues/q.toml.orq/answers.jsonl"),
            format!(
                "{}\n",
                json!({"v":1,"id":"p1/902/wrong_test/green-1","at_row":T1,"choice":"hold","at":T2})
            ),
        )
        .unwrap();
        f
    }
    fn run(&self, args: &[&str]) -> Output {
        let mut cmd: Command = self
            .c
            .clean_command(Path::new(BIN), &self.c.root.join("queues"));
        cmd.env("PATH", self.c.child_path())
            .env("TMPDIR", self.c.root.join("tmp"))
            .env("LC_ALL", "C")
            .args(args);
        cmd.output().unwrap()
    }
    /// stdout with this case's folder and the binary's path made fixed. A command's `text`
    /// shell-quotes an argument that holds one of these paths when the path has a space or an
    /// apostrophe (`pending_shell_quote`), so that quoted form first becomes the argument as it
    /// prints with no quoting; only then do the plain paths become `<orq>` and `<root>`.
    fn fixed(&self, out: &Output, code: i32) -> String {
        assert_eq!(out.status.code(), Some(code), "{out:?}");
        let root = self.c.root.to_str().unwrap();
        assert!(!root.contains(['"', '\\']) && !root.contains(char::is_control));
        let orq = Path::new(BIN).canonicalize().unwrap();
        let orq = orq.to_str().unwrap();
        assert!(!orq.contains(['"', '\\']) && !orq.contains(char::is_control));
        let plain = |t: &str| t.replace(orq, ORQ).replace(root, ROOT);
        let mut got = text(&out.stdout).to_owned();
        let mut args = Vec::new();
        if let Ok(v) = serde_json::from_str::<Value>(&got) {
            argv_of(&v, &mut args);
        }
        for a in args.iter().filter(|a| a.contains(orq) || a.contains(root)) {
            let quoted = Value::from(pending_shell_quote(a)).to_string();
            let quoted = &quoted[1..quoted.len() - 1];
            if quoted != a.as_str() {
                got = got.replace(quoted, a);
            }
        }
        plain(&got)
    }
}

/// Every string of every `argv` array in a document.
fn argv_of(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::Object(m) => {
            if let Some(Value::Array(argv)) = m.get("argv") {
                out.extend(argv.iter().filter_map(Value::as_str).map(str::to_owned));
            }
            m.values().for_each(|x| argv_of(x, out));
        }
        Value::Array(a) => a.iter().for_each(|x| argv_of(x, out)),
        _ => {}
    }
}

fn check(name: &str, got: &str) {
    let want = fs::read_to_string(Path::new(GOLDEN).join(format!("{name}.json"))).unwrap();
    if got != want {
        let seen = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}.seen.json"));
        fs::write(&seen, got).unwrap();
        panic!(
            "{name} v1 changed; what {me} printed is in {}; read tests/fixtures/json-v1/README.md",
            seen.display(),
            me = me!()
        );
    }
}

#[test]
fn orq_status_v1_matches_its_golden_file() {
    let f = Fixture::mixed("status");
    let items = f.c.root.join("queues/q.toml.orq/items");
    fs::create_dir_all(&items).unwrap();
    let lock = items.join("p1-904.lock");
    fs::write(
        &lock,
        format!(
            "{}\n",
            json!({"v":1,"pid":4242,"project":"p1","id":"904","areas":"docs","since":T2})
        ),
    )
    .unwrap();
    let held = OpenOptions::new()
        .read(true)
        .write(true)
        .open(&lock)
        .unwrap();
    held.try_lock().unwrap();
    let run = f.p1.join(".git/orq/run.lock");
    fs::create_dir_all(run.parent().unwrap()).unwrap();
    fs::write(
        &run,
        format!("{}\n", json!({"v":1,"pid":4444,"item":"904","since":T2})),
    )
    .unwrap();
    let running = OpenOptions::new()
        .read(true)
        .write(true)
        .open(&run)
        .unwrap();
    running.try_lock().unwrap();
    let out = f.run(&["status", "q.toml", "--json"]);
    assert!(out.stderr.is_empty(), "{out:?}");
    check(concat!(json_name!(), "-status"), &f.fixed(&out, 0));
}
#[test]
fn orq_pending_v1_matches_its_golden_file() {
    let f = Fixture::mixed("pending");
    let out = f.run(&["pending", "q.toml", "--json"]);
    assert!(out.stderr.is_empty(), "{out:?}");
    check(concat!(json_name!(), "-pending"), &f.fixed(&out, 0));
}
#[test]
fn orq_report_v1_matches_its_golden_file() {
    let f = Fixture::new("report");
    f.commit(".shipcraft.toml", SHIPCRAFT_CONFIG);
    f.c.write_at(&f.p1, ".git/orq/journal.jsonl", &format!("{NUMBERS}{REAL}"));
    fs::write(f.c.root.join("shipcraft-report.jsonl"), SHIPCRAFT_ROWS).unwrap();
    let fake = f.c.root.join("bin/shipcraft");
    fs::write(
        &fake,
        format!(
            "#!/bin/sh\nexec /bin/cat {}\n",
            quote(&f.c.root.join("shipcraft-report.jsonl"))
        ),
    )
    .unwrap();
    fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).unwrap();
    let out = f.run(&["report", f.p1.to_str().unwrap(), "--json"]);
    check(concat!(json_name!(), "-report"), &f.fixed(&out, 0));
}
#[test]
fn orq_error_v1_matches_its_golden_file() {
    let f = Fixture::mixed("error");
    let out = f.run(&["answer", "q.toml", "p1/903/branch_exists", "hold", "--json"]);
    assert!(out.stderr.is_empty(), "{out:?}");
    check(concat!(json_name!(), "-error"), &f.fixed(&out, 1));
}
#[test]
fn orq_answer_v1_matches_its_golden_file() {
    let f = Fixture::mixed("answer");
    let millis = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis();
    let before = Timestamp::from_unix_millis(u64::try_from(millis).unwrap());
    let out = f.run(&[
        "answer",
        "q.toml",
        "p1/901/refused/red-1",
        "retry",
        "--json",
    ]);
    let got = f.fixed(&out, 0);
    let v: Value = serde_json::from_str(&got).unwrap();
    let at = v["answer"]["at"].as_str().unwrap();
    assert!(out.stderr.is_empty(), "{out:?}");
    assert!(Timestamp::parse(at).unwrap() >= before, "{at}");
    check(
        concat!(json_name!(), "-answer"),
        &got.replacen(&format!("\"{at}\""), &format!("\"{NOW}\""), 1),
    );
}
