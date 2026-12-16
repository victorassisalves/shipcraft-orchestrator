//! Item 136: RED interface stubs for read-only Actions judgement.
use crate::{Sha, Timestamp, ToolError};
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionsJob {
    _name: String,
    _conclusion: Option<String>,
    _got_runner: bool,
    _created: Timestamp,
    _completed: Option<Timestamp>,
}
impl ActionsJob {
    pub fn new(
        name: &str,
        conclusion: Option<&str>,
        got_runner: bool,
        created: Timestamp,
        completed: Option<Timestamp>,
    ) -> ActionsJob {
        Self {
            _name: name.into(),
            _conclusion: conclusion.map(Into::into),
            _got_runner: got_runner,
            _created: created,
            _completed: completed,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionsAttempt {
    run: u64,
    attempt: u32,
    _head: Sha,
    conclusion: Option<String>,
    _jobs: Vec<ActionsJob>,
}
impl ActionsAttempt {
    pub fn new(
        run: u64,
        attempt: u32,
        head: Sha,
        conclusion: Option<&str>,
        jobs: Vec<ActionsJob>,
    ) -> ActionsAttempt {
        Self {
            run,
            attempt,
            _head: head,
            conclusion: conclusion.map(Into::into),
            _jobs: jobs,
        }
    }
    pub fn run(&self) -> u64 {
        self.run
    }
    pub fn attempt(&self) -> u32 {
        self.attempt
    }
    pub fn conclusion(&self) -> Option<&str> {
        self.conclusion.as_deref()
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RunnerLoss {
    Lost(Vec<String>),
    Running,
    Passed,
    Other,
}
pub fn no_runner(_attempt: &ActionsAttempt, _head: Sha, _names: &[&str]) -> RunnerLoss {
    RunnerLoss::Other
}
pub trait ActionsRuns {
    fn attempt(&self, run: u64) -> Result<ActionsAttempt, ToolError>;
}
