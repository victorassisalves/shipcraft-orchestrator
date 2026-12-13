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

#[test] // criteria 1 (a–d)
fn differently_cased_report_paths_are_read_before_resume_rules() {
    for (path, committed) in [
        ("Orq-Wrong-Test.json", false),
        ("ORQ-WRONG-TEST.JSON/x", false),
        ("Orq-Wrong-Test.json", true),
        ("orq-wrong-te\u{17f}t.json", false),
    ] {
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
        *r.reads.borrow_mut() = vec![if committed {
            Ok(Some(rep()))
        } else {
            unreadable()
        }]
        .into();
        let (result, p) = repairing(&j, &x, &r);
        assert_eq!(
            result.unwrap_err(),
            report_refusal(committed),
            "{path}, committed={committed}"
        );
        assert_eq!(f.count("report:read:/work/project"), 1);
        for name in ["pr", "run"] {
            assert_eq!(f.count(name), 0);
        }
        assert!(!f.calls().iter().any(|s| s.starts_with("stash:")));
        assert!(!p.iter().any(|s| s == concat!(me!(), ": item 002: A title")));
        assert!(j.rows.borrow().is_empty());
    }
}

#[test] // criterion 2: missing read and first-component boundaries
fn case_matching_does_not_invent_a_report_or_match_nested_and_longer_names() {
    for (path, read_count) in [
        ("Orq-Wrong-Test.json", 1),
        ("Orq-Wrong-Test.jsonx/y", 0),
        ("docs/ORQ-WRONG-TEST.JSON", 0),
    ] {
        let mut f = resumed_pr(false);
        f.dirty = queue(vec![paths(&[path])]);
        let mut j = JournalFake::new(&f);
        set_rows(&mut j, w2rows(false));
        let x = FixFake::new(&f);
        let r = RepairFake::empty(&f);
        *r.reads.borrow_mut() = vec![if read_count == 1 {
            Ok(None)
        } else {
            unreadable()
        }]
        .into();
        let (result, _) = repairing(&j, &x, &r);
        assert_eq!(result.unwrap_err(), rule_b(path), "{path}");
        assert_eq!(f.count("report:read:/work/project"), read_count, "{path}");
        if read_count == 0 {
            assert!(!f.calls().iter().any(|s| s.starts_with("report:")));
        }
        for name in ["pr", "run"] {
            assert_eq!(f.count(name), 0);
        }
        assert!(!f.calls().iter().any(|s| s.starts_with("stash:")));
        assert!(j.rows.borrow().is_empty());
    }
}

#[test] // criterion 3
fn repair_refuses_cased_top_level_reports_but_keeps_nested_file_behavior() {
    for path in ["Orq-Wrong-Test.json", "ORQ-WRONG-TEST.JSON/x"] {
        let f = reporting();
        f.dirty.borrow_mut()[5] = paths(&[TEST, path]);
        let j = JournalFake::new(&f);
        let x = FixFake::new(&f);
        let r = RepairFake::reporting(&f);
        let (result, _) = repairing(&j, &x, &r);
        refusal(
            result,
            &format!("the repair left no redo commit of lock {LOCK} on {B}"),
            &format!("the repair left {path}; a repair rewrites only {LOCK} and the tests"),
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
    }
    let run_nested = |path| {
        let f = reporting();
        f.dirty.borrow_mut()[5] = paths(&[TEST, path]);
        let j = JournalFake::new(&f);
        let x = FixFake::new(&f);
        let r = RepairFake::reporting(&f);
        let (result, _) = repairing(&j, &x, &r);
        assert_eq!(f.count("redo"), 1);
        assert_eq!(f.count("commit:test: repair the RED for item 002"), 1);
        result
    };
    same_result(
        run_nested("docs/Orq-Wrong-Test.json"),
        run_nested("docs/other.json"),
    );
}
