//! Item 013: what a resumed `orq run` decides from the journal and the branch's facts.
//! Pure: reads nothing and writes nothing; the ports are `run_resumable`'s.
use crate::*;
use std::collections::HashSet;
use std::path::Path;

/// A session an earlier orq run started whose process group still has a process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveSession {
    pgid: u32,
    path: String,
}
impl LiveSession {
    pub fn new(pgid: u32, path: &str) -> LiveSession {
        Self {
            pgid,
            path: path.into(),
        }
    }
    pub fn pgid(&self) -> u32 {
        self.pgid
    }
    pub fn path(&self) -> &str {
        &self.path
    }
}

/// Port: whether an agent session that an earlier orq run started may still run.
/// Never gains a required method.
pub trait SessionProbe {
    /// `Ok(Some(..))` when the session file of `git_dir` names a process group that still has
    /// a process; `Ok(None)` when the file is missing or empty, or the group is gone; `Err`
    /// when the file cannot be read or is not a line orq wrote. Never sends a signal.
    fn running(&self, git_dir: &Path) -> Result<Option<LiveSession>, ToolError>;
}

/// Every start row of `item` whose key no end row of `rows` has, in the order of `rows`.
pub fn open_attempts(rows: &[JournalRow], item: &str) -> Vec<AttemptStart> {
    let ended: HashSet<&AttemptKey> = rows
        .iter()
        .filter_map(|row| match row {
            JournalRow::End(end) => Some(end.key()),
            _ => None,
        })
        .collect();
    let mut listed: HashSet<&AttemptKey> = HashSet::new();
    let mut open = vec![];
    for row in rows {
        if let JournalRow::Start(start) = row {
            let key = start.key();
            if key.item() == item && !ended.contains(key) && listed.insert(key) {
                open.push(start.clone());
            }
        }
    }
    open
}

/// Whether the highest attempt of `item` in `phase` (start or end rows) has an end row `Ok`.
pub fn last_attempt_ok(rows: &[JournalRow], item: &str, phase: Phase) -> bool {
    let ours = || {
        rows.iter()
            .filter(move |row| row.key().item() == item && row.key().phase() == phase)
    };
    let Some(highest) = ours().map(|row| row.key().attempt()).max() else {
        return false;
    };
    ours().any(|row| match row {
        JournalRow::End(end) => end.key().attempt() == highest && end.result() == AttemptResult::Ok,
        _ => false,
    })
}

/// The facts of the item's checked-out branch that `resume_at` reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BranchFacts {
    lane: Lane,
    dirty: Vec<String>,
    committed: Vec<String>,
    open_locks: Vec<String>,
    in_head: Vec<String>,
    head_changed: Vec<String>,
    judged: bool,
}
impl BranchFacts {
    pub fn new(lane: Lane) -> BranchFacts {
        Self {
            lane,
            dirty: vec![],
            committed: vec![],
            open_locks: vec![],
            in_head: vec![],
            head_changed: vec![],
            judged: false,
        }
    }
    pub fn with_dirty(mut self, paths: &[&str]) -> BranchFacts {
        self.dirty = paths.iter().map(|s| (*s).into()).collect();
        self
    }
    pub fn with_committed(mut self, paths: &[&str]) -> BranchFacts {
        self.committed = paths.iter().map(|s| (*s).into()).collect();
        self
    }
    pub fn with_open_locks(mut self, locks: &[&str]) -> BranchFacts {
        self.open_locks = locks.iter().map(|s| (*s).into()).collect();
        self
    }
    pub fn with_in_head(mut self, locks: &[&str]) -> BranchFacts {
        self.in_head = locks.iter().map(|s| (*s).into()).collect();
        self
    }
    pub fn with_head_changed(mut self, paths: &[&str]) -> BranchFacts {
        self.head_changed = paths.iter().map(|s| (*s).into()).collect();
        self
    }
    pub fn with_judged(mut self, judged: bool) -> BranchFacts {
        self.judged = judged;
        self
    }
}
/// Where a resumed item goes on.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ResumeAt {
    Red,
    Green { lock: String },
    Session,
    Pr { lock: Option<String> },
}
/// Choice 4's table. Pure: reads nothing.
pub fn resume_at(
    id: &str,
    base: &str,
    branch: &str,
    facts: &BranchFacts,
) -> Result<ResumeAt, Refusal> {
    let refuse = Refuse { id, base, branch };
    let (dirty, committed, open) = (&facts.dirty, &facts.committed, &facts.open_locks);
    let has = |list: &[String], path: &str| list.iter().any(|p| p == path);
    match facts.lane {
        Lane::Behavior => {
            // (a) An open lock shipcraft red wrote and the RED commit did not take.
            if let Some(lock) = open
                .iter()
                .find(|lock| has(dirty, lock) && !has(committed, lock))
            {
                return Err(refuse.uncommitted(lock));
            }
            // (b) A dirty tree.
            if let Some(first) = dirty.first() {
                return Err(refuse.dirty(dirty.len(), first));
            }
            let branch_locks = branch_locks(facts);
            match &open[..] {
                [] => match branch_locks.first() {
                    // (c) No lock at all.
                    None if committed.is_empty() => Ok(ResumeAt::Red),
                    None => Err(refuse.no_lock()),
                    // (d) The lock closed at HEAD, or (d2) commits after it closed.
                    Some(_) => match after_close_lock(facts) {
                        Some(first) => Err(refuse.after_close(&first)),
                        None => Ok(ResumeAt::Pr {
                            lock: facts
                                .head_changed
                                .iter()
                                .find(|p| branch_locks.contains(p))
                                .cloned(),
                        }),
                    },
                },
                // (e) The RED commit at HEAD, or (f) commits after it.
                [lock] if has(committed, lock) => {
                    if has(&facts.head_changed, lock) {
                        Ok(ResumeAt::Green { lock: lock.clone() })
                    } else {
                        Err(refuse.after_red(lock))
                    }
                }
                // (g) Anything else.
                _ => Err(refuse.other(open)),
            }
        }
        Lane::Mechanical => {
            if let Some(first) = dirty.first() {
                return Err(refuse.dirty(dirty.len(), first));
            }
            let mut locks: Vec<&str> = open.iter().map(String::as_str).collect();
            for path in committed.iter().filter(|p| is_lock_path(p)) {
                if !locks.contains(&path.as_str()) {
                    locks.push(path);
                }
            }
            if !locks.is_empty() {
                return Err(refuse.mechanical_locks(&locks));
            }
            if committed.is_empty() {
                Ok(ResumeAt::Session)
            } else if facts.judged {
                Ok(ResumeAt::Pr { lock: None })
            } else {
                Err(refuse.unjudged())
            }
        }
    }
}

/// The branch's locks: lock paths among its changes that are in HEAD's tree.
fn branch_locks(facts: &BranchFacts) -> Vec<&String> {
    facts
        .committed
        .iter()
        .filter(|p| is_lock_path(p) && facts.in_head.iter().any(|q| q == *p))
        .collect()
}

/// Rule (d2), written once (item 034 choice 4): the lock its refusal names exactly when
/// `resume_at` refuses `facts` with commits after the lock closed; `None` otherwise.
pub(crate) fn after_close_lock(facts: &BranchFacts) -> Option<String> {
    // Not behavior, rule (a) or (b), or an open lock: another rule decides.
    if facts.lane != Lane::Behavior || !facts.dirty.is_empty() || !facts.open_locks.is_empty() {
        return None;
    }
    let locks = branch_locks(facts);
    let first = locks.first()?;
    // Rule (d): HEAD's commit changed one of them.
    if facts.head_changed.iter().any(|p| locks.contains(&p)) {
        return None;
    }
    Some((*first).clone())
}

/// Text from git or Shipcraft, safe to write in a line: every control character but tab dropped.
pub(crate) fn clean(text: &str) -> String {
    text.chars()
        .filter(|c| *c == '\t' || !c.is_control())
        .collect()
}

/// A refusal by `orq`.
fn orq(what: &str, why: &str, next: &str) -> Refusal {
    Refusal::new("shipmaster", what, why, next)
}

/// `resume_at`'s refusals, exactly as item 013 words them.
struct Refuse<'r> {
    id: &'r str,
    base: &'r str,
    branch: &'r str,
}
impl Refuse<'_> {
    /// The Next line's way to start over.
    fn start_over(&self) -> String {
        let (base, branch) = (self.base, self.branch);
        format!(
            "start over with git switch {base} && git branch -D {branch} (this drops every commit on it)"
        )
    }
    fn uncommitted(&self, lock: &str) -> Refusal {
        let (id, branch, lock) = (self.id, self.branch, clean(lock));
        orq(
            &format!("lock {lock} is open but not committed on {branch}"),
            "shipcraft red wrote it and the RED commit did not happen; shipmaster never starts a GREEN on a lock that is not committed",
            &format!(
                "check the tests and the lock with git status; commit them together as the RED (git add --all && git commit -m 'test: RED for item {id}'; Shipcraft's hook checks it) and run shipmaster run again; or set them aside with git stash push --include-untracked (do not pop that stash on {branch} after the new RED), also when the hook refuses the lock as edited outside shipcraft, and run shipmaster run again for a new RED"
            ),
        )
    }
    fn dirty(&self, count: usize, first: &str) -> Refusal {
        let (branch, first) = (self.branch, clean(first));
        orq(
            &format!("the working tree on {branch} has changes"),
            &format!(
                "shipmaster resumes an item only from committed facts, and these changes may be an interrupted session's work ({count} changed path(s), the first {first}); shipmaster never sets work aside or deletes it"
            ),
            &format!(
                "look at git status on {branch}; set the changes aside with git stash push --include-untracked (git stash list keeps them), then run shipmaster run again"
            ),
        )
    }
    fn no_lock(&self) -> Refusal {
        let branch = self.branch;
        orq(
            &format!("{branch} has commits and no lock"),
            &format!(
                "a RED commit holds the tests and the open lock shipcraft red wrote, and the commits on {branch} hold no lock"
            ),
            &format!(
                "finish the RED by hand on {branch} (shipcraft red, then commit the lock with the tests) and run shipmaster run again; or {}",
                self.start_over()
            ),
        )
    }
    fn after_red(&self, lock: &str) -> Refusal {
        let (branch, lock) = (self.branch, clean(lock));
        orq(
            &format!("{branch} has commits after the RED commit, and lock {lock} is still open"),
            &format!(
                "commits follow the commit that added lock {lock} while it is open (a GREEN that committed part of its work, a GREEN commit whose lock close was interrupted, or a RED committed in more than one commit); a new GREEN starts only from the RED commit, and shipmaster never rewrites a branch"
            ),
            &format!(
                "if no shipcraft check from an earlier shipmaster run is still running and the locked tests pass at HEAD, run shipcraft check on {branch} and, when it prints that lock {lock} closes in this commit, commit it with git commit -m 'chore(shipcraft): close lock {}' (Shipcraft's hook runs the locked tests again), then run shipmaster run again for the PR; otherwise finish the GREEN by hand on {branch} (the commit where the locked tests pass closes the lock) and run shipmaster run again; or {}",
                lock_id(&lock),
                self.start_over()
            ),
        )
    }
    fn after_close(&self, lock: &str) -> Refusal {
        let (base, branch, lock) = (self.base, self.branch, clean(lock));
        orq(
            &format!("{branch} has commits after lock {lock} closed"),
            "Shipcraft's hook judges no commit made after a lock closes, and shipmaster opens a PR only at the commit that closed the lock",
            &format!(
                "check git log {base}..{branch}; move the later commits to a new RED and GREEN as AGENTS.md says, or drop them, then run shipmaster run again"
            ),
        )
    }
    fn other(&self, open: &[String]) -> Refusal {
        let branch = self.branch;
        orq(
            &format!("open locks on {branch}: {}", clean(&open.join(", "))),
            "shipmaster resumes an item only with no open lock, or with one open lock that its RED committed on its branch",
            &format!(
                "finish the open locks by hand on {branch} as AGENTS.md says, then run shipmaster run again"
            ),
        )
    }
    fn mechanical_locks(&self, locks: &[&str]) -> Refusal {
        let (id, base, branch) = (self.id, self.base, self.branch);
        orq(
            &format!(
                "locks on {branch}, the branch of mechanical item {id}: {}",
                clean(&locks.join(", "))
            ),
            "a mechanical change opens no lock; a change that needs a RED is a behavior change",
            &format!(
                "finish or drop the locks by hand on {branch} as AGENTS.md says, then run shipmaster run again; or {}, move the item to the behavior lane (drop its Lane: mechanical line, add a ## Frozen interface section, commit it on {base}) and run shipmaster run again",
                self.start_over()
            ),
        )
    }
    fn unjudged(&self) -> Refusal {
        let (id, base, branch) = (self.id, self.base, self.branch);
        orq(
            &format!("{branch} has commits that shipmaster did not judge"),
            &format!(
                "the mechanical session of item {id} committed, and shipmaster stopped before it judged the session (the attempt journal has no ok end row for its last green attempt); shipmaster opens a PR for a mechanical change only after a session that ended cleanly"
            ),
            &format!(
                "check the commits with git log {base}..{branch}; if they hold the whole change, run shipcraft pr on {branch} and merge the PR yourself; otherwise git switch {base} && git branch -D {branch} to start over"
            ),
        )
    }
}
