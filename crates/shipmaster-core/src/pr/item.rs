//! Item 010: `orq run` on either lane. The behavior lane is `run_pr`; the mechanical lane is
//! one green-role session, the facts it left, then item 009's PR stage.

use super::*;
use std::fmt;
use std::time::Duration;

/// The prompt of the one session of a mechanical item (item 010 choice 2), exactly the
/// lines under Behavior. Pure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MechanicalPrompt {
    item: ItemSpec,
    item_path: String,
}
impl MechanicalPrompt {
    /// `item_path`: the item file, as the caller shows it.
    pub fn new(item: &ItemSpec, item_path: &str) -> MechanicalPrompt {
        Self {
            item: item.clone(),
            item_path: item_path.into(),
        }
    }
}
impl fmt::Display for MechanicalPrompt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (id, title, path) = (self.item.id(), self.item.title(), &self.item_path);
        writeln!(
            f,
            "You are the MECHANICAL session. Make the change the item file asks for, on AGENTS.md's mechanical lane: no RED, no GREEN and no lock."
        )?;
        writeln!(f)?;
        writeln!(f, "Item {id}: {title}")?;
        writeln!(f, "Item file: {path}")?;
        writeln!(f)?;
        writeln!(
            f,
            "Commit the change on the checked-out branch once the tests it affects pass in one run (AGENTS.md). If you cannot commit (for example in a sandbox that denies writes under .git), leave the change in the working tree and exit; shipmaster commits it."
        )?;
        writeln!(
            f,
            "Never run shipcraft red and never write under .shipcraft/locks/. If the change turns out to change behavior, undo every edit so the working tree is as you found it, commit nothing, and say why."
        )?;
        writeln!(
            f,
            "Never push, never run shipcraft pr or shipcraft merge, and open no PR: shipmaster does that after you."
        )?;
        writeln!(f)?;
        writeln!(
            f,
            "No frozen interface: the mechanical lane changes no behavior."
        )?;
        writeln!(f)?;
        writeln!(f, "Environment variables (names only): none")?;
        write!(f, "Do this change only, and start no other session.")
    }
}

/// Where `run_item` stopped: state done, after the merge commit, on either lane.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemRun {
    item: ItemSpec,
    branch: String,
    lock: Option<String>,
    number: u64,
    url: String,
    head: Sha,
    merge_commit: Sha,
}
impl ItemRun {
    pub fn new(
        item: ItemSpec,
        branch: &str,
        lock: Option<&str>,
        number: u64,
        url: &str,
        head: Sha,
        merge_commit: Sha,
    ) -> ItemRun {
        Self {
            item,
            branch: branch.into(),
            lock: lock.map(str::to_owned),
            number,
            url: url.into(),
            head,
            merge_commit,
        }
    }

    pub fn item(&self) -> &ItemSpec {
        &self.item
    }
    /// "item/<id>-<slug>".
    pub fn branch(&self) -> &str {
        &self.branch
    }
    /// The lock the item's first RED opened, closed, on the behavior lane; `None` on the
    /// mechanical lane. Locks of later rounds are not listed here.
    pub fn lock(&self) -> Option<&str> {
        self.lock.as_deref()
    }
    pub fn number(&self) -> u64 {
        self.number
    }
    pub fn url(&self) -> &str {
        &self.url
    }
    /// The PR head CI and review judged.
    pub fn head(&self) -> Sha {
        self.head
    }
    pub fn merge_commit(&self) -> Sha {
        self.merge_commit
    }
}

/// `orq run` without `--dry-run`, on either lane: `dry_run` once, then the behavior lane as
/// `run_pr`, or the mechanical lane's session, facts and item 009's PR stage, in the order
/// under Behavior. `timeout` applies to each session; `poll` is the sleep between two reads
/// of the merge wait. `progress` gets each line, without a newline, as it happens.
pub fn run_item(
    project: &str,
    item: &str,
    base: &str,
    timeout: Duration,
    poll: Duration,
    ports: &PrPorts<'_>,
    progress: &mut dyn FnMut(&str),
) -> Result<ItemRun, Refusal> {
    let progress = &mut |event: &RunEvent| progress(&event.to_string());
    let run = ports.green.run;
    // 1. Every check of the dry run, once.
    let plan = dry_run(project, item, run.shipcraft, run.items)?;
    item_lane(
        Begin::fresh(plan),
        base,
        timeout,
        poll,
        ports,
        &mut NoRows,
        progress,
    )
}

/// The behavior lane's result as `run_item` returns it.
fn behavior_run(done: PrRun) -> ItemRun {
    ItemRun {
        item: done.item,
        branch: done.branch,
        lock: Some(done.lock),
        number: done.number,
        url: done.url,
        head: done.head,
        merge_commit: done.merge_commit,
    }
}

/// `run_item` from the plan `dry_run` gave (its steps 2 on), telling `rows` about each session.
pub(super) fn item_lane(
    begin: Begin,
    base: &str,
    timeout: Duration,
    poll: Duration,
    ports: &PrPorts<'_>,
    rows: &mut dyn Rows,
    progress: &mut dyn FnMut(&RunEvent),
) -> Result<ItemRun, Refusal> {
    let run = ports.green.run;
    if begin.plan.item().lane() == Lane::Behavior {
        let done = behavior_lane(begin, base, timeout, poll, ports, rows, progress)?;
        return Ok(behavior_run(done));
    }

    // 2. Item 006's steps 3 to 9 (or read already, or resumed); no brief on this lane.
    let (plan, Checkout { branch, root }, resumed) = begin.checkout(base, run.vcs)?;
    let spec = plan.item();
    let id = spec.id();
    let path = spec.path().unwrap_or_default();

    // 3. The branch; a resumed item's branch exists already.
    let mut tracked = match resumed {
        Some(tracked) => tracked,
        None => {
            run.vcs_write
                .create_branch(&branch)
                .map_err(|e| switch_refusal(e, run.vcs, base, &branch))?;
            let mut tracked = Item::tracked(Lane::Mechanical, rows.caps());
            progress(&RunEvent::Line(format!(
                "shipmaster: item {id}: {}",
                spec.title()
            )));
            progress(&RunEvent::BranchCreated {
                branch: branch.to_string(),
                base: base.to_string(),
            });
            tracked.apply(Fact::Started);
            tracked
        }
    };
    let after = Stage::AfterBranch {
        base,
        branch: &branch,
    };
    progress(&RunEvent::Line(
        "shipmaster: mechanical lane: no RED and no lock; the green session makes the change"
            .to_owned(),
    ));

    // 4. The base's tip, read before the session.
    let start = ports.green.history.head().map_err(|e| after.tool(e))?;

    // 5 and 6. The one session, the green role's (choices 1 and 2).
    let green_role = plan.green();
    progress(&RunEvent::GreenStarted {
        role: green_role.to_string(),
    });
    let prompt = match rows.pack(PackKind::Mechanical, spec, path, None, progress)? {
        Some(text) => text,
        None => MechanicalPrompt::new(spec, path).to_string(),
    };
    let request = session_request(
        &*rows,
        SessionRequest::new(green_role, Phase::Green, &root, &prompt, timeout),
    );
    rows.start(Phase::Green, green_role, None)
        .map_err(|e| after.tool(e))?;
    let request = rows.noted(request, progress);
    let end = run.agents.run(&request).map_err(|e| after.tool(e))?;
    rows.session(&end);
    let how = session_how(&end, request.timeout());
    progress(&RunEvent::Line(format!("shipmaster: green ended: {how}")));

    // 7 to 11. The facts, never the session's words; its final message precedes a refusal.
    let facts = MechanicalFacts {
        ports: ports.green,
        after: &after,
        base,
        branch: &branch,
        id,
        start: &start,
        agent: &green_role.agent,
        how: &how,
        end: &end,
    };
    if let Err(refusal) = facts.check(progress) {
        if let Some(message) = end.final_message() {
            progress(&RunEvent::Line(
                "shipmaster: green final message:".to_owned(),
            ));
            for line in message.lines() {
                progress(&RunEvent::Line(shown_line(line)));
            }
        }
        return Err(refusal);
    }

    // 12. State pr.
    tracked.apply(Fact::GreenCommitted);
    progress(&RunEvent::Line(
        "shipmaster: green committed: mechanical change, no lock".to_owned(),
    ));
    rows.ok(None).map_err(|e| after.tool(e))?;

    // 13. Item 009's PR stage, with choice 4's title and body.
    let (title, body) = mechanical_text(spec, &branch);
    let stage = PrStage {
        ports,
        base,
        branch: &branch,
        id,
        poll,
        lock: None,
        after_fix: None,
        text: (&title, &body),
        after_change: false,
        expect: Default::default(),
    };
    let done = stage.run(&title, &body, &mut tracked, rows, progress)?;
    Ok(ItemRun {
        item: spec.clone(),
        branch: branch.clone(),
        lock: None,
        number: done.number,
        url: done.url,
        head: done.head,
        merge_commit: done.merge_commit,
    })
}

/// Item 010 choice 4's title and body of the mechanical lane's PR.
fn mechanical_text(spec: &ItemSpec, branch: &str) -> (String, String) {
    let id = spec.id();
    let path = spec.path().unwrap_or_default();
    let title = format!("chore: item {id}, {}", spec.title());
    let body = format!(
        "Item {id}: {}\n\nItem file: {path}\nLane: mechanical (AGENTS.md): no RED and no lock; the suite runs once, in shipcraft pr's CI.\nOpened by shipmaster run on {branch}. shipmaster never merges; the owner does (ADR-009).\n",
        spec.title()
    );
    (title, body)
}

/// The item's ports and the settings of a resumed phase (item 013).
#[derive(Clone, Copy)]
pub(super) struct Resumed<'r> {
    pub(super) ports: &'r PrPorts<'r>,
    pub(super) base: &'r str,
    pub(super) timeout: Duration,
    pub(super) poll: Duration,
}
impl Resumed<'_> {
    /// A new GREEN from HEAD, the RED commit that added `lock`, then item 009's PR stage.
    pub(super) fn green(
        &self,
        plan: Plan,
        checkout: Checkout,
        lock: &str,
        tracked: Item,
        rows: &mut dyn Rows,
        progress: &mut dyn FnMut(&RunEvent),
    ) -> Result<ItemRun, Refusal> {
        let green_brief = green_brief(self.ports.green.run)?;
        let Checkout { branch, root } = checkout;
        let red = RedDone {
            plan,
            branch,
            root,
            lock: lock.to_owned(),
            green_brief: Some(green_brief),
            tracked,
            draft: None,
            red_report: None,
        };
        let ports = self.ports;
        let done = green_after_red(red, self.base, self.timeout, ports.green, rows, progress)?;
        let done = behavior_pr(done, self.base, self.poll, ports, rows, progress)?;
        Ok(behavior_run(done))
    }

    /// Item 013 choice 9: the PR stage on the resumed branch, with the lane's title and body.
    pub(super) fn pr(
        &self,
        plan: &Plan,
        at: PrAt<'_>,
        mut tracked: Item,
        rows: &mut dyn Rows,
        progress: &mut dyn FnMut(&RunEvent),
    ) -> Result<ItemRun, Refusal> {
        let PrAt {
            branch,
            lock,
            after_fix,
            after_change,
        } = at;
        let spec = plan.item();
        let (title, body) = match spec.lane() {
            Lane::Behavior => behavior_text(spec, branch),
            Lane::Mechanical => mechanical_text(spec, branch),
        };
        let stage = PrStage {
            ports: self.ports,
            base: self.base,
            branch,
            id: spec.id(),
            poll: self.poll,
            lock: lock.as_deref(),
            after_fix,
            text: (&title, &body),
            after_change,
            expect: Default::default(),
        };
        let done = stage.resume(&title, &body, &mut tracked, rows, progress)?;
        Ok(ItemRun {
            item: spec.clone(),
            branch: branch.to_owned(),
            lock,
            number: done.number,
            url: done.url,
            head: done.head,
            merge_commit: done.merge_commit,
        })
    }
}

/// Where a resumed PR stage starts (items 013 and 015).
pub(super) struct PrAt<'p> {
    pub(super) branch: &'p str,
    /// The closed lock on the behavior lane, `None` on the mechanical lane.
    pub(super) lock: Option<String>,
    /// Item 015 choice 13: HEAD, read already, and the head the last good fix judged.
    pub(super) after_fix: Option<(Sha, Sha)>,
    /// Item 147: that fix is a change.
    pub(super) after_change: bool,
}

/// What `run_item` checks after the mechanical session ended (its steps 7 to 11).
struct MechanicalFacts<'f> {
    ports: &'f GreenPorts<'f>,
    after: &'f Stage<'f>,
    base: &'f str,
    branch: &'f str,
    id: &'f str,
    start: &'f str,
    agent: &'f str,
    how: &'f str,
    end: &'f SessionEnd,
}
impl MechanicalFacts<'_> {
    fn check(&self, progress: &mut dyn FnMut(&RunEvent)) -> Result<(), Refusal> {
        let (vcs, history, after) = (self.ports.run.vcs, self.ports.history, self.after);
        let (base, branch, agent, how) = (self.base, self.branch, self.agent, self.how);

        // 7. Still on the item's branch.
        let current = vcs.current_branch().map_err(|e| after.tool(e))?;
        if current != branch {
            return Err(after.refuse(
                &format!(
                    "the green session left {branch}: {} is checked out",
                    safe(&current)
                ),
                "shipmaster reads the mechanical change's facts only on the item's branch",
                "",
            ));
        }

        // 8. The start is still on the branch.
        let head = history.head().map_err(|e| after.tool(e))?;
        let moved = head != self.start;
        if moved && !history.contains(self.start).map_err(|e| after.tool(e))? {
            return Err(after.refuse(
                &format!(
                    "the green session rewrote {branch}: its start {} is no longer on it",
                    safe(self.start)
                ),
                "a mechanical change adds commits on the item's branch and never rewrites it",
                "",
            ));
        }

        // 9. No lock path, in the tree, then in the branch's commits.
        let dirty = vcs.changed_paths().map_err(|e| after.tool(e))?;
        let committed = vcs.changed_since(base).map_err(|e| after.tool(e))?;
        if let Some(lock) = dirty.iter().chain(&committed).find(|p| is_lock_path(p)) {
            return Err(self.lane(
                &format!(
                    "the green session changed {} on a mechanical item",
                    safe(lock)
                ),
                "a mechanical change opens no lock; a change that needs a RED is a behavior change",
            ));
        }

        // 10. Choice 5's table.
        let clean = !self.end.timed_out() && self.end.exit_code() == Some(0);
        match (moved, dirty.is_empty()) {
            (false, true) => return Err(self.nothing()),
            (true, false) => {
                return Err(after.refuse(
                    &format!("the green session left a partial change ({agent}, {how})"),
                    &format!(
                        "it committed on {branch} and left {} changed path(s) uncommitted, and shipmaster cannot tell which belong with its commits",
                        dirty.len()
                    ),
                    "",
                ));
            }
            // Row (a): the session committed.
            (true, true) => {
                if committed.is_empty() {
                    return Err(after.refuse(
                        &format!("{branch} changes nothing against {base}"),
                        "the green session's commits undo each other, so there is no change to open a PR for",
                        "",
                    ));
                }
                if !clean {
                    return Err(after.refuse(
                        &format!(
                            "the green session committed and did not end cleanly ({agent}, {how})"
                        ),
                        "shipmaster opens a PR for a mechanical change only after a session that exited 0 within its time; no lock shows that its commits hold the whole change",
                        "",
                    ));
                }
            }
            // Row (b): the session left files; orq commits them.
            (false, false) => {
                if !clean {
                    return Err(after.refuse(
                        &format!("the green session left changes and no commit ({agent}, {how})"),
                        "shipmaster commits a mechanical change only after a session that exited 0 within its time",
                        "",
                    ));
                }
                if let Some(path) = dirty
                    .iter()
                    .find(|p| p.as_str() == ".shipcraft.toml" || p.starts_with(".shipcraft/"))
                {
                    return Err(after.refuse(
                        &format!(
                            "the green session changed {}, which shipmaster never commits",
                            safe(path)
                        ),
                        "shipmaster never edits Shipcraft's config or files (ADR-003); a session that must change one commits it itself, under Shipcraft's hook",
                        "",
                    ));
                }
                let message = format!("chore: mechanical change for item {}", self.id);
                let write = self.ports.run.vcs_write;
                write.stage_all().map_err(|e| after.tool(e))?;
                write.commit(&message).map_err(|e| after.tool(e))?;
                progress(&RunEvent::Line(format!("shipmaster: commit: {message}")));
                if !vcs.changed_paths().map_err(|e| after.tool(e))?.is_empty() {
                    return Err(after.refuse(
                        "the working tree has changes after the mechanical commit",
                        "the mechanical commit must hold every change of the session",
                        "",
                    ));
                }
            }
        }

        // 11. No open lock, as Shipcraft judges it.
        let status = self
            .ports
            .run
            .shipcraft
            .status()
            .map_err(|e| after.tool(e))?;
        let open = status.open_locks();
        if !open.is_empty() {
            return Err(self.lane(
                &format!(
                    "open locks after the mechanical change: {}",
                    safe(&open.join(", "))
                ),
                "a mechanical change opens no lock, and shipcraft status lists one",
            ));
        }
        Ok(())
    }

    /// A refusal whose Next line moves the item to the behavior lane (a lock opened).
    fn lane(&self, what: &str, why: &str) -> Refusal {
        let (base, branch) = (self.base, self.branch);
        Refusal::new(
            "shipmaster",
            what,
            why,
            &format!(
                "set aside the session's files (git stash push --include-untracked), then git switch {base} && git branch -D {branch}, move the item to the behavior lane (drop its Lane: mechanical line, add a ## Frozen interface section, commit it on {base}) and run shipmaster run again"
            ),
        )
    }

    /// No commit on the branch and a clean tree: nothing to set aside.
    fn nothing(&self) -> Refusal {
        let (base, branch, agent, how) = (self.base, self.branch, self.agent, self.how);
        Refusal::new(
            "shipmaster",
            &format!("the green session changed nothing ({agent}, {how})"),
            &format!("no commit on {branch} and no change in the working tree"),
            &format!(
                "read the green session's final message above, if any; if it says the change needs a RED, git switch {base} && git branch -D {branch} and move the item to the behavior lane (drop its Lane: mechanical line, add a ## Frozen interface section, commit it on {base}); otherwise git switch {base} && git branch -D {branch} to start over, or make the change by hand on {branch}"
            ),
        )
    }
}
