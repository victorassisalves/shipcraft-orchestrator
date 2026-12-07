//! Item 022: queue values and RED stubs.
use crate::{JournalRow, Phase};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum QueueList {
    Now,
    Next,
    Later,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueEntry {
    project: String,
    item: String,
    list: QueueList,
}
impl QueueEntry {
    pub fn new(project: &str, item: &str, list: QueueList) -> Self {
        Self {
            project: project.into(),
            item: item.into(),
            list,
        }
    }
    pub fn project(&self) -> &str {
        &self.project
    }
    pub fn item(&self) -> &str {
        &self.item
    }
    pub fn list(&self) -> QueueList {
        self.list
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueProject {
    name: String,
    wip: u32,
}
impl QueueProject {
    pub fn new(name: &str, wip: u32) -> Self {
        Self {
            name: name.into(),
            wip,
        }
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn wip(&self) -> u32 {
        self.wip
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueueLimits {
    wip: u32,
    sessions: u32,
    runners: u32,
}
impl QueueLimits {
    pub fn new(wip: u32, sessions: u32, runners: u32) -> Self {
        Self {
            wip,
            sessions,
            runners,
        }
    }
    pub fn wip(&self) -> u32 {
        self.wip
    }
    pub fn sessions(&self) -> u32 {
        self.sessions
    }
    pub fn runners(&self) -> u32 {
        self.runners
    }
}
impl Default for QueueLimits {
    fn default() -> Self {
        Self::new(2, 2, 1)
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Areas {
    names: Vec<String>,
}
impl Areas {
    pub fn whole() -> Self {
        Self { names: Vec::new() }
    }
    pub fn named(names: &[&str]) -> Self {
        let mut names: Vec<String> = names
            .iter()
            .filter(|name| !name.is_empty())
            .map(|name| (*name).into())
            .collect();
        if names.iter().any(|name| name == "*") {
            return Self::whole();
        }
        names.sort();
        names.dedup();
        Self { names }
    }
    pub fn is_whole(&self) -> bool {
        self.names.is_empty()
    }
    pub fn names(&self) -> &[String] {
        &self.names
    }
    pub fn shared_with(&self, _other: &Areas) -> Option<String> {
        None
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct ItemFacts {
    id: String,
    worktree: bool,
    old_layout: bool,
    branch: bool,
    item_lock: bool,
    run_lock: bool,
    recorded_areas: Option<Areas>,
    areas: Areas,
    rows: Vec<JournalRow>,
}
impl ItemFacts {
    pub fn new(id: &str) -> Self {
        Self {
            id: id.into(),
            worktree: false,
            old_layout: false,
            branch: false,
            item_lock: false,
            run_lock: false,
            recorded_areas: None,
            areas: Areas::whole(),
            rows: Vec::new(),
        }
    }
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn with_worktree(mut self) -> Self {
        self.worktree = true;
        self
    }
    pub fn with_old_layout(mut self) -> Self {
        self.old_layout = true;
        self
    }
    pub fn with_branch(mut self) -> Self {
        self.branch = true;
        self
    }
    pub fn with_item_lock(mut self) -> Self {
        self.item_lock = true;
        self
    }
    pub fn with_run_lock(mut self) -> Self {
        self.run_lock = true;
        self
    }
    pub fn with_recorded_areas(mut self, areas: Areas) -> Self {
        self.recorded_areas = Some(areas);
        self
    }
    pub fn with_areas(mut self, areas: Areas) -> Self {
        self.areas = areas;
        self
    }
    pub fn with_rows(mut self, rows: &[JournalRow]) -> Self {
        self.rows = rows
            .iter()
            .filter(|row| row.key().item() == self.id)
            .cloned()
            .collect();
        self
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct ProjectFacts {
    project: String,
    stale_base: bool,
    items: Vec<ItemFacts>,
}
impl ProjectFacts {
    pub fn new(project: &str) -> Self {
        Self {
            project: project.into(),
            stale_base: false,
            items: Vec::new(),
        }
    }
    pub fn project(&self) -> &str {
        &self.project
    }
    pub fn with_stale_base(mut self) -> Self {
        self.stale_base = true;
        self
    }
    pub fn with_item(mut self, item: ItemFacts) -> Self {
        self.items.push(item);
        self
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum StartKind {
    Fresh,
    Resume,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueStart {
    project: String,
    item: String,
    kind: StartKind,
    areas: Areas,
}
impl QueueStart {
    pub fn new(project: &str, item: &str, kind: StartKind, areas: Areas) -> Self {
        Self {
            project: project.into(),
            item: item.into(),
            kind,
            areas,
        }
    }
    pub fn project(&self) -> &str {
        &self.project
    }
    pub fn item(&self) -> &str {
        &self.item
    }
    pub fn kind(&self) -> StartKind {
        self.kind
    }
    pub fn areas(&self) -> &Areas {
        &self.areas
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartedHere {
    start: QueueStart,
    alive: bool,
}
impl StartedHere {
    pub fn new(start: QueueStart, alive: bool) -> Self {
        Self { start, alive }
    }
    pub fn start(&self) -> &QueueStart {
        &self.start
    }
    pub fn alive(&self) -> bool {
        self.alive
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum WaitReason {
    UnknownProject,
    NoFacts,
    NotInNow,
    StartedAlready,
    StaleBase,
    AreaHeld { holder: String, area: String },
    ProjectLimit { used: u32, allowed: u32 },
    OverallLimit { used: u32, allowed: u32 },
}
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum PersonReason {
    Refused(Phase),
    Failed(Phase),
    WrongTest(Phase),
    OkEnd(Phase),
    TwoInterrupts(Phase),
    NoRows,
    BranchExists,
    OldLayout,
}
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum EntryState {
    Running,
    CanStart(StartKind),
    Waits(WaitReason),
    WaitsForPerson(PersonReason),
    Done,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedEntry {
    entry: QueueEntry,
    state: EntryState,
}
impl PlannedEntry {
    pub fn new(entry: QueueEntry, state: EntryState) -> Self {
        Self { entry, state }
    }
    pub fn entry(&self) -> &QueueEntry {
        &self.entry
    }
    pub fn state(&self) -> &EntryState {
        &self.state
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct QueuePlan {
    starts: Vec<QueueStart>,
    entries: Vec<PlannedEntry>,
    in_progress: Vec<(String, String)>,
}
impl QueuePlan {
    pub fn starts(&self) -> &[QueueStart] {
        &self.starts
    }
    pub fn entries(&self) -> &[PlannedEntry] {
        &self.entries
    }
    pub fn in_progress(&self) -> &[(String, String)] {
        &self.in_progress
    }
}

pub fn plan_queue(
    _entries: &[QueueEntry],
    _projects: &[QueueProject],
    _facts: &[ProjectFacts],
    _limits: &QueueLimits,
    _started_here: &[StartedHere],
) -> QueuePlan {
    QueuePlan::default()
}
