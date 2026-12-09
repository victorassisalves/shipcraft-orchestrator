use crate::{
    AgentRunner, Clock, QueueLimits, SessionEnd, SessionRequest, ShipcraftPr, SlotGuard, SlotKind,
    Slots, ToolError, VcsDirs,
};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The sleep between two tries of a slot wait (item 026).
pub const SLOT_POLL: Duration = Duration::from_secs(5);

/// What `SlottedAgents` and `SlottedPr` share (item 026). Never grows.
pub struct SlotPorts<'a> {
    slots: &'a dyn Slots,
    limits: QueueLimits,
    queue: &'a Path,
    dirs: &'a dyn VcsDirs,
    clock: &'a dyn Clock,
    notice: &'a dyn Fn(&str),
}
impl<'a> SlotPorts<'a> {
    /// `queue`: the queue file, for the wait line. `dirs`: the git dir each take records.
    /// `notice`: where the wait line and slot notices go.
    pub fn new(
        slots: &'a dyn Slots,
        limits: QueueLimits,
        queue: &'a Path,
        dirs: &'a dyn VcsDirs,
        clock: &'a dyn Clock,
        notice: &'a dyn Fn(&str),
    ) -> SlotPorts<'a> {
        Self {
            slots,
            limits,
            queue,
            dirs,
            clock,
            notice,
        }
    }

    fn limit(&self, kind: SlotKind) -> u32 {
        match kind {
            SlotKind::Session => self.limits.sessions(),
            SlotKind::Runner => self.limits.runners(),
        }
    }

    /// The session dir of one decorated call.
    fn session_dir(&self) -> Result<PathBuf, ToolError> {
        self.dirs.git_dir().map_err(slot_error)
    }

    /// One try: `Ok(Ok(guard))` taken, `Ok(Err(detail))` busy (with a detail when the slot
    /// could not be judged), `Err(e)` an error that ends the call.
    fn try_take(&self, kind: SlotKind, dir: &Path) -> Result<Result<SlotGuard, Busy>, ToolError> {
        match self.slots.try_take(kind, self.limit(kind), dir) {
            Ok(Some(guard)) => Ok(Ok(guard)),
            Ok(None) => Ok(Err(Busy { kind, detail: None })),
            Err(ToolError::Failed { detail, .. }) => Ok(Err(Busy {
                kind,
                detail: Some(detail),
            })),
            Err(e) => Err(slot_error(e)),
        }
    }
}

/// A busy try: the kind that was busy and, when the slot could not be judged, why.
struct Busy {
    kind: SlotKind,
    detail: Option<String>,
}

/// The state of one decorated call's wait: whether the wait line was printed, and which
/// details were.
struct Wait<'p, 'a> {
    ports: &'p SlotPorts<'a>,
    waited: bool,
    printed: Vec<String>,
}
impl<'p, 'a> Wait<'p, 'a> {
    fn new(ports: &'p SlotPorts<'a>) -> Self {
        Self {
            ports,
            waited: false,
            printed: Vec::new(),
        }
    }

    /// Prints what a busy try calls for, then sleeps one poll.
    fn busy(&mut self, busy: Busy) {
        let ports = self.ports;
        if !self.waited {
            self.waited = true;
            let line = format!(
                "orq: no free {} slot in {} (limit {}); orq run waits and tries again every 5 s",
                busy.kind.name(),
                no_control(&ports.queue.display().to_string()),
                ports.limit(busy.kind)
            );
            (ports.notice)(&line);
        }
        if let Some(detail) = busy.detail {
            let detail = no_control(&detail);
            if !self.printed.contains(&detail) {
                (ports.notice)(&format!("orq: slot notice: {detail}"));
                self.printed.push(detail);
            }
        }
        ports.clock.sleep(SLOT_POLL);
    }
}

/// `e` itself, except that a `Refused` becomes a `Failed`, so `pr_steps` never reads it as
/// Shipcraft's refusal.
fn slot_error(e: ToolError) -> ToolError {
    match e {
        ToolError::Refused(r) => ToolError::Failed {
            what: "slot".into(),
            detail: r.text().lines().next().unwrap_or("").to_owned(),
        },
        e => e,
    }
}

fn no_control(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect()
}

/// An `AgentRunner` that holds a session slot for each session (item 026).
pub struct SlottedAgents<'a> {
    inner: &'a dyn AgentRunner,
    ports: &'a SlotPorts<'a>,
}
impl<'a> SlottedAgents<'a> {
    pub fn new(inner: &'a dyn AgentRunner, ports: &'a SlotPorts<'a>) -> SlottedAgents<'a> {
        Self { inner, ports }
    }
}
impl AgentRunner for SlottedAgents<'_> {
    fn run(&self, request: &SessionRequest) -> Result<SessionEnd, ToolError> {
        let dir = self.ports.session_dir()?;
        let mut wait = Wait::new(self.ports);
        loop {
            match self.ports.try_take(SlotKind::Session, &dir)? {
                Ok(guard) => {
                    let result = self.inner.run(request);
                    drop(guard);
                    return result;
                }
                Err(busy) => wait.busy(busy),
            }
        }
    }
}

/// A `ShipcraftPr` that holds a session slot, then a runner slot, for each call (item 026).
pub struct SlottedPr<'a> {
    inner: &'a dyn ShipcraftPr,
    ports: &'a SlotPorts<'a>,
}
impl<'a> SlottedPr<'a> {
    pub fn new(inner: &'a dyn ShipcraftPr, ports: &'a SlotPorts<'a>) -> SlottedPr<'a> {
        Self { inner, ports }
    }
}
impl ShipcraftPr for SlottedPr<'_> {
    fn pr(&self, title: &str, body: &str) -> Result<(), ToolError> {
        let dir = self.ports.session_dir()?;
        let mut wait = Wait::new(self.ports);
        loop {
            let session = match self.ports.try_take(SlotKind::Session, &dir)? {
                Ok(guard) => guard,
                Err(busy) => {
                    wait.busy(busy);
                    continue;
                }
            };
            let runner = match self.ports.try_take(SlotKind::Runner, &dir) {
                Ok(Ok(guard)) => guard,
                Ok(Err(busy)) => {
                    drop(session);
                    wait.busy(busy);
                    continue;
                }
                Err(e) => {
                    drop(session);
                    return Err(e);
                }
            };
            let result = self.inner.pr(title, body);
            drop(runner);
            drop(session);
            return result;
        }
    }
}

/// Item 050: a draft runner decorated with queue session slots.
pub struct SlottedDraft<'a> {
    inner: &'a dyn crate::DraftRunner,
    _ports: &'a SlotPorts<'a>,
}
impl<'a> SlottedDraft<'a> {
    pub fn new(inner: &'a dyn crate::DraftRunner, ports: &'a SlotPorts<'a>) -> SlottedDraft<'a> {
        Self {
            inner,
            _ports: ports,
        }
    }
}
impl crate::DraftRunner for SlottedDraft<'_> {
    fn start(&self, request: &SessionRequest) -> Result<(), ToolError> {
        self.inner.start(request)
    }
    fn wait(&self) -> Result<SessionEnd, ToolError> {
        self.inner.wait()
    }
    fn stop(&self) {
        self.inner.stop()
    }
}
