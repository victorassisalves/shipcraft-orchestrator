#![cfg(unix)]
#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_shipcraft::ShipcraftCli;
use shipmaster_core::ShipcraftRead;
use shipmaster_platform::Cancel;
use std::{fs, sync::mpsc, thread, time::Duration};
use support::*;

#[test]
fn a_cancelled_shipcraft_call_returns_cancelled() {
    let c = Case::new("096-shipcraft");
    let calls = c.root.join("calls");
    let fake = c.script(
        "shipcraft",
        &format!("echo called >> {}\nexit 97\n", quote(&calls)),
    );
    let cancel = Cancel::new();
    cancel.cancel();
    let adapter = ShipcraftCli::with_program(&c.project, &fake).with_cancel(cancel);
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(adapter.status());
    });
    assert_eq!(
        rx.recv_timeout(Duration::from_secs(1))
            .expect("cancelled call parked"),
        Err(shipmaster_core::ToolError::Cancelled {
            what: "shipcraft status".into(),
            detail: "cancelled".into()
        })
    );
    assert!(!calls.exists() || fs::read(&calls).unwrap().is_empty());
    let bodies = c.root.join("bodies");
    fs::create_dir(&bodies).unwrap();
    let cancel = Cancel::new();
    cancel.cancel();
    let adapter = ShipcraftCli::with_program(&c.project, &fake)
        .with_temp_dir(&bodies)
        .with_cancel(cancel);
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(shipmaster_core::ShipcraftPr::pr(&adapter, "title", "body"));
    });
    assert_eq!(
        rx.recv_timeout(Duration::from_secs(1))
            .expect("cancelled pr parked"),
        Err(shipmaster_core::ToolError::Cancelled {
            what: "shipcraft pr".into(),
            detail: "cancelled".into()
        })
    );
    assert_eq!(fs::read_dir(bodies).unwrap().count(), 0);
}
#[test]
fn a_long_class_call_finishes_and_the_next_returns_cancelled() {
    use shipmaster_core::ShipcraftRed;
    let c = Case::new("096-long");
    let ready = c.root.join("ready");
    let fake = c.script(
        "shipcraft",
        &format!(
            "echo ready > {}\n/bin/sleep 1\n/bin/cat {}\n",
            quote(&ready),
            quote(&fixture("red-stdout.txt"))
        ),
    );
    let cancel = Cancel::new();
    let adapter = ShipcraftCli::with_program(&c.project, &fake).with_cancel(cancel.clone());
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(adapter.red());
        let _ = tx.send(adapter.status().map(|_| String::new()));
    });
    let until = std::time::Instant::now() + Duration::from_secs(5);
    while !ready.exists() {
        assert!(std::time::Instant::now() < until);
        thread::sleep(Duration::from_millis(10));
    }
    cancel.cancel();
    assert_eq!(
        rx.recv_timeout(Duration::from_secs(5)).unwrap().unwrap(),
        ".shipcraft/locks/66a3beb6a1da.json"
    );
    assert_eq!(
        rx.recv_timeout(Duration::from_secs(1))
            .expect("next call parked"),
        Err(shipmaster_core::ToolError::Cancelled {
            what: "shipcraft status".into(),
            detail: "cancelled".into()
        })
    );
}
