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
    Fix,
    Waiting,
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

/// A git commit id: 40 or 64 hex digits. Equality ignores letter case.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sha {
    _stub: (),
}

impl Sha {
    /// Returns `None` unless `hex` is exactly 40 or 64 ASCII hex digits.
    pub fn parse(_hex: &str) -> Option<Sha> {
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Caps {
    pub ci: u8,
    pub review: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rounds {
    pub ci_failures: u8,
    pub review: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Report {
    Head(Sha),
    Ci { sha: Sha, passed: bool },
    Review { sha: Sha, approved: bool },
}

impl Item {
    pub fn tracked(lane: Lane, _caps: Caps) -> Item {
        Self::new(lane)
    }

    pub fn report(&mut self, _report: Report) -> Outcome {
        Outcome::Ignored { state: self.state }
    }

    pub fn head(&self) -> Option<Sha> {
        None
    }

    pub fn rounds(&self) -> Rounds {
        Rounds {
            ci_failures: 0,
            review: 0,
        }
    }
}
