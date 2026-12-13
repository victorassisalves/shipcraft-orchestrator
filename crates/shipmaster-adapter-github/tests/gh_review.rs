#![allow(dead_code)] // Recording fake copied unchanged from gh_cli.rs.
#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_github::GhCli;
use shipmaster_core::{ReviewNotes, Sha, ToolError};
use std::fs;
use support::*;
const H: &str = "68d2538787714139583150e290eeaac5d4742506";
const M: &str = "042d9f72856b2055767864d16ee947dea750d7c3";
const D: &str = "d3ac435cd63faaaccdb3a882b31492ddcb140be8";
const P: &str = "7b25e307541f882ac5114f151b0209a65752369d";
const U: &str = "https://github.com/victorassisalves/shipcraft-orchestrator/pull/13";
fn sha(s: &str) -> Sha {
    Sha::parse(s).unwrap()
}
fn shell_text(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}
fn cli(c: &Case, stdout: &str, stderr: &str, code: i32, extra: &[(&str, &str)]) -> GhCli {
    let program=c.script("gh",&format!("printf '%s\\n' \"$@\" >> {}\npwd -P > {}\n/usr/bin/env > {}\nprintf '%s' {}\nprintf '%s' {} >&2\nexit {code}",quote(&c.root.join("gh.calls")),quote(&c.root.join("cwd")),quote(&c.root.join("gh.env")),shell_text(stdout),shell_text(stderr)));
    let bin = c.root.join("bin");
    let mut vars = vec![
        ("PATH", bin.to_str().unwrap()),
        ("HOME", c.home.to_str().unwrap()),
        ("XDG_CONFIG_HOME", c.home.to_str().unwrap()),
    ];
    vars.extend_from_slice(extra);
    GhCli::with_program(&c.project, &program).with_environment(&vars)
}
fn calls(c: &Case) -> Vec<String> {
    let s = fs::read_to_string(c.root.join("gh.calls")).unwrap();
    let v: Vec<String> = s.lines().map(Into::into).collect();
    for arg in &v {
        assert!(
            !["merge", "create", "edit", "close", "-X", "--method"].contains(&arg.as_str()),
            "write command {arg}"
        );
    }
    v
}
fn view_args(target: &str) -> Vec<String> {
    [
        "pr",
        "view",
        target,
        "--json",
        "number,state,headRefOid,mergeCommit,url",
    ]
    .map(Into::into)
    .into()
}
fn failed<T: std::fmt::Debug>(r: Result<T, ToolError>, want: &str) -> String {
    match r {
        Err(ToolError::Failed { what, detail }) => {
            assert_eq!(what, want);
            assert!(!detail.is_empty());
            detail
        }
        r => panic!("{r:?}"),
    }
}

#[test] // criterion 20
fn blocking_review_requires_own_exact_head_newest_comment_and_read_only_argv() {
    const HEAD: &str = "75c47c9c3e5d5b2a5c73c5b8edf799d552dfd416";
    const APPROVED: &str = "da3d2611c1527d067233ffc7147cd6f229419e5c";
    let live = include_str!("fixtures/pr-comments-14.json");
    let made = include_str!("fixtures/pr-comments-made.json");
    let original: serde_json::Value = serde_json::from_str(live).unwrap();
    let synthetic: serde_json::Value = serde_json::from_str(made).unwrap();
    for n in 0..9 {
        let c = Case::new(&format!("review-{n}"));
        let control = live.replace("### Blocking", "\\u001b[2K### Blocking");
        let sample = match n {
            0 | 1 => live,
            2 | 3 => made,
            4 => &control,
            5 => "not json",
            6 => "{\"comments\":null}",
            7 => "{\"comments\":[{\"viewerDidAuthor\":true}]}",
            _ => "",
        };
        let gh = cli(
            &c,
            sample,
            if n == 8 { "HTTP 502: boom" } else { "" },
            if n == 8 { 1 } else { 0 },
            &[],
        );
        let head = if n == 1 {
            APPROVED
        } else if n == 3 {
            "0000000000000000000000000000000000000000"
        } else {
            HEAD
        };
        let got = gh.blocking_review(14, &sha(head));
        match n {
            0 => assert_eq!(
                got.unwrap(),
                Some(original["comments"][0]["body"].as_str().unwrap().into())
            ),
            1 | 2 => assert_eq!(got.unwrap(), None),
            3 => assert_eq!(
                got.unwrap(),
                Some(synthetic["comments"][4]["body"].as_str().unwrap().into())
            ),
            4 => {
                let body = got.unwrap().unwrap();
                assert!(body.contains("[2K"));
                assert!(!body.contains('\u{1b}'));
            }
            _ => {
                let detail = failed(got, "gh pr view");
                if n == 8 {
                    assert!(detail.contains("exit 1") && detail.contains("HTTP 502: boom"));
                }
            }
        }
        let argv = calls(&c);
        assert_eq!(
            argv,
            ["pr", "view", "14", "--json", "comments"],
            "subcase {n}"
        );
        for arg in argv {
            assert!(
                !["merge", "comment", "edit", "close", "-X", "--method"].contains(&arg.as_str())
            );
        }
    }
}
