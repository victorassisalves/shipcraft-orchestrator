//! Item 051: each drafted item's `draft:` line and the draft trial's numbers, read from the
//! attempts `Numbers::of` keeps (Behavior).
use crate::*;
use std::fmt;

/// An item's draft facts (Definitions). `None` for an item with no draft attempt.
pub(crate) enum ItemDraft {
    /// Every draft attempt ended `not_started`; the reason is the first one's.
    NotStarted {
        reason: Option<String>,
    },
    Started(Box<StartedDraft>),
}

pub(crate) struct StartedDraft {
    /// The join outcome's name, `open` or `no join facts`.
    outcome: &'static str,
    reason: Option<String>,
    counts: (u32, u32, u32),
    join_ms: Option<u64>,
    critical_ms: Option<u64>,
    sessions: u32,
    /// The first GREEN after the join: `none`, `open` or its result's name.
    first_green: &'static str,
    repairs: u32,
    needed_more: bool,
}

const OPEN: &str = "open";
const NO_JOIN: &str = "no join facts";

fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

fn in_phase(item: &ItemNumbers, phase: Phase) -> impl Iterator<Item = &AttemptNumbers> {
    item.attempts()
        .iter()
        .filter(move |a| a.key().phase() == phase)
}

/// From the earliest RED start to the earliest GREEN `ok` end not before it.
fn critical_path(item: &ItemNumbers) -> Option<u64> {
    let start = in_phase(item, Phase::Red)
        .filter_map(|a| a.start().map(AttemptStart::at))
        .min()?;
    let end = in_phase(item, Phase::Green)
        .filter_map(AttemptNumbers::end)
        .filter(|end| end.result() == AttemptResult::Ok && end.at() >= start)
        .map(AttemptEnd::at)
        .min()?;
    Some(end.unix_millis() - start.unix_millis())
}

pub(crate) fn item_draft(item: &ItemNumbers) -> Option<ItemDraft> {
    let drafts: Vec<&AttemptNumbers> = in_phase(item, Phase::Draft).collect();
    let first = drafts.first()?;
    let not_started = |a: &AttemptNumbers| {
        a.end()
            .and_then(AttemptEnd::join)
            .is_some_and(|j| j.outcome() == JoinOutcome::NotStarted)
    };
    let Some(draft) = drafts.iter().find(|a| !not_started(a)) else {
        let reason = first
            .end()
            .and_then(AttemptEnd::join)
            .and_then(DraftJoin::reason)
            .map(str::to_owned);
        return Some(ItemDraft::NotStarted { reason });
    };
    let end = draft.end();
    let join = end.and_then(AttemptEnd::join);
    let outcome = match (end, join) {
        (None, _) => OPEN,
        (Some(_), None) => NO_JOIN,
        (Some(_), Some(join)) => join.outcome().name(),
    };
    let joined = join.is_some_and(|j| {
        matches!(
            j.outcome(),
            JoinOutcome::Laid | JoinOutcome::Skipped | JoinOutcome::ApplyFailed
        )
    });
    let end_at = end.map(AttemptEnd::at);
    let join_ms = end_at.filter(|_| joined).and_then(|at| {
        in_phase(item, Phase::Red)
            .filter_map(AttemptNumbers::end)
            .filter(|red| red.result() == AttemptResult::Ok && red.at() <= at)
            .map(AttemptEnd::at)
            .max()
            .map(|red| at.unix_millis() - red.unix_millis())
    });
    let after = |a: &&AttemptNumbers| {
        end_at.is_some_and(|at| a.start().is_some_and(|start| start.at() >= at))
    };
    let greens: Vec<&AttemptNumbers> = in_phase(item, Phase::Green).filter(after).collect();
    let first_green = greens
        .iter()
        .min_by_key(|a| a.start().map(AttemptStart::at))
        .copied();
    let lock = first_green.and_then(|a| a.start()).map(AttemptStart::lock);
    let sessions = count(
        greens
            .iter()
            .filter(|a| a.start().map(AttemptStart::lock) == lock)
            .count(),
    );
    let first_end = first_green.and_then(AttemptNumbers::end);
    let first_green_text = match (first_green, first_end) {
        (None, _) => "none",
        (Some(_), None) => OPEN,
        (Some(_), Some(end)) => end.result().name(),
    };
    let repairs = count(
        in_phase(item, Phase::Red)
            .filter(after)
            .filter(|a| a.start().is_some_and(AttemptStart::is_repair))
            .count(),
    );
    let needed_more =
        sessions > 1 || first_end.is_some_and(|end| end.result() != AttemptResult::Ok);
    Some(ItemDraft::Started(Box::new(StartedDraft {
        outcome,
        reason: join.and_then(DraftJoin::reason).map(str::to_owned),
        counts: join.map_or((0, 0, 0), |j| (j.laid(), j.conflicts(), j.left_out())),
        join_ms,
        critical_ms: critical_path(item),
        sessions,
        first_green: first_green_text,
        repairs,
        needed_more,
    })))
}

fn time_text(ms: Option<u64>) -> String {
    ms.map_or("unknown".to_owned(), duration_text)
}

fn reason_text(reason: Option<&str>) -> String {
    reason.map_or(String::new(), |r| format!(" ({})", shown(r)))
}

impl ItemDraft {
    /// The item's `draft:` line, without its leading two spaces.
    pub(crate) fn line(&self) -> String {
        match self {
            ItemDraft::NotStarted { reason } => {
                format!("draft: not_started{}", reason_text(reason.as_deref()))
            }
            ItemDraft::Started(d) => {
                let (laid, conflicts, left_out) = d.counts;
                format!(
                    "draft: {}{}; join time {}; laid {laid}, conflicts {conflicts}, left out {left_out}; GREEN sessions for the lock after the join {}; first GREEN after the join {}; repair REDs after the join {}; critical path {}",
                    d.outcome,
                    reason_text(d.reason.as_deref()),
                    time_text(d.join_ms),
                    d.sessions,
                    d.first_green,
                    d.repairs,
                    time_text(d.critical_ms)
                )
            }
        }
    }
}

/// The middle time, or the two middle ones' sum halved; rounded down by `duration_text`.
fn median(mut times: Vec<u64>) -> String {
    times.sort_unstable();
    let n = times.len();
    let ms = match n {
        0 => return "unknown".to_owned(),
        _ if n % 2 == 1 => times[n / 2],
        _ => {
            let sum = u128::from(times[n / 2 - 1]) + u128::from(times[n / 2]);
            u64::try_from(sum / 2).unwrap_or(u64::MAX)
        }
    };
    duration_text(ms)
}

/// The RED numbers of a set of items: attempt times, then (refused or failed, with an end).
fn reds(items: &[&ItemNumbers]) -> (Vec<u64>, u32, u32) {
    let mut times = vec![];
    let (mut bad, mut ended) = (0u32, 0u32);
    for attempt in items.iter().flat_map(|i| in_phase(i, Phase::Red)) {
        times.extend(attempt.wall_ms());
        if let Some(end) = attempt.end() {
            ended += 1;
            if matches!(end.result(), AttemptResult::Refused | AttemptResult::Failed) {
                bad += 1;
            }
        }
    }
    (times, bad, ended)
}

/// The nine `draft trial:` lines, each after a newline; nothing without a draft attempt.
pub(crate) fn write_trial(items: &[ItemNumbers], f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let drafts: Vec<(&ItemNumbers, Option<ItemDraft>)> =
        items.iter().map(|i| (i, item_draft(i))).collect();
    if drafts.iter().all(|(_, d)| d.is_none()) {
        return Ok(());
    }
    let started: Vec<&StartedDraft> = drafts
        .iter()
        .filter_map(|(_, d)| match d {
            Some(ItemDraft::Started(s)) => Some(s.as_ref()),
            _ => None,
        })
        .collect();
    let started_items: Vec<&ItemNumbers> = drafts
        .iter()
        .filter(|(_, d)| matches!(d, Some(ItemDraft::Started(_))))
        .map(|(i, _)| *i)
        .collect();
    let undrafted: Vec<&ItemNumbers> = drafts
        .iter()
        .filter(|(_, d)| d.is_none())
        .map(|(i, _)| *i)
        .collect();
    let not_started = drafts.len() - started.len() - undrafted.len();
    write!(
        f,
        "\ndraft trial: items with a started draft {}, whose draft did not start {not_started}, with no draft {}",
        started.len(),
        undrafted.len()
    )?;
    let by = |names: &[&str]| {
        started
            .iter()
            .filter(|d| names.contains(&d.outcome))
            .count()
    };
    write!(
        f,
        "\ndraft trial: started drafts by join outcome: laid {}, skipped {}, apply_failed {}, stopped {}, open or no join facts {}",
        by(&[JoinOutcome::Laid.name()]),
        by(&[JoinOutcome::Skipped.name()]),
        by(&[JoinOutcome::ApplyFailed.name()]),
        by(&[JoinOutcome::Stopped.name()]),
        by(&[OPEN, NO_JOIN])
    )?;
    let joins: Vec<u64> = started.iter().filter_map(|d| d.join_ms).collect();
    let k = joins.len();
    write!(
        f,
        "\ndraft trial: join time median {} over {k} items",
        median(joins)
    )?;
    let started_paths: Vec<u64> = started.iter().filter_map(|d| d.critical_ms).collect();
    let undrafted_paths: Vec<u64> = undrafted.iter().filter_map(|i| critical_path(i)).collect();
    let (ks, ku) = (started_paths.len(), undrafted_paths.len());
    write!(
        f,
        "\ndraft trial: critical path median {} over {ks} items with a started draft, {} over {ku} items with no draft",
        median(started_paths),
        median(undrafted_paths)
    )?;
    let (s_times, s_bad, s_ended) = reds(&started_items);
    let (u_times, u_bad, u_ended) = reds(&undrafted);
    let (ks, ku) = (s_times.len(), u_times.len());
    write!(
        f,
        "\ndraft trial: RED attempt time median {} over {ks} attempts of items with a started draft, {} over {ku} attempts of items with no draft",
        median(s_times),
        median(u_times)
    )?;
    write!(
        f,
        "\ndraft trial: RED attempts refused or failed {s_bad} of {s_ended} of items with a started draft, {u_bad} of {u_ended} of items with no draft"
    )?;
    let needed = started.iter().filter(|d| d.needed_more).count();
    let repairs: u32 = started
        .iter()
        .map(|d| d.repairs)
        .fold(0, u32::saturating_add);
    write!(
        f,
        "\ndraft trial: items with a started draft that needed more after the join {needed}; repair REDs after the join {repairs}"
    )?;
    f.write_str("\ndraft trial: tokens per item are each item's total line, which counts its draft attempts")?;
    f.write_str("\ndraft trial: not measured: locked cases failing at the join (shipmaster runs no suite there; the GREEN sessions for the lock after the join stand for it), and escapes (no row links a fix item to the item it fixes; count by hand the fix items whose Fixes release: shipped a drafted item)")
}
