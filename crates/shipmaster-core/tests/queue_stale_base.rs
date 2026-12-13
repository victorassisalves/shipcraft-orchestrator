//! Item 031: stale-base gating through the frozen queue ports.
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

type FetchScript = dyn Fn(&str, u64) -> Result<BaseState, ToolError>;
struct FakeFetch<'a> {
    f: &'a Fixture,
    answer: Box<FetchScript>,
}
impl BaseFetch for FakeFetch<'_> {
    fn fetch(&self, project: &QueueProject, base: &str) -> Result<BaseState, ToolError> {
        let n = time(&self.f.shared);
        note(
            &self.f.shared,
            format!("fetch@{n} {} {base}", project.name()),
        );
        (self.answer)(project.name(), n)
    }
}
fn run(
    f: &Fixture,
    sp: &QueueSpec,
    once: bool,
    answer: impl Fn(&str, u64) -> Result<BaseState, ToolError> + 'static,
) -> (Result<QueueEnd, Refusal>, Vec<String>) {
    let fetch = FakeFetch {
        f,
        answer: Box::new(answer),
    };
    let clock = Time(f.shared.clone());
    let mut lines = vec![];
    let result = queue_loop(
        sp,
        once,
        &QueuePorts::new(f, &Facts(f), &Held(f), f, f, &clock, &clock).with_base_fetch(&fetch),
        &mut |line| lines.push(line.to_owned()),
    );
    (result, lines)
}
fn stale(p: &str, n: u32) -> String {
    format!(
        "{me} queue: project {p} waits for its base: main is {n} {} behind the last fetched origin/main; nothing fresh starts in {p} until git -C /w/{p} pull --ff-only",
        if n == 1 { "commit" } else { "commits" },
        me = me!()
    )
}
fn unread(p: &str, error: &str) -> String {
    format!(
        "{me} queue: project {p} waits for its base: {error}; nothing fresh starts in {p} until it can be read",
        me = me!()
    )
}
fn unfetched(p: &str, error: &str) -> String {
    format!(
        "{me} queue: project {p} waits for its base: origin/main was never fetched, and {error}; nothing fresh starts in {p} until a fetch works",
        me = me!()
    )
}
fn notice(projects: &[&str]) -> String {
    format!(
        "{me} queue: cannot fetch origin main; the last fetched origin/main decides, and main is not behind it: {}",
        projects
            .iter()
            .map(|p| format!("{p}: {XT}"))
            .collect::<Vec<_>>()
            .join("; "),
        me = me!()
    )
}
const XT: &str = "git fetch failed: exit 128: fatal: x";
fn x() -> Result<BaseState, ToolError> {
    Err(fail("git fetch", "exit 128: fatal: x"))
}
fn base(read: QueueFactsRead, p: &str, state: Result<BaseState, String>) -> QueueFactsRead {
    // Match gather's facts rule, rather than making bases alone gate the planner.
    let facts = read
        .facts()
        .iter()
        .map(|f| {
            if f.project() == p && (matches!(state, Ok(BaseState::Behind(_))) || state.is_err()) {
                f.clone().with_stale_base()
            } else {
                f.clone()
            }
        })
        .collect();
    let mut next = QueueFactsRead::new(facts);
    for (name, b) in read.bases() {
        next = next.with_base(name, b.clone());
    }
    for (name, problem) in read.problems() {
        next = next.with_problem(name, problem);
    }
    next.with_base(p, state)
}
fn resume() -> ItemFacts {
    let key = AttemptKey::new("902", Phase::Green, 1);
    d("902", "b")
        .with_worktree()
        .with_recorded_areas(Areas::named(&["b"]))
        .with_rows(&[
            JournalRow::Start(AttemptStart::new(
                key.clone(),
                &Role {
                    agent: "claude".into(),
                    model: None,
                    effort: None,
                },
                t(),
                "none",
            )),
            JournalRow::End(AttemptEnd::new(key, t(), AttemptResult::Interrupted)),
        ])
}
fn two_read(state: Result<BaseState, String>) -> QueueFactsRead {
    base(
        base(
            QueueFactsRead::new(vec![
                pf("p1", vec![d("901", "a"), resume()]),
                pf("p2", vec![d("951", "x")]),
            ]),
            "p1",
            state,
        ),
        "p2",
        Ok(BaseState::NoOrigin),
    )
}
fn two_spec() -> QueueSpec {
    spec(
        &[now("p1", "901"), now("p1", "902"), now("p2", "951")],
        &[pj("p1"), pj("p2")],
        4,
    )
}
fn only(f: &Fixture, kind: &str) -> Vec<String> {
    f.logs()
        .into_iter()
        .filter(|l| l.starts_with(&format!("{kind}@")))
        .collect()
}
#[test] // 1
fn names_details_and_ordered_base_facts() {
    assert_eq!(BASE_BRANCH, "main");
    for (state, name, detail) in [
        (BaseState::NoOrigin, "not_checked", Some("no origin remote")),
        (
            BaseState::NotFetched,
            "not_checked",
            Some("origin/main was never fetched"),
        ),
        (BaseState::Current, "current", None),
        (BaseState::Behind(3), "behind", None),
    ] {
        assert_eq!(state.name(), name);
        assert_eq!(state.detail(), detail);
    }
    let read = QueueFactsRead::new(vec![])
        .with_base("p1", Ok(BaseState::Behind(2)))
        .with_base("p2", Err("x".into()));
    assert_eq!(
        read.bases(),
        &[
            ("p1".into(), Ok(BaseState::Behind(2))),
            ("p2".into(), Err("x".into()))
        ]
    );
    assert!(!read.unread());
    assert!(read.facts().is_empty());
}
#[test] // 2
fn fetch_holds_fresh_but_resumes_and_no_origin_projects_run() {
    let sp = two_spec();
    let mut f = Fixture::new(&sp);
    f.facts = Box::new(|n| {
        two_read(Ok(if n == 0 {
            BaseState::Current
        } else {
            BaseState::Behind(2)
        }))
    });
    f.ends(&[("901", 5000, 0), ("902", 1000, 0), ("951", 2000, 0)]);
    let (r, lines) = run(&f, &sp, false, |p, _| {
        assert_eq!(p, "p1");
        Ok(BaseState::Behind(2))
    });
    assert_eq!(r, Ok(QueueEnd::Idle));
    assert_eq!(
        lines,
        [
            stale("p1", 2),
            start("p1", "902", "resume", 101),
            start("p2", "951", "fresh", 102),
            end("p1", "902", "exit 0", 101),
            end("p2", "951", "exit 0", 102),
            IDLE.into()
        ]
    );
    assert_eq!(only(&f, "fetch"), ["fetch@0 p1 main"]);
    assert_eq!(only(&f, "spawn"), ["spawn@0 p1 902", "spawn@0 p2 951"]);
}
#[test] // 3
fn fetch_once_per_project_per_plan_and_only_for_fresh_starts() {
    for once in [false, true] {
        let sp = s3();
        let mut f = Fixture::new(&sp);
        f.facts = Box::new(|_| fs3().with_base("p1", Ok(BaseState::Current)));
        f.ends(if once {
            &[("901", 10000, 0), ("902", 20000, 0), ("903", 5000, 0)]
        } else {
            &[("901", 40000, 0), ("902", 50000, 0), ("903", 55000, 0)]
        });
        let (r, lines) = run(&f, &sp, once, |p, _| {
            assert_eq!(p, "p1");
            Ok(BaseState::Current)
        });
        let mut want = vec![
            start("p1", "901", "fresh", 101),
            start("p1", "902", "fresh", 102),
            end("p1", "901", "exit 0", 101),
        ];
        if !once {
            want.push(start("p1", "903", "fresh", 103));
        }
        want.push(end("p1", "902", "exit 0", 102));
        if !once {
            want.push(end("p1", "903", "exit 0", 103));
        }
        want.push(if once { ONCE.into() } else { IDLE.into() });
        assert_eq!(r, Ok(if once { QueueEnd::Once } else { QueueEnd::Idle }));
        assert_eq!(lines, want);
        assert_eq!(
            f.times("fetch"),
            if once { vec![0] } else { vec![0, 40000] }
        );
        if !once {
            assert_eq!(f.times("gather"), [0, 30000, 40000, 50000, 55000]);
        }
    }
    let sp = spec(&[now("p1", "902")], &[pj("p1")], 2);
    let mut f = Fixture::new(&sp);
    f.facts = Box::new(|_| {
        QueueFactsRead::new(vec![pf("p1", vec![resume()])]).with_base("p1", Ok(BaseState::Current))
    });
    f.ends(&[("902", 1000, 0)]);
    assert_eq!(
        run(&f, &sp, true, |_, _| panic!("resume must not fetch")),
        (
            Ok(QueueEnd::Once),
            vec![
                start("p1", "902", "resume", 101),
                end("p1", "902", "exit 0", 101),
                ONCE.into()
            ]
        )
    );
    let sp = spec(&[now("p1", "901")], &[pj("p1"), pj("p3")], 2);
    let mut f = Fixture::new(&sp);
    f.facts = Box::new(|_| {
        QueueFactsRead::new(vec![pf("p1", vec![d("901", "a")])])
            .with_base("p1", Ok(BaseState::Current))
            .with_problem("p3", "x")
    });
    f.ends(&[("901", 5000, 0)]);
    assert_eq!(
        run(&f, &sp, true, |_, _| panic!(
            "unread project holds fresh starts"
        )),
        (
            Ok(QueueEnd::Once),
            vec![
                concat!(
                    me!(),
                    " queue: project p3 cannot be read: x; nothing fresh starts while it cannot"
                )
                .into(),
                ONCE.into()
            ]
        )
    );
}
#[test] // 4 ordinary fallback + aggregate boundary
fn failed_fetch_uses_current_ref_and_prints_one_notice_per_plan() {
    let sp = s3();
    let mut f = Fixture::new(&sp);
    f.facts = Box::new(|_| fs3().with_base("p1", Ok(BaseState::Current)));
    f.ends(&[("901", 40000, 0), ("902", 50000, 0), ("903", 55000, 0)]);
    let (r, lines) = run(&f, &sp, false, |_, _| x());
    assert_eq!(r, Ok(QueueEnd::Idle));
    assert_eq!(
        lines,
        [
            notice(&["p1"]),
            start("p1", "901", "fresh", 101),
            start("p1", "902", "fresh", 102),
            end("p1", "901", "exit 0", 101),
            notice(&["p1"]),
            start("p1", "903", "fresh", 103),
            end("p1", "902", "exit 0", 102),
            end("p1", "903", "exit 0", 103),
            IDLE.into()
        ]
    );
    assert_eq!(f.times("fetch"), [0, 40000]);
    let sp = spec(
        &[now("p1", "901"), now("p2", "951")],
        &[pj("p1"), pj("p2")],
        2,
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
    f.ends(&[("901", 1000, 0), ("951", 1000, 0)]);
    assert_eq!(
        run(&f, &sp, true, |_, _| x()),
        (
            Ok(QueueEnd::Once),
            vec![
                notice(&["p1", "p2"]),
                start("p1", "901", "fresh", 101),
                start("p2", "951", "fresh", 102),
                end("p1", "901", "exit 0", 101),
                end("p2", "951", "exit 0", 102),
                ONCE.into()
            ]
        )
    );
    assert_eq!(only(&f, "fetch"), ["fetch@0 p1 main", "fetch@0 p2 main"]);
}
#[test] // 4 fail-closed boundary
fn failed_first_fetch_and_successful_fetch_with_failed_read_hold_fresh() {
    let sp = spec(
        &[now("p1", "901"), now("p2", "951")],
        &[pj("p1"), pj("p2")],
        2,
    );
    let mut f = Fixture::new(&sp);
    f.facts = Box::new(|_| {
        QueueFactsRead::new(vec![
            pf("p1", vec![d("901", "a")]),
            pf("p2", vec![d("951", "x")]),
        ])
        .with_base("p1", Ok(BaseState::NotFetched))
        .with_base("p2", Ok(BaseState::NoOrigin))
    });
    f.ends(&[("901", 5000, 0), ("951", 1000, 0)]);
    assert_eq!(
        run(&f, &sp, false, |p, _| {
            assert_eq!(p, "p1");
            x()
        }),
        (
            Ok(QueueEnd::Idle),
            vec![
                unfetched("p1", XT),
                start("p2", "951", "fresh", 101),
                end("p2", "951", "exit 0", 101),
                IDLE.into()
            ]
        )
    );
    assert_eq!(only(&f, "fetch"), ["fetch@0 p1 main", "fetch@1000 p1 main"]);
    assert_eq!(only(&f, "spawn"), ["spawn@0 p2 951"]);
    let sp = spec(&[now("p1", "901")], &[pj("p1")], 2);
    let mut f = Fixture::new(&sp);
    f.facts = Box::new(|_| {
        QueueFactsRead::new(vec![pf("p1", vec![d("901", "a")])])
            .with_base("p1", Ok(BaseState::NotFetched))
    });
    f.ends(&[("901", 5000, 0)]);
    assert_eq!(
        run(&f, &sp, true, |_, _| Err(fail(
            "git rev-parse",
            "no local branch main"
        ))),
        (
            Ok(QueueEnd::Once),
            vec![
                unread("p1", "git rev-parse failed: no local branch main"),
                ONCE.into()
            ]
        )
    );
    assert!(only(&f, "spawn").is_empty());
}
#[test] // 5
fn replan_fetches_newly_eligible_project_and_never_fetches_a_project_twice() {
    for limit in [1, 4] {
        let sp = spec(
            &[now("p1", "901"), now("p2", "951")],
            &[pj("p1"), pj("p2")],
            limit,
        );
        let mut f = Fixture::new(&sp);
        f.facts = Box::new(move |n| {
            let read = QueueFactsRead::new(vec![
                pf("p1", vec![d("901", "a")]),
                pf("p2", vec![d("951", "x")]),
            ]);
            base(
                base(
                    read,
                    "p1",
                    Ok(if limit == 1 && n > 0 {
                        BaseState::Behind(1)
                    } else {
                        BaseState::Current
                    }),
                ),
                "p2",
                Ok(BaseState::Current),
            )
        });
        f.ends(if limit == 1 {
            &[("901", 5000, 0), ("951", 1000, 0)]
        } else {
            &[("901", 1000, 0), ("951", 5000, 0)]
        });
        let (r, lines) = run(&f, &sp, limit == 4, move |p, _| {
            Ok(if (limit == 1 && p == "p1") || (limit == 4 && p == "p2") {
                BaseState::Behind(1)
            } else {
                BaseState::Current
            })
        });
        let (held, started, id) = if limit == 1 {
            ("p1", "p2", "951")
        } else {
            ("p2", "p1", "901")
        };
        assert_eq!(
            r,
            Ok(if limit == 1 {
                QueueEnd::Idle
            } else {
                QueueEnd::Once
            })
        );
        assert_eq!(
            lines,
            [
                stale(held, 1),
                start(started, id, "fresh", 101),
                end(started, id, "exit 0", 101),
                if limit == 1 { IDLE.into() } else { ONCE.into() }
            ]
        );
        assert_eq!(only(&f, "fetch"), ["fetch@0 p1 main", "fetch@0 p2 main"]);
        assert_eq!(only(&f, "spawn"), [format!("spawn@0 {started} {id}")]);
        if limit == 1 {
            assert_eq!(f.times("gather"), [0, 1000]);
        }
    }
}
#[test] // 6
fn gathered_wait_text_deduplicates_changes_and_is_forgotten_when_current() {
    let sp = spec(
        &[now("p2", "951"), now("p1", "901"), now("p1", "903")],
        &[pj("p1"), pj("p2")],
        2,
    );
    let mut f = Fixture::new(&sp);
    f.facts = Box::new(|n| {
        let state = match n {
            0..60000 => Ok(BaseState::Behind(3)),
            60000..90000 => Err("git rev-parse failed: no local branch main".into()),
            90000..96000 => Ok(BaseState::Current),
            _ => Ok(BaseState::Behind(3)),
        };
        base(
            base(
                QueueFactsRead::new(vec![
                    pf("p1", vec![d("901", "a"), d("903", "c")]),
                    pf("p2", vec![d("951", "x")]),
                ]),
                "p1",
                state,
            ),
            "p2",
            Ok(BaseState::NoOrigin),
        )
    });
    f.ends(&[("901", 96000, 0), ("903", 5000, 0), ("951", 100000, 0)]);
    let (r, lines) = run(&f, &sp, false, |p, _| {
        assert_eq!(p, "p1");
        Ok(BaseState::Current)
    });
    assert_eq!(r, Ok(QueueEnd::Idle));
    assert_eq!(
        lines,
        [
            stale("p1", 3),
            start("p2", "951", "fresh", 101),
            unread("p1", "git rev-parse failed: no local branch main"),
            start("p1", "901", "fresh", 102),
            end("p1", "901", "exit 0", 102),
            stale("p1", 3),
            end("p2", "951", "exit 0", 101),
            IDLE.into()
        ]
    );
    assert_eq!(f.times("fetch"), [90000]);
}
#[test] // 7 control
fn no_fetch_port_preserves_item_030_with_and_without_stale_facts() {
    for behind in [true, false] {
        let sp = two_spec();
        let mut f = Fixture::new(&sp);
        f.facts = Box::new(move |_| {
            two_read(Ok(if behind {
                BaseState::Behind(2)
            } else {
                BaseState::Current
            }))
        });
        f.ends(&[("901", 3000, 0), ("902", 1000, 0), ("951", 2000, 0)]);
        let (r, lines) = f.run(&sp, false);
        let mut want = if behind {
            vec![
                start("p1", "902", "resume", 101),
                start("p2", "951", "fresh", 102),
                end("p1", "902", "exit 0", 101),
                end("p2", "951", "exit 0", 102),
            ]
        } else {
            vec![
                start("p1", "901", "fresh", 101),
                start("p1", "902", "resume", 102),
                start("p2", "951", "fresh", 103),
                end("p1", "902", "exit 0", 102),
                end("p2", "951", "exit 0", 103),
                end("p1", "901", "exit 0", 101),
            ]
        };
        want.push(IDLE.into());
        assert_eq!((r, lines), (Ok(QueueEnd::Idle), want));
        assert!(only(&f, "fetch").is_empty());
    }
}

#[test]
fn a_timed_out_fetch_of_a_fetched_base_prints_the_notice() {
    let sp = s3();
    let mut f = Fixture::new(&sp);
    f.facts = Box::new(|_| fs3().with_base("p1", Ok(BaseState::Current)));
    f.ends(&[("901", 40000, 0), ("902", 50000, 0), ("903", 55000, 0)]);
    let (r, lines) = run(&f, &sp, false, |_, _| {
        Err(ToolError::TimedOut {
            what: "git fetch".into(),
            detail: "exit 128: fatal: x".into(),
        })
    });
    assert_eq!(r, Ok(QueueEnd::Idle));
    assert_eq!(
        lines,
        [
            notice(&["p1"]),
            start("p1", "901", "fresh", 101),
            start("p1", "902", "fresh", 102),
            end("p1", "901", "exit 0", 101),
            notice(&["p1"]),
            start("p1", "903", "fresh", 103),
            end("p1", "902", "exit 0", 102),
            end("p1", "903", "exit 0", 103),
            IDLE.into()
        ]
    );
    assert_eq!(f.times("fetch"), [0, 40000]);
}
