//! The queue use case (item 097); RED stubs for the frozen interface.
use crate::rules::Environment;
use orq_core::{QueueEnd, QueueStop, Refusal};
use std::path::Path;

pub struct PreparedQueue {
    _private: (),
}

#[derive(Clone)]
pub struct QueueHandle {
    _private: (),
}

impl QueueHandle {
    pub fn stop(&self) {}
}

pub fn prepare(_file: &Path, _env: &Environment) -> Result<PreparedQueue, Refusal> {
    Err(Refusal::new("orq", "", "", ""))
}

impl PreparedQueue {
    pub fn handle(&self) -> Option<QueueHandle> {
        None
    }

    pub fn run(
        self,
        _program: &Path,
        _once: bool,
        _stop: &dyn QueueStop,
        _out: &mut dyn FnMut(&str),
    ) -> Result<QueueEnd, Refusal> {
        Err(Refusal::new("orq", "", "", ""))
    }
}
