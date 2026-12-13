#![allow(dead_code)]
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_core::*;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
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
    main: Result<PathBuf, ToolError>,
    adds: Result<(), ToolError>,
    draft_heads: RefCell<VecDeque<Result<String, ToolError>>>,
    starts: Result<(), ToolError>,
    waits: Result<SessionEnd, ToolError>,
    parents: Result<Vec<String>, ToolError>,
    root_changed: Result<Vec<String>, ToolError>,
    readings: Result<Option<String>, ToolError>,
    locked: Result<Vec<String>, ToolError>,
    staged: Result<Vec<String>, ToolError>,
    lays: Result<Vec<String>, ToolError>,
    removes: Result<(), ToolError>,
    draft_requests: RefCell<Vec<SessionRequest>>,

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
            main: Ok("/work/main".into()),
            adds: Ok(()),
            draft_heads: queue(vec![Ok(S.into()), Ok(S.into())]),
            starts: Ok(()),
            waits: Ok(SessionEnd::new(Some(0), false)),
            parents: Ok(paths(&[S])),
            root_changed: Ok(vec![]),
            readings: Ok(Some("- chose v1\n".into())),
            locked: Ok(paths(&[".shipcraft.toml", TEST])),
            staged: Ok(paths(&[
                "README.md",
                TEST,
                PATH,
                "orq-readings.md",
                "src/lib.rs",
            ])),
            lays: Ok(paths(&["src/lib.rs"])),
            removes: Ok(()),
            draft_requests: RefCell::new(vec![]),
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
    fn run_drafted(&self) -> (Result<GreenRun, Refusal>, Vec<String>) {
        let ports = RunPorts::new(self, self, self, self, self, self, self);
        let green = GreenPorts::new(&ports, self).with_draft(self, self, self);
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

const S: &str = "cccccccccccccccccccccccccccccccccccccccc";
const F: &str = "/work/main.orq/draft-002";
const STARTED: &str = concat!(me!(), ": draft started: claude in /work/main.orq/draft-002");
const REMOVED: &str = concat!(me!(), ": draft: removed /work/main.orq/draft-002");
fn fail(what: &str, detail: &str) -> ToolError {
    ToolError::Failed {
        what: what.into(),
        detail: detail.into(),
    }
}
impl DraftRunner for Fake {
    fn start(&self, req: &SessionRequest) -> Result<(), ToolError> {
        self.call("draft:start");
        self.draft_requests.borrow_mut().push(req.clone());
        self.starts.clone()
    }
    fn wait(&self) -> Result<SessionEnd, ToolError> {
        self.call("draft:wait");
        self.waits.clone()
    }
    fn stop(&self) {
        self.call("draft:stop");
    }
}
impl DraftTree for Fake {
    fn main_checkout(&self) -> Result<PathBuf, ToolError> {
        self.call("draft:main");
        self.main.clone()
    }
    fn add_detached(&self, p: &Path) -> Result<(), ToolError> {
        self.call(&format!("draft:add:{}", p.display()));
        self.adds.clone()
    }
    fn head_at(&self, p: &Path) -> Result<String, ToolError> {
        self.call(&format!("draft:head:{}", p.display()));
        pop(&self.draft_heads)
    }
    fn parents_at(&self, p: &Path) -> Result<Vec<String>, ToolError> {
        self.call(&format!("draft:parents:{}", p.display()));
        self.parents.clone()
    }
    fn changed_at(&self, p: &Path) -> Result<Vec<String>, ToolError> {
        self.call(&format!("draft:changed:{}", p.display()));
        self.root_changed.clone()
    }
    fn readings(&self, p: &Path) -> Result<Option<String>, ToolError> {
        self.call(&format!("draft:readings:{}", p.display()));
        self.readings.clone()
    }
    fn stage_at(&self, p: &Path, start: &str) -> Result<Vec<String>, ToolError> {
        self.call(&format!("draft:stage:{}@{start}", p.display()));
        self.staged.clone()
    }
    fn lay_over(
        &self,
        from: &Path,
        start: &str,
        to: &Path,
        excludes: &[String],
    ) -> Result<Vec<String>, ToolError> {
        self.call(&format!(
            "draft:lay:{}@{start}>{}:{}",
            from.display(),
            to.display(),
            excludes.join(",")
        ));
        self.lays.clone()
    }
    fn remove_forced(&self, p: &Path) -> Result<(), ToolError> {
        self.call(&format!("draft:remove:{}", p.display()));
        self.removes.clone()
    }
}
impl LockFiles for Fake {
    fn lock_files(&self, lock: &str) -> Result<Vec<String>, ToolError> {
        self.call(&format!("draft:lock_files:{lock}"));
        self.locked.clone()
    }
}
fn kept(reason: &str) -> String {
    format!(
        "{me}: draft: kept {F}: {reason}; remove it with git worktree remove --force {F} once no process works in it and you no longer need its work",
        me = me!()
    )
}
fn today(f: &Fake) -> String {
    PhasePrompt::new(Phase::Green, GREEN_BRIEF, &f.spec, PATH).to_string()
}
fn from_red(f: &Fake) -> String {
    format!("{}\n\n{RED_START_LINE}", today(f))
}
fn at(v: &[String], value: &str) -> usize {
    v.iter()
        .position(|s| s == value)
        .unwrap_or_else(|| panic!("missing {value}: {v:?}"))
}
fn draft_calls(f: &Fake) -> Vec<String> {
    f.calls()
        .into_iter()
        .filter(|s| s.starts_with("draft:"))
        .collect()
}
#[test] // 4
fn draft_starts_between_branch_and_red_in_main_checkouts_detached_tree() {
    let f = Fake::new();
    let (r, p) = f.run_drafted();
    assert!(r.is_ok(), "{r:?}");
    let calls = f.calls();
    let create = at(&calls, "create_branch");
    let run = at(&calls, "run");
    let expected = paths(&[
        "draft:main",
        &format!("draft:add:{F}"),
        &format!("draft:head:{F}"),
        "draft:start",
    ]);
    assert_eq!(
        calls[create + 1..run]
            .iter()
            .filter(|s| s.starts_with("draft:"))
            .cloned()
            .collect::<Vec<_>>(),
        expected
    );
    assert_eq!(p[2], STARTED);
    assert!(p[3].starts_with(concat!(me!(), ": red started:")));
    let reqs = f.draft_requests.borrow();
    assert_eq!(reqs.len(), 1);
    let req = &reqs[0];
    assert_eq!(req.role(), &claude());
    assert_eq!(req.phase(), Phase::Green);
    assert_eq!(req.dir(), Path::new(F));
    assert_eq!(req.timeout(), Duration::from_secs(3));
    assert_eq!(req.session_dir(), None);
    assert_eq!(
        req.prompt(),
        PhasePrompt::new(Phase::Green, GREEN_BRIEF, &f.spec, PATH)
            .with_draft()
            .to_string()
    );
}
#[test] // 5
fn join_is_ordered_and_passes_reports_then_keeps_or_removes_after_green_facts() {
    for n in 0..3 {
        let mut f = Fake::new();
        f.committed = queue(vec![vec![], paths(&[LOCK, TEST, "src/lib.rs"])]);
        let (left, report) = if n == 0 {
            (paths(&[TEST, PATH, READINGS_FILE]), None)
        } else {
            f.staged = Ok(paths(&["README.md", READINGS_FILE, "src/lib.rs"]));
            f.sessions = queue(vec![
                Ok(SessionEnd::new(Some(0), false).with_final_message("wrote the tests")),
                Ok(SessionEnd::new(Some(0), false)),
            ]);
            (paths(&[READINGS_FILE]), Some("wrote the tests"))
        };
        if n == 2 {
            f.removes = Err(fail("git worktree remove", "busy"));
        }
        let (r, p) = f.run_drafted();
        assert!(r.is_ok(), "{n}: {r:?}");
        let red = at(&p, &format!("{me}: red committed: lock {LOCK}", me = me!()));
        assert_eq!(
            &p[red + 1..red + 4],
            paths(&[
                concat!(me!(), ": draft: waiting for the draft session"),
                concat!(me!(), ": draft ended: exit 0"),
                &format!(
                    "{me}: join: 2 path(s) laid over the RED commit, 1 left marked as a conflict, {} left out",
                    left.len(),
                    me = me!()
                )
            ])
        );
        let calls = f.calls();
        let head = at(&calls, "head");
        let second_run = calls
            .iter()
            .enumerate()
            .filter(|(_, s)| *s == "run")
            .nth(1)
            .unwrap()
            .0;
        let mut excludes = paths(&[".shipcraft.toml", TEST, PATH]);
        excludes.push(READINGS_FILE.into());
        assert_eq!(
            calls[head + 1..second_run]
                .iter()
                .filter(|s| s.starts_with("draft:"))
                .cloned()
                .collect::<Vec<_>>(),
            paths(&[
                "draft:wait",
                &format!("draft:head:{F}"),
                "draft:parents:/work/project",
                "draft:changed:/work/project",
                &format!("draft:readings:{F}"),
                &format!("draft:lock_files:{LOCK}"),
                &format!("draft:stage:{F}@{S}"),
                &format!("draft:lay:{F}@{S}>/work/project:{}", excludes.join(","))
            ])
        );
        let note = JoinNote::new(
            &paths(&["README.md", "src/lib.rs"]),
            &paths(&["src/lib.rs"]),
            &left,
            Some("- chose v1\n"),
            report,
        )
        .to_string();
        assert_eq!(
            f.requests.borrow()[1].prompt(),
            format!("{}\n\n{note}", today(&f))
        );
        let line = if n == 0 {
            kept(&format!("the join left out {TEST}, {PATH}"))
        } else if n == 1 {
            REMOVED.into()
        } else {
            format!(
                "{me}: draft: could not remove {F}: busy; once no process works in it (lsof -t +d {F} prints nothing), remove it with git worktree remove --force {F}",
                me = me!()
            )
        };
        let green = at(
            &p,
            &format!("{me}: green committed: lock {LOCK} closed", me = me!()),
        );
        assert_eq!(p[green + 1], line);
        let mut tail = expected(false)[7..].to_vec();
        tail.insert(3, line);
        assert_eq!(p[red + 4..], tail);
        assert_eq!(f.count(&format!("draft:remove:{F}")), usize::from(n != 0));
        if n != 0 {
            assert!(at(&calls, "changed_by_head") < at(&calls, &format!("draft:remove:{F}")));
        }
    }
}
#[test] // 6
fn unusable_draft_skips_join_at_first_failed_condition_and_starts_from_red() {
    for n in 0..12 {
        let mut f = Fake::new();
        let reason = match n {
            0 => {
                f.waits = Ok(SessionEnd::new(Some(1), false));
                "the draft session ended: exit 1".into()
            }
            1 => {
                f.waits = Ok(SessionEnd::new(Some(0), true));
                "the draft session ended: timed out after 3 s".into()
            }
            2 => {
                f.waits = Ok(SessionEnd::new(None, false));
                "the draft session ended: ended by a signal".into()
            }
            3 => {
                f.waits = Err(fail("draft session", "boom"));
                "the draft session could not be waited for: boom".into()
            }
            4 => {
                f.draft_heads = queue(vec![Ok(S.into()), Err(fail("git rev-parse", "g"))]);
                concat!(me!(), " cannot read the draft: g").into()
            }
            5 => {
                f.draft_heads = queue(vec![Ok(S.into()), Ok(H.into())]);
                format!("the draft session committed: HEAD of {F} is {H}, not {S}")
            }
            6 => {
                f.parents = Err(fail("git rev-list", "p"));
                concat!(me!(), " cannot read the RED commit: p").into()
            }
            7 => {
                f.parents = Ok(paths(&[H, S]));
                format!("the RED commit's parents are {H}, {S}, not {S} alone")
            }
            8 => {
                f.root_changed = Ok(paths(&["x.txt"]));
                "/work/project has 1 changed path(s) beside the RED commit".into()
            }
            9 => {
                f.readings = Err(fail(READINGS_FILE, "y"));
                concat!(me!(), " cannot read the draft: y").into()
            }
            10 => {
                f.locked = Err(fail("shipcraft lock", "z"));
                format!("{me} cannot read lock {LOCK}: z", me = me!())
            }
            _ => {
                f.staged = Err(fail("draft", "the draft changed the submodule sub"));
                concat!(
                    me!(),
                    " cannot read the draft: the draft changed the submodule sub"
                )
                .into()
            }
        };
        let (r, p) = f.run_drafted();
        assert!(r.is_ok(), "{n}: {r:?}");
        let skip = at(
            &p,
            &format!(
                "{me}: join: skipped: {reason}; the GREEN starts from the RED commit alone",
                me = me!()
            ),
        );
        assert_eq!(p[skip + 1], kept("the join was skipped"));
        assert_eq!(p[skip + 2], concat!(me!(), ": green started: claude"));
        assert!(
            !p[skip + 2..]
                .iter()
                .any(|s| s.starts_with(concat!(me!(), ": draft:")))
        );
        assert_eq!(f.requests.borrow()[1].prompt(), from_red(&f));
        let calls = draft_calls(&f);
        assert!(
            !calls
                .iter()
                .any(|s| s.starts_with("draft:lay") || s.starts_with("draft:remove"))
        );
        let last = match n {
            0..=3 => "draft:wait".into(),
            4..=5 => format!("draft:head:{F}"),
            6..=7 => "draft:parents:/work/project".into(),
            8 => "draft:changed:/work/project".into(),
            9 => format!("draft:readings:{F}"),
            10 => format!("draft:lock_files:{LOCK}"),
            _ => format!("draft:stage:{F}@{S}"),
        };
        assert_eq!(calls.last(), Some(&last), "{n}");
        if n == 3 {
            assert!(
                !p.iter()
                    .any(|s| s.starts_with(concat!(me!(), ": draft ended:")))
            );
        }
    }
}
#[test] // 7
fn draft_start_failures_fall_back_and_remove_only_a_tree_that_nobody_used() {
    for n in 0..4 {
        let mut f = Fake::new();
        let detail = match n {
            0 => {
                f.main = Err(ToolError::Missing {
                    program: "git".into(),
                });
                "git is not installed or not on PATH"
            }
            1 => {
                f.adds = Err(fail("git worktree add", &format!("{F} already exists")));
                "/work/main.orq/draft-002 already exists"
            }
            2 => {
                f.draft_heads = queue(vec![Err(fail("git rev-parse", "h"))]);
                "h"
            }
            _ => {
                f.starts = Err(fail("draft session", "cannot start a thread: x"));
                "cannot start a thread: x"
            }
        };
        let (r, p) = f.run_drafted();
        assert!(r.is_ok(), "{n}: {r:?}");
        let mut want = expected(false);
        let mut extra = vec![];
        if n >= 2 {
            extra.push(REMOVED.into());
        }
        extra.push(format!(
            "{me}: draft: not started: {detail}; the GREEN starts after the RED, as without --draft"
        , me = me!()));
        want.splice(2..2, extra);
        assert_eq!(p, want, "{n}");
        assert_eq!(f.requests.borrow()[1].prompt(), from_red(&f));
        let calls = draft_calls(&f);
        assert!(
            !calls
                .iter()
                .any(|s| s == "draft:wait" || s.starts_with("draft:lay"))
        );
        assert_eq!(f.count(&format!("draft:remove:{F}")), usize::from(n >= 2));
        if n == 0 {
            assert!(!calls.iter().any(|s| s.starts_with("draft:add")));
        }
        if n <= 1 {
            assert!(!calls.iter().any(|s| s.starts_with("draft:head")));
        }
        if n <= 2 {
            assert_eq!(f.count("draft:start"), 0);
        }
    }
}
fn refused_setup(n: usize) -> Fake {
    let mut f = Fake::new();
    match n {
        0 => {
            f.committed = queue(vec![vec![], vec![]]);
            f.dirty = queue(vec![vec![], vec![]]);
        }
        1 => f.red = Err(fail("shipcraft red", "exit 2")),
        _ => f.heads = queue(vec![Err(fail("git rev-parse", "x"))]),
    }
    f
}
#[test] // 8
fn refusal_before_wait_stops_draft_keeps_tree_and_preserves_original_refusal() {
    for n in 0..3 {
        let f = refused_setup(n);
        let twin = refused_setup(n);
        let (want, _) = twin.run();
        let (got, p) = f.run_drafted();
        assert_eq!(got.unwrap_err(), want.unwrap_err(), "{n}");
        assert_eq!(
            draft_calls(&f).last().map(String::as_str),
            Some("draft:stop")
        );
        assert_eq!(f.count("draft:wait"), 0);
        assert_eq!(f.count(&format!("draft:remove:{F}")), 0);
        assert_eq!(
            &p[p.len() - 2..],
            paths(&[
                concat!(me!(), ": draft: stopped"),
                &kept("the run stopped before the join")
            ])
        );
        let last_port = twin
            .calls()
            .into_iter()
            .rev()
            .find(|s| !s.starts_with(concat!(me!(), ":")))
            .unwrap();
        assert!(at(&f.calls(), &last_port) < at(&f.calls(), "draft:stop"));
    }
}
#[test] // 9
fn failed_apply_refuses_with_both_checkout_recovery_and_starts_no_green() {
    let mut f = Fake::new();
    f.lays = Err(fail("git apply", "error: patch failed: src/lib.rs:1"));
    let (r, p) = f.run_drafted();
    assert_eq!(
        r.unwrap_err().text(),
        format!(
            "{me} refused: {me} could not lay the draft's changes over the RED commit on {BRANCH}\nWhy: error: patch failed: src/lib.rs:1; git apply --3way may have left changes or conflict entries in /work/project\nNext: check git status on {BRANCH} and set aside or drop what the join left there, then run {me} run again, which resumes at the GREEN; the draft stays at {F}: remove it with git worktree remove --force {F} when you no longer need it",
            me = me!()
        )
    );
    assert_eq!(f.count("run"), 1);
    assert_eq!(f.count(&format!("draft:remove:{F}")), 0);
    assert!(!p.iter().any(|s| s.starts_with(concat!(me!(), ": join:"))
        || s.starts_with(concat!(me!(), ": green started"))));
}

#[test] // 10
fn timed_out_apply_keeps_checkout_recovery_and_carries_the_deadline_code() {
    let mut f = Fake::new();
    f.lays = Err(ToolError::TimedOut {
        what: "git apply".into(),
        detail: "timed out after 300 s".into(),
    });
    let (r, _) = f.run_drafted();
    let refusal = r.unwrap_err();
    assert_eq!(f.count("run"), 1);
    assert_eq!(
        refusal.text(),
        format!(
            "{me} refused: {me} could not lay the draft's changes over the RED commit on {BRANCH}\nWhy: timed out after 300 s; git apply --3way may have left changes or conflict entries in /work/project\nNext: check git status on {BRANCH} and set aside or drop what the join left there, then run {me} run again, which resumes at the GREEN; the draft stays at {F}: remove it with git worktree remove --force {F} when you no longer need it",
            me = me!()
        )
    );
    assert_eq!(
        refusal.code(),
        shipmaster_core::refusal_code::COMMAND_DEADLINE
    );
}
