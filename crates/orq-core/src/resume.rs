//! Item 013 RED stubs. No resume behavior is implemented here.
use crate::*;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveSession {
    pgid: u32,
    path: String,
}
impl LiveSession {
    pub fn new(pgid: u32, path: &str) -> LiveSession {
        Self {
            pgid,
            path: path.into(),
        }
    }
    pub fn pgid(&self) -> u32 {
        self.pgid
    }
    pub fn path(&self) -> &str {
        &self.path
    }
}
pub trait SessionProbe {
    fn running(&self, git_dir: &Path) -> Result<Option<LiveSession>, ToolError>;
}
pub fn open_attempts(_rows: &[JournalRow], _item: &str) -> Vec<AttemptStart> {
    vec![]
}
pub fn last_attempt_ok(_rows: &[JournalRow], _item: &str, _phase: Phase) -> bool {
    false
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BranchFacts {
    lane: Lane,
    dirty: Vec<String>,
    committed: Vec<String>,
    open_locks: Vec<String>,
    in_head: Vec<String>,
    head_changed: Vec<String>,
    judged: bool,
}
impl BranchFacts {
    pub fn new(lane: Lane) -> BranchFacts {
        Self {
            lane,
            dirty: vec![],
            committed: vec![],
            open_locks: vec![],
            in_head: vec![],
            head_changed: vec![],
            judged: false,
        }
    }
    pub fn with_dirty(mut self, paths: &[&str]) -> BranchFacts {
        self.dirty = paths.iter().map(|s| (*s).into()).collect();
        self
    }
    pub fn with_committed(mut self, paths: &[&str]) -> BranchFacts {
        self.committed = paths.iter().map(|s| (*s).into()).collect();
        self
    }
    pub fn with_open_locks(mut self, locks: &[&str]) -> BranchFacts {
        self.open_locks = locks.iter().map(|s| (*s).into()).collect();
        self
    }
    pub fn with_in_head(mut self, locks: &[&str]) -> BranchFacts {
        self.in_head = locks.iter().map(|s| (*s).into()).collect();
        self
    }
    pub fn with_head_changed(mut self, paths: &[&str]) -> BranchFacts {
        self.head_changed = paths.iter().map(|s| (*s).into()).collect();
        self
    }
    pub fn with_judged(mut self, judged: bool) -> BranchFacts {
        self.judged = judged;
        self
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ResumeAt {
    Red,
    Green { lock: String },
    Session,
    Pr { lock: Option<String> },
}
pub fn resume_at(
    _id: &str,
    _base: &str,
    _branch: &str,
    _facts: &BranchFacts,
) -> Result<ResumeAt, Refusal> {
    Err(Refusal::new("orq", "stub", "stub", "stub"))
}
