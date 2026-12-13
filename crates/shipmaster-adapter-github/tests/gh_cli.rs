#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_github::GhCli;
use shipmaster_core::{CommitStatus, Hosting, PrState, Sha, StatusState, ToolError};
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
#[test] // AC 12
fn reads_captured_merged_open_closed_and_missing_prs_with_exact_argv() {
    for n in 0..5 {
        let c = Case::new(&format!("gh-view-{n}"));
        let sample = match n {
            0 => include_str!("fixtures/pr-view-13-merged.json"),
            1 => include_str!("fixtures/pr-view-5-open.json"),
            2 => include_str!("fixtures/pr-view-13-closed-made.json"),
            _ => "",
        };
        let gh = cli(
            &c,
            sample,
            if n >= 3 {
                include_str!("fixtures/pr-none-stderr.txt")
            } else {
                ""
            },
            if n >= 3 { 1 } else { 0 },
            &[],
        );
        if n == 3 {
            assert_eq!(gh.pull_request("nonexistent-branch-xyz").unwrap(), None);
        } else if n == 4 {
            failed(gh.pull_request_number(99), "gh pr view");
        } else {
            let p = if n == 1 {
                gh.pull_request_number(5).unwrap()
            } else {
                gh.pull_request("item/008-ctrl-c").unwrap().unwrap()
            };
            assert_eq!(p.number(), if n == 1 { 5 } else { 13 }, "subcase {n}");
            assert_eq!(
                p.state(),
                match n {
                    0 => PrState::Merged,
                    1 => PrState::Open,
                    _ => PrState::Closed,
                }
            );
            assert_eq!(
                p.head(),
                sha(if n == 1 {
                    "fb011fee7a2bf9c59a136c06f654eb37173f694c"
                } else {
                    H
                })
            );
            assert_eq!(p.merge_commit(), if n == 0 { Some(sha(M)) } else { None });
            assert_eq!(
                p.url(),
                if n == 1 {
                    "https://github.com/victorassisalves/shipcraft-orchestrator/pull/5"
                } else {
                    U
                }
            );
        }
        let target = match n {
            1 => "5",
            3 => "nonexistent-branch-xyz",
            4 => "99",
            _ => "item/008-ctrl-c",
        };
        assert_eq!(calls(&c), view_args(target), "subcase {n}");
        assert_eq!(
            fs::read_to_string(c.root.join("cwd")).unwrap(),
            format!("{}\n", c.project.display())
        );
    }
}
#[test] // AC 13
fn unreadable_prs_invalid_branches_and_missing_program_fail_closed() {
    let live = include_str!("fixtures/pr-view-13-merged.json");
    for n in 0..11 {
        let c = Case::new(&format!("gh-bad-{n}"));
        let sample = match n {
            2 => "not json".into(),
            3 => live.replace(H, "zz"),
            4 => live.replace("MERGED", "DRAFT"),
            5 => live.replace(M, "zz"),
            6 => live.replace(U, "https://x/ y"),
            7 => live.replace("\"number\":13", "\"number\":0"),
            _ => String::new(),
        };
        let gh = cli(
            &c,
            &sample,
            if n == 0 { "HTTP 502: boom" } else { "" },
            if n == 0 {
                1
            } else if n == 1 {
                4
            } else {
                0
            },
            &[],
        );
        if n == 10 {
            let path = c.root.join("missing gh");
            let r = GhCli::with_program(&c.project, &path).pull_request("branch");
            assert!(
                matches!(r,Err(ToolError::Missing{program}) if program==path.to_str().unwrap())
            );
            assert!(!c.root.join("gh.calls").exists());
            continue;
        }
        let d = failed(
            gh.pull_request(match n {
                8 => "-x",
                9 => "",
                _ => "branch",
            }),
            "gh pr view",
        );
        if n == 0 {
            assert!(d.contains("exit 1") && d.contains("HTTP 502: boom"));
        }
        if n == 1 {
            assert_eq!(d, "exit 4");
        }
        if n >= 8 {
            assert!(!c.root.join("gh.calls").exists());
        } else {
            calls(&c);
        }
    }
}
#[test] // AC 14
fn statuses_preserve_order_validate_sha_and_state_and_sanitize_description() {
    let live = include_str!("fixtures/status-68d2538-success.json");
    for n in 0..8 {
        let c = Case::new(&format!("gh-status-{n}"));
        let sample = match n {
            1 => include_str!("fixtures/status-d3ac435-review-failure.json").into(),
            2 => include_str!("fixtures/status-7b25e30-pending.json").into(),
            4 => live.replacen("\"state\":\"success\"", "\"state\":\"weird\"", 2),
            5 => format!("{{\"sha\":\"{H}\",\"statuses\":null}}"),
            6 => live.replace("\"on this machine: CI passed\"", "null"),
            7 => live.replace("on this machine: CI passed", r"a\u001b[2Kb\nc"),
            _ => live.into(),
        };
        let gh = cli(&c, &sample, "", 0, &[]);
        let id = match n {
            1 => D,
            2 => P,
            3 => D,
            _ => H,
        };
        let result = gh.statuses(&sha(id));
        match n {
            3..=5 => {
                failed(result, "gh api");
            }
            2 => assert_eq!(result.unwrap(), []),
            1 => {
                let got = result.unwrap();
                assert_eq!(
                    got[1],
                    CommitStatus::new(
                        "shipcraft/review",
                        StatusState::Failure,
                        "on this machine: CHANGES REQUESTED, Blocking 1 (codex)"
                    )
                );
            }
            _ => {
                assert_eq!(
                    result.unwrap(),
                    vec![
                        CommitStatus::new(
                            "shipcraft/ci",
                            StatusState::Success,
                            match n {
                                6 => "",
                                7 => "a[2Kbc",
                                _ => "on this machine: CI passed",
                            }
                        ),
                        CommitStatus::new(
                            "shipcraft/review",
                            StatusState::Success,
                            "on this machine: APPROVE, Blocking 0 (codex)"
                        )
                    ]
                );
            }
        }
        assert_eq!(
            calls(&c),
            [
                "api".to_string(),
                format!("repos/{{owner}}/{{repo}}/commits/{id}/status?per_page=100")
            ],
            "subcase {n}"
        );
    }
}
#[test] // AC 15
fn environment_removes_git_overrides_disables_prompts_and_keeps_token_out_of_argv() {
    let c = Case::new("gh-env");
    for n in 0..3 {
        let gh = cli(
            &c,
            if n == 2 {
                include_str!("fixtures/status-68d2538-success.json")
            } else {
                include_str!("fixtures/pr-view-13-merged.json")
            },
            "",
            0,
            &[
                ("GIT_DIR", "/nowhere"),
                ("GIT_INDEX_FILE", "/nowhere/i"),
                ("GH_TOKEN", "made-up-test-token"),
            ],
        );
        match n {
            0 => {
                gh.pull_request("branch").unwrap();
            }
            1 => {
                gh.pull_request_number(13).unwrap();
            }
            _ => {
                gh.statuses(&sha(H)).unwrap();
            }
        }
        let env = fs::read_to_string(c.root.join("gh.env")).unwrap();
        let git: Vec<_> = env.lines().filter(|s| s.starts_with("GIT_")).collect();
        assert_eq!(
            git,
            [format!(
                "GIT_CEILING_DIRECTORIES={}",
                c.project.parent().unwrap().display()
            )]
        );
        assert!(env.lines().any(|s| s == "GH_PROMPT_DISABLED=1"));
        assert!(env.lines().any(|s| s == "GH_TOKEN=made-up-test-token"));
        assert!(
            calls(&c).iter().all(|s| !s.contains("made-up-test-token")),
            "subcase {n}"
        );
    }
}
