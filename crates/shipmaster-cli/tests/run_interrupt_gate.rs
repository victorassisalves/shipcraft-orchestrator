include!("fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
#[allow(dead_code)]
#[path = "fixtures/write_set.rs"]
mod write_set;
use std::fs;
use std::io::{PipeReader, PipeWriter, Write};
use std::os::unix::{fs::PermissionsExt, process::CommandExt};
use std::path::{Path, PathBuf};
use std::process::{Child, ExitStatus, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use support::*;

const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));
const LOCK: &str = ".shipcraft/locks/66a3beb6a1da.json";
const BRANCH: &str = "item/002-rounds-and-sha";
const POLL: Duration = Duration::from_millis(50);
const ITEM: &str = concat!(
    me!(),
    ": item 002: CI and review rounds, tied to the commit SHA (0.1 Pilot)"
);
const BRANCH_LINE: &str = concat!(me!(), ": branch item/002-rounds-and-sha created from main");
const RED_STARTED: &str = concat!(me!(), ": red started: codex (gpt-6.1-sol, effort medium)");
const RED_ENDED: &str = concat!(me!(), ": red ended: exit 0");

fn hold(c: &Case, name: &str) -> String {
    format!(
        r#"printf '%s\n' "$$" > {}
n=0
while [ ! -f {} ]; do
    n=$((n + 1)); [ "$n" -le 600 ] || exit 97
    /bin/sleep 0.05
done
"#,
        quote(&c.root.join(format!("{name}.ready"))),
        quote(&c.root.join("release"))
    )
}
fn script(c: &Case, name: &str, body: &str, worktree: bool) {
    let path = c.root.join("bin").join(name);
    let guard = if name == "git" {
        String::new()
    } else if worktree {
        format!(
            "p=$(pwd -P)\n[ \"$p\" = {} ] || [ \"$p\" = {} ] || exit 97\n",
            quote(&c.project),
            quote(&worktree_path(c))
        )
    } else {
        format!("[ \"$(pwd -P)\" = {} ] || exit 97\n", quote(&c.project))
    };
    fs::write(&path, format!("#!/bin/sh\n{guard}{body}\n")).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}
fn worktree_path(c: &Case) -> PathBuf {
    PathBuf::from(format!("{}.orq/item-002", c.project.display()))
}

// Each mode holds precisely the call that is in flight when SIGTERM arrives.
fn prepare(c: &Case, mode: &str) {
    c.init();
    for (path, content) in [
        (".shipcraft.toml", include_str!("fixtures/shipcraft.toml")),
        (
            "docs/items/item-002-rounds-and-sha.md",
            include_str!("fixtures/item-002-rounds-and-sha.md"),
        ),
        (
            ".shipcraft/briefs/red.md",
            include_str!("fixtures/brief-red.md"),
        ),
        (
            ".shipcraft/briefs/green.md",
            include_str!("fixtures/brief-green.md"),
        ),
        (".gitignore", "ignored/\n"),
    ] {
        c.write(path, content);
    }
    c.git(&["add", "--all"]);
    c.git(&["commit", "-m", "baseline"]);
    fs::create_dir(c.root.join("tmp")).unwrap();
    let worktree = mode == "worktree";
    let status_hold = if mode == "status" {
        format!(
            "if [ ! -f {} ]; then touch {}; {} /bin/sleep 0.3; fi\n",
            quote(&c.root.join("status.once")),
            quote(&c.root.join("status.once")),
            hold(c, "shipcraft")
        )
    } else {
        String::new()
    };
    let red = if matches!(mode, "red" | "worktree") {
        format!(
            "mkdir -p .shipcraft/locks\n/bin/cp {} '{LOCK}'\n/bin/cat {}\n/bin/cat {} >&2\n{}",
            quote(&fixture("lock-open.json")),
            quote(&fixture("red-stdout.txt")),
            quote(&fixture("red-stderr.txt")),
            hold(c, "shipcraft")
        )
    } else {
        "exit 97".into()
    };
    script(
        c,
        "shipcraft",
        &format!(
            r#"printf '%s\n' "$@" >> {}
case "$1" in
status)
{status_hold}if [ -f '{LOCK}' ] && /usr/bin/cmp -s '{LOCK}' {}; then /bin/cat {}; else /bin/cat {}; fi ;;
red) {red} ;;
*) exit 97 ;;
esac
"#,
            quote(&c.root.join("shipcraft.calls")),
            quote(&fixture("lock-open.json")),
            quote(&fixture("status-open-lock.txt")),
            quote(&fixture("status.txt"))
        ),
        worktree,
    );
    let mut codex = format!(
        "printf 'run\\n' >> {}\nmkdir -p crates/demo/tests\nprintf 'RED test\\n' > 'crates/demo/tests/red case.rs'\n",
        quote(&c.root.join("codex.runs"))
    );
    if matches!(mode, "lsread" | "diffread") {
        codex.push_str(&format!(
            "mkdir -p .shipcraft/locks\n/bin/cp {} '{LOCK}'\n",
            quote(&fixture("lock-open.json"))
        ));
    }
    if mode == "diffread" {
        codex.push_str(&format!("git add --all || exit 97\ngit commit -q -m 'test: RED by session' || exit 97\ntouch {}\n", quote(&c.root.join("codex.done"))));
    }
    codex.push_str(&format!(
        r#"out=
while [ $# -gt 0 ]; do if [ "$1" = -o ] && [ $# -gt 1 ]; then out=$2; fi; shift; done
[ -n "$out" ] || exit 97
/bin/cat {} > "$out"
/bin/cat {}
exit 0
"#,
        quote(&fixture("codex-red-last-message.txt")),
        quote(&fixture("codex-red-events.jsonl"))
    ));
    script(c, "codex", &codex, worktree);
    script(
        c,
        "claude",
        &format!(
            "printf 'run\\n' >> {}\nexit 97",
            quote(&c.root.join("claude.runs"))
        ),
        worktree,
    );
    if matches!(mode, "lsread" | "diffread") {
        let gate = if mode == "lsread" {
            format!(
                r#"case " $* " in
*" ls-tree "*"{LOCK}"*)
    if [ ! -f {once} ]; then touch {once}; {hold} fi ;;
esac
"#,
                once = quote(&c.root.join("ls.once")),
                hold = hold(c, "git")
            )
        } else {
            format!(
                r#"if [ -f {} ]; then
case " $* " in
*" diff "*"refs/heads/main...HEAD"*)
    n=0; [ ! -f {count} ] || n=$(/bin/cat {count})
    n=$((n + 1)); printf '%s\n' "$n" > {count}
    if [ "$n" -eq 2 ]; then {hold} fi ;;
esac
fi
"#,
                quote(&c.root.join("codex.done")),
                count = quote(&c.root.join("diff.count")),
                hold = hold(c, "git")
            )
        };
        script(
            c,
            "git",
            &format!(
                "printf '%s\\n' \"$*\" >> {}\n{gate}exec {} \"$@\"\n",
                quote(&c.root.join("git.calls")),
                quote(&c.root.join("tools/git"))
            ),
            false,
        );
    }
}

// No reader runs at any point. Closing the reader during cleanup releases the
// blocked filler with BrokenPipe, including when an assertion unwinds.
struct FullPipe {
    reader: Option<PipeReader>,
    filler: Option<JoinHandle<()>>,
    written: Arc<AtomicUsize>,
}
impl FullPipe {
    fn new() -> (Self, PipeWriter) {
        let (reader, mut writer) = std::io::pipe().unwrap();
        let stderr = writer.try_clone().unwrap();
        let written = Arc::new(AtomicUsize::new(0));
        let progress = Arc::clone(&written);
        let filler = thread::spawn(move || {
            // Single-byte writes leave no spare space for even a short refusal.
            while writer.write_all(b"x").is_ok() {
                progress.fetch_add(1, Ordering::Relaxed);
            }
        });
        (
            Self {
                reader: Some(reader),
                filler: Some(filler),
                written,
            },
            stderr,
        )
    }
    fn wait_until_full(&self, label: &str) {
        let deadline = Instant::now() + Duration::from_secs(30);
        let mut last = 0;
        let mut unchanged_since = Instant::now();
        loop {
            let written = self.written.load(Ordering::Relaxed);
            if written != last {
                last = written;
                unchanged_since = Instant::now();
            } else if written > 0 && unchanged_since.elapsed() >= Duration::from_millis(500) {
                // With no reads, sustained lack of progress means the next
                // one-byte write is blocked. Keep it blocked through orq's exit.
                return;
            }
            assert!(Instant::now() < deadline, "{label}: pipe fill deadline");
            thread::sleep(POLL);
        }
    }
}
impl Drop for FullPipe {
    fn drop(&mut self) {
        drop(self.reader.take());
        if let Some(filler) = self.filler.take() {
            let _ = filler.join();
        }
    }
}

fn journal_interrupted(c: &Case) -> bool {
    fs::read_to_string(c.project.join(".git/orq/journal.jsonl"))
        .ok()
        .and_then(|s| {
            s.lines()
                .last()
                .and_then(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        })
        .is_some_and(|v| v["kind"] == "end" && v["phase"] == "red" && v["result"] == "interrupted")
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
    worktree: bool,
    snap: Option<write_set::Snap>,
}
impl<'a> Guard<'a> {
    fn start(c: &'a Case, stderr: Stdio, worktree: bool) -> Self {
        let mut command = c.clean_command(Path::new(BIN), &c.project);
        command
            .env("PATH", c.child_path())
            .env("TMPDIR", c.root.join("tmp"))
            .args(["run", c.project.to_str().unwrap(), "002"])
            .stdout(fs::File::create(c.root.join("stdout")).unwrap())
            .stderr(stderr)
            .process_group(0);
        if worktree {
            command.arg("--worktree");
        }
        write_set::prepare(&mut command, &c.root);
        let snap = write_set::before(
            &command,
            &c.root,
            &[
                "stdout", "stderr", "release", "*.ready", "*.runs", "*.done", "*.once", "*.count",
                "*.calls",
            ],
        );
        Self {
            snap: Some(snap),
            c,
            child: command.spawn().unwrap(),
            reaped: false,
            worktree,
        }
    }
    fn ready(&mut self, name: &str) {
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                self.reaped = true;
                panic!(
                    "{me} exited before {name} was ready: {status}; stdout: {}; stderr: {:?}",
                    fs::read_to_string(self.c.root.join("stdout")).unwrap(),
                    fs::read_to_string(self.c.root.join("stderr")),
                    me = me!()
                );
            }
            if fs::read_to_string(self.c.root.join(format!("{name}.ready")))
                .is_ok_and(|s| s.trim().parse::<u32>().is_ok_and(|pid| pid > 1))
            {
                return;
            }
            assert!(Instant::now() < deadline, "{name}: ready deadline");
            thread::sleep(POLL);
        }
    }
    fn interrupt(&mut self, attempt_open: bool) -> Instant {
        let sent = Instant::now();
        assert!(kill(self.c, &["-s", "TERM", &self.child.id().to_string()]));
        if attempt_open {
            let deadline = Instant::now() + Duration::from_secs(10);
            while !journal_interrupted(self.c) {
                assert!(Instant::now() < deadline, "watcher did not end the attempt");
                thread::sleep(Duration::from_millis(10));
            }
        }
        fs::write(self.c.root.join("release"), "release\n").unwrap();
        sent
    }
    fn finish(&mut self, deadline: Instant) -> ExitStatus {
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                self.reaped = true;
                assert!(
                    Instant::now() <= deadline,
                    "{me} exit exceeded 3 s",
                    me = me!()
                );
                self.snap.take().unwrap().after();
                return status;
            }
            assert!(
                Instant::now() < deadline,
                "{me} did not exit within 3 s",
                me = me!()
            );
            thread::sleep(POLL);
        }
    }
}
impl Drop for Guard<'_> {
    fn drop(&mut self) {
        kill(
            self.c,
            &["-s", "KILL", "--", &format!("-{}", self.child.id())],
        );
        if !self.reaped {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
        if self.worktree && worktree_path(self.c).exists() {
            self.c.git(&[
                "worktree",
                "remove",
                "--force",
                worktree_path(self.c).to_str().unwrap(),
            ]);
        }
    }
}
fn normal_stdout() -> String {
    format!("{ITEM}\n{BRANCH_LINE}\n{RED_STARTED}\n{RED_ENDED}\n")
}
fn commits(c: &Case, count: &str, subject: &str) {
    assert_eq!(
        c.git(&["rev-list", "--count", &format!("main..{BRANCH}")]),
        count,
        "post-signal commit"
    );
    assert_eq!(c.git(&["log", "-1", "--format=%s", BRANCH]), subject);
}
fn run(mode: &str, blocked: bool) {
    let c = Case::new(&format!(
        "055-{mode}-{}",
        if blocked { "pipe" } else { "file" }
    ));
    prepare(&c, mode);
    let (pipe, stderr) = if blocked {
        let (pipe, writer) = FullPipe::new();
        pipe.wait_until_full(mode);
        (Some(pipe), Stdio::from(writer))
    } else {
        (
            None,
            Stdio::from(fs::File::create(c.root.join("stderr")).unwrap()),
        )
    };
    let mut guard = Guard::start(&c, stderr, mode == "worktree");
    guard.ready(if matches!(mode, "lsread" | "diffread") {
        "git"
    } else {
        "shipcraft"
    });
    let sent = guard.interrupt(mode != "status");
    assert_eq!(
        guard.finish(sent + Duration::from_secs(3)).code(),
        Some(143)
    );
    assert!(
        !c.root.join("claude.runs").exists(),
        "GREEN session started after signal"
    );
    let stdout = fs::read_to_string(c.root.join("stdout")).unwrap();
    match mode {
        "status" => {
            assert_eq!(stdout, "", "progress after signal");
            assert_eq!(c.git(&["branch", "--list", BRANCH]), "");
            assert_eq!(c.git(&["branch", "--show-current"]), "main");
            assert_eq!(
                fs::read_to_string(c.root.join("shipcraft.calls")).unwrap(),
                "status\n"
            );
            assert!(!c.root.join("codex.runs").exists());
        }
        "worktree" => {
            let w = worktree_path(&c);
            let w = w.display();
            let p = c.project.display();
            assert_eq!(
                stdout,
                format!(
                    "{me}: worktree {w} created for {BRANCH} from main\n{ITEM}\n{me}: resuming item 002 at red on {BRANCH}\n{RED_STARTED}\n{RED_ENDED}\n{me}: worktree {w} kept for {BRANCH}; run the Next line's commands in {w}, not in {p} (there, git stash and git reset act on your own work), then go on with {me} run {p} 002 --worktree\n",
                    me = me!()
                )
            );
            commits(&c, "0", "baseline");
            assert_eq!(
                fs::read_to_string(c.root.join("shipcraft.calls")).unwrap(),
                "status\nstatus\nred\n"
            );
            assert!(journal_interrupted(&c));
        }
        _ => {
            assert_eq!(stdout, normal_stdout(), "progress after signal");
            commits(
                &c,
                if mode == "diffread" { "1" } else { "0" },
                if mode == "diffread" {
                    "test: RED by session"
                } else {
                    "baseline"
                },
            );
            assert!(journal_interrupted(&c));
            if mode == "red" {
                assert_eq!(
                    fs::read(c.project.join(LOCK)).unwrap(),
                    fs::read(fixture("lock-open.json")).unwrap()
                );
                assert_eq!(c.git(&["ls-files", "--", LOCK]), "");
                assert_eq!(
                    fs::read_to_string(c.root.join("shipcraft.calls")).unwrap(),
                    "status\nred\n"
                );
            } else {
                let calls = fs::read_to_string(c.root.join("git.calls")).unwrap();
                let last = calls.lines().last().unwrap();
                if mode == "lsread" {
                    assert!(
                        last.contains("ls-tree") && last.contains(LOCK),
                        "new git call after signal: {calls}"
                    );
                } else {
                    assert_eq!(
                        last,
                        "diff --name-only -z --no-renames refs/heads/main...HEAD --"
                    );
                }
                assert_eq!(
                    fs::read_to_string(c.root.join("shipcraft.calls")).unwrap(),
                    "status\n"
                );
            }
        }
    }
    if !blocked {
        assert_eq!(
            fs::read_to_string(c.root.join("stderr")).unwrap(),
            format!(
                "{me} refused: {me} run was interrupted\nWhy: {me} got SIGTERM while no agent session ran\nNext: set aside the session's files (git stash push --include-untracked), then git switch main && git branch -D {BRANCH} to start over (this drops any commit on {BRANCH}), or finish the item by hand on {BRANCH}\n",
                me = me!()
            )
        );
    }
    drop(guard);
    drop(pipe);
}

#[test] // AC 1
fn blocked_stderr_stops_progress_and_commit_after_red_signal() {
    run("red", true);
}
#[test] // AC 2: passing control
fn regular_stderr_keeps_idle_signal_refusal_and_no_commit() {
    run("red", false);
}
#[test] // AC 3
fn git_read_before_commit_starts_no_new_git_after_signal() {
    run("lsread", true);
}
#[test] // AC 4
fn git_read_before_status_starts_no_new_shipcraft_after_signal() {
    run("diffread", true);
}
#[test] // AC 5
fn status_signal_starts_no_branch_or_session() {
    run("status", true);
}
#[test] // AC 6
fn worktree_red_signal_leaves_no_commit() {
    run("worktree", true);
}
