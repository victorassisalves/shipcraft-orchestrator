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
    green_brief: Option<String>,
    heads: RefCell<VecDeque<Result<String, ToolError>>>,
    ancestor: bool,
    head_paths: Vec<String>,
    lock_committed: bool,
    red: Result<String, ToolError>,
    commits: RefCell<VecDeque<Result<(), ToolError>>>,
    requests: RefCell<Vec<SessionRequest>>,
    pr_end: Result<(), ToolError>,
    lookup: Result<Option<PullRequest>, ToolError>,
    statuses: Result<Vec<CommitStatus>, ToolError>,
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
            green_brief: None,
            heads: queue(vec![Ok(R.into()), Ok(H.into()), Ok(H.into())]),
            ancestor: true,
            head_paths: paths(&[LOCK]),
            lock_committed: true,
            red: Ok(LOCK.into()),
            commits: queue(vec![Ok(()), Ok(())]),
            requests: RefCell::new(vec![]),
            pr_end: Ok(()),
            lookup: Ok(Some(pr(PrState::Open, H, None))),
            statuses: Ok(good()),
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
            self.green_brief.clone()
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
        pop(&self.heads)
    }
    fn contains(&self, commit: &str) -> Result<bool, ToolError> {
        assert_eq!(commit, R);
        self.call("contains");
        Ok(self.ancestor)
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
        self.pr_end.clone()
    }
}
impl Hosting for Fake {
    fn pull_request(&self, branch: &str) -> Result<Option<PullRequest>, ToolError> {
        assert_eq!(branch, self.branch());
        self.call("pull_request");
        self.lookup.clone()
    }
    fn statuses(&self, commit: &Sha) -> Result<Vec<CommitStatus>, ToolError> {
        assert_eq!(*commit, sha(H));
        self.call("statuses");
        self.statuses.clone()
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
    f.green_brief = Some(GREEN_BRIEF.into());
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
        f.pr_end = Err(refused());
        f.statuses.as_mut().unwrap()[1] = CommitStatus::new(
            "shipcraft/review",
            StatusState::Failure,
            "on this machine: CHANGES REQUESTED, Blocking 1 (codex)",
        );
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
#[test] // AC 1
fn mechanical_journal_matches_twin_and_inserts_rows_between_facts() {
    let f = mechanical();
    let old = mechanical();
    let j = JournalFake::new(&f);
    twin(&j, &old);
    assert_eq!(
        *j.rows.borrow(),
        [
            s("901", Phase::Green, 1, &claude(), 2),
            e(
                "901",
                Phase::Green,
                1,
                3,
                AttemptResult::Ok,
                Some(&session())
            )
        ]
    );
    assert_eq!(
        j.new_calls(),
        paths(&[
            "journal:git_dir",
            "journal:now",
            "journal:acquire",
            "journal:common_dir",
            "journal:open",
            "journal:now",
            "journal:append:0",
            "journal:now",
            "journal:append:1",
            "journal:release"
        ])
    );
    between(&f, "load", "journal:git_dir", "root");
    between(&f, "status", "journal:acquire", "root");
    between(
        &f,
        concat!(me!(), ": green started: claude"),
        "journal:append:0",
        "run",
    );
    between(
        &f,
        concat!(me!(), ": green committed: mechanical change, no lock"),
        "journal:append:1",
        "head",
    );
    let c = f.calls();
    assert!(at(&c, concat!(me!(), ": done: item 901"), 0) < at(&c, "journal:release", 0));
    j.released();
    assert_eq!(j.times.get(), 3);
}
#[test] // AC 2
fn behavior_rows_capture_red_fact_even_on_exit_one_or_head_failure() {
    for broken in [false, true] {
        let setup = || {
            let mut f = behavior(0);
            f.sessions = queue(vec![
                Ok(SessionEnd::new(Some(1), false)
                    .with_session_id("s-red")
                    .with_tokens(Tokens::new(1, 2, 3, 4, 5))
                    .with_cost_usd(0.25)),
                Ok(SessionEnd::new(Some(0), false)
                    .with_session_id("s-green")
                    .with_tokens(Tokens::new(6, 7, 8, 9, 10))),
            ]);
            if broken {
                f.heads = queue(vec![Err(fail("git rev-parse", "exit 128: boom"))]);
            }
            f
        };
        let f = setup();
        let old = setup();
        let j = JournalFake::new(&f);
        let p = twin(&j, &old);
        assert!(p.iter().any(|s| s == concat!(me!(), ": red ended: exit 1")));
        let red = SessionEnd::new(Some(1), false)
            .with_session_id("s-red")
            .with_tokens(Tokens::new(1, 2, 3, 4, 5))
            .with_cost_usd(0.25);
        let mut rows = vec![s("002", Phase::Red, 1, &codex(), 2), red_end(&red, !broken)];
        if !broken {
            rows.extend([
                green_start(),
                e(
                    "002",
                    Phase::Green,
                    1,
                    5,
                    AttemptResult::Ok,
                    Some(
                        &SessionEnd::new(Some(0), false)
                            .with_session_id("s-green")
                            .with_tokens(Tokens::new(6, 7, 8, 9, 10)),
                    ),
                ),
            ]);
            between(
                &f,
                "head",
                "journal:append:1",
                concat!(me!(), ": green started: claude"),
            );
            between(
                &f,
                concat!(me!(), ": green started: claude"),
                "journal:append:2",
                "run",
            );
            let c = f.calls();
            assert!(at(&c, "journal:append:2", 0) < at(&c, "run", 1));
            between(
                &f,
                &format!("{me}: green committed: lock {LOCK} closed", me = me!()),
                "journal:append:3",
                "head",
            );
        }
        assert_eq!(*j.rows.borrow(), rows, "head failure {broken}");
        between(&f, "create_branch", "journal:append:0", "run");
        let c = f.calls();
        assert!(at(&c, "journal:append:0", 0) < at(&c, "run", 0));
        between(
            &f,
            concat!(me!(), ": red started: codex (gpt-6.1-sol, effort medium)"),
            "journal:append:0",
            "run",
        );
        j.released();
        assert_eq!(j.times.get(), if broken { 3 } else { 5 });
    }
}
#[test] // AC 3
fn numbering_uses_both_row_kinds_for_only_this_item_and_phase_and_reports_skips() {
    for n in 0..3 {
        let f = mechanical();
        let old = mechanical();
        let mut j = JournalFake::new(&f);
        let (rows, skips, want) = match n {
            0 => (
                vec![
                    s("901", Phase::Green, 1, &claude(), 1),
                    e("901", Phase::Green, 1, 1, AttemptResult::Refused, None),
                    s("901", Phase::Green, 2, &claude(), 1),
                    e("901", Phase::Red, 7, 1, AttemptResult::Ok, None),
                    s("902", Phase::Green, 5, &claude(), 1),
                ],
                vec![4, 9],
                3,
            ),
            1 => (vec![s("901", Phase::Red, 2, &codex(), 1)], vec![], 1),
            _ => (
                vec![
                    s("901", Phase::Green, 1, &claude(), 1),
                    e("901", Phase::Green, 4, 1, AttemptResult::Failed, None),
                ],
                vec![],
                5,
            ),
        };
        j.read = Ok(JournalRead::new(JOURNAL, rows, skips.clone()));
        let (r, p) = j.run();
        let (old_r, old_p) = old.item_run();
        same_result(r, old_r);
        let mut want_p: Vec<_> = skips
            .iter()
            .map(|n| {
                format!(
                    "{me}: journal: skipped line {n} of {JOURNAL}: not a row {me} reads",
                    me = me!()
                )
            })
            .collect();
        want_p.extend(old_p);
        assert_eq!(p, want_p, "subcase {n}");
        assert_eq!(
            j.rows.borrow()[0],
            s("901", Phase::Green, want, &claude(), 2),
            "subcase {n}"
        );
        j.released();
    }
}
#[test] // AC 4
fn refused_and_failed_phases_close_attempt_after_progress_preserving_original_refusal() {
    for n in 0..7 {
        let setup = || {
            let mut f = if n == 4 {
                behavior(0)
            } else if n == 5 {
                behavior(1)
            } else {
                mechanical()
            };
            match n {
                0 | 2 | 6 => {
                    f.nothing();
                    f.committed = queue(vec![vec![]]);
                    f.green_end(Ok(if n == 2 {
                        SessionEnd::new(None, true)
                    } else {
                        SessionEnd::new(Some(0), false).with_final_message("line one")
                    }));
                }
                1 => f.green_end(Ok(SessionEnd::new(Some(1), false))),
                3 => f.green_end(Err(ToolError::Missing {
                    program: "claude".into(),
                })),
                4 => {
                    f.status = queue(vec![
                        Ok(ProjectStatus::new("main", &[])),
                        Ok(ProjectStatus::new("item/002-rounds-and-sha", &[])),
                    ])
                }
                _ => {}
            }
            f
        };
        let f = setup();
        let old = setup();
        let mut j = JournalFake::new(&f);
        if n == 6 {
            j.append_error = Some(1);
            j.append_detail = "cannot write X: boom";
        }
        let (r, p) = j.run();
        let (old_r, old_p) = old.item_run();
        assert!(r.is_err(), "subcase {n}");
        same_result(r, old_r);
        if n == 6 {
            assert_eq!(&p[..p.len() - 1], old_p);
            assert_eq!(
                p.last().unwrap(),
                concat!(
                    me!(),
                    ": journal: the end row of green attempt 1 of item 901 was not written: cannot write X: boom"
                )
            );
        } else {
            assert_eq!(p, old_p, "subcase {n}");
        }
        let clean = SessionEnd::new(Some(0), false);
        let expected = match n {
            4 => vec![
                s("002", Phase::Red, 1, &codex(), 2),
                e(
                    "002",
                    Phase::Red,
                    1,
                    3,
                    AttemptResult::Refused,
                    Some(&clean),
                ),
            ],
            5 => vec![
                s("002", Phase::Red, 1, &codex(), 2),
                red_end(&clean, true),
                green_start(),
                e(
                    "002",
                    Phase::Green,
                    1,
                    5,
                    AttemptResult::Refused,
                    Some(&clean),
                ),
            ],
            _ => {
                let end = match n {
                    0 | 6 => Some(clean.clone().with_final_message("line one")),
                    1 => Some(SessionEnd::new(Some(1), false)),
                    2 => Some(SessionEnd::new(None, true)),
                    _ => None,
                };
                vec![
                    s("901", Phase::Green, 1, &claude(), 2),
                    e(
                        "901",
                        Phase::Green,
                        1,
                        3,
                        if (1..=3).contains(&n) {
                            AttemptResult::Failed
                        } else {
                            AttemptResult::Refused
                        },
                        end.as_ref(),
                    ),
                ]
            }
        };
        assert_eq!(*j.rows.borrow(), expected, "subcase {n}");
        let count = j.rows.borrow().len();
        let c = f.calls();
        let append = at(&c, &format!("journal:append:{}", count - 1), 0);
        let last = old_p.last().unwrap();
        assert!(
            at(&c, last, 0) < append,
            "subcase {n}: final phase progress before end row"
        );
        j.released();
        if n == 4 {
            assert_eq!(f.count("run"), 1);
        }
    }
}
#[test] // AC 5
fn lock_refusals_precede_common_dir_and_every_write_without_release() {
    for n in 0..5 {
        let mut f = mechanical();
        if n == 4 {
            f.roles = Ok(None);
        }
        let mut j = JournalFake::new(&f);
        let holder = RunHolder::new(RUN_LOCK).with_pid(4242);
        let expected = match n {
            0 => {
                j.holder = Ok(Some(
                    holder
                        .with_item("012")
                        .with_since(Timestamp::from_unix_millis(1796565700000)),
                ));
                Refusal::new(
                    me!(),
                    concat!(
                        "another ",
                        me!(),
                        " run holds this checkout (pid 4242, item 012, since 2026-12-06T14:01:40.000Z)"
                    ),
                    &format!(
                        "one {me} run per checkout or worktree; it holds the run lock {RUN_LOCK}",
                        me = me!()
                    ),
                    concat!(
                        "wait for that run to end, or stop it with kill -INT 4242 (it stops its session and records the attempt as interrupted), then run ",
                        me!(),
                        " run again; if it refuses because the item's branch exists, follow its Next line"
                    ),
                )
            }
            1 => {
                j.holder = Ok(Some(holder));
                Refusal::new(
                    me!(),
                    concat!("another ", me!(), " run holds this checkout"),
                    &format!(
                        "one {me} run per checkout or worktree; it holds the run lock {RUN_LOCK}, whose holder is not written yet",
                        me = me!()
                    ),
                    concat!("wait for that run to end, then run ", me!(), " run again"),
                )
            }
            2 => {
                let detail = format!("cannot take {RUN_LOCK}: Not a directory (os error 20)");
                j.holder = Err(fail("run lock", &detail));
                Refusal::new(
                    me!(),
                    "the run lock cannot be taken",
                    &detail,
                    concat!(
                        "fix what the Why line says (",
                        me!(),
                        " keeps its run lock in the checkout's git dir), then run ",
                        me!(),
                        " run again"
                    ),
                )
            }
            3 => {
                j.dirs = Err(fail("git rev-parse", "exit 128: not a git repository"));
                Refusal::new(
                    me!(),
                    "git rev-parse failed",
                    "exit 128: not a git repository",
                    "fix what git rev-parse reported, then run again",
                )
            }
            _ => {
                let mut old = mechanical();
                old.roles = Ok(None);
                old.item_run().0.unwrap_err()
            }
        };
        let (r, p) = j.run();
        assert_eq!(r.unwrap_err(), expected, "subcase {n}");
        assert!(p.is_empty());
        for name in [
            "journal:common_dir",
            "journal:open",
            "create_branch",
            "run",
            "journal:release",
        ] {
            assert_eq!(f.count(name), 0, "subcase {n}: {name}");
        }
        assert!(j.rows.borrow().is_empty());
        if n >= 3 {
            assert_eq!(f.count("journal:now"), 0);
            assert_eq!(f.count("journal:acquire"), 0);
        }
        if n == 4 {
            assert!(j.new_calls().is_empty());
        }
    }
}
#[test] // AC 6
fn journal_open_and_append_errors_stop_before_next_side_effect_and_release_last() {
    for n in 0..3 {
        let f = mechanical();
        let mut j = JournalFake::new(&f);
        let expected = if n == 0 {
            let detail = format!("cannot open {JOURNAL}: Is a directory (os error 21)");
            j.read = Err(fail("journal", &detail));
            Refusal::new(
                me!(),
                "the attempt journal cannot be opened",
                &detail,
                concat!(
                    "fix what the Why line says (",
                    me!(),
                    " keeps its attempt journal in the repository's git common dir), then run ",
                    me!(),
                    " run again"
                ),
            )
        } else {
            j.append_error = Some(n - 1);
            Refusal::new(me!(), "journal append failed", j.append_detail, &recovery())
        };
        let (r, p) = j.run();
        assert_eq!(r.unwrap_err(), expected, "subcase {n}");
        j.released();
        assert_eq!(f.count("pr"), 0);
        if n == 0 {
            assert!(p.is_empty());
            assert_eq!(f.count("root"), 0);
            assert_eq!(f.count("create_branch"), 0);
            assert_eq!(f.count("run"), 0);
        } else {
            assert_eq!(j.rows.borrow().len(), n);
            assert_eq!(
                p.last().map(String::as_str),
                Some(if n == 1 {
                    concat!(me!(), ": green started: claude")
                } else {
                    concat!(me!(), ": green committed: mechanical change, no lock")
                })
            );
            assert_eq!(f.count("run"), n - 1);
            if n == 2 {
                assert_eq!(f.count("head"), 2);
            }
        }
    }
}
