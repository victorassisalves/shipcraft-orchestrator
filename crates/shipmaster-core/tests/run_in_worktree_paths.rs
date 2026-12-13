//! Item 017 review round 1: paths outside docs/items reach the inner run.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_core::*;
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
const P: &str = "/work/project";
const W: &str = "/work/project.orq/item-002";
const G: &str = "/work/project/.git/worktrees/item-002";
const B: &str = "item/002-rounds-and-sha";
const IP: &str = "plans/item-002-rounds-and-sha.md";
const ARG: &str = "/work/project/plans/item-002-rounds-and-sha.md";
const C: &str = "cccccccccccccccccccccccccccccccccccccccc";
const H: &str = "68d2538787714139583150e290eeaac5d4742506";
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

fn entry(p: &str, b: &str, h: &str) -> WorktreeEntry {
    WorktreeEntry::new(Path::new(p))
        .with_branch(b)
        .with_head(sha(h))
}
fn main_tree() -> WorktreeEntry {
    entry(P, "main", C)
}
fn trees(h: &str) -> Vec<WorktreeEntry> {
    vec![main_tree(), entry(W, B, h)]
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

    fn args(&self, project: &str, item: &str, base: &str) -> Result<ItemRun, Refusal> {
        run_in_worktree(
            project,
            item,
            base,
            &WorktreePorts::new(self, self, self, self, self, self),
            &mut |s| self.call(format!("say:{s}")),
        )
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

#[test] // 28 (a)
fn reused_worktree_passes_loaded_path_outside_docs_items_relative_to_project() {
    let f = Fake::reused();
    assert_eq!(f.args(P, ARG, "main"), Ok(done()));
    let mut want = vec![
        format!("load:{ARG}"),
        "root".into(),
        "list".into(),
        format!("say:{me}: worktree {W} reused for {B}", me = me!()),
        format!("run:{W}:{IP}:main:true"),
        concat!("say:", me!(), ": inner").into(),
    ];
    want.extend(locked());
    want.extend(gone());
    assert_eq!(*f.log.borrow(), want);
}

#[test] // 28 (b)
fn old_layout_passes_absolute_item_argument_as_given() {
    let mut f = Fake::fresh();
    f.lists = q(vec![Ok(vec![entry(P, B, C)])]);
    assert_eq!(f.args(P, ARG, "main"), Ok(done()));
    assert_eq!(
        *f.log.borrow(),
        vec![
            format!("load:{ARG}"),
            "root".into(),
            "list".into(),
            format!(
                "say:{me}: {B} is checked out in {P}; {me} run goes on there, without a worktree",
                me = me!()
            ),
            format!("run:{P}:{ARG}:main:false"),
            concat!("say:", me!(), ": inner").into(),
        ]
    );
}
