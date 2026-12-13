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
#[test] // AC 1 control
fn constructors_and_poll_have_no_side_effects() {
    assert_eq!(SLOT_POLL, Duration::from_secs(5));
    let f = Fixture::new(&[]);
    let notice = |_: &str| panic!("constructor notice");
    let p = f.ports(&notice);
    let _ = SlottedAgents::new(&f.agents, &p);
    let _ = SlottedPr::new(&f.pr, &p);
    f.check(&[]);
}
#[test] // AC 2
fn free_session_is_held_until_the_inner_return() {
    let f = Fixture::new(&[Free(1)]);
    assert_eq!(f.run(), Ok(SessionEnd::new(Some(0), false)));
    f.check(&["git_dir", T, "run go", "release session 1"]);
}
#[test] // AC 3
fn busy_session_waits_once_and_reads_git_dir_once() {
    let f = Fixture::new(&[Busy, Busy, Free(2)]);
    assert!(f.run().is_ok());
    f.check(&["git_dir", T, WS, S, T, S, T, "run go", "release session 2"]);
}
#[test] // AC 4
fn inner_agent_error_is_unchanged_and_releases_after_return() {
    let mut f = Fixture::new(&[Free(1)]);
    f.agents.result = Err(missing("claude"));
    assert_eq!(f.run(), Err(missing("claude")));
    f.check(&["git_dir", T, "run go", "release session 1"]);
}
#[test] // AC 5
fn unjudgeable_slots_wait_and_deduplicate_sanitized_details() {
    let f = Fixture::new(&[Bad("a"), Bad("a"), Bad("b\u{7}"), Bad("b"), Free(1)]);
    assert!(f.run().is_ok());
    f.check(&[
        "git_dir",
        T,
        WS,
        concat!("notice ", me!(), ": slot notice: a"),
        S,
        T,
        S,
        T,
        concat!("notice ", me!(), ": slot notice: b"),
        S,
        T,
        S,
        T,
        "run go",
        "release session 1",
    ]);
}
#[test] // AC 6
fn terminal_slot_and_directory_errors_end_without_waiting() {
    let f = Fixture::new(&[Other]);
    assert_eq!(f.run(), Err(missing("slot")));
    f.check(&["git_dir", T]);
    let mut f = Fixture::new(&[]);
    let e = ToolError::Failed {
        what: "git".into(),
        detail: "no dir".into(),
    };
    f.dirs.error = Some(e.clone());
    assert_eq!(f.run(), Err(e));
    f.check(&["git_dir"]);
    for pr in [false, true] {
        let f = Fixture::new(&[Refuse]);
        let result = if pr { f.pr() } else { f.run().map(|_| ()) };
        assert_eq!(
            result,
            Err(ToolError::Failed {
                what: "slot".into(),
                detail: "slot refused: x".into()
            })
        );
        f.check(&["git_dir", T]);
    }
}
#[test] // AC 7
fn pr_takes_in_order_releases_in_reverse_and_preserves_inner_refusal() {
    for result in [
        Ok(()),
        Err(ToolError::Refused(Refusal::new("shipcraft", "w", "y", "n"))),
    ] {
        let mut f = Fixture::new(&[Free(1), Free(1)]);
        f.pr.result = result.clone();
        assert_eq!(f.pr(), result);
        f.check(&[
            "git_dir",
            T,
            TR,
            "pr t",
            "release runner 1",
            "release session 1",
        ]);
    }
}
#[test] // AC 8
fn runner_busy_or_unjudgeable_releases_session_before_notice_and_sleep() {
    for answer in [Busy, Bad("r")] {
        let bad = matches!(answer, Bad(_));
        let f = Fixture::new(&[Free(2), answer, Free(1), Free(1)]);
        assert_eq!(f.pr(), Ok(()));
        let mut expected = vec!["git_dir", T, TR, "release session 2", WR];
        if bad {
            expected.push(concat!("notice ", me!(), ": slot notice: r"));
        }
        expected.extend([S, T, TR, "pr t", "release runner 1", "release session 1"]);
        f.check(&expected);
    }
}
#[test] // AC 9
fn busy_session_in_pr_never_tries_runner() {
    let f = Fixture::new(&[Busy, Free(1), Free(1)]);
    assert_eq!(f.pr(), Ok(()));
    f.check(&[
        "git_dir",
        T,
        WS,
        S,
        T,
        TR,
        "pr t",
        "release runner 1",
        "release session 1",
    ]);
}
#[test] // AC 10
fn busy_kind_change_keeps_only_the_first_wait_line() {
    let f = Fixture::new(&[Busy, Free(1), Busy, Free(1), Free(1)]);
    assert_eq!(f.pr(), Ok(()));
    f.check(&[
        "git_dir",
        T,
        WS,
        S,
        T,
        TR,
        "release session 1",
        S,
        T,
        TR,
        "pr t",
        "release runner 1",
        "release session 1",
    ]);
}
#[test] // AC 11
fn waits_are_per_call_and_pr_errors_release_session() {
    let f = Fixture::new(&[Bad("a"), Free(1), Bad("a"), Free(1)]);
    let notice = |s: &str| push(&f.log, format!("notice {s}"));
    let ports = f.ports(&notice);
    let agents = SlottedAgents::new(&f.agents, &ports);
    assert!(agents.run(&request()).is_ok());
    assert!(agents.run(&request()).is_ok());
    f.check(&[
        "git_dir",
        T,
        WS,
        concat!("notice ", me!(), ": slot notice: a"),
        S,
        T,
        "run go",
        "release session 1",
        "git_dir",
        T,
        WS,
        concat!("notice ", me!(), ": slot notice: a"),
        S,
        T,
        "run go",
        "release session 1",
    ]);
    let f = Fixture::new(&[Bad("s"), Free(1), Bad("r"), Free(1), Free(1)]);
    assert_eq!(f.pr(), Ok(()));
    f.check(&[
        "git_dir",
        T,
        WS,
        concat!("notice ", me!(), ": slot notice: s"),
        S,
        T,
        TR,
        "release session 1",
        concat!("notice ", me!(), ": slot notice: r"),
        S,
        T,
        TR,
        "pr t",
        "release runner 1",
        "release session 1",
    ]);
    let f = Fixture::new(&[Free(1), Other]);
    assert_eq!(f.pr(), Err(missing("slot")));
    f.check(&["git_dir", T, TR, "release session 1"]);
}
#[test] // AC 12
fn explicit_limits_are_used_for_each_kind_on_every_retry() {
    let mut f = Fixture::new(&[Free(1), Busy, Free(1), Free(2)]);
    f.limits = QueueLimits::new(4, 1, 2);
    assert_eq!(f.pr(), Ok(()));
    f.check(&[
        "git_dir",
        "take session 1 /p/.git",
        "take runner 2 /p/.git",
        "release session 1",
        concat!(
            "notice ",
            me!(),
            ": no free runner slot in /q.toml (limit 2); ",
            me!(),
            " run waits and tries again every 5 s"
        ),
        S,
        "take session 1 /p/.git",
        "take runner 2 /p/.git",
        "pr t",
        "release runner 2",
        "release session 1",
    ]);
}
