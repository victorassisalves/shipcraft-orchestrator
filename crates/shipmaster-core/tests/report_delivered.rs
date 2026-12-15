//! Item 135: report item membership and delivery use journal facts.
include!("../../shipmaster-cli/tests/fixtures/me.rs");
use shipmaster_core::*;
use std::path::{Path, PathBuf};
fn t() -> Timestamp {
    Timestamp::from_unix_millis(1)
}
fn merge(id: &str) -> MergeRow {
    let sha = Sha::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap();
    MergeRow::new(id, t(), 7, sha, sha, &format!("item/{id}-w"), None)
}
fn close(id: &str) -> ClosedRow {
    ClosedRow::new(id, t(), ClosedSource::Pr, "7").unwrap()
}
fn end(id: &str, phase: Phase) -> JournalRow {
    JournalRow::End(AttemptEnd::new(
        AttemptKey::new(id, phase, 1),
        t(),
        AttemptResult::Ok,
    ))
}
struct Read(JournalRead);
impl JournalReader for Read {
    fn read(&self, _: &Path) -> Result<Option<JournalRead>, ToolError> {
        Ok(Some(self.0.clone()))
    }
}
struct Dirs;
impl VcsDirs for Dirs {
    fn common_dir(&self) -> Result<PathBuf, ToolError> {
        Ok("/r/.git".into())
    }
    fn git_dir(&self) -> Result<PathBuf, ToolError> {
        panic!("report uses the common dir")
    }
}
fn item_ids(n: &Numbers) -> Vec<&str> {
    n.items().iter().map(ItemNumbers::item).collect()
}
fn unknown(read: &JournalRead, why: &str) {
    let err = journal_numbers("/r", Some("999"), &Dirs, &Read(read.clone())).unwrap_err();
    assert_eq!(
        err.to_string(),
        format!(
            "{me} refused: no attempt of item 999 in /j\nWhy: {why}\nNext: give an item id as the journal writes it, or start that item with {me} run",
            me = me!()
        )
    );
}
#[test]
fn the_report_lists_every_item_the_journal_knows() {
    // Attempts remain first, even when their first delivery precedes every attempt.
    // At one row position, a merge precedes a closing; neither list alone determines order.
    let read = JournalRead::new(
        "/j",
        vec![end("902", Phase::Green), end("901", Phase::Red)],
        vec![],
    )
    .with_merges(vec![
        (0, merge("904")),
        (1, merge("906")),
        (2, merge("901")),
        (2, merge("a-b")),
    ])
    .with_closures(vec![
        (0, close("903")),
        (1, close("905")),
        (2, close("904")),
    ]);
    let all = Numbers::of(&read, None);
    assert_eq!(
        item_ids(&all),
        ["902", "901", "904", "903", "906", "905", "a-b"]
    );
    assert!(all.to_string().contains(concat!(
        me!(),
        " report: items 7, attempts 2, skipped lines none"
    )));
    let only = journal_numbers("/r", Some("904"), &Dirs, &Read(read.clone())).unwrap();
    assert_eq!(item_ids(&only), ["904"]);
    let item = &only.items()[0];
    assert!(item.attempts().is_empty());
    assert!(item.phases().is_empty());
    assert!(item.rounds().is_empty());
    assert!(item.locks().is_empty());
    assert_eq!(item.total().attempts(), 0);
    let expected = concat!(
        "item 904: red attempts 0, green attempts 0, fix attempts 0; ",
        me!(),
        " fix rounds: ci 0, review 0\n  locks ",
        me!(),
        " recorded: none\n  total: attempts 0 (); attempt time unknown for 0 of 0 attempts; cost unknown for 0 of 0 attempts; tokens none reported\n  human minutes: not measured"
    );
    let text = only.to_string();
    let block = text
        .split("\nitem 904:")
        .nth(1)
        .unwrap()
        .split("\nnot measured:")
        .next()
        .unwrap();
    assert_eq!(format!("item 904:{block}"), expected);
    let closed_only = journal_numbers("/r", Some("903"), &Dirs, &Read(read.clone())).unwrap();
    assert_eq!(item_ids(&closed_only), ["903"]);
    for delivery in [
        Ok(Some(DeliveryRead::new(vec![], vec![], vec![]))),
        Err(ToolError::Missing {
            program: "shipcraft".into(),
        }),
    ] {
        let measured = all.clone().with_delivery(delivery);
        let joined = measured.delivery().unwrap().items();
        assert_eq!(
            joined.iter().map(ItemDelivery::item).collect::<Vec<_>>(),
            item_ids(&all)
        );
    }
    let measured = only.with_delivery(Ok(Some(DeliveryRead::new(vec![], vec![], vec![]))));
    assert_eq!(
        measured.delivery().unwrap().items()[0].not_measured(),
        Some("shipmaster recorded no lock for this item")
    );
    unknown(&read, "the journal holds attempts of items 902, 901");
    let deliveries = JournalRead::new("/j", vec![], vec![])
        .with_merges(vec![(0, merge("904"))])
        .with_closures(vec![(0, close("903"))]);
    unknown(&deliveries, "the journal holds no attempt");
    // A no-attempt delivery counts among items without a draft, not in medians.
    let draft = JournalRead::new(
        "/j",
        vec![
            JournalRow::End(
                AttemptEnd::new(
                    AttemptKey::new("901", Phase::Draft, 1),
                    t(),
                    AttemptResult::Ok,
                )
                .with_join(DraftJoin::new(JoinOutcome::NotStarted)),
            ),
            end("902", Phase::Red),
        ],
        vec![],
    );
    let baseline = Numbers::of(&draft, None).to_string();
    let with_delivery = Numbers::of(&draft.with_merges(vec![(0, merge("904"))]), None).to_string();
    assert!(with_delivery.contains("whose draft did not start 1, with no draft 2"));
    let medians = |s: &str| {
        s.lines()
            .filter(|l| l.starts_with("draft trial:") && l.contains("median"))
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    assert_eq!(medians(&with_delivery), medians(&baseline));
}
#[test]
fn delivered_is_the_journals_fold() {
    for (merges, closures, later, expected) in [
        (true, false, false, Some("merged")),
        (false, true, false, Some("closed")),
        (true, true, false, Some("merged")),
        (false, false, false, None),
        (true, false, true, None),
        (false, true, true, None),
    ] {
        let mut rows = vec![end("901", Phase::Green)];
        if later {
            rows.push(end("901", Phase::Red));
        }
        // Draft rows after delivery never cancel it.
        rows.push(end("901", Phase::Draft));
        let read = JournalRead::new("/j", rows, vec![])
            .with_merges(if merges {
                vec![(1, merge("901"))]
            } else {
                vec![]
            })
            .with_closures(if closures {
                vec![(1, close("901"))]
            } else {
                vec![]
            });
        assert_eq!(
            Numbers::of(&read, None).items()[0].delivered(),
            expected,
            "merge={merges}, close={closures}, later={later}"
        );
    }
}
