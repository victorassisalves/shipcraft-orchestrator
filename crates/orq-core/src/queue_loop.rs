//! Queue loop ports and RED stubs (item 030, ADR-004).
use crate::{
    Clock, ProjectFacts, ProjectView, QueueSource, QueueSpec, Refusal, Timestamp, ToolError,
    WallClock,
};
use std::ffi::OsString;
use std::fmt;
use std::path::{Path, PathBuf};
use std::time::Duration;
pub const QUEUE_TICK: Duration = Duration::from_secs(30);
pub const QUEUE_POLL: Duration = Duration::from_millis(250);
pub const QUEUE_LOCK_POLL: Duration = Duration::from_millis(50);
pub const QUEUE_LOCK_TRIES: u32 = 20;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChildRequest {
    project: String,
    item: String,
    path: PathBuf,
    file: PathBuf,
    flags: Vec<String>,
    log: PathBuf,
}
impl ChildRequest {
    pub fn new(
        project: &str,
        item: &str,
        path: &Path,
        file: &Path,
        flags: &[String],
        log: &Path,
    ) -> Self {
        Self {
            project: project.into(),
            item: item.into(),
            path: path.into(),
            file: file.into(),
            flags: flags.into(),
            log: log.into(),
        }
    }
    pub fn project(&self) -> &str {
        &self.project
    }
    pub fn item(&self) -> &str {
        &self.item
    }
    pub fn path(&self) -> &Path {
        &self.path
    }
    pub fn file(&self) -> &Path {
        &self.file
    }
    pub fn flags(&self) -> &[String] {
        &self.flags
    }
    pub fn log(&self) -> &Path {
        &self.log
    }
    pub fn args(&self) -> Vec<OsString> {
        vec![]
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ChildExit {
    Code(i32),
    Signal(i32),
}
impl fmt::Display for ChildExit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("stub")
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum QueueEnd {
    Idle,
    Once,
}
impl QueueEnd {
    pub fn exit_code(&self) -> u8 {
        0
    }
}
pub trait Children {
    fn spawn(&self, request: &ChildRequest) -> Result<u32, ToolError>;
    fn try_wait(&self, pid: u32) -> Result<Option<ChildExit>, ToolError>;
}
#[derive(Debug, Clone, PartialEq)]
pub struct QueueFactsRead {
    facts: Vec<ProjectFacts>,
    problems: Vec<(String, String)>,
}
impl QueueFactsRead {
    pub fn new(facts: Vec<ProjectFacts>) -> Self {
        Self {
            facts,
            problems: vec![],
        }
    }
    pub fn with_problem(mut self, project: &str, problem: &str) -> Self {
        self.problems.push((project.into(), problem.into()));
        self
    }
    pub fn facts(&self) -> &[ProjectFacts] {
        &self.facts
    }
    pub fn problems(&self) -> &[(String, String)] {
        &self.problems
    }
    pub fn unread(&self) -> bool {
        !self.problems.is_empty()
    }
}
pub fn queue_facts_of(views: &[ProjectView]) -> QueueFactsRead {
    let _ = views;
    QueueFactsRead::new(vec![])
}
pub fn queue_session_refusal(_marker: &str) -> Refusal {
    Refusal::new("orq", "stub", "stub", "stub")
}
pub trait QueueFacts {
    fn gather(&self, spec: &QueueSpec, extra: &[(String, String)]) -> QueueFactsRead;
}
pub trait ItemLockList {
    fn held_items(&self) -> Result<Vec<(String, String)>, ToolError>;
}
pub struct QueueLockGuard {
    path: PathBuf,
    release: Option<Box<dyn FnOnce() + Send>>,
}
impl QueueLockGuard {
    pub fn new(path: &Path, release: Box<dyn FnOnce() + Send>) -> Self {
        Self {
            path: path.into(),
            release: Some(release),
        }
    }
    pub fn path(&self) -> &Path {
        &self.path
    }
}
impl Drop for QueueLockGuard {
    fn drop(&mut self) {
        if let Some(release) = self.release.take() {
            release();
        }
    }
}
impl fmt::Debug for QueueLockGuard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("QueueLockGuard")
            .field("path", &self.path)
            .finish()
    }
}
#[derive(Debug)]
#[non_exhaustive]
pub enum QueueLockTake {
    Taken(QueueLockGuard),
    Held {
        path: PathBuf,
        pid: Option<u32>,
        since: Option<Timestamp>,
    },
}
pub trait QueueLock {
    fn take(&self, since: Timestamp) -> Result<QueueLockTake, ToolError>;
}
pub struct QueuePorts<'a> {
    source: &'a dyn QueueSource,
    facts: &'a dyn QueueFacts,
    held: &'a dyn ItemLockList,
    lock: &'a dyn QueueLock,
    children: &'a dyn Children,
    clock: &'a dyn Clock,
    wall: &'a dyn WallClock,
}
impl<'a> QueuePorts<'a> {
    pub fn new(
        source: &'a dyn QueueSource,
        facts: &'a dyn QueueFacts,
        held: &'a dyn ItemLockList,
        lock: &'a dyn QueueLock,
        children: &'a dyn Children,
        clock: &'a dyn Clock,
        wall: &'a dyn WallClock,
    ) -> Self {
        Self {
            source,
            facts,
            held,
            lock,
            children,
            clock,
            wall,
        }
    }
}
pub fn queue_loop(
    spec: &QueueSpec,
    once: bool,
    ports: &QueuePorts<'_>,
    out: &mut dyn FnMut(&str),
) -> Result<QueueEnd, Refusal> {
    let _ = (spec, once, out);
    let _ = (
        ports.source,
        ports.facts,
        ports.held,
        ports.lock,
        ports.children,
        ports.clock,
        ports.wall,
    );
    Err(Refusal::new("orq", "stub", "stub", "stub"))
}
