//! Adapter: runs a person's program through the Notifier port (ADR-004).
//!
//! Item 020: `orq run --notify=<program>` runs `<program> <event> <item> <pr number> <pr url>
//! <head>` at each notice with a PR; item 070: `orq queue` runs `<program> pending <id>` for
//! each new wait. Each runs with no standard streams, in `/`, in its own process group, without
//! the `GH_*`, `GITHUB_*` and `SHIPCRAFT_*` variables, for at most its timeout.
#![forbid(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    clippy::todo,
    clippy::unimplemented,
    reason = "product code returns an error and never panics; tests may (item 075)"
)]

use orq_core::{Notice, Notifier, ToolError};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

/// How long a notify program may run.
pub const NOTIFY_TIMEOUT: Duration = Duration::from_secs(10);

/// How often `notify` checks whether the program ended.
const POLL: Duration = Duration::from_millis(20);

/// The state clones share: stopping, and the pid (its group's id) of every running program,
/// one per call in progress.
#[derive(Debug, Default)]
struct StopState {
    stopping: bool,
    running: Vec<u32>,
}

impl StopState {
    /// Forgets one call's program; another call's stays tracked.
    fn finished(&mut self, pid: u32) {
        self.running.retain(|running| *running != pid);
    }
}

/// Runs a person's program at each notice. Clones share one stop state.
#[derive(Debug, Clone)]
pub struct CommandNotifier {
    program: PathBuf,
    /// The given path's text, control characters dropped, for the messages.
    shown: String,
    timeout: Duration,
    stop_state: Arc<Mutex<StopState>>,
}

/// Text safe to show: every control character but tab dropped.
fn safe(text: &str) -> String {
    text.chars()
        .filter(|c| *c == '\t' || !c.is_control())
        .collect()
}

fn failed(detail: String) -> ToolError {
    ToolError::Failed {
        what: "notify".into(),
        detail,
    }
}

fn stopping() -> ToolError {
    failed("orq is stopping".into())
}

/// `/bin/kill -s KILL -- -<pgid>` with no standard streams; `true` when it exited 0.
fn kill_group(pgid: u32) -> bool {
    Command::new("/bin/kill")
        .args(["-s", "KILL", "--", &format!("-{pgid}")])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

impl CommandNotifier {
    /// `program`: an absolute path to an executable regular file (links followed once).
    pub fn new(program: &Path) -> Result<CommandNotifier, ToolError> {
        use std::os::unix::fs::PermissionsExt;
        let shown = safe(&program.display().to_string());
        if !program.is_absolute() {
            return Err(failed(format!("{shown} is not an absolute path")));
        }
        let not_runnable = || failed(format!("{shown} is not an executable regular file"));
        let metadata = std::fs::metadata(program).map_err(|_| not_runnable())?;
        if !metadata.is_file() || metadata.permissions().mode() & 0o111 == 0 {
            return Err(not_runnable());
        }
        let canonical = std::fs::canonicalize(program).map_err(|_| not_runnable())?;
        Ok(CommandNotifier {
            program: canonical,
            shown,
            timeout: NOTIFY_TIMEOUT,
            stop_state: Arc::new(Mutex::new(StopState::default())),
        })
    }

    pub fn with_timeout(mut self, timeout: Duration) -> CommandNotifier {
        self.timeout = timeout;
        self
    }

    /// The canonical path `notify` runs.
    pub fn program(&self) -> &Path {
        &self.program
    }

    /// Kills a running program's process group; every later `notify` starts nothing.
    pub fn stop(&self) {
        let mut state = self.lock();
        state.stopping = true;
        // Under the lock: no program here is reaped yet, so each group is still its own.
        for pgid in &state.running {
            kill_group(*pgid);
        }
    }

    fn lock(&self) -> MutexGuard<'_, StopState> {
        self.stop_state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// The program, started under the lock so a `stop` never misses it.
    fn start(&self, notice: &Notice) -> Result<(Child, u32), ToolError> {
        let mut command = Command::new(&self.program);
        command.arg(notice.kind().name()).arg(safe(notice.item()));
        if notice.has_pr() {
            command
                .arg(notice.number().to_string())
                .arg(safe(notice.url()))
                .arg(notice.head().as_str());
        }
        command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .current_dir("/");
        {
            use std::os::unix::process::CommandExt;
            command.process_group(0);
        }
        command.env_clear();
        for (name, value) in std::env::vars_os() {
            let text = name.to_string_lossy();
            if !(text.starts_with("GH_")
                || text.starts_with("GITHUB_")
                || text.starts_with("SHIPCRAFT_"))
            {
                command.env(name, value);
            }
        }
        let mut state = self.lock();
        if state.stopping {
            return Err(stopping());
        }
        let child = command
            .spawn()
            .map_err(|error| failed(format!("cannot start {}: {error}", self.shown)))?;
        let pid = child.id();
        state.running.push(pid);
        Ok((child, pid))
    }

    /// Waits for the program's end, reaping it under the lock; `None` at the timeout.
    fn wait(&self, child: &mut Child, pid: u32) -> Result<Option<ExitStatus>, ToolError> {
        let deadline = Instant::now() + self.timeout;
        loop {
            {
                let mut state = self.lock();
                match child.try_wait() {
                    Ok(Some(status)) => {
                        state.finished(pid);
                        return Ok(Some(status));
                    }
                    Ok(None) => {}
                    Err(error) => {
                        state.finished(pid);
                        let _ = child.kill();
                        let _ = child.wait();
                        return Err(failed(format!("cannot wait for {}: {error}", self.shown)));
                    }
                }
            }
            let now = Instant::now();
            if now >= deadline {
                return Ok(None);
            }
            thread::sleep(POLL.min(deadline - now));
        }
    }
}

impl Notifier for CommandNotifier {
    fn notify(&self, notice: &Notice) -> Result<(), ToolError> {
        let (mut child, pid) = self.start(notice)?;
        let status = match self.wait(&mut child, pid)? {
            Some(status) => status,
            None => {
                // The timeout: the group, then the program, killed before it is reaped.
                {
                    let mut state = self.lock();
                    if !kill_group(pid) {
                        let _ = child.kill();
                    }
                    let _ = child.wait();
                    state.finished(pid);
                }
                if self.lock().stopping {
                    return Err(stopping());
                }
                return Err(failed(format!(
                    "{} did not end within {} ms; orq killed its process group",
                    self.shown,
                    self.timeout.as_millis()
                )));
            }
        };
        if self.lock().stopping {
            return Err(stopping());
        }
        match status.code() {
            Some(0) => Ok(()),
            Some(code) => Err(failed(format!("{} exited with code {code}", self.shown))),
            None => Err(failed(format!("{} ended by a signal", self.shown))),
        }
    }
}
