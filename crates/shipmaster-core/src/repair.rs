//! Item 037: the wrong-test repair's types, prompts, ports and journal projections. The
//! repair itself runs with the PR stage's rows (`pr/journaled/resumable/repairs.rs`).
use crate::*;
use std::fmt;
use std::path::{Path, PathBuf};

/// Item 037: the file a GREEN writes at the top of its checkout to report a wrong test.
pub const WRONG_TEST_FILE: &str = "orq-wrong-test.json";

/// The most bytes a report's test keeps; a longer one is no report.
const TEST_BYTES: usize = 1_024;
/// The most bytes a report's reason keeps; a longer one is cut.
const REASON_BYTES: usize = 32_768;

/// The three lines a GREEN prompt gains with `with_wrong_test_report`.
pub(crate) const WRONG_TEST_LINES: [&str; 3] = [
    "If a locked test looks wrong, do not work around it: write the file orq-wrong-test.json at the top of the checkout, holding one JSON object {\"test\": \"<the case as the open lock lists it>\", \"reason\": \"<why the item file says it is wrong>\"}, quote no code in it, commit nothing even though the brief says Commit, and stop.",
    "If the frozen interface itself looks wrong, report it the same way, with a test that shows it.",
    "shipmaster then sets your work aside, has a new RED session repair the test with shipcraft red --redo, restores your work and starts a new GREEN session.",
];

/// A GREEN's wrong-test report, filtered as Behavior says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrongTestReport {
    test: String,
    reason: String,
    cut: bool,
}
impl WrongTestReport {
    /// `test`: every control character dropped, then trimmed; empty or over 1,024 bytes is
    /// `None`. `reason`: every control character but `\n` and `\t` dropped, then trimmed;
    /// empty is `None`, and past 32,768 bytes it is cut at a character boundary.
    pub fn new(test: &str, reason: &str) -> Option<WrongTestReport> {
        let test: String = test.chars().filter(|c| !c.is_control()).collect();
        let test = test.trim();
        if test.is_empty() || test.len() > TEST_BYTES {
            return None;
        }
        let reason: String = reason
            .chars()
            .filter(|c| *c == '\n' || *c == '\t' || !c.is_control())
            .collect();
        let reason = reason.trim();
        if reason.is_empty() {
            return None;
        }
        let kept = crate::fix::cut(reason, REASON_BYTES);
        Some(Self {
            test: test.to_owned(),
            reason: kept.to_owned(),
            cut: kept.len() < reason.len(),
        })
    }
    pub fn test(&self) -> &str {
        &self.test
    }
    pub fn reason(&self) -> &str {
        &self.reason
    }
    /// True when the reason was cut at 32,768 bytes.
    pub fn cut(&self) -> bool {
        self.cut
    }
}

impl PhasePrompt {
    /// A GREEN prompt also says how to report a wrong test; no effect on another phase.
    pub fn with_wrong_test_report(mut self) -> PhasePrompt {
        if self.phase == Phase::Green {
            self.wrong_test = true;
        }
        self
    }
}

/// The prompt of a repair RED session (item 037).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepairPrompt {
    brief: String,
    id: String,
    title: String,
    item_path: String,
    interface: Option<String>,
    lock: String,
    red_commit: Option<Sha>,
    report: WrongTestReport,
}
impl RepairPrompt {
    pub fn new(
        brief: &str,
        item: &ItemSpec,
        item_path: &str,
        lock: &str,
        red_commit: Option<Sha>,
        report: &WrongTestReport,
    ) -> RepairPrompt {
        Self {
            brief: brief.trim_end_matches(['\n', '\r']).to_owned(),
            id: item.id().to_owned(),
            title: item.title().to_owned(),
            item_path: item_path.to_owned(),
            interface: item
                .interface()
                .filter(|text| !text.is_empty())
                .map(str::to_owned),
            lock: lock.to_owned(),
            red_commit,
            report: report.clone(),
        }
    }
}
impl fmt::Display for RepairPrompt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let brief_file = ".shipcraft/briefs/red.md";
        writeln!(
            f,
            "You are the RED session, repairing a locked test that a GREEN session reported wrong. Follow the phase brief below, for the item after it."
        )?;
        writeln!(f)?;
        writeln!(f, "----- {brief_file} -----")?;
        writeln!(f, "{}", self.brief)?;
        writeln!(f, "----- end of {brief_file} -----")?;
        writeln!(f)?;
        writeln!(f, "Item {}: {}", self.id, self.title)?;
        writeln!(f, "Item file: {}", self.item_path)?;
        writeln!(f)?;
        match &self.interface {
            Some(interface) => {
                writeln!(
                    f,
                    "----- frozen interface (from the item file: the tests call it, and no phase changes it) -----"
                )?;
                writeln!(f, "{interface}")?;
                writeln!(f, "----- end of frozen interface -----")?;
            }
            None => writeln!(f, "No frozen interface in the item file.")?,
        }
        writeln!(f)?;
        writeln!(
            f,
            "----- the GREEN's report: a locked test looks wrong; repair it from the item file and this report, never from GREEN code -----"
        )?;
        writeln!(f, "Test: {}", self.report.test())?;
        writeln!(f, "{}", self.report.reason())?;
        if self.report.cut() {
            writeln!(f, "(cut at {REASON_BYTES} bytes)")?;
        }
        writeln!(f, "----- end of the GREEN's report -----")?;
        writeln!(f)?;
        for line in repair_lines(&self.lock, self.red_commit) {
            writeln!(f, "{line}")?;
        }
        writeln!(f)?;
        writeln!(f, "Environment variables (names only): none")?;
        write!(f, "Do this phase only, and start no other session.")
    }
}

/// Item 037's four repair lines for `lock` and `red_commit` (`None`: HEAD), shared by
/// `RepairPrompt` and a repair RED's pack (item 038).
pub(crate) fn repair_lines(lock: &str, red_commit: Option<Sha>) -> [String; 4] {
    let commit = match red_commit {
        Some(commit) => format!("the RED commit {}", commit.as_str()),
        None => "the RED commit at HEAD".to_owned(),
    };
    [
        format!(
            "Lock {lock} is open, and {commit} holds its tests. Repair the test the report names, from the item file. The GREEN's work is set aside: never look for it."
        ),
        "Keep every case the lock lists, under its name, and change only test files: shipcraft red --redo refuses a repair that drops or renames a case, and its commit takes no stub, product code or config.".to_owned(),
        "Never run shipcraft red, shipcraft red --replace or git stash. If you leave the repaired tests uncommitted, shipmaster runs shipcraft red --redo and commits them with the lock.".to_owned(),
        "If the repair needs a renamed or dropped case, a changed stub, or a different interface, change nothing and say so in your final message: that needs a person.".to_owned(),
    ]
}

/// Port: the wrong-test report a GREEN leaves in its checkout. Never gains a required method.
pub trait WrongTestFiles {
    /// `<root>/orq-wrong-test.json`: `Ok(None)` when it does not exist.
    fn read(&self, root: &Path) -> Result<Option<WrongTestReport>, ToolError>;
    /// Item 043: whether the first component of `path` (as git lists it, relative to
    /// `root`) is the same file as `<root>/orq-wrong-test.json`, by the file system's
    /// identity without following links, whatever its spelling. `Ok(false)` when either
    /// is missing; `Err` when orq cannot tell. Default: `Ok(false)`.
    fn is_report_file(&self, root: &Path, path: &str) -> Result<bool, ToolError> {
        let _ = (root, path);
        Ok(false)
    }
    /// Item 039: read a kept report with the same checks as `read`.
    fn read_kept(&self, path: &Path) -> Result<Option<WrongTestReport>, ToolError> {
        let _ = path;
        Ok(None)
    }
}

/// Port: the item folder that keeps a report. Never gains a required method.
pub trait WrongTestStore {
    /// Moves `<root>/orq-wrong-test.json` to
    /// `<common_dir>/orq/items/<item>/wrong-test/green-<attempt>.json`; that path.
    /// Not named keep: JournalFiles also implements PackStore::keep, and the locked
    /// journal_packs.rs (use shipmaster_core::*) would no longer compile (E0034).
    fn keep_report(
        &self,
        root: &Path,
        common_dir: &Path,
        item: &str,
        attempt: u32,
    ) -> Result<PathBuf, ToolError>;
    /// Item 038: find the report kept for this GREEN attempt, if any.
    fn kept_report(
        &self,
        common_dir: &Path,
        item: &str,
        attempt: u32,
    ) -> Result<Option<PathBuf>, ToolError> {
        let _ = (common_dir, item, attempt);
        Ok(None)
    }
}

/// Port: git's stash for the repair. Never gains a required method.
pub trait VcsStash {
    /// `git stash list`, newest first: each entry's commit id and subject.
    fn stash_entries(&self) -> Result<Vec<(Sha, String)>, ToolError>;
    /// `git stash push --include-untracked -m <message>`.
    fn stash_push(&self, message: &str) -> Result<(), ToolError>;
    /// `git stash apply <stash>`, then the drop of exactly that entry.
    fn stash_restore(&self, stash: &Sha) -> Result<(), ToolError>;
    /// Item 043: `stash_push`, after the index entry of each of `paths` (paths as git
    /// lists them, relative to the top of the checkout, matched literally) goes back to
    /// HEAD's. Default: `stash_push(message)`.
    fn stash_push_unstaging(&self, message: &str, paths: &[String]) -> Result<(), ToolError> {
        let _ = paths;
        self.stash_push(message)
    }
    /// Item 146: the index entry of a report that was moved away, in any ASCII case, goes
    /// back to HEAD's. No file changes. The default does nothing.
    fn unstage_report(&self) -> Result<(), ToolError> {
        Ok(())
    }
}

/// Port: `shipcraft red --redo`. Never gains a required method.
pub trait ShipcraftRedo {
    /// The lock path of its `RED redone at <path>: …` line; `None` for `RED unchanged`.
    fn redo(&self) -> Result<Option<String>, ToolError>;
}

/// The four ports of the repair, as `FixPorts::with_repairs` keeps them.
#[derive(Clone, Copy)]
pub(crate) struct RepairPorts<'a> {
    pub(crate) files: &'a dyn WrongTestFiles,
    pub(crate) store: &'a dyn WrongTestStore,
    pub(crate) stash: &'a dyn VcsStash,
    pub(crate) redo: &'a dyn ShipcraftRedo,
}

impl<'a> FixPorts<'a> {
    /// Item 037: a GREEN may report a wrong test, and orq runs the repair (item 038: also
    /// with `with_packs`, with a repair RED's pack). Also turns on the resume guard and, on
    /// the behavior lane, the report checks before a PR (item 038).
    /// Item 039: a restart resumes a repair before its redo commit, and opens the PR after a recorded one.
    pub fn with_repairs(
        mut self,
        files: &'a dyn WrongTestFiles,
        store: &'a dyn WrongTestStore,
        stash: &'a dyn VcsStash,
        redo: &'a dyn ShipcraftRedo,
    ) -> Self {
        self.repairs = Some(RepairPorts {
            files,
            store,
            stash,
            redo,
        });
        self
    }
}

/// A repair under way, from the journal (Behavior).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingRepair {
    green_attempt: u32,
    lock: Option<String>,
    red_commit: Option<Sha>,
    test: Option<String>,
    report: Option<String>,
    stash: Option<Sha>,
    set_aside: bool,
    repair_end: Option<AttemptResult>,
    repair_had_session: bool,
    repaired: Option<Sha>,
}
impl PendingRepair {
    /// Item 039: a repair RED start row of this item follows the `wrong_test` row: the
    /// set-aside ran and was recorded.
    pub fn set_aside(&self) -> bool {
        self.set_aside
    }
    /// Item 039: the result of the last end row of a repair RED (an attempt whose start row
    /// is a repair, after the `wrong_test` row); `None` when there is none.
    pub fn repair_end(&self) -> Option<AttemptResult> {
        self.repair_end
    }
    /// Item 039: that last repair RED end row has an exit code, a timeout or a session id;
    /// false when it has none or there is none.
    pub fn repair_had_session(&self) -> bool {
        self.repair_had_session
    }
    /// Item 039: the `red_commit` of that last repair RED end row (the commit
    /// `orq: red repaired` named); `None` when there is none.
    pub fn repaired(&self) -> Option<Sha> {
        self.repaired
    }
    pub fn green_attempt(&self) -> u32 {
        self.green_attempt
    }
    pub fn lock(&self) -> Option<&str> {
        self.lock.as_deref()
    }
    pub fn red_commit(&self) -> Option<Sha> {
        self.red_commit
    }
    pub fn test(&self) -> Option<&str> {
        self.test.as_deref()
    }
    pub fn report(&self) -> Option<&str> {
        self.report.as_deref()
    }
    pub fn stash(&self) -> Option<Sha> {
        self.stash
    }
}

/// The item's last `green` end `wrong_test`, unless a GREEN start or a RED start that is not a
/// repair came after it: the repair it opened, read in file order.
pub fn pending_repair(rows: &[JournalRow], item: &str) -> Option<PendingRepair> {
    let ours = |key: &AttemptKey, phase: Phase| key.item() == item && key.phase() == phase;
    let at = rows.iter().rposition(|row| {
        matches!(row, JournalRow::End(end)
            if ours(end.key(), Phase::Green) && end.result() == AttemptResult::WrongTest)
    })?;
    let JournalRow::End(end) = &rows[at] else {
        return None;
    };
    let later = &rows[at + 1..];
    let restarted = later.iter().any(|row| {
        matches!(row, JournalRow::Start(start)
            if ours(start.key(), Phase::Green)
                || (ours(start.key(), Phase::Red) && !start.is_repair()))
    });
    if restarted {
        return None;
    }
    let attempt = end.key().attempt();
    let start = rows[..at].iter().rev().find_map(|row| match row {
        JournalRow::Start(start)
            if ours(start.key(), Phase::Green) && start.key().attempt() == attempt =>
        {
            Some(start)
        }
        _ => None,
    });
    let red_end = || {
        rows[..at].iter().rev().find_map(|row| match row {
            JournalRow::End(end)
                if ours(end.key(), Phase::Red) && end.result() == AttemptResult::Ok =>
            {
                Some(end.red_commit())
            }
            _ => None,
        })
    };
    let red_commit = start
        .and_then(AttemptStart::red_commit)
        .or_else(|| red_end().flatten());
    let stash = later.iter().rev().find_map(|row| match row {
        JournalRow::Start(start) if ours(start.key(), Phase::Red) && start.is_repair() => {
            Some(start.stash())
        }
        _ => None,
    });
    // Item 039: the repair REDs started after the report, and the last of their end rows.
    let repairs: Vec<u32> = later
        .iter()
        .filter_map(|row| match row {
            JournalRow::Start(start) if ours(start.key(), Phase::Red) && start.is_repair() => {
                Some(start.key().attempt())
            }
            _ => None,
        })
        .collect();
    let last_end = later.iter().rev().find_map(|row| match row {
        JournalRow::End(end)
            if ours(end.key(), Phase::Red) && repairs.contains(&end.key().attempt()) =>
        {
            Some(end)
        }
        _ => None,
    });
    Some(PendingRepair {
        green_attempt: attempt,
        lock: start.and_then(AttemptStart::lock).map(str::to_owned),
        red_commit,
        test: end.wrong_test().map(str::to_owned),
        report: end.wrong_test_report().map(str::to_owned),
        stash: stash.flatten(),
        set_aside: !repairs.is_empty(),
        repair_end: last_end.map(AttemptEnd::result),
        repair_had_session: last_end.is_some_and(|end| {
            end.exit_code().is_some() || end.timed_out() || end.session_id().is_some()
        }),
        repaired: last_end.and_then(AttemptEnd::red_commit),
    })
}

/// The item's repair RED starts after its last RED start that is not a repair (all of them
/// when there is none).
pub fn repairs_since_red(rows: &[JournalRow], item: &str) -> u32 {
    let red = |row: &JournalRow| match row {
        JournalRow::Start(start)
            if start.key().item() == item && start.key().phase() == Phase::Red =>
        {
            Some(start.is_repair())
        }
        _ => None,
    };
    let from = rows
        .iter()
        .rposition(|row| red(row) == Some(false))
        .map_or(0, |at| at + 1);
    let count = rows[from..]
        .iter()
        .filter(|row| red(row) == Some(true))
        .count();
    u32::try_from(count).unwrap_or(u32::MAX)
}

/// Item 038: the refusal `orq run` writes when SIGINT, SIGTERM or SIGHUP interrupts a
/// wrong-test repair, after the set-aside line. `session`: the session the watcher stopped, as
/// `AgentCli::stop_session` returns it. `stash`: orq's entry, `None` when nothing was recorded.
/// `repaired`: the repair commit, once `orq: red repaired` was printed. `report`: the kept
/// report's path. Pure.
pub fn interrupted_repair_refusal(
    signal: &str,
    session: Option<(Phase, &str)>,
    branch: &str,
    stash: Option<Sha>,
    repaired: Option<Sha>,
    report: &str,
) -> Refusal {
    let shown = |text: &str| -> String { text.chars().filter(|c| !c.is_control()).collect() };
    let (branch, report) = (shown(branch), shown(report));
    let why = match session {
        Some((phase, agent)) => format!(
            "shipmaster got {signal} during the {} session ({}) of the wrong-test repair and stopped that session's process group",
            phase.name(),
            shown(agent)
        ),
        None => {
            format!(
                "shipmaster got {signal} during the wrong-test repair, while no agent session ran"
            )
        }
    };
    let next = match (stash, repaired) {
        (Some(s), None) => {
            let s = s.as_str();
            format!(
                "the GREEN's work is in stash {s} and its report in {report}; the repair RED's changes, if any, are in the working tree; finish the repair by hand on {branch} as AGENTS.md says (fix the test from the report, run shipcraft red --redo and commit the test with the lock), then run shipmaster run again: once a redo commit of the lock is at HEAD and the tree is clean, it restores {s} and starts a new GREEN; in any other state it refuses, and {s} keeps the GREEN's work until you git stash apply {s} yourself"
            )
        }
        (None, None) => format!(
            "shipmaster recorded no stash of the GREEN's work (if git stash list shows an entry on {branch} whose message ends \"set aside for a wrong-test repair\", that entry is it), and its report is in {report}; the repair RED's changes, if any, are in the working tree; finish the repair by hand on {branch} as AGENTS.md says (fix the test from the report, run shipcraft red --redo and commit the test with the lock), then run shipmaster run again: once a redo commit of the lock is at HEAD and the tree is clean, it starts a new GREEN; in any other state it refuses"
        ),
        (Some(s), Some(h)) => {
            let (s, h) = (s.as_str(), h.as_str());
            format!(
                "the repair commit {h} is on {branch}, and shipmaster was restoring stash {s}; the GREEN's report is in {report}; if git stash list still shows {s} and git status is clean, run shipmaster run again: it restores {s} and starts a new GREEN; otherwise the restore ran: do not stash the working tree; check git status, drop the entry once its changes are in the tree (git stash drop stash@{{<n>}} with the n git stash list shows for it), finish the GREEN by hand (its commit closes the lock) and open the PR with shipcraft pr"
            )
        }
        (None, Some(h)) => format!(
            "the repair commit {} is on {branch}, and the GREEN's report is in {report}; run shipmaster run again: it starts a new GREEN from the repair commit",
            h.as_str()
        ),
    };
    Refusal::new("shipmaster", "shipmaster run was interrupted", &why, &next)
}

/// Item 039: the distinct reporting GREENs of `item` that a repair RED followed, since its
/// last RED start that is not a repair. A restarted repair counts once (item 038 decision (d)).
pub fn repaired_reports_since_red(rows: &[JournalRow], item: &str) -> u32 {
    let ours = |key: &AttemptKey, phase: Phase| key.item() == item && key.phase() == phase;
    let from = rows
        .iter()
        .rposition(|row| {
            matches!(row, JournalRow::Start(start)
                if ours(start.key(), Phase::Red) && !start.is_repair())
        })
        .map_or(0, |at| at + 1);
    let mut reporting: Option<u32> = None;
    let mut greens: Vec<u32> = vec![];
    let mut orphans = 0usize;
    for row in &rows[from..] {
        match row {
            JournalRow::End(end)
                if ours(end.key(), Phase::Green) && end.result() == AttemptResult::WrongTest =>
            {
                reporting = Some(end.key().attempt());
            }
            JournalRow::Start(start) if ours(start.key(), Phase::Red) && start.is_repair() => {
                match reporting {
                    Some(green) if !greens.contains(&green) => greens.push(green),
                    Some(_) => {}
                    None => orphans += 1,
                }
            }
            _ => {}
        }
    }
    u32::try_from(greens.len() + orphans).unwrap_or(u32::MAX)
}

/// Item 146: a GREEN that carried `test_right` started after the item's last RED start that
/// is no repair (after the first row, when there is none).
pub fn judged_right(rows: &[JournalRow], item: &str) -> bool {
    let ours = |key: &AttemptKey, phase: Phase| key.item() == item && key.phase() == phase;
    let from = rows
        .iter()
        .rposition(|row| {
            matches!(row, JournalRow::Start(start)
                if ours(start.key(), Phase::Red) && !start.is_repair())
        })
        .map_or(0, |at| at + 1);
    rows[from..].iter().any(|row| {
        matches!(row, JournalRow::Start(start)
            if ours(start.key(), Phase::Green)
                && start.answer().is_some_and(|answer| answer.choice() == PendingChoice::TestRight))
    })
}
