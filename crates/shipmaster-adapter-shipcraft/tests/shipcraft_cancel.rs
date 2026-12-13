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
fn a_cancel_value_stops_only_its_own_shipcraft() {
    let c = Case::new("081-shipcraft-cancel");
    c.write(".shipcraft.toml", include_str!("fixtures/shipcraft.toml"));
    let calls = c.root.join("shipcraft.calls");
    let fake = c.script(
        "shipcraft",
        &format!(
            "printf '%s\\n' \"$*\" >> {}\n/bin/cat {}\nexit 0\n",
            quote(&calls),
            quote(&fixture("status.txt"))
        ),
    );
    let stopped = Cancel::new();
    stopped.cancel();
    let a = ShipcraftCli::with_program(&c.project, &fake).with_cancel(stopped);
    let b = ShipcraftCli::with_program(&c.project, &fake).with_cancel(Cancel::new());
    let _ = b.status();
    assert_eq!(fs::read_to_string(&calls).unwrap().lines().count(), 1);
    let (entered, ready) = mpsc::channel();
    thread::spawn(move || {
        entered.send(()).unwrap();
        let _ = a.status();
    });
    ready.recv_timeout(Duration::from_secs(2)).unwrap();
    thread::sleep(Duration::from_secs(1));
    assert_eq!(
        fs::read_to_string(&calls).unwrap().lines().count(),
        1,
        "a cancelled adapter started its program"
    );
}
