//! Item 079: typed run reports and their pure state fold (RED stubs).
use crate::{FixReason, Sha};

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RunEvent {
    BranchCreated {
        branch: String,
        base: String,
    },
    Resuming {
        id: String,
        phase: String,
        branch: String,
    },
    GreenStarted {
        role: String,
    },
    PrStarted {
        title: String,
    },
    PrRead {
        number: u64,
        url: String,
        head: Sha,
    },
    FixStarted {
        role: String,
        reason: FixReason,
        round: u8,
        cap: u8,
        head: Sha,
    },
    FixCommitted {
        head: Sha,
    },
    SetAside {
        stash: Option<Sha>,
        report: String,
    },
    RedRepaired {
        lock: String,
        head: String,
    },
    Restored {
        stash: Sha,
    },
    WorktreeCreated {
        worktree: String,
        branch: String,
        base: Option<String>,
    },
    WorktreeReused {
        worktree: String,
        branch: String,
    },
    WorktreeLeft {
        worktree: String,
        removed: bool,
        line: String,
    },
    Line(String),
}
impl std::fmt::Display for RunEvent {
    fn fmt(&self, _f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Ok(())
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepairState {
    pub stash: Option<Sha>,
    pub report: String,
    pub repaired: Option<Sha>,
}
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RunState {
    _private: (),
}
impl RunState {
    pub fn apply(&mut self, _event: &RunEvent) {}
    pub fn branch(&self) -> Option<&str> {
        None
    }
    pub fn pr_stage(&self) -> Option<Option<(u64, &str)>> {
        None
    }
    pub fn fix_round(&self) -> Option<Sha> {
        None
    }
    pub fn repair(&self) -> Option<&RepairState> {
        None
    }
    pub fn worktree(&self) -> Option<(&str, &str)> {
        None
    }
}
