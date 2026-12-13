include!("../../shipmaster-cli/tests/fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/resume_contract.rs"]
mod contract;
use contract::*;
use shipmaster_core::*;
use std::path::Path;
use std::time::Duration;

#[test] // AC 1
fn open_attempts_last_ok_and_session_values() {
    use AttemptResult::{Interrupted, Ok as Good, Refused};
    use Phase::{Green as G, Red};
    let rows = vec![
        s("901", G, 1),
        e("901", G, 1, Good),
        s("901", G, 2),
        s("902", G, 1),
        s("901", Red, 1),
        e("902", G, 1, Refused),
    ];
    let starts = [rows[2].clone(), rows[4].clone()].map(|r| match r {
        JournalRow::Start(s) => s,
        _ => unreachable!(),
    });
    assert_eq!(open_attempts(&rows, "901"), starts);
    assert!(open_attempts(&rows, "902").is_empty());
    assert!(open_attempts(&rows, "903").is_empty());
    assert!(open_attempts(&[e("901", G, 3, Interrupted), s("901", G, 3)], "901").is_empty());
    let JournalRow::Start(start) = s("901", G, 2) else {
        unreachable!()
    };
    assert_eq!(
        open_attempts(
            &[
                JournalRow::Start(start.clone()),
                JournalRow::Start(start.clone())
            ],
            "901"
        ),
        [start]
    );
    for (rows, phase, want) in [
        (vec![s("901", G, 1), e("901", G, 1, Good)], G, true),
        (
            vec![s("901", G, 1), e("901", G, 1, Good), s("901", G, 2)],
            G,
            false,
        ),
        (vec![s("901", G, 1), e("901", G, 1, Refused)], G, false),
        (vec![], G, false),
        (
            vec![
                s("901", G, 1),
                e("901", G, 1, Good),
                e("901", G, 3, Interrupted),
            ],
            G,
            false,
        ),
        (
            vec![s("901", G, 2), e("901", G, 2, Good), s("901", Red, 5)],
            G,
            true,
        ),
        (
            vec![s("901", G, 2), e("901", G, 2, Good), s("901", Red, 5)],
            Red,
            false,
        ),
        (vec![s("902", G, 1), e("902", G, 1, Good)], G, false),
    ] {
        assert_eq!(
            last_attempt_ok(&rows, "901", phase),
            want,
            "{rows:?}, {phase:?}"
        );
    }
    let req = SessionRequest::new(
        &role("codex"),
        Red,
        Path::new("/w"),
        "prompt",
        Duration::from_secs(3),
    );
    assert_eq!(req.session_dir(), None);
    let with = req.clone().with_session_dir(Path::new("/w/.git"));
    assert_eq!(with.session_dir(), Some(Path::new("/w/.git")));
    assert_ne!(req, with);
    let live = LiveSession::new(4242, "/w/.git/orq/session.json");
    assert_eq!(live.pgid(), 4242);
    assert_eq!(live.path(), "/w/.git/orq/session.json");
}
#[test] // AC 2
fn behavior_decision_uses_committed_lock_and_head_in_table_order() {
    for (n, (facts, want)) in behavior_cases().into_iter().enumerate() {
        assert_eq!(
            resume_at("002", "main", B, &facts),
            want,
            "subcase {n}: {facts:?}"
        );
    }
}
#[test] // AC 3
fn mechanical_decision_requires_judged_commits_and_refuses_locks() {
    for (n, (facts, want)) in mechanical_cases().into_iter().enumerate() {
        assert_eq!(
            resume_at("901", "main", B9, &facts),
            want,
            "subcase {n}: {facts:?}"
        );
    }
}
