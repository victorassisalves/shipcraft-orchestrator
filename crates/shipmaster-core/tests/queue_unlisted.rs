//! Item 135: unlisted entries cannot acquire permission to start, even by retry.
use shipmaster_core::*;

#[test]
fn an_unlisted_entry_never_starts() {
    let row = JournalRow::End(AttemptEnd::new(
        AttemptKey::new("903", Phase::Green, 1),
        Timestamp::from_unix_millis(1),
        AttemptResult::Failed,
    ));
    let facts = ProjectFacts::new("p1")
        .with_item(ItemFacts::new("901").with_areas(Areas::named(&["a"])))
        .with_item(ItemFacts::new("902").with_areas(Areas::named(&["b"])))
        .with_item(
            ItemFacts::new("903")
                .with_worktree()
                .with_branch()
                .with_rows(&[row])
                .with_retry(Timestamp::from_unix_millis(2))
                .with_areas(Areas::named(&["c"])),
        )
        .with_item(
            ItemFacts::new("904")
                .with_worktree()
                .with_branch()
                .with_rows(&[JournalRow::End(AttemptEnd::new(
                    AttemptKey::new("904", Phase::Red, 1),
                    Timestamp::from_unix_millis(1),
                    AttemptResult::Ok,
                ))])
                .with_areas(Areas::named(&["d"])),
        );
    let listed = [QueueEntry::new("p1", "901", QueueList::Now)];
    let projects = [QueueProject::new("p1", 8)];
    let limits = QueueLimits::new(8, 2, 1);
    let base = plan_queue(
        &listed,
        &projects,
        std::slice::from_ref(&facts),
        &limits,
        &[],
    );
    let mut entries = listed.to_vec();
    entries.extend(["902", "903", "904"].map(|id| QueueEntry::new("p1", id, QueueList::Unlisted)));
    let with = plan_queue(&entries, &projects, &[facts], &limits, &[]);
    assert_eq!(with.starts(), base.starts());
    assert_eq!(with.in_progress(), base.in_progress());
    assert_eq!(with.entries()[0], base.entries()[0]);
    for entry in &with.entries()[1..] {
        assert_eq!(entry.state(), &EntryState::Waits(WaitReason::NotListed));
    }
    assert_eq!(
        wait_reason_text(&WaitReason::NotListed).as_deref(),
        Some("waits: not in the queue file")
    );
}
