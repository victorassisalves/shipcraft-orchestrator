//! Item 117: fixed v1 bytes, independent of the document builder.
#![cfg(unix)]
include!("fixtures/me.rs");

#[path = "fixtures/watch_support.rs"]
#[allow(dead_code)]
mod support;
use serde_json::{Value, json};
use std::{fs, path::Path};
use support::*;

fn golden(w: &W, name: &str, flags: &[&str]) {
    let mut flags = flags.to_vec();
    flags.push("--json");
    let out = w.watch(&flags);
    success(&out);
    let expected = fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/fixtures/json-v1/{name}.json")),
    )
    .unwrap();
    if out.stdout != expected {
        let seen = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}.seen.json"));
        fs::write(&seen, &out.stdout).unwrap();
        panic!("watch differs from golden; saw {}", seen.display());
    }
}
#[test]
fn orq_watch_v1_live_mid_session_matches_its_golden_file() {
    let w = W::new("golden-live");
    let mut e = first_three();
    e.push(event(4, "tool", &format!("{TOOL}: failed")));
    w.file("1-red.jsonl", &e);
    let _held = w.hold();
    golden(&w, concat!(json_name!(), "-watch-live"), &[]);
}
#[test]
fn orq_watch_v1_finished_ok_matches_its_golden_file() {
    let w = W::new("golden-finished");
    let mut e = first_three();
    e.extend([
        event(4, "tool", &format!("{TOOL}: ok")),
        with(
            event(5, "result", "result: success"),
            "text",
            json!("The RED is committed."),
        ),
        end(6, "ok"),
    ]);
    w.file("1-red.jsonl", &e);
    golden(&w, concat!(json_name!(), "-watch-finished"), &[]);
}
#[test]
fn orq_watch_v1_dead_without_session_end_matches_its_golden_file() {
    let w = W::new("golden-dead");
    w.file("1-red.jsonl", &first_three());
    golden(&w, concat!(json_name!(), "-watch-dead"), &[]);
}
#[test]
fn orq_watch_v1_no_run_matches_its_golden_file() {
    let w = W::new("golden-no-run");
    golden(&w, concat!(json_name!(), "-watch-no-run"), &[]);
    assert!(!w.folder.exists());
}
#[test]
fn orq_watch_v1_paginated_matches_its_golden_file() {
    let w = W::new("golden-paged");
    let e = first_three();
    w.file(
        "1-red.jsonl",
        &[
            e[0].clone(),
            e[1].clone(),
            event(4, "tool", TOOL),
            end(6, "ok"),
        ],
    );
    w.file(
        "2-draft.jsonl",
        &[
            draft(3),
            with(
                with(
                    message(5, "I will draft the next item."),
                    "role",
                    json!("draft"),
                ),
                "model",
                Value::Null,
            ),
        ],
    );
    golden(&w, concat!(json_name!(), "-watch-paged"), &["--limit=3"]);
}
