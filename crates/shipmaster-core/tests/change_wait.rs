//! Item 151: a round that leaves nothing must return to the PR before another message.
#![allow(dead_code)]
include!("../../shipmaster-cli/tests/fixtures/me.rs");
include!("fixtures/change_support.rs");

fn setup(mode: &str, second_at: Option<Timestamp>) -> ChangeRun {
    let r = ChangeRun::new();
    *r.sessions.borrow_mut() = vec![Session::nothing(), Session::good(F1)].into();
    let first = r.deliveries.borrow()[0].1[0].clone();
    // Both messages exist when the first session ends. The second is addressed to
    // that exact end row, found with the same deterministic clock in the first run.
    let second = PendingAnswer::new(
        "p1/002/merge_wait",
        second_at,
        PendingChoice::Change,
        t(9999),
    )
    .with_note(PendingNote::new("Please try again.").unwrap());
    r.deliveries.replace(vec![(
        1,
        if second_at.is_some() {
            vec![first, second]
        } else {
            vec![first]
        },
    )]);
    *r.views.borrow_mut() = match mode {
        "open" => vec![
            Ok(pr(PrState::Open, H, None)),
            Ok(pr(PrState::Open, H, None)),
            Ok(pr(PrState::Open, H, None)),
            Ok(pr(PrState::Merged, F1, Some(M))),
        ],
        "merged" => vec![
            Ok(pr(PrState::Open, H, None)),
            Ok(pr(PrState::Merged, H, Some(M))),
        ],
        "merging" => vec![
            Ok(pr(PrState::Open, H, None)),
            Ok(pr(PrState::Merged, H, None)),
            Ok(pr(PrState::Merged, H, Some(M))),
        ],
        "closed" => vec![
            Ok(pr(PrState::Open, H, None)),
            Ok(pr(PrState::Closed, H, None)),
        ],
        _ => vec![
            Ok(pr(PrState::Open, H, None)),
            Ok(pr(PrState::Open, N, None)),
        ],
    }
    .into();
    r
}
#[test]
fn a_round_that_left_nothing_is_followed_by_the_line_and_a_read() {
    let probe = setup("merged", None);
    probe.run().unwrap();
    let at = probe.ends()[0].at();
    cases(["open", "merged", "merging", "closed", "moved"], |mode| {
        let r = setup(mode, Some(at));
        let result = r.run();
        let calls = r.calls();
        let end = calls.iter().position(|s| s == "row:end").unwrap();
        // Collect every observation before asserting, even on the RED.
        let tail = &calls[end + 1..];
        let wait = tail
            .iter()
            .position(|s| s.starts_with("shipmaster: waiting"));
        let read = tail.iter().position(|s| s == "pr:number");
        let answers = tail.iter().position(|s| s == "answers");
        let sessions = r.requests.borrow().len();
        let waits = r.waits();
        let notices = r
            .notices
            .borrow()
            .iter()
            .filter(|n| n.kind().name() == "merge-wait")
            .count();
        assert_eq!(
            sessions,
            if mode == "open" { 2 } else { 1 },
            "{mode}: {result:?}, {calls:#?}"
        );
        assert!(
            wait.is_some() && read.is_some() && wait < read,
            "{mode}: {calls:#?}"
        );
        if mode == "open" {
            assert!(answers.is_some() && read < answers, "{calls:#?}");
        } else {
            assert!(
                answers.is_none(),
                "answers read after terminal PR: {calls:#?}"
            );
        }
        assert_eq!(waits, if mode == "open" { 3 } else { 2 }, "{calls:#?}");
        assert_eq!(notices, waits);
        if ["closed", "moved"].contains(&mode) {
            assert!(result.is_err());
        } else {
            result.unwrap();
        }
    });
}
