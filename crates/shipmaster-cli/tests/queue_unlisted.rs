//! Item 135: queue scheduling and cleanup for journal-only items.
#![cfg(unix)]
include!("fixtures/me.rs");
#[path = "fixtures/unlisted_support.rs"]
#[allow(dead_code)]
mod fixture;
use fixture::*;
use std::fs;

fn once(f: &Fixture) {
    assert_eq!(
        f.lines("queue", &["--once"]),
        [concat!(
            me!(),
            " queue: done (--once): every child this ",
            me!(),
            " queue started has ended"
        )]
    );
}
#[test]
fn the_queue_starts_no_unlisted_item() {
    let f = Fixture::new("queue-never", &["903"]);
    queue(&f, &[], 4);
    f.journal(&attempt("903", "red", 1));
    kept(&f, "903");
    once(&f);
    assert!(!f.c.root.join("ran").exists());
}
#[test]
fn the_cleanup_removes_the_events_of_unlisted_done_items() {
    let f = Fixture::new("cleanup", &["901", "902", "903"]);
    queue(&f, &[], 4);
    let mut rows = attempt("903", "green", 1);
    rows.extend([merged("901"), closed("902", "pr", "21")]);
    f.journal(&rows);
    let events = f.c.root.join("queues/q.toml.orq/events");
    for id in ["901", "902", "903", "950"] {
        let path = events.join(format!("p1-{id}")).join("1-green.jsonl");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "session bytes").unwrap();
    }
    once(&f);
    for id in ["901", "902"] {
        assert!(
            !events.join(format!("p1-{id}")).exists(),
            "done item {id} retained events"
        );
    }
    for id in ["903", "950"] {
        assert_eq!(
            fs::read_to_string(events.join(format!("p1-{id}/1-green.jsonl"))).unwrap(),
            "session bytes"
        );
    }
}
