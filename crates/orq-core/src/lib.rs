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
    tracking: Option<Tracking>,
}

/// What a tracked item knows beyond its state: its caps, its PR head and its counts.
struct Tracking {
    caps: Caps,
    head: Option<Sha>,
    rounds: Rounds,
}

impl Item {
    pub fn new(lane: Lane) -> Item {
        Item {
            lane,
            state: State::Queued,
            tracking: None,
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
        // A tracked item never moves on a result with no SHA.
        if self.tracking.is_some()
            && matches!(fact, Fact::PrOpened | Fact::CiPassed | Fact::ReviewApproved)
        {
            return Outcome::Ignored { state: from };
        }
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
    // Lowercase ASCII hex digits; the tail past `len` stays zero.
    digits: [u8; 64],
    len: u8,
}

impl Sha {
    /// Returns `None` unless `hex` is exactly 40 or 64 ASCII hex digits.
    pub fn parse(hex: &str) -> Option<Sha> {
        let bytes = hex.as_bytes();
        let len: u8 = match bytes.len() {
            40 => 40,
            64 => 64,
            _ => return None,
        };
        if !bytes.iter().all(u8::is_ascii_hexdigit) {
            return None;
        }
        let mut digits = [0u8; 64];
        for (digit, byte) in digits.iter_mut().zip(bytes) {
            *digit = byte.to_ascii_lowercase();
        }
        Some(Sha { digits, len })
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
    pub fn tracked(lane: Lane, caps: Caps) -> Item {
        Item {
            lane,
            state: State::Queued,
            tracking: Some(Tracking {
                caps,
                head: None,
                rounds: Rounds {
                    ci_failures: 0,
                    review: 0,
                },
            }),
        }
    }

    pub fn report(&mut self, report: Report) -> Outcome {
        let from = self.state;
        let ignored = Outcome::Ignored { state: from };
        let Some(tracking) = self.tracking.as_mut() else {
            return ignored;
        };
        let to = match (from, report) {
            (
                State::Pr | State::Fix | State::Ci | State::Review | State::Merge,
                Report::Head(sha),
            ) if tracking.head != Some(sha) => {
                tracking.head = Some(sha);
                State::Ci
            }
            (State::Ci, Report::Ci { sha, passed }) if tracking.head == Some(sha) => {
                if passed {
                    tracking.rounds.ci_failures = 0;
                    State::Review
                } else {
                    let count = tracking.rounds.ci_failures.saturating_add(1);
                    tracking.rounds.ci_failures = count;
                    after_failure(count, tracking.caps.ci)
                }
            }
            (State::Review, Report::Review { sha, approved }) if tracking.head == Some(sha) => {
                if approved {
                    State::Merge
                } else {
                    let count = tracking.rounds.review.saturating_add(1);
                    tracking.rounds.review = count;
                    after_failure(count, tracking.caps.review)
                }
            }
            _ => return ignored,
        };
        self.state = to;
        Outcome::Moved { from, to }
    }

    pub fn head(&self) -> Option<Sha> {
        self.tracking.as_ref().and_then(|tracking| tracking.head)
    }

    pub fn rounds(&self) -> Rounds {
        self.tracking.as_ref().map_or(
            Rounds {
                ci_failures: 0,
                review: 0,
            },
            |tracking| tracking.rounds,
        )
    }
}

/// Where a failure sends the item: to a person once the count reached the cap.
fn after_failure(count: u8, cap: u8) -> State {
    if count >= cap {
        State::Waiting
    } else {
        State::Fix
    }
}

// Item 003 RED: compiling port and value stubs; behavior is intentionally absent.
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Role {
    pub agent: String,
    pub model: Option<String>,
    pub effort: Option<String>,
}
impl fmt::Display for Role {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Ok(())
    }
}
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Roles {
    pub red: Option<Role>,
    pub green: Option<Role>,
    pub review: Option<Role>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectStatus {
    branch: String,
    open_locks: Vec<String>,
}
impl ProjectStatus {
    pub fn new(branch: &str, open_locks: &[&str]) -> ProjectStatus {
        Self {
            branch: branch.into(),
            open_locks: open_locks.iter().map(|s| (*s).into()).collect(),
        }
    }
    pub fn branch(&self) -> &str {
        &self.branch
    }
    pub fn open_locks(&self) -> &[String] {
        &self.open_locks
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    by: String,
    what: String,
    text: String,
}
impl Refusal {
    pub fn new(by: &str, what: &str, why: &str, next: &str) -> Refusal {
        let _ = (why, next);
        Self {
            by: by.into(),
            what: what.into(),
            text: String::new(),
        }
    }
    pub fn verbatim(text: &str) -> Option<Refusal> {
        let _ = text;
        None
    }
    pub fn by(&self) -> &str {
        &self.by
    }
    pub fn what(&self) -> &str {
        &self.what
    }
    pub fn text(&self) -> &str {
        &self.text
    }
}
impl fmt::Display for Refusal {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Ok(())
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ToolError {
    Missing { program: String },
    Refused(Refusal),
    Failed { what: String, detail: String },
}
pub trait ShipcraftRead {
    fn roles(&self) -> Result<Option<Roles>, ToolError>;
    fn status(&self) -> Result<ProjectStatus, ToolError>;
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemSpec {
    id: String,
    title: String,
    lane: Lane,
    interface: Option<String>,
}
impl ItemSpec {
    pub fn new(id: &str, title: &str, lane: Lane, interface: Option<&str>) -> ItemSpec {
        Self {
            id: id.into(),
            title: title.into(),
            lane,
            interface: interface.map(str::to_owned),
        }
    }
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn title(&self) -> &str {
        &self.title
    }
    pub fn lane(&self) -> Lane {
        self.lane
    }
    pub fn interface(&self) -> Option<&str> {
        self.interface.as_deref()
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItemError {
    NotFound { item: String },
    Ambiguous { item: String, paths: Vec<String> },
    Unreadable { path: String, detail: String },
}
pub trait ItemSource {
    fn load(&self, item: &str) -> Result<ItemSpec, ItemError>;
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    item: ItemSpec,
    status: ProjectStatus,
    red: Option<Role>,
    green: Role,
    review: Option<Role>,
}
impl Plan {
    pub fn item(&self) -> &ItemSpec {
        &self.item
    }
    pub fn status(&self) -> &ProjectStatus {
        &self.status
    }
    pub fn red(&self) -> Option<&Role> {
        self.red.as_ref()
    }
    pub fn green(&self) -> &Role {
        &self.green
    }
    pub fn review(&self) -> Option<&Role> {
        self.review.as_ref()
    }
}
impl fmt::Display for Plan {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Ok(())
    }
}
pub fn dry_run(
    project: &str,
    item: &str,
    shipcraft: &dyn ShipcraftRead,
    items: &dyn ItemSource,
) -> Result<Plan, Refusal> {
    let _ = (project, item, shipcraft, items);
    Err(Refusal::new(
        "RED",
        "stub",
        "not implemented",
        "implement in GREEN",
    ))
}
