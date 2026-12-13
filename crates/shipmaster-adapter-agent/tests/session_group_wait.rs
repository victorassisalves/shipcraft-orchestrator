#[allow(dead_code)]
#[path = "fixtures/support.rs"]
mod support;
use shipmaster_core::{AgentRunner, Phase, SessionEnd, ToolError};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};
use support::*;

fn forking(var: &str) -> String {
    format!(
        r#"d="${var}"
( i=0; while [ $i -lt 300 ]; do ( /bin/sleep 0.3; /bin/mkdir -p "$d" && printf x > "$d/late.$i"; exec /bin/sleep 30 ) </dev/null >/dev/null 2>&1 & i=$((i+1)); [ $i -eq 5 ] && : > "$rec/forking"; done ) </dev/null >/dev/null 2>&1 &
while [ ! -e "$rec/forking" ]; do :; done"#
    )
}

fn forking_late(var: &str) -> String {
    format!(
        r#"d="${var}"
/bin/sleep 0.7
( i=0; while [ $i -lt 300 ]; do ( /bin/sleep 0.3; /bin/mkdir -p "$d" && printf x > "$d/late.$i"; exec /bin/sleep 30 ) </dev/null >/dev/null 2>&1 & i=$((i+1)); done ) </dev/null >/dev/null 2>&1 &
exec /bin/sleep 300"#
    )
}

const STOP_FORK: &str = r#"trap '' TERM
: > "$rec/ready"
/bin/sleep 2.7
( i=0; while [ $i -lt 300 ]; do ( /bin/sleep 30 ) </dev/null >/dev/null 2>&1 & i=$((i+1)); done ) </dev/null >/dev/null 2>&1 &
exec /bin/sleep 300"#;

fn group_alive(pgid: &str) -> bool {
    Command::new("/bin/kill")
        .args(["-s", "0", "--", &format!("-{pgid}")])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

fn cleanup(pgid: Option<&str>, folder: Option<&Path>) {
    if let Some(pgid) = pgid {
        let until = Instant::now() + Duration::from_secs(10);
        while group_alive(pgid) && Instant::now() < until {
            let _ = Command::new("/bin/kill")
                .args(["-s", "KILL", "--", &format!("-{pgid}")])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
            thread::sleep(Duration::from_millis(10));
        }
    }
    if let Some(folder) = folder {
        let _ = fs::remove_dir_all(folder);
    }
}

fn folder(case: &Case, agent: &str) -> Option<PathBuf> {
    if agent == "claude" {
        fs::read_to_string(case.rec.join("env"))
            .ok()?
            .lines()
            .find_map(|line| line.strip_prefix("CLAUDE_CODE_TMPDIR=").map(PathBuf::from))
    } else {
        let count: usize = fs::read_to_string(case.rec.join("argc"))
            .ok()?
            .trim()
            .parse()
            .ok()?;
        for n in 1..count {
            if fs::read_to_string(case.rec.join(format!("arg.{n}"))).ok()? == "-o" {
                let output = fs::read_to_string(case.rec.join(format!("arg.{}", n + 1))).ok()?;
                return Path::new(&output).parent().map(Path::to_path_buf);
            }
        }
        None
    }
}

fn pgid(case: &Case) -> Option<String> {
    fs::read_to_string(case.rec.join("pid"))
        .ok()
        .map(|pid| pid.trim().to_owned())
}

type Round = (bool, bool, Duration, Result<SessionEnd, ToolError>);
fn round(agent: &str, extra: &str, stdout: &[&str], seconds: u64) -> Round {
    let case = Case::new("group-wait");
    let started = Instant::now();
    let result = case
        .runner(&Fake {
            stdout,
            extra,
            ..Fake::default()
        })
        .run(&request(
            &role(agent, None, None),
            Phase::Green,
            &case.project,
            PROMPT,
            seconds,
        ));
    let took = started.elapsed();
    let pid = pgid(&case);
    let alive = pid.as_deref().is_none_or(group_alive);
    thread::sleep(Duration::from_secs(1));
    let path = folder(&case, agent);
    let left = path.as_deref().is_none_or(Path::exists);
    cleanup(pid.as_deref(), path.as_deref());
    (alive, left, took, result)
}

fn check_rounds(rounds: Vec<Round>, timeout: bool) {
    for (n, (alive, left, took, result)) in rounds.into_iter().enumerate() {
        let message =
            format!("round {n}: alive={alive}, left={left}, took={took:?}, result={result:?}");
        let end = result.expect(&message);
        if timeout {
            assert!(end.timed_out(), "{message}");
        } else {
            assert_eq!(end.exit_code(), Some(0), "{message}");
        }
        assert!(!alive && !left, "{message}");
        assert!(took < Duration::from_secs(10), "{message}");
    }
}

#[test]
fn claude_exit_waits_for_group_and_leaves_no_folder() {
    let rounds = (0..5)
        .map(|_| {
            round(
                "claude",
                &forking("CLAUDE_CODE_TMPDIR"),
                &["claude-green-result.json"],
                20,
            )
        })
        .collect();
    check_rounds(rounds, false);
}

#[test]
fn codex_exit_waits_for_group_and_leaves_no_folder() {
    let rounds = (0..5)
        .map(|_| round("codex", &forking("TMPDIR"), &["codex-red-events.jsonl"], 20))
        .collect();
    check_rounds(rounds, false);
}

#[test]
fn claude_timeout_waits_for_group_and_leaves_no_folder() {
    let rounds = (0..8)
        .map(|_| {
            round(
                "claude",
                &forking_late("CLAUDE_CODE_TMPDIR"),
                &["claude-green-result.json"],
                1,
            )
        })
        .collect();
    check_rounds(rounds, true);
}

#[test]
fn stop_session_waits_for_group_after_kill() {
    let mut rounds = Vec::new();
    for _ in 0..12 {
        let case = Case::new("stop-group-wait");
        let runner = Arc::new(case.runner(&Fake {
            stdout: &["claude-green-result.json"],
            extra: STOP_FORK,
            ..Fake::default()
        }));
        let req = request(
            &role("claude", None, None),
            Phase::Green,
            &case.project,
            PROMPT,
            60,
        );
        let running = Arc::clone(&runner);
        thread::spawn(move || {
            let _ = running.run(&req);
        });
        let until = Instant::now() + Duration::from_secs(30);
        while !case.rec.join("ready").exists() && Instant::now() < until {
            thread::sleep(Duration::from_millis(5));
        }
        let started = Instant::now();
        let got = runner.stop_session();
        let took = started.elapsed();
        let pid = pgid(&case);
        let alive = pid.as_deref().is_none_or(group_alive);
        cleanup(pid.as_deref(), folder(&case, "claude").as_deref());
        rounds.push((got, alive, took));
    }
    for (n, (got, alive, took)) in rounds.into_iter().enumerate() {
        let message = format!("round {n}: got={got:?}, alive={alive}, took={took:?}");
        assert_eq!(got, Some((Phase::Green, "claude")), "{message}");
        assert!(!alive, "{message}");
        assert!(took < Duration::from_secs(10), "{message}");
    }
}
