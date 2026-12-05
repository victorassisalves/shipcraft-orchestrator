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

    pub fn apply(&mut self, fact: Fact) -> Outcome {
        let from = self.state;
        let to = match (self.lane, from, fact) {
            (Lane::Behavior, State::Queued, Fact::Started) => State::Spec,
            (Lane::Mechanical, State::Queued, Fact::Started) => State::Green,
            (Lane::Behavior, State::Spec, Fact::SpecReady) => State::Red,
            (Lane::Behavior, State::Red, Fact::RedCommitted) => State::Green,
            (_, State::Green, Fact::GreenCommitted) => State::Pr,
            (_, State::Pr, Fact::PrOpened) => State::Ci,
            (_, State::Ci, Fact::CiPassed) => State::Review,
            (_, State::Review, Fact::ReviewApproved) => State::Merge,
            (_, State::Merge, Fact::Merged) => State::Done,
            _ => return Outcome::Ignored { state: from },
        };
        self.state = to;
        Outcome::Moved { from, to }
    }
}
