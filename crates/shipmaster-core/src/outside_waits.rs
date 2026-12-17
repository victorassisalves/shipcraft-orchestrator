//! Item 054: the waits outside orq per item, read from the journal's stop rows and
//! Shipcraft's merge times, their median and their text.
use crate::numbers::{duration_text, shown};
use crate::{
    AttemptResult, AttemptStart, ItemDelivery, ItemNumbers, LockJoin, Numbers, Phase, Timestamp,
};
use std::fmt;

pub const OUTSIDE_EFFORT: &str =
    "shipmaster knows when an item stopped and when it moved again, not when a person worked";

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
    /// One entry per item, in `items()` order (Behavior). Every entry is `None` unless
    /// Shipcraft's read was measured.
    pub fn outside_waits(&self) -> Vec<Option<OutsideWaits>> {
        let delivery = self.delivery().filter(|d| d.measured());
        self.items()
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let joined = delivery?.items().get(index)?;
                item_waits(item, joined)
            })
            .collect()
    }
}

/// The median and the left-out counts over the entries (Behavior).
pub fn outside_median(all: &[Option<OutsideWaits>]) -> OutsideMedian {
    let entries: Vec<&OutsideWaits> = all.iter().flatten().collect();
    let mut counted: Vec<u64> = entries
        .iter()
        .filter(|e| e.merges > 0 && e.open == 0 && e.merge_waits_unknown == 0)
        .map(|e| e.waited_ms)
        .collect();
    counted.sort_unstable();
    let median_ms = match counted.len() {
        0 => None,
        n if n % 2 == 1 => Some(counted[n / 2]),
        n => Some(
            u64::try_from((u128::from(counted[n / 2 - 1]) + u128::from(counted[n / 2])) / 2)
                .unwrap_or(u64::MAX),
        ),
    };
    let count = |test: &dyn Fn(&OutsideWaits) -> bool| {
        u32::try_from(entries.iter().filter(|e| test(e)).count()).unwrap_or(u32::MAX)
    };
    OutsideMedian {
        median_ms,
        items: u32::try_from(counted.len()).unwrap_or(u32::MAX),
        open_items: count(&|e| e.open > 0),
        unknown_items: count(&|e| e.open == 0 && e.merges > 0 && e.merge_waits_unknown > 0),
    }
}

fn count_u32(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// The time of `secs` unix seconds.
fn at_secs(secs: u64) -> Timestamp {
    Timestamp::from_unix_millis(secs.saturating_mul(1000))
}

/// One item's entry (Behavior); `None` with no wait and no merge time.
fn item_waits(item: &ItemNumbers, joined: &ItemDelivery) -> Option<OutsideWaits> {
    // The recorded, merged locks with a merge time: (id, merge_at, waiting).
    let merged: Vec<(&str, u64, Option<u64>)> = joined
        .locks()
        .iter()
        .filter(|l| l.recorded())
        .filter_map(|l| {
            let row = l.row()?;
            let secs = row.merge_at().filter(|_| row.state() == "merged")?;
            Some((l.lock(), secs, row.waiting()))
        })
        .collect();
    let mut merge_times: Vec<Timestamp> = vec![];
    for (_, secs, _) in &merged {
        let time = at_secs(*secs);
        if !merge_times.contains(&time) {
            merge_times.push(time);
        }
    }
    let attempts = item.attempts();
    let mut waits: Vec<OutsideWait> = vec![];
    for (index, attempt) in attempts.iter().enumerate() {
        let Some(end) = attempt.end() else {
            continue;
        };
        let phase = attempt.key().phase();
        let result = end.result();
        if !matches!(phase, Phase::Red | Phase::Green | Phase::Fix)
            || !matches!(
                result,
                AttemptResult::Refused | AttemptResult::Failed | AttemptResult::WrongTest
            )
        {
            continue;
        }
        let from = end.at();
        // The earliest start of another attempt not before the stop; the first on a tie.
        let mut next: Option<&AttemptStart> = None;
        for (other, candidate) in attempts.iter().enumerate() {
            if other == index {
                continue;
            }
            let Some(start) = candidate.start().filter(|s| s.at() >= from) else {
                continue;
            };
            if next.is_none_or(|n| start.at() < n.at()) {
                next = Some(start);
            }
        }
        // Item 146: a repair RED that a person's answer started ends a wait like any rerun.
        if result == AttemptResult::WrongTest
            && next.is_some_and(|start| start.is_repair() && start.answer().is_none())
        {
            continue;
        }
        let merge = merge_times.iter().copied().filter(|t| *t >= from).min();
        let (until, end) = match (next.map(AttemptStart::at), merge) {
            (Some(rerun), Some(merge)) if merge < rerun => (Some(merge), OutsideWaitEnd::Merge),
            (Some(rerun), _) => (Some(rerun), OutsideWaitEnd::Rerun),
            (None, Some(merge)) => (Some(merge), OutsideWaitEnd::Merge),
            (None, None) => (None, OutsideWaitEnd::Open),
        };
        waits.push(OutsideWait {
            start: OutsideWaitStart::Stop {
                phase,
                attempt: attempt.key().attempt(),
                result,
            },
            from,
            until,
            end,
        });
    }
    let stops = waits.len();
    for (lock, secs, waiting) in &merged {
        let Some(w) = waiting.filter(|w| w <= secs) else {
            continue;
        };
        let from = Timestamp::from_unix_millis((secs - w).saturating_mul(1000));
        let until = at_secs(*secs);
        if waits[stops..]
            .iter()
            .any(|x| x.from == from && x.until == Some(until))
        {
            continue;
        }
        waits.push(OutsideWait {
            start: OutsideWaitStart::Merge {
                lock: (*lock).to_owned(),
            },
            from,
            until: Some(until),
            end: OutsideWaitEnd::Merge,
        });
    }
    if waits.is_empty() && merge_times.is_empty() {
        return None;
    }
    // The union of the closed spans.
    let mut spans: Vec<(u64, u64)> = waits
        .iter()
        .filter_map(|w| Some((w.from.unix_millis(), w.until?.unix_millis())))
        .filter(|(from, until)| until >= from)
        .collect();
    spans.sort_unstable();
    let mut waited_ms: u64 = 0;
    let mut current: Option<(u64, u64)> = None;
    for (from, until) in spans {
        current = match current {
            Some((a, b)) if from <= b => Some((a, b.max(until))),
            Some((a, b)) => {
                waited_ms = waited_ms.saturating_add(b - a);
                Some((from, until))
            }
            None => Some((from, until)),
        };
    }
    if let Some((a, b)) = current {
        waited_ms = waited_ms.saturating_add(b - a);
    }
    let redos = joined
        .locks()
        .iter()
        .filter(|l| l.recorded())
        .filter_map(LockJoin::row)
        .fold(0u32, |sum, row| sum.saturating_add(row.redos()));
    let repairs_ok = attempts
        .iter()
        .filter(|a| a.start().is_some_and(AttemptStart::is_repair))
        .filter(|a| a.end().is_some_and(|e| e.result() == AttemptResult::Ok))
        .count();
    let merge_waits_unknown = merge_times
        .iter()
        .filter(|t| !waits[stops..].iter().any(|w| w.until == Some(**t)))
        .count();
    Some(OutsideWaits {
        item: item.item().to_owned(),
        waited_ms,
        open: count_u32(waits.iter().filter(|w| w.until.is_none()).count()),
        merges: count_u32(merge_times.len()),
        merge_waits_unknown: count_u32(merge_waits_unknown),
        reruns: count_u32(
            waits
                .iter()
                .filter(|w| w.end == OutsideWaitEnd::Rerun)
                .count(),
        ),
        hand_repairs: redos.saturating_sub(count_u32(repairs_ok)),
        sessions: count_u32(attempts.iter().filter(|a| a.start().is_some()).count()),
        repairs: count_u32(
            attempts
                .iter()
                .filter(|a| a.start().is_some_and(AttemptStart::is_repair))
                .count(),
        ),
        waits,
    })
}

impl OutsideWait {
    /// The wait's line, without its leading two spaces and number.
    fn line(&self) -> String {
        match (&self.start, self.until) {
            (
                OutsideWaitStart::Stop {
                    phase,
                    attempt,
                    result,
                },
                until,
            ) => {
                let head = format!(
                    "{} {attempt} {} at {}",
                    phase.name(),
                    result.name(),
                    self.from
                );
                match until {
                    Some(until) => format!(
                        "{head}, until the {} at {until}: {}",
                        self.end.name(),
                        duration_text(self.ms().unwrap_or(0))
                    ),
                    None => {
                        format!("{head}, open: no later start row and no merge Shipcraft saw")
                    }
                }
            }
            (OutsideWaitStart::Merge { lock }, until) => format!(
                "merge of lock {}, from its last passed CI at {}, until the merge at {}: {}",
                shown(lock),
                self.from,
                until.map_or(String::new(), |t| t.to_string()),
                duration_text(self.ms().unwrap_or(0))
            ),
        }
    }
}

impl OutsideWaits {
    /// The item's wait lines and summary, each after a line break (Behavior).
    pub(crate) fn write(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, wait) in self.waits.iter().enumerate() {
            write!(
                f,
                "\n  wait outside shipmaster {}: {}",
                index + 1,
                wait.line()
            )?;
        }
        write!(
            f,
            "\n  waits outside shipmaster: {} in all over {} waits, overlaps counted once; open {}; merge waits unknown {}; actions outside shipmaster: merges {}, reruns {}, hand repairs {}; shipmaster sessions {}, repairs {}",
            duration_text(self.waited_ms),
            self.waits.len(),
            self.open,
            self.merge_waits_unknown,
            self.merges,
            self.reruns,
            self.hand_repairs,
            self.sessions,
            self.repairs
        )
    }
}

impl OutsideMedian {
    /// The report's two header lines, each after a line break (Behavior).
    pub(crate) fn write(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let median = self.median_ms.map_or("unknown".to_owned(), duration_text);
        write!(
            f,
            "\nshipmaster report: waits outside shipmaster: median {median} over {} merged items; left out: {} with an open wait, {} merged with no wait from Shipcraft (latency, not effort; a merge wait counts from the last passed CI, so it includes the review)",
            self.items, self.open_items, self.unknown_items
        )?;
        write!(
            f,
            "\nshipmaster report: human minutes: not measured: {OUTSIDE_EFFORT}"
        )
    }
}
