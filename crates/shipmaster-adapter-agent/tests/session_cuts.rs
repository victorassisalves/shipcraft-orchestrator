include!("../../shipmaster-cli/tests/fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/support.rs"]
mod support;
use shipmaster_adapter_agent::{AgentCli, session_keeps};
use shipmaster_core::{AgentRunner, Phase, SessionEnd, ToolError};
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use support::*;

const COMMON: &[&str] = &[
    "GIT_TERMINAL_PROMPT",
    "GIT_CEILING_DIRECTORIES",
    "XDG_CONFIG_HOME",
    "PATH",
    "HOME",
    "USER",
    "LOGNAME",
    "SHELL",
    "TMPDIR",
    "TERM",
    "LANG",
    "TZ",
    "LC_ALL",
    "LC_CTYPE",
    "CARGO_HOME",
    "RUSTUP_HOME",
    "RUSTUP_TOOLCHAIN",
    "ORQ_SESSION",
    "ORQ_ITEM044_CHILD",
    "ORQ_",
];
const CODEX_LOGIN: &[&str] = &["CODEX_HOME", "OPENAI_API_KEY"];
const CLAUDE_LOGIN: &[&str] = &[
    "ANTHROPIC_API_KEY",
    "ANTHROPIC_AUTH_TOKEN",
    "ANTHROPIC_BASE_URL",
    "CLAUDE_CODE_OAUTH_TOKEN",
    "CLAUDE_CONFIG_DIR",
];
const CODEX_TAIL: &str =
    "; check that codex exec --help lists that flag, and update codex if it does not";
const CLAUDE_TAIL: &str =
    "; check that claude --help lists that flag, and update claude if it does not";

fn flags(
    agent: &str,
    code: i32,
    stdout: &[&str],
    stderr: &[&str],
) -> Result<SessionEnd, ToolError> {
    let case = Case::new("session-flags");
    let result = case
        .runner(&Fake {
            stdout,
            stderr,
            code,
            ..Fake::default()
        })
        .run(&request(
            &role(agent, None, None),
            Phase::Red,
            &case.project,
            PROMPT,
            20,
        ));
    if agent == "codex" {
        clean_output_path(&case.args(), &case.project);
    }
    result
}

fn failed(result: Result<SessionEnd, ToolError>) -> (String, String) {
    match result {
        Err(ToolError::Failed { what, detail }) => (what, detail),
        other => panic!("expected port failure: {other:?}"),
    }
}

#[test] // AC 1: control.
fn common_names_are_kept_for_every_agent() {
    for agent in ["codex", "claude", "gemini", ""] {
        for name in COMMON {
            assert!(session_keeps(agent, OsStr::new(name)), "{agent}: {name}");
        }
    }
}

#[test] // AC 2.
fn everything_else_including_near_misses_is_dropped() {
    for agent in ["codex", "claude"] {
        for name in [
            "SSH_AUTH_SOCK",
            "GH_TOKEN",
            "GITHUB_TOKEN",
            "AWS_SECRET_ACCESS_KEY",
            "CARGO_REGISTRY_TOKEN",
            "CARGO_TARGET_DIR",
            "CLAUDE_CODE_MESSAGING_TOKEN",
            "CLAUDECODE",
            "SHIPCRAFT_LOCK",
            "GIT_CONFIG_GLOBAL",
            "path",
            "Path",
            "orq_session",
            "lc_all",
            "LC",
            "ORQ",
            "PATH2",
            "XPATH",
            "",
        ]
        .into_iter()
        .map(OsStr::new)
        .chain([
            OsStr::from_bytes(b"LC_\xff"),
            OsStr::from_bytes(b"ORQ_\xff"),
        ]) {
            assert!(!session_keeps(agent, name), "{agent}: {name:?}");
        }
    }
}

#[test] // AC 3.
fn each_agent_keeps_only_its_own_login_variables() {
    for (owner, names) in [("codex", CODEX_LOGIN), ("claude", CLAUDE_LOGIN)] {
        for name in names {
            for agent in ["codex", "claude", "gemini"] {
                assert_eq!(
                    session_keeps(agent, OsStr::new(name)),
                    agent == owner,
                    "{agent}: {name}"
                );
            }
        }
    }
}

#[test] // AC 4. Bare name required by libtest --exact.
fn inherited_environment_keeps_only_the_allowed_names() {
    if std::env::var_os("ORQ_ITEM044_CHILD").is_some() {
        let root = PathBuf::from(std::env::var_os("ORQ_ITEM044_CASE").unwrap());
        let agent = std::env::var("ORQ_ITEM044_AGENT").unwrap();
        let fake = root.join("bin").join(&agent);
        end(AgentCli::with_programs(&fake, &fake)
            .with_item("044")
            .run(&request(
                &role(&agent, None, None),
                Phase::Fix,
                &root.join("project with spaces"),
                PROMPT,
                20,
            )));
        return;
    }
    for agent in ["codex", "claude"] {
        let case = Case::new("inherited-session-cuts");
        case.fake(agent, &Fake::default());
        let output = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "inherited_environment_keeps_only_the_allowed_names",
                "--nocapture",
            ])
            .stdin(Stdio::null())
            .envs([
                ("ORQ_ITEM044_CHILD", "1"),
                ("ORQ_ITEM044_AGENT", agent),
                ("ORQ_SESSION", "outer-marker-044"),
                ("SSH_AUTH_SOCK", "/tmp/agent.sock"),
                ("GH_TOKEN", "gh-secret-044"),
                ("GITHUB_TOKEN", "github-secret-044"),
                ("AWS_SECRET_ACCESS_KEY", "aws-secret-044"),
                ("CLAUDE_CODE_MESSAGING_TOKEN", "msg-secret-044"),
                ("CARGO_REGISTRY_TOKEN", "cargo-secret-044"),
                ("KEEP_ME", "1"),
                ("LC_ALL", "C"),
                ("XDG_CONFIG_HOME", "/tmp/xdg-044"),
                ("OPENAI_API_KEY", "codex-login-044"),
                ("ANTHROPIC_API_KEY", "claude-login-044"),
                ("SHIPCRAFT_X", "hook-state-044"),
                ("PATH", "/usr/bin:/bin"),
            ])
            .env("ORQ_ITEM044_CASE", &case.root)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        assert!(case.rec.join("argc").exists(), "exact child test must run");
        let env = case.text("env");
        for line in [
            "ORQ_ITEM044_CHILD=1",
            "ORQ_SESSION=044",
            "LC_ALL=C",
            "XDG_CONFIG_HOME=/tmp/xdg-044",
            "PATH=/usr/bin:/bin",
        ] {
            assert!(env.lines().any(|l| l == line), "{agent}: missing {line}");
        }
        assert!(env.lines().any(|l| l.starts_with("HOME=")));
        let (login, other) = if agent == "codex" {
            ("OPENAI_API_KEY=codex-login-044", "claude-login-044")
        } else {
            ("ANTHROPIC_API_KEY=claude-login-044", "codex-login-044")
        };
        assert!(env.lines().any(|l| l == login));
        for forbidden in [
            other,
            "SSH_AUTH_SOCK=",
            "gh-secret-044",
            "github-secret-044",
            "aws-secret-044",
            "msg-secret-044",
            "cargo-secret-044",
            "KEEP_ME=",
            "hook-state-044",
            "outer-marker-044",
            "CARGO_MANIFEST_DIR=",
        ] {
            assert!(!env.contains(forbidden), "{agent}: leaked {forbidden}");
        }
    }
}

#[test] // AC 5: control.
fn explicit_environment_is_not_filtered() {
    for agent in ["codex", "claude"] {
        let case = Case::new("explicit-session-cuts");
        end(case
            .runner(&Fake::default())
            .with_environment(&[
                ("PATH", "/usr/bin:/bin"),
                ("SSH_AUTH_SOCK", "/tmp/explicit.sock"),
                ("KEEP_ME", "1"),
            ])
            .run(&request(
                &role(agent, None, None),
                Phase::Red,
                &case.project,
                PROMPT,
                20,
            )));
        let env = case.text("env");
        for line in ["SSH_AUTH_SOCK=/tmp/explicit.sock", "KEEP_ME=1"] {
            assert!(env.lines().any(|l| l == line), "{agent}: {line}");
        }
    }
}

#[test] // AC 6.
fn codex_rejecting_an_orq_flag_is_a_port_failure() {
    let line = "error: unexpected argument '--ignore-rules' found";
    for (code, stdout, stderr, expected_line) in [
        (2, &[][..], &["codex-flag-usage-stderr.txt"][..], line),
        (
            2,
            &[][..],
            &[
                "codex-unknown-model-stderr.txt",
                "codex-flag-usage-stderr.txt",
            ][..],
            line,
        ),
        (
            2,
            &["blank-line.txt"][..],
            &["codex-flag-usage-stderr.txt"][..],
            line,
        ),
        (
            1,
            &[][..],
            &["codex-feature-stderr.txt"][..],
            "Error: Unknown feature flag: apps",
        ),
    ] {
        assert_eq!(
            failed(flags("codex", code, stdout, stderr)),
            (
                "codex session flags".into(),
                format!(
                    "codex rejected a flag {me} gives it: {expected_line}{CODEX_TAIL}",
                    me = me!()
                ),
            )
        );
    }
}

#[test] // AC 7.
fn claude_rejecting_an_orq_flag_is_a_port_failure() {
    assert_eq!(
        failed(flags("claude", 1, &[], &["claude-flag-usage-stderr.txt"])),
        (
            "claude session flags".into(),
            format!(
                "claude rejected a flag {me} gives it: error: unknown option '--strict-mcp-config'{CLAUDE_TAIL}",
                me = me!()
            ),
        )
    );
}

#[test] // AC 8: controls.
fn other_ends_including_timeout_stay_session_ends() {
    for (agent, code, stdout, stderr) in [
        ("codex", 2, &[][..], &["codex-unknown-model-stderr.txt"][..]),
        ("codex", 0, &[][..], &["codex-flag-usage-stderr.txt"][..]),
        (
            "codex",
            2,
            &["codex-red-events.jsonl"][..],
            &["codex-flag-usage-stderr.txt"][..],
        ),
        (
            "claude",
            1,
            &[][..],
            &["claude-unknown-model-stderr.txt"][..],
        ),
        (
            "claude",
            1,
            &["claude-green-result.json"][..],
            &["claude-flag-usage-stderr.txt"][..],
        ),
        ("codex", 1, &[][..], &["claude-flag-usage-stderr.txt"][..]),
        ("claude", 2, &[][..], &["codex-flag-usage-stderr.txt"][..]),
    ] {
        assert_eq!(
            end(flags(agent, code, stdout, stderr)).exit_code(),
            Some(code)
        );
    }
    let case = Case::new("timeout-session-cuts");
    let result = case
        .runner(&Fake {
            stdout: &[],
            stderr: &["codex-flag-usage-stderr.txt"],
            extra: "/bin/sleep 300",
            code: 2,
            ..Fake::default()
        })
        .run(&request(
            &role("codex", None, None),
            Phase::Red,
            &case.project,
            PROMPT,
            1,
        ));
    clean_output_path(&case.args(), &case.project);
    assert!(end(result).timed_out());
}

#[test] // AC 9.
fn control_characters_never_reach_the_failure_detail() {
    let (_, detail) = failed(flags(
        "claude",
        1,
        &[],
        &["claude-flag-usage-control-stderr.txt"],
    ));
    assert_eq!(
        detail,
        format!(
            "claude rejected a flag {me} gives it: error: unknown option '--settings'[0m{CLAUDE_TAIL}",
            me = me!()
        )
    );
}
