//! Item 139, cases for its review findings: whole values, linear time, the seam and broken
//! escape sequences.
#![cfg(unix)]
#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_shipcraft::ShipcraftCli;
use shipmaster_core::mask::{MASK, hidden, mask, merge, replace};
use shipmaster_core::{LockCheck, ShipcraftCheck};
use std::fs;
use std::time::{Duration, Instant};
use support::*;
const L: &str = ".shipcraft/locks/b8ef73fe3ad3.json";
const TOKEN: &str = "ghp_abcdefghijklmnop1";
fn cut(n: usize) -> String {
    format!(
        "shipcraft: output cut: the command wrote 7812 bytes; shown: the first 4096 and the last {n} line(s); all of it: /work/hook.log (SHIPCRAFT_OUTPUT=full prints everything)"
    )
}
fn still(c: &Case, input: &str, want: &[&str]) {
    fs::write(
        c.root.join("out"),
        format!("shipcraft: locked cases still fail; lock {L} stays open.\n"),
    )
    .unwrap();
    fs::write(c.root.join("err"), input).unwrap();
    let p = c.script(
        "shipcraft",
        &format!(
            "/bin/cat {}\n/bin/cat {} >&2\n",
            quote(&c.root.join("out")),
            quote(&c.root.join("err"))
        ),
    );
    assert_eq!(
        ShipcraftCli::with_program(&c.project, &p).check(),
        Ok(LockCheck::StillFails {
            lock: L.into(),
            output: want.iter().map(|s| (*s).into()).collect()
        }),
        "input: {input:?}"
    );
}
fn masks(table: &[(&str, &str)]) {
    for (input, expected) in table {
        let result = mask(input, &[]);
        assert_eq!(result, *expected, "input: {input:?}");
        assert_eq!(mask(&result, &[]), result, "idempotence: {input:?}");
    }
}
#[test]
fn a_closing_bracket_does_not_cut_a_value() {
    masks(&[
        ("password=hunter)2secret", "password=[masked]"),
        ("password=)hunter2", "password=[masked]"),
        ("password=))x", "password=[masked]"),
        ("auth=)ZQ", "auth=[masked]"),
        (
            "message=\"(\" password=)hunter2",
            "message=\"(\" password=[masked]",
        ),
        ("API_KEY=pa]ss}word", "API_KEY=[masked]"),
        ("Bearer abc}defghi", "Bearer [masked]"),
        ("connect(password=hunt)er2)", "connect(password=[masked]"),
        ("f(g[password=hunt)er]2)", "f(g[password=[masked]"),
        ("password=Xk9pq) next", "password=[masked] next"),
        ("password=f(x))y next", "password=[masked] next"),
        ("password=(a)b)c next", "password=[masked] next"),
        // Only the brackets at the end, after one that closed in the value, are outside it.
        ("{auth:[Bearer x]} next", "{auth:[masked]} next"),
        (
            "f(password=Some(\"x y\")) next",
            "f(password=[masked]) next",
        ),
        ("password=key:b'hunter 2' next", "password=[masked] next"),
    ]);
}
#[test]
fn marks_and_schemes_can_stand_in_a_row() {
    masks(&[
        (
            "authorization: |\n  Basic aHVudGVy",
            "authorization: |\n  Basic [masked]",
        ),
        ("auth: - Bearer abc", "auth: - Bearer [masked]"),
        ("password: - Basic abc", "password: - [masked] [masked]"),
        ("Bearer - hunter2", "Bearer - [masked]"),
        ("Bearer |\n  hunter2", "Bearer |\n  [masked]"),
        ("auth: Basic 'a b' next", "auth: Basic '[masked]' next"),
    ]);
}
#[test]
fn brackets_close_within_their_reach() {
    for (n, closes) in [(4094, true), (4095, false)] {
        let input = format!("token=({} {}) next", "x".repeat(10), "y".repeat(n - 11));
        let want = if closes {
            "token=[masked] next".to_owned()
        } else {
            format!("token=[masked] {}) next", "y".repeat(n - 11))
        };
        assert_eq!(mask(&input, &[]), want, "{n}");
    }
    // The reach is read in the text that the rules before it masked.
    let key = format!(
        "-----BEGIN PRIVATE KEY-----\n{}\n-----END PRIVATE KEY-----",
        "x".repeat(5000)
    );
    assert_eq!(
        mask(&format!("auth: [{key}, hunter2] next"), &[]),
        "auth: [masked] next"
    );
}
#[test]
fn hidden_gives_ranges_of_the_text_itself() {
    let text = "é https://u:p@h auth: [ghp_abcdefghijklmnop1, x] s3cr3t!! end";
    let secrets = ["s3cr3t!!".to_owned()];
    let ranges = hidden(text, &secrets);
    let shown: Vec<&str> = ranges.iter().map(|(a, b)| &text[*a..*b]).collect();
    assert_eq!(shown, ["u:p", "[ghp_abcdefghijklmnop1, x]", "s3cr3t!!"]);
    assert_eq!(replace(text, &ranges), mask(text, &secrets));
    assert_eq!(
        merge(vec![(4, 6), (3, 3), (0, 2), (1, 3)]),
        [(0, 3), (4, 6)]
    );
}
#[test]
fn a_long_line_is_masked_in_linear_time() {
    let json =
        r#"{\"name\":\"abcdef\",\"value\":[\"some text here\",\"b\"],\"tokens\":[\"k1\",\"k2\"]},"#;
    for pattern in [
        "key:(",
        "key:[",
        "key:((((",
        "{\"token\":[",
        "key:",
        "key:x",
        "key:)",
        "[\"& Bearer b')",
        "b '('",
        "-----BEGIN",
        "-----END",
        "auth: basic ",
        "Bearer ",
        json,
    ] {
        let text = pattern.repeat(1_000_000 / pattern.len());
        let start = Instant::now();
        assert!(mask(&text, &[]).len() <= text.len() * 2);
        // About 0.03 s in release; the quadratic form took from 15 s to minutes.
        let took = start.elapsed();
        assert!(took < Duration::from_secs(5), "{pattern}: {took:?}");
    }
}
#[test]
fn what_opens_before_the_seam_hides_its_later_lines() {
    let c = Case::new("139-seam");
    let end = cut(2);
    for (input, want) in [
        (
            format!("head\n-----BEGIN PRIVATE KEY-----\nMIIabc/d+e\nqwe/rt+y\n{end}"),
            vec!["head", MASK],
        ),
        (
            format!("password:\nbasic\nhunter2\n{end}"),
            vec![MASK, MASK, &end],
        ),
        (
            format!("token=x foo\n{TOKEN}\nFAIL case\n{end}"),
            vec![MASK, "FAIL case", &end],
        ),
        (
            format!("a\rghp_abcdefg\nhijklmnopqrstuv\rprogress\nFAIL case\n{end}"),
            vec!["a", MASK, "progress", "FAIL case", &end],
        ),
    ] {
        still(&c, &input, &want);
    }
    let end = cut(3);
    still(
        &c,
        &format!("passwords = [\n  \"hunter2\",\n  \"hunter3\",\n]\n{end}"),
        &[MASK, &end],
    );
}
#[test]
fn broken_escape_sequences_do_not_hide_a_token() {
    let c = Case::new("139-escapes");
    for (before, want) in [
        ("\x1b\x1b[31m", "[masked]"),
        ("\x1b[\x1b[31m", "[masked]"),
        ("\x1b[3\x1b[31m", "[masked]"),
        ("\x1b(\x1b[31m", "[masked]"),
        ("\x1b[3\x081m", "[masked]"),
        ("\x1b\x00[31m", "[masked]"),
        ("\x1b\x00\x08[1;31m", "[masked]"),
        ("\x1b\x07", "[masked]"),
        ("\x1b\x1b", "[masked]"),
        ("\x1b(\x1b", "[masked]"),
        ("\x1b(\x07", "[masked]"),
        ("\x1b\x07[", "[[masked]"),
        ("\x1b[é", "é[masked]"),
        ("\x1b[38;5;1m", "[masked]"),
    ] {
        still(&c, &format!("{before}{TOKEN}"), &[want]);
    }
    for (input, want) in [
        ("\x1b\tpassword=hunter2 x", "password=[masked] x"),
        ("\x1b\x08\"token\": \"hunter2\"", "\"token\": \"[masked]\""),
        ("\x1b\0-----BEGIN PRIVATE KEY-----\nMIIabc", "[masked]"),
    ] {
        still(&c, input, &[want]);
    }
    still(&c, "a\x1b\nb\x1b[\nc\x1b[3\rd", &["a", "b", "c", "d"]);
}
#[test]
fn an_error_hides_a_token_after_a_broken_escape_sequence() {
    let c = Case::new("139-escape-error");
    fs::write(
        c.root.join("err"),
        format!("\x1b\x07{TOKEN} \x1b\tpassword=hunter2 x"),
    )
    .unwrap();
    for code in [1, 2] {
        let p = c.script(
            "shipcraft",
            &format!("/bin/cat {} >&2\nexit {code}\n", quote(&c.root.join("err"))),
        );
        let error = format!("{:?}", ShipcraftCli::with_program(&c.project, &p).check());
        assert!(error.contains("[masked] password=[masked] x"), "{error}");
    }
}
