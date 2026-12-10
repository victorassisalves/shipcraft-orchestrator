//! Item 054: the public outside-wait report contract (RED stubs).
use crate::{AttemptResult, Numbers, Phase, Timestamp};

pub const OUTSIDE_EFFORT: &str =
    "orq knows when an item stopped and when it moved again, not when a person worked";

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum OutsideWaitStart {
    Stop {
        phase: Phase,
        attempt: u32,
        result: AttemptResult,
    },
    Merge {
        lock: String,
    },
}
impl OutsideWaitStart {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Stop { .. } => "stop",
            Self::Merge { .. } => "merge",
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum OutsideWaitEnd {
    Rerun,
    Merge,
    Open,
}
impl OutsideWaitEnd {
    pub fn name(self) -> &'static str {
        match self {
            Self::Rerun => "rerun",
            Self::Merge => "merge",
            Self::Open => "open",
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutsideWait {
    start: OutsideWaitStart,
    from: Timestamp,
    until: Option<Timestamp>,
    end: OutsideWaitEnd,
}
impl OutsideWait {
    pub fn start(&self) -> &OutsideWaitStart {
        &self.start
    }
    pub fn from(&self) -> Timestamp {
        self.from
    }
    pub fn until(&self) -> Option<Timestamp> {
        self.until
    }
    pub fn end(&self) -> OutsideWaitEnd {
        self.end
    }
    /// `until - from` in ms; `None` when open.
    pub fn ms(&self) -> Option<u64> {
        self.until
            .map(|until| until.unix_millis().saturating_sub(self.from.unix_millis()))
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutsideWaits {
    item: String,
    waits: Vec<OutsideWait>,
    waited_ms: u64,
    open: u32,
    merges: u32,
    merge_waits_unknown: u32,
    reruns: u32,
    hand_repairs: u32,
    sessions: u32,
    repairs: u32,
}
impl OutsideWaits {
    pub fn item(&self) -> &str {
        &self.item
    }
    pub fn waits(&self) -> &[OutsideWait] {
        &self.waits
    }
    pub fn waited_ms(&self) -> u64 {
        self.waited_ms
    }
    pub fn open(&self) -> u32 {
        self.open
    }
    pub fn merges(&self) -> u32 {
        self.merges
    }
    pub fn merge_waits_unknown(&self) -> u32 {
        self.merge_waits_unknown
    }
    pub fn reruns(&self) -> u32 {
        self.reruns
    }
    pub fn hand_repairs(&self) -> u32 {
        self.hand_repairs
    }
    pub fn sessions(&self) -> u32 {
        self.sessions
    }
    pub fn repairs(&self) -> u32 {
        self.repairs
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutsideMedian {
    median_ms: Option<u64>,
    items: u32,
    open_items: u32,
    unknown_items: u32,
}
impl OutsideMedian {
    pub fn median_ms(&self) -> Option<u64> {
        self.median_ms
    }
    /// The entries counted in the median.
    pub fn items(&self) -> u32 {
        self.items
    }
    /// Left out: an open wait.
    pub fn open_items(&self) -> u32 {
        self.open_items
    }
    /// Left out: no open wait, a merge with no wait from Shipcraft.
    pub fn unknown_items(&self) -> u32 {
        self.unknown_items
    }
}
impl Numbers {
    /// One entry per item, in `items()` order.
    pub fn outside_waits(&self) -> Vec<Option<OutsideWaits>> {
        vec![None; self.items().len()]
    }
}
pub fn outside_median(_all: &[Option<OutsideWaits>]) -> OutsideMedian {
    OutsideMedian {
        median_ms: None,
        items: 0,
        open_items: 0,
        unknown_items: 0,
    }
}
