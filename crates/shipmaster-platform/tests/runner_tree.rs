#![cfg(unix)]
#[path = "fixtures/support.rs"]
mod support;
use shipmaster_platform::{
    process_table,
    runner::{Ended, Limits, run},
};
use std::{
    fs,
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
            assert!(Instant::now() < until, "{} survived", self.0.display());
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
fn pgid(pid: u32) -> u32 {
    let o = Command::new("ps")
        .args(["-o", "pgid=", "-p", &pid.to_string()])
        .output()
        .unwrap();
    assert!(o.status.success());
    String::from_utf8(o.stdout).unwrap().trim().parse().unwrap()
}

fn three_levels(child: &PidFile, grand: &PidFile, great: &PidFile) -> Command {
    let nested = format!(
        "echo $$ > {}; (exec sleep 30) & echo $! > {}; wait",
        quote(&grand.0),
        quote(&great.0)
    );
    shell(&format!(
        "echo $$ > {}; /bin/sh -c {} & wait",
        quote(&child.0),
        quote(std::path::Path::new(&nested))
    ))
}
#[test]
fn the_process_table_lists_this_process_and_its_parent() {
    let table = process_table().unwrap();
    let this = table
        .iter()
        .find(|p| p.pid == std::process::id())
        .expect("this process is listed");
    assert_eq!(this.parent, std::os::unix::process::parent_id());
    assert!(this.started > 0);
    assert!(!this.zombie);
    assert!(table.iter().any(|p| p.pid == this.parent));
    thread::sleep(Duration::from_millis(1100));
    let next = process_table().unwrap();
    let next = next.iter().find(|p| p.pid == this.pid).unwrap();
    assert!(next.started.abs_diff(this.started) <= 1);
}
#[test]
fn the_deadline_stops_the_childs_descendants() {
    let c = Case::new("101-depth-deadline");
    let child = PidFile(c.path().join("child"));
    let grand = PidFile(c.path().join("grand"));
    let great = PidFile(c.path().join("great"));
    let start = Instant::now();
    let result = run(&mut three_levels(&child, &grand, &great), None, limits(1)).unwrap();
    assert!(matches!(result, Ended::DeadlinePassed { .. }));
    assert!(start.elapsed() < seconds(10));
    child.gone();
    grand.gone();
    great.gone();
}
#[test]
fn a_cancel_stops_the_childs_descendants() {
    let c = Case::new("101-depth-cancel");
    let child = PidFile(c.path().join("child"));
    let grand = PidFile(c.path().join("grand"));
    let great = PidFile(c.path().join("great"));
    let stop = AtomicBool::new(false);
    let start = Instant::now();
    let result = thread::scope(|scope| {
        scope.spawn(|| {
            thread::sleep(Duration::from_millis(500));
            stop.store(true, SeqCst);
        });
        run(
            &mut three_levels(&child, &grand, &great),
            None,
            Limits {
                deadline: seconds(60),
                cancel: Some(&stop),
            },
        )
        .unwrap()
    });
    assert_eq!(result, Ended::Cancelled);
    assert!(start.elapsed() < seconds(8));
    child.gone();
    grand.gone();
    great.gone();
}
#[test]
fn a_descendant_in_a_group_of_its_own_is_stopped() {
    let c = Case::new("101-own-group");
    let grand = PidFile(c.path().join("grand"));
    let group = c.path().join("group");
    let script = format!(
        "echo $$ > {}; ps -o pgid= -p $$ > {}; exec sleep 30",
        quote(&grand.0),
        quote(&group)
    );
    let start = Instant::now();
    let result = run(
        &mut shell(&format!(
            "perl -e 'setpgrp(0, 0); exec @ARGV' /bin/sh -c {} & wait",
            quote(std::path::Path::new(&script))
        )),
        None,
        limits(1),
    )
    .unwrap();
    assert!(matches!(result, Ended::DeadlinePassed { .. }));
    assert!(start.elapsed() < seconds(10));
    let group: u32 = fs::read_to_string(group).unwrap().trim().parse().unwrap();
    assert_eq!(group, grand.pid());
    assert_ne!(group, pgid(std::process::id()));
    grand.gone();
}
#[test]
fn a_descendant_that_ignores_term_is_killed() {
    let c = Case::new("101-ignore-term");
    let grand = PidFile(c.path().join("grand"));
    let script = format!(
        "trap \"\" TERM; echo $$ > {}; while :; do sleep 1; done",
        quote(&grand.0)
    );
    let start = Instant::now();
    let result = run(
        &mut shell(&format!(
            "/bin/sh -c {} & wait",
            quote(std::path::Path::new(&script))
        )),
        None,
        limits(1),
    )
    .unwrap();
    assert!(matches!(result, Ended::DeadlinePassed { .. }));
    assert!(start.elapsed() >= seconds(4));
    assert!(start.elapsed() < seconds(12));
    grand.gone();
}
#[test]
fn a_process_outside_the_call_is_never_signalled() {
    let c = Case::new("101-outside");
    let child = PidFile(c.path().join("child"));
    let outside_pid = PidFile(c.path().join("outside"));
    let mut outside = Command::new("/bin/sleep").arg("30").spawn().unwrap();
    fs::write(&outside_pid.0, outside.id().to_string()).unwrap();
    let result = run(
        &mut shell(&format!("echo $$ > {}; exec sleep 30", quote(&child.0))),
        None,
        limits(1),
    )
    .unwrap();
    assert!(matches!(result, Ended::DeadlinePassed { .. }));
    child.gone();
    let running = outside.try_wait().unwrap().is_none();
    outside.kill().unwrap();
    outside.wait().unwrap();
    assert!(running);
}
