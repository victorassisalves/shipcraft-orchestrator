include!("../../shipmaster-cli/tests/fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/support.rs"]
mod support;
use serde_json::{Value, json};
use shipmaster_adapter_agent::AgentCli;
use shipmaster_core::{AgentRunner, Phase, SessionEnd, ToolError};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};
use support::*;

const NAME: &str = "CLAUDE_CODE_TMPDIR";
const SANDBOX_TAIL: &str = concat!(
    "; ",
    me!(),
    " starts claude only with its sandbox on: run ",
    me!(),
    " outside any other sandbox, on macOS or on Linux with bubblewrap and socat"
);
const PROBE: &str = r#"p="$CLAUDE_CODE_TMPDIR"; if [ -n "$p" ] && [ -d "$p" ] && /usr/bin/touch "$p/probe-046"; then printf yes > "$rec/ctmp-ok"; else printf no > "$rec/ctmp-ok"; fi; /bin/ls -ld "$p" | /usr/bin/cut -c1-10 > "$rec/ctmp-mode"; printf done > "$rec/ctmp-ready""#;

fn env_lines(case: &Case, name: &str) -> Vec<String> {
    let prefix = format!("{name}=");
    case.text("env")
        .lines()
        .filter(|line| line.starts_with(&prefix))
        .map(str::to_owned)
        .collect()
}

fn claude_tmp(case: &Case) -> PathBuf {
    let lines = env_lines(case, NAME);
    assert_eq!(lines.len(), 1, "one {NAME} in the child's environment");
    PathBuf::from(lines[0].strip_prefix(&format!("{NAME}=")).unwrap())
}

fn run_agent(
    case: &Case,
    agent: &str,
    spec: &Fake<'_>,
    given: &[(&str, &str)],
    seconds: u64,
) -> Result<SessionEnd, ToolError> {
    case.runner(spec).with_environment(given).run(&request(
        &role(agent, None, None),
        Phase::Green,
        &case.project,
        PROMPT,
        seconds,
    ))
}

fn own_folder(case: &Case, path: &Path, pid: u32) {
    assert!(path.is_absolute());
    assert_eq!(
        path.parent(),
        Some(fs::canonicalize("/tmp").unwrap().as_path())
    );
    let name = path.file_name().unwrap().to_str().unwrap();
    let suffix = name.strip_prefix(&format!("orq-c{pid}-")).unwrap();
    assert!(!suffix.is_empty() && suffix.bytes().all(|b| b.is_ascii_digit()));
    assert!(suffix.parse::<u64>().is_ok());
    assert!(path.as_os_str().len() <= 30);
    assert!(!path.starts_with(&case.project));
    assert!(case.rec.join("ctmp-ready").exists());
    assert_eq!(case.text("ctmp-ok"), "yes");
    assert_eq!(case.text("ctmp-mode").trim_end(), "drwx------");
    assert!(!path.exists(), "session folder remains: {}", path.display());
}

fn sandbox(
    agent: &str,
    code: i32,
    stdout: &[&str],
    stderr: &[&str],
) -> Result<SessionEnd, ToolError> {
    let case = Case::new("sandbox-refusal");
    let result = run_agent(
        &case,
        agent,
        &Fake {
            stdout,
            stderr,
            code,
            ..Fake::default()
        },
        &[("PATH", "/usr/bin:/bin")],
        20,
    );
    if agent == "codex" {
        clean_output_path(&case.args(), &case.project);
    } else {
        for line in env_lines(&case, NAME) {
            assert!(!Path::new(line.strip_prefix(&format!("{NAME}=")).unwrap()).exists());
        }
    }
    result
}

#[test] // Criterion 1.
fn claude_settings_turn_on_a_strict_sandbox() {
    let case = Case::new("sandbox-settings");
    end(run_agent(
        &case,
        "claude",
        &Fake::default(),
        &[("PATH", "/usr/bin:/bin")],
        20,
    ));
    let args = case.args();
    let index = args.iter().position(|arg| arg == "--settings").unwrap();
    let settings: Value = serde_json::from_str(&args[index + 1]).unwrap();
    let mut keys: Vec<_> = settings
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "disableAllHooks",
            "disableClaudeAiConnectors",
            "permissions",
            "sandbox"
        ]
    );
    assert_eq!(
        settings["sandbox"],
        json!({
            "enabled": true,
            "failIfUnavailable": true,
            "autoAllowBashIfSandboxed": false,
            "allowUnsandboxedCommands": false,
            "excludedCommands": [],
            "network": {"allowedDomains": [], "strictAllowlist": true}
        })
    );
    assert_eq!(
        settings["permissions"],
        json!({"deny": [
            "Bash(git push:*)", "Bash(gh:*)", "Bash(shipcraft pr:*)",
            "Bash(shipcraft merge:*)", "Bash(shipcraft red:*)", "Bash(shipmaster:*)", "Bash(orq:*)",
            "WebFetch", "WebSearch", "SendMessage", "ListAgents", "RemoteTrigger",
            "CronCreate", "PushNotification"
        ]})
    );
    assert_eq!(settings["disableAllHooks"], json!(true));
    assert_eq!(settings["disableClaudeAiConnectors"], json!(true));
}

#[test] // Criterion 2.
fn claude_gets_a_fresh_short_private_folder_and_removes_it() {
    let mut previous = None;
    for _ in 0..2 {
        let case = Case::new("own-claude-tmp");
        end(run_agent(
            &case,
            "claude",
            &Fake {
                extra: PROBE,
                ..Fake::default()
            },
            &[("PATH", "/usr/bin:/bin")],
            20,
        ));
        let tmp = claude_tmp(&case);
        own_folder(&case, &tmp, std::process::id());
        if let Some(previous) = previous {
            assert_ne!(tmp, previous);
        }
        previous = Some(tmp);
    }
}

#[test] // Criterion 3.
fn claude_replaces_given_tmpdir_without_writing_given_folder() {
    let case = Case::new("given-claude-tmp");
    let given = case.root.join("given");
    fs::create_dir(&given).unwrap();
    end(run_agent(
        &case,
        "claude",
        &Fake {
            extra: PROBE,
            ..Fake::default()
        },
        &[("PATH", "/usr/bin:/bin"), (NAME, given.to_str().unwrap())],
        20,
    ));
    let tmp = claude_tmp(&case);
    assert_ne!(tmp, given);
    own_folder(&case, &tmp, std::process::id());
    assert_eq!(fs::read_dir(&given).unwrap().count(), 0);
}

#[test] // Criterion 4: control.
fn codex_gets_no_claude_tmpdir_and_keeps_an_explicit_one() {
    for given in [false, true] {
        let case = Case::new("codex-claude-tmp");
        let vars = if given {
            vec![("PATH", "/usr/bin:/bin"), (NAME, "/tmp/given-046")]
        } else {
            vec![("PATH", "/usr/bin:/bin")]
        };
        end(run_agent(&case, "codex", &Fake::default(), &vars, 20));
        clean_output_path(&case.args(), &case.project);
        let expected = if given {
            vec!["CLAUDE_CODE_TMPDIR=/tmp/given-046"]
        } else {
            vec![]
        };
        assert_eq!(env_lines(&case, NAME), expected);
    }
}

#[test] // Criterion 5. Bare name required by libtest --exact.
fn inherited_claude_tmp_is_replaced_for_claude_and_dropped_for_codex() {
    if std::env::var_os("ORQ_ITEM046_CHILD").is_some() {
        let root = PathBuf::from(std::env::var_os("ORQ_ITEM046_CASE").unwrap());
        let agent = std::env::var("ORQ_ITEM046_AGENT").unwrap();
        let req = request(
            &role(&agent, None, None),
            Phase::Fix,
            &root.join("project with spaces"),
            PROMPT,
            20,
        );
        if agent == "claude" {
            let missing = root.join("no-such-claude");
            let result = AgentCli::with_programs(&missing, &missing)
                .with_item("046")
                .run(&req);
            assert!(
                matches!(result, Err(ToolError::Missing { .. })),
                "{result:?}"
            );
        }
        let fake = root.join("bin").join(&agent);
        end(AgentCli::with_programs(&fake, &fake)
            .with_item("046")
            .run(&req));
        return;
    }
    for agent in ["codex", "claude"] {
        let case = Case::new("inherited-claude-tmp");
        case.fake(
            agent,
            &Fake {
                extra: PROBE,
                ..Fake::default()
            },
        );
        let outer = case.root.join("outer");
        let own = case.root.join("own");
        fs::create_dir(&outer).unwrap();
        fs::create_dir(&own).unwrap();
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "inherited_claude_tmp_is_replaced_for_claude_and_dropped_for_codex",
                "--nocapture",
            ])
            .stdin(Stdio::null())
            .envs([
                ("ORQ_ITEM046_CHILD", "1"),
                ("ORQ_ITEM046_AGENT", agent),
                ("PATH", "/usr/bin:/bin"),
            ])
            .env("ORQ_ITEM046_CASE", &case.root)
            .env(NAME, &outer)
            .env("TMPDIR", &own)
            .spawn()
            .unwrap();
        let pid = child.id();
        assert!(child.wait().unwrap().success());
        assert!(case.rec.join("argc").exists(), "exact child test must run");
        if agent == "codex" {
            assert!(env_lines(&case, NAME).is_empty());
        } else {
            own_folder(&case, &claude_tmp(&case), pid);
            assert_eq!(
                env_lines(&case, "TMPDIR"),
                [format!("TMPDIR={}", own.display())]
            );
        }
        assert_eq!(fs::read_dir(&outer).unwrap().count(), 0);
        let prefix = format!("orq-c{pid}-");
        assert!(
            !fs::read_dir(fs::canonicalize("/tmp").unwrap())
                .unwrap()
                .any(|entry| entry
                    .unwrap()
                    .file_name()
                    .to_str()
                    .unwrap()
                    .starts_with(&prefix))
        );
    }
}

#[test] // Criterion 6.
fn claude_tmpdir_is_private_and_removed_on_every_end() {
    let timeout_probe = format!("{PROBE}\n/bin/sleep 300");
    type Row<'a> = (&'a [&'a str], &'a [&'a str], &'a str, i32, u64);
    let rows: [Row<'_>; 3] = [
        (
            &["claude-unknown-model-result.json"],
            &["claude-unknown-model-stderr.txt"],
            PROBE,
            1,
            20,
        ),
        (&[], &["claude-flag-usage-stderr.txt"], PROBE, 1, 20),
        (&["claude-green-result.json"], &[], &timeout_probe, 0, 5),
    ];
    for (stdout, stderr, extra, code, seconds) in rows {
        let case = Case::new("end-claude-tmp");
        let result = run_agent(
            &case,
            "claude",
            &Fake {
                stdout,
                stderr,
                extra,
                code,
                ..Fake::default()
            },
            &[("PATH", "/usr/bin:/bin")],
            seconds,
        );
        if seconds == 5 {
            assert!(end(result).timed_out());
        } else if stdout.is_empty() {
            assert!(
                matches!(&result, Err(ToolError::Failed { what, .. }) if what == "claude session flags"),
                "{result:?}"
            );
        } else {
            assert_eq!(end(result).exit_code(), Some(1));
        }
        own_folder(&case, &claude_tmp(&case), std::process::id());
    }
}

#[test] // Criterion 7.
fn stop_session_removes_claude_tmpdir() {
    let case = Case::new("stop-claude-tmp");
    let extra = format!("{PROBE}\n/bin/sleep 300");
    let runner = Arc::new(case.runner(&Fake {
        extra: &extra,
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
    let ready = case.rec.join("ctmp-ready");
    let until = Instant::now() + Duration::from_secs(30);
    while !ready.exists() && Instant::now() < until {
        thread::sleep(Duration::from_millis(50));
    }
    let lines = env_lines(&case, NAME);
    let stopped = runner.stop_session();
    assert!(ready.exists());
    assert_eq!(stopped, Some((Phase::Green, "claude")));
    assert_eq!(lines.len(), 1);
    own_folder(&case, &claude_tmp(&case), std::process::id());
}

#[test] // Criterion 8.
fn claude_refusing_to_start_its_sandbox_is_a_port_failure() {
    for (fixture, reason) in [
        (
            "claude-sandbox-stderr.txt",
            "sandbox is enabled but dependencies are missing",
        ),
        (
            "claude-sandbox-settings-stderr.txt",
            "the settings passed with --settings or the SDK's settings option configure the sandbox but failed validation, so none of them apply. Fix them and start again",
        ),
    ] {
        let result = sandbox("claude", 1, &[], &[fixture]);
        match result {
            Err(ToolError::Failed { what, detail }) => {
                assert_eq!(what, "claude sandbox");
                assert_eq!(
                    detail,
                    format!(
                        "claude cannot start its sandbox: Error: sandbox required but unavailable: {reason}{SANDBOX_TAIL}"
                    )
                );
            }
            other => panic!("expected sandbox port failure: {other:?}"),
        }
    }
}

#[test] // Criterion 9: controls.
fn other_sandbox_ends_including_timeout_stay_session_ends() {
    for (agent, code, stdout) in [
        ("claude", 0, &[][..]),
        ("claude", 1, &["claude-green-result.json"][..]),
        ("codex", 1, &[][..]),
    ] {
        assert_eq!(
            end(sandbox(agent, code, stdout, &["claude-sandbox-stderr.txt"])).exit_code(),
            Some(code)
        );
    }
    let case = Case::new("timeout-sandbox");
    assert!(
        end(run_agent(
            &case,
            "claude",
            &Fake {
                stdout: &[],
                stderr: &["claude-sandbox-stderr.txt"],
                extra: "/bin/sleep 300",
                code: 1,
                ..Fake::default()
            },
            &[("PATH", "/usr/bin:/bin")],
            1
        ))
        .timed_out()
    );
}
