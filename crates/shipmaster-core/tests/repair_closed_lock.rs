#![allow(dead_code)]
include!("../../shipmaster-cli/tests/fixtures/me.rs");

include!("fixtures/repair_gaps_support.rs");
const BAD: &str = "orq-wrong-test.json is not a JSON object with the strings test and reason";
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
fn r2next() -> String {
    format!(
        "read /work/project/orq-wrong-test.json; as AGENTS.md says after a GREEN commit, repair the test by hand on {B}, or open the new RED on a new branch; {me} never rewrites {B}; never set the file aside with git stash: {me} would no longer see it and would open the PR; if the locked tests are right after all and no commit holds the file, move it out of the checkout and run {me} run again",
        me = me!()
    )
}
fn report_refusal(bad: bool) -> Refusal {
    Refusal::new(
        me!(),
        &format!(
            "item 002 has orq-wrong-test.json at the top of /work/project, and its lock closed on {B}"
        ),
        &if bad {
            format!(
                "{BAD}; {me} opens no PR for a GREEN that left a report",
                me = me!()
            )
        } else {
            concat!(
                "the file reports t::b as a wrong test; ",
                me!(),
                " opens no PR for a GREEN that reported a wrong test"
            )
            .into()
        },
        &r2next(),
    )
}
fn no_pr(f: &Fake, p: &[String]) {
    for name in ["pr", "pull_request", "run"] {
        assert_eq!(f.count(name), 0, "{name}");
    }
    assert!(!f.calls().iter().any(|s| s.starts_with("stash:")));
    assert!(
        !p.iter().any(|s| s.starts_with(concat!(me!(), ": item"))
            || s.starts_with(concat!(me!(), ": resuming")))
    );
}
#[test] // criterion 4
fn closed_lock_report_refuses_before_pr_even_unreadable_or_after_crash() {
    for case in 0..3 {
        let f = resumed_pr(false);
        let mut j = JournalFake::new(&f);
        let rows = w2rows(case == 2);
        set_rows(&mut j, rows.clone());
        let x = FixFake::new(&f);
        let r = RepairFake::empty(&f);
        *r.reads.borrow_mut() = vec![if case == 1 {
            Err(fail(WRONG_TEST_FILE, BAD))
        } else {
            Ok(Some(rep()))
        }]
        .into();
        let (result, p) = repairing(&j, &x, &r);
        assert_eq!(result.unwrap_err(), report_refusal(case == 1));
        no_pr(&f, &p);
        assert_eq!(f.count("report:read:/work/project"), 1);
        assert!(!f.calls().iter().any(|s| s.starts_with("report:kept:")));
        assert_eq!(
            *j.rows.borrow(),
            if case == 2 {
                vec![interrupted(&rows[2], 2)]
            } else {
                vec![]
            }
        );
        if case == 2 {
            assert_eq!(p, vec![notice("green", 1, "002")]);
        }
    }
}
fn rule_b() -> Refusal {
    Refusal::new(
        me!(),
        &format!("the working tree on {B} has changes"),
        concat!(
            me!(),
            " resumes an item only from committed facts, and these changes may be an interrupted session's work (1 changed path(s), the first orq-wrong-test.json); ",
            me!(),
            " never sets work aside or deletes it"
        ),
        &format!(
            "look at git status on {B}; set the changes aside with git stash push --include-untracked (git stash list keeps them), then run {me} run again",
            me = me!()
        ),
    )
}
#[test] // criterion 5
fn report_gate_precedes_dirty_tree_and_commits_after_lock_but_skips_open_lock() {
    for case in 0..5 {
        let mut f = resumed_pr(false);
        f.dirty = queue(vec![if case == 4 {
            vec![]
        } else if case == 1 {
            paths(&[GREEN_PATH, WRONG_TEST_FILE])
        } else {
            paths(&[WRONG_TEST_FILE])
        }]);
        if case == 3 {
            f.status = queue(vec![Ok(ProjectStatus::new(B, &[LOCK])); 2]);
        }
        if case == 4 {
            f.committed = queue(vec![paths(&[LOCK, TEST, WRONG_TEST_FILE])]);
            f.head_paths = paths(&[GREEN_PATH]);
        }
        let mut j = JournalFake::new(&f);
        set_rows(&mut j, w2rows(false));
        let x = FixFake::new(&f);
        let r = RepairFake::empty(&f);
        *r.reads.borrow_mut() = vec![match case {
            0 | 4 => Err(fail(WRONG_TEST_FILE, BAD)),
            2 => Ok(None),
            _ => Ok(Some(rep())),
        }]
        .into();
        let (result, p) = repairing(&j, &x, &r);
        assert_eq!(
            result.unwrap_err(),
            match case {
                2 | 3 => rule_b(),
                _ => report_refusal(case != 1),
            },
            "case {case}"
        );
        no_pr(&f, &p);
        assert!(j.rows.borrow().is_empty());
        assert_eq!(f.count("report:read:/work/project"), usize::from(case != 3));
        if case == 3 {
            assert!(!f.calls().iter().any(|s| s.starts_with("report:")));
        }
    }
}
fn compare_twin(f: &Fake, old: &Fake, rows: Vec<JournalRow>, attempt: Option<u32>) {
    let mut j = JournalFake::new(f);
    set_rows(&mut j, rows.clone());
    let x = FixFake::new(f);
    let r = RepairFake::empty(f);
    *r.reads.borrow_mut() = vec![Ok(Some(rep()))].into();
    if attempt.is_some() {
        *r.reads.borrow_mut() = vec![Ok(None)].into();
    }
    let mut oj = JournalFake::new(old);
    set_rows(&mut oj, rows);
    let ox = FixFake::new(old);
    let (result, p) = repairing(&j, &x, &r);
    let (other, op) = fixing(&oj, &ox);
    same_result(result, other);
    assert_eq!(p, op);
    assert_eq!(*j.rows.borrow(), *oj.rows.borrow());
    let mut calls = old.calls();
    if let Some(n) = attempt {
        let at = at(&calls, concat!(me!(), ": item 002: A title"), 0);
        calls.splice(
            at..at,
            paths(&[
                "report:read:/work/project",
                &format!("report:kept:/work/project/.git:002:{n}"),
            ]),
        );
    }
    assert_eq!(f.calls(), calls);
}
#[test] // criterion 6
fn missing_report_preserves_twin_and_mechanical_lane_never_reads_reports() {
    compare_twin(
        &resumed_pr(false),
        &resumed_pr(false),
        w2rows(false),
        Some(1),
    );
    compare_twin(
        &resumed_pr(true),
        &resumed_pr(true),
        baseline_rows("901"),
        None,
    );
}
// A successful fix may first see the old PR head while its push becomes visible.
fn bypass() -> Fake {
    let mut f = resumed_pr(false);
    f.heads = queue(vec![Ok(F1.into())]);
    f.lookup = queue(vec![
        Ok(Some(pr(PrState::Open, H, None))),
        Ok(Some(pr(PrState::Open, F1, None))),
    ]);
    f.views = queue(vec![Ok(pr(PrState::Merged, F1, Some(M)))]);
    f
}
#[test] // criterion 7
fn report_gate_covers_good_fix_bypass_with_or_without_lock_in_fix_row() {
    for case in 0..3 {
        let f = bypass();
        let mut rows = w2rows(false);
        rows.extend([
            fix_start("002", 1, 6, FixReason::Ci, H, case != 2),
            fix_end("002", 1, 7, AttemptResult::Ok, Some(F1), Some(&session())),
        ]);
        if case == 1 {
            let old = bypass();
            compare_twin(&f, &old, rows, Some(1));
        } else {
            let mut j = JournalFake::new(&f);
            set_rows(&mut j, rows);
            let x = FixFake::new(&f);
            let r = RepairFake::empty(&f);
            *r.reads.borrow_mut() = vec![Ok(Some(rep()))].into();
            let (result, p) = repairing(&j, &x, &r);
            assert_eq!(result.unwrap_err(), report_refusal(false));
            no_pr(&f, &p);
            assert!(j.rows.borrow().is_empty());
        }
    }
}
#[test] // criterion 8
fn kept_report_without_journal_row_refuses_and_only_latest_attempt_is_looked_up() {
    for case in 0..3 {
        let f = resumed_pr(false);
        if case == 2 {
            let mut rows = w2rows(false);
            rows.extend([
                s("002", Phase::Green, 2, &claude(), 6),
                e(
                    "002",
                    Phase::Green,
                    2,
                    7,
                    AttemptResult::Ok,
                    Some(&session()),
                ),
            ]);
            compare_twin(&f, &resumed_pr(false), rows, Some(2));
            continue;
        }
        let mut j = JournalFake::new(&f);
        let rows = w2rows(true);
        set_rows(&mut j, rows.clone());
        let x = FixFake::new(&f);
        let r = RepairFake::empty(&f);
        *r.kepts.borrow_mut() = vec![if case == 0 {
            Ok(Some(KEPT.into()))
        } else {
            Err(fail(WRONG_TEST_FILE, "cannot read y: z"))
        }]
        .into();
        let (result, p) = repairing(&j, &x, &r);
        let expected = if case == 0 {
            Refusal::new(
                me!(),
                &format!(
                    "item 002 has a kept wrong-test report of green attempt 1, and its lock closed on {B}"
                ),
                &format!(
                    "{me} kept it in {KEPT}, and the journal has no wrong_test row for it (a stop or a crash came in between); {me} opens no PR for a GREEN that reported a wrong test",
                    me = me!()
                ),
                &format!(
                    "read {KEPT}; as AGENTS.md says after a GREEN commit, repair the test by hand on {B}, or open the new RED on a new branch; {me} never rewrites {B}; if the locked tests are right after all, delete {KEPT} and run {me} run again",
                    me = me!()
                ),
            )
        } else {
            Refusal::new(
                me!(),
                "orq-wrong-test.json failed",
                "cannot read y: z",
                &format!(
                    "set aside the session's files (git stash push --include-untracked), then git switch main && git branch -D {B} to start over (this drops any commit on {B}), or finish the item by hand on {B}"
                ),
            )
        };
        assert_eq!(result.unwrap_err(), expected);
        no_pr(&f, &p);
        assert_eq!(f.count("report:kept:/work/project/.git:002:1"), 1);
        assert_eq!(*j.rows.borrow(), vec![interrupted(&rows[2], 2)]);
        assert_eq!(p, vec![notice("green", 1, "002")]);
    }
}
