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
    session: Result<SessionEnd, ToolError>,
    red: Result<String, ToolError>,
    commit: Result<(), ToolError>,
    requests: RefCell<Vec<SessionRequest>>,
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
            spec: ItemSpec::new("002", "A title", Lane::Behavior, Some("fn run();"))
                .with_path(PATH),
            status: queue(vec![
                Ok(ProjectStatus::new("main", &[])),
                Ok(ProjectStatus::new(BRANCH, &[LOCK])),
            ]),
            root: Ok(PathBuf::from("/work/project")),
            branches: queue(vec!["main".into(), BRANCH.into()]),
            dirty: queue(vec![vec![], paths(&[LOCK, TEST]), vec![]]),
            committed: queue(vec![vec![], paths(&[LOCK, TEST])]),
            exists: false,
            item_committed: true,
            old_lock: false,
            brief: Some(BRIEF.into()),
            create: Ok(()),
            session: Ok(SessionEnd::new(Some(0), false)),
            red: Ok(LOCK.into()),
            commit: Ok(()),
            requests: RefCell::new(vec![]),
        }
    }
    fn call(&self, s: &str) {
        self.calls.borrow_mut().push(s.into());
    }
    fn calls(&self) -> Vec<String> {
        self.calls.borrow().clone()
    }
    fn run(&self) -> (Result<RedRun, Refusal>, Vec<String>) {
        let ports = RunPorts::new(self, self, self, self, self, self, self);
        let mut progress = vec![];
        let result = run_red(
            "project",
            "002",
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
    fn self_committed(&mut self) {
        self.dirty = queue(vec![vec![], vec![]]);
        self.committed = queue(vec![paths(&[LOCK, TEST]), paths(&[LOCK, TEST])]);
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
        assert_eq!(phase, Phase::Red);
        self.call("brief");
        Ok(self.brief.clone())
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
            self.old_lock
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
        assert_eq!(message, "test: RED for item 002");
        self.call("commit");
        self.commit.clone()
    }
}
impl AgentRunner for Fake {
    fn run(&self, req: &SessionRequest) -> Result<SessionEnd, ToolError> {
        self.call("run");
        self.requests.borrow_mut().push(req.clone());
        self.session.clone()
    }
}
fn recovery() -> String {
    format!(
        "Next: set aside the session's files (git stash push --include-untracked), then git switch main && git branch -D {BRANCH} to start over (this drops any commit on {BRANCH}), or finish the item by hand on {BRANCH}"
    )
}
fn refusal(f: &Fake, first: &str, after_branch: bool) -> Refusal {
    let (result, progress) = f.run();
    let e = result.unwrap_err();
    assert_eq!(
        e.text().lines().next(),
        Some(format!("{me} refused: {first}", me = me!()).as_str()),
        "{first}"
    );
    assert_eq!(e.text().lines().count(), 3, "{first}");
    if after_branch {
        assert_eq!(
            e.text().lines().nth(2),
            Some(recovery().as_str()),
            "{first}"
        );
    } else {
        assert!(progress.is_empty(), "{first}: {progress:?}");
    }
    e
}
fn no_writes(f: &Fake) {
    for name in ["create_branch", "run", "red", "stage_all", "commit"] {
        assert!(
            !f.calls().iter().any(|s| s == name),
            "{name}: {:?}",
            f.calls()
        );
    }
}
fn no_handover(f: &Fake) {
    for name in ["red", "stage_all", "commit"] {
        assert!(
            !f.calls().iter().any(|s| s == name),
            "{name}: {:?}",
            f.calls()
        );
    }
}
fn expected(kind: char, end: &str, green: &Role) -> Vec<String> {
    let mut v = vec![
        concat!(me!(), ": item 002: A title").into(),
        format!("{me}: branch {BRANCH} created from main", me = me!()),
        format!("{me}: red started: {}", codex(), me = me!()),
        format!("{me}: red ended: {end}", me = me!()),
    ];
    if kind == 'c' {
        v.push(format!("{me}: shipcraft red: locked {LOCK}", me = me!()));
    }
    if kind != 'a' {
        v.push(concat!(me!(), ": commit: test: RED for item 002").into());
    }
    v.extend([format!("{me}: red committed: lock {LOCK}", me = me!()), concat!(me!(), ": stopped at green: ", me!(), " run starts the GREEN session in a later version").into(), format!("{me}: next: start the GREEN session by hand as AGENTS.md says, with the [roles] green agent ({green}), .shipcraft/briefs/green.md, and the frozen interface of {PATH} in its prompt", me = me!())]);
    v
}
#[test] // AC 2
fn existing_new_lock_is_committed_after_all_preconditions_with_frozen_request() {
    let f = Fake::new();
    let (r, p) = f.run();
    let r = r.unwrap();
    assert_eq!(r.item(), &f.spec);
    assert_eq!(r.branch(), BRANCH);
    assert_eq!(r.lock(), LOCK);
    assert_eq!(p, expected('b', "exit 0", &claude()));
    let mut calls = paths(&[
        "roles",
        "status",
        "load",
        "root",
        "current_branch",
        "changed_paths",
    ]);
    calls.push(format!("is_committed:{PATH}"));
    calls.extend(paths(&["branch_exists", "brief", "create_branch"]));
    calls.extend(p[..3].iter().cloned());
    calls.push("run".into());
    calls.push(p[3].clone());
    calls.extend(paths(&["current_branch", "changed_since", "changed_paths"]));
    calls.push(format!("is_committed:{LOCK}"));
    calls.extend(paths(&["stage_all", "commit"]));
    calls.push(p[4].clone());
    calls.extend(paths(&["changed_paths", "changed_since", "status"]));
    calls.extend(p[5..].iter().cloned());
    assert_eq!(f.calls(), calls);
    assert_eq!(
        *f.requests.borrow(),
        [SessionRequest::new(
            &codex(),
            Phase::Red,
            &PathBuf::from("/work/project"),
            &PhasePrompt::new(Phase::Red, BRIEF, &f.spec, PATH).to_string(),
            Duration::from_secs(3)
        )]
    );
    assert_eq!(f.requests.borrow()[0].permission(), PermissionMode::Auto);
}
#[test] // AC 3
fn files_without_lock_run_shipcraft_before_staging() {
    let mut f = Fake::new();
    f.dirty = queue(vec![vec![], paths(&[TEST]), vec![]]);
    let (r, p) = f.run();
    assert!(r.is_ok(), "{r:?}");
    assert_eq!(p, expected('c', "exit 0", &claude()));
    let calls = f.calls();
    let at = |s: &str| calls.iter().position(|v| v == s).unwrap();
    assert!(at("run") < at("red") && at("red") < at("stage_all"));
    assert_eq!(calls.iter().filter(|s| *s == "red").count(), 1);
}
#[test] // AC 4
fn committed_fact_wins_over_session_exit_one() {
    let mut f = Fake::new();
    f.self_committed();
    f.session = Ok(SessionEnd::new(Some(1), false));
    let (r, p) = f.run();
    assert!(r.is_ok(), "{r:?}");
    assert_eq!(p, expected('a', "exit 1", &claude()));
    no_handover(&f);
}
#[test] // AC 5
fn next_line_formats_bare_and_configured_green_roles() {
    for green in [claude(), codex()] {
        let mut f = Fake::new();
        f.roles.as_mut().unwrap().as_mut().unwrap().green = Some(green.clone());
        let (r, p) = f.run();
        assert!(r.is_ok(), "{r:?}");
        assert_eq!(
            p.last(),
            expected('b', "exit 0", &green).last(),
            "green role {green}"
        );
    }
}
fn git_preconditions(indices: &[usize]) {
    for &n in indices {
        let mut f = Fake::new();
        let first: String = match n {
            0 => {
                f.root = Err(ToolError::Failed {
                    what: "git rev-parse".into(),
                    detail: "not a git repository".into(),
                });
                "git rev-parse failed".into()
            }
            1 => {
                f.branches = queue(vec!["item/old".into()]);
                concat!(me!(), " run starts from main, and item/old is checked out").into()
            }
            2 => {
                f.dirty = queue(vec![paths(&["untracked"])]);
                "the working tree has changes".into()
            }
            3 => {
                f.item_committed = false;
                format!("item file {PATH} is not committed on main")
            }
            4 => {
                f.exists = true;
                format!("branch {BRANCH} already exists")
            }
            _ => unreachable!(),
        };
        let e = refusal(&f, &first, false);
        no_writes(&f);
        let mut want = paths(&["roles", "status", "load", "root"]);
        if n >= 1 {
            want.push("current_branch".into());
        }
        if n >= 2 {
            want.push("changed_paths".into());
        }
        if n >= 3 {
            want.push(format!("is_committed:{PATH}"));
        }
        if n >= 4 {
            want.push("branch_exists".into());
        }
        assert_eq!(f.calls(), want, "subcase {n}");
        if n == 2 {
            let next = e.text().lines().nth(2).unwrap();
            for word in ["commit", "item", "stash", "main"] {
                assert!(next.contains(word), "{next}");
            }
        }
        if n == 4 {
            assert_eq!(e.text().lines().nth(2),Some(format!("Next: start over with git branch -D {BRANCH} (this drops any commit on it), or finish the item by hand on {BRANCH}").as_str()));
        }
    }
}
#[test] // AC 6
fn root_branch_and_dirty_preconditions_stop_at_first_read() {
    git_preconditions(&[0, 1, 2]);
}
#[test] // AC 6
fn committed_item_and_existing_branch_preconditions_do_not_write() {
    git_preconditions(&[3, 4]);
}
#[test] // AC 7
fn mechanical_missing_and_outside_paths_refuse_before_git() {
    for n in 0..4 {
        let mut f = Fake::new();
        let first: String = match n {
            0 => {
                f.spec = ItemSpec::new("002", "A title", Lane::Mechanical, None).with_path(PATH);
                concat!(
                    "item 002 is on the mechanical lane, which ",
                    me!(),
                    " run does not take yet"
                )
                .into()
            }
            1 => {
                f.spec = ItemSpec::new("002", "A title", Lane::Behavior, Some("fn run();"));
                "item 002 has no file path".into()
            }
            _ => {
                let path = if n == 2 {
                    "/abs/docs/items/item-002-rounds-and-sha.md"
                } else {
                    "../docs/items/item-002-rounds-and-sha.md"
                };
                f.spec = f.spec.clone().with_path(path);
                format!("item file {path} is outside the project")
            }
        };
        let e = refusal(&f, &first, false);
        no_writes(&f);
        assert_eq!(
            f.calls(),
            paths(&["roles", "status", "load"]),
            "subcase {n}"
        );
        if n == 0 {
            assert!(
                e.text().contains("AGENTS.md's mechanical lane"),
                "mechanical subcase {n}"
            );
        }
    }
}
#[test] // AC 7
fn filename_open_lock_brief_and_missing_config_preconditions_stop_in_order() {
    for n in 0..4 {
        let mut f = Fake::new();
        let first: String = match n {
            0 => {
                f.spec = f.spec.clone().with_path("docs/items/item-002.md");
                "item file docs/items/item-002.md is not named item-<id>-<slug>.md".into()
            }
            1 => {
                f.status = queue(vec![Ok(ProjectStatus::new(
                    "main",
                    &[".shipcraft/locks/a.json"],
                ))]);
                "open locks on main: .shipcraft/locks/a.json".into()
            }
            2 => {
                f.brief = None;
                "no RED brief (.shipcraft/briefs/red.md)".into()
            }
            _ => {
                f.roles = Ok(None);
                "project does not use Shipcraft (no .shipcraft.toml)".into()
            }
        };
        refusal(&f, &first, false);
        no_writes(&f);
        let want = match n {
            0 => paths(&["roles", "status", "load"]),
            3 => paths(&["roles"]),
            _ => {
                let mut v = paths(&[
                    "roles",
                    "status",
                    "load",
                    "root",
                    "current_branch",
                    "changed_paths",
                ]);
                v.push(format!("is_committed:{PATH}"));
                if n == 2 {
                    v.extend(paths(&["branch_exists", "brief"]));
                }
                v
            }
        };
        assert_eq!(f.calls(), want, "subcase {n}");
    }
}
#[test] // AC 8
fn create_and_agent_start_errors_stop_without_end_or_handover() {
    for n in 0..3 {
        let mut f = Fake::new();
        if n == 0 {
            f.create = Err(ToolError::Failed {
                what: "git switch".into(),
                detail: "exit 128: boom".into(),
            });
            refusal(&f, "git switch failed", false);
            assert!(f.requests.borrow().is_empty(), "create failure subcase {n}");
        } else if n == 1 {
            f.session = Err(ToolError::Missing {
                program: "codex".into(),
            });
            let e = refusal(&f, "codex is not installed or not on PATH", true);
            assert_eq!(
                e.text().lines().nth(1),
                Some(concat!(
                    "Why: ",
                    me!(),
                    " run starts codex and could not find it"
                )),
                "agent missing subcase {n}"
            );
        } else {
            let e = Refusal::verbatim(include_str!("fixtures/refusal.txt")).unwrap();
            f.session = Err(ToolError::Refused(e.clone()));
            assert_eq!(f.run().0, Err(e));
        }
        no_handover(&f);
        assert!(
            !f.calls()
                .iter()
                .any(|s| s.starts_with(concat!(me!(), ": red ended:"))),
            "session error subcase {n}"
        );
    }
}
#[test] // AC 9
fn no_change_reports_normal_timeout_and_signal_ends() {
    for (end, how) in [
        (SessionEnd::new(Some(0), false), "exit 0"),
        (SessionEnd::new(None, true), "timed out after 3 s"),
        (SessionEnd::new(None, false), "ended by a signal"),
    ] {
        let mut f = Fake::new();
        f.session = Ok(end);
        f.dirty = queue(vec![vec![], vec![]]);
        f.committed = queue(vec![vec![]]);
        refusal(
            &f,
            &format!("the red session changed nothing (codex, {how})"),
            true,
        );
        no_handover(&f);
        assert!(
            f.calls()
                .contains(&format!("{me}: red ended: {how}", me = me!())),
            "session end {how}"
        );
    }
}
#[test] // AC 10
fn partial_old_lock_missing_fact_and_switched_branch_are_refused() {
    for n in 0..5 {
        let mut f = Fake::new();
        let first: String = match n {
            0 | 1 => {
                f.committed = queue(vec![paths(&[if n == 0 { TEST } else { LOCK }])]);
                f.dirty = queue(vec![vec![], paths(&["leftover"])]);
                "the red session left a partial RED (codex, exit 0)".into()
            }
            2 => {
                f.dirty = queue(vec![vec![], paths(&[TEST, ".shipcraft/locks/old.json"])]);
                f.old_lock = true;
                concat!(
                    "the red session changed .shipcraft/locks/old.json, which ",
                    me!(),
                    " never commits"
                )
                .into()
            }
            3 => {
                f.self_committed();
                f.committed = queue(vec![paths(&[TEST]), paths(&[TEST])]);
                f.status = queue(vec![
                    Ok(ProjectStatus::new("main", &[])),
                    Ok(ProjectStatus::new(BRANCH, &[])),
                ]);
                format!("no open lock committed on {BRANCH}")
            }
            _ => {
                f.branches = queue(vec!["main".into(), "main".into()]);
                format!("the red session left {BRANCH}: main is checked out")
            }
        };
        refusal(&f, &first, true);
        no_handover(&f);
        if n < 3 {
            assert_eq!(
                f.calls().iter().filter(|s| *s == "status").count(),
                1,
                "subcase {n}"
            );
        }
    }
}
#[test] // AC 11
fn shipcraft_red_refusal_passes_through_without_staging() {
    let mut f = Fake::new();
    f.dirty = queue(vec![vec![], paths(&[TEST])]);
    let e = Refusal::verbatim(include_str!("fixtures/refusal.txt")).unwrap();
    f.red = Err(ToolError::Refused(e.clone()));
    assert_eq!(f.run().0, Err(e));
    assert!(!f.calls().contains(&"stage_all".into()));
}
#[test] // AC 11
fn commit_hook_refusal_passes_through_verbatim() {
    let mut f = Fake::new();
    let e = Refusal::verbatim(include_str!("fixtures/refusal.txt")).unwrap();
    f.commit = Err(ToolError::Refused(e.clone()));
    assert_eq!(f.run().0, Err(e));
    assert!(
        !f.calls()
            .iter()
            .any(|s| s.starts_with(concat!(me!(), ": red committed:")))
    );
}
#[test] // AC 12
fn failed_commit_keeps_diagnostic_and_never_reports_fact() {
    let mut f = Fake::new();
    f.commit = Err(ToolError::Failed {
        what: "git commit".into(),
        detail: "exit 1: boom".into(),
    });
    let e = refusal(&f, "git commit failed", true);
    assert_eq!(e.text().lines().nth(1), Some("Why: exit 1: boom"));
    assert!(
        !f.calls()
            .iter()
            .any(|s| s.starts_with(concat!(me!(), ": red committed:")))
    );
}
#[test] // AC 13
fn red_fact_requires_clean_tree_and_exactly_one_committed_open_lock() {
    for n in 0..4 {
        let mut f = Fake::new();
        let other = ".shipcraft/locks/b.json";
        let first: String = match n {
            0 => {
                f.status = queue(vec![
                    Ok(ProjectStatus::new("main", &[])),
                    Ok(ProjectStatus::new(BRANCH, &[])),
                ]);
                format!("no open lock committed on {BRANCH}")
            }
            1 => {
                f.dirty = queue(vec![vec![], paths(&[LOCK, TEST]), paths(&["leftover"])]);
                "the working tree has changes after the RED commit".into()
            }
            2 => {
                f.self_committed();
                f.committed = queue(vec![paths(&[TEST]), paths(&[TEST])]);
                format!("no open lock committed on {BRANCH}")
            }
            _ => {
                f.self_committed();
                f.committed = queue(vec![paths(&[LOCK, other]), paths(&[LOCK, other])]);
                f.status = queue(vec![
                    Ok(ProjectStatus::new("main", &[])),
                    Ok(ProjectStatus::new(BRANCH, &[other, LOCK])),
                ]);
                format!("more than one open lock committed on {BRANCH}: {other}, {LOCK}")
            }
        };
        refusal(&f, &first, true);
        if n == 1 {
            assert_eq!(
                f.calls().iter().filter(|s| *s == "status").count(),
                1,
                "subcase {n}"
            );
        }
        assert!(
            !f.calls()
                .iter()
                .any(|s| s.starts_with(concat!(me!(), ": red committed:")))
        );
    }
}
