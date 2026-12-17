//! Item 147: the real answer command and queue child share the change message.
#![allow(dead_code)]
include!("fixtures/me.rs");
#[path = "fixtures/run_support.rs"]
mod support;
use serde_json::{Value, json};
use std::{
    fs::{self, File, OpenOptions},
    io::Write,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Child, Command, Output, Stdio},
    time::{Duration, Instant},
};
use support::{Case, quote, text};
const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));
const B: &str = "item/901-w";
const U: &str = "https://example.invalid/pull/13";
const T0: &str = "2026-01-05T10:00:00.000Z";
const T1: &str = "2026-01-05T10:05:00.000Z";
fn row(start: bool, result: &str) -> Value {
    if start {
        json!({"v":1,"kind":"start","item":"901","phase":"green","attempt":1,"agent":"claude","model":null,"effort":null,"at":T0,"pack":"none","red_commit":null,"lock":null})
    } else {
        json!({"v":1,"kind":"end","item":"901","phase":"green","attempt":1,"at":T1,"result":result,"exit":0,"timed_out":false,"session":null,"tokens":{"input":0,"cache_read":0,"cache_write":0,"output":0,"reasoning":0},"cost_usd":null,"red_commit":null,"lock":null})
    }
}
struct Fixture {
    c: Case,
    q: PathBuf,
    folder: PathBuf,
    wt: PathBuf,
}
impl Fixture {
    fn new(name: &str) -> Self {
        let c = Case::new(name);
        c.init();
        for dir in ["queues", "tmp"] {
            fs::create_dir(c.root.join(dir)).unwrap();
        }
        c.write("README.md", "baseline\n");
        c.write(
            "docs/items/item-901-w.md",
            "# Item 901: w\n\nLane: mechanical\nArea: a\n",
        );
        c.write(
            ".shipcraft.toml",
            "test_globs = [\"tests/**\"]\n\n[roles]\ngreen = { agent = \"codex\" }\n",
        );
        c.git(&["add", "--all"]);
        c.git(&["commit", "-m", "baseline"]);
        let q = c.root.join("queues/q.toml");
        fs::write(
            &q,
            format!(
                "[projects.p1]\npath = {}\n[queue]\nnow = [\"p1 901\"]\n",
                json!(c.project)
            ),
        )
        .unwrap();
        let folder = c.root.join("queues/q.toml.orq");
        let wt = PathBuf::from(format!("{}.orq/item-901", c.project.display()));
        let f = Self { c, q, folder, wt };
        f.tools();
        f
    }
    fn fake(&self, name: &str, body: &str) {
        let p = self.c.root.join("bin").join(name);
        fs::write(&p, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(p, fs::Permissions::from_mode(0o755)).unwrap();
    }
    fn tools(&self) {
        let head = quote(&self.c.root.join("remote-head"));
        let merged = quote(&self.c.root.join("merged"));
        self.fake(
            "shipcraft",
            &format!(
                r#"case "$1" in
status) printf 'shipcraft: branch item/901-w\nshipcraft: open locks: none\n';;
report) printf '{{"schema":"shipcraft-report","version":1,"locks":[],"prs":[],"fixes":[]}}\n';;
pr)
 [ "$#" = 5 ] && [ "$2" = --title ] && [ "$4" = --body ] || exit 97
 /bin/cp "$5" {body}
 git rev-parse HEAD > {head}.tmp || exit 97
 /bin/mv {head}.tmp {head}
 printf 'push\n' >> {pushed}
 ;;
*) exit 97;;
esac"#,
                body = quote(&self.c.root.join("pr-body")),
                pushed = quote(&self.c.root.join("pushes"))
            ),
        );
        self.fake("gh", &format!(r#"case "$1:$2" in
pr:view)
 h=$(/bin/cat {head}) || exit 97
 state=OPEN; merge=null
 if [ -f {merged} ]; then state=MERGED; merge='{{"oid":"042d9f72856b2055767864d16ee947dea750d7c3"}}'; fi
 printf '{{"number":13,"state":"%s","headRefOid":"%s","mergeCommit":%s,"url":"{U}"}}\n' "$state" "$h" "$merge"
 if [ "$3" = 13 ]; then printf 'poll\n' >> {polls}; fi
 ;;
api:*) h=$(git rev-parse HEAD) || exit 97
 printf '{{"sha":"%s","statuses":[{{"context":"shipcraft/ci","state":"success","description":"on this machine: CI passed"}},{{"context":"shipcraft/review","state":"success","description":"on this machine: APPROVE, Blocking 0 (codex)"}}]}}\n' "$h";;
*) exit 97;;
esac"#, polls = quote(&self.c.root.join("polls"))));
        self.fake(
            "codex",
            &format!(
                r#"out=
while [ "$#" -gt 0 ]; do
 if [ "$1" = -o ] && [ "$#" -gt 1 ]; then out=$2; shift; fi
 shift
done
[ -n "$out" ] || exit 97
/bin/cat > {input}.tmp || exit 97
if [ ! -f {green} ]; then
 /usr/bin/touch {green}
 printf 'GREEN\n' >> README.md
 git add -- README.md && git commit -q -m 'chore: green' || exit 97
else
 n=1
 [ ! -f {first} ] || n=2
 /bin/mv {input}.tmp {input}."$n"
 printf '%s\n' "$$" > {pid}.tmp
 /bin/mv {pid}.tmp {pid}
 /usr/bin/touch {entered}."$n"
 while [ ! -f {release}."$n" ]; do /bin/sleep 0.05; done
 if [ "$n" = 1 ]; then
  printf 'CHANGE\n' >> README.md
  git add -- README.md && git commit -q -m 'fix: change by person' || exit 97
  /usr/bin/touch {first}
 else
  /usr/bin/touch {merged}
 fi
fi
printf 'Done.\n' > "$out"
/bin/cat {events}
"#,
                green = quote(&self.c.root.join("green-done")),
                events = quote(&support::fixture("codex-red-events.jsonl")),
                input = quote(&self.c.root.join("agent-input")),
                first = quote(&self.c.root.join("first-done")),
                pid = quote(&self.c.root.join("agent-pid")),
                entered = quote(&self.c.root.join("entered")),
                release = quote(&self.c.root.join("release"))
            ),
        );
    }
    fn cmd(&self, args: &[&str]) -> Command {
        let mut cmd = self
            .c
            .clean_command(Path::new(BIN), self.q.parent().unwrap());
        cmd.env("PATH", self.c.child_path())
            .env("TMPDIR", self.c.root.join("tmp"))
            .args(args);
        for (name, _) in std::env::vars_os() {
            if name.to_string_lossy().starts_with("GH_")
                || name.to_string_lossy().starts_with("GITHUB_")
                || name.to_string_lossy().starts_with("SHIPCRAFT_")
            {
                cmd.env_remove(name);
            }
        }
        cmd
    }
    fn query(&self, sub: &str) -> Value {
        let out = self
            .cmd(&[sub, self.q.to_str().unwrap(), "--json"])
            .output()
            .unwrap();
        success(&out);
        serde_json::from_slice(&out.stdout).unwrap()
    }
    fn entries(&self) -> Vec<Value> {
        self.query("pending")["entries"].as_array().unwrap().clone()
    }
    fn log(&self) -> String {
        fs::read_to_string(self.folder.join("logs/p1-901.log")).unwrap_or_default()
    }
    fn answer(&self, id: &str, note: Option<&str>, json: bool) -> Output {
        let mut cmd = self.cmd(&["answer", self.q.to_str().unwrap(), id, "change"]);
        if json {
            cmd.arg("--json");
        }
        if let Some(note) = note {
            let mut child = cmd
                .arg("--note")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap();
            child
                .stdin
                .take()
                .unwrap()
                .write_all(note.as_bytes())
                .unwrap();
            bounded(&mut child)
        } else {
            cmd.output().unwrap()
        }
    }
    fn message(&self) -> Value {
        let status = self.query("status");
        status["entries"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["item"] == "901")
            .unwrap()["message"]
            .clone()
    }
    fn seed(&self, result: &str, merge: bool) -> Option<File> {
        self.c
            .git(&["worktree", "add", self.wt.to_str().unwrap(), "-b", B]);
        self.c.write_at(&self.wt, "README.md", "green\n");
        self.c.git_ok(&self.wt, &["add", "--all"]);
        self.c.git_ok(&self.wt, &["commit", "-m", "green"]);
        self.c.write(
            ".git/orq/journal.jsonl",
            &format!("{}\n{}\n", row(true, result), row(false, result)),
        );
        if !merge {
            return None;
        }
        let head = self.c.git_ok(&self.wt, &["rev-parse", "HEAD"]);
        fs::create_dir_all(self.folder.join("logs")).unwrap();
        fs::write(self.folder.join("logs/p1-901.log"), format!("shipmaster: pr #13 {U} at {head}\nshipmaster: waiting for your merge of PR #13 (shipcraft merge 13, or the button on {U}); shipmaster never merges\n")).unwrap();
        let p = self.folder.join("items/p1-901.lock");
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, format!("{}\n", json!({"v":1,"pid":std::process::id(),"project":"p1","id":"901","areas":"a","since":T1,"step":"merge_wait"}))).unwrap();
        let file = OpenOptions::new().read(true).write(true).open(p).unwrap();
        file.try_lock().unwrap();
        Some(file)
    }
}
fn success(out: &Output) {
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
}
fn eventually(f: &Fixture, description: &str, mut condition: impl FnMut() -> bool) {
    let until = Instant::now() + Duration::from_secs(60);
    while !condition() {
        assert!(
            !f.log().contains("shipmaster queue: pid "),
            "{description}; run ended:\n{}",
            f.log()
        );
        assert!(Instant::now() < until, "{description}; log:\n{}", f.log());
        std::thread::sleep(Duration::from_millis(25));
    }
}
fn bounded(child: &mut Child) -> Output {
    let until = Instant::now() + Duration::from_secs(60);
    loop {
        if child.try_wait().unwrap().is_some() {
            return child.wait_with_output_owned();
        }
        assert!(Instant::now() < until, "command did not end");
        std::thread::sleep(Duration::from_millis(20));
    }
}
// wait_with_output consumes Child; use replace-free pipe draining after try_wait instead.
trait Collected {
    fn wait_with_output_owned(&mut self) -> Output;
}
impl Collected for Child {
    fn wait_with_output_owned(&mut self) -> Output {
        use std::io::Read;
        let status = self.wait().unwrap();
        let mut stdout = vec![];
        let mut stderr = vec![];
        if let Some(mut p) = self.stdout.take() {
            p.read_to_end(&mut stdout).unwrap();
        }
        if let Some(mut p) = self.stderr.take() {
            p.read_to_end(&mut stderr).unwrap();
        }
        Output {
            status,
            stdout,
            stderr,
        }
    }
}
struct Running<'a> {
    f: &'a Fixture,
    child: Child,
}
impl<'a> Running<'a> {
    fn start(f: &'a Fixture) -> Self {
        let child = f
            .cmd(&["queue", f.q.to_str().unwrap(), "--once"])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        Self { f, child }
    }
    fn end(&mut self) -> Output {
        bounded(&mut self.child)
    }
}
impl Drop for Running<'_> {
    fn drop(&mut self) {
        if self.child.try_wait().ok().flatten().is_some() {
            return;
        }
        // A queue signal leaves its run alive. End only PIDs recorded by this fixture.
        for file in [
            self.f.folder.join("items/p1-901.lock"),
            self.f.c.root.join("agent-pid"),
        ] {
            let Ok(text) = fs::read_to_string(&file) else {
                continue;
            };
            let pid = if file.ends_with("agent-pid") {
                text.trim().parse::<u32>().ok()
            } else {
                serde_json::from_str::<Value>(&text)
                    .ok()
                    .and_then(|v| v["pid"].as_u64())
                    .and_then(|n| n.try_into().ok())
            };
            if let Some(pid) = pid {
                let _ = Command::new("/bin/kill")
                    .args(["-KILL", &pid.to_string()])
                    .status();
            }
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
fn answered(id: &str, head: &str, note: &str) -> String {
    format!(
        "shipmaster: answered {id} with change, for PR #13 at {head}; the shipmaster run that waits for the merge starts a fix session with it; do not merge until it waits again; its note of {} bytes goes to the next session of the item",
        note.len()
    )
}
#[test]
fn a_change_from_answer_to_a_new_wait() {
    let f = Fixture::new("147-change-live");
    let mut run = Running::start(&f);
    eventually(&f, "initial merge wait", || {
        f.log().contains("shipmaster: waiting for your merge") && f.c.root.join("polls").exists()
    });
    let entries = f.entries();
    assert_eq!(entries.len(), 1);
    let entry = &entries[0];
    let id = entry["id"].as_str().unwrap();
    assert_eq!(entry["action"], "merge");
    assert_eq!(entry["answers"], json!([]));
    assert_eq!(
        entry["accepts"],
        json!([{"choice":"change","note":"required","to":"agent"}])
    );
    let h = fs::read_to_string(f.c.root.join("remote-head"))
        .unwrap()
        .trim()
        .to_owned();
    let note = "Please keep key=value.\nAnd é.";
    let out = f.answer(id, Some(note), true);
    success(&out);
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["text"], answered(id, &h, note));
    assert_eq!(v["schema"], "shipmaster-answer");
    assert_eq!(v["version"], 1);
    assert_eq!(v["answer"]["choice"], "change");
    assert!(v["answer"].get("note").is_none());
    assert_eq!(f.message()["state"], "queued");
    eventually(&f, "first change session", || {
        f.c.root.join("entered.1").exists()
    });
    assert!(f.entries().is_empty());
    assert_eq!(f.message()["state"], "working");
    let input = fs::read_to_string(f.c.root.join("agent-input.1")).unwrap();
    assert!(input.contains("change round 1."));
    assert!(input.ends_with(&shipmaster_core::PendingNote::new(note).unwrap().block()));
    fs::write(f.c.root.join("release.1"), "go").unwrap();
    eventually(&f, "change is judged and waits again", || {
        f.log()
            .matches("shipmaster: waiting for your merge")
            .count()
            == 2
    });
    let f1 = fs::read_to_string(f.c.root.join("remote-head"))
        .unwrap()
        .trim()
        .to_owned();
    assert_ne!(f1, h);
    assert_eq!(f.c.git_ok(&f.wt, &["rev-parse", "HEAD"]), f1);
    assert_eq!(f.message()["state"], "done");
    assert_eq!(f.message()["result"], "ok");
    let out = f
        .cmd(&["report", f.c.project.to_str().unwrap(), "901", "--json"])
        .output()
        .unwrap();
    success(&out);
    let report: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(report["schema"], "shipmaster-report");
    assert_eq!(report["version"], 1);
    assert_eq!(report["items"][0]["rounds"][0]["reason"], "change");
    assert_eq!(report["items"][0]["ci_fix_rounds"], 0);
    assert_eq!(report["items"][0]["review_fix_rounds"], 0);
    let entries = f.entries();
    assert_eq!(entries[0]["id"], id);
    assert!(entries[0]["refusal"].is_null());
    let out = f.answer(id, Some("Nothing else."), false);
    success(&out);
    assert_eq!(
        text(&out.stdout),
        format!("{}\n", answered(id, &f1, "Nothing else."))
    );
    eventually(&f, "second change session", || {
        f.c.root.join("entered.2").exists()
    });
    fs::write(f.c.root.join("release.2"), "go").unwrap();
    let out = run.end();
    success(&out);
    assert_eq!(f.message()["state"], "done");
    assert_eq!(f.message()["result"], "refused");
    assert_eq!(
        f.log()
            .matches("shipmaster: waiting for your merge")
            .count(),
        3
    );
    assert!(f.log().contains("shipmaster: done: item 901"));
    assert_eq!(
        fs::read_to_string(f.c.root.join("pushes"))
            .unwrap()
            .lines()
            .count(),
        2
    );
}
fn refusal(out: &Output, json: bool, code: &str, args: Value, what: &str, why: &str, next: &str) {
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let want = format!("shipmaster refused: {what}\nWhy: {why}\nNext: {next}");
    if json {
        assert!(out.stderr.is_empty());
        let v: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(v["code"], code);
        assert_eq!(v["args"], args);
        assert_eq!(v["text"], want);
    } else {
        assert!(out.stdout.is_empty());
        assert_eq!(text(&out.stderr), format!("{want}\n"));
    }
}
#[test]
fn a_change_is_refused_where_it_cannot_be_made() {
    let f = Fixture::new("147-change-refusals");
    let held = f.seed("ok", true);
    let entries = f.entries();
    let id = entries[0]["id"].as_str().unwrap();
    assert_eq!(entries[0]["action"], "merge");
    for json in [false, true] {
        refusal(
            &f.answer(id, None, json),
            json,
            "answer_note_missing",
            json!({"id":id,"choice":"change"}),
            "the answer change needs a note",
            "the note is the change you ask for",
            "give it on standard input with --note, then run shipmaster answer again",
        );
        refusal(
            &f.answer(id, Some("  \n"), json),
            json,
            "answer_note_invalid",
            json!({"id":id}),
            &format!("the note for {id} cannot be used"),
            "it is empty",
            "give the note on standard input, 1 to 8192 bytes of text, then run shipmaster answer again",
        );
        assert!(!f.folder.join("answers.jsonl").exists());
        fs::write(f.wt.join("untracked"), "do not overwrite").unwrap();
        let folder = shipmaster_core::pending_shell_quote(f.wt.to_str().unwrap());
        refusal(
            &f.answer(id, Some("change"), json),
            json,
            "answer_checkout_dirty",
            json!({"id":id,"path":f.wt}),
            &format!("{folder} has changes"),
            "a session of this item starts only from a clean tree, and shipmaster never sets this work aside by itself (1 changed path(s), the first untracked)",
            &format!(
                "look at git -C {folder} status; keep the changes with git -C {folder} stash push --include-untracked, and clear by hand what it leaves; then run shipmaster answer again"
            ),
        );
        fs::remove_file(f.wt.join("untracked")).unwrap();
        assert!(!f.folder.join("answers.jsonl").exists());
        for marker in ["ORQ_SESSION", "SHIPMASTER_SESSION"] {
            let mut cmd = f.cmd(&["answer", f.q.to_str().unwrap(), id, "change"]);
            cmd.env(marker, "yes");
            if json {
                cmd.arg("--json");
            }
            refusal(
                &cmd.output().unwrap(),
                json,
                "answer_in_agent_session",
                json!({}),
                "shipmaster answer does not run inside an agent session that shipmaster started",
                "SHIPMASTER_SESSION or ORQ_SESSION is set, and shipmaster sets both in every agent session it starts; a session never answers for a person",
                "answer from your own shell, outside every agent session; if this shell is not one, run unset SHIPMASTER_SESSION ORQ_SESSION, then run shipmaster answer again",
            );
            assert!(!f.folder.join("answers.jsonl").exists());
        }
    }
    drop(held);
    // Kill the real waiting child after the answer write and before its next 30 s poll.
    let lost = Fixture::new("147-change-killed-before-read");
    let mut run = Running::start(&lost);
    eventually(&lost, "merge wait before the kill", || {
        lost.log().contains("shipmaster: waiting for your merge")
            && lost.c.root.join("polls").exists()
    });
    let entries = lost.entries();
    let id = entries[0]["id"].as_str().unwrap();
    success(&lost.answer(id, Some("Before the run stopped."), true));
    let lock: Value =
        serde_json::from_str(&fs::read_to_string(lost.folder.join("items/p1-901.lock")).unwrap())
            .unwrap();
    let pid = lock["pid"].as_u64().unwrap();
    assert!(
        Command::new("/bin/kill")
            .args(["-KILL", &pid.to_string()])
            .status()
            .unwrap()
            .success()
    );
    success(&run.end());
    assert_eq!(lost.entries()[0]["reason"], "ok_end");
    assert_eq!(lost.message()["state"], "not_delivered");
    let out = lost
        .cmd(&["queue", lost.q.to_str().unwrap(), "--once"])
        .output()
        .unwrap();
    success(&out);
    assert_eq!(
        text(&out.stdout),
        "shipmaster queue: done (--once): every child this shipmaster queue started has ended\n"
    );
    for result in ["ok", "refused", "wrong_test"] {
        let other = Fixture::new(&format!("147-change-{result}"));
        other.seed(result, false);
        let entries = other.entries();
        let entry = &entries[0];
        let id = entry["id"].as_str().unwrap();
        for json in [false, true] {
            for note in [None, Some("please change")] {
                refusal(
                    &other.answer(id, note, json),
                    json,
                    "answer_choice_not_taken",
                    json!({"id":id,"choice":"change","action":entry["action"],"file":other.q}),
                    &format!("{id} takes no answer change"),
                    &format!(
                        "shipmaster pending {} --json lists in accepts what an entry takes, and this one does not list change now",
                        shipmaster_core::pending_shell_quote(other.q.to_str().unwrap())
                    ),
                    &format!(
                        "do what its next line in shipmaster pending {} says",
                        other.q.display()
                    ),
                );
                assert!(!other.folder.join("answers.jsonl").exists());
            }
        }
    }
}
