#![allow(dead_code)]
#[allow(dead_code)]
#[path = "fixtures/support.rs"]
mod support;
use shipmaster_adapter_agent::{AgentCli, DraftCli};
use shipmaster_core::{DraftRunner, Phase, SessionRequest, ToolError};
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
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
        "i=0; while [ ! -s \"$rec/gd/orq/session.json\" ]; do i=$((i + 1)); [ \"$i\" -lt 200 ] || exit 97; /bin/sleep 0.05; done\nprintf '%s\\n' \"$$\" > \"$rec/ready\"\ni=0; while [ ! -f \"$rec/go\" ]; do i=$((i + 1)); [ \"$i\" -lt 600 ] || exit 97; /bin/sleep 0.05; done\n/bin/cat {}\n",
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

#[test] // 12
fn draft_writes_green_session_file_and_live_probe_tracks_its_process_group() {
    let c = Case::new("050-session-file");
    let d = runner(&c);
    let guard = Guard(&c);
    let gd = c.rec.join("gd");
    d.start(&req(&c).with_session_dir(&gd)).unwrap();
    let pid = guard.ready();
    assert_eq!(
        fs::read_to_string(gd.join("orq/session.json")).unwrap(),
        format!("{{\"v\":1,\"pgid\":{pid},\"phase\":\"green\"}}\n")
    );
    assert_eq!(d.live_at(&gd).unwrap().expect("live draft").pgid(), pid);
    fs::write(c.rec.join("go"), "go").unwrap();
    assert_eq!(d.wait().unwrap().exit_code(), Some(0));
    assert_eq!(fs::read(gd.join("orq/session.json")).unwrap(), b"");
    assert_eq!(d.live_at(&gd), Ok(None));
    let missing = c.rec.join("none");
    assert_eq!(d.live_at(&missing), Ok(None));
    fs::create_dir_all(missing.join("orq")).unwrap();
    fs::write(missing.join("orq/session.json"), "x").unwrap();
    failed(d.live_at(&missing), "session file");
}
