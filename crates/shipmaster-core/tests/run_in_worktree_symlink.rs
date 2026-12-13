//! Item 060: worktree identity through a symlinked parent.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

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
const R: &str = "/disk/orq/item-002";
const S: &str = "/DISK/orq/item-002";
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
fn entry(p: &str, b: &str, h: &str) -> WorktreeEntry {
    WorktreeEntry::new(Path::new(p))
        .with_branch(b)
        .with_head(sha(h))
}
fn main_tree() -> WorktreeEntry {
    entry(P, "main", C)
}
fn trees(h: &str) -> Vec<WorktreeEntry> {
    vec![main_tree(), entry(R, B, h)]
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
    fn resolve(&self, path: &Path) -> PathBuf {
        if path == Path::new(W) {
            self.call(format!("resolve:{W}"));
        }
        if path == Path::new(W) || path == Path::new(S) {
            R.into()
        } else {
            path.to_path_buf()
        }
    }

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
    fn acquire(&self, p: &Path, item: &str, at: Timestamp) -> Result<Option<RunHolder>, ToolError> {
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
        pop(&self.runs)
    }
}
fn lines(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| (*s).into()).collect()
}
fn start() -> Vec<String> {
    lines(&["load:002", "root", "list", &format!("resolve:{W}")])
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
fn join(parts: Vec<Vec<String>>) -> Vec<String> {
    parts.into_iter().flatten().collect()
}
fn refuse_before(f: &Fake, what: &str, why: &str, next: &str) {
    f.check(Err(Refusal::new(me!(), what, why, next)), start());
}
#[test]
fn fresh_worktree_left_no_commit_is_removed_with_its_branch() {
    let mut f = Fake::fresh();
    f.lists = q(vec![Ok(vec![main_tree()]), Ok(trees(C)), Ok(trees(C))]);
    f.runs = q(vec![Err(refusal())]);
    f.check(Err(refusal()), join(vec![made(false), locked(), vec![
        "list".into(), format!("remove:{W}"), "release".into(),
        format!("delete_branch:{B}:{C}"),
        format!("say:{me}: worktree {W} removed and {B} deleted: the run left no commit there; follow the refusal's Next on main, not on {B}, then run {me} run {P} 002 --worktree", me = me!()),
    ]]));
}
#[test]
fn resolved_record_is_reused_and_removed_after_the_merge() {
    for p in [R, W, S] {
        let mut f = Fake::reused();
        f.lists = q(vec![
            Ok(vec![main_tree(), entry(p, B, C)]),
            Ok(vec![main_tree(), entry(p, B, H)]),
        ]);
        f.check(Ok(done()), join(vec![reused(), locked(), gone()]));
    }
}
#[test] // 9
fn resolved_record_with_another_branch_or_detached_head_is_refused_as_w() {
    for (e, name) in [
        (entry(R, "other", C), "other"),
        (
            WorktreeEntry::new(Path::new(R)).with_head(sha(C)),
            "a detached HEAD",
        ),
    ] {
        let mut f = Fake::fresh();
        f.lists = q(vec![Ok(vec![main_tree(), e])]);
        refuse_before(
            &f,
            &format!("{W} is a worktree of {name}, not of {B}"),
            &format!(
                "{me} makes item 002's worktree at {W}, and git keeps that folder for another checkout",
                me = me!()
            ),
            &format!(
                "keep or move any work in {W} (git -C {W} status, git -C {W} log), then run git worktree remove {W} and {me} run {P} 002 --worktree again",
                me = me!()
            ),
        );
    }
}
#[test]
fn locked_or_prunable_resolved_record_is_named_as_w() {
    let mut f = Fake::fresh();
    f.lists = q(vec![Ok(vec![
        main_tree(),
        entry(R, B, C).with_locked("initializing"),
    ])]);
    refuse_before(
        &f,
        &format!("the worktree of {B} is locked (initializing): {W}"),
        "git refuses to remove or reuse a locked worktree, and the reason initializing means a git worktree add was cut short",
        &format!(
            "if the reason is initializing, run git worktree unlock {W} && git worktree remove --force {W} ({B} and its commits stay), then run {me} run {P} 002 --worktree again; otherwise ask whoever locked it",
            me = me!()
        ),
    );
    let mut f = Fake::fresh();
    f.lists = q(vec![Ok(vec![main_tree(), entry(R, B, C).with_prunable()])]);
    refuse_before(
        &f,
        &format!("the worktree of {B} is gone: {W}"),
        &format!(
            "its folder was deleted, and git still lists it, so git refuses to check {B} out anywhere else"
        ),
        &format!(
            "run git worktree remove {W} (the folder is already gone; it drops only this record, and {B} and its commits stay), then run {me} run {P} 002 --worktree again",
            me = me!()
        ),
    );
}
#[test]
fn another_checkout_beside_the_resolved_folder_is_still_refused() {
    for x in [
        "/disk/orq/item-002-copy",
        "/disk/orq",
        "/disk/other/item-002",
        "/work/project.orq.old/item-002",
    ] {
        let mut f = Fake::fresh();
        f.lists = q(vec![Ok(vec![main_tree(), entry(x, B, C)])]);
        assert_eq!(
            f.run(),
            Err(Refusal::new(
                me!(),
                &format!("{B} is checked out in {x}"),
                &format!(
                    "{me} run --worktree runs an item in the project checkout given or in its own worktree {W}, never in another checkout",
                    me = me!()
                ),
                &format!(
                    "run {me} run {x} 002 --worktree to go on there, or switch {x} to another branch, then run {me} run {P} 002 --worktree again",
                    me = me!()
                ),
            ))
        );
        assert!(
            !f.log
                .borrow()
                .iter()
                .any(|x| x.starts_with("add:") || x.starts_with("run:"))
        );
    }
}
