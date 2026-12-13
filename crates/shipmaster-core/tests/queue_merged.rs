//! Item 065: a merge is a fact independent of a kept branch.
use AttemptResult as AR;
use EntryState::{Done, Running, WaitsForPerson};
use PersonReason as PR;
use Phase::{Fix, Green, Red};
use shipmaster_core::*;
fn a(names: &[&str]) -> Areas {
    Areas::named(names)
}
fn now(p: &str, i: &str) -> QueueEntry {
    QueueEntry::new(p, i, QueueList::Now)
}

fn item(i: &str, names: &[&str]) -> ItemFacts {
    ItemFacts::new(i).with_areas(a(names))
}

fn facts(p: &str, items: Vec<ItemFacts>) -> ProjectFacts {
    items
        .into_iter()
        .fold(ProjectFacts::new(p), ProjectFacts::with_item)
}

fn s(i: &str, phase: Phase, n: u32) -> JournalRow {
    JournalRow::Start(AttemptStart::new(
        AttemptKey::new(i, phase, n),
        &Role {
            agent: "codex".into(),
            model: None,
            effort: None,
        },
        Timestamp::from_unix_millis(1),
        "none",
    ))
}

fn e(i: &str, phase: Phase, n: u32, result: AR) -> JournalRow {
    JournalRow::End(AttemptEnd::new(
        AttemptKey::new(i, phase, n),
        Timestamp::from_unix_millis(2),
        result,
    ))
}

fn rows(id: &str, phase: Phase, result: AR) -> Vec<JournalRow> {
    vec![s(id, phase, 1), e(id, phase, 1, result)]
}
fn check(ids: &[&str], fs: &[ProjectFacts], states: &[EntryState]) {
    let entries: Vec<_> = ids.iter().map(|id| now("p1", id)).collect();
    let plan = plan_queue(
        &entries,
        &[QueueProject::new("p1", 20)],
        fs,
        &QueueLimits::new(20, 20, 20),
        &[],
    );
    let want: Vec<_> = entries
        .into_iter()
        .zip(states.iter().cloned())
        .map(|(e, s)| PlannedEntry::new(e, s))
        .collect();
    assert_eq!(plan.entries(), want);
    assert!(plan.starts().is_empty());
}
#[test]
fn merged_item_without_worktree_is_done() {
    let fs = facts(
        "p1",
        vec![
            item("901", &[])
                .with_rows(&rows("901", Green, AR::Ok))
                .with_merged(),
            item("902", &[])
                .with_rows(&rows("902", Fix, AR::Ok))
                .with_merged(),
            item("903", &[]).with_merged(),
            item("904", &[])
                .with_rows(&rows("904", Red, AR::Ok))
                .with_branch()
                .with_merged(),
            item("905", &[]).with_rows(&rows("905", Green, AR::Ok)),
            item("906", &[])
                .with_rows(&rows("906", Green, AR::Refused))
                .with_merged(),
            item("907", &[])
                .with_rows(&rows("907", Fix, AR::WrongTest))
                .with_branch()
                .with_merged(),
        ],
    );
    check(
        &["901", "902", "903", "904", "905", "906", "907"],
        &[fs],
        &[
            Done,
            Done,
            Done,
            Done,
            WaitsForPerson(PR::OkEnd(Green)),
            Done,
            Done,
        ],
    );
}
#[test]
fn merged_item_with_worktree_lock_or_old_layout_keeps_todays_rules() {
    check(
        &["901", "902", "903", "904"],
        &[facts(
            "p1",
            vec![
                item("901", &[])
                    .with_rows(&rows("901", Green, AR::Ok))
                    .with_worktree()
                    .with_merged(),
                item("902", &[]).with_worktree().with_merged(),
                item("903", &[]).with_item_lock().with_merged(),
                item("904", &[]).with_old_layout().with_merged(),
            ],
        )],
        &[
            WaitsForPerson(PR::OkEnd(Green)),
            WaitsForPerson(PR::NoRows),
            Running,
            WaitsForPerson(PR::OldLayout),
        ],
    );
    check(
        &["906", "907"],
        &[
            facts(
                "p1",
                vec![
                    item("906", &[]).with_rows(&rows("906", Green, AR::Ok)),
                    item("907", &[]).with_merged(),
                ],
            ),
            facts(
                "p1",
                vec![
                    item("906", &[]).with_merged(),
                    item("907", &[]).with_rows(&rows("907", Green, AR::Ok)),
                ],
            ),
        ],
        &[WaitsForPerson(PR::OkEnd(Green)), Done],
    );
}
