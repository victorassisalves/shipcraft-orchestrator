//! The stale-base ports (item 031, ADR-004).
use crate::{QueueProject, ToolError};

pub const BASE_BRANCH: &str = "main";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum BaseState {
    NoOrigin,
    NotFetched,
    Current,
    Behind(u32),
}
impl BaseState {
    pub fn name(&self) -> &'static str {
        "stub"
    }
    pub fn detail(&self) -> Option<&'static str> {
        None
    }
}
/// Port: read the last fetched base, without writing. Never gains a required method.
pub trait BaseRead {
    fn base_state(&self, base: &str) -> Result<BaseState, ToolError>;
}
/// Port: fetch origin's base. Never gains a required method.
pub trait RemoteBase: BaseRead {
    fn fetch_base(&self, base: &str) -> Result<BaseState, ToolError>;
}
/// Port: fetch one queue project's base. Never gains a required method.
pub trait BaseFetch {
    fn fetch(&self, project: &QueueProject, base: &str) -> Result<BaseState, ToolError>;
}
