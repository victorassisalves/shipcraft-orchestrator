//! Adapter: GitHub through the `gh` program, behind the core's `Hosting` port (ADR-004).
//! It reads with `gh pr view`, `gh api` and `gh run view`; its only write is
//! `gh run rerun <run> --failed`, behind the core's `ActionsRerun` port (item 137). Every child runs in the project with standard input `/dev/null`, its
//! environment minus every `GIT_*` variable, `GIT_CEILING_DIRECTORIES` set to the
//! canonical parent of the canonical project (gh runs git to find the repository) and
//! `GH_PROMPT_DISABLED=1`. gh reads its own token: none is ever in argv or in an error.
//! JSON is parsed only here (ADR-003).
#![forbid(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    clippy::todo,
    clippy::unimplemented,
    reason = "product code returns an error and never panics; tests may (item 075)"
)]

use serde_json::{Map, Value};
use shipmaster_core::{CommitStatus, Hosting, PrState, PullRequest, Sha, StatusState, ToolError};
use shipmaster_platform::runner::{self, Ended, Limits, SHORT_DEADLINE, deadline_detail};
use shipmaster_platform::{Cancel, OpenFlags, links};
use std::ffi::OsString;
use std::io::ErrorKind;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

const VIEW: &str = "gh pr view";
const API: &str = "gh api";
const RERUN: &str = "gh run rerun";
const FIELDS: &str = "number,state,headRefOid,mergeCommit,url";
/// gh's stderr for a branch with no PR (item 009 fact 3).
const NO_PR: &str = "no pull requests found for branch ";

pub struct GhCli {
    project: PathBuf,
    program: PathBuf,
    /// `None`: orq's own environment, read when a child starts.
    environment: Option<Vec<(OsString, OsString)>>,
    /// Item 055: once set, no gh starts (item 081: a cancel, `with_stop`'s or
    /// `with_cancel`'s).
    stop: Option<Cancel>,
    /// Item 096: `with_cancel`'s cancelled call returns `Cancelled`; `with_stop`'s parks.
    returns: bool,
    /// Item 078: the deadline of every gh call.
    deadline: Duration,
}
impl GhCli {
    /// Item 078: every gh call gets `deadline` and the stop flag as its cancel (every gh is
    /// short-class, choice 7).
    pub fn with_deadline(mut self, deadline: Duration) -> GhCli {
        self.deadline = deadline;
        self
    }

    /// Item 055: once `stop` is set, every call that would start gh parks the calling thread
    /// for good instead, and no gh starts. The flag is read at each call. Only for a process
    /// that ends after a cancel (orq run); a caller that lives on passes `with_cancel`.
    pub fn with_stop(mut self, stop: &'static AtomicBool) -> GhCli {
        self.stop = Some(Cancel::watching(stop));
        self.returns = false;
        self
    }

    /// Item 081: `with_stop` over a cancel of the caller's; item 096: a cancelled call
    /// returns `Cancelled` instead of parking.
    pub fn with_cancel(mut self, cancel: Cancel) -> GhCli {
        self.stop = Some(cancel);
        self.returns = true;
        self
    }

    /// Item 096: a cancelled call's error; parks for good under `with_stop`.
    fn cancelled(&self, what: &str) -> ToolError {
        if !self.returns {
            loop {
                std::thread::park();
            }
        }
        ToolError::Cancelled {
            what: what.into(),
            detail: "cancelled".into(),
        }
    }

    /// `gh` from PATH, run in `project`; a missing one is `Missing { program: "gh" }`.
    pub fn new(project: &Path) -> GhCli {
        Self::with_program(project, Path::new("gh"))
    }
    /// Runs that program; a missing one is `Missing { program: <that path> }`.
    pub fn with_program(project: &Path, program: &Path) -> GhCli {
        Self {
            project: project.to_owned(),
            program: program.to_owned(),
            environment: None,
            stop: None,
            returns: false,
            deadline: SHORT_DEADLINE,
        }
    }
    /// The children's base environment is exactly these variables, minus every `GIT_*` one,
    /// plus `GIT_CEILING_DIRECTORIES` and `GH_PROMPT_DISABLED=1`.
    pub fn with_environment(mut self, vars: &[(&str, &str)]) -> GhCli {
        self.environment = Some(
            vars.iter()
                .map(|(name, value)| (OsString::from(name), OsString::from(value)))
                .collect(),
        );
        self
    }

    /// Runs gh with `args`; `what` names the command in errors. Returns the output whatever
    /// the exit code; only a child that did not start is `Err`.
    fn run(&self, what: &str, args: &[&str]) -> Result<Output, ToolError> {
        let project = self.project.canonicalize().map_err(|e| {
            failed(
                what,
                format!("cannot resolve the project {}: {e}", self.project.display()),
            )
        })?;
        let ceiling = project.parent().ok_or_else(|| {
            failed(
                what,
                format!(
                    "the project {} has no parent folder to stop git at",
                    project.display()
                ),
            )
        })?;
        let base: Vec<(OsString, OsString)> = match &self.environment {
            Some(vars) => vars.clone(),
            None => std::env::vars_os().collect(),
        };
        // Item 055: after the signal no gh starts.
        if self.stop.as_ref().is_some_and(Cancel::is_cancelled) {
            return Err(self.cancelled(what));
        }
        let mut command = Command::new(&self.program);
        command.args(args).current_dir(&project).env_clear();
        for (name, value) in base {
            if !name.as_encoded_bytes().starts_with(b"GIT_") {
                command.env(name, value);
            }
        }
        command
            .env("GIT_CEILING_DIRECTORIES", ceiling)
            .env("GH_PROMPT_DISABLED", "1");
        let limits = Limits {
            deadline: self.deadline,
            cancel: self.stop.as_ref().map(Cancel::flag),
        };
        match runner::run(&mut command, None, limits) {
            Ok(Ended::Exited(output)) => Ok(output),
            Ok(Ended::DeadlinePassed { stdout, stderr }) => Err(ToolError::TimedOut {
                what: what.into(),
                detail: deadline_detail(limits.deadline, &stdout, &stderr),
            }),
            // Item 078: a stop during the call stopped gh; end as the gate does.
            Ok(Ended::Cancelled) => Err(self.cancelled(what)),
            Err(e) if e.kind() == ErrorKind::NotFound => Err(ToolError::Missing {
                program: self.program.to_string_lossy().into_owned(),
            }),
            Err(e) => Err(failed(
                what,
                format!("cannot run {}: {e}", self.program.display()),
            )),
        }
    }

    /// `gh pr view <target> --json …`: `Ok(None)` only for gh's "no pull requests found"
    /// when `none_ok`.
    fn view(&self, target: &str, none_ok: bool) -> Result<Option<PullRequest>, ToolError> {
        let output = self.run(VIEW, &["pr", "view", target, "--json", FIELDS])?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            if none_ok && output.status.code() == Some(1) && stderr.starts_with(NO_PR) {
                return Ok(None);
            }
            return Err(failed(VIEW, ended(&output)));
        }
        parse_pr(&output.stdout).map(Some)
    }
}

fn failed(what: &str, detail: impl Into<String>) -> ToolError {
    ToolError::Failed {
        what: what.into(),
        detail: detail.into(),
    }
}

/// Every control character but tab dropped: text from GitHub never moves the cursor or
/// forges a line (item 009 choice 17).
fn safe(text: &str) -> String {
    text.chars()
        .filter(|c| *c == '\t' || !c.is_control())
        .collect()
}

/// How a failed child ended: its exit code and the last line of stderr that is not blank
/// (stdout's when stderr has none), as `shipmaster-adapter-git` says it.
fn ended(output: &Output) -> String {
    let how = match output.status.code() {
        Some(code) => format!("exit {code}"),
        None => "ended by a signal".to_owned(),
    };
    let last = |bytes: &[u8]| {
        String::from_utf8_lossy(bytes)
            .lines()
            .rev()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .map(safe)
    };
    match last(&output.stderr).or_else(|| last(&output.stdout)) {
        Some(line) => format!("{how}: {line}"),
        None => how,
    }
}

/// stdout as one JSON object.
fn object(what: &str, stdout: &[u8]) -> Result<Map<String, Value>, ToolError> {
    match serde_json::from_slice::<Value>(stdout) {
        Ok(Value::Object(map)) => Ok(map),
        Ok(_) => Err(failed(what, "stdout is not a JSON object")),
        Err(e) => Err(failed(what, format!("stdout is not JSON: {e}"))),
    }
}

/// A full commit id at `value`.
fn sha(what: &str, name: &str, value: Option<&Value>) -> Result<Sha, ToolError> {
    value
        .and_then(Value::as_str)
        .and_then(Sha::parse)
        .ok_or_else(|| failed(what, format!("`{name}` is not a full commit id")))
}

fn parse_pr(stdout: &[u8]) -> Result<PullRequest, ToolError> {
    let pr = object(VIEW, stdout)?;
    let number = pr
        .get("number")
        .and_then(Value::as_u64)
        .filter(|n| *n > 0)
        .ok_or_else(|| failed(VIEW, "`number` is not a positive integer"))?;
    let state = match pr.get("state").and_then(Value::as_str) {
        Some("OPEN") => PrState::Open,
        Some("CLOSED") => PrState::Closed,
        Some("MERGED") => PrState::Merged,
        _ => return Err(failed(VIEW, "`state` is not OPEN, CLOSED or MERGED")),
    };
    let head = sha(VIEW, "headRefOid", pr.get("headRefOid"))?;
    let merge_commit = match pr.get("mergeCommit") {
        Some(Value::Null) => None,
        Some(Value::Object(commit)) => Some(sha(VIEW, "mergeCommit.oid", commit.get("oid"))?),
        _ => return Err(failed(VIEW, "`mergeCommit` is neither null nor an object")),
    };
    let url = pr
        .get("url")
        .and_then(Value::as_str)
        .filter(|url| {
            url.starts_with("https://") && !url.chars().any(|c| c.is_whitespace() || c.is_control())
        })
        .ok_or_else(|| failed(VIEW, "`url` is not an https URL without spaces"))?;
    Ok(PullRequest::new(number, state, head, merge_commit, url))
}

fn parse_statuses(commit: &Sha, stdout: &[u8]) -> Result<Vec<CommitStatus>, ToolError> {
    let combined = object(API, stdout)?;
    let answered = sha(API, "sha", combined.get("sha"))?;
    if answered != *commit {
        return Err(failed(
            API,
            format!(
                "asked for the statuses of {}, and gh answered for {}",
                commit.as_str(),
                answered.as_str()
            ),
        ));
    }
    let Some(Value::Array(statuses)) = combined.get("statuses") else {
        return Err(failed(API, "`statuses` is not an array"));
    };
    statuses
        .iter()
        .map(|status| {
            let context = status
                .get("context")
                .and_then(Value::as_str)
                .ok_or_else(|| failed(API, "a status has no string `context`"))?;
            let state = match status.get("state").and_then(Value::as_str) {
                Some("success") => StatusState::Success,
                Some("failure") => StatusState::Failure,
                Some("error") => StatusState::Error,
                Some("pending") => StatusState::Pending,
                _ => {
                    return Err(failed(
                        API,
                        "a status's `state` is not success, failure, error or pending",
                    ));
                }
            };
            let description = match status.get("description") {
                None | Some(Value::Null) => String::new(),
                Some(Value::String(text)) => safe(text),
                Some(_) => return Err(failed(API, "a status's `description` is not a string")),
            };
            Ok(CommitStatus::new(context, state, &description))
        })
        .collect()
}

impl Hosting for GhCli {
    fn pull_request(&self, branch: &str) -> Result<Option<PullRequest>, ToolError> {
        if branch.is_empty() || branch.starts_with('-') {
            return Err(failed(VIEW, format!("not a branch name: {}", safe(branch))));
        }
        self.view(branch, true)
    }

    fn pull_request_number(&self, number: u64) -> Result<PullRequest, ToolError> {
        let pr = self.view(&number.to_string(), false)?;
        pr.ok_or_else(|| failed(VIEW, format!("no PR #{number}")))
    }

    fn statuses(&self, commit: &Sha) -> Result<Vec<CommitStatus>, ToolError> {
        let path = format!(
            "repos/{{owner}}/{{repo}}/commits/{}/status?per_page=100",
            commit.as_str()
        );
        let output = self.run(API, &["api", &path])?;
        if !output.status.success() {
            return Err(failed(API, ended(&output)));
        }
        parse_statuses(commit, &output.stdout)
    }
}

/// The marker line Shipcraft's review comment starts with (item 015 fact 3).
const REVIEW_MARK: &str = "**shipcraft: review executed by ";

/// Every control character but newline and tab dropped: a review comment keeps its lines.
fn comment_text(text: &str) -> String {
    text.chars()
        .filter(|c| *c == '\n' || *c == '\t' || !c.is_control())
        .collect()
}

/// Whether `body` is Shipcraft's review that requested changes at `head` (item 015 choice 6).
fn changes_requested(body: &str, head: &Sha) -> bool {
    let mut lines = body
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line));
    let first = lines.next().unwrap_or_default();
    let third = lines.nth(1);
    first.starts_with(REVIEW_MARK)
        && third == Some(format!("CHANGES REQUESTED at {}", head.as_str()).as_str())
}

impl shipmaster_core::ReviewNotes for GhCli {
    fn blocking_review(&self, number: u64, head: &Sha) -> Result<Option<String>, ToolError> {
        let output = self.run(
            VIEW,
            &["pr", "view", &number.to_string(), "--json", "comments"],
        )?;
        if !output.status.success() {
            return Err(failed(VIEW, ended(&output)));
        }
        let view = object(VIEW, &output.stdout)?;
        let Some(Value::Array(comments)) = view.get("comments") else {
            return Err(failed(VIEW, "`comments` is not an array"));
        };
        let mut found = None;
        for comment in comments {
            let body = comment
                .get("body")
                .and_then(Value::as_str)
                .ok_or_else(|| failed(VIEW, "a comment has no string `body`"))?;
            let mine = comment
                .get("viewerDidAuthor")
                .and_then(Value::as_bool)
                .ok_or_else(|| failed(VIEW, "a comment has no boolean `viewerDidAuthor`"))?;
            // Only this account's comment: anyone who can comment could forge the marker.
            if mine && changes_requested(body, head) {
                found = Some(body);
            }
        }
        Ok(found.map(comment_text))
    }
}

const RUN_VIEW: &str = "gh run view";

/// `name` percent-encoded as Shipcraft does: every byte but `A-Z a-z 0-9 - . _ ~`.
fn percent_encode(name: &str) -> String {
    name.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                char::from(byte).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

/// The Actions run a check's URL names: the number after `/actions/runs/`.
fn actions_run(url: &str) -> Option<u64> {
    let (_, rest) = url.split_once("/actions/runs/")?;
    let digits = rest.split('/').next().unwrap_or_default();
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

fn parse_check_runs(stdout: &[u8]) -> Result<Vec<shipmaster_core::CheckRun>, ToolError> {
    let answer = object(API, stdout)?;
    let Some(Value::Array(runs)) = answer.get("check_runs") else {
        return Err(failed(API, "`check_runs` is not an array"));
    };
    if answer.get("total_count").and_then(Value::as_u64) != Some(runs.len() as u64) {
        return Err(failed(
            API,
            "`total_count` is not the number of check runs gh gave",
        ));
    }
    runs.iter()
        .map(|run| {
            let name = run
                .get("name")
                .and_then(Value::as_str)
                .ok_or_else(|| failed(API, "a check run has no string `name`"))?;
            let status = run
                .get("status")
                .and_then(Value::as_str)
                .ok_or_else(|| failed(API, "a check run has no string `status`"))?;
            let state = match (status, run.get("conclusion")) {
                ("completed", Some(Value::String(conclusion))) if conclusion == "success" => {
                    StatusState::Success
                }
                ("completed", Some(Value::String(_))) => StatusState::Failure,
                (status, None | Some(Value::Null)) if status != "completed" => StatusState::Pending,
                _ => {
                    return Err(failed(
                        API,
                        "a check run's `conclusion` does not fit its `status`",
                    ));
                }
            };
            let url = match (run.get("details_url"), run.get("html_url")) {
                (Some(Value::String(url)), _) => url,
                (None | Some(Value::Null), Some(Value::String(url))) => url,
                _ => return Err(failed(API, "a check run has no string URL")),
            };
            let url = safe(url);
            Ok(shipmaster_core::CheckRun::new(
                &safe(name),
                state,
                actions_run(&url),
                &url,
            ))
        })
        .collect()
}

/// A log's text as orq keeps it: every control character but newline and tab dropped, at
/// most its last `GITHUB_LOG_BYTES` bytes, from a line's start.
fn kept_log(stdout: &[u8]) -> String {
    let text: String = String::from_utf8_lossy(stdout)
        .chars()
        .filter(|c| *c == '\n' || *c == '\t' || !c.is_control())
        .collect();
    let max = shipmaster_core::GITHUB_LOG_BYTES;
    if text.len() <= max {
        return text;
    }
    let cut = text.len() - max;
    if text.as_bytes()[cut - 1] == b'\n' {
        return text[cut..].to_owned();
    }
    match text.as_bytes()[cut..].iter().position(|b| *b == b'\n') {
        Some(end) => text[cut + end + 1..].to_owned(),
        None => String::new(),
    }
}

impl shipmaster_core::GithubChecks for GhCli {
    fn check_runs(
        &self,
        commit: &Sha,
        name: &str,
    ) -> Result<Vec<shipmaster_core::CheckRun>, ToolError> {
        let path = format!(
            "repos/{{owner}}/{{repo}}/commits/{}/check-runs?check_name={}&filter=latest&per_page=100",
            commit.as_str(),
            percent_encode(name)
        );
        let output = self.run(API, &["api", &path])?;
        if !output.status.success() {
            return Err(failed(API, ended(&output)));
        }
        parse_check_runs(&output.stdout)
    }

    fn failed_log(&self, run: u64, root: &Path, leaf: &str) -> Result<(), ToolError> {
        let shown = format!("cannot write {}", root.join(leaf).display());
        let refused = |e: links::Refused| failed(RUN_VIEW, e.detail(&shown));
        let folder = leaf.rsplit_once('/').map_or("", |(folder, _)| folder);
        links::folders(root, folder).map_err(refused)?;
        let output = self.run(RUN_VIEW, &["run", "view", &run.to_string(), "--log-failed"])?;
        if !output.status.success() {
            return Err(failed(RUN_VIEW, ended(&output)));
        }
        let text = kept_log(&output.stdout);
        let part = format!("{leaf}.tmp");
        let mut file = links::open(
            std::fs::OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true),
            root,
            &part,
            OpenFlags::default(),
        )
        .map_err(refused)?;
        let written = file
            .write_all(text.as_bytes())
            .and_then(|()| file.sync_all())
            .and_then(|()| {
                drop(file);
                std::fs::rename(root.join(&part), root.join(leaf))
            });
        written.map_err(|e| {
            let _ = std::fs::remove_file(root.join(&part));
            failed(RUN_VIEW, format!("{shown}: {e}"))
        })
    }
}

/// A time as GitHub gives it, `2026-12-15T16:18:51Z`: exactly that 20-byte form.
fn github_time(value: Option<&Value>) -> Option<shipmaster_core::Timestamp> {
    let text = value?.as_str()?;
    let (seconds, rest) = text.split_at_checked(19)?;
    if rest != "Z" {
        return None;
    }
    shipmaster_core::Timestamp::parse(&format!("{seconds}.000Z"))
}

/// A run's or a job's conclusion: a string exactly when `status` is `completed`.
fn conclusion(item: &Map<String, Value>, detail: &str) -> Result<Option<String>, ToolError> {
    match (
        item.get("status").and_then(Value::as_str),
        item.get("conclusion"),
    ) {
        (Some("completed"), Some(Value::String(conclusion))) => Ok(Some(safe(conclusion))),
        (Some(status), None | Some(Value::Null)) if status != "completed" => Ok(None),
        _ => Err(failed(API, detail)),
    }
}

fn parse_job(job: &Value) -> Result<shipmaster_core::ActionsJob, ToolError> {
    let empty = Map::new();
    let job = job.as_object().unwrap_or(&empty);
    let name = job
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| failed(API, "a job has no string `name`"))?;
    let concluded = conclusion(job, "a job's `conclusion` does not fit its `status`")?;
    let runner = match job.get("runner_id") {
        Some(Value::Null) => false,
        Some(Value::Number(n)) if n.is_i64() || n.is_u64() => n.as_i64() != Some(0),
        _ => {
            return Err(failed(
                API,
                "a job's `runner_id` is neither null nor an integer",
            ));
        }
    };
    let steps = match job.get("steps") {
        None | Some(Value::Null) => false,
        Some(Value::Array(steps)) => !steps.is_empty(),
        Some(_) => return Err(failed(API, "a job's `steps` is neither null nor an array")),
    };
    let created = github_time(job.get("created_at"))
        .ok_or_else(|| failed(API, "a job's `created_at` is not a time"))?;
    let completed = match concluded {
        None => None,
        Some(_) => Some(
            github_time(job.get("completed_at"))
                .ok_or_else(|| failed(API, "a job's `completed_at` is not a time"))?,
        ),
    };
    Ok(shipmaster_core::ActionsJob::new(
        &safe(name),
        concluded.as_deref(),
        runner || steps,
        created,
        completed,
    ))
}

impl shipmaster_core::ActionsRuns for GhCli {
    /// Two reads: the run, then the jobs of the attempt it names. Never writes.
    fn attempt(&self, run: u64) -> Result<shipmaster_core::ActionsAttempt, ToolError> {
        let path = format!("repos/{{owner}}/{{repo}}/actions/runs/{run}");
        let output = self.run(API, &["api", &path])?;
        if !output.status.success() {
            return Err(failed(API, ended(&output)));
        }
        let answer = object(API, &output.stdout)?;
        if answer.get("id").and_then(Value::as_u64) != Some(run) {
            return Err(failed(API, "`id` is not the run shipmaster asked for"));
        }
        let attempt = answer
            .get("run_attempt")
            .and_then(Value::as_u64)
            .filter(|n| *n > 0)
            .and_then(|n| u32::try_from(n).ok())
            .ok_or_else(|| failed(API, "`run_attempt` is not a positive integer"))?;
        let concluded = conclusion(&answer, "the run's `conclusion` does not fit its `status`")?;
        let head = sha(API, "head_sha", answer.get("head_sha"))?;
        let path = format!(
            "repos/{{owner}}/{{repo}}/actions/runs/{run}/attempts/{attempt}/jobs?per_page=100"
        );
        let output = self.run(API, &["api", &path])?;
        if !output.status.success() {
            return Err(failed(API, ended(&output)));
        }
        let answer = object(API, &output.stdout)?;
        let Some(Value::Array(jobs)) = answer.get("jobs") else {
            return Err(failed(API, "`jobs` is not an array"));
        };
        if answer.get("total_count").and_then(Value::as_u64) != Some(jobs.len() as u64) {
            return Err(failed(
                API,
                "`total_count` is not the number of jobs gh gave",
            ));
        }
        let jobs = jobs.iter().map(parse_job).collect::<Result<Vec<_>, _>>()?;
        Ok(shipmaster_core::ActionsAttempt::new(
            run,
            attempt,
            head,
            concluded.as_deref(),
            jobs,
        ))
    }
}

impl shipmaster_core::ActionsRerun for GhCli {
    /// Item 137: `gh run rerun <run> --failed`, this adapter's only write. Only the exit code
    /// is judged, never the output.
    fn rerun_failed(&self, run: u64) -> Result<(), ToolError> {
        let output = self.run(RERUN, &["run", "rerun", &run.to_string(), "--failed"])?;
        if !output.status.success() {
            return Err(failed(RERUN, ended(&output)));
        }
        Ok(())
    }
}
