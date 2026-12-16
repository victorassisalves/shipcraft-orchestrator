#![allow(dead_code)]
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_core::*;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::time::Duration;
const PATH: &str = "docs/items/item-002-rounds-and-sha.md";
const BRANCH: &str = "item/002-rounds-and-sha";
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
    checks: RefCell<VecDeque<Result<LockCheck, ToolError>>>,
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
}
impl Fake {
    fn new() -> Self {
        Self {
            checks: queue(vec![]),
            calls: RefCell::new(vec![]),
            roles: Ok(Some(Roles {
                red: Some(codex()),
                green: Some(claude()),
                review: Some(codex()),
            })),
            spec: ItemSpec::new("002", "A title", Lane::Behavior, Some("fn run();"))
                .with_path(PATH),
            status: queue(vec![
                Ok(ProjectStatus::new("main", &[])),
                Ok(ProjectStatus::new(BRANCH, &[LOCK])),
                Ok(ProjectStatus::new(BRANCH, &[])),
            ]),
            root: Ok(PathBuf::from("/work/project")),
            branches: queue(vec!["main".into(), BRANCH.into(), BRANCH.into()]),
            dirty: queue(vec![vec![], paths(&[TEST]), vec![], vec![]]),
            committed: queue(vec![vec![], paths(&[LOCK, TEST])]),
            exists: false,
            item_committed: true,
            old_lock: false,
            brief: Some(BRIEF.into()),
            create: Ok(()),
            sessions: queue(vec![
                Ok(SessionEnd::new(Some(0), false)),
                Ok(SessionEnd::new(Some(0), false)),
            ]),
            green_brief: Some(GREEN_BRIEF.into()),
            heads: queue(vec![Ok(R.into()), Ok(H.into())]),
            ancestor: true,
            head_paths: paths(&[LOCK]),
            lock_committed: true,
            red: Ok(LOCK.into()),
            commits: queue(vec![Ok(()), Ok(())]),
            requests: RefCell::new(vec![]),
        }
    }
    fn call(&self, s: &str) {
        self.calls.borrow_mut().push(s.into());
    }
    fn calls(&self) -> Vec<String> {
        self.calls.borrow().clone()
    }
    fn run(&self) -> (Result<GreenRun, Refusal>, Vec<String>) {
        let ports = RunPorts::new(self, self, self, self, self, self, self);
        let green = GreenPorts::new(&ports, self);
        let mut progress = vec![];
        let result = run_green(
            "project",
            "002",
            "main",
            Duration::from_secs(3),
            &green,
            &mut |s| {
                self.call(s);
                progress.push(s.into());
            },
        );
        (result, progress)
    }
    fn run_checked(&self) -> (Result<GreenRun, Refusal>, Vec<String>) {
        let ports = RunPorts::new(self, self, self, self, self, self, self);
        let green = GreenPorts::new(&ports, self).with_check(self);
        let mut progress = vec![];
        let result = run_green(
            "project",
            "002",
            "main",
            Duration::from_secs(3),
            &green,
            &mut |s| {
                self.call(s);
                progress.push(s.into());
            },
        );
        (result, progress)
    }
    fn red_run(&self) -> Result<RedRun, Refusal> {
        let ports = RunPorts::new(self, self, self, self, self, self, self);
        run_red(
            "project",
            "002",
            "main",
            Duration::from_secs(3),
            &ports,
            &mut |_| {},
        )
    }
    fn files(&mut self) {
        self.heads = queue(vec![Ok(R.into()), Ok(R.into())]);
        self.dirty = queue(vec![
            vec![],
            paths(&[TEST]),
            vec![],
            paths(&["src/lib.rs"]),
            vec![],
        ]);
    }
    fn nothing(&mut self) {
        self.heads = queue(vec![Ok(R.into()), Ok(R.into())]);
    }
    fn green_end(&mut self, end: Result<SessionEnd, ToolError>) {
        self.sessions = queue(vec![Ok(SessionEnd::new(Some(0), false)), end]);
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
        assert_eq!(item, "002");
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
        assert_eq!(name, BRANCH);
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
        Ok(if path == PATH {
            self.item_committed
        } else {
            if path == LOCK {
                self.lock_committed
            } else {
                self.old_lock
            }
        })
    }
}
impl VcsWrite for Fake {
    fn create_branch(&self, name: &str) -> Result<(), ToolError> {
        assert_eq!(name, BRANCH);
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
fn recovery() -> String {
    format!(
        "Next: set aside the session's files (git stash push --include-untracked), then git switch main && git branch -D {BRANCH} to start over (this drops any commit on {BRANCH}), or finish the item by hand on {BRANCH}"
    )
}
fn first(f: &Fake, want: &str) -> (Refusal, Vec<String>) {
    let (r, p) = f.run();
    let e = r.unwrap_err();
    assert_eq!(e.text().lines().count(), 3, "{want}");
    assert_eq!(
        e.text().lines().next(),
        Some(format!("{me} refused: {want}", me = me!()).as_str()),
        "{want}"
    );
    (e, p)
}
fn recovered(e: &Refusal, label: &str) {
    assert_eq!(
        e.text().lines().nth(2),
        Some(recovery().as_str()),
        "{label}"
    );
}
fn red_only(f: &Fake, label: &str) {
    assert_eq!(f.count("stage_all"), 1, "{label}");
    assert_eq!(f.count("commit:test: RED for item 002"), 1, "{label}");
    assert_eq!(f.count("commit:feat: GREEN for item 002"), 0, "{label}");
}
fn expected(files: bool) -> Vec<String> {
    let mut p = vec![
        concat!(me!(), ": item 002: A title").into(),
        format!("{me}: branch {BRANCH} created from main", me = me!()),
        format!("{me}: red started: {}", codex(), me = me!()),
        concat!(me!(), ": red ended: exit 0").into(),
        format!("{me}: shipcraft red: locked {LOCK}", me = me!()),
        concat!(me!(), ": commit: test: RED for item 002").into(),
        format!("{me}: red committed: lock {LOCK}", me = me!()),
        concat!(me!(), ": green started: claude").into(),
        concat!(me!(), ": green ended: exit 0").into(),
    ];
    if files {
        p.push(concat!(me!(), ": commit: feat: GREEN for item 002").into());
    }
    p.extend([
        format!("{me}: green committed: lock {LOCK} closed", me = me!()),
        concat!(
            me!(),
            ": stopped at pr: ",
            me!(),
            " run opens the PR in a later version"
        )
        .into(),
        format!(
            "{me}: next: run shipcraft pr on {BRANCH} to open the PR",
            me = me!()
        ),
    ]);
    p
}

impl ShipcraftCheck for Fake {
    fn check(&self) -> Result<LockCheck, ToolError> {
        self.call("check");
        pop(&self.checks)
    }
}
const STILL: &str = concat!(
    me!(),
    " refused: lock .shipcraft/locks/66a3beb6a1da.json is still open after the green commit"
);
const WHY: &str =
    "Why: Shipcraft's commit hook keeps a lock open while one of its locked cases fails";
const CLOSE: &str = "commit:chore(shipcraft): close lock 66a3beb6a1da";
fn committed_open(f: &mut Fake) {
    f.heads = queue(vec![Ok(R.into()), Ok(H.into())]);
    f.status = queue(vec![
        Ok(ProjectStatus::new("main", &[])),
        Ok(ProjectStatus::new(BRANCH, &[LOCK])),
        Ok(ProjectStatus::new(BRANCH, &[LOCK])),
        Ok(ProjectStatus::new(BRANCH, &[])),
    ]);
    f.dirty = queue(vec![vec![], paths(&[TEST]), vec![], vec![], paths(&[LOCK])]);
    f.commits = queue(vec![Ok(()), Ok(())]);
    f.head_paths = paths(&[LOCK]);
    f.green_end(Ok(
        SessionEnd::new(Some(0), false).with_final_message("done")
    ));
}
fn closes(f: &mut Fake) {
    f.checks = queue(vec![Ok(LockCheck::Closes { lock: LOCK.into() })]);
}
fn refusal(r: Result<GreenRun, Refusal>, first: &str, why: &str, next: &str) {
    assert_eq!(r.unwrap_err().text(), format!("{first}\n{why}\n{next}"));
}
fn no_close(f: &Fake, p: &[String]) {
    assert_eq!(f.count(CLOSE), 0);
    assert!(
        !p.iter()
            .any(|s| s.starts_with(concat!(me!(), ": shipcraft check"))
                || s.starts_with(concat!(me!(), ": green committed")))
    );
}
fn close_lines() -> Vec<String> {
    paths(&[
        concat!(
            me!(),
            ": shipcraft check: lock .shipcraft/locks/66a3beb6a1da.json closes"
        ),
        concat!(me!(), ": commit: chore(shipcraft): close lock 66a3beb6a1da"),
    ])
}

fn with_output(output: &[&str]) -> Fake {
    let mut f = Fake::new();
    committed_open(&mut f);
    f.checks = queue(vec![Ok(LockCheck::StillFails {
        lock: LOCK.into(),
        output: paths(output),
    })]);
    f
}
#[test]
fn the_output_comes_before_the_final_message_and_the_refusal() {
    let f = with_output(&["FAIL auth::login_works", "", "a\x00b\x1b[2J\tend\r"]);
    let (r, p) = f.run_checked();
    let mut want = expected(false);
    want.truncate(9);
    want.extend(paths(&[
        concat!(me!(), ": outside the session, shipcraft check printed:"),
        concat!(me!(), ": > FAIL auth::login_works"),
        concat!(me!(), ": >"),
        concat!(me!(), ": > ab[2J\tend"),
        concat!(me!(), ": green final message:"),
        concat!(me!(), ": > done"),
    ]));
    assert_eq!(p, want);
    refusal(
        r,
        STILL,
        &format!(
            "{WHY}; shipcraft check outside the session: locked cases still fail; lock {LOCK} stays open; the run's lines above show the end of what it printed"
        ),
        &recovery(),
    );
    no_close(&f, &p);
}
#[test]
fn a_lock_whose_cases_fail_is_never_closed() {
    for output in [
        "FAIL real_case",
        "shipcraft: all locked cases pass; lock x closes in this commit.",
    ] {
        let f = with_output(&[output]);
        let (r, p) = f.run_checked();
        assert!(r.is_err());
        assert_eq!(f.count("check"), 1);
        assert_eq!(f.count("changed_paths"), 4);
        red_only(&f, output);
        no_close(&f, &p);
    }
}
#[test]
fn without_output_nothing_new_is_printed() {
    let mut f = Fake::new();
    committed_open(&mut f);
    f.checks = queue(vec![Ok(LockCheck::StaysOpen { lock: LOCK.into() })]);
    let (r, p) = f.run_checked();
    let mut want = expected(false);
    want.truncate(9);
    want.extend(paths(&[
        concat!(me!(), ": green final message:"),
        concat!(me!(), ": > done"),
    ]));
    assert_eq!(p, want);
    refusal(
        r,
        STILL,
        &format!(
            "{WHY}; shipcraft check outside the session: locked cases still fail; lock {LOCK} stays open"
        ),
        &recovery(),
    );
    assert_eq!(f.count("check"), 1);
    no_close(&f, &p);
}
