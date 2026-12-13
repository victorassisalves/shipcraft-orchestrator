#![cfg(unix)]
#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_github::GhCli;
use shipmaster_core::Hosting;
use shipmaster_platform::Cancel;
use std::{fs, sync::mpsc, thread, time::Duration};
use support::*;

#[test]
fn a_cancelled_gh_call_returns_cancelled() {
    let c = Case::new("096-gh");
    let calls = c.root.join("calls");
    let fake = c.script(
        "gh",
        &format!("echo called >> {}\nexit 97\n", quote(&calls)),
    );
    let cancel = Cancel::new();
    cancel.cancel();
    let adapter = GhCli::with_program(&c.project, &fake).with_cancel(cancel);
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(adapter.pull_request("item/096-x"));
    });
    assert_eq!(
        rx.recv_timeout(Duration::from_secs(1))
            .expect("cancelled call parked"),
        Err(shipmaster_core::ToolError::Cancelled {
            what: "gh pr view".into(),
            detail: "cancelled".into()
        })
    );
    assert!(!calls.exists() || fs::read(&calls).unwrap().is_empty());
}
