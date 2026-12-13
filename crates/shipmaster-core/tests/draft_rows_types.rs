use shipmaster_core::*;

#[test] // 1
fn draft_names_and_join_builders_preserve_all_fields() {
    assert_eq!(Phase::Draft.name(), "draft");
    assert_eq!(Phase::parse("draft"), Some(Phase::Draft));
    for name in ["Draft", "drafts"] {
        assert_eq!(Phase::parse(name), None);
    }
    for phase in [Phase::Red, Phase::Green, Phase::Fix] {
        assert_eq!(Phase::parse(phase.name()), Some(phase));
    }
    for (outcome, name) in [
        (JoinOutcome::Laid, "laid"),
        (JoinOutcome::Skipped, "skipped"),
        (JoinOutcome::NotStarted, "not_started"),
        (JoinOutcome::Stopped, "stopped"),
        (JoinOutcome::ApplyFailed, "apply_failed"),
    ] {
        assert_eq!(outcome.name(), name);
        assert_eq!(JoinOutcome::parse(name), Some(outcome));
    }
    for name in ["Laid", "not-started", ""] {
        assert_eq!(JoinOutcome::parse(name), None);
    }
    let j = DraftJoin::new(JoinOutcome::Laid);
    assert_eq!(
        (
            j.laid(),
            j.conflicts(),
            j.left_out(),
            j.reason(),
            j.readings()
        ),
        (0, 0, 0, None, None)
    );
    let j = j
        .with_counts(2, 1, 3)
        .with_reason("r")
        .with_readings("/c/readings-1.md");
    assert_eq!(
        (
            j.outcome(),
            j.laid(),
            j.conflicts(),
            j.left_out(),
            j.reason(),
            j.readings()
        ),
        (
            JoinOutcome::Laid,
            2,
            1,
            3,
            Some("r"),
            Some("/c/readings-1.md")
        )
    );
    let end = AttemptEnd::new(
        AttemptKey::new("002", Phase::Draft, 1),
        Timestamp::from_unix_millis(1),
        AttemptResult::Ok,
    );
    assert_eq!(end.join(), None);
    let end = end.with_join(j.clone());
    assert_eq!(end.join(), Some(&j));
    assert_eq!(
        end.with_session(&SessionEnd::new(Some(0), false)).join(),
        Some(&j)
    );
}
