//! Item 036: wait lines through the frozen queue ports.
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
fn run_fetch_waits(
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
        &QueuePorts::new(f, &Facts(f), &Held(f), f, f, &clock, &clock)
            .with_base_fetch(&fetch)
            .with_wait_lines(),
        &mut |line| lines.push(line.to_owned()),
    );
    (result, lines)
}

impl Fixture {
    fn run_waits(&self, sp: &QueueSpec, once: bool) -> (Result<QueueEnd, Refusal>, Vec<String>) {
        let clock = Time(self.shared.clone());
        let mut lines = vec![];
        let result = queue_loop(
            sp,
            once,
            &QueuePorts::new(self, &Facts(self), &Held(self), self, self, &clock, &clock)
                .with_wait_lines(),
            &mut |line| lines.push(line.to_owned()),
        );
        (result, lines)
    }
}
fn w(p: &str, i: &str, text: &str) -> String {
    format!("{me} queue: {p} {i} {text}", me = me!())
}
fn waiting(ids: &str) -> String {
    format!(
        "{me} queue: waiting for item locks: {ids}; {me} status {F} shows their holders",
        me = me!()
    )
}
fn held(ids: &[(&str, &str)]) -> HeldResult {
    Ok(ids
        .iter()
        .map(|(p, i)| ((*p).into(), (*i).into()))
        .collect())
}
fn lock(i: &str, area: &str) -> ItemFacts {
    d(i, area)
        .with_item_lock()
        .with_recorded_areas(Areas::named(&[area]))
}

#[test] // 1: all variants, including whole project and stale base.
fn wait_reason_text_matches_status_for_readable_projects() {
    use WaitReason::*;
    for (reason, want) in [
        (NoFacts, Some("waits: no facts")),
        (
            OverallLimit {
                used: 2,
                allowed: 2,
            },
            Some("waits: overall limit, 2 of 2 in progress"),
        ),
        (UnknownProject, Some("waits: unknown project")),
        (NotInNow, Some("waits: not in Now")),
        (StartedAlready, Some("waits: started already")),
        (
            AreaHeld {
                holder: "901".into(),
                area: "a".into(),
            },
            Some("waits: shares area a with item 901"),
        ),
        (
            AreaHeld {
                holder: "950".into(),
                area: "*".into(),
            },
            Some("waits: shares the whole project with item 950"),
        ),
        (
            ProjectLimit {
                used: 3,
                allowed: 2,
            },
            Some("waits: project limit, 3 of 2 in progress"),
        ),
        (StaleBase, None),
    ] {
        assert_eq!(
            wait_reason_text(&reason),
            want.map(str::to_owned),
            "{reason:?}"
        );
    }
}
fn scenario_a() -> (QueueSpec, Fixture) {
    let sp = s3();
    let mut f = Fixture::new(&sp);
    f.facts = Box::new(|_| {
        QueueFactsRead::new(vec![pf(
            "p1",
            vec![d("901", "a"), d("902", "a"), d("903", "b")],
        )])
    });
    f.ends(&[("901", 45000, 0), ("903", 50000, 0), ("902", 55000, 0)]);
    (sp, f)
}
fn scenario_a_lines() -> Vec<String> {
    vec![
        start("p1", "901", "fresh", 101),
        start("p1", "903", "fresh", 102),
        end("p1", "901", "exit 0", 101),
        start("p1", "902", "fresh", 103),
        end("p1", "903", "exit 0", 102),
        end("p1", "902", "exit 0", 103),
        IDLE.into(),
    ]
}
#[test] // 2 control
fn no_builder_preserves_silent_area_waits() {
    let (sp, f) = scenario_a();
    assert_eq!(f.run(&sp, false), (Ok(QueueEnd::Idle), scenario_a_lines()));
    assert_eq!(f.times("gather"), [0, 30000, 45000, 50000, 55000]);
}
#[test] // 2
fn builder_prints_wait_after_starts_once_across_ticks_and_forgets_starts() {
    let (sp, f) = scenario_a();
    let mut want = scenario_a_lines();
    want.insert(2, w("p1", "902", "waits: shares area a with item 901"));
    assert_eq!(f.run_waits(&sp, false), (Ok(QueueEnd::Idle), want));
    assert_eq!(f.times("gather"), [0, 30000, 45000, 50000, 55000]);
}
#[test] // 3
fn changed_holder_prints_again_and_limit_wait_forgets_old_text() {
    let sp = spec(&[now("p1", "901")], &[pj("p1")], 1);
    let mut f = Fixture::new(&sp);
    f.held = Box::new(|n| match n {
        0..30000 => held(&[("p1", "950")]),
        30000..60000 => held(&[("p1", "951")]),
        60000..90000 => held(&[("p1", "960")]),
        90000..120000 => held(&[("p1", "950")]),
        _ => held(&[]),
    });
    f.facts = Box::new(|n| {
        let mut items = vec![d("901", "a")];
        match n {
            0..30000 => items.push(lock("950", "a")),
            30000..60000 => items.push(lock("951", "a")),
            60000..90000 => items.push(lock("960", "b")),
            90000..120000 => items.push(lock("950", "a")),
            _ => {}
        }
        QueueFactsRead::new(vec![pf("p1", items)])
    });
    f.ends(&[("901", 121000, 0)]);
    assert_eq!(
        f.run_waits(&sp, false),
        (
            Ok(QueueEnd::Idle),
            vec![
                w("p1", "901", "waits: shares area a with item 950"),
                waiting("p1/950"),
                w("p1", "901", "waits: shares area a with item 951"),
                waiting("p1/951"),
                waiting("p1/960"),
                w("p1", "901", "waits: shares area a with item 950"),
                waiting("p1/950"),
                start("p1", "901", "fresh", 101),
                end("p1", "901", "exit 0", 101),
                IDLE.into()
            ]
        )
    );
    assert_eq!(f.times("gather"), [0, 30000, 60000, 90000, 120000, 121000]);
}
#[test] // 4
fn wait_text_is_kept_per_entry_in_queue_order() {
    let sp = spec(&[now("p1", "901"), now("p1", "902")], &[pj("p1")], 2);
    let mut f = Fixture::new(&sp);
    f.held = Box::new(|n| match n {
        0..30000 => held(&[("p1", "950"), ("p1", "960")]),
        30000..60000 => held(&[("p1", "951"), ("p1", "960")]),
        _ => held(&[]),
    });
    f.facts = Box::new(|n| {
        let mut items = vec![d("901", "a"), d("902", "b")];
        if n < 60000 {
            items.push(lock(if n < 30000 { "950" } else { "951" }, "a"));
            items.push(lock("960", "b"));
        }
        QueueFactsRead::new(vec![pf("p1", items)])
    });
    f.ends(&[("901", 61000, 0), ("902", 62000, 0)]);
    assert_eq!(
        f.run_waits(&sp, false),
        (
            Ok(QueueEnd::Idle),
            vec![
                w("p1", "901", "waits: shares area a with item 950"),
                w("p1", "902", "waits: shares area b with item 960"),
                waiting("p1/950, p1/960"),
                w("p1", "901", "waits: shares area a with item 951"),
                waiting("p1/951, p1/960"),
                start("p1", "901", "fresh", 101),
                start("p1", "902", "fresh", 102),
                end("p1", "901", "exit 0", 101),
                end("p1", "902", "exit 0", 102),
                IDLE.into()
            ]
        )
    );
    assert_eq!(f.times("gather"), [0, 30000, 60000, 61000, 62000]);
}
#[test] // 5
fn leaving_now_forgets_the_wait_line_before_returning() {
    let sp = spec(&[now("p1", "901")], &[pj("p1")], 2);
    let sp2 = spec(
        &[QueueEntry::new("p1", "901", QueueList::Next)],
        &[pj("p1")],
        2,
    );
    let mut f = Fixture::new(&sp);
    let original = sp.clone();
    f.source = Box::new(move |n| {
        Ok(if (30000..60000).contains(&n) {
            sp2.clone()
        } else {
            original.clone()
        })
    });
    f.held = Box::new(|n| {
        if n < 90000 {
            held(&[("p1", "950")])
        } else {
            held(&[])
        }
    });
    f.facts = Box::new(|n| {
        let mut items = vec![d("901", "a")];
        if n < 90000 {
            items.push(lock("950", "a"));
        }
        QueueFactsRead::new(vec![pf("p1", items)])
    });
    f.ends(&[("901", 91000, 0)]);
    assert_eq!(
        f.run_waits(&sp, false),
        (
            Ok(QueueEnd::Idle),
            vec![
                w("p1", "901", "waits: shares area a with item 950"),
                waiting("p1/950"),
                w("p1", "901", "waits: shares area a with item 950"),
                start("p1", "901", "fresh", 101),
                end("p1", "901", "exit 0", 101),
                IDLE.into()
            ]
        )
    );
    assert_eq!(f.times("gather"), [0, 30000, 60000, 90000, 91000]);
}
#[test] // 6
fn once_prints_only_area_and_fact_waits_of_now_entries() {
    let sp = spec(
        &[
            now("p1", "901"),
            now("p1", "902"),
            now("p1", "903"),
            now("p2", "951"),
            now("p1", "904"),
            now("p3", "961"),
            now("p1", "906"),
            now("p5", "981"),
            now("p6", "991"),
            QueueEntry::new("p1", "905", QueueList::Next),
        ],
        &[pj("p1"), pj("p2"), pj("p3"), pj("p6")],
        2,
    );
    let mut f = Fixture::new(&sp);
    f.facts = Box::new(|_| {
        QueueFactsRead::new(vec![
            pf(
                "p1",
                vec![
                    d("901", "a"),
                    d("902", "b"),
                    d("903", "c"),
                    d("904", "a"),
                    d("905", "a"),
                    d("906", "q").with_branch(),
                ],
            ),
            pf("p2", vec![d("951", "x")]).with_stale_base(),
            pf("p3", vec![d("961", "z")]),
        ])
    });
    f.ends(&[("901", 1000, 0), ("902", 1000, 0)]);
    assert_eq!(
        f.run_waits(&sp, true),
        (
            Ok(QueueEnd::Once),
            vec![
                start("p1", "901", "fresh", 101),
                start("p1", "902", "fresh", 102),
                w("p1", "904", "waits: shares area a with item 901"),
                w("p5", "981", "waits: unknown project"),
                w("p6", "991", "waits: no facts"),
                end("p1", "901", "exit 0", 101),
                end("p1", "902", "exit 0", 102),
                ONCE.into()
            ]
        )
    );
}
#[test] // 7
fn unread_plan_emits_no_wait_and_preserves_previous_text() {
    let sp = spec(&[now("p1", "901")], &[pj("p1"), pj("p2")], 2);
    let mut f = Fixture::new(&sp);
    f.held = Box::new(|n| match n {
        0..30000 => held(&[("p1", "950")]),
        30000..60000 => held(&[("p1", "951")]),
        60000..90000 => held(&[("p1", "950")]),
        _ => held(&[]),
    });
    f.facts = Box::new(|n| {
        let mut items = vec![d("901", "a")];
        if n < 90000 {
            items.push(lock(
                if (30000..60000).contains(&n) {
                    "951"
                } else {
                    "950"
                },
                "a",
            ));
        }
        let read = QueueFactsRead::new(vec![pf("p1", items)]);
        if (30000..60000).contains(&n) {
            read.with_problem("p2", "x")
        } else {
            read
        }
    });
    f.ends(&[("901", 91000, 0)]);
    assert_eq!(
        f.run_waits(&sp, false),
        (
            Ok(QueueEnd::Idle),
            vec![
                w("p1", "901", "waits: shares area a with item 950"),
                waiting("p1/950"),
                concat!(
                    me!(),
                    " queue: project p2 cannot be read: x; nothing fresh starts while it cannot"
                )
                .into(),
                start("p1", "901", "fresh", 101),
                end("p1", "901", "exit 0", 101),
                IDLE.into()
            ]
        )
    );
    assert_eq!(f.times("gather"), [0, 30000, 60000, 90000, 91000]);
}
#[test] // 8 control
fn failed_spawn_stops_before_wait_lines_and_drains_children() {
    let (sp, mut f) = scenario_a();
    f.spawn_errors.insert("903".into(), fail("child", "x"));
    f.ends(&[("901", 1000, 0)]);
    let (r, lines) = f.run_waits(&sp, false);
    assert_eq!(
        lines,
        [
            start("p1", "901", "fresh", 101),
            concat!(
                me!(),
                " queue: p1 903 cannot start: child failed: x; this ",
                me!(),
                " queue starts nothing more"
            )
            .into(),
            end("p1", "901", "exit 0", 101)
        ]
    );
    assert_eq!(
        r.unwrap_err().text(),
        format!(
            "{me} refused: {me} queue stopped starting items: it could not start p1 903\nWhy: child failed: x\n{NEXT}",
            me = me!()
        )
    );
}
#[test] // 9
fn fetch_replans_waits_before_emitting_lines_after_base_notice_and_starts() {
    let sp = spec(
        &[
            now("p1", "901"),
            now("p1", "902"),
            now("p1", "903"),
            now("p2", "951"),
            now("p2", "952"),
        ],
        &[pj("p1"), pj("p2")],
        4,
    );
    let mut f = Fixture::new(&sp);
    f.facts = Box::new(|_| {
        QueueFactsRead::new(vec![
            pf("p1", vec![d("901", "a"), resume(), d("903", "a")]),
            pf("p2", vec![d("951", "x"), d("952", "x")]),
        ])
        .with_base("p2", Ok(BaseState::NoOrigin))
    });
    f.ends(&[("902", 1000, 0), ("951", 1000, 0)]);
    assert_eq!(
        run_fetch_waits(&f, &sp, true, |_, _| Ok(BaseState::Behind(2))),
        (
            Ok(QueueEnd::Once),
            vec![
                stale("p1", 2),
                start("p1", "902", "resume", 101),
                start("p2", "951", "fresh", 102),
                w("p2", "952", "waits: shares area x with item 951"),
                end("p1", "902", "exit 0", 101),
                end("p2", "951", "exit 0", 102),
                ONCE.into()
            ]
        )
    );
    assert_eq!(only(&f, "fetch"), ["fetch@0 p1 main"]);
}
