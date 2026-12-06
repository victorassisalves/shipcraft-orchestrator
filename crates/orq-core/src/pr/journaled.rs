//! Item 012: `orq run` with the run lock per checkout and the attempt journal, beside
//! `run_item` (item 010's Limits: "The journal item adds its own ports and its own entry
//! point beside `run_item`").

use super::item::item_lane;
use super::*;
use std::collections::HashMap;
use std::time::Duration;

/// The ports `run_journaled` uses: `run_item`'s and the four journal ports. Never grows.
pub struct JournalPorts<'a> {
    pr: &'a PrPorts<'a>,
    dirs: &'a dyn VcsDirs,
    journal: &'a dyn Journal,
    lock: &'a dyn RunLock,
    wall: &'a dyn WallClock,
}
impl<'a> JournalPorts<'a> {
    pub fn new(
        pr: &'a PrPorts<'a>,
        dirs: &'a dyn VcsDirs,
        journal: &'a dyn Journal,
        lock: &'a dyn RunLock,
        wall: &'a dyn WallClock,
    ) -> JournalPorts<'a> {
        Self {
            pr,
            dirs,
            journal,
            lock,
            wall,
        }
    }
}

/// `orq run` without `--dry-run`: `run_item` with the run lock and the attempt journal, in the
/// order under Behavior. `timeout` applies to each session; `poll` is the sleep between two
/// reads of the merge wait. `progress` gets each line, without a newline, as it happens.
pub fn run_journaled(
    project: &str,
    item: &str,
    base: &str,
    timeout: Duration,
    poll: Duration,
    ports: &JournalPorts<'_>,
    progress: &mut dyn FnMut(&str),
) -> Result<ItemRun, Refusal> {
    let run = ports.pr.green.run;
    // 1. Every check of the dry run, once; no journal port before it.
    let plan = dry_run(project, item, run.shipcraft, run.items)?;
    let before = Stage::BeforeBranch;

    // 2. The checkout's git dir.
    let git_dir = ports.dirs.git_dir().map_err(|e| before.tool(e))?;

    // 3. The run lock.
    let id = plan.item().id().to_owned();
    let since = ports.wall.now();
    match ports.lock.acquire(&git_dir, &id, since) {
        Ok(None) => {}
        Ok(Some(holder)) => return Err(held(&holder)),
        Err(ToolError::Failed { detail, .. }) => {
            return Err(Refusal::new(
                "orq",
                "the run lock cannot be taken",
                &detail,
                "fix what the Why line says (orq keeps its run lock in the checkout's git dir), then run orq run again",
            ));
        }
        Err(error) => return Err(before.tool(error)),
    }

    // 4 to 7. Every return from here releases the lock, as the last port call (8).
    let result = journaled(plan, &id, base, timeout, poll, ports, progress);
    ports.lock.release();
    result
}

/// Step 3's refusal when another run holds the lock.
fn held(holder: &RunHolder) -> Refusal {
    let path = holder.path();
    match (holder.pid(), holder.item(), holder.since()) {
        (Some(pid), Some(item), Some(since)) => Refusal::new(
            "orq",
            &format!("another orq run holds this checkout (pid {pid}, item {item}, since {since})"),
            &format!("one orq run per checkout or worktree; it holds the run lock {path}"),
            &format!(
                "wait for that run to end, or stop it with kill -INT {pid} (it stops its session and records the attempt as interrupted), then run orq run again; if it refuses because the item's branch exists, follow its Next line"
            ),
        ),
        _ => Refusal::new(
            "orq",
            "another orq run holds this checkout",
            &format!(
                "one orq run per checkout or worktree; it holds the run lock {path}, whose holder is not written yet"
            ),
            "wait for that run to end, then run orq run again",
        ),
    }
}

/// Steps 4 to 7, with the lock held: the journal, then the lane with its rows.
fn journaled(
    plan: Plan,
    id: &str,
    base: &str,
    timeout: Duration,
    poll: Duration,
    ports: &JournalPorts<'_>,
    progress: &mut dyn FnMut(&str),
) -> Result<ItemRun, Refusal> {
    let before = Stage::BeforeBranch;
    let common = ports.dirs.common_dir().map_err(|e| before.tool(e))?;
    let read = match ports.journal.open(&common) {
        Ok(read) => read,
        Err(ToolError::Failed { detail, .. }) => {
            return Err(Refusal::new(
                "orq",
                "the attempt journal cannot be opened",
                &detail,
                "fix what the Why line says (orq keeps its attempt journal in the repository's git common dir), then run orq run again",
            ));
        }
        Err(error) => return Err(before.tool(error)),
    };
    for n in read.skipped() {
        progress(&format!(
            "orq: journal: skipped line {n} of {}: not a row orq reads",
            safe(read.path())
        ));
    }
    let mut rows = JournalRows::new(ports, id, read.rows());
    let result = item_lane(plan, base, timeout, poll, ports.pr, &mut rows, progress);
    if result.is_err() {
        // 6. A refused phase's attempt ends after every progress line of that phase.
        rows.close(progress);
    }
    result
}

/// The attempt a start row opened and no end row closed yet.
struct Open {
    key: AttemptKey,
    end: Option<SessionEnd>,
}

/// `Rows` that append the attempt journal's rows (item 012 choices 8, 9, 15 and 17).
struct JournalRows<'j> {
    journal: &'j dyn Journal,
    wall: &'j dyn WallClock,
    item: String,
    /// The highest attempt of each phase of this item, read or appended (choice 15).
    highest: HashMap<Phase, u32>,
    open: Option<Open>,
}
impl<'j> JournalRows<'j> {
    fn new(ports: &JournalPorts<'j>, item: &str, read: &[JournalRow]) -> Self {
        let mut highest: HashMap<Phase, u32> = HashMap::new();
        for row in read {
            let key = row.key();
            if key.item() == item {
                let n = highest.entry(key.phase()).or_default();
                *n = (*n).max(key.attempt());
            }
        }
        Self {
            journal: ports.journal,
            wall: ports.wall,
            item: item.to_owned(),
            highest,
            open: None,
        }
    }

    /// Step 6: the open attempt's end row after a refusal, `failed` or `refused` (choice 9).
    /// A row that cannot be appended gets a notice; the phase's refusal stands.
    fn close(&mut self, progress: &mut dyn FnMut(&str)) {
        let Some(Open { key, end }) = self.open.take() else {
            return;
        };
        let result = match &end {
            Some(end) if !end.timed_out() && end.exit_code() == Some(0) => AttemptResult::Refused,
            _ => AttemptResult::Failed,
        };
        let row = AttemptEnd::new(key.clone(), self.wall.now(), result);
        let row = match &end {
            Some(end) => row.with_session(end),
            None => row,
        };
        if let Err(error) = self.journal.append(&JournalRow::End(row)) {
            let detail = match error {
                ToolError::Failed { detail, .. } => detail,
                ToolError::Refused(refusal) => {
                    refusal.text().lines().next().unwrap_or_default().to_owned()
                }
                ToolError::Missing { program } => {
                    format!("{program} is not installed or not on PATH")
                }
            };
            progress(&format!(
                "orq: journal: the end row of {} attempt {} of item {} was not written: {}",
                key.phase().name(),
                key.attempt(),
                key.item(),
                safe(&detail)
            ));
        }
    }
}
impl Rows for JournalRows<'_> {
    fn start(
        &mut self,
        phase: Phase,
        role: &Role,
        red: Option<(&str, Option<Sha>)>,
    ) -> Result<(), ToolError> {
        let n = self.highest.get(&phase).copied().unwrap_or(0) + 1;
        let key = AttemptKey::new(&self.item, phase, n);
        let mut row = AttemptStart::new(key.clone(), role, self.wall.now(), "none");
        if let Some((lock, commit)) = red {
            row = row.with_lock(lock);
            if let Some(commit) = commit {
                row = row.with_red_commit(commit);
            }
        }
        self.journal.append(&JournalRow::Start(row))?;
        self.highest.insert(phase, n);
        self.open = Some(Open { key, end: None });
        Ok(())
    }

    fn session(&mut self, end: &SessionEnd) {
        if let Some(open) = &mut self.open {
            open.end = Some(end.clone());
        }
    }

    fn ok(&mut self, red: Option<(&str, Option<Sha>)>) -> Result<(), ToolError> {
        // Closed whatever the append gives: a failed `ok` row is refused, not retried.
        let Some(Open { key, end }) = self.open.take() else {
            return Ok(());
        };
        let mut row = AttemptEnd::new(key, self.wall.now(), AttemptResult::Ok);
        if let Some(end) = &end {
            row = row.with_session(end);
        }
        if let Some((lock, commit)) = red {
            row = row.with_lock(lock);
            if let Some(commit) = commit {
                row = row.with_red_commit(commit);
            }
        }
        self.journal.append(&JournalRow::End(row))
    }
}

/// Item 013 RED stub ports.
pub struct ResumePorts<'a> {
    _journal: &'a JournalPorts<'a>,
    _probe: &'a dyn SessionProbe,
}
impl<'a> ResumePorts<'a> {
    pub fn new(journal: &'a JournalPorts<'a>, probe: &'a dyn SessionProbe) -> ResumePorts<'a> {
        Self {
            _journal: journal,
            _probe: probe,
        }
    }
}
pub fn run_resumable(
    _project: &str,
    _item: &str,
    _base: &str,
    _timeout: Duration,
    _poll: Duration,
    _ports: &ResumePorts<'_>,
    _progress: &mut dyn FnMut(&str),
) -> Result<ItemRun, Refusal> {
    Err(Refusal::new("orq", "stub", "stub", "stub"))
}
