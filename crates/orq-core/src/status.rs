//! Item 028: read-only queue status ports and view.
use crate::*;
use std::fmt;
use std::path::{Path, PathBuf};
pub const STATUS_SCHEMA: &str = "orq-status";
pub const STATUS_VERSION: u32 = 1;
pub trait RunLockProbe {
    fn probe_run_lock(&self, git_dir: &Path) -> Result<Option<RunHolder>, ToolError>;
}
pub trait ItemBranches {
    fn item_branches(&self) -> Result<Vec<String>, ToolError>;
}
pub trait ProjectGit: VcsRead + Worktrees + VcsDirs + ItemBranches {}
impl<T: VcsRead + Worktrees + VcsDirs + ItemBranches> ProjectGit for T {}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlotState {
    state: &'static str,
    pid: Option<u32>,
    alive: Option<&'static str>,
    session_dir: Option<String>,
    detail: Option<String>,
    path: Option<PathBuf>,
}
impl SlotState {
    pub fn free() -> Self {
        Self {
            state: "free",
            pid: None,
            alive: None,
            session_dir: None,
            detail: None,
            path: None,
        }
    }
    pub fn held(pid: Option<u32>) -> Self {
        Self {
            state: "held",
            pid,
            ..Self::free()
        }
    }
    pub fn orphan_group(pid: u32) -> Self {
        Self {
            state: "orphan",
            pid: Some(pid),
            alive: Some("group"),
            ..Self::free()
        }
    }
    pub fn orphan_session(pid: u32) -> Self {
        Self {
            state: "orphan",
            pid: Some(pid),
            alive: Some("session"),
            ..Self::free()
        }
    }
    pub fn unjudged(detail: &str) -> Self {
        Self {
            state: "unjudged",
            detail: Some(detail.into()),
            ..Self::free()
        }
    }
    pub fn with_session_dir(mut self, dir: &str) -> Self {
        self.session_dir = Some(dir.into());
        self
    }
    pub fn with_path(mut self, path: &Path) -> Self {
        self.path = Some(path.into());
        self
    }
    pub fn name(&self) -> &'static str {
        self.state
    }
    pub fn pid(&self) -> Option<u32> {
        self.pid
    }
    pub fn alive(&self) -> Option<&'static str> {
        self.alive
    }
    pub fn session_dir(&self) -> Option<&str> {
        self.session_dir.as_deref()
    }
    pub fn detail(&self) -> Option<&str> {
        self.detail.as_deref()
    }
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }
}
pub trait SlotProbe {
    fn probe_slot(&self, kind: SlotKind, index: u32) -> SlotState;
}
pub fn held_areas(
    item_lock: Option<&ItemLockState>,
    run_lock: bool,
    rows: &[JournalRow],
) -> Option<Areas> {
    let _ = (item_lock, run_lock, rows);
    None
}
pub fn plan_queue_failing_closed(
    entries: &[QueueEntry],
    projects: &[QueueProject],
    facts: &[ProjectFacts],
    limits: &QueueLimits,
    started_here: &[StartedHere],
    unread: bool,
) -> QueuePlan {
    let _ = (facts, unread);
    plan_queue(entries, projects, &[], limits, started_here)
}
#[allow(dead_code)]
pub struct StatusPorts<'a> {
    git: &'a dyn ProjectGit,
    journal: &'a dyn JournalReader,
    run_locks: &'a dyn RunLockProbe,
    item_locks: &'a dyn ItemLocks,
    items: &'a dyn ItemSource,
}
impl<'a> StatusPorts<'a> {
    pub fn new(
        git: &'a dyn ProjectGit,
        journal: &'a dyn JournalReader,
        run_locks: &'a dyn RunLockProbe,
        item_locks: &'a dyn ItemLocks,
        items: &'a dyn ItemSource,
    ) -> Self {
        Self {
            git,
            journal,
            run_locks,
            item_locks,
            items,
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct ItemStatus {
    id: String,
    areas: Areas,
    item_file_error: Option<String>,
    worktree: Option<PathBuf>,
    old_layout: bool,
    branches: Vec<String>,
    item_lock: Option<ItemLockState>,
    item_lock_error: Option<String>,
    run_lock: Option<RunHolder>,
    run_lock_error: Option<String>,
    held_areas: Option<Areas>,
    rows: Vec<JournalRow>,
}
impl ItemStatus {
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn areas(&self) -> &Areas {
        &self.areas
    }
    pub fn item_file_error(&self) -> Option<&str> {
        self.item_file_error.as_deref()
    }
    pub fn worktree(&self) -> Option<&Path> {
        self.worktree.as_deref()
    }
    pub fn old_layout(&self) -> bool {
        self.old_layout
    }
    pub fn branches(&self) -> &[String] {
        &self.branches
    }
    pub fn item_lock(&self) -> Option<&ItemLockState> {
        self.item_lock.as_ref()
    }
    pub fn item_lock_error(&self) -> Option<&str> {
        self.item_lock_error.as_deref()
    }
    pub fn run_lock(&self) -> Option<&RunHolder> {
        self.run_lock.as_ref()
    }
    pub fn run_lock_error(&self) -> Option<&str> {
        self.run_lock_error.as_deref()
    }
    pub fn held_areas(&self) -> Option<&Areas> {
        self.held_areas.as_ref()
    }
    pub fn rows(&self) -> &[JournalRow] {
        &self.rows
    }
    pub fn facts(&self) -> ItemFacts {
        ItemFacts::new(&self.id)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct ProjectView {
    name: String,
    path: PathBuf,
    wip: u32,
    problem: Option<String>,
    items: Vec<ItemStatus>,
}
impl ProjectView {
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn path(&self) -> &Path {
        &self.path
    }
    pub fn wip(&self) -> u32 {
        self.wip
    }
    pub fn problem(&self) -> Option<&str> {
        self.problem.as_deref()
    }
    pub fn items(&self) -> &[ItemStatus] {
        &self.items
    }
    pub fn facts(&self) -> Option<ProjectFacts> {
        None
    }
}
pub fn gather_project(
    project: &QueueProject,
    _ids: &[&str],
    _ports: &StatusPorts<'_>,
) -> ProjectView {
    ProjectView {
        name: project.name().into(),
        path: project.path().unwrap_or(Path::new("")).into(),
        wip: project.wip(),
        problem: Some("stub".into()),
        items: vec![],
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusEntry {
    entry: QueueEntry,
    word: &'static str,
    start: Option<&'static str>,
    reason: Option<&'static str>,
    phase: Option<Phase>,
    holder: Option<String>,
    area: Option<String>,
    text: String,
}
impl StatusEntry {
    pub fn entry(&self) -> &QueueEntry {
        &self.entry
    }
    pub fn word(&self) -> &'static str {
        self.word
    }
    pub fn start(&self) -> Option<&'static str> {
        self.start
    }
    pub fn reason(&self) -> Option<&'static str> {
        self.reason
    }
    pub fn phase(&self) -> Option<Phase> {
        self.phase
    }
    pub fn holder(&self) -> Option<&str> {
        self.holder.as_deref()
    }
    pub fn area(&self) -> Option<&str> {
        self.area.as_deref()
    }
    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn list(&self) -> &'static str {
        match self.entry.list() {
            QueueList::Now => "now",
            QueueList::Next => "next",
            QueueList::Later => "later",
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct StatusView {
    file: PathBuf,
    limits: QueueLimits,
    projects: Vec<ProjectView>,
    entries: Vec<StatusEntry>,
    in_progress: Vec<(String, String)>,
    sessions: Vec<SlotState>,
    runners: Vec<SlotState>,
}
impl StatusView {
    pub fn file(&self) -> &Path {
        &self.file
    }
    pub fn limits(&self) -> QueueLimits {
        self.limits
    }
    pub fn projects(&self) -> &[ProjectView] {
        &self.projects
    }
    pub fn entries(&self) -> &[StatusEntry] {
        &self.entries
    }
    pub fn in_progress(&self) -> &[(String, String)] {
        &self.in_progress
    }
    pub fn folder(&self) -> PathBuf {
        let mut p = self.file.as_os_str().to_owned();
        p.push(".orq");
        p.into()
    }
    pub fn wip_used(&self) -> Option<u32> {
        None
    }
    pub fn project_wip_used(&self, _name: &str) -> Option<u32> {
        None
    }
    pub fn slots(&self, kind: SlotKind) -> &[SlotState] {
        match kind {
            SlotKind::Session => &self.sessions,
            SlotKind::Runner => &self.runners,
        }
    }
    pub fn slots_used(&self, _kind: SlotKind) -> u32 {
        0
    }
}
impl fmt::Display for StatusView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("stub")
    }
}
pub fn status_view(
    spec: &QueueSpec,
    projects: &[ProjectView],
    sessions: &[SlotState],
    runners: &[SlotState],
) -> StatusView {
    StatusView {
        file: spec.file().into(),
        limits: spec.limits(),
        projects: projects.into(),
        entries: vec![],
        in_progress: vec![],
        sessions: sessions.into(),
        runners: runners.into(),
    }
}
