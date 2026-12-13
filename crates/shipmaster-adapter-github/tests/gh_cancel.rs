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
fn a_cancel_value_stops_only_its_own_gh() {
    let c = Case::new("081-gh-cancel");

    let calls = c.root.join("gh.calls");
    let fake = c.script(
        "gh",
        &format!(
            "printf '%s\\n' \"$*\" >> {}\nprintf '[]\\n'\nexit 0\n",
            quote(&calls)
        ),
    );
    let stopped = Cancel::new();
    stopped.cancel();
    let a = GhCli::with_program(&c.project, &fake).with_cancel(stopped);
    let b = GhCli::with_program(&c.project, &fake).with_cancel(Cancel::new());
    let _ = b.pull_request("item/081-x");
    assert_eq!(fs::read_to_string(&calls).unwrap().lines().count(), 1);
    let (entered, ready) = mpsc::channel();
    thread::spawn(move || {
        entered.send(()).unwrap();
        let _ = a.pull_request("item/081-x");
    });
    ready.recv_timeout(Duration::from_secs(2)).unwrap();
    thread::sleep(Duration::from_secs(1));
    assert_eq!(
        fs::read_to_string(&calls).unwrap().lines().count(),
        1,
        "a cancelled adapter started its program"
    );
}
