#[allow(dead_code)]
#[path = "fixtures/support.rs"]
mod support;
use shipmaster_adapter_agent::AgentCli;
use shipmaster_core::{AgentRunner, Phase};
use std::fs;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use support::*;
const BACKGROUND: &str = "( /bin/sleep 3; printf late > \"$rec/marker\" ) &";
#[test] // AC 19
fn timeout_kills_the_group_and_cleans_codex_output_directory() {
    let case = Case::new("timeout");
    let extra = format!("{BACKGROUND}\n/bin/sleep 300");
    let spec = Fake {
        stdout: &["codex-timeout-events.jsonl"],
        extra: &extra,
        ..Fake::default()
    };
    let start = Instant::now();
    let got = end(case.runner(&spec).run(&request(
        &role("codex", None, None),
        Phase::Red,
        &case.project,
        PROMPT,
        1,
    )));
    assert!(start.elapsed() < Duration::from_secs(15));
    assert!(got.timed_out());
    assert_eq!(got.exit_code(), None);
    assert_eq!(got.error(), None);
    assert_eq!(got.final_message(), None);
    assert_eq!(counts(&got), [0; 5]);
    clean_output_path(&case.args(), &case.project);
    std::thread::sleep(Duration::from_secs(5));
    assert!(!case.rec.join("marker").exists());
    // Explicit agent errors remain visible even if the session later times out.
    for (agent, stdout) in [
        ("codex", "codex-unknown-model-events.jsonl"),
        ("claude", "claude-unknown-model-result.json"),
    ] {
        let case = Case::new("timeout-after-error");
        let spec = Fake {
            stdout: &[stdout],
            extra: "/bin/sleep 300",
            ..Fake::default()
        };
        let got = end(case.runner(&spec).run(&request(
            &role(agent, None, None),
            Phase::Red,
            &case.project,
            PROMPT,
            1,
        )));
        assert!(got.timed_out());
        assert!(got.error().unwrap().contains("no-such-model-x"));
    }
}
#[test] // AC 20
fn normal_exit_also_kills_remaining_group_members() {
    let case = Case::new("normal-group-cleanup");
    let spec = Fake {
        stdout: &["claude-green-result.json"],
        extra: BACKGROUND,
        ..Fake::default()
    };
    let start = Instant::now();
    let got = case.run("claude", &spec);
    assert!(start.elapsed() < Duration::from_secs(15));
    assert!(!got.timed_out());
    assert_eq!(got.exit_code(), Some(0));
    assert!(
        got.final_message()
            .unwrap()
            .starts_with("The GREEN for item 900 is committed, and its lock is closed.")
    );
    std::thread::sleep(Duration::from_secs(5));
    assert!(!case.rec.join("marker").exists());
}
#[test] // AC 21
fn both_agents_receive_null_stdin_and_their_own_process_group() {
    for agent in ["codex", "claude"] {
        let case = Case::new("stdin-process-group");
        let spec = Fake::default();
        let got = end(case.runner(&spec).run(&request(
            &role(agent, None, None),
            Phase::Red,
            &case.project,
            PROMPT,
            20,
        )));
        assert!(!got.timed_out());
        assert_eq!(case.text("stdin"), "");
        assert_eq!(case.text("pgid").trim(), case.text("pid").trim());
    }
}
#[test] // AC 22
fn explicit_environment_is_exact_except_for_shipcraft_prefix_removal() {
    for agent in ["codex", "claude"] {
        let case = Case::new("explicit-environment");
        let spec = Fake::default();
        let runner = case.runner(&spec).with_environment(&[
            ("PATH", "/usr/bin:/bin"),
            ("KEEP", "1"),
            ("MY_SHIPCRAFT_X", "2"),
            ("shipcraft_lower", "4"),
            ("SHIPCRAFT_LOCK", "secret-lock-state"),
            ("SHIPCRAFT_", "3"),
        ]);
        let got = end(runner.run(&request(
            &role(agent, None, None),
            Phase::Red,
            &case.project,
            PROMPT,
            20,
        )));
        assert!(!got.timed_out());
        let env = case.text("env");
        for line in [
            "KEEP=1",
            "MY_SHIPCRAFT_X=2",
            "shipcraft_lower=4",
            "PATH=/usr/bin:/bin",
        ] {
            assert!(env.lines().any(|l| l == line), "missing {line}: {env}");
        }
        assert!(
            !env.lines()
                .any(|l| l.starts_with("SHIPCRAFT_") || l.starts_with("CARGO_MANIFEST_DIR="))
        );
        assert!(!env.contains("secret-lock-state"));
    }
}
#[test] // AC 23. Must remain top-level: libtest --exact uses this bare name.
fn inherited_environment_and_open_stdin_use_the_production_path() {
    if std::env::var_os("ORQ_ITEM005_CHILD").is_some() {
        let root = std::path::PathBuf::from(std::env::var_os("ORQ_ITEM005_CASE").unwrap());
        let got = end(AgentCli::new().run(&request(
            &role("codex", None, None),
            Phase::Red,
            &root.join("project with spaces"),
            PROMPT,
            20,
        )));
        assert!(!got.timed_out());
        return;
    }
    let case = Case::new("inherited-open-stdin");
    case.fake("codex", &Fake::default());
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "inherited_environment_and_open_stdin_use_the_production_path",
            "--nocapture",
        ])
        .env("ORQ_ITEM005_CHILD", "1")
        .env("SHIPCRAFT_X", "inherited-hook-state")
        .env("ORQ_ITEM005_CASE", &case.root)
        .env(
            "PATH",
            format!("{}:/usr/bin:/bin", case.root.join("bin").display()),
        )
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let open_stdin = child.stdin.take().unwrap();
    let output = child.wait_with_output().unwrap();
    drop(open_stdin);
    assert!(
        output.status.success(),
        "child failed: {}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        case.rec.join("argc").exists(),
        "the exact child test must actually run"
    );
    assert_eq!(fs::read(case.rec.join("stdin")).unwrap(), b"");
    let env = case.text("env");
    assert!(env.lines().any(|l| l == "ORQ_ITEM005_CHILD=1"));
    assert!(!env.lines().any(|l| l.starts_with("SHIPCRAFT_")));
    assert!(!env.contains("inherited-hook-state"));
}
