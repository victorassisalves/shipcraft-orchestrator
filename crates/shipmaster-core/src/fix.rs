//! Item 015: the fix session's types, ports and prompt. `run_with_fixes` itself lives with
//! the PR stage it extends (`pr/journaled/resumable/fixes.rs`).
use crate::*;
use std::fmt;
use std::path::Path;

/// Why a fix round started.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FixReason {
    Ci,
    Review,
    Change,
}
impl FixReason {
    /// "ci", "review" or "change".
    pub fn name(self) -> &'static str {
        match self {
            Self::Ci => "ci",
            Self::Review => "review",
            Self::Change => "change",
        }
    }
    /// The inverse of `name`; any other text is `None`.
    pub fn parse(name: &str) -> Option<FixReason> {
        [FixReason::Ci, FixReason::Review, FixReason::Change]
            .into_iter()
            .find(|reason| reason.name() == name)
    }
}

/// Shipcraft's record of a CI run that did not pass at the judged head.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CiRecord {
    code: String,
    reason: String,
    failed: Vec<String>,
    log: String,
}
impl CiRecord {
    /// `code` and `reason` as the record holds them (empty when missing); `log`: the path of
    /// Shipcraft's CI log, as shown.
    pub fn new(code: &str, reason: &str, failed: &[&str], log: &str) -> CiRecord {
        Self {
            code: code.into(),
            reason: reason.into(),
            failed: failed.iter().map(|s| (*s).into()).collect(),
            log: log.into(),
        }
    }
    pub fn code(&self) -> &str {
        &self.code
    }
    pub fn reason(&self) -> &str {
        &self.reason
    }
    /// The failing case names, in the record's order.
    pub fn failed(&self) -> &[String] {
        &self.failed
    }
    pub fn log(&self) -> &str {
        &self.log
    }
    /// A red suite with at least one failing case: the only record that opens a CI round
    /// (item 015 choice 4).
    pub(crate) fn red_suite(&self) -> bool {
        self.code == "suite-red" && !self.failed.is_empty()
    }
}

/// Port: what a fix round reads of Shipcraft. Never gains a required method.
pub trait ShipcraftFix {
    /// The last CI row of `<common_dir>/shipcraft/runs.jsonl` on `branch`, when it is a run at
    /// `head` that did not pass and `<git_dir>/shipcraft/output/ci.log` exists and is not newer
    /// than the row's `at` + 2 s; else `Ok(None)`.
    fn ci_record(
        &self,
        git_dir: &Path,
        common_dir: &Path,
        branch: &str,
        head: &Sha,
    ) -> Result<Option<CiRecord>, ToolError>;
    /// The paths of `paths`, in their order, that `.shipcraft.toml`'s `test_globs` match or
    /// that equal a token of its `test_command` or `check`. `&[]` checks the config only.
    fn protected(&self, paths: &[String]) -> Result<Vec<String>, ToolError>;
}

/// Port: the review comment a fix round reads. Never gains a required method. Never writes.
pub trait ReviewNotes {
    /// The newest comment on PR `number` that this account posted and that Shipcraft's
    /// review wrote with `CHANGES REQUESTED at <head>`; `Ok(None)` when there is none.
    fn blocking_review(&self, number: u64, head: &Sha) -> Result<Option<String>, ToolError>;
}

/// How the base branch's `.shipcraft.toml` runs CI (item 118).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CiMode {
    /// `shipcraft/ci` alone is the CI fact: `ci = "local"`, or `ci = "github"` without
    /// `suite_checks` (items 009 and 015).
    Status,
    /// `ci = "github"` with `suite_checks`: `shipcraft/ci` is GitHub's commit re-check, and
    /// each named check runs the suite.
    Recheck(Vec<String>),
}

/// Port: the CI mode Shipcraft judges a PR by. Never gains a required method.
pub trait CiConfig {
    /// Read `[execution] ci` and `suite_checks` at `origin/<base>`, falling back to the
    /// working tree as Shipcraft does. Missing file or key defaults to `Status`.
    fn ci_mode(&self, base: &str) -> Result<CiMode, ToolError>;
}

/// One check run of a commit, as GitHub reports it (item 118).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckRun {
    name: String,
    state: StatusState,
    run: Option<u64>,
    url: String,
}
impl CheckRun {
    /// Completed successful runs are `Success`, other completed runs `Failure`, and
    /// unfinished runs `Pending`. `run` names the Actions run it belongs to.
    pub fn new(name: &str, state: StatusState, run: Option<u64>, url: &str) -> CheckRun {
        Self {
            name: name.into(),
            state,
            run,
            url: url.into(),
        }
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn state(&self) -> StatusState {
        self.state
    }
    pub fn run(&self) -> Option<u64> {
        self.run
    }
    pub fn url(&self) -> &str {
        &self.url
    }
}

/// Port: GitHub's checks and failed Actions log. Never gains a required method or writes
/// to GitHub.
pub trait GithubChecks {
    /// The latest check runs named `name` at `commit`, in GitHub's order.
    fn check_runs(&self, commit: &Sha, name: &str) -> Result<Vec<CheckRun>, ToolError>;
    /// Keep `gh run view <run> --log-failed` at `root/leaf`, dropping controls except
    /// newline and tab, keeping at most the last `GITHUB_LOG_BYTES` from a line start.
    /// Refuse symlink folders under `root`; open `<leaf>.tmp` without following a link
    /// and rename it over `leaf`. An error leaves the log unchanged and no tmp we made.
    fn failed_log(&self, run: u64, root: &Path, leaf: &str) -> Result<(), ToolError>;
}

/// How many bytes of a failed Actions run's log orq keeps (item 118).
pub const GITHUB_LOG_BYTES: usize = 8 * 1024 * 1024;

/// Port: what changed since a commit. Never gains a required method.
pub trait VcsRange {
    /// Every path that differs between `from` and HEAD, both sides of a rename; sorted.
    fn changed_from(&self, from: &Sha) -> Result<Vec<String>, ToolError>;
}

/// The evidence a fix session gets, by reason.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Evidence {
    Ci(CiRecord),
    Review {
        url: String,
        comment: String,
    },
    /// Item 118: the failed suite checks and each Actions run's kept log, as shown.
    Github {
        checks: Vec<CheckRun>,
        logs: Vec<(u64, String)>,
    },
    /// Item 147: a change a person asked for on this PR.
    Change {
        number: u64,
    },
}

/// What a fix session is given: the judged head, the status and the evidence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixEvidence {
    head: Sha,
    status: CommitStatus,
    evidence: Evidence,
}
impl FixEvidence {
    /// A change a person asked for on PR `number`, which passed CI and the review at `head`.
    pub fn change(head: Sha, number: u64) -> FixEvidence {
        Self {
            head,
            status: CommitStatus::new("shipcraft/review", StatusState::Success, ""),
            evidence: Evidence::Change { number },
        }
    }

    pub fn ci(head: Sha, status: &CommitStatus, record: &CiRecord) -> FixEvidence {
        Self {
            head,
            status: status.clone(),
            evidence: Evidence::Ci(record.clone()),
        }
    }
    /// Item 118: failed suite checks and each Actions run's kept log path.
    pub fn github(
        head: Sha,
        status: &CommitStatus,
        checks: &[CheckRun],
        logs: &[(u64, &str)],
    ) -> FixEvidence {
        Self {
            head,
            status: status.clone(),
            evidence: Evidence::Github {
                checks: checks.to_vec(),
                logs: logs
                    .iter()
                    .map(|(run, path)| (*run, (*path).into()))
                    .collect(),
            },
        }
    }
    /// `comment`: the review comment as `ReviewNotes` returned it.
    pub fn review(head: Sha, status: &CommitStatus, url: &str, comment: &str) -> FixEvidence {
        Self {
            head,
            status: status.clone(),
            evidence: Evidence::Review {
                url: url.into(),
                comment: comment.into(),
            },
        }
    }
    pub fn reason(&self) -> FixReason {
        match self.evidence {
            Evidence::Ci(_) | Evidence::Github { .. } => FixReason::Ci,
            Evidence::Review { .. } => FixReason::Review,
            Evidence::Change { .. } => FixReason::Change,
        }
    }
    pub fn head(&self) -> Sha {
        self.head
    }
}

/// How many case names the CI evidence lists, and how many bytes each keeps.
const CASES_SHOWN: usize = 20;
const CASE_BYTES: usize = 200;
/// How many bytes of the review comment the prompt keeps.
pub(crate) const COMMENT_BYTES: usize = 32_768;

/// `text` cut at the last character boundary at or before `max` bytes.
pub(crate) fn cut(text: &str, max: usize) -> &str {
    if text.len() <= max {
        return text;
    }
    let mut end = max;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

/// Every control character dropped, tab included.
fn no_controls(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect()
}

/// Every control character but tab dropped (item 009 choice 17).
fn shown(text: &str) -> String {
    text.chars()
        .filter(|c| *c == '\t' || !c.is_control())
        .collect()
}

/// The failing cases as the CI evidence lists them (item 015, the CI evidence block).
fn cases(failed: &[String]) -> String {
    if failed.is_empty() {
        return "none named".to_owned();
    }
    let shown: Vec<String> = failed
        .iter()
        .take(CASES_SHOWN)
        .map(|case| cut(&no_controls(case), CASE_BYTES).to_owned())
        .collect();
    let mut text = shown.join(", ");
    if failed.len() > CASES_SHOWN {
        text.push_str(&format!(", and {} more", failed.len() - CASES_SHOWN));
    }
    text
}

/// Item 015's six rule lines of a fix session, shared by `FixPrompt` and the fix pack.
pub(crate) const FIX_RULES: [&str; 6] = [
    "A fix changes product code, dependencies or config only. Never change, add or delete a file matched by the test globs of .shipcraft.toml, a file its test_command or check names, .shipcraft.toml itself or anything under .shipcraft/: shipmaster checks your commits and stops if one does.",
    "A fix makes the existing tests pass or changes code no test or rule requires to behave differently; a fix that changes behavior (AGENTS.md: a behavior change takes the cycle) needs a new RED: change nothing, commit nothing, and say why.",
    "If the fix needs a new or changed test, or a test looks wrong, change nothing, commit nothing, and say why: a person then starts a new RED, as AGENTS.md says.",
    "Stay on the checked-out branch: never switch, amend, rebase or reset it.",
    "Commit the fix on the checked-out branch once the tests it affects pass. If you cannot commit (for example in a sandbox that denies writes under .git), leave the change in the working tree and exit; shipmaster commits it.",
    "Never push, never run shipcraft red, shipcraft pr or shipcraft merge, and open no PR: shipmaster runs shipcraft pr after you.",
];

/// Item 147: the second rule of a change round on the behavior lane.
const CHANGE_RULE: &str = "Change behavior only to bring the code to what the item file asks, as the note asks for it. In this round that needs no new RED, whatever AGENTS.md or the brief says, and a missing test is no reason to stop: when no test covers a behavior you add, write the line `No test covers: <the behavior>` in the commit message. Never edit the item file: shipmaster checks that too, and stops if you do. If the note asks for behavior the item file does not ask for, change nothing, commit nothing, and say why: that needs a new item.";

/// The six rules of a fix session for `reason` on `lane` (item 147: a change on the behavior
/// lane has its own second rule).
pub(crate) fn fix_rules(reason: FixReason, lane: Lane) -> [&'static str; 6] {
    let mut rules = FIX_RULES;
    if reason == FixReason::Change && lane == Lane::Behavior {
        rules[1] = CHANGE_RULE;
    }
    rules
}

/// The round's line, without the prompt's first sentence: shared by `FixPrompt` and the pack.
pub(crate) fn fix_line(evidence: &FixEvidence, round: u8, cap: u8) -> String {
    let reason = evidence.reason();
    let head = evidence.head.as_str();
    match reason {
        FixReason::Change => format!(
            "Make the change a person asks for on the checked-out branch, at {head}: change round {round}."
        ),
        _ => format!(
            "Fix what {} reported at {head} on the checked-out branch: {} round {round} of {cap}.",
            shown_reason(reason),
            reason.name()
        ),
    }
}

/// How a fix session names what reported: "CI" or "the review".
pub(crate) fn shown_reason(reason: FixReason) -> &'static str {
    match reason {
        FixReason::Ci => "CI",
        _ => "the review",
    }
}

/// The evidence lines of a fix session, each ended by a newline: shared by `FixPrompt` and
/// the fix pack (item 018 choice 3).
pub(crate) fn write_evidence(f: &mut dyn fmt::Write, evidence: &FixEvidence) -> fmt::Result {
    let head = evidence.head.as_str();
    let status = &evidence.status;
    let state = match status.state() {
        StatusState::Error => "error",
        StatusState::Success => "success",
        StatusState::Pending => "pending",
        _ => "failure",
    };
    let description = no_controls(status.description());
    match &evidence.evidence {
        Evidence::Ci(record) => {
            writeln!(f, "shipcraft/ci is {state} at {head}: {description}")?;
            writeln!(
                f,
                "Failing cases in Shipcraft's run record: {}",
                cases(record.failed())
            )?;
            writeln!(
                f,
                "Shipcraft's CI log: {} (read it there; shipmaster does not copy it)",
                record.log()
            )?;
        }
        Evidence::Github { checks, logs } => {
            for check in checks {
                writeln!(
                    f,
                    "GitHub check {} failed at {head}: {}",
                    no_controls(check.name()),
                    no_controls(check.url())
                )?;
            }
            for (run, path) in logs {
                writeln!(
                    f,
                    "GitHub's CI log of Actions run {run}: {path} (its failed steps, as gh run view {run} --log-failed prints them; read it there; shipmaster does not copy it)"
                )?;
            }
        }
        Evidence::Change { number } => writeln!(
            f,
            "PR #{number} passed CI and the review at {head} and waits for the merge. A note from the person who runs this item is at the end of this prompt; make the change it asks for. If it asks for nothing that is still to do, change nothing, commit nothing, and say so."
        )?,
        Evidence::Review { url, comment } => {
            let comment: String = comment
                .chars()
                .filter(|c| *c == '\n' || *c == '\t' || !c.is_control())
                .collect();
            let comment = comment.trim_end_matches('\n');
            let kept = cut(comment, COMMENT_BYTES);
            writeln!(f, "shipcraft/review is {state} at {head}: {description}")?;
            writeln!(f, "----- the review on {url} -----")?;
            writeln!(f, "{kept}")?;
            if kept.len() < comment.len() {
                writeln!(
                    f,
                    "(cut at {COMMENT_BYTES} bytes; the whole review is on {url})"
                )?;
            }
            writeln!(f, "----- end of the review -----")?;
            writeln!(
                f,
                "Fix its Blocking findings only; its notes are not part of this round (AGENTS.md)."
            )?;
        }
    }
    Ok(())
}

/// The prompt of a fix session, exactly the lines under Behavior. Pure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixPrompt {
    item: ItemSpec,
    item_path: String,
    evidence: FixEvidence,
    round: u8,
    cap: u8,
    brief: Option<String>,
}
impl FixPrompt {
    /// `item_path`: the item file, as the caller shows it. `round` of `cap`. No brief. The
    /// interface block comes from `item`.
    pub fn new(
        item: &ItemSpec,
        item_path: &str,
        evidence: &FixEvidence,
        round: u8,
        cap: u8,
    ) -> FixPrompt {
        Self {
            item: item.clone(),
            item_path: item_path.into(),
            evidence: evidence.clone(),
            round,
            cap,
            brief: None,
        }
    }
    /// The text of `.shipcraft/briefs/green.md`, embedded on the behavior lane.
    pub fn with_brief(mut self, brief: &str) -> FixPrompt {
        self.brief = Some(brief.trim_end_matches(['\n', '\r']).to_owned());
        self
    }
}
impl fmt::Display for FixPrompt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let reason = self.evidence.reason();
        let head = self.evidence.head.as_str();
        writeln!(
            f,
            "You are the FIX session, with the GREEN role. {}",
            fix_line(&self.evidence, self.round, self.cap)
        )?;
        writeln!(f)?;
        match &self.brief {
            Some(brief) => {
                writeln!(f, "----- .shipcraft/briefs/green.md -----")?;
                writeln!(f, "{brief}")?;
                writeln!(f, "----- end of .shipcraft/briefs/green.md -----")?;
                writeln!(
                    f,
                    "This is a fix after the lock closed: start from {head} on the checked-out branch, not from the RED commit; the tests the lock listed are protected as the lines below say."
                )?;
            }
            None => writeln!(
                f,
                "No brief: the item is on AGENTS.md's mechanical lane, with no RED and no lock."
            )?,
        }
        writeln!(f)?;
        writeln!(f, "Item {}: {}", self.item.id(), self.item.title())?;
        writeln!(f, "Item file: {}", self.item_path)?;
        writeln!(f)?;
        let interface = self.item.interface().filter(|text| !text.is_empty());
        match (self.item.lane(), interface) {
            (Lane::Mechanical, _) => writeln!(
                f,
                "No frozen interface: the mechanical lane changes no behavior."
            )?,
            (Lane::Behavior, Some(interface)) => {
                writeln!(
                    f,
                    "----- frozen interface (from the item file: the tests call it, and no phase changes it) -----"
                )?;
                writeln!(f, "{interface}")?;
                writeln!(f, "----- end of frozen interface -----")?;
            }
            (Lane::Behavior, None) => writeln!(f, "No frozen interface in the item file.")?,
        }
        writeln!(f)?;
        write_evidence(f, &self.evidence)?;
        writeln!(f)?;
        for line in fix_rules(reason, self.item.lane()) {
            writeln!(f, "{line}")?;
        }
        writeln!(f)?;
        writeln!(f, "Environment variables (names only): none")?;
        write!(f, "Do this fix only, and start no other session.")
    }
}

/// The ports `run_with_fixes` uses: `run_resumable`'s and the three above. Never gains a
/// required argument.
pub struct FixPorts<'a> {
    pub(crate) caps: crate::Caps,
    pub(crate) merge_wait: Option<u32>,
    pub(crate) notifier: Option<&'a dyn crate::Notifier>,
    pub(crate) packs: Option<(&'a dyn crate::PackFiles, &'a dyn crate::PackStore)>,
    pub(crate) resume: &'a ResumePorts<'a>,
    pub(crate) shipcraft: &'a dyn ShipcraftFix,
    pub(crate) notes: &'a dyn ReviewNotes,
    pub(crate) range: &'a dyn VcsRange,
    /// Item 037: the wrong-test repair's ports; `None` keeps every call, line and row.
    pub(crate) repairs: Option<crate::RepairPorts<'a>>,
    /// Item 050: the draft's rows and the store of its readings; `None` writes no draft row.
    pub(crate) draft_rows: Option<&'a dyn crate::ReadingsStore>,
    /// Item 118: the base's CI mode and GitHub's checks; `None` reads `shipcraft/ci` alone.
    pub(crate) github: Option<(&'a dyn CiConfig, &'a dyn GithubChecks)>,
    /// Item 136: an Actions run's jobs; `None` reads no run.
    pub(crate) actions: Option<&'a dyn crate::ActionsRuns>,
    /// Item 137: the rerun of a lost run's failed jobs; `None` reruns nothing.
    pub(crate) rerun: Option<&'a dyn crate::ActionsRerun>,
    /// Item 145: the answers of the queue file and the project's name in it; `None` reads none.
    pub(crate) answers: Option<(&'a dyn crate::PendingAnswerStore, &'a str)>,
}
impl<'a> FixPorts<'a> {
    /// Item 137: when every failed check is a job GitHub gave no runner, the failed jobs of
    /// its run are rerun through `rerun`, at most twice for one run. Without it, none is.
    pub fn with_actions_rerun(mut self, rerun: &'a dyn crate::ActionsRerun) -> FixPorts<'a> {
        self.rerun = Some(rerun);
        self
    }

    /// Item 136: a failed suite check's Actions run is read through `runs`, to tell a job
    /// GitHub gave no runner from a failure of the code. Without it, no run is read.
    pub fn with_actions_runs(mut self, runs: &'a dyn crate::ActionsRuns) -> FixPorts<'a> {
        self.actions = Some(runs);
        self
    }
    /// Item 050: the draft's rows in the journal, and its readings kept by `store`.
    /// Without it, nothing changes.
    pub fn with_draft_rows(mut self, store: &'a dyn crate::ReadingsStore) -> FixPorts<'a> {
        self.draft_rows = Some(store);
        self
    }
    pub fn with_caps(mut self, caps: crate::Caps) -> Self {
        self.caps = caps;
        self
    }
    pub fn with_merge_wait(mut self, minutes: u32) -> Self {
        self.merge_wait = Some(minutes);
        self
    }
    pub fn with_notifier(mut self, notifier: &'a dyn crate::Notifier) -> Self {
        self.notifier = Some(notifier);
        self
    }

    /// Every session of `run_with_fixes` gets a pack read through `files` and kept by
    /// `store` (item 018). Without it, nothing changes.
    pub fn with_packs(
        mut self,
        files: &'a dyn crate::PackFiles,
        store: &'a dyn crate::PackStore,
    ) -> Self {
        self.packs = Some((files, store));
        self
    }
    pub fn new(
        resume: &'a ResumePorts<'a>,
        shipcraft: &'a dyn ShipcraftFix,
        notes: &'a dyn ReviewNotes,
        range: &'a dyn VcsRange,
    ) -> FixPorts<'a> {
        Self {
            caps: crate::DEFAULT_CAPS,
            merge_wait: None,
            notifier: None,
            packs: None,
            resume,
            shipcraft,
            notes,
            range,
            repairs: None,
            draft_rows: None,
            github: None,
            actions: None,
            rerun: None,
            answers: None,
        }
    }
    /// Item 118: each judgement reads the base's CI mode through `config`; in recheck mode,
    /// the named checks and a failed run's log through `checks`. Without it, nothing changes.
    pub fn with_github_ci(
        mut self,
        config: &'a dyn CiConfig,
        checks: &'a dyn GithubChecks,
    ) -> FixPorts<'a> {
        self.github = Some((config, checks));
        self
    }
}

/// The refusal `orq run` writes when a signal interrupts a fix round (item 015 choice 16).
/// `pr`: the PR's number and url. `head`: the head the round judged. `session`: the session
/// the watcher stopped, as `AgentCli::stop_session` returns it. Pure.
pub fn interrupted_fix_refusal(
    signal: &str,
    branch: &str,
    pr: (u64, &str),
    head: &Sha,
    session: Option<(Phase, &str)>,
) -> Refusal {
    let (n, url) = pr;
    let h = head.as_str();
    let why = match session {
        Some((_, agent)) => format!(
            "shipmaster got {signal} during the fix session ({}) for PR #{n} and stopped that session's process group",
            shown(agent)
        ),
        None => {
            format!(
                "shipmaster got {signal} during a fix round for PR #{n}, while no agent session ran"
            )
        }
    };
    Refusal::new(
        "shipmaster",
        "shipmaster run was interrupted",
        &why,
        &format!(
            "PR #{n} stays open at {url}; the fix is not pushed: set its files aside with git stash push --include-untracked and, if git log {h}..HEAD lists commits, drop them with git reset --keep {h}, then run shipmaster run again; or check git diff --name-only {h} HEAD for test files, .shipcraft.toml and .shipcraft/, finish the fix by hand, run shipcraft pr on {branch} and merge it yourself with shipcraft merge {n}"
        ),
    )
}

impl<'a> FixPorts<'a> {
    /// Item 145: the first session of the run carries the answer of "Which answer a run
    /// carries", read through `store`; `project`: its name in the queue file. Without this,
    /// no answer is read.
    pub fn with_answers(
        mut self,
        store: &'a dyn crate::PendingAnswerStore,
        project: &'a str,
    ) -> Self {
        self.answers = Some((store, project));
        self
    }
}
