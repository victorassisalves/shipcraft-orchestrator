#![cfg(unix)]
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_platform::runner::{Ended, Limits, OUTPUT_KEEP, cut_marker, deadline_detail, run};
use std::{process::Command, time::Duration};
fn shell(s: &str) -> Command {
    let mut command = Command::new("/bin/sh");
    command.args(["-c", s]);
    command
}
fn limits(n: u64) -> Limits<'static> {
    Limits {
        deadline: Duration::from_secs(n),
        cancel: None,
    }
}
fn bytes(n: usize) -> String {
    format!("printf HEAD; head -c {} /dev/zero; printf TAIL", n - 8)
}
fn expect_cut(kept: &[u8], total: usize) {
    let marker = cut_marker((total - 2 * OUTPUT_KEEP) as u64);
    assert_eq!(kept.len(), 2 * OUTPUT_KEEP + marker.len());
    assert_eq!(&kept[..4], b"HEAD");
    assert!(kept[4..OUTPUT_KEEP].iter().all(|b| *b == 0));
    assert_eq!(
        &kept[OUTPUT_KEEP..OUTPUT_KEEP + marker.len()],
        marker.as_bytes()
    );
    assert!(
        kept[OUTPUT_KEEP + marker.len()..kept.len() - 4]
            .iter()
            .all(|b| *b == 0)
    );
    assert_eq!(&kept[kept.len() - 4..], b"TAIL");
}
#[test]
fn an_output_past_its_limit_keeps_its_head_and_tail_around_a_marker() {
    assert_eq!(OUTPUT_KEEP, 8 * 1024 * 1024);
    assert_eq!(
        cut_marker(1234),
        concat!("\n[", me!(), ": 1234 bytes cut]\n")
    );
    let out = 3 * OUTPUT_KEEP + 1000;
    let err = 2 * OUTPUT_KEEP + 1;
    let result = run(
        &mut shell(&format!(
            "{}; {{ {}; }} >&2; exit 4",
            bytes(out),
            bytes(err)
        )),
        None,
        limits(60),
    )
    .unwrap();
    let Ended::Exited(output) = result else {
        panic!("expected Exited: {result:?}")
    };
    assert_eq!(output.status.code(), Some(4));
    expect_cut(&output.stdout, out);
    expect_cut(&output.stderr, err);
}
#[test]
fn an_output_of_exactly_twice_the_limit_is_kept_whole() {
    let n = 2 * OUTPUT_KEEP;
    let result = run(
        &mut shell(&format!("{}; {{ {}; }} >&2", bytes(n), bytes(n))),
        None,
        limits(60),
    )
    .unwrap();
    let Ended::Exited(output) = result else {
        panic!("expected Exited: {result:?}")
    };
    assert!(output.status.success());
    for stream in [&output.stdout, &output.stderr] {
        assert_eq!(stream.len(), n);
        assert_eq!(&stream[..4], b"HEAD");
        assert_eq!(&stream[n - 4..], b"TAIL");
        assert!(stream[4..n - 4].iter().all(|b| *b == 0));
    }
}
#[test]
fn a_cut_stderr_still_gives_the_deadline_its_last_line() {
    let result = run(
        &mut shell(&format!(
            "{{ {}; printf '\\nboom\\n'; }} >&2; exec sleep 30",
            bytes(2 * OUTPUT_KEEP + 5000)
        )),
        None,
        limits(3),
    )
    .unwrap();
    let Ended::DeadlinePassed { stdout, stderr } = result else {
        panic!("expected DeadlinePassed: {result:?}")
    };
    assert!(stdout.is_empty());
    let marker = cut_marker(5006);
    assert_eq!(stderr.len(), 2 * OUTPUT_KEEP + marker.len());
    assert_eq!(&stderr[..4], b"HEAD");
    assert!(stderr[4..OUTPUT_KEEP].iter().all(|b| *b == 0));
    assert_eq!(
        &stderr[OUTPUT_KEEP..OUTPUT_KEEP + marker.len()],
        marker.as_bytes()
    );
    assert!(
        stderr[OUTPUT_KEEP + marker.len()..stderr.len() - 10]
            .iter()
            .all(|b| *b == 0)
    );
    assert!(stderr.ends_with(b"TAIL\nboom\n"));
    assert_eq!(
        deadline_detail(Duration::from_secs(3), &stdout, &stderr),
        "timed out after 3 s: boom"
    );
}
