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
#[test] // AC 1
fn committed_green_uses_frozen_request_and_reads_facts_in_order() {
    let f = Fake::new();
    let (r, p) = f.run();
    let r = r.unwrap();
    assert_eq!(r.item(), &f.spec);
    assert_eq!(r.branch(), BRANCH);
    assert_eq!(r.lock(), LOCK);
    assert_eq!(p, expected(false));
    for (name, count) in [
        ("status", 3),
        ("roles", 1),
        ("load", 1),
        ("head", 2),
        ("changed_by_head", 1),
        ("stage_all", 1),
        ("commit:test: RED for item 002", 1),
    ] {
        assert_eq!(f.count(name), count, "{name}");
    }
    let mut calls = paths(&[
        "roles",
        "status",
        "load",
        "root",
        "current_branch",
        "changed_paths",
    ]);
    calls.push(format!("is_committed:{PATH}"));
    calls.extend(paths(&[
        "branch_exists",
        "brief:Red",
        "brief:Green",
        "create_branch",
    ]));
    calls.extend(p[..3].iter().cloned());
    calls.push("run".into());
    calls.push(p[3].clone());
    calls.extend(paths(&[
        "current_branch",
        "changed_since",
        "changed_paths",
        "red",
    ]));
    calls.push(p[4].clone());
    calls.extend(paths(&["stage_all", "commit:test: RED for item 002"]));
    calls.push(p[5].clone());
    calls.extend(paths(&["changed_paths", "changed_since", "status"]));
    calls.push(p[6].clone());
    calls.push("head".into());
    calls.push(p[7].clone());
    calls.push("run".into());
    calls.push(p[8].clone());
    calls.extend(paths(&[
        "current_branch",
        "head",
        "contains",
        "changed_paths",
    ]));
    calls.push(format!("is_committed:{LOCK}"));
    calls.extend(paths(&["status", "changed_by_head"]));
    calls.extend(p[9..].iter().cloned());
    assert_eq!(f.calls(), calls);
    assert_eq!(
        *f.requests.borrow(),
        [
            SessionRequest::new(
                &codex(),
                Phase::Red,
                &PathBuf::from("/work/project"),
                &PhasePrompt::new(Phase::Red, BRIEF, &f.spec, PATH).to_string(),
                Duration::from_secs(3)
            ),
            SessionRequest::new(
                &claude(),
                Phase::Green,
                &PathBuf::from("/work/project"),
                &PhasePrompt::new(Phase::Green, GREEN_BRIEF, &f.spec, PATH).to_string(),
                Duration::from_secs(3)
            )
        ]
    );
    assert_eq!(f.requests.borrow()[1].permission(), PermissionMode::Auto);
}
#[test] // AC 2
fn sandboxed_green_files_are_committed_once_without_ancestry_read() {
    let mut f = Fake::new();
    f.files();
    let (r, p) = f.run();
    assert!(r.is_ok(), "{r:?}");
    assert_eq!(p, expected(true));
    assert_eq!(f.count("stage_all"), 2);
    assert_eq!(f.count("contains"), 0);
    let commits: Vec<_> = f
        .calls()
        .into_iter()
        .filter(|s| s.starts_with("commit:"))
        .collect();
    assert_eq!(
        commits,
        paths(&[
            "commit:test: RED for item 002",
            "commit:feat: GREEN for item 002"
        ])
    );
}
#[test] // AC 3
fn missing_green_brief_and_mechanical_lane_refuse_before_branch() {
    for n in 0..2 {
        let mut f = Fake::new();
        let want = if n == 0 {
            f.green_brief = None;
            "no GREEN brief (.shipcraft/briefs/green.md)"
        } else {
            f.spec = ItemSpec::new("002", "A title", Lane::Mechanical, None).with_path(PATH);
            concat!(
                "item 002 is on the mechanical lane, which ",
                me!(),
                " run does not take yet"
            )
        };
        let (_, p) = first(&f, want);
        assert!(p.is_empty(), "subcase {n}");
        assert_eq!(f.count("create_branch"), 0, "subcase {n}");
        assert_eq!(f.count("run"), 0, "subcase {n}");
        if n == 1 {
            assert_eq!(
                f.calls(),
                paths(&["roles", "status", "load"]),
                "subcase {n}"
            );
        }
    }
}
#[test] // AC 4
fn green_start_errors_preserve_refusal_and_stop_before_end() {
    for n in 0..2 {
        let mut f = Fake::new();
        let e = Refusal::verbatim(include_str!("fixtures/refusal.txt")).unwrap();
        f.green_end(Err(if n == 0 {
            ToolError::Missing {
                program: "claude".into(),
            }
        } else {
            ToolError::Refused(e.clone())
        }));
        let (r, p) = f.run();
        let got = r.unwrap_err();
        if n == 0 {
            assert_eq!(
                got.text(),
                format!(
                    "{me} refused: claude is not installed or not on PATH\nWhy: {me} run starts claude and could not find it\n{}",
                    recovery(),
                    me = me!()
                ),
                "subcase {n}"
            );
        } else {
            assert_eq!(got, e, "subcase {n}");
        }
        assert_eq!(
            p.last().map(String::as_str),
            Some(concat!(me!(), ": green started: claude")),
            "subcase {n}"
        );
        red_only(&f, &format!("subcase {n}"));
    }
}
#[test] // AC 5
fn unchanged_green_reports_sanitized_final_message_timeout_and_signal() {
    for n in 0..4 {
        let mut f = Fake::new();
        f.nothing();
        let end = match n {
            0 => SessionEnd::new(Some(0), false)
                .with_final_message("line one\r\n\nline\rthree\na\u{8}b\u{1b}[2Kc\td"),
            1 => SessionEnd::new(None, true),
            2 => SessionEnd::new(None, false),
            _ => SessionEnd::new(Some(0), false),
        };
        let how = match n {
            1 => "timed out after 3 s",
            2 => "ended by a signal",
            _ => "exit 0",
        };
        f.green_end(Ok(end));
        let (e, p) = first(
            &f,
            &format!("the green session changed nothing (claude, {how})"),
        );
        assert_eq!(
            e.text().lines().nth(1),
            Some(
                "Why: no commit after the RED commit and no change in the working tree; a GREEN that finds a locked test wrong stops and reports it"
            ),
            "subcase {n}"
        );
        let next = if n == 0 {
            format!(
                "Next: read the green session's final message above; if it reports a wrong test, repair it as AGENTS.md says, otherwise start the GREEN again by hand on {BRANCH}"
            )
        } else {
            format!(
                "Next: the green session left no final message; start the GREEN again by hand on {BRANCH} with the [roles] green agent"
            )
        };
        assert_eq!(e.text().lines().nth(2), Some(next.as_str()), "subcase {n}");
        if n == 0 {
            assert_eq!(
                &p[p.len() - 6..],
                paths(&[
                    concat!(me!(), ": green ended: exit 0"),
                    concat!(me!(), ": green final message:"),
                    concat!(me!(), ": > line one"),
                    concat!(me!(), ": >"),
                    concat!(me!(), ": > linethree"),
                    concat!(me!(), ": > ab[2Kc\td")
                ]),
                "subcase {n}"
            );
        } else {
            assert_eq!(
                p.last(),
                Some(&format!("{me}: green ended: {how}", me = me!())),
                "subcase {n}"
            );
            assert!(
                !p.iter().any(|s| s.contains("final message")),
                "subcase {n}"
            );
        }
        red_only(&f, &format!("subcase {n}"));
        assert_eq!(f.count("status"), 2, "subcase {n}");
    }
}
#[test] // AC 6
fn partial_failed_and_lock_edit_green_never_stage() {
    for n in 0..3 {
        let mut f = Fake::new();
        f.files();
        let want = match n {
            0 => {
                f.heads = queue(vec![Ok(R.into()), Ok(H.into())]);
                "the green session left a partial GREEN (claude, exit 0)".into()
            }
            1 => {
                f.green_end(Ok(SessionEnd::new(Some(1), false)));
                "the green session left changes and no commit (claude, exit 1)".into()
            }
            _ => {
                f.dirty = queue(vec![
                    vec![],
                    paths(&[TEST]),
                    vec![],
                    paths(&[LOCK, "src/lib.rs"]),
                ]);
                format!(
                    "the green session changed {LOCK}, which {me} never commits",
                    me = me!()
                )
            }
        };
        let (e, _) = first(&f, &want);
        recovered(&e, &format!("subcase {n}"));
        if n == 1 {
            assert_eq!(
                e.text().lines().nth(1),
                Some(concat!(
                    "Why: ",
                    me!(),
                    " commits a GREEN's files only after a session that exited 0 within its time"
                ))
            );
        }
        red_only(&f, &format!("subcase {n}"));
        assert_eq!(f.count("status"), 2, "subcase {n}");
    }
}
#[test] // AC 7
fn switched_rewritten_and_unreadable_red_head_stop_at_first_failed_fact() {
    for n in 0..3 {
        let mut f = Fake::new();
        let want = match n {
            0 => {
                f.branches = queue(vec!["main".into(), BRANCH.into(), "main".into()]);
                format!("the green session left {BRANCH}: main is checked out")
            }
            1 => {
                f.ancestor = false;
                format!("the green session rewrote {BRANCH}: the RED commit {R} is no longer on it")
            }
            _ => {
                f.heads = queue(vec![Err(ToolError::Failed {
                    what: "git rev-parse".into(),
                    detail: "exit 128: boom".into(),
                })]);
                "git rev-parse failed".into()
            }
        };
        let (e, p) = first(&f, &want);
        recovered(&e, &format!("subcase {n}"));
        red_only(&f, &format!("subcase {n}"));
        if n == 0 {
            assert_eq!(f.count("head"), 1, "subcase {n}");
        }
        if n == 2 {
            assert_eq!(f.count("run"), 1, "subcase {n}");
            assert!(
                !p.iter()
                    .any(|s| s.starts_with(concat!(me!(), ": green started"))),
                "subcase {n}"
            );
        }
    }
}
fn closed_fact(indices: &[usize]) {
    for &n in indices {
        let mut f = Fake::new();
        if n == 1 || n == 4 {
            f.files();
        }
        let want = match n {
            0 | 1 => {
                f.status = queue(vec![
                    Ok(ProjectStatus::new("main", &[])),
                    Ok(ProjectStatus::new(BRANCH, &[LOCK])),
                    Ok(ProjectStatus::new(BRANCH, &[LOCK])),
                ]);
                format!("lock {LOCK} is still open after the green commit")
            }
            2 => {
                f.status = queue(vec![
                    Ok(ProjectStatus::new("main", &[])),
                    Ok(ProjectStatus::new(BRANCH, &[LOCK])),
                    Ok(ProjectStatus::new(BRANCH, &[".shipcraft/locks/b.json"])),
                ]);
                "open locks after the green commit: .shipcraft/locks/b.json".into()
            }
            3 => {
                f.lock_committed = false;
                format!("lock {LOCK} is not committed on {BRANCH}")
            }
            4 => {
                f.dirty = queue(vec![
                    vec![],
                    paths(&[TEST]),
                    vec![],
                    paths(&["src/lib.rs"]),
                    paths(&["src/other.rs"]),
                ]);
                "the working tree has changes after the GREEN commit".into()
            }
            _ => {
                f.head_paths = paths(&["src/lib.rs"]);
                format!("HEAD on {BRANCH} is not the commit that closed lock {LOCK}")
            }
        };
        if n == 0 {
            f.green_end(Ok(
                SessionEnd::new(Some(0), false).with_final_message("done")
            ));
        }
        let (e, p) = first(&f, &want);
        assert!(
            !p.iter()
                .any(|s| s.starts_with(concat!(me!(), ": green committed"))),
            "subcase {n}"
        );
        assert_eq!(
            f.count("status"),
            if n == 3 || n == 4 { 2 } else { 3 },
            "subcase {n}"
        );
        assert_eq!(
            f.count("changed_by_head"),
            usize::from(n == 5),
            "subcase {n}"
        );
        if n == 0 || n == 1 {
            assert_eq!(
                e.text().lines().nth(1),
                Some(
                    "Why: Shipcraft's commit hook keeps a lock open while one of its locked cases fails"
                ),
                "subcase {n}"
            );
        }
        if n == 1 {
            assert_eq!(e.text().lines().nth(2),Some(format!("Next: HEAD is {me}'s commit feat: GREEN for item 002 with the green session's files; if the session reported a wrong test, undo that commit with git reset --soft HEAD~1 and repair the test as AGENTS.md says, otherwise fix the code on {BRANCH} and commit again", me = me!()).as_str()),"subcase {n}");
            assert_eq!(
                p.last().map(String::as_str),
                Some(concat!(me!(), ": commit: feat: GREEN for item 002")),
                "subcase {n}"
            );
        } else {
            recovered(&e, &format!("subcase {n}"));
        }
        if n == 0 {
            assert_eq!(
                &p[p.len() - 3..],
                paths(&[
                    concat!(me!(), ": green ended: exit 0"),
                    concat!(me!(), ": green final message:"),
                    concat!(me!(), ": > done")
                ])
            );
        }
        if n == 5 {
            assert_eq!(
                e.text().lines().nth(1),
                Some("Why: Shipcraft's hook judges no commit made after a lock closes")
            );
        }
    }
}
#[test] // AC 8
fn open_and_foreign_locks_refuse_with_commit_specific_recovery() {
    closed_fact(&[0, 1, 2]);
}
#[test] // AC 8
fn deleted_lock_dirty_commit_and_commit_after_close_are_refused() {
    closed_fact(&[3, 4, 5]);
}
#[test] // AC 9
fn green_commit_hook_refusal_and_failure_pass_through_without_fact() {
    for n in 0..2 {
        let mut f = Fake::new();
        f.files();
        let e = Refusal::verbatim(include_str!("fixtures/refusal.txt")).unwrap();
        f.commits = queue(vec![
            Ok(()),
            Err(if n == 0 {
                ToolError::Refused(e.clone())
            } else {
                ToolError::Failed {
                    what: "git commit".into(),
                    detail: "exit 1: boom".into(),
                }
            }),
        ]);
        let (r, p) = f.run();
        let got = r.unwrap_err();
        if n == 0 {
            assert_eq!(got, e, "subcase {n}");
        } else {
            assert_eq!(
                got.text(),
                format!(
                    "{me} refused: git commit failed\nWhy: exit 1: boom\n{}",
                    recovery(),
                    me = me!()
                ),
                "subcase {n}"
            );
        }
        assert!(
            !p.iter()
                .any(|s| s == concat!(me!(), ": commit: feat: GREEN for item 002")),
            "subcase {n}"
        );
        assert_eq!(f.count("status"), 2, "subcase {n}");
    }
}
fn red_failure(n: usize) -> Fake {
    let mut f = Fake::new();
    match n {
        0 => f.branches = queue(vec!["item/old".into()]),
        1 => {
            f.status = queue(vec![Ok(ProjectStatus::new(
                "main",
                &[".shipcraft/locks/a.json"],
            ))])
        }
        2 => f.exists = true,
        3 => {
            f.committed = queue(vec![vec![]]);
            f.dirty = queue(vec![vec![], vec![]]);
        }
        4 => {
            f.committed = queue(vec![paths(&[TEST])]);
            f.dirty = queue(vec![vec![], paths(&["leftover"])]);
        }
        5 => f.branches = queue(vec!["main".into(), "main".into()]),
        _ => {
            f.status = queue(vec![
                Ok(ProjectStatus::new("main", &[])),
                Ok(ProjectStatus::new(BRANCH, &[])),
            ])
        }
    }
    f
}
#[test] // AC 9b
fn inherited_red_refusals_match_run_red_without_starting_green() {
    for n in 0..7 {
        let red = red_failure(n).red_run().unwrap_err();
        let f = red_failure(n);
        let (got, p) = f.run();
        assert_eq!(got.unwrap_err(), red, "subcase {n}");
        assert!(
            !p.iter()
                .any(|s| s.starts_with(concat!(me!(), ": green started"))),
            "subcase {n}"
        );
        assert!(f.count("run") <= 1, "subcase {n}");
    }
}
