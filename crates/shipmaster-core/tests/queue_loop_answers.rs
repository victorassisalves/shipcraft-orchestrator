//! Item 069: retries in one live queue.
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
    assert!(s.calls <= 200000, "too many calls");
    s.log.push(line);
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
        assert!(s.now <= 3600000, "loop did not end");
    }
}
impl WallClock for Time {
    fn now(&self) -> Timestamp {
        Timestamp::from_unix_millis(
            Timestamp::parse("2026-01-05T11:01:00.000Z")
                .unwrap()
                .unix_millis()
                + time(&self.0),
        )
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
        }
    }
    fn run(&self, sp: &QueueSpec, once: bool) -> (Result<QueueEnd, Refusal>, Vec<String>) {
        let mut lines = vec![];
        let clock = Time(self.shared.clone());
        let r = queue_loop(
            sp,
            once,
            &QueuePorts::new(self, &Facts(self), &Held(self), self, self, &clock, &clock),
            &mut |l| lines.push(l.into()),
        );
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
#[test]
fn a_live_queue_starts_a_retried_item_once_per_answer() {
    let sp = spec(&[now("p1", "901")], &[pj("p1")], 2);
    let mut f = Fixture::new(&sp);
    f.ends(&[("901", 1000, 0)]);
    f.facts = Box::new(|n| {
        let a = Timestamp::parse("2026-01-05T11:00:00.000Z").unwrap();
        let a1 = Timestamp::parse("2026-01-05T11:01:00.000Z").unwrap();
        let role = Role {
            agent: "codex".into(),
            model: None,
            effort: None,
        };
        let key = AttemptKey::new("901", Phase::Red, 1);
        let rows = [
            JournalRow::Start(AttemptStart::new(
                key.clone(),
                &role,
                Timestamp::parse("2026-01-05T10:00:00.000Z").unwrap(),
                "none",
            )),
            JournalRow::End(AttemptEnd::new(
                key,
                Timestamp::parse("2026-01-05T10:05:00.000Z").unwrap(),
                AttemptResult::Refused,
            )),
        ];
        let i = d("901", "a901")
            .with_worktree()
            .with_recorded_areas(Areas::named(&["a901"]))
            .with_rows(&rows);
        let i = if n < 60000 {
            i.with_retry(a)
        } else if n < 300000 {
            i.with_retry(Timestamp::from_unix_millis(a1.unix_millis() + 60000))
        } else {
            i
        };
        QueueFactsRead::new(vec![pf("p1", vec![i])])
    });
    f.held = Box::new(|n| {
        Ok(if n < 300000 {
            vec![("p1".into(), "999".into())]
        } else {
            vec![]
        })
    });
    assert_eq!(f.run(&sp, false).0, Ok(QueueEnd::Idle));
    let times = f.times("spawn");
    assert_eq!(times.len(), 2, "{times:?}");
    assert_eq!(times[0], 0);
    assert!((60000..300000).contains(&times[1]), "{times:?}");
}
