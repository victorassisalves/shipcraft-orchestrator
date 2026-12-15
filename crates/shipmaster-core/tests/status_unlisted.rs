//! Item 135: journal discovery and unlisted status.
#![allow(dead_code)]
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use AttemptResult::{Interrupted, Ok as EndOk};
use Phase::{Green, Red};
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

fn merge(id: &str) -> MergeRow {
    let sha = Sha::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap();
    MergeRow::new(id, t(0), 7, sha, sha, &format!("item/{id}-w"), None)
}
fn closed(id: &str) -> ClosedRow {
    ClosedRow::new(id, t(0), ClosedSource::Pr, "7").unwrap()
}
#[test]
fn the_journals_items_are_gathered() {
    let mut f = Fakes::new("p1");
    let forty = "1".repeat(40);
    let forty_one = "1".repeat(41);
    let mut rows = vec![
        s("901", Red, 1, 0),
        e("901", Red, 1, 1, EndOk),
        s("draftonly", Phase::Draft, 1, 0),
        e("draftonly", Phase::Draft, 1, 1, EndOk),
    ];
    for id in ["a-b", "A1", "", &forty_one] {
        rows.push(s(id, Red, 1, 0));
    }
    rows.push(e(&forty, Red, 1, 1, Interrupted));
    f.journal.answer = Ok(Some(
        JournalRead::new("/j", rows, vec![])
            .with_merges(vec![
                (0, merge("902")),
                (2, merge("901")),
                (0, merge("a-b")),
            ])
            .with_closures(vec![
                (0, closed("903")),
                (0, closed("A1")),
                (0, closed("902")),
            ]),
    ));
    assert_eq!(
        ids(&f.gather(&["901"])),
        [forty.as_str(), "901", "902", "903"]
    );
    for id in [&forty, "901", "902", "903"] {
        assert_eq!(f.count(&format!("load {id}")), 1);
    }
}
#[test]
fn unlisted_entries_follow_the_files_entries() {
    let mut z = Fakes::new("z");
    let mut a = Fakes::new("a");
    for f in [&mut z, &mut a] {
        f.rows(vec![
            s("903", Red, 1, 0),
            s("901", Red, 1, 0),
            s("902", Red, 1, 0),
        ]);
        for id in ["901", "902", "903"] {
            f.item(id, Areas::named(&[id]));
        }
    }
    a.git
        .list
        .as_mut()
        .unwrap()
        .push(WorktreeEntry::new(Path::new("/w/a.orq/item-950")).with_branch("item/950-w"));
    a.locks
        .answers
        .insert("951".into(), Ok(Some(lock("951", Areas::whole(), true))));
    let projects = [z.project(), a.project()];
    let entries = [
        QueueEntry::new("a", "902", QueueList::Later),
        now("z", "902"),
    ];
    let q = spec(&entries, &projects, 8);
    let av = gather_project(&a.project(), &["902", "951"], &a.ports());
    assert!(ids(&av).contains(&"950"));
    assert!(ids(&av).contains(&"951"));
    let v = view(&q, &[av, z.gather(&["902"])]);
    let got: Vec<_> = v
        .entries()
        .iter()
        .map(|e| (e.entry().project(), e.entry().item(), e.list(), e.listed()))
        .collect();
    assert_eq!(
        got,
        [
            ("a", "902", "later", true),
            ("z", "902", "now", true),
            ("z", "901", "unlisted", false),
            ("z", "903", "unlisted", false),
            ("a", "901", "unlisted", false),
            ("a", "903", "unlisted", false)
        ]
    );
    for e in &v.entries()[2..] {
        assert_eq!(e.word(), "waits");
        assert_eq!(e.reason(), Some("not_listed"));
    }
}
struct MergeEvidence;
impl PendingEvidence for MergeEvidence {
    fn common_dir(&self, _: &Path) -> Result<PathBuf, ToolError> {
        Ok("/w/p1/.git".into())
    }
    fn item_file(&self, _: &Path, _: &str) -> Option<PathBuf> {
        None
    }
    fn modified(&self, _: &Path) -> Option<Timestamp> {
        Some(t(1000))
    }
    fn head_text(&self, _: &Path, _: u64) -> Result<Option<String>, ToolError> {
        Ok(None)
    }
    fn tail_text(&self, _: &Path, _: u64) -> Result<Option<String>, ToolError> {
        Ok(Some(concat!(me!(), ": pr #7 https://github.com/o/r/pull/7 at aaaaaaa\n", me!(), ": waiting for your merge of PR #7 (shipcraft merge 7, or the button on https://github.com/o/r/pull/7); ", me!(), " never merges\n").into()))
    }

    fn is_file(&self, p: &Path) -> bool {
        p.to_string_lossy().ends_with("logs/p1-902.log")
    }
}
#[test]
fn pending_lists_no_unlisted_entry() {
    let mut f = Fakes::new("p1");
    f.rows(vec![
        s("901", Green, 1, 0),
        e("901", Green, 1, 1, EndOk),
        s("902", Green, 1, 0),
        e("902", Green, 1, 1, EndOk),
    ]);
    for id in ["901", "902"] {
        f.item(id, a(&[id]));
    }
    f.locks
        .answers
        .insert("902".into(), Ok(Some(lock("902", a(&["902"]), true))));
    let listed = spec(&[now("p1", "901"), now("p1", "902")], &[f.project()], 4);
    let listed_view = view(&listed, &[f.gather(&["901", "902"])]);
    let pending = pending_view(&listed, &listed_view, &MergeEvidence, Path::new(me!()));
    assert_eq!(
        pending.entries().iter().map(|e| e.id()).collect::<Vec<_>>(),
        ["p1/901/ok_end/green-1", "p1/902/merge_wait"]
    );
    let q = spec(&[], &[f.project()], 4);
    let v = view(&q, &[f.gather(&[])]);
    assert!(
        pending_view(&q, &v, &MergeEvidence, Path::new(me!()))
            .entries()
            .is_empty()
    );
    assert!(pending_waits(&q, &v).is_empty());
}
