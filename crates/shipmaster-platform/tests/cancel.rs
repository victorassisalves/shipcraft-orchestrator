//! Item 081: cancellation is a per-run value, and the caller can leave work behind.
use shipmaster_platform::{Cancel, Outcome, until_cancelled};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering::SeqCst},
    mpsc,
};
use std::thread;
use std::time::{Duration, Instant};

#[test]
fn a_cancel_is_set_only_by_cancel() {
    for cancel in [Cancel::new(), Cancel::default()] {
        assert!(!cancel.is_cancelled());
        assert!(!cancel.flag().load(SeqCst));
        for _ in 0..2 {
            cancel.cancel();
            assert!(cancel.is_cancelled());
            assert!(cancel.flag().load(SeqCst));
        }
    }
}

#[test]
fn clones_share_a_cancel_and_new_ones_do_not() {
    let a = Cancel::new();
    let b = a.clone();
    let c = Cancel::new();
    let moved = b.clone();
    thread::spawn(move || moved.cancel()).join().unwrap();
    assert!(a.is_cancelled());
    assert!(b.is_cancelled());
    assert!(!c.is_cancelled());
}

#[test]
fn watching_reads_and_sets_the_static_flag() {
    static FLAG: AtomicBool = AtomicBool::new(false);
    static OTHER: AtomicBool = AtomicBool::new(false);
    let w = Cancel::watching(&FLAG);
    assert!(!w.is_cancelled());
    FLAG.store(true, SeqCst);
    assert!(w.is_cancelled());
    assert!(w.clone().is_cancelled());
    Cancel::watching(&OTHER).cancel();
    assert!(OTHER.load(SeqCst));
    assert!(std::ptr::eq(Cancel::watching(&OTHER).flag(), &OTHER));
}

#[test]
fn until_cancelled_returns_the_work_result() {
    assert_eq!(
        until_cancelled(&Cancel::new(), || 7).unwrap(),
        Outcome::Finished(7)
    );
    let start = Instant::now();
    assert_eq!(
        until_cancelled(&Cancel::new(), || {
            thread::sleep(Duration::from_millis(200));
            "done"
        })
        .unwrap(),
        Outcome::Finished("done")
    );
    assert!(start.elapsed() >= Duration::from_millis(200));
    assert_eq!(
        until_cancelled(&Cancel::new(), || thread::current()
            .name()
            .map(str::to_owned))
        .unwrap(),
        Outcome::Finished(Some("orq-run".to_owned()))
    );
}

#[test]
fn a_cancel_during_the_work_returns_at_once() {
    let cancel = Cancel::new();
    let done = Arc::new(AtomicBool::new(false));
    let work_done = Arc::clone(&done);
    let (started, start_rx) = mpsc::channel();
    let (release, release_rx) = mpsc::channel();
    let (cancelled, cancel_rx) = mpsc::channel();
    let trigger = cancel.clone();
    // Bound this wait too: the RED stub starts no work.
    let canceller = thread::spawn(move || {
        if start_rx.recv_timeout(Duration::from_secs(2)).is_ok() {
            thread::sleep(Duration::from_millis(300));
            let now = Instant::now();
            trigger.cancel();
            let _ = cancelled.send(now);
        }
    });
    let result = until_cancelled(&cancel, move || {
        started.send(()).unwrap();
        if release_rx.recv().is_ok() {
            work_done.store(true, SeqCst);
        }
    });
    let returned = Instant::now();
    assert!(matches!(result, Ok(Outcome::Cancelled)), "got {result:?}");
    let at = cancel_rx.recv_timeout(Duration::from_secs(1)).unwrap();
    assert!(returned.duration_since(at) < Duration::from_secs(1));
    assert!(!done.load(SeqCst), "caller waited for the blocked work");
    release.send(()).unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    while !done.load(SeqCst) {
        assert!(Instant::now() < deadline, "cancel killed the work");
        thread::sleep(Duration::from_millis(10));
    }
    canceller.join().unwrap();
}

#[test]
fn a_cancel_set_before_starts_no_work() {
    let cancel = Cancel::new();
    cancel.cancel();
    let ran = Arc::new(AtomicBool::new(false));
    let work_ran = Arc::clone(&ran);
    assert_eq!(
        until_cancelled(&cancel, move || work_ran.store(true, SeqCst)).unwrap(),
        Outcome::Cancelled
    );
    thread::sleep(Duration::from_millis(300));
    assert!(!ran.load(SeqCst));
}

#[test]
fn a_cancel_set_by_the_work_wins_over_its_result() {
    let cancel = Cancel::new();
    let work_cancel = cancel.clone();
    assert_eq!(
        until_cancelled(&cancel, move || {
            work_cancel.cancel();
            5
        })
        .unwrap(),
        Outcome::Cancelled
    );
}

#[test]
fn a_panic_in_the_work_reaches_the_caller() {
    let caught = std::panic::catch_unwind(|| {
        until_cancelled(&Cancel::new(), || -> u8 { panic!("run broke") })
    });
    let payload = caught.expect_err("the worker panic must reach the calling thread");
    assert_eq!(payload.downcast_ref::<&str>(), Some(&"run broke"));
}
