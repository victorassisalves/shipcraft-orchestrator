//! Item 145: a noted session passes its complete prompt over a closed input pipe.
#[allow(dead_code)]
#[path = "fixtures/support.rs"]
mod support;
use shipmaster_core::{AgentRunner, Phase};
use std::{fs, os::unix::fs::PermissionsExt, sync::mpsc, thread, time::Duration};
use support::*;
const CLAUDE_SETTINGS: &str = r#"{"permissions":{"deny":["Bash(git push:*)","Bash(gh:*)","Bash(shipcraft pr:*)","Bash(shipcraft merge:*)","Bash(shipcraft red:*)","Bash(shipmaster:*)","Bash(orq:*)","WebFetch","WebSearch","SendMessage","ListAgents","RemoteTrigger","CronCreate","PushNotification"]},"disableAllHooks":true,"disableClaudeAiConnectors":true,"sandbox":{"enabled":true,"failIfUnavailable":true,"autoAllowBashIfSandboxed":false,"allowUnsandboxedCommands":false,"excludedCommands":[],"network":{"allowedDomains":[],"strictAllowlist":true}}}"#;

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

#[test]
fn the_prompt_and_the_note_go_by_standard_input() {
    let prompt = "You are the RED session. ' \\ é\n-start";
    let input = "author: keep this key=value\nsecond line\n";
    for agent in ["codex", "claude"] {
        for options in [false, true] {
            let case = Case::new("145-input");
            let model = options.then_some("test-model");
            let effort = options.then_some("medium");
            let req = request(
                &role(agent, model, effort),
                Phase::Red,
                &case.project,
                prompt,
                10,
            )
            .with_input(input);
            assert_eq!(req.prompt(), prompt);
            assert_eq!(req.input(), Some(input));
            let got = end(case.runner(&Fake::default()).run(&req));
            assert_eq!(got.exit_code(), Some(0));
            let args = normalized(case.args());
            let expected = if agent == "codex" {
                let mut args = expected_codex(
                    &case,
                    if options {
                        &["-m", "test-model", "-c", "model_reasoning_effort=medium"]
                    } else {
                        &[]
                    },
                );
                *args.last_mut().unwrap() = "-".into();
                args
            } else {
                let mut args = vec![
                    "-p",
                    "--permission-mode",
                    "auto",
                    "--output-format",
                    "stream-json",
                    "--verbose",
                ];
                if options {
                    args.extend(["--model", "test-model", "--effort", "medium"]);
                }
                args.extend([
                    "--setting-sources",
                    "project",
                    "--strict-mcp-config",
                    "--no-chrome",
                    "--settings",
                    CLAUDE_SETTINGS,
                ]);
                args.into_iter().map(str::to_owned).collect()
            };
            assert_eq!(args, expected);
            assert!(
                case.text("stdin") == format!("{prompt}\n\n{input}"),
                "the child must receive the whole input before EOF"
            );
        }
    }
}
#[test]
fn a_child_that_does_not_read_does_not_hang() {
    for mode in ["exit", "sleep", "write-first"] {
        let case = Case::new(mode);
        let program = case.fake("codex", &Fake::default());
        let action = match mode {
            "exit" => "exit 0".to_owned(),
            "sleep" => "/bin/sleep 60".to_owned(),
            _ => format!(
                "/usr/bin/head -c 200000 /dev/zero\n/bin/cat > {}\n",
                quote(&case.rec.join("stdin"))
            ),
        };
        fs::write(&program, format!("#!/bin/sh\n{action}\n")).unwrap();
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
        let runner = shipmaster_adapter_agent::AgentCli::with_programs(&program, &program)
            .with_environment(&[("PATH", "/usr/bin:/bin")]);
        let prompt = "p ".repeat(50000);
        let input = "n".repeat(8192);
        let req = request(
            &role("codex", None, None),
            Phase::Red,
            &case.project,
            &prompt,
            1,
        )
        .with_input(&input);
        let (tx, rx) = mpsc::channel();
        let join = thread::spawn(move || {
            tx.send(runner.run(&req)).ok();
        });
        let result = end(rx
            .recv_timeout(Duration::from_secs(12))
            .expect("input writer must not block the session"));
        join.join().unwrap();
        assert_eq!(result.timed_out(), mode == "sleep");
        if mode != "sleep" {
            assert_eq!(result.exit_code(), Some(0));
        }
        if mode == "write-first" {
            assert!(
                case.text("stdin") == format!("{prompt}\n\n{input}"),
                "the child must receive the whole input before EOF"
            );
        }
    }
}
