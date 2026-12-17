//! Item 079: the typed report of a run (`RunEvent`) and the pure fold of the state the
//! interrupt refusals read (`RunState`). `Display` prints each event as the line `orq run`
//! printed before the events were typed, byte for byte.
use crate::{FixReason, Sha};

/// Item 098: the step of a running item, as `orq status --json` names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RunStep {
    Red,
    Draft,
    Green,
    Fix,
    Pr,
    MergeWait,
}
impl RunStep {
    const ALL: [RunStep; 6] = [
        Self::Red,
        Self::Draft,
        Self::Green,
        Self::Fix,
        Self::Pr,
        Self::MergeWait,
    ];
    /// "red", "draft", "green", "fix", "pr", "merge_wait".
    pub fn name(self) -> &'static str {
        match self {
            Self::Red => "red",
            Self::Draft => "draft",
            Self::Green => "green",
            Self::Fix => "fix",
            Self::Pr => "pr",
            Self::MergeWait => "merge_wait",
        }
    }
    /// The inverse of `name`; any other text is `None` (case counts).
    pub fn parse(name: &str) -> Option<RunStep> {
        Self::ALL.into_iter().find(|step| step.name() == name)
    }
}

/// One step of a run. The typed variants are the lines the run state reads; every other
/// line is `Line`, with its text as printed.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RunEvent {
    /// `orq: red started: <role>`.
    RedStarted {
        role: String,
    },
    /// `orq: repair red started: <role>`.
    RepairRedStarted {
        role: String,
    },
    /// `orq: draft: waiting for the draft session`.
    DraftWait,
    /// `orq: waiting for your merge of PR #<number> (shipcraft merge <number>, or the button
    /// on <url>); orq never merges`.
    MergeWait {
        number: u64,
        url: String,
    },
    BranchCreated {
        branch: String,
        base: String,
    },
    Resuming {
        id: String,
        phase: String,
        branch: String,
    },
    GreenStarted {
        role: String,
    },
    PrStarted {
        title: String,
    },
    PrRead {
        number: u64,
        url: String,
        head: Sha,
    },
    FixStarted {
        role: String,
        reason: FixReason,
        round: u8,
        cap: u8,
        head: Sha,
    },
    FixCommitted {
        head: Sha,
    },
    SetAside {
        stash: Option<Sha>,
        report: String,
    },
    RedRepaired {
        lock: String,
        head: String,
    },
    Restored {
        stash: Sha,
    },
    WorktreeCreated {
        worktree: String,
        branch: String,
        base: Option<String>,
    },
    WorktreeReused {
        worktree: String,
        branch: String,
    },
    WorktreeLeft {
        worktree: String,
        removed: bool,
        line: String,
    },
    Line(String),
}
impl std::fmt::Display for RunEvent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::RedStarted { role } => write!(f, "shipmaster: red started: {role}"),
            Self::RepairRedStarted { role } => write!(f, "shipmaster: repair red started: {role}"),
            Self::DraftWait => f.write_str("shipmaster: draft: waiting for the draft session"),
            Self::MergeWait { number, url } => write!(
                f,
                "shipmaster: waiting for your merge of PR #{number} (shipcraft merge {number}, or the button on {url}); shipmaster never merges"
            ),
            Self::BranchCreated { branch, base } => {
                write!(f, "shipmaster: branch {branch} created from {base}")
            }
            Self::Resuming { id, phase, branch } => {
                write!(f, "shipmaster: resuming item {id} at {phase} on {branch}")
            }
            Self::GreenStarted { role } => write!(f, "shipmaster: green started: {role}"),
            Self::PrStarted { title } => write!(f, "shipmaster: shipcraft pr started: {title}"),
            Self::PrRead { number, url, head } => {
                write!(f, "shipmaster: pr #{number} {url} at {}", head.as_str())
            }
            Self::FixStarted {
                role,
                reason,
                round,
                cap,
                head,
            } => match reason {
                // Item 147: a change round has no cap.
                FixReason::Change => write!(
                    f,
                    "shipmaster: fix started: {role} (change round {round}) at {}",
                    head.as_str()
                ),
                _ => write!(
                    f,
                    "shipmaster: fix started: {role} ({} round {round} of {cap}) at {}",
                    reason.name(),
                    head.as_str()
                ),
            },
            Self::FixCommitted { head } => {
                write!(f, "shipmaster: fix committed at {}", head.as_str())
            }
            Self::SetAside {
                stash: Some(stash),
                report,
            } => write!(
                f,
                "shipmaster: set aside: stash {}; report kept at {report}",
                stash.as_str()
            ),
            Self::SetAside {
                stash: None,
                report,
            } => write!(
                f,
                "shipmaster: set aside: nothing to stash; report kept at {report}"
            ),
            Self::RedRepaired { lock, head } => {
                write!(f, "shipmaster: red repaired: lock {lock} at {head}")
            }
            Self::Restored { stash } => write!(f, "shipmaster: restored: stash {}", stash.as_str()),
            Self::WorktreeCreated {
                worktree,
                branch,
                base: Some(base),
            } => write!(
                f,
                "shipmaster: worktree {worktree} created for {branch} from {base}"
            ),
            Self::WorktreeCreated {
                worktree,
                branch,
                base: None,
            } => write!(f, "shipmaster: worktree {worktree} created for {branch}"),
            Self::WorktreeReused { worktree, branch } => {
                write!(f, "shipmaster: worktree {worktree} reused for {branch}")
            }
            Self::WorktreeLeft { line, .. } | Self::Line(line) => f.write_str(line),
        }
    }
}
/// A repair the interrupt refusal names: the stash, the report and, once the RED is
/// repaired, its commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepairState {
    pub stash: Option<Sha>,
    pub report: String,
    pub repaired: Option<Sha>,
}
/// What a run's events say so far, for the interrupt refusals. `Line`s change nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RunState {
    branch: Option<String>,
    pr_stage: Option<Option<(u64, String)>>,
    fix_round: Option<Sha>,
    /// Item 151: whether the fix round that runs is a change round.
    fix_change: bool,
    /// Item 151: the commit of a change round, until the PR is read with it.
    unread_change: Option<Sha>,
    repair: Option<RepairState>,
    worktree: Option<(String, String)>,
    step: Option<RunStep>,
}
impl RunState {
    /// The step the run entered last; `None` before its first.
    pub fn step(&self) -> Option<RunStep> {
        self.step
    }
    /// The step `event` enters, if any (item 098).
    fn entered(event: &RunEvent) -> Option<RunStep> {
        match event {
            RunEvent::RedStarted { .. } | RunEvent::RepairRedStarted { .. } => Some(RunStep::Red),
            RunEvent::DraftWait => Some(RunStep::Draft),
            RunEvent::GreenStarted { .. } => Some(RunStep::Green),
            RunEvent::FixStarted { .. } => Some(RunStep::Fix),
            RunEvent::PrStarted { .. } => Some(RunStep::Pr),
            RunEvent::MergeWait { .. } => Some(RunStep::MergeWait),
            RunEvent::Resuming { phase, .. } => match phase.as_str() {
                "red" => Some(RunStep::Red),
                "green" => Some(RunStep::Green),
                "pr" => Some(RunStep::Pr),
                _ => None,
            },
            _ => None,
        }
    }
    /// Folds one event into the state.
    pub fn apply(&mut self, event: &RunEvent) {
        if let Some(step) = Self::entered(event) {
            self.step = Some(step);
        }
        match event {
            RunEvent::RedStarted { .. }
            | RunEvent::RepairRedStarted { .. }
            | RunEvent::DraftWait => {}
            // Item 147: a wait ends the fix round of the run state; item 151: and a change.
            RunEvent::MergeWait { .. } => {
                self.fix_round = None;
                self.unread_change = None;
            }
            RunEvent::WorktreeCreated {
                worktree, branch, ..
            }
            | RunEvent::WorktreeReused { worktree, branch } => {
                self.worktree = Some((worktree.clone(), branch.clone()));
            }
            RunEvent::WorktreeLeft {
                worktree,
                removed: true,
                ..
            } => {
                if self.worktree.as_ref().is_some_and(|(w, _)| w == worktree) {
                    self.worktree = None;
                }
            }
            RunEvent::SetAside { stash, report } => {
                self.repair = Some(RepairState {
                    stash: *stash,
                    report: report.clone(),
                    repaired: None,
                });
            }
            RunEvent::Restored { .. } | RunEvent::GreenStarted { .. } => self.repair = None,
            RunEvent::RedRepaired { head, .. } => {
                if let (Some(repair), Some(head)) = (self.repair.as_mut(), Sha::parse(head)) {
                    repair.repaired = Some(head);
                }
            }
            RunEvent::BranchCreated { branch, .. } => self.branch = Some(branch.clone()),
            RunEvent::Resuming { phase, branch, .. } => {
                self.branch = Some(branch.clone());
                if phase == "pr" {
                    self.pr_stage = Some(None);
                }
            }
            RunEvent::PrStarted { .. } => {
                if !matches!(self.pr_stage, Some(Some(_))) {
                    self.pr_stage = Some(None);
                }
            }
            RunEvent::PrRead { number, url, .. } => {
                self.pr_stage = Some(Some((*number, url.clone())));
                self.unread_change = None;
            }
            RunEvent::FixStarted { head, reason, .. } => {
                self.fix_round = Some(*head);
                self.fix_change = *reason == FixReason::Change;
            }
            // Item 151: a change round's commit is kept; a CI or a review fix ends it.
            RunEvent::FixCommitted { head } => {
                self.fix_round = None;
                self.unread_change = self.fix_change.then_some(*head);
                self.fix_change = false;
            }
            RunEvent::WorktreeLeft { .. } | RunEvent::Line(_) => {}
        }
    }
    /// The run's branch, once created or resumed.
    pub fn branch(&self) -> Option<&str> {
        self.branch.as_deref()
    }
    /// `None` before `shipcraft pr` started; `Some(None)` started with no PR read; then the PR.
    pub fn pr_stage(&self) -> Option<Option<(u64, &str)>> {
        self.pr_stage
            .as_ref()
            .map(|pr| pr.as_ref().map(|(n, url)| (*n, url.as_str())))
    }
    /// The commit of a change this run has not read on its PR yet.
    pub fn unread_change(&self) -> Option<Sha> {
        self.unread_change
    }
    /// The head a fix round started at, until the fix commits.
    pub fn fix_round(&self) -> Option<Sha> {
        self.fix_round
    }
    /// The repair kept since a set-aside, until a restore or a GREEN start.
    pub fn repair(&self) -> Option<&RepairState> {
        self.repair.as_ref()
    }
    /// The worktree and its branch, until the worktree is removed.
    pub fn worktree(&self) -> Option<(&str, &str)> {
        self.worktree
            .as_ref()
            .map(|(w, b)| (w.as_str(), b.as_str()))
    }
}
