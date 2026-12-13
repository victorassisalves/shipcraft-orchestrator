#![cfg(unix)]
#[path = "fixtures/support.rs"]
mod support;
use shipmaster_platform::{self as platform, GroupSignal};
use std::{
    ffi::OsStr,
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};
use support::Case;
fn pgid_of(pid: u32) -> u32 {
    let output = Command::new("ps")
        .args(["-o", "pgid=", "-p", &pid.to_string()])
        .output()
        .unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout)
        .unwrap()
        .trim()
        .parse()
        .unwrap()
}
struct Reaped(Child);
impl Drop for Reaped {
    fn drop(&mut self) {
        if matches!(self.0.try_wait(), Ok(None)) {
            let _ = Command::new("/bin/kill")
                .args(["-s", "KILL", "--", &format!("-{}", self.0.id())])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
            let _ = self.0.kill();
        }
        let _ = self.0.wait();
    }
}
#[test]
fn own_group_makes_the_child_a_group_leader_that_kill_ends() {
    let _c = Case::new("own_group_makes_the_child_a_group_leader_that_kill_ends");
    let mut command = Command::new("/bin/sh");
    command.args(["-c", "sleep 30"]).stdin(Stdio::null());
    platform::own_group(&mut command).unwrap();
    let mut child = Reaped(command.spawn().unwrap());
    let pid = child.0.id();
    assert_eq!(pgid_of(pid), pid);
    assert!(
        platform::signal_group(GroupSignal::Kill, pid)
            .unwrap()
            .success()
    );
    assert_eq!(platform::exit_signal(&child.0.wait().unwrap()), Some(9));
}
#[test]
fn term_reaches_every_member_and_the_probe_then_finds_the_group_empty() {
    let _c = Case::new("term_reaches_every_member_and_the_probe_then_finds_the_group_empty");
    let mut command = Command::new("/bin/sh");
    command.args(["-c", "sleep 30 & wait"]).stdin(Stdio::null());
    platform::own_group(&mut command).unwrap();
    let mut child = Reaped(command.spawn().unwrap());
    let pid = child.0.id();
    std::thread::sleep(Duration::from_millis(200));
    assert!(
        platform::signal_group(GroupSignal::Probe, pid)
            .unwrap()
            .success()
    );
    assert!(
        platform::signal_group(GroupSignal::Term, pid)
            .unwrap()
            .success()
    );
    assert_eq!(platform::exit_signal(&child.0.wait().unwrap()), Some(15));
    let until = Instant::now() + Duration::from_secs(5);
    loop {
        if !platform::signal_group(GroupSignal::Probe, pid)
            .unwrap()
            .success()
        {
            break;
        }
        assert!(Instant::now() < until, "background sleep survived TERM");
        std::thread::sleep(Duration::from_millis(20));
    }
}
#[test]
fn no_such_process_is_true_only_for_a_pid_that_ended() {
    let _c = Case::new("no_such_process_is_true_only_for_a_pid_that_ended");
    let mut child = Reaped(
        Command::new("/bin/sh")
            .args(["-c", "exit 0"])
            .spawn()
            .unwrap(),
    );
    let pid = child.0.id();
    assert!(child.0.wait().unwrap().success());
    assert!(platform::no_such_process(pid));
    assert!(!platform::no_such_process(std::process::id()));
    assert!(!platform::no_such_process(1));
}
#[test]
fn set_arg0_names_the_program_and_an_exit_code_is_no_signal() {
    let _c = Case::new("set_arg0_names_the_program_and_an_exit_code_is_no_signal");
    let mut command = Command::new("/bin/sh");
    command.args(["-c", "printf %s \"$0\"; exit 3"]);
    platform::set_arg0(&mut command, OsStr::new("orq-named")).unwrap();
    let output = command.output().unwrap();
    assert_eq!(output.stdout, b"orq-named");
    assert_eq!(output.status.code(), Some(3));
    assert_eq!(platform::exit_signal(&output.status), None);
}
