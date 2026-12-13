#[allow(dead_code)]
#[path = "fixtures/support.rs"]
mod support;
use shipmaster_adapter_agent::{AgentCli, DraftCli};
use shipmaster_core::{DraftRunner, Phase, SessionRequest, ToolError};
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::{Duration, Instant};
use support::*;
const POLL: Duration = Duration::from_millis(50);
fn failed<T: std::fmt::Debug>(r: Result<T, ToolError>, what_want: &str) -> String {
    match r {
        Err(ToolError::Failed { what, detail }) => {
            assert_eq!(what, what_want);
            detail
        }
        other => panic!("expected {what_want} failure: {other:?}"),
    }
}
fn req(c: &Case) -> SessionRequest {
    request(
        &role("claude", None, None),
        Phase::Green,
        &c.project,
        "draft prompt",
        30,
    )
}
fn runner(c: &Case) -> DraftCli {
    let extra = format!(
        "printf '%s\\n' \"$$\" > \"$rec/ready\"\ni=0; while [ ! -f \"$rec/go\" ]; do i=$((i + 1)); [ \"$i\" -lt 600 ] || exit 97; /bin/sleep 0.05; done\n/bin/cat {}\n",
        quote(&fixture("claude-green-result.json"))
    );
    let fake = c.fake(
        "claude",
        &Fake {
            stdout: &[],
            extra: &extra,
            ..Fake::default()
        },
    );
    DraftCli::new(AgentCli::with_programs(&c.root.join("none-codex"), &fake))
}
fn pid_at(p: &Path) -> Option<u32> {
    fs::read_to_string(p)
        .ok()?
        .trim()
        .parse()
        .ok()
        .filter(|p| *p > 1)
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
struct Guard<'a>(&'a Case);
impl Guard<'_> {
    fn ready(&self) -> u32 {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            if let Some(pid) = pid_at(&self.0.rec.join("ready")) {
                return pid;
            }
            assert!(Instant::now() < deadline, "draft readiness deadline");
            thread::sleep(POLL);
        }
    }
}
impl Drop for Guard<'_> {
    fn drop(&mut self) {
        if let Some(pid) = pid_at(&self.0.rec.join("ready")) {
            kill(&["-s", "KILL", "--", &format!("-{pid}")]);
        }
    }
}
#[test] // 16
fn draft_starts_without_waiting_and_wait_preserves_session_result_and_errors() {
    fn send_sync<T: Send + Sync>() {}
    send_sync::<DraftCli>();
    let c = Case::new("049-start");
    let d = runner(&c);
    let guard = Guard(&c);
    let began = Instant::now();
    d.start(&req(&c)).unwrap();
    assert!(began.elapsed() < Duration::from_secs(5));
    assert!(!c.rec.join("go").exists());
    guard.ready();
    assert_eq!(
        failed(d.start(&req(&c)), "draft session"),
        "a draft session is already started"
    );
    fs::write(c.rec.join("go"), "go").unwrap();
    let end = d.wait().unwrap();
    assert_eq!(end.exit_code(), Some(0));
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/claude-green-result.json")).unwrap();
    assert_eq!(end.final_message(), fixture["result"].as_str());
    assert_eq!(
        failed(d.wait(), "draft session"),
        "no draft session was started"
    );
    assert_eq!(
        failed(runner(&c).wait(), "draft session"),
        "no draft session was started"
    );
    let missing = c.root.join("none");
    let d = DraftCli::new(AgentCli::with_programs(&missing, &missing));
    d.start(&req(&c)).unwrap();
    assert_eq!(
        d.wait(),
        Err(ToolError::Missing {
            program: missing.display().to_string()
        })
    );
    let fake = c.fake(
        "claude",
        &Fake {
            stdout: &[],
            stderr: &["claude-flag-usage-stderr.txt"],
            code: 1,
            ..Fake::default()
        },
    );
    let d = DraftCli::new(AgentCli::with_programs(&missing, &fake));
    d.start(&req(&c)).unwrap();
    failed(d.wait(), "claude session flags");
}
#[test] // 17
fn stop_kills_running_group_and_all_later_operations_return_stopped() {
    let c = Case::new("049-stop");
    let d = Arc::new(runner(&c));
    let guard = Guard(&c);
    d.start(&req(&c)).unwrap();
    let pid = guard.ready();
    let (tx, rx) = mpsc::channel();
    let other = Arc::clone(&d);
    thread::spawn(move || {
        other.stop();
        let _ = tx.send(());
    });
    rx.recv_timeout(Duration::from_secs(10))
        .expect("stop deadline");
    let deadline = Instant::now() + Duration::from_secs(5);
    while kill(&["-0", "--", &format!("-{pid}")]) {
        assert!(Instant::now() < deadline, "draft process group remains");
        thread::sleep(POLL);
    }
    assert_eq!(failed(d.wait(), "draft session"), "stopped");
    assert_eq!(failed(d.start(&req(&c)), "draft session"), "stopped");
    let fresh = runner(&c);
    let began = Instant::now();
    fresh.stop();
    assert!(began.elapsed() < Duration::from_secs(1));
}
