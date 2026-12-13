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

fn packed(
    j: &JournalFake<'_>,
    x: &FixFake<'_>,
    files: &dyn PackFiles,
    store: &dyn PackStore,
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
    let shipcraft = ShipcraftFixFake(x);
    let notes = NotesFake(x);
    let range = RangeFake(x);
    let ports = FixPorts::new(&resume, &shipcraft, &notes, &range).with_packs(files, store);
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
const RULES: &str = "# rules\nbe plain\n";
const BP: &str = "version = 1\n";
const ENV: &[&str] = &["DB_PASSWORD"];
struct FilesFake<'a> {
    f: &'a Fake,
    rules: Option<Result<Option<String>, ToolError>>,
}
impl PackFiles for FilesFake<'_> {
    fn text(&self, p: &str) -> Result<Option<String>, ToolError> {
        self.f.call(&format!("pack:text:{p}"));
        if p == "AGENTS.md"
            && let Some(r) = &self.rules
        {
            return r.clone();
        }
        Ok(Some(
            match p {
                "AGENTS.md" => RULES,
                "architecture/blueprint.toml" => BP,
                ".shipcraft/briefs/red.md" => BRIEF,
                ".shipcraft/briefs/green.md" => GREEN_BRIEF,
                _ => panic!("unexpected path {p}"),
            }
            .into(),
        ))
    }
    fn env_names(&self) -> Result<Vec<String>, ToolError> {
        self.f.call("pack:env");
        Ok(vec!["DB_PASSWORD".into()])
    }
}
struct StoreFake<'a> {
    f: &'a Fake,
    packs: RefCell<Vec<Pack>>,
    fail_at: Option<usize>,
}
impl<'a> StoreFake<'a> {
    fn new(f: &'a Fake) -> Self {
        Self {
            f,
            packs: RefCell::new(vec![]),
            fail_at: None,
        }
    }
}
impl PackStore for StoreFake<'_> {
    fn keep(&self, d: &Path, i: &str, p: &Pack) -> Result<PathBuf, ToolError> {
        self.f
            .call(&format!("pack:keep:{}:{i}:{}", d.display(), p.version()));
        let n = self.packs.borrow().len();
        self.packs.borrow_mut().push(p.clone());
        if self.fail_at == Some(n) {
            return Err(fail("pack", "d"));
        }
        Ok(PathBuf::from(format!(
            "{}/orq/items/{i}/packs/{}.txt",
            d.display(),
            p.version()
        )))
    }
}
fn expected_packs(f: &Fake, rows: &[JournalRow], reason: Option<FixReason>) -> Vec<Pack> {
    let path = f.spec.path().unwrap();
    let base = |k| {
        Pack::new(k, &f.spec, path)
            .with_rules(RULES)
            .with_blueprint(BP)
            .with_env_names(ENV)
    };
    let mut ps = if f.spec.lane() == Lane::Mechanical {
        vec![base(PackKind::Mechanical)]
    } else {
        let g = rows
            .iter()
            .find_map(|r| match r {
                JournalRow::Start(s) if s.key().phase() == Phase::Green => Some(s),
                _ => None,
            })
            .unwrap();
        vec![
            base(PackKind::Red).with_brief(BRIEF),
            base(PackKind::Green)
                .with_brief(GREEN_BRIEF)
                .with_red(LOCK, g.red_commit()),
        ]
    };
    if let Some(r) = reason {
        let ev = match r {
            FixReason::Ci => FixEvidence::ci(sha(H), &ci()[0], &record()),
            FixReason::Review => FixEvidence::review(sha(H), &review()[1], U, &comment()),
            _ => panic!("reason"),
        };
        let mut p = base(PackKind::Fix).with_fix(&ev, 1, 2);
        if f.spec.lane() == Lane::Behavior {
            p = p.with_brief(GREEN_BRIEF);
        }
        ps.push(p);
    }
    ps
}
fn pack_line(id: &str, p: &Pack) -> String {
    format!(
        "{me}: pack {} for {}: {COMMON}/orq/items/{id}/packs/{}.txt",
        p.version(),
        p.kind().name(),
        p.version(),
        me = me!()
    )
}
fn is_start(s: &str) -> bool {
    s.starts_with(concat!(me!(), ": red started:"))
        || s.starts_with(concat!(me!(), ": green started:"))
        || s.starts_with(concat!(me!(), ": fix started:"))
}
fn progress_with_packs(old: &[String], id: &str, ps: &[Pack]) -> Vec<String> {
    let mut n = 0;
    let mut out = vec![];
    for s in old {
        out.push(s.clone());
        if is_start(s) {
            out.push(pack_line(id, &ps[n]));
            n += 1;
        }
    }
    assert_eq!(n, ps.len());
    out
}
fn calls_with_packs(old: &[String], f: &Fake, ps: &[Pack]) -> Vec<String> {
    let mut n = 0;
    let mut out = vec![];
    for s in old {
        out.push(s.clone());
        if !is_start(s) {
            continue;
        }
        let p = &ps[n];
        n += 1;
        out.extend(paths(&[
            "pack:text:AGENTS.md",
            "pack:text:architecture/blueprint.toml",
        ]));
        if p.kind() == PackKind::Red {
            out.push("pack:text:.shipcraft/briefs/red.md".into());
        }
        if p.kind() == PackKind::Green
            || (p.kind() == PackKind::Fix && f.spec.lane() == Lane::Behavior)
        {
            out.push("pack:text:.shipcraft/briefs/green.md".into());
        }
        out.push("pack:env".into());
        out.push(format!(
            "pack:keep:{COMMON}:{}:{}",
            f.spec.id(),
            p.version()
        ));
        out.push(pack_line(f.spec.id(), p));
    }
    out
}
fn rows_with_packs(old: &[JournalRow], ps: &[Pack]) -> Vec<JournalRow> {
    let mut n = 0;
    old.iter()
        .map(|r| match r {
            JournalRow::Start(s) => {
                let p = &ps[n];
                n += 1;
                let mut x =
                    AttemptStart::new(s.key().clone(), s.role(), s.at(), p.version().as_str());
                if let Some(c) = s.red_commit() {
                    x = x.with_red_commit(c);
                }
                if let Some(l) = s.lock() {
                    x = x.with_lock(l);
                }
                if let Some((r, h)) = s.fix() {
                    x = x.with_fix(r, h);
                }
                let gs = p.guides();
                let gs: Vec<_> = gs.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
                JournalRow::Start(x.with_guides(&gs))
            }
            _ => r.clone(),
        })
        .collect()
}
fn compare(f: Fake, old: Fake, reason: Option<FixReason>) {
    let j = JournalFake::new(&f);
    let x = FixFake::new(&f);
    let oj = JournalFake::new(&old);
    let ox = FixFake::new(&old);
    let (want, old_progress) = fixing(&oj, &ox);
    let ps = expected_packs(&f, &oj.rows.borrow(), reason);
    let files = FilesFake { f: &f, rules: None };
    let store = StoreFake::new(&f);
    let (got, p) = packed(&j, &x, &files, &store);
    same_result(got, want);
    assert_eq!(
        *store.packs.borrow(),
        ps,
        "every started session keeps its pack"
    );
    assert_eq!(p, progress_with_packs(&old_progress, f.spec.id(), &ps));
    // The started line precedes begin in the twin too. Inserting the pack
    // calls there must leave every journal call in its original order.
    assert_eq!(f.calls(), calls_with_packs(&old.calls(), &f, &ps));
    assert_eq!(*j.rows.borrow(), rows_with_packs(&oj.rows.borrow(), &ps));
    let req = f.requests.borrow();
    let oreq = old.requests.borrow();
    assert_eq!(req.len(), ps.len());
    assert_eq!(req.len(), oreq.len());
    for ((r, o), p) in req.iter().zip(oreq.iter()).zip(ps.iter()) {
        assert_eq!(r.prompt(), p.text());
        assert_eq!(
            (r.role(), r.phase(), r.dir(), r.timeout(), r.session_dir()),
            (o.role(), o.phase(), o.dir(), o.timeout(), o.session_dir())
        );
    }
}
#[test] // 11
fn behavior_sessions_keep_packs_before_rows_and_preserve_twin() {
    compare(behavior(0), behavior(0), None);
}
#[test] // 12
fn mechanical_session_has_no_brief_and_preserves_twin() {
    compare(mechanical(), mechanical(), None);
}
#[test] // 13a
fn ci_fix_pack_precedes_fix_start_row() {
    compare(
        round(false, FixReason::Ci),
        round(false, FixReason::Ci),
        Some(FixReason::Ci),
    );
}
#[test] // 13b
fn mechanical_review_fix_has_no_brief_guide() {
    compare(
        round(true, FixReason::Review),
        round(true, FixReason::Review),
        Some(FixReason::Review),
    );
}
const PN: &str = concat!(
    "Next: run the same ",
    me!(),
    " run command again without --pack: no session started, and ",
    me!(),
    " goes on with the item; if the Why line names a file that git tracks, change it on the base branch for a later item, because a change on the item's branch stops ",
    me!(),
    " from resuming it"
);
const SN: &str = concat!(
    "Next: run the same ",
    me!(),
    " run command again without --pack: no session started, and ",
    me!(),
    " goes on with the item; shorten AGENTS.md, the blueprint, the brief or the frozen interface on the base branch before you use --pack for a later item"
);
#[test] // 14a
fn read_error_releases_without_pack_row_or_session() {
    let f = behavior(0);
    let j = JournalFake::new(&f);
    let x = FixFake::new(&f);
    let detail = "cannot read AGENTS.md: Permission denied (os error 13)";
    let files = FilesFake {
        f: &f,
        rules: Some(Err(fail("pack", detail))),
    };
    let store = StoreFake::new(&f);
    let (r, p) = packed(&j, &x, &files, &store);
    assert_eq!(
        r.unwrap_err().text(),
        format!("{me} refused: pack failed\nWhy: {detail}\n{PN}", me = me!())
    );
    assert!(f.requests.borrow().is_empty());
    assert!(j.rows.borrow().is_empty());
    assert!(store.packs.borrow().is_empty());
    assert!(!p.iter().any(|s| s.starts_with(concat!(me!(), ": pack "))));
    j.released();
}
#[test] // 14b
fn fix_store_error_precedes_fix_row_and_session() {
    let f = round(false, FixReason::Ci);
    let j = JournalFake::new(&f);
    let x = FixFake::new(&f);
    let files = FilesFake { f: &f, rules: None };
    let mut store = StoreFake::new(&f);
    store.fail_at = Some(2);
    let (r, p) = packed(&j, &x, &files, &store);
    assert_eq!(
        r.unwrap_err().text(),
        format!("{me} refused: pack failed\nWhy: d\n{PN}", me = me!())
    );
    assert_eq!(f.requests.borrow().len(), 2);
    assert_eq!(store.packs.borrow().len(), 3);
    assert!(
        !p.iter()
            .any(|s| s.starts_with(concat!(me!(), ": pack ")) && s.contains(" for fix:"))
    );
    assert!(
        !j.rows
            .borrow()
            .iter()
            .any(|r| r.key().phase() == Phase::Fix)
    );
    j.released();
}
#[test] // 14c
fn oversized_and_nul_packs_refuse_before_keep_or_start() {
    for (rules, nul) in [("x".repeat(120_000), false), ("a\0b\n".into(), true)] {
        let f = behavior(0);
        let j = JournalFake::new(&f);
        let x = FixFake::new(&f);
        let n = Pack::new(PackKind::Red, &f.spec, f.spec.path().unwrap())
            .with_rules(&rules)
            .with_blueprint(BP)
            .with_brief(BRIEF)
            .with_env_names(ENV)
            .text()
            .len();
        let files = FilesFake {
            f: &f,
            rules: Some(Ok(Some(rules))),
        };
        let store = StoreFake::new(&f);
        let (r, p) = packed(&j, &x, &files, &store);
        let (what, why) = if nul {
            ("the context pack for red holds a NUL byte".into(),"a NUL byte cannot pass in an argument; it came from AGENTS.md, the blueprint, the brief or the item's frozen interface".into())
        } else {
            (
                "the context pack for red is too large to pass as an argument".to_string(),
                format!("it is {n} bytes, over 120000; the prompt is the agent's last argument"),
            )
        };
        assert_eq!(
            r.unwrap_err().text(),
            format!("{me} refused: {what}\nWhy: {why}\n{SN}", me = me!())
        );
        assert!(store.packs.borrow().is_empty());
        assert!(j.rows.borrow().is_empty());
        assert!(f.requests.borrow().is_empty());
        assert!(!f.calls().iter().any(|s| s.starts_with("pack:keep:")));
        assert!(!p.iter().any(|s| s.starts_with(concat!(me!(), ": pack "))));
        j.released();
    }
}
