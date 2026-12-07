use crate::{
    AgentRunner, Clock, QueueLimits, SessionEnd, SessionRequest, ShipcraftPr, Slots, ToolError,
    VcsDirs,
};
use std::path::Path;
use std::time::Duration;

/// The sleep between two tries of a slot wait (item 026).
pub const SLOT_POLL: Duration = Duration::from_secs(5);

/// Shared ports for the slot decorators (item 026).
pub struct SlotPorts<'a> {
    slots: &'a dyn Slots,
    limits: QueueLimits,
    queue: &'a Path,
    dirs: &'a dyn VcsDirs,
    clock: &'a dyn Clock,
    notice: &'a dyn Fn(&str),
}
impl<'a> SlotPorts<'a> {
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
}

/// An agent runner that holds a session slot for each session.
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
        let _ = (
            self.inner,
            request,
            self.ports.slots,
            self.ports.limits,
            self.ports.queue,
            self.ports.dirs,
            self.ports.clock,
            self.ports.notice,
        );
        Err(ToolError::Failed {
            what: "slot".into(),
            detail: "stub".into(),
        })
    }
}

/// A PR runner that holds session and runner slots for each call.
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
        let _ = (self.inner, self.ports, title, body);
        Err(ToolError::Failed {
            what: "slot".into(),
            detail: "stub".into(),
        })
    }
}
