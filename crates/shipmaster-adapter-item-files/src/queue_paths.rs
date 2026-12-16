//! The person’s list of queue files (item 142).
use shipmaster_core::ToolError;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct QueuePaths {
    file: PathBuf,
}
impl QueuePaths {
    pub fn new(home: &Path) -> QueuePaths {
        Self {
            file: home.join(".shipmaster/queues"),
        }
    }
    pub fn file(&self) -> &Path {
        &self.file
    }
    pub fn add(&self, _queue: &Path) -> Result<bool, ToolError> {
        Ok(false)
    }
    pub fn read(&self) -> Result<Vec<PathBuf>, ToolError> {
        Ok(vec![])
    }
}
