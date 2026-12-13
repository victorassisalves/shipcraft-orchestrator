//! Item 032: stopping through frozen ports, including plan boundaries.
#![allow(dead_code)]
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_core::*;
use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;
const F: &str = "/q/q.toml";
const D: &str = "/q/q.toml.orq";
const IDLE: &str = concat!(
    me!(),
    " queue: done: no child runs, no item lock is held, and nothing in Now can start that this ",
    me!(),
    " queue has not started already; ",
    me!(),
    " status /q/q.toml says why the others wait"
);
const ONCE: &str = concat!(
    me!(),
    " queue: done (--once): every child this ",
    me!(),
    " queue started has ended"
);
const NEXT: &str = concat!(
    "Next: fix what the Why line says; ",
    me!(),
    " status /q/q.toml shows what still runs; then run ",
    me!(),
    " queue again"
);
fn t() -> Timestamp {
    Timestamp::from_unix_millis(1796565787120)
}
fn fail(what: &str, detail: &str) -> ToolError {
    ToolError::Failed {
        what: what.into(),
        detail: detail.into(),
    }
}
fn pj(p: &str) -> QueueProject {
    QueueProject::new(p, 2).with_path(Path::new(&format!("/w/{p}")))
}
fn now(p: &str, i: &str) -> QueueEntry {
    QueueEntry::new(p, i, QueueList::Now)
}
fn spec(es: &[QueueEntry], ps: &[QueueProject], limit: u32) -> QueueSpec {
    QueueSpec::new(
        Path::new(F),
        es,
        ps,
        QueueLimits::new(limit, 2, 1),
        &["--pack"],
    )
}
fn d(i: &str, ar: &str) -> ItemFacts {
    ItemFacts::new(i).with_areas(Areas::named(&[ar]))
}
fn pf(p: &str, items: Vec<ItemFacts>) -> ProjectFacts {
    items
        .into_iter()
        .fold(ProjectFacts::new(p), ProjectFacts::with_item)
}
fn s3() -> QueueSpec {
    spec(
        &[now("p1", "901"), now("p1", "902"), now("p1", "903")],
        &[pj("p1")],
        2,
    )
}
fn fs3() -> QueueFactsRead {
    QueueFactsRead::new(vec![pf(
        "p1",
        vec![d("901", "a"), d("902", "b"), d("903", "c")],
    )])
}
fn log(p: &str, i: &str) -> PathBuf {
    PathBuf::from(format!("{D}/logs/{p}-{i}.log"))
}
fn start(p: &str, i: &str, kind: &str, pid: u32) -> String {
    format!(
        "{me} queue: started {p} {i} ({kind}), pid {pid}, log {}",
        log(p, i).display(),
        me = me!()
    )
}
fn end(p: &str, i: &str, exit: &str, pid: u32) -> String {
    format!(
        "{me} queue: {p} {i} ended with {exit}, pid {pid}, log {}",
        log(p, i).display(),
        me = me!()
    )
}
fn bad(n: usize) -> String {
    format!(
        "{me} queue: {F} cannot be used now; nothing new starts until it reads again; children still running: {n}",
        me = me!()
    )
}
#[derive(Default)]
struct Shared {
    now: u64,
    calls: usize,
    log: Vec<String>,
}
type SharedRef = Arc<Mutex<Shared>>;
fn note(s: &SharedRef, line: String) {
    let mut s = s.lock().unwrap();
    s.calls += 1;
    let calls = s.calls;
    s.log.push(line);
    drop(s);
    assert!(calls <= 200000, "queue ignored stop: too many port calls");
}
fn time(s: &SharedRef) -> u64 {
    s.lock().unwrap().now
}
struct Time(SharedRef);
impl Clock for Time {
    fn sleep(&self, duration: Duration) {
        note(&self.0, format!("sleep {}", duration.as_millis()));
        let mut s = self.0.lock().unwrap();
        s.now += duration.as_millis() as u64;
        let now = s.now;
        drop(s);
        assert!(
            now <= 3600000,
            "queue ignored stop for one hour of virtual time"
        );
    }
}
impl WallClock for Time {
    fn now(&self) -> Timestamp {
        t()
    }
}
type HeldResult = Result<Vec<(String, String)>, ToolError>;
type EndResult = Result<Option<ChildExit>, ToolError>;
type EndScript = BTreeMap<String, (u64, EndResult)>;
struct Facts<'a>(&'a Fixture);
impl QueueFacts for Facts<'_> {
    fn gather(&self, _spec: &QueueSpec, extra: &[(String, String)]) -> QueueFactsRead {
        let f = self.0;
        note(
            &f.shared,
            format!(
                "gather@{} {}",
                time(&f.shared),
                if extra.is_empty() {
                    "-".into()
                } else {
                    extra
                        .iter()
                        .map(|(p, i)| format!("{p}/{i}"))
                        .collect::<Vec<_>>()
                        .join(",")
                }
            ),
        );
        (f.facts)(time(&f.shared))
    }
}
struct Held<'a>(&'a Fixture);
impl ItemLockList for Held<'_> {
    fn held_items(&self) -> HeldResult {
        let f = self.0;
        note(&f.shared, format!("held@{}", time(&f.shared)));
        (f.held)(time(&f.shared))
    }
}
impl QueueSource for Fixture {
    fn read(&self, file: &Path) -> Result<QueueSpec, QueueRefused> {
        note(
            &self.shared,
            format!("read@{} {}", time(&self.shared), file.display()),
        );
        (self.source)(time(&self.shared))
    }
}
impl QueueLock for Fixture {
    fn take(&self, since: Timestamp) -> Result<QueueLockTake, ToolError> {
        note(&self.shared, format!("take {since}"));
        self.takes.borrow_mut().pop_front().unwrap_or_else(|| {
            let shared = self.shared.clone();
            Ok(QueueLockTake::Taken(QueueLockGuard::new(
                &PathBuf::from(format!("{D}/queue.lock")),
                Box::new(move || note(&shared, "release".into())),
            )))
        })
    }
}
impl Children for Fixture {
    fn spawn(&self, r: &ChildRequest) -> Result<u32, ToolError> {
        note(
            &self.shared,
            format!("spawn@{} {} {}", time(&self.shared), r.project(), r.item()),
        );
        self.requests.borrow_mut().push(r.clone());
        if let Some(e) = self.spawn_errors.get(r.item()) {
            return Err(e.clone());
        }
        let mut p = self.pids.borrow_mut();
        let pid = 101 + p.len() as u32;
        p.insert(pid, (r.item().into(), None, false));
        Ok(pid)
    }
    fn try_wait(&self, pid: u32) -> EndResult {
        note(&self.shared, format!("wait@{} {pid}", time(&self.shared)));
        let mut p = self.pids.borrow_mut();
        let (item, last, done) = p.get_mut(&pid).expect("no such pid");
        assert!(!*done, "looked at twice");
        let n = time(&self.shared);
        assert_ne!(*last, Some(n), "looked twice without a sleep");
        *last = Some(n);
        if let Some((at, result)) = self.ends.get(item)
            && n >= *at
        {
            *done = true;
            return result.clone();
        }
        Ok(None)
    }
}
type Pids = BTreeMap<u32, (String, Option<u64>, bool)>;
type StopScript = Box<dyn Fn(u64, &[String]) -> Option<i32>>;
type FetchScript = Box<dyn Fn(&str) -> Result<BaseState, ToolError>>;
struct Fixture {
    shared: SharedRef,
    facts: Box<dyn Fn(u64) -> QueueFactsRead>,
    held: Box<dyn Fn(u64) -> HeldResult>,
    source: Box<dyn Fn(u64) -> Result<QueueSpec, QueueRefused>>,
    takes: RefCell<VecDeque<Result<QueueLockTake, ToolError>>>,
    requests: RefCell<Vec<ChildRequest>>,
    pids: RefCell<Pids>,
    ends: EndScript,
    spawn_errors: BTreeMap<String, ToolError>,
    stop: StopScript,
    fetch: FetchScript,
}
impl Fixture {
    fn new(sp: &QueueSpec) -> Self {
        let sp = sp.clone();
        Self {
            shared: Arc::default(),
            facts: Box::new(|_| fs3()),
            held: Box::new(|_| Ok(vec![])),
            source: Box::new(move |_| Ok(sp.clone())),
            takes: RefCell::default(),
            requests: RefCell::default(),
            pids: RefCell::default(),
            ends: BTreeMap::new(),
            spawn_errors: BTreeMap::new(),
            stop: Box::new(|_, _| None),
            fetch: Box::new(|_| panic!("unscripted fetch")),
        }
    }
    fn run(&self, sp: &QueueSpec, once: bool) -> (Result<QueueEnd, Refusal>, Vec<String>) {
        self.run_inner(sp, once, false)
    }
    fn runf(&self, sp: &QueueSpec, once: bool) -> (Result<QueueEnd, Refusal>, Vec<String>) {
        self.run_inner(sp, once, true)
    }
    fn run_inner(
        &self,
        sp: &QueueSpec,
        once: bool,
        fetching: bool,
    ) -> (Result<QueueEnd, Refusal>, Vec<String>) {
        let mut lines = vec![];
        let clock = Time(self.shared.clone());
        let stop = Stop(self);
        let fetch = Fetch(self);
        let facts = Facts(self);
        let held = Held(self);
        let ports =
            QueuePorts::new(self, &facts, &held, self, self, &clock, &clock).with_stop(&stop);
        let ports = if fetching {
            ports.with_base_fetch(&fetch)
        } else {
            ports
        };
        let r = queue_loop(sp, once, &ports, &mut |l| lines.push(l.into()));
        (r, lines)
    }
    fn ends(&mut self, ends: &[(&str, u64, i32)]) {
        for (i, at, code) in ends {
            self.ends
                .insert((*i).into(), (*at, Ok(Some(ChildExit::Code(*code)))));
        }
    }
    fn times(&self, kind: &str) -> Vec<u64> {
        self.logs()
            .iter()
            .filter_map(|l| l.strip_prefix(&format!("{kind}@")))
            .map(|l| l.split_whitespace().next().unwrap().parse().unwrap())
            .collect()
    }
    fn logs(&self) -> Vec<String> {
        self.shared.lock().unwrap().log.clone()
    }
}

struct Stop<'a>(&'a Fixture);
impl QueueStop for Stop<'_> {
    fn stopped(&self) -> Option<i32> {
        let s = self.0.shared.lock().unwrap();
        (self.0.stop)(s.now, &s.log)
    }
}
struct Fetch<'a>(&'a Fixture);
impl BaseFetch for Fetch<'_> {
    fn fetch(&self, project: &QueueProject, base: &str) -> Result<BaseState, ToolError> {
        note(
            &self.0.shared,
            format!("fetch@{} {} {base}", time(&self.0.shared), project.name()),
        );
        (self.0.fetch)(project.name())
    }
}
fn logged(prefix: &'static str, signal: i32) -> StopScript {
    Box::new(move |_, log| log.iter().any(|l| l.starts_with(prefix)).then_some(signal))
}
fn keep(p: &str, i: &str, pid: u32) -> String {
    format!(
        "{me} queue: {p} {i} keeps running, pid {pid}, log {}",
        log(p, i).display(),
        me = me!()
    )
}
fn stopped(sig: &str, count: usize) -> String {
    format!(
        "{me} queue: stopped by {sig}; it starts nothing more and sends no signal to a child; children this {me} queue started still running: {count}; {me} status {F} shows what still runs",
        me = me!()
    )
}
fn held(pid: Option<u32>) -> Result<QueueLockTake, ToolError> {
    Ok(QueueLockTake::Held {
        path: PathBuf::from(format!("{D}/queue.lock")),
        pid,
        since: pid.map(|_| t()),
    })
}
#[test]
fn stopped_exit_codes_and_ordinary_exit_codes() {
    for (signal, code) in [
        (1, 129),
        (2, 130),
        (15, 143),
        (0, 255),
        (-1, 255),
        (127, 255),
        (128, 255),
        (i32::MAX, 255),
    ] {
        assert_eq!(
            QueueEnd::Stopped { signal }.exit_code(),
            code,
            "signal {signal}"
        );
    }
    assert_eq!(QueueEnd::Idle.exit_code(), 0);
    assert_eq!(QueueEnd::Once.exit_code(), 0);
}
#[test]
fn live_stop_reaps_final_end_before_keep_and_never_replans() {
    let sp = s3();
    let mut f = Fixture::new(&sp);
    f.ends(&[("901", 10000, 1), ("903", 20000, 0)]);
    f.stop = Box::new(|n, _| (n >= 20000).then_some(2));
    let (r, lines) = f.run(&sp, false);
    assert_eq!(r, Ok(QueueEnd::Stopped { signal: 2 }));
    assert_eq!(
        lines,
        [
            start("p1", "901", "fresh", 101),
            start("p1", "902", "fresh", 102),
            end("p1", "901", "exit 1", 101),
            start("p1", "903", "fresh", 103),
            end("p1", "903", "exit 0", 103),
            keep("p1", "902", 102),
            stopped("SIGINT", 1)
        ]
    );
    assert_eq!(f.times("gather"), [0, 10000]);
    assert_eq!(f.times("read"), [10000]);
    assert_eq!(f.times("spawn"), [0, 0, 10000]);
    assert_eq!(
        f.logs()
            .iter()
            .filter(|l| l.starts_with("sleep "))
            .collect::<Vec<_>>(),
        vec![&"sleep 250".to_string(); 80]
    );
    assert_eq!(f.logs().last().unwrap(), "release");
}
#[test]
fn once_still_stops_with_both_children_running() {
    let sp = s3();
    let mut f = Fixture::new(&sp);
    f.stop = Box::new(|n, _| (n >= 5000).then_some(15));
    let (r, lines) = f.run(&sp, true);
    assert_eq!(r, Ok(QueueEnd::Stopped { signal: 15 }));
    assert_eq!(
        lines,
        [
            start("p1", "901", "fresh", 101),
            start("p1", "902", "fresh", 102),
            keep("p1", "901", 101),
            keep("p1", "902", 102),
            stopped("SIGTERM", 2)
        ]
    );
    assert_eq!(f.times("gather"), [0]);
    assert!(f.times("read").is_empty());
    assert_eq!(
        f.logs()
            .iter()
            .filter(|l| l.starts_with("sleep "))
            .collect::<Vec<_>>(),
        vec![&"sleep 250".to_string(); 20]
    );
    assert_eq!(f.logs().last().unwrap(), "release");
}
#[test]
fn stop_after_gather_suppresses_problem_and_all_starts() {
    let sp = s3();
    let mut f = Fixture::new(&sp);
    f.facts = Box::new(|_| fs3().with_problem("p1", "git rev-parse failed: x"));
    f.stop = logged("gather@", 1);
    assert_eq!(
        f.run(&sp, false),
        (
            Ok(QueueEnd::Stopped { signal: 1 }),
            vec![stopped("SIGHUP", 0)]
        )
    );
    assert_eq!(
        f.logs(),
        [
            format!("take {}", t()),
            "held@0".into(),
            "gather@0 -".into(),
            "release".into()
        ]
    );
}
#[test]
fn stop_after_listing_suppresses_listing_failure_and_gather() {
    let sp = s3();
    let mut f = Fixture::new(&sp);
    f.held = Box::new(|_| Err(fail("item lock", "cannot list /q/q.toml.orq/items: denied")));
    f.stop = logged("held@", 2);
    assert_eq!(
        f.run(&sp, false),
        (
            Ok(QueueEnd::Stopped { signal: 2 }),
            vec![stopped("SIGINT", 0)]
        )
    );
    assert_eq!(
        f.logs(),
        [format!("take {}", t()), "held@0".into(), "release".into()]
    );
}
#[test]
fn stop_after_first_spawn_prevents_second_spawn_in_same_plan() {
    let sp = s3();
    let mut f = Fixture::new(&sp);
    f.stop = logged("spawn@", 2);
    assert_eq!(
        f.run(&sp, false),
        (
            Ok(QueueEnd::Stopped { signal: 2 }),
            vec![
                start("p1", "901", "fresh", 101),
                keep("p1", "901", 101),
                stopped("SIGINT", 1)
            ]
        )
    );
    assert_eq!(
        f.logs()
            .into_iter()
            .filter(|l| l.starts_with("spawn@"))
            .collect::<Vec<_>>(),
        ["spawn@0 p1 901"]
    );
}
#[test]
fn final_watch_error_keeps_child_without_watch_refusal() {
    let sp = s3();
    let mut f = Fixture::new(&sp);
    f.ends.insert(
        "901".into(),
        (1000, Err(fail("child", "cannot wait for pid 101: x"))),
    );
    f.stop = Box::new(|n, _| (n >= 1000).then_some(2));
    assert_eq!(
        f.run(&sp, false),
        (
            Ok(QueueEnd::Stopped { signal: 2 }),
            vec![
                start("p1", "901", "fresh", 101),
                start("p1", "902", "fresh", 102),
                keep("p1", "901", 101),
                keep("p1", "902", 102),
                stopped("SIGINT", 2)
            ]
        )
    );
    for pid in [101, 102] {
        assert_eq!(
            f.logs()
                .iter()
                .filter(|l| **l == format!("wait@1000 {pid}"))
                .count(),
            1
        );
    }
}
#[test]
fn signal_wins_over_failed_start_refusal() {
    let sp = s3();
    let mut f = Fixture::new(&sp);
    f.spawn_errors
        .insert("902".into(), fail("child", "cannot start /bin/orq: denied"));
    f.stop = Box::new(|n, _| (n >= 1000).then_some(2));
    assert_eq!(f.run(&sp,false),(Ok(QueueEnd::Stopped { signal:2 }),vec![start("p1","901","fresh",101),concat!(me!(), " queue: p1 902 cannot start: child failed: cannot start /bin/orq: denied; this ", me!(), " queue starts nothing more").into(),keep("p1","901",101),stopped("SIGINT",1)]));
    assert_eq!(f.times("spawn"), [0, 0]);
    assert_eq!(f.logs().last().unwrap(), "release");
}
#[test]
fn already_stopped_never_takes_queue_lock() {
    let sp = s3();
    let mut f = Fixture::new(&sp);
    f.stop = Box::new(|_, _| Some(2));
    assert_eq!(
        f.run(&sp, false),
        (
            Ok(QueueEnd::Stopped { signal: 2 }),
            vec![stopped("SIGINT", 0)]
        )
    );
    assert!(f.logs().is_empty());
}
#[test]
fn stop_during_lock_retry_prevents_another_take() {
    let sp = s3();
    let mut f = Fixture::new(&sp);
    f.stop = logged("take ", 2);
    f.takes.borrow_mut().push_back(held(Some(4242)));
    assert_eq!(
        f.run(&sp, false),
        (
            Ok(QueueEnd::Stopped { signal: 2 }),
            vec![stopped("SIGINT", 0)]
        )
    );
    assert_eq!(f.logs(), [format!("take {}", t()), "sleep 50".into()]);
}
#[test]
fn stop_after_fetch_suppresses_stale_line_next_fetch_and_spawn() {
    let sp = spec(
        &[now("p1", "901"), now("p2", "951")],
        &[pj("p1"), pj("p2")],
        4,
    );
    let mut f = Fixture::new(&sp);
    f.facts = Box::new(|_| {
        QueueFactsRead::new(vec![
            pf("p1", vec![d("901", "a")]),
            pf("p2", vec![d("951", "x")]),
        ])
        .with_base("p1", Ok(BaseState::Current))
        .with_base("p2", Ok(BaseState::Current))
    });
    f.fetch = Box::new(|p| {
        Ok(if p == "p1" {
            BaseState::Behind(1)
        } else {
            BaseState::Current
        })
    });
    f.stop = logged("fetch@", 2);
    assert_eq!(
        f.runf(&sp, false),
        (
            Ok(QueueEnd::Stopped { signal: 2 }),
            vec![stopped("SIGINT", 0)]
        )
    );
    assert_eq!(
        f.logs()
            .into_iter()
            .filter(|l| l.starts_with("fetch@"))
            .collect::<Vec<_>>(),
        ["fetch@0 p1 main"]
    );
    assert!(f.times("spawn").is_empty());
}
#[test] // 4
fn never_stopping_port_preserves_project_limit_and_replans() {
    let sp = spec(s3().entries(), &[pj("p1")], 4);
    let mut f = Fixture::new(&sp);
    f.facts = Box::new(|n| {
        if (10000..20000).contains(&n) {
            QueueFactsRead::new(vec![pf(
                "p1",
                vec![
                    d("901", "a"),
                    d("902", "b")
                        .with_worktree()
                        .with_item_lock()
                        .with_recorded_areas(Areas::named(&["b"])),
                    d("903", "c"),
                ],
            )])
        } else {
            fs3()
        }
    });
    f.ends(&[("901", 10000, 0), ("902", 20000, 0), ("903", 25000, 1)]);
    let (r, lines) = f.run(&sp, false);
    assert_eq!(r, Ok(QueueEnd::Idle));
    assert_eq!(
        lines,
        [
            start("p1", "901", "fresh", 101),
            start("p1", "902", "fresh", 102),
            end("p1", "901", "exit 0", 101),
            start("p1", "903", "fresh", 103),
            end("p1", "902", "exit 0", 102),
            end("p1", "903", "exit 1", 103),
            IDLE.into()
        ]
    );
    assert_eq!(
        f.requests.borrow().as_slice(),
        ["901", "902", "903"].map(|i| ChildRequest::new(
            "p1",
            i,
            Path::new("/w/p1"),
            Path::new(F),
            &["--pack".into()],
            &log("p1", i)
        ))
    );
    assert_eq!(f.times("gather"), [0, 10000, 20000, 25000]);
    assert_eq!(f.times("read"), [10000, 20000, 25000]);
    assert!(
        f.logs()
            .iter()
            .filter(|l| l.starts_with("sleep "))
            .all(|l| l == "sleep 250")
    );
}
