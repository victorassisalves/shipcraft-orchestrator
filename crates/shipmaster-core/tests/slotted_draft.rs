#![allow(dead_code)]
//! Item 026: decorators tested through ports, without real sleeps.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_core::*;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

type Log = Arc<Mutex<Vec<String>>>;
fn push(log: &Log, line: impl Into<String>) {
    log.lock().unwrap().push(line.into());
}
#[derive(Clone)]
enum Answer {
    Free(u32),
    Busy,
    Bad(&'static str),
    Other,
    Refuse,
}
use Answer::*;
struct FakeSlots {
    log: Log,
    answers: RefCell<VecDeque<Answer>>,
}
impl Slots for FakeSlots {
    fn try_take(
        &self,
        kind: SlotKind,
        limit: u32,
        dir: &Path,
    ) -> Result<Option<SlotGuard>, ToolError> {
        push(
            &self.log,
            format!("take {} {limit} {}", kind.name(), dir.display()),
        );
        match self
            .answers
            .borrow_mut()
            .pop_front()
            .expect("unexpected slot take")
        {
            Free(k) => {
                let log = self.log.clone();
                Ok(Some(SlotGuard::new(
                    kind,
                    k,
                    &PathBuf::from(format!("/q.toml.orq/{}-{k}.lock", kind.name())),
                    Box::new(move || push(&log, format!("release {} {k}", kind.name()))),
                )))
            }
            Busy => Ok(None),
            Bad(d) => Err(ToolError::Failed {
                what: "slot".into(),
                detail: d.into(),
            }),
            Other => Err(missing("slot")),
            Refuse => Err(ToolError::Refused(Refusal::new("slot", "x", "y", "z"))),
        }
    }
}
struct FakeDirs {
    log: Log,
    error: Option<ToolError>,
}
impl VcsDirs for FakeDirs {
    fn git_dir(&self) -> Result<PathBuf, ToolError> {
        push(&self.log, "git_dir");
        self.error.clone().map_or_else(|| Ok("/p/.git".into()), Err)
    }
    fn common_dir(&self) -> Result<PathBuf, ToolError> {
        panic!("common_dir must not be read")
    }
}
struct FakeClock(Log);
impl Clock for FakeClock {
    fn sleep(&self, d: Duration) {
        push(&self.0, format!("sleep {}", d.as_millis()));
    }
}
struct FakeAgents {
    log: Log,
    result: Result<SessionEnd, ToolError>,
}
impl AgentRunner for FakeAgents {
    fn run(&self, r: &SessionRequest) -> Result<SessionEnd, ToolError> {
        assert_eq!(r, &request());
        push(&self.log, format!("run {}", r.prompt()));
        self.result.clone()
    }
}
struct FakePr {
    log: Log,
    result: Result<(), ToolError>,
}
impl ShipcraftPr for FakePr {
    fn pr(&self, t: &str, b: &str) -> Result<(), ToolError> {
        assert_eq!(b, "b");
        push(&self.log, format!("pr {t}"));
        self.result.clone()
    }
}
fn missing(program: &str) -> ToolError {
    ToolError::Missing {
        program: program.into(),
    }
}
fn request() -> SessionRequest {
    SessionRequest::new(
        &Role {
            agent: "claude".into(),
            model: None,
            effort: None,
        },
        Phase::Green,
        Path::new("/p"),
        "go",
        Duration::from_secs(60),
    )
}
struct Fixture {
    log: Log,
    slots: FakeSlots,
    dirs: FakeDirs,
    clock: FakeClock,
    agents: FakeAgents,
    pr: FakePr,
    limits: QueueLimits,
}
impl Fixture {
    fn new(answers: &[Answer]) -> Self {
        let log: Log = Arc::default();
        Self {
            slots: FakeSlots {
                log: log.clone(),
                answers: RefCell::new(answers.iter().cloned().collect()),
            },
            dirs: FakeDirs {
                log: log.clone(),
                error: None,
            },
            clock: FakeClock(log.clone()),
            agents: FakeAgents {
                log: log.clone(),
                result: Ok(SessionEnd::new(Some(0), false)),
            },
            pr: FakePr {
                log: log.clone(),
                result: Ok(()),
            },
            log,
            limits: QueueLimits::new(2, 2, 1),
        }
    }
    fn ports<'a>(&'a self, notice: &'a dyn Fn(&str)) -> SlotPorts<'a> {
        SlotPorts::new(
            &self.slots,
            self.limits,
            Path::new("/q.toml"),
            &self.dirs,
            &self.clock,
            notice,
        )
    }
    fn run(&self) -> Result<SessionEnd, ToolError> {
        let notice = |s: &str| push(&self.log, format!("notice {s}"));
        SlottedAgents::new(&self.agents, &self.ports(&notice)).run(&request())
    }
    fn pr(&self) -> Result<(), ToolError> {
        let notice = |s: &str| push(&self.log, format!("notice {s}"));
        SlottedPr::new(&self.pr, &self.ports(&notice)).pr("t", "b")
    }
    fn check(&self, expected: &[&str]) {
        assert_eq!(*self.log.lock().unwrap(), expected);
        assert!(
            self.slots.answers.borrow().is_empty(),
            "unused slot answers"
        );
    }
}
const T: &str = "take session 2 /p/.git";
const TR: &str = "take runner 1 /p/.git";
const S: &str = "sleep 5000";
const WS: &str = concat!(
    "notice ",
    me!(),
    ": no free session slot in /q.toml (limit 2); ",
    me!(),
    " run waits and tries again every 5 s"
);
const WR: &str = concat!(
    "notice ",
    me!(),
    ": no free runner slot in /q.toml (limit 1); ",
    me!(),
    " run waits and tries again every 5 s"
);

struct FakeDraft {
    log: Log,
    start: Result<(), ToolError>,
    wait: Result<SessionEnd, ToolError>,
}
impl FakeDraft {
    fn new(log: &Log) -> Self {
        Self {
            log: log.clone(),
            start: Ok(()),
            wait: Ok(SessionEnd::new(Some(0), false)),
        }
    }
}
impl DraftRunner for FakeDraft {
    fn start(&self, req: &SessionRequest) -> Result<(), ToolError> {
        push(
            &self.log,
            format!(
                "draft start {}",
                req.session_dir()
                    .map_or_else(|| "none".into(), |p| p.display().to_string())
            ),
        );
        self.start.clone()
    }
    fn wait(&self) -> Result<SessionEnd, ToolError> {
        push(&self.log, "draft wait");
        self.wait.clone()
    }
    fn stop(&self) {
        push(&self.log, "draft stop");
    }
    fn live_at(&self, d: &Path) -> Result<Option<LiveSession>, ToolError> {
        push(&self.log, format!("draft live {}", d.display()));
        Ok(Some(LiveSession::new(7, "x")))
    }
}
const TD: &str = "take session 2 /p/.git/worktrees/draft-002";
const B: &str = "a draft takes a session slot only when a second one is free for the RED, and /q.toml (limit 2) has fewer free";
fn draft_request() -> SessionRequest {
    request().with_session_dir(Path::new("/p/.git/worktrees/draft-002"))
}
fn failed(detail: &str) -> ToolError {
    ToolError::Failed {
        what: "slot".into(),
        detail: detail.into(),
    }
}
#[test] // 3
fn draft_reserves_two_slots_releases_probe_before_start_and_held_slot_after_wait_or_error() {
    for mode in 0..3 {
        let f = Fixture::new(&[Free(1), Free(2)]);
        let mut inner = FakeDraft::new(&f.log);
        let err = ToolError::Failed {
            what: "draft session".into(),
            detail: if mode == 1 { "w" } else { "s" }.into(),
        };
        if mode == 1 {
            inner.wait = Err(err.clone());
        }
        if mode == 2 {
            inner.start = Err(err.clone());
        }
        let notice = |_: &str| panic!("no notice");
        let ports = f.ports(&notice);
        let d = SlottedDraft::new(&inner, &ports);
        let got = d.start(&draft_request());
        let mut expected = vec![
            TD,
            TD,
            "release session 2",
            "draft start /p/.git/worktrees/draft-002",
        ];
        if mode == 2 {
            assert_eq!(got, Err(err));
            expected.push("release session 1");
        } else {
            assert_eq!(got, Ok(()));
            f.check(&expected);
            assert_eq!(d.wait(), inner.wait);
            expected.extend(["draft wait", "release session 1"]);
        }
        assert_eq!(
            d.live_at(Path::new("/d")),
            Ok(Some(LiveSession::new(7, "x")))
        );
        expected.push("draft live /d");
        f.check(&expected);
    }
}
#[test] // 4
fn draft_never_waits_or_starts_when_two_slots_are_not_available() {
    for (answers, expected_error, expected_log, limit, session_dir) in [
        (
            vec![],
            failed(&B.replace("limit 2", "limit 1")),
            vec![],
            1,
            true,
        ),
        (vec![Busy], failed(B), vec![TD], 2, true),
        (
            vec![Free(1), Busy],
            failed(B),
            vec![TD, TD, "release session 1"],
            2,
            true,
        ),
        (
            vec![Bad("x\u{7}")],
            failed(&format!("{B}; slot notice: x")),
            vec![TD],
            2,
            true,
        ),
        (
            vec![Free(1), Bad("y")],
            failed(&format!("{B}; slot notice: y")),
            vec![TD, TD, "release session 1"],
            2,
            true,
        ),
        (vec![Other], missing("slot"), vec![TD], 2, true),
        (
            vec![Free(1), Refuse],
            failed("slot refused: x"),
            vec![TD, TD, "release session 1"],
            2,
            true,
        ),
        (
            vec![],
            failed("a draft needs its session dir to hold a slot"),
            vec![],
            2,
            false,
        ),
    ] {
        let mut f = Fixture::new(&answers);
        f.limits = QueueLimits::new(2, limit, 1);
        let inner = FakeDraft::new(&f.log);
        let notice = |_: &str| panic!("no notice");
        let ports = f.ports(&notice);
        let d = SlottedDraft::new(&inner, &ports);
        assert_eq!(
            d.start(&if session_dir {
                draft_request()
            } else {
                request()
            }),
            Err(expected_error)
        );
        f.check(&expected_log);
    }
}
#[test] // 5
fn draft_stop_releases_after_inner_stop_once_and_constructor_takes_nothing() {
    let f = Fixture::new(&[Free(1), Free(2)]);
    let inner = FakeDraft::new(&f.log);
    let notice = |_: &str| panic!("no notice");
    let ports = f.ports(&notice);
    let d = SlottedDraft::new(&inner, &ports);
    assert!(f.log.lock().unwrap().is_empty());
    d.start(&draft_request()).unwrap();
    d.stop();
    d.wait().unwrap();
    f.check(&[
        TD,
        TD,
        "release session 2",
        "draft start /p/.git/worktrees/draft-002",
        "draft stop",
        "release session 1",
        "draft wait",
    ]);
    let f = Fixture::new(&[]);
    let inner = FakeDraft::new(&f.log);
    let ports = f.ports(&notice);
    let d = SlottedDraft::new(&inner, &ports);
    f.check(&[]);
    d.stop();
    f.check(&["draft stop"]);
}
