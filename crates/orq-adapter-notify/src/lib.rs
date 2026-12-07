//! Adapter: runs a person's program through the Notifier port (ADR-004).
use orq_core::{Notice, Notifier, ToolError};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;
pub const NOTIFY_TIMEOUT: Duration = Duration::from_secs(10);
#[derive(Debug, Clone)]
pub struct CommandNotifier {
    program: PathBuf,
    timeout: Duration,
    #[allow(dead_code)]
    stop_state: Arc<Mutex<bool>>,
}
impl CommandNotifier {
    pub fn new(_program: &Path) -> Result<Self, ToolError> {
        Err(stub())
    }
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }
    pub fn program(&self) -> &Path {
        &self.program
    }
    pub fn stop(&self) {}
}
impl Notifier for CommandNotifier {
    fn notify(&self, _notice: &Notice) -> Result<(), ToolError> {
        Err(stub())
    }
}
fn stub() -> ToolError {
    ToolError::Failed {
        what: "stub".into(),
        detail: "stub".into(),
    }
}
