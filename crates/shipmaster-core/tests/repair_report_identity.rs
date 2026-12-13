#![allow(dead_code)]
include!("../../shipmaster-cli/tests/fixtures/me.rs");

include!("fixtures/repair_resume_support.rs");

fn w2rows(open: bool) -> Vec<JournalRow> {
    let mut rows = vec![
        s("002", Phase::Red, 1, &codex(), 2),
        red_end(&session(), true),
        green_start(),
    ];
    if !open {
        rows.push(e(
            "002",
            Phase::Green,
            1,
            5,
            AttemptResult::Refused,
            Some(&session()),
        ));
    }
    rows
}
fn report_refusal(readable: bool) -> Refusal {
    Refusal::new(
        me!(),
        &format!(
            "item 002 has orq-wrong-test.json at the top of /work/project, and its lock closed on {B}"
        ),
        if readable {
            concat!(
                "the file reports t::b as a wrong test; ",
                me!(),
                " opens no PR for a GREEN that reported a wrong test"
            )
        } else {
            concat!(
                "orq-wrong-test.json is not a regular file; ",
                me!(),
                " opens no PR for a GREEN that left a report"
            )
        },
        &r2next(),
    )
}
fn unreadable() -> Result<Option<WrongTestReport>, ToolError> {
    Err(fail(
        WRONG_TEST_FILE,
        "orq-wrong-test.json is not a regular file",
    ))
}

const FB05: &str = "orq-wrong-te\u{fb05}.json";
const FB06: &str = "orq-wrong-te\u{fb06}.json";
const DENIED: &str =
    "orq-wrong-test.json cannot be compared with x.json: Permission denied (os error 13)";
struct IdFake<'a> {
    r: &'a RepairFake<'a>,
    same: Vec<String>,
    denied: Vec<String>,
}
impl WrongTestFiles for IdFake<'_> {
    fn read(&self, root: &Path) -> Result<Option<WrongTestReport>, ToolError> {
        self.r.read(root)
    }
    fn is_report_file(&self, root: &Path, path: &str) -> Result<bool, ToolError> {
        self.r
            .f
            .call(&format!("report:same:{}:{path}", root.display()));
        if self.denied.iter().any(|p| p == path) {
            Err(fail(WRONG_TEST_FILE, DENIED))
        } else {
            Ok(self.same.iter().any(|p| p == path))
        }
    }
}
impl VcsStash for IdFake<'_> {
    fn stash_entries(&self) -> Result<Vec<(Sha, String)>, ToolError> {
        self.r.stash_entries()
    }
    fn stash_push(&self, message: &str) -> Result<(), ToolError> {
        self.r.stash_push(message)
    }
    fn stash_restore(&self, stash: &Sha) -> Result<(), ToolError> {
        self.r.stash_restore(stash)
    }
    fn stash_push_unstaging(&self, message: &str, paths: &[String]) -> Result<(), ToolError> {
        for p in paths {
            self.r.f.call(&format!("stash:unstage:{p}"));
        }
        self.r.stash_push(message)
    }
}
fn run_id(
    j: &JournalFake<'_>,
    x: &FixFake<'_>,
    k: &IdFake<'_>,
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
    let ports = FixPorts::new(&resume, &shipcraft, &notes, &range).with_repairs(k, k.r, k, k.r);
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
fn step_zero(
    path: &str,
    committed: bool,
    same: &[&str],
    denied: &[&str],
    read: Result<Option<WrongTestReport>, ToolError>,
    expected: Refusal,
    reads: usize,
) {
    let mut f = resumed_pr(false);
    f.dirty = queue(vec![if committed { vec![] } else { paths(&[path]) }]);
    if committed {
        f.committed = queue(vec![paths(&[LOCK, TEST, path])]);
        f.head_paths = paths(&[GREEN_PATH]);
    }
    let mut j = JournalFake::new(&f);
    set_rows(&mut j, w2rows(false));
    let x = FixFake::new(&f);
    let r = RepairFake::empty(&f);
    *r.reads.borrow_mut() = vec![read].into();
    let k = IdFake {
        r: &r,
        same: paths(same),
        denied: paths(denied),
    };
    let (result, _) = run_id(&j, &x, &k);
    assert_eq!(result.unwrap_err(), expected, "{path}");
    assert_eq!(f.count("report:read:/work/project"), reads);
    if !same.is_empty() {
        assert!(f.count(&format!("report:same:/work/project:{path}")) >= 1);
    }
    for name in ["pr", "run"] {
        assert_eq!(f.count(name), 0);
    }
    assert!(!f.calls().iter().any(|s| s.starts_with("stash:")));
    assert!(j.rows.borrow().is_empty());
}
#[test] // criterion 1
fn identity_matches_are_read_before_resume_rules() {
    for path in [FB05, &format!("{FB06}/x")] {
        step_zero(
            path,
            false,
            &[path],
            &[],
            unreadable(),
            report_refusal(false),
            1,
        );
    }
    step_zero(
        FB06,
        true,
        &[FB06],
        &[],
        Ok(Some(rep())),
        report_refusal(true),
        1,
    );
}
#[test] // criterion 2
fn identity_rejection_and_disappearing_report_keep_dirty_refusal() {
    step_zero(FB05, false, &[], &[], unreadable(), rule_b(FB05), 0);
    step_zero(FB05, false, &[FB05], &[], Ok(None), rule_b(FB05), 1);
}
#[test] // criterion 3
fn identity_errors_in_resume_let_the_read_decide() {
    step_zero(
        "x.json",
        false,
        &[],
        &["x.json"],
        unreadable(),
        report_refusal(false),
        1,
    );
    step_zero(
        "x.json",
        false,
        &[],
        &["x.json"],
        Ok(None),
        rule_b("x.json"),
        1,
    );
}
#[test] // criterion 4
fn repair_refuses_a_stray_report_found_by_identity() {
    let f = reporting();
    f.dirty.borrow_mut()[5] = paths(&[TEST, FB06]);
    let j = JournalFake::new(&f);
    let x = FixFake::new(&f);
    let r = RepairFake::reporting(&f);
    let k = IdFake {
        r: &r,
        same: paths(&[FB06]),
        denied: vec![],
    };
    let (result, _) = run_id(&j, &x, &k);
    refusal(
        result,
        &format!("the repair left no redo commit of lock {LOCK} on {B}"),
        &format!("the repair left {FB06}; a repair rewrites only {LOCK} and the tests"),
        &rn(1, KEPT),
    );
    no_after(
        &f,
        2,
        &[
            "redo",
            "stage_all",
            "commit:test: repair the RED for item 002",
        ],
    );
    last_end(&j, Phase::Red, 2, AttemptResult::Refused);
    assert_eq!(f.count(&format!("report:same:/work/project:{FB06}")), 1);
}
#[test] // criterion 5: control
fn identity_rejected_stray_keeps_other_file_behavior() {
    let run = |path| {
        let f = reporting();
        f.dirty.borrow_mut()[5] = paths(&[TEST, path]);
        let j = JournalFake::new(&f);
        let x = FixFake::new(&f);
        let r = RepairFake::reporting(&f);
        let k = IdFake {
            r: &r,
            same: vec![],
            denied: vec![],
        };
        let (result, _) = run_id(&j, &x, &k);
        assert_eq!(f.count("redo"), 1);
        assert_eq!(f.count("commit:test: repair the RED for item 002"), 1);
        result
    };
    same_result(run(FB06), run("docs/other.json"));
}
#[test] // criterion 6
fn identity_error_in_stray_check_stops_before_redo() {
    let f = reporting();
    f.dirty.borrow_mut()[5] = paths(&[TEST, "x.json"]);
    let j = JournalFake::new(&f);
    let x = FixFake::new(&f);
    let r = RepairFake::reporting(&f);
    let k = IdFake {
        r: &r,
        same: vec![],
        denied: paths(&["x.json"]),
    };
    let (result, _) = run_id(&j, &x, &k);
    refusal(
        result,
        "orq-wrong-test.json failed during the wrong-test repair",
        DENIED,
        &rn(1, KEPT),
    );
    no_after(
        &f,
        2,
        &[
            "redo",
            "stage_all",
            "commit:test: repair the RED for item 002",
        ],
    );
    last_end(&j, Phase::Red, 2, AttemptResult::Refused);
    let calls = f.calls();
    assert_eq!(f.count("report:same:/work/project:x.json"), 1);
    assert!(
        at(&calls, &format!("report:same:/work/project:{TEST}"), 0)
            < at(&calls, "report:same:/work/project:x.json", 0)
    );
}
#[test] // criterion 7: control
fn identity_default_keeps_existing_ports_compatible() {
    struct ReadOnly;
    impl WrongTestFiles for ReadOnly {
        fn read(&self, _root: &Path) -> Result<Option<WrongTestReport>, ToolError> {
            Ok(None)
        }
    }
    for path in [WRONG_TEST_FILE, FB05] {
        assert_eq!(
            ReadOnly.is_report_file(Path::new("/work/project"), path),
            Ok(false)
        );
    }
}
#[test] // criterion 8
fn set_aside_unstages_matches_and_errors_in_listing_order_before_move() {
    let run = |same: &[&str], denied: &[&str], expected: &[&str]| {
        let f = reporting();
        f.dirty.borrow_mut()[3] = paths(&[FB05, GREEN_PATH, FB06]);
        let j = JournalFake::new(&f);
        let x = FixFake::new(&f);
        let r = RepairFake::reporting(&f);
        let k = IdFake {
            r: &r,
            same: paths(same),
            denied: paths(denied),
        };
        let (result, _) = run_id(&j, &x, &k);
        let calls = f.calls();
        let unstaged: Vec<_> = calls
            .iter()
            .filter(|s| s.starts_with("stash:unstage:"))
            .cloned()
            .collect();
        assert_eq!(
            unstaged,
            expected
                .iter()
                .map(|p| format!("stash:unstage:{p}"))
                .collect::<Vec<_>>()
        );
        assert_eq!(f.count(&format!("stash:push:{MSG}")), 1);
        if let Some(last) = expected.last() {
            let n = at(&calls, &format!("stash:unstage:{last}"), 0);
            assert_eq!(calls[n + 1], format!("stash:push:{MSG}"));
            assert!(
                at(&calls, &format!("report:same:/work/project:{FB05}"), 0)
                    < at(
                        &calls,
                        "report:keep:/work/project:/work/project/.git:002:1",
                        0
                    )
            );
        }
        result
    };
    let matched = run(&[FB05, FB06], &[], &[FB05, FB06]);
    same_result(run(&[], &[], &[]), matched);
    same_result(
        run(&[FB05, FB06], &[GREEN_PATH], &[FB05, GREEN_PATH, FB06]),
        run(&[FB05, FB06], &[], &[FB05, FB06]),
    );
}
