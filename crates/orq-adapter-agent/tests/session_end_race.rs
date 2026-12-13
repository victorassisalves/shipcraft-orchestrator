#![cfg(unix)]

#[path = "../src/events.rs"]
#[allow(dead_code)]
mod events;
#[allow(dead_code)]
#[path = "fixtures/support.rs"]
mod support;

use std::fs;
use std::sync::Barrier;
use std::thread;
use std::time::{Duration, Instant};

#[test]
fn no_event_follows_session_end_under_concurrent_writes() {
    let case = support::Case::new("116-session-end-race");
    let root = &case.root;
    let item = events::ItemEvents::new(root, "p-001");
    let started = Instant::now();
    for round in 1..=20_000 {
        if started.elapsed() >= Duration::from_secs(20) {
            break;
        }
        let session = item.start("red", "claude", None, vec![]).unwrap();
        let barrier = Barrier::new(5);
        thread::scope(|scope| {
            let mut writers = Vec::new();
            for _ in 0..4 {
                let session = &session;
                let barrier = &barrier;
                writers.push(scope.spawn(move || {
                    barrier.wait();
                    for _ in 0..50 {
                        session.line(br#"{"type":"assistant","message":{"content":[{"type":"text","text":"late message"}]}}"#);
                    }
                }));
            }
            barrier.wait();
            session.end("ok");
            for writer in writers {
                writer.join().unwrap();
            }
        });
        let contents =
            fs::read_to_string(root.join("events/p-001").join(format!("{round}-red.jsonl")))
                .unwrap();
        let kinds: Vec<String> = contents
            .lines()
            .map(|line| {
                let event: serde_json::Value = serde_json::from_str(line).unwrap();
                event["kind"].as_str().unwrap().to_owned()
            })
            .collect();
        assert_eq!(
            kinds.last().map(String::as_str),
            Some("session_end"),
            "round {round}: no event may follow session_end; kinds: {kinds:?}"
        );
    }
}
