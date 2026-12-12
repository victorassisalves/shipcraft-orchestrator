//! Item 095: RED stubs for the owned run use case and its interrupt handle.
use orq_core::{ItemRun, Phase, Plan, QueueSpec, Refusal, RunEvent, RunState};
use std::sync::{Arc, atomic::AtomicBool};

pub struct RunOrder {
    pub project: String,
    pub item: String,
    pub worktree: bool,
    pub pack: bool,
    pub draft: bool,
    pub ci_cap: Option<u8>,
    pub review_cap: Option<u8>,
    pub merge_wait: Option<u32>,
    pub queue: Option<QueueSpec>,
    pub notifier: Option<orq_adapter_notify::CommandNotifier>,
}

pub struct PreparedRun {
    _stub: (),
}
#[derive(Clone)]
pub struct RunHandle {
    _stub: (),
}

pub fn prepare(_order: RunOrder) -> PreparedRun {
    PreparedRun { _stub: () }
}
impl PreparedRun {
    pub fn handle(&self) -> RunHandle {
        RunHandle { _stub: () }
    }
    pub fn run(
        self,
        _stop: &'static AtomicBool,
        _notice: Arc<dyn Fn(&str) + Send + Sync>,
        _progress: Box<dyn FnMut(&RunEvent) + Send>,
    ) -> Result<ItemRun, Refusal> {
        Err(Refusal::new("orq", "", "", ""))
    }
}
impl RunHandle {
    pub fn interrupt(&self, _signal: &str) -> Refusal {
        Refusal::new("orq", "", "", "")
    }
    pub fn worktree_kept(&self) -> Option<String> {
        None
    }
}
pub fn interrupt_refusal(
    _signal: &str,
    _session: Option<(Phase, &str)>,
    _state: &RunState,
) -> Refusal {
    Refusal::new("orq", "", "", "")
}
pub fn worktree_kept_line(
    _state: &RunState,
    _worktree_run: Option<(&str, &str)>,
) -> Option<String> {
    None
}
pub fn dry_run(_project: &str, _item: &str) -> Result<Plan, Refusal> {
    Err(Refusal::new("orq", "", "", ""))
}
