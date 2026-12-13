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
    git_dirs: RefCell<VecDeque<Result<Option<PathBuf>, ToolError>>>,
    live: Result<Option<LiveSession>, ToolError>,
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
            git_dirs: queue(vec![Ok(Some("/work/main/.git/worktrees/draft-002".into()))]),
            live: Ok(None),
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
    fn live_at(&self, dir: &Path) -> Result<Option<LiveSession>, ToolError> {
        self.call(&format!("draft:live:{}", dir.display()));
        self.live.clone()
    }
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
    fn git_dir_at(&self, path: &Path) -> Result<Option<PathBuf>, ToolError> {
        self.call(&format!("draft:git_dir:{}", path.display()));
        pop(&self.git_dirs)
    }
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

const GD: &str = "/work/main/.git/worktrees/draft-002";
#[test] // 6
fn draft_session_uses_worktree_git_dir_and_directory_failure_falls_back() {
    for mode in 0..3 {
        let mut f = Fake::new();
        f.git_dirs = queue(vec![match mode {
            0 => Ok(Some(GD.into())),
            1 => Ok(None),
            _ => Err(fail("git rev-parse", "g")),
        }]);
        let (r, p) = f.run_drafted();
        assert!(r.is_ok(), "{r:?}");
        let calls = f.calls();
        let run = at(&calls, "run");
        let mut want = paths(&[
            "draft:main",
            &format!("draft:add:{F}"),
            &format!("draft:head:{F}"),
            &format!("draft:git_dir:{F}"),
        ]);
        if mode == 2 {
            want.push(format!("draft:remove:{F}"));
        } else {
            want.push("draft:start".into());
        }
        assert_eq!(
            calls[..run]
                .iter()
                .filter(|s| s.starts_with("draft:"))
                .cloned()
                .collect::<Vec<_>>(),
            want
        );
        if mode == 2 {
            assert_eq!(
                &p[2..4],
                paths(&[
                    REMOVED,
                    concat!(
                        me!(),
                        ": draft: not started: g; the GREEN starts after the RED, as without --draft"
                    )
                ])
            );
            assert_eq!(f.requests.borrow()[1].prompt(), from_red(&f));
        } else {
            let reqs = f.draft_requests.borrow();
            assert_eq!(reqs.len(), 1);
            let req = &reqs[0];
            assert_eq!(
                req.session_dir(),
                if mode == 0 { Some(Path::new(GD)) } else { None }
            );
            assert_eq!(req.role(), &claude());
            assert_eq!(req.phase(), Phase::Green);
            assert_eq!(req.dir(), Path::new(F));
            assert_eq!(req.timeout(), Duration::from_secs(3));
            assert_eq!(
                req.prompt(),
                PhasePrompt::new(Phase::Green, GREEN_BRIEF, &f.spec, PATH)
                    .with_draft()
                    .to_string()
            );
        }
    }
}
#[test] // 7
fn existing_draft_probes_session_without_stopping_it_and_reports_live_or_unreadable() {
    for mode in 0..4 {
        let mut f = Fake::new();
        f.adds = Err(fail("git worktree add", &format!("{F} already exists")));
        let suffix = match mode {
            0 => {
                f.live = Ok(Some(LiveSession::new(
                    4242,
                    &format!("{GD}/orq/session.json"),
                )));
                concat!(
                    "; a draft session of an earlier ",
                    me!(),
                    " run may still run in it (process group 4242): check it with pgrep -l -g 4242"
                )
            }
            1 => "",
            2 => {
                f.live = Err(fail("session file", "bad"));
                "; its session file cannot be read: bad"
            }
            _ => {
                f.git_dirs = queue(vec![Err(fail("git rev-parse", "g"))]);
                ""
            }
        };
        let (r, p) = f.run_drafted();
        assert!(r.is_ok(), "{r:?}");
        assert_eq!(
            p[2],
            format!(
                "{me}: draft: not started: {F} already exists{suffix}; the GREEN starts after the RED, as without --draft",
                me = me!()
            )
        );
        let mut want = paths(&[
            "draft:main",
            &format!("draft:add:{F}"),
            &format!("draft:git_dir:{F}"),
        ]);
        if mode != 3 {
            want.push(format!("draft:live:{GD}"));
        }
        assert_eq!(draft_calls(&f), want);
    }
}
