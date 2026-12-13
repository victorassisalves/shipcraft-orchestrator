use shipmaster_core::{Caps, DEFAULT_CAPS, Notice, NoticeKind, Sha};

#[test] // Criterion 1: plain-data control.
fn default_caps_and_notice_keep_the_closed_facts() {
    assert_eq!(DEFAULT_CAPS, Caps { ci: 2, review: 2 });
    for (kind, name) in [
        (NoticeKind::CiCap, "ci-cap"),
        (NoticeKind::ReviewCap, "review-cap"),
        (NoticeKind::MergeWait, "merge-wait"),
        (NoticeKind::MergeTimeout, "merge-timeout"),
    ] {
        assert_eq!(kind.name(), name);
    }
    let h = Sha::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap();
    let u = "https://github.com/victorassisalves/shipcraft-orchestrator/pull/13";
    let n = Notice::new(NoticeKind::MergeWait, "002", 13, u, h);
    assert_eq!(n.kind(), NoticeKind::MergeWait);
    assert_eq!(n.item(), "002");
    assert_eq!(n.number(), 13);
    assert_eq!(n.url(), u);
    assert_eq!(n.head(), h);
    assert_eq!(n, Notice::new(NoticeKind::MergeWait, "002", 13, u, h));
    assert_ne!(n, Notice::new(NoticeKind::MergeTimeout, "002", 13, u, h));
}
