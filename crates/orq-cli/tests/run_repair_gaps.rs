#![allow(dead_code)]
#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Output;
use support::*;
const BIN: &str = env!("CARGO_BIN_EXE_orq");
const ITEM: &str = "docs/items/item-002-rounds-and-sha.md";
const BRANCH: &str = "item/002-rounds-and-sha";
const LOCK: &str = ".shipcraft/locks/66a3beb6a1da.json";
fn record(c: &Case, name: &str) -> String {
    format!(
        "printf '%s\\n' \"$@\" >> {}\n",
        quote(&c.root.join(format!("{name}.calls")))
    )
}
fn agent_record(c: &Case, name: &str) -> String {
    format!(
        "{}printf 'run\\n' >> {}\n",
        record(c, name),
        quote(&c.root.join(format!("{name}.runs")))
    )
}
fn git_guard(c: &Case) -> String {
    format!(
        "[ \"$(git rev-parse --show-toplevel)\" = {} ] || exit 97\n",
        quote(&c.project)
    )
}
fn codex_result() -> String {
    format!(
        r#"out=
while [ $# -gt 0 ]; do if [ "$1" = -o ] && [ $# -gt 1 ]; then out=$2; fi; shift; done
[ -n "$out" ] || exit 97
/bin/cat {} > "$out"
/bin/cat {}
exit 0
"#,
        quote(&fixture("codex-red-last-message.txt")),
        quote(&fixture("codex-red-events.jsonl"))
    )
}
fn green_file() -> &'static str {
    "mkdir -p 'crates/demo/src'\nprintf 'green body 9431\\n' > 'crates/demo/src/green.rs'\n"
}
fn prepare(c: &Case, kind: &str) {
    c.init();
    c.script("gh", &format!("{}exit 97\n", record(c, "gh")));
    let config = include_str!("fixtures/shipcraft.toml");
    let config = if kind == "codex" {
        config
            .lines()
            .map(|l| {
                if l.starts_with("green = ") {
                    "green = { agent = \"codex\", model = \"gpt-6.1-sol\", effort = \"medium\" }"
                } else {
                    l
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        config.into()
    };
    c.write(".shipcraft.toml", &config);
    c.write(ITEM, include_str!("fixtures/item-002-rounds-and-sha.md"));
    c.write(
        ".shipcraft/briefs/red.md",
        include_str!("fixtures/brief-red.md"),
    );
    c.write(
        ".shipcraft/briefs/green.md",
        include_str!("fixtures/brief-green.md"),
    );
    c.write(".gitignore", "ignored/\n");
    c.git(&["add", "--all"]);
    c.git(&["commit", "-m", "baseline"]);
    c.script(
        "shipcraft",
        &format!(
            r#"{}case "$1" in
status)
  if [ -f '{}' ] && /usr/bin/cmp -s '{}' {}; then /bin/cat {}; else /bin/cat {}; fi ;;
red)
  mkdir -p '.shipcraft/locks'
  /bin/cp {} '{}'
  /bin/cat {}
  /bin/cat {} >&2 ;;
*) exit 97 ;;
esac
"#,
            record(c, "shipcraft"),
            LOCK,
            LOCK,
            quote(&fixture("lock-open.json")),
            quote(&fixture("status-open-lock.txt")),
            quote(&fixture("status.txt")),
            quote(&fixture("lock-open.json")),
            LOCK,
            quote(&fixture("red-stdout.txt")),
            quote(&fixture("red-stderr.txt"))
        ),
    );
    let codex_green = if kind == "codex" {
        format!("{}{}", green_file(), codex_result())
    } else {
        "exit 97\n".into()
    };
    c.script(
        "codex",
        &format!(
            r#"{}{}case "$*" in
*'You are the GREEN session.'*)
{};;
esac
mkdir -p 'crates/demo/tests'
printf 'RED test\n' > 'crates/demo/tests/red case.rs'
{}
"#,
            git_guard(c),
            agent_record(c, "codex"),
            codex_green,
            codex_result()
        ),
    );
    let mut claude = agent_record(c, "claude");
    if kind == "codex" {
        claude.push_str("exit 97\n");
    } else {
        claude = format!("{}{}", git_guard(c), claude);
        if kind != "nothing" {
            claude.push_str(green_file());
            claude.push_str("git add --all || exit 97\ngit commit -q -m 'feat: GREEN by the fake claude' || exit 97\n");
            if kind == "closed" {
                claude.push_str(&format!("/bin/cp {} '{}'\ngit add -- '{}' || exit 97\ngit commit -q -m 'chore(shipcraft): close lock 66a3beb6a1da' || exit 97\n",quote(&fixture("lock-closed.json")),LOCK,LOCK));
            }
        }
        claude.push_str(&format!(
            "/bin/cat {}\nexit 0\n",
            quote(&fixture("claude-green-result.json"))
        ));
    }
    c.script("claude", &claude);
    if kind == "codex" {
        let hook = c.root.join("hooks/post-commit");
        fs::write(
            &hook,
            format!(
                r#"#!/bin/sh
[ "$(pwd -P)" = {} ] || exit 97
{}[ "$(git log -1 --format=%s)" = 'feat: GREEN for item 002' ] || exit 0
/usr/bin/cmp -s '{}' {} || exit 0
/bin/cp {} '{}' || exit 97
git add -- '{}' || exit 97
git commit -q -m 'chore(shipcraft): close lock 66a3beb6a1da' || exit 97
"#,
                quote(&c.project),
                git_guard(c),
                LOCK,
                quote(&fixture("lock-open.json")),
                quote(&fixture("lock-closed.json")),
                LOCK,
                LOCK
            ),
        )
        .unwrap();
        fs::set_permissions(hook, fs::Permissions::from_mode(0o755)).unwrap();
    }
}
fn invoke(c: &Case) -> Output {
    c.clean_command(Path::new(BIN), &c.project)
        .env("PATH", c.child_path())
        .args(["run", c.project.to_str().unwrap(), "002"])
        .output()
        .unwrap()
}
fn red_lines() -> Vec<String> {
    vec![
        "orq: item 002: CI and review rounds, tied to the commit SHA (0.1 Pilot)".into(),
        format!("orq: branch {BRANCH} created from main"),
        "orq: red started: codex (gpt-6.1-sol, effort medium)".into(),
        "orq: red ended: exit 0".into(),
        format!("orq: shipcraft red: locked {LOCK}"),
        "orq: commit: test: RED for item 002".into(),
        format!("orq: red committed: lock {LOCK}"),
    ]
}
fn prepare_repair(c: &Case, refuse: bool) {
    prepare(c, "codex");
    c.script(
        "codex",
        &format!(
            r#"{}{}
last=
for arg do last=$arg; done
case "$last" in
*'repairing a locked test'*)
 [ ! -e 'crates/demo/src/green.rs' ] && [ ! -e 'orq-wrong-test.json' ] || exit 97
 printf '%s' "$last" > {}
 printf 'RED test repaired\n' > 'crates/demo/tests/red case.rs'
 {};;
*'You are the GREEN session.'*)
 if [ ! -e {} ]; then
  {}
  printf '%s' '{{"test":"demo::red_case","reason":"The item says 4."}}' > orq-wrong-test.json
  touch {}
 else
  [ -f 'crates/demo/src/green.rs' ] && [ ! -e orq-wrong-test.json ] || exit 97
 fi
 {};;
*)
 mkdir -p 'crates/demo/tests'
 printf 'RED test\n' > 'crates/demo/tests/red case.rs'
 {};;
esac
"#,
            git_guard(c),
            agent_record(c, "codex"),
            quote(&c.root.join("repair.prompt")),
            codex_result(),
            quote(&c.root.join("green1")),
            green_file(),
            quote(&c.root.join("green1")),
            codex_result(),
            codex_result()
        ),
    );
    let redo = if refuse {
        format!(
            "printf '%s\\n' {} >&2\nexit 1\n",
            shell_quote(&redo_refusal())
        )
    } else {
        format!(
            "/bin/cp {} '{}'\nprintf '%s\\n' {}\n",
            quote(&fixture("lock-redone.json")),
            LOCK,
            shell_quote(&redo_output())
        )
    };
    c.script(
        "shipcraft",
        &format!(
            r#"{}case "$1" in
status)
 if [ -f '{}' ] && ! /usr/bin/cmp -s '{}' {}; then /bin/cat {}; else /bin/cat {}; fi ;;
red)
 if [ "${{2:-}}" = --redo ]; then
  {}
 else
  mkdir -p '.shipcraft/locks'
  /bin/cp {} '{}'
  /bin/cat {}
  /bin/cat {} >&2
 fi ;;
*) exit 97 ;;
esac
"#,
            record(c, "shipcraft"),
            LOCK,
            LOCK,
            quote(&fixture("lock-closed.json")),
            quote(&fixture("status-open-lock.txt")),
            quote(&fixture("status.txt")),
            redo,
            quote(&fixture("lock-open.json")),
            LOCK,
            quote(&fixture("red-stdout.txt")),
            quote(&fixture("red-stderr.txt"))
        ),
    );
    let hook = c.root.join("hooks/post-commit");
    fs::write(
        &hook,
        format!(
            r#"#!/bin/sh
{}[ "$(git log -1 --format=%s)" = 'feat: GREEN for item 002' ] || exit 0
/usr/bin/cmp -s '{}' {} && exit 0
/bin/cp {} '{}' || exit 97
git add -- '{}' || exit 97
git commit -q -m 'chore(shipcraft): close lock 66a3beb6a1da' || exit 97
"#,
            git_guard(c),
            LOCK,
            quote(&fixture("lock-closed.json")),
            quote(&fixture("lock-closed.json")),
            LOCK,
            LOCK
        ),
    )
    .unwrap();
    fs::set_permissions(hook, fs::Permissions::from_mode(0o755)).unwrap();
}
fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}
fn redo_refusal() -> String {
    format!(
        "shipcraft refused: the suite no longer has case(s) of lock {LOCK}: t::b\nWhy: a redo repairs the RED's tests and keeps its contract: every case it locked stays locked\nNext: keep every locked case in the suite and run `shipcraft red --redo` again; a repair that drops or renames a case means rewriting the branch's history"
    )
}
fn redo_output() -> String {
    format!(
        "shipcraft: red compared with main (origin/HEAD is missing)\nshipcraft: red ran every suite: case without file\nshipcraft: controls: 0 passing case(s) of the changed test files; the hook runs them too\nshipcraft: RED redone at {LOCK}: 2 file(s), 2 case(s), 2 failing: t::a, t::b\nshipcraft: cases added: none\nshipcraft: cases no longer failing at RED: none\nshipcraft: cases newly failing at RED: none\nshipcraft: commit the lock with the repaired tests, and nothing else; the hook checks the redo commit.\nshipcraft: next: the GREEN, in a new session ([roles] green not set)"
    )
}
fn report_path(c: &Case) -> String {
    c.project
        .join(".git/orq/items/002/wrong-test/green-1.json")
        .display()
        .to_string()
}
fn journal(c: &Case) -> Vec<serde_json::Value> {
    fs::read_to_string(c.project.join(".git/orq/journal.jsonl"))
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}
fn stash_id(stdout: &str) -> String {
    let line = stdout
        .lines()
        .find(|l| l.starts_with("orq: set aside: stash "))
        .expect("set-aside progress line");
    let id = line
        .strip_prefix("orq: set aside: stash ")
        .unwrap()
        .split(';')
        .next()
        .unwrap();
    assert_eq!(id.len(), 40);
    assert!(id.bytes().all(|b| b.is_ascii_hexdigit()));
    id.into()
}

use std::os::unix::process::CommandExt;
use std::process::{Child, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};
const POLL: Duration = Duration::from_millis(50);
fn pid_at(path: &Path) -> Option<u32> {
    let s = fs::read_to_string(path).ok()?;
    s.strip_suffix('\n')?.parse().ok().filter(|p| *p > 1)
}
fn kill(c: &Case, args: &[&str]) -> bool {
    c.clean_command(Path::new("/bin/kill"), &c.project)
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}
struct Guard<'a> {
    c: &'a Case,
    child: Child,
    reaped: bool,
    agents: Vec<u32>,
    retired: Vec<u32>,
}
impl<'a> Guard<'a> {
    fn start(c: &'a Case) -> Self {
        let child = c
            .clean_command(Path::new(BIN), &c.project)
            .env("PATH", c.child_path())
            .env("TMPDIR", c.root.join("tmp"))
            .args(["run", c.project.to_str().unwrap(), "002"])
            .stdout(fs::File::create(c.root.join("stdout")).unwrap())
            .stderr(fs::File::create(c.root.join("stderr")).unwrap())
            .process_group(0)
            .spawn()
            .unwrap();
        Self {
            c,
            child,
            reaped: false,
            agents: vec![],
            retired: vec![],
        }
    }
    fn running(&mut self, label: &str) {
        match self.child.try_wait().expect("try_wait orq") {
            None => {}
            Some(status) => {
                self.reaped = true;
                panic!("{label}: orq exited early: {status}");
            }
        }
    }
    fn ready(&mut self, name: &str) -> u32 {
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            self.running(name);
            if let Some(pid) = pid_at(&self.c.root.join(format!("{name}.ready"))) {
                if name != "shipcraft" {
                    self.agents.push(pid);
                }
                return pid;
            }
            assert!(Instant::now() < deadline, "{name}: ready deadline");
            thread::sleep(POLL);
        }
    }
    fn signal(&mut self, signal: &str, group: bool) {
        self.running(signal);
        let pid = self.child.id();
        let target = if group {
            format!("-{pid}")
        } else {
            pid.to_string()
        };
        let args = if group {
            vec!["-s", signal, "--", &target]
        } else {
            vec!["-s", signal, &target]
        };
        assert!(kill(self.c, &args), "send {signal}");
    }
    fn finish(
        &mut self,
        deadline: Instant,
        kill_own_group: bool,
    ) -> (ExitStatus, String, String, Instant) {
        let status = loop {
            if let Some(status) = self.child.try_wait().expect("try_wait orq") {
                self.reaped = true;
                // The no-session fake still owns this group: kill before any assertion.
                if kill_own_group {
                    kill(
                        self.c,
                        &["-s", "KILL", "--", &format!("-{}", self.child.id())],
                    );
                }
                break status;
            }
            assert!(Instant::now() < deadline, "orq exit deadline");
            thread::sleep(POLL);
        };
        let exited = Instant::now();
        // Files avoid waiting on pipes still held by an orphan in a failing RED.
        let stdout = fs::read_to_string(self.c.root.join("stdout")).unwrap();
        let stderr = fs::read_to_string(self.c.root.join("stderr")).unwrap();
        (status, stdout, stderr, exited)
    }
    fn gone(&mut self, pid: u32, exited: Instant) {
        loop {
            if !kill(self.c, &["-0", &pid.to_string()]) {
                self.agents.retain(|p| *p != pid);
                self.retired.push(pid);
                return;
            }
            assert!(
                exited.elapsed() < Duration::from_secs(5),
                "agent pid {pid} remains"
            );
            thread::sleep(POLL);
        }
    }
}
impl Drop for Guard<'_> {
    fn drop(&mut self) {
        if !self.reaped {
            kill(
                self.c,
                &["-s", "KILL", "--", &format!("-{}", self.child.id())],
            );
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
        // Also discover a ready record written just as a readiness assertion failed.
        for name in ["codex", "claude"] {
            if let Some(pid) = pid_at(&self.c.root.join(format!("{name}.ready")))
                && !self.retired.contains(&pid)
                && !self.agents.contains(&pid)
            {
                self.agents.push(pid);
            }
        }
        for pid in &self.agents {
            kill(self.c, &["-s", "KILL", "--", &format!("-{pid}")]);
        }
    }
}
fn normal_refusal(signal: &str, session: Option<(&str, &str)>, branch: bool) -> String {
    let why = match session {
        Some((phase, agent)) => format!(
            "orq got {signal} during the {phase} session ({agent}) and stopped that session's process group"
        ),
        None => format!("orq got {signal} while no agent session ran"),
    };
    let next = if branch {
        format!(
            "set aside the session's files (git stash push --include-untracked), then git switch main && git branch -D {BRANCH} to start over (this drops any commit on {BRANCH}), or finish the item by hand on {BRANCH}"
        )
    } else {
        "run orq run again; if it refuses because the item's branch exists, follow its Next line"
            .into()
    };
    format!("orq refused: orq run was interrupted\nWhy: {why}\nNext: {next}\n")
}
fn signal_next(branch: &str, stash: Option<&str>, repaired: Option<&str>, report: &str) -> String {
    match (stash, repaired) {
        (Some(s), None) => format!(
            "the GREEN's work is in stash {s} and its report in {report}; the repair RED's changes, if any, are in the working tree; finish the repair by hand on {branch} as AGENTS.md says (fix the test from the report, run shipcraft red --redo and commit the test with the lock), then run orq run again: once a redo commit of the lock is at HEAD and the tree is clean, it restores {s} and starts a new GREEN; in any other state it refuses, and {s} keeps the GREEN's work until you git stash apply {s} yourself"
        ),
        (None, None) => format!(
            "orq recorded no stash of the GREEN's work (if git stash list shows an entry on {branch} whose message ends \"set aside for a wrong-test repair\", that entry is it), and its report is in {report}; the repair RED's changes, if any, are in the working tree; finish the repair by hand on {branch} as AGENTS.md says (fix the test from the report, run shipcraft red --redo and commit the test with the lock), then run orq run again: once a redo commit of the lock is at HEAD and the tree is clean, it starts a new GREEN; in any other state it refuses"
        ),
        (Some(s), Some(h)) => format!(
            "the repair commit {h} is on {branch}, and orq was restoring stash {s}; the GREEN's report is in {report}; if git stash list still shows {s} and git status is clean, run orq run again: it restores {s} and starts a new GREEN; otherwise the restore ran: do not stash the working tree; check git status, drop the entry once its changes are in the tree (git stash drop stash@{{<n>}} with the n git stash list shows for it), finish the GREEN by hand (its commit closes the lock) and open the PR with shipcraft pr"
        ),
        (None, Some(h)) => format!(
            "the repair commit {h} is on {branch}, and the GREEN's report is in {report}; run orq run again: it starts a new GREEN from the repair commit"
        ),
    }
}

fn edit_codex(c: &Case, from: &str, to: &str) {
    let path = c.root.join("bin/codex");
    let s = fs::read_to_string(&path).unwrap();
    assert!(s.contains(from), "missing fake branch: {from}");
    fs::write(path, s.replace(from, to)).unwrap();
}
fn unreadable(c: &Case, ignored: bool) {
    prepare_repair(c, false);
    if ignored {
        c.write(".gitignore", "ignored/\norq-wrong-test.json\n");
        c.git(&["add", ".gitignore"]);
        c.git(&["commit", "-m", "ignore report"]);
    }
    let from = "  printf '%s' '{\"test\":\"demo::red_case\",\"reason\":\"The item says 4.\"}' > orq-wrong-test.json";
    edit_codex(
        c,
        from,
        "  git add crates/demo/src/green.rs || exit 97\n  git commit -q -m 'feat: GREEN for item 002' || exit 97\n  printf '[]' > orq-wrong-test.json",
    );
    let first = invoke(c);
    assert_eq!(first.status.code(), Some(1), "{first:?}");
    assert_eq!(
        text(&first.stderr),
        format!(
            "orq refused: the green session left orq-wrong-test.json, and orq cannot read it (codex, exit 0)\nWhy: orq-wrong-test.json is not a JSON object with the strings test and reason; orq commits no GREEN that left a report\nNext: read the file and the session's final message above; repair the test as AGENTS.md says, or remove the file and start the GREEN again by hand on {BRANCH}\n"
        )
    );
    let rows = journal(c);
    assert_eq!(rows.last().unwrap()["phase"], "green");
    assert_eq!(rows.last().unwrap()["attempt"], 1);
    assert_eq!(rows.last().unwrap()["result"], "refused");
    assert_eq!(
        c.git(&["status", "--porcelain"]),
        if ignored {
            ""
        } else {
            "?? orq-wrong-test.json"
        }
    );
    let calls = fs::read_to_string(c.root.join("shipcraft.calls")).unwrap();
    let second = invoke(c);
    assert_eq!(second.status.code(), Some(1), "{second:?}");
    let root = c.project.display();
    assert_eq!(
        text(&second.stderr),
        format!(
            "orq refused: item 002 has orq-wrong-test.json at the top of {root}, and its lock closed on {BRANCH}\nWhy: orq-wrong-test.json is not a JSON object with the strings test and reason; orq opens no PR for a GREEN that left a report\nNext: read {root}/orq-wrong-test.json; as AGENTS.md says after a GREEN commit, repair the test by hand on {BRANCH}, or open the new RED on a new branch; orq never rewrites {BRANCH}; never set the file aside with git stash: orq would no longer see it and would open the PR; if the locked tests are right after all and no commit holds the file, move it out of the checkout and run orq run again\n"
        )
    );
    assert!(
        !text(&second.stdout)
            .lines()
            .any(|l| l.starts_with("orq: resuming")
                || l.starts_with("orq: shipcraft pr started")
                || l.starts_with("orq: green started"))
    );
    let after = fs::read_to_string(c.root.join("shipcraft.calls")).unwrap();
    assert!(!after[calls.len()..].lines().any(|l| l == "pr"));
    assert_eq!(journal(c), rows);
    assert_eq!(
        fs::read_to_string(c.root.join("codex.runs")).unwrap(),
        "run\nrun\n"
    );
    assert_eq!(
        fs::read_to_string(c.project.join("orq-wrong-test.json")).unwrap(),
        "[]"
    );
}
#[test] // criterion 13
fn committed_green_unreadable_untracked_report_refuses_restart_before_dirty_rule() {
    unreadable(&Case::new("038-untracked"), false);
}
#[test] // criterion 14
fn committed_green_unreadable_ignored_report_refuses_restart_before_pr() {
    unreadable(&Case::new("038-ignored"), true);
}
#[test] // criterion 15: passing control for fac3229
fn staged_report_repairs_end_to_end_and_never_enters_a_commit() {
    let c = Case::new("038-staged-cli");
    prepare_repair(&c, false);
    edit_codex(&c, "  touch ", "  git add -A || exit 97\n  touch ");
    let out = invoke(&c);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(
        text(&out.stderr),
        format!(
            "orq refused: shipcraft pr failed\nWhy: exit 97\nNext: check gh pr view {BRANCH} (shipcraft pr may have pushed the branch and opened its PR), fix what failed, then run shipcraft pr on {BRANCH} again and merge the PR yourself\n"
        )
    );
    let stdout = text(&out.stdout);
    let stash = stash_id(stdout);
    let kept = report_path(&c);
    let lines = [
        "orq: green reported a wrong test: demo::red_case".into(),
        format!("orq: set aside: stash {stash}; report kept at {kept}"),
        format!("orq: restored: stash {stash}"),
        "orq: green started: codex (gpt-6.1-sol, effort medium)".into(),
        "orq: commit: feat: GREEN for item 002".into(),
        format!("orq: green committed: lock {LOCK} closed"),
    ];
    let mut remaining = stdout;
    for line in lines {
        let at = remaining.find(&line).unwrap();
        remaining = &remaining[at + line.len()..];
    }
    for commit in c.git(&["rev-list", "main..HEAD"]).lines() {
        assert!(
            !c.git(&["ls-tree", "-r", "--name-only", commit])
                .lines()
                .any(|p| p == "orq-wrong-test.json")
        );
    }
    assert_eq!(c.git(&["stash", "list"]), "");
    assert_eq!(c.git(&["status", "--porcelain"]), "");
    assert_eq!(
        fs::read_to_string(c.root.join("codex.runs")).unwrap(),
        "run\nrun\nrun\nrun\n"
    );
    assert_eq!(
        fs::read_to_string(kept).unwrap(),
        r#"{"test":"demo::red_case","reason":"The item says 4."}"#
    );
}
fn prepare_signal(c: &Case, mode: u8) {
    prepare_repair(c, false);
    fs::create_dir(c.root.join("tmp")).unwrap();
    let wait = format!(
        "printf '%s\\n' \"$$\" > {}\n exec /bin/sleep 300\n",
        quote(&c.root.join("codex.ready"))
    );
    if mode == 1 {
        edit_codex(c, " else\n  [ -f", &format!(" else\n  {wait}  [ -f"));
    } else {
        edit_codex(
            c,
            " printf '%s' \"$last\" >",
            &format!(" {wait} printf '%s' \"$last\" >"),
        );
    }
    if mode == 2 {
        edit_codex(c, green_file(), "");
    }
}
fn stop_repair(c: &Case) -> (String, String) {
    let mut guard = Guard::start(c);
    let pid = guard.ready("codex");
    guard.signal("INT", false);
    let (status, stdout, stderr, exited) =
        guard.finish(Instant::now() + Duration::from_secs(15), false);
    assert_eq!(status.code(), Some(130));
    guard.gone(pid, exited);
    (stdout, stderr)
}
#[test] // criterion 16
fn signal_in_repair_names_stash_and_report_and_restart_preserves_both() {
    let c = Case::new("038-signal");
    prepare_signal(&c, 0);
    let (stdout, stderr) = stop_repair(&c);
    let stash = stash_id(&stdout);
    let kept = report_path(&c);
    let red = c.git(&["rev-parse", "HEAD"]);
    let mut expected = red_lines();
    expected.extend([
        "orq: green started: codex (gpt-6.1-sol, effort medium)".into(),
        "orq: green ended: exit 0".into(),
        "orq: green reported a wrong test: demo::red_case".into(),
        format!("orq: set aside: stash {stash}; report kept at {kept}"),
        "orq: repair red started: codex (gpt-6.1-sol, effort medium)".into(),
    ]);
    assert_eq!(stdout, format!("{}\n", expected.join("\n")));
    assert_eq!(
        stderr,
        format!(
            "orq refused: orq run was interrupted\nWhy: orq got SIGINT during the red session (codex) of the wrong-test repair and stopped that session's process group\nNext: {}\n",
            signal_next(BRANCH, Some(&stash), None, &kept)
        )
    );
    let rows = journal(&c);
    let start = &rows[rows.len() - 2];
    assert_eq!(start["phase"], "red");
    assert_eq!(start["attempt"], 2);
    assert_eq!(start["kind"], "start");
    assert_eq!(start["repair"], serde_json::json!({"stash":stash}));
    let end = rows.last().unwrap();
    assert_eq!(end["phase"], "red");
    assert_eq!(end["attempt"], 2);
    assert_eq!(end["result"], "interrupted");
    let sub = format!("On {BRANCH}: orq: item 002 green 1 set aside for a wrong-test repair");
    let entries = c.git(&["stash", "list", "--format=%H%x09%gs"]);
    assert_eq!(entries, format!("{stash}\t{sub}"));
    assert_eq!(c.git(&["status", "--porcelain"]), "");
    let next = format!(
        "the GREEN's work is in stash {stash} (\"{sub}\" in git stash list), and its report in {kept}; finish the repair by hand on {BRANCH} as AGENTS.md says: fix the test from the report, never from the GREEN's code, run shipcraft red --redo and commit the test with the lock (a repair that renames or drops a case, or changes a stub, takes shipcraft red --replace --reason '<why>' instead: git add both lock paths it prints with the tests and stubs, and put the line it prints in the commit body; a report that the interface is wrong needs the item file's interface fixed first, and the corrected interface in the new RED's and GREEN's prompts); then either git stash apply {stash} (it works wherever the entry is in git stash list), git stash drop that entry and finish the GREEN by hand (its commit closes the lock) and open the PR with shipcraft pr, or run orq run again: it restores {stash} and starts a new GREEN from the repair commit"
    );
    let out = invoke(&c);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        text(&out.stderr),
        format!(
            "orq refused: item 002 stopped in a wrong-test repair on {BRANCH}\nWhy: green attempt 1 reported demo::red_case as a wrong test, and no redo commit followed {red}; orq does not resume a repair before its redo commit\nNext: {next}\n"
        )
    );
    assert_eq!(journal(&c), rows);
    assert_eq!(c.git(&["stash", "list", "--format=%H%x09%gs"]), entries);
}
#[test] // criterion 17: passing boundary control
fn signal_after_restore_uses_ordinary_green_refusal_without_stash() {
    let c = Case::new("038-forget");
    prepare_signal(&c, 1);
    let (stdout, stderr) = stop_repair(&c);
    let stash = stash_id(&stdout);
    assert!(stdout.ends_with(&format!(
        "orq: restored: stash {stash}\norq: green started: codex (gpt-6.1-sol, effort medium)\n"
    )));
    assert_eq!(
        stderr,
        normal_refusal("SIGINT", Some(("green", "codex")), true)
    );
}
#[test] // criterion 18
fn signal_in_repair_with_nothing_stashed_still_names_report() {
    let c = Case::new("038-no-stash");
    prepare_signal(&c, 2);
    let (stdout, stderr) = stop_repair(&c);
    let kept = report_path(&c);
    assert!(stdout.ends_with(&format!("orq: set aside: nothing to stash; report kept at {kept}\norq: repair red started: codex (gpt-6.1-sol, effort medium)\n")));
    assert_eq!(
        stderr,
        format!(
            "orq refused: orq run was interrupted\nWhy: orq got SIGINT during the red session (codex) of the wrong-test repair and stopped that session's process group\nNext: {}\n",
            signal_next(BRANCH, None, None, &kept)
        )
    );
    assert_eq!(c.git(&["stash", "list"]), "");
}
