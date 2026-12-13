//! Item 059: failed worktree creation reports what git made, without rollback.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_core::*;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
const P: &str = "/work/project";
const W: &str = "/work/project.orq/item-002";
const B: &str = "item/002-rounds-and-sha";
const PATH: &str = "docs/items/item-002-rounds-and-sha.md";
const C: &str = "cccccccccccccccccccccccccccccccccccccccc";
const HOOK: &str = "exit 1: post-checkout: lfs smudge failed";
fn q<T>(v: Vec<T>) -> RefCell<VecDeque<T>> {
    RefCell::new(v.into())
}
fn pop<T>(q: &RefCell<VecDeque<T>>) -> T {
    q.borrow_mut()
        .pop_front()
        .expect("unexpected extra port call")
}
fn fail(what: &str, detail: &str) -> ToolError {
    ToolError::Failed {
        what: what.into(),
        detail: detail.into(),
    }
}
fn hook() -> Result<(), ToolError> {
    Err(fail("git worktree add", HOOK))
}
fn entry(p: &str, b: &str, h: &str) -> WorktreeEntry {
    WorktreeEntry::new(Path::new(p))
        .with_branch(b)
        .with_head(Sha::parse(h).unwrap())
}
fn main_tree() -> WorktreeEntry {
    entry(P, "main", C)
}
struct Fake {
    log: RefCell<Vec<String>>,
    exists: RefCell<VecDeque<Result<bool, ToolError>>>,
    lists: RefCell<VecDeque<Result<Vec<WorktreeEntry>, ToolError>>>,
    adds: RefCell<VecDeque<Result<(), ToolError>>>,
}
impl Fake {
    fn new(existing: bool, after: Result<Vec<WorktreeEntry>, ToolError>) -> Self {
        Self {
            log: RefCell::new(vec![]),
            exists: q(vec![Ok(existing)]),
            lists: q(vec![Ok(vec![main_tree()]), after]),
            adds: q(vec![hook()]),
        }
    }
    fn call(&self, s: impl Into<String>) {
        self.log.borrow_mut().push(s.into());
    }
    fn check(&self, expected: Refusal, calls: Vec<String>) {
        let result = run_in_worktree(
            P,
            "002",
            "main",
            &WorktreePorts::new(self, self, self, self, self, self),
            &mut |s| self.call(format!("say:{s}")),
        );
        assert_eq!(result.unwrap_err(), expected);
        assert_eq!(*self.log.borrow(), calls);
    }
}
impl ItemSource for Fake {
    fn load(&self, item: &str) -> Result<ItemSpec, ItemError> {
        self.call(format!("load:{item}"));
        Ok(
            ItemSpec::new("002", "Rounds and SHA", Lane::Behavior, Some("interface"))
                .with_path(PATH),
        )
    }
}
impl VcsRead for Fake {
    fn root(&self) -> Result<PathBuf, ToolError> {
        self.call("root");
        Ok(P.into())
    }
    fn branch_exists(&self, b: &str) -> Result<bool, ToolError> {
        self.call(format!("branch_exists:{b}"));
        pop(&self.exists)
    }
    fn changed_paths(&self) -> Result<Vec<String>, ToolError> {
        self.call("changed");
        Ok(vec![])
    }
    fn current_branch(&self) -> Result<String, ToolError> {
        panic!("current_branch")
    }
    fn changed_since(&self, _base: &str) -> Result<Vec<String>, ToolError> {
        panic!("changed_since")
    }
    fn is_committed(&self, _path: &str) -> Result<bool, ToolError> {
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
        pop(&self.adds)
    }
    fn holds(&self, b: &str, p: &str) -> Result<bool, ToolError> {
        self.call(format!("holds:{b}:{p}"));
        Ok(true)
    }
    fn remove(&self, _p: &Path) -> Result<(), ToolError> {
        panic!("remove")
    }
    fn worktree_git_dir(&self, _p: &Path) -> Result<PathBuf, ToolError> {
        panic!("worktree_git_dir")
    }
    fn delete_branch(&self, _b: &str, _at: &Sha) -> Result<(), ToolError> {
        panic!("delete_branch")
    }
}
impl RunLock for Fake {
    fn acquire(
        &self,
        _p: &Path,
        _item: &str,
        _at: Timestamp,
    ) -> Result<Option<RunHolder>, ToolError> {
        panic!("acquire")
    }
    fn release(&self) {
        panic!("release")
    }
}
impl WallClock for Fake {
    fn now(&self) -> Timestamp {
        panic!("now")
    }
}
impl ItemCheckout for Fake {
    fn run(&self, _r: &CheckoutRun, _progress: &mut dyn FnMut(&str)) -> Result<ItemRun, Refusal> {
        panic!("checkout run")
    }
}
fn prefix(existing: bool) -> Vec<String> {
    vec![
        "load:002".into(),
        "root".into(),
        "list".into(),
        format!("branch_exists:{B}"),
        "changed".into(),
        format!("holds:{}:{PATH}", if existing { B } else { "main" }),
        format!("add:{W}:{B}:{}", if existing { "-" } else { "main" }),
    ]
}
fn read_after(existing: bool, branch: bool) -> Vec<String> {
    let mut calls = prefix(existing);
    calls.push("list".into());
    if branch {
        calls.push(format!("branch_exists:{B}"));
    }
    calls
}
fn made_worktree(existing: bool) -> String {
    let undo = if existing {
        format!("git worktree remove {W} ({B} and its commits stay)")
    } else {
        format!("git worktree remove {W} && git branch -D {B} (this drops every commit on {B})")
    };
    format!(
        "git made the worktree {W} for {B} before it failed; fix what git worktree add reported, then run {me} run {P} 002 --worktree again to go on in {W}, or, to undo it: {undo}",
        me = me!()
    )
}
fn today() -> String {
    format!(
        "fix what git worktree add reported (move or delete {W} if nothing in it is yours), then run {me} run {P} 002 --worktree again",
        me = me!()
    )
}
fn refusal(detail: &str, next: &str) -> Refusal {
    Refusal::new(me!(), "git worktree add failed", detail, next)
}
#[test]
fn fresh_add_that_made_the_worktree_names_both() {
    for path in [W, "/private/work/project.orq/item-002"] {
        Fake::new(false, Ok(vec![main_tree(), entry(path, B, C)])).check(
            refusal(HOOK, &made_worktree(false)),
            read_after(false, false),
        );
    }
}
#[test]
fn existing_branch_add_that_made_the_worktree_keeps_the_branch() {
    Fake::new(true, Ok(vec![main_tree(), entry(W, B, C)]))
        .check(refusal(HOOK, &made_worktree(true)), read_after(true, false));
}
#[test]
fn fresh_add_that_made_only_the_branch_names_the_branch() {
    let mut f = Fake::new(false, Ok(vec![main_tree()]));
    f.exists = q(vec![Ok(false), Ok(true)]);
    let detail = "exit 128: fatal: could not create leading directories";
    f.adds = q(vec![Err(fail("git worktree add", detail))]);
    let next = format!(
        "git made the branch {B} before it failed, and no worktree; fix what git worktree add reported (move or delete {W} if nothing in it is yours), then run {me} run {P} 002 --worktree again, which adds {W} for {B}, or, to undo it: git branch -D {B} (this drops every commit on {B})",
        me = me!()
    );
    f.check(refusal(detail, &next), read_after(false, true));
}
#[test]
fn add_that_made_nothing_or_cannot_be_read_keeps_todays_line() {
    for case in 0..5 {
        let existing = case == 3;
        let after = match case {
            2 => Err(fail("git worktree list", "d")),
            4 => Ok(vec![
                main_tree(),
                entry(W, B, C).with_locked("initializing"),
            ]),
            _ => Ok(vec![main_tree()]),
        };
        let mut f = Fake::new(existing, after);
        if case < 2 {
            f.exists = q(vec![
                Ok(false),
                if case == 0 {
                    Ok(false)
                } else {
                    Err(fail("git show-ref", "d"))
                },
            ]);
        }
        f.check(refusal(HOOK, &today()), read_after(existing, case < 2));
    }
}
#[test]
fn add_with_git_missing_or_refused_reads_nothing() {
    let r = Refusal::new(me!(), "x", "y", "z");
    for (error, expected) in [
        (
            ToolError::Missing {
                program: "git".into(),
            },
            Refusal::new(
                me!(),
                "git is not installed or not on PATH",
                concat!(me!(), " run starts git and could not find it"),
                "install git or put it on PATH, then run again",
            ),
        ),
        (ToolError::Refused(r.clone()), r),
    ] {
        let mut f = Fake::new(false, Ok(vec![]));
        f.lists = q(vec![Ok(vec![main_tree()])]);
        f.adds = q(vec![Err(error)]);
        f.check(expected, prefix(false));
    }
}

#[test]
fn a_timed_out_worktree_add_that_made_the_worktree_names_both() {
    for path in [W, "/private/work/project.orq/item-002"] {
        let mut f = Fake::new(false, Ok(vec![main_tree(), entry(path, B, C)]));
        f.adds = q(vec![Err(ToolError::TimedOut {
            what: "git worktree add".into(),
            detail: "timed out after 3600 s".into(),
        })]);
        f.check(
            refusal("timed out after 3600 s", &made_worktree(false)).with_code("command_deadline"),
            read_after(false, false),
        );
    }
}
