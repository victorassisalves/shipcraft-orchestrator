#[allow(dead_code)]
#[path = "fixtures/support.rs"]
mod support;
use shipmaster_adapter_agent::AgentCli;
use shipmaster_core::{AgentRunner, Phase, SessionRequest};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;
use support::*;

fn program(case: &Case, agent: &str, body: &str) -> PathBuf {
    let path = case.root.join("bin").join(agent);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    path
}

#[test] // AC 24: a deadline crossing cannot turn a normal exit into a timeout.
fn claude_normal_exit_near_deadline_is_never_timed_out() {
    let case = Case::new("review-deadline");
    // Keep the immediate-exit fake entirely in shell builtins: an external
    // command gives the timeout kill time to arrive before the shell can exit.
    let result = r#"printf '%s\n' '{"type":"result","result":"done","is_error":false}'"#;
    let mut contradictory = Vec::new();
    for (shape, body, timeout) in [
        (
            "immediate",
            format!("{result}\nexit 0"),
            Duration::from_nanos(1),
        ),
        (
            "near-deadline",
            format!("{result}\n/bin/sleep 0.099\nexit 0"),
            Duration::from_millis(100),
        ),
    ] {
        let fake = program(&case, "claude", &body);
        let runner =
            AgentCli::with_programs(&fake, &fake).with_environment(&[("PATH", "/usr/bin:/bin")]);
        let req = SessionRequest::new(
            &role("claude", None, None),
            Phase::Green,
            &case.project,
            PROMPT,
            timeout,
        );
        let mut normal_exits = 0;
        let mut timeouts = 0;
        for attempt in 1..=30 {
            let got = end(runner.run(&req));
            normal_exits += usize::from(got.exit_code().is_some());
            timeouts += usize::from(got.timed_out());
            if got.timed_out() && got.exit_code().is_some() {
                contradictory.push((shape, attempt, got.exit_code()));
            }
        }
        eprintln!("{shape}: 30 attempts: {normal_exits} normal exits, {timeouts} timeouts");
    }
    assert!(
        contradictory.is_empty(),
        "{} of 60 sessions had both an exit code and timed_out=true (every timed out result must have exit None): {contradictory:?}",
        contradictory.len()
    );
}

#[test] // AC 25. Top-level so the child can select this bare name with --exact.
fn relative_tmpdir_preserves_codex_final_message_and_absolute_output_path() {
    if std::env::var_os("ORQ_ITEM005_TMP_CHILD").is_some() {
        let root = PathBuf::from(std::env::var_os("ORQ_ITEM005_CASE").unwrap());
        let fake = root.join("bin/codex");
        let got = end(AgentCli::with_programs(&fake, &fake).run(&request(
            &role("codex", None, None),
            Phase::Red,
            &root.join("project"),
            PROMPT,
            20,
        )));
        let recorded = fs::read_to_string(root.join("rec/output-path")).unwrap();
        assert_eq!(got.final_message(), Some("final from fake"));
        let out = Path::new(&recorded);
        assert!(out.is_absolute(), "relative -o path: {out:?}");
        assert!(
            out.starts_with(root.join("cwd/tmp").canonicalize().unwrap()),
            "-o must resolve TMPDIR against the runner's cwd: {out:?}"
        );
        return;
    }
    let case = Case::new("review-relative-tmpdir");
    fs::create_dir_all(case.root.join("cwd/tmp")).unwrap();
    fs::create_dir(case.root.join("project")).unwrap();
    program(
        &case,
        "codex",
        &format!(
            r#"rec={}
out=
while [ $# -gt 0 ]; do if [ "$1" = -o ] && [ $# -gt 1 ]; then out=$2; fi; shift; done
printf '%s' "$out" > "$rec/output-path"
printf 'final from fake' > "$out"
/bin/cat {}
exit 0"#,
            quote(&case.rec),
            quote(&fixture("codex-red-events.jsonl"))
        ),
    );
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "relative_tmpdir_preserves_codex_final_message_and_absolute_output_path",
            "--nocapture",
        ])
        .env("ORQ_ITEM005_TMP_CHILD", "1")
        .env("ORQ_ITEM005_CASE", &case.root)
        .env("TMPDIR", "tmp")
        .current_dir(case.root.join("cwd"))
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
        case.rec.join("output-path").exists(),
        "the exact child test must actually run"
    );
    assert_eq!(fs::read_dir(case.root.join("cwd/tmp")).unwrap().count(), 0);
}
