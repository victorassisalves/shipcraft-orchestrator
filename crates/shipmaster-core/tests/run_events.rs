//! Item 017: the outer run's ordered port contract, independent of adapters.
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
const X: &str = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";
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
    fn events(&self) -> (Result<ItemRun, Refusal>, Vec<RunEvent>) {
        let mut events = Vec::new();
        let result = run_in_worktree_events(
            P,
            "002",
            "main",
            &WorktreePorts::new(self, self, self, self, self, self),
            &mut |event| events.push(event.clone()),
        );
        (result, events)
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
    fn run_events(
        &self,
        _run: &CheckoutRun,
        progress: &mut dyn FnMut(&RunEvent),
    ) -> Result<ItemRun, Refusal> {
        progress(&inner());
        pop(&self.runs)
    }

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
fn inner() -> RunEvent {
    RunEvent::BranchCreated {
        branch: B.into(),
        base: "main".into(),
    }
}
fn fold(events: impl IntoIterator<Item = RunEvent>) -> RunState {
    let mut state = RunState::default();
    for event in events {
        state.apply(&event);
    }
    state
}
const REPORT: &str = "/work/project/.git/orq/report-002.md";
const LOCK: &str = ".shipcraft/locks/66a3beb6a1da.json";
fn set_aside(stash: Option<Sha>) -> RunEvent {
    RunEvent::SetAside {
        stash,
        report: REPORT.into(),
    }
}
fn repaired(head: &str) -> RunEvent {
    RunEvent::RedRepaired {
        lock: LOCK.into(),
        head: head.into(),
    }
}
fn made(base: Option<&str>) -> RunEvent {
    RunEvent::WorktreeCreated {
        worktree: W.into(),
        branch: B.into(),
        base: base.map(str::to_owned),
    }
}
fn left(worktree: &str, removed: bool) -> RunEvent {
    RunEvent::WorktreeLeft {
        worktree: worktree.into(),
        removed,
        line: concat!(me!(), ": worktree left").into(),
    }
}
#[test]
fn run_events_print_todays_lines() {
    let cases = [
        (
            inner(),
            format!("{me}: branch {B} created from main", me = me!()),
        ),
        (
            RunEvent::Resuming {
                id: "002".into(),
                phase: "pr".into(),
                branch: B.into(),
            },
            format!("{me}: resuming item 002 at pr on {B}", me = me!()),
        ),
        (
            RunEvent::GreenStarted {
                role: "claude (model x, effort high)".into(),
            },
            concat!(me!(), ": green started: claude (model x, effort high)").into(),
        ),
        (
            RunEvent::PrStarted {
                title: "feat: item 002".into(),
            },
            concat!(me!(), ": shipcraft pr started: feat: item 002").into(),
        ),
        (
            RunEvent::PrRead {
                number: 13,
                url: U.into(),
                head: sha(H),
            },
            format!("{me}: pr #13 {U} at {H}", me = me!()),
        ),
        (
            RunEvent::FixStarted {
                role: "claude".into(),
                reason: FixReason::Review,
                round: 1,
                cap: 2,
                head: sha(H),
            },
            format!(
                "{me}: fix started: claude (review round 1 of 2) at {H}",
                me = me!()
            ),
        ),
        (
            RunEvent::FixCommitted { head: sha(X) },
            format!("{me}: fix committed at {X}", me = me!()),
        ),
        (
            set_aside(Some(sha(C))),
            format!(
                "{me}: set aside: stash {C}; report kept at {REPORT}",
                me = me!()
            ),
        ),
        (
            set_aside(None),
            format!(
                "{me}: set aside: nothing to stash; report kept at {REPORT}",
                me = me!()
            ),
        ),
        (
            repaired(X),
            format!("{me}: red repaired: lock {LOCK} at {X}", me = me!()),
        ),
        (
            RunEvent::Restored { stash: sha(C) },
            format!("{me}: restored: stash {C}", me = me!()),
        ),
        (
            RunEvent::Line(concat!(me!(), ": red started: claude").into()),
            concat!(me!(), ": red started: claude").into(),
        ),
    ];
    for (event, expected) in cases {
        assert_eq!(event.to_string(), expected, "{event:?}");
    }
}
#[test]
fn worktree_events_print_todays_lines() {
    let line = format!("{me}: worktree {W} removed; {B} stays", me = me!());
    for (event, expected) in [
        (
            made(Some("main")),
            format!("{me}: worktree {W} created for {B} from main", me = me!()),
        ),
        (
            made(None),
            format!("{me}: worktree {W} created for {B}", me = me!()),
        ),
        (
            RunEvent::WorktreeReused {
                worktree: W.into(),
                branch: B.into(),
            },
            format!("{me}: worktree {W} reused for {B}", me = me!()),
        ),
        (
            RunEvent::WorktreeLeft {
                worktree: W.into(),
                removed: true,
                line: line.clone(),
            },
            line,
        ),
    ] {
        assert_eq!(event.to_string(), expected, "{event:?}");
    }
}
#[test]
fn a_new_run_state_is_empty() {
    let state = RunState::default();
    assert_eq!(state.branch(), None);
    assert_eq!(state.pr_stage(), None);
    assert_eq!(state.fix_round(), None);
    assert_eq!(state.repair(), None);
    assert_eq!(state.worktree(), None);
}
#[test]
fn lines_change_no_run_state() {
    let lines = [
        format!("{me}: branch {B} created from main", me = me!()),
        format!("{me}: resuming item 002 at pr on {B}", me = me!()),
        concat!(me!(), ": shipcraft pr started: feat: item 002").into(),
        format!("{me}: pr #13 {U} at {H}", me = me!()),
        format!(
            "{me}: fix started: claude (ci round 1 of 2) at {H}",
            me = me!()
        ),
        format!(
            "{me}: set aside: stash {C}; report kept at /r.md",
            me = me!()
        ),
        format!("{me}: worktree {W} created for {B}", me = me!()),
    ];
    assert_eq!(
        fold(lines.into_iter().map(RunEvent::Line)),
        RunState::default()
    );
}
#[test]
fn the_run_state_keeps_the_branch_created_or_resumed() {
    let resume = |phase: &str| RunEvent::Resuming {
        id: "002".into(),
        phase: phase.into(),
        branch: "item/002-other".into(),
    };
    let state = fold([inner()]);
    assert_eq!(state.branch(), Some(B));
    assert_eq!(state.pr_stage(), None);
    let state = fold([inner(), resume("green")]);
    assert_eq!(state.branch(), Some("item/002-other"));
    assert_eq!(state.pr_stage(), None);
    let state = fold([resume("pr")]);
    assert_eq!(state.branch(), Some("item/002-other"));
    assert_eq!(state.pr_stage(), Some(None));
}
#[test]
fn the_run_state_keeps_the_pr_stage_and_a_read_pr() {
    let started = RunEvent::PrStarted {
        title: "feat: item 002".into(),
    };
    let read = RunEvent::PrRead {
        number: 13,
        url: U.into(),
        head: sha(H),
    };
    assert_eq!(fold([started.clone()]).pr_stage(), Some(None));
    assert_eq!(
        fold([started.clone(), read.clone()]).pr_stage(),
        Some(Some((13, U)))
    );
    assert_eq!(fold([read, started]).pr_stage(), Some(Some((13, U))));
}
#[test]
fn the_run_state_keeps_a_fix_round_until_it_commits() {
    let fix = RunEvent::FixStarted {
        role: "claude".into(),
        reason: FixReason::Ci,
        round: 2,
        cap: 2,
        head: sha(H),
    };
    let committed = RunEvent::FixCommitted { head: sha(X) };
    assert_eq!(fold([fix.clone()]).fix_round(), Some(sha(H)));
    assert_eq!(fold([fix.clone(), committed.clone()]).fix_round(), None);
    assert_eq!(fold([fix, committed, inner()]).branch(), Some(B));
}
#[test]
fn the_run_state_keeps_a_repair_until_restored_or_a_green_starts() {
    let kept = |stash, repaired| RepairState {
        stash,
        report: REPORT.into(),
        repaired,
    };
    assert_eq!(
        fold([set_aside(Some(sha(C)))]).repair(),
        Some(&kept(Some(sha(C)), None))
    );
    assert_eq!(
        fold([set_aside(None), repaired(X)]).repair(),
        Some(&kept(None, Some(sha(X))))
    );
    assert_eq!(
        fold([set_aside(None), repaired("not a sha")]).repair(),
        Some(&kept(None, None))
    );
    assert_eq!(fold([repaired(X)]).repair(), None);
    assert_eq!(
        fold([
            set_aside(Some(sha(C))),
            repaired(X),
            RunEvent::Restored { stash: sha(C) }
        ])
        .repair(),
        None
    );
    assert_eq!(
        fold([
            set_aside(None),
            RunEvent::GreenStarted {
                role: "claude".into()
            }
        ])
        .repair(),
        None
    );
}
#[test]
fn the_run_state_keeps_the_worktree_until_it_is_removed() {
    for events in [
        vec![made(Some("main"))],
        vec![made(Some("main")), left(W, false)],
        vec![made(Some("main")), left("/elsewhere", true)],
    ] {
        assert_eq!(fold(events).worktree(), Some((W, B)));
    }
    assert_eq!(fold([made(Some("main")), left(W, true)]).worktree(), None);
    assert_eq!(
        fold([RunEvent::WorktreeReused {
            worktree: W.into(),
            branch: "item/002-other".into()
        }])
        .worktree(),
        Some((W, "item/002-other"))
    );
}
#[test]
fn run_in_worktree_events_reports_typed_events() {
    let (result, events) = Fake::fresh().events();
    assert_eq!(result, Ok(done()));
    assert_eq!(
        events,
        vec![
            made(Some("main")),
            inner(),
            RunEvent::WorktreeLeft {
                worktree: W.into(),
                removed: true,
                line: format!("{me}: worktree {W} removed; {B} stays", me = me!())
            }
        ]
    );
}
#[test]
fn run_in_worktree_events_reports_a_kept_worktree() {
    let mut fake = Fake::reused();
    fake.runs = q(vec![Err(refusal())]);
    let (result, events) = fake.events();
    assert_eq!(result, Err(refusal()));
    assert_eq!(events.len(), 3);
    assert_eq!(
        events[0],
        RunEvent::WorktreeReused {
            worktree: W.into(),
            branch: B.into()
        }
    );
    assert_eq!(events[1], inner());
    match &events[2] {
        RunEvent::WorktreeLeft {
            worktree,
            removed,
            line,
        } => {
            assert_eq!(worktree, W);
            assert!(!removed);
            assert!(line.starts_with(&format!("{me}: worktree {W} kept for {B}; ", me = me!())));
        }
        other => panic!("expected typed WorktreeLeft, got {other:?}"),
    }
}
