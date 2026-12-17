include!("repair_gaps_support.rs");
use PendingChoice::{TestRight, TestWrong};
use std::cell::Cell;
use std::collections::BTreeMap;
const KEPT2: &str = "/work/project/.git/orq/items/002/wrong-test/green-2.json";
fn kept_path(k: u32) -> PathBuf {
    PathBuf::from(format!("{COMMON}/orq/items/002/wrong-test/green-{k}.json"))
}
fn initial(second: bool) -> Vec<JournalRow> {
    let mut rows = prior(None);
    rows.pop();
    if second {
        rows.push(r2(None));
        rows.push(JournalRow::End(
            AttemptEnd::new(
                AttemptKey::new("002", Phase::Red, 2),
                t(7),
                AttemptResult::Ok,
            )
            .with_session(&session())
            .with_lock(LOCK)
            .with_red_commit(sha(F1)),
        ));
        rows.push(JournalRow::Start(
            AttemptStart::new(
                AttemptKey::new("002", Phase::Green, 2),
                &claude(),
                t(8),
                "none",
            )
            .with_lock(LOCK)
            .with_red_commit(sha(F1)),
        ));
        rows.push(JournalRow::End(
            AttemptEnd::new(
                AttemptKey::new("002", Phase::Green, 2),
                t(9),
                AttemptResult::WrongTest,
            )
            .with_session(&session())
            .with_wrong_test("t::b", KEPT2),
        ));
    }
    rows
}
fn verdict(rows: &[JournalRow], choice: PendingChoice, note: bool) -> PendingAnswer {
    let last = rows.last().unwrap();
    let p = pending_repair(rows, "002").unwrap();
    PendingAnswer::new(
        &format!(
            "p1/002/{}/{}-{}",
            match last {
                JournalRow::End(e) => e.result().name(),
                _ => "wrong_test",
            },
            last.key().phase().name(),
            last.key().attempt()
        ),
        Some(match last {
            JournalRow::Start(s) => s.at(),
            JournalRow::End(e) => e.at(),
            _ => unreachable!(),
        }),
        choice,
        t(20.max(
            match last {
                JournalRow::Start(s) => s.at(),
                JournalRow::End(e) => e.at(),
                _ => unreachable!(),
            }
            .unix_millis()
                - t(0).unix_millis()
                + 1,
        )),
    )
    .with_judged(Some(&judged_report(
        p.green_attempt(),
        p.red_commit().unwrap(),
        &rep(),
    )))
    .with_optional_note(note)
}
trait OptionalNote {
    fn with_optional_note(self, note: bool) -> Self;
}
impl OptionalNote for PendingAnswer {
    fn with_optional_note(self, note: bool) -> Self {
        if note {
            self.with_note(PendingNote::new("The item says four. é").unwrap())
        } else {
            self
        }
    }
}
struct World {
    f: Fake,
    head: RefCell<String>,
    dirty: RefCell<Vec<String>>,
    open: Cell<bool>,
    tree_lock: &'static str,
    exists: Cell<bool>,
    branch: RefCell<String>,
    rows: RefCell<Vec<JournalRow>>,
    appended: RefCell<Vec<JournalRow>>,
    answers: RefCell<Vec<PendingAnswer>>,
    clock: Cell<u64>,
    saved: RefCell<Vec<(Sha, String)>>,
    kept: RefCell<BTreeMap<PathBuf, WrongTestReport>>,
    report: RefCell<Option<WrongTestReport>>,
    requests: RefCell<Vec<SessionRequest>>,
    snapshots: RefCell<Vec<(String, Vec<String>)>>,
    green_report: Option<WrongTestReport>,
    green_commit: bool,
    red_changes: bool,
    push_error: bool,
    restore_error: bool,
    unstage_error: bool,
    redo_error: bool,
    stray_report: bool,
    live: bool,
}
impl World {
    fn new(second: bool, dirty: bool) -> Self {
        Self {
            f: behavior(0),
            head: RefCell::new(if second { F1 } else { R }.into()),
            dirty: RefCell::new(if dirty { paths(&[GREEN_PATH]) } else { vec![] }),
            open: Cell::new(true),
            tree_lock: LOCK,
            exists: Cell::new(true),
            branch: RefCell::new(B.into()),
            rows: RefCell::new(initial(second)),
            appended: RefCell::new(vec![]),
            answers: RefCell::new(vec![]),
            clock: Cell::new(100),
            saved: RefCell::new(vec![]),
            kept: RefCell::new(
                (1..=if second { 2 } else { 1 })
                    .map(|k| (kept_path(k), rep()))
                    .collect(),
            ),
            report: RefCell::new(None),
            requests: RefCell::new(vec![]),
            snapshots: RefCell::new(vec![]),
            green_report: None,
            green_commit: true,
            red_changes: true,
            push_error: false,
            restore_error: false,
            unstage_error: false,
            redo_error: false,
            stray_report: false,
            live: false,
        }
    }
    fn answer(&self, choice: PendingChoice, note: bool) {
        *self.answers.borrow_mut() = vec![verdict(&self.rows.borrow(), choice, note)];
    }
    fn reporting(&self) -> u32 {
        pending_repair(&self.rows.borrow(), "002")
            .unwrap()
            .green_attempt()
    }
    fn path(&self) -> &str {
        if self.reporting() == 1 { KEPT } else { KEPT2 }
    }
    fn subject(&self) -> String {
        format!(
            "On {B}: shipmaster: item 002 green {} set aside for a wrong-test repair",
            self.reporting()
        )
    }
    fn message(&self) -> String {
        self.subject()
            .strip_prefix(&format!("On {B}: "))
            .unwrap()
            .into()
    }
    fn entry(&self) -> (Sha, String) {
        (sha(S), self.subject())
    }
    fn stopped_red(&self, stash: Option<Sha>, result: AttemptResult) {
        let n = if self.reporting() == 1 { 2 } else { 3 };
        self.rows.borrow_mut().extend([
            JournalRow::Start(
                AttemptStart::new(
                    AttemptKey::new("002", Phase::Red, n),
                    &codex(),
                    t(10),
                    "none",
                )
                .with_lock(LOCK)
                .with_repair(stash),
            ),
            JournalRow::End(
                AttemptEnd::new(AttemptKey::new("002", Phase::Red, n), t(11), result)
                    .with_session(&SessionEnd::new(Some(3), false)),
            ),
        ]);
    }
    fn calls(&self) -> Vec<String> {
        self.f.calls()
    }
    fn run(&self, pack: bool) -> (Result<ItemRun, Refusal>, Vec<String>) {
        let run = RunPorts::new(self, &self.f, &self.f, &self.f, self, self, self);
        let green = GreenPorts::new(&run, self);
        let pr = PrPorts::new(&green, &self.f, &self.f, &self.f);
        let journal = JournalPorts::new(&pr, self, self, self, self);
        let resume = ResumePorts::new(&journal, self);
        let x = FixFake::new(&self.f);
        let ship = ShipcraftFixFake(&x);
        let notes = NotesFake(&x);
        let range = RangeFake(&x);
        let mut ports = FixPorts::new(&resume, &ship, &notes, &range)
            .with_repairs(self, self, self, self)
            .with_answers(self, "p1");
        if pack {
            ports = ports.with_packs(&Packs, &Packs);
        }
        let mut lines = vec![];
        let result = run_with_fixes(
            "/work/project",
            "002",
            "main",
            Duration::from_secs(3),
            Duration::from_secs(30),
            &ports,
            &mut |s| {
                self.f.call(s);
                lines.push(s.into());
            },
        );
        (result, lines)
    }
    fn finish_run(&self) {
        let rows = std::mem::take(&mut *self.appended.borrow_mut());
        self.rows.borrow_mut().extend(rows);
        self.f.calls.borrow_mut().clear();
        self.requests.borrow_mut().clear();
        self.snapshots.borrow_mut().clear();
    }
}
impl ShipcraftRead for World {
    fn roles(&self) -> Result<Option<Roles>, ToolError> {
        self.f.roles()
    }
    fn status(&self) -> Result<ProjectStatus, ToolError> {
        self.f.call("status");
        let locks = [self.tree_lock];
        Ok(ProjectStatus::new(
            &self.branch.borrow(),
            if self.open.get() { &locks } else { &[] },
        ))
    }
}
impl VcsRead for World {
    fn root(&self) -> Result<PathBuf, ToolError> {
        Ok("/work/project".into())
    }
    fn current_branch(&self) -> Result<String, ToolError> {
        Ok(self.branch.borrow().clone())
    }
    fn branch_exists(&self, _: &str) -> Result<bool, ToolError> {
        Ok(self.exists.get())
    }
    fn changed_paths(&self) -> Result<Vec<String>, ToolError> {
        Ok(self.dirty.borrow().clone())
    }
    fn changed_since(&self, _: &str) -> Result<Vec<String>, ToolError> {
        Ok(paths(&[LOCK, TEST]))
    }
    fn is_committed(&self, p: &str) -> Result<bool, ToolError> {
        Ok(p == LOCK || p == TEST || Some(p) == self.f.spec.path())
    }
}
impl VcsWrite for World {
    fn create_branch(&self, b: &str) -> Result<(), ToolError> {
        self.f.call("create_branch");
        *self.branch.borrow_mut() = b.into();
        self.exists.set(true);
        Ok(())
    }
    fn stage_all(&self) -> Result<(), ToolError> {
        self.f.call("stage_all");
        Ok(())
    }
    fn commit(&self, m: &str) -> Result<(), ToolError> {
        self.f.call(&format!("commit:{m}"));
        let next = if m.starts_with("test:") {
            match self.head.borrow().as_str() {
                R => F1,
                F1 => F2,
                _ => N,
            }
        } else {
            self.open.set(false);
            H
        }
        .to_owned();
        *self.head.borrow_mut() = next;
        self.dirty.borrow_mut().clear();
        Ok(())
    }
}
impl VcsHistory for World {
    fn head(&self) -> Result<String, ToolError> {
        Ok(self.head.borrow().clone())
    }
    fn contains(&self, _: &str) -> Result<bool, ToolError> {
        Ok(true)
    }
    fn changed_by_head(&self) -> Result<Vec<String>, ToolError> {
        Ok(paths(&[LOCK, TEST]))
    }
}
impl AgentRunner for World {
    fn run(&self, r: &SessionRequest) -> Result<SessionEnd, ToolError> {
        self.f.call(if r.phase() == Phase::Red {
            "agent:red"
        } else {
            "agent:green"
        });
        self.requests.borrow_mut().push(r.clone());
        self.snapshots
            .borrow_mut()
            .push((self.head.borrow().clone(), self.dirty.borrow().clone()));
        if r.phase() == Phase::Red {
            if self.red_changes {
                *self.dirty.borrow_mut() = paths(&[TEST]);
            }
        } else if let Some(report) = &self.green_report {
            *self.report.borrow_mut() = Some(report.clone());
            *self.dirty.borrow_mut() = paths(&[GREEN_PATH, WRONG_TEST_FILE]);
            if self.green_commit {
                *self.head.borrow_mut() = H.into();
            }
        } else if self.green_commit {
            *self.head.borrow_mut() = H.into();
            self.open.set(false);
            self.dirty.borrow_mut().clear();
        }
        Ok(SessionEnd::new(Some(0), false).with_final_message("GREEN_PRIVATE_FINAL_146"))
    }
}
impl VcsDirs for World {
    fn git_dir(&self) -> Result<PathBuf, ToolError> {
        Ok(GIT_DIR.into())
    }
    fn common_dir(&self) -> Result<PathBuf, ToolError> {
        Ok(COMMON.into())
    }
}
impl WallClock for World {
    fn now(&self) -> Timestamp {
        self.clock.set(self.clock.get() + 1);
        t(self.clock.get())
    }
}
impl RunLock for World {
    fn acquire(&self, _: &Path, _: &str, _: Timestamp) -> Result<Option<RunHolder>, ToolError> {
        Ok(None)
    }
    fn release(&self) {
        self.f.call("release");
    }
}
impl Journal for World {
    fn open(&self, _: &Path) -> Result<JournalRead, ToolError> {
        Ok(JournalRead::new(
            JOURNAL,
            self.rows.borrow().clone(),
            vec![],
        ))
    }
    fn append(&self, r: &JournalRow) -> Result<(), ToolError> {
        self.f.call(&format!(
            "row:{}:{}",
            if matches!(r, JournalRow::Start(_)) {
                "start"
            } else {
                "end"
            },
            r.key().phase().name()
        ));
        self.appended.borrow_mut().push(r.clone());
        Ok(())
    }
}
impl SessionProbe for World {
    fn running(&self, _: &Path) -> Result<Option<LiveSession>, ToolError> {
        if self.live {
            Ok(Some(LiveSession::new(4242, F)))
        } else {
            Ok(None)
        }
    }
}
impl PendingAnswerStore for World {
    fn answers(&self) -> Result<Vec<PendingAnswer>, ToolError> {
        Ok(self.answers.borrow().clone())
    }
    fn append(&self, _: &PendingAnswer) -> Result<(), ToolError> {
        panic!("run never writes an answer")
    }
}
impl WrongTestFiles for World {
    fn read(&self, _: &Path) -> Result<Option<WrongTestReport>, ToolError> {
        self.f.call("report:top");
        if self.stray_report {
            Ok(Some(rep()))
        } else {
            Ok(self.report.borrow().clone())
        }
    }
    fn read_kept(&self, p: &Path) -> Result<Option<WrongTestReport>, ToolError> {
        self.f.call(&format!("report:read-kept:{}", p.display()));
        Ok(self.kept.borrow().get(p).cloned())
    }
}
impl WrongTestStore for World {
    fn kept_report(&self, _: &Path, _: &str, k: u32) -> Result<Option<PathBuf>, ToolError> {
        self.f.call("report:kept");
        let path = kept_path(k);
        Ok(self.kept.borrow().contains_key(&path).then_some(path))
    }
    fn keep_report(&self, _: &Path, _: &Path, _: &str, k: u32) -> Result<PathBuf, ToolError> {
        self.f.call("report:keep");
        let path = kept_path(k);
        if let Some(report) = self.report.borrow_mut().take() {
            self.kept.borrow_mut().insert(path.clone(), report);
        }
        self.dirty.borrow_mut().retain(|p| p != WRONG_TEST_FILE);
        Ok(path)
    }
}
impl VcsStash for World {
    fn stash_entries(&self) -> Result<Vec<(Sha, String)>, ToolError> {
        self.f.call("stash:list");
        Ok(self.saved.borrow().clone())
    }
    fn stash_push(&self, m: &str) -> Result<(), ToolError> {
        self.f.call("stash:push");
        assert_eq!(m, self.message());
        if self.push_error {
            return Err(fail("git stash push", "push failed"));
        }
        self.saved.borrow_mut().insert(0, self.entry());
        self.dirty.borrow_mut().clear();
        Ok(())
    }
    fn stash_restore(&self, s: &Sha) -> Result<(), ToolError> {
        self.f.call("stash:restore");
        assert_eq!(*s, sha(S));
        if self.restore_error {
            return Err(fail("git stash apply", "conflict"));
        }
        self.saved.borrow_mut().retain(|(id, _)| id != s);
        *self.dirty.borrow_mut() = paths(&[GREEN_PATH]);
        Ok(())
    }
    fn unstage_report(&self) -> Result<(), ToolError> {
        self.f.call("unstage_report");
        if self.unstage_error {
            Err(fail("git reset", "reset failed"))
        } else {
            Ok(())
        }
    }
}
impl ShipcraftRedo for World {
    fn redo(&self) -> Result<Option<String>, ToolError> {
        self.f.call("redo");
        if self.redo_error {
            Err(ToolError::Refused(redo_refusal()))
        } else {
            Ok(Some(LOCK.into()))
        }
    }
}
fn decision(k: u32, test: &str) -> String {
    format!(
        "----- a decision from the person who runs shipmaster -----\nThe person read the report of green attempt {k} and decided that this locked test is right:\n> {test}\nMake it pass as it is, from the item file. The working tree may hold that session's work: check it before you build on it. Do not report this test again for the same reason.\n----- end of the decision -----\n"
    )
}
fn starts(w: &World) -> Vec<AttemptStart> {
    w.appended
        .borrow()
        .iter()
        .filter_map(|r| {
            if let JournalRow::Start(s) = r {
                Some(s.clone())
            } else {
                None
            }
        })
        .collect()
}
fn assert_no_action(w: &World) {
    assert!(w.requests.borrow().is_empty());
    assert!(
        w.appended
            .borrow()
            .iter()
            .all(|r| matches!(r,JournalRow::End(e) if e.result()==AttemptResult::Interrupted))
    );
    assert!(
        !w.calls()
            .iter()
            .any(|c| c == "stash:push" || c == "stash:restore")
    );
}
fn order(w: &World, need: &[&str]) {
    let calls = w.calls();
    let mut from = 0;
    for n in need {
        from += calls[from..]
            .iter()
            .position(|s| s == n)
            .unwrap_or_else(|| panic!("missing {n} after {from}: {calls:?}"))
            + 1;
    }
}
