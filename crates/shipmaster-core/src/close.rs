//! Item 134: `shipmaster close`'s decisions. A person closes old items, one `closed` row
//! each (item 133), on the evidence of `shipcraft report` or of a pull request number.
use crate::{
    ClosedRow, ClosedSource, DeliveryRead, ItemLockState, ItemStatus, JournalRow, ProjectView,
    Refusal, Timestamp, ToolError,
};
use std::path::Path;

/// Item 134: the writer of `closed` rows, a port of its own (choice 10).
pub trait ClosedRows {
    /// Reads the journal again, then appends, in order, each row whose item is not delivered
    /// yet. The number beside a row is how many non-draft rows its item had when it was
    /// decided. Never creates the journal.
    fn append_closed(
        &self,
        common_dir: &Path,
        rows: &[(ClosedRow, usize)],
    ) -> Result<ClosedAppend, ToolError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClosedAppend {
    /// One answer per row: whether it was written.
    Written(Vec<bool>),
    /// These undelivered items have another number of rows now; nothing was written.
    Changed(Vec<String>),
}

/// The evidence of one `shipmaster close`: a pull request number the person gives, or what
/// `shipcraft report --json` read.
#[derive(Debug, Clone, PartialEq)]
pub enum CloseEvidence {
    Pr(u64),
    Report(Result<Option<DeliveryRead>, ToolError>),
}

const CLOSE_PR: &str = "close each item alone with --pr=<number>, the pull request that merged it";
const CLOSE_AGAIN: &str = "fix what the Why line says, then run shipmaster close again";

fn nothing(project: &str) -> String {
    format!("shipmaster close closed nothing in project {project}")
}

fn refuse(project: &str, why: &str, next: &str) -> Refusal {
    Refusal::new("shipmaster", &nothing(project), why, next)
}

/// Step 5's rule `why` refuses every id `breaks`, in the order given.
fn rule(
    project: &ProjectView,
    ids: &[&str],
    breaks: impl Fn(Option<&ItemStatus>) -> bool,
    why: &str,
    next: &str,
) -> Result<(), Refusal> {
    let broken: Vec<&str> = ids
        .iter()
        .copied()
        .filter(|id| breaks(find(project, id)))
        .collect();
    if broken.is_empty() {
        return Ok(());
    }
    Err(refuse(
        project.name(),
        &format!("{why}: {}", broken.join(", ")),
        next,
    ))
}

fn find<'v>(project: &'v ProjectView, id: &str) -> Option<&'v ItemStatus> {
    project.items().iter().find(|item| item.id() == id)
}

/// Step 4's unread project, then rules 5.1 to 5.4; the ids still to close, in order.
/// An id the view did not gather is unknown.
pub fn close_open_ids<'a>(project: &ProjectView, ids: &[&'a str]) -> Result<Vec<&'a str>, Refusal> {
    let name = project.name();
    if let Some(problem) = project.problem() {
        return Err(refuse(
            name,
            &format!("project {name} cannot be read: {problem}"),
            CLOSE_AGAIN,
        ));
    }
    rule(
        project,
        ids,
        |item| {
            item.is_none_or(|item| {
                !item.merged()
                    && item.closure().is_none()
                    && item.rows().is_empty()
                    && item.item_file_error().is_some()
            })
        },
        "no journal row and no item file shipmaster can read in docs/items for",
        "write each id as its item file does, or fix that file, then run shipmaster close again",
    )?;
    rule(
        project,
        ids,
        |item| {
            item.is_some_and(|item| {
                item.item_lock().is_some_and(ItemLockState::held)
                    || item.item_lock_error().is_some()
                    || item.run_lock().is_some()
                    || item.run_lock_error().is_some()
            })
        },
        "running, or with a lock that cannot be read",
        "wait until their shipmaster run ends, then run shipmaster close again",
    )?;
    rule(
        project,
        ids,
        |item| {
            item.is_some_and(|item| {
                item.worktree().is_some() || item.old_layout() || item.checked_out()
            })
        },
        "still checked out, in a worktree or in the project checkout",
        "check that checkout for unmerged work, remove it yourself, then run shipmaster close again",
    )?;
    rule(
        project,
        ids,
        |item| item.is_some_and(ItemStatus::merged),
        "the journal already shows as merged",
        "leave these ids out, then run shipmaster close again",
    )?;
    Ok(ids
        .iter()
        .copied()
        .filter(|id| find(project, id).is_none_or(|item| item.closure().is_none()))
        .collect())
}

/// Rule 7.1: the id of the last lock the item's non-draft rows hold, when it is the lock of
/// its latest work, of the form `.shipcraft/locks/<id>.json` and a valid `ref`.
pub(crate) fn last_lock(item: Option<&ItemStatus>, at: Timestamp) -> Option<String> {
    let rows = item?.rows();
    fn lock_of(row: &JournalRow) -> Option<&str> {
        match row {
            JournalRow::Start(start) => start.lock(),
            JournalRow::End(end) => end.lock(),
        }
    }
    let position = rows.iter().rposition(|row| lock_of(row).is_some())?;
    if rows[position + 1..]
        .iter()
        .any(|row| matches!(row, JournalRow::Start(start) if start.lock().is_none()))
    {
        return None;
    }
    let id = lock_of(&rows[position])?
        .strip_prefix(".shipcraft/locks/")?
        .strip_suffix(".json")?;
    ClosedRow::new("", at, ClosedSource::ShipcraftReport, id)?;
    Some(id.to_owned())
}

fn row_count(project: &ProjectView, id: &str) -> usize {
    find(project, id).map_or(0, |item| item.rows().len())
}

/// Step 7; one row per id, in order, with the length of the item's `ItemStatus::rows()`.
pub fn close_rows(
    project: &ProjectView,
    ids: &[&str],
    evidence: &CloseEvidence,
    at: Timestamp,
) -> Result<Vec<(ClosedRow, usize)>, Refusal> {
    let name = project.name();
    let read = match evidence {
        CloseEvidence::Pr(number) => {
            let reference = number.to_string();
            return ids
                .iter()
                .map(|id| {
                    ClosedRow::new(id, at, ClosedSource::Pr, &reference)
                        .map(|row| (row, row_count(project, id)))
                        .ok_or_else(|| {
                            refuse(
                                name,
                                &format!("{number} is not a pull request number of 1 to 9 digits"),
                                CLOSE_PR,
                            )
                        })
                })
                .collect();
        }
        CloseEvidence::Report(Err(ToolError::Refused(refusal))) => return Err(refusal.clone()),
        CloseEvidence::Report(Err(e)) => {
            return Err(refuse(
                name,
                &crate::status::tool(e),
                &format!("fix what the Why line says, or {CLOSE_PR}"),
            ));
        }
        CloseEvidence::Report(Ok(None)) => {
            return Err(refuse(
                name,
                "the project has no .shipcraft.toml, so there is no shipcraft report",
                CLOSE_PR,
            ));
        }
        CloseEvidence::Report(Ok(Some(read))) => read,
    };
    let locks: Vec<(&str, Option<String>)> = ids
        .iter()
        .map(|id| (*id, last_lock(find(project, id), at)))
        .collect();
    let no_lock: Vec<&str> = locks
        .iter()
        .filter(|(_, lock)| lock.is_none())
        .map(|(id, _)| *id)
        .collect();
    if !no_lock.is_empty() {
        return Err(refuse(
            name,
            &format!(
                "the journal holds no Shipcraft lock for the latest work of: {}",
                no_lock.join(", ")
            ),
            CLOSE_PR,
        ));
    }
    let mut rows = Vec::with_capacity(ids.len());
    let mut not_merged = Vec::new();
    for (id, lock) in &locks {
        let Some(lock) = lock else { continue };
        let state = read
            .locks()
            .iter()
            .find(|line| line.lock() == lock)
            .map(|line| line.state());
        if state == Some("merged") {
            if let Some(row) = ClosedRow::new(id, at, ClosedSource::ShipcraftReport, lock) {
                rows.push((row, row_count(project, id)));
            }
        } else {
            not_merged.push(format!(
                "{id} ({lock}: {})",
                crate::one_line(state.unwrap_or("no line"))
            ));
        }
    }
    if !not_merged.is_empty() {
        return Err(refuse(
            name,
            &format!(
                "shipcraft report does not show the last lock as merged for: {}",
                not_merged.join(", ")
            ),
            &format!("wait for the merge, or, if this machine did not see it, {CLOSE_PR}"),
        ));
    }
    Ok(rows)
}

/// Items 069 and 134: `shipmaster close` inside an agent session that shipmaster started.
pub fn close_session_refusal(marker: &str) -> Refusal {
    Refusal::new(
        "shipmaster",
        "shipmaster close does not run inside an agent session that shipmaster started",
        &format!(
            "{marker} or ORQ_SESSION is set, and shipmaster sets both in every agent session it starts; a session never closes an item for a person"
        ),
        &format!(
            "run shipmaster close from your own shell, outside every agent session; if this shell is not one, run unset {marker} ORQ_SESSION, then run shipmaster close again"
        ),
    )
}

/// Item 134: the refusal when the journal got new rows of `ids` while the command checked.
pub fn close_changed_refusal(project: &str, ids: &[String]) -> Refusal {
    refuse(
        project,
        &format!(
            "the journal got new rows while shipmaster close was checking: {}",
            ids.join(", ")
        ),
        "run shipmaster close again; it checks every id again",
    )
}

/// Item 134: the refusal when the write of the journal failed.
pub fn close_write_refusal(project: &str, error: &ToolError) -> Refusal {
    let why = match error {
        ToolError::Failed { detail, .. } => detail.clone(),
        other => crate::status::tool(other),
    };
    Refusal::new(
        "shipmaster",
        &format!("shipmaster close could not write the journal of project {project}"),
        &why,
        "fix what the Why line says, then run shipmaster close again; items already closed stay closed",
    )
}
