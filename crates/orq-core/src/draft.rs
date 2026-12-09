//! Item 049 RED stubs.
use crate::{GreenPorts, PhasePrompt, SessionEnd, SessionRequest, ToolError};
use std::{
    fmt,
    path::{Path, PathBuf},
};
pub const READINGS_FILE: &str = "orq-readings.md";

/// Item 049: the draft rules of a draft GREEN prompt, in order.
pub const DRAFT_LINES: [&str; 5] = [
    "Draft rules (item 049): you are the GREEN that starts beside the RED. The RED session writes this item's tests at the same time, in another checkout, and no RED commit exists yet.",
    "- Work in this checkout, a worktree at the commit the RED starts from. No lock and no locked test exist yet, and you read none: write the product code the item file and the interface ask for. You may prepare this checkout as the project does (install, build), never linking it to another checkout, and write tests to check your code; run only the tests of what you change, not the whole suite. The join drops every change at a path the RED's lock lists.",
    "- Do not commit, do not run shipcraft, do not change the item file or any submodule, and do not read or change any other checkout of this repository. The brief's steps that need a RED commit or a lock (start from the RED commit, run the locked tests, report a wrong test, commit) are for the GREEN session that continues after the join, not for you.",
    "- Write each reading of the item file you had to choose in orq-readings.md at the top of this checkout, one per line, each starting with \"- \", and end with them as your report.",
    "- Leave every change uncommitted in this checkout. Once you have ended and the RED commit exists, orq lays your changes over it, and a new GREEN session continues there with your readings and the RED's report.",
];

/// Item 049: the line after every GREEN prompt of a `--draft` run that has no join note.
pub const RED_START_LINE: &str =
    "You start from the RED commit: this checkout is at it (item 049).";

pub trait DraftRunner {
    fn start(&self, request: &SessionRequest) -> Result<(), ToolError>;
    fn wait(&self) -> Result<SessionEnd, ToolError>;
    fn stop(&self);
}
pub trait DraftTree {
    fn main_checkout(&self) -> Result<PathBuf, ToolError>;
    fn add_detached(&self, path: &Path) -> Result<(), ToolError>;
    fn head_at(&self, path: &Path) -> Result<String, ToolError>;
    fn parents_at(&self, path: &Path) -> Result<Vec<String>, ToolError>;
    fn changed_at(&self, path: &Path) -> Result<Vec<String>, ToolError>;
    fn readings(&self, path: &Path) -> Result<Option<String>, ToolError>;
    fn stage_at(&self, path: &Path, start: &str) -> Result<Vec<String>, ToolError>;
    fn lay_over(
        &self,
        from: &Path,
        start: &str,
        to: &Path,
        excludes: &[String],
    ) -> Result<Vec<String>, ToolError>;
    fn remove_forced(&self, path: &Path) -> Result<(), ToolError>;
}
pub trait LockFiles {
    fn lock_files(&self, lock: &str) -> Result<Vec<String>, ToolError>;
}
pub fn join_paths(_changed: &[String], _protected: &[String]) -> (Vec<String>, Vec<String>) {
    (vec![], vec![])
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JoinNote {}
impl JoinNote {
    pub fn new(
        _joined: &[String],
        _conflicts: &[String],
        _left_out: &[String],
        _readings: Option<&str>,
        _red_report: Option<&str>,
    ) -> Self {
        Self {}
    }
}
impl fmt::Display for JoinNote {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Ok(())
    }
}
impl PhasePrompt {
    pub fn with_draft(self) -> Self {
        self
    }
}
impl<'a> GreenPorts<'a> {
    pub fn with_draft(
        self,
        _runner: &'a dyn DraftRunner,
        _tree: &'a dyn DraftTree,
        _locks: &'a dyn LockFiles,
    ) -> Self {
        self
    }
}
