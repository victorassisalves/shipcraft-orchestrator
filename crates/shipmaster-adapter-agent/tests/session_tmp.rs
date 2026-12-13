#[allow(dead_code)]
#[path = "fixtures/support.rs"]
mod support;
use shipmaster_adapter_agent::AgentCli;
use shipmaster_core::{AgentRunner, Phase, SessionEnd, ToolError};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use support::*;

const PROBE: &str = r#"if [ -n "$TMPDIR" ] && [ -d "$TMPDIR" ] && /usr/bin/touch "$TMPDIR/probe-045"; then printf yes > "$rec/tmp-ok"; else printf no > "$rec/tmp-ok"; fi"#;

fn env_lines(case: &Case, name: &str) -> Vec<String> {
    let prefix = format!("{name}=");
    case.text("env")
        .lines()
        .filter(|line| line.starts_with(&prefix))
        .map(str::to_owned)
        .collect()
}

fn expected_tmp(case: &Case) -> PathBuf {
    let args = case.args();
    let index = args.iter().position(|arg| arg == "-o").unwrap();
    Path::new(&args[index + 1]).parent().unwrap().join("tmp")
}

fn run_codex(
    case: &Case,
    spec: &Fake<'_>,
    given: &[(&str, &str)],
    seconds: u64,
) -> Result<SessionEnd, ToolError> {
    case.runner(spec).with_environment(given).run(&request(
        &role("codex", None, None),
        Phase::Red,
        &case.project,
        PROMPT,
        seconds,
    ))
}

#[test] // Criterion 1.
fn codex_gets_a_fresh_writable_tmpdir_beside_output_and_cleans_it() {
    let mut previous = None;
    for _ in 0..2 {
        let case = Case::new("own-tmpdir");
        end(run_codex(
            &case,
            &Fake {
                extra: PROBE,
                ..Fake::default()
            },
            &[("PATH", "/usr/bin:/bin")],
            20,
        ));
        let tmp = expected_tmp(&case);
        assert_eq!(
            env_lines(&case, "TMPDIR"),
            [format!("TMPDIR={}", tmp.display())]
        );
        assert_eq!(
            env_lines(&case, "TMPPREFIX"),
            [format!("TMPPREFIX={}/zsh", tmp.display())]
        );
        assert_eq!(case.text("tmp-ok"), "yes");
        assert!(!tmp.starts_with(&case.project));
        clean_output_path(&case.args(), &case.project);
        assert!(!tmp.exists());
        if let Some(previous) = previous {
            assert_ne!(tmp, previous);
        }
        previous = Some(tmp);
    }
}

#[test] // Criterion 2: an explicit base must not share another session's scratch space.
fn codex_replaces_given_tmpdir_and_tmpprefix_without_writing_given_folder() {
    let case = Case::new("given-tmpdir");
    let given = case.root.join("given");
    fs::create_dir(&given).unwrap();
    let prefix = given.join("zsh");
    end(run_codex(
        &case,
        &Fake {
            extra: PROBE,
            ..Fake::default()
        },
        &[
            ("PATH", "/usr/bin:/bin"),
            ("TMPDIR", given.to_str().unwrap()),
            ("TMPPREFIX", prefix.to_str().unwrap()),
        ],
        20,
    ));
    let tmp = expected_tmp(&case);
    assert_eq!(
        env_lines(&case, "TMPDIR"),
        [format!("TMPDIR={}", tmp.display())]
    );
    assert_eq!(
        env_lines(&case, "TMPPREFIX"),
        [format!("TMPPREFIX={}/zsh", tmp.display())]
    );
    assert_eq!(case.text("tmp-ok"), "yes");
    assert_eq!(fs::read_dir(&given).unwrap().count(), 0);
    clean_output_path(&case.args(), &case.project);
}

#[test] // Criterion 3: control, the other agent keeps its environment.
fn claude_keeps_given_tmpdir_and_gets_no_tmpprefix_or_default_tmpdir() {
    for given in [true, false] {
        let case = Case::new("claude-tmpdir");
        let runner = case.runner(&Fake::default());
        let runner = if given {
            runner.with_environment(&[("PATH", "/usr/bin:/bin"), ("TMPDIR", "/tmp/given-045")])
        } else {
            runner
        };
        end(runner.run(&request(
            &role("claude", None, None),
            Phase::Green,
            &case.project,
            PROMPT,
            20,
        )));
        let expected = if given {
            vec!["TMPDIR=/tmp/given-045"]
        } else {
            vec![]
        };
        assert_eq!(env_lines(&case, "TMPDIR"), expected);
        assert!(env_lines(&case, "TMPPREFIX").is_empty());
    }
}

#[test] // Criterion 4. Bare name required by libtest --exact.
fn inherited_tmpdir_is_replaced_for_codex_and_kept_for_claude() {
    if std::env::var_os("ORQ_ITEM045_CHILD").is_some() {
        let root = PathBuf::from(std::env::var_os("ORQ_ITEM045_CASE").unwrap());
        let agent = std::env::var("ORQ_ITEM045_AGENT").unwrap();
        let fake = root.join("bin").join(&agent);
        end(AgentCli::with_programs(&fake, &fake)
            .with_item("045")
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
        let case = Case::new("inherited-tmpdir");
        case.fake(
            agent,
            &Fake {
                extra: PROBE,
                ..Fake::default()
            },
        );
        let own = case.root.join("orq-tmp");
        fs::create_dir(&own).unwrap();
        let output = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "inherited_tmpdir_is_replaced_for_codex_and_kept_for_claude",
                "--nocapture",
            ])
            .stdin(Stdio::null())
            .envs([
                ("ORQ_ITEM045_CHILD", "1"),
                ("ORQ_ITEM045_AGENT", agent),
                ("PATH", "/usr/bin:/bin"),
            ])
            .env("ORQ_ITEM045_CASE", &case.root)
            .env("TMPDIR", &own)
            .env("TMPPREFIX", own.join("zsh"))
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        assert!(case.rec.join("argc").exists(), "exact child test must run");
        assert_eq!(case.text("tmp-ok"), "yes");
        if agent == "codex" {
            let tmp = expected_tmp(&case);
            assert!(tmp.starts_with(fs::canonicalize(&own).unwrap()));
            assert_eq!(
                env_lines(&case, "TMPDIR"),
                [format!("TMPDIR={}", tmp.display())]
            );
            assert_eq!(
                env_lines(&case, "TMPPREFIX"),
                [format!("TMPPREFIX={}/zsh", tmp.display())]
            );
            assert_eq!(fs::read_dir(&own).unwrap().count(), 0);
        } else {
            assert_eq!(
                env_lines(&case, "TMPDIR"),
                [format!("TMPDIR={}", own.display())]
            );
            assert!(env_lines(&case, "TMPPREFIX").is_empty());
            assert!(own.join("probe-045").exists());
        }
    }
}

#[test] // Criterion 5: failed exit, rejected flags and timeout all clean up.
fn codex_tmpdir_is_writable_and_removed_on_every_end() {
    let timeout_probe = format!("{PROBE}\n/bin/sleep 300");
    for (stdout, stderr, extra, code, seconds) in [
        (&["codex-red-events.jsonl"][..], &[][..], PROBE, 1, 20),
        (&[][..], &["codex-flag-usage-stderr.txt"][..], PROBE, 2, 20),
        (
            &["codex-red-events.jsonl"][..],
            &[][..],
            timeout_probe.as_str(),
            0,
            5,
        ),
    ] {
        let case = Case::new("end-tmpdir");
        let result = run_codex(
            &case,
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
        match code {
            1 => assert_eq!(end(result).exit_code(), Some(1)),
            2 => assert!(
                matches!(&result, Err(ToolError::Failed { what, .. }) if what == "codex session flags"),
                "{result:?}"
            ),
            _ => assert!(end(result).timed_out()),
        }
        assert_eq!(case.text("tmp-ok"), "yes");
        clean_output_path(&case.args(), &case.project);
        assert!(!expected_tmp(&case).exists());
    }
}
