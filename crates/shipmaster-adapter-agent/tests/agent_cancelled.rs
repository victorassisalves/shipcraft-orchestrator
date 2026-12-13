#![cfg(unix)]
#![allow(dead_code)]
#[allow(dead_code)]
#[path = "fixtures/support.rs"]
mod support;
use shipmaster_adapter_agent::AgentCli;
use shipmaster_core::{AgentRunner, Phase, ToolError};
use shipmaster_platform::Cancel;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::{Duration, Instant};
use support::*;

const POLL: Duration = Duration::from_millis(50);
const READY: &str = "printf '%s\\n' \"$$\" > \"$rec/ready\"\n";
fn pid_at(path: &Path) -> Option<u32> {
    let s = fs::read_to_string(path).ok()?;
    s.strip_suffix('\n')?.parse().ok().filter(|p| *p > 1)
}
fn kill(args: &[&str]) -> bool {
    Command::new("/bin/kill")
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}
struct Guard {
    ready: PathBuf,
    armed: Option<u32>,
    gone: bool,
}
impl Guard {
    fn new(c: &Case) -> Self {
        Self {
            ready: c.rec.join("ready"),
            armed: None,
            gone: false,
        }
    }
    fn wait_ready(&mut self, c: &Case, name: &str) -> u32 {
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            assert!(
                !c.root.join("returned").exists(),
                "{name}: run returned before ready"
            );
            if let Some(pid) = pid_at(&c.rec.join(name)) {
                if name == "ready" {
                    self.armed = Some(pid);
                }
                return pid;
            }
            assert!(Instant::now() < deadline, "{name}: ready deadline");
            thread::sleep(POLL);
        }
    }
    fn gone(&mut self, since: Instant) {
        let pid = self.armed.unwrap().to_string();
        loop {
            if !kill(&["-0", &pid]) {
                self.armed = None;
                self.gone = true;
                return;
            }
            assert!(
                since.elapsed() < Duration::from_secs(5),
                "agent pid {pid} remains"
            );
            thread::sleep(POLL);
        }
    }
}
impl Drop for Guard {
    fn drop(&mut self) {
        if !self.gone
            && let Some(pid) = self.armed.or_else(|| pid_at(&self.ready))
        {
            kill(&["-s", "KILL", "--", &format!("-{pid}")]);
        }
    }
}
fn start(c: &Case, runner: &Arc<AgentCli>, agent: &str, phase: Phase) {
    let req = request(&role(agent, None, None), phase, &c.project, PROMPT, 60);
    let runner = Arc::clone(runner);
    let returned = c.root.join("returned");
    thread::spawn(move || {
        let _ = runner.run(&req);
        let _ = fs::write(returned, "returned");
    });
}
fn stop(runner: &Arc<AgentCli>, limit: u64) -> Option<(Phase, &'static str)> {
    let (tx, rx) = mpsc::channel();
    let runner = Arc::clone(runner);
    thread::spawn(move || {
        let _ = tx.send(runner.stop_session());
    });
    rx.recv_timeout(Duration::from_secs(limit))
        .expect("stop_session deadline")
}
fn cancelled(result: Result<shipmaster_core::SessionEnd, ToolError>) {
    assert_eq!(
        result,
        Err(ToolError::Cancelled {
            what: "agent session".into(),
            detail: "cancelled".into()
        })
    );
}
#[test]
fn a_cancelled_agent_runner_starts_no_session() {
    for stopped in [false, true] {
        let c = Case::new("096-before");
        let token = Cancel::new();
        if !stopped {
            token.cancel();
        }
        let runner = Arc::new(c.runner(&Fake::default()).with_cancel(token));
        if stopped {
            assert_eq!(runner.stop_session(), None);
        }
        let req = request(
            &role("codex", None, None),
            Phase::Red,
            &c.project,
            PROMPT,
            60,
        );
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let _ = tx.send(runner.run(&req));
        });
        cancelled(
            rx.recv_timeout(Duration::from_secs(1))
                .expect("cancelled agent parked"),
        );
        c.never_ran();
    }
}
#[test]
fn a_session_stopped_while_it_runs_returns_cancelled() {
    for agent in ["codex", "claude"] {
        let c = Case::new("096-running");
        let extra = format!("{READY}exec /bin/sleep 300");
        let runner = Arc::new(
            c.runner(&Fake {
                extra: &extra,
                ..Fake::default()
            })
            .with_cancel(Cancel::new()),
        );
        let req = request(&role(agent, None, None), Phase::Red, &c.project, PROMPT, 60);
        let worker = Arc::clone(&runner);
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let _ = tx.send(worker.run(&req));
        });
        let mut guard = Guard::new(&c);
        let pid = guard.wait_ready(&c, "ready");
        assert_eq!(stop(&runner, 15), Some((Phase::Red, agent)));
        cancelled(
            rx.recv_timeout(Duration::from_secs(15))
                .expect("stopped agent parked"),
        );
        guard.gone(Instant::now());
        assert!(
            !kill(&["-0", "--", &format!("-{pid}")]),
            "session group survived"
        );
    }
}
