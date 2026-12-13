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
fn fail(what: &str, detail: &str) -> ToolError {
    ToolError::Failed {
        what: what.into(),
        detail: detail.into(),
    }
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
    lines(&["load:002", "root", "list"])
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
fn kept() -> String {
    format!(
        "say:{me}: worktree {W} kept for {B}; run the Next line's commands in {W} (git switch main fails there), then go on with {me} run {P} 002 --worktree; to start over, once no {me} run or session uses it: git worktree remove {W} && git branch -D {B} (this drops every commit on {B})",
        me = me!()
    )
}
fn join(parts: Vec<Vec<String>>) -> Vec<String> {
    parts.into_iter().flatten().collect()
}
#[test] // 1
fn fresh_item_is_made_run_and_removed() {
    Fake::fresh().check(Ok(done()), join(vec![made(false), locked(), gone()]));
}
#[test] // 2
fn sibling_is_from_main_record_even_from_a_linked_project() {
    let mut f = Fake::fresh();
    f.root = Ok("/work/side".into());
    let side = entry("/work/side", "item/side", C);
    f.lists = q(vec![
        Ok(vec![main_tree(), side.clone()]),
        Ok(vec![main_tree(), side.clone(), entry(W, B, C)]),
        Ok(vec![main_tree(), side, entry(W, B, X)]),
    ]);
    f.runs = q(vec![Err(refusal())]);
    f.check(
        Err(refusal()),
        join(vec![
            made(false),
            locked(),
            vec!["list".into(), "release".into(), kept()],
        ]),
    );
}
#[test] // 3
fn existing_unchecked_branch_is_added_without_new_branch_or_delete() {
    let mut f = Fake::fresh();
    f.exists = Ok(true);
    f.check(Ok(done()), join(vec![made(true), locked(), gone()]));
}
#[test] // 4 a,b,c
fn reuse_precedes_project_adoption_and_passes_the_loaded_id() {
    for root in [P, W] {
        for arg in ["002", IP] {
            for ok in [true, false] {
                let mut f = Fake::reused();
                f.root = Ok(root.into());
                let result = if ok { Ok(done()) } else { Err(refusal()) };
                f.runs = q(vec![result.clone()]);
                assert_eq!(f.args(P, arg, "main"), result);
                let mut prefix = reused();
                prefix[0] = format!("load:{arg}");
                if arg == IP {
                    prefix[4] = format!("run:{W}:{IP}:main:true");
                }
                let tail = if ok {
                    gone()
                } else {
                    vec!["release".into(), kept()]
                };
                assert_eq!(*f.log.borrow(), join(vec![prefix, locked(), tail]));
            }
        }
    }
}
#[test] // 5 a,b,c
fn old_layout_adopts_only_root_and_preserves_project_argument_and_base() {
    for ok in [true, false] {
        let mut f = Fake::fresh();
        f.lists = q(vec![Ok(vec![entry(P, B, C)])]);
        let result = if ok { Ok(done()) } else { Err(refusal()) };
        f.runs = q(vec![result.clone()]);
        f.check(result,join(vec![start(),vec![format!("say:{me}: {B} is checked out in {P}; {me} run goes on there, without a worktree", me = me!()),format!("run:{P}:002:main:false"),concat!("say:", me!(), ": inner").into()]]));
    }
    let mut f = Fake::fresh();
    f.root = Ok("/work/other".into());
    f.lists = q(vec![Ok(vec![main_tree(), entry("/work/other", B, C)])]);
    assert_eq!(f.args("/work/other-link", "002", "trunk"), Ok(done()));
    assert_eq!(
        *f.log.borrow(),
        join(vec![
            start(),
            vec![
                format!(
                    "say:{me}: {B} is checked out in /work/other; {me} run goes on there, without a worktree",
                    me = me!()
                ),
                "run:/work/other-link:002:trunk:false".into(),
                concat!("say:", me!(), ": inner").into()
            ]
        ])
    );
}
fn refuse_before(f: &Fake, what: &str, why: &str, next: &str) {
    f.check(Err(Refusal::new(me!(), what, why, next)), start());
}
#[test] // 6
fn third_checkout_is_refused() {
    let mut f = Fake::fresh();
    f.lists = q(vec![Ok(vec![main_tree(), entry("/work/other", B, C)])]);
    refuse_before(
        &f,
        &format!("{B} is checked out in /work/other"),
        &format!(
            "{me} run --worktree runs an item in the project checkout given or in its own worktree {W}, never in another checkout",
            me = me!()
        ),
        &format!(
            "run {me} run /work/other 002 --worktree to go on there, or switch /work/other to another branch, then run {me} run {P} 002 --worktree again",
            me = me!()
        ),
    );
}
#[test] // 7
fn prunable_item_branch_is_refused_at_either_path() {
    for p in [W, "/work/elsewhere"] {
        let mut f = Fake::fresh();
        f.lists = q(vec![Ok(vec![main_tree(), entry(p, B, C).with_prunable()])]);
        refuse_before(
            &f,
            &format!("the worktree of {B} is gone: {p}"),
            &format!(
                "its folder was deleted, and git still lists it, so git refuses to check {B} out anywhere else"
            ),
            &format!(
                "run git worktree remove {p} (the folder is already gone; it drops only this record, and {B} and its commits stay), then run {me} run {P} 002 --worktree again",
                me = me!()
            ),
        );
    }
}
#[test] // 8; no-reason line is specified in Behavior.
fn locked_record_is_refused_before_reuse() {
    for reason in ["initializing", ""] {
        let mut f = Fake::fresh();
        f.lists = q(vec![Ok(vec![
            main_tree(),
            entry(W, B, C).with_locked(reason),
        ])]);
        let shown = if reason.is_empty() {
            "no reason given"
        } else {
            reason
        };
        refuse_before(
            &f,
            &format!("the worktree of {B} is locked ({shown}): {W}"),
            "git refuses to remove or reuse a locked worktree, and the reason initializing means a git worktree add was cut short",
            &format!(
                "if the reason is initializing, run git worktree unlock {W} && git worktree remove --force {W} ({B} and its commits stay), then run {me} run {P} 002 --worktree again; otherwise ask whoever locked it",
                me = me!()
            ),
        );
    }
}
#[test] // 9
fn own_path_with_wrong_branch_or_detached_prunable_head_is_refused() {
    for (e, name) in [
        (entry(W, "other", C), "other"),
        (
            WorktreeEntry::new(Path::new(W))
                .with_head(sha(C))
                .with_prunable(),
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
#[test] // 10 a-e
fn merge_cleanup_keeps_result_and_reports_head_lock_and_tool_failures() {
    for case in 0..5 {
        let mut f = Fake::reused();
        let mut tail = locked();
        match case {
            0 => {
                f.lists = q(vec![Ok(trees(C)), Ok(trees(X))]);
                tail.extend([
                    "list".into(),
                    "release".into(),
                    format!(
                        "say:{me}: worktree {W} kept: it is not on {B} at the merged head {H}",
                        me = me!()
                    ),
                ]);
            }
            1 => {
                f.locks = q(vec![Ok(Some(
                    RunHolder::new(&format!("{G}/orq/run.lock")).with_pid(4242),
                ))]);
                tail.push(format!(
                    "say:{me}: worktree {W} kept: another {me} run holds it ({G}/orq/run.lock)",
                    me = me!()
                ));
            }
            2 => {
                let d = format!(
                    "exit 128: fatal: '{W}' contains modified or untracked files, use --force to delete it"
                );
                f.removes = q(vec![Err(fail("git worktree remove", &d))]);
                tail.extend([
                    "list".into(),
                    format!("remove:{W}"),
                    "release".into(),
                    format!(
                        "say:{me}: worktree {W} kept: git worktree remove failed: {d}",
                        me = me!()
                    ),
                ]);
            }
            3 => {
                f.dirs = q(vec![Err(ToolError::Missing {
                    program: "git".into(),
                })]);
                tail = vec![
                    format!("git_dir:{W}"),
                    format!(
                        "say:{me}: worktree {W} kept: git is not installed or not on PATH",
                        me = me!()
                    ),
                ];
            }
            4 => {
                f.removes = q(vec![Err(ToolError::Refused(Refusal::new(
                    "git",
                    "w is locked",
                    "y",
                    "z",
                )))]);
                tail.extend([
                    "list".into(),
                    format!("remove:{W}"),
                    "release".into(),
                    format!("say:{me}: worktree {W} kept: w is locked", me = me!()),
                ]);
            }
            _ => unreachable!(),
        }
        f.check(Ok(done()), join(vec![reused(), tail]));
    }
}
#[test] // 11 a-c
fn refusal_without_commit_removes_only_created_resources_and_compare_deletes_branch() {
    for case in 0..3 {
        let mut f = Fake::fresh();
        let existing = case == 1;
        f.exists = Ok(existing);
        f.lists = q(vec![Ok(vec![main_tree()]), Ok(trees(C)), Ok(trees(C))]);
        f.runs = q(vec![Err(refusal())]);
        let mut tail = vec!["list".into(), format!("remove:{W}"), "release".into()];
        if !existing {
            tail.push(format!("delete_branch:{B}:{C}"));
        }
        let message = match case {
            0 => format!(
                "{me}: worktree {W} removed and {B} deleted: the run left no commit there; follow the refusal's Next on main, not on {B}, then run {me} run {P} 002 --worktree",
                me = me!()
            ),
            1 => format!(
                "{me}: worktree {W} removed: the run left no commit there; {B} stays",
                me = me!()
            ),
            _ => {
                f.deletes = q(vec![Err(fail(
                    "git update-ref",
                    "exit 1: error: cannot lock ref",
                ))]);
                format!(
                    "{me}: worktree {W} removed; {B} kept: git update-ref failed: exit 1: error: cannot lock ref",
                    me = me!()
                )
            }
        };
        tail.push(format!("say:{message}"));
        f.check(Err(refusal()), join(vec![made(existing), locked(), tail]));
    }
}
#[test] // 12 a-e
fn refusal_keeps_commits_reused_or_unknown_worktrees_and_never_masks_inner_refusal() {
    for case in 0..5 {
        let mut f = Fake::fresh();
        f.runs = q(vec![Err(refusal())]);
        f.lists = q(vec![Ok(vec![main_tree()]), Ok(trees(C)), Ok(trees(X))]);
        let mut prefix = made(false);
        let mut tail = vec!["list".into(), "release".into(), kept()];
        match case {
            1 => {
                f.lists = q(vec![Ok(trees(C))]);
                prefix = reused();
                tail = vec!["release".into(), kept()];
            }
            2 => {
                f.locks = q(vec![Ok(Some(RunHolder::new(&format!("{G}/orq/run.lock"))))]);
                tail = vec![format!(
                    "say:{me}: worktree {W} kept: another {me} run holds it ({G}/orq/run.lock)",
                    me = me!()
                )];
            }
            3 => {
                f.lists = q(vec![Ok(vec![main_tree()]), Ok(trees(C)), Ok(trees(C))]);
                f.removes = q(vec![Err(fail("git worktree remove", "d"))]);
                tail = vec![
                    "list".into(),
                    format!("remove:{W}"),
                    "release".into(),
                    kept(),
                ];
            }
            4 => {
                f.lists = q(vec![
                    Ok(vec![main_tree()]),
                    Err(fail("git worktree list", "d")),
                ]);
                tail = vec!["release".into(), kept()];
            }
            _ => {}
        }
        f.check(Err(refusal()), join(vec![prefix, locked(), tail]));
    }
}
#[test] // 13 a-f
fn early_errors_stop_at_the_failed_port_without_progress_or_run() {
    for case in 0..6 {
        let mut f = Fake::fresh();
        let mut log = start();
        let (what, why, next) = match case {
            0 => {
                f.spec = Err(ItemError::NotFound { item: "002".into() });
                log = lines(&["load:002"]);
                (
                    "item 002 not found".into(),
                    "no file in docs/items matches it".into(),
                    "give the item's id as in docs/items/item-<id>-*.md, or the path to its file"
                        .into(),
                )
            }
            1 => {
                f.spec = Ok(ItemSpec::new(
                    "002",
                    "Rounds and SHA",
                    Lane::Behavior,
                    Some("interface"),
                ));
                log = lines(&["load:002"]);
                (
                    "item 002 has no file path".into(),
                    "the branch name and the session's prompt are made from the item file's path"
                        .into(),
                    "give the item's id or the path to its file inside the project".into(),
                )
            }
            2 => {
                f.root = Err(fail("git rev-parse", "d"));
                log = lines(&["load:002", "root"]);
                (
                    "git rev-parse failed".into(),
                    "d".into(),
                    "fix what git rev-parse reported, then run again".into(),
                )
            }
            3 | 4 => {
                f.lists = q(vec![if case == 3 {
                    Err(fail("git worktree list", "d"))
                } else {
                    Ok(vec![])
                }]);
                (
                    "git worktree list failed".into(),
                    if case == 3 {
                        "d".into()
                    } else {
                        "git listed no worktree".into()
                    },
                    "fix what git worktree list reported, then run again".into(),
                )
            }
            _ => {
                f.adds = q(vec![Err(fail(
                    "git worktree add",
                    &format!("{W} already exists"),
                ))]);
                f.lists = q(vec![Ok(vec![main_tree()]), Ok(vec![main_tree()])]);
                log = made(false)[..7].to_vec();
                log.extend(["list".into(), format!("branch_exists:{B}")]);
                (
                    "git worktree add failed".into(),
                    format!("{W} already exists"),
                    format!(
                        "fix what git worktree add reported (move or delete {W} if nothing in it is yours), then run {me} run {P} 002 --worktree again",
                        me = me!()
                    ),
                )
            }
        };
        let (what, why, next): (String, String, String) = (what, why, next);
        f.check(Err(Refusal::new(me!(), &what, &why, &next)), log);
    }
}
#[test] // 14 a-c
fn item_changes_and_missing_base_copy_refuse_but_unrelated_personal_work_is_allowed() {
    for case in 0..3 {
        let mut f = Fake::fresh();
        if case == 2 {
            f.changed = Ok(vec!["README.md".into(), "scratch.txt".into()]);
            f.check(Ok(done()), join(vec![made(false), locked(), gone()]));
            continue;
        }
        let (what, why) = if case == 0 {
            f.changed = Ok(vec!["README.md".into(), IP.into()]);
            (format!("item file {IP} has changes in {P}"),concat!(me!(), " makes the item's worktree from main's commit, so the sessions would read the committed item file, not these changes").into())
        } else {
            f.holds = q(vec![Ok(false)]);
            (format!("item file {IP} is not committed on main"),concat!(me!(), " makes the item's worktree from main, and the sessions read the item file there").into())
        };
        let (what, why): (String, String) = (what, why);
        f.check(
            Err(Refusal::new(
                me!(),
                &what,
                &why,
                &format!(
                    "commit {IP} on main, then run {me} run {P} 002 --worktree again",
                    me = me!()
                ),
            )),
            made(false)[..if case == 0 { 5 } else { 6 }].to_vec(),
        );
    }
}
