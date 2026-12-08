//! Child process port RED stub, item 030.
use orq_core::{ChildExit, ChildRequest, Children, ToolError};
use std::path::{Path, PathBuf};
pub struct ChildProcesses {
    program: PathBuf,
}
impl ChildProcesses {
    pub fn new(program: &Path) -> Self {
        Self {
            program: program.into(),
        }
    }
    pub fn program(&self) -> &Path {
        &self.program
    }
}
impl Children for ChildProcesses {
    fn spawn(&self, _request: &ChildRequest) -> Result<u32, ToolError> {
        Err(ToolError::Failed {
            what: "child".into(),
            detail: "stub".into(),
        })
    }
    fn try_wait(&self, _pid: u32) -> Result<Option<ChildExit>, ToolError> {
        Err(ToolError::Failed {
            what: "child".into(),
            detail: "stub".into(),
        })
    }
}
