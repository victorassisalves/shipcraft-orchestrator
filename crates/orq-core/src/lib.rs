//! Core of the orchestrator: the item state machine, the scheduler and the ports.
//!
//! This crate knows nothing about git hosting, agents or user interfaces
//! (ADR-004). Adapters implement its ports; entry points translate to its
//! commands. `architecture/blueprint.toml` lists what it may depend on.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lane {
    Behavior,
    Mechanical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Queued,
    Spec,
    Red,
    Green,
    Pr,
    Ci,
    Review,
    Merge,
    Done,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fact {
    Started,
    SpecReady,
    RedCommitted,
    GreenCommitted,
    PrOpened,
    CiPassed,
    ReviewApproved,
    Merged,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Moved { from: State, to: State },
    Ignored { state: State },
}

pub struct Item {
    lane: Lane,
    state: State,
}

impl Item {
    pub fn new(lane: Lane) -> Item {
        Item {
            lane,
            state: State::Queued,
        }
    }

    pub fn lane(&self) -> Lane {
        self.lane
    }

    pub fn state(&self) -> State {
        self.state
    }

    pub fn apply(&mut self, _fact: Fact) -> Outcome {
        unimplemented!("item state transitions")
    }
}
