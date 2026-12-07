use orq_core::{Areas, ItemLockState, ItemLockTake, ItemLocks, Timestamp, ToolError};
use std::path::{Path, PathBuf};

pub struct ItemLockFiles {
    folder: PathBuf,
}
impl ItemLockFiles {
    pub fn new(folder: &Path) -> ItemLockFiles {
        Self {
            folder: folder.into(),
        }
    }
    pub fn folder(&self) -> &Path {
        &self.folder
    }
}
impl ItemLocks for ItemLockFiles {
    fn take(
        &self,
        _project: &str,
        _id: &str,
        _areas: &Areas,
        _since: Timestamp,
    ) -> Result<ItemLockTake, ToolError> {
        Err(ToolError::Failed {
            what: "item lock".into(),
            detail: "stub".into(),
        })
    }
    fn probe(&self, _project: &str, _id: &str) -> Result<Option<ItemLockState>, ToolError> {
        Err(ToolError::Failed {
            what: "item lock".into(),
            detail: "stub".into(),
        })
    }
}
