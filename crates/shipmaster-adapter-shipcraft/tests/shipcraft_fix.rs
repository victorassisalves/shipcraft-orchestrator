include!("../../shipmaster-cli/tests/fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_shipcraft::ShipcraftCli;
use shipmaster_core::*;
use std::fs::{self, File};
use std::time::{Duration, UNIX_EPOCH};
use support::*;
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const BR: &str = "item/002-rounds-and-sha";
fn sha(s: &str) -> Sha {
    Sha::parse(s).unwrap()
}
fn cli(c: &Case) -> ShipcraftCli {
    ShipcraftCli::with_program(&c.project, &c.root.join("missing-program"))
}
#[test] // criterion 18
fn ci_record_uses_last_branch_row_head_and_log_mtime_without_running_program() {
    for n in 0..12 {
        let c = Case::new(&format!("ci-record-{n}"));
        c.write(".shipcraft.toml", include_str!("fixtures/shipcraft.toml"));
        let gd = c.root.join("GD");
        let cd = c.root.join("CD");
        fs::create_dir_all(gd.join("shipcraft/output")).unwrap();
        fs::create_dir_all(cd.join("shipcraft")).unwrap();
        let runs = cd.join("shipcraft/runs.jsonl");
        let log = gd.join("shipcraft/output/ci.log");
        let fixture = match n {
            1 => include_str!("fixtures/runs-ci-upper.jsonl"),
            4 => include_str!("fixtures/runs-ci-passed.jsonl"),
            5 => include_str!("fixtures/runs-ci-failed-then-passed.jsonl"),
            6 => include_str!("fixtures/runs-ci-no-report.jsonl"),
            _ => include_str!("fixtures/runs-ci-failed.jsonl"),
        };
        if n == 11 {
            fs::create_dir(&runs).unwrap();
        } else if n != 7 {
            fs::write(
                &runs,
                format!("{fixture}{}", if n == 10 { "not json\n" } else { "" }),
            )
            .unwrap();
        }
        if n != 8 {
            fs::write(&log, "SECRET_TOKEN=abc123\n").unwrap();
            File::open(&log)
                .unwrap()
                .set_modified(
                    UNIX_EPOCH + Duration::from_secs(1796565788 + if n == 9 { 60 } else { 0 }),
                )
                .unwrap();
        }
        let head = if n == 2 {
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
        } else if n == 3 {
            "dddddddddddddddddddddddddddddddddddddddd"
        } else {
            B
        };
        let got = cli(&c).ci_record(
            &gd,
            &cd,
            if n == 3 { "item/901-readme-word" } else { BR },
            &sha(head),
        );
        if n == 11 {
            match got {
                Err(ToolError::Failed { what, detail }) => {
                    assert_eq!(what, "shipcraft runs");
                    assert!(detail.starts_with(&format!("cannot read {}: ", runs.display())));
                }
                other => panic!("{other:?}"),
            }
        } else {
            let want = if n == 0 || n == 1 || n == 10 {
                Some(CiRecord::new(
                    "suite-red",
                    "the suite fails at HEAD and there is no open cycle",
                    &["t::a", "t::b"],
                    log.to_str().unwrap(),
                ))
            } else if n == 6 {
                Some(CiRecord::new(
                    "no-report",
                    "suite . did not write the JUnit report",
                    &[],
                    log.to_str().unwrap(),
                ))
            } else {
                None
            };
            assert_eq!(got.unwrap(), want, "subcase {n}");
        }
    }
}
#[test] // criterion 19
fn protected_globs_tokens_boundaries_and_bad_config() {
    let c = Case::new("protected");
    let write = |text: &str| {
        c.write(".shipcraft.toml", text);
    };
    write(
        "test_globs = [\"crates/*/tests/**\"]\ntest_command = \"scripts/test-junit.sh {junit}\"\n",
    );
    let paths: Vec<String> = [
        "crates/a/tests/ok.sh",
        "crates/a/tests/sub/y.txt",
        "crates/a/tests/.hidden",
        "crates/a/b/tests/z.sh",
        "crates/tests/w.sh",
        "crates/a/testsx/v.sh",
        "scripts/test-junit.sh",
        ".shipcraft.toml",
        ".shipcraft/locks/x.json",
        "src/lib.rs",
    ]
    .map(Into::into)
    .into();
    assert_eq!(
        cli(&c).protected(&paths).unwrap(),
        [&paths[..3], &paths[6..7]].concat()
    );
    write(
        "test_globs = [\"tests/**\", \"docs/*.md\"]\ntest_command = \"sh run-tests.sh {junit}\"\ncheck = \"sh lint.sh\"\n",
    );
    let paths = [
        "tests/a",
        "docs/a.md",
        "run-tests.sh",
        "lint.sh",
        "docs/x/a.md",
        "{junit}",
    ]
    .map(String::from);
    assert_eq!(cli(&c).protected(&paths).unwrap(), paths[..4]);
    assert_eq!(cli(&c).protected(&[]).unwrap(), Vec::<String>::new());
    for glob in ["crates/?/tests/**", "{a,b}/**"] {
        write(&format!(
            "test_globs = [\"{glob}\"]\ntest_command = \"sh run-tests.sh {{junit}}\"\n"
        ));
        assert_eq!(
            cli(&c).protected(&[]),
            Err(ToolError::Failed {
                what: "shipcraft config".into(),
                detail: format!(
                    "test glob {glob} uses a pattern {me} does not read",
                    me = me!()
                )
            })
        );
    }
    for config in [
        "test_command = \"x\"\n",
        "test_globs = []\n",
        "test_globs = 1\n",
        "test_globs = [1]\n",
        "test_globs = [\"tests/**\"]\ntest_command = 1\n",
        "test_globs = [\"tests/**\"]\ncheck = false\n",
    ] {
        write(config);
        assert!(
            matches!(cli(&c).protected(&[]), Err(ToolError::Failed { what, .. }) if what == "shipcraft config"),
            "{config}"
        );
    }
}
