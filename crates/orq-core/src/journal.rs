//! Item 012 journal interface; RED stubs only.
use crate::*;
use std::fmt;
use std::path::{Path, PathBuf};
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Timestamp {
    millis: u64,
}
impl Timestamp {
    pub fn from_unix_millis(millis: u64) -> Timestamp {
        Self { millis }
    }
    pub fn unix_millis(self) -> u64 {
        self.millis
    }
    pub fn parse(_text: &str) -> Option<Timestamp> {
        None
    }
}
impl fmt::Display for Timestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("stub")
    }
}
pub trait WallClock {
    fn now(&self) -> Timestamp;
}
pub trait VcsDirs {
    fn git_dir(&self) -> Result<PathBuf, ToolError>;
    fn common_dir(&self) -> Result<PathBuf, ToolError>;
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum AttemptResult {
    Ok,
    WrongTest,
    Refused,
    Failed,
    Interrupted,
}
impl AttemptResult {
    pub fn name(self) -> &'static str {
        "stub"
    }
    pub fn parse(_name: &str) -> Option<AttemptResult> {
        None
    }
}
impl Phase {
    pub fn parse(_name: &str) -> Option<Phase> {
        None
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AttemptKey {
    item: String,
    phase: Phase,
    attempt: u32,
}
impl AttemptKey {
    pub fn new(item: &str, phase: Phase, attempt: u32) -> AttemptKey {
        Self {
            item: item.into(),
            phase,
            attempt,
        }
    }
    pub fn item(&self) -> &str {
        &self.item
    }
    pub fn phase(&self) -> Phase {
        self.phase
    }
    pub fn attempt(&self) -> u32 {
        self.attempt
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttemptStart {
    key: AttemptKey,
    role: Role,
    at: Timestamp,
    pack: String,
    red_commit: Option<Sha>,
    lock: Option<String>,
}
impl AttemptStart {
    pub fn new(key: AttemptKey, role: &Role, at: Timestamp, pack: &str) -> AttemptStart {
        Self {
            key,
            role: role.clone(),
            at,
            pack: pack.into(),
            red_commit: None,
            lock: None,
        }
    }
    pub fn key(&self) -> &AttemptKey {
        &self.key
    }
    pub fn role(&self) -> &Role {
        &self.role
    }
    pub fn at(&self) -> Timestamp {
        self.at
    }
    pub fn pack(&self) -> &str {
        &self.pack
    }
    pub fn red_commit(&self) -> Option<Sha> {
        self.red_commit
    }
    pub fn lock(&self) -> Option<&str> {
        self.lock.as_deref()
    }
    pub fn with_red_commit(self, _commit: Sha) -> Self {
        self
    }
    pub fn with_lock(self, _lock: &str) -> Self {
        self
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct AttemptEnd {
    key: AttemptKey,
    at: Timestamp,
    result: AttemptResult,
    exit_code: Option<i32>,
    timed_out: bool,
    session_id: Option<String>,
    tokens: Tokens,
    cost_usd: Option<f64>,
    red_commit: Option<Sha>,
    lock: Option<String>,
}
impl AttemptEnd {
    pub fn new(key: AttemptKey, at: Timestamp, result: AttemptResult) -> AttemptEnd {
        Self {
            key,
            at,
            result,
            exit_code: None,
            timed_out: false,
            session_id: None,
            tokens: Tokens::default(),
            cost_usd: None,
            red_commit: None,
            lock: None,
        }
    }
    pub fn key(&self) -> &AttemptKey {
        &self.key
    }
    pub fn at(&self) -> Timestamp {
        self.at
    }
    pub fn result(&self) -> AttemptResult {
        self.result
    }
    pub fn exit_code(&self) -> Option<i32> {
        self.exit_code
    }
    pub fn timed_out(&self) -> bool {
        self.timed_out
    }
    pub fn session_id(&self) -> Option<&str> {
        self.session_id.as_deref()
    }
    pub fn tokens(&self) -> Tokens {
        self.tokens
    }
    pub fn cost_usd(&self) -> Option<f64> {
        self.cost_usd
    }
    pub fn red_commit(&self) -> Option<Sha> {
        self.red_commit
    }
    pub fn lock(&self) -> Option<&str> {
        self.lock.as_deref()
    }
    pub fn with_session(self, _end: &SessionEnd) -> Self {
        self
    }
    pub fn with_red_commit(self, _commit: Sha) -> Self {
        self
    }
    pub fn with_lock(self, _lock: &str) -> Self {
        self
    }
    pub fn interrupted(start: &AttemptStart, at: Timestamp) -> Self {
        Self::new(start.key().clone(), at, AttemptResult::Interrupted)
    }
}
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum JournalRow {
    Start(AttemptStart),
    End(AttemptEnd),
}
impl JournalRow {
    pub fn key(&self) -> &AttemptKey {
        match self {
            Self::Start(s) => s.key(),
            Self::End(e) => e.key(),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct JournalRead {
    path: String,
    rows: Vec<JournalRow>,
    skipped: Vec<u64>,
}
impl JournalRead {
    pub fn new(path: &str, rows: Vec<JournalRow>, skipped: Vec<u64>) -> JournalRead {
        Self {
            path: path.into(),
            rows,
            skipped,
        }
    }
    pub fn path(&self) -> &str {
        &self.path
    }
    pub fn rows(&self) -> &[JournalRow] {
        &self.rows
    }
    pub fn skipped(&self) -> &[u64] {
        &self.skipped
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunHolder {
    path: String,
    pid: Option<u32>,
    item: Option<String>,
    since: Option<Timestamp>,
}
impl RunHolder {
    pub fn new(path: &str) -> RunHolder {
        Self {
            path: path.into(),
            pid: None,
            item: None,
            since: None,
        }
    }
    pub fn path(&self) -> &str {
        &self.path
    }
    pub fn pid(&self) -> Option<u32> {
        self.pid
    }
    pub fn item(&self) -> Option<&str> {
        self.item.as_deref()
    }
    pub fn since(&self) -> Option<Timestamp> {
        self.since
    }
    pub fn with_pid(mut self, pid: u32) -> Self {
        self.pid = Some(pid);
        self
    }
    pub fn with_item(mut self, item: &str) -> Self {
        self.item = Some(item.into());
        self
    }
    pub fn with_since(mut self, since: Timestamp) -> Self {
        self.since = Some(since);
        self
    }
}
pub trait Journal {
    fn open(&self, common_dir: &Path) -> Result<JournalRead, ToolError>;
    fn append(&self, row: &JournalRow) -> Result<(), ToolError>;
}
pub trait RunLock {
    fn acquire(
        &self,
        git_dir: &Path,
        item: &str,
        since: Timestamp,
    ) -> Result<Option<RunHolder>, ToolError>;
    fn release(&self);
}
impl SessionEnd {
    pub fn with_session_id(self, _id: &str) -> SessionEnd {
        self
    }
    pub fn session_id(&self) -> Option<&str> {
        None
    }
}
