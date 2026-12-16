// Status is gathered through ports, as in pending_merged.rs.
use AttemptResult::{Failed, Ok as EndOk, Refused, WrongTest};
use Phase::{Green, Red};
use shipmaster_core::*;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};
fn t(delta: i64) -> Timestamp {
    Timestamp::from_unix_millis((1796565787120_i64 + delta).try_into().unwrap())
}
fn e(i: &str, p: Phase, n: u32, d: i64, r: AttemptResult) -> JournalRow {
    JournalRow::End(AttemptEnd::new(AttemptKey::new(i, p, n), t(d), r))
}
fn w(i: &str) -> PathBuf {
    PathBuf::from(format!("/w/p1.orq/item-{i}"))
}
struct Git {
    root: PathBuf,
    list: Vec<WorktreeEntry>,
    branches: Vec<String>,
}
impl VcsRead for Git {
    fn root(&self) -> Result<PathBuf, ToolError> {
        Ok(self.root.clone())
    }
    fn current_branch(&self) -> Result<String, ToolError> {
        panic!("unexpected current_branch")
    }
    fn branch_exists(&self, _: &str) -> Result<bool, ToolError> {
        panic!("unexpected branch_exists")
    }
    fn changed_paths(&self) -> Result<Vec<String>, ToolError> {
        panic!("unexpected changed_paths")
    }
    fn changed_since(&self, _: &str) -> Result<Vec<String>, ToolError> {
        panic!("unexpected changed_since")
    }
    fn is_committed(&self, _: &str) -> Result<bool, ToolError> {
        panic!("unexpected is_committed")
    }
}
impl VcsDirs for Git {
    fn git_dir(&self) -> Result<PathBuf, ToolError> {
        Ok(self.root.join(".git"))
    }
    fn common_dir(&self) -> Result<PathBuf, ToolError> {
        Ok(self.root.join(".git"))
    }
}
impl Worktrees for Git {
    fn list(&self) -> Result<Vec<WorktreeEntry>, ToolError> {
        Ok(self.list.clone())
    }
    fn worktree_git_dir(&self, p: &Path) -> Result<PathBuf, ToolError> {
        Ok(self
            .root
            .join(".git/worktrees")
            .join(p.file_name().unwrap()))
    }
    fn add(&self, _: &Path, _: &str, _: Option<&str>) -> Result<(), ToolError> {
        panic!("unexpected add")
    }
    fn remove(&self, _: &Path) -> Result<(), ToolError> {
        panic!("unexpected remove")
    }
    fn delete_branch(&self, _: &str, _: &Sha) -> Result<(), ToolError> {
        panic!("unexpected delete_branch")
    }
    fn holds(&self, _: &str, _: &str) -> Result<bool, ToolError> {
        panic!("unexpected holds")
    }
}
impl ItemBranches for Git {
    fn item_branches(&self) -> Result<Vec<String>, ToolError> {
        Ok(self.branches.clone())
    }
}
struct Journal {
    root: PathBuf,
    rows: Vec<JournalRow>,
}
impl JournalReader for Journal {
    fn read(&self, _: &Path) -> Result<Option<JournalRead>, ToolError> {
        Ok(Some(JournalRead::new(
            self.root.join(".git/orq/journal.jsonl").to_str().unwrap(),
            self.rows.clone(),
            vec![],
        )))
    }
}
struct Locks;
impl ItemLocks for Locks {
    fn take(&self, _: &str, _: &str, _: &Areas, _: Timestamp) -> Result<ItemLockTake, ToolError> {
        panic!("unexpected take")
    }
    fn probe(&self, _: &str, _: &str) -> Result<Option<ItemLockState>, ToolError> {
        Ok(None)
    }
}
struct Runs;
impl RunLockProbe for Runs {
    fn probe_run_lock(&self, _: &Path) -> Result<Option<RunHolder>, ToolError> {
        Ok(None)
    }
}
struct Items {
    items: BTreeMap<String, ItemSpec>,
}
impl ItemSource for Items {
    fn load(&self, i: &str) -> Result<ItemSpec, ItemError> {
        self.items
            .get(i)
            .cloned()
            .ok_or(ItemError::NotFound { item: i.into() })
    }
}
struct Fakes {
    git: Git,
    journal: Journal,
    items: Items,
    name: String,
}
impl Fakes {
    fn new(name: &str) -> Self {
        let root = PathBuf::from(format!("/w/{name}"));
        Self {
            git: Git {
                root: root.clone(),
                list: vec![WorktreeEntry::new(&root).with_branch("main")],
                branches: vec![],
            },
            journal: Journal { root, rows: vec![] },
            items: Items {
                items: BTreeMap::new(),
            },
            name: name.into(),
        }
    }
    fn ports(&self) -> StatusPorts<'_> {
        StatusPorts::new(&self.git, &self.journal, &Runs, &Locks, &self.items)
    }
    fn project(&self) -> QueueProject {
        QueueProject::new(&self.name, 2).with_path(&self.git.root)
    }
    fn item(&mut self, i: &str, areas: Areas) {
        self.items.items.insert(
            i.into(),
            ItemSpec::new(i, "w", Lane::Behavior, None).with_areas(areas),
        );
    }
    fn rows(&mut self, rows: Vec<JournalRow>) {
        self.journal.rows = rows;
    }
    fn list(&mut self, old: &str, ids: &[&str]) {
        self.git.list = vec![WorktreeEntry::new(&self.git.root).with_branch(old)];
        self.git.list.extend(
            ids.iter()
                .map(|i| WorktreeEntry::new(&w(i)).with_branch(&format!("item/{i}-w"))),
        );
    }
    fn branches(&mut self, b: &[&str]) {
        self.git.branches = b.iter().map(|s| (*s).into()).collect();
    }
}
fn now(p: &str, i: &str) -> QueueEntry {
    QueueEntry::new(p, i, QueueList::Now)
}
fn view(spec: &QueueSpec, projects: &[ProjectView]) -> StatusView {
    status_view(
        spec,
        projects,
        &[SlotState::free(), SlotState::free()],
        &[SlotState::free()],
    )
}
struct Stale;
impl BaseRead for Stale {
    fn base_state(&self, _: &str) -> Result<BaseState, ToolError> {
        Ok(BaseState::Behind(1))
    }
}
