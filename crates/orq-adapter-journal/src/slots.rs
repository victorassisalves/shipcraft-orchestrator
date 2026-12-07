use orq_core::{SessionProbe, SlotGuard, SlotKind, Slots, ToolError};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Slot files beside a queue file.
pub struct SlotFiles {
    folder: PathBuf,
    _probe: Arc<dyn SessionProbe + Send + Sync>,
}
impl SlotFiles {
    pub fn new(folder: &Path, probe: Arc<dyn SessionProbe + Send + Sync>) -> Self {
        Self {
            folder: folder.into(),
            _probe: probe,
        }
    }
    pub fn folder(&self) -> &Path {
        &self.folder
    }
}
impl Slots for SlotFiles {
    fn try_take(
        &self,
        _kind: SlotKind,
        _limit: u32,
        _session_dir: &Path,
    ) -> Result<Option<SlotGuard>, ToolError> {
        Err(ToolError::Failed {
            what: "slot".into(),
            detail: "stub".into(),
        })
    }
}
