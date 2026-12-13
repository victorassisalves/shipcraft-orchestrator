#![cfg(unix)]
#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_git::GitCli;
use shipmaster_core::VcsRead;
use shipmaster_platform::Cancel;
use std::process::{Command, Stdio};
use std::time::Instant;
use std::{fs, sync::mpsc, thread, time::Duration};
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
fn a_cancelled_git_call_returns_cancelled() {
    let c = Case::new("096-before");
    let calls = c.root.join("calls");
    let fake = c.script(
        "git",
        &format!("echo called >> {}\nexit 97\n", quote(&calls)),
    );
    let cancel = Cancel::new();
    cancel.cancel();
    let adapter = GitCli::with_program(&c.project, &fake).with_cancel(cancel);
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(adapter.current_branch());
    });
    assert_eq!(
        rx.recv_timeout(seconds(1)).expect("cancelled git parked"),
        Err(shipmaster_core::ToolError::Cancelled {
            what: "git symbolic-ref".into(),
            detail: "cancelled".into()
        })
    );
    assert!(!calls.exists() || fs::read(&calls).unwrap().is_empty());
}
#[test]
fn a_git_call_cancelled_while_it_runs_returns_cancelled() {
    let c = Case::new("096-during");
    let pid = PidFile(c.root.join("pid"));
    let fake = c.script(
        "git",
        &format!("echo $$ > {}\nexec /bin/sleep 30\n", quote(&pid.0)),
    );
    let cancel = Cancel::new();
    let adapter = GitCli::with_program(&c.project, &fake).with_cancel(cancel.clone());
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(adapter.current_branch());
    });
    pid.pid();
    cancel.cancel();
    assert_eq!(
        rx.recv_timeout(seconds(5)).expect("running git parked"),
        Err(shipmaster_core::ToolError::Cancelled {
            what: "git symbolic-ref".into(),
            detail: "cancelled".into()
        })
    );
    pid.gone();
}
