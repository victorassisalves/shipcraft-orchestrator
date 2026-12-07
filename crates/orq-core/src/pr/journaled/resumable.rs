//! Item 013: `orq run` resumes an item from the facts and the journal, beside
//! `run_journaled` (choice 2: `run_journaled` keeps its port calls and its rows).

use super::super::item::{PrAt, Resumed, item_lane};
use super::*;

// Item 015: `run_with_fixes`, its fix hook and the replay.
mod fixes;
pub use fixes::*;

/// The ports `run_resumable` uses: `run_journaled`'s and the session probe. Never grows.
pub struct ResumePorts<'a> {
    journal: &'a JournalPorts<'a>,
    probe: &'a dyn SessionProbe,
}
impl<'a> ResumePorts<'a> {
    pub fn new(journal: &'a JournalPorts<'a>, probe: &'a dyn SessionProbe) -> ResumePorts<'a> {
        Self { journal, probe }
    }
}

/// `orq run` without `--dry-run`: `run_journaled`, or the item resumed on its checked-out
/// branch, in the order under Behavior. `timeout` applies to each session; `poll` is the
/// sleep between two reads of the merge wait. `progress` gets each line, without a newline.
pub fn run_resumable(
    project: &str,
    item: &str,
    base: &str,
    timeout: Duration,
    poll: Duration,
    ports: &ResumePorts<'_>,
    progress: &mut dyn FnMut(&str),
) -> Result<ItemRun, Refusal> {
    let settings = Resumed {
        ports: ports.journal.pr,
        base,
        timeout,
        poll,
    };
    locked(project, item, ports.journal, |plan, git_dir| {
        resumable(plan, git_dir, &settings, ports, None, progress)
    })
}

/// Steps 4 to 7 and the resume path, with the run lock held. `fix`: `run_with_fixes`'s ports,
/// which give the rows their fix hook (item 015).
fn resumable(
    plan: Plan,
    git_dir: &Path,
    settings: &Resumed<'_>,
    ports: &ResumePorts<'_>,
    fix: Option<&FixPorts<'_>>,
    progress: &mut dyn FnMut(&str),
) -> Result<ItemRun, Refusal> {
    let journal = ports.journal;
    let before = Stage::BeforeBranch;

    // 4. The journal and its skipped-line notices.
    let (read, common_dir) = open_journal(journal, progress)?;

    // 5. The session probe, before anything is written (choice 8).
    match ports.probe.running(git_dir) {
        Ok(None) => {}
        Ok(Some(live)) => return Err(live_refusal(&live)),
        Err(error) => return Err(before.tool(error)),
    }

    // 6. The checkout: item 006's steps, or the item's own branch checked out.
    let vcs = journal.pr.green.run.vcs;
    let checked = checkout_in(&plan, settings.base, vcs, true)?;

    // 7. Open attempts, once this checkout owns the item (choice 3).
    let id = plan.item().id().to_owned();
    let mut seen = read.rows().to_vec();
    for start in open_attempts(read.rows(), &id) {
        let at = journal.wall.now();
        let row = JournalRow::End(AttemptEnd::interrupted(&start, at));
        journal.journal.append(&row).map_err(|e| before.tool(e))?;
        seen.push(row);
        let key = start.key();
        progress(&format!(
            "orq: journal: {} attempt {} of item {id} was left open; recorded as interrupted",
            key.phase().name(),
            key.attempt()
        ));
    }

    let mut rows = JournalRows::new(journal, &id, &seen).with_session_dir(git_dir);
    if let Some(fix) = fix {
        let (Checked::Fresh(checkout) | Checked::Resume(checkout)) = &checked;
        rows.fix = Some(FixCtx {
            ports: fix,
            plan: plan.clone(),
            root: checkout.root.clone(),
            git_dir: git_dir.to_owned(),
            common_dir,
            timeout: settings.timeout,
            replayed: false,
        });
    }
    let result = match checked {
        Checked::Fresh(checkout) => {
            let begin = Begin {
                plan,
                entry: Entry::Checked(checkout),
            };
            let Resumed {
                ports,
                base,
                timeout,
                poll,
            } = *settings;
            item_lane(begin, base, timeout, poll, ports, &mut rows, progress)
        }
        Checked::Resume(checkout) => resume(plan, checkout, &seen, settings, &mut rows, progress),
    };
    if result.is_err() {
        // A refused phase's attempt ends after every progress line of that phase.
        rows.close(progress);
    }
    result
}

/// Step 5's refusal: a session of an earlier run may still run.
fn live_refusal(live: &LiveSession) -> Refusal {
    let (pgid, path) = (live.pgid(), safe(live.path()));
    Refusal::new(
        "orq",
        &format!("a session of an earlier orq run may still run (process group {pgid})"),
        &format!(
            "that run ended without stopping its session (for example kill -9), and the session may still change the checkout; {path} names the group"
        ),
        &format!(
            "check it with pgrep -l -g {pgid}; once it has ended, or after you stop it with kill -TERM -- -{pgid}, run orq run again; if pgrep lists no agent session there (the number was reused), empty {path} first"
        ),
    )
}

/// The resume path, with the item's branch checked out: the facts, the decision, then the
/// phase it names. `seen`: the rows read and the rows that closed open attempts.
fn resume(
    plan: Plan,
    checkout: Checkout,
    seen: &[JournalRow],
    settings: &Resumed<'_>,
    rows: &mut JournalRows<'_>,
    progress: &mut dyn FnMut(&str),
) -> Result<ItemRun, Refusal> {
    let green = settings.ports.green;
    let (vcs, base) = (green.run.vcs, settings.base);
    let spec = plan.item();
    let (id, lane) = (spec.id().to_owned(), spec.lane());
    let branch = checkout.branch.clone();
    let after = Stage::AfterBranch {
        base,
        branch: &branch,
    };

    // 1. The facts, in their order (choice 4).
    let dirty = vcs.changed_paths().map_err(|e| after.tool(e))?;
    let committed = vcs.changed_since(base).map_err(|e| after.tool(e))?;
    let status = green.run.shipcraft.status().map_err(|e| after.tool(e))?;
    let mut facts = BranchFacts::new(lane)
        .with_dirty(&strs(&dirty))
        .with_committed(&strs(&committed))
        .with_open_locks(&strs(status.open_locks()));
    match lane {
        Lane::Behavior => {
            let mut in_head = vec![];
            for path in committed.iter().filter(|p| is_lock_path(p)) {
                if vcs.is_committed(path).map_err(|e| after.tool(e))? {
                    in_head.push(path.as_str());
                }
            }
            let head_changed = green.history.changed_by_head().map_err(|e| after.tool(e))?;
            facts = facts
                .with_in_head(&in_head)
                .with_head_changed(&strs(&head_changed));
        }
        Lane::Mechanical => {
            facts = facts.with_judged(last_attempt_ok(seen, &id, Phase::Green));
        }
    }

    // Item 015 choice 13: a good fix's commit at HEAD resumes at pr without `resume_at`, whose
    // rule (d2) would refuse it. HEAD is read only when such a row exists.
    let mut after_fix = None;
    if rows.fix.is_some()
        && dirty.is_empty()
        && status.open_locks().is_empty()
        && let Some(good) = last_good_fix(seen, &id)
    {
        let text = green.history.head().map_err(|e| after.tool(e))?;
        if Sha::parse(&text) == Some(good.commit) {
            after_fix = Some((good.commit, good));
        }
    }

    // 2. The decision; a refusal starts nothing.
    let at = match &after_fix {
        Some((_, good)) => ResumeAt::Pr {
            lock: match lane {
                Lane::Behavior => good.lock.clone(),
                Lane::Mechanical => None,
            },
        },
        None => resume_at(&id, base, &branch, &facts)?,
    };

    // 3. The item's lines.
    let phase = match &at {
        ResumeAt::Red => "red",
        ResumeAt::Green { .. } | ResumeAt::Session => "green",
        ResumeAt::Pr { .. } => "pr",
    };
    progress(&format!("orq: item {id}: {}", spec.title()));
    progress(&format!("orq: resuming item {id} at {phase} on {branch}"));

    // 4. The tracked item, rebuilt from the decision.
    let mut tracked = Item::tracked(lane, rows.caps());
    tracked.apply(Fact::Started);
    if lane == Lane::Behavior {
        tracked.apply(Fact::SpecReady);
    }
    let facts: &[Fact] = match (&at, lane) {
        (ResumeAt::Green { .. }, _) => &[Fact::RedCommitted],
        (ResumeAt::Pr { .. }, Lane::Behavior) => &[Fact::RedCommitted, Fact::GreenCommitted],
        (ResumeAt::Pr { .. }, Lane::Mechanical) => &[Fact::GreenCommitted],
        _ => &[],
    };
    for fact in facts {
        tracked.apply(*fact);
    }

    // 5 and 6. The phase.
    let Resumed {
        ports,
        timeout,
        poll,
        ..
    } = *settings;
    match at {
        ResumeAt::Green { lock } => settings.green(plan, checkout, &lock, tracked, rows, progress),
        ResumeAt::Pr { lock } => {
            let at = PrAt {
                branch: &branch,
                lock,
                after_fix: after_fix.map(|(head, good)| (head, good.head)),
            };
            settings.pr(&plan, at, tracked, rows, progress)
        }
        // `Red` and `Session`, and any later variant: the lane from its session.
        _ => {
            let begin = Begin {
                plan,
                entry: Entry::Resumed { checkout, tracked },
            };
            item_lane(begin, base, timeout, poll, ports, rows, progress)
        }
    }
}

/// The newest fix attempt of an item that ended `ok` with a fix commit (item 015 choice 13).
struct GoodFix {
    /// HEAD after the fix.
    commit: Sha,
    /// The head CI or review judged before the fix.
    head: Sha,
    /// Its start row's lock.
    lock: Option<String>,
}

fn last_good_fix(rows: &[JournalRow], item: &str) -> Option<GoodFix> {
    let fix = |key: &AttemptKey| key.item() == item && key.phase() == Phase::Fix;
    let (attempt, commit) = rows
        .iter()
        .filter_map(|row| match row {
            JournalRow::End(end) if fix(end.key()) && end.result() == AttemptResult::Ok => {
                end.fix_commit().map(|commit| (end.key().attempt(), commit))
            }
            _ => None,
        })
        .max_by_key(|(attempt, _)| *attempt)?;
    rows.iter().find_map(|row| match row {
        JournalRow::Start(start) if fix(start.key()) && start.key().attempt() == attempt => {
            let (_, head) = start.fix()?;
            Some(GoodFix {
                commit,
                head,
                lock: start.lock().map(str::to_owned),
            })
        }
        _ => None,
    })
}

fn strs(paths: &[String]) -> Vec<&str> {
    paths.iter().map(String::as_str).collect()
}
