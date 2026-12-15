//! Item 030: the loop is driven only through its frozen ports.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_core::*;
use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::ffi::OsString;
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
#[test] // 1
fn pure_request_exit_facts_and_session_refusal_contract() {
    for flags in [vec!["--pack".into(), "--ci-cap=3".into()], vec![]] {
        let r = ChildRequest::new(
            "p1",
            "901",
            Path::new("/w/p1"),
            Path::new(F),
            &flags,
            &log("p1", "901"),
        );
        let mut want: Vec<OsString> = ["run", "/w/p1", "901", "--worktree", "--queue=/q/q.toml"]
            .into_iter()
            .map(Into::into)
            .collect();
        want.extend(flags.iter().map(Into::into));
        assert_eq!(r.args(), want);
        assert_eq!((r.project(), r.item()), ("p1", "901"));
        assert_eq!(r.path(), Path::new("/w/p1"));
        assert_eq!(r.file(), Path::new(F));
        assert_eq!(r.log(), log("p1", "901"));
        assert_eq!(r.flags(), flags);
    }
    // Paths are OsStrings, including bytes that cannot be UTF-8.
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        let path = PathBuf::from(OsString::from_vec(b"/w/\xff".to_vec()));
        let file = PathBuf::from(OsString::from_vec(b"/q/\xfe".to_vec()));
        let r = ChildRequest::new("p1", "901", &path, &file, &[], &log("p1", "901"));
        let mut q = OsString::from("--queue=");
        q.push(&file);
        assert_eq!(
            r.args(),
            vec![
                "run".into(),
                path.into_os_string(),
                "901".into(),
                "--worktree".into(),
                q
            ]
        );
    }
    for (exit, want) in [
        (ChildExit::Code(0), "exit 0"),
        (ChildExit::Code(1), "exit 1"),
        (ChildExit::Signal(9), "signal 9"),
    ] {
        assert_eq!(exit.to_string(), want);
    }
    assert_eq!(
        (QueueEnd::Idle.exit_code(), QueueEnd::Once.exit_code()),
        (0, 0)
    );
    let f = QueueFactsRead::new(vec![pf("p1", vec![])])
        .with_problem("p2", "x")
        .with_problem("p3", "y");
    assert_eq!(f.facts(), [pf("p1", vec![])]);
    assert_eq!(
        f.problems(),
        [("p2".into(), "x".into()), ("p3".into(), "y".into())]
    );
    assert!(f.unread());
    assert!(!QueueFactsRead::new(vec![]).unread());
    assert_eq!(
        queue_session_refusal("SHIPMASTER_SESSION").text(),
        concat!(
            me!(),
            " refused: ",
            me!(),
            " queue does not run inside an agent session that ",
            me!(),
            " started\nWhy: SHIPMASTER_SESSION or ORQ_SESSION is set, and ",
            me!(),
            " sets both in every agent session it starts; a session must not start the queue or change what it runs\nNext: run ",
            me!(),
            " queue from your own shell, outside every agent session; if this shell is not one, run unset SHIPMASTER_SESSION ORQ_SESSION, then run ",
            me!(),
            " queue again"
        )
    );
    assert_eq!(QUEUE_TICK, Duration::from_secs(30));
    assert_eq!(QUEUE_POLL, Duration::from_millis(250));
    assert_eq!(QUEUE_LOCK_POLL, Duration::from_millis(50));
    assert_eq!(QUEUE_LOCK_TRIES, 20);
}
#[test] // 2
fn nothing_in_now_plans_once_and_releases_the_lock() {
    let sp = spec(
        &[
            QueueEntry::new("p1", "901", QueueList::Next),
            QueueEntry::new("p2", "951", QueueList::Later),
        ],
        &[pj("p1"), pj("p2")],
        2,
    );
    for once in [false, true] {
        let f = Fixture::new(&sp);
        let (r, lines) = f.run(&sp, once);
        assert_eq!(r, Ok(if once { QueueEnd::Once } else { QueueEnd::Idle }));
        assert_eq!(lines, [if once { ONCE } else { IDLE }]);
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
}
fn held(pid: Option<u32>) -> Result<QueueLockTake, ToolError> {
    Ok(QueueLockTake::Held {
        path: PathBuf::from(format!("{D}/queue.lock")),
        pid,
        since: pid.map(|_| t()),
    })
}
#[test] // 3
fn queue_lock_retries_stable_changed_unknown_and_failed_holders_before_any_read() {
    let sp = s3();
    for (pids, pid) in [
        (vec![Some(4242), Some(4242)], Some(4242)),
        (vec![Some(4242), Some(4343), Some(4343)], Some(4343)),
        (vec![None; 20], None),
    ] {
        let f = Fixture::new(&sp);
        *f.takes.borrow_mut() = pids.iter().copied().map(held).collect();
        let (r, lines) = f.run(&sp, false);
        assert!(lines.is_empty());
        let want = if let Some(p) = pid {
            format!(
                "{me} refused: another {me} queue runs on {F} (pid {p}, since {})\nWhy: one {me} queue per queue file; it holds {D}/queue.lock\nNext: wait for it to end, or, if pid {p} is still that {me} queue (ps -p {p}), stop it with kill -INT {p} (its children keep running), then run {me} queue again",
                t(),
                me = me!()
            )
        } else {
            format!(
                "{me} refused: another {me} queue runs on {F}\nWhy: one {me} queue per queue file; it holds {D}/queue.lock, whose holder is not written yet or is not a line {me} wrote\nNext: wait for it to end, then run {me} queue again",
                me = me!()
            )
        };
        assert_eq!(r.unwrap_err().text(), want);
        assert_eq!(
            f.logs().iter().filter(|l| l.starts_with("take ")).count(),
            pids.len()
        );
        assert_eq!(
            f.logs().iter().filter(|l| *l == "sleep 50").count(),
            pids.len() - 1
        );
        assert!(
            f.logs()
                .iter()
                .all(|l| l.starts_with("take ") || l == "sleep 50")
        );
    }
    let f = Fixture::new(&sp);
    f.takes.borrow_mut().push_back(Err(fail(
        "queue lock",
        "cannot create /q/q.toml.orq: denied",
    )));
    let (r, lines) = f.run(&sp, false);
    assert!(lines.is_empty());
    assert_eq!(
        r.unwrap_err().text(),
        format!(
            "{me} refused: the queue lock of {F} cannot be taken\nWhy: queue lock failed: cannot create {D}: denied\nNext: fix what the Why line says ({me} keeps its queue lock and its logs in {D}), then run {me} queue again",
            me = me!()
        )
    );
    assert_eq!(f.logs(), [format!("take {}", t())]);
    let empty = spec(&[], &[pj("p1")], 2);
    let f = Fixture::new(&empty);
    f.takes.borrow_mut().push_back(held(None));
    assert_eq!(
        f.run(&empty, false),
        (Ok(QueueEnd::Idle), vec![IDLE.into()])
    );
    assert!(f.logs().contains(&"held@50".into()));
}
#[test] // 4
fn project_limit_counts_gathered_child_once_and_replans_on_each_end() {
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
#[test] // 5
fn overall_limit_holds_across_projects_on_ticks_and_child_ends() {
    let sp = spec(
        &[
            now("p1", "901"),
            now("p2", "951"),
            now("p1", "902"),
            now("p2", "952"),
        ],
        &[pj("p1"), pj("p2")],
        2,
    );
    let mut f = Fixture::new(&sp);
    f.facts = Box::new(|_| {
        QueueFactsRead::new(vec![
            pf("p1", vec![d("901", "a"), d("902", "b")]),
            pf("p2", vec![d("951", "x"), d("952", "y")]),
        ])
    });
    f.ends(&[
        ("901", 40000, 0),
        ("951", 41000, 0),
        ("902", 50000, 0),
        ("952", 50000, 0),
    ]);
    let (r, lines) = f.run(&sp, false);
    assert_eq!(r, Ok(QueueEnd::Idle));
    assert_eq!(
        lines,
        [
            start("p1", "901", "fresh", 101),
            start("p2", "951", "fresh", 102),
            end("p1", "901", "exit 0", 101),
            start("p1", "902", "fresh", 103),
            end("p2", "951", "exit 0", 102),
            start("p2", "952", "fresh", 104),
            end("p1", "902", "exit 0", 103),
            end("p2", "952", "exit 0", 104),
            IDLE.into()
        ]
    );
    assert_eq!(f.times("gather"), [0, 30000, 40000, 41000, 50000]);
}
#[test] // 6
fn starts_count_before_worktrees_exist_and_no_item_restarts_after_exit() {
    let sp = s3();
    let mut f = Fixture::new(&sp);
    f.ends(&[("901", 100000, 0), ("902", 140000, 0), ("903", 150000, 0)]);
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
            end("p1", "903", "exit 0", 103),
            IDLE.into()
        ]
    );
    assert_eq!(f.times("spawn"), [0, 0, 100000]);
    assert_eq!(
        f.times("gather"),
        [0, 30000, 60000, 90000, 100000, 130000, 140000, 150000]
    );
    assert_eq!(f.logs().iter().filter(|l| *l == "sleep 250").count(), 600);
}
#[test] // 7
fn failed_spawn_and_watch_stop_later_starts_but_drain_other_children() {
    let sp = spec(
        s3().entries(),
        &[QueueProject::new("p1", 3).with_path(Path::new("/w/p1"))],
        3,
    );
    let mut f = Fixture::new(&sp);
    f.spawn_errors
        .insert("902".into(), fail("child", "cannot start /bin/orq: denied"));
    f.ends(&[("901", 5000, 1)]);
    let (r, lines) = f.run(&sp, false);
    assert_eq!(
        r.unwrap_err().text(),
        format!(
            "{me} refused: {me} queue stopped starting items: it could not start p1 902\nWhy: child failed: cannot start /bin/orq: denied\n{NEXT}",
            me = me!()
        )
    );
    assert_eq!(
        lines,
        [
            start("p1", "901", "fresh", 101),
            concat!(
                me!(),
                " queue: p1 902 cannot start: child failed: cannot start /bin/orq: denied; this ",
                me!(),
                " queue starts nothing more"
            )
            .into(),
            end("p1", "901", "exit 1", 101)
        ]
    );
    assert_eq!(f.times("spawn"), [0, 0]);
    assert_eq!(f.times("gather"), [0]);
    assert!(f.times("read").is_empty());
    assert_eq!(f.logs().last().unwrap(), "release");
    let sp = s3();
    let mut f = Fixture::new(&sp);
    f.ends(&[("901", 5000, 1), ("903", 9000, 0)]);
    f.ends.insert(
        "902".into(),
        (8000, Err(fail("child", "cannot wait for pid 102: x"))),
    );
    let (r, lines) = f.run(&sp, false);
    assert_eq!(
        r.unwrap_err().text(),
        format!(
            "{me} refused: {me} queue stopped starting items: it cannot watch p1 902 (pid 102)\nWhy: child failed: cannot wait for pid 102: x\n{NEXT}",
            me = me!()
        )
    );
    assert_eq!(lines,[start("p1","901","fresh",101),start("p1","902","fresh",102),end("p1","901","exit 1",101),start("p1","903","fresh",103),concat!(me!(), " queue: p1 902 cannot be watched: child failed: cannot wait for pid 102: x; pid 102 may still run; this ", me!(), " queue starts nothing more").into(),end("p1","903","exit 0",103)]);
    assert_eq!(f.times("gather"), [0, 5000]);
    assert_eq!(f.requests.borrow().len(), 3);
}
#[test] // 8
fn idle_waits_for_a_working_lock_listing_and_passes_held_ids_to_gather() {
    let sp = spec(&[now("p1", "901")], &[pj("p1")], 2);
    let mut f = Fixture::new(&sp);
    f.held = Box::new(|n| {
        if n < 30000 {
            Err(fail("item lock", "cannot list /q/q.toml.orq/items: denied"))
        } else if n < 60000 {
            Ok(vec![("p1".into(), "950".into())])
        } else {
            Ok(vec![])
        }
    });
    f.facts = Box::new(|n| {
        QueueFactsRead::new(vec![pf(
            "p1",
            if n < 60000 {
                vec![
                    d("901", "a"),
                    d("950", "a")
                        .with_item_lock()
                        .with_recorded_areas(Areas::named(&["a"])),
                ]
            } else {
                vec![d("901", "a")]
            },
        )])
    });
    f.ends(&[("901", 61000, 0)]);
    let (r, lines) = f.run(&sp, false);
    assert_eq!(r, Ok(QueueEnd::Idle));
    assert_eq!(lines,[concat!(me!(), " queue: item locks cannot be listed: item lock failed: cannot list /q/q.toml.orq/items: denied; nothing fresh starts and this ", me!(), " queue does not end while they cannot").into(),concat!(me!(), " queue: waiting for item locks: p1/950; ", me!(), " status /q/q.toml shows their holders").into(),start("p1","901","fresh",101),end("p1","901","exit 0",101),IDLE.into()]);
    assert_eq!(
        f.logs()
            .into_iter()
            .filter(|l| l.starts_with("gather@"))
            .collect::<Vec<_>>(),
        [
            "gather@0 -",
            "gather@30000 p1/950",
            "gather@60000 -",
            "gather@61000 -"
        ]
    );
    assert_eq!(f.times("read"), [30000, 60000, 61000]);
    assert_eq!(f.times("spawn"), [60000]);
}
#[test] // 9
fn once_waits_for_initial_children_without_rereading_and_reports_start_failure() {
    let sp = s3();
    let mut f = Fixture::new(&sp);
    f.ends(&[("901", 10000, 0), ("902", 20000, 1)]);
    let (r, lines) = f.run(&sp, true);
    assert_eq!(r, Ok(QueueEnd::Once));
    assert_eq!(
        lines,
        [
            start("p1", "901", "fresh", 101),
            start("p1", "902", "fresh", 102),
            end("p1", "901", "exit 0", 101),
            end("p1", "902", "exit 1", 102),
            ONCE.into()
        ]
    );
    assert_eq!(f.times("held"), [0]);
    assert_eq!(f.times("gather"), [0]);
    assert_eq!(f.times("spawn"), [0, 0]);
    assert!(f.times("read").is_empty());
    assert_eq!(f.logs().iter().filter(|l| *l == "sleep 250").count(), 80);
    let mut f = Fixture::new(&sp);
    f.spawn_errors.insert("901".into(), fail("child", "boom"));
    let (r, lines) = f.run(&sp, true);
    assert_eq!(
        r.unwrap_err().text(),
        format!(
            "{me} refused: {me} queue stopped starting items: it could not start p1 901\nWhy: child failed: boom\n{NEXT}",
            me = me!()
        )
    );
    assert_eq!(
        lines,
        [concat!(
            me!(),
            " queue: p1 901 cannot start: child failed: boom; this ",
            me!(),
            " queue starts nothing more"
        )]
    );
    assert_eq!(f.times("spawn"), [0]);
    assert!(!f.logs().iter().any(|l| l.starts_with("sleep ")));
}
#[test] // 10
fn invalid_files_are_deduplicated_by_bytes_and_path_changes_cannot_move_the_lock() {
    let sp = s3();
    let mut f = Fixture::new(&sp);
    f.ends(&[("901", 400000, 0), ("902", 400000, 0), ("903", 420000, 0)]);
    let r1 = Refusal::new(me!(), "queue file /q/q.toml is not valid", "r1", "n");
    let r2 = Refusal::new(me!(), "queue file /q/q.toml is not valid", "r2", "n");
    let r3 = Refusal::new(me!(), "queue file /q/q.toml cannot be read", "r3", "n");
    let (a, b, c) = (r1.clone(), r2.clone(), r3.clone());
    f.source = Box::new(move |n| match n {
        30000..=300000 | 360000 => Err(QueueRefused::new(a.clone(), Some(b"x"))),
        330000 => Err(QueueRefused::new(b.clone(), Some(b"y"))),
        420000 | 450000 => Err(QueueRefused::new(c.clone(), None)),
        _ => Ok(s3()),
    });
    let (r, lines) = f.run(&sp, false);
    assert_eq!(r, Ok(QueueEnd::Idle));
    let mut want = vec![
        start("p1", "901", "fresh", 101),
        start("p1", "902", "fresh", 102),
        bad(2),
    ];
    want.extend(r1.text().lines().map(str::to_owned));
    want.push(bad(2));
    want.extend(r2.text().lines().map(str::to_owned));
    want.extend([
        end("p1", "901", "exit 0", 101),
        end("p1", "902", "exit 0", 102),
        start("p1", "903", "fresh", 103),
        end("p1", "903", "exit 0", 103),
        bad(0),
    ]);
    want.extend(r3.text().lines().map(str::to_owned));
    want.push(IDLE.into());
    assert_eq!(lines, want);
    let mut reads: Vec<_> = (1..=13).map(|n| n * 30000).collect();
    reads.extend([400000, 420000, 450000, 480000]);
    assert_eq!(f.times("read"), reads);
    assert_eq!(f.times("gather"), [0, 390000, 400000, 480000]);
    assert_eq!(f.times("spawn"), [0, 0, 400000]);
    let sp = spec(&[now("p1", "901")], &[pj("p1")], 2);
    let mut f = Fixture::new(&sp);
    let orig = sp.clone();
    f.facts = Box::new(|_| QueueFactsRead::new(vec![pf("p1", vec![d("901", "a")])]));
    f.ends(&[("901", 1000, 0)]);
    f.source = Box::new(move |n| {
        Ok(if n == 1000 {
            QueueSpec::new(
                Path::new("/q/other.toml"),
                orig.entries(),
                orig.projects(),
                orig.limits(),
                &["--pack"],
            )
        } else {
            orig.clone()
        })
    });
    let (r, lines) = f.run(&sp, false);
    assert_eq!(r, Ok(QueueEnd::Idle));
    assert_eq!(
        lines,
        [
            start("p1", "901", "fresh", 101),
            end("p1", "901", "exit 0", 101),
            bad(0),
            concat!(
                me!(),
                " refused: queue file /q/q.toml now resolves to /q/other.toml"
            )
            .into(),
            concat!(
                "Why: this ",
                me!(),
                " queue keeps its locks and logs in /q/q.toml.orq"
            )
            .into(),
            concat!(
                "Next: put /q/q.toml back as it was, or stop this ",
                me!(),
                " queue and run ",
                me!(),
                " queue /q/other.toml"
            )
            .into(),
            IDLE.into()
        ]
    );
    assert_eq!(f.times("read"), [1000, 31000]);
    assert_eq!(f.times("gather"), [0, 31000]);
}
#[test] // 11
fn unread_project_blocks_fresh_but_allows_resume_and_cannot_cause_idle_exit() {
    let sp = spec(
        &[now("p1", "901"), now("p2", "951")],
        &[pj("p1"), pj("p2"), pj("p3")],
        2,
    );
    let mut f = Fixture::new(&sp);
    f.facts = Box::new(|n| {
        let rows = [
            JournalRow::Start(AttemptStart::new(
                AttemptKey::new("951", Phase::Green, 1),
                &Role {
                    agent: "codex".into(),
                    model: None,
                    effort: None,
                },
                t(),
                "none",
            )),
            JournalRow::End(AttemptEnd::new(
                AttemptKey::new("951", Phase::Green, 1),
                t(),
                AttemptResult::Interrupted,
            )),
        ];
        let facts = QueueFactsRead::new(vec![
            pf("p1", vec![d("901", "a")]),
            pf(
                "p2",
                vec![
                    d("951", "x")
                        .with_worktree()
                        .with_recorded_areas(Areas::named(&["x"]))
                        .with_rows(&rows),
                ],
            ),
        ]);
        if n < 2000 {
            facts.with_problem("p3", "git rev-parse failed: x")
        } else {
            facts
        }
    });
    f.ends(&[("951", 1000, 0), ("901", 32000, 0)]);
    let (r, lines) = f.run(&sp, false);
    assert_eq!(r, Ok(QueueEnd::Idle));
    assert_eq!(lines,[concat!(me!(), " queue: project p3 cannot be read: git rev-parse failed: x; nothing fresh starts while it cannot").into(),start("p2","951","resume",101),end("p2","951","exit 0",101),start("p1","901","fresh",102),end("p1","901","exit 0",102),IDLE.into()]);
    assert_eq!(f.times("gather"), [0, 1000, 31000, 32000]);
    assert_eq!(f.times("spawn"), [0, 31000]);
}
