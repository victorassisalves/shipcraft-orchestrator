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

#[test] // criterion 12
fn directory_report_in_dirty_or_committed_paths_refuses_before_generic_dirty_rule() {
    for case in 0..4 {
        let mut f = resumed_pr(false);
        let first = match case {
            2 => "orq-wrong-test.jsonx/y",
            3 => "docs/orq-wrong-test.json/x",
            _ => "orq-wrong-test.json/x",
        };
        f.dirty = queue(vec![if case == 1 { vec![] } else { paths(&[first]) }]);
        if case == 1 {
            f.committed = queue(vec![paths(&[LOCK, TEST, first])]);
            f.head_paths = paths(&[GREEN_PATH]);
        }
        let mut j = JournalFake::new(&f);
        set_rows(&mut j, w2rows(false));
        let x = FixFake::new(&f);
        let r = RepairFake::empty(&f);
        *r.reads.borrow_mut() = vec![Err(fail(
            WRONG_TEST_FILE,
            "orq-wrong-test.json is not a regular file",
        ))]
        .into();
        let (result, p) = repairing(&j, &x, &r);
        let expected = if case < 2 {
            Refusal::new(
                me!(),
                &format!(
                    "item 002 has orq-wrong-test.json at the top of /work/project, and its lock closed on {B}"
                ),
                concat!(
                    "orq-wrong-test.json is not a regular file; ",
                    me!(),
                    " opens no PR for a GREEN that left a report"
                ),
                &r2next(),
            )
        } else {
            rule_b(first)
        };
        assert_eq!(result.unwrap_err(), expected, "case {case}");
        assert_eq!(f.count("report:read:/work/project"), usize::from(case < 2));
        for name in ["pr", "run"] {
            assert_eq!(f.count(name), 0);
        }
        assert!(!f.calls().iter().any(|s| s.starts_with("stash:")));
        assert!(!p.iter().any(|s| s == concat!(me!(), ": item 002: A title")));
        assert!(j.rows.borrow().is_empty());
        if case >= 2 {
            assert!(!f.calls().iter().any(|s| s.starts_with("report:")));
        }
    }
}
