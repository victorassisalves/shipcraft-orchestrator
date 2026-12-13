#![cfg(unix)]
#[path = "fixtures/support.rs"]
mod support;
use shipmaster_platform::runner::{
    Ended, LONG_DEADLINE, Limits, SHORT_DEADLINE, deadline_detail, run,
};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::PathBuf,
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering::SeqCst},
    thread,
    time::{Duration, Instant},
};
use support::Case;
fn seconds(n: u64) -> Duration {
    Duration::from_secs(n)
}
fn limits(n: u64) -> Limits<'static> {
    Limits {
        deadline: seconds(n),
        cancel: None,
    }
}
fn shell(s: &str) -> Command {
    let mut c = Command::new("/bin/sh");
    c.args(["-c", s]);
    c
}
fn exited(result: std::io::Result<Ended>) -> std::process::Output {
    match result.unwrap() {
        Ended::Exited(o) => o,
        other => panic!("expected Exited, got {other:?}"),
    }
}
fn quote(p: &std::path::Path) -> String {
    format!("'{}'", p.display().to_string().replace('\'', "'\\''"))
}
struct PidFile(PathBuf);
impl PidFile {
    fn pid(&self) -> u32 {
        fs::read_to_string(&self.0).unwrap().trim().parse().unwrap()
    }
    fn gone(&self) {
        let until = Instant::now() + seconds(1);
        while alive(self.pid()) {
            assert!(Instant::now() < until, "child survived");
            thread::sleep(Duration::from_millis(20));
        }
    }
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
fn run_returns_the_exit_and_both_outputs() {
    let o = exited(run(
        &mut shell("printf out; printf err >&2; exit 3"),
        None,
        limits(10),
    ));
    assert_eq!(o.status.code(), Some(3));
    assert_eq!(o.stdout, b"out");
    assert_eq!(o.stderr, b"err");
}
#[test]
fn run_reads_both_pipes_at_once() {
    let start = Instant::now();
    let o = exited(run(
        &mut shell(
            "dd if=/dev/zero bs=1048576 count=1 >&2 2>/dev/null; dd if=/dev/zero bs=1048576 count=1 2>/dev/null",
        ),
        None,
        limits(30),
    ));
    assert!(o.status.success());
    assert_eq!(o.stdout.len(), 1048576);
    assert_eq!(o.stderr.len(), 1048576);
    assert!(start.elapsed() < seconds(30));
}
#[test]
fn run_writes_its_input_and_closes_stdin_without_one() {
    for input in [Some(b"patch\n".as_slice()), None] {
        let o = exited(run(&mut Command::new("/bin/cat"), input, limits(10)));
        assert!(o.status.success());
        assert_eq!(o.stdout, input.unwrap_or_default());
    }
}
fn pgid(pid: u32) -> u32 {
    let o = Command::new("ps")
        .args(["-o", "pgid=", "-p", &pid.to_string()])
        .output()
        .unwrap();
    assert!(o.status.success());
    String::from_utf8(o.stdout).unwrap().trim().parse().unwrap()
}
#[test]
fn the_child_stays_in_the_callers_group() {
    let o = exited(run(
        &mut shell("echo $$; ps -o pgid= -p $$"),
        None,
        limits(10),
    ));
    assert!(o.status.success());
    let text = String::from_utf8(o.stdout).unwrap();
    let ids: Vec<u32> = text
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();
    assert_eq!(ids.len(), 2);
    assert_ne!(ids[0], ids[1]);
    assert_eq!(ids[1], pgid(std::process::id()));
}
#[test]
fn the_deadline_stops_the_child() {
    let c = Case::new("078-deadline");
    let pid = PidFile(c.path().join("pid"));
    let start = Instant::now();
    let result = run(
        &mut shell(&format!(
            "echo $$ > {}; printf started; printf waiting >&2; exec sleep 30",
            quote(&pid.0)
        )),
        None,
        limits(1),
    );
    assert_eq!(
        result.unwrap(),
        Ended::DeadlinePassed {
            stdout: b"started".to_vec(),
            stderr: b"waiting".to_vec()
        }
    );
    assert!(start.elapsed() >= seconds(1));
    assert!(start.elapsed() < seconds(10));
    pid.gone();
}
#[test]
fn the_deadline_holds_when_a_grandchild_keeps_the_pipes() {
    let c = Case::new("078-pipes");
    let pid = PidFile(c.path().join("pid"));
    let start = Instant::now();
    let result = run(
        &mut shell(&format!(
            "(exec sleep 30) & echo $! > {}; exit 0",
            quote(&pid.0)
        )),
        None,
        limits(1),
    );
    assert!(matches!(result.unwrap(), Ended::DeadlinePassed { .. }));
    assert!(start.elapsed() >= seconds(1));
    assert!(start.elapsed() < seconds(10));
}
#[test]
fn a_child_that_ignores_term_is_killed() {
    let c = Case::new("078-kill");
    let pid = PidFile(c.path().join("pid"));
    let start = Instant::now();
    let result = run(
        &mut shell(&format!(
            "trap '' TERM; echo $$ > {}; while :; do sleep 1; done",
            quote(&pid.0)
        )),
        None,
        limits(1),
    );
    assert!(matches!(result.unwrap(), Ended::DeadlinePassed { .. }));
    assert!(start.elapsed() >= seconds(4));
    assert!(start.elapsed() < seconds(12));
    pid.gone();
}
#[test]
fn cancel_stops_the_child() {
    static STOP: AtomicBool = AtomicBool::new(false);
    let c = Case::new("078-cancel");
    let pid = PidFile(c.path().join("pid"));
    let start = Instant::now();
    let setter = thread::spawn(|| {
        thread::sleep(Duration::from_millis(300));
        STOP.store(true, SeqCst);
    });
    let result = run(
        &mut shell(&format!("echo $$ > {}; exec sleep 30", quote(&pid.0))),
        None,
        Limits {
            deadline: seconds(60),
            cancel: Some(&STOP),
        },
    );
    setter.join().unwrap();
    assert_eq!(result.unwrap(), Ended::Cancelled);
    assert!(start.elapsed() < seconds(8));
    pid.gone();
}
#[test]
fn a_cancel_set_before_the_start_starts_nothing() {
    let stop = AtomicBool::new(true);
    let c = Case::new("078-pre-cancel");
    let path = c.path().join("started");
    assert_eq!(
        run(
            &mut shell(&format!("touch {}", quote(&path))),
            None,
            Limits {
                deadline: seconds(10),
                cancel: Some(&stop)
            }
        )
        .unwrap(),
        Ended::Cancelled
    );
    thread::sleep(Duration::from_millis(300));
    assert!(!path.exists());
}
#[test]
fn a_program_that_cannot_start_is_the_spawn_error() {
    let c = Case::new("078-spawn");
    assert_eq!(
        run(
            &mut Command::new(c.path().join("missing")),
            None,
            limits(10)
        )
        .unwrap_err()
        .kind(),
        std::io::ErrorKind::NotFound
    );
    let path = c.path().join("not-executable");
    fs::write(&path, "#!/bin/sh\nexit 0\n").unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(
        run(&mut Command::new(path), None, limits(10))
            .unwrap_err()
            .kind(),
        std::io::ErrorKind::PermissionDenied
    );
}
#[test]
fn the_deadline_detail_names_the_last_line() {
    assert_eq!(
        deadline_detail(
            seconds(300),
            b"out\n",
            b"one\n\x1b[31mtwo\tthree\x1b[0m \n\n"
        ),
        "timed out after 300 s: [31mtwo\tthree[0m"
    );
    assert_eq!(
        deadline_detail(seconds(300), b"a\nlast \n", b" \n"),
        "timed out after 300 s: last"
    );
    assert_eq!(
        deadline_detail(seconds(300), b"", b""),
        "timed out after 300 s"
    );
    assert_eq!(SHORT_DEADLINE, seconds(300));
    assert_eq!(LONG_DEADLINE, seconds(3600));
}
