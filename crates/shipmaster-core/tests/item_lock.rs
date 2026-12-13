//! Item 027: retry decisions and exact refusals through ports, without sleeping.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_core::*;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::Path;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};
use std::time::Duration;

const LP: &str = "/q.toml.orq/items/p1-901.lock";
const TK: &str = "take p1 901 cli,slots 2026-12-06T14:03:07.120Z";
const S: &str = "sleep 50";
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
const RN: &str = concat!(
    me!(),
    " refused: another ",
    me!(),
    " run holds item 901 of project p1\nWhy: one ",
    me!(),
    " run --queue per item; it holds the item lock /q.toml.orq/items/p1-901.lock, whose holder is not written yet or is not a line ",
    me!(),
    " wrote\nNext: wait for that run to end, then run ",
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
fn t0() -> Timestamp {
    Timestamp::from_unix_millis(1796565787120)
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
    Other,
    Refuse,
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
            Other => Err(ToolError::Missing {
                program: "x".into(),
            }),
            Refuse => Err(ToolError::Refused(Refusal::new(
                "tool", "denied", "unused", "unused",
            ))),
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
}
impl Fixture {
    fn new(answers: Vec<Answer>) -> Self {
        let log = Arc::new(Mutex::new(vec![]));
        Self {
            locks: FakeLocks {
                log: log.clone(),
                answers: RefCell::new(answers.into()),
            },
            clock: FakeClock(log),
        }
    }
    fn call(&self) -> Result<ItemLockGuard, Refusal> {
        take_item_lock(
            &self.locks,
            &self.clock,
            "p1",
            "901",
            &Areas::named(&["cli", "slots"]),
            t0(),
        )
    }
    fn check(&self, expected: &[&str]) {
        assert_eq!(*self.locks.log.lock().unwrap(), expected);
    }
    fn tries(&self, n: usize) {
        let mut expected = vec![TK];
        for _ in 1..n {
            expected.extend([S, TK]);
        }
        self.check(&expected);
    }
}

#[test] // AC 1, control
fn values_preserve_arguments_and_guard_releases_once() {
    fn send<T: Send>() {}
    send::<ItemLockGuard>();
    send::<ItemLockTake>();
    let _: Option<&dyn ItemLocks> = None;
    assert_eq!(ITEM_LOCK_POLL, Duration::from_millis(50));
    assert_eq!(ITEM_LOCK_TRIES, 20);
    let holder = h(4242);
    assert_eq!(holder.pid(), 4242);
    assert_eq!(holder.project(), "p1");
    assert_eq!(holder.id(), "901");
    assert_eq!(holder.areas(), &Areas::whole());
    assert_eq!(holder.since(), Timestamp::from_unix_millis(1796565787000));
    let state = ItemLockState::new(true, Some(holder.clone()));
    assert!(state.held());
    assert_eq!(state.holder(), Some(&holder));
    let state = ItemLockState::new(false, None);
    assert!(!state.held());
    assert_eq!(state.holder(), None);
    let count = Arc::new(AtomicUsize::new(0));
    let release = count.clone();
    let guard = ItemLockGuard::new(
        Path::new(LP),
        Box::new(move || {
            release.fetch_add(1, Ordering::SeqCst);
        }),
    );
    assert_eq!(guard.path(), Path::new(LP));
    let debug = format!("{guard:?}");
    assert!(debug.starts_with("ItemLockGuard { path:"));
    assert!(debug.contains(LP));
    assert!(debug.ends_with(", .. }"));
    assert_eq!(count.load(Ordering::SeqCst), 0);
    drop(guard);
    assert_eq!(count.load(Ordering::SeqCst), 1);
}
#[test] // AC 2
fn first_take_returns_guard_and_forwards_areas() {
    let f = Fixture::new(vec![Taken]);
    let g = f.call().expect("first take succeeds");
    assert_eq!(g.path(), Path::new(LP));
    f.check(&[TK]);
    drop(g);
    f.check(&[TK, "release"]);
    let f = Fixture::new(vec![Taken]);
    let g = take_item_lock(&f.locks, &f.clock, "p1", "901", &Areas::named(&["x"]), t0()).unwrap();
    f.check(&["take p1 901 x 2026-12-06T14:03:07.120Z"]);
    drop(g);
}
#[test] // AC 3
fn only_two_consecutive_equal_holders_refuse_and_a_free_take_wins() {
    for answers in [
        vec![Held(Some(h(4242))), Held(Some(h(4242)))],
        vec![
            Held(Some(h(4141))),
            Held(Some(h(4242))),
            Held(Some(h(4242))),
        ],
    ] {
        let n = answers.len();
        let f = Fixture::new(answers);
        assert_eq!(f.call().unwrap_err().to_string(), RH);
        f.tries(n);
    }
    let f = Fixture::new(vec![Held(Some(h(4242))), Taken]);
    let g = f.call().unwrap();
    f.tries(2);
    drop(g);
    // Read and unknown text interrupt consecutiveness; comparing only pids is insufficient.
    let changed = ItemHolder::new(4242, "p1", "901", Areas::named(&["cli"]), h(4242).since());
    let f = Fixture::new(vec![
        Held(Some(h(4242))),
        Read,
        Held(Some(h(4242))),
        Held(None),
        Held(Some(h(4242))),
        Held(Some(changed)),
        Taken,
    ]);
    let g = f.call().unwrap();
    f.tries(7);
    drop(g);
}
#[test] // AC 4
fn readers_and_unwritten_holders_retry_at_most_twenty_takes() {
    let f = Fixture::new(vec![Read, Read, Taken]);
    let g = f.call().unwrap();
    f.tries(3);
    drop(g);
    let f = Fixture::new(vec![Held(None), Held(Some(h(4242))), Held(Some(h(4242)))]);
    assert_eq!(f.call().unwrap_err().to_string(), RH);
    f.tries(3);
    for (answers, refusal) in [
        (vec![Held(None); 20], RN),
        (vec![Read; 20], RB),
        (
            {
                let mut a = vec![Read; 19];
                a.push(Held(Some(h(4242))));
                a
            },
            RH,
        ),
    ] {
        let f = Fixture::new(answers);
        assert_eq!(f.call().unwrap_err().to_string(), refusal);
        f.tries(20);
    }
}
#[test] // AC 5
fn port_errors_refuse_immediately_with_the_right_detail() {
    for (answer, why) in [
        (
            Bad("cannot create /q.toml.orq/items: boom"),
            "cannot create /q.toml.orq/items: boom",
        ),
        (Other, "Missing { program: \"x\" }"),
        (Refuse, "denied"),
    ] {
        let f = Fixture::new(vec![answer]);
        assert_eq!(
            f.call().unwrap_err().to_string(),
            format!(
                "{me} refused: the item lock of item 901 of project p1 cannot be taken\nWhy: {why}\nNext: fix what the Why line says ({me} keeps its item locks in the items folder next to the queue file), then run {me} run again",
                me = me!()
            )
        );
        f.check(&[TK]);
    }
}
