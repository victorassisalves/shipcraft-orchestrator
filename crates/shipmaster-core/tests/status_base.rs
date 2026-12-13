//! Item 031: read-only base gathering.
#![allow(dead_code, unused_imports)]
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use AttemptResult::{Failed, Interrupted, Ok as EndOk, Refused, WrongTest};
use Phase::{Fix, Green, Red};
use shipmaster_core::*;
use std::{
    cell::RefCell,
    collections::BTreeMap,
    path::{Path, PathBuf},
    rc::Rc,
};
const T0: i64 = 1796565787120;
const SB: &str = concat!("stale base: not checked; ", me!(), " status never fetches");
fn t(delta: i64) -> Timestamp {
    Timestamp::from_unix_millis((T0 + delta).try_into().unwrap())
}
fn a(n: &[&str]) -> Areas {
    Areas::named(n)
}
fn s(i: &str, p: Phase, n: u32, d: i64) -> JournalRow {
    JournalRow::Start(AttemptStart::new(
        AttemptKey::new(i, p, n),
        &Role {
            agent: "codex".into(),
            model: None,
            effort: None,
        },
        t(d),
        "none",
    ))
}
fn e(i: &str, p: Phase, n: u32, d: i64, r: AttemptResult) -> JournalRow {
    JournalRow::End(AttemptEnd::new(AttemptKey::new(i, p, n), t(d), r))
}
fn hl(i: &str, areas: Areas, d: i64) -> ItemHolder {
    ItemHolder::new(4242, "p1", i, areas, t(d))
}
fn lock(i: &str, areas: Areas, held: bool) -> ItemLockState {
    ItemLockState::new(held, Some(hl(i, areas, 0)))
}
fn rh(dir: &str, pid: u32, i: &str) -> RunHolder {
    RunHolder::new(&format!("{dir}/orq/run.lock"))
        .with_pid(pid)
        .with_item(i)
        .with_since(t(0))
}
fn w(i: &str) -> PathBuf {
    PathBuf::from(format!("/w/p1.orq/item-{i}"))
}
fn g(i: &str) -> String {
    format!("/w/p1/.git/worktrees/item-{i}")
}
fn fail(what: &str, detail: &str) -> ToolError {
    ToolError::Failed {
        what: what.into(),
        detail: detail.into(),
    }
}
type Log = Rc<RefCell<Vec<String>>>;
struct Git {
    log: Log,
    root: Result<PathBuf, ToolError>,
    list: Result<Vec<WorktreeEntry>, ToolError>,
    branches: Result<Vec<String>, ToolError>,
    common: Result<PathBuf, ToolError>,
    dirs: BTreeMap<PathBuf, Result<PathBuf, ToolError>>,
}
impl VcsRead for Git {
    fn root(&self) -> Result<PathBuf, ToolError> {
        self.log.borrow_mut().push("root".into());
        self.root.clone()
    }
    fn current_branch(&self) -> Result<String, ToolError> {
        panic!("never expected: current_branch")
    }
    fn branch_exists(&self, _: &str) -> Result<bool, ToolError> {
        panic!("never expected: branch_exists")
    }
    fn changed_paths(&self) -> Result<Vec<String>, ToolError> {
        panic!("never expected: changed_paths")
    }
    fn changed_since(&self, _: &str) -> Result<Vec<String>, ToolError> {
        panic!("never expected: changed_since")
    }
    fn is_committed(&self, _: &str) -> Result<bool, ToolError> {
        panic!("never expected: is_committed")
    }
}
impl Worktrees for Git {
    fn list(&self) -> Result<Vec<WorktreeEntry>, ToolError> {
        self.log.borrow_mut().push("list".into());
        self.list.clone()
    }
    fn worktree_git_dir(&self, p: &Path) -> Result<PathBuf, ToolError> {
        self.log
            .borrow_mut()
            .push(format!("worktree-git-dir {}", p.display()));
        self.dirs.get(p).cloned().unwrap_or_else(|| {
            Ok(PathBuf::from(format!(
                "{}/.git/worktrees/{}",
                self.root.clone().unwrap().display(),
                p.file_name().unwrap().to_str().unwrap()
            )))
        })
    }
    fn add(&self, _: &Path, _: &str, _: Option<&str>) -> Result<(), ToolError> {
        panic!("never expected: add")
    }
    fn remove(&self, _: &Path) -> Result<(), ToolError> {
        panic!("never expected: remove")
    }
    fn delete_branch(&self, _: &str, _: &Sha) -> Result<(), ToolError> {
        panic!("never expected: delete_branch")
    }
    fn holds(&self, _: &str, _: &str) -> Result<bool, ToolError> {
        panic!("never expected: holds")
    }
}
impl VcsDirs for Git {
    fn git_dir(&self) -> Result<PathBuf, ToolError> {
        self.log.borrow_mut().push("git-dir".into());
        Ok(PathBuf::from(format!(
            "{}/.git",
            self.root.clone().unwrap().display()
        )))
    }
    fn common_dir(&self) -> Result<PathBuf, ToolError> {
        self.log.borrow_mut().push("common-dir".into());
        self.common.clone()
    }
}
impl ItemBranches for Git {
    fn item_branches(&self) -> Result<Vec<String>, ToolError> {
        self.log.borrow_mut().push("item-branches".into());
        self.branches.clone()
    }
}
struct Journal {
    log: Log,
    answer: Result<Option<JournalRead>, ToolError>,
}
impl JournalReader for Journal {
    fn read(&self, p: &Path) -> Result<Option<JournalRead>, ToolError> {
        self.log.borrow_mut().push(format!("read {}", p.display()));
        self.answer.clone()
    }
}
struct Runs {
    log: Log,
    answers: BTreeMap<String, Result<Option<RunHolder>, ToolError>>,
}
impl RunLockProbe for Runs {
    fn probe_run_lock(&self, p: &Path) -> Result<Option<RunHolder>, ToolError> {
        self.log
            .borrow_mut()
            .push(format!("run-lock {}", p.display()));
        self.answers
            .get(p.to_str().unwrap())
            .cloned()
            .unwrap_or(Ok(None))
    }
}
struct Locks {
    log: Log,
    answers: BTreeMap<String, Result<Option<ItemLockState>, ToolError>>,
}
impl ItemLocks for Locks {
    fn take(&self, _: &str, _: &str, _: &Areas, _: Timestamp) -> Result<ItemLockTake, ToolError> {
        panic!("never expected: take")
    }
    fn probe(&self, p: &str, i: &str) -> Result<Option<ItemLockState>, ToolError> {
        self.log.borrow_mut().push(format!("item-lock {p} {i}"));
        self.answers.get(i).cloned().unwrap_or(Ok(None))
    }
}
struct Items {
    log: Log,
    answers: BTreeMap<String, Result<ItemSpec, ItemError>>,
}
impl ItemSource for Items {
    fn load(&self, i: &str) -> Result<ItemSpec, ItemError> {
        self.log.borrow_mut().push(format!("load {i}"));
        self.answers
            .get(i)
            .cloned()
            .unwrap_or(Err(ItemError::NotFound { item: i.into() }))
    }
}
struct Fakes {
    git: Git,
    journal: Journal,
    runs: Runs,
    locks: Locks,
    items: Items,
    log: Log,
    name: String,
}
impl Fakes {
    fn new(name: &str) -> Self {
        let log = Rc::new(RefCell::new(vec![]));
        let p = PathBuf::from(format!("/w/{name}"));
        Self {
            git: Git {
                log: log.clone(),
                root: Ok(p.clone()),
                list: Ok(vec![WorktreeEntry::new(&p).with_branch("main")]),
                branches: Ok(vec![]),
                common: Ok(PathBuf::from(format!("{}/.git", p.display()))),
                dirs: BTreeMap::new(),
            },
            journal: Journal {
                log: log.clone(),
                answer: Ok(Some(JournalRead::new(
                    &format!("/w/{name}/.git/orq/journal.jsonl"),
                    vec![],
                    vec![],
                ))),
            },
            runs: Runs {
                log: log.clone(),
                answers: BTreeMap::new(),
            },
            locks: Locks {
                log: log.clone(),
                answers: BTreeMap::new(),
            },
            items: Items {
                log: log.clone(),
                answers: BTreeMap::new(),
            },
            log,
            name: name.into(),
        }
    }
    fn ports(&self) -> StatusPorts<'_> {
        StatusPorts::new(
            &self.git,
            &self.journal,
            &self.runs,
            &self.locks,
            &self.items,
        )
    }
    fn project(&self) -> QueueProject {
        QueueProject::new(&self.name, 2).with_path(Path::new(&format!("/w/{}", self.name)))
    }
    fn gather(&self, ids: &[&str]) -> ProjectView {
        gather_project(&self.project(), ids, &self.ports())
    }
    fn item(&mut self, i: &str, areas: Areas) {
        self.items.answers.insert(
            i.into(),
            Ok(ItemSpec::new(i, "t", Lane::Mechanical, None).with_areas(areas)),
        );
    }
    fn rows(&mut self, rows: Vec<JournalRow>) {
        self.journal.answer = Ok(Some(JournalRead::new(
            &format!("/w/{}/.git/orq/journal.jsonl", self.name),
            rows,
            vec![],
        )));
    }
    fn list(&mut self, old: &str, ids: &[&str]) {
        let mut v =
            vec![WorktreeEntry::new(Path::new(&format!("/w/{}", self.name))).with_branch(old)];
        v.extend(
            ids.iter()
                .map(|i| WorktreeEntry::new(&w(i)).with_branch(&format!("item/{i}-w"))),
        );
        self.git.list = Ok(v);
    }
    fn branches(&mut self, b: &[&str]) {
        self.git.branches = Ok(b.iter().map(|x| (*x).into()).collect());
    }
    fn count(&self, line: &str) -> usize {
        self.log
            .borrow()
            .iter()
            .filter(|x| x.as_str() == line)
            .count()
    }
}
fn ids(v: &ProjectView) -> Vec<&str> {
    v.items().iter().map(ItemStatus::id).collect()
}
fn it<'a>(v: &'a ProjectView, i: &str) -> &'a ItemStatus {
    v.items().iter().find(|x| x.id() == i).unwrap()
}
fn now(p: &str, i: &str) -> QueueEntry {
    QueueEntry::new(p, i, QueueList::Now)
}
fn spec(entries: &[QueueEntry], projects: &[QueueProject], limit: u32) -> QueueSpec {
    QueueSpec::new(
        Path::new("/q/q.toml"),
        entries,
        projects,
        QueueLimits::new(limit, 2, 1),
        &[],
    )
}
fn view(spec: &QueueSpec, projects: &[ProjectView]) -> StatusView {
    status_view(
        spec,
        projects,
        &[SlotState::free(), SlotState::free()],
        &[SlotState::free()],
    )
}
struct FakeBase {
    log: Log,
    answer: Result<BaseState, ToolError>,
}
impl BaseRead for FakeBase {
    fn base_state(&self, base: &str) -> Result<BaseState, ToolError> {
        self.log.borrow_mut().push(format!("base_state {base}"));
        self.answer.clone()
    }
}
#[test] // 8
fn gather_reads_once_sets_stale_facts_and_preserves_errors_and_unread_projects() {
    let p1 = Fakes::new("p1");
    let p2 = Fakes::new("p2");
    let mut p3 = Fakes::new("p3");
    p3.git.root = Err(fail("git rev-parse", "x"));
    let bases = [
        FakeBase {
            log: p1.log.clone(),
            answer: Ok(BaseState::Behind(2)),
        },
        FakeBase {
            log: p2.log.clone(),
            answer: Err(fail("git rev-parse", "no local branch main")),
        },
        FakeBase {
            log: p3.log.clone(),
            answer: Ok(BaseState::Current),
        },
    ];
    let mut views = vec![];
    let mut without = vec![];
    for ((p, base), id) in [&p1, &p2, &p3]
        .into_iter()
        .zip(&bases)
        .zip(["901", "951", "961"])
    {
        views.push(gather_project(
            &p.project(),
            &[id],
            &p.ports().with_base_read(base),
        ));
        without.push(p.gather(&[id]));
    }
    assert_eq!(
        p1.log
            .borrow()
            .iter()
            .filter(|l| *l == "base_state main")
            .count(),
        1
    );
    assert_eq!(
        p2.log
            .borrow()
            .iter()
            .filter(|l| *l == "base_state main")
            .count(),
        1
    );
    assert_eq!(
        p3.log
            .borrow()
            .iter()
            .filter(|l| *l == "base_state main")
            .count(),
        0
    );
    assert_eq!(views[0].base_state(), Some(BaseState::Behind(2)));
    assert_eq!(views[0].base_error(), None);
    assert_eq!(views[1].base_state(), None);
    assert_eq!(
        views[1].base_error(),
        Some("git rev-parse failed: no local branch main")
    );
    assert_eq!(views[2].base_state(), None);
    assert_eq!(views[2].base_error(), None);
    for view in &without {
        assert_eq!((view.base_state(), view.base_error()), (None, None));
    }
    for i in [0, 1] {
        assert_eq!(
            views[i].facts(),
            without[i].facts().map(ProjectFacts::with_stale_base)
        );
    }
    assert_eq!(views[2].facts(), None);
    assert_eq!(without[2].facts(), None);
    assert_eq!(
        queue_facts_of(&views).bases(),
        &[
            ("p1".into(), Ok(BaseState::Behind(2))),
            (
                "p2".into(),
                Err("git rev-parse failed: no local branch main".into())
            )
        ]
    );
    assert!(queue_facts_of(&without).bases().is_empty());
}
