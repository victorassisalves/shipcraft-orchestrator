//! Item 041: Shipcraft delivery data and the read-only report port.
use crate::{JournalReader, Numbers, Refusal, ToolError, VcsDirs};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockDelivery {
    lock: String,
    change_kind: String,
    fixes_release: Option<String>,
    state: String,
    redos: u32,
    reviews: (u32, u32, u32),
    first_review_approved: Option<bool>,
    red_to_merge: Option<u64>,
    unobserved: Vec<String>,
}
impl LockDelivery {
    pub fn new(lock: &str, change_kind: &str, state: &str) -> Self {
        Self {
            lock: lock.into(),
            change_kind: change_kind.into(),
            state: state.into(),
            fixes_release: None,
            redos: 0,
            reviews: (0, 0, 0),
            first_review_approved: None,
            red_to_merge: None,
            unobserved: vec![],
        }
    }
    pub fn with_fixes_release(mut self, release: &str) -> Self {
        self.fixes_release = Some(release.into());
        self
    }
    pub fn with_redos(mut self, redos: u32) -> Self {
        self.redos = redos;
        self
    }
    pub fn with_reviews(mut self, passed: u32, refused: u32, error: u32) -> Self {
        self.reviews = (passed, refused, error);
        self
    }
    pub fn with_first_review_approved(mut self, approved: bool) -> Self {
        self.first_review_approved = Some(approved);
        self
    }
    pub fn with_red_to_merge(mut self, secs: u64) -> Self {
        self.red_to_merge = Some(secs);
        self
    }
    pub fn with_unobserved(mut self, steps: &[&str]) -> Self {
        self.unobserved = steps.iter().map(|s| (*s).into()).collect();
        self
    }
    pub fn lock(&self) -> &str {
        &self.lock
    }
    pub fn change_kind(&self) -> &str {
        &self.change_kind
    }
    pub fn fixes_release(&self) -> Option<&str> {
        self.fixes_release.as_deref()
    }
    pub fn state(&self) -> &str {
        &self.state
    }
    pub fn redos(&self) -> u32 {
        self.redos
    }
    pub fn reviews(&self) -> (u32, u32, u32) {
        self.reviews
    }
    pub fn first_review_approved(&self) -> Option<bool> {
        self.first_review_approved
    }
    pub fn red_to_merge(&self) -> Option<u64> {
        self.red_to_merge
    }
    pub fn unobserved(&self) -> &[String] {
        &self.unobserved
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrDelivery {
    pr: u64,
    locks: Vec<String>,
    rounds: u32,
    changes_requested: u32,
    first_round_approved: Option<bool>,
    red_to_merge: Option<u64>,
}
impl PrDelivery {
    pub fn new(pr: u64, locks: &[&str], rounds: u32, changes_requested: u32) -> Self {
        Self {
            pr,
            locks: locks.iter().map(|s| (*s).into()).collect(),
            rounds,
            changes_requested,
            first_round_approved: None,
            red_to_merge: None,
        }
    }
    pub fn with_first_round_approved(mut self, approved: bool) -> Self {
        self.first_round_approved = Some(approved);
        self
    }
    pub fn with_red_to_merge(mut self, secs: u64) -> Self {
        self.red_to_merge = Some(secs);
        self
    }
    pub fn pr(&self) -> u64 {
        self.pr
    }
    pub fn locks(&self) -> &[String] {
        &self.locks
    }
    pub fn rounds(&self) -> u32 {
        self.rounds
    }
    pub fn changes_requested(&self) -> u32 {
        self.changes_requested
    }
    pub fn first_round_approved(&self) -> Option<bool> {
        self.first_round_approved
    }
    pub fn red_to_merge(&self) -> Option<u64> {
        self.red_to_merge
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeliveryRead {
    locks: Vec<LockDelivery>,
    prs: Vec<PrDelivery>,
    skipped: Vec<u64>,
}
impl DeliveryRead {
    pub fn new(locks: Vec<LockDelivery>, prs: Vec<PrDelivery>, skipped: Vec<u64>) -> Self {
        Self {
            locks,
            prs,
            skipped,
        }
    }
    pub fn locks(&self) -> &[LockDelivery] {
        &self.locks
    }
    pub fn prs(&self) -> &[PrDelivery] {
        &self.prs
    }
    pub fn skipped(&self) -> &[u64] {
        &self.skipped
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockJoin {
    lock: String,
    recorded: bool,
    row: Option<LockDelivery>,
    not_measured: Option<String>,
}
impl LockJoin {
    pub fn lock(&self) -> &str {
        &self.lock
    }
    pub fn recorded(&self) -> bool {
        self.recorded
    }
    pub fn row(&self) -> Option<&LockDelivery> {
        self.row.as_ref()
    }
    pub fn not_measured(&self) -> Option<&str> {
        self.not_measured.as_deref()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemDelivery {
    item: String,
    not_measured: Option<String>,
    locks: Vec<LockJoin>,
    prs: Vec<PrDelivery>,
}
impl ItemDelivery {
    pub fn item(&self) -> &str {
        &self.item
    }
    pub fn not_measured(&self) -> Option<&str> {
        self.not_measured.as_deref()
    }
    pub fn locks(&self) -> &[LockJoin] {
        &self.locks
    }
    pub fn prs(&self) -> &[PrDelivery] {
        &self.prs
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeliveryNumbers {
    used: bool,
    measured: bool,
    reason: Option<String>,
    skipped: Vec<u64>,
    items: Vec<ItemDelivery>,
}
impl DeliveryNumbers {
    pub fn used(&self) -> bool {
        self.used
    }
    pub fn measured(&self) -> bool {
        self.measured
    }
    pub fn reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
    pub fn skipped(&self) -> &[u64] {
        &self.skipped
    }
    pub fn items(&self) -> &[ItemDelivery] {
        &self.items
    }
}

pub trait ShipcraftReport {
    fn delivery(&self) -> Result<Option<DeliveryRead>, ToolError>;
}
pub fn report_numbers(
    _project: &str,
    _item: Option<&str>,
    _dirs: &dyn VcsDirs,
    _reader: &dyn JournalReader,
    _shipcraft: &dyn ShipcraftReport,
) -> Result<Numbers, Refusal> {
    Err(Refusal::new("orq", "stub", "stub", "stub"))
}
