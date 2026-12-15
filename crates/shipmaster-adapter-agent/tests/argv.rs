include!("../../shipmaster-cli/tests/fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/support.rs"]
mod support;
use shipmaster_adapter_agent::AgentCli;
use shipmaster_core::{AgentRunner, Phase, SessionRequest, ToolError};
use std::{fs, time::Duration};
use support::*;

const CLAUDE_SETTINGS: &str = r#"{"permissions":{"deny":["Bash(git push:*)","Bash(gh:*)","Bash(shipcraft pr:*)","Bash(shipcraft merge:*)","Bash(shipcraft red:*)","Bash(shipmaster:*)","Bash(orq:*)","WebFetch","WebSearch","SendMessage","ListAgents","RemoteTrigger","CronCreate","PushNotification"]},"disableAllHooks":true,"disableClaudeAiConnectors":true,"sandbox":{"enabled":true,"failIfUnavailable":true,"autoAllowBashIfSandboxed":false,"allowUnsandboxedCommands":false,"excludedCommands":[],"network":{"allowedDomains":[],"strictAllowlist":true}}}"#;

fn invoke(
    case: &Case,
    agent: &str,
    model: Option<&str>,
    effort: Option<&str>,
    phase: Phase,
    prompt: &str,
) -> Vec<String> {
    end(case.runner(&Fake::default()).run(&request(
        &role(agent, model, effort),
        phase,
        &case.project,
        prompt,
        20,
    )));
    let args = case.args();
    assert_eq!(
        fs::canonicalize(case.text("cwd").trim()).unwrap(),
        case.project
    );
    if agent == "codex" {
        clean_output_path(&args, &case.project);
    }
    args
}
fn expected_codex(case: &Case, options: &[&str]) -> Vec<String> {
    let mut args = vec!["exec".to_owned()];
    args.extend(options.iter().map(|s| (*s).into()));
    args.extend(
        [
            "-s",
            "workspace-write",
            "-C",
            case.project.to_str().unwrap(),
            "--json",
            "-o",
            "<output>",
            "--ignore-user-config",
            "--ignore-rules",
            "-c",
            "sandbox_workspace_write.network_access=false",
            "-c",
            "sandbox_workspace_write.writable_roots=[]",
            "-c",
            "sandbox_workspace_write.exclude_slash_tmp=true",
            "-c",
            r#"shell_environment_policy.include_only=["PATH","HOME","USER","LOGNAME","SHELL","TMPDIR","TMPPREFIX","TERM","LANG","TZ","XDG_CONFIG_HOME","GIT_CEILING_DIRECTORIES","GIT_TERMINAL_PROMPT","CARGO_HOME","RUSTUP_HOME","RUSTUP_TOOLCHAIN","LC_*","SHIPMASTER_*","ORQ_*"]"#,
            "--disable",
            "apps",
            "--disable",
            "plugins",
            "--disable",
            "remote_plugin",
            "--disable",
            "browser_use",
            "--disable",
            "browser_use_external",
            "--disable",
            "in_app_browser",
            "--disable",
            "computer_use",
            PROMPT,
        ]
        .map(str::to_owned),
    );
    args
}
#[test] // AC 7
fn codex_full_argv_canonicalizes_directory_and_cleans_output() {
    let case = Case::new("full-codex");
    fs::create_dir(case.project.join("sub")).unwrap();
    let dir = case.project.join("sub/..");
    end(case.runner(&Fake::default()).run(&request(
        &role("codex", Some("gpt-6.1-sol"), Some("medium")),
        Phase::Red,
        &dir,
        PROMPT,
        20,
    )));
    let args = case.args();
    assert_eq!(args.len(), 37);
    clean_output_path(&args, &case.project);
    assert_eq!(
        normalized(args),
        expected_codex(
            &case,
            &["-m", "gpt-6.1-sol", "-c", "model_reasoning_effort=medium"]
        )
    );
    assert_eq!(
        fs::canonicalize(case.text("cwd").trim()).unwrap(),
        case.project
    );
}
#[test] // AC 8a
fn codex_absent_and_blank_options_add_no_defaults() {
    for (model, effort) in [
        (None, None),
        (Some(""), Some("  ")),
        (Some("\t"), Some("\n")),
    ] {
        let case = Case::new("blank-options");
        assert_eq!(
            normalized(invoke(&case, "codex", model, effort, Phase::Red, PROMPT)),
            expected_codex(&case, &[])
        );
    }
}
#[test] // AC 8b, nonblank surrounding spaces are preserved.
fn codex_model_only_and_effort_only_keep_exact_values() {
    for (model, effort, options) in [
        (Some(" model "), None, vec!["-m", " model "]),
        (
            None,
            Some(" medium "),
            vec!["-c", "model_reasoning_effort= medium "],
        ),
    ] {
        let case = Case::new("one-option");
        assert_eq!(
            normalized(invoke(&case, "codex", model, effort, Phase::Red, PROMPT)),
            expected_codex(&case, &options)
        );
    }
}
#[test] // AC 9a
fn bare_claude_argv_uses_auto_and_no_model_defaults() {
    for (model, effort) in [(None, None), (Some("  "), Some(""))] {
        let case = Case::new("bare-claude");
        assert_eq!(
            invoke(&case, "claude", model, effort, Phase::Green, PROMPT),
            [
                "-p",
                "--permission-mode",
                "auto",
                "--output-format",
                "stream-json",
                "--verbose",
                "--setting-sources",
                "project",
                "--strict-mcp-config",
                "--no-chrome",
                "--settings",
                CLAUDE_SETTINGS,
                PROMPT
            ]
        );
    }
}
#[test] // AC 9b
fn claude_full_and_independent_options_use_exact_argv() {
    for (model, effort, options) in [
        (
            Some("claude-opus-5-5"),
            Some("high"),
            vec!["--model", "claude-opus-5-5", "--effort", "high"],
        ),
        (Some(" model "), None, vec!["--model", " model "]),
        (None, Some(" high "), vec!["--effort", " high "]),
    ] {
        let case = Case::new("claude-options");
        let mut expected = vec![
            "-p",
            "--permission-mode",
            "auto",
            "--output-format",
            "stream-json",
            "--verbose",
        ];
        expected.extend(options);
        expected.extend([
            "--setting-sources",
            "project",
            "--strict-mcp-config",
            "--no-chrome",
            "--settings",
            CLAUDE_SETTINGS,
        ]);
        expected.push(PROMPT);
        assert_eq!(
            invoke(&case, "claude", model, effort, Phase::Green, PROMPT),
            expected
        );
    }
}
#[test] // AC 10; unique output paths are the only permitted difference.
fn phase_never_changes_either_agents_argv() {
    for agent in ["codex", "claude"] {
        let case = Case::new("phase-independent");
        let red = invoke(&case, agent, None, None, Phase::Red, PROMPT);
        let green = invoke(&case, agent, None, None, Phase::Green, PROMPT);
        if agent == "codex" {
            assert_ne!(red[7], green[7]);
            assert_ne!(
                std::path::Path::new(&red[7]).parent(),
                std::path::Path::new(&green[7]).parent()
            );
        }
        assert_eq!(normalized(red), normalized(green));
    }
}
#[test] // AC 11
fn prompt_is_one_verbatim_argument_and_never_resumes() {
    let prompt = " leading ' \" $HOME ` \\ \n\n é";
    for agent in ["codex", "claude"] {
        let case = Case::new("verbatim");
        let args = invoke(&case, agent, None, None, Phase::Red, prompt);
        assert_eq!(args.last().unwrap(), prompt);
        for forbidden in ["resume", "--resume", "--continue", "--last", "fork"] {
            assert!(!args.iter().any(|a| a == forbidden));
        }
    }
}
fn refused(result: Result<shipmaster_core::SessionEnd, ToolError>, what: &str) {
    assert!(
        matches!(&result, Err(ToolError::Refused(_))),
        "expected refusal: {result:?}"
    );
    if let Err(ToolError::Refused(r)) = result {
        assert_eq!(r.by(), me!());
        assert_eq!(r.what(), what);
        assert_eq!(r.text().lines().count(), 3);
    }
}
#[test] // AC 12a
fn unknown_agents_are_refused_before_timeout_prompt_or_directory() {
    for (agent, timeout) in [("gemini", 20), ("Codex", 20), ("", 20), ("gemini", 0)] {
        let case = Case::new("unknown");
        refused(
            case.runner(&Fake::default()).run(&request(
                &role(agent, None, None),
                Phase::Red,
                &case.root.join("missing"),
                "",
                timeout,
            )),
            format!("unknown agent {agent}").trim(),
        );
        case.never_ran();
    }
}
#[test] // AC 12b
fn zero_timeout_precedes_prompt_and_unsafe_prompts_never_start() {
    for (agent, prompt) in [
        ("codex", ""),
        ("codex", "resume"),
        ("codex", "-x do it"),
        ("codex", "--help"),
        ("codex", "-"),
        ("claude", "resume"),
    ] {
        let case = Case::new("bad-prompt");
        refused(
            case.runner(&Fake::default()).run(&request(
                &role(agent, None, None),
                Phase::Red,
                &case.root.join("missing"),
                prompt,
                20,
            )),
            &format!("the prompt cannot be passed to {agent} as an argument"),
        );
        case.never_ran();
    }
    for prompt in [PROMPT, ""] {
        let case = Case::new("zero-timeout");
        refused(
            case.runner(&Fake::default()).run(&request(
                &role("codex", None, None),
                Phase::Red,
                &case.project,
                prompt,
                0,
            )),
            "session timeout is zero",
        );
        case.never_ran();
    }
}
#[test] // AC 13, overflowing deadline is no deadline, not a panic.
fn missing_program_and_invalid_directories_are_distinct_prestart_errors() {
    let case = Case::new("missing-program");
    let missing = case.root.join("no program");
    let runner =
        AgentCli::with_programs(&missing, &missing).with_environment(&[("PATH", "/usr/bin:/bin")]);
    let req = request(
        &role("codex", None, None),
        Phase::Red,
        &case.project,
        PROMPT,
        20,
    );
    assert_eq!(
        runner.run(&req),
        Err(ToolError::Missing {
            program: missing.to_str().unwrap().into()
        })
    );
    let file = case.root.join("file");
    fs::write(&file, "file").unwrap();
    let valid_runner = case.runner(&Fake::default());
    for dir in [case.root.join("missing"), file] {
        let result = valid_runner.run(&request(
            &role("codex", None, None),
            Phase::Red,
            &dir,
            PROMPT,
            20,
        ));
        assert!(
            matches!(&result, Err(ToolError::Failed { what, detail }) if what == "codex session" && detail.contains(dir.to_str().unwrap())),
            "{result:?}"
        );
        case.never_ran();
    }
    let req = SessionRequest::new(
        &role("codex", None, None),
        Phase::Red,
        &case.project,
        PROMPT,
        Duration::MAX,
    );
    end(case.runner(&Fake::default()).run(&req));
}
