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
            read: Ok(JournalRead::new(JOURNAL, vec![], vec![])),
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
#[test] // criterion 5
fn no_round_matches_resumable_results_progress_ports_and_rows() {
    for n in 0..4 {
        let setup = || {
            let mut f = match n {
                0 => mechanical(),
                1 => behavior(0),
                _ => resumed_pr(false),
            };
            if n == 3 {
                f.dirty = queue(vec![paths(&["notes.txt"])]);
            }
            f
        };
        let f = setup();
        let old = setup();
        let j = JournalFake::new(&f);
        let twin = JournalFake::new(&old);
        let (r, p) = fixing(&j, &FixFake::new(&f));
        let (rr, pp) = resume(&twin, Ok(None));
        same_result(r, rr);
        assert_eq!(p, pp, "subcase {n}");
        assert_eq!(f.calls(), old.calls(), "subcase {n}");
        assert_eq!(*j.rows.borrow(), *twin.rows.borrow());
        assert!(!f.calls().iter().any(|s| s.starts_with("ci_record:")
            || s.starts_with("review:")
            || s.starts_with("protected:")
            || s.starts_with("changed_from:")));
    }
}
fn successful_round(reason: FixReason) {
    let f = round(false, reason);
    let j = JournalFake::new(&f);
    let x = FixFake::new(&f);
    if reason == FixReason::Review {
        *f.pr_end.borrow_mut() = vec![Err(refused()), Ok(())].into();
    }
    let (r, p) = fixing(&j, &x);
    let run = r.expect("fix then approved merge");
    assert_eq!(run.head(), sha(F1));
    assert_eq!(run.merge_commit(), sha(M));
    let old = behavior(0);
    let old_j = JournalFake::new(&old);
    let (_, pp) = resume(&old_j, Ok(None));
    let at_pr = pp
        .iter()
        .position(|s| s == &format!("{me}: pr #13 {U} at {H}", me = me!()))
        .unwrap();
    let mut want = pp[..=at_pr].to_vec();
    if reason == FixReason::Review {
        let end = want
            .iter_mut()
            .find(|s| s.as_str() == concat!(me!(), ": shipcraft pr ended: exit 0"))
            .unwrap();
        *end = concat!(me!(), ": shipcraft pr ended: refused").into();
        want.push(format!(
            "{me}: ci passed at {H}: on this machine: CI passed",
            me = me!()
        ));
        want.push(concat!(me!(), ": shipcraft pr refused:").into());
        want.extend(C.lines().map(|s| format!("{me}: > {s}", me = me!())));
    }
    want.extend([
        format!("{me}: {} at {H}: {} (round 1 of 2)", if reason == FixReason::Ci { "ci failed" } else { "review requested changes" }, if reason == FixReason::Ci { CI_DESC } else { REVIEW_DESC }, me = me!()),
        format!("{me}: fix started: claude ({} round 1 of 2) at {H}", reason.name(), me = me!()), concat!(me!(), ": fix ended: exit 0").into(), format!("{me}: fix committed at {F1}", me = me!()),
        concat!(me!(), ": shipcraft pr started: feat: item 002, A title").into(), concat!(me!(), ": shipcraft pr ended: exit 0").into(), format!("{me}: pr #13 {U} at {F1}", me = me!()),
        format!("{me}: ci passed at {F1}: on this machine: CI passed", me = me!()), format!("{me}: review approved at {F1}: on this machine: APPROVE, Blocking 0 (codex)", me = me!()),
        format!("{me}: waiting for your merge of PR #13 (shipcraft merge 13, or the button on {U}); {me} never merges", me = me!()), format!("{me}: merged {M}", me = me!()), concat!(me!(), ": done: item 002").into()
    ]);
    assert_eq!(p, want);
    let calls = without_progress(&f);
    let i = at(&calls, &format!("statuses:{H}"), 0) + 1;
    let mut tail = vec![if reason == FixReason::Ci {
        format!("ci_record:{GIT_DIR}:{COMMON}:{B}:{H}")
    } else {
        format!("review:13:{H}")
    }];
    tail.extend(paths(&[
        "brief:Green",
        "protected:",
        "journal:now",
        "journal:append:4",
        "run",
        "current_branch",
        "head",
        &format!("contains:{H}"),
        "changed_paths",
        &format!("changed_from:{H}"),
        &format!("protected:{FIX_PATH}"),
        "journal:now",
        "journal:append:5",
        "head",
        "pr",
        "pull_request",
        &format!("statuses:{F1}"),
        "pull_request_number",
        "journal:release",
    ]));
    assert_eq!(calls[i..], tail);
    let reqs = f.requests.borrow();
    let req = &reqs[2];
    assert_eq!(req.role(), &claude());
    assert_eq!(req.phase(), Phase::Fix);
    assert_eq!(req.dir(), Path::new("/work/project"));
    assert_eq!(req.timeout(), Duration::from_secs(3));
    assert_eq!(req.session_dir(), Some(Path::new(GIT_DIR)));
    let status = if reason == FixReason::Ci {
        ci()[0].clone()
    } else {
        review()[1].clone()
    };
    let ev = if reason == FixReason::Ci {
        FixEvidence::ci(sha(H), &status, &record())
    } else {
        FixEvidence::review(sha(H), &status, U, &comment())
    };
    assert_eq!(
        req.prompt(),
        FixPrompt::new(&f.spec, f.spec.path().unwrap(), &ev, 1, 2)
            .with_brief(GREEN_BRIEF)
            .to_string()
    );
    let mut rows = old_j.rows.borrow().clone();
    let time = match rows.last().unwrap() {
        JournalRow::End(e) => e.at().unix_millis() - t(0).unix_millis(),
        _ => panic!("end"),
    };
    rows.extend([
        fix_start("002", 1, time + 1, reason, H, true),
        fix_end(
            "002",
            1,
            time + 2,
            AttemptResult::Ok,
            Some(F1),
            Some(&SessionEnd::new(Some(0), false)),
        ),
    ]);
    assert_eq!(*j.rows.borrow(), rows);
    let args = f.pr_args.borrow();
    assert_eq!(args.len(), 2);
    assert_eq!(args[0], args[1]);
    assert_eq!(f.count("stage_all"), old.count("stage_all"));
    assert_eq!(
        f.calls()
            .iter()
            .filter(|s| s.starts_with("commit:"))
            .count(),
        old.calls()
            .iter()
            .filter(|s| s.starts_with("commit:"))
            .count()
    );
    j.released();
}
#[test] // criterion 6
fn ci_round_checks_facts_journals_fix_and_repeats_pr() {
    successful_round(FixReason::Ci);
}
#[test] // criterion 7
fn review_round_quotes_refusal_reads_comment_and_uses_green_brief() {
    successful_round(FixReason::Review);
}
#[test] // criterion 8
fn caps_count_failures_reset_ci_and_preserve_error_refusals() {
    for n in 0..6 {
        let reason = if n == 1 {
            FixReason::Review
        } else {
            FixReason::Ci
        };
        let mut f = round(false, reason);
        if n == 0 {
            f.statuses = queue(vec![Ok(ci()), Ok(ci())]);
        }
        if n == 1 {
            f.branches.borrow_mut().push_back(B.into());
            f.dirty.borrow_mut().push_back(vec![]);
            f.sessions
                .borrow_mut()
                .push_back(Ok(SessionEnd::new(Some(0), false)));
            f.heads = queue(vec![
                Ok(R.into()),
                Ok(H.into()),
                Ok(H.into()),
                Ok(F1.into()),
                Ok(F1.into()),
                Ok(F2.into()),
            ]);
            f.lookup
                .borrow_mut()
                .push_back(Ok(Some(pr(PrState::Open, F2, None))));
            f.statuses = queue(vec![Ok(review()), Ok(ci()), Ok(review())]);
        }
        if (2..5).contains(&n) {
            f.statuses = queue(vec![
                Ok(vec![CommitStatus::new(
                    "shipcraft/ci",
                    StatusState::Error,
                    "on this machine: CI refused (shipcraft pr output says why)",
                )]),
                Ok(good()),
            ]);
        }
        if n == 5 {
            let mut st = good();
            st[1] = CommitStatus::new(
                "shipcraft/review",
                StatusState::Error,
                "on this machine: review error (timeout)",
            );
            f.statuses = queue(vec![Ok(st)]);
        }
        let j = JournalFake::new(&f);
        let mut x = FixFake::new(&f);
        if n == 1 {
            x.ranges = queue(vec![Ok(paths(&[FIX_PATH])); 2]);
        }
        if n == 3 {
            x.records = queue(vec![Ok(None)]);
        }
        if n == 4 {
            x.records = queue(vec![Ok(Some(CiRecord::new(
                "no-report",
                "x",
                &[],
                record().log(),
            )))]);
        }
        let (r, p) = fixing(&j, &x);
        match n {
            0 | 1 => {
                assert_eq!(
                    r.unwrap_err(),
                    cap(reason, if n == 0 { F1 } else { F2 }),
                    "subcase {n}"
                );
                assert_eq!(
                    f.requests
                        .borrow()
                        .iter()
                        .filter(|r| r.phase() == Phase::Fix)
                        .count(),
                    if n == 0 { 1 } else { 2 }
                );
                assert_eq!(f.count("pr"), if n == 0 { 2 } else { 3 });
                assert_eq!(j.rows.borrow().len(), if n == 0 { 6 } else { 8 });
                assert_eq!(
                    f.calls()
                        .iter()
                        .filter(|s| s.starts_with("ci_record:"))
                        .count(),
                    1
                );
                assert_eq!(
                    p.last(),
                    Some(&format!(
                        "{me}: {} at {}: {} (round 2 of 2)",
                        if n == 0 {
                            "ci failed"
                        } else {
                            "review requested changes"
                        },
                        if n == 0 { F1 } else { F2 },
                        if n == 0 { CI_DESC } else { REVIEW_DESC },
                        me = me!()
                    ))
                );
                if n == 1 {
                    let lines = [
                        format!(
                            "{me}: review requested changes at {H}: {REVIEW_DESC} (round 1 of 2)",
                            me = me!()
                        ),
                        format!(
                            "{me}: ci failed at {F1}: {CI_DESC} (round 1 of 2)",
                            me = me!()
                        ),
                        format!(
                            "{me}: review requested changes at {F2}: {REVIEW_DESC} (round 2 of 2)",
                            me = me!()
                        ),
                    ];
                    assert!(at(&p, &lines[0], 0) < at(&p, &lines[1], 0));
                    assert!(at(&p, &lines[1], 0) < at(&p, &lines[2], 0));
                    assert!(f.calls().contains(&format!("changed_from:{F1}")));
                }
            }
            2 => {
                assert!(r.is_ok());
                assert!(p.contains(&format!("{me}: ci failed at {H}: on this machine: CI refused (shipcraft pr output says why) (round 1 of 2)", me = me!())));
            }
            _ => {
                let mut old = behavior(0);
                old.statuses = queue(vec![Ok(if n == 5 {
                    let mut s = good();
                    s[1] = CommitStatus::new(
                        "shipcraft/review",
                        StatusState::Error,
                        "on this machine: review error (timeout)",
                    );
                    s
                } else {
                    vec![CommitStatus::new(
                        "shipcraft/ci",
                        StatusState::Error,
                        "on this machine: CI refused (shipcraft pr output says why)",
                    )]
                })]);
                let old_j = JournalFake::new(&old);
                assert_eq!(
                    r.unwrap_err(),
                    resume(&old_j, Ok(None)).0.unwrap_err(),
                    "subcase {n}"
                );
                assert_eq!(f.count("run"), 2);
                no_fix_rows(&j);
                assert!(
                    !p.iter()
                        .any(|s| s.starts_with(concat!(me!(), ": ci failed")))
                );
                assert!(!f.calls().iter().any(|s| s.starts_with("review:")));
            }
        }
        j.released();
    }
}
#[test] // criterion 9
fn missing_evidence_bad_record_brief_and_config_refuse_before_fix_row() {
    for n in 0..6 {
        let f = round(
            false,
            if n == 2 {
                FixReason::Review
            } else {
                FixReason::Ci
            },
        );
        if n == 4 {
            *f.green_brief.borrow_mut() = vec![Some(GREEN_BRIEF.into()), None].into();
        }
        let j = JournalFake::new(&f);
        let mut x = FixFake::new(&f);
        match n {
            0 => x.records = queue(vec![Ok(None)]),
            1 => {
                x.records = queue(vec![Ok(Some(CiRecord::new(
                    "no-report",
                    "suite . did not write the JUnit report",
                    &[],
                    record().log(),
                )))])
            }
            2 => x.reviews = queue(vec![Ok(None)]),
            3 => x.records = queue(vec![Err(fail("shipcraft runs", "cannot read X: boom"))]),
            5 => x.protected = queue(vec![Err(fail("shipcraft config", "no test_globs"))]),
            _ => {}
        }
        let want = match n {
            0 => Refusal::new(
                me!(),
                &format!("no CI record of Shipcraft at {H}"),
                &format!(
                    "shipcraft/ci is failure at {H}: {CI_DESC}, but Shipcraft's last CI run record on {B} is not a failed run at {H}, or {GIT_DIR}/shipcraft/output/ci.log is missing"
                ),
                &format!(
                    "run shipcraft ci --base main on {B} to see the failure, fix it as AGENTS.md says, then run shipcraft pr on {B} and merge it yourself with shipcraft merge 13"
                ),
            ),
            1 => Refusal::new(
                me!(),
                &format!("Shipcraft's CI refused at {H} (no-report)"),
                "suite . did not write the JUnit report",
                &format!(
                    "run shipcraft ci --base main on {B}, fix what it says, then run shipcraft pr on {B} and merge it yourself with shipcraft merge 13"
                ),
            ),
            2 => Refusal::new(
                me!(),
                &format!("no review comment for {H} on PR #13"),
                &format!(
                    "shipcraft/review is failure at {H}: {REVIEW_DESC}, and no comment this account posted says CHANGES REQUESTED at {H}"
                ),
                &format!(
                    "read the review on {U} and start a review round on {B} as AGENTS.md says, then run shipcraft pr on {B} and merge it yourself with shipcraft merge 13"
                ),
            ),
            3 => Refusal::new(
                me!(),
                "shipcraft runs failed",
                "cannot read X: boom",
                &pr_next(),
            ),
            4 => Refusal::new(
                me!(),
                "no GREEN brief for the fix session",
                ".shipcraft/briefs/green.md does not exist, and the fix session of a behavior item follows it",
                &pr_next(),
            ),
            _ => Refusal::new(
                me!(),
                "shipcraft config failed",
                "no test_globs",
                &pr_next(),
            ),
        };
        assert_eq!(fixing(&j, &x).0.unwrap_err(), want, "subcase {n}");
        assert_eq!(f.count("run"), 2);
        no_fix_rows(&j);
        j.released();
    }
}
fn nothing_refusal() -> Refusal {
    Refusal::new(
        me!(),
        "the fix session changed nothing (claude, exit 0)",
        &format!("no commit on {B} after {H} and no change in the working tree"),
        &format!(
            "read the fix session's final message above, if any; if the fix needs a behavior change or a new or changed test, run a new RED, then a GREEN on {B} as AGENTS.md says; otherwise fix it by hand; then run shipcraft pr on {B} and merge it yourself with shipcraft merge 13"
        ),
    )
}
#[test] // criterion 10
fn bad_session_ends_fail_and_unchanged_fix_refuses_with_final_message() {
    for n in 0..4 {
        let mut f = round(false, FixReason::Ci);
        let end = match n {
            0 => Ok(SessionEnd::new(Some(1), false).with_final_message("cannot\nfix")),
            1 => Ok(SessionEnd::new(None, true)),
            2 => Err(missing()),
            _ => Ok(SessionEnd::new(Some(0), false).with_final_message("needs a test")),
        };
        *f.sessions.borrow_mut().back_mut().unwrap() = end.clone();
        if n == 3 {
            f.heads = queue(vec![Ok(R.into()), Ok(H.into()), Ok(H.into()), Ok(H.into())]);
        }
        let j = JournalFake::new(&f);
        let x = FixFake::new(&f);
        let (r, p) = fixing(&j, &x);
        let how = if n == 0 {
            "exit 1"
        } else {
            "timed out after 3 s"
        };
        let want = if n < 2 {
            Refusal::new(
                me!(),
                &format!("the fix session did not end cleanly (claude, {how})"),
                concat!(
                    me!(),
                    " judges a fix only after a session that exited 0 within its time"
                ),
                &next(H, B),
            )
        } else if n == 2 {
            missing_refusal(H)
        } else {
            nothing_refusal()
        };
        assert_eq!(r.unwrap_err(), want, "subcase {n}");
        if n == 0 {
            assert!(p.ends_with(&paths(&[
                concat!(me!(), ": fix ended: exit 1"),
                concat!(me!(), ": fix final message:"),
                concat!(me!(), ": > cannot"),
                concat!(me!(), ": > fix")
            ])));
        }
        if n == 2 {
            assert!(
                !p.iter()
                    .any(|s| s.starts_with(concat!(me!(), ": fix ended:")))
            );
        }
        let last = j.rows.borrow().last().unwrap().clone();
        let JournalRow::End(e) = last else {
            panic!("fix end")
        };
        assert_eq!(
            e.result(),
            if n == 3 {
                AttemptResult::Refused
            } else {
                AttemptResult::Failed
            }
        );
        assert_eq!(e.fix_commit(), None);
        assert_eq!(f.count("pr"), 1);
        j.released();
    }
}
#[test] // criterion 11
fn files_left_are_committed_only_when_unmoved_and_unprotected() {
    for n in 0..4 {
        let mut f = round(false, FixReason::Ci);
        f.heads = queue(if n == 3 {
            vec![Ok(R.into()), Ok(H.into()), Ok(H.into()), Ok(F1.into())]
        } else {
            vec![
                Ok(R.into()),
                Ok(H.into()),
                Ok(H.into()),
                Ok(H.into()),
                Ok(F1.into()),
            ]
        });
        *f.dirty.borrow_mut().back_mut().unwrap() = paths(match n {
            0 => &[FIX_PATH],
            1 => &["crates/demo/tests/red case.rs", "src/x.rs"],
            2 => &[".shipcraft.toml"],
            _ => &["notes.txt"],
        });
        let j = JournalFake::new(&f);
        let mut x = FixFake::new(&f);
        if n == 1 {
            x.protected = queue(vec![
                Ok(vec![]),
                Ok(paths(&["crates/demo/tests/red case.rs"])),
            ]);
        }
        let (r, p) = fixing(&j, &x);
        if n == 0 {
            assert!(r.is_ok());
            let calls = without_progress(&f);
            let i = at(&calls, "run", 2) + 1;
            assert_eq!(
                &calls[i..i + 10],
                paths(&[
                    "current_branch",
                    "head",
                    "changed_paths",
                    &format!("protected:{FIX_PATH}"),
                    "stage_all",
                    "commit:fix: ci round 1 for item 002",
                    "head",
                    &format!("changed_from:{H}"),
                    &format!("protected:{FIX_PATH}"),
                    "journal:now"
                ])
            );
            assert!(
                at(
                    &p,
                    concat!(me!(), ": commit: fix: ci round 1 for item 002"),
                    0
                ) < at(&p, &format!("{me}: fix committed at {F1}", me = me!()), 0)
            );
        } else {
            let want = if n < 3 {
                protected_refusal(
                    &[if n == 1 {
                        "crates/demo/tests/red case.rs"
                    } else {
                        ".shipcraft.toml"
                    }],
                    "left in the tree",
                )
            } else {
                Refusal::new(
                    me!(),
                    "the fix session left a partial fix (claude, exit 0)",
                    &format!(
                        "it committed after {H} and left 1 changed path(s) uncommitted, and {me} cannot tell which belong with its commits",
                        me = me!()
                    ),
                    &next(H, B),
                )
            };
            assert_eq!(r.unwrap_err(), want, "subcase {n}");
            let calls = without_progress(&f);
            let i = at(&calls, "run", 2);
            assert!(
                !calls[i..]
                    .iter()
                    .any(|s| s == "stage_all" || s.starts_with("commit:"))
            );
            let d = at(&calls, "changed_paths", 4);
            assert!(!calls[d + 1..].iter().any(|s| s == "head"));
        }
        j.released();
    }
}
#[test] // criterion 12
fn commits_cannot_touch_protected_paths_rewrite_switch_or_undo() {
    for n in 0..5 {
        let f = round(false, FixReason::Ci);
        let j = JournalFake::new(&f);
        let mut x = FixFake::new(&f);
        match n {
            0 => x.ranges = queue(vec![Ok(paths(&[".shipcraft/locks/b.json", FIX_PATH]))]),
            1 => {
                x.ranges = queue(vec![Ok(paths(&["crates/demo/tests/a.rs", "src/y.rs"]))]);
                x.protected = queue(vec![Ok(vec![]), Ok(paths(&["crates/demo/tests/a.rs"]))]);
            }
            2 => *f.ancestor.borrow_mut() = vec![true, false].into(),
            3 => *f.branches.borrow_mut().back_mut().unwrap() = "other".into(),
            _ => x.ranges = queue(vec![Ok(vec![])]),
        }
        let want = match n {
            0 | 1 => protected_refusal(
                &[if n == 0 {
                    ".shipcraft/locks/b.json"
                } else {
                    "crates/demo/tests/a.rs"
                }],
                &format!("committed after {H}"),
            ),
            2 => Refusal::new(
                me!(),
                &format!("the fix session rewrote {B}"),
                &format!(
                    "{H}, the PR head CI and review judged, is no longer an ancestor of HEAD {F1}; {me} judges only commits on top of it",
                    me = me!()
                ),
                &next(H, B),
            ),
            3 => Refusal::new(
                me!(),
                &format!("the fix session left {B}: other is checked out"),
                concat!(me!(), " reads a fix's facts only on the item's branch"),
                &next(H, B),
            ),
            _ => Refusal::new(
                me!(),
                &format!("the fix session's commits change nothing against {H}"),
                "its commits undo each other, so CI and review would judge the same tree again",
                &next(H, B),
            ),
        };
        assert_eq!(fixing(&j, &x).0.unwrap_err(), want, "subcase {n}");
        assert_eq!(f.count("pr"), 1);
        let rows = j.rows.borrow();
        let JournalRow::End(end) = rows.last().unwrap() else {
            panic!("end")
        };
        assert_eq!(end.result(), AttemptResult::Refused);
        assert_eq!(end.fix_commit(), None);
        if n == 3 {
            let c = without_progress(&f);
            let i = at(&c, "current_branch", 3);
            assert!(!c[i + 1..].iter().any(|s| s == "head"));
        }
        j.released();
    }
}
#[test] // criterion 13
fn mechanical_fix_has_no_brief_or_lock_and_repeats_same_pr() {
    let f = round(true, FixReason::Ci);
    let j = JournalFake::new(&f);
    let x = FixFake::new(&f);
    assert!(fixing(&j, &x).0.is_ok());
    assert!(!f.calls().iter().any(|s| s.starts_with("brief:")));
    let reqs = f.requests.borrow();
    let req = &reqs[1];
    assert_eq!(req.phase(), Phase::Fix);
    assert_eq!(
        req.prompt(),
        FixPrompt::new(
            &f.spec,
            PATH,
            &FixEvidence::ci(sha(H), &ci()[0], &record()),
            1,
            2
        )
        .to_string()
    );
    let rows = j.rows.borrow();
    let JournalRow::Start(start) = &rows[2] else {
        panic!("start")
    };
    assert_eq!(start.lock(), None);
    let args = f.pr_args.borrow();
    assert_eq!(args.len(), 2);
    assert_eq!(args[0], args[1]);
    assert_eq!(args[0].0, "chore: item 901, Fix a word");
    j.released();
}
#[test] // criterion 14
fn journal_replay_counts_rounds_since_last_green_and_open_attempt_repeats() {
    for n in 0..8 {
        let fresh = n == 7;
        let mut f = if fresh {
            round(false, FixReason::Ci)
        } else {
            resumed_pr(false)
        };
        f.statuses = queue(vec![Ok(if n == 5 { review() } else { ci() })]);
        f.sessions = queue(if fresh {
            vec![
                Ok(SessionEnd::new(Some(0), false)),
                Ok(SessionEnd::new(Some(0), false)),
                Err(missing()),
            ]
        } else {
            vec![Err(missing())]
        });
        if !fresh {
            f.branches.borrow_mut().push_back(B.into());
            f.dirty.borrow_mut().push_back(vec![]);
        }
        let mut rows = if fresh {
            vec![
                s("002", Phase::Green, 1, &claude(), 1),
                e("002", Phase::Green, 1, 1, AttemptResult::Ok, None),
            ]
        } else {
            baseline_rows("002")
        };
        let reason = if n == 5 {
            FixReason::Review
        } else {
            FixReason::Ci
        };
        if n > 0 {
            let id = if n == 6 { "901" } else { "002" };
            rows.push(fix_start(
                id,
                1,
                1,
                reason,
                if n == 1 { H } else { N },
                true,
            ));
            if n != 1 {
                rows.push(fix_end(
                    id,
                    1,
                    1,
                    if n == 3 || n == 4 {
                        AttemptResult::Refused
                    } else {
                        AttemptResult::Ok
                    },
                    if n == 2 || n == 5 { Some(H) } else { None },
                    None,
                ));
            }
            if n == 3 {
                rows.extend([
                    s("002", Phase::Green, 2, &claude(), 1),
                    e("002", Phase::Green, 2, 1, AttemptResult::Ok, None),
                ]);
            }
        }
        let mut j = JournalFake::new(&f);
        set_rows(&mut j, rows.clone());
        let x = FixFake::new(&f);
        let (r, p) = fixing(&j, &x);
        if [2, 4, 5].contains(&n) {
            let want = cap(reason, H);
            assert_eq!(r.unwrap_err(), want, "subcase {n}");
            assert_eq!(f.count("run"), 0);
            assert!(j.rows.borrow().is_empty());
            if n == 2 {
                let mut again = resumed_pr(false);
                again.statuses = queue(vec![Ok(ci())]);
                let mut jj = JournalFake::new(&again);
                set_rows(&mut jj, rows);
                assert_eq!(fixing(&jj, &FixFake::new(&again)).0.unwrap_err(), want);
                assert!(jj.rows.borrow().is_empty());
                assert_eq!(again.count("run"), 0);
                jj.released();
            }
        } else {
            assert_eq!(r.unwrap_err(), missing_refusal(H), "subcase {n}");
            assert!(p.contains(&format!(
                "{me}: ci failed at {H}: {CI_DESC} (round 1 of 2)",
                me = me!()
            )));
            let attempt = if n == 1 || n == 3 || fresh { 2 } else { 1 };
            let appended = j.rows.borrow();
            let i = appended
                .iter()
                .position(
                    |row| matches!(row, JournalRow::Start(s) if s.key().phase() == Phase::Fix),
                )
                .unwrap();
            let JournalRow::Start(start) = &appended[i] else {
                unreachable!()
            };
            assert_eq!(start.key(), &AttemptKey::new("002", Phase::Fix, attempt));
            assert_eq!(start.lock(), Some(LOCK));
            assert_eq!(start.fix(), Some((FixReason::Ci, sha(H))));
            let JournalRow::End(end) = &appended[i + 1] else {
                panic!("end")
            };
            assert_eq!(end.result(), AttemptResult::Failed);
            if n == 1 {
                assert_eq!(p[0], notice("fix", 1, "002"));
                assert_eq!(appended[0], interrupted(rows.last().unwrap(), 2));
            }
        }
        j.released();
    }
}
#[test] // criterion 15
fn same_head_refused_or_failed_attempt_stops_before_evidence_or_session() {
    for (reason, result) in [
        (FixReason::Ci, AttemptResult::Refused),
        (FixReason::Ci, AttemptResult::Failed),
        (FixReason::Review, AttemptResult::Refused),
    ] {
        let mut f = resumed_pr(false);
        f.statuses = queue(vec![Ok(if reason == FixReason::Ci {
            ci()
        } else {
            review()
        })]);
        let mut rows = baseline_rows("002");
        rows.extend([
            fix_start("002", 1, 1, reason, H, true),
            fix_end("002", 1, 1, result, None, None),
        ]);
        let mut j = JournalFake::new(&f);
        set_rows(&mut j, rows);
        assert_eq!(
            fixing(&j, &FixFake::new(&f)).0.unwrap_err(),
            Refusal::new(
                me!(),
                &format!(
                    "fix attempt 1 of item 002 already ended {} at {H}",
                    result.name()
                ),
                concat!(
                    me!(),
                    " starts another fix session for the same failure only after a person changed something"
                ),
                &format!(
                    "fix it by hand on {B}, or start a review round as AGENTS.md says (a new RED, then a GREEN), then run shipcraft pr on {B} and merge it yourself with shipcraft merge 13"
                )
            )
        );
        assert_eq!(f.count("run"), 0);
        assert!(
            !f.calls()
                .iter()
                .any(|s| s.starts_with("ci_record:") || s.starts_with("review:"))
        );
        assert!(j.rows.borrow().is_empty());
        j.released();
    }
}
fn after_fix(mechanical_lane: bool) -> Fake {
    let mut f = resumed_pr(mechanical_lane);
    f.heads = queue(vec![Ok(F1.into())]);
    f.head_paths = paths(&[FIX_PATH]);
    if !mechanical_lane {
        f.committed = queue(vec![paths(&[
            LOCK,
            TEST,
            "crates/demo/src/green.rs",
            FIX_PATH,
        ])]);
    }
    f.lookup = queue(vec![
        Ok(Some(pr(PrState::Open, H, None))),
        Ok(Some(pr(PrState::Open, F1, None))),
    ]);
    f.views = queue(vec![Ok(pr(PrState::Merged, F1, Some(M)))]);
    f
}
#[test] // criterion 16
fn resume_after_fix_uses_successful_commit_preserves_dirty_and_open_lock_rules() {
    for n in 0..8 {
        let mechanical_lane = n == 7;
        let mut f = after_fix(mechanical_lane);
        let id = if mechanical_lane { "901" } else { "002" };
        let mut rows = baseline_rows(id);
        rows.push(fix_start(
            id,
            1,
            1,
            if mechanical_lane {
                FixReason::Ci
            } else {
                FixReason::Review
            },
            H,
            !mechanical_lane,
        ));
        if n != 2 {
            rows.push(fix_end(id, 1, 1, AttemptResult::Ok, Some(F1), None));
        }
        if n == 1 || n == 3 || n == 4 {
            f.lookup = queue(vec![Ok(Some(pr(PrState::Open, F1, None)))]);
        }
        if n == 3 || n == 4 {
            rows.push(fix_start(id, 2, 1, FixReason::Ci, F1, true));
            if n == 3 {
                rows.push(fix_end(id, 2, 1, AttemptResult::Refused, None, None));
            }
        }
        if n == 4 {
            f.statuses = queue(vec![Ok(ci())]);
            f.sessions = queue(vec![Err(missing())]);
        }
        if n == 5 {
            f.dirty = queue(vec![paths(&["crates/demo/tests/red case.rs"])]);
        }
        if n == 6 {
            f.status = queue(vec![Ok(ProjectStatus::new(B, &[LOCK])); 2]);
            f.sessions = queue(vec![Err(missing())]);
        }
        let mut j = JournalFake::new(&f);
        set_rows(&mut j, rows.clone());
        let (r, p) = fixing(&j, &FixFake::new(&f));
        if n == 2 || n == 5 || n == 6 {
            let mut old = after_fix(false);
            if n == 5 {
                old.dirty = queue(vec![paths(&["crates/demo/tests/red case.rs"])]);
            }
            if n == 6 {
                old.status = queue(vec![Ok(ProjectStatus::new(B, &[LOCK])); 2]);
                old.sessions = queue(vec![Err(missing())]);
            }
            let mut twin = JournalFake::new(&old);
            set_rows(&mut twin, rows);
            let (rr, _) = resume(&twin, Ok(None));
            same_result(r, rr);
            assert_eq!(f.count("head"), old.count("head"));
            assert_eq!(f.count("pr"), 0);
            if n == 2 {
                assert_eq!(p[0], notice("fix", 1, "002"));
            }
        } else {
            if n == 4 {
                assert_eq!(r.unwrap_err(), missing_refusal(F1));
                assert_eq!(p[0], notice("fix", 2, "002"));
                assert!(p.contains(&format!(
                    "{me}: ci failed at {F1}: {CI_DESC} (round 1 of 2)",
                    me = me!()
                )));
                let rows = j.rows.borrow();
                assert!(rows.iter().any(|r| matches!(r, JournalRow::Start(s) if s.key() == &AttemptKey::new("002", Phase::Fix, 3))));
            } else {
                let out = r.expect("resume at pr after recorded fix");
                assert_eq!(out.lock(), if mechanical_lane { None } else { Some(LOCK) });
                assert_eq!(
                    p.last(),
                    Some(&format!("{me}: done: item {id}", me = me!()))
                );
                assert_eq!(f.count("pr"), usize::from(n == 0 || mechanical_lane));
                let offset = 2;
                assert_eq!(
                    p[offset],
                    if n == 1 || n == 3 {
                        format!("{me}: pr #13 {U} at {F1}", me = me!())
                    } else {
                        format!(
                            "{me}: shipcraft pr started: {}: item {id}, {}",
                            if mechanical_lane { "chore" } else { "feat" },
                            f.spec.title(),
                            me = me!()
                        )
                    }
                );
            }
            let calls = f.calls();
            let fact = if mechanical_lane {
                at(&calls, "status", 1)
            } else {
                at(&calls, "changed_by_head", 0)
            };
            assert_eq!(calls[fact + 1], "head");
            assert!(
                fact + 1
                    < at(
                        &calls,
                        &format!("{me}: item {id}: {}", f.spec.title(), me = me!()),
                        0
                    )
            );
        }
        j.released();
    }
}
