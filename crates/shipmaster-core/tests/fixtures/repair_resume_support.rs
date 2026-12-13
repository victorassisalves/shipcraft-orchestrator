include!("repair_gaps_support.rs");
struct KeptFake<'a> {
    r: &'a RepairFake<'a>,
    kept_reads: RefCell<VecDeque<Result<Option<WrongTestReport>, ToolError>>>,
}
impl<'a> KeptFake<'a> {
    fn new(r: &'a RepairFake<'a>) -> Self {
        *r.kepts.borrow_mut() = vec![Ok(Some(KEPT.into()))].into();
        Self {
            r,
            kept_reads: queue(vec![Ok(Some(rep()))]),
        }
    }
}
impl WrongTestFiles for KeptFake<'_> {
    fn read(&self, root: &Path) -> Result<Option<WrongTestReport>, ToolError> {
        self.r.read(root)
    }
    fn read_kept(&self, path: &Path) -> Result<Option<WrongTestReport>, ToolError> {
        self.r
            .f
            .call(&format!("report:read-kept:{}", path.display()));
        self.kept_reads.borrow_mut().pop_front().unwrap_or(Ok(None))
    }
}
impl WrongTestStore for KeptFake<'_> {
    fn keep_report(
        &self,
        root: &Path,
        common: &Path,
        item: &str,
        attempt: u32,
    ) -> Result<PathBuf, ToolError> {
        self.r.keep_report(root, common, item, attempt)
    }
    fn kept_report(
        &self,
        common: &Path,
        item: &str,
        attempt: u32,
    ) -> Result<Option<PathBuf>, ToolError> {
        self.r.kept_report(common, item, attempt)
    }
}
impl VcsStash for KeptFake<'_> {
    fn stash_entries(&self) -> Result<Vec<(Sha, String)>, ToolError> {
        self.r.stash_entries()
    }
    fn stash_push(&self, message: &str) -> Result<(), ToolError> {
        self.r.stash_push(message)
    }
    fn stash_restore(&self, stash: &Sha) -> Result<(), ToolError> {
        self.r.stash_restore(stash)
    }
}
impl ShipcraftRedo for KeptFake<'_> {
    fn redo(&self) -> Result<Option<String>, ToolError> {
        self.r.redo()
    }
}
fn repairing_kept(
    j: &JournalFake<'_>,
    x: &FixFake<'_>,
    k: &KeptFake<'_>,
    packs: bool,
) -> (Result<ItemRun, Refusal>, Vec<String>) {
    let f = j.f;
    let run = RunPorts::new(f, f, f, f, f, f, f);
    let green = GreenPorts::new(&run, f);
    let pr = PrPorts::new(&green, f, f, f);
    let journal = JournalPorts::new(&pr, j, j, j, j);
    let probe = Probe {
        f,
        result: Ok(None),
    };
    let resume = ResumePorts::new(&journal, &probe);
    let shipcraft = ShipcraftFixFake(x);
    let notes = NotesFake(x);
    let range = RangeFake(x);
    let mut ports = FixPorts::new(&resume, &shipcraft, &notes, &range).with_repairs(k, k, k, k);
    if packs {
        ports = ports.with_packs(&Packs, &Packs);
    }
    let mut p = vec![];
    let result = run_with_fixes(
        "/work/project",
        f.spec.id(),
        "main",
        Duration::from_secs(3),
        Duration::from_secs(30),
        &ports,
        &mut |s| {
            f.call(s);
            p.push(s.into());
        },
    );
    (result, p)
}

fn resumed() -> Fake {
    let mut f = resumed_green();
    f.branches = queue(paths(&[B, B, B]));
    f.heads = queue([R, R, F1, F1, H, H].map(|s| Ok(s.into())).to_vec());
    f.dirty = queue(vec![vec![], vec![], paths(&[TEST]), vec![], vec![]]);
    f.status = queue(
        vec![Ok(ProjectStatus::new(B, &[LOCK])); 3]
            .into_iter()
            .chain([Ok(ProjectStatus::new(B, &[]))])
            .collect(),
    );
    f.sessions = queue(vec![Ok(SessionEnd::new(Some(0), false)); 2]);
    f
}
fn restart(stash: Option<Sha>) -> Vec<JournalRow> {
    let mut rows = prior(stash);
    rows.push(e("002", Phase::Red, 2, 7, AttemptResult::Interrupted, None));
    rows
}
fn relevant(f: &Fake) -> Vec<String> {
    f.calls()
        .into_iter()
        .filter(|s| {
            s == "run"
                || s == "brief:Red"
                || s == "redo"
                || s == "stage_all"
                || ["report:", "stash:", "commit:"]
                    .iter()
                    .any(|p| s.starts_with(p))
        })
        .collect()
}
fn r1(why: &str, next: &str) -> Refusal {
    Refusal::new(
        me!(),
        &format!("item 002 stopped in a wrong-test repair on {B}"),
        why,
        next,
    )
}
fn noredo() -> String {
    format!(
        "green attempt 1 reported t::b as a wrong test, and no redo commit followed {R}; {me} does not resume a repair before its redo commit"
    , me = me!())
}
fn closed() -> Refusal {
    r1(
        &format!(
            "green attempt 1 reported t::b as a wrong test, and lock {LOCK} closed after it; {me} opens no PR for a GREEN that reported a wrong test"
        , me = me!()),
        &format!(
            "read the report in {KEPT}; if a redo commit of {LOCK} on {B} came before the GREEN that closed it, the repair is done: open the PR by hand with shipcraft pr; otherwise, as AGENTS.md says after a GREEN commit, repair the test by hand on {B}, or open the new RED on a new branch; {me} never rewrites {B}"
        , me = me!()),
    )
}
fn r2next() -> String {
    format!(
        "read /work/project/orq-wrong-test.json; as AGENTS.md says after a GREEN commit, repair the test by hand on {B}, or open the new RED on a new branch; {me} never rewrites {B}; never set the file aside with git stash: {me} would no longer see it and would open the PR; if the locked tests are right after all and no commit holds the file, move it out of the checkout and run {me} run again"
    , me = me!())
}
fn rule_b(first: &str) -> Refusal {
    Refusal::new(
        me!(),
        &format!("the working tree on {B} has changes"),
        &format!(
            "{me} resumes an item only from committed facts, and these changes may be an interrupted session's work (1 changed path(s), the first {first}); {me} never sets work aside or deletes it"
        , me = me!()),
        &format!(
            "look at git status on {B}; set the changes aside with git stash push --include-untracked (git stash list keeps them), then run {me} run again"
        , me = me!()),
    )
}
fn restore_next_recorded() -> String {
    format!(
        "the repair commit {F1} is on {B}; what the apply restored, if anything, is in the working tree, and git keeps \"{SUB}\" in git stash list after a failed apply; resolve it (git status), drop that entry once its changes are in the tree (git stash drop stash@{{<n>}} with the n git stash list shows for it), finish the GREEN by hand (its commit closes the lock), then run {me} run again, which opens the PR once that entry is gone from git stash list, or open the PR by hand with shipcraft pr"
    , me = me!())
}
