//! Item 071: each item-lock try reads its own wall-clock timestamp.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_core::*;
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

const LP: &str = "/q.toml.orq/items/p1-901.lock";
const RH: &str = concat!(
    me!(),
    " refused: another ",
    me!(),
    " run holds item 901 of project p1 (pid 4242, since 2026-12-06T14:03:07.000Z)\nWhy: one ",
    me!(),
    " run --queue per item; it holds the item lock /q.toml.orq/items/p1-901.lock\nNext: wait for that run to end, or, if pid 4242 is still that ",
    me!(),
    " run (ps -p 4242), stop it with kill -INT 4242 (it stops its session and records the attempt as interrupted), then run ",
    me!(),
    " run again"
);
const RB: &str = concat!(
    me!(),
    " refused: the item lock of item 901 of project p1 is busy\nWhy: other processes read /q.toml.orq/items/p1-901.lock at each of ",
    me!(),
    "'s 20 tries\nNext: find the process that holds a read lock on /q.toml.orq/items/p1-901.lock (lsof lists the processes that have it open; a stopped ",
    me!(),
    " status is one), let it end, then run ",
    me!(),
    " run again"
);
fn t(n: u64) -> Timestamp {
    Timestamp::from_unix_millis(1796565787120 + n)
}
fn h(pid: u32) -> ItemHolder {
    ItemHolder::new(
        pid,
        "p1",
        "901",
        Areas::whole(),
        Timestamp::from_unix_millis(1796565787000),
    )
}
type Log = Arc<Mutex<Vec<String>>>;
fn push(log: &Log, s: impl Into<String>) {
    log.lock().unwrap().push(s.into());
}
#[derive(Clone)]
enum Answer {
    Taken,
    Held(Option<ItemHolder>),
    Read,
    Bad(&'static str),
}
use Answer::*;
struct FakeLocks {
    log: Log,
    answers: RefCell<VecDeque<Answer>>,
}
impl ItemLocks for FakeLocks {
    fn take(&self, p: &str, i: &str, a: &Areas, s: Timestamp) -> Result<ItemLockTake, ToolError> {
        let areas = if a.is_whole() {
            "*".into()
        } else {
            a.names().join(",")
        };
        push(&self.log, format!("take {p} {i} {areas} {s}"));
        match self
            .answers
            .borrow_mut()
            .pop_front()
            .expect("unexpected take")
        {
            Taken => {
                let log = self.log.clone();
                Ok(ItemLockTake::Taken(ItemLockGuard::new(
                    Path::new(LP),
                    Box::new(move || push(&log, "release")),
                )))
            }
            Held(holder) => Ok(ItemLockTake::Held {
                path: LP.into(),
                holder,
            }),
            Read => Ok(ItemLockTake::Read { path: LP.into() }),
            Bad(d) => Err(ToolError::Failed {
                what: "item lock".into(),
                detail: d.into(),
            }),
        }
    }
    fn probe(&self, _: &str, _: &str) -> Result<Option<ItemLockState>, ToolError> {
        panic!("unexpected probe")
    }
}
struct FakeClock(Log);
impl Clock for FakeClock {
    fn sleep(&self, d: Duration) {
        push(&self.0, format!("sleep {}", d.as_millis()));
    }
}
struct Fixture {
    locks: FakeLocks,
    clock: FakeClock,
    wall: FakeWall,
}
impl Fixture {
    fn new(answers: Vec<Answer>) -> Self {
        let log = Arc::new(Mutex::new(vec![]));
        Self {
            locks: FakeLocks {
                log: log.clone(),
                answers: RefCell::new(answers.into()),
            },
            clock: FakeClock(log.clone()),
            wall: FakeWall {
                log,
                reads: Cell::new(0),
            },
        }
    }
    fn call(&self) -> Result<ItemLockGuard, Refusal> {
        take_item_lock_now(
            &self.locks,
            &self.clock,
            &self.wall,
            "p1",
            "901",
            &Areas::named(&["cli", "slots"]),
        )
    }
    fn log(&self) -> Vec<String> {
        self.locks.log.lock().unwrap().clone()
    }
}
struct FakeWall {
    log: Log,
    reads: Cell<u64>,
}
impl WallClock for FakeWall {
    fn now(&self) -> Timestamp {
        let k = self.reads.get();
        self.reads.set(k + 1);
        let time = t(50 * k);
        push(&self.log, format!("now {time}"));
        time
    }
}
fn tries(n: usize) -> Vec<String> {
    let mut log = Vec::new();
    for k in 0..n {
        if k > 0 {
            log.push("sleep 50".into());
        }
        let time = t(50 * k as u64);
        log.push(format!("now {time}"));
        log.push(format!("take p1 901 cli,slots {time}"));
    }
    log
}

#[test]
fn the_try_that_takes_the_lock_records_the_clock_read_right_before_it() {
    for answers in [
        vec![Read, Taken],
        vec![Held(None), Taken],
        vec![Held(Some(h(4141))), Held(Some(h(4242))), Read, Taken],
    ] {
        let n = answers.len();
        let f = Fixture::new(answers);
        let guard = f.call().expect("a later try takes the lock");
        assert_eq!(guard.path(), Path::new(LP));
        assert_eq!(f.log(), tries(n));
        drop(guard);
        let mut expected = tries(n);
        expected.push("release".into());
        assert_eq!(f.log(), expected);
    }
}

#[test]
fn a_first_try_reads_the_clock_once() {
    let f = Fixture::new(vec![Taken]);
    let guard = f.call().unwrap();
    assert_eq!(f.log(), tries(1));
    drop(guard);
    let f = Fixture::new(vec![Bad(
        "cannot take /q.toml.orq/items/p1-901.lock: Permission denied (os error 13)",
    )]);
    assert_eq!(
        f.call().unwrap_err().to_string(),
        concat!(
            me!(),
            " refused: the item lock of item 901 of project p1 cannot be taken\nWhy: cannot take /q.toml.orq/items/p1-901.lock: Permission denied (os error 13)\nNext: fix what the Why line says (",
            me!(),
            " keeps its item locks in the items folder next to the queue file), then run ",
            me!(),
            " run again"
        )
    );
    assert_eq!(f.log(), tries(1));
}

#[test]
fn refusals_after_several_tries_keep_their_texts() {
    for (answers, refusal) in [
        (vec![Held(Some(h(4242))), Held(Some(h(4242)))], RH),
        (vec![Read; 20], RB),
    ] {
        let n = answers.len();
        let f = Fixture::new(answers);
        assert_eq!(f.call().unwrap_err().to_string(), refusal);
        assert_eq!(f.log(), tries(n));
    }
}
