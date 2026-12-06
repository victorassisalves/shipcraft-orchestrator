use orq_core::{CommitStatus, Hosting, PullRequest, Sha, ToolError};
use std::path::Path;
pub struct GhCli {
    _private: (),
}
impl GhCli {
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
impl Hosting for GhCli {
    fn pull_request(&self, _branch: &str) -> Result<Option<PullRequest>, ToolError> {
        Err(ToolError::Failed {
            what: "stub".into(),
            detail: "stub".into(),
        })
    }
    fn pull_request_number(&self, _number: u64) -> Result<PullRequest, ToolError> {
        Err(ToolError::Failed {
            what: "stub".into(),
            detail: "stub".into(),
        })
    }
    fn statuses(&self, _commit: &Sha) -> Result<Vec<CommitStatus>, ToolError> {
        Err(ToolError::Failed {
            what: "stub".into(),
            detail: "stub".into(),
        })
    }
}
