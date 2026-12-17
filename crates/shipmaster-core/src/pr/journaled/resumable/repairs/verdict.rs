//! Item 146: a person's verdict on a reported test, from the answer the run carries. Its
//! checks run before `resume_at`; once they pass, `test_wrong` runs item 037's repair from the
//! kept report and `test_right` a new GREEN on top of the last GREEN's work.

use super::*;

/// What a verdict that passed its checks gives the run.
pub(in crate::pr::journaled::resumable) struct Judged {
    choice: PendingChoice,
    lock: String,
    /// The reporting GREEN's attempt.
    k: u32,
    /// The commit it started from, `R`.
    red: String,
    report: WrongTestReport,
    path: String,
    sub: String,
    /// `test_wrong`: the GREEN's work is still in the tree, and is pushed first.
    push: bool,
    /// The entry to use (`test_wrong`) or to restore (`test_right`).
    stash: Option<Sha>,
    /// The list read before the push.
    before: Vec<(Sha, String)>,
}
impl Judged {
    pub(in crate::pr::journaled::resumable) fn lock(&self) -> &str {
        &self.lock
    }

    /// The phase the resume line names.
    pub(in crate::pr::journaled::resumable) fn phase(&self) -> &'static str {
        match self.choice {
            PendingChoice::TestWrong => "repair",
            _ => "green",
        }
    }
}

/// The item's rows, without the killed attempts that already carried an answer, as item 145
/// leaves them out to find the answer.
fn uncarried(rows: &[JournalRow], item: &str) -> Vec<JournalRow> {
    let mut rows: Vec<JournalRow> = rows
        .iter()
        .filter(|row| row.key().item() == item && row.key().phase() != Phase::Draft)
        .cloned()
        .collect();
    loop {
        let Some(last) = rows.last() else {
            return rows;
        };
        let key = last.key().clone();
        let killed = match last {
            JournalRow::Start(_) => true,
            JournalRow::End(end) => end.result() == AttemptResult::Interrupted,
        };
        let carried = rows.iter().any(|row| {
            matches!(row, JournalRow::Start(start) if *start.key() == key && start.answer().is_some())
        });
        if !(killed && carried) {
            return rows;
        }
        rows.retain(|row| *row.key() != key);
    }
}

/// The "not used" line.
fn not_used(
    choice: PendingChoice,
    branch: &str,
    red: Option<Sha>,
    progress: &mut dyn FnMut(&RunEvent),
) {
    let at = red.map_or_else(
        || "the commit of its report".to_owned(),
        |red| red.as_str().to_owned(),
    );
    progress(&RunEvent::Line(format!(
        "shipmaster: the answer {} is not used: {} is not at {at}, or its report is not kept; this run goes on without it",
        choice.name(),
        shown(branch)
    )));
}

/// A verdict the run carries on an item whose branch is gone: it starts over with a RED, and
/// the verdict is not used.
pub(in crate::pr::journaled::resumable) fn verdict_fresh(
    rows: &mut JournalRows<'_>,
    seen: &[JournalRow],
    branch: &str,
    progress: &mut dyn FnMut(&RunEvent),
) {
    let Some(choice) = rows
        .carry
        .as_ref()
        .map(PendingAnswer::choice)
        .filter(|choice| choice.is_verdict())
    else {
        return;
    };
    let red = pending_repair(&uncarried(seen, &rows.item), &rows.item)
        .and_then(|pending| pending.red_commit());
    not_used(choice, branch, red, progress);
    rows.carry = None;
}

/// The refusal of the table's "refuse" rows, by their number.
fn cannot_set_aside(id: &str, why: &str, next: &str) -> Refusal {
    Refusal::new(
        "shipmaster",
        &format!("the GREEN's work of item {id} cannot be set aside"),
        why,
        next,
    )
}

/// Steps 1 to 4 of "`shipmaster run`": `Some` when the verdict the run carries goes on, `None`
/// when it carries none or today's rules decide (the answer is then dropped). `clean`:
/// `resume_at` with the tree's changes left out.
#[allow(clippy::too_many_arguments)]
pub(in crate::pr::journaled::resumable) fn verdict(
    rows: &mut JournalRows<'_>,
    seen: &[JournalRow],
    checkout: &Checkout,
    dirty: &[String],
    clean: &dyn Fn() -> Result<ResumeAt, Refusal>,
    history: &dyn VcsHistory,
    after: &Stage<'_>,
    progress: &mut dyn FnMut(&RunEvent),
) -> Result<Option<Judged>, Refusal> {
    let Some(answer) = rows
        .carry
        .clone()
        .filter(|answer| answer.choice().is_verdict())
    else {
        return Ok(None);
    };
    let Some(fix) = rows.fix.as_ref() else {
        return Ok(None);
    };
    let Some(repairs) = fix.ports.repairs else {
        return Ok(None);
    };
    let common_dir = fix.common_dir.clone();
    let id = rows.item.clone();
    let branch = checkout.branch.as_str();
    let choice = answer.choice();
    let named = |start: &AttemptStart| {
        start.key().item() == id
            && start
                .answer()
                .is_some_and(|a| a.at() == answer.at() && a.choice() == choice)
    };

    // 1. `R`, HEAD and the kept report, on the rows without the killed attempts that carried it.
    let pending = pending_repair(&uncarried(seen, &id), &id);
    let red = pending.as_ref().and_then(PendingRepair::red_commit);
    let head = history.head().map_err(|e| after.tool(e))?;
    let at_red = red.is_some() && Sha::parse(&head) == red;
    let kept = match &pending {
        Some(pending) if at_red => kept_report(repairs, &common_dir, &id, pending.green_attempt()),
        _ => None,
    };
    let (Some(pending), Some(red), Some((path, report))) = (pending, red, kept) else {
        let used = !at_red
            && seen
                .iter()
                .any(|row| matches!(row, JournalRow::Start(start) if named(start)));
        if !used {
            not_used(choice, branch, red, progress);
        }
        rows.carry = None;
        return Ok(None);
    };
    let k = pending.green_attempt();
    let path = shown(&path);
    if answer.judged() != Some(judged_report(k, red, &report).as_str()) {
        return Err(Refusal::new(
            "shipmaster",
            &format!(
                "the answer {} is not for the report now in {path}",
                choice.name()
            ),
            "the report is not as shipmaster answer read it, so no session gets it or the answer",
            &format!(
                "read {path} and find out what changed it; then answer again if shipmaster pending lists the item, or finish the item by hand on {branch} as AGENTS.md says"
            ),
        ));
    }

    // 2. Only `Green` with the report's lock goes on.
    let folder = pending_shell_quote(&shown(&checkout.root.display().to_string()));
    let closed = |lock: Option<&str>| {
        let lock = lock.unwrap_or_default();
        Refusal::new(
            "shipmaster",
            &format!("lock {} is not open in {folder}", shown(lock)),
            &format!(
                "the last commit of {branch} holds it open, and changes in the working tree closed or deleted it; shipmaster goes on with a reported test only while its lock is open"
            ),
            &format!(
                "put the file back as that commit has it, with git -C {folder} restore --source=HEAD --staged --worktree -- {}; then run shipmaster run again with the same flags, which uses the same answer, or answer again if shipmaster pending lists the item",
                pending_shell_quote(&shown(lock))
            ),
        )
    };
    let lock = match clean()? {
        ResumeAt::Green { lock } if pending.lock().is_none_or(|l| l == lock) => lock,
        // Another lock: the guard's refusal of today, as with no verdict. Once a killed session
        // carried this answer, the rows that end at it may hold no pending repair (a killed
        // GREEN), so the guard reads them without that attempt (step 2 of "The run").
        ResumeAt::Green { lock } => {
            let carried = seen
                .iter()
                .any(|row| matches!(row, JournalRow::Start(start) if named(start)));
            if carried && pending_repair(seen, &id).is_none() {
                let left = uncarried(seen, &id);
                guard(rows, &left, checkout, Some(&lock), None, history, after)?;
            }
            rows.carry = None;
            return Ok(None);
        }
        ResumeAt::Pr { lock } => return Err(closed(lock.as_deref().or(pending.lock()))),
        _ => return Err(closed(pending.lock())),
    };
    let sub = format!("On {branch}: {}", stash_message(&id, k));
    let mut judged = Judged {
        choice,
        lock,
        k,
        red: red.as_str().to_owned(),
        report,
        path,
        sub: sub.clone(),
        push: false,
        stash: None,
        before: vec![],
    };

    // 3. A killed GREEN that carried this `test_right`: the tree stays, no stash is read.
    if choice == PendingChoice::TestRight
        && seen.iter().any(|row| {
            matches!(row, JournalRow::Start(start)
                if start.key().phase() == Phase::Green && named(start))
        })
    {
        return Ok(Some(judged));
    }

    // 4. The table: the last repair RED's start row after the report, the tree, the entries.
    let last = pending_repair(seen, &id).unwrap_or(pending);
    let row = last.set_aside().then(|| last.stash());
    let changed = !dirty.is_empty();
    let clean_next = "look at git -C {folder} status and git stash list, keep what is yours, and leave a clean tree and at most one such entry; then run shipmaster run again with the same flags, which uses the same answer, or answer again if shipmaster pending lists the item".replace("{folder}", &folder);
    if row.is_some() && changed {
        return Err(cannot_set_aside(
            &id,
            &format!("{folder} has changes after a repair RED, and they may be the RED's"),
            &clean_next,
        ));
    }
    let listed = repairs.stash.stash_entries().map_err(|e| after.tool(e))?;
    let ours: Vec<Sha> = listed
        .iter()
        .filter(|(_, subject)| *subject == sub)
        .map(|(id, _)| *id)
        .collect();
    let stash = match row {
        Some(Some(stash)) if ours.contains(&stash) => Some(stash),
        Some(Some(stash)) if listed.iter().any(|(id, _)| *id == stash) => {
            return Err(cannot_set_aside(
                &id,
                &format!(
                    "the journal names stash {}, and git stash list has it with another subject than \"{sub}\"",
                    stash.as_str()
                ),
                &format!(
                    "shipmaster did not make that entry, so leave it as it is; finish the item by hand on {branch} as AGENTS.md says"
                ),
            ));
        }
        Some(Some(stash)) => {
            let s = stash.as_str();
            return Err(cannot_set_aside(
                &id,
                &format!("stash {s} is no longer in git stash list"),
                &format!(
                    "while git still has that commit, git -C {folder} stash store -m {} {s} puts the entry back; then run shipmaster run again with the same flags, which uses the same answer; otherwise finish the item by hand on {branch} as AGENTS.md says",
                    pending_shell_quote(&sub)
                ),
            ));
        }
        _ if !ours.is_empty() && changed => {
            return Err(cannot_set_aside(
                &id,
                &format!("{folder} has changes and git stash list already has \"{sub}\""),
                &clean_next,
            ));
        }
        _ => match ours.as_slice() {
            [] => None,
            [one] => Some(*one),
            many => {
                return Err(cannot_set_aside(
                    &id,
                    &format!("git stash list has {} entries \"{sub}\"", many.len()),
                    &clean_next,
                ));
            }
        },
    };
    judged.push = changed && choice == PendingChoice::TestWrong;
    judged.stash = stash;
    judged.before = listed;
    Ok(Some(judged))
}

/// Step 5, after the item's lines: `test_wrong`'s set-aside and repair, or `test_right`'s
/// restore and the decision for its GREEN. The GREEN comes next in both.
pub(in crate::pr::journaled::resumable) fn judged_steps(
    rows: &mut JournalRows<'_>,
    judged: Judged,
    checkout: &Checkout,
    after: &Stage<'_>,
    progress: &mut dyn FnMut(&RunEvent),
) -> Result<(), Refusal> {
    let Some(repairs) = rows.fix.as_ref().and_then(|fix| fix.ports.repairs) else {
        return Ok(());
    };
    let branch = checkout.branch.as_str();
    let Judged {
        choice,
        lock,
        k,
        red,
        report,
        path,
        sub,
        push,
        stash,
        before,
    } = judged;
    let recovery = Recovery {
        branch,
        sub: sub.clone(),
        report: path.clone(),
        stash,
        kept: Kept::InTree,
    };
    if choice == PendingChoice::TestRight {
        if let Some(stash) = stash {
            if let Err(e) = repairs.stash.stash_restore(&stash) {
                let folder = pending_shell_quote(&shown(&checkout.root.display().to_string()));
                return Err(crate::deadline_coded(
                    e.timed_out(),
                    Refusal::new(
                        "shipmaster",
                        &format!("shipmaster could not restore stash {}", stash.as_str()),
                        &restore_why(&e),
                        &format!(
                            "what the apply restored, if anything, is in {folder}; look at git -C {folder} status and git stash list, where git keeps \"{sub}\" after a failed apply; leave a clean tree, then run shipmaster run again with the same flags, which uses the same answer"
                        ),
                    ),
                ));
            }
            progress(&RunEvent::Restored { stash });
        }
        repairs.stash.unstage_report().map_err(|e| after.tool(e))?;
        rows.decision = Some(format!(
            "----- a decision from the person who runs shipmaster -----\nThe person read the report of green attempt {k} and decided that this locked test is right:\n> {}\nMake it pass as it is, from the item file. The working tree may hold that session's work: check it before you build on it. Do not report this test again for the same reason.\n----- end of the decision -----\n",
            report.test()
        ));
        return Ok(());
    }

    // `test_wrong`: the push when the table asks for one, then item 037's steps 3 to 10.
    let mut stop = Stop {
        recovery,
        red: &red,
        past: false,
        repaired: None,
        message: None,
    };
    if push {
        let message = stash_message(&rows.item, k);
        stop.set_aside(repairs, &message, &[], &before, progress)?;
    } else {
        stop.recovery.stash = stash;
        stop.recovery.kept = match stash {
            Some(_) => Kept::Listed,
            None => Kept::Unrecorded,
        };
    }
    set_aside_line(stop.recovery.stash, &path, progress);
    rows.repair_steps(repairs, &report, &checkout.root, &lock, stop, progress)
}
