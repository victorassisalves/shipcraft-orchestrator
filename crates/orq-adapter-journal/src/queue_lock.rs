//! Queue lock port RED stub, item 030.
use orq_core::{QueueLock, QueueLockTake, Timestamp, ToolError};
use std::path::{Path, PathBuf};
pub struct QueueLockFile {
    folder: PathBuf,
}
impl QueueLockFile {
    pub fn new(folder: &Path) -> Self {
        Self {
            folder: folder.into(),
        }
    }
    pub fn folder(&self) -> &Path {
        &self.folder
    }
}
impl QueueLock for QueueLockFile {
    fn take(&self, _since: Timestamp) -> Result<QueueLockTake, ToolError> {
        Err(ToolError::Failed {
            what: "queue lock".into(),
            detail: "stub".into(),
        })
    }
}
