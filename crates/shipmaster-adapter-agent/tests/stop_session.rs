#[allow(dead_code)]
#[path = "fixtures/support.rs"]
mod support;
use shipmaster_adapter_agent::AgentCli;
use shipmaster_core::{AgentRunner, Phase};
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
#[test] // AC 2
fn running_sessions_stop_the_group_and_never_return() {
    for (agent, phase) in [("codex", Phase::Red), ("claude", Phase::Green)] {
        let c = Case::new(agent);
        let extra = format!(
            "( /bin/sleep 3; printf late > \"$rec/marker\" ) &\n{READY}exec /bin/sleep 300"
        );
        let runner = Arc::new(c.runner(&Fake {
            extra: &extra,
            ..Fake::default()
        }));
        start(&c, &runner, agent, phase);
        let mut guard = Guard::new(&c);
        guard.wait_ready(&c, "ready");
        assert_eq!(stop(&runner, 10), Some((phase, agent)), "{agent}");
        let stopped = Instant::now();
        guard.gone(stopped);
        thread::sleep(Duration::from_secs(5).saturating_sub(stopped.elapsed()));
        assert!(!c.rec.join("marker").exists(), "{agent}: late marker");
        assert!(!c.root.join("returned").exists(), "{agent}: run returned");
        if agent == "codex" {
            clean_output_path(&c.args(), &c.project);
        }
        assert_eq!(stop(&runner, 1), None, "{agent}: second stop");
    }
}
#[test] // AC 3
fn term_grace_allows_member_cleanup_after_leader_exit() {
    let c = Case::new("term-grace");
    let extra = format!(
        "( trap '/bin/sleep 0.5; printf done > \"$rec/member.done\"; exit 0' TERM; printf '%s\\n' \"$$\" > \"$rec/member.ready\"; /bin/sleep 300 & wait ) &\ntrap 'printf term > \"$rec/leader.term\"; exit 0' TERM\n{READY}/bin/sleep 300 & wait"
    );
    let runner = Arc::new(c.runner(&Fake {
        extra: &extra,
        ..Fake::default()
    }));
    start(&c, &runner, "codex", Phase::Red);
    let mut guard = Guard::new(&c);
    guard.wait_ready(&c, "ready");
    guard.wait_ready(&c, "member.ready");
    assert_eq!(stop(&runner, 10), Some((Phase::Red, "codex")));
    let stopped = Instant::now();
    assert!(c.rec.join("leader.term").exists());
    assert!(c.rec.join("member.done").exists());
    guard.gone(stopped);
    thread::sleep(Duration::from_secs(2).saturating_sub(stopped.elapsed()));
    assert!(!c.root.join("returned").exists());
}
#[test] // AC 4
fn term_ignoring_session_gets_kill_after_three_second_grace() {
    let c = Case::new("ignore-term");
    let extra = format!("trap '' TERM\n{READY}exec /bin/sleep 300");
    let runner = Arc::new(c.runner(&Fake {
        extra: &extra,
        ..Fake::default()
    }));
    start(&c, &runner, "codex", Phase::Red);
    let mut guard = Guard::new(&c);
    guard.wait_ready(&c, "ready");
    let began = Instant::now();
    assert_eq!(stop(&runner, 10), Some((Phase::Red, "codex")));
    let stopped = Instant::now();
    assert!(began.elapsed() >= Duration::from_millis(2500));
    guard.gone(stopped);
}
#[test] // AC 5
fn idle_stop_is_idempotent_and_prevents_future_run() {
    let c = Case::new("idle-stop");
    let runner = Arc::new(c.runner(&Fake::default()));
    assert_eq!(stop(&runner, 1), None);
    assert_eq!(stop(&runner, 1), None);
    start(&c, &runner, "codex", Phase::Red);
    let _guard = Guard::new(&c);
    thread::sleep(Duration::from_secs(2));
    assert!(!c.root.join("returned").exists());
    c.never_ran();
}
