#![allow(dead_code)]
include!("../../shipmaster-cli/tests/fixtures/me.rs");

include!("fixtures/repair_gaps_support.rs");
struct MergeJournal<'a, 'b> {
    j: &'a JournalFake<'b>,
    result: Result<(), ToolError>,
    merged: RefCell<Vec<ItemRun>>,
}
impl<'a, 'b> MergeJournal<'a, 'b> {
    fn new(j: &'a JournalFake<'b>, result: Result<(), ToolError>) -> Self {
        Self {
            j,
            result,
            merged: RefCell::new(vec![]),
        }
    }
}
impl Journal for MergeJournal<'_, '_> {
    fn open(&self, dir: &Path) -> Result<JournalRead, ToolError> {
        self.j.open(dir)
    }
    fn append(&self, row: &JournalRow) -> Result<(), ToolError> {
        self.j.append(row)
    }
    fn append_merge(&self, run: &ItemRun) -> Result<(), ToolError> {
        self.j
            .f
            .call(&format!("journal:append_merge:{}", run.item().id()));
        self.merged.borrow_mut().push(run.clone());
        self.result.clone()
    }
}
fn merging(
    j: &JournalFake<'_>,
    m: &MergeJournal<'_, '_>,
    resumable: bool,
) -> (Result<ItemRun, Refusal>, Vec<String>) {
    let f = j.f;
    let run = RunPorts::new(f, f, f, f, f, f, f);
    let green = GreenPorts::new(&run, f);
    let pr = PrPorts::new(&green, f, f, f);
    let journal = JournalPorts::new(&pr, j, m, j, j);
    let probe = Probe {
        f,
        result: Ok(None),
    };
    let ports = ResumePorts::new(&journal, &probe);
    let mut p = vec![];
    let mut progress = |s: &str| {
        f.call(s);
        p.push(s.into());
    };
    let result = if resumable {
        run_resumable(
            "/work/project",
            f.spec.id(),
            "main",
            Duration::from_secs(3),
            Duration::from_secs(30),
            &ports,
            &mut progress,
        )
    } else {
        run_journaled(
            "/work/project",
            f.spec.id(),
            "main",
            Duration::from_secs(3),
            Duration::from_secs(30),
            &journal,
            &mut progress,
        )
    };
    (result, p)
}
fn already_merged() -> Fake {
    let mut f = resumed_pr(true);
    f.lookup = queue(vec![Ok(Some(pr(PrState::Merged, H, Some(M))))]);
    f
}
fn prior_rows(j: &mut JournalFake<'_>) {
    set_rows(
        j,
        vec![
            s("901", Phase::Green, 1, &claude(), 1),
            e("901", Phase::Green, 1, 1, AttemptResult::Ok, None),
        ],
    );
}
#[test]
fn merge_is_journaled_once_after_done_before_release() {
    let mut observed = vec![];
    for resumed in [false, true] {
        let f = if resumed {
            already_merged()
        } else {
            mechanical()
        };
        let old = if resumed {
            already_merged()
        } else {
            mechanical()
        };
        let mut j = JournalFake::new(&f);
        let mut plain = JournalFake::new(&old);
        if resumed {
            prior_rows(&mut j);
            prior_rows(&mut plain);
        }
        let m = MergeJournal::new(&j, Ok(()));
        let (result, p) = merging(&j, &m, true);
        let (expected, pp) = resume(&plain, Ok(None));
        let result = result.unwrap();
        assert_eq!(Some(&result), expected.as_ref().ok());
        assert_eq!(p, pp);
        assert_eq!(p.last().unwrap(), concat!(me!(), ": done: item 901"));
        assert_eq!(*j.rows.borrow(), *plain.rows.borrow());
        let calls = f.calls();
        let done = calls
            .iter()
            .position(|s| s == concat!(me!(), ": done: item 901"))
            .unwrap();
        observed.push((
            m.merged.borrow().clone(),
            result,
            calls[done + 1..].to_vec(),
        ));
    }
    for (merged, result, tail) in observed {
        assert_eq!(merged, vec![result]);
        assert_eq!(tail, ["journal:append_merge:901", "journal:release"]);
    }
}
#[test]
fn failed_merge_append_prints_one_notice_and_stays_ok() {
    let old = mechanical();
    let plain = JournalFake::new(&old);
    let (expected, mut pp) = resume(&plain, Ok(None));
    let f = mechanical();
    let j = JournalFake::new(&f);
    let m = MergeJournal::new(
        &j,
        Err(fail(
            "journal append",
            "cannot write X: No space left on device (os error 28)",
        )),
    );
    let (result, p) = merging(&j, &m, true);
    assert!(result.is_ok());
    assert_eq!(result, expected);
    pp.push(concat!(me!(), ": journal: the merge of item 901 is not recorded: journal append failed: cannot write X: No space left on device (os error 28)").into());
    assert_eq!(p, pp);
    assert_eq!(f.count("journal:append_merge:901"), 1);
    j.released();
}
#[test]
fn refused_run_and_run_journaled_journal_no_merge() {
    let mut f = Fake::new();
    f.green_end(Err(refused()));
    let j = JournalFake::new(&f);
    let m = MergeJournal::new(&j, Ok(()));
    let (result, _) = merging(&j, &m, true);
    assert!(result.is_err());
    assert!(m.merged.borrow().is_empty());
    assert_eq!(f.count("journal:append_merge:901"), 0);
    let f = mechanical();
    let j = JournalFake::new(&f);
    let m = MergeJournal::new(&j, Ok(()));
    let (result, _) = merging(&j, &m, false);
    assert!(result.is_ok());
    assert!(m.merged.borrow().is_empty());
    assert_eq!(f.count("journal:append_merge:901"), 0);
}
