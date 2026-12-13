//! Item 070: pending notices are data without a PR.
use shipmaster_core::{Notice, NoticeKind, PendingWait, Sha};
const ID1: &str = "p1/901/refused/red-1";
const ID2: &str = "p1/903/branch_exists";
const ID3: &str = "p1/902/wrong_test/green-1";

#[test]
fn a_pending_notice_names_its_wait_and_no_pr() {
    for (kind, name) in [
        (NoticeKind::Pending, "pending"),
        (NoticeKind::CiCap, "ci-cap"),
        (NoticeKind::ReviewCap, "review-cap"),
        (NoticeKind::MergeWait, "merge-wait"),
        (NoticeKind::MergeTimeout, "merge-timeout"),
    ] {
        assert_eq!(kind.name(), name);
    }
    let notice = Notice::pending(ID1);
    assert_eq!(notice.kind(), NoticeKind::Pending);
    assert_eq!(notice.item(), ID1);
    assert!(!notice.has_pr());
    assert_eq!(notice.number(), 0);
    assert_eq!(notice.url(), "");
    assert_eq!(
        notice.head(),
        Sha::parse("0000000000000000000000000000000000000000").unwrap()
    );
    assert_eq!(notice, Notice::pending(ID1));
    assert_ne!(notice, Notice::pending(ID2));
    assert!(
        Notice::new(
            NoticeKind::MergeWait,
            "002",
            13,
            "https://github.com/o/r/pull/13",
            Sha::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap()
        )
        .has_pr()
    );
}

#[test]
fn a_wait_is_notified_unless_held_or_a_live_merge() {
    let wait = PendingWait::new(ID1, "rerun", false);
    assert_eq!(wait.id(), ID1);
    assert_eq!(wait.action(), "rerun");
    assert!(!wait.held());
    assert!(wait.notified());
    for action in [
        "pr_stage",
        "judge_test",
        "clean_branch",
        "switch_back",
        "read_status",
        "pull",
        "fix_base",
        "fix_project",
    ] {
        assert!(PendingWait::new(ID1, action, false).notified(), "{action}");
    }
    for wait in [
        PendingWait::new(ID1, "rerun", true),
        PendingWait::new(ID3, "judge_test", true),
        PendingWait::new("p1/904/merge_wait", "merge", false),
    ] {
        assert!(!wait.notified(), "{wait:?}");
    }
}
