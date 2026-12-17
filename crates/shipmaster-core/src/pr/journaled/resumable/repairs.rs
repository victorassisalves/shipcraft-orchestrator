//! Item 037: the wrong-test repair. A GREEN that left `orq-wrong-test.json` is never
//! committed: its report is kept in the item folder, its work set aside in a stash, a repair
//! RED fixes the test, orq runs `shipcraft red --redo` and commits it, then restores the work.
//! The resume guard refuses a restart before the redo commit, or finishes the restore.

use super::*;

// Item 146: a person's verdict on a reported test.
mod verdict;
pub(super) use verdict::{judged_steps, verdict, verdict_fresh};

/// Where the GREEN's work and report are, for the `<kept>` part of a Next line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kept {
    /// K1: a listed stash.
    Listed,
    /// K2: no stash recorded.
    Unrecorded,
    /// K3: still in the working tree, before the set-aside.
    InTree,
    /// K3s: in the stash, with this many paths the stash did not take.
    Partly(usize),
    /// K4: a stash no longer listed.
    Gone,
}

/// The recovery texts of a stop, shared by the repair and the resume guard.
struct Recovery<'r> {
    branch: &'r str,
    /// `On <branch>: <message>`, the subject of orq's stash entry.
    sub: String,
    /// The report's path, as kept (or where it still is).
    report: String,
    stash: Option<Sha>,
    kept: Kept,
}
impl Recovery<'_> {
    fn s(&self) -> &str {
        self.stash.as_ref().map_or("", Sha::as_str)
    }

    fn kept(&self) -> String {
        let (s, sub, p) = (self.s(), &self.sub, &self.report);
        match self.kept {
            Kept::Listed => format!(
                "the GREEN's work is in stash {s} (\"{sub}\" in git stash list), and its report in {p}"
            ),
            Kept::Unrecorded => format!(
                "shipmaster recorded no stash of the GREEN's work (if git stash list shows \"{sub}\", that entry is it), and its report is in {p}"
            ),
            Kept::InTree => format!(
                "the GREEN's work is still in the working tree, and its report is in {p}; set the work aside with git stash push --include-untracked before you repair"
            ),
            Kept::Partly(n) => format!(
                "the GREEN's work is in stash {s} (\"{sub}\" in git stash list), {n} path(s) the stash did not take are still in the working tree, and its report is in {p}; set those aside with git stash push --include-untracked before you repair"
            ),
            Kept::Gone => format!(
                "stash {s} is no longer in git stash list (git fsck --unreachable may still find it), and the GREEN's report is in {p}"
            ),
        }
    }

    fn then(&self) -> String {
        let (s, sub) = (self.s(), &self.sub);
        match self.kept {
            Kept::Listed | Kept::Partly(_) => {
                let (made, drop) = match self.kept {
                    Kept::Partly(_) => (" and the stash you made", "drop both"),
                    _ => ("", "git stash drop that entry"),
                };
                format!(
                    "then either git stash apply {s}{made} (it works wherever the entry is in git stash list), {drop} and finish the GREEN by hand (its commit closes the lock) and open the PR with shipcraft pr, or run shipmaster run again: it restores {s} and starts a new GREEN from the repair commit"
                )
            }
            Kept::Unrecorded | Kept::Gone => format!(
                "then, if git stash list shows \"{sub}\", git stash apply that entry, drop it and finish the GREEN by hand (its commit closes the lock) and open the PR with shipcraft pr; otherwise run shipmaster run again for a new GREEN from the repair commit"
            ),
            Kept::InTree => "then git stash apply the stash you made, drop it and finish the GREEN by hand (its commit closes the lock) and open the PR with shipcraft pr".to_owned(),
        }
    }

    /// NEXT(kept): the repair is still to finish by hand.
    fn next(&self) -> String {
        let branch = self.branch;
        format!(
            "{}; finish the repair by hand on {branch} as AGENTS.md says: fix the test from the report, never from the GREEN's code, run shipcraft red --redo and commit the test with the lock (a repair that renames or drops a case, or changes a stub, takes shipcraft red --replace --reason '<why>' instead: git add both lock paths it prints with the tests and stubs, and put the line it prints in the commit body; a report that the interface is wrong needs the item file's interface fixed first, and the corrected interface in the new RED's and GREEN's prompts); {}",
            self.kept(),
            self.then()
        )
    }

    /// NEXTC(kept): the repair commit `repaired` is on the branch.
    fn next_after(&self, repaired: &str) -> String {
        format!(
            "the repair commit {repaired} is on {}; {}; {}",
            self.branch,
            self.kept(),
            self.then()
        )
    }

    /// W11's Next: a restore that failed after the repair commit `repaired`. `recorded`: the
    /// journal holds that redo commit (item 039), so a later `orq run` opens the PR.
    fn restore_next(&self, repaired: &str, recorded: bool) -> String {
        let end = if recorded {
            "then run shipmaster run again, which opens the PR once that entry is gone from git stash list, or open the PR by hand with shipcraft pr"
        } else {
            "then open the PR by hand with shipcraft pr (shipmaster run refuses an item whose GREEN reported a wrong test once its lock closed)"
        };
        format!(
            "the repair commit {repaired} is on {}; what the apply restored, if anything, is in the working tree, and git keeps \"{}\" in git stash list after a failed apply; resolve it (git status), drop that entry once its changes are in the tree (git stash drop stash@{{<n>}} with the n git stash list shows for it), finish the GREEN by hand (its commit closes the lock), {end}",
            self.branch, self.sub
        )
    }
}

/// Item 039: `orq-wrong-test.json`, or a path under a directory of that name at the top.
fn is_report_path(path: &str) -> bool {
    // Item 042: the first component, ASCII case ignored and `ſ` (U+017F) read as `s`, as a
    // case-folding file system finds the report.
    let first = path.split('/').next().unwrap_or(path);
    first.chars().count() == WRONG_TEST_FILE.chars().count()
        && first
            .chars()
            .zip(WRONG_TEST_FILE.chars())
            .all(|(got, want)| got.eq_ignore_ascii_case(&want) || (got == '\u{17F}' && want == 's'))
}

/// `orq: item <id> green <k> set aside for a wrong-test repair`.
fn stash_message(id: &str, attempt: u32) -> String {
    format!("shipmaster: item {id} green {attempt} set aside for a wrong-test repair")
}

/// W0: a port error of the repair. A refusal's lines are quoted first.
fn port_stop(error: ToolError, next: &str, progress: &mut dyn FnMut(&RunEvent)) -> Refusal {
    let timed_out = error.timed_out();
    let refusal = match error {
        ToolError::Failed { what, detail }
        | ToolError::TimedOut { what, detail }
        | ToolError::Cancelled { what, detail } => Refusal::new(
            "shipmaster",
            &format!("{what} failed during the wrong-test repair"),
            &safe(&detail),
            next,
        ),
        ToolError::Missing { program } => Refusal::new(
            "shipmaster",
            &format!("{program} is not installed or not on PATH"),
            &format!("shipmaster run starts {program} for the wrong-test repair"),
            next,
        ),
        ToolError::Refused(refusal) => {
            progress(&RunEvent::Line(
                "shipmaster: the wrong-test repair stopped on this refusal:".to_owned(),
            ));
            for line in refusal.text().lines() {
                progress(&RunEvent::Line(shown_line(line)));
            }
            Refusal::new(
                "shipmaster",
                "a step of the wrong-test repair refused",
                "its refusal is in the lines above",
                next,
            )
        }
    };
    crate::deadline_coded(timed_out, refusal)
}

/// A stop of the repair: its recovery, the commits it made, and whose final message precedes
/// the refusal.
struct Stop<'s> {
    recovery: Recovery<'s>,
    /// The RED commit the repair starts from.
    red: &'s str,
    /// A commit after `red` is on the branch (the session's or orq's).
    past: bool,
    /// The redo commit, once the `orq: red repaired` line was printed.
    repaired: Option<String>,
    /// The session whose final message precedes a refusal: the GREEN's, then the repair RED's;
    /// none before the repair RED of a resumed repair (item 039).
    message: Option<(&'static str, SessionEnd)>,
}
impl Stop<'_> {
    /// NEXT, or NEXTC once repaired.
    fn next(&self) -> String {
        match &self.repaired {
            Some(repaired) => self.recovery.next_after(repaired),
            None => self.recovery.next(),
        }
    }

    /// The Next of W0 and W9: after a commit past the RED commit, it starts by saying so.
    fn next_past(&self) -> String {
        if self.past && self.repaired.is_none() {
            format!(
                "a commit after {} is on {}, and shipmaster never rewrites it; {}",
                self.red,
                self.recovery.branch,
                self.next()
            )
        } else {
            self.next()
        }
    }

    fn message(&self, progress: &mut dyn FnMut(&RunEvent)) {
        if let Some((label, end)) = &self.message {
            final_message(label, end, progress);
        }
    }

    /// An orq refusal with `next`, after the final message.
    fn refuse(
        &self,
        what: &str,
        why: &str,
        next: &str,
        progress: &mut dyn FnMut(&RunEvent),
    ) -> Refusal {
        self.message(progress);
        Refusal::new("shipmaster", what, why, next)
    }

    /// W0, after the quoted lines and the final message.
    fn port(&self, error: ToolError, progress: &mut dyn FnMut(&RunEvent)) -> Refusal {
        let refusal = port_stop(error, &self.next_past(), progress);
        self.message(progress);
        refusal
    }

    /// Step 1's push and the list read after it: the entry is orq's by its subject and an id
    /// that `before` does not list. A failed push still names an entry git stored (item 146
    /// shares this with a `test_wrong` verdict).
    fn set_aside(
        &mut self,
        repairs: RepairPorts<'_>,
        message: &str,
        unstage: &[String],
        before: &[(Sha, String)],
        progress: &mut dyn FnMut(&RunEvent),
    ) -> Result<(), Refusal> {
        let pushed = repairs.stash.stash_push_unstaging(message, unstage);
        let after = repairs.stash.stash_entries();
        let sub = self.recovery.sub.clone();
        let own = |after: &[(Sha, String)]| {
            after
                .iter()
                .find(|(id, subject)| *subject == sub && !before.iter().any(|(old, _)| old == id))
                .map(|(id, _)| *id)
        };
        match (pushed, after) {
            (Ok(()), Ok(after)) => {
                self.recovery.stash = own(&after);
                self.recovery.kept = match self.recovery.stash {
                    Some(_) => Kept::Listed,
                    None => Kept::Unrecorded,
                };
                Ok(())
            }
            (Ok(()), Err(e)) => {
                self.recovery.kept = Kept::Unrecorded;
                Err(self.port(e, progress))
            }
            (Err(e), after) => {
                if let Some(found) = after.ok().as_deref().and_then(own) {
                    self.recovery.stash = Some(found);
                    self.recovery.kept = Kept::Listed;
                }
                Err(self.port(e, progress))
            }
        }
    }

    /// W9, with its Why.
    fn no_redo(&self, lock: &str, why: &str, progress: &mut dyn FnMut(&RunEvent)) -> Refusal {
        let what = format!(
            "the repair left no redo commit of lock {lock} on {}",
            self.recovery.branch
        );
        self.refuse(&what, why, &self.next_past(), progress)
    }

    /// W8: Shipcraft's refusal quoted, then the final message.
    fn shipcraft(
        &self,
        refusal: &Refusal,
        lock: &str,
        step: &str,
        progress: &mut dyn FnMut(&RunEvent),
    ) -> Refusal {
        progress(&RunEvent::Line(
            "shipmaster: shipcraft refused the repair:".to_owned(),
        ));
        for line in refusal.text().lines() {
            progress(&RunEvent::Line(shown_line(line)));
        }
        self.refuse(
            &format!("Shipcraft refused the repair of lock {lock}"),
            &format!(
                "{step} refused it, in the lines above; a redo keeps every locked case under its name, leaves at least one failing, and its commit holds only the tests and the lock"
            ),
            &self.next(),
            progress,
        )
    }
}

impl Repairs for JournalRows<'_> {
    fn read(&self, root: &Path) -> Result<Option<WrongTestReport>, ToolError> {
        match self.fix.as_ref().and_then(|fix| fix.ports.repairs) {
            Some(repairs) => repairs.files.read(root),
            None => Ok(None),
        }
    }

    fn repair(
        &mut self,
        report: &WrongTestReport,
        at: &ReportAt<'_>,
        progress: &mut dyn FnMut(&RunEvent),
    ) -> Result<(), Refusal> {
        let Some(fix) = &self.fix else {
            return Err(Refusal::new(
                "shipmaster",
                "no wrong-test repair hook",
                "shipmaster runs the repair only from shipmaster run",
                "run shipmaster run again",
            ));
        };
        let ports = fix.ports;
        let Some(repairs) = ports.repairs else {
            return Err(Refusal::new(
                "shipmaster",
                "no wrong-test repair hook",
                "shipmaster runs the repair only from shipmaster run",
                "run shipmaster run again",
            ));
        };
        let common_dir = fix.common_dir.clone();
        let id = self.item.clone();
        let k = self.open.as_ref().map_or(1, |open| open.key.attempt());
        let (branch, lock, test) = (at.branch, at.lock, report.test());
        let (agent, how) = (at.agent, at.how);

        // 9a, after the read: the line, the report kept, then the GREEN's end row.
        progress(&RunEvent::Line(format!(
            "shipmaster: green reported a wrong test: {test}"
        )));
        // Item 043: each listed spelling of the report, found before the move; a path that
        // cannot be compared is unstaged too (fail closed).
        let unstage: Vec<String> = at
            .listed
            .iter()
            .filter(|path| repairs.files.is_report_file(at.root, path).unwrap_or(true))
            .cloned()
            .collect();
        let kept = repairs.store.keep_report(at.root, &common_dir, &id, k);
        let report_path = match &kept {
            Ok(path) => path.display().to_string(),
            Err(_) => crate::paths::join(at.root, WRONG_TEST_FILE)
                .display()
                .to_string(),
        };
        let message = stash_message(&id, k);
        let mut stop = Stop {
            recovery: Recovery {
                branch,
                sub: format!("On {branch}: {message}"),
                report: report_path.clone(),
                stash: None,
                kept: Kept::InTree,
            },
            red: at.red,
            past: false,
            repaired: None,
            message: Some(("green", at.end.clone())),
        };
        let wrote = self.end_wrong_test(test, &report_path);
        if let Err(e) = kept {
            return Err(stop.port(e, progress));
        }
        if let Err(e) = wrote {
            return Err(stop.port(e, progress));
        }
        let p = report_path.as_str();
        if at.moved {
            return Err(stop.refuse(
                &format!(
                    "the green session reported a wrong test and committed after the RED commit ({agent}, {how})"
                ),
                &format!(
                    "a repair starts from the RED commit {}, and the GREEN's commits cannot be set aside without rewriting {branch}, which shipmaster never does",
                    at.red
                ),
                &format!(
                    "read the report in {p}; as AGENTS.md says after a GREEN commit, repair the test with shipcraft red --redo on {branch} by hand, or open the new RED on a new branch; shipmaster never rewrites {branch}"
                ),
                progress,
            ));
        }
        // Item 146: after a person judged a test right, no repair starts by itself.
        if judged_right(&self.history, &id) {
            return Err(stop.refuse(
                &format!(
                    "the green session reported a wrong test after a person judged it right: {test}"
                ),
                "a person answered test_right since the last RED, so shipmaster starts no repair by itself",
                &format!(
                    "read the report in {p}, then answer the item's new entry in shipmaster pending, or repair the test by hand as AGENTS.md says"
                ),
                progress,
            ));
        }
        let n = repaired_reports_since_red(&self.history, &id);
        if n >= 1 {
            let base = at.base;
            return Err(stop.refuse(
                &format!("the green session reported a wrong test after shipmaster's repair: {test}"),
                &format!(
                    "shipmaster ran {n} repair(s) since the RED of lock {lock}, and it runs one per RED; this one needs a person"
                ),
                &format!(
                    "read the report in {p} and the item file; repair the test by hand as AGENTS.md says, or fix the item file on {base} and start over with git switch {base} && git branch -D {branch}"
                ),
                progress,
            ));
        }

        // 1. The set-aside: orq's own entry, by its subject and a new id.
        let before = repairs
            .stash
            .stash_entries()
            .map_err(|e| stop.port(e, progress))?;
        stop.set_aside(repairs, &message, &unstage, &before, progress)?;
        // 2. The line.
        set_aside_line(stop.recovery.stash, p, progress);

        self.repair_steps(repairs, report, at.root, lock, stop, progress)
    }
}

impl JournalRows<'_> {
    /// Item 037's steps 3 to 10, after the set-aside line: the repair RED's start row and
    /// session, the redo commit, then the restore of what `stop` says was saved. Item 039: a
    /// resumed repair starts here too, with no final message before the repair RED's.
    fn repair_steps(
        &mut self,
        repairs: RepairPorts<'_>,
        report: &WrongTestReport,
        root: &Path,
        lock: &str,
        mut stop: Stop<'_>,
        progress: &mut dyn FnMut(&RunEvent),
    ) -> Result<(), Refusal> {
        let Some(fix) = &self.fix else {
            return Ok(());
        };
        let ports = fix.ports;
        let green = ports.resume.journal.pr.green;
        let (vcs, history, write) = (green.run.vcs, green.history, green.run.vcs_write);
        let plan = fix.plan.clone();
        let timeout = fix.timeout;
        let id = self.item.clone();
        let (branch, red) = (stop.recovery.branch, stop.red);
        let test = report.test();
        let saved = stop.recovery.stash;

        // 3. The repair RED's start row, so the stash id is durable before anything can stop.
        let Some(red_role) = plan.red().cloned() else {
            return Err(stop.refuse(
                "no red role in .shipcraft.toml [roles]",
                "the repair RED is a session of the red role",
                &stop.next(),
                progress,
            ));
        };
        let red_commit = Sha::parse(red);
        self.begin_row(
            Phase::Red,
            &red_role,
            Some((lock, red_commit)),
            None,
            Some(saved),
        )
        .map_err(|e| stop.port(e, progress))?;

        // 4. A clean tree, then the RED brief.
        let left = vcs.changed_paths().map_err(|e| stop.port(e, progress))?;
        if let Some(first) = left.first() {
            if saved.is_some() {
                stop.recovery.kept = Kept::Partly(left.len());
            } else {
                stop.recovery.kept = Kept::InTree;
            }
            return Err(stop.refuse(
                &format!(
                    "the working tree on {branch} is not clean after git stash push --include-untracked"
                ),
                &format!(
                    "{} changed path(s) remain, the first {}; the repair RED must not see the GREEN's work",
                    left.len(),
                    safe(first)
                ),
                &stop.next(),
                progress,
            ));
        }
        let brief = green
            .run
            .briefs
            .brief(Phase::Red)
            .map_err(|e| stop.port(e, progress))?;
        let Some(brief) = brief else {
            return Err(stop.refuse(
                "no RED brief (.shipcraft/briefs/red.md)",
                "the repair RED's prompt starts with Shipcraft's RED brief",
                &stop.next(),
                progress,
            ));
        };

        // 5. The repair RED session.
        let spec = plan.item();
        let path = spec.path().unwrap_or_default();
        progress(&RunEvent::RepairRedStarted {
            role: red_role.to_string(),
        });
        // Item 038: with packs, the repair RED's pack, after its start row and the clean tree.
        let extra = PackExtra::Repair {
            report: &format!("Test: {test}\n{}", report.reason()),
            lock,
            commit: red_commit,
        };
        let packed = match self.built_pack(PackKind::Red, spec, path, None, extra, progress) {
            Ok(packed) => packed,
            Err(PackStop::Port(e)) => return Err(stop.port(e, progress)),
            Err(PackStop::Size { what, why }) => {
                return Err(stop.refuse(&what, &why, &stop.next(), progress));
            }
        };
        // Its version is in its line and its kept file; GREEN 2's row records GREEN 2's pack.
        self.pending = None;
        let prompt = match packed {
            Some(text) => text,
            None => RepairPrompt::new(&brief, spec, path, lock, red_commit, report).to_string(),
        };
        let mut request = SessionRequest::new(&red_role, Phase::Red, root, &prompt, timeout);
        if let Some(dir) = &self.session_dir {
            request = request.with_session_dir(dir);
        }
        let request = self.noted(request, progress);
        let end = green
            .run
            .agents
            .run(&request)
            .map_err(|e| stop.port(e, progress))?;
        self.session(&end);
        let how = session_how(&end, request.timeout());
        progress(&RunEvent::Line(format!(
            "shipmaster: repair red ended: {how}"
        )));
        stop.message = Some(("repair red", end));
        let agent = red_role.agent.as_str();

        // 6. Still on the branch, with the RED commit under HEAD.
        let current = vcs.current_branch().map_err(|e| stop.port(e, progress))?;
        if current != branch {
            return Err(stop.refuse(
                &format!(
                    "the repair red session left {branch}: {} is checked out",
                    safe(&current)
                ),
                "shipmaster commits a repair only on the item's branch",
                &stop.next(),
                progress,
            ));
        }
        let head = history.head().map_err(|e| stop.port(e, progress))?;
        let moved = head != red;
        if moved && !history.contains(red).map_err(|e| stop.port(e, progress))? {
            return Err(stop.refuse(
                &format!(
                    "the repair red session rewrote {branch}: {} is no longer on it",
                    red
                ),
                &format!("a repair adds commits after {} and never rewrites it", red),
                &stop.next(),
                progress,
            ));
        }
        stop.past = moved;

        // 7. orq's entry is still listed.
        if let Some(stash) = saved {
            let listed = repairs
                .stash
                .stash_entries()
                .map_err(|e| stop.port(e, progress))?;
            if !listed.iter().any(|(id, _)| *id == stash) {
                stop.recovery.kept = Kept::Gone;
                return Err(stop.refuse(
                    &format!(
                        "the repair red session changed git's stash: stash {} is no longer in git stash list",
                        stash.as_str()
                    ),
                    "the GREEN's work may now be in the working tree, and shipmaster commits only the repaired tests",
                    &stop.next(),
                    progress,
                ));
            }
        }

        // 8. What the session left.
        let dirty = vcs.changed_paths().map_err(|e| stop.port(e, progress))?;
        match (moved, dirty.is_empty()) {
            (false, true) => {
                return Err(stop.refuse(
                    &format!("the repair red session changed nothing ({agent}, {how})"),
                    &format!(
                        "no commit after {} and no change in the working tree; its final message above may say why",
                        red
                    ),
                    &stop.next(),
                    progress,
                ));
            }
            (true, false) => {
                return Err(stop.refuse(
                    &format!("the repair red session left a partial repair ({agent}, {how})"),
                    &format!(
                        "it committed after {} and left {} changed path(s) uncommitted",
                        red,
                        dirty.len()
                    ),
                    &stop.next(),
                    progress,
                ));
            }
            // The session committed the repair; orq runs nothing.
            (true, true) => {}
            (false, false) => {
                // Item 043: the name rule, or else the file system's identity (W0 on error).
                let mut stray = None;
                for path in &dirty {
                    let is_stray = (path.starts_with(".shipcraft/locks/") && path.as_str() != lock)
                        || is_report_path(path)
                        || repairs
                            .files
                            .is_report_file(root, path)
                            .map_err(|e| stop.port(e, progress))?;
                    if is_stray {
                        stray = Some(path);
                        break;
                    }
                }
                if let Some(stray) = stray {
                    let why = format!(
                        "the repair left {}; a repair rewrites only {lock} and the tests",
                        safe(stray)
                    );
                    return Err(stop.no_redo(lock, &why, progress));
                }
                if !dirty.iter().any(|path| path == lock) {
                    match repairs.redo.redo() {
                        Ok(Some(redone)) if redone == lock => {}
                        Ok(Some(redone)) => {
                            let why = format!(
                                "shipcraft red --redo redone {}, not {lock}",
                                safe(&redone)
                            );
                            return Err(stop.no_redo(lock, &why, progress));
                        }
                        Ok(None) => {
                            return Err(stop.refuse(
                                &format!(
                                    "the repair red session changed no locked test ({agent}, {how})"
                                ),
                                &format!("shipcraft red --redo found lock {lock} unchanged"),
                                &stop.next(),
                                progress,
                            ));
                        }
                        Err(ToolError::Refused(refusal)) => {
                            return Err(stop.shipcraft(
                                &refusal,
                                lock,
                                "shipcraft red --redo",
                                progress,
                            ));
                        }
                        Err(e) => return Err(stop.port(e, progress)),
                    }
                    progress(&RunEvent::Line(format!(
                        "shipmaster: shipcraft red --redo: redone {lock}"
                    )));
                }
                let commit = format!("test: repair the RED for item {id}");
                write.stage_all().map_err(|e| stop.port(e, progress))?;
                match write.commit(&commit) {
                    Ok(()) => {}
                    Err(ToolError::Refused(refusal)) => {
                        return Err(stop.shipcraft(&refusal, lock, "the commit hook", progress));
                    }
                    Err(e) => return Err(stop.port(e, progress)),
                }
                stop.past = true;
                progress(&RunEvent::Line(format!("shipmaster: commit: {commit}")));
                let left = vcs.changed_paths().map_err(|e| stop.port(e, progress))?;
                if let Some(first) = left.first() {
                    let why = format!(
                        "{} changed path(s) after the repair commit, the first {}",
                        left.len(),
                        safe(first)
                    );
                    return Err(stop.no_redo(lock, &why, progress));
                }
            }
        }

        // 9. The redo fact: exactly the lock open, and HEAD's commit changes it.
        let status = green
            .run
            .shipcraft
            .status()
            .map_err(|e| stop.port(e, progress))?;
        if status.open_locks() != [lock] {
            let open = match status.open_locks() {
                [] => "none".to_owned(),
                open => safe(&open.join(", ")),
            };
            let why = format!(
                "shipcraft status lists open locks {open}; a repair keeps exactly {lock} open"
            );
            return Err(stop.no_redo(lock, &why, progress));
        }
        let repaired = history.head().map_err(|e| stop.port(e, progress))?;
        let changed = history
            .changed_by_head()
            .map_err(|e| stop.port(e, progress))?;
        if !changed.iter().any(|path| path == lock) {
            let why = format!("HEAD's commit {} does not change {lock}", safe(&repaired));
            return Err(stop.no_redo(lock, &why, progress));
        }
        progress(&RunEvent::RedRepaired {
            lock: lock.to_string(),
            head: safe(&repaired),
        });
        stop.repaired = Some(safe(&repaired));
        // Item 039: a stop from here on records the redo commit on the repair RED's end row.
        if let Some(open) = &mut self.open {
            open.repaired = Sha::parse(&repaired);
        }

        // 10. The restore, only when something was saved.
        if let Some(stash) = saved {
            let listed = repairs
                .stash
                .stash_entries()
                .map_err(|e| stop.port(e, progress))?;
            if !listed.iter().any(|(id, _)| *id == stash) {
                stop.recovery.kept = Kept::Gone;
                return Err(stop.refuse(
                    &format!("stash {} is no longer in git stash list", stash.as_str()),
                    "shipmaster restores only its own entry, by id, after it checks the list",
                    &stop.next(),
                    progress,
                ));
            }
            if let Err(e) = repairs.stash.stash_restore(&stash) {
                let next = stop.recovery.restore_next(&safe(&repaired), true);
                return Err(crate::deadline_coded(
                    e.timed_out(),
                    stop.refuse(
                        &format!("shipmaster could not restore stash {}", stash.as_str()),
                        &restore_why(&e),
                        &next,
                        progress,
                    ),
                ));
            }
            progress(&RunEvent::Restored { stash });
        }
        Ok(())
    }
}

/// Step 2's line: what the set-aside saved, and where the report is.
fn set_aside_line(saved: Option<Sha>, report: &str, progress: &mut dyn FnMut(&RunEvent)) {
    progress(&RunEvent::SetAside {
        stash: saved,
        report: report.to_owned(),
    });
}

/// W11's Why: `<what>: <detail>`.
fn restore_why(error: &ToolError) -> String {
    match error {
        ToolError::Failed { what, detail }
        | ToolError::TimedOut { what, detail }
        | ToolError::Cancelled { what, detail } => {
            format!("{what}: {}", safe(detail))
        }
        other => error_detail(other),
    }
}

/// What the resume guard decided (item 037's Resume).
pub(super) enum Guard {
    /// No repair under way, or one the guard leaves to today's resume.
    None,
    /// A repair after its redo commit: the stash to restore once the item's lines are printed,
    /// with HEAD as the redo commit. `recorded`: the journal holds the redo commit (item 039).
    Restore {
        stash: Sha,
        head: String,
        sub: String,
        report: String,
        recorded: bool,
    },
    /// Item 039: a repair stopped before its redo commit, resumed from the kept report and the
    /// recorded stash once the item's lines are printed.
    Repair(Box<Resumable>),
}

/// Item 039: what a resumed repair starts from.
pub(super) struct Resumable {
    stash: Option<Sha>,
    report: WrongTestReport,
    path: String,
    red: String,
    sub: String,
}

/// Item 039 step 1: the last repair RED stopped in a way a restart resumes: interrupted, or
/// failed before its session.
fn stopped_early(pending: &PendingRepair) -> bool {
    pending.set_aside()
        && match pending.repair_end() {
            Some(AttemptResult::Interrupted) => true,
            Some(AttemptResult::Failed) => !pending.repair_had_session(),
            _ => false,
        }
}

/// The resume guard's steps 1, 2 and 4: `R1` when a repair is under way before its redo
/// commit, against another lock, or after its lock closed. `ResumeAt::Pr` is `pr`; `Green`
/// is `green` with its lock. Reads nothing unless `rows` has the repair ports and a repair is
/// pending. Item 039: a repair stopped before its redo commit resumes, and a closed lock after
/// a recorded redo commit goes on to the PR.
pub(super) fn guard(
    rows: &JournalRows<'_>,
    seen: &[JournalRow],
    checkout: &Checkout,
    green_lock: Option<&str>,
    pr_lock: Option<Option<&str>>,
    history: &dyn VcsHistory,
    after: &Stage<'_>,
) -> Result<Guard, Refusal> {
    let Some(fix) = rows.fix.as_ref() else {
        return Ok(Guard::None);
    };
    let Some(repairs) = fix.ports.repairs else {
        return Ok(Guard::None);
    };
    let id = rows.item.as_str();
    let Some(pending) = pending_repair(seen, id) else {
        return Ok(Guard::None);
    };
    let branch = checkout.branch.as_str();
    let k = pending.green_attempt();
    let report = match pending.report() {
        Some(report) => report.to_owned(),
        None => crate::paths::join(&checkout.root, WRONG_TEST_FILE)
            .display()
            .to_string(),
    };
    let sub = format!("On {branch}: {}", stash_message(id, k));
    let reported = match pending.test() {
        Some(test) => format!("reported {} as a wrong test", safe(test)),
        None => "reported a wrong test".to_owned(),
    };
    let what = format!("item {id} stopped in a wrong-test repair on {branch}");

    // 4. A closed lock after the reporting GREEN.
    if let Some(lock) = pr_lock {
        // Item 039 step 5: after a recorded redo commit, the PR, once it is on the branch and
        // the GREEN's work is no longer set aside.
        if let Some(done) = pending.repaired()
            && history.contains(done.as_str()).map_err(|e| after.tool(e))?
        {
            let Some(stash) = pending.stash() else {
                return Ok(Guard::None);
            };
            let listed = repairs.stash.stash_entries().map_err(|e| after.tool(e))?;
            if !listed.iter().any(|(id, _)| *id == stash) {
                return Ok(Guard::None);
            }
            let (f, s) = (done.as_str(), stash.as_str());
            return Err(Refusal::new(
                "shipmaster",
                &what,
                &format!(
                    "green attempt {k} {reported}, and the repair commit {f} is on {branch}, but stash {s} still holds the GREEN's work; shipmaster opens no PR while the GREEN's work is set aside"
                ),
                &format!(
                    "check whether the commits on {branch} already hold the work in {s} (git stash show --include-untracked -p {s}); if they do, or the GREEN that closed the lock replaces it, drop the entry (git stash drop stash@{{<n>}} with the n git stash list shows for it) and run shipmaster run again, which opens the PR if nothing else stops it; otherwise git stash apply {s}, finish the item by hand on {branch} and open the PR with shipcraft pr"
                ),
            ));
        }
        let lock = pending.lock().or(lock).unwrap_or("of the RED");
        return Err(Refusal::new(
            "shipmaster",
            &what,
            &format!(
                "green attempt {k} {reported}, and lock {lock} closed after it; shipmaster opens no PR for a GREEN that reported a wrong test"
            ),
            &format!(
                "read the report in {report}; if a redo commit of {lock} on {branch} came before the GREEN that closed it, the repair is done: open the PR by hand with shipcraft pr; otherwise, as AGENTS.md says after a GREEN commit, repair the test by hand on {branch}, or open the new RED on a new branch; shipmaster never rewrites {branch}"
            ),
        ));
    }
    let Some(lock) = green_lock else {
        return Ok(Guard::None);
    };

    // 1 and 2. HEAD, then the redo commit and the lock.
    let head = history.head().map_err(|e| after.tool(e))?;
    let mut at_red = None;
    let why = match (pending.red_commit(), pending.lock()) {
        (_, Some(reported_lock)) if reported_lock != lock => Some(format!(
            "green attempt {k} {reported} against lock {}, and the open lock is now {}; a repair keeps {}",
            safe(reported_lock),
            safe(lock),
            safe(reported_lock)
        )),
        (None, _) => Some(format!(
            "green attempt {k} {reported}, and no redo commit followed the RED commit; shipmaster does not resume a repair before its redo commit"
        )),
        (Some(red), _) if Sha::parse(&head) == Some(red) => {
            at_red = Some(red);
            Some(format!(
                "green attempt {k} {reported}, and no redo commit followed {}; shipmaster does not resume a repair before its redo commit",
                red.as_str()
            ))
        }
        _ => None,
    };
    let stash = pending.stash();
    if let Some(why) = why {
        // Item 039 step 1: a repair stopped early, its kept report read, then the list once.
        let mut listed = None;
        if let Some(red) = at_red
            && stopped_early(&pending)
            && let Some(kept) = kept_report(repairs, &fix.common_dir, id, k)
        {
            let entries = repairs.stash.stash_entries();
            let resumes = match (&entries, stash) {
                (Ok(list), Some(stash)) => list.iter().any(|(id, _)| *id == stash),
                (Ok(list), None) => !list.iter().any(|(_, subject)| *subject == sub),
                (Err(_), _) => false,
            };
            if resumes {
                let (path, report) = kept;
                return Ok(Guard::Repair(Box::new(Resumable {
                    stash,
                    report,
                    path,
                    red: red.as_str().to_owned(),
                    sub,
                })));
            }
            listed = Some(entries);
        }
        let kept = match stash {
            None => Kept::Unrecorded,
            Some(stash) => match listed.unwrap_or_else(|| repairs.stash.stash_entries()) {
                Ok(listed) if !listed.iter().any(|(id, _)| *id == stash) => Kept::Gone,
                _ => Kept::Listed,
            },
        };
        let recovery = Recovery {
            branch,
            sub,
            report,
            stash,
            kept,
        };
        return Err(Refusal::new("shipmaster", &what, &why, &recovery.next()));
    }
    Ok(match stash {
        Some(stash) => Guard::Restore {
            stash,
            head: safe(&head),
            sub,
            report,
            recorded: pending.repaired().is_some(),
        },
        None => Guard::None,
    })
}

/// Item 039 step 1a: the report kept for green attempt `k`, found by the store and read; `None`
/// when either is missing or fails.
fn kept_report(
    repairs: RepairPorts<'_>,
    common_dir: &Path,
    id: &str,
    k: u32,
) -> Option<(String, WrongTestReport)> {
    let path = repairs.store.kept_report(common_dir, id, k).ok()??;
    let report = repairs.files.read_kept(&path).ok()??;
    Some((path.display().to_string(), report))
}

/// The resume guard's step 3, after the item's lines: orq's entry restored when still listed.
/// Item 039: a repair stopped before its redo commit is resumed instead.
pub(super) fn restore_on_resume(
    rows: &mut JournalRows<'_>,
    guard: Guard,
    checkout: &Checkout,
    lock: Option<&str>,
    progress: &mut dyn FnMut(&RunEvent),
) -> Result<(), Refusal> {
    let branch = checkout.branch.as_str();
    let (stash, head, sub, report, recorded) = match guard {
        Guard::None => return Ok(()),
        Guard::Repair(resumable) => {
            return resume_repair(rows, *resumable, checkout, lock, progress);
        }
        Guard::Restore {
            stash,
            head,
            sub,
            report,
            recorded,
        } => (stash, head, sub, report, recorded),
    };
    let Some(repairs) = rows.fix.as_ref().and_then(|fix| fix.ports.repairs) else {
        return Ok(());
    };
    let recovery = Recovery {
        branch,
        sub,
        report,
        stash: Some(stash),
        kept: Kept::Listed,
    };
    let listed = repairs
        .stash
        .stash_entries()
        .map_err(|e| port_stop(e, &recovery.next_after(&head), progress))?;
    let s = stash.as_str();
    if !listed.iter().any(|(id, _)| *id == stash) {
        progress(&RunEvent::Line(format!(
            "shipmaster: stash {s} is no longer in git stash list; shipmaster did not restore it"
        )));
        return Ok(());
    }
    if let Err(e) = repairs.stash.stash_restore(&stash) {
        return Err(crate::deadline_coded(
            e.timed_out(),
            Refusal::new(
                "shipmaster",
                &format!("shipmaster could not restore stash {s}"),
                &restore_why(&e),
                &recovery.restore_next(&head, recorded),
            ),
        ));
    }
    progress(&RunEvent::Restored { stash });
    Ok(())
}

/// Item 039 step 4: the set-aside line again, then item 037's steps 3 to 10 from the kept
/// report and the recorded stash. No push, no kept report and no `wrong_test` row.
fn resume_repair(
    rows: &mut JournalRows<'_>,
    resumable: Resumable,
    checkout: &Checkout,
    lock: Option<&str>,
    progress: &mut dyn FnMut(&RunEvent),
) -> Result<(), Refusal> {
    let Some(repairs) = rows.fix.as_ref().and_then(|fix| fix.ports.repairs) else {
        return Ok(());
    };
    let Some(lock) = lock else {
        return Ok(());
    };
    let Resumable {
        stash,
        report,
        path,
        red,
        sub,
    } = resumable;
    set_aside_line(stash, &path, progress);
    let stop = Stop {
        recovery: Recovery {
            branch: &checkout.branch,
            sub,
            report: path,
            stash,
            kept: match stash {
                Some(_) => Kept::Listed,
                None => Kept::Unrecorded,
            },
        },
        red: &red,
        past: false,
        repaired: None,
        message: None,
    };
    rows.repair_steps(repairs, &report, &checkout.root, lock, stop, progress)
}

/// Item 038: what the report checks before a PR read: `Read` once the top-level report was
/// read and found absent, so step 1 does not read it again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ReportGate {
    Off,
    Unread,
    Read,
}

/// Item 038: the report checks run only with the repair ports, on the behavior lane, and with
/// no repair under way (item 037's guard has that case) or one whose redo commit is recorded.
pub(super) fn report_gate(rows: &JournalRows<'_>, seen: &[JournalRow], lane: Lane) -> ReportGate {
    let on = rows
        .fix
        .as_ref()
        .is_some_and(|fix| fix.ports.repairs.is_some());
    // Item 039: also after a recorded redo commit, whose closed lock goes on to the PR.
    let pending = pending_repair(seen, &rows.item);
    if on && lane == Lane::Behavior && pending.is_none_or(|pending| pending.repaired().is_some()) {
        ReportGate::Unread
    } else {
        ReportGate::Off
    }
}

/// Every control character dropped (R2's `<root>`, `<test>`, `<detail>` and `<path>`).
fn shown(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect()
}

/// Reads `<root>/orq-wrong-test.json`: R2 (report) or R2 (unreadable) when it is there.
fn top_report(
    rows: &JournalRows<'_>,
    checkout: &Checkout,
    gate: &mut ReportGate,
) -> Result<(), Refusal> {
    let Some(repairs) = rows.fix.as_ref().and_then(|fix| fix.ports.repairs) else {
        return Ok(());
    };
    *gate = ReportGate::Read;
    let why = match repairs.files.read(&checkout.root) {
        Ok(None) => return Ok(()),
        Ok(Some(report)) => format!(
            "the file reports {} as a wrong test; shipmaster opens no PR for a GREEN that reported a wrong test",
            shown(report.test())
        ),
        Err(e) => format!(
            "{}; shipmaster opens no PR for a GREEN that left a report",
            shown(&error_detail(&e))
        ),
    };
    let (id, branch) = (rows.item.as_str(), checkout.branch.as_str());
    let root = shown(&checkout.root.display().to_string());
    Err(Refusal::new(
        "shipmaster",
        &format!(
            "item {id} has {WRONG_TEST_FILE} at the top of {root}, and its lock closed on {branch}"
        ),
        &why,
        &format!(
            "read {root}/{WRONG_TEST_FILE}; as AGENTS.md says after a GREEN commit, repair the test by hand on {branch}, or open the new RED on a new branch; shipmaster never rewrites {branch}; never set the file aside with git stash: shipmaster would no longer see it and would open the PR; if the locked tests are right after all and no commit holds the file, move it out of the checkout and run shipmaster run again"
        ),
    ))
}

/// Item 038 step 0: with no open lock and a lock among the committed paths, a report among the
/// dirty or the committed paths is read before item 013's rule (b) and rule (d2).
pub(super) fn report_before_rules(
    rows: &JournalRows<'_>,
    checkout: &Checkout,
    gate: &mut ReportGate,
    (dirty, committed, open): (&[String], &[String], &[String]),
) -> Result<(), Refusal> {
    if *gate != ReportGate::Unread
        || !open.is_empty()
        || !committed.iter().any(|path| is_lock_path(path))
    {
        return Ok(());
    }
    let Some(repairs) = rows.fix.as_ref().and_then(|fix| fix.ports.repairs) else {
        return Ok(());
    };
    // Item 043: the name rule, or else the file system's identity; an error lets the read
    // decide.
    let named = |paths: &[String]| {
        paths.iter().any(|path| {
            is_report_path(path)
                || repairs
                    .files
                    .is_report_file(&checkout.root, path)
                    .unwrap_or(true)
        })
    };
    if !named(dirty) && !named(committed) {
        return Ok(());
    }
    top_report(rows, checkout, gate)
}

/// Item 038 step 1: on the pr path, the top-level report, then the kept report of the item's
/// last GREEN attempt when its journal row is missing.
pub(super) fn report_before_pr(
    rows: &JournalRows<'_>,
    seen: &[JournalRow],
    checkout: &Checkout,
    gate: &mut ReportGate,
    after: &Stage<'_>,
) -> Result<(), Refusal> {
    if *gate == ReportGate::Off {
        return Ok(());
    }
    let Some(fix) = rows.fix.as_ref() else {
        return Ok(());
    };
    let Some(repairs) = fix.ports.repairs else {
        return Ok(());
    };
    if *gate == ReportGate::Unread {
        top_report(rows, checkout, gate)?;
    }
    let id = rows.item.as_str();
    let green = |key: &AttemptKey| key.item() == id && key.phase() == Phase::Green;
    let Some(k) = seen
        .iter()
        .filter(|row| green(row.key()))
        .map(|row| row.key().attempt())
        .max()
    else {
        return Ok(());
    };
    let recorded = seen.iter().any(|row| {
        matches!(row, JournalRow::End(end)
            if green(end.key()) && end.key().attempt() == k
                && end.result() == AttemptResult::WrongTest)
    });
    if recorded {
        return Ok(());
    }
    let Some(path) = repairs
        .store
        .kept_report(&fix.common_dir, id, k)
        .map_err(|e| after.tool(e))?
    else {
        return Ok(());
    };
    let (path, branch) = (shown(&path.display().to_string()), checkout.branch.as_str());
    Err(Refusal::new(
        "shipmaster",
        &format!(
            "item {id} has a kept wrong-test report of green attempt {k}, and its lock closed on {branch}"
        ),
        &format!(
            "shipmaster kept it in {path}, and the journal has no wrong_test row for it (a stop or a crash came in between); shipmaster opens no PR for a GREEN that reported a wrong test"
        ),
        &format!(
            "read {path}; as AGENTS.md says after a GREEN commit, repair the test by hand on {branch}, or open the new RED on a new branch; shipmaster never rewrites {branch}; if the locked tests are right after all, delete {path} and run shipmaster run again"
        ),
    ))
}
