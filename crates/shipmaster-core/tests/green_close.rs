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
#[test]
fn rescue_committed_green_and_every_agent() {
    for codex_green in [false, true] {
        let mut f = Fake::new();
        committed_open(&mut f);
        closes(&mut f);
        if codex_green {
            f.roles = Ok(Some(Roles {
                red: Some(codex()),
                green: Some(codex()),
                review: Some(codex()),
            }));
        }
        let (r, p) = f.run_checked();
        assert_eq!(r.unwrap().lock(), LOCK);
        if !codex_green {
            let mut want = expected(false);
            want.splice(9..9, close_lines());
            assert_eq!(p, want);
        }
        assert_eq!(f.count("check"), 1);
        assert_eq!(f.count(CLOSE), 1);
        assert_eq!(f.count("stage_all"), 1);
        assert_eq!(f.count("status"), 4);
        assert_eq!(f.count("changed_paths"), 5);
        let calls = f.calls();
        let check = calls.iter().position(|s| s == "check").unwrap();
        let commit = calls.iter().position(|s| s == CLOSE).unwrap();
        assert_eq!(calls[..check].iter().filter(|s| *s == "status").count(), 3);
        assert_eq!(&calls[check + 1..commit], &["changed_paths"]);
        let after: Vec<_> = calls[commit + 1..]
            .iter()
            .filter(|s| !s.starts_with(concat!(me!(), ": ")))
            .take(3)
            .cloned()
            .collect();
        assert_eq!(
            after,
            paths(&[&format!("is_committed:{LOCK}"), "status", "changed_by_head"])
        );
    }
}
#[test]
fn nonmatching_check_verdict_keeps_refusal_and_final_message() {
    for (verdict, detail) in [
        (
            LockCheck::StaysOpen { lock: LOCK.into() },
            format!("locked cases still fail; lock {LOCK} stays open"),
        ),
        (LockCheck::NoOpenLock, "no open lock; commit allowed".into()),
        (
            LockCheck::Closes {
                lock: ".shipcraft/locks/b.json".into(),
            },
            "all locked cases pass; lock .shipcraft/locks/b.json closes in this commit".into(),
        ),
        (
            LockCheck::StaysOpen {
                lock: "x\u{1b}[2J\ny".into(),
            },
            "locked cases still fail; lock x[2Jy stays open".into(),
        ),
    ] {
        let mut f = Fake::new();
        committed_open(&mut f);
        f.checks = queue(vec![Ok(verdict)]);
        let (r, p) = f.run_checked();
        refusal(
            r,
            STILL,
            &format!("{WHY}; shipcraft check outside the session: {detail}"),
            &recovery(),
        );
        no_close(&f, &p);
        assert_eq!(f.count("check"), 1);
        assert_eq!(f.count("changed_paths"), 4);
        assert_eq!(
            &p[p.len() - 3..],
            &paths(&[
                concat!(me!(), ": green ended: exit 0"),
                concat!(me!(), ": green final message:"),
                concat!(me!(), ": > done")
            ])
        );
    }
}
#[test]
fn check_errors_are_appended_to_why() {
    let e = Refusal::verbatim(include_str!("fixtures/refusal.txt")).unwrap();
    for (error, detail) in [
        (
            ToolError::Failed {
                what: "shipcraft check".into(),
                detail: "exited with 2; stderr: boom".into(),
            },
            "exited with 2; stderr: boom".to_string(),
        ),
        (
            ToolError::Missing {
                program: "shipcraft".into(),
            },
            "shipcraft is not installed or not on PATH".into(),
        ),
        (
            ToolError::Refused(e.clone()),
            e.text().lines().next().unwrap().into(),
        ),
    ] {
        let mut f = Fake::new();
        committed_open(&mut f);
        f.checks = queue(vec![Err(error)]);
        let (r, p) = f.run_checked();
        refusal(
            r,
            STILL,
            &format!("{WHY}; shipcraft check outside the session: {detail}"),
            &recovery(),
        );
        no_close(&f, &p);
    }
}
#[test]
fn no_check_after_orq_commit_failed_exit_or_timeout() {
    for n in 0..4 {
        let mut f = Fake::new();
        committed_open(&mut f);
        let next = if n == 0 {
            f.files();
            f.status = queue(vec![
                Ok(ProjectStatus::new("main", &[])),
                Ok(ProjectStatus::new(BRANCH, &[LOCK])),
                Ok(ProjectStatus::new(BRANCH, &[LOCK])),
            ]);
            format!(
                "Next: HEAD is {me}'s commit feat: GREEN for item 002 with the green session's files; if the session reported a wrong test, undo that commit with git reset --soft HEAD~1 and repair the test as AGENTS.md says, otherwise fix the code on {BRANCH} and commit again",
                me = me!()
            )
        } else {
            f.green_end(Ok(match n {
                1 => SessionEnd::new(Some(1), false),
                2 => SessionEnd::new(None, true),
                _ => SessionEnd::new(Some(0), true),
            }));
            recovery()
        };
        let (r, p) = f.run_checked();
        refusal(r, STILL, WHY, &next);
        no_close(&f, &p);
        assert_eq!(f.count("check"), 0);
    }
}
#[test]
fn no_check_with_foreign_or_multiple_open_locks() {
    for locks in [
        &[LOCK, ".shipcraft/locks/b.json"][..],
        &[".shipcraft/locks/b.json"][..],
    ] {
        let mut f = Fake::new();
        committed_open(&mut f);
        f.status = queue(vec![
            Ok(ProjectStatus::new("main", &[])),
            Ok(ProjectStatus::new(BRANCH, &[LOCK])),
            Ok(ProjectStatus::new(BRANCH, locks)),
        ]);
        let (r, p) = f.run_checked();
        if locks.len() == 2 {
            refusal(r, STILL, WHY, &recovery());
        } else {
            assert_eq!(
                r.unwrap_err().text().lines().next(),
                Some(concat!(
                    me!(),
                    " refused: open locks after the green commit: .shipcraft/locks/b.json"
                ))
            );
        }
        no_close(&f, &p);
        assert_eq!(f.count("check"), 0);
    }
}
#[test]
fn check_must_leave_exactly_the_red_lock_changed() {
    for dirty in [paths(&[LOCK, "src/lib.rs"]), vec![], paths(&["src/lib.rs"])] {
        let mut f = Fake::new();
        committed_open(&mut f);
        closes(&mut f);
        *f.dirty.borrow_mut().back_mut().unwrap() = dirty.clone();
        let (r, p) = f.run_checked();
        let suffix = dirty
            .first()
            .map(|s| format!(", the first {s}"))
            .unwrap_or_default();
        refusal(
            r,
            &format!(
                "{me} refused: shipcraft check did not leave only lock {LOCK} changed on {BRANCH}",
                me = me!()
            ),
            &format!(
                "Why: {me} commits only the closed lock that shipcraft check staged; git lists {} changed path(s){suffix}",
                dirty.len(),
                me = me!()
            ),
            &recovery(),
        );
        no_close(&f, &p);
    }
}
#[test]
fn close_commit_errors_preserve_hook_refusal() {
    for hook in [true, false] {
        let mut f = Fake::new();
        committed_open(&mut f);
        closes(&mut f);
        let e = Refusal::verbatim(include_str!("fixtures/refusal.txt")).unwrap();
        f.commits = queue(vec![
            Ok(()),
            Err(if hook {
                ToolError::Refused(e.clone())
            } else {
                ToolError::Failed {
                    what: "git commit".into(),
                    detail: "exit 1: boom".into(),
                }
            }),
        ]);
        let (r, p) = f.run_checked();
        if hook {
            assert_eq!(r.unwrap_err(), e);
        } else {
            refusal(
                r,
                concat!(me!(), " refused: git commit failed"),
                "Why: exit 1: boom",
                &recovery(),
            );
        }
        assert_eq!(f.count(CLOSE), 1);
        assert!(!p.iter().any(
            |s| close_lines().contains(s) || s.starts_with(concat!(me!(), ": green committed"))
        ));
    }
}
#[test]
fn closed_facts_are_checked_again_without_retrying_check() {
    for open in [true, false] {
        let mut f = Fake::new();
        committed_open(&mut f);
        closes(&mut f);
        if open {
            *f.status.borrow_mut().back_mut().unwrap() = Ok(ProjectStatus::new(BRANCH, &[LOCK]));
        } else {
            f.head_paths = paths(&["src/lib.rs"]);
        }
        let (r, p) = f.run_checked();
        if open {
            refusal(r, STILL, WHY, &recovery());
        } else {
            assert_eq!(
                r.unwrap_err().text().lines().next(),
                Some(
                    format!(
                        "{me} refused: HEAD on {BRANCH} is not the commit that closed lock {LOCK}",
                        me = me!()
                    )
                    .as_str()
                )
            );
        }
        assert_eq!(f.count("check"), 1);
        assert_eq!(f.count(CLOSE), 1);
        for line in close_lines() {
            assert!(p.contains(&line));
        }
    }
}
