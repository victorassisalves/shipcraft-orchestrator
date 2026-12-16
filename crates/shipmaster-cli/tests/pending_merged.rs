//! Item 138: pending reads local merge records and gives a safe close command.
include!("fixtures/me.rs");
#[path = "fixtures/run_support.rs"]
#[allow(dead_code)]
mod support;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    thread,
    time::{Duration, Instant},
};
use support::{Case, quote, text};
const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));
const LOCK: &str = "4defac81cc18";
const LP: &str = ".shipcraft/locks/4defac81cc18.json";
const AT: &str = "2026-01-05T10:00:00.000Z";
const HEAD: &str = "68d2538787714139583150e290eeaac5d4742506";
fn start(id: &str, phase: &str) -> Value {
    let mut row = json!({"v":1,"kind":"start","item":id,"phase":phase,"attempt":1,"agent":"codex","model":null,"effort":null,"at":AT,"pack":"none","red_commit":null,"lock":null});
    if phase == "fix" {
        row["reason"] = json!("review");
        row["head"] = json!(HEAD);
    }
    row
}
fn end(id: &str, phase: &str, result: &str) -> Value {
    json!({"v":1,"kind":"end","item":id,"phase":phase,"attempt":1,"at":AT,"result":result,"exit":null,"timed_out":false,"session":null,"tokens":{"input":0,"cache_read":0,"cache_write":0,"output":0,"reasoning":0},"cost_usd":null,"red_commit":null,"lock":null})
}
fn attempt(id: &str, phase: &str, result: &str, lock: bool) -> Vec<Value> {
    let mut red = end(id, "red", "ok");
    let mut green = start(id, phase);
    if lock {
        red["lock"] = json!(LP);
        green["lock"] = json!(LP);
    }
    vec![start(id, "red"), red, green, end(id, phase, result)]
}
fn report() -> String {
    [json!({"kind":"meta","first_at":1796501371}),
     json!({"kind":"lock","lock":LOCK,"change_kind":"feature","state":"merged","redos":0,"reviews":{"passed":1,"refused":0,"error":0},"first_review_approved":null,"fixes_release":null,"red_to_merge":null,"unobserved":[]}),
     json!({"kind":"merged_pr","pr":21,"locks":[LOCK],"rounds":1,"changes_requested":0,"first_round_approved":null,"red_to_merge":null})]
        .iter().map(|r| format!("{r}\n")).collect()
}
fn output(mut cmd: Command) -> Output {
    let mut child = cmd
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let at = Instant::now();
    while child.try_wait().unwrap().is_none() {
        if at.elapsed() > Duration::from_secs(30) {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("pending or printed command exceeded 30 s");
        }
        thread::sleep(Duration::from_millis(10));
    }
    child.wait_with_output().unwrap()
}
fn ok(out: &Output) {
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
}
fn snapshot(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn walk(root: &Path, p: &Path, result: &mut BTreeMap<PathBuf, Vec<u8>>) {
        let rel = p.strip_prefix(root).unwrap();
        // Instrumentation is outside the read-only product state.
        if rel == Path::new("calls") {
            return;
        }
        let m = fs::symlink_metadata(p).unwrap();
        let data = if m.is_symlink() {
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
        result.insert(rel.into(), data);
        if m.is_dir() {
            for e in fs::read_dir(p).unwrap() {
                walk(root, &e.unwrap().path(), result);
            }
        }
    }
    let mut result = BTreeMap::new();
    walk(root, root, &mut result);
    result
}
struct Fixture {
    c: Case,
    p: PathBuf,
    q: PathBuf,
}
impl Fixture {
    fn new(name: &str, ids: &[&str]) -> Self {
        let c = Case::new(&format!("138-{name}"));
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
        for dir in ["queues", "tmp"] {
            fs::create_dir(c.root.join(dir)).unwrap();
        }
        fs::write(c.root.join("calls"), "").unwrap();
        let q = c.root.join("queues/q.toml");
        let f = Self { c, p, q };
        f.queue(
            &[("p1", &f.p)],
            &ids.iter().map(|id| format!("p1 {id}")).collect::<Vec<_>>(),
        );
        f.script("git", &format!("exec {} \"$@\"", quote(&f.c.git_program)));
        for name in ["gh", "codex", "claude"] {
            f.script(
                name,
                &format!(
                    "printf '%s\\n' '{name} unexpected' >> {}\nexit 97",
                    quote(&f.c.root.join("calls"))
                ),
            );
        }
        f.report_script("");
        f.rows(&f.p, &[]);
        // Warm git's OS launcher under the same temp directory used by pending.
        let warm =
            f.c.clean_command(&f.c.git_program, &f.p)
                .env("TMPDIR", f.c.root.join("tmp"))
                .arg("--version")
                .output()
                .unwrap();
        assert!(warm.status.success());
        f
    }
    fn queue(&self, projects: &[(&str, &Path)], now: &[String]) {
        let mut s = String::from("[limits]\nwip = 4\n");
        for (n, p) in projects {
            s += &format!("[projects.{n}]\npath = {}\n", json!(p));
        }
        s += &format!("[queue]\nnow = {}\n", json!(now));
        fs::write(&self.q, s).unwrap();
    }
    fn script(&self, name: &str, body: &str) {
        let p = self.c.root.join("bin").join(name);
        fs::write(&p, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(p, fs::Permissions::from_mode(0o755)).unwrap();
    }
    fn report_script(&self, before: &str) {
        self.script("shipcraft", &format!("printf '%s\\n' \"$(pwd -P):$*\" >> {}\ncase \"$*\" in\n'report --json') {before}\nprintf '%s' '{}' ;;\nstatus) cat {} ;;\n*) exit 96 ;;\nesac", quote(&self.c.root.join("calls")), report(), quote(&self.c.root.join("open-status"))));
        fs::write(
            self.c.root.join("open-status"),
            include_str!("fixtures/status-open-lock.txt").replace("66a3beb6a1da", LOCK),
        )
        .unwrap();
    }
    fn rows(&self, p: &Path, rows: &[Value]) {
        self.c.write_at(
            p,
            ".git/orq/journal.jsonl",
            &rows.iter().map(|r| format!("{r}\n")).collect::<String>(),
        );
    }
    fn journal(&self) -> Vec<Value> {
        fs::read_to_string(self.p.join(".git/orq/journal.jsonl"))
            .unwrap()
            .lines()
            .map(|s| serde_json::from_str(s).unwrap())
            .collect()
    }
    fn wt(&self, id: &str) -> PathBuf {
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
    fn command(&self) -> Command {
        let mut c = self
            .c
            .clean_command(Path::new(BIN), self.q.parent().unwrap());
        c.env(
            "PATH",
            format!("{}:/usr/bin:/bin", self.c.root.join("bin").display()),
        )
        .env("TMPDIR", self.c.root.join("tmp"))
        .env("LC_ALL", "C");
        c
    }
    fn pending(&self, json: bool) -> Output {
        let mut c = self.command();
        c.arg("pending").arg(&self.q);
        if json {
            c.arg("--json");
        }
        let out = output(c);
        ok(&out);
        out
    }
    fn json(&self) -> Value {
        serde_json::from_slice(&self.pending(true).stdout).unwrap()
    }
    fn calls(&self) -> String {
        fs::read_to_string(self.c.root.join("calls")).unwrap()
    }
    fn reset_calls(&self) {
        fs::write(self.c.root.join("calls"), "").unwrap();
    }
    fn answer(&self, id: &str, choice: &str) {
        let mut c = self.command();
        c.arg("answer").arg(&self.q).args([id, choice]);
        ok(&output(c));
    }
    fn printed(&self, entry: &Value) -> Output {
        let mut c = self
            .c
            .clean_command(Path::new("/bin/sh"), self.q.parent().unwrap());
        c.env(
            "PATH",
            format!("{}:/usr/bin:/bin", self.c.root.join("bin").display()),
        )
        .env("TMPDIR", self.c.root.join("tmp"))
        .args(["-c", entry["command"]["text"].as_str().unwrap()]);
        output(c)
    }
}
fn entry<'a>(v: &'a Value, item: &str) -> &'a Value {
    v["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["item"] == item)
        .expect("listed item")
}
fn merged(e: &Value) {
    assert_eq!(e["merged"], json!({"lock":LOCK,"pr":21}));
}
fn close_command(f: &Fixture, e: &Value, id: &str) {
    merged(e);
    assert_eq!(e["action"], "close");
    assert_eq!(e["answers"], json!([]));
    assert_eq!(
        e["command"]["argv"],
        json!([
            Path::new(BIN).canonicalize().unwrap(),
            "close",
            f.q,
            "p1",
            id,
            "--from-report"
        ])
    );
}
fn next(checked_out: bool) -> String {
    if checked_out {
        "PR #21 is already merged, by Shipcraft's record on this machine; the item is still checked out: check that checkout for unmerged work, remove the worktree yourself, or switch the project checkout back to main, then run the command, which closes the item on that record and refuses until then; do not run the item again, since that can start a new session".into()
    } else {
        "PR #21 is already merged, by Shipcraft's record on this machine; run the command, which closes the item on that record; do not run the item again, since with no worktree it can start over with a new RED".into()
    }
}
#[test]
fn pending_names_the_merged_pr() {
    let f = Fixture::new("two-projects", &["901", "902"]);
    f.wt("901");
    f.rows(
        &f.p,
        &[
            attempt("901", "fix", "refused", true),
            attempt("902", "green", "failed", true),
        ]
        .concat(),
    );
    let other = f.c.root.join("other");
    f.c.init_at(&other);
    f.c.write_at(
        &other,
        ".shipcraft.toml",
        include_str!("fixtures/shipcraft.toml"),
    );
    f.c.write_at(
        &other,
        "docs/items/item-903-w.md",
        "# Item 903: w\n\nArea: a\n",
    );
    f.c.git_ok(&other, &["add", "--all"]);
    f.c.git_ok(&other, &["commit", "-m", "item"]);
    f.rows(&other, &attempt("903", "fix", "refused", true));
    f.queue(
        &[("other", &other), ("p1", &f.p)],
        &["other 903".into(), "p1 901".into(), "p1 902".into()],
    );
    f.report_script(&format!(
        "[ \"$(pwd -P)\" != {} ] || {{ echo 'shipcraft refused: no report' >&2; exit 1; }};",
        quote(&other)
    ));
    f.c.write_at(f.q.parent().unwrap(), "q.toml.orq/logs/p1-901.log", &format!("shipmaster queue: starting /bin/shipmaster run {} 901 --worktree --queue={}\nshipmaster: pr #80 https://github.com/o/r/pull/80 at {HEAD}\nshipmaster queue: pid 12 ended with exit 1\n", f.p.display(), f.q.display()));
    let before = snapshot(&f.c.root);
    let out = f.pending(false);
    let shown = text(&out.stdout);
    assert!(
        shown.contains(&format!("  merged: PR #21, lock {LOCK}\n")),
        "{shown}"
    );
    let item_block = shown.split("p1/901/refused/fix-1:").nth(1).unwrap();
    let lines: Vec<_> = item_block.lines().collect();
    let run = lines.iter().position(|s| s.starts_with("  run:")).unwrap();
    assert_eq!(lines[run + 1], format!("  merged: PR #21, lock {LOCK}"));
    assert!(lines[run + 2].starts_with("  pr:"), "{shown}");
    assert_eq!(shown.matches("  merged:").count(), 2);
    assert!(shown.contains("  pr: #80 https://github.com/o/r/pull/80"));
    assert_eq!(
        f.calls(),
        format!(
            "{}:report --json\n{}:report --json\n",
            other.display(),
            f.p.display()
        )
    );
    assert_eq!(snapshot(&f.c.root), before);
    f.reset_calls();
    let v = f.json();
    assert_eq!(v["schema"], "shipmaster-pending");
    assert_eq!(v["version"], 1);
    assert_eq!(entry(&v, "903")["merged"], Value::Null);
    assert!(entry(&v, "903").get("merged").is_some());
    for i in ["901", "902"] {
        close_command(&f, entry(&v, i), i);
        assert_eq!(entry(&v, i)["next"], next(i == "901"));
    }
    assert_eq!(entry(&v, "901")["pr"]["number"], 80);
    assert_eq!(
        f.calls(),
        format!(
            "{}:report --json\n{}:report --json\n",
            other.display(),
            f.p.display()
        )
    );
    assert_eq!(snapshot(&f.c.root), before);
}
#[test]
fn shipcraft_does_not_run_when_nothing_needs_it() {
    let f = Fixture::new("nothing", &["901", "902"]);
    f.rows(
        &f.p,
        &[
            attempt("901", "green", "wrong_test", true),
            attempt("902", "fix", "refused", false),
        ]
        .concat(),
    );
    f.pending(false);
    assert!(f.calls().is_empty());
    f.rows(&f.p, &attempt("902", "fix", "refused", true));
    fs::remove_file(f.p.join(".shipcraft.toml")).unwrap();
    f.pending(false);
    assert!(f.calls().is_empty());
}
#[test]
fn a_report_that_fails_is_silent() {
    let f = Fixture::new("silent", &["901"]);
    f.rows(&f.p, &attempt("901", "fix", "refused", true));
    fs::remove_file(f.p.join(".shipcraft.toml")).unwrap();
    let before = f.pending(false).stdout;
    fs::write(
        f.p.join(".shipcraft.toml"),
        include_str!("fixtures/shipcraft.toml"),
    )
    .unwrap();
    for mode in ["refused", "invalid", "missing", "hang"] {
        match mode {
            "refused" => f.script(
                "shipcraft",
                "echo 'shipcraft refused: cannot read' >&2\nexit 1",
            ),
            "invalid" => f.script("shipcraft", "echo 'not a report'"),
            "missing" => {
                fs::remove_file(f.c.root.join("bin/shipcraft")).unwrap();
            }
            _ => f.script("shipcraft", "exec /bin/sleep 60"),
        }
        let at = Instant::now();
        let out = f.pending(false);
        assert!(at.elapsed() < Duration::from_secs(30));
        assert_eq!(out.stdout, before, "{mode}");
    }
    f.report_script("");
    f.reset_calls();
    let v = f.json();
    let id = entry(&v, "901")["id"].as_str().unwrap();
    f.reset_calls();
    f.answer(id, "retry");
    assert!(f.calls().is_empty(), "answer must not read report");
}
#[test]
fn a_merged_item_is_closed_once_its_worktree_is_gone() {
    for (id, phase, result, layout) in [
        ("901", "fix", "refused", "merge-commit"),
        ("902", "green", "failed", "red"),
        ("903", "green", "ok", "closed"),
    ] {
        let f = Fixture::new(layout, &[id]);
        f.rows(&f.p, &attempt(id, phase, result, true));
        let w = f.wt(id);
        // Commit real lock files so a wrong run can actually resume from this checkout.
        let mut lock: Value =
            serde_json::from_str(include_str!("fixtures/lock-open.json")).unwrap();
        lock["id"] = json!(LOCK);
        let open = serde_json::to_string_pretty(&lock).unwrap();
        let closed = include_str!("fixtures/lock-closed.json").replace("66a3beb6a1da", LOCK);
        f.c.write_at(&w, LP, if layout == "red" { &open } else { &closed });
        f.c.git_ok(&w, &["add", "--all"]);
        f.c.git_ok(&w, &["commit", "-m", "red or green"]);
        if layout == "merge-commit" {
            f.c.git(&["merge", "--no-ff", &format!("item/{id}-w"), "-m", "merged"]);
        }
        let v = f.json();
        let e = entry(&v, id);
        close_command(&f, e, id);
        assert_eq!(e["next"], next(true));
        let before = snapshot(&f.c.root);
        let out = f.printed(e);
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        assert!(out.stdout.is_empty());
        assert!(text(&out.stderr).contains(&format!(
            "still checked out, in a worktree or in the project checkout: {id}"
        )));
        assert_eq!(snapshot(&f.c.root), before);
        f.c.git(&["worktree", "remove", w.to_str().unwrap()]);
        assert!(
            !f.c.git(&["branch", "--list", &format!("item/{id}-w")])
                .is_empty()
        );
        ok(&f.printed(e));
        let rows = f.journal();
        let closures: Vec<_> = rows.iter().filter(|r| r["kind"] == "closed").collect();
        assert_eq!(closures.len(), 1);
        assert_eq!(
            closures[0]["evidence"],
            json!({"source":"shipcraft-report","ref":LOCK})
        );
        assert_eq!(f.json()["entries"], json!([]));
        ok(&f.printed(e));
        assert_eq!(f.journal(), rows);
        assert!(
            f.calls()
                .lines()
                .all(|s| s == format!("{}:report --json", f.p.display())),
            "{}",
            f.calls()
        );
    }
}
#[test]
fn with_worktree_and_branch_gone_the_command_closes_the_item() {
    let f = Fixture::new("gone", &["901"]);
    f.rows(&f.p, &attempt("901", "fix", "refused", true));
    let w = f.wt("901");
    f.c.git(&["worktree", "remove", w.to_str().unwrap()]);
    f.c.git(&["branch", "-D", "item/901-w"]);
    let v = f.json();
    let e = entry(&v, "901");
    close_command(&f, e, "901");
    assert_eq!(e["next"], next(false));
    ok(&f.printed(e));
    let rows = f.journal();
    assert_eq!(rows.len(), 5);
    assert_eq!(rows[4]["kind"], "closed");
    assert_eq!(
        rows[4]["evidence"],
        json!({"source":"shipcraft-report","ref":LOCK})
    );
    assert_eq!(f.json()["entries"], json!([]));
    assert!(f.calls().lines().all(|s| s.ends_with(":report --json")));
}
#[test]
fn a_held_entry_stays_held_when_it_is_merged() {
    let f = Fixture::new("held", &["901", "902", "903"]);
    f.wt("902");
    f.rows(
        &f.p,
        &[
            attempt("901", "fix", "refused", true),
            attempt("902", "fix", "refused", true),
            attempt("903", "fix", "refused", true),
        ]
        .concat(),
    );
    // Hold the first two before the record says merged.
    f.script("shipcraft", "exit 1");
    let v = f.json();
    for i in ["901", "902"] {
        f.answer(entry(&v, i)["id"].as_str().unwrap(), "hold");
    }
    let before = f.json();
    f.report_script("");
    let after = f.json();
    for i in ["901", "902"] {
        let e = entry(&after, i);
        merged(e);
        assert_eq!(e["held"], true);
        let mut expected = entry(&before, i).clone();
        expected["merged"] = json!({"lock":LOCK,"pr":21});
        assert_eq!(*e, expected);
    }
    close_command(&f, entry(&after, "903"), "903");
    f.answer(entry(&after, "903")["id"].as_str().unwrap(), "hold");
    let v = f.json();
    assert_eq!(v["held"], 3);
    for i in ["901", "902", "903"] {
        let e = entry(&v, i);
        merged(e);
        assert_eq!(e["held"], true);
        assert_eq!(e["action"], "rerun");
        assert_eq!(e["answers"], json!(["retry", "hold"]));
        assert_eq!(e["command"]["argv"][1], "run");
    }
    let out = f.pending(false);
    let shown = text(&out.stdout);
    assert!(!shown.contains("  merged:"));
    for i in ["901", "902", "903"] {
        let lines: Vec<_> = shown.lines().collect();
        let index = lines
            .iter()
            .position(|s| s.starts_with(&format!("p1/{i}/")))
            .unwrap();
        assert!(
            !lines[index + 1].starts_with("  "),
            "a held entry stays one line: {shown}"
        );
    }
    assert!(shown.lines().last().unwrap().contains("3 held"), "{shown}");
}
