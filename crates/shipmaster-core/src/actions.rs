//! Item 136: the jobs of an Actions run, and whether a failed check failed only because
//! GitHub gave a job no runner. Pure: the port reads, `no_runner` judges.
use crate::{Sha, Timestamp, ToolError};

/// One job of an attempt. `got_runner` is true when it has a runner or at least one step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionsJob {
    name: String,
    conclusion: Option<String>,
    got_runner: bool,
    created: Timestamp,
    completed: Option<Timestamp>,
}
impl ActionsJob {
    pub fn new(
        name: &str,
        conclusion: Option<&str>,
        got_runner: bool,
        created: Timestamp,
        completed: Option<Timestamp>,
    ) -> ActionsJob {
        Self {
            name: name.into(),
            conclusion: conclusion.map(Into::into),
            got_runner,
            created,
            completed,
        }
    }

    /// `cancelled` with no runner and no step.
    fn lost(&self) -> bool {
        self.conclusion.as_deref() == Some("cancelled") && !self.got_runner
    }

    /// Anything but `success`, `skipped`, `neutral` or no conclusion yet.
    fn failed(&self) -> bool {
        !matches!(
            self.conclusion.as_deref(),
            None | Some("success" | "skipped" | "neutral")
        )
    }
}

/// The last attempt of an Actions run. `conclusion` is `None` until GitHub ends it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionsAttempt {
    run: u64,
    attempt: u32,
    head: Sha,
    conclusion: Option<String>,
    jobs: Vec<ActionsJob>,
}
impl ActionsAttempt {
    pub fn new(
        run: u64,
        attempt: u32,
        head: Sha,
        conclusion: Option<&str>,
        jobs: Vec<ActionsJob>,
    ) -> ActionsAttempt {
        Self {
            run,
            attempt,
            head,
            conclusion: conclusion.map(Into::into),
            jobs,
        }
    }
    pub fn run(&self) -> u64 {
        self.run
    }
    pub fn attempt(&self) -> u32 {
        self.attempt
    }
    pub fn conclusion(&self) -> Option<&str> {
        self.conclusion.as_deref()
    }
    /// Item 137: an answer older than `attempt`, the highest one read, counts as that
    /// attempt with no conclusion yet. Its jobs are the older attempt's, so none is kept:
    /// an old failure or success says nothing about the attempt that runs now.
    pub(crate) fn stale(&self, attempt: u32) -> ActionsAttempt {
        ActionsAttempt {
            run: self.run,
            attempt,
            head: self.head,
            conclusion: None,
            jobs: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RunnerLoss {
    /// Every failure is a job GitHub gave no runner: their names, in GitHub's order.
    Lost(Vec<String>),
    /// GitHub has not ended the attempt yet.
    Running,
    /// A failed check's job has ended `success` since: a rerun ended meanwhile.
    Passed,
    /// Anything else: a real failure, or a shape this judgement does not know.
    Other,
}

/// Pure. `names`: the failed checks of this run (item 136, rules 3.1 to 3.8).
pub fn no_runner(attempt: &ActionsAttempt, head: Sha, names: &[&str]) -> RunnerLoss {
    if attempt.head != head {
        return RunnerLoss::Other;
    }
    let jobs = &attempt.jobs;
    let named = |job: &ActionsJob| names.contains(&job.name.as_str());
    let has = |name: &str, pick: &dyn Fn(&ActionsJob) -> bool| {
        jobs.iter().any(|job| job.name == name && pick(job))
    };
    let success = |job: &ActionsJob| job.conclusion.as_deref() == Some("success");
    if attempt.conclusion.is_some()
        && names
            .iter()
            .any(|name| !has(name, &|job| job.failed() || success(job)))
    {
        return RunnerLoss::Other;
    }
    // The failed jobs that are not lost: each must be a named check that failed.
    let checks: Vec<&ActionsJob> = jobs.iter().filter(|j| j.failed() && !j.lost()).collect();
    if checks
        .iter()
        .any(|job| !named(job) || job.conclusion.as_deref() != Some("failure"))
    {
        return RunnerLoss::Other;
    }
    if !checks.is_empty() {
        let ended = jobs.iter().filter(|job| {
            job.completed.is_some()
                && job.conclusion.as_deref() != Some("skipped")
                && !checks.iter().any(|check| std::ptr::eq(*check, *job))
        });
        let Some(last) = ended.clone().filter_map(|job| job.completed).max() else {
            return RunnerLoss::Other;
        };
        let waited = ended
            .filter(|job| job.lost() && job.completed == Some(last))
            .any(|job| job.created <= last);
        if !waited || checks.iter().any(|check| check.created < last) {
            return RunnerLoss::Other;
        }
    }
    if names
        .iter()
        .any(|name| has(name, &success) && !has(name, &ActionsJob::failed))
    {
        return RunnerLoss::Passed;
    }
    match attempt.conclusion.as_deref() {
        None => RunnerLoss::Running,
        Some("failure") if jobs.iter().any(ActionsJob::lost) => RunnerLoss::Lost(
            jobs.iter()
                .filter(|job| job.lost())
                .map(|job| job.name.clone())
                .collect(),
        ),
        Some(_) => RunnerLoss::Other,
    }
}

/// Port: an Actions run's jobs. Never writes. Never gains a required method.
pub trait ActionsRuns {
    /// The run's last attempt, with that attempt's jobs.
    fn attempt(&self, run: u64) -> Result<ActionsAttempt, ToolError>;
}

/// Port: the one write to GitHub shipmaster makes itself (ADR-009's amendment, item 137).
/// Never gains a required method.
pub trait ActionsRerun {
    /// `gh run rerun <run> --failed`. `Ok` says only that GitHub took the request.
    fn rerun_failed(&self, run: u64) -> Result<(), ToolError>;
}
