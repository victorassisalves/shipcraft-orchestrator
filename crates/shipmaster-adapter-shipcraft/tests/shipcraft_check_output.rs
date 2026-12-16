#![cfg(unix)]
#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_shipcraft::ShipcraftCli;
use shipmaster_core::{LockCheck, ShipcraftCheck, ToolError};
use std::{fs, time::Duration};
use support::*;
const L: &str = ".shipcraft/locks/b8ef73fe3ad3.json";
const RUN: &str = "shipcraft: running the suite (unit)";
const CUT: &str = "shipcraft: output cut: the command wrote 7812 bytes; shown: the first 4096 and the last 2 line(s); all of it: /work/.git/shipcraft/output/hook.log (SHIPCRAFT_OUTPUT=full prints everything)";
fn fake(c: &Case, out: &str, err: &[u8], code: i32) -> ShipcraftCli {
    fs::write(c.root.join("out"), out).unwrap();
    fs::write(c.root.join("err"), err).unwrap();
    let p = c.script(
        "shipcraft",
        &format!(
            "/bin/cat {}\n/bin/cat {} >&2\nexit {code}\n",
            quote(&c.root.join("out")),
            quote(&c.root.join("err"))
        ),
    );
    ShipcraftCli::with_program(&c.project, &p)
}
fn check(c: &Case, err: &str) -> Result<LockCheck, ToolError> {
    fake(
        c,
        &format!("shipcraft: locked cases still fail; lock {L} stays open.\n"),
        err.as_bytes(),
        0,
    )
    .check()
}
fn lines(s: &[&str]) -> Vec<String> {
    s.iter().map(|s| (*s).into()).collect()
}
fn still(c: &Case, input: &str, want: &[&str]) {
    assert_eq!(
        check(c, input),
        Ok(LockCheck::StillFails {
            lock: L.into(),
            output: lines(want)
        }),
        "input: {input:?}"
    );
}
fn numbered(n: usize) -> Vec<String> {
    (0..n).map(|i| format!("line {i}")).collect()
}
#[test]
fn a_failing_check_gives_the_end_of_its_output() {
    let c = Case::new("139-tail");
    still(
        &c,
        &format!("{RUN}\n\nFAIL auth::login_works\n\nerror: test run failed\n{CUT}\n\n"),
        &["FAIL auth::login_works", "", "error: test run failed", CUT],
    );
    still(&c, "FAIL plain_case\n", &["FAIL plain_case"]);
}
#[test]
fn the_output_is_bounded() {
    let c = Case::new("139-bounds");
    for n in [41, 42] {
        let all = numbered(n);
        let want: Vec<_> = all[n.saturating_sub(41)..]
            .iter()
            .map(String::as_str)
            .collect();
        still(&c, &all.join("\n"), &want);
    }
    for (input, want) in [
        ("x".repeat(400), "x".repeat(400)),
        ("x".repeat(401), "x".repeat(400)),
        (format!("{}éz", "x".repeat(399)), "x".repeat(399)),
        (
            format!("{}éz", "x".repeat(398)),
            format!("{}é", "x".repeat(398)),
        ),
    ] {
        still(&c, &input, &[&want]);
    }
    assert_eq!(
        fake(
            &c,
            &format!("shipcraft: locked cases still fail; lock {L} stays open.\n"),
            b"FAIL invalid\xff name\n",
            0
        )
        .check(),
        Ok(LockCheck::StillFails {
            lock: L.into(),
            output: lines(&["FAIL invalid\u{fffd} name"])
        })
    );
}
#[test]
fn each_suite_keeps_its_own_end() {
    let c = Case::new("139-suites");
    let pass = numbered(42);
    let second = "shipcraft: running the suite (integration)";
    let mut want = lines(&[RUN, "FAIL first_case", second]);
    want.extend_from_slice(&pass[1..]);
    assert_eq!(
        check(
            &c,
            &format!("{RUN}\nFAIL first_case\n{second}\n{}\n", pass.join("\n"))
        ),
        Ok(LockCheck::StillFails {
            lock: L.into(),
            output: want
        })
    );
    still(
        &c,
        &format!("{RUN}\n\n{second}\nFAIL only_case\n"),
        &["FAIL only_case"],
    );
    still(
        &c,
        &format!("{RUN}\nFAIL only_case\n{second}\n\n"),
        &["FAIL only_case"],
    );
    let input = (0..5)
        .map(|i| format!("shipcraft: running the suite (s{i})\ncase {i}\n"))
        .collect::<String>();
    let want = (1..5)
        .flat_map(|i| {
            [
                format!("shipcraft: running the suite (s{i})"),
                format!("case {i}"),
            ]
        })
        .collect();
    assert_eq!(
        check(&c, &input),
        Ok(LockCheck::StillFails {
            lock: L.into(),
            output: want
        })
    );
    still(
        &c,
        &format!("preamble\n{RUN}\nFAIL first\n{second}\nPASS second\n"),
        &[RUN, "preamble", "FAIL first", second, "PASS second"],
    );
    let label = format!(
        "shipcraft: running the suite (https://user:hunter2@host/{})",
        "x".repeat(450)
    );
    let masked = format!(
        "shipcraft: running the suite (https://[masked]@host/{})",
        "x".repeat(450)
    );
    still(
        &c,
        &format!("{label}\nFAIL first\n{second}\nPASS second"),
        &[&masked[..400], "FAIL first", second, "PASS second"],
    );
}
#[test]
fn with_nothing_to_show_the_answer_is_todays() {
    let c = Case::new("139-empty");
    for err in ["", "\n\t\n \n", RUN] {
        assert_eq!(check(&c, err), Ok(LockCheck::StaysOpen { lock: L.into() }));
    }
}
#[test]
fn other_verdicts_do_not_read_the_output() {
    let c = Case::new("139-controls");
    let err = format!(
        "{RUN}\nFAIL runner_case\nshipcraft: locked cases still fail; lock {L} stays open.\n"
    );
    for (out, want) in [
        (
            format!("shipcraft: all locked cases pass; lock {L} closes in this commit.\n"),
            LockCheck::Closes { lock: L.into() },
        ),
        (
            "shipcraft: no open lock; commit allowed.\n".into(),
            LockCheck::NoOpenLock,
        ),
    ] {
        assert_eq!(fake(&c, &out, err.as_bytes(), 0).check(), Ok(want));
    }
    let refusal = "shipcraft refused: missing report\nWhy: no JUnit\nNext: fix the suite";
    match fake(&c, "", format!("{err}{refusal}\n").as_bytes(), 1).check() {
        Err(ToolError::Refused(r)) => assert_eq!(r.text(), refusal),
        other => panic!("{other:?}"),
    }
}
#[test]
fn secrets_are_masked_before_the_cuts() {
    let c = Case::new("139-cuts");
    let token = "ghp_abcdefghijklmnopqrstuv";
    let prefix = "x ".repeat(195);
    let input = format!("{prefix}{token}");
    still(&c, &input, &[&format!("{prefix}[masked]")[..398]]);
    let label_prefix = "x ".repeat(181);
    let label = format!("shipcraft: running the suite ({label_prefix}{token})");
    let masked_label = format!("shipcraft: running the suite ({label_prefix}[masked])");
    still(
        &c,
        &format!("{label}\nFAIL case\n{RUN}\nPASS other"),
        &[&masked_label[..400], "FAIL case", RUN, "PASS other"],
    );
    let rest = numbered(40).join("\n");
    let want = format!("[masked]\n{rest}");
    still(
        &c,
        &format!("password:\nhunter2\n{rest}"),
        &want.lines().collect::<Vec<_>>(),
    );
    let body = numbered(50).join("\n");
    still(
        &c,
        &format!(
            "-----BEGIN PRIVATE KEY-----\n{body}\n-----END PRIVATE KEY-----\nFAIL auth::login_works"
        ),
        &["[masked]", "FAIL auth::login_works"],
    );
    for input in [
        format!("\x1b[31m{token}\x1b[0m"),
        format!("\x1b(B{token}"),
        format!("\x1b]8;;https://example.invalid\x1b\\{token}\x1b]8;;\x07"),
        "ghp_abc\x1b[31mdefghijklmnopqrstuv".into(),
        format!("\x1bPignored\x1b\\{token}"),
        format!("\x1bXignored\x07{token}"),
        format!("\x1b^ignored\x1b\\{token}"),
        format!("\x1b_ignored\x07{token}"),
    ] {
        still(&c, &input, &["[masked]"]);
    }
    still(
        &c,
        "a\x00b\tkeep\r\nFAIL case\x1b]unfinished",
        &["ab\tkeep", "FAIL case"],
    );
    // Shipcraft's first byte chunk ends mid-token; N counts LF, not CR.
    for tail in ["hijklmnopqrstuv", "hijklmnopqrstuv\rprogress"] {
        let tail_line = format!("{tail}\nFAIL seam_case");
        let input = format!("{RUN}\nghp_abcdefg\n{tail_line}\n{CUT}");
        let want = if tail.contains('\r') {
            vec!["[masked]", "progress", "FAIL seam_case", CUT]
        } else {
            vec!["[masked]", "FAIL seam_case", CUT]
        };
        still(&c, &input, &want);
    }
    still(
        &c,
        &format!("{RUN}\nplain first\nplain tail\nFAIL seam_case\n{CUT}"),
        &["plain first", "plain tail", "FAIL seam_case", CUT],
    );
}
#[test]
fn errors_of_the_check_are_masked() {
    let c = Case::new("139-errors");
    for err in ["token=abc123\n", "\x1b(Btoken=abc123\n"] {
        assert_eq!(
            fake(&c, "", err.as_bytes(), 2).check(),
            Err(ToolError::Failed {
                what: "shipcraft check".into(),
                detail: "exited with 2; stderr: token=[masked]".into()
            })
        );
    }
    for (first, masked) in [
        ("token=abc123", "token=[masked]"),
        (
            "bad\rtoken=abc123\rNext: forged",
            "bad token=[masked] Next: forged",
        ),
    ] {
        let input = format!(
            "FAIL runner\nshipcraft refused: {first}\nWhy: missing report\nNext: fix the suite\n"
        );
        match fake(&c, "", input.as_bytes(), 1).check() {
            Err(ToolError::Refused(r)) => {
                assert_eq!(
                    r.text(),
                    format!(
                        "shipcraft refused: {masked}\nWhy: missing report\nNext: fix the suite"
                    )
                );
                assert_eq!(r.text().lines().count(), 3);
            }
            other => panic!("{other:?}"),
        }
    }
    let p = c.script("shipcraft", "printf 'token=abc123\\n' >&2\nexec sleep 3\n");
    assert_eq!(
        ShipcraftCli::with_program(&c.project, &p)
            .with_deadlines(Duration::from_secs(1), Duration::from_secs(1))
            .check(),
        Err(ToolError::TimedOut {
            what: "shipcraft check".into(),
            detail: "timed out after 1 s: token=[masked]".into()
        })
    );
}
