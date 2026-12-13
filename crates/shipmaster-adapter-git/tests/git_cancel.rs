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
fn a_cancel_value_stops_only_its_own_git() {
    let c = Case::new("081-git-cancel");

    let calls = c.root.join("git.calls");
    let fake = c.script(
        "git",
        &format!(
            "printf '%s\\n' \"$*\" >> {}\nprintf 'refs/heads/main\\n'\nexit 0\n",
            quote(&calls)
        ),
    );
    let stopped = Cancel::new();
    stopped.cancel();
    let a = GitCli::with_program(&c.project, &fake).with_cancel(stopped);
    let b = GitCli::with_program(&c.project, &fake).with_cancel(Cancel::new());
    let _ = b.current_branch();
    assert_eq!(fs::read_to_string(&calls).unwrap().lines().count(), 1);
    let (entered, ready) = mpsc::channel();
    thread::spawn(move || {
        entered.send(()).unwrap();
        let _ = a.current_branch();
    });
    ready.recv_timeout(Duration::from_secs(2)).unwrap();
    thread::sleep(Duration::from_secs(1));
    assert_eq!(
        fs::read_to_string(&calls).unwrap().lines().count(),
        1,
        "a cancelled adapter started its program"
    );

    let pid = PidFile(c.root.join("short.pid"));
    let fake = c.script(
        "git-blocked",
        &format!("echo $$ > {}\nexec sleep 20\n", quote(&pid.0)),
    );
    let cancel = Cancel::new();
    let adapter = GitCli::with_program(&c.project, &fake)
        .with_deadlines(seconds(60), seconds(60))
        .with_cancel(cancel.clone());
    thread::spawn(move || {
        let _ = adapter.current_branch();
    });
    let _ = pid.pid();
    cancel.cancel();
    pid.gone();
}
