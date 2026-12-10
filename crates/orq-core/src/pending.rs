use crate::{Phase, QueueSpec, StatusView, ToolError};
use std::{
    fmt,
    path::{Path, PathBuf},
};
pub const PENDING_SCHEMA: &str = "orq-pending";
pub const PENDING_VERSION: u32 = 1;
pub trait PendingEvidence {
    fn common_dir(&self, project: &Path) -> Result<PathBuf, ToolError>;
    fn item_file(&self, project: &Path, item: &str) -> Option<PathBuf>;
    fn is_file(&self, path: &Path) -> bool;
}
pub fn pending_shell_quote(arg: &str) -> String {
    arg.into()
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingCommand {
    argv: Vec<String>,
}
impl PendingCommand {
    pub fn new(argv: &[&str]) -> Self {
        Self {
            argv: argv.iter().map(|s| (*s).into()).collect(),
        }
    }
    pub fn argv(&self) -> &[String] {
        &self.argv
    }
    pub fn text(&self) -> String {
        String::new()
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingEntry {
    id: String,
    project: String,
    item: Option<String>,
    list: Option<&'static str>,
    reason: String,
    phase: Option<Phase>,
    attempt: Option<u32>,
    why: String,
    action: &'static str,
    next: String,
    command: Option<PendingCommand>,
    wrong_test: Option<String>,
    branches: Vec<String>,
    item_file: Option<PathBuf>,
    journal: Option<PathBuf>,
    log: Option<PathBuf>,
    worktree: Option<PathBuf>,
    wrong_test_report: Option<PathBuf>,
}
impl PendingEntry {
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn project(&self) -> &str {
        &self.project
    }
    pub fn item(&self) -> Option<&str> {
        self.item.as_deref()
    }
    pub fn list(&self) -> Option<&'static str> {
        self.list
    }
    pub fn reason(&self) -> &str {
        &self.reason
    }
    pub fn phase(&self) -> Option<Phase> {
        self.phase
    }
    pub fn attempt(&self) -> Option<u32> {
        self.attempt
    }
    pub fn why(&self) -> &str {
        &self.why
    }
    pub fn action(&self) -> &'static str {
        self.action
    }
    pub fn next(&self) -> &str {
        &self.next
    }
    pub fn command(&self) -> Option<&PendingCommand> {
        self.command.as_ref()
    }
    pub fn wrong_test(&self) -> Option<&str> {
        self.wrong_test.as_deref()
    }
    pub fn branches(&self) -> &[String] {
        &self.branches
    }
    pub fn item_file(&self) -> Option<&Path> {
        self.item_file.as_deref()
    }
    pub fn journal(&self) -> Option<&Path> {
        self.journal.as_deref()
    }
    pub fn log(&self) -> Option<&Path> {
        self.log.as_deref()
    }
    pub fn worktree(&self) -> Option<&Path> {
        self.worktree.as_deref()
    }
    pub fn wrong_test_report(&self) -> Option<&Path> {
        self.wrong_test_report.as_deref()
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingView {
    file: PathBuf,
    entries: Vec<PendingEntry>,
}
impl PendingView {
    pub fn file(&self) -> &Path {
        &self.file
    }
    pub fn entries(&self) -> &[PendingEntry] {
        &self.entries
    }
}
impl fmt::Display for PendingView {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Ok(())
    }
}
pub fn pending_view(
    spec: &QueueSpec,
    _view: &StatusView,
    _evidence: &dyn PendingEvidence,
    _program: &Path,
) -> PendingView {
    PendingView {
        file: spec.file().into(),
        entries: vec![],
    }
}
