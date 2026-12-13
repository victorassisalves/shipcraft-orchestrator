//! Item 069: a retry changes only the person's rerun gates.
use AttemptResult as AR;
use EntryState::{CanStart, Running, Waits, WaitsForPerson};
use PersonReason as PR;
use Phase::{Green, Red};
use StartKind::{Fresh, Resume};
use WaitReason as WR;
use shipmaster_core::*;
fn at() -> Timestamp {
    Timestamp::parse("2026-01-05T11:00:00.000Z").unwrap()
}
fn row(i: &str, p: Phase, n: u32, result: AR) -> Vec<JournalRow> {
    let key = AttemptKey::new(i, p, n);
    vec![
        JournalRow::Start(AttemptStart::new(
            key.clone(),
            &Role {
                agent: "codex".into(),
                model: None,
                effort: None,
            },
            Timestamp::parse("2026-01-05T10:00:00.000Z").unwrap(),
            "none",
        )),
        JournalRow::End(AttemptEnd::new(
            key,
            Timestamp::parse("2026-01-05T10:05:00.000Z").unwrap(),
            result,
        )),
    ]
}
fn item(i: &str) -> ItemFacts {
    let ar = Areas::named(&[&format!("a{i}")]);
    ItemFacts::new(i)
        .with_areas(ar.clone())
        .with_recorded_areas(ar)
}
fn plan(items: Vec<ItemFacts>, next: &[&str], started: &[StartedHere]) -> QueuePlan {
    let es: Vec<_> = items
        .iter()
        .map(|i| {
            QueueEntry::new(
                "p1",
                i.id(),
                if next.contains(&i.id()) {
                    QueueList::Next
                } else {
                    QueueList::Now
                },
            )
        })
        .collect();
    let facts = items
        .into_iter()
        .fold(ProjectFacts::new("p1"), ProjectFacts::with_item);
    plan_queue(
        &es,
        &[QueueProject::new("p1", 9)],
        &[facts],
        &QueueLimits::new(9, 2, 1),
        started,
    )
}
fn ordinary() -> Vec<ItemFacts> {
    let mut ok = row("903", Red, 1, AR::Ok);
    ok.extend(row("903", Green, 1, AR::Ok));
    let mut interrupts = row("904", Green, 1, AR::Interrupted);
    interrupts.extend(row("904", Green, 2, AR::Interrupted));
    vec![
        item("901")
            .with_worktree()
            .with_rows(&row("901", Red, 1, AR::Refused)),
        item("902")
            .with_worktree()
            .with_rows(&row("902", Green, 1, AR::Failed)),
        item("903").with_worktree().with_rows(&ok),
        item("904").with_worktree().with_rows(&interrupts),
        item("905").with_worktree(),
        item("906").with_rows(&row("906", Red, 1, AR::Refused)),
    ]
}
#[test]
fn retry_never_passes_a_wrong_test_a_kept_branch_or_the_later_waits() {
    let cases = [
        (
            item("901")
                .with_worktree()
                .with_rows(&row("901", Green, 1, AR::WrongTest)),
            vec![],
            WaitsForPerson(PR::WrongTest(Green)),
        ),
        (
            item("902")
                .with_branch()
                .with_rows(&row("902", Red, 1, AR::Refused)),
            vec![],
            WaitsForPerson(PR::BranchExists),
        ),
        (
            item("903")
                .with_old_layout()
                .with_rows(&row("903", Green, 1, AR::Ok)),
            vec![],
            WaitsForPerson(PR::OldLayout),
        ),
        (
            item("904")
                .with_worktree()
                .with_rows(&row("904", Red, 1, AR::Refused)),
            vec!["904"],
            Waits(WR::NotInNow),
        ),
    ];
    for (i, next, state) in cases {
        assert_eq!(
            plan(vec![i.with_retry(at())], &next, &[]).entries()[0].state(),
            &state
        );
    }
    let shared = Areas::named(&["shared"]);
    let p = plan(
        vec![
            item("905")
                .with_worktree()
                .with_rows(&row("905", Red, 1, AR::Refused))
                .with_areas(shared.clone())
                .with_recorded_areas(shared.clone())
                .with_retry(at()),
            item("906")
                .with_worktree()
                .with_item_lock()
                .with_areas(shared.clone())
                .with_recorded_areas(shared),
        ],
        &[],
        &[],
    );
    assert_eq!(
        p.entries()[0].state(),
        &Waits(WR::AreaHeld {
            holder: "906".into(),
            area: "shared".into()
        })
    );
    assert_eq!(p.entries()[1].state(), &Running);
}
#[test]
fn without_an_answer_the_person_waits_stay() {
    let p = plan(ordinary(), &[], &[]);
    let reasons = [
        PR::Refused(Red),
        PR::Failed(Green),
        PR::OkEnd(Green),
        PR::TwoInterrupts(Green),
        PR::NoRows,
        PR::Refused(Red),
    ];
    for (e, r) in p.entries().iter().zip(reasons) {
        assert_eq!(e.state(), &WaitsForPerson(r));
    }
    assert!(p.starts().is_empty());
}
#[test]
fn retry_starts_an_item_a_person_would_otherwise_have_to_rerun() {
    let p = plan(
        ordinary().into_iter().map(|i| i.with_retry(at())).collect(),
        &[],
        &[],
    );
    for (n, e) in p.entries().iter().enumerate() {
        assert_eq!(e.state(), &CanStart(if n == 5 { Fresh } else { Resume }));
    }
    assert_eq!(
        p.starts().iter().map(QueueStart::item).collect::<Vec<_>>(),
        ["901", "902", "903", "904", "905", "906"]
    );
}
#[test]
fn a_start_older_than_the_retry_no_longer_holds_the_item() {
    let start = StartedHere::new(
        QueueStart::new("p1", "901", Resume, Areas::named(&["a901"])),
        false,
    );
    let old = start
        .clone()
        .with_at(Timestamp::from_unix_millis(at().unix_millis() - 1));
    for (starts, want) in [
        (vec![start.clone()], Waits(WR::StartedAlready)),
        (vec![old.clone()], CanStart(Resume)),
        (vec![start.clone().with_at(at())], Waits(WR::StartedAlready)),
        (
            vec![
                old,
                start
                    .clone()
                    .with_at(Timestamp::parse("2026-01-05T11:01:00.000Z").unwrap()),
            ],
            Waits(WR::StartedAlready),
        ),
    ] {
        assert_eq!(
            plan(vec![ordinary().remove(0).with_retry(at())], &[], &starts).entries()[0].state(),
            &want
        );
    }
    assert_eq!(
        plan(
            vec![ordinary().remove(0)],
            &[],
            &[start.with_at(Timestamp::parse("2026-01-05T10:00:00.000Z").unwrap())]
        )
        .entries()[0]
            .state(),
        &WaitsForPerson(PR::Refused(Red))
    );
}
