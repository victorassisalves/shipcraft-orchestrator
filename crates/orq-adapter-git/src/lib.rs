//! Git adapter: compile-only stubs for item 006.
use orq_core::{ToolError, VcsRead, VcsWrite};
use std::path::{Path, PathBuf};
pub struct GitCli {
    _private: (),
}
impl GitCli {
    pub fn new(_project: &Path) -> Self {
        Self { _private: () }
    }
    pub fn with_program(_project: &Path, _program: &Path) -> Self {
        Self { _private: () }
    }
    pub fn with_environment(self, _vars: &[(&str, &str)]) -> Self {
        self
    }
}
impl VcsRead for GitCli {
    fn root(&self) -> Result<PathBuf, ToolError> {
        todo!("item 006 RED stub")
    }
    fn current_branch(&self) -> Result<String, ToolError> {
        todo!("item 006 RED stub")
    }
    fn branch_exists(&self, _name: &str) -> Result<bool, ToolError> {
        todo!("item 006 RED stub")
    }
    fn changed_paths(&self) -> Result<Vec<String>, ToolError> {
        todo!("item 006 RED stub")
    }
    fn changed_since(&self, _base: &str) -> Result<Vec<String>, ToolError> {
        todo!("item 006 RED stub")
    }
    fn is_committed(&self, _path: &str) -> Result<bool, ToolError> {
        todo!("item 006 RED stub")
    }
}
impl VcsWrite for GitCli {
    fn create_branch(&self, _name: &str) -> Result<(), ToolError> {
        todo!("item 006 RED stub")
    }
    fn stage_all(&self) -> Result<(), ToolError> {
        todo!("item 006 RED stub")
    }
    fn commit(&self, _message: &str) -> Result<(), ToolError> {
        todo!("item 006 RED stub")
    }
}
