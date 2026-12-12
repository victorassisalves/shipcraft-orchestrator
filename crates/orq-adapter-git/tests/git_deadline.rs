#![cfg(unix)]
#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use orq_adapter_git::GitCli;
use orq_core::*;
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
fn git_gets_the_short_deadline_and_hooked_commands_the_long_one() {
    let c = Case::new("078-git-deadline");
    c.init_at(&c.project);
    let fake = c.script("git", "printf 'git is busy with %s\\n' \"$1\" >&2\nsleep 3\nif [ \"$1\" = symbolic-ref ]; then printf 'refs/heads/main\\n'; fi\nexit 0\n");
    let git = GitCli::with_program(&c.project, &fake).with_deadlines(seconds(1), seconds(20));
    let start = Instant::now();
    assert_eq!(
        git.current_branch(),
        Err(ToolError::TimedOut {
            what: "git symbolic-ref".into(),
            detail: "timed out after 1 s: git is busy with symbolic-ref".into()
        })
    );
    assert!(start.elapsed() < seconds(8));
    assert_eq!(git.commit("m"), Ok(()));
    assert_eq!(git.create_branch("item/078-x"), Ok(()));
    assert_eq!(
        git.add(&c.root.join("worktree"), "item/078-x", None),
        Ok(())
    );
}

#[test]
fn a_stop_during_git_stops_it_and_parks() {
    static STOP: AtomicBool = AtomicBool::new(false);
    let c = Case::new("078-git-cancel");
    let pid = PidFile(c.root.join("short.pid"));
    let fake = c.script(
        "git",
        &format!("echo $$ > {}\nexec sleep 20\n", quote(&pid.0)),
    );
    let adapter = GitCli::with_program(&c.project, &fake)
        .with_deadlines(seconds(60), seconds(60))
        .with_stop(&STOP);
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let result = adapter.current_branch();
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

    static LONG_STOP: AtomicBool = AtomicBool::new(false);
    let pid = PidFile(c.root.join("long.pid"));
    let fake = c.script(
        "git-long",
        &format!("echo $$ > {}\nsleep 3\nexit 0\n", quote(&pid.0)),
    );
    let adapter = GitCli::with_program(&c.project, &fake)
        .with_deadlines(seconds(60), seconds(60))
        .with_stop(&LONG_STOP);
    let (tx, rx) = mpsc::channel();
    let start = Instant::now();
    thread::spawn(move || {
        let result = adapter.commit("m");
        let _ = tx.send(result);
    });
    let child = pid.pid();
    LONG_STOP.store(true, SeqCst);
    thread::sleep(seconds(1));
    assert!(alive(child), "long-class call was stopped");
    let result = rx
        .recv_timeout(seconds(8).saturating_sub(start.elapsed()))
        .expect("long-class call parked");
    assert_eq!(result, Ok(()));
}
