#![allow(dead_code)]
include!("../../shipmaster-cli/tests/fixtures/me.rs");

include!("fixtures/repair_resume_support.rs");
fn done(stash: Option<Sha>, ok: bool) -> Vec<JournalRow> {
    let mut rows = prior(stash);
    rows.push(JournalRow::End(
        AttemptEnd::new(
            AttemptKey::new("002", Phase::Red, 2),
            t(7),
            if ok {
                AttemptResult::Ok
            } else {
                AttemptResult::Refused
            },
        )
        .with_session(&session())
        .with_lock(LOCK)
        .with_red_commit(sha(F1)),
    ));
    rows
}
#[test] // criterion 9
fn stopped_repair_records_redo_only_after_verified_commit_and_rejects_stray_directory() {
    for case in 0..5 {
        let mut f = reporting();
        if case == 2 {
            f.head_paths = paths(&[TEST]);
        }
        if case == 3 {
            f.dirty.borrow_mut()[5] = paths(&[TEST, "orq-wrong-test.json/x"]);
        }
        let j = JournalFake::new(&f);
        let x = FixFake::new(&f);
        let r = RepairFake::reporting(&f);
        match case {
            0 => r.entries.borrow_mut()[3] = Ok(vec![mine()]),
            1 => {
                r.restores.borrow_mut()[0] = Err(fail(
                    "git stash apply",
                    "exit 1: no changes added to commit",
                ))
            }
            4 => r.entries.borrow_mut()[3] = Err(fail("git stash list", "exit 128")),
            _ => (),
        }
        let (result, _) = repairing(&j, &x, &r);
        match case {
            0 => refusal(
                result,
                &format!("stash {S} is no longer in git stash list"),
                concat!(
                    me!(),
                    " restores only its own entry, by id, after it checks the list"
                ),
                &nextc(4),
            ),
            1 => refusal(
                result,
                &format!("{me} could not restore stash {S}", me = me!()),
                "git stash apply: exit 1: no changes added to commit",
                &restore_next_recorded(),
            ),
            2 => refusal(
                result,
                &format!("the repair left no redo commit of lock {LOCK} on {B}"),
                &format!("HEAD's commit {F1} does not change {LOCK}"),
                &format!(
                    "a commit after {R} is on {B}, and {me} never rewrites it; {}",
                    rn(1, KEPT),
                    me = me!()
                ),
            ),
            3 => {
                refusal(
                    result,
                    &format!("the repair left no redo commit of lock {LOCK} on {B}"),
                    &format!(
                        "the repair left orq-wrong-test.json/x; a repair rewrites only {LOCK} and the tests"
                    ),
                    &rn(1, KEPT),
                );
                // The initial RED handover stages its test before GREEN runs.
                // Only calls after the repair RED (the third session) are forbidden.
                no_after(
                    &f,
                    2,
                    &[
                        "redo",
                        "stage_all",
                        "commit:test: repair the RED for item 002",
                    ],
                );
            }
            4 => assert_eq!(
                result.unwrap_err().what(),
                "git stash list failed during the wrong-test repair"
            ),
            _ => unreachable!(),
        }
        last_end(&j, Phase::Red, 2, AttemptResult::Refused);
        let rows = j.rows.borrow();
        let JournalRow::End(end) = rows.last().unwrap() else {
            panic!()
        };
        assert_eq!(
            end.red_commit(),
            if case == 2 || case == 3 {
                None
            } else {
                Some(sha(F1))
            },
            "case {case}"
        );
    }
}
#[test] // criterion 10
fn closed_lock_after_recorded_redo_matches_normal_pr_resume_with_or_without_stash() {
    for stash in [Some(sha(S)), None] {
        let f = resumed_pr(false);
        let old = resumed_pr(false);
        let rows = done(stash, stash.is_none());
        let mut j = JournalFake::new(&f);
        set_rows(&mut j, rows.clone());
        let mut oj = JournalFake::new(&old);
        set_rows(&mut oj, rows);
        let x = FixFake::new(&f);
        let ox = FixFake::new(&old);
        let r = RepairFake::empty(&f);
        *r.entries.borrow_mut() = vec![Ok(vec![mine()])].into();
        let (result, p) = repairing(&j, &x, &r);
        let (other, op) = fixing(&oj, &ox);
        same_result(result, other);
        assert_eq!(p, op);
        assert_eq!(*j.rows.borrow(), *oj.rows.borrow());
        let mut calls = old.calls();
        let at = at(&calls, concat!(me!(), ": item 002: A title"), 0);
        let mut inserted = vec![format!("contains:{F1}")];
        if stash.is_some() {
            inserted.push("stash:entries".into());
        }
        inserted.push("report:read:/work/project".into());
        calls.splice(at..at, inserted);
        assert_eq!(f.calls(), calls);
    }
}
#[test] // criterion 11
fn finished_repair_checks_ancestry_still_stashed_work_and_reports_before_opening_pr() {
    for case in 0..7 {
        let mut f = resumed_pr(false);
        let mut rows = done(Some(sha(S)), false);
        if case == 1 {
            f.ancestor = queue(vec![false]);
        }
        if case == 3 || case == 4 {
            rows = prior(Some(sha(S)));
            rows.push(e("002", Phase::Red, 2, 7, AttemptResult::Refused, None));
        }
        if case == 4 || case == 5 {
            f.dirty = queue(vec![paths(&[WRONG_TEST_FILE])]);
        }
        let mut j = JournalFake::new(&f);
        set_rows(&mut j, rows);
        let x = FixFake::new(&f);
        let r = RepairFake::empty(&f);
        *r.entries.borrow_mut() = vec![match case {
            0 => Ok(own()),
            6 => Err(fail("git stash list", "exit 128")),
            _ => Ok(vec![mine()]),
        }]
        .into();
        if case == 2 {
            *r.reads.borrow_mut() = vec![Ok(Some(rep()))].into();
        }
        let bad = "orq-wrong-test.json is not a JSON object with the strings test and reason";
        if case == 5 {
            *r.reads.borrow_mut() = vec![Err(fail(WRONG_TEST_FILE, bad))].into();
        }
        let (result, p) = repairing(&j, &x, &r);
        let expected = match case {
            0 => r1(
                &format!(
                    "green attempt 1 reported t::b as a wrong test, and the repair commit {F1} is on {B}, but stash {S} still holds the GREEN's work; {me} opens no PR while the GREEN's work is set aside",
                    me = me!()
                ),
                &format!(
                    "check whether the commits on {B} already hold the work in {S} (git stash show --include-untracked -p {S}); if they do, or the GREEN that closed the lock replaces it, drop the entry (git stash drop stash@{{<n>}} with the n git stash list shows for it) and run {me} run again, which opens the PR if nothing else stops it; otherwise git stash apply {S}, finish the item by hand on {B} and open the PR with shipcraft pr",
                    me = me!()
                ),
            ),
            1 | 3 => closed(),
            4 => rule_b(WRONG_TEST_FILE),
            2 | 5 => Refusal::new(
                me!(),
                &format!(
                    "item 002 has orq-wrong-test.json at the top of /work/project, and its lock closed on {B}"
                ),
                &if case == 2 {
                    concat!(
                        "the file reports t::b as a wrong test; ",
                        me!(),
                        " opens no PR for a GREEN that reported a wrong test"
                    )
                    .into()
                } else {
                    format!(
                        "{bad}; {me} opens no PR for a GREEN that left a report",
                        me = me!()
                    )
                },
                &r2next(),
            ),
            6 => Refusal::new(
                me!(),
                "git stash list failed",
                "exit 128",
                &format!(
                    "set aside the session's files (git stash push --include-untracked), then git switch main && git branch -D {B} to start over (this drops any commit on {B}), or finish the item by hand on {B}"
                ),
            ),
            _ => unreachable!(),
        };
        assert_eq!(result.unwrap_err(), expected, "case {case}");
        assert_eq!(f.count("pr"), 0);
        assert_eq!(f.count("pull_request"), 0);
        assert!(!p.iter().any(|s| s == concat!(me!(), ": item 002: A title")));
        assert!(j.rows.borrow().is_empty());
        if [0, 1, 3, 4, 6].contains(&case) {
            assert!(!f.calls().iter().any(|s| s.starts_with("report:")));
        }
        if [3, 4, 5].contains(&case) {
            assert!(!f.calls().iter().any(|s| s.starts_with("contains:")));
        }
        if case == 1 {
            assert!(!f.calls().iter().any(|s| s.starts_with("stash:")));
        }
    }
}
