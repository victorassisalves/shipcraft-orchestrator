#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_github::GhCli;
use shipmaster_core::{Hosting, ReviewNotes, Sha};
use std::fs;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Barrier, mpsc};
use std::thread;
use std::time::{Duration, Instant};
use support::*;

#[test]
fn stop_is_read_at_each_call_and_parks_every_spawn_site() {
    static STOP: AtomicBool = AtomicBool::new(false);
    let c = Case::new("055-gh-stop");
    let calls = c.root.join("gh.calls");
    let fake = c.script(
        "gh",
        &format!(
            "printf '%s\\n' \"$*\" >> {}\nprintf '[]\\n'\nexit 0\n",
            quote(&calls)
        ),
    );
    let adapter = GhCli::with_program(&c.project, &fake)
        .with_environment(&[("PATH", "/usr/bin:/bin")])
        .with_stop(&STOP);
    let _ = adapter.pull_request("item/055-x");
    assert!(calls.exists(), "unset flag must allow the program to start");
    fs::remove_file(&calls).unwrap();
    STOP.store(true, SeqCst);
    let adapter = Arc::new(adapter);
    let barrier = Arc::new(Barrier::new(5));
    let (tx, rx) = mpsc::channel();
    let mut threads = Vec::new();
    for call in [
        "pull_request",
        "pull_request_number",
        "statuses",
        "blocking_review",
    ] {
        let adapter = Arc::clone(&adapter);
        let barrier = Arc::clone(&barrier);
        let tx = tx.clone();
        threads.push(thread::spawn(move || {
            barrier.wait();
            let sha = Sha::parse("68d2538787714139583150e290eeaac5d4742506").unwrap();
            match call {
                "pull_request" => {
                    let _ = adapter.pull_request("item/055-x");
                }
                "pull_request_number" => {
                    let _ = adapter.pull_request_number(13);
                }
                "statuses" => {
                    let _ = adapter.statuses(&sha);
                }
                _ => {
                    let _ = adapter.blocking_review(13, &sha);
                }
            }
            let _ = tx.send(call);
        }));
    }
    barrier.wait();
    let deadline = Instant::now() + Duration::from_secs(2);
    let returned = rx.recv_timeout(Duration::from_secs(2));
    // On RED, let every returning fake finish before Case removes its folder.
    // Calls that correctly park are never joined.
    if returned.is_ok() {
        for _ in 1..4 {
            let _ = rx.recv_timeout(deadline.saturating_duration_since(Instant::now()));
        }
    }
    for thread in threads {
        if thread.is_finished() {
            thread.join().unwrap();
        }
    }
    assert_eq!(
        returned,
        Err(mpsc::RecvTimeoutError::Timeout),
        "a stopped call returned"
    );
    assert!(!calls.exists(), "a stopped call started the program");
}
