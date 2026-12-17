//! Item 147, the review of its PR: the change rows of another item count for nothing in this
//! one, and a resumed run keeps to its PR once a change was pushed.
#![allow(dead_code)]
include!("../../shipmaster-cli/tests/fixtures/me.rs");
include!("fixtures/change_support.rs");

/// The rows of another item in the same journal: its GREEN, then one good change.
fn another_item() -> Vec<JournalRow> {
    let mut rows = baseline_rows("901");
    add_round(
        &mut rows,
        FixReason::Change,
        H,
        AttemptResult::Ok,
        Some(F1),
        None,
    );
    rows
}

#[test]
fn a_change_of_another_item_does_not_raise_the_round() {
    let mut r = ChangeRun::new();
    let a = r.deliveries.borrow()[0].1[0].clone();
    r.prior.extend(another_item());
    let result = r.run();
    assert_eq!(r.requests.borrow().len(), 1, "{result:?}");
    assert_eq!(result.unwrap().head(), sha(F1));
    r.session(0, FixReason::Change, 1, H, Some(&a));
}

#[test]
fn a_change_of_another_item_leaves_the_pr_body_as_it_was() {
    let mut r = ChangeRun::new();
    r.prior.extend(another_item());
    r.initial_absent = true;
    r.deliveries.borrow_mut().clear();
    *r.views.borrow_mut() = vec![Ok(pr(PrState::Merged, H, Some(M)))].into();
    let result = r.run();
    assert!(r.requests.borrow().is_empty(), "{result:?}");
    assert_eq!(result.unwrap().head(), sha(H));
    let args = r.args.borrow();
    assert_eq!(args.len(), 1);
    assert!(!args[0].1.contains(CHANGE_BODY), "{}", args[0].1);
}

#[test]
fn a_resumed_run_refuses_a_second_pr_after_a_pushed_change() {
    cases([FixReason::Ci, FixReason::Review], |failed| {
        let status = || match failed {
            FixReason::Ci => ci(),
            _ => review(),
        };
        // The change is pushed: PR #13 is open at its commit, where the check fails.
        let mut r = ChangeRun::new();
        add_round(
            &mut r.prior,
            FixReason::Change,
            H,
            AttemptResult::Ok,
            Some(F1),
            None,
        );
        r.checkout.borrow_mut().head = F1.into();
        r.initial = pr(PrState::Open, F1, None);
        r.deliveries.borrow_mut().clear();
        // The check fails at the fix too, so a run that follows PR #14 stops at its cap.
        r.statuses = vec![(F1, status()), (F2, status())];
        *r.sessions.borrow_mut() = vec![Session::good(F2)].into();
        r.pr_number = 14;
        let result = r.run();
        assert_eq!(r.requests.borrow().len(), 1, "{result:?}");
        r.session(0, failed, 1, F1, None);
        assert_eq!(r.args.borrow().len(), 1);
        assert_eq!(r.waits(), 0);
        assert_eq!(
            result.unwrap_err(),
            Refusal::new(
                "shipmaster",
                "shipcraft pr opened PR #14 for the change, not PR #13",
                &format!(
                    "PR #13 was no longer open when shipcraft pr ran; the change is commit {F2} on {B}"
                ),
                &format!(
                    "check PR #14 on {U}: merge it yourself if you want the change, or close it; then remove the item's worktree and end the item with shipmaster close <queue file> <project> 002 --pr=<the PR that was merged>"
                )
            )
        );
    });
}
