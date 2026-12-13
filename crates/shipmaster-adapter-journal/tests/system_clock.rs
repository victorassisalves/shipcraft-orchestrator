//! Item 080: the journal adapter's public system clock implements both core ports.
use shipmaster_adapter_journal::SystemClock;
use shipmaster_core::{Clock, Timestamp, WallClock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

fn millis() -> u64 {
    u64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis(),
    )
    .unwrap()
}

#[test]
fn the_system_clock_reads_the_wall_clock() {
    let before = Timestamp::from_unix_millis(millis());
    let now = SystemClock.now();
    let after = Timestamp::from_unix_millis(millis());
    assert!(
        before <= now && now <= after,
        "{before} <= {now} <= {after}"
    );
}

#[test]
fn the_system_clock_sleeps_the_thread() {
    let duration = Duration::from_millis(50);
    let start = Instant::now();
    SystemClock.sleep(duration);
    let elapsed = start.elapsed();
    assert!(
        elapsed >= duration,
        "slept {elapsed:?}, expected at least {duration:?}"
    );
}
