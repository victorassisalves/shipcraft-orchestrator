include!("repair_resume_support.rs");
use std::cell::Cell;

const CHANGE_BODY: &str = "A person asked for a change after this PR was green. It may add behavior that the item file asks for and no test covers; this review judges that behavior against the item file.";
const COMMIT_BODY: &str = "A person asked for this change before the merge of PR #13. It may add behavior that the item file asks for and no test covers; the review of that PR judges it.";
const NOTHING_NEXT: &str = "shipmaster waits for your merge of PR #13 again; ask again in other words, or merge it; a changed test needs a new RED, and behavior the item file does not ask for needs a new item";
const CHANGE_RULE: &str = "Change behavior only to bring the code to what the item file asks, as the note asks for it. In this round that needs no new RED, whatever AGENTS.md or the brief says, and a missing test is no reason to stop: when no test covers a behavior you add, write the line `No test covers: <the behavior>` in the commit message. Never edit the item file: shipmaster checks that too, and stops if you do. If the note asks for behavior the item file does not ask for, change nothing, commit nothing, and say why: that needs a new item.";
const OLD_RULE: &str = "A fix makes the existing tests pass or changes code no test or rule requires to behave differently; a fix that changes behavior (AGENTS.md: a behavior change takes the cycle) needs a new RED: change nothing, commit nothing, and say why.";
fn stop_next(head: &str, branch: &str) -> String {
    format!(
        "check git status and git diff --name-only {head} HEAD on {branch} (shipmaster pushed nothing after PR #13's head); to drop the change: git stash push --include-untracked, then git switch {branch}, then git reset --keep {head}; with {branch} checked out and a clean tree at {head}, run shipmaster run again: it waits for your merge of PR #13, and takes another change"
    )
}
fn add_round(
    rows: &mut Vec<JournalRow>,
    reason: FixReason,
    head: &str,
    result: AttemptResult,
    commit: Option<&str>,
    answer: Option<&PendingAnswer>,
) {
    let n = rows
        .iter()
        .filter(|r| matches!(r, JournalRow::Start(s) if s.key().phase() == Phase::Fix))
        .count() as u32
        + 1;
    let id = rows[0].key().item().to_owned();
    let mut start = AttemptStart::new(
        AttemptKey::new(&id, Phase::Fix, n),
        &claude(),
        t(10 + u64::from(n) * 2),
        "none",
    )
    .with_fix(reason, sha(head));
    if id == "002" {
        start = start.with_lock(LOCK);
    }
    if let Some(a) = answer {
        start = start.with_answer(AnswerRef::new(a.at(), a.choice(), a.note().is_some()));
    }
    rows.push(JournalRow::Start(start));
    rows.push(fix_end(&id, n, 11 + u64::from(n) * 2, result, commit, None));
}
fn message(rows: &[JournalRow], choice: PendingChoice) -> PendingAnswer {
    let id = rows[0].key().item();
    let at = rows.iter().rev().find_map(|r| match r {
        JournalRow::Start(s) => Some(s.at()),
        JournalRow::End(e) => Some(e.at()),
        _ => None,
    });
    PendingAnswer::new(&format!("p1/{id}/merge_wait"), at, choice, t(30))
        .with_note(PendingNote::new("Please keep key=value.\nAnd preserve é.").unwrap())
}
#[derive(Clone)]
struct Session {
    end: Result<SessionEnd, ToolError>,
    head: &'static str,
    branch: Option<&'static str>,
    dirty: Vec<String>,
    diff: Vec<String>,
    ancestor: bool,
    git_error: bool,
}
impl Session {
    fn good(head: &'static str) -> Self {
        Self {
            end: Ok(session()),
            head,
            branch: None,
            dirty: vec![],
            diff: paths(&[FIX_PATH]),
            ancestor: true,
            git_error: false,
        }
    }
    fn nothing() -> Self {
        Self {
            diff: vec![],
            ..Self::good(H)
        }
    }
}
#[derive(Clone)]
struct Checkout {
    branch: String,
    head: String,
    dirty: Vec<String>,
    error: Option<ToolError>,
}
impl Checkout {
    fn ready(branch: &str, head: &str) -> Self {
        Self {
            branch: branch.into(),
            head: head.into(),
            dirty: vec![],
            error: None,
        }
    }
}
// Stateful git and hosting fake: a session changes this checkout; only `pr` pushes it.
// Script numbered reads to model remote races independently of HEAD. Never infer a push
// from the agent's success. All calls, progress and journal appends share one timeline.
struct ChangeRun {
    f: Fake,
    checkout: RefCell<Checkout>,
    diff: RefCell<Vec<String>>,
    ancestor: Cell<bool>,
    prior: Vec<JournalRow>,
    rows: RefCell<Vec<JournalRow>>,
    sessions: RefCell<VecDeque<Session>>,
    requests: RefCell<Vec<SessionRequest>>,
    views: RefCell<VecDeque<Result<PullRequest, ToolError>>>,
    initial: PullRequest,
    initial_absent: bool,
    lost_job: bool,
    reran: Cell<bool>,
    remote: RefCell<PullRequest>,
    pr_reads: Cell<usize>,
    deliveries: RefCell<Vec<(usize, Vec<PendingAnswer>)>>,
    answer_errors: Cell<usize>,
    answer_reads: Cell<usize>,
    checkout_at_read: RefCell<VecDeque<(usize, Checkout)>>,
    time: Cell<u64>,
    statuses: Vec<(&'static str, Vec<CommitStatus>)>,
    pr_number: u64,
    args: RefCell<Vec<(String, String)>>,
    commits: RefCell<Vec<String>>,
    end_error: bool,
    packs: bool,
    huge_pack: bool,
    merge_wait: Option<u32>,
    caps: Caps,
    with_answers: bool,
    dynamic_second: Cell<bool>,
    second_pr_after: Cell<usize>,
    notices: RefCell<Vec<Notice>>,
}
impl ChangeRun {
    fn new() -> Self {
        Self::lane(false)
    }
    fn lane(mechanical: bool) -> Self {
        let f = resumed_pr(mechanical);
        let prior = baseline_rows(f.spec.id());
        let a = message(&prior, PendingChoice::Change);
        Self {
            checkout: RefCell::new(Checkout::ready(&f.branch(), H)),
            f,
            diff: RefCell::new(paths(&[FIX_PATH])),
            ancestor: Cell::new(true),
            prior,
            rows: RefCell::new(vec![]),
            sessions: queue(vec![Session::good(F1)]),
            requests: RefCell::new(vec![]),
            views: queue(vec![
                Ok(pr(PrState::Open, H, None)),
                Ok(pr(PrState::Open, H, None)),
                Ok(pr(PrState::Merged, F1, Some(M))),
            ]),
            initial_absent: false,
            lost_job: false,
            reran: Cell::new(false),
            initial: pr(PrState::Open, H, None),
            remote: RefCell::new(pr(PrState::Open, H, None)),
            pr_reads: Cell::new(0),
            deliveries: RefCell::new(vec![(1, vec![a])]),
            answer_errors: Cell::new(0),
            answer_reads: Cell::new(0),
            checkout_at_read: queue(vec![]),
            time: Cell::new(10_000),
            statuses: vec![],
            pr_number: 13,
            args: RefCell::new(vec![]),
            commits: RefCell::new(vec![]),
            end_error: false,
            packs: false,
            huge_pack: false,
            merge_wait: None,
            dynamic_second: Cell::new(false),
            second_pr_after: Cell::new(usize::MAX),
            caps: Caps { ci: 2, review: 2 },
            with_answers: true,
            notices: RefCell::new(vec![]),
        }
    }
    fn run(&self) -> Result<ItemRun, Refusal> {
        let f = &self.f;
        let run = RunPorts::new(f, f, f, f, self, self, self);
        let green = GreenPorts::new(&run, self);
        let pr_ports = PrPorts::new(&green, self, self, self);
        let journal = JournalPorts::new(&pr_ports, self, self, self, self);
        let probe = Probe {
            f,
            result: Ok(None),
        };
        let resume = ResumePorts::new(&journal, &probe);
        let mut ports = FixPorts::new(&resume, self, self, self)
            .with_caps(self.caps)
            .with_notifier(self);
        if self.with_answers {
            ports = ports.with_answers(self, "p1");
        }
        if self.packs {
            ports = ports.with_packs(self, &Packs);
        }
        if self.lost_job {
            ports = ports
                .with_github_ci(self, self)
                .with_actions_runs(self)
                .with_actions_rerun(self);
        }
        if let Some(minutes) = self.merge_wait {
            ports = ports.with_merge_wait(minutes);
        }
        run_with_fixes(
            "/work/project",
            f.spec.id(),
            "main",
            Duration::from_secs(3),
            Duration::from_secs(30),
            &ports,
            &mut |s| f.call(s),
        )
    }
    fn calls(&self) -> Vec<String> {
        self.f.calls()
    }
    fn lines(&self) -> Vec<String> {
        self.calls()
            .into_iter()
            .filter(|s| {
                s.starts_with("shipmaster") || s.starts_with("Why:") || s.starts_with("Next:")
            })
            .collect()
    }
    fn starts(&self) -> Vec<AttemptStart> {
        self.rows
            .borrow()
            .iter()
            .filter_map(|r| {
                if let JournalRow::Start(s) = r {
                    Some(s.clone())
                } else {
                    None
                }
            })
            .collect()
    }
    fn ends(&self) -> Vec<AttemptEnd> {
        self.rows
            .borrow()
            .iter()
            .filter_map(|r| {
                if let JournalRow::End(e) = r {
                    Some(e.clone())
                } else {
                    None
                }
            })
            .collect()
    }
    fn waits(&self) -> usize {
        self.calls()
            .iter()
            .filter(|s| s.starts_with("shipmaster: waiting for your merge"))
            .count()
    }
    fn all_rows(&self) -> Vec<JournalRow> {
        self.prior
            .iter()
            .chain(self.rows.borrow().iter())
            .cloned()
            .collect()
    }
    fn session(
        &self,
        index: usize,
        reason: FixReason,
        round: u8,
        head: &str,
        answer: Option<&PendingAnswer>,
    ) {
        let requests = self.requests.borrow();
        let req = requests
            .get(index)
            .unwrap_or_else(|| panic!("missing session {index}: {:?}", self.lines()));
        assert_eq!(req.phase(), Phase::Fix);
        let number = if reason == FixReason::Change {
            format!("change round {round}")
        } else {
            format!(
                "{} round {round} of {}",
                reason.name(),
                if reason == FixReason::Ci {
                    self.caps.ci
                } else {
                    self.caps.review
                }
            )
        };
        assert!(req.prompt().contains(&number), "{}", req.prompt());
        assert!(
            self.lines().contains(&format!(
                "shipmaster: fix started: claude ({number}) at {head}"
            )),
            "{:?}",
            self.lines()
        );
        let s = &self.starts()[index];
        assert_eq!(s.fix(), Some((reason, sha(head))));
        assert_eq!(
            s.lock(),
            (self.f.spec.lane() == Lane::Behavior).then_some(LOCK)
        );
        assert_eq!(
            s.answer(),
            answer.map(|a| AnswerRef::new(a.at(), a.choice(), a.note().is_some()))
        );
        assert_eq!(
            req.input().map(str::to_owned),
            answer.and_then(|a| a.note()).map(PendingNote::block)
        );
    }
}
impl VcsRead for ChangeRun {
    fn root(&self) -> Result<PathBuf, ToolError> {
        self.f.root()
    }
    fn current_branch(&self) -> Result<String, ToolError> {
        self.f.call("git:branch");
        let c = self.checkout.borrow();
        if let Some(e) = &c.error {
            return Err(e.clone());
        }
        Ok(c.branch.clone())
    }
    fn branch_exists(&self, name: &str) -> Result<bool, ToolError> {
        self.f.branch_exists(name)
    }
    fn changed_paths(&self) -> Result<Vec<String>, ToolError> {
        self.f.call("git:tree");
        Ok(self.checkout.borrow().dirty.clone())
    }
    fn changed_since(&self, base: &str) -> Result<Vec<String>, ToolError> {
        self.f.changed_since(base)
    }
    fn is_committed(&self, path: &str) -> Result<bool, ToolError> {
        self.f.is_committed(path)
    }
}
impl VcsHistory for ChangeRun {
    fn head(&self) -> Result<String, ToolError> {
        self.f.call("git:head");
        let c = self.checkout.borrow();
        if let Some(e) = &c.error {
            return Err(e.clone());
        }
        Ok(c.head.clone())
    }
    fn contains(&self, commit: &str) -> Result<bool, ToolError> {
        self.f.call(&format!("git:contains:{commit}"));
        Ok(self.ancestor.get())
    }
    fn changed_by_head(&self) -> Result<Vec<String>, ToolError> {
        self.f.changed_by_head()
    }
}
impl VcsWrite for ChangeRun {
    fn create_branch(&self, _: &str) -> Result<(), ToolError> {
        panic!("must resume")
    }
    fn stage_all(&self) -> Result<(), ToolError> {
        self.f.call("git:stage");
        Ok(())
    }
    fn commit(&self, msg: &str) -> Result<(), ToolError> {
        self.f.call(&format!("commit:{msg}"));
        self.commits.borrow_mut().push(msg.into());
        let mut c = self.checkout.borrow_mut();
        c.head = F1.into();
        *self.diff.borrow_mut() = c.dirty.clone();
        c.dirty.clear();
        Ok(())
    }
}
impl AgentRunner for ChangeRun {
    fn run(&self, request: &SessionRequest) -> Result<SessionEnd, ToolError> {
        self.f.call("session");
        self.requests.borrow_mut().push(request.clone());
        let s = pop(&self.sessions);
        let mut c = self.checkout.borrow_mut();
        c.head = s.head.into();
        if let Some(b) = s.branch {
            c.branch = b.into();
        }
        c.dirty = s.dirty;
        *self.diff.borrow_mut() = s.diff;
        self.ancestor.set(s.ancestor);
        if s.git_error {
            c.error = Some(fail("git symbolic-ref", "cannot read checkout"));
        }
        s.end
    }
}
impl Hosting for ChangeRun {
    fn pull_request(&self, branch: &str) -> Result<Option<PullRequest>, ToolError> {
        assert_eq!(branch, self.f.branch());
        self.f.call("pr:branch");
        if self.initial_absent && self.args.borrow().is_empty() {
            return Ok(None);
        }
        Ok(Some(if self.args.borrow().is_empty() {
            self.initial.clone()
        } else {
            self.remote.borrow().clone()
        }))
    }
    fn pull_request_number(&self, number: u64) -> Result<PullRequest, ToolError> {
        assert_eq!(number, 13);
        self.f.call("pr:number");
        let n = self.pr_reads.get() + 1;
        self.pr_reads.set(n);
        if self
            .checkout_at_read
            .borrow()
            .front()
            .is_some_and(|(at, _)| *at == n)
        {
            *self.checkout.borrow_mut() = pop(&self.checkout_at_read).1;
        }
        self.views
            .borrow_mut()
            .pop_front()
            .unwrap_or_else(|| Ok(pr(PrState::Merged, &self.checkout.borrow().head, Some(M))))
    }
    fn statuses(&self, head: &Sha) -> Result<Vec<CommitStatus>, ToolError> {
        self.f.call(&format!("statuses:{}", head.as_str()));
        Ok(self
            .statuses
            .iter()
            .find(|(h, _)| *h == head.as_str())
            .map_or_else(good, |(_, v)| v.clone()))
    }
}
impl ShipcraftPr for ChangeRun {
    fn pr(&self, title: &str, body: &str) -> Result<(), ToolError> {
        self.f.call("push");
        self.args.borrow_mut().push((title.into(), body.into()));
        *self.remote.borrow_mut() = PullRequest::new(
            if self.args.borrow().len() >= self.second_pr_after.get() {
                14
            } else {
                self.pr_number
            },
            PrState::Open,
            sha(&self.checkout.borrow().head),
            None,
            U,
        );
        Ok(())
    }
}
impl Clock for ChangeRun {
    fn sleep(&self, d: Duration) {
        self.f.call("sleep");
        self.time.set(self.time.get() + d.as_millis() as u64);
        assert!(self.pr_reads.get() < 30, "wait did not end");
    }
}
impl WallClock for ChangeRun {
    fn now(&self) -> Timestamp {
        let n = self.time.get() + 1;
        self.time.set(n);
        t(n)
    }
}
impl VcsDirs for ChangeRun {
    fn git_dir(&self) -> Result<PathBuf, ToolError> {
        Ok(GIT_DIR.into())
    }
    fn common_dir(&self) -> Result<PathBuf, ToolError> {
        Ok(COMMON.into())
    }
}
impl RunLock for ChangeRun {
    fn acquire(&self, _: &Path, _: &str, _: Timestamp) -> Result<Option<RunHolder>, ToolError> {
        Ok(None)
    }
    fn release(&self) {
        self.f.call("release");
    }
}
impl Journal for ChangeRun {
    fn open(&self, _: &Path) -> Result<JournalRead, ToolError> {
        Ok(JournalRead::new(JOURNAL, self.prior.clone(), vec![]))
    }
    fn append(&self, row: &JournalRow) -> Result<(), ToolError> {
        self.f.call(if matches!(row, JournalRow::Start(_)) {
            "row:start"
        } else {
            "row:end"
        });
        if self.end_error && matches!(row, JournalRow::End(_)) {
            return Err(fail("journal append", "disk full"));
        }
        self.rows.borrow_mut().push(row.clone());
        Ok(())
    }
}
impl ShipcraftFix for ChangeRun {
    fn ci_record(
        &self,
        _: &Path,
        _: &Path,
        _: &str,
        _: &Sha,
    ) -> Result<Option<CiRecord>, ToolError> {
        self.f.call("ci:evidence");
        Ok(Some(record()))
    }
    fn protected(&self, names: &[String]) -> Result<Vec<String>, ToolError> {
        Ok(names
            .iter()
            .filter(|p| {
                p.starts_with(".shipcraft/") || *p == ".shipcraft.toml" || p.contains("/tests/")
            })
            .cloned()
            .collect())
    }
}
impl ReviewNotes for ChangeRun {
    fn blocking_review(&self, _: u64, head: &Sha) -> Result<Option<String>, ToolError> {
        self.f.call("review:evidence");
        Ok(Some(comment().replace(H, head.as_str())))
    }
}
impl VcsRange for ChangeRun {
    fn changed_from(&self, from: &Sha) -> Result<Vec<String>, ToolError> {
        self.f.call(&format!("git:range:{}", from.as_str()));
        Ok(self.diff.borrow().clone())
    }
}
impl PendingAnswerStore for ChangeRun {
    fn answers(&self) -> Result<Vec<PendingAnswer>, ToolError> {
        self.f.call("answers");
        self.answer_reads.set(self.answer_reads.get() + 1);
        if self.answer_errors.get() > 0 {
            self.answer_errors.set(self.answer_errors.get() - 1);
            return Err(fail("answers", "bad\t\x07\nfile"));
        }
        if self.dynamic_second.get() && self.pr_reads.get() >= 2 {
            let last = self.rows.borrow().iter().find_map(|r| {
                if let JournalRow::End(e) = r {
                    Some(e.at())
                } else {
                    None
                }
            });
            let mut deliveries = self.deliveries.borrow_mut();
            let a = &deliveries[1].1[0];
            if a.at_row() != last {
                deliveries[1].1[0] = PendingAnswer::new(
                    a.id(),
                    last,
                    a.choice(),
                    t(self.time.get().saturating_sub(1)),
                )
                .with_note(a.note().unwrap().clone());
            }
        }
        Ok(self
            .deliveries
            .borrow()
            .iter()
            .rev()
            .find(|(at, _)| self.pr_reads.get() >= *at)
            .map_or_else(Vec::new, |(_, v)| v.clone()))
    }
    fn append(&self, _: &PendingAnswer) -> Result<(), ToolError> {
        panic!("run reads answers only")
    }
}
impl Notifier for ChangeRun {
    fn notify(&self, n: &Notice) -> Result<(), ToolError> {
        self.notices.borrow_mut().push(n.clone());
        Ok(())
    }
}
impl PackFiles for ChangeRun {
    fn text(&self, p: &str) -> Result<Option<String>, ToolError> {
        if self.huge_pack && p == "AGENTS.md" {
            Ok(Some("x".repeat(PACK_MAX_BYTES + 1)))
        } else {
            Packs.text(p)
        }
    }
    fn env_names(&self) -> Result<Vec<String>, ToolError> {
        Ok(vec![])
    }
}
fn ordered(calls: &[String], needles: &[&str]) {
    let mut from = 0;
    for needle in needles {
        let at = calls[from..]
            .iter()
            .position(|s| s.starts_with(needle))
            .unwrap_or_else(|| panic!("missing {needle:?} after {from}: {calls:#?}"));
        from += at + 1;
    }
}
// Execute every table row, even while RED, and preserve their individual diagnostics.
fn cases<T: std::fmt::Debug>(rows: impl IntoIterator<Item = T>, test: impl Fn(T)) {
    let mut failures = vec![];
    for row in rows {
        let label = format!("{row:?}");
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| test(row))).is_err() {
            failures.push(label);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

fn run_with_dynamic_second_answer(r: &ChangeRun) -> Result<ItemRun, Refusal> {
    r.dynamic_second.set(true);
    r.run()
}
fn run_with_second_pr(r: &ChangeRun, following_fix: bool) -> Result<ItemRun, Refusal> {
    if following_fix {
        r.second_pr_after.set(2);
    }
    r.run()
}

impl CiConfig for ChangeRun {
    fn ci_mode(&self, _base: &str) -> Result<CiMode, ToolError> {
        Ok(CiMode::Recheck(vec!["suite".into()]))
    }
}
impl GithubChecks for ChangeRun {
    fn check_runs(&self, head: &Sha, name: &str) -> Result<Vec<CheckRun>, ToolError> {
        Ok(vec![CheckRun::new(
            name,
            if *head == sha(H) && !self.reran.get() {
                StatusState::Failure
            } else {
                StatusState::Success
            },
            Some(4242),
            "https://github.com/o/r/actions/runs/4242/job/301",
        )])
    }
    fn failed_log(&self, _: u64, _: &Path, _: &str) -> Result<(), ToolError> {
        panic!("a lost runner needs no code fix")
    }
}
impl ActionsRuns for ChangeRun {
    fn attempt(&self, run: u64) -> Result<ActionsAttempt, ToolError> {
        self.f.call("actions:attempt");
        let jobs = if self.reran.get() {
            vec![ActionsJob::new(
                "suite",
                Some("success"),
                true,
                t(0),
                Some(t(20)),
            )]
        } else {
            vec![
                ActionsJob::new("test-macos", Some("cancelled"), false, t(0), Some(t(15))),
                ActionsJob::new("suite", Some("failure"), true, t(15), Some(t(20))),
            ]
        };
        Ok(ActionsAttempt::new(
            run,
            if self.reran.get() { 3 } else { 2 },
            sha(H),
            Some(if self.reran.get() {
                "success"
            } else {
                "failure"
            }),
            jobs,
        ))
    }
}
impl ActionsRerun for ChangeRun {
    fn rerun_failed(&self, _: u64) -> Result<(), ToolError> {
        self.f.call("actions:rerun");
        self.reran.set(true);
        Ok(())
    }
}
