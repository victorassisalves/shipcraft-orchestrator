//! Item 017 RED: data contracts and deliberately failing entry point.
use crate::*;
use std::path::{Path, PathBuf};
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeEntry {
    path: PathBuf,
    head: Option<Sha>,
    branch: Option<String>,
    prunable: bool,
    locked: Option<String>,
}
impl WorktreeEntry {
    pub fn new(path: &Path) -> Self {
        Self {
            path: path.into(),
            head: None,
            branch: None,
            prunable: false,
            locked: None,
        }
    }
    pub fn with_head(mut self, head: Sha) -> Self {
        self.head = Some(head);
        self
    }
    pub fn with_branch(mut self, branch: &str) -> Self {
        self.branch = Some(branch.into());
        self
    }
    pub fn with_prunable(mut self) -> Self {
        self.prunable = true;
        self
    }
    pub fn with_locked(mut self, reason: &str) -> Self {
        self.locked = Some(reason.into());
        self
    }
    pub fn path(&self) -> &Path {
        &self.path
    }
    pub fn head(&self) -> Option<Sha> {
        self.head
    }
    pub fn branch(&self) -> Option<&str> {
        self.branch.as_deref()
    }
    pub fn prunable(&self) -> bool {
        self.prunable
    }
    pub fn locked(&self) -> Option<&str> {
        self.locked.as_deref()
    }
}
pub trait Worktrees {
    fn list(&self) -> Result<Vec<WorktreeEntry>, ToolError>;
    fn add(&self, path: &Path, branch: &str, from: Option<&str>) -> Result<(), ToolError>;
    fn remove(&self, path: &Path) -> Result<(), ToolError>;
    fn worktree_git_dir(&self, path: &Path) -> Result<PathBuf, ToolError>;
    fn delete_branch(&self, branch: &str, at: &Sha) -> Result<(), ToolError>;
    fn holds(&self, branch: &str, path: &str) -> Result<bool, ToolError>;
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckoutRun {
    dir: String,
    item: String,
    base: String,
    isolated: bool,
}
impl CheckoutRun {
    pub fn dir(&self) -> &str {
        &self.dir
    }
    pub fn item(&self) -> &str {
        &self.item
    }
    pub fn base(&self) -> &str {
        &self.base
    }
    pub fn isolated(&self) -> bool {
        self.isolated
    }
}
pub trait ItemCheckout {
    fn run(&self, run: &CheckoutRun, progress: &mut dyn FnMut(&str)) -> Result<ItemRun, Refusal>;
}
#[allow(dead_code)]
pub struct WorktreePorts<'a> {
    items: &'a dyn ItemSource,
    vcs: &'a dyn VcsRead,
    trees: &'a dyn Worktrees,
    lock: &'a dyn RunLock,
    wall: &'a dyn WallClock,
    checkout: &'a dyn ItemCheckout,
}
impl<'a> WorktreePorts<'a> {
    pub fn new(
        items: &'a dyn ItemSource,
        vcs: &'a dyn VcsRead,
        trees: &'a dyn Worktrees,
        lock: &'a dyn RunLock,
        wall: &'a dyn WallClock,
        checkout: &'a dyn ItemCheckout,
    ) -> Self {
        Self {
            items,
            vcs,
            trees,
            lock,
            wall,
            checkout,
        }
    }
}
pub fn run_in_worktree(
    _project: &str,
    _item: &str,
    _base: &str,
    _ports: &WorktreePorts<'_>,
    _progress: &mut dyn FnMut(&str),
) -> Result<ItemRun, Refusal> {
    Err(Refusal::new("orq", "stub", "stub", "stub"))
}
