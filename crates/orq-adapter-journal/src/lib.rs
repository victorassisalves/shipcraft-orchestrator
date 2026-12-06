//! Attempt journal and checkout lock; item 012 RED stubs.
use orq_core::{Journal, JournalRead, JournalRow, RunHolder, RunLock, Timestamp, ToolError};
use std::path::Path;
#[derive(Default)]
pub struct JournalFiles {
    _private: (),
}
impl JournalFiles {
    pub fn new() -> JournalFiles {
        Self::default()
    }
    pub fn end_open_attempt(&self, _at: Timestamp) -> bool {
        false
    }
}
fn stub() -> ToolError {
    ToolError::Failed {
        what: "stub".into(),
        detail: "stub".into(),
    }
}
impl Journal for JournalFiles {
    fn open(&self, _common_dir: &Path) -> Result<JournalRead, ToolError> {
        Err(stub())
    }
    fn append(&self, _row: &JournalRow) -> Result<(), ToolError> {
        Err(stub())
    }
}
impl RunLock for JournalFiles {
    fn acquire(
        &self,
        _git_dir: &Path,
        _item: &str,
        _since: Timestamp,
    ) -> Result<Option<RunHolder>, ToolError> {
        Err(stub())
    }
    fn release(&self) {}
}
