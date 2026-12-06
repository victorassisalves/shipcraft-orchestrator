//! Item 009: `orq run` through `shipcraft pr`, the CI and review facts and the merge wait.

use crate::*;
use std::time::Duration;

/// Port: `shipcraft pr`. Never gains a required method.
pub trait ShipcraftPr {
    /// Runs `shipcraft pr --title <title> --body <file>` in the project, `body` written to a
    /// file outside it. `Ok` on exit 0; a Shipcraft refusal is `Refused`.
    fn pr(&self, title: &str, body: &str) -> Result<(), ToolError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PrState {
    Open,
    Closed,
    Merged,
}

/// A pull request as the hosting reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullRequest {
    number: u64,
    state: PrState,
    head: Sha,
    merge_commit: Option<Sha>,
    url: String,
}
impl PullRequest {
    pub fn new(
        number: u64,
        state: PrState,
        head: Sha,
        merge_commit: Option<Sha>,
        url: &str,
    ) -> Self {
        Self {
            number,
            state,
            head,
            merge_commit,
            url: url.into(),
        }
    }
    pub fn number(&self) -> u64 {
        self.number
    }
    pub fn state(&self) -> PrState {
        self.state
    }
    pub fn head(&self) -> Sha {
        self.head
    }
    pub fn merge_commit(&self) -> Option<Sha> {
        self.merge_commit
    }
    pub fn url(&self) -> &str {
        &self.url
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum StatusState {
    Success,
    Failure,
    Error,
    Pending,
}

/// One commit status: its context, its own state and its description.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitStatus {
    context: String,
    state: StatusState,
    description: String,
}
impl CommitStatus {
    pub fn new(context: &str, state: StatusState, description: &str) -> Self {
        Self {
            context: context.into(),
            state,
            description: description.into(),
        }
    }
    pub fn context(&self) -> &str {
        &self.context
    }
    pub fn state(&self) -> StatusState {
        self.state
    }
    pub fn description(&self) -> &str {
        &self.description
    }
}

/// Port: what orq reads of the hosting. Never gains a required method. Never writes.
pub trait Hosting {
    /// The PR whose head branch is `branch`; `Ok(None)` when there is none.
    fn pull_request(&self, branch: &str) -> Result<Option<PullRequest>, ToolError>;
    /// The PR with this number; a PR that does not exist is an error.
    fn pull_request_number(&self, number: u64) -> Result<PullRequest, ToolError>;
    /// The latest status of each context on `commit`, in the hosting's order.
    fn statuses(&self, commit: &Sha) -> Result<Vec<CommitStatus>, ToolError>;
}

/// Port: time. Never gains a required method.
pub trait Clock {
    fn sleep(&self, duration: Duration);
}

/// The ports `run_pr` uses: `run_green`'s ports and the three above. Never grows.
pub struct PrPorts<'a> {
    green: &'a GreenPorts<'a>,
    pr: &'a dyn ShipcraftPr,
    hosting: &'a dyn Hosting,
    clock: &'a dyn Clock,
}
impl<'a> PrPorts<'a> {
    pub fn new(
        green: &'a GreenPorts<'a>,
        pr: &'a dyn ShipcraftPr,
        hosting: &'a dyn Hosting,
        clock: &'a dyn Clock,
    ) -> Self {
        Self {
            green,
            pr,
            hosting,
            clock,
        }
    }
}

/// Where `run_pr` stopped: state done, after the merge commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrRun {
    item: ItemSpec,
    branch: String,
    lock: String,
    number: u64,
    url: String,
    head: Sha,
    merge_commit: Sha,
}
impl PrRun {
    pub fn item(&self) -> &ItemSpec {
        &self.item
    }
    /// "item/<id>-<slug>".
    pub fn branch(&self) -> &str {
        &self.branch
    }
    /// The RED's lock, closed.
    pub fn lock(&self) -> &str {
        &self.lock
    }
    pub fn number(&self) -> u64 {
        self.number
    }
    pub fn url(&self) -> &str {
        &self.url
    }
    /// The PR head CI and review judged: the commit whose lock closed.
    pub fn head(&self) -> Sha {
        self.head
    }
    pub fn merge_commit(&self) -> Sha {
        self.merge_commit
    }
}

/// Text from a port, safe to write in a line: every control character but tab dropped
/// (choice 17), so it cannot move the cursor or forge an `orq:` progress line.
fn safe(text: &str) -> String {
    text.chars()
        .filter(|c| *c == '\t' || !c.is_control())
        .collect()
}

/// Choice 11's Next line: `shipcraft pr` may have pushed the branch and opened its PR.
fn pr_next(branch: &str) -> String {
    format!(
        "check gh pr view {branch} (shipcraft pr may have pushed the branch and opened its PR), fix what failed, then run shipcraft pr on {branch} again and merge the PR yourself"
    )
}

/// A port error orq writes itself: item 006 choice 17's what and Why lines, and `next`.
fn port_refusal(error: ToolError, next: &str) -> Refusal {
    match error {
        ToolError::Refused(refusal) => refusal,
        ToolError::Missing { program } => Refusal::new(
            "orq",
            &format!("{program} is not installed or not on PATH"),
            &format!("orq run starts {program} and could not find it"),
            next,
        ),
        ToolError::Failed { what, detail } => {
            Refusal::new("orq", &format!("{what} failed"), &safe(&detail), next)
        }
    }
}

/// Why the steps after `shipcraft pr` stopped before the wait.
enum Stop {
    /// Shipcraft's refusal is the run's refusal, unchanged.
    Shipcraft(Refusal),
    /// orq's own refusal: Shipcraft's, if any, is quoted before it.
    Orq(Refusal),
    /// A refusal the hosting port returned, unchanged.
    Hosting(Refusal),
}

/// What steps 4 to 6 read and judge, after `shipcraft pr` ended.
struct Judge<'j> {
    hosting: &'j dyn Hosting,
    branch: &'j str,
    head: Sha,
    /// Shipcraft's refusal, when `shipcraft pr` refused.
    refused: Option<&'j Refusal>,
}
impl Judge<'_> {
    fn orq(&self, what: &str, why: &str, next: &str) -> Stop {
        Stop::Orq(Refusal::new("orq", what, why, next))
    }
    fn port(&self, error: ToolError) -> Stop {
        match error {
            ToolError::Refused(refusal) => Stop::Hosting(refusal),
            error => Stop::Orq(port_refusal(error, &pr_next(self.branch))),
        }
    }
    /// Shipcraft's refusal when there is one, else orq's "no result" refusal.
    fn no_result(&self, n: u64, layer: &str, status: Option<&CommitStatus>) -> Stop {
        if let Some(refusal) = self.refused {
            return Stop::Shipcraft(refusal.clone());
        }
        let (head, branch) = (self.head.as_str(), self.branch);
        let state = if status.is_some() {
            "pending"
        } else {
            "missing"
        };
        self.orq(
            &format!("no {layer} result on PR #{n} at {head}"),
            &format!(
                "shipcraft pr exited 0, but {layer} is {state} at {head} (orq 0.1 needs that layer to run on this machine)"
            ),
            &pr_next(branch),
        )
    }

    /// Steps 4 to 6: the PR, then the statuses at its head. `Ok` is the open PR to wait on.
    fn judge(
        &self,
        tracked: &mut Item,
        progress: &mut dyn FnMut(&str),
    ) -> Result<PullRequest, Stop> {
        let branch = self.branch;
        let next = pr_next(branch);

        // 4. The PR of the branch.
        let Some(pr) = self
            .hosting
            .pull_request(branch)
            .map_err(|e| self.port(e))?
        else {
            if let Some(refusal) = self.refused {
                return Err(Stop::Shipcraft(refusal.clone()));
            }
            return Err(self.orq(
                &format!("no PR for {branch} after shipcraft pr"),
                &format!("shipcraft pr exited 0, and gh pr view {branch} found no PR"),
                &next,
            ));
        };
        self.found(pr, tracked, progress)
    }

    /// Steps 5 and 6 on the PR of the branch. `Ok` is the open PR to wait on.
    fn found(
        &self,
        pr: PullRequest,
        tracked: &mut Item,
        progress: &mut dyn FnMut(&str),
    ) -> Result<PullRequest, Stop> {
        let (branch, head) = (self.branch, self.head);
        let h = head.as_str();
        let next = pr_next(branch);
        let n = pr.number();
        let url = safe(pr.url());

        // 5. Open, at the commit whose lock closed.
        let state = match pr.state() {
            PrState::Open => None,
            PrState::Closed => Some("closed"),
            PrState::Merged => Some("merged"),
        };
        if let Some(state) = state {
            return Err(self.orq(
                &format!("PR #{n} for {branch} is {state}, not open"),
                "orq waits for the merge only on an open PR whose CI and review it read",
                &next,
            ));
        }
        if pr.head() != head {
            return Err(self.orq(
                &format!(
                    "PR #{n} head {} is not HEAD {h} of {branch}",
                    pr.head().as_str()
                ),
                "orq reads CI and review only for the commit whose lock closed",
                &next,
            ));
        }
        tracked.report(Report::Head(head));
        progress(&format!("orq: pr #{n} {url} at {h}"));

        // 6. The statuses at the head: each one's own state is the fact (choice 5).
        let statuses = self.hosting.statuses(&head).map_err(|e| self.port(e))?;
        let first = |context: &str| statuses.iter().find(|s| s.context() == context);
        let (ci, review) = (first("shipcraft/ci"), first("shipcraft/review"));

        match ci.map(CommitStatus::state) {
            Some(StatusState::Failure) => {
                tracked.report(Report::Ci {
                    sha: head,
                    passed: false,
                });
                let description = ci.map(|s| safe(s.description())).unwrap_or_default();
                return Err(self.orq(
                    &format!("shipcraft/ci did not pass on PR #{n}"),
                    &format!("shipcraft/ci is failure at {h}: {description}"),
                    &format!(
                        "read .git/shipcraft/output/ci.log (Shipcraft's CI log), fix the failure on {branch} as AGENTS.md says (a behavior fix takes a new RED and GREEN), then run shipcraft pr on {branch} and merge it yourself with shipcraft merge {n}; orq run does not run fix rounds yet"
                    ),
                ));
            }
            Some(StatusState::Error) => {
                let description = ci.map(|s| safe(s.description())).unwrap_or_default();
                return Err(self.orq(
                    &format!("shipcraft/ci ended in error on PR #{n}"),
                    &format!("shipcraft/ci is error at {h}: {description}"),
                    &format!(
                        "read .git/shipcraft/output/ci.log, fix what made CI refuse, then run shipcraft pr on {branch} again and merge it yourself with shipcraft merge {n}; orq run does not run fix rounds yet"
                    ),
                ));
            }
            Some(StatusState::Success) => {
                tracked.report(Report::Ci {
                    sha: head,
                    passed: true,
                });
                let description = ci.map(|s| safe(s.description())).unwrap_or_default();
                progress(&format!("orq: ci passed at {h}: {description}"));
            }
            Some(StatusState::Pending) | None => {
                return Err(self.no_result(n, "shipcraft/ci", ci));
            }
        }

        match review.map(CommitStatus::state) {
            Some(StatusState::Failure) => {
                tracked.report(Report::Review {
                    sha: head,
                    approved: false,
                });
                let description = review.map(|s| safe(s.description())).unwrap_or_default();
                Err(self.orq(
                    &format!("shipcraft/review did not approve PR #{n}"),
                    &format!("shipcraft/review is failure at {h}: {description}"),
                    &format!(
                        "read the review on {url} and start a review round on {branch} as AGENTS.md says (only Blocking findings open one: a new RED, then a GREEN), then run shipcraft pr on {branch} and merge it yourself with shipcraft merge {n}; orq run does not run review rounds yet"
                    ),
                ))
            }
            Some(StatusState::Error) => {
                let description = review.map(|s| safe(s.description())).unwrap_or_default();
                Err(self.orq(
                    &format!("shipcraft/review ended in error on PR #{n}"),
                    &format!("shipcraft/review is error at {h}: {description}"),
                    &format!(
                        "run shipcraft pr on {branch} again (Shipcraft runs the review again); if it errors again, change the reviewer or the timeout as Shipcraft says, then merge it yourself with shipcraft merge {n}; orq run does not run review rounds yet"
                    ),
                ))
            }
            Some(StatusState::Success) => {
                let description = review.map(|s| safe(s.description())).unwrap_or_default();
                progress(&format!("orq: review approved at {h}: {description}"));
                if let Some(refusal) = self.refused {
                    // Never reported: the item does not reach merge on a refused PR.
                    return Err(Stop::Shipcraft(refusal.clone()));
                }
                tracked.report(Report::Review {
                    sha: head,
                    approved: true,
                });
                Ok(pr)
            }
            Some(StatusState::Pending) | None => Err(self.no_result(n, "shipcraft/review", review)),
        }
    }
}

/// `orq run` without `--dry-run`: the RED, the GREEN, `shipcraft pr`, the facts and the
/// merge wait, in the order under Behavior. `timeout` applies to each session; `poll` is
/// the sleep between two reads of the wait. `progress` gets each line, without a newline.
pub fn run_pr(
    project: &str,
    item: &str,
    base: &str,
    timeout: Duration,
    poll: Duration,
    ports: &PrPorts<'_>,
    progress: &mut dyn FnMut(&str),
) -> Result<PrRun, Refusal> {
    let run = ports.green.run;
    let plan = dry_run(project, item, run.shipcraft, run.items)?;
    behavior_lane(
        Begin::fresh(plan),
        base,
        timeout,
        poll,
        ports,
        &mut NoRows,
        progress,
    )
}

/// `run_pr` from the plan `dry_run` gave: item 007's steps, then the PR stage with item 009's
/// title and body.
fn behavior_lane(
    begin: Begin,
    base: &str,
    timeout: Duration,
    poll: Duration,
    ports: &PrPorts<'_>,
    rows: &mut dyn Rows,
    progress: &mut dyn FnMut(&str),
) -> Result<PrRun, Refusal> {
    // 1. Item 007's steps, up to the closed lock.
    let done = green_steps(begin, base, timeout, ports.green, rows, progress)?;
    behavior_pr(done, base, poll, ports, progress)
}

/// Item 009's title and body of the behavior lane's PR (choices 2 and 3).
fn behavior_text(spec: &ItemSpec, branch: &str) -> (String, String) {
    let id = spec.id();
    let title = format!("feat: item {id}, {}", spec.title());
    let body = format!(
        "Item {id}: {}\n\nItem file: {}\nOpened by orq run on {branch}. orq never merges; the owner does (ADR-009).\n",
        spec.title(),
        spec.path().unwrap_or_default()
    );
    (title, body)
}

/// The behavior lane's PR stage after the closed lock (item 009 steps 2 to 7).
fn behavior_pr(
    done: GreenDone,
    base: &str,
    poll: Duration,
    ports: &PrPorts<'_>,
    progress: &mut dyn FnMut(&str),
) -> Result<PrRun, Refusal> {
    let GreenDone {
        plan,
        branch,
        lock,
        mut tracked,
    } = done;
    let spec = plan.item();
    let id = spec.id();

    // 3's title and body (choices 2 and 3).
    let (title, body) = behavior_text(spec, &branch);
    let stage = PrStage {
        ports,
        base,
        branch: &branch,
        id,
        poll,
    };
    let done = stage.run(&title, &body, &mut tracked, progress)?;
    Ok(PrRun {
        item: spec.clone(),
        branch: branch.clone(),
        lock,
        number: done.number,
        url: done.url,
        head: done.head,
        merge_commit: done.merge_commit,
    })
}

/// What the PR stage leaves: the merged PR.
struct PrDone {
    number: u64,
    url: String,
    head: Sha,
    merge_commit: Sha,
}

/// Item 009's steps 2 to 7, on either lane: the head, `shipcraft pr` with the caller's title
/// and body, the PR and its statuses, and the wait, ending with `orq: done: item <id>`.
struct PrStage<'s> {
    ports: &'s PrPorts<'s>,
    base: &'s str,
    branch: &'s str,
    id: &'s str,
    poll: Duration,
}
impl PrStage<'_> {
    fn run(
        &self,
        title: &str,
        body: &str,
        tracked: &mut Item,
        progress: &mut dyn FnMut(&str),
    ) -> Result<PrDone, Refusal> {
        let head = self.head()?;
        self.pr_steps(title, body, head, tracked, progress)
    }

    /// Step 2: the commit the green fact names.
    fn head(&self) -> Result<Sha, Refusal> {
        let branch = self.branch;
        let after = Stage::AfterBranch {
            base: self.base,
            branch,
        };
        let text = self.ports.green.history.head().map_err(|e| after.tool(e))?;
        Sha::parse(&text).ok_or_else(|| {
            after.refuse(
                &format!("HEAD of {branch} is not a commit id: {text}"),
                "orq reads CI and review only for a full commit id",
                "",
            )
        })
    }

    /// Item 013 choice 9: the PR stage of a resumed item. HEAD, then the branch's PR, read
    /// once: no PR runs steps 3 to 7; an open PR runs steps 5 to 7 with it; a PR merged at
    /// HEAD ends at once with its merge commit, or waits for it; any other state is step 5's
    /// refusal.
    fn resume(
        &self,
        title: &str,
        body: &str,
        tracked: &mut Item,
        progress: &mut dyn FnMut(&str),
    ) -> Result<PrDone, Refusal> {
        let head = self.head()?;
        let judge = Judge {
            hosting: self.ports.hosting,
            branch: self.branch,
            head,
            refused: None,
        };
        let found = match self.ports.hosting.pull_request(self.branch) {
            Ok(found) => found,
            Err(error) => return Err(stopped(judge.port(error))),
        };
        let Some(pr) = found else {
            return self.pr_steps(title, body, head, tracked, progress);
        };
        let open = match (pr.state(), pr.merge_commit()) {
            (PrState::Merged, Some(merge_commit)) if pr.head() == head => {
                progress(&format!("orq: merged {}", merge_commit.as_str()));
                progress(&format!("orq: done: item {}", self.id));
                return Ok(PrDone {
                    number: pr.number(),
                    url: safe(pr.url()),
                    head,
                    merge_commit,
                });
            }
            // Merged with no merge commit yet: the wait reads it again (step 7).
            (PrState::Merged, None) if pr.head() == head => pr,
            _ => judge.found(pr, tracked, progress).map_err(stopped)?,
        };
        self.wait(open, head, tracked, progress)
    }

    /// Steps 3 to 7 at `head`: `shipcraft pr`, the facts and the wait.
    fn pr_steps(
        &self,
        title: &str,
        body: &str,
        head: Sha,
        tracked: &mut Item,
        progress: &mut dyn FnMut(&str),
    ) -> Result<PrDone, Refusal> {
        let (ports, branch) = (self.ports, self.branch);

        // 3. `shipcraft pr`, with orq's title and body.
        progress(&format!("orq: shipcraft pr started: {title}"));
        let refused = match ports.pr.pr(title, body) {
            Ok(()) => {
                progress("orq: shipcraft pr ended: exit 0");
                None
            }
            Err(ToolError::Refused(refusal)) => {
                progress("orq: shipcraft pr ended: refused");
                Some(refusal)
            }
            Err(error) => return Err(port_refusal(error, &pr_next(branch))),
        };

        // 4 to 6. The facts, never Shipcraft's words (choices 5 and 6).
        let judge = Judge {
            hosting: ports.hosting,
            branch,
            head,
            refused: refused.as_ref(),
        };
        let pr = match judge.judge(tracked, progress) {
            Ok(pr) => pr,
            Err(Stop::Shipcraft(refusal) | Stop::Hosting(refusal)) => return Err(refusal),
            Err(Stop::Orq(refusal)) => {
                if let Some(shipcraft) = &refused {
                    progress("orq: shipcraft pr refused:");
                    for line in shipcraft.text().lines() {
                        progress(&shown_line(line));
                    }
                }
                return Err(refusal);
            }
        };

        self.wait(pr, head, tracked, progress)
    }

    /// Step 7: the wait for the owner's merge (choice 10), then the last two lines.
    fn wait(
        &self,
        pr: PullRequest,
        head: Sha,
        tracked: &mut Item,
        progress: &mut dyn FnMut(&str),
    ) -> Result<PrDone, Refusal> {
        let wait = Wait {
            hosting: self.ports.hosting,
            clock: self.ports.clock,
            poll: self.poll,
            branch: self.branch,
            head,
            number: pr.number(),
            url: safe(pr.url()),
        };
        let merge_commit = wait.wait(tracked, progress)?;
        progress(&format!("orq: merged {}", merge_commit.as_str()));
        progress(&format!("orq: done: item {}", self.id));
        Ok(PrDone {
            number: wait.number,
            url: wait.url,
            head,
            merge_commit,
        })
    }
}

/// A stop of steps 4 to 6 when `shipcraft pr` did not run (a resumed PR stage): the refusal.
fn stopped(stop: Stop) -> Refusal {
    match stop {
        Stop::Shipcraft(refusal) | Stop::Orq(refusal) | Stop::Hosting(refusal) => refusal,
    }
}

/// How many failed reads in a row end the wait.
const FAILED_READS: u32 = 5;

/// Step 7: reads the PR until the owner merges it at the recorded head.
struct Wait<'w> {
    hosting: &'w dyn Hosting,
    clock: &'w dyn Clock,
    poll: Duration,
    branch: &'w str,
    head: Sha,
    number: u64,
    url: String,
}
impl Wait<'_> {
    fn wait(&self, tracked: &mut Item, progress: &mut dyn FnMut(&str)) -> Result<Sha, Refusal> {
        let (n, url, h) = (self.number, &self.url, self.head.as_str());
        let next = format!(
            "PR #{n} stays open at {url}; merge it yourself with shipcraft merge {n} once you checked it; orq run does not resume"
        );
        progress(&format!(
            "orq: waiting for your merge of PR #{n} (shipcraft merge {n}, or the button on {url}); orq never merges"
        ));
        let mut failed = 0;
        loop {
            match self.hosting.pull_request_number(n) {
                Ok(now) => {
                    failed = 0;
                    let x = now.head();
                    match (now.state(), now.merge_commit()) {
                        (PrState::Merged, Some(m)) if x == self.head => {
                            tracked.apply(Fact::Merged);
                            return Ok(m);
                        }
                        (PrState::Merged, Some(m)) => {
                            return Err(Refusal::new(
                                "orq",
                                &format!("PR #{n} was merged at {}, not at {h}", x.as_str()),
                                &format!("orq read shipcraft/ci and shipcraft/review at {h} only"),
                                &format!(
                                    "check the statuses of {} on {url} and main after the merge commit {}",
                                    x.as_str(),
                                    m.as_str()
                                ),
                            ));
                        }
                        (PrState::Closed, _) => {
                            return Err(Refusal::new(
                                "orq",
                                &format!("PR #{n} was closed without a merge"),
                                &format!("gh pr view {n} says CLOSED and gives no merge commit"),
                                &format!(
                                    "reopen it at {url} and merge it yourself with shipcraft merge {n}, or start the item over as AGENTS.md says; orq run does not resume"
                                ),
                            ));
                        }
                        (PrState::Open, _) if x != self.head => {
                            tracked.report(Report::Head(x));
                            let x = x.as_str();
                            return Err(Refusal::new(
                                "orq",
                                &format!("PR #{n} has a new head {x} while orq waited"),
                                &format!(
                                    "shipcraft/ci and shipcraft/review were read at {h}, and nothing has judged {x} yet"
                                ),
                                &format!(
                                    "run shipcraft pr on {} to judge {x}, then merge it yourself with shipcraft merge {n}",
                                    self.branch
                                ),
                            ));
                        }
                        // Open at the recorded head, or merged with no merge commit yet.
                        _ => {}
                    }
                }
                Err(ToolError::Failed { what, detail }) => {
                    failed += 1;
                    let (what, detail) = (safe(&what), safe(&detail));
                    if failed >= FAILED_READS {
                        return Err(Refusal::new(
                            "orq",
                            &format!(
                                "{what} failed {FAILED_READS} times in a row while orq waited"
                            ),
                            &detail,
                            &next,
                        ));
                    }
                    progress(&format!(
                        "orq: {what} failed: {detail}; reading again in {} s",
                        self.poll.as_secs()
                    ));
                }
                Err(error) => return Err(port_refusal(error, &next)),
            }
            self.clock.sleep(self.poll);
        }
    }
}

/// The refusal `orq run` writes when SIGINT, SIGTERM or SIGHUP interrupts it after
/// `shipcraft pr` started (item 009 choice 13). `pr` is the PR's number and url once read.
/// Pure: reads nothing.
pub fn interrupted_pr_refusal(signal: &str, branch: &str, pr: Option<(u64, &str)>) -> Refusal {
    match pr {
        Some((n, url)) => Refusal::new(
            "orq",
            "orq run was interrupted",
            &format!("orq got {signal} after shipcraft pr opened PR #{n}"),
            &format!(
                "PR #{n} stays open at {url}; merge it yourself with shipcraft merge {n} once shipcraft/ci and shipcraft/review pass at its head, or start a review round as AGENTS.md says; orq never merges"
            ),
        ),
        None => Refusal::new(
            "orq",
            "orq run was interrupted",
            &format!("orq got {signal} while shipcraft pr ran on {branch}"),
            &format!(
                "check whether shipcraft pr still runs and gh pr view {branch}, then run shipcraft pr on {branch} again and merge the PR yourself"
            ),
        ),
    }
}

// Item 010: the mechanical lane, and `run_item` on either lane.
mod item;
pub use item::*;

// Item 012: `run_item` with the run lock and the attempt journal.
mod journaled;
pub use journaled::*;
