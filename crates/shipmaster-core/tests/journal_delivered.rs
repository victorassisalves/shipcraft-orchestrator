//! Item 133: delivery is journal order, independent of timestamps and attempt results.
use shipmaster_core::*;
fn at() -> Timestamp {
    Timestamp::parse("2026-12-16T12:00:00.000Z").unwrap()
}
fn closed(id: &str, reference: &str) -> ClosedRow {
    ClosedRow::new(id, at(), ClosedSource::ShipcraftReport, reference).unwrap()
}
fn merged() -> MergeRow {
    let sha = Sha::parse(&"b".repeat(40)).unwrap();
    MergeRow::new("901", at(), 21, sha, sha, "item/901-w", None)
}
fn start(id: &str, phase: Phase) -> JournalRow {
    JournalRow::Start(AttemptStart::new(
        AttemptKey::new(id, phase, 1),
        &Role {
            agent: "codex".into(),
            model: None,
            effort: None,
        },
        at(),
        "none",
    ))
}
fn end(id: &str) -> JournalRow {
    JournalRow::End(AttemptEnd::new(
        AttemptKey::new(id, Phase::Green, 1),
        at(),
        AttemptResult::Refused,
    ))
}
fn read(rows: Vec<JournalRow>) -> JournalRead {
    JournalRead::new("journal", rows, vec![])
}
#[test]
fn a_counting_merge_wins_then_the_last_counting_closure() {
    assert_eq!(read(vec![]).delivered("901"), None);
    let c = closed("901", "first");
    let last = closed("901", "last");
    let m = merged();
    for rows in [vec![], vec![start("901", Phase::Green), end("901")]] {
        let n = rows.len();
        let j = read(rows).with_closures(vec![(n, c.clone())]);
        assert_eq!(j.delivered("901"), Some(Delivered::Closed(&c)));
        assert_eq!(j.delivered("other"), None);
    }
    let j = read(vec![]).with_closures(vec![(0, c.clone()), (0, last.clone())]);
    assert_eq!(j.closures(), [(0, c.clone()), (0, last.clone())]);
    assert_eq!(j.delivered("901"), Some(Delivered::Closed(&last)));
    // Distinct row positions exercise both orders without relying on wall time.
    for (mi, ci) in [(0, 1), (1, 0)] {
        let j = read(vec![start("other", Phase::Green)])
            .with_merges(vec![(mi, m.clone())])
            .with_closures(vec![(ci, c.clone())]);
        assert_eq!(j.delivered("901"), Some(Delivered::Merged(&m)));
    }
}
#[test]
fn a_later_attempt_cancels_a_closure_and_a_draft_does_not() {
    let c = closed("901", "first");
    for row in [start("901", Phase::Green), end("901")] {
        let j = read(vec![row]).with_closures(vec![(0, c.clone())]);
        assert_eq!(j.delivered("901"), None);
    }
    for row in [start("901", Phase::Draft), start("other", Phase::Green)] {
        let j = read(vec![row]).with_closures(vec![(0, c.clone())]);
        assert_eq!(j.delivered("901"), Some(Delivered::Closed(&c)));
    }
    let last = closed("901", "again");
    let j = read(vec![start("901", Phase::Green), end("901")])
        .with_closures(vec![(0, c), (2, last.clone())]);
    assert_eq!(j.delivered("901"), Some(Delivered::Closed(&last)));
}
#[test]
fn a_closed_row_takes_only_a_valid_reference() {
    for (source, refs) in [
        (
            ClosedSource::ShipcraftReport,
            vec!["a".into(), "A0-_".repeat(16)],
        ),
        (ClosedSource::Pr, vec!["1".into(), "999999999".into()]),
    ] {
        for reference in refs {
            let row = ClosedRow::new("901", at(), source, &reference).unwrap();
            assert_eq!(row.item(), "901");
            assert_eq!(row.at(), at());
            assert_eq!(row.by(), "migration");
            assert_eq!(row.source(), source);
            assert_eq!(row.reference(), reference);
        }
    }
    for (source, refs) in [
        (
            ClosedSource::ShipcraftReport,
            vec!["".into(), "a".repeat(65), "a/b".into(), "é".into()],
        ),
        (
            ClosedSource::Pr,
            vec![
                "".into(),
                "0".into(),
                "021".into(),
                "#21".into(),
                "1234567890".into(),
                "١".into(),
            ],
        ),
    ] {
        for reference in refs {
            assert_eq!(
                ClosedRow::new("901", at(), source, &reference),
                None,
                "{source:?} {reference:?}"
            );
        }
    }
    for (name, source) in [
        ("shipcraft-report", ClosedSource::ShipcraftReport),
        ("pr", ClosedSource::Pr),
    ] {
        assert_eq!(source.name(), name);
        assert_eq!(ClosedSource::parse(name), Some(source));
    }
    for name in ["", "PR", "pr ", "Shipcraft-report", "other"] {
        assert_eq!(ClosedSource::parse(name), None);
    }
}
