#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_github::GhCli;
use shipmaster_core::{ActionsRerun, ToolError};
use std::fs;
use support::*;
fn cli(c: &Case, stdout: &str, stderr: &str, code: i32) -> GhCli {
    fs::write(c.root.join("gh.stdout"), stdout).unwrap();
    fs::write(c.root.join("gh.stderr"), stderr).unwrap();
    let program = c.script(
        "gh",
        &format!(
            "printf '%s\\n' \"$@\" >> {}\n/bin/cat {}\n/bin/cat {} >&2\nexit {code}",
            quote(&c.root.join("gh.calls")),
            quote(&c.root.join("gh.stdout")),
            quote(&c.root.join("gh.stderr"))
        ),
    );
    GhCli::with_program(&c.project, &program).with_environment(&[
        ("PATH", c.root.join("bin").to_str().unwrap()),
        ("HOME", c.home.to_str().unwrap()),
    ])
}
fn calls(c: &Case) -> String {
    fs::read_to_string(c.root.join("gh.calls")).unwrap_or_default()
}
fn failed<T: std::fmt::Debug>(result: Result<T, ToolError>, want: &str) -> String {
    match result {
        Err(ToolError::Failed { what, detail }) => {
            assert_eq!(what, want);
            assert!(!detail.is_empty());
            detail
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn rerun_failed_runs_one_command() {
    for (n, output) in ["", "not JSON\nqueued\n", "{\"unexpected\":true}\n"]
        .iter()
        .enumerate()
    {
        let c = Case::new(&format!("rerun-ok-{n}"));
        let gh = cli(&c, output, "warning on stderr\n", 0);
        assert_eq!(gh.rerun_failed(4242), Ok(()));
        assert_eq!(calls(&c), "run\nrerun\n4242\n--failed\n");
    }
    let c = Case::new("rerun-large-id");
    let gh = cli(&c, "", "", 0);
    assert_eq!(gh.rerun_failed(u64::MAX), Ok(()));
    assert_eq!(calls(&c), format!("run\nrerun\n{}\n--failed\n", u64::MAX));
}
#[test]
fn a_refused_rerun_is_an_error() {
    for code in [1, 7] {
        let c = Case::new(&format!("rerun-failed-{code}"));
        let gh = cli(
            &c,
            "queued is not success\n",
            "first line\nHTTP 403: Resource not accessible by integration\n",
            code,
        );
        assert_eq!(
            failed(gh.rerun_failed(4242), "gh run rerun"),
            format!("exit {code}: HTTP 403: Resource not accessible by integration")
        );
        assert_eq!(calls(&c), "run\nrerun\n4242\n--failed\n");
    }
    let c = Case::new("rerun-missing");
    let program = c.root.join("missing-gh");
    let gh = GhCli::with_program(&c.project, &program);
    assert_eq!(
        gh.rerun_failed(4242),
        Err(ToolError::Missing {
            program: program.to_string_lossy().into_owned()
        })
    );
    assert!(calls(&c).is_empty());
}
