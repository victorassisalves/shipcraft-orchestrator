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
    red_fix: Result<String, ToolError>,
    tags: RefCell<VecDeque<Result<bool, ToolError>>>,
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
                .with_path(PATH)
                .with_shipped_fix(fix()),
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
            red_fix: Ok(LOCK.into()),
            tags: queue(vec![Ok(true)]),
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
    fn red_fix(&self, fix: &ShippedFix) -> Result<String, ToolError> {
        self.call(&format!("red_fix:{}", fix.red_args().join(" ")));
        self.red_fix.clone()
    }
    fn red(&self) -> Result<String, ToolError> {
        self.call("red");
        self.red.clone()
    }
}
impl VcsRead for Fake {
    fn tag_exists(&self, name: &str) -> Result<bool, ToolError> {
        self.call(&format!("tag_exists:{name}"));
        pop(&self.tags)
    }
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

const TAG: &str = "v0.1.0";
const AT: &str = "2026-12-08T10:00-03:00";
const CMD: &str = "shipcraft red --fix --reported-at 2026-12-08T10:00-03:00 --fixes-release v0.1.0";
fn fix() -> ShippedFix {
    ShippedFix::new(ReleaseTag::parse(TAG), ReportedAt::parse(AT))
}
fn line(cmd: &str) -> String {
    format!(
        "This item fixes behavior a release already shipped, so its lock must record that: lock it with exactly `{cmd}`, never with plain `shipcraft red`, or leave the tests and stubs uncommitted with no lock, and {me} runs that command and commits them. If Shipcraft refuses that command, do not change its arguments or the item file: leave the tests and stubs uncommitted with no lock, and say why.",
        me = me!()
    )
}

fn missing_tag() -> String {
    format!(
        "{me} refused: item 002 names release v0.1.0 in its Fixes release: line, and this clone has no tag v0.1.0\nWhy: the lock records that release, and a release with no tag in this clone is a typo or a tag not fetched yet\nNext: fetch the project's tags (git fetch --tags), or write in the Fixes release: line of {PATH} the tag of the release that shipped the defect, or unknown, and commit it on main, then run again",
        me = me!()
    )
}

fn preflight() -> Vec<String> {
    paths(&[
        "roles",
        "status",
        "load",
        "root",
        "current_branch",
        "changed_paths",
        &format!("is_committed:{PATH}"),
        "branch_exists",
        "tag_exists:v0.1.0",
    ])
}
#[test] // 7
fn handover_checks_tag_then_locks_fix_with_exact_arguments_and_prompt() {
    for named in [true, false] {
        let mut f = Fake::new();
        f.dirty = queue(vec![vec![], paths(&[TEST]), vec![]]);
        let cmd = if named {
            CMD
        } else {
            "shipcraft red --fix --reported-at 2026-12-08T10:00-03:00"
        };
        if !named {
            f.spec = f
                .spec
                .with_shipped_fix(ShippedFix::new(None, ReportedAt::parse(AT)));
        }
        let (r, p) = f.run();
        assert!(r.is_ok(), "{r:?}");
        let mut want = expected('c', "exit 0", &claude());
        want[4] = format!("{me}: {cmd}: locked {LOCK}", me = me!());
        assert_eq!(p, want);
        let mut calls = preflight();
        if !named {
            calls.pop();
        }
        calls.extend(paths(&["brief", "create_branch"]));
        calls.extend(p[..3].iter().cloned());
        calls.push("run".into());
        calls.push(p[3].clone());
        calls.extend(paths(&["current_branch", "changed_since", "changed_paths"]));
        calls.push(format!(
            "red_fix:{}",
            cmd.strip_prefix("shipcraft red ").unwrap()
        ));
        calls.push(p[4].clone());
        calls.extend(paths(&["stage_all", "commit"]));
        calls.push(p[5].clone());
        calls.extend(paths(&["changed_paths", "changed_since", "status"]));
        calls.extend(p[6..].iter().cloned());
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
        assert_eq!(
            f.requests.borrow()[0].prompt().matches(&line(cmd)).count(),
            1
        );
    }
}
#[test] // 8
fn self_committed_fix_skips_handover_and_plain_item_keeps_old_behavior() {
    let mut f = Fake::new();
    f.self_committed();
    let (r, p) = f.run();
    assert!(r.is_ok(), "{r:?}");
    assert_eq!(p, expected('a', "exit 0", &claude()));
    let calls = f.calls();
    assert_eq!(
        &calls[..11],
        &[preflight(), paths(&["brief", "create_branch"])].concat()
    );
    assert!(
        !calls
            .iter()
            .any(|s| s == "red" || s.starts_with("red_fix:") || s == "stage_all" || s == "commit")
    );
    assert!(f.requests.borrow()[0].prompt().contains(&line(CMD)));
    let mut f = Fake::new();
    f.spec = ItemSpec::new("002", "A title", Lane::Behavior, Some("fn run();")).with_path(PATH);
    f.dirty = queue(vec![vec![], paths(&[TEST]), vec![]]);
    let (r, p) = f.run();
    assert!(r.is_ok(), "{r:?}");
    assert_eq!(p, expected('c', "exit 0", &claude()));
    assert_eq!(f.calls().iter().filter(|s| *s == "red").count(), 1);
    assert!(
        !f.calls()
            .iter()
            .any(|s| s.starts_with("tag_exists:") || s.starts_with("red_fix:"))
    );
    assert!(!f.requests.borrow()[0].prompt().contains("shipped"));
}
#[test] // 9
fn tag_and_shipcraft_failures_refuse_at_the_correct_stage_without_commit() {
    for missing in [true, false] {
        let mut f = Fake::new();
        f.tags = queue(vec![if missing {
            Ok(false)
        } else {
            Err(ToolError::Failed {
                what: "git show-ref".into(),
                detail: "exit 128".into(),
            })
        }]);
        let (r, p) = f.run();
        let want = if missing {
            missing_tag()
        } else {
            concat!(me!(), " refused: git show-ref failed\nWhy: exit 128\nNext: fix what git show-ref reported, then run again").into()
        };
        assert_eq!(r.unwrap_err().text(), want);
        assert!(p.is_empty());
        assert_eq!(f.calls(), preflight());
        no_writes(&f);
        assert!(!f.calls().iter().any(|s| s.starts_with("red_fix:")));
    }
    let mut f = Fake::new();
    f.dirty = queue(vec![vec![], paths(&[TEST]), vec![]]);
    f.red_fix = Err(ToolError::Failed {
        what: "shipcraft red --fix".into(),
        detail: "exited with 2; stderr: shipcraft: x".into(),
    });
    let e = refusal(&f, "shipcraft red --fix failed", true);
    assert_eq!(
        e.text(),
        format!(
            "{me} refused: shipcraft red --fix failed\nWhy: exited with 2; stderr: shipcraft: x\n{}",
            recovery(),
            me = me!()
        )
    );
    assert!(!f.calls().iter().any(|s| s == "stage_all" || s == "commit"));
}
