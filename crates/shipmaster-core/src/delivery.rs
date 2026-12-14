//! Item 041: Shipcraft delivery data, the read-only report port, the join of its lines to
//! the items by lock, its text and `report_numbers`.
use crate::numbers::{duration_text, shown};
use crate::{ItemNumbers, JournalReader, Numbers, Refusal, ToolError, VcsDirs};
use std::fmt;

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
    merge_at: Option<u64>,
    waiting: Option<u64>,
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
            merge_at: None,
            waiting: None,
        }
    }
    /// Shipcraft's `merge_at`, unix seconds.
    pub fn with_merge_at(mut self, secs: u64) -> Self {
        self.merge_at = Some(secs);
        self
    }
    /// Shipcraft's `waiting`, seconds from the last passed CI to the merge.
    pub fn with_waiting(mut self, secs: u64) -> Self {
        self.waiting = Some(secs);
        self
    }
    pub fn merge_at(&self) -> Option<u64> {
        self.merge_at
    }
    pub fn waiting(&self) -> Option<u64> {
        self.waiting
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
    /// The lines of a Shipcraft refusal, for the notices.
    refusal: Vec<String>,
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

/// `orq report`'s reads: the journal, then Shipcraft once (Behavior).
pub fn report_numbers(
    project: &str,
    item: Option<&str>,
    dirs: &dyn VcsDirs,
    reader: &dyn JournalReader,
    shipcraft: &dyn ShipcraftReport,
) -> Result<Numbers, Refusal> {
    let numbers = crate::journal_numbers(project, item, dirs, reader)?;
    Ok(numbers.with_delivery(shipcraft.delivery()))
}

const NO_CONFIG: &str =
    "the project has no .shipcraft.toml, so shipmaster did not run shipcraft report";
const NO_LOCK: &str = "shipmaster recorded no lock for this item";
const NO_LINE: &str = "shipcraft report has no line shipmaster reads for this lock";
const NOT_A_PATH: &str = "not a lock path of the form .shipcraft/locks/<id>.json";
const NO_PR: &str = "shipcraft report lists no merged pull request with these locks (not merged, or merged where this machine's run log did not see it)";

/// The id of `.shipcraft/locks/<id>.json`, when the value is exactly that.
fn lock_id(value: &str) -> Option<&str> {
    let id = value
        .strip_prefix(".shipcraft/locks/")?
        .strip_suffix(".json")?;
    (!id.is_empty() && !id.contains('/')).then_some(id)
}

/// Line breaks folded as `Refusal::new` folds them, then control characters but tab dropped.
fn folded(text: &str) -> String {
    shown(&crate::one_line(text))
}

/// Joins Shipcraft's read to the items (Behavior).
pub(crate) fn join(
    items: &[ItemNumbers],
    read: Result<Option<DeliveryRead>, ToolError>,
) -> DeliveryNumbers {
    let read = match read {
        Ok(None) => {
            return DeliveryNumbers {
                used: false,
                measured: false,
                reason: Some(NO_CONFIG.into()),
                skipped: vec![],
                items: vec![],
                refusal: vec![],
            };
        }
        Ok(Some(read)) => read,
        Err(error) => {
            let (reason, refusal) = match error {
                ToolError::Missing { program } => {
                    (format!("{program} is not installed or not on PATH"), vec![])
                }
                ToolError::Refused(r) => (
                    r.text().lines().next().unwrap_or_default().to_owned(),
                    r.text().lines().map(shown).collect(),
                ),
                ToolError::Failed { what, detail }
                | ToolError::TimedOut { what, detail }
                | ToolError::Cancelled { what, detail } => {
                    (format!("{what} failed: {detail}"), vec![])
                }
            };
            let reason = folded(&reason);
            return DeliveryNumbers {
                used: true,
                measured: false,
                reason: Some(reason.clone()),
                skipped: vec![],
                items: items
                    .iter()
                    .map(|i| ItemDelivery {
                        item: i.item().to_owned(),
                        not_measured: Some(reason.clone()),
                        locks: vec![],
                        prs: vec![],
                    })
                    .collect(),
                refusal,
            };
        }
    };
    // The first entry per id and per number wins.
    let mut rows: Vec<&LockDelivery> = vec![];
    for row in read.locks() {
        if !rows.iter().any(|r| r.lock() == row.lock()) {
            rows.push(row);
        }
    }
    let mut prs: Vec<&PrDelivery> = vec![];
    for pr in read.prs() {
        if !prs.iter().any(|p| p.pr() == pr.pr()) {
            prs.push(pr);
        }
    }
    let joined = |lock: &str, recorded: bool| {
        let row = rows.iter().find(|r| r.lock() == lock).map(|r| (*r).clone());
        LockJoin {
            lock: lock.to_owned(),
            recorded,
            not_measured: row.is_none().then(|| NO_LINE.to_owned()),
            row,
        }
    };
    let items = items
        .iter()
        .map(|item| {
            if item.locks().is_empty() {
                return ItemDelivery {
                    item: item.item().to_owned(),
                    not_measured: Some(NO_LOCK.into()),
                    locks: vec![],
                    prs: vec![],
                };
            }
            let mut ids: Vec<&str> = vec![];
            let mut locks: Vec<LockJoin> = vec![];
            for value in item.locks() {
                match lock_id(value) {
                    Some(id) => {
                        ids.push(id);
                        locks.push(joined(id, true));
                    }
                    None => locks.push(LockJoin {
                        lock: value.clone(),
                        recorded: true,
                        row: None,
                        not_measured: Some(NOT_A_PATH.into()),
                    }),
                }
            }
            let item_prs: Vec<PrDelivery> = prs
                .iter()
                .filter(|p| p.locks().iter().any(|l| ids.contains(&l.as_str())))
                .map(|p| (*p).clone())
                .collect();
            for pr in &item_prs {
                for lock in pr.locks() {
                    if !locks.iter().any(|l| l.lock == *lock) {
                        locks.push(joined(lock, false));
                    }
                }
            }
            ItemDelivery {
                item: item.item().to_owned(),
                not_measured: None,
                locks,
                prs: item_prs,
            }
        })
        .collect();
    DeliveryNumbers {
        used: true,
        measured: true,
        reason: None,
        skipped: read.skipped().to_vec(),
        items,
        refusal: vec![],
    }
}

impl DeliveryNumbers {
    /// The refusal's lines, then one notice per skipped line (Behavior).
    pub(crate) fn notices(&self) -> Vec<String> {
        let mut notices = self.refusal.clone();
        notices.extend(self.skipped.iter().map(|n| {
            format!("shipmaster: shipcraft report: skipped line {n}: not a line shipmaster reads")
        }));
        notices
    }
}

fn yes_no(value: Option<bool>) -> &'static str {
    match value {
        Some(true) => "yes",
        Some(false) => "no",
        None => "unknown",
    }
}

fn secs_text(secs: Option<u64>) -> String {
    secs.map_or("unknown".to_owned(), |s| {
        duration_text(s.saturating_mul(1000))
    })
}

fn joined_text(values: &[String]) -> String {
    values
        .iter()
        .map(|v| shown(v))
        .collect::<Vec<_>>()
        .join(", ")
}

impl ItemDelivery {
    /// The item's Shipcraft lines, each after a line break (Behavior).
    pub(crate) fn write(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(reason) = &self.not_measured {
            return write!(f, "\n  shipcraft: not measured: {}", shown(reason));
        }
        for lock in &self.locks {
            write!(f, "\n  shipcraft lock {}", shown(&lock.lock))?;
            if !lock.recorded {
                f.write_str(" (not recorded for this item)")?;
            }
            f.write_str(": ")?;
            let Some(row) = &lock.row else {
                write!(
                    f,
                    "not measured: {}",
                    shown(lock.not_measured.as_deref().unwrap_or_default())
                )?;
                continue;
            };
            let kind = match (row.change_kind(), row.fixes_release()) {
                ("fix", Some(release)) => format!("fix of {}", shown(release)),
                ("fix", None) => "fix of an unknown release".to_owned(),
                (kind, _) => shown(kind),
            };
            let (passed, refused, error) = row.reviews();
            write!(
                f,
                "{kind}; {}; redos {}; reviews passed {passed}, refused {refused}, error {error}; first review approved {}; red to merge {}",
                shown(row.state()),
                row.redos(),
                yes_no(row.first_review_approved()),
                secs_text(row.red_to_merge())
            )?;
            if !row.unobserved().is_empty() {
                write!(f, "; unobserved {}", joined_text(row.unobserved()))?;
            }
        }
        for pr in &self.prs {
            write!(
                f,
                "\n  shipcraft pr {}: review rounds {}, changes requested {}, first round approved {}; red to merge {}; locks {}",
                pr.pr(),
                pr.rounds(),
                pr.changes_requested(),
                yes_no(pr.first_round_approved()),
                secs_text(pr.red_to_merge()),
                joined_text(pr.locks())
            )?;
        }
        if self.prs.is_empty() {
            write!(f, "\n  shipcraft pr: not measured: {NO_PR}")?;
        }
        Ok(())
    }
}
