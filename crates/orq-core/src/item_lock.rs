use crate::{Areas, Clock, Refusal, Timestamp, ToolError};
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const ITEM_LOCK_POLL: Duration = Duration::from_millis(50);
pub const ITEM_LOCK_TRIES: u32 = 20;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemHolder {
    pid: u32,
    project: String,
    id: String,
    areas: Areas,
    since: Timestamp,
}
impl ItemHolder {
    pub fn new(pid: u32, project: &str, id: &str, areas: Areas, since: Timestamp) -> ItemHolder {
        Self {
            pid,
            project: project.into(),
            id: id.into(),
            areas,
            since,
        }
    }
    pub fn pid(&self) -> u32 {
        self.pid
    }
    pub fn project(&self) -> &str {
        &self.project
    }
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn areas(&self) -> &Areas {
        &self.areas
    }
    pub fn since(&self) -> Timestamp {
        self.since
    }
}

pub struct ItemLockGuard {
    path: PathBuf,
    release: Option<Box<dyn FnOnce() + Send>>,
}
impl ItemLockGuard {
    pub fn new(path: &Path, release: Box<dyn FnOnce() + Send>) -> ItemLockGuard {
        Self {
            path: path.into(),
            release: Some(release),
        }
    }
    pub fn path(&self) -> &Path {
        &self.path
    }
}
impl Drop for ItemLockGuard {
    fn drop(&mut self) {
        if let Some(release) = self.release.take() {
            release();
        }
    }
}
impl std::fmt::Debug for ItemLockGuard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ItemLockGuard")
            .field("path", &self.path)
            .finish_non_exhaustive()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemLockState {
    held: bool,
    holder: Option<ItemHolder>,
}
impl ItemLockState {
    pub fn new(held: bool, holder: Option<ItemHolder>) -> ItemLockState {
        Self { held, holder }
    }
    pub fn held(&self) -> bool {
        self.held
    }
    pub fn holder(&self) -> Option<&ItemHolder> {
        self.holder.as_ref()
    }
}

#[derive(Debug)]
pub enum ItemLockTake {
    Taken(ItemLockGuard),
    Held {
        path: PathBuf,
        holder: Option<ItemHolder>,
    },
    Read {
        path: PathBuf,
    },
}
pub trait ItemLocks {
    fn take(
        &self,
        project: &str,
        id: &str,
        areas: &Areas,
        since: Timestamp,
    ) -> Result<ItemLockTake, ToolError>;
    fn probe(&self, project: &str, id: &str) -> Result<Option<ItemLockState>, ToolError>;
}

pub fn take_item_lock(
    locks: &dyn ItemLocks,
    clock: &dyn Clock,
    project: &str,
    id: &str,
    areas: &Areas,
    since: Timestamp,
) -> Result<ItemLockGuard, Refusal> {
    let _ = (locks, clock, project, id, areas, since);
    Err(Refusal::new("orq", "stub", "stub", "stub"))
}
