//! Item 030: the loop is driven only through its frozen ports.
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
    notes: Notes,
    stop: Stop,
}
impl Fixture {
    fn new(sp: &QueueSpec) -> Self {
        let sp = sp.clone();
        let shared = SharedRef::default();
        let stop = Stop::default();
        Self {
            notes: Notes::new(shared.clone(), stop.0.clone()),
            stop,
            shared,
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
    fn run(
        &self,
        sp: &QueueSpec,
        once: bool,
        notify: bool,
    ) -> (Result<QueueEnd, Refusal>, Vec<String>) {
        let mut lines = vec![];
        let clock = Time(self.shared.clone());
        let facts = Facts(self);
        let held = Held(self);
        let ports =
            QueuePorts::new(self, &facts, &held, self, self, &clock, &clock).with_stop(&self.stop);
        let ports = if notify {
            ports.with_notifier(&self.notes)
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

const ID1: &str = "p1/901/refused/red-1";
const ID3: &str = "p1/902/wrong_test/green-1";
const STALE: &str = "p1/stale_base";
const NEW: &str = "p1/905/no_rows";
#[derive(Default)]
struct Stop(Arc<Mutex<bool>>);
impl QueueStop for Stop {
    fn stopped(&self) -> Option<i32> {
        (*self.0.lock().unwrap()).then_some(2)
    }
}
struct Notes {
    shared: SharedRef,
    calls: RefCell<Vec<(u64, Notice)>>,
    errors: BTreeMap<String, ToolError>,
    stop: Arc<Mutex<bool>>,
    stop_on: Option<String>,
}
impl Notes {
    fn new(shared: SharedRef, stop: Arc<Mutex<bool>>) -> Self {
        Self {
            shared,
            calls: RefCell::default(),
            errors: BTreeMap::new(),
            stop,
            stop_on: None,
        }
    }
    fn ids(&self) -> Vec<(u64, String)> {
        self.calls
            .borrow()
            .iter()
            .map(|(t, n)| (*t, n.item().into()))
            .collect()
    }
}
impl Notifier for Notes {
    fn notify(&self, notice: &Notice) -> Result<(), ToolError> {
        self.calls
            .borrow_mut()
            .push((time(&self.shared), notice.clone()));
        if self.stop_on.as_deref() == Some(notice.item()) {
            *self.stop.lock().unwrap() = true;
        }
        self.errors.get(notice.item()).cloned().map_or(Ok(()), Err)
    }
}
fn w(id: &str, action: &str, held: bool) -> PendingWait {
    PendingWait::new(id, action, held)
}
fn waits(n: u64) -> Vec<PendingWait> {
    if n < 30000 {
        vec![
            w(ID1, "rerun", false),
            w(ID3, "judge_test", true),
            w("p1/904/merge_wait", "merge", false),
            w(STALE, "pull", false),
        ]
    } else {
        vec![
            w(ID1, "rerun", false),
            w(NEW, "rerun", false),
            w(ID3, "judge_test", false),
        ]
    }
}
fn setup(keep_alive: bool, pending: bool) -> (QueueSpec, Fixture) {
    let sp = spec(&[now("p1", "901")], &[pj("p1")], 2);
    let mut f = Fixture::new(&sp);
    f.facts = Box::new(move |n| {
        let facts = QueueFactsRead::new(vec![pf("p1", vec![d("901", "a")])]);
        if pending {
            facts.with_pending(waits(n))
        } else {
            facts
        }
    });
    if keep_alive {
        f.held = Box::new(|n| {
            Ok(if n < 60000 {
                vec![("p1".into(), "999".into())]
            } else {
                vec![]
            })
        });
    }
    f.ends(&[("901", 1000, 0)]);
    (sp, f)
}
fn notified(lines: &[String]) -> Vec<String> {
    lines
        .iter()
        .filter_map(|s| {
            s.strip_prefix(concat!(me!(), " queue: notified pending "))
                .map(str::to_owned)
        })
        .collect()
}
#[test]
fn each_new_wait_is_notified_once_after_the_plan_s_starts() {
    for once in [false, true] {
        let (sp, f) = setup(true, true);
        let (result, lines) = f.run(&sp, once, true);
        assert_eq!(
            result,
            Ok(if once { QueueEnd::Once } else { QueueEnd::Idle })
        );
        let calls = f.notes.ids();
        let mut want = vec![(0, ID1.to_owned()), (0, STALE.to_owned())];
        if !once {
            assert_eq!(calls.len(), 4, "{calls:?}");
            let t = calls[2].0;
            assert!((30000..60000).contains(&t), "{t}");
            want.extend([(t, NEW.to_owned()), (t, ID3.to_owned())]);
        }
        assert_eq!(calls, want);
        assert_eq!(
            *f.notes.calls.borrow(),
            want.iter()
                .map(|(t, id)| (*t, Notice::pending(id)))
                .collect::<Vec<_>>()
        );
        assert_eq!(
            notified(&lines),
            want.iter().map(|(_, id)| id.clone()).collect::<Vec<_>>()
        );
        let first = lines
            .iter()
            .position(|s| s.starts_with(concat!(me!(), " queue: notified pending ")))
            .unwrap();
        assert!(
            lines
                .iter()
                .position(|s| s == &start("p1", "901", "fresh", 101))
                .unwrap()
                < first
        );
        assert!(!lines.iter().any(|s| s.contains("p1/904")));
    }
}
#[test]
fn a_failed_notice_is_one_line_and_is_never_tried_again() {
    let (sp, mut f) = setup(true, true);
    f.facts = Box::new(|_| {
        QueueFactsRead::new(vec![pf("p1", vec![d("901", "a")])])
            .with_pending(vec![w(ID1, "rerun", false), w(STALE, "pull", false)])
    });
    f.notes
        .errors
        .insert(ID1.into(), fail("notify", "/n exited with code 3"));
    let (result, lines) = f.run(&sp, false, true);
    assert_eq!(result, Ok(QueueEnd::Idle));
    assert_eq!(f.notes.ids(), [(0, ID1.into()), (0, STALE.into())]);
    assert_eq!(
        *f.notes.calls.borrow(),
        [(0, Notice::pending(ID1)), (0, Notice::pending(STALE))]
    );
    let ns: Vec<_> = lines
        .iter()
        .filter(|s| s.starts_with(concat!(me!(), " queue: notif")))
        .map(String::as_str)
        .collect();
    assert_eq!(
        ns,
        [
            concat!(
                me!(),
                " queue: notify of p1/901/refused/red-1 failed: /n exited with code 3"
            ),
            concat!(me!(), " queue: notified pending p1/stale_base")
        ]
    );
    assert_eq!(f.times("spawn"), [0]);
}
#[test]
fn no_notifier_or_no_waits_sends_nothing_and_prints_today_s_lines() {
    for (pending, notify) in [(true, false), (false, true), (false, false)] {
        let (sp, f) = setup(false, pending);
        let (result, lines) = f.run(&sp, false, notify);
        assert_eq!(result, Ok(QueueEnd::Idle));
        assert!(f.notes.calls.borrow().is_empty());
        assert_eq!(
            lines,
            [
                start("p1", "901", "fresh", 101),
                end("p1", "901", "exit 0", 101),
                IDLE.into()
            ]
        );
    }
}
#[test]
fn a_stop_seen_before_a_notice_sends_no_more() {
    let (sp, mut f) = setup(true, true);
    f.facts = Box::new(|_| {
        QueueFactsRead::new(vec![pf("p1", vec![d("901", "a")])])
            .with_pending(vec![w(ID1, "rerun", false), w(NEW, "rerun", false)])
    });
    f.notes.stop_on = Some(ID1.into());
    let (result, lines) = f.run(&sp, false, true);
    assert_eq!(result, Ok(QueueEnd::Stopped { signal: 2 }));
    assert_eq!(f.notes.ids(), [(0, ID1.into())]);
    assert_eq!(*f.notes.calls.borrow(), [(0, Notice::pending(ID1))]);
    let at = lines
        .iter()
        .position(|s| s == concat!(me!(), " queue: notified pending p1/901/refused/red-1"))
        .unwrap();
    assert_eq!(
        lines[at + 1],
        format!(
            "{me} queue: p1 901 keeps running, pid 101, log {}",
            log("p1", "901").display(),
            me = me!()
        )
    );
    assert!(
        lines
            .last()
            .unwrap()
            .starts_with(concat!(me!(), " queue: stopped by SIGINT;"))
    );
    assert!(!lines.iter().any(|s| s.contains("p1/905")));
}
