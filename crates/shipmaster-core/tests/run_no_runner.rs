#![allow(dead_code)] // Helpers copied unchanged from run_item.rs.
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
        Ok(pop(&self.branches))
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
}
impl<'a> ActionsFake<'a> {
    fn new(f: &'a Fake) -> Self {
        Self {
            f,
            mode: CiMode::Recheck(paths(&["suite"])),
            checks: queue(vec![
                vec![check("suite", StatusState::Failure, Some(4242))];
                8
            ]),
            attempts: queue(vec![(4242, Ok(action(4242, Some("failure")))); 8]),
            notices: RefCell::new(vec![]),
        }
    }
    fn reads(&self) -> usize {
        self.f
            .calls()
            .iter()
            .filter(|s| s.starts_with("actions:"))
            .count()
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
impl Notifier for ActionsFake<'_> {
    fn notify(&self, notice: &Notice) -> Result<(), ToolError> {
        self.notices.borrow_mut().push(notice.clone());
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
fn action(run: u64, conclusion: Option<&str>) -> ActionsAttempt {
    let mut jobs = vec![
        ActionsJob::new("test-macos", Some("cancelled"), false, t(0), Some(t(15))),
        ActionsJob::new("suite", Some("failure"), true, t(15), Some(t(20))),
    ];
    if conclusion == Some("success") {
        jobs = vec![ActionsJob::new(
            "suite",
            Some("success"),
            true,
            t(0),
            Some(t(20)),
        )];
    }
    ActionsAttempt::new(run, 3, sha(H), conclusion, jobs)
}
fn real_action(run: u64) -> ActionsAttempt {
    ActionsAttempt::new(
        run,
        3,
        sha(H),
        Some("failure"),
        vec![
            ActionsJob::new("test", Some("failure"), true, t(0), Some(t(10))),
            ActionsJob::new("suite", Some("failure"), true, t(10), Some(t(20))),
        ],
    )
}
fn setup(resumed: bool) -> Fake {
    let mut f = if resumed {
        resumed_pr(true)
    } else {
        mechanical()
    };
    f.statuses = queue(vec![Ok(vec![good()[0].clone()]); 16]);
    f.lookup = queue(vec![Ok(Some(pr(PrState::Open, H, None))); 8]);
    f.views = queue(vec![Ok(pr(PrState::Merged, H, Some(M)))]);
    if !resumed {
        f.pr_end = queue(vec![Err(ToolError::Refused(
            Refusal::verbatim(SUITE_REFUSAL).unwrap(),
        ))]);
    }
    f
}
fn execute(
    j: &JournalFake<'_>,
    a: &ActionsFake<'_>,
    attach: bool,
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
    if attach {
        ports = ports.with_actions_runs(a);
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
fn lost_refusal(runs: &[u64]) -> Refusal {
    let jobs = runs
        .iter()
        .map(|r| format!("test-macos (run {r}, attempt 3)"))
        .collect::<Vec<_>>()
        .join("; ");
    let reruns = runs
        .iter()
        .map(|r| format!("gh run rerun {r} --failed"))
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
fn no_work(j: &JournalFake<'_>, a: &ActionsFake<'_>, resumed: bool, p: &[String]) {
    assert_eq!(j.f.count("run"), usize::from(!resumed));
    assert!(
        !j.rows
            .borrow()
            .iter()
            .any(|r| matches!(r,JournalRow::Start(s) if s.key().phase() == Phase::Fix))
    );
    if p.iter().any(|s| s.contains("waiting for your merge")) {
        assert!(
            a.notices
                .borrow()
                .iter()
                .all(|n| n.kind() == NoticeKind::MergeWait)
        );
    } else {
        assert!(a.notices.borrow().is_empty());
    }
    assert!(!j.f.calls().iter().any(|s| s.starts_with("log:")));
    assert!(
        !p.iter()
            .any(|s| s.contains("ci failed") || s.contains("fix started"))
    );
}
fn lost_line(runs: &[u64]) -> String {
    format!(
        "{}: no runner at {H}: {}; no fix session and no CI round",
        me!(),
        runs.iter()
            .map(|r| format!("test-macos (run {r}, attempt 3)"))
            .collect::<Vec<_>>()
            .join("; ")
    )
}
fn wait_line(run: u64) -> String {
    format!(
        "{}: run {run} has not ended at {H}; reading it again in 30 s",
        me!()
    )
}
fn tail(p: &[String], waits: &[String], quoted: bool, lost: Option<&str>) {
    let start = p
        .iter()
        .position(|s| s == &format!("{}: pr #13 {U} at {H}", me!()))
        .unwrap();
    let mut expected = waits.to_vec();
    if quoted {
        expected.push(format!("{}: shipcraft pr refused:", me!()));
        expected.extend(SUITE_REFUSAL.lines().map(|s| format!("{}: > {s}", me!())));
    }
    if let Some(line) = lost {
        expected.push(line.into());
    }
    assert_eq!(&p[start + 1..], expected);
}
#[test]
fn a_lost_runner_starts_no_session_and_counts_no_round() {
    let f = setup(false);
    let j = JournalFake::new(&f);
    let a = ActionsFake::new(&f);
    let (r, p) = execute(&j, &a, true, 1);
    assert_eq!(r.unwrap_err(), lost_refusal(&[4242]));
    assert_eq!(a.reads(), 1);
    no_work(&j, &a, false, &p);
    tail(&p, &[], true, Some(&lost_line(&[4242])));
}
#[test]
fn a_run_that_has_not_ended_is_read_again() {
    for reads in [2, 3, 4] {
        let f = setup(false);
        let j = JournalFake::new(&f);
        let a = ActionsFake::new(&f);
        *a.attempts.borrow_mut() = (1..=3)
            .map(|n| {
                (
                    4242,
                    Ok(action(
                        4242,
                        if n >= reads { Some("failure") } else { None },
                    )),
                )
            })
            .collect();
        let (r, p) = execute(&j, &a, true, 1);
        let expected = if reads == 4 {
            Refusal::new(
                me!(),
                &format!("Actions run 4242 has not ended at {H} on PR #13"),
                "suite failed, and GitHub gives the run no conclusion yet, so shipmaster cannot tell a failed test from a job with no runner; it started no fix session and counted no CI round",
                "wait until the run ends (gh run watch 4242), then run shipmaster run again",
            )
        } else {
            lost_refusal(&[4242])
        };
        assert_eq!(r.unwrap_err(), expected);
        assert_eq!(f.count("sleep"), reads.min(3) - 1);
        assert_eq!(a.reads(), reads.min(3));
        no_work(&j, &a, false, &p);
        let lost = lost_line(&[4242]);
        tail(
            &p,
            &vec![wait_line(4242); reads.min(3) - 1],
            true,
            if reads == 4 {
                None
            } else {
                Some(lost.as_str())
            },
        );
        assert_eq!(
            f.calls()
                .iter()
                .filter(|s| s.starts_with("statuses:"))
                .count(),
            reads.min(3)
        );
        assert_eq!(
            f.calls()
                .iter()
                .filter(|s| s.starts_with("checks:"))
                .count(),
            reads.min(3)
        );
    }
}
#[test]
fn a_run_that_cannot_be_read_opens_the_round() {
    for attach in [true, false] {
        let mut f = round(true, FixReason::Ci);
        f.statuses = queue(vec![Ok(vec![good()[0].clone()]), Ok(good())]);
        let j = JournalFake::new(&f);
        let a = ActionsFake::new(&f);
        *a.checks.borrow_mut() = vec![
            vec![check("suite", StatusState::Failure, Some(4242))],
            vec![check("suite", StatusState::Success, Some(4242))],
        ]
        .into();
        *a.attempts.borrow_mut() = vec![(4242, Err(fail("gh api", "HTTP 502: boom")))].into();
        let (r, p) = execute(&j, &a, attach, 2);
        assert!(r.is_ok(), "{r:?}\n{p:?}");
        assert_eq!(f.count("run"), 2);
        if !attach {
            assert_eq!(a.reads(), 0);
        }
        assert_eq!(f.count("log:4242"), 1);
        assert!(
            p.iter()
                .any(|s| s.contains("ci failed") && s.contains("round 1 of 2"))
        );
        assert!(
            !p.iter()
                .any(|s| s.contains("no runner at") || s.contains("has not ended"))
        );
    }
}
#[test]
fn every_failed_check_must_be_a_lost_runner() {
    for mode in 0..7 {
        let mut f = setup(false);
        if mode == 6 {
            f.statuses = queue(vec![Ok(vec![
                good()[0].clone(),
                CommitStatus::new("suite", StatusState::Failure, "failed"),
            ])]);
        }
        let j = JournalFake::new(&f);
        let mut a = ActionsFake::new(&f);
        a.mode = CiMode::Recheck(paths(&["suite", "mac"]));
        let first = vec![check("suite", StatusState::Failure, Some(4242))];
        let second = vec![check(
            "mac",
            StatusState::Failure,
            if mode == 5 {
                None
            } else {
                Some(if mode == 1 { 4242 } else { 4243 })
            },
        )];
        *a.checks.borrow_mut() = [first.clone(), second.clone(), first, second].into();
        let other = if mode == 2 {
            action(4243, None)
        } else if mode == 3 {
            action(4243, Some("success"))
        } else if mode == 4 {
            real_action(4243)
        } else {
            action(4243, Some("failure"))
        };
        // Name the second failed check with the lost job itself.
        let mac_attempt = |run, conclusion| {
            ActionsAttempt::new(
                run,
                3,
                sha(H),
                conclusion,
                vec![ActionsJob::new(
                    "mac",
                    Some("cancelled"),
                    false,
                    t(0),
                    Some(t(15)),
                )],
            )
        };
        *a.attempts.borrow_mut() = vec![
            (4242, Ok(action(4242, Some("failure")))),
            (
                4243,
                Ok(if matches!(mode, 0 | 2) {
                    mac_attempt(4243, if mode == 2 { None } else { Some("failure") })
                } else {
                    other
                }),
            ),
            (4242, Ok(action(4242, Some("failure")))),
            (4243, Ok(mac_attempt(4243, Some("failure")))),
        ]
        .into();
        if mode == 1 {
            let combined = ActionsAttempt::new(
                4242,
                3,
                sha(H),
                Some("failure"),
                vec![
                    ActionsJob::new("test-macos", Some("cancelled"), false, t(0), Some(t(15))),
                    ActionsJob::new("mac", Some("cancelled"), false, t(0), Some(t(15))),
                    ActionsJob::new("suite", Some("failure"), true, t(15), Some(t(20))),
                ],
            );
            *a.attempts.borrow_mut() = vec![(4242, Ok(combined))].into();
        }
        if mode == 3 {
            a.attempts.borrow_mut()[1].1 = Ok(ActionsAttempt::new(
                4243,
                3,
                sha(H),
                Some("success"),
                vec![ActionsJob::new(
                    "mac",
                    Some("success"),
                    true,
                    t(0),
                    Some(t(15)),
                )],
            ));
        }
        let (r, p) = execute(&j, &a, true, 1);
        if mode >= 4 {
            assert!(p.iter().any(|s| s.contains("ci failed")), "{r:?} {p:?}");
            if mode >= 5 {
                assert_eq!(a.reads(), 0);
            }
            continue;
        }
        let (jobs, reruns) = if mode == 1 {
            (
                "test-macos, mac (run 4242, attempt 3)",
                "gh run rerun 4242 --failed",
            )
        } else {
            (
                "test-macos (run 4242, attempt 3); mac (run 4243, attempt 3)",
                "gh run rerun 4242 --failed && gh run rerun 4243 --failed",
            )
        };
        let refusal = r.unwrap_err();
        assert_eq!(
            refusal.what(),
            format!("GitHub gave no runner to {jobs} on PR #13")
        );
        assert!(refusal.next().contains(reruns));
        assert!(p.contains(&format!(
            "{}: no runner at {H}: {jobs}; no fix session and no CI round",
            me!()
        )));
        assert_eq!(
            a.reads(),
            if mode == 1 {
                1
            } else if matches!(mode, 2 | 3) {
                4
            } else {
                2
            }
        );
        assert_eq!(f.count("sleep"), usize::from(matches!(mode, 2 | 3)));
        assert_eq!(
            p.iter().filter(|s| s.contains("has not ended")).count(),
            usize::from(mode == 2)
        );
        no_work(&j, &a, false, &p);
    }
}
#[test]
fn a_resumed_pr_with_a_lost_runner_refuses_the_same() {
    for refused_fix in [false, true] {
        let f = setup(true);
        let mut j = JournalFake::new(&f);
        if refused_fix {
            let mut rows = baseline_rows("901");
            rows.extend([
                fix_start("901", 1, 1, FixReason::Ci, H, false),
                fix_end("901", 1, 1, AttemptResult::Refused, None, None),
            ]);
            set_rows(&mut j, rows);
        }
        let a = ActionsFake::new(&f);
        let (r, p) = execute(&j, &a, true, 1);
        assert_eq!(r.unwrap_err(), lost_refusal(&[4242]));
        assert_eq!(f.count("pr"), 0);
        no_work(&j, &a, true, &p);
        tail(&p, &[], false, Some(&lost_line(&[4242])));
    }
}
#[test]
fn a_resumed_pr_with_no_review_runs_shipcraft_pr() {
    for recheck in [false, true] {
        for attach in [false, true] {
            for outcome in 0..4 {
                let mut f = setup(true);
                f.statuses = queue(vec![
                    Ok(vec![good()[0].clone()]),
                    Ok(if outcome == 1 {
                        vec![good()[0].clone()]
                    } else if outcome == 2 {
                        vec![
                            good()[0].clone(),
                            CommitStatus::new(
                                "shipcraft/review",
                                StatusState::Pending,
                                "review running",
                            ),
                        ]
                    } else {
                        good()
                    }),
                ]);
                if outcome == 2 {
                    f.statuses = queue(vec![Ok(vec![
                        good()[0].clone(),
                        CommitStatus::new(
                            "shipcraft/review",
                            StatusState::Pending,
                            "review running",
                        ),
                    ])]);
                }
                if outcome == 3 && !recheck {
                    f.statuses.borrow_mut()[1] = Ok(ci());
                }
                let j = JournalFake::new(&f);
                let mut a = ActionsFake::new(&f);
                if !recheck {
                    a.mode = CiMode::Status;
                }
                *a.checks.borrow_mut() = vec![
                    vec![check("suite", StatusState::Success, Some(4242))],
                    vec![check(
                        "suite",
                        if outcome == 3 {
                            StatusState::Failure
                        } else {
                            StatusState::Success
                        },
                        Some(4242),
                    )],
                ]
                .into();
                *a.attempts.borrow_mut() = vec![(4242, Ok(real_action(4242)))].into();
                let (r, p) = execute(&j, &a, attach, 1);
                assert_eq!(
                    f.count("pr"),
                    usize::from(outcome != 2),
                    "{outcome} {r:?} {p:?}"
                );
                if outcome == 0 {
                    assert!(r.is_ok(), "{r:?} {p:?}");
                    assert_eq!(p.iter().filter(|s| s.contains("ci passed")).count(), 2);
                }
                if outcome == 1 {
                    assert!(r.unwrap_err().what().contains("no shipcraft/review result"));
                }
                if outcome == 3 {
                    assert!(
                        p.iter()
                            .any(|s| s.contains("ci failed") && s.contains("round 1 of 1"))
                    );
                }
                assert_eq!(f.count("run"), 0);
            }
        }
    }
}
#[test]
fn a_resumed_pr_with_a_check_to_come_runs_shipcraft_pr() {
    for pending in 0..4 {
        for after in 0..3 {
            let mut f = setup(true);
            let first = if pending == 2 {
                vec![CommitStatus::new(
                    "shipcraft/ci",
                    StatusState::Pending,
                    "waiting",
                )]
            } else if pending == 3 {
                vec![]
            } else {
                vec![good()[0].clone()]
            };
            f.statuses = queue(vec![Ok(first), Ok(good())]);
            let j = JournalFake::new(&f);
            let a = ActionsFake::new(&f);
            *a.checks.borrow_mut() = vec![
                if pending == 0 {
                    vec![]
                } else {
                    vec![check(
                        "suite",
                        if pending == 1 {
                            StatusState::Pending
                        } else {
                            StatusState::Success
                        },
                        Some(4242),
                    )]
                },
                if after == 1 {
                    vec![]
                } else {
                    vec![check(
                        "suite",
                        if after == 2 {
                            StatusState::Failure
                        } else {
                            StatusState::Success
                        },
                        Some(4242),
                    )]
                },
            ]
            .into();
            let (r, p) = execute(&j, &a, true, 1);
            assert_eq!(f.count("pr"), 1, "{r:?} {p:?}");
            if after == 0 {
                assert!(r.is_ok(), "{r:?} {p:?}");
                assert_eq!(a.reads(), 0);
            }
            if after == 1 {
                assert!(
                    r.as_ref()
                        .unwrap_err()
                        .what()
                        .contains("GitHub CI was not green")
                );
                assert_eq!(a.reads(), 0);
            }
            if after == 2 {
                assert_eq!(r.unwrap_err(), lost_refusal(&[4242]));
            }
            assert_eq!(f.count("run"), 0);
        }
    }
    let mut f = setup(true);
    f.statuses = queue(vec![Ok(vec![])]);
    let j = JournalFake::new(&f);
    let mut a = ActionsFake::new(&f);
    a.mode = CiMode::Status;
    assert!(execute(&j, &a, true, 1).0.is_err());
    assert_eq!(f.count("pr"), 0);
}
#[test]
fn a_rerun_that_ends_while_shipmaster_reads_is_not_a_failure() {
    for resumed in [false, true] {
        for passed in [false, true] {
            for review_approved in [false, true] {
                for missing_check in [false, true] {
                    let mut f = setup(resumed);
                    f.statuses = queue(vec![
                        Ok(if review_approved {
                            good()
                        } else {
                            vec![good()[0].clone()]
                        }),
                        Ok(if review_approved {
                            good()
                        } else {
                            vec![good()[0].clone()]
                        }),
                        Ok(good()),
                    ]);
                    f.pr_end = queue(if resumed {
                        vec![Ok(())]
                    } else {
                        vec![
                            Err(ToolError::Refused(
                                Refusal::verbatim(SUITE_REFUSAL).unwrap(),
                            )),
                            Ok(()),
                        ]
                    });
                    let j = JournalFake::new(&f);
                    let a = ActionsFake::new(&f);
                    *a.attempts.borrow_mut() = vec![(
                        4242,
                        Ok(action(4242, if passed { Some("success") } else { None })),
                    )]
                    .into();
                    *a.checks.borrow_mut() = vec![
                        vec![check("suite", StatusState::Failure, Some(4242))],
                        if missing_check {
                            vec![]
                        } else {
                            vec![check("suite", StatusState::Success, Some(4242))]
                        },
                        vec![check("suite", StatusState::Success, Some(4242))],
                    ]
                    .into();
                    let (r, p) = execute(&j, &a, true, 1);
                    assert!(
                        r.is_ok(),
                        "resumed {resumed} passed {passed} approved {review_approved} missing {missing_check}: {r:?} {p:?}"
                    );
                    let goes_on = !(resumed && review_approved && !missing_check);
                    assert_eq!(f.count("pr"), usize::from(!resumed) + usize::from(goes_on));
                    assert_eq!(f.count("sleep"), 1);
                    assert_eq!(a.reads(), 1);
                    assert_eq!(
                        p.iter().filter(|s| s.contains("has not ended")).count(),
                        usize::from(!passed)
                    );
                    no_work(&j, &a, resumed, &p);
                    if goes_on {
                        let second = p
                            .iter()
                            .rposition(|s| s.contains("shipcraft pr started"))
                            .unwrap();
                        let approved = p
                            .iter()
                            .position(|s| s.contains("review approved"))
                            .unwrap();
                        assert!(second < approved);
                    }
                    if !resumed {
                        let quoted = p
                            .iter()
                            .position(|s| s.ends_with("shipcraft pr refused:"))
                            .unwrap();
                        let second = p
                            .iter()
                            .rposition(|s| s.contains("shipcraft pr started"))
                            .unwrap();
                        assert!(quoted < second);
                    }
                }
            }
        }
    }
    // The result of the second shipcraft pr replaces the first refusal.
    for outcome in 0..3 {
        let mut f = setup(false);
        let second = Refusal::new(
            "shipcraft",
            "second pr refused",
            "the review is not ready",
            "read its report",
        );
        f.pr_end = queue(vec![
            Err(ToolError::Refused(
                Refusal::verbatim(SUITE_REFUSAL).unwrap(),
            )),
            if outcome == 1 {
                Err(ToolError::Refused(second.clone()))
            } else {
                Ok(())
            },
        ]);
        let pending = vec![
            good()[0].clone(),
            CommitStatus::new(
                "shipcraft/review",
                StatusState::Pending,
                "review in progress",
            ),
        ];
        f.statuses = queue(vec![
            Ok(vec![good()[0].clone()]),
            Ok(if outcome == 2 {
                pending
            } else {
                vec![good()[0].clone()]
            }),
            Ok(if outcome == 1 {
                good()
            } else {
                vec![good()[0].clone()]
            }),
        ]);
        let j = JournalFake::new(&f);
        let a = ActionsFake::new(&f);
        *a.attempts.borrow_mut() = vec![(4242, Ok(action(4242, None)))].into();
        *a.checks.borrow_mut() = vec![
            vec![check("suite", StatusState::Failure, Some(4242))],
            vec![check("suite", StatusState::Success, Some(4242))],
            vec![check("suite", StatusState::Success, Some(4242))],
        ]
        .into();
        let (r, p) = execute(&j, &a, true, 1);
        let refusal = r.unwrap_err();
        assert_eq!(f.count("pr"), if outcome == 2 { 1 } else { 2 });
        if outcome == 0 {
            assert!(refusal.what().contains("no shipcraft/review result"));
        }
        if outcome == 1 {
            assert_eq!(refusal, second);
            assert_eq!(
                p.iter()
                    .filter(|s| s.ends_with("shipcraft pr refused:"))
                    .count(),
                2
            );
        }
        if outcome == 2 {
            assert_eq!(refusal, Refusal::verbatim(SUITE_REFUSAL).unwrap());
        }
        no_work(&j, &a, false, &p);
    }
    // A resumed head gets one continuation, even if its run changes during that call.
    for after in 0..3 {
        let mut f = setup(true);
        f.pr_end = queue(vec![Err(ToolError::Refused(
            Refusal::verbatim(SUITE_REFUSAL).unwrap(),
        ))]);
        f.statuses = queue(vec![
            Ok(vec![good()[0].clone()]),
            Ok(vec![good()[0].clone()]),
            Ok(if after == 2 {
                good()
            } else {
                vec![good()[0].clone()]
            }),
        ]);
        let j = JournalFake::new(&f);
        let a = ActionsFake::new(&f);
        *a.checks.borrow_mut() = vec![
            vec![check("suite", StatusState::Success, Some(4242))],
            vec![check("suite", StatusState::Failure, Some(4242))],
            if after == 0 {
                vec![]
            } else {
                vec![check("suite", StatusState::Success, Some(4242))]
            },
        ]
        .into();
        *a.attempts.borrow_mut() = vec![(4242, Ok(action(4242, None)))].into();
        let (r, p) = execute(&j, &a, true, 1);
        let refusal = r.unwrap_err();
        assert_eq!(f.count("pr"), 1);
        assert_eq!(a.reads(), 1);
        assert_eq!(f.count("sleep"), 1);
        if after == 0 {
            assert!(refusal.what().contains("GitHub CI was not green"));
        } else {
            assert_eq!(refusal, Refusal::verbatim(SUITE_REFUSAL).unwrap());
        }
        assert_eq!(
            p.iter()
                .filter(|s| s.ends_with("shipcraft pr refused:"))
                .count(),
            1
        );
        no_work(&j, &a, true, &p);
    }
    // A real failure can be fixed before the same run races its CI at the new head.
    {
        let mut f = round(true, FixReason::Ci);
        f.statuses = queue(vec![
            Ok(vec![good()[0].clone()]),
            Ok(vec![good()[0].clone()]),
            Ok(vec![good()[0].clone()]),
            Ok(good()),
        ]);
        f.lookup = queue(vec![
            Ok(Some(pr(PrState::Open, H, None))),
            Ok(Some(pr(PrState::Open, F1, None))),
            Ok(Some(pr(PrState::Open, F1, None))),
        ]);
        f.pr_end = queue(vec![
            Err(ToolError::Refused(
                Refusal::verbatim(SUITE_REFUSAL).unwrap(),
            )),
            Err(ToolError::Refused(
                Refusal::verbatim(SUITE_REFUSAL).unwrap(),
            )),
            Ok(()),
        ]);
        let j = JournalFake::new(&f);
        let a = ActionsFake::new(&f);
        *a.checks.borrow_mut() = vec![
            vec![check("suite", StatusState::Failure, Some(4242))],
            vec![check("suite", StatusState::Failure, Some(4243))],
            vec![check("suite", StatusState::Success, Some(4243))],
            vec![check("suite", StatusState::Success, Some(4243))],
        ]
        .into();
        *a.attempts.borrow_mut() = vec![
            (4242, Ok(real_action(4242))),
            (
                4243,
                Ok(ActionsAttempt::new(
                    4243,
                    3,
                    sha(F1),
                    None,
                    vec![ActionsJob::new("suite", None, true, t(0), None)],
                )),
            ),
        ]
        .into();
        let (r, p) = execute(&j, &a, true, 2);
        assert!(r.is_ok(), "{r:?} {p:?}");
        assert_eq!(f.count("pr"), 3);
        assert_eq!(f.count("run"), 2);
        assert_eq!(a.reads(), 2);
        assert_eq!(p.iter().filter(|s| s.contains("ci failed")).count(), 1);
        assert_eq!(p.iter().filter(|s| s.contains("fix started")).count(), 1);
        assert_eq!(
            j.rows
                .borrow()
                .iter()
                .filter(|r| matches!(r,JournalRow::Start(s) if s.key().phase() == Phase::Fix))
                .count(),
            1
        );
    }
    // A stale successful attempt does not hide a persistent failed check forever.
    let f = setup(false);
    let j = JournalFake::new(&f);
    let a = ActionsFake::new(&f);
    *a.attempts.borrow_mut() = vec![(4242, Ok(action(4242, Some("success")))); 3].into();
    let (r, p) = execute(&j, &a, true, 1);
    assert!(r.is_err());
    assert_eq!(a.reads(), 3);
    assert_eq!(f.count("sleep"), 2);
    assert!(!p.iter().any(|s| s.contains("has not ended")));
    assert!(p.iter().any(|s| s.contains("ci failed")));
}
