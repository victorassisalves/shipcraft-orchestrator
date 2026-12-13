#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_shipcraft::ShipcraftCli;
use shipmaster_core::{
    ShipcraftCheck, ShipcraftPr, ShipcraftRead, ShipcraftRed, ShipcraftRedo, ShipcraftReport,
    ShippedFix,
};
use std::fs;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Barrier, mpsc};
use std::thread;
use std::time::{Duration, Instant};
use support::*;

#[test]
fn stop_is_read_at_each_call_and_parks_every_spawn_site() {
    static STOP: AtomicBool = AtomicBool::new(false);
    let c = Case::new("055-shipcraft-stop");
    let calls = c.root.join("shipcraft.calls");
    let fake = c.script(
        "shipcraft",
        &format!(
            "printf '%s\\n' \"$*\" >> {}\n/bin/cat {}\nexit 0\n",
            quote(&calls),
            quote(&fixture("status.txt"))
        ),
    );
    c.write(".shipcraft.toml", include_str!("fixtures/shipcraft.toml"));
    let tmp = c.root.join("tmp");
    fs::create_dir(&tmp).unwrap();
    let adapter = ShipcraftCli::with_program(&c.project, &fake)
        .with_temp_dir(&tmp)
        .with_stop(&STOP);
    let _ = adapter.status();
    assert!(calls.exists(), "unset flag must allow the program to start");
    fs::remove_file(&calls).unwrap();
    STOP.store(true, SeqCst);
    let adapter = Arc::new(adapter);
    let barrier = Arc::new(Barrier::new(8));
    let (tx, rx) = mpsc::channel();
    let mut threads = Vec::new();
    for call in [
        "status", "red", "red_fix", "pr", "redo", "check", "delivery",
    ] {
        let adapter = Arc::clone(&adapter);
        let barrier = Arc::clone(&barrier);
        let tx = tx.clone();
        threads.push(thread::spawn(move || {
            barrier.wait();
            match call {
                "status" => {
                    let _ = adapter.status();
                }
                "red" => {
                    let _ = adapter.red();
                }
                "red_fix" => {
                    let _ = adapter.red_fix(&ShippedFix::new(None, None));
                }
                "pr" => {
                    let _ = adapter.pr("t", "b");
                }
                "redo" => {
                    let _ = adapter.redo();
                }
                "check" => {
                    let _ = adapter.check();
                }
                _ => {
                    let _ = adapter.delivery();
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
        for _ in 1..7 {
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
    assert_eq!(
        fs::read_dir(tmp).unwrap().count(),
        0,
        "stopped pr made a body folder"
    );
}
