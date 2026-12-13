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
    /// The JSON's `stale_base`: `not_checked`, `current` or `behind`.
    pub fn name(&self) -> &'static str {
        match self {
            BaseState::NoOrigin | BaseState::NotFetched => "not_checked",
            BaseState::Current => "current",
            BaseState::Behind(_) => "behind",
        }
    }
    /// Why it is `not_checked`: `no origin remote` or `origin/main was never fetched`.
    pub fn detail(&self) -> Option<&'static str> {
        match self {
            BaseState::NoOrigin => Some("no origin remote"),
            BaseState::NotFetched => Some("origin/main was never fetched"),
            BaseState::Current | BaseState::Behind(_) => None,
        }
    }
}

/// `1 commit`, else `<n> commits`.
pub(crate) fn commits(n: u32) -> String {
    if n == 1 {
        "1 commit".into()
    } else {
        format!("{n} commits")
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
