#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use serde_json::{Value, json};
use shipmaster_adapter_github::GhCli;
use shipmaster_core::{CheckRun, GITHUB_LOG_BYTES, GithubChecks, Sha, StatusState, ToolError};
use std::fs;
use support::*;
const H: &str = "68d2538787714139583150e290eeaac5d4742506";
const FIXTURE: &str = include_str!("fixtures/check-runs-suite-made.json");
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
fn check_runs_reads_the_latest_runs_of_that_name() {
    let c = Case::new("checks-latest");
    let gh = cli(&c, FIXTURE, "", 0);
    let expected = [
        CheckRun::new(
            "suite",
            StatusState::Failure,
            Some(4242),
            "https://github.com/o/r/actions/runs/4242/job/301",
        ),
        CheckRun::new(
            "suite",
            StatusState::Success,
            Some(4243),
            "https://github.com/o/r/actions/runs/4243/job/302",
        ),
        CheckRun::new(
            "suite",
            StatusState::Pending,
            Some(4244),
            "https://github.com/o/r/actions/runs/4244/job/303",
        ),
    ];
    let got = gh.check_runs(&Sha::parse(H).unwrap(), "suite").unwrap();
    assert_eq!(got, expected);
    for (got, expected) in got.iter().zip(&expected) {
        assert_eq!(
            (got.name(), got.state(), got.run(), got.url()),
            (
                expected.name(),
                expected.state(),
                expected.run(),
                expected.url()
            )
        );
    }
    assert_eq!(
        calls(&c),
        format!(
            "api\nrepos/{{owner}}/{{repo}}/commits/{H}/check-runs?check_name=suite&filter=latest&per_page=100\n"
        )
    );
}
#[test]
fn a_check_name_is_percent_encoded() {
    let c = Case::new("checks-encoded");
    let gh = cli(&c, "{\"total_count\":0,\"check_runs\":[]}", "", 0);
    assert_eq!(
        gh.check_runs(&Sha::parse(H).unwrap(), "lint check/β&x"),
        Ok(vec![])
    );
    assert_eq!(
        calls(&c),
        format!(
            "api\nrepos/{{owner}}/{{repo}}/commits/{H}/check-runs?check_name=lint%20check%2F%CE%B2%26x&filter=latest&per_page=100\n"
        )
    );
}
#[test]
fn check_runs_out_of_shape_or_not_read_are_errors() {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    for n in 0..5 {
        let c = Case::new(&format!("checks-invalid-{n}"));
        let mut value = fixture.clone();
        match n {
            0 => value["total_count"] = json!(4),
            1 => value["check_runs"][0]["conclusion"] = json!(1),
            2 => value["check_runs"][0]["name"] = Value::Null,
            _ => (),
        }
        let stdout = if n == 3 {
            "not json".into()
        } else {
            value.to_string()
        };
        let gh = cli(&c, &stdout, "HTTP 502: boom\n", if n == 4 { 1 } else { 0 });
        failed(gh.check_runs(&Sha::parse(H).unwrap(), "suite"), "gh api");
    }
}
#[test]
fn failed_log_keeps_githubs_log_in_the_file_given() {
    let c = Case::new("checks-log");
    let gh = cli(
        &c,
        "test\tRun tests\t2026-12-12T04:19:00Z failures:\r\n\u{1b}[31mt::a\u{1b}[0m panicked\n",
        "",
        0,
    );
    let root = c.root.join("git dir");
    gh.failed_log(4242, &root, "orq/github-ci-4242.log")
        .unwrap();
    assert_eq!(
        fs::read_to_string(root.join("orq/github-ci-4242.log")).unwrap(),
        "test\tRun tests\t2026-12-12T04:19:00Z failures:\n[31mt::a[0m panicked\n"
    );
    assert!(!root.join("orq/github-ci-4242.log.tmp").exists());
    assert_eq!(calls(&c), "run\nview\n4242\n--log-failed\n");
}
#[test]
fn failed_log_keeps_its_last_bytes_from_a_line_start() {
    let c = Case::new("checks-log-tail");
    let stdout = format!(
        "first line\n{}last line\n",
        format!("{}\n", "x".repeat(99)).repeat(GITHUB_LOG_BYTES / 100 + 10)
    );
    let gh = cli(&c, &stdout, "", 0);
    let root = c.root.join("git dir");
    gh.failed_log(4242, &root, "orq/github-ci-4242.log")
        .unwrap();
    let log = fs::read_to_string(root.join("orq/github-ci-4242.log")).unwrap();
    assert!(log.len() <= GITHUB_LOG_BYTES && log.len() > GITHUB_LOG_BYTES - 100);
    assert!(log.starts_with(&format!("{}\n", "x".repeat(99))));
    assert!(log.ends_with("last line\n"));
    assert!(stdout.ends_with(&log));
}
#[test]
fn a_failed_log_gh_cannot_read_writes_nothing() {
    let c = Case::new("checks-no-log");
    let gh = cli(
        &c,
        "partial output\n",
        "failed to get run log: log not found\n",
        1,
    );
    let root = c.root.join("git dir");
    assert_eq!(
        failed(
            gh.failed_log(9, &root, "orq/github-ci-9.log"),
            "gh run view"
        ),
        "exit 1: failed to get run log: log not found"
    );
    assert!(!root.join("orq/github-ci-9.log").exists());
    assert!(!root.join("orq/github-ci-9.log.tmp").exists());
    assert_eq!(calls(&c), "run\nview\n9\n--log-failed\n");
}
#[cfg(unix)]
#[test]
fn failed_log_never_writes_through_a_symlink() {
    use std::os::unix::fs::symlink;
    for n in 0..3 {
        let c = Case::new(&format!("checks-link-{n}"));
        let root = c.root.join("git dir");
        let log = root.join("orq/github-ci-4242.log");
        let tmp = root.join("orq/github-ci-4242.log.tmp");
        let target = c.root.join("target");
        fs::write(&target, "keep\n").unwrap();
        fs::create_dir_all(&root).unwrap();
        if n == 0 {
            fs::create_dir(c.root.join("elsewhere")).unwrap();
            symlink(c.root.join("elsewhere"), root.join("orq")).unwrap();
        } else {
            fs::create_dir(root.join("orq")).unwrap();
            symlink(&target, if n == 1 { &tmp } else { &log }).unwrap();
        }
        let gh = cli(&c, "test\tRun tests\tfailed\n", "", 0);
        let result = gh.failed_log(4242, &root, "orq/github-ci-4242.log");
        if n == 2 {
            result.unwrap();
            assert!(!fs::symlink_metadata(&log).unwrap().file_type().is_symlink());
            assert_eq!(
                fs::read_to_string(&log).unwrap(),
                "test\tRun tests\tfailed\n"
            );
            assert!(!tmp.exists());
        } else {
            let part = if n == 0 {
                "orq"
            } else {
                "orq/github-ci-4242.log.tmp"
            };
            assert_eq!(
                failed(result, "gh run view"),
                format!("cannot write {}: {part} is a symlink", log.display())
            );
            assert!(!log.exists());
            if n == 0 {
                assert!(calls(&c).is_empty());
                assert!(
                    fs::read_dir(c.root.join("elsewhere"))
                        .unwrap()
                        .next()
                        .is_none()
                );
            } else {
                assert!(fs::symlink_metadata(&tmp).unwrap().file_type().is_symlink());
            }
        }
        assert_eq!(fs::read_to_string(&target).unwrap(), "keep\n");
    }
}

#[test]
fn failed_log_cuts_a_long_non_ascii_log_at_a_line_start() {
    let c = Case::new("checks-log-non-ascii-tail");
    let line = format!("x{}\n", "é".repeat(49));
    let stdout = format!("{}last line\n", line.repeat(GITHUB_LOG_BYTES / 100 + 10));
    // 8,388,608 / 100 = 83,886; total = 8,389,610, so cut = 1,002.
    // Offset 2 in a 100-byte line is inside its first é (bytes 1 and 2).
    assert!(!stdout.is_char_boundary(stdout.len() - GITHUB_LOG_BYTES));
    let gh = cli(&c, &stdout, "", 0);
    let root = c.root.join("git dir");
    gh.failed_log(4242, &root, "orq/github-ci-4242.log")
        .unwrap();
    let log = fs::read_to_string(root.join("orq/github-ci-4242.log")).unwrap();
    assert!(log.len() <= GITHUB_LOG_BYTES && log.len() > GITHUB_LOG_BYTES - 100);
    assert!(log.starts_with(&line));
    assert!(log.ends_with("last line\n"));
    assert!(stdout.ends_with(&log));
    assert!(!root.join("orq/github-ci-4242.log.tmp").exists());
}

#[test]
fn failed_log_cuts_a_long_binary_log_at_a_line_start() {
    let c = Case::new("checks-log-binary-tail");
    let mut line = vec![0xff; 96];
    line.push(b'\n');
    // Lossy decoding expands each line to 96 * 3 + 1 = 289 bytes.
    let mut stdout = line.repeat(GITHUB_LOG_BYTES / 289 + 11);
    stdout.extend_from_slice(b"last line\n");
    let gh = cli(&c, "", "", 0);
    fs::write(c.root.join("gh.stdout"), &stdout).unwrap();
    let root = c.root.join("git dir");
    gh.failed_log(4242, &root, "orq/github-ci-4242.log")
        .unwrap();
    let log = fs::read_to_string(root.join("orq/github-ci-4242.log")).unwrap();
    assert!(log.len() <= GITHUB_LOG_BYTES && log.len() > GITHUB_LOG_BYTES - 289);
    assert!(log.starts_with(&format!("{}\n", "\u{FFFD}".repeat(96))));
    assert!(log.ends_with("last line\n"));
    assert!(!root.join("orq/github-ci-4242.log.tmp").exists());
}
