#![cfg(unix)]
#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_github::GhCli;
use shipmaster_core::*;
use std::{
    fs,
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering::SeqCst},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};
use support::*;

fn seconds(n: u64) -> Duration {
    Duration::from_secs(n)
}
fn alive(pid: u32) -> bool {
    Command::new("/bin/kill")
        .args(["-s", "0", &pid.to_string()])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap()
        .success()
}
struct PidFile(std::path::PathBuf);
impl PidFile {
    fn pid(&self) -> u32 {
        let until = Instant::now() + seconds(5);
        loop {
            if let Ok(s) = fs::read_to_string(&self.0)
                && let Ok(pid) = s.trim().parse()
            {
                return pid;
            }
            assert!(Instant::now() < until, "fake never wrote its pid");
            thread::sleep(Duration::from_millis(20));
        }
    }
    fn gone(&self) {
        let pid = self.pid();
        let until = Instant::now() + seconds(5);
        while alive(pid) {
            assert!(Instant::now() < until, "short-class child survived stop");
            thread::sleep(Duration::from_millis(20));
        }
    }
}
impl Drop for PidFile {
    fn drop(&mut self) {
        if let Ok(pid) = fs::read_to_string(&self.0) {
            let _ = Command::new("/bin/kill")
                .args(["-s", "KILL", pid.trim()])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
    }
}

#[test]
fn gh_past_its_deadline_is_timed_out() {
    let c = Case::new("078-gh-deadline");
    let fake = c.script(
        "gh",
        "printf 'waiting for api.github.com\\n' >&2\nexec sleep 5\n",
    );
    let gh = GhCli::with_program(&c.project, &fake)
        .with_environment(&[("PATH", "/usr/bin:/bin")])
        .with_deadline(seconds(1));
    let start = Instant::now();
    assert_eq!(
        gh.pull_request("item/078-x"),
        Err(ToolError::TimedOut {
            what: "gh pr view".into(),
            detail: "timed out after 1 s: waiting for api.github.com".into()
        })
    );
    assert!(start.elapsed() < seconds(4));
}

#[test]
fn a_stop_during_gh_stops_it_and_parks() {
    static STOP: AtomicBool = AtomicBool::new(false);
    let c = Case::new("078-gh-cancel");
    let pid = PidFile(c.root.join("short.pid"));
    let fake = c.script(
        "gh",
        &format!("echo $$ > {}\nexec sleep 20\n", quote(&pid.0)),
    );
    let adapter = GhCli::with_program(&c.project, &fake)
        .with_deadline(seconds(60))
        .with_stop(&STOP);
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let result = adapter.pull_request("item/078-x");
        let _ = tx.send(result);
    });
    let _ = pid.pid();
    STOP.store(true, SeqCst);
    pid.gone();
    assert!(
        matches!(
            rx.recv_timeout(seconds(1)),
            Err(mpsc::RecvTimeoutError::Timeout)
        ),
        "stopped call returned"
    );
}
