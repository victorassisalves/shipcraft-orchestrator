//! Item 069: choices, row identity and spending a retry.
use PendingChoice::{Hold, Retry};
use shipmaster_core::*;
fn t(s: &str) -> Timestamp {
    Timestamp::parse(s).unwrap()
}
const T0: &str = "2026-01-05T10:00:00.000Z";
const T1: &str = "2026-01-05T10:05:00.000Z";
const A: &str = "2026-01-05T11:00:00.000Z";
const A1: &str = "2026-01-05T11:01:00.000Z";
const A2: &str = "2026-01-05T11:02:00.000Z";
fn answer(id: &str, row: Option<&str>, choice: PendingChoice, at: &str) -> PendingAnswer {
    PendingAnswer::new(id, row.map(t), choice, t(at))
}
#[test]
fn choices_answers_and_the_answer_that_holds() {
    assert_eq!(PENDING_ANSWERS_FILE, "answers.jsonl");
    assert_eq!(PendingChoice::parse("retry"), Some(Retry));
    assert_eq!(PendingChoice::parse("hold"), Some(Hold));
    for s in ["Retry", "HOLD", "", "keep", " retry"] {
        assert_eq!(PendingChoice::parse(s), None);
    }
    assert_eq!((Retry.name(), Hold.name()), ("retry", "hold"));
    let r = answer("p1/901/refused/red-1", Some(T1), Retry, A);
    assert_eq!(
        (r.id(), r.project(), r.item()),
        ("p1/901/refused/red-1", "p1", "901")
    );
    assert_eq!((r.at_row(), r.choice(), r.at()), (Some(t(T1)), Retry, t(A)));
    assert_eq!(answer("p1/905/no_rows", None, Hold, A).item(), "905");
    let project = answer("p1/stale_base", None, Hold, A);
    assert_eq!((project.project(), project.item()), ("p1", ""));
    let l = [
        answer(r.id(), Some(T1), Hold, A),
        answer(r.id(), Some(T1), Retry, A1),
        answer("p1/902/failed/green-1", Some(T1), Hold, A),
        answer(r.id(), Some(T0), Retry, A2),
        answer("p1/905/no_rows", None, Retry, A),
    ];
    for (p, i, row, index) in [
        ("p1", "901", Some(T1), Some(1)),
        ("p1", "901", Some(T0), Some(3)),
        ("p1", "901", None, None),
        ("p1", "90", Some(T1), None),
        ("p2", "901", Some(T1), None),
        ("p1", "905", None, Some(4)),
        ("p1", "905", Some(T1), None),
    ] {
        assert_eq!(
            pending_current_answer(&l, p, i, row.map(t), None),
            index.map(|n| &l[n])
        );
    }
}
#[test]
fn a_retry_is_spent_by_an_item_lock_taken_at_or_after_it() {
    let r = [answer("p1/901/refused/red-1", Some(T1), Retry, A)];
    for (delta, present) in [
        (None, true),
        (Some(-1_i64), true),
        (Some(0), false),
        (Some(1), false),
    ] {
        let lock = delta.map(|d| {
            Timestamp::from_unix_millis(t(A).unix_millis().checked_add_signed(d).unwrap())
        });
        assert_eq!(
            pending_current_answer(&r, "p1", "901", Some(t(T1)), lock),
            present.then_some(&r[0])
        );
    }
    let h = answer(r[0].id(), Some(T1), Hold, A);
    assert_eq!(
        pending_current_answer(
            std::slice::from_ref(&h),
            "p1",
            "901",
            Some(t(T1)),
            Some(t(A1))
        ),
        Some(&h)
    );
    let l = [h, answer(r[0].id(), Some(T1), Retry, A1)];
    assert_eq!(
        pending_current_answer(&l, "p1", "901", Some(t(T1)), Some(t(A2))),
        None
    );
}
