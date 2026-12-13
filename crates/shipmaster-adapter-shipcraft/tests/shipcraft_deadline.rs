#![cfg(unix)]
#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_shipcraft::ShipcraftCli;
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
fn status_and_report_get_the_short_deadline_and_red_check_and_pr_the_long_one() {
    let c = Case::new("078-shipcraft-deadline");
    c.write(".shipcraft.toml", include_str!("fixtures/shipcraft.toml"));
    let tmp = c.root.join("tmp");
    fs::create_dir(&tmp).unwrap();
    let fake = c.script(
        "shipcraft",
        "printf 'shipcraft %s\\n' \"$1\" >&2\nexec sleep 3\n",
    );
    for short_is_one in [true, false] {
        let sc = ShipcraftCli::with_program(&c.project, &fake)
            .with_temp_dir(&tmp)
            .with_deadlines(
                seconds(if short_is_one { 1 } else { 20 }),
                seconds(if short_is_one { 20 } else { 1 }),
            );
        for (what, word, short) in [
            ("shipcraft status", "status", true),
            ("shipcraft report", "report", true),
            ("shipcraft red", "red", false),
            ("shipcraft red --fix", "red", false),
            ("shipcraft red --redo", "red", false),
            ("shipcraft check", "check", false),
            ("shipcraft pr", "pr", false),
        ] {
            let result = match what {
                "shipcraft status" => sc.status().map(|_| ()),
                "shipcraft report" => sc.delivery().map(|_| ()),
                "shipcraft red" => sc.red().map(|_| ()),
                "shipcraft red --fix" => sc.red_fix(&ShippedFix::new(None, None)).map(|_| ()),
                "shipcraft red --redo" => sc.redo().map(|_| ()),
                "shipcraft check" => sc.check().map(|_| ()),
                _ => sc.pr("t", "b"),
            };
            if short == short_is_one {
                assert_eq!(
                    result,
                    Err(ToolError::TimedOut {
                        what: what.into(),
                        detail: format!("timed out after 1 s: shipcraft {word}")
                    })
                );
            } else {
                assert!(
                    !matches!(result, Err(ToolError::TimedOut { .. })),
                    "{what}: {result:?}"
                );
            }
        }
    }
}

#[test]
fn a_stop_during_shipcraft_stops_it_and_parks() {
    static STOP: AtomicBool = AtomicBool::new(false);
    let c = Case::new("078-shipcraft-cancel");
    let pid = PidFile(c.root.join("short.pid"));
    let fake = c.script(
        "shipcraft",
        &format!("echo $$ > {}\nexec sleep 20\n", quote(&pid.0)),
    );
    let adapter = ShipcraftCli::with_program(&c.project, &fake)
        .with_deadlines(seconds(60), seconds(60))
        .with_stop(&STOP);
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let result = adapter.status();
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
        "shipcraft-long",
        &format!("echo $$ > {}\nsleep 3\nexit 0\n", quote(&pid.0)),
    );
    let adapter = ShipcraftCli::with_program(&c.project, &fake)
        .with_deadlines(seconds(60), seconds(60))
        .with_stop(&LONG_STOP);
    let (tx, rx) = mpsc::channel();
    let start = Instant::now();
    thread::spawn(move || {
        let result = adapter.red();
        let _ = tx.send(result);
    });
    let child = pid.pid();
    LONG_STOP.store(true, SeqCst);
    thread::sleep(seconds(1));
    assert!(alive(child), "long-class call was stopped");
    let result = rx
        .recv_timeout(seconds(8).saturating_sub(start.elapsed()))
        .expect("long-class call parked");
    assert!(!matches!(result, Err(ToolError::TimedOut { .. })));
}
