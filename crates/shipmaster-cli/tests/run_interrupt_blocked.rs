include!("fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;

use std::fs;
use std::io::{PipeReader, PipeWriter, Write};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, ExitStatus, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use support::*;

const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));
const LOCK: &str = ".shipcraft/locks/66a3beb6a1da.json";
const POLL: Duration = Duration::from_millis(50);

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
fn ready(c: &Case, name: &str) -> String {
    format!(
        "printf '%s\\n' \"$$\" > {}\n",
        quote(&c.root.join(format!("{name}.ready")))
    )
}
fn waiting(c: &Case, agent: &str) -> String {
    let setup = format!(
        "( /bin/sleep 3; printf late > {} ) &\n",
        quote(&c.root.join(format!("{agent}.marker")))
    );
    format!("{setup}{}exec /bin/sleep 300\n", ready(c, agent))
}
// Both modes install all three fakes, as in run_interrupt.rs.
fn prepare(c: &Case, mode: &str) {
    c.init();
    c.write(".shipcraft.toml", include_str!("fixtures/shipcraft.toml"));
    c.write(
        "docs/items/item-002-rounds-and-sha.md",
        include_str!("fixtures/item-002-rounds-and-sha.md"),
    );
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
    fs::create_dir(c.root.join("tmp")).unwrap();
    let status = if mode == "status" {
        format!("{}exec /bin/sleep 60", ready(c, "shipcraft"))
    } else {
        format!(
            "if [ -f '{LOCK}' ] && /usr/bin/cmp -s '{LOCK}' {}; then /bin/cat {}; else /bin/cat {}; fi",
            quote(&fixture("lock-open.json")),
            quote(&fixture("status-open-lock.txt")),
            quote(&fixture("status.txt"))
        )
    };
    c.script(
        "shipcraft",
        &format!(
            "{}{}case \"$1\" in\nstatus) {status} ;;\nred) exit 97 ;;\n*) exit 97 ;;\nesac\n",
            git_guard(c),
            record(c, "shipcraft")
        ),
    );
    let codex = if mode == "status" {
        "exit 97\n".into()
    } else {
        format!(
            "mkdir -p 'crates/demo/tests'\nprintf 'RED test\\n' > 'crates/demo/tests/red case.rs'\n{}",
            waiting(c, "codex")
        )
    };
    c.script(
        "codex",
        &format!("{}{}{codex}", git_guard(c), agent_record(c, "codex")),
    );
    c.script(
        "claude",
        &format!("{}{}exit 97\n", git_guard(c), agent_record(c, "claude")),
    );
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
    idle: bool,
    idle_cleaned: bool,
    codex_retired: bool,
}
impl<'a> Guard<'a> {
    fn start(c: &'a Case, stderr: PipeWriter, idle: bool) -> Self {
        let child = c
            .clean_command(Path::new(BIN), &c.project)
            .env("PATH", c.child_path())
            .env("TMPDIR", c.root.join("tmp"))
            .args(["run", c.project.to_str().unwrap(), "002"])
            .stdout(fs::File::create(c.root.join("stdout")).unwrap())
            .stderr(stderr)
            .process_group(0)
            .spawn()
            .unwrap();
        Self {
            c,
            child,
            reaped: false,
            idle,
            idle_cleaned: false,
            codex_retired: false,
        }
    }
    fn running(&mut self, label: &str) {
        if let Some(status) = self.child.try_wait().expect(concat!("try_wait ", me!())) {
            self.reaped = true;
            panic!("{label}: {me} exited early: {status}", me = me!());
        }
    }
    fn ready(&mut self, name: &str) -> u32 {
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            self.running(name);
            if let Some(pid) = pid_at(&self.c.root.join(format!("{name}.ready"))) {
                return pid;
            }
            assert!(Instant::now() < deadline, "{name}: ready deadline");
            thread::sleep(POLL);
        }
    }
    fn signal(&mut self, signal: &str, label: &str) -> Instant {
        self.running(label);
        let sent = Instant::now();
        assert!(
            kill(self.c, &["-s", signal, &self.child.id().to_string()]),
            "{label}: send {signal}"
        );
        sent
    }
    fn clean_idle(&mut self) {
        if self.idle && !self.idle_cleaned {
            // The fake's exec sleep still owns this group, as in AC 9.
            // Kill both the recorded leftover and the group before assertions.
            if let Some(pid) = pid_at(&self.c.root.join("shipcraft.ready")) {
                kill(self.c, &["-s", "KILL", &pid.to_string()]);
                kill(
                    self.c,
                    &["-s", "KILL", "--", &format!("-{}", self.child.id())],
                );
                self.idle_cleaned = true;
            }
        }
    }
    fn finish(&mut self, deadline: Instant, label: &str) -> (ExitStatus, Instant) {
        loop {
            if let Some(status) = self.child.try_wait().expect(concat!("try_wait ", me!())) {
                self.reaped = true;
                let exited = Instant::now();
                self.clean_idle();
                assert!(
                    exited <= deadline,
                    "{label}: {me} exit deadline",
                    me = me!()
                );
                return (status, exited);
            }
            assert!(
                Instant::now() < deadline,
                "{label}: {me} exit deadline (stderr blocked)",
                me = me!()
            );
            thread::sleep(POLL);
        }
    }
    fn codex_gone(&mut self, pid: u32, exited: Instant, label: &str) {
        loop {
            if !kill(self.c, &["-0", &pid.to_string()]) {
                self.codex_retired = true;
                return;
            }
            assert!(
                exited.elapsed() < Duration::from_secs(5),
                "{label}: codex pid {pid} remains"
            );
            thread::sleep(POLL);
        }
    }
}
impl Drop for Guard<'_> {
    fn drop(&mut self) {
        self.clean_idle();
        if !self.reaped {
            if !self.idle_cleaned {
                kill(
                    self.c,
                    &["-s", "KILL", "--", &format!("-{}", self.child.id())],
                );
            }
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
        // Discover records even if readiness or the exit deadline failed.
        if !self.codex_retired
            && let Some(pid) = pid_at(&self.c.root.join("codex.ready"))
        {
            kill(self.c, &["-s", "KILL", "--", &format!("-{pid}")]);
        }
    }
}

#[test] // AC 10, review round 1
fn blocked_stderr_does_not_delay_idle_or_red_interrupt_exit() {
    for (mode, signal, code, seconds, name) in [
        ("status", "TERM", 143, 4, "shipcraft"),
        ("red", "INT", 130, 7, "codex"),
    ] {
        let label = format!("{mode}/SIG{signal}");
        let c = Case::new(&format!("blocked-{mode}"));
        prepare(&c, mode);
        let (pipe, stderr) = FullPipe::new();
        pipe.wait_until_full(&label);
        // Declared last: kill/reap all children before closing the pipe or Case.
        let mut guard = Guard::start(&c, stderr, mode == "status");
        let pid = guard.ready(name);
        let sent = guard.signal(signal, &label);
        let (status, exited) = guard.finish(sent + Duration::from_secs(seconds), &label);
        assert_eq!(status.code(), Some(code), "{label}");
        if mode == "red" {
            guard.codex_gone(pid, exited, &label);
        }
        // The reader is still open and untouched here. FullPipe's Drop closes
        // it only after Guard has cleaned up, even on the expected RED failure.
    }
}
