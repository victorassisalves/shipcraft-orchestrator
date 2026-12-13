#![cfg(unix)]
#[allow(dead_code)]
#[path = "fixtures/support.rs"]
mod support;
use serde_json::{Value, json};
use shipmaster_adapter_agent::events::{ItemEvents, mask};
use shipmaster_core::{AgentRunner, Phase};
use std::fs;
use support::*;
#[test]
fn mask_treats_any_ascii_white_space_as_a_separator() {
    for (input, expected) in [
        ("password:\nhunter2", "password:\n[masked]"),
        ("Bearer\tabc123", "Bearer\t[masked]"),
        ("Bearer  abc123 next", "Bearer  [masked] next"),
        ("token =\tabc123 next", "token =\t[masked] next"),
        ("SECRET\n=\nzz9", "SECRET\n=\n[masked]"),
        (
            "\"password\":\n  \"hunter2\"",
            "\"password\":\n  \"[masked]\"",
        ),
        (
            "Authorization:\r\nBearer\r\nabc.def next",
            "Authorization:\r\nBearer\r\n[masked] next",
        ),
        ("Bearer\x0cabc123", "Bearer\x0c[masked]"),
        ("Bearer\n", "Bearer\n"),
        ("password\nhunter2", "password\nhunter2"),
        ("the token\n\nis gone", "the token\n\nis gone"),
        ("Bearers\tabc123", "Bearers\tabc123"),
    ] {
        assert_eq!(mask(input, &[]), expected, "input: {input:?}");
    }
}
#[test]
fn a_secret_after_a_line_break_is_masked_before_the_summary_is_one_line() {
    let c = Case::new("122-mask-order");
    let data = c.root.join("stream.data");
    fs::write(&data, format!("{}\n{}\n", json!({"type":"assistant","message":{"content":[{"type":"text","text":"set the password:\nhunter2 and\nBearer\tabc123 here"}]}}), json!({"type":"result","subtype":"success","is_error":false,"result":"done"}))).unwrap();
    let runner = c
        .runner(&Fake {
            stdout: &[],
            extra: &format!("/bin/cat {}\n", quote(&data)),
            ..Fake::default()
        })
        .with_events(ItemEvents::new(&c.root.join("q.toml.orq"), "p1-901"));
    end(runner.run(&request(
        &role("claude", None, None),
        Phase::Red,
        &c.project,
        PROMPT,
        30,
    )));
    let all = fs::read_to_string(c.root.join("q.toml.orq/events/p1-901/1-red.jsonl")).unwrap();
    let rows: Vec<Value> = all
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    assert_eq!(
        rows[1]["summary"],
        "set the password: [masked] and Bearer [masked] here"
    );
    assert_eq!(
        rows[1]["text"],
        "set the password:\n[masked] and\nBearer\t[masked] here"
    );
    assert!(!all.contains("hunter2"));
    assert!(!all.contains("abc123"));
}
