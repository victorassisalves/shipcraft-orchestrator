#![allow(dead_code)] // Existing item 136 harness, copied so its locked tests stay unchanged.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_core::*;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::time::Duration;
const PATH: &str = "docs/items/item-901-readme-word.md";
const BRANCH: &str = "item/901-readme-word";
const LOCK: &str = ".shipcraft/locks/66a3beb6a1da.json";
const TEST: &str = "crates/x/tests/a.rs";
const GREEN_BRIEF: &str = include_str!("fixtures/brief-green.md");
const R: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const H: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const BRIEF: &str = include_str!("fixtures/brief-red.md");
fn paths(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| (*s).into()).collect()
}
fn codex() -> Role {
    Role {
        agent: "codex".into(),
        model: Some("gpt-6.1-sol".into()),
        effort: Some("medium".into()),
    }
}
fn claude() -> Role {
    Role {
        agent: "claude".into(),
        model: None,
        effort: None,
    }
}
fn pop<T>(q: &RefCell<VecDeque<T>>) -> T {
    q.borrow_mut()
        .pop_front()
        .expect("unexpected extra port call")
}
fn queue<T>(v: Vec<T>) -> RefCell<VecDeque<T>> {
    RefCell::new(v.into())
}
struct Fake {
    calls: RefCell<Vec<String>>,
    roles: Result<Option<Roles>, ToolError>,
    spec: ItemSpec,
    status: RefCell<VecDeque<Result<ProjectStatus, ToolError>>>,
    root: Result<PathBuf, ToolError>,
    branches: RefCell<VecDeque<String>>,
    dirty: RefCell<VecDeque<Vec<String>>>,
    committed: RefCell<VecDeque<Vec<String>>>,
    exists: bool,
    item_committed: bool,
    old_lock: bool,
    brief: Option<String>,
    create: Result<(), ToolError>,
    sessions: RefCell<VecDeque<Result<SessionEnd, ToolError>>>,
    green_brief: RefCell<VecDeque<Option<String>>>,
    heads: RefCell<VecDeque<Result<String, ToolError>>>,
    ancestor: RefCell<VecDeque<bool>>,
    head_paths: Vec<String>,
    lock_committed: bool,
    red: Result<String, ToolError>,
    commits: RefCell<VecDeque<Result<(), ToolError>>>,
    requests: RefCell<Vec<SessionRequest>>,
    pr_end: RefCell<VecDeque<Result<(), ToolError>>>,
    lookup: RefCell<VecDeque<Result<Option<PullRequest>, ToolError>>>,
    statuses: RefCell<VecDeque<Result<Vec<CommitStatus>, ToolError>>>,
    views: RefCell<VecDeque<Result<PullRequest, ToolError>>>,
    pr_args: RefCell<Vec<(String, String)>>,
}
impl Fake {
    fn new() -> Self {
        Self {
            calls: RefCell::new(vec![]),
            roles: Ok(Some(Roles {
                red: Some(codex()),
                green: Some(claude()),
                review: Some(codex()),
            })),
            spec: ItemSpec::new("901", "Fix a word", Lane::Mechanical, None).with_path(PATH),
            status: queue(vec![
                Ok(ProjectStatus::new("main", &[])),
                Ok(ProjectStatus::new(BRANCH, &[])),
            ]),
            root: Ok(PathBuf::from("/work/project")),
            branches: queue(vec!["main".into(), BRANCH.into()]),
            dirty: queue(vec![vec![], vec![]]),
            committed: queue(vec![paths(&["README.md"])]),
            exists: false,
            item_committed: true,
            old_lock: false,
            brief: None,
            create: Ok(()),
            sessions: queue(vec![Ok(SessionEnd::new(Some(0), false))]),
            green_brief: queue(vec![None; 16]),
            heads: queue(vec![Ok(R.into()), Ok(H.into()), Ok(H.into())]),
            ancestor: queue(vec![true; 16]),
            head_paths: paths(&[LOCK]),
            lock_committed: true,
            red: Ok(LOCK.into()),
            commits: queue(vec![Ok(()), Ok(())]),
            requests: RefCell::new(vec![]),
            pr_end: queue(vec![Ok(()); 16]),
            lookup: queue(vec![Ok(Some(pr(PrState::Open, H, None)))]),
            statuses: queue(vec![Ok(good()); 16]),
            views: queue(vec![
                Ok(pr(PrState::Open, H, None)),
                Ok(pr(PrState::Merged, H, Some(M))),
            ]),
            pr_args: RefCell::new(vec![]),
        }
    }
    fn branch(&self) -> String {
        if self.spec.id() == "002" {
            "item/002-rounds-and-sha".into()
        } else {
            BRANCH.into()
        }
    }
    fn item_run(&self) -> (Result<ItemRun, Refusal>, Vec<String>) {
        let run = RunPorts::new(self, self, self, self, self, self, self);
        let green = GreenPorts::new(&run, self);
        let ports = PrPorts::new(&green, self, self, self);
        let mut progress = vec![];
        let result = run_item(
            "/work/project",
            self.spec.id(),
            "main",
            Duration::from_secs(3),
            Duration::from_secs(30),
            &ports,
            &mut |s| {
                self.call(s);
                progress.push(s.into());
            },
        );
        (result, progress)
    }
    fn red_run(&self) -> (Result<RedRun, Refusal>, Vec<String>) {
        let ports = RunPorts::new(self, self, self, self, self, self, self);
        let mut progress = vec![];
        let result = run_red(
            "/work/project",
            self.spec.id(),
            "main",
            Duration::from_secs(3),
            &ports,
            &mut |s| {
                self.call(s);
                progress.push(s.into());
            },
        );
        (result, progress)
    }
    fn files(&mut self) {
        self.heads = queue(vec![Ok(R.into()), Ok(R.into()), Ok(H.into())]);
        self.dirty = queue(vec![vec![], paths(&["README.md"]), vec![]]);
        self.committed = queue(vec![vec![]]);
    }
    fn call(&self, s: &str) {
        self.calls.borrow_mut().push(s.into());
    }
    fn calls(&self) -> Vec<String> {
        self.calls.borrow().clone()
    }
    fn pr_run(&self) -> (Result<PrRun, Refusal>, Vec<String>) {
        let ports = RunPorts::new(self, self, self, self, self, self, self);
        let green = GreenPorts::new(&ports, self);
        let pr = PrPorts::new(&green, self, self, self);
        let mut progress = vec![];
        let result = run_pr(
            "/work/project",
            self.spec.id(),
            "main",
            Duration::from_secs(3),
            Duration::from_secs(30),
            &pr,
            &mut |s| {
                self.call(s);
                progress.push(s.into());
            },
        );
        (result, progress)
    }
    fn nothing(&mut self) {
        self.heads = queue(vec![Ok(R.into()), Ok(R.into())]);
    }
    fn green_end(&mut self, end: Result<SessionEnd, ToolError>) {
        self.sessions = queue(vec![end]);
    }
    fn count(&self, name: &str) -> usize {
        self.calls().iter().filter(|s| s.as_str() == name).count()
    }
}
impl ShipcraftRead for Fake {
    fn roles(&self) -> Result<Option<Roles>, ToolError> {
        self.call("roles");
        self.roles.clone()
    }
    fn status(&self) -> Result<ProjectStatus, ToolError> {
        self.call("status");
        pop(&self.status)
    }
}
impl ItemSource for Fake {
    fn load(&self, item: &str) -> Result<ItemSpec, ItemError> {
        assert_eq!(item, self.spec.id());
        self.call("load");
        Ok(self.spec.clone())
    }
}
impl ShipcraftBriefs for Fake {
    fn brief(&self, phase: Phase) -> Result<Option<String>, ToolError> {
        self.call(&format!("brief:{phase:?}"));
        Ok(if phase == Phase::Red {
            self.brief.clone()
        } else {
            pop(&self.green_brief)
        })
    }
}
impl ShipcraftRed for Fake {
    fn red(&self) -> Result<String, ToolError> {
        self.call("red");
        self.red.clone()
    }
}
impl VcsRead for Fake {
    fn root(&self) -> Result<PathBuf, ToolError> {
        self.call("root");
        self.root.clone()
    }
    fn current_branch(&self) -> Result<String, ToolError> {
        self.call("current_branch");
        Ok(if self.branches.borrow().len() == 1 {
            self.branches.borrow().front().unwrap().clone()
        } else {
            pop(&self.branches)
        })
    }
    fn branch_exists(&self, name: &str) -> Result<bool, ToolError> {
        assert_eq!(name, self.branch());
        self.call("branch_exists");
        Ok(self.exists)
    }
    fn changed_paths(&self) -> Result<Vec<String>, ToolError> {
        self.call("changed_paths");
        Ok(pop(&self.dirty))
    }
    fn changed_since(&self, base: &str) -> Result<Vec<String>, ToolError> {
        assert_eq!(base, "main");
        self.call("changed_since");
        Ok(pop(&self.committed))
    }
    fn is_committed(&self, path: &str) -> Result<bool, ToolError> {
        self.call(&format!("is_committed:{path}"));
        Ok(if Some(path) == self.spec.path() {
            self.item_committed
        } else if path == LOCK {
            self.lock_committed
        } else {
            self.old_lock
        })
    }
}
impl VcsWrite for Fake {
    fn create_branch(&self, name: &str) -> Result<(), ToolError> {
        assert_eq!(name, self.branch());
        self.call("create_branch");
        self.create.clone()
    }
    fn stage_all(&self) -> Result<(), ToolError> {
        self.call("stage_all");
        Ok(())
    }
    fn commit(&self, message: &str) -> Result<(), ToolError> {
        self.call(&format!("commit:{message}"));
        pop(&self.commits)
    }
}
impl AgentRunner for Fake {
    fn run(&self, req: &SessionRequest) -> Result<SessionEnd, ToolError> {
        self.call("run");
        self.requests.borrow_mut().push(req.clone());
        pop(&self.sessions)
    }
}

impl VcsHistory for Fake {
    fn head(&self) -> Result<String, ToolError> {
        self.call("head");
        repeat_head(&self.heads)
    }
    fn contains(&self, commit: &str) -> Result<bool, ToolError> {
        self.call(&format!("contains:{commit}"));
        Ok(pop(&self.ancestor))
    }
    fn changed_by_head(&self) -> Result<Vec<String>, ToolError> {
        self.call("changed_by_head");
        Ok(self.head_paths.clone())
    }
}

const U: &str = "https://github.com/victorassisalves/shipcraft-orchestrator/pull/13";
const M: &str = "042d9f72856b2055767864d16ee947dea750d7c3";
const C: &str = "shipcraft refused: PR #8 is not ready: review requested changes\nWhy: merging requires green CI and review on the latest PR commit\nNext: fix what the layer reported, commit and run shipcraft pr again";
fn sha(s: &str) -> Sha {
    Sha::parse(s).unwrap()
}
fn pr(state: PrState, head: &str, merge: Option<&str>) -> PullRequest {
    PullRequest::new(13, state, sha(head), merge.map(sha), U)
}
fn good() -> Vec<CommitStatus> {
    vec![
        CommitStatus::new(
            "shipcraft/ci",
            StatusState::Success,
            "on this machine: CI passed",
        ),
        CommitStatus::new(
            "shipcraft/review",
            StatusState::Success,
            "on this machine: APPROVE, Blocking 0 (codex)",
        ),
    ]
}
fn refused() -> ToolError {
    ToolError::Refused(Refusal::verbatim(C).unwrap())
}
fn fail(what: &str, detail: &str) -> ToolError {
    ToolError::Failed {
        what: what.into(),
        detail: detail.into(),
    }
}
impl ShipcraftPr for Fake {
    fn pr(&self, title: &str, body: &str) -> Result<(), ToolError> {
        self.call("pr");
        self.pr_args.borrow_mut().push((title.into(), body.into()));
        pop(&self.pr_end)
    }
}
impl Hosting for Fake {
    fn pull_request(&self, branch: &str) -> Result<Option<PullRequest>, ToolError> {
        assert_eq!(branch, self.branch());
        self.call("pull_request");
        pop(&self.lookup)
    }
    fn statuses(&self, commit: &Sha) -> Result<Vec<CommitStatus>, ToolError> {
        self.call(&format!("statuses:{}", commit.as_str()));
        pop(&self.statuses)
    }
    fn pull_request_number(&self, n: u64) -> Result<PullRequest, ToolError> {
        assert_eq!(n, 13);
        self.call("pull_request_number");
        pop(&self.views)
    }
}
impl Clock for Fake {
    fn sleep(&self, d: Duration) {
        assert_eq!(d, Duration::from_secs(30));
        self.call("sleep");
    }
}
fn recovery() -> String {
    format!(
        "set aside the session's files (git stash push --include-untracked), then git switch main && git branch -D {BRANCH} to start over (this drops any commit on {BRANCH}), or finish the item by hand on {BRANCH}"
    )
}
fn lane_next() -> String {
    format!(
        "set aside the session's files (git stash push --include-untracked), then git switch main && git branch -D {BRANCH}, move the item to the behavior lane (drop its Lane: mechanical line, add a ## Frozen interface section, commit it on main) and run {me} run again",
        me = me!()
    )
}
fn prefix() -> Vec<String> {
    paths(&[
        concat!(me!(), ": item 901: Fix a word"),
        &format!("{me}: branch {BRANCH} created from main", me = me!()),
        concat!(
            me!(),
            ": mechanical lane: no RED and no lock; the green session makes the change"
        ),
        concat!(me!(), ": green started: claude"),
        concat!(me!(), ": green ended: exit 0"),
        concat!(me!(), ": green committed: mechanical change, no lock"),
    ])
}
fn expected() -> Vec<String> {
    let mut p = prefix();
    p.extend(paths(&[
        concat!(me!(), ": shipcraft pr started: chore: item 901, Fix a word"),
        concat!(me!(), ": shipcraft pr ended: exit 0"),
        &format!("{me}: pr #13 {U} at {H}", me = me!()),
        &format!("{me}: ci passed at {H}: on this machine: CI passed", me = me!()),
        &format!("{me}: review approved at {H}: on this machine: APPROVE, Blocking 0 (codex)", me = me!()),
        &format!("{me}: waiting for your merge of PR #13 (shipcraft merge 13, or the button on {U}); {me} never merges", me = me!()),
        &format!("{me}: merged {M}", me = me!()),
        concat!(me!(), ": done: item 901"),
    ]));
    p
}
fn err(f: &Fake, what: &str, why: &str, next: &str, label: &str) -> Vec<String> {
    let (r, p) = f.item_run();
    assert_eq!(
        r.unwrap_err(),
        Refusal::new(me!(), what, why, next),
        "{label}"
    );
    p
}
fn count(f: &Fake, names: &[(&str, usize)], label: &str) {
    for &(name, n) in names {
        assert_eq!(f.count(name), n, "{label}: {name}");
    }
}
fn no_write(f: &Fake, label: &str) {
    count(
        f,
        &[
            ("stage_all", 0),
            ("commit:chore: mechanical change for item 901", 0),
            ("pr", 0),
        ],
        label,
    );
}
fn at(calls: &[String], name: &str, occurrence: usize) -> usize {
    calls
        .iter()
        .enumerate()
        .filter(|(_, s)| s.as_str() == name)
        .nth(occurrence)
        .unwrap()
        .0
}
fn behavior(n: usize) -> Fake {
    let mut f = Fake::new();
    let branch = "item/002-rounds-and-sha";
    f.spec = ItemSpec::new("002", "A title", Lane::Behavior, Some("fn run();"))
        .with_path("docs/items/item-002-rounds-and-sha.md");
    f.brief = Some(BRIEF.into());
    f.green_brief = queue(vec![Some(GREEN_BRIEF.into()); 16]);
    f.branches = queue(vec!["main".into(), branch.into(), branch.into()]);
    f.status = queue(vec![
        Ok(ProjectStatus::new("main", &[])),
        Ok(ProjectStatus::new(branch, &[LOCK])),
        Ok(ProjectStatus::new(branch, &[])),
    ]);
    f.dirty = queue(vec![vec![], paths(&[TEST]), vec![], vec![]]);
    f.committed = queue(vec![vec![], paths(&[LOCK, TEST])]);
    f.sessions = queue(vec![
        Ok(SessionEnd::new(Some(0), false)),
        Ok(SessionEnd::new(Some(0), false)),
    ]);
    if n == 1 {
        f.nothing();
    }
    if n == 2 {
        f.pr_end = queue(vec![Err(refused())]);
        let review = CommitStatus::new(
            "shipcraft/review",
            StatusState::Failure,
            "on this machine: CHANGES REQUESTED, Blocking 1 (codex)",
        );
        f.statuses = queue(vec![Ok(vec![good()[0].clone(), review])]);
    }
    f
}
// New ports share the eleven-port fake's ordered call log. Record rows separately so
// expected values never depend on the adapter's JSON formatting.
const GIT_DIR: &str = "/work/project/.git/worktrees/wt";
const COMMON: &str = "/work/project/.git";
const JOURNAL: &str = "/work/project/.git/orq/journal.jsonl";
const RUN_LOCK: &str = "/work/project/.git/worktrees/wt/orq/run.lock";
fn t(n: u64) -> Timestamp {
    Timestamp::from_unix_millis(1796565787119 + n)
}
fn session() -> SessionEnd {
    SessionEnd::new(Some(0), false)
        .with_session_id("s-1")
        .with_tokens(Tokens::new(1, 2, 3, 4, 5))
        .with_cost_usd(0.25)
}
fn mechanical() -> Fake {
    let mut f = Fake::new();
    f.green_end(Ok(session()));
    f
}
struct JournalFake<'a> {
    f: &'a Fake,
    dirs: Result<PathBuf, ToolError>,
    holder: Result<Option<RunHolder>, ToolError>,
    read: Result<JournalRead, ToolError>,
    rows: RefCell<Vec<JournalRow>>,
    merged: RefCell<Vec<ItemRun>>,
    times: std::cell::Cell<u64>,
    append_error: Option<usize>,
    append_detail: &'static str,
}
impl<'a> JournalFake<'a> {
    fn new(f: &'a Fake) -> Self {
        Self {
            f,
            dirs: Ok(GIT_DIR.into()),
            holder: Ok(None),
            read: Ok(JournalRead::new(
                JOURNAL,
                if f.branches.borrow().front().is_some_and(|b| b != "main") {
                    baseline_rows(f.spec.id())
                } else {
                    vec![]
                },
                vec![],
            )),
            rows: RefCell::new(vec![]),
            merged: RefCell::new(vec![]),
            times: std::cell::Cell::new(0),
            append_error: None,
            append_detail: "cannot write X: No space left on device (os error 28)",
        }
    }
    fn run(&self) -> (Result<ItemRun, Refusal>, Vec<String>) {
        let run = RunPorts::new(self.f, self.f, self.f, self.f, self.f, self.f, self.f);
        let green = GreenPorts::new(&run, self.f);
        let pr = PrPorts::new(&green, self.f, self.f, self.f);
        let ports = JournalPorts::new(&pr, self, self, self, self);
        let mut p = vec![];
        let r = run_journaled(
            "/work/project",
            self.f.spec.id(),
            "main",
            Duration::from_secs(3),
            Duration::from_secs(30),
            &ports,
            &mut |s| {
                self.f.call(s);
                p.push(s.into());
            },
        );
        (r, p)
    }
    fn new_calls(&self) -> Vec<String> {
        self.f
            .calls()
            .into_iter()
            .filter(|s| s.starts_with("journal:"))
            .collect()
    }
    fn released(&self) {
        assert_eq!(
            self.f.calls().last().map(String::as_str),
            Some("journal:release")
        );
        assert_eq!(self.f.count("journal:release"), 1);
    }
}
impl VcsDirs for JournalFake<'_> {
    fn git_dir(&self) -> Result<PathBuf, ToolError> {
        self.f.call("journal:git_dir");
        self.dirs.clone()
    }
    fn common_dir(&self) -> Result<PathBuf, ToolError> {
        self.f.call("journal:common_dir");
        Ok(COMMON.into())
    }
}
impl WallClock for JournalFake<'_> {
    fn now(&self) -> Timestamp {
        self.f.call("journal:now");
        let n = self.times.get() + 1;
        self.times.set(n);
        t(n)
    }
}
impl RunLock for JournalFake<'_> {
    fn acquire(
        &self,
        git_dir: &std::path::Path,
        item: &str,
        since: Timestamp,
    ) -> Result<Option<RunHolder>, ToolError> {
        assert_eq!(git_dir, std::path::Path::new(GIT_DIR));
        assert_eq!(item, self.f.spec.id());
        assert_eq!(since, t(1));
        self.f.call("journal:acquire");
        self.holder.clone()
    }
    fn release(&self) {
        self.f.call("journal:release");
    }
}
impl Journal for JournalFake<'_> {
    fn append_merge(&self, run: &ItemRun) -> Result<(), ToolError> {
        self.f.call("journal:merge");
        self.merged.borrow_mut().push(run.clone());
        Ok(())
    }

    fn open(&self, dir: &std::path::Path) -> Result<JournalRead, ToolError> {
        assert_eq!(dir, std::path::Path::new(COMMON));
        self.f.call("journal:open");
        self.read.clone()
    }
    fn append(&self, row: &JournalRow) -> Result<(), ToolError> {
        let n = self.rows.borrow().len();
        self.f.call(&format!("journal:append:{n}"));
        self.rows.borrow_mut().push(row.clone());
        if self.append_error == Some(n) {
            Err(fail("journal append", self.append_detail))
        } else {
            Ok(())
        }
    }
}
fn same_result(a: Result<ItemRun, Refusal>, b: Result<ItemRun, Refusal>) {
    match (a, b) {
        (Ok(a), Ok(b)) => {
            assert_eq!(a.item(), b.item());
            assert_eq!(a.branch(), b.branch());
            assert_eq!(a.lock(), b.lock());
            assert_eq!(a.number(), b.number());
            assert_eq!(a.url(), b.url());
            assert_eq!(a.head(), b.head());
            assert_eq!(a.merge_commit(), b.merge_commit());
        }
        (Err(a), Err(b)) => assert_eq!(a, b),
        (a, b) => panic!("journaled {a:?}, twin {b:?}"),
    }
}
fn twin(j: &JournalFake<'_>, old: &Fake) -> Vec<String> {
    let (r, p) = j.run();
    let (old_r, old_p) = old.item_run();
    same_result(r, old_r);
    assert_eq!(p, old_p);
    let calls: Vec<_> =
        j.f.calls()
            .into_iter()
            .filter(|s| !s.starts_with("journal:"))
            .collect();
    assert_eq!(calls, old.calls());
    p
}
fn s(item: &str, phase: Phase, n: u32, role: &Role, at: u64) -> JournalRow {
    JournalRow::Start(AttemptStart::new(
        AttemptKey::new(item, phase, n),
        role,
        t(at),
        "none",
    ))
}
fn e(
    item: &str,
    phase: Phase,
    n: u32,
    at: u64,
    result: AttemptResult,
    end: Option<&SessionEnd>,
) -> JournalRow {
    let e = AttemptEnd::new(AttemptKey::new(item, phase, n), t(at), result);
    JournalRow::End(if let Some(end) = end {
        e.with_session(end)
    } else {
        e
    })
}
fn red_end(end: &SessionEnd, commit: bool) -> JournalRow {
    let row = AttemptEnd::new(
        AttemptKey::new("002", Phase::Red, 1),
        t(3),
        AttemptResult::Ok,
    )
    .with_session(end)
    .with_lock(LOCK);
    JournalRow::End(if commit {
        row.with_red_commit(sha(R))
    } else {
        row
    })
}
fn green_start() -> JournalRow {
    JournalRow::Start(
        AttemptStart::new(
            AttemptKey::new("002", Phase::Green, 1),
            &claude(),
            t(4),
            "none",
        )
        .with_lock(LOCK)
        .with_red_commit(sha(R)),
    )
}
fn between(f: &Fake, left: &str, middle: &str, right: &str) {
    let c = f.calls();
    assert!(
        at(&c, left, 0) < at(&c, middle, 0),
        "{left} before {middle}: {c:?}"
    );
    let start = at(&c, middle, 0);
    assert!(
        c.iter().skip(start + 1).any(|s| s == right),
        "{right} after {middle}: {c:?}"
    );
}

#[allow(dead_code)]
#[path = "fixtures/resume_contract.rs"]
mod contract;
use std::path::Path;
const B: &str = "item/002-rounds-and-sha";
const F: &str = "/work/project/.git/worktrees/wt/orq/session.json";
struct Probe<'a> {
    f: &'a Fake,
    result: Result<Option<LiveSession>, ToolError>,
}
impl SessionProbe for Probe<'_> {
    fn running(&self, dir: &Path) -> Result<Option<LiveSession>, ToolError> {
        assert_eq!(dir, Path::new(GIT_DIR));
        self.f.call(&format!("probe:{}", dir.display()));
        self.result.clone()
    }
}
fn resume(
    j: &JournalFake<'_>,
    result: Result<Option<LiveSession>, ToolError>,
) -> (Result<ItemRun, Refusal>, Vec<String>) {
    let f = j.f;
    let run = RunPorts::new(f, f, f, f, f, f, f);
    let green = GreenPorts::new(&run, f);
    let pr = PrPorts::new(&green, f, f, f);
    let journal = JournalPorts::new(&pr, j, j, j, j);
    let probe = Probe { f, result };
    let ports = ResumePorts::new(&journal, &probe);
    let mut p = vec![];
    let r = run_resumable(
        "/work/project",
        f.spec.id(),
        "main",
        Duration::from_secs(3),
        Duration::from_secs(30),
        &ports,
        &mut |s| {
            f.call(s);
            p.push(s.into());
        },
    );
    (r, p)
}
fn set_rows(j: &mut JournalFake<'_>, rows: Vec<JournalRow>) {
    j.read = Ok(JournalRead::new(JOURNAL, rows, vec![]));
}
fn interrupted(row: &JournalRow, n: u64) -> JournalRow {
    let JournalRow::Start(start) = row else {
        panic!("start expected")
    };
    JournalRow::End(AttemptEnd::interrupted(start, t(n)))
}
fn notice(phase: &str, n: u32, id: &str) -> String {
    format!(
        "{me}: journal: {phase} attempt {n} of item {id} was left open; recorded as interrupted",
        me = me!()
    )
}
fn only_old(calls: Vec<String>) -> Vec<String> {
    calls
        .into_iter()
        .filter(|s| !s.starts_with("journal:") && !s.starts_with("probe:"))
        .collect()
}
fn requests_in_git_dir(f: &Fake) {
    assert!(!f.requests.borrow().is_empty());
    for req in f.requests.borrow().iter() {
        assert_eq!(req.session_dir(), Some(Path::new(GIT_DIR)));
    }
}
fn no_phase(f: &Fake, j: &JournalFake<'_>) {
    for name in [
        "run",
        "create_branch",
        "brief:Red",
        "brief:Green",
        "red",
        "stage_all",
        "pr",
    ] {
        assert_eq!(f.count(name), 0, "{name}");
    }
    assert!(!f.calls().iter().any(|s| s.starts_with("commit:")));
    assert!(j.rows.borrow().is_empty());
    j.released();
}
fn resumed_green() -> Fake {
    let mut f = behavior(0);
    f.branches = queue(paths(&[B, B]));
    f.dirty = queue(vec![vec![], vec![]]);
    f.committed = queue(vec![paths(&[LOCK, TEST])]);
    f.status = queue(vec![
        Ok(ProjectStatus::new(B, &[LOCK])),
        Ok(ProjectStatus::new(B, &[LOCK])),
        Ok(ProjectStatus::new(B, &[])),
    ]);
    f.sessions = queue(vec![Ok(SessionEnd::new(Some(0), false))]);
    f
}
fn resumed_pr(mechanical_lane: bool) -> Fake {
    let mut f = if mechanical_lane {
        mechanical()
    } else {
        behavior(0)
    };
    let b = f.branch();
    f.branches = queue(vec![b.clone()]);
    f.dirty = queue(vec![vec![]]);
    f.committed = queue(vec![if mechanical_lane {
        paths(&["README.md"])
    } else {
        paths(&[LOCK, TEST, "crates/demo/src/green.rs"])
    }]);
    f.status = queue(vec![
        Ok(ProjectStatus::new(&b, &[])),
        Ok(ProjectStatus::new(&b, &[])),
    ]);
    f.heads = queue(vec![Ok(H.into())]);
    f
}

const F1: &str = "ffffffffffffffffffffffffffffffffffffffff";
const F2: &str = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";
const N: &str = "cccccccccccccccccccccccccccccccccccccccc";
const FIX_PATH: &str = "crates/demo/src/fix.rs";
const CI_DESC: &str = "on this machine: shipcraft ci failed (exit code 1)";
const REVIEW_DESC: &str = "on this machine: CHANGES REQUESTED, Blocking 1 (codex)";
fn repeat_head(q: &RefCell<VecDeque<Result<String, ToolError>>>) -> Result<String, ToolError> {
    if q.borrow().len() == 1 {
        q.borrow().front().unwrap().clone()
    } else {
        pop(q)
    }
}
fn ci() -> Vec<CommitStatus> {
    vec![CommitStatus::new(
        "shipcraft/ci",
        StatusState::Failure,
        CI_DESC,
    )]
}
fn review() -> Vec<CommitStatus> {
    vec![
        good()[0].clone(),
        CommitStatus::new("shipcraft/review", StatusState::Failure, REVIEW_DESC),
    ]
}
fn record() -> CiRecord {
    CiRecord::new(
        "suite-red",
        "the suite fails at HEAD and there is no open cycle",
        &["t::a"],
        "/work/project/.git/worktrees/wt/shipcraft/output/ci.log",
    )
}
fn comment() -> String {
    format!(
        "**shipcraft: review executed by codex, on this machine**\n\nCHANGES REQUESTED at {H}\nBlocking: 1\n\n### Blocking 1: x\n\n### Notes\n- y\n"
    )
}
struct FixFake<'a> {
    f: &'a Fake,
    records: RefCell<VecDeque<Result<Option<CiRecord>, ToolError>>>,
    reviews: RefCell<VecDeque<Result<Option<String>, ToolError>>>,
    protected: RefCell<VecDeque<Result<Vec<String>, ToolError>>>,
    ranges: RefCell<VecDeque<Result<Vec<String>, ToolError>>>,
}
impl<'a> FixFake<'a> {
    fn new(f: &'a Fake) -> Self {
        Self {
            f,
            records: queue(vec![Ok(Some(record()))]),
            reviews: queue(vec![Ok(Some(comment()))]),
            protected: queue(vec![Ok(vec![]); 16]),
            ranges: queue(vec![Ok(paths(&[FIX_PATH]))]),
        }
    }
}
struct ShipcraftFixFake<'a>(&'a FixFake<'a>);
struct NotesFake<'a>(&'a FixFake<'a>);
struct RangeFake<'a>(&'a FixFake<'a>);
impl ShipcraftFix for ShipcraftFixFake<'_> {
    fn ci_record(
        &self,
        git: &Path,
        common: &Path,
        branch: &str,
        head: &Sha,
    ) -> Result<Option<CiRecord>, ToolError> {
        self.0.f.call(&format!(
            "ci_record:{}:{}:{branch}:{}",
            git.display(),
            common.display(),
            head.as_str()
        ));
        pop(&self.0.records)
    }
    fn protected(&self, paths: &[String]) -> Result<Vec<String>, ToolError> {
        self.0.f.call(&format!("protected:{}", paths.join(",")));
        pop(&self.0.protected)
    }
}
impl ReviewNotes for NotesFake<'_> {
    fn blocking_review(&self, n: u64, head: &Sha) -> Result<Option<String>, ToolError> {
        self.0.f.call(&format!("review:{n}:{}", head.as_str()));
        pop(&self.0.reviews)
    }
}
impl VcsRange for RangeFake<'_> {
    fn changed_from(&self, from: &Sha) -> Result<Vec<String>, ToolError> {
        self.0.f.call(&format!("changed_from:{}", from.as_str()));
        pop(&self.0.ranges)
    }
}
fn fixing(j: &JournalFake<'_>, x: &FixFake<'_>) -> (Result<ItemRun, Refusal>, Vec<String>) {
    let f = j.f;
    let run = RunPorts::new(f, f, f, f, f, f, f);
    let green = GreenPorts::new(&run, f);
    let pr = PrPorts::new(&green, f, f, f);
    let journal = JournalPorts::new(&pr, j, j, j, j);
    let probe = Probe {
        f,
        result: Ok(None),
    };
    let resume = ResumePorts::new(&journal, &probe);
    let shipcraft = ShipcraftFixFake(x);
    let notes = NotesFake(x);
    let range = RangeFake(x);
    let ports = FixPorts::new(&resume, &shipcraft, &notes, &range);
    let mut p = vec![];
    let r = run_with_fixes(
        "/work/project",
        f.spec.id(),
        "main",
        Duration::from_secs(3),
        Duration::from_secs(30),
        &ports,
        &mut |s| {
            f.call(s);
            p.push(s.into());
        },
    );
    (r, p)
}
fn round(mechanical_lane: bool, reason: FixReason) -> Fake {
    let mut f = if mechanical_lane {
        mechanical()
    } else {
        behavior(0)
    };
    f.branches.borrow_mut().push_back(f.branch());
    f.dirty.borrow_mut().push_back(vec![]);
    f.sessions
        .borrow_mut()
        .push_back(Ok(SessionEnd::new(Some(0), false)));
    f.heads = queue(vec![
        Ok(R.into()),
        Ok(H.into()),
        Ok(H.into()),
        Ok(F1.into()),
    ]);
    f.lookup = queue(vec![
        Ok(Some(pr(PrState::Open, H, None))),
        Ok(Some(pr(PrState::Open, F1, None))),
    ]);
    f.views = queue(vec![Ok(pr(PrState::Merged, F1, Some(M)))]);
    f.statuses = queue(vec![
        Ok(if reason == FixReason::Ci {
            ci()
        } else {
            review()
        }),
        Ok(good()),
    ]);
    f
}
fn fix_start(id: &str, n: u32, at: u64, reason: FixReason, head: &str, lock: bool) -> JournalRow {
    let s = AttemptStart::new(AttemptKey::new(id, Phase::Fix, n), &claude(), t(at), "none")
        .with_fix(reason, sha(head));
    JournalRow::Start(if lock { s.with_lock(LOCK) } else { s })
}
fn fix_end(
    id: &str,
    n: u32,
    at: u64,
    result: AttemptResult,
    commit: Option<&str>,
    end: Option<&SessionEnd>,
) -> JournalRow {
    let mut e = AttemptEnd::new(AttemptKey::new(id, Phase::Fix, n), t(at), result);
    if let Some(commit) = commit {
        e = e.with_fix_commit(sha(commit));
    }
    if let Some(end) = end {
        e = e.with_session(end);
    }
    JournalRow::End(e)
}
fn baseline_rows(id: &str) -> Vec<JournalRow> {
    if id == "901" {
        vec![
            s(id, Phase::Green, 1, &claude(), 1),
            e(id, Phase::Green, 1, 1, AttemptResult::Ok, None),
        ]
    } else {
        vec![
            s(id, Phase::Red, 1, &codex(), 1),
            e(id, Phase::Red, 1, 1, AttemptResult::Ok, None),
            s(id, Phase::Green, 1, &claude(), 1),
            e(id, Phase::Green, 1, 1, AttemptResult::Ok, None),
        ]
    }
}
fn next(head: &str, b: &str) -> String {
    format!(
        "check git status and git diff --name-only {head} HEAD on {b} for test files, .shipcraft.toml and .shipcraft/ before you keep anything ({me} pushed nothing after PR #13's head); finish the fix by hand on {b} (to drop the fix: git stash push --include-untracked, then git reset --keep {head}), then run shipcraft pr on {b} and merge it yourself with shipcraft merge 13; {me} run starts no second fix session at {head}",
        me = me!()
    )
}
fn pr_next() -> String {
    format!(
        "check gh pr view {B} (shipcraft pr may have pushed the branch and opened its PR), fix what failed, then run shipcraft pr on {B} again and merge the PR yourself"
    )
}
fn cap(reason: FixReason, head: &str) -> Refusal {
    if reason == FixReason::Ci {
        Refusal::new(
            me!(),
            "item 002 reached its CI round cap on PR #13 (2 failures in a row)",
            &format!(
                "shipcraft/ci is failure at {head}: {CI_DESC}; {me} starts no fix session past the cap, and the item waits for a person",
                me = me!()
            ),
            &format!(
                "read Shipcraft's CI log (shipcraft/output/ci.log in this checkout's git dir) and fix the failure on {B} as AGENTS.md says, then run shipcraft pr on {B} and merge it yourself with shipcraft merge 13"
            ),
        )
    } else {
        Refusal::new(
            me!(),
            "item 002 reached its review round cap on PR #13 (2 reviews with Blocking findings)",
            &format!(
                "shipcraft/review is failure at {head}: {REVIEW_DESC}; {me} starts no fix session past the cap, and the item waits for a person",
                me = me!()
            ),
            &format!(
                "read the review on {U} and start a review round on {B} as AGENTS.md says (a new RED, then a GREEN), then run shipcraft pr on {B} and merge it yourself with shipcraft merge 13"
            ),
        )
    }
}
fn protected_refusal(paths: &[&str], where_: &str) -> Refusal {
    Refusal::new(
        me!(),
        &format!(
            "the fix session changed protected paths on {B}: {}",
            paths.join(", ")
        ),
        &format!(
            "a fix changes no test file (the test globs of .shipcraft.toml), no file its test_command or check names, no .shipcraft.toml and nothing under .shipcraft/; with no open lock, Shipcraft's hook allows it, so {me} checks it ({where_})",
            me = me!()
        ),
        &format!(
            "set the fix aside (git stash push --include-untracked, then git reset --keep {H} on {B}; {me} pushed nothing after PR #13's head) or undo its changes to those paths in a new commit; never run shipcraft pr while they are on {B}; then finish the fix by hand, run shipcraft pr on {B} and merge it yourself with shipcraft merge 13",
            me = me!()
        ),
    )
}
fn without_progress(f: &Fake) -> Vec<String> {
    f.calls()
        .into_iter()
        .filter(|s| !s.starts_with(concat!(me!(), ": ")))
        .collect()
}
fn no_fix_rows(j: &JournalFake<'_>) {
    assert!(
        j.rows
            .borrow()
            .iter()
            .all(|r| r.key().phase() != Phase::Fix)
    );
}
fn missing() -> ToolError {
    ToolError::Missing {
        program: "claude".into(),
    }
}
fn missing_refusal(head: &str) -> Refusal {
    Refusal::new(
        me!(),
        "claude is not installed or not on PATH",
        concat!(me!(), " run starts claude and could not find it"),
        &next(head, B),
    )
}

const SUITE_REFUSAL: &str = "shipcraft refused: PR #13 is not ready: GitHub check suite failed; review did not run\nWhy: merging requires green CI and review on the latest PR commit\nNext: fix what the layer reported, commit and run shipcraft pr again";
struct ActionsFake<'a> {
    f: &'a Fake,
    mode: CiMode,
    checks: RefCell<VecDeque<Vec<CheckRun>>>,
    attempts: RefCell<VecDeque<(u64, Result<ActionsAttempt, ToolError>)>>,
    notices: RefCell<Vec<Notice>>,
    reruns: RefCell<VecDeque<Result<(), ToolError>>>,
}
impl<'a> ActionsFake<'a> {
    fn new(f: &'a Fake) -> Self {
        Self {
            f,
            mode: CiMode::Recheck(paths(&["suite"])),
            checks: queue(vec![red_checks(4242), green_checks(4242)]),
            attempts: queue(vec![
                (4242, Ok(lost(4242, 1))),
                (4242, Ok(ended(4242, 2, Some("success")))),
            ]),
            notices: RefCell::new(vec![]),
            reruns: queue(vec![Ok(()); 8]),
        }
    }
    fn readings(&self, readings: Vec<(u64, Result<ActionsAttempt, ToolError>)>) {
        *self.attempts.borrow_mut() = readings.into();
    }
    fn reads(&self) -> usize {
        self.f
            .calls()
            .iter()
            .filter(|s| s.starts_with("actions:"))
            .count()
    }
    fn calls(&self) -> Vec<String> {
        self.f
            .calls()
            .into_iter()
            .filter(|s| s.starts_with("rerun:"))
            .collect()
    }
}
impl CiConfig for ActionsFake<'_> {
    fn ci_mode(&self, base: &str) -> Result<CiMode, ToolError> {
        assert_eq!(base, "main");
        Ok(self.mode.clone())
    }
}
impl GithubChecks for ActionsFake<'_> {
    fn check_runs(&self, head: &Sha, name: &str) -> Result<Vec<CheckRun>, ToolError> {
        self.f.call(&format!("checks:{}:{name}", head.as_str()));
        let checks = pop(&self.checks);
        assert!(checks.iter().all(|c| c.name() == name));
        Ok(checks)
    }
    fn failed_log(&self, run: u64, _git: &Path, _path: &str) -> Result<(), ToolError> {
        self.f.call(&format!("log:{run}"));
        Ok(())
    }
}
impl ActionsRuns for ActionsFake<'_> {
    fn attempt(&self, run: u64) -> Result<ActionsAttempt, ToolError> {
        self.f.call(&format!("actions:{run}"));
        let (expected, result) = pop(&self.attempts);
        assert_eq!(run, expected);
        result
    }
}
impl ActionsRerun for ActionsFake<'_> {
    fn rerun_failed(&self, run: u64) -> Result<(), ToolError> {
        self.f.call(&format!("rerun:{run}"));
        pop(&self.reruns)
    }
}
impl Notifier for ActionsFake<'_> {
    fn notify(&self, n: &Notice) -> Result<(), ToolError> {
        self.notices.borrow_mut().push(n.clone());
        Ok(())
    }
}
fn check(name: &str, state: StatusState, run: Option<u64>) -> CheckRun {
    CheckRun::new(
        name,
        state,
        run,
        "https://github.com/o/r/actions/runs/4242/job/301",
    )
}
fn red_checks(run: u64) -> Vec<CheckRun> {
    vec![check("suite", StatusState::Failure, Some(run))]
}
fn green_checks(run: u64) -> Vec<CheckRun> {
    vec![check("suite", StatusState::Success, Some(run))]
}
fn lost(run: u64, attempt: u32) -> ActionsAttempt {
    ActionsAttempt::new(
        run,
        attempt,
        sha(H),
        Some("failure"),
        vec![
            ActionsJob::new("test-macos", Some("cancelled"), false, t(0), Some(t(15))),
            ActionsJob::new("suite", Some("failure"), true, t(15), Some(t(20))),
        ],
    )
}
fn ended(run: u64, attempt: u32, conclusion: Option<&str>) -> ActionsAttempt {
    ActionsAttempt::new(
        run,
        attempt,
        sha(H),
        conclusion,
        vec![
            ActionsJob::new("test", conclusion, true, t(0), Some(t(10))),
            ActionsJob::new("suite", conclusion, true, t(10), Some(t(20))),
        ],
    )
}
fn setup(resumed: bool) -> Fake {
    let mut f = if resumed {
        resumed_pr(true)
    } else {
        mechanical()
    };
    f.statuses = queue(vec![Ok(good()); 32]);
    f.lookup = queue(vec![Ok(Some(pr(PrState::Open, H, None))); 32]);
    f.views = queue(vec![Ok(pr(PrState::Merged, H, Some(M)))]);
    f.pr_end = queue(if resumed {
        vec![Ok(()); 8]
    } else {
        let mut v = vec![Err(ToolError::Refused(
            Refusal::verbatim(SUITE_REFUSAL).unwrap(),
        ))];
        v.extend(vec![Ok(()); 8]);
        v
    });
    f
}
fn execute(
    j: &JournalFake<'_>,
    a: &ActionsFake<'_>,
    runs: bool,
    rerun: bool,
    cap: u8,
) -> (Result<ItemRun, Refusal>, Vec<String>) {
    let f = j.f;
    let run = RunPorts::new(f, f, f, f, f, f, f);
    let green = GreenPorts::new(&run, f);
    let pr = PrPorts::new(&green, f, f, f);
    let journal = JournalPorts::new(&pr, j, j, j, j);
    let probe = Probe {
        f,
        result: Ok(None),
    };
    let resume = ResumePorts::new(&journal, &probe);
    let x = FixFake::new(f);
    let sc = ShipcraftFixFake(&x);
    let notes = NotesFake(&x);
    let range = RangeFake(&x);
    let mut ports = FixPorts::new(&resume, &sc, &notes, &range)
        .with_github_ci(a, a)
        .with_caps(Caps { ci: cap, review: 2 })
        .with_notifier(a);
    if runs {
        ports = ports.with_actions_runs(a);
    }
    if rerun {
        ports = ports.with_actions_rerun(a);
    }
    let mut p = vec![];
    let r = run_with_fixes(
        "/work/project",
        f.spec.id(),
        "main",
        Duration::from_secs(3),
        Duration::from_secs(30),
        &ports,
        &mut |s| {
            f.call(s);
            p.push(s.into());
        },
    );
    (r, p)
}
fn go(j: &JournalFake<'_>, a: &ActionsFake<'_>) -> (Result<ItemRun, Refusal>, Vec<String>) {
    execute(j, a, true, true, 1)
}
fn lost_refusal(runs: &[(u64, u32)]) -> Refusal {
    let jobs = runs
        .iter()
        .map(|(r, n)| format!("test-macos (run {r}, attempt {n})"))
        .collect::<Vec<_>>()
        .join("; ");
    let reruns = runs
        .iter()
        .map(|(r, _)| format!("gh run rerun {r} --failed"))
        .collect::<Vec<_>>()
        .join(" && ");
    Refusal::new(
        me!(),
        &format!("GitHub gave no runner to {jobs} on PR #13"),
        &format!(
            "GitHub ended each job above with no runner and no step, and no other job failed on its own at {H}; there is nothing in the code to fix, so shipmaster started no fix session and counted no CI round"
        ),
        &format!(
            "run {reruns}, wait until the rerun ends, then run shipmaster run again: once the checks are green it runs shipcraft pr for the review and goes on"
        ),
    )
}
fn asked(run: u64, k: u32) -> String {
    format!(
        "{}: asked GitHub for rerun {k} of 2: gh run rerun {run} --failed",
        me!()
    )
}
fn done(run: u64, k: u32, n: u32, c: &str) -> String {
    format!(
        "{}: rerun {k} of 2 ended {c}: run {run}, attempt {n}",
        me!()
    )
}
fn lost_line(run: u64, n: u32) -> String {
    format!(
        "{}: no runner at {H}: test-macos (run {run}, attempt {n}); no fix session and no CI round",
        me!()
    )
}
fn no_work(j: &JournalFake<'_>, a: &ActionsFake<'_>, resumed: bool, p: &[String]) {
    assert_eq!(j.f.count("run"), usize::from(!resumed));
    assert_eq!(j.rows.borrow().len(), if resumed { 0 } else { 2 });
    assert_eq!(
        j.merged.borrow().len(),
        usize::from(p.iter().any(|s| s.ends_with("done: item 901")))
    );
    no_fix_rows(j);
    assert!(!j.f.calls().iter().any(|s| s.starts_with("log:")));
    assert!(
        !p.iter()
            .any(|s| s.contains("ci failed") || s.contains("fix started"))
    );
    assert!(
        a.notices
            .borrow()
            .iter()
            .all(|n| n.kind() == NoticeKind::MergeWait)
    );
    j.released();
}
fn went_on(
    j: &JournalFake<'_>,
    a: &ActionsFake<'_>,
    resumed: bool,
    r: Result<ItemRun, Refusal>,
    p: &[String],
    prs: usize,
) {
    assert_eq!(r.unwrap().merge_commit(), sha(M));
    assert_eq!(j.f.count("pr"), prs);
    assert!(p.iter().any(|s| s.contains("waiting for your merge")));
    assert_eq!(j.merged.borrow().len(), 1);
    no_work(j, a, resumed, p);
}
fn ordered(f: &Fake, names: &[String]) {
    let c = f.calls();
    let mut start = 0;
    for name in names {
        start += c[start..]
            .iter()
            .position(|s| s == name)
            .unwrap_or_else(|| panic!("missing {name} after {start}: {c:?}"))
            + 1;
    }
}
fn watch(run: u64) -> String {
    format!("wait until the run ends (gh run watch {run}), then run shipmaster run again")
}
fn timeout_wait(run: u64, k: u32) -> Refusal {
    Refusal::new(
        me!(),
        &format!("rerun {k} of 2 of Actions run {run} has not ended on PR #13"),
        "shipmaster read it 120 times, 30 s apart, and GitHub gives it no conclusion yet; it started no fix session and counted no CI round",
        &watch(run),
    )
}
fn deadline(what: &str) -> ToolError {
    ToolError::TimedOut {
        what: what.into(),
        detail: "command passed its deadline".into(),
    }
}
fn missing_gh() -> ToolError {
    ToolError::Missing {
        program: "gh".into(),
    }
}
fn read_error(_n: usize, kind: usize) -> (u64, Result<ActionsAttempt, ToolError>) {
    (
        4242,
        Err(match kind {
            1 => deadline("gh api"),
            2 => missing_gh(),
            _ => fail("gh a\npi", "HTTP 502:\r boom\u{1b}"),
        }),
    )
}
fn retry_line() -> String {
    format!(
        "{}: gh api failed: HTTP 502: boom; reading again in 30 s",
        me!()
    )
}
fn failed_reads(kind: usize) -> Refusal {
    if kind == 2 {
        return Refusal::new(
            me!(),
            "gh is not installed or not on PATH",
            "shipmaster run starts gh and could not find it",
            &watch(4242),
        );
    }
    let mut r = Refusal::new(
        me!(),
        "gh api failed 5 times in a row while shipmaster waited for a rerun",
        if kind == 1 {
            "command passed its deadline"
        } else {
            "HTTP 502: boom"
        },
        &watch(4242),
    );
    if kind == 1 {
        r = r.with_code("command_deadline");
    }
    r
}

#[test]
fn a_lost_runner_is_rerun_and_the_run_goes_on() {
    let f = setup(false);
    let j = JournalFake::new(&f);
    let a = ActionsFake::new(&f);
    let (r, p) = go(&j, &a);
    assert_eq!(a.calls(), ["rerun:4242"]);
    went_on(&j, &a, false, r, &p, 2);
    ordered(
        &f,
        &[
            format!("{}: shipcraft pr refused:", me!()),
            lost_line(4242, 1),
            "pull_request".into(),
            "rerun:4242".into(),
            asked(4242, 1),
            "actions:4242".into(),
            done(4242, 1, 2, "success"),
            "pull_request".into(),
            "current_branch".into(),
            "head".into(),
            "pr".into(),
        ],
    );
    assert_eq!(f.count("sleep"), 0);
}
#[test]
fn the_second_rerun_is_the_last() {
    for last_lost in [false, true] {
        let f = setup(false);
        let j = JournalFake::new(&f);
        let a = ActionsFake::new(&f);
        *a.checks.borrow_mut() = vec![
            red_checks(4242),
            red_checks(4242),
            if last_lost {
                red_checks(4242)
            } else {
                green_checks(4242)
            },
        ]
        .into();
        a.readings(vec![
            (4242, Ok(lost(4242, 1))),
            (4242, Ok(lost(4242, 2))),
            (4242, Ok(lost(4242, 2))),
            (
                4242,
                Ok(if last_lost {
                    lost(4242, 3)
                } else {
                    ended(4242, 3, Some("success"))
                }),
            ),
            (4242, Ok(lost(4242, 3))),
        ]);
        let (r, p) = go(&j, &a);
        assert_eq!(a.calls(), ["rerun:4242", "rerun:4242"]);
        ordered(
            &f,
            &[
                lost_line(4242, 1),
                asked(4242, 1),
                done(4242, 1, 2, "failure"),
                format!("{}: pr #13 {U} at {H}", me!()),
                lost_line(4242, 2),
                asked(4242, 2),
                done(4242, 2, 3, if last_lost { "failure" } else { "success" }),
            ],
        );
        assert_eq!(
            p.iter()
                .filter(|s| s.ends_with("shipcraft pr refused:"))
                .count(),
            1
        );
        if last_lost {
            assert_eq!(r.unwrap_err(), lost_refusal(&[(4242, 3)]));
            assert_eq!(f.count("pr"), 1);
            no_work(&j, &a, false, &p);
        } else {
            went_on(&j, &a, false, r, &p, 2);
        }
    }
}
#[test]
fn the_bound_counts_githubs_attempts() {
    for attempt in [2, 3, 5] {
        let f = setup(true);
        let j = JournalFake::new(&f);
        let a = ActionsFake::new(&f);
        a.readings(vec![
            (4242, Ok(lost(4242, attempt))),
            (4242, Ok(ended(4242, attempt + 1, Some("success")))),
        ]);
        let (r, p) = go(&j, &a);
        if attempt == 2 {
            assert_eq!(a.calls(), ["rerun:4242"]);
            assert!(p.contains(&asked(4242, 2)));
            went_on(&j, &a, true, r, &p, 1);
        } else {
            assert_eq!(r.unwrap_err(), lost_refusal(&[(4242, attempt)]));
            assert!(a.calls().is_empty());
            assert_eq!(f.count("pr"), 0);
            no_work(&j, &a, true, &p);
        }
    }
}
#[test]
fn a_rerun_that_fails_for_real_opens_the_round() {
    for cap in [1, 2] {
        let mut f = setup(false);
        f.branches.borrow_mut().push_back(BRANCH.into());
        f.dirty.borrow_mut().push_back(vec![]);
        f.sessions
            .borrow_mut()
            .push_back(Ok(SessionEnd::new(Some(0), false)));
        // The rerun guard reads H, then the successful fix reads F1.
        f.heads = queue(vec![
            Ok(R.into()),
            Ok(H.into()),
            Ok(H.into()),
            Ok(H.into()),
            Ok(F1.into()),
        ]);
        f.lookup = queue(
            vec![Ok(Some(pr(PrState::Open, H, None))); 3]
                .into_iter()
                .chain([Ok(Some(pr(PrState::Open, F1, None)))])
                .collect(),
        );
        f.views = queue(vec![Ok(pr(PrState::Merged, F1, Some(M)))]);
        let j = JournalFake::new(&f);
        let a = ActionsFake::new(&f);
        *a.checks.borrow_mut() =
            vec![red_checks(4242), red_checks(4242), green_checks(4242)].into();
        a.readings(vec![
            (4242, Ok(lost(4242, 1))),
            (4242, Ok(ended(4242, 2, Some("failure")))),
            (4242, Ok(ended(4242, 2, Some("failure")))),
        ]);
        let (r, p) = execute(&j, &a, true, true, cap);
        assert_eq!(a.calls(), ["rerun:4242"]);
        assert!(p.iter().any(|s| s.contains(&format!("round 1 of {cap}"))));
        if cap == 1 {
            assert!(r.unwrap_err().what().contains("CI round cap"));
            assert_eq!(f.count("run"), 1);
            no_fix_rows(&j);
        } else {
            assert!(r.is_ok(), "{r:?} {p:?}");
            assert_eq!(f.count("run"), 2);
            assert_eq!(
                j.rows
                    .borrow()
                    .iter()
                    .filter(|r| matches!(r,JournalRow::Start(s) if s.key().phase()==Phase::Fix))
                    .count(),
                1
            );
        }
    }
}
#[test]
fn nothing_goes_on_before_the_rerun_ends() {
    for final_attempt in [2, 3] {
        let f = setup(false);
        let j = JournalFake::new(&f);
        let a = ActionsFake::new(&f);
        a.readings(vec![
            (4242, Ok(lost(4242, 1))),
            (4242, Ok(lost(4242, 1))),
            (4242, Ok(ended(4242, final_attempt, None))),
            (4242, Ok(ended(4242, final_attempt, Some("success")))),
        ]);
        let (r, p) = go(&j, &a);
        went_on(&j, &a, false, r, &p, 2);
        assert_eq!(f.count("sleep"), 2);
        assert_eq!(a.reads(), 4);
        ordered(
            &f,
            &[
                "pull_request".into(),
                "actions:4242".into(),
                "pull_request".into(),
                "rerun:4242".into(),
                "actions:4242".into(),
                "sleep".into(),
                "actions:4242".into(),
                "sleep".into(),
                "actions:4242".into(),
                done(4242, 1, final_attempt, "success"),
                "pr".into(),
            ],
        );
    }
}
#[test]
fn the_wait_has_a_limit() {
    for outcome in 0..3 {
        let f = setup(false);
        let j = JournalFake::new(&f);
        let a = ActionsFake::new(&f);
        let mut v = vec![(4242, Ok(lost(4242, 1)))];
        v.extend((1..=120).map(|n| {
            if outcome == 2 && n >= 116 {
                read_error(n, 0)
            } else {
                (
                    4242,
                    Ok(ended(
                        4242,
                        2,
                        if outcome == 0 && n == 120 {
                            Some("success")
                        } else {
                            None
                        },
                    )),
                )
            }
        }));
        a.readings(v);
        let (r, p) = go(&j, &a);
        assert_eq!(a.reads(), 121);
        assert_eq!(f.count("sleep"), 119);
        if outcome == 0 {
            went_on(&j, &a, false, r, &p, 2);
        } else {
            assert_eq!(
                r.unwrap_err(),
                if outcome == 1 {
                    timeout_wait(4242, 1)
                } else {
                    failed_reads(0)
                }
            );
            assert_eq!(f.count("pr"), 1);
            no_work(&j, &a, false, &p);
        }
        assert_eq!(
            p.iter().filter(|s| s == &&retry_line()).count(),
            if outcome == 2 { 4 } else { 0 }
        );
    }
    let f = setup(false);
    let j = JournalFake::new(&f);
    let mut a = ActionsFake::new(&f);
    two_runs(&mut a);
    let mut v: Vec<_> = a.attempts.borrow().iter().take(2).cloned().collect();
    for run in [4242, 4243] {
        v.extend((1..=101).map(|n| {
            (
                run,
                Ok(ended(run, 2, if n == 101 { Some("success") } else { None })),
            )
        }));
    }
    a.readings(v);
    let (r, p) = go(&j, &a);
    went_on(&j, &a, false, r, &p, 2);
    assert_eq!(f.count("sleep"), 200);
    assert_eq!(a.reads(), 204);
}
#[test]
fn failed_reads_stop_the_wait_at_five() {
    for kind in 0..3 {
        for recover in [false, true] {
            if kind == 2 && recover {
                continue;
            }
            let f = setup(false);
            let j = JournalFake::new(&f);
            let a = ActionsFake::new(&f);
            let mut v = vec![(4242, Ok(lost(4242, 1)))];
            if recover {
                v.extend((0..4).map(|n| read_error(n, kind)));
                v.push((4242, Ok(ended(4242, 2, None))));
                v.extend((0..4).map(|n| read_error(n, kind)));
                v.push((4242, Ok(ended(4242, 2, Some("success")))));
            } else {
                v.extend((0..if kind == 2 { 1 } else { 5 }).map(|n| read_error(n, kind)));
            }
            a.readings(v);
            let (r, p) = go(&j, &a);
            if recover {
                went_on(&j, &a, false, r, &p, 2);
                assert_eq!(f.count("sleep"), 9);
            } else {
                let refusal = r.unwrap_err();
                assert_eq!(refusal, failed_reads(kind));
                if kind == 1 {
                    assert_eq!(refusal.code(), "command_deadline");
                }
                assert_eq!(f.count("sleep"), if kind == 2 { 0 } else { 4 });
                no_work(&j, &a, false, &p);
            }
            if kind == 0 {
                assert_eq!(
                    p.iter().filter(|s| s == &&retry_line()).count(),
                    if recover { 8 } else { 4 }
                );
            }
            assert!(
                p.iter()
                    .all(|s| !s.contains('\u{1b}') && !s.contains('\r') && !s.contains('\n'))
            );
        }
    }
}
#[test]
fn a_call_that_fails_is_not_repeated() {
    for kind in 0..3 {
        for fail_at in [1, 2] {
            let f = setup(false);
            let j = JournalFake::new(&f);
            let mut a = ActionsFake::new(&f);
            two_runs(&mut a);
            let err = match kind {
                1 => deadline("gh run rerun"),
                2 => missing_gh(),
                _ => fail("gh run rerun", "exit 1: HTTP 403"),
            };
            *a.reruns.borrow_mut() = if fail_at == 1 {
                vec![Err(err)]
            } else {
                vec![Ok(()), Err(err)]
            }
            .into();
            let (r, p) = go(&j, &a);
            let refusal = r.unwrap_err();
            assert_eq!(
                a.calls(),
                if fail_at == 1 {
                    vec!["rerun:4242"]
                } else {
                    vec!["rerun:4242", "rerun:4243"]
                }
            );
            assert_eq!(a.reads(), 2);
            assert_eq!(f.count("pr"), 1);
            assert_eq!(
                p.iter().filter(|s| s.contains("asked GitHub")).count(),
                fail_at - 1
            );
            let next = lost_refusal(&[(4242, 1), (4243, 1)]).next().to_owned();
            assert_eq!(
                refusal.next(),
                if kind == 0 {
                    format!(
                        "check that gh's token may rerun workflows (if not, rerun the failed jobs on the run's page on GitHub instead), then {next}"
                    )
                } else {
                    next
                }
            );
            assert_eq!(
                refusal.what(),
                if kind == 2 {
                    "gh is not installed or not on PATH"
                } else {
                    "gh run rerun failed"
                }
            );
            assert_eq!(
                refusal.why(),
                match kind {
                    1 => "command passed its deadline",
                    2 => "shipmaster run starts gh and could not find it",
                    _ => "exit 1: HTTP 403",
                }
            );
            if kind == 1 {
                assert_eq!(refusal.code(), "command_deadline");
            }
            no_work(&j, &a, false, &p);
        }
    }
}
fn two_runs(a: &mut ActionsFake<'_>) {
    a.mode = CiMode::Recheck(paths(&["suite", "mac"]));
    *a.checks.borrow_mut() = vec![
        red_checks(4242),
        vec![check("mac", StatusState::Failure, Some(4243))],
        green_checks(4242),
        vec![check("mac", StatusState::Success, Some(4243))],
    ]
    .into();
    // The second run's suite name is mac, its lost job still test-macos.
    let second = ActionsAttempt::new(
        4243,
        1,
        sha(H),
        Some("failure"),
        vec![
            ActionsJob::new("test-macos", Some("cancelled"), false, t(0), Some(t(15))),
            ActionsJob::new("mac", Some("failure"), true, t(15), Some(t(20))),
        ],
    );
    a.readings(vec![
        (4242, Ok(lost(4242, 1))),
        (4243, Ok(second)),
        (4242, Ok(ended(4242, 2, Some("success")))),
        (4243, Ok(ended(4243, 2, Some("success")))),
    ]);
}
#[test]
fn two_lost_runs_are_each_rerun_once() {
    let f = setup(false);
    let j = JournalFake::new(&f);
    let mut a = ActionsFake::new(&f);
    two_runs(&mut a);
    let (r, p) = go(&j, &a);
    assert_eq!(a.calls(), ["rerun:4242", "rerun:4243"]);
    went_on(&j, &a, false, r, &p, 2);
    ordered(
        &f,
        &[
            "rerun:4242".into(),
            "rerun:4243".into(),
            "actions:4242".into(),
            done(4242, 1, 2, "success"),
            "actions:4243".into(),
            done(4243, 1, 2, "success"),
            "pr".into(),
        ],
    );
    for reverse in [false, true] {
        let f = setup(false);
        let j = JournalFake::new(&f);
        let mut a = ActionsFake::new(&f);
        two_runs(&mut a);
        // One run already exhausted its allowance: the whole judgement refuses.
        let run = if reverse { 4242 } else { 4243 };
        let mut v = a.attempts.borrow_mut();
        v[usize::from(!reverse)].1 = Ok(ActionsAttempt::new(
            run,
            3,
            sha(H),
            Some("failure"),
            vec![
                ActionsJob::new("test-macos", Some("cancelled"), false, t(0), Some(t(15))),
                ActionsJob::new(
                    if reverse { "suite" } else { "mac" },
                    Some("failure"),
                    true,
                    t(15),
                    Some(t(20)),
                ),
            ],
        ));
        drop(v);
        let (r, p) = go(&j, &a);
        assert!(r.unwrap_err().what().contains("GitHub gave no runner"));
        assert!(a.calls().is_empty());
        assert_eq!(f.count("pr"), 1);
        no_work(&j, &a, false, &p);
    }
    for lost_first in [false, true] {
        let f = setup(false);
        let j = JournalFake::new(&f);
        let mut a = ActionsFake::new(&f);
        two_runs(&mut a);
        let failed = if lost_first { 4242 } else { 4243 };
        let named_lost = |run, attempt| {
            ActionsAttempt::new(
                run,
                attempt,
                sha(H),
                Some("failure"),
                vec![
                    ActionsJob::new("test-macos", Some("cancelled"), false, t(0), Some(t(15))),
                    ActionsJob::new(
                        if run == 4242 { "suite" } else { "mac" },
                        Some("failure"),
                        true,
                        t(15),
                        Some(t(20)),
                    ),
                ],
            )
        };
        a.readings(vec![
            (4242, Ok(named_lost(4242, 2))),
            (4243, Ok(named_lost(4243, 2))),
            (
                4242,
                Ok(if lost_first {
                    named_lost(4242, 3)
                } else {
                    ended(4242, 3, Some("success"))
                }),
            ),
            (
                4243,
                Ok(if lost_first {
                    ended(4243, 3, Some("success"))
                } else {
                    named_lost(4243, 3)
                }),
            ),
            (failed, Ok(named_lost(failed, 3))),
        ]);
        *a.checks.borrow_mut() = vec![
            red_checks(4242),
            vec![check("mac", StatusState::Failure, Some(4243))],
            if lost_first {
                red_checks(4242)
            } else {
                green_checks(4242)
            },
            vec![check(
                "mac",
                if lost_first {
                    StatusState::Success
                } else {
                    StatusState::Failure
                },
                Some(4243),
            )],
        ]
        .into();
        let (r, p) = go(&j, &a);
        assert_eq!(a.calls(), ["rerun:4242", "rerun:4243"]);
        assert_eq!(r.unwrap_err(), lost_refusal(&[(failed, 3)]));
        assert_eq!(f.count("pr"), 1);
        no_work(&j, &a, false, &p);
    }
}
#[test]
fn nothing_else_is_ever_rerun() {
    for mode in 0..8 {
        let mut f = setup(false);
        if mode == 4 {
            f.statuses = queue(vec![
                Ok(vec![
                    good()[0].clone(),
                    CommitStatus::new("suite", StatusState::Failure, "failed")
                ]);
                8
            ]);
        }
        if mode == 5 {
            f.statuses = queue(vec![Ok(ci()); 8]);
        }
        let j = JournalFake::new(&f);
        let a = ActionsFake::new(&f);
        *a.checks.borrow_mut() = vec![red_checks(4242); 8].into();
        let attempt = match mode {
            0 => ActionsAttempt::new(
                4242,
                1,
                sha(H),
                Some("failure"),
                vec![
                    ActionsJob::new("test", Some("failure"), true, t(0), Some(t(10))),
                    ActionsJob::new("test-macos", Some("cancelled"), false, t(0), Some(t(15))),
                    ActionsJob::new("suite", Some("failure"), true, t(15), Some(t(20))),
                ],
            ),
            1 => ended(4242, 1, Some("cancelled")),
            2 => ended(4242, 1, None),
            _ => lost(4242, 1),
        };
        a.readings(vec![
            (
                4242,
                if mode == 3 {
                    Err(fail("gh api", "HTTP 502"))
                } else {
                    Ok(attempt)
                }
            );
            3
        ]);
        if mode == 6 {
            *a.checks.borrow_mut() =
                vec![vec![check("suite", StatusState::Failure, None)]; 8].into();
        }
        let (r, p) = execute(&j, &a, mode != 7, true, 1);
        assert!(r.is_err(), "{p:?}");
        assert!(a.calls().is_empty());
        if mode == 2 {
            assert!(r.unwrap_err().what().contains("has not ended"));
        } else {
            assert!(p.iter().any(|s| s.contains("ci failed")) || mode == 5);
        }
    }
}
fn changed_pr(mode: usize) -> PullRequest {
    match mode {
        0 => pr(PrState::Closed, H, None),
        1 => pr(PrState::Open, N, None),
        2 => pr(PrState::Merged, N, Some(M)),
        3 => pr(PrState::Merged, H, Some(M)),
        _ => pr(PrState::Merged, H, None),
    }
}
fn changed_result(mode: usize, r: Result<ItemRun, Refusal>, p: &[String]) {
    if mode >= 3 {
        assert_eq!(r.unwrap().merge_commit(), sha(M));
    } else {
        let refusal = r.unwrap_err();
        assert_eq!(
            refusal.what(),
            match mode {
                0 => format!("PR #13 for {BRANCH} is closed, not open"),
                1 => format!("PR #13 head {N} is not HEAD {H} of {BRANCH}"),
                _ => format!("PR #13 for {BRANCH} is merged, not open"),
            }
        );
    }
    assert_eq!(
        p.iter()
            .filter(|s| s.contains("waiting for your merge"))
            .count(),
        usize::from(mode == 4)
    );
}
#[test]
fn a_pr_that_changed_meanwhile_is_not_rerun_again() {
    for conclusion in ["failure", "success"] {
        for mode in 0..5 {
            let mut f = setup(false);
            f.lookup = queue(vec![
                Ok(Some(pr(PrState::Open, H, None))),
                Ok(Some(pr(PrState::Open, H, None))),
                Ok(Some(changed_pr(mode))),
            ]);
            let j = JournalFake::new(&f);
            let a = ActionsFake::new(&f);
            a.readings(vec![
                (4242, Ok(lost(4242, 1))),
                (4242, Ok(ended(4242, 2, Some(conclusion)))),
            ]);
            let (r, p) = go(&j, &a);
            assert_eq!(a.calls(), ["rerun:4242"]);
            assert_eq!(f.count("pr"), 1);
            changed_result(mode, r, &p);
            no_work(&j, &a, false, &p);
        }
    }
}
#[test]
fn a_rerun_already_under_way_is_not_asked_again() {
    for refused in [false, true] {
        let mut f = setup(true);
        f.pr_end = queue(if refused {
            vec![
                Err(ToolError::Refused(
                    Refusal::verbatim(SUITE_REFUSAL).unwrap(),
                )),
                Ok(()),
            ]
        } else {
            vec![Ok(())]
        });
        let j = JournalFake::new(&f);
        let a = ActionsFake::new(&f);
        *a.checks.borrow_mut() = if refused {
            vec![vec![], red_checks(4242), green_checks(4242)]
        } else {
            vec![vec![], green_checks(4242)]
        }
        .into();
        a.readings(vec![
            (4242, Ok(lost(4242, 2))),
            (4242, Ok(ended(4242, 3, Some("success")))),
        ]);
        let (r, p) = go(&j, &a);
        went_on(&j, &a, true, r, &p, if refused { 2 } else { 1 });
        assert_eq!(a.calls().len(), usize::from(refused));
        assert_eq!(
            p.iter()
                .filter(|s| s.ends_with("shipcraft pr refused:"))
                .count(),
            usize::from(refused)
        );
        if refused {
            ordered(
                &f,
                &[
                    "pr".into(),
                    "rerun:4242".into(),
                    asked(4242, 2),
                    done(4242, 2, 3, "success"),
                    "pr".into(),
                ],
            );
        } else {
            assert_eq!(a.reads(), 0);
        }
    }
}
#[test]
fn a_rerun_that_ended_red_is_judged_as_on_a_resume() {
    for resumed in [false, true] {
        for missing_check in [false, true] {
            for conclusion in ["failure", "timed_\nout\u{1b}"] {
                let f = setup(resumed);
                let j = JournalFake::new(&f);
                let a = ActionsFake::new(&f);
                *a.checks.borrow_mut() = vec![
                    red_checks(4242),
                    if missing_check {
                        vec![]
                    } else {
                        green_checks(4242)
                    },
                    green_checks(4242),
                ]
                .into();
                a.readings(vec![
                    (4242, Ok(lost(4242, 1))),
                    (4242, Ok(ended(4242, 2, Some(conclusion)))),
                ]);
                let (r, p) = go(&j, &a);
                assert_eq!(a.calls(), ["rerun:4242"]);
                went_on(
                    &j,
                    &a,
                    resumed,
                    r,
                    &p,
                    usize::from(!resumed) + usize::from(!resumed || missing_check),
                );
                assert!(p.contains(&done(
                    4242,
                    1,
                    2,
                    if conclusion == "failure" {
                        "failure"
                    } else {
                        "timed_out"
                    }
                )));
                assert!(p.iter().all(|s| !s.contains('\u{1b}') && !s.contains('\n')));
            }
        }
    }
    // Each rerun starts the continuation allowance again, including on a resumed PR
    // that itself had to call shipcraft pr because GitHub temporarily hid the suite.
    for conclusion in ["failure", "success"] {
        let mut f = setup(true);
        let second_refusal = Refusal::verbatim("shipcraft refused: PR #13 is not ready: CI was not green within 1800 s (suite pending); review did not run\nWhy: merging requires green CI and review on the latest PR commit\nNext: fix what the layer reported, commit and run shipcraft pr again").unwrap();
        f.pr_end = queue(vec![
            Err(ToolError::Refused(
                Refusal::verbatim(SUITE_REFUSAL).unwrap(),
            )),
            Ok(()),
        ]);
        if conclusion == "success" {
            f.pr_end = queue(vec![
                Err(ToolError::Refused(
                    Refusal::verbatim(SUITE_REFUSAL).unwrap(),
                )),
                Err(ToolError::Refused(second_refusal.clone())),
                Ok(()),
            ]);
            f.statuses = queue(vec![Ok(good()); 5]);
        }
        let j = JournalFake::new(&f);
        let a = ActionsFake::new(&f);
        *a.checks.borrow_mut() = vec![vec![], red_checks(4242), vec![], green_checks(4242)].into();
        let mut readings = vec![
            (4242, Ok(lost(4242, 1))),
            (4242, Ok(ended(4242, 2, Some(conclusion)))),
        ];
        if conclusion == "success" {
            // Step 5 calls shipcraft pr immediately. Its refusal leaves the old
            // failed check; Passed then triggers a fresh read before continuing.
            *a.checks.borrow_mut() = vec![
                vec![],
                red_checks(4242),
                red_checks(4242),
                vec![],
                green_checks(4242),
            ]
            .into();
            readings.push((4242, Ok(ended(4242, 2, Some("success")))));
        }
        a.readings(readings);
        let (r, p) = go(&j, &a);
        assert_eq!(a.calls(), ["rerun:4242"]);
        went_on(
            &j,
            &a,
            true,
            r,
            &p,
            if conclusion == "success" { 3 } else { 2 },
        );
        assert_eq!(
            p.iter()
                .filter(|s| s.ends_with("shipcraft pr refused:"))
                .count(),
            if conclusion == "success" { 2 } else { 1 }
        );
        if conclusion == "success" {
            assert_eq!(a.reads(), 3);
            assert_eq!(f.count("sleep"), 1);
            for refusal in [Refusal::verbatim(SUITE_REFUSAL).unwrap(), second_refusal] {
                let quoted = format!(
                    "{}: > {}",
                    me!(),
                    refusal.to_string().lines().next().unwrap()
                );
                assert_eq!(p.iter().filter(|s| *s == &quoted).count(), 1);
            }
            ordered(
                &f,
                &[
                    format!("{}: shipcraft pr refused:", me!()),
                    lost_line(4242, 1),
                    asked(4242, 1),
                    done(4242, 1, 2, "success"),
                    "pr".into(),
                    "actions:4242".into(),
                    "sleep".into(),
                    format!("checks:{H}:suite"),
                    format!("{}: shipcraft pr refused:", me!()),
                    "pr".into(),
                ],
            );
        }
    }
    // A red rerun with no suite gets another shipcraft pr; each distinct refusal
    // is quoted once even when both attempts are then judged lost.
    let mut f = setup(false);
    f.pr_end = queue(vec![
        Err(ToolError::Refused(
            Refusal::verbatim(SUITE_REFUSAL).unwrap()
        ));
        3
    ]);
    let j = JournalFake::new(&f);
    let a = ActionsFake::new(&f);
    *a.checks.borrow_mut() =
        vec![red_checks(4242), vec![], red_checks(4242), red_checks(4242)].into();
    a.readings(vec![
        (4242, Ok(lost(4242, 1))),
        (4242, Ok(lost(4242, 2))),
        (4242, Ok(lost(4242, 2))),
        (4242, Ok(lost(4242, 3))),
        (4242, Ok(lost(4242, 3))),
    ]);
    let (r, p) = go(&j, &a);
    assert_eq!(a.calls(), ["rerun:4242", "rerun:4242"]);
    assert_eq!(r.unwrap_err(), lost_refusal(&[(4242, 3)]));
    assert_eq!(f.count("pr"), 2);
    assert_eq!(
        p.iter()
            .filter(|s| s.ends_with("shipcraft pr refused:"))
            .count(),
        2
    );
    no_work(&j, &a, false, &p);
}
#[test]
fn a_pr_that_changed_before_the_call_is_not_rerun() {
    for mode in 0..5 {
        let mut f = setup(false);
        f.lookup = queue(vec![
            Ok(Some(pr(PrState::Open, H, None))),
            Ok(Some(changed_pr(mode))),
        ]);
        let j = JournalFake::new(&f);
        let a = ActionsFake::new(&f);
        *a.checks.borrow_mut() = vec![red_checks(4242); 3].into();
        a.readings(vec![
            (4242, Ok(ended(4242, 1, None))),
            (4242, Ok(lost(4242, 1))),
        ]);
        let (r, p) = go(&j, &a);
        assert!(a.calls().is_empty());
        assert_eq!(a.reads(), 2);
        assert_eq!(f.count("sleep"), 1);
        assert_eq!(f.count("pr"), 1);
        assert!(!p.iter().any(|s| s.contains("asked GitHub")));
        changed_result(mode, r, &p);
        no_work(&j, &a, false, &p);
    }
    // Without the new port, step 2 still checks for a PR that was merged meanwhile.
    for merged in [false, true] {
        let mut f = setup(false);
        f.lookup = queue(vec![
            Ok(Some(pr(PrState::Open, H, None))),
            Ok(Some(pr(
                if merged {
                    PrState::Merged
                } else {
                    PrState::Open
                },
                H,
                if merged { Some(M) } else { None },
            ))),
        ]);
        let j = JournalFake::new(&f);
        let a = ActionsFake::new(&f);
        let (r, p) = execute(&j, &a, true, false, 1);
        assert!(a.calls().is_empty());
        assert_eq!(f.count("pull_request"), 2);
        if merged {
            assert_eq!(r.unwrap().merge_commit(), sha(M));
        } else {
            assert_eq!(r.unwrap_err(), lost_refusal(&[(4242, 1)]));
        }
        no_work(&j, &a, false, &p);
    }
}
fn cancelled_refusal(run: u64, k: u32) -> Refusal {
    Refusal::new(
        me!(),
        &format!("rerun {k} of 2 of Actions run {run} was cancelled on PR #13"),
        &format!(
            "the rerun ended cancelled and the PR is still open at {H}, so it says nothing about the code; shipmaster started no fix session and counted no CI round"
        ),
        lost_refusal(&[(run, k)]).next(),
    )
}
#[test]
fn a_cancelled_rerun_stops_for_a_person() {
    for k in [1, 2] {
        for mode in 0..6 {
            let mut f = setup(false);
            if mode < 5 {
                f.lookup = queue(vec![
                    Ok(Some(pr(PrState::Open, H, None))),
                    Ok(Some(pr(PrState::Open, H, None))),
                    Ok(Some(changed_pr(mode))),
                ]);
            }
            let j = JournalFake::new(&f);
            let a = ActionsFake::new(&f);
            a.readings(vec![
                (4242, Ok(lost(4242, k))),
                (4242, Ok(ended(4242, k + 1, Some("cancelled")))),
            ]);
            let (r, p) = go(&j, &a);
            assert_eq!(a.calls(), ["rerun:4242"]);
            assert_eq!(f.count("pr"), 1);
            if mode < 5 {
                changed_result(mode, r, &p);
            } else {
                assert_eq!(r.unwrap_err(), cancelled_refusal(4242, k));
                assert!(a.notices.borrow().is_empty());
            }
            no_work(&j, &a, false, &p);
        }
    }
    // A successful neighbour is excluded from the cancelled refusal's Next.
    for cancelled_first in [false, true] {
        let f = setup(false);
        let j = JournalFake::new(&f);
        let mut a = ActionsFake::new(&f);
        two_runs(&mut a);
        let index = if cancelled_first { 2 } else { 3 };
        let run = if cancelled_first { 4242 } else { 4243 };
        a.attempts.borrow_mut()[index].1 = Ok(ended(run, 2, Some("cancelled")));
        let (r, p) = go(&j, &a);
        assert_eq!(r.unwrap_err(), cancelled_refusal(run, 1));
        assert_eq!(f.count("pr"), 1);
        assert!(a.notices.borrow().is_empty());
        no_work(&j, &a, false, &p);
    }
}
#[test]
fn a_checkout_that_moved_stops_the_run() {
    for moved in 0..3 {
        for conclusion in ["success", "failure", "lost"] {
            for merged in [false, true] {
                let mut f = setup(false);
                let branch = if moved == 1 { BRANCH } else { "another-branch" };
                let head = if moved == 0 { H } else { N };
                // The fresh mechanical run reads main, then the created branch. The
                // next reads are precisely the checkout guard after the rerun.
                f.branches = queue(paths(&["main", BRANCH, branch]));
                f.heads = queue(vec![
                    Ok(R.into()),
                    Ok(H.into()),
                    Ok(H.into()),
                    Ok(head.into()),
                ]);
                if merged {
                    f.lookup = queue(vec![
                        Ok(Some(pr(PrState::Open, H, None))),
                        Ok(Some(pr(PrState::Open, H, None))),
                        Ok(Some(pr(PrState::Merged, H, Some(M)))),
                    ]);
                }
                let j = JournalFake::new(&f);
                let a = ActionsFake::new(&f);
                a.readings(vec![
                    (4242, Ok(lost(4242, 1))),
                    (
                        4242,
                        Ok(if conclusion == "lost" {
                            lost(4242, 2)
                        } else {
                            ended(4242, 2, Some(conclusion))
                        }),
                    ),
                ]);
                let (r, p) = go(&j, &a);
                assert_eq!(a.calls(), ["rerun:4242"]);
                assert_eq!(f.count("pr"), 1);
                if merged {
                    assert_eq!(r.unwrap().merge_commit(), sha(M));
                } else {
                    assert_eq!(
                        r.unwrap_err(),
                        Refusal::new(
                            me!(),
                            &format!(
                                "the checkout moved while shipmaster waited for a rerun: {branch} at {head}"
                            ),
                            &format!(
                                "shipmaster goes on only on {BRANCH} at {H}, the commit whose CI it judged"
                            ),
                            &format!(
                                "put this checkout back on {BRANCH} at {H} (keep anything else on another branch), then run shipmaster run again"
                            )
                        )
                    );
                }
                no_work(&j, &a, false, &p);
            }
        }
    }
}
#[test]
fn an_older_attempt_is_read_again_and_never_rerun() {
    for stale in [2, 3] {
        let f = setup(false);
        let j = JournalFake::new(&f);
        let a = ActionsFake::new(&f);
        *a.checks.borrow_mut() = vec![red_checks(4242); 5].into();
        let mut v = vec![(4242, Ok(lost(4242, 1))), (4242, Ok(lost(4242, 2)))];
        v.extend(vec![(4242, Ok(lost(4242, 1))); stale]);
        v.extend([
            (4242, Ok(lost(4242, 2))),
            (4242, Ok(ended(4242, 3, Some("success")))),
        ]);
        a.readings(v);
        // A current read on the third judgement is followed by green checks only
        // after the second rerun. Never change checks to hide an old attempt.
        if stale == 2 {
            a.checks.borrow_mut().push_back(green_checks(4242));
            a.checks.borrow_mut().remove(4);
        }
        let (r, p) = go(&j, &a);
        if stale == 2 {
            assert_eq!(a.calls(), ["rerun:4242", "rerun:4242"]);
            went_on(&j, &a, false, r, &p, 2);
            assert!(p.contains(&asked(4242, 2)));
        } else {
            assert_eq!(a.calls(), ["rerun:4242"]);
            assert!(r.unwrap_err().what().contains("has not ended"));
            assert_eq!(f.count("pr"), 1);
            no_work(&j, &a, false, &p);
        }
        assert_eq!(f.count("sleep"), 2);
    }
    let f = setup(false);
    let j = JournalFake::new(&f);
    let a = ActionsFake::new(&f);
    a.readings(vec![
        (4242, Ok(lost(4242, 1))),
        (4242, Ok(ended(4242, 3, None))),
        (4242, Ok(ended(4242, 2, Some("success")))),
        (4242, Ok(ended(4242, 3, Some("success")))),
    ]);
    let (r, p) = go(&j, &a);
    went_on(&j, &a, false, r, &p, 2);
    assert_eq!(f.count("sleep"), 2);
    assert_eq!(a.reads(), 4);
    assert!(p.contains(&done(4242, 1, 3, "success")));
    assert!(!p.contains(&done(4242, 1, 2, "success")));
}
#[test]
fn an_older_attempts_jobs_are_not_judged() {
    // Attempt 1, which a person reran, ended for real. Its answer, read again after
    // attempt 3, says nothing about attempt 3: neither a CI round nor a go-on.
    for conclusion in ["failure", "success"] {
        let f = setup(false);
        let j = JournalFake::new(&f);
        let a = ActionsFake::new(&f);
        *a.checks.borrow_mut() = vec![red_checks(4242); 8].into();
        let old = ActionsAttempt::new(
            4242,
            1,
            sha(H),
            Some(conclusion),
            vec![
                ActionsJob::new("test-macos", Some(conclusion), true, t(0), Some(t(10))),
                ActionsJob::new("suite", Some(conclusion), true, t(10), Some(t(20))),
            ],
        );
        let mut v = vec![(4242, Ok(lost(4242, 2))), (4242, Ok(lost(4242, 3)))];
        v.extend(vec![(4242, Ok(old)); 3]);
        a.readings(v);
        let (r, p) = go(&j, &a);
        assert!(
            r.unwrap_err().what().contains("has not ended"),
            "{conclusion}"
        );
        assert_eq!(a.calls(), ["rerun:4242"], "{conclusion}");
        assert_eq!(f.count("pr"), 1, "{conclusion}");
        no_work(&j, &a, false, &p);
    }
}
