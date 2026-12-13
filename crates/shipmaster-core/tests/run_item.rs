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
#[test] // AC 1 (two scenarios)
fn committed_mechanical_uses_green_request_exact_facts_and_merge_result() {
    for n in 0..2 {
        let mut f = Fake::new();
        // The displayed words must never be accepted as the mechanical fact.
        f.green_end(Ok(SessionEnd::new(Some(if n == 0 { 0 } else { 1 }), false)));
        if n == 1 {
            let p = err(
                &f,
                "the green session committed and did not end cleanly (claude, exit 1)",
                concat!(
                    me!(),
                    " opens a PR for a mechanical change only after a session that exited 0 within its time; no lock shows that its commits hold the whole change"
                ),
                &recovery(),
                "exit 1",
            );
            let mut want = prefix()[..5].to_vec();
            want[4] = concat!(me!(), ": green ended: exit 1").into();
            assert_eq!(p, want, "exit 1");
            no_write(&f, "exit 1");
            count(&f, &[("status", 1)], "exit 1");
            continue;
        }
        let (r, p) = f.item_run();
        let r = r.unwrap();
        assert_eq!(r.item(), &f.spec);
        assert_eq!(r.branch(), BRANCH);
        assert_eq!(r.lock(), None);
        assert_eq!(r.number(), 13);
        assert_eq!(r.url(), U);
        assert_eq!(r.head(), sha(H));
        assert_eq!(r.merge_commit(), sha(M));
        assert_eq!(p, expected());
        count(
            &f,
            &[
                ("roles", 1),
                ("load", 1),
                ("brief:Red", 0),
                ("brief:Green", 0),
                ("red", 0),
                ("status", 2),
                ("head", 3),
                ("contains", 1),
                ("changed_paths", 2),
                ("changed_since", 1),
                ("run", 1),
                ("stage_all", 0),
                ("commit:chore: mechanical change for item 901", 0),
            ],
            "row a",
        );
        assert_eq!(
            *f.requests.borrow(),
            [SessionRequest::new(
                &claude(),
                Phase::Green,
                &PathBuf::from("/work/project"),
                &MechanicalPrompt::new(&f.spec, PATH).to_string(),
                Duration::from_secs(3)
            )]
        );
        assert_eq!(f.requests.borrow()[0].permission(), PermissionMode::Auto);
        assert_eq!(
            *f.pr_args.borrow(),
            [(
                "chore: item 901, Fix a word".into(),
                format!(
                    "Item 901: Fix a word\n\nItem file: {PATH}\nLane: mechanical (AGENTS.md): no RED and no lock; the suite runs once, in shipcraft pr's CI.\nOpened by {me} run on {BRANCH}. {me} never merges; the owner does (ADR-009).\n",
                    me = me!()
                )
            )]
        );
        let c = f.calls();
        let mut want = paths(&[
            "roles",
            "status",
            "load",
            "root",
            "current_branch",
            "changed_paths",
        ]);
        want.push(format!("is_committed:{PATH}"));
        want.extend(paths(&["branch_exists", "create_branch"]));
        want.extend(p[..3].iter().cloned());
        want.extend(paths(&[
            "head",
            &p[3],
            "run",
            &p[4],
            "current_branch",
            "head",
            "contains",
            "changed_paths",
            "changed_since",
            "status",
            &p[5],
            "head",
            &p[6],
            "pr",
            &p[7],
            "pull_request",
            &p[8],
            "statuses",
            &p[9],
            &p[10],
            &p[11],
            "pull_request_number",
            "sleep",
            "pull_request_number",
            &p[12],
            &p[13],
        ]));
        assert_eq!(c, want);
    }
}
#[test] // AC 2 (three scenarios)
fn files_are_committed_once_and_commit_errors_preserve_contract() {
    for n in 0..3 {
        let mut f = Fake::new();
        f.files();
        let e = Refusal::verbatim(include_str!("fixtures/refusal.txt")).unwrap();
        if n > 0 {
            f.commits = queue(vec![Err(if n == 1 {
                ToolError::Refused(e.clone())
            } else {
                fail("git commit", "exit 1: boom")
            })]);
        }
        let (r, p) = f.item_run();
        if n == 0 {
            let r = r.unwrap();
            assert_eq!(r.lock(), None);
            let mut want = expected();
            want.insert(
                5,
                concat!(me!(), ": commit: chore: mechanical change for item 901").into(),
            );
            assert_eq!(p, want, "row b");
            count(
                &f,
                &[
                    ("changed_paths", 3),
                    ("contains", 0),
                    ("status", 2),
                    ("stage_all", 1),
                    ("commit:chore: mechanical change for item 901", 1),
                ],
                "row b",
            );
            let c = f.calls();
            assert!(
                at(&c, "stage_all", 0) < at(&c, "commit:chore: mechanical change for item 901", 0)
            );
            assert!(
                at(&c, "commit:chore: mechanical change for item 901", 0) < at(&c, "status", 1)
            );
        } else {
            assert_eq!(
                r.unwrap_err(),
                if n == 1 {
                    e
                } else {
                    Refusal::new(me!(), "git commit failed", "exit 1: boom", &recovery())
                },
                "subcase {n}"
            );
            assert_eq!(p, prefix()[..5], "subcase {n}");
            count(&f, &[("status", 1), ("pr", 0)], &format!("subcase {n}"));
        }
    }
}
#[test] // AC 3 (two scenarios)
fn unchanged_session_sanitizes_final_message_and_explains_lane_recovery() {
    for n in 0..2 {
        let mut f = Fake::new();
        f.nothing();
        f.committed = queue(vec![vec![]]);
        f.green_end(Ok(if n == 0 {
            SessionEnd::new(Some(0), false).with_final_message("line one\n\u{1b}[2Ktwo")
        } else {
            SessionEnd::new(None, true)
        }));
        let how = if n == 0 {
            "exit 0"
        } else {
            "timed out after 3 s"
        };
        let p = err(
            &f,
            &format!("the green session changed nothing (claude, {how})"),
            &format!("no commit on {BRANCH} and no change in the working tree"),
            &format!(
                "read the green session's final message above, if any; if it says the change needs a RED, git switch main && git branch -D {BRANCH} and move the item to the behavior lane (drop its Lane: mechanical line, add a ## Frozen interface section, commit it on main); otherwise git switch main && git branch -D {BRANCH} to start over, or make the change by hand on {BRANCH}"
            ),
            &format!("subcase {n}"),
        );
        let mut want = prefix()[..4].to_vec();
        want.push(format!("{me}: green ended: {how}", me = me!()));
        if n == 0 {
            want.extend(paths(&[
                concat!(me!(), ": green final message:"),
                concat!(me!(), ": > line one"),
                concat!(me!(), ": > [2Ktwo"),
            ]));
        }
        assert_eq!(p, want, "subcase {n}");
        no_write(&f, &format!("subcase {n}"));
        count(&f, &[("status", 1)], &format!("subcase {n}"));
    }
}
#[test] // AC 4 (six scenarios)
fn lost_branch_ancestry_partial_changes_and_start_errors_stop_at_first_fact() {
    for n in 0..6 {
        let mut f = Fake::new();
        let (what, why) = match n {
            0 => {
                f.branches = queue(vec!["main".into(), "main".into()]);
                (
                    format!("the green session left {BRANCH}: main is checked out"),
                    concat!(
                        me!(),
                        " reads the mechanical change's facts only on the item's branch"
                    )
                    .into(),
                )
            }
            1 => {
                f.ancestor = false;
                (
                    format!("the green session rewrote {BRANCH}: its start {R} is no longer on it"),
                    "a mechanical change adds commits on the item's branch and never rewrites it"
                        .into(),
                )
            }
            2 => {
                f.dirty = queue(vec![vec![], paths(&["notes.txt"])]);
                (
                    "the green session left a partial change (claude, exit 0)".into(),
                    format!(
                        "it committed on {BRANCH} and left 1 changed path(s) uncommitted, and {me} cannot tell which belong with its commits",
                        me = me!()
                    ),
                )
            }
            3 => {
                f.files();
                f.green_end(Ok(SessionEnd::new(Some(1), false)));
                ("the green session left changes and no commit (claude, exit 1)".into(),concat!(me!(), " commits a mechanical change only after a session that exited 0 within its time").into())
            }
            4 => {
                f.heads = queue(vec![Err(fail("git rev-parse", "exit 128: boom"))]);
                ("git rev-parse failed".into(), "exit 128: boom".into())
            }
            _ => {
                f.green_end(Err(ToolError::Missing {
                    program: "claude".into(),
                }));
                (
                    "claude is not installed or not on PATH".into(),
                    concat!(me!(), " run starts claude and could not find it").into(),
                )
            }
        };
        let label = format!("subcase {n}");
        let p = err(&f, &what, &why, &recovery(), &label);
        no_write(&f, &label);
        if n == 0 {
            count(&f, &[("head", 1)], &label);
        }
        if n >= 4 {
            assert_eq!(p, prefix()[..if n == 4 { 3 } else { 4 }], "{label}");
            count(&f, &[("run", usize::from(n == 5))], &label);
        }
    }
}
#[test] // AC 5 (four scenarios)
fn dirty_and_committed_lock_paths_precede_table_and_exit_checks() {
    for n in 0..4 {
        let mut f = Fake::new();
        let lock = if n == 3 {
            ".shipcraft/locks/5b889651e8fa.json"
        } else {
            LOCK
        };
        if n < 2 {
            f.files();
            f.dirty = queue(vec![vec![], paths(&[lock, "tests/a.rs"])]);
        }
        if n == 1 {
            f.green_end(Ok(SessionEnd::new(Some(1), false)));
        }
        if n == 2 {
            f.dirty = queue(vec![vec![], paths(&[lock])]);
        }
        if n == 3 {
            f.committed = queue(vec![paths(&[lock, "README.md", "tests/a.rs"])]);
        }
        let label = format!("subcase {n}");
        err(
            &f,
            &format!("the green session changed {lock} on a mechanical item"),
            "a mechanical change opens no lock; a change that needs a RED is a behavior change",
            &lane_next(),
            &label,
        );
        no_write(&f, &label);
        count(&f, &[("status", 1)], &label);
    }
}
#[test] // AC 6 (six scenarios)
fn status_empty_diff_dirty_commit_and_shipcraft_files_are_judged_in_order() {
    for n in 0..6 {
        let mut f = Fake::new();
        if n >= 2 {
            f.files();
        }
        let (what, why, next): (String, String, String) = match n {
            0 => {
                f.status = queue(vec![
                    Ok(ProjectStatus::new("main", &[])),
                    Ok(ProjectStatus::new(BRANCH, &[".shipcraft/locks/b.json"])),
                ]);
                (
                    "open locks after the mechanical change: .shipcraft/locks/b.json".into(),
                    "a mechanical change opens no lock, and shipcraft status lists one".into(),
                    lane_next(),
                )
            }
            1 => {
                f.committed = queue(vec![vec![]]);
                (format!("{BRANCH} changes nothing against main"),"the green session's commits undo each other, so there is no change to open a PR for".into(),recovery())
            }
            2 => {
                f.dirty = queue(vec![vec![], paths(&["README.md"]), paths(&["other.txt"])]);
                (
                    "the working tree has changes after the mechanical commit".into(),
                    "the mechanical commit must hold every change of the session".into(),
                    recovery(),
                )
            }
            _ => {
                let path = if n == 4 {
                    ".shipcraft/briefs/green.md"
                } else {
                    ".shipcraft.toml"
                };
                f.dirty = queue(vec![
                    vec![],
                    if n == 4 {
                        paths(&[path])
                    } else {
                        paths(&["README.md", path])
                    },
                ]);
                if n == 5 {
                    f.green_end(Ok(SessionEnd::new(Some(1), false)));
                    ("the green session left changes and no commit (claude, exit 1)".into(),concat!(me!(), " commits a mechanical change only after a session that exited 0 within its time").into(),recovery())
                } else {
                    (format!("the green session changed {path}, which {me} never commits", me = me!()),concat!(me!(), " never edits Shipcraft's config or files (ADR-003); a session that must change one commits it itself, under Shipcraft's hook").into(),recovery())
                }
            }
        };
        // Every refusal after green ended exposes the final message.
        let end = if n == 5 { 1 } else { 0 };
        f.green_end(Ok(
            SessionEnd::new(Some(end), false).with_final_message("done")
        ));
        let label = format!("subcase {n}");
        let p = err(&f, &what, &why, &next, &label);
        assert!(
            p.ends_with(&paths(&[
                concat!(me!(), ": green final message:"),
                concat!(me!(), ": > done")
            ])),
            "{label}"
        );
        assert!(
            !p.iter()
                .any(|s| s.starts_with(concat!(me!(), ": green committed"))),
            "{label}"
        );
        count(
            &f,
            &[("pr", 0), ("status", if n == 0 { 2 } else { 1 })],
            &label,
        );
        if n >= 3 {
            no_write(&f, &label);
        }
    }
}
fn before_branch(n: usize, behavior: bool) -> Fake {
    let mut f = Fake::new();
    if behavior {
        f.spec =
            ItemSpec::new("901", "Fix a word", Lane::Behavior, Some("fn x();")).with_path(PATH);
        f.brief = Some(BRIEF.into());
        f.green_brief = Some(GREEN_BRIEF.into());
    }
    match n {
        0 => f.branches = queue(vec!["item/old".into()]),
        1 => f.dirty = queue(vec![paths(&["x.txt"])]),
        2 => f.item_committed = false,
        3 => {
            f.status = queue(vec![Ok(ProjectStatus::new(
                "main",
                &[".shipcraft/locks/a.json"],
            ))])
        }
        4 => f.exists = true,
        5 => f.spec = f.spec.with_path("../docs/items/item-901-readme-word.md"),
        6 => {
            f.spec = ItemSpec::new(
                "901",
                "Fix a word",
                if behavior {
                    Lane::Behavior
                } else {
                    Lane::Mechanical
                },
                if behavior { Some("fn x();") } else { None },
            )
        }
        _ => f.roles.as_mut().unwrap().as_mut().unwrap().green = None,
    }
    f
}
#[test] // AC 7 (eight scenarios)
fn preconditions_match_run_red_and_missing_green_never_reads_git() {
    for n in 0..8 {
        let f = before_branch(n, false);
        let (r, p) = f.item_run();
        let e = r.unwrap_err();
        if n < 7 {
            let red = before_branch(n, true);
            let (r, rp) = red.red_run();
            assert_eq!(e, r.unwrap_err(), "subcase {n}");
            assert!(rp.is_empty(), "subcase {n}");
        } else {
            assert_eq!(
                e.text().lines().next(),
                Some(concat!(
                    me!(),
                    " refused: no green role in .shipcraft.toml [roles]"
                ))
            );
            assert_eq!(f.count("root"), 0);
        }
        assert!(p.is_empty(), "subcase {n}");
        count(
            &f,
            &[
                ("create_branch", 0),
                ("run", 0),
                ("brief:Red", 0),
                ("brief:Green", 0),
            ],
            &format!("subcase {n}"),
        );
    }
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
#[test] // AC 8 (three scenarios)
fn behavior_lane_matches_run_pr_calls_progress_results_and_refusals() {
    for n in 0..3 {
        let old = behavior(n);
        let new = behavior(n);
        let (old_r, old_p) = old.pr_run();
        let (new_r, new_p) = new.item_run();
        assert_eq!(new_p, old_p, "subcase {n}");
        assert_eq!(new.calls(), old.calls(), "subcase {n}");
        match (old_r, new_r) {
            (Ok(a), Ok(b)) => {
                assert_eq!(b.item(), a.item());
                assert_eq!(b.branch(), a.branch());
                assert_eq!(b.lock(), Some(a.lock()));
                assert_eq!(b.number(), a.number());
                assert_eq!(b.url(), a.url());
                assert_eq!(b.head(), a.head());
                assert_eq!(b.merge_commit(), a.merge_commit());
            }
            (Err(a), Err(b)) => assert_eq!(a, b, "subcase {n}"),
            (a, b) => panic!("subcase {n}: old {a:?}, new {b:?}"),
        }
        count(&new, &[("roles", 1), ("load", 1)], &format!("subcase {n}"));
    }
}
#[test] // AC 9 (four scenarios)
fn mechanical_pr_stage_keeps_review_ci_tool_and_closed_pr_refusals() {
    for n in 0..4 {
        let mut f = Fake::new();
        let (what, why, next): (String, String, String) = match n {
            0 => {
                f.pr_end = Err(refused());
                f.statuses.as_mut().unwrap()[1] = CommitStatus::new(
                    "shipcraft/review",
                    StatusState::Failure,
                    "on this machine: CHANGES REQUESTED, Blocking 1 (codex)",
                );
                (
                    "shipcraft/review did not approve PR #13".into(),
                    format!(
                        "shipcraft/review is failure at {H}: on this machine: CHANGES REQUESTED, Blocking 1 (codex)"
                    ),
                    format!(
                        "read the review on {U} and start a review round on {BRANCH} as AGENTS.md says (only Blocking findings open one: a new RED, then a GREEN), then run shipcraft pr on {BRANCH} and merge it yourself with shipcraft merge 13; {me} run does not run review rounds yet",
                        me = me!()
                    ),
                )
            }
            1 => {
                f.pr_end = Err(fail("shipcraft pr", "exit 97"));
                f.green_end(Ok(
                    SessionEnd::new(Some(0), false).with_final_message("done")
                ));
                (
                    "shipcraft pr failed".into(),
                    "exit 97".into(),
                    format!(
                        "check gh pr view {BRANCH} (shipcraft pr may have pushed the branch and opened its PR), fix what failed, then run shipcraft pr on {BRANCH} again and merge the PR yourself"
                    ),
                )
            }
            2 => {
                f.statuses.as_mut().unwrap()[0] = CommitStatus::new(
                    "shipcraft/ci",
                    StatusState::Failure,
                    "on this machine: shipcraft ci failed (exit code 1)",
                );
                (
                    "shipcraft/ci did not pass on PR #13".into(),
                    format!(
                        "shipcraft/ci is failure at {H}: on this machine: shipcraft ci failed (exit code 1)"
                    ),
                    format!(
                        "read .git/shipcraft/output/ci.log (Shipcraft's CI log), fix the failure on {BRANCH} as AGENTS.md says (a behavior fix takes a new RED and GREEN), then run shipcraft pr on {BRANCH} and merge it yourself with shipcraft merge 13; {me} run does not run fix rounds yet",
                        me = me!()
                    ),
                )
            }
            _ => {
                f.views = queue(vec![Ok(pr(PrState::Closed, H, None))]);
                (
                    "PR #13 was closed without a merge".into(),
                    "gh pr view 13 says CLOSED and gives no merge commit".into(),
                    format!(
                        "reopen it at {U} and merge it yourself with shipcraft merge 13, or start the item over as AGENTS.md says; {me} run does not resume",
                        me = me!()
                    ),
                )
            }
        };
        let label = format!("subcase {n}");
        let p = err(&f, &what, &why, &next, &label);
        assert!(p.starts_with(&prefix()), "{label}");
        assert!(
            !p.iter().any(|s| s.contains("green final message")),
            "{label}"
        );
        count(&f, &[("sleep", 0)], &label);
        if n == 0 {
            let mut want = expected()[..7].to_vec();
            want.extend(paths(&[
                concat!(me!(), ": shipcraft pr ended: refused"),
                &format!("{me}: pr #13 {U} at {H}", me = me!()),
                &format!(
                    "{me}: ci passed at {H}: on this machine: CI passed",
                    me = me!()
                ),
                concat!(me!(), ": shipcraft pr refused:"),
            ]));
            want.extend(C.lines().map(|s| format!("{me}: > {s}", me = me!())));
            assert_eq!(p, want, "{label}");
        }
        if n == 1 {
            count(
                &f,
                &[
                    ("pull_request", 0),
                    ("statuses", 0),
                    ("pull_request_number", 0),
                ],
                &label,
            );
        }
    }
}
fn prompt_text(id: &str, title: &str, path: &str) -> String {
    format!(
        "You are the MECHANICAL session. Make the change the item file asks for, on AGENTS.md's mechanical lane: no RED, no GREEN and no lock.\n\nItem {id}: {title}\nItem file: {path}\n\nCommit the change on the checked-out branch once the tests it affects pass in one run (AGENTS.md). If you cannot commit (for example in a sandbox that denies writes under .git), leave the change in the working tree and exit; {me} commits it.\nNever run shipcraft red and never write under .shipcraft/locks/. If the change turns out to change behavior, undo every edit so the working tree is as you found it, commit nothing, and say why.\nNever push, never run shipcraft pr or shipcraft merge, and open no PR: {me} does that after you.\n\nNo frozen interface: the mechanical lane changes no behavior.\n\nEnvironment variables (names only): none\nDo this change only, and start no other session.",
        me = me!()
    )
}
#[test] // AC 10 (two scenarios)
fn mechanical_prompt_is_exact_pure_and_omits_interface_and_green_brief() {
    for (id, title, path, interface) in [
        ("901", "Fix a word", PATH, None),
        ("7", "it's \"quoted\"", "a b/item-7-x.md", Some("fn x();")),
    ] {
        let spec = ItemSpec::new(id, title, Lane::Mechanical, interface);
        let p = MechanicalPrompt::new(&spec, path);
        let text = p.to_string();
        assert_eq!(text, prompt_text(id, title, path), "item {id}");
        assert!(!text.ends_with('\n'), "item {id}");
        assert_eq!(text.lines().count(), 13, "item {id}");
        for forbidden in ["fn x();", "You are the GREEN session", ".shipcraft/briefs/"] {
            assert!(!text.contains(forbidden), "item {id}: {forbidden}");
        }
        assert_eq!(p, p.clone());
    }
}

#[test]
fn a_timed_out_commit_is_worded_as_a_failed_one_with_the_deadline_code() {
    let detail = "timed out after 3600 s";
    let mut a = Fake::new();
    a.files();
    a.commits = queue(vec![Err(ToolError::TimedOut {
        what: "git commit".into(),
        detail: detail.into(),
    })]);
    let mut b = Fake::new();
    b.files();
    b.commits = queue(vec![Err(fail("git commit", detail))]);
    let (a, ap) = a.item_run();
    let (b, bp) = b.item_run();
    let a = a.unwrap_err();
    let b = b.unwrap_err();
    assert_eq!(ap, bp);
    assert_eq!(a.text(), b.text());
    assert_eq!(a.code(), "command_deadline");
    assert_eq!(b.code(), "refused");
}
#[test]
fn a_timed_out_shipcraft_pr_is_not_read_as_its_refusal() {
    let mut f = behavior(0);
    let branch = f.branch();
    f.pr_end = Err(ToolError::TimedOut {
        what: "shipcraft pr".into(),
        detail: "timed out after 3600 s: pushing".into(),
    });
    let (r, p) = f.pr_run();
    let r = r.unwrap_err();
    assert_eq!(r.text(), Refusal::new(me!(), "shipcraft pr failed", "timed out after 3600 s: pushing", &format!("check gh pr view {branch} (shipcraft pr may have pushed the branch and opened its PR), fix what failed, then run shipcraft pr on {branch} again and merge the PR yourself")).text());
    assert!(
        !p.iter()
            .any(|s| s == concat!(me!(), ": shipcraft pr ended: refused"))
    );
    assert_eq!(r.code(), "command_deadline");
}
