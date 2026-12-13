#![allow(dead_code)] // Helpers copied unchanged from run_item.rs.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_core::*;
use std::cell::{Cell, RefCell};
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
    cut: Option<(&'static str, usize)>,
    hits: Cell<usize>,
    cancelled: Cell<bool>,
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
    fn gate(&self, name: &str) -> Result<(), ToolError> {
        self.call(&format!("port:{name}"));
        if let Some((target, at)) = self.cut
            && name == target
        {
            self.hits.set(self.hits.get() + 1);
            if self.hits.get() >= at {
                self.cancelled.set(true);
            }
        }
        if self.cancelled.get() {
            Err(ToolError::Cancelled {
                what: if name == "pull_request_number" {
                    "gh pr view"
                } else {
                    name
                }
                .into(),
                detail: "cancelled".into(),
            })
        } else {
            Ok(())
        }
    }

    fn new() -> Self {
        Self {
            cut: None,
            hits: Cell::new(0),
            cancelled: Cell::new(false),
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
        self.gate("roles")?;
        self.call("roles");
        self.roles.clone()
    }
    fn status(&self) -> Result<ProjectStatus, ToolError> {
        self.gate("status")?;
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
        self.gate("brief")?;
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
        self.gate("red")?;
        self.call("red");
        self.red.clone()
    }
}
impl VcsRead for Fake {
    fn root(&self) -> Result<PathBuf, ToolError> {
        self.gate("root")?;
        self.call("root");
        self.root.clone()
    }
    fn current_branch(&self) -> Result<String, ToolError> {
        self.gate("current_branch")?;
        self.call("current_branch");
        Ok(pop(&self.branches))
    }
    fn branch_exists(&self, name: &str) -> Result<bool, ToolError> {
        self.gate("branch_exists")?;
        assert_eq!(name, self.branch());
        self.call("branch_exists");
        Ok(self.exists)
    }
    fn changed_paths(&self) -> Result<Vec<String>, ToolError> {
        self.gate("changed_paths")?;
        self.call("changed_paths");
        Ok(pop(&self.dirty))
    }
    fn changed_since(&self, base: &str) -> Result<Vec<String>, ToolError> {
        self.gate("changed_since")?;
        assert_eq!(base, "main");
        self.call("changed_since");
        Ok(pop(&self.committed))
    }
    fn is_committed(&self, path: &str) -> Result<bool, ToolError> {
        self.gate("is_committed")?;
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
        self.gate("create_branch")?;
        assert_eq!(name, self.branch());
        self.call("create_branch");
        self.create.clone()
    }
    fn stage_all(&self) -> Result<(), ToolError> {
        self.gate("stage_all")?;
        self.call("stage_all");
        Ok(())
    }
    fn commit(&self, message: &str) -> Result<(), ToolError> {
        self.gate("commit")?;
        self.call(&format!("commit:{message}"));
        pop(&self.commits)
    }
}
impl AgentRunner for Fake {
    fn run(&self, req: &SessionRequest) -> Result<SessionEnd, ToolError> {
        self.gate("run")?;
        self.call("run");
        self.requests.borrow_mut().push(req.clone());
        pop(&self.sessions)
    }
}

impl VcsHistory for Fake {
    fn head(&self) -> Result<String, ToolError> {
        self.gate("head")?;
        self.call("head");
        repeat_head(&self.heads)
    }
    fn contains(&self, commit: &str) -> Result<bool, ToolError> {
        self.gate("contains")?;
        self.call(&format!("contains:{commit}"));
        Ok(pop(&self.ancestor))
    }
    fn changed_by_head(&self) -> Result<Vec<String>, ToolError> {
        self.gate("changed_by_head")?;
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
        self.gate("pr")?;
        self.call("pr");
        self.pr_args.borrow_mut().push((title.into(), body.into()));
        pop(&self.pr_end)
    }
}
impl Hosting for Fake {
    fn pull_request(&self, branch: &str) -> Result<Option<PullRequest>, ToolError> {
        self.gate("pull_request")?;
        assert_eq!(branch, self.branch());
        self.call("pull_request");
        pop(&self.lookup)
    }
    fn statuses(&self, commit: &Sha) -> Result<Vec<CommitStatus>, ToolError> {
        self.gate("statuses")?;
        self.call(&format!("statuses:{}", commit.as_str()));
        pop(&self.statuses)
    }
    fn pull_request_number(&self, n: u64) -> Result<PullRequest, ToolError> {
        self.gate("pull_request_number")?;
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
fn repeat_head(q: &RefCell<VecDeque<Result<String, ToolError>>>) -> Result<String, ToolError> {
    if q.borrow().len() == 1 {
        q.borrow().front().unwrap().clone()
    } else {
        pop(q)
    }
}
fn port_calls(f: &Fake) -> Vec<String> {
    f.calls()
        .into_iter()
        .filter_map(|s| s.strip_prefix("port:").map(str::to_owned))
        .collect()
}
#[test]
fn the_core_takes_no_step_after_a_cancelled_call() {
    let normal = behavior(0);
    assert!(normal.item_run().0.is_ok());
    for cut in [
        ("run", 1),
        ("run", 2),
        ("pr", 1),
        ("pull_request_number", 1),
    ] {
        let mut f = behavior(0);
        f.cut = Some(cut);
        assert!(f.item_run().0.is_err(), "{cut:?}");
        assert!(f.cancelled.get(), "did not reach {cut:?}");
        let calls = port_calls(&f);
        let at = calls
            .iter()
            .enumerate()
            .filter(|(_, name)| name.as_str() == cut.0)
            .nth(cut.1 - 1)
            .unwrap()
            .0;
        let tail = &calls[at + 1..];
        assert!(tail.len() <= 20, "unbounded calls: {tail:?}");
        for name in ["run", "red", "commit", "stage_all", "create_branch", "pr"] {
            assert!(
                !tail.iter().any(|s| s == name),
                "step {name} after {cut:?}: {tail:?}"
            );
        }
    }
}
#[test]
fn a_cancelled_read_ends_the_merge_wait_without_waiting() {
    let mut f = behavior(0);
    f.cut = Some(("pull_request_number", 1));
    let refusal = f.item_run().0.unwrap_err();
    let calls = port_calls(&f);
    assert_eq!(
        calls
            .iter()
            .filter(|s| s.as_str() == "pull_request_number")
            .count(),
        5
    );
    assert!(f.calls().iter().filter(|s| s.as_str() == "sleep").count() <= 4);
    assert!(
        refusal
            .to_string()
            .contains("gh pr view failed 5 times in a row"),
        "{refusal}"
    );
}

#[allow(dead_code)]
mod worktree {

    use shipmaster_core::*;
    use std::cell::{Cell, RefCell};
    use std::collections::VecDeque;
    use std::path::{Path, PathBuf};
    const P: &str = "/work/project";
    const W: &str = "/work/project.orq/item-002";
    const G: &str = "/work/project/.git/worktrees/item-002";
    const B: &str = "item/002-rounds-and-sha";
    const IP: &str = "docs/items/item-002-rounds-and-sha.md";
    const C: &str = "cccccccccccccccccccccccccccccccccccccccc";
    const H: &str = "68d2538787714139583150e290eeaac5d4742506";
    const X: &str = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";
    const M: &str = "042d9f72856b2055767864d16ee947dea750d7c3";
    const U: &str = "https://github.com/victorassisalves/shipcraft-orchestrator/pull/13";
    fn sha(s: &str) -> Sha {
        Sha::parse(s).unwrap()
    }
    fn spec() -> ItemSpec {
        ItemSpec::new("002", "Rounds and SHA", Lane::Behavior, Some("interface")).with_path(IP)
    }
    fn done() -> ItemRun {
        ItemRun::new(
            spec(),
            B,
            Some(".shipcraft/locks/66a3beb6a1da.json"),
            13,
            U,
            sha(H),
            sha(M),
        )
    }
    fn refusal() -> Refusal {
        Refusal::new(me!(), "inner", "inner why", "inner next")
    }
    fn fail(what: &str, detail: &str) -> ToolError {
        ToolError::Failed {
            what: what.into(),
            detail: detail.into(),
        }
    }
    fn entry(p: &str, b: &str, h: &str) -> WorktreeEntry {
        WorktreeEntry::new(Path::new(p))
            .with_branch(b)
            .with_head(sha(h))
    }
    fn main_tree() -> WorktreeEntry {
        entry(P, "main", C)
    }
    fn trees(h: &str) -> Vec<WorktreeEntry> {
        vec![main_tree(), entry(W, B, h)]
    }
    fn q<T>(v: Vec<T>) -> RefCell<VecDeque<T>> {
        RefCell::new(v.into())
    }
    fn pop<T>(q: &RefCell<VecDeque<T>>) -> T {
        q.borrow_mut()
            .pop_front()
            .expect("unexpected extra port call")
    }
    fn or<T>(q: &RefCell<VecDeque<T>>, default: T) -> T {
        q.borrow_mut().pop_front().unwrap_or(default)
    }
    struct Fake {
        log: RefCell<Vec<String>>,
        spec: Result<ItemSpec, ItemError>,
        root: Result<PathBuf, ToolError>,
        exists: Result<bool, ToolError>,
        changed: Result<Vec<String>, ToolError>,
        lists: RefCell<VecDeque<Result<Vec<WorktreeEntry>, ToolError>>>,
        adds: RefCell<VecDeque<Result<(), ToolError>>>,
        removes: RefCell<VecDeque<Result<(), ToolError>>>,
        dirs: RefCell<VecDeque<Result<PathBuf, ToolError>>>,
        deletes: RefCell<VecDeque<Result<(), ToolError>>>,
        holds: RefCell<VecDeque<Result<bool, ToolError>>>,
        locks: RefCell<VecDeque<Result<Option<RunHolder>, ToolError>>>,
        runs: RefCell<VecDeque<Result<ItemRun, Refusal>>>,
        time: Cell<u64>,
        cancelled: Cell<bool>,
    }
    impl Fake {
        fn fresh() -> Self {
            Self {
                log: RefCell::new(vec![]),
                spec: Ok(spec()),
                root: Ok(P.into()),
                exists: Ok(false),
                changed: Ok(vec![]),
                lists: q(vec![Ok(vec![main_tree()]), Ok(trees(C)), Ok(trees(H))]),
                adds: q(vec![]),
                removes: q(vec![]),
                dirs: q(vec![]),
                deletes: q(vec![]),
                holds: q(vec![]),
                locks: q(vec![]),
                runs: q(vec![Ok(done())]),
                time: Cell::new(0),
                cancelled: Cell::new(false),
            }
        }
        fn reused() -> Self {
            let mut f = Self::fresh();
            f.lists = q(vec![Ok(trees(C)), Ok(trees(H))]);
            f
        }
        fn call(&self, s: impl Into<String>) {
            self.log.borrow_mut().push(s.into());
        }
        fn run(&self) -> Result<ItemRun, Refusal> {
            self.args(P, "002", "main")
        }
        fn args(&self, project: &str, item: &str, base: &str) -> Result<ItemRun, Refusal> {
            run_in_worktree(
                project,
                item,
                base,
                &WorktreePorts::new(self, self, self, self, self, self),
                &mut |s| self.call(format!("say:{s}")),
            )
        }
        fn check(&self, result: Result<ItemRun, Refusal>, want: Vec<String>) {
            assert_eq!(self.run(), result);
            assert_eq!(*self.log.borrow(), want);
        }
    }
    impl ItemSource for Fake {
        fn load(&self, item: &str) -> Result<ItemSpec, ItemError> {
            self.call(format!("load:{item}"));
            self.spec.clone()
        }
    }
    impl VcsRead for Fake {
        fn root(&self) -> Result<PathBuf, ToolError> {
            self.call("root");
            self.root.clone()
        }
        fn branch_exists(&self, b: &str) -> Result<bool, ToolError> {
            self.call(format!("branch_exists:{b}"));
            self.exists.clone()
        }
        fn changed_paths(&self) -> Result<Vec<String>, ToolError> {
            self.call("changed");
            self.changed.clone()
        }
        fn current_branch(&self) -> Result<String, ToolError> {
            panic!("current_branch")
        }
        fn changed_since(&self, _: &str) -> Result<Vec<String>, ToolError> {
            panic!("changed_since")
        }
        fn is_committed(&self, _: &str) -> Result<bool, ToolError> {
            panic!("is_committed")
        }
    }
    impl Worktrees for Fake {
        fn list(&self) -> Result<Vec<WorktreeEntry>, ToolError> {
            self.call("list");
            pop(&self.lists)
        }
        fn add(&self, p: &Path, b: &str, from: Option<&str>) -> Result<(), ToolError> {
            self.call(format!("add:{}:{b}:{}", p.display(), from.unwrap_or("-")));
            or(&self.adds, Ok(()))
        }
        fn remove(&self, p: &Path) -> Result<(), ToolError> {
            self.call(format!("remove:{}", p.display()));
            or(&self.removes, Ok(()))
        }
        fn worktree_git_dir(&self, p: &Path) -> Result<PathBuf, ToolError> {
            self.call(format!("git_dir:{}", p.display()));
            if self.cancelled.get() {
                return Err(ToolError::Cancelled {
                    what: "git rev-parse".into(),
                    detail: "cancelled".into(),
                });
            }
            or(&self.dirs, Ok(G.into()))
        }
        fn delete_branch(&self, b: &str, at: &Sha) -> Result<(), ToolError> {
            self.call(format!("delete_branch:{b}:{}", at.as_str()));
            or(&self.deletes, Ok(()))
        }
        fn holds(&self, b: &str, p: &str) -> Result<bool, ToolError> {
            self.call(format!("holds:{b}:{p}"));
            or(&self.holds, Ok(true))
        }
    }
    impl RunLock for Fake {
        fn acquire(
            &self,
            p: &Path,
            item: &str,
            at: Timestamp,
        ) -> Result<Option<RunHolder>, ToolError> {
            self.call(format!("acquire:{}:{item}:{at}", p.display()));
            or(&self.locks, Ok(None))
        }
        fn release(&self) {
            self.call("release");
        }
    }
    impl WallClock for Fake {
        fn now(&self) -> Timestamp {
            self.call("now");
            self.time.set(self.time.get() + 1);
            Timestamp::from_unix_millis(1796565787119 + self.time.get())
        }
    }
    impl ItemCheckout for Fake {
        fn run(&self, r: &CheckoutRun, progress: &mut dyn FnMut(&str)) -> Result<ItemRun, Refusal> {
            self.call(format!(
                "run:{}:{}:{}:{}",
                r.dir(),
                r.item(),
                r.base(),
                r.isolated()
            ));
            progress(concat!(me!(), ": inner"));
            self.cancelled.set(true);
            pop(&self.runs)
        }
    }
    fn lines(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| (*s).into()).collect()
    }
    fn start() -> Vec<String> {
        lines(&["load:002", "root", "list"])
    }
    fn made(existing: bool) -> Vec<String> {
        let mut v = start();
        v.extend([
            format!("branch_exists:{B}"),
            "changed".into(),
            format!("holds:{}:{IP}", if existing { B } else { "main" }),
            format!("add:{W}:{B}:{}", if existing { "-" } else { "main" }),
            format!(
                "say:{me}: worktree {W} created for {B}{}",
                if existing { "" } else { " from main" },
                me = me!()
            ),
            "list".into(),
        ]);
        v.extend(inner());
        v
    }
    fn inner() -> Vec<String> {
        vec![
            format!("run:{W}:002:main:true"),
            concat!("say:", me!(), ": inner").into(),
        ]
    }
    fn reused() -> Vec<String> {
        let mut v = start();
        v.push(format!("say:{me}: worktree {W} reused for {B}", me = me!()));
        v.extend(inner());
        v
    }
    fn locked() -> Vec<String> {
        vec![
            format!("git_dir:{W}"),
            "now".into(),
            format!(
                "acquire:{G}:002:{}",
                Timestamp::from_unix_millis(1796565787120)
            ),
        ]
    }
    fn gone() -> Vec<String> {
        vec![
            "list".into(),
            format!("remove:{W}"),
            "release".into(),
            format!("say:{me}: worktree {W} removed; {B} stays", me = me!()),
        ]
    }
    fn kept() -> String {
        format!(
            "say:{me}: worktree {W} kept for {B}; run the Next line's commands in {W} (git switch main fails there), then go on with {me} run {P} 002 --worktree; to start over, once no {me} run or session uses it: git worktree remove {W} && git branch -D {B} (this drops every commit on {B})",
            me = me!()
        )
    }
    fn join(parts: Vec<Vec<String>>) -> Vec<String> {
        parts.into_iter().flatten().collect()
    }
    pub fn check_cancelled() {
        for reused in [false, true] {
            let mut f = if reused {
                Fake::reused()
            } else {
                Fake::fresh()
            };
            f.runs = q(vec![Err(refusal())]);
            let mut events = vec![];
            let result = run_in_worktree_events(
                P,
                "002",
                "main",
                &WorktreePorts::new(&f, &f, &f, &f, &f, &f),
                &mut |e| events.push(e.clone()),
            );
            assert_eq!(result, Err(refusal()));
            let log = f.log.borrow();
            let at = log.iter().position(|s| s.starts_with("run:")).unwrap();
            assert!(
                !log[at + 1..].iter().any(|s| s.starts_with("remove:")
                    || s.starts_with("delete_branch:")
                    || s.starts_with("acquire:")),
                "{log:?}"
            );
            assert!(
                matches!(
                    events.last(),
                    Some(RunEvent::WorktreeLeft { removed: false, .. })
                ),
                "{events:?}"
            );
        }
    }
}
#[test]
fn a_cancelled_worktree_run_keeps_the_worktree() {
    worktree::check_cancelled();
}
