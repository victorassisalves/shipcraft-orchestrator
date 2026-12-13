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
    Cancelled,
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
            Cancelled => Err(ToolError::Cancelled {
                what: "slot".into(),
                detail: "cancelled".into(),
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
#[test]
fn a_cancelled_slot_take_ends_the_slot_wait() {
    for pr in [false, true] {
        let f = Fixture::new(&[Busy, Busy, Cancelled]);
        let result = if pr { f.pr() } else { f.run().map(|_| ()) };
        assert_eq!(
            result,
            Err(ToolError::Cancelled {
                what: "slot".into(),
                detail: "cancelled".into()
            })
        );
        let log = f.log.lock().unwrap();
        assert_eq!(log.iter().filter(|s| s.starts_with("take ")).count(), 3);
        assert_eq!(log.iter().filter(|s| s.starts_with("sleep ")).count(), 2);
        assert!(
            !log.iter()
                .any(|s| s.starts_with("run ") || s.starts_with("pr "))
        );
    }
}
