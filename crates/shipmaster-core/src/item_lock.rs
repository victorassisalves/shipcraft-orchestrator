use crate::{Areas, Clock, Refusal, Timestamp, ToolError, WallClock};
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
    /// Item 098: the step `holder` recorded beside the lock of `project`'s item `id`;
    /// `None` when none is recorded, it cannot be read, or another pid wrote it.
    fn step(&self, _project: &str, _id: &str, _holder: &ItemHolder) -> Option<crate::RunStep> {
        None
    }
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
    take_item_lock_with(locks, clock, project, id, areas, &|| since)
}

/// The tries both `take_item_lock` and `take_item_lock_now` make; `since` gives each try's.
fn take_item_lock_with(
    locks: &dyn ItemLocks,
    clock: &dyn Clock,
    project: &str,
    id: &str,
    areas: &Areas,
    since: &dyn Fn() -> Timestamp,
) -> Result<ItemLockGuard, Refusal> {
    let p = project.escape_debug().to_string();
    let i = id.escape_debug().to_string();
    let shown = |path: &Path| path.display().to_string().escape_debug().to_string();
    let mut last: Option<ItemHolder> = None;
    let mut n = 0;
    loop {
        n += 1;
        let final_try = n >= ITEM_LOCK_TRIES;
        let previous = last.take();
        match locks.take(project, id, areas, since()) {
            Ok(ItemLockTake::Taken(guard)) => return Ok(guard),
            Ok(ItemLockTake::Held {
                path,
                holder: Some(h),
            }) => {
                if final_try || previous.as_ref() == Some(&h) {
                    let pid = h.pid();
                    return Err(Refusal::new(
                        "shipmaster",
                        &format!(
                            "another shipmaster run holds item {i} of project {p} (pid {pid}, since {})",
                            h.since()
                        ),
                        &format!(
                            "one shipmaster run --queue per item; it holds the item lock {}",
                            shown(&path)
                        ),
                        &format!(
                            "wait for that run to end, or, if pid {pid} is still that shipmaster run \
                             (ps -p {pid}), stop it with kill -INT {pid} (it stops its session \
                             and records the attempt as interrupted), then run shipmaster run again"
                        ),
                    ));
                }
                last = Some(h);
            }
            Ok(ItemLockTake::Held { path, holder: None }) => {
                if final_try {
                    return Err(Refusal::new(
                        "shipmaster",
                        &format!("another shipmaster run holds item {i} of project {p}"),
                        &format!(
                            "one shipmaster run --queue per item; it holds the item lock {}, whose \
                             holder is not written yet or is not a line shipmaster wrote",
                            shown(&path)
                        ),
                        "wait for that run to end, then run shipmaster run again",
                    ));
                }
            }
            Ok(ItemLockTake::Read { path }) => {
                if final_try {
                    let path = shown(&path);
                    return Err(Refusal::new(
                        "shipmaster",
                        &format!("the item lock of item {i} of project {p} is busy"),
                        &format!(
                            "other processes read {path} at each of shipmaster's {ITEM_LOCK_TRIES} tries"
                        ),
                        &format!(
                            "find the process that holds a read lock on {path} (lsof lists the \
                             processes that have it open; a stopped shipmaster status is one), let it \
                             end, then run shipmaster run again"
                        ),
                    ));
                }
            }
            Err(e) => {
                let why = match &e {
                    ToolError::Failed { detail, .. } => detail.clone(),
                    ToolError::Refused(r) => r.what().to_string(),
                    other => format!("{other:?}"),
                };
                return Err(Refusal::new(
                    "shipmaster",
                    &format!("the item lock of item {i} of project {p} cannot be taken"),
                    &why,
                    "fix what the Why line says (shipmaster keeps its item locks in the items folder \
                     next to the queue file), then run shipmaster run again",
                ));
            }
        }
        clock.sleep(ITEM_LOCK_POLL);
    }
}

/// Item 071: takes the item lock as `take_item_lock` does, with the holder's `since` read from
/// `wall` at each try, right before that try's take.
pub fn take_item_lock_now(
    locks: &dyn ItemLocks,
    clock: &dyn Clock,
    wall: &dyn WallClock,
    project: &str,
    id: &str,
    areas: &Areas,
) -> Result<ItemLockGuard, Refusal> {
    take_item_lock_with(locks, clock, project, id, areas, &|| wall.now())
}
