include!("../../shipmaster-cli/tests/fixtures/me.rs");

use AttemptResult::{Failed, Interrupted, Ok as EndOk, Refused, WrongTest};
use JoinOutcome::*;
use JournalRow::{End as E, Start as S};
use Phase::*;
use shipmaster_core::*;

fn m(x: u64) -> Timestamp {
    Timestamp::from_unix_millis(1_796_000_000_000 + x * 60_000)
}
fn ms(x: u64) -> Timestamp {
    Timestamp::from_unix_millis(1_796_000_000_000 + x * 1000)
}
fn role(phase: Phase) -> Role {
    Role {
        agent: if phase == Red { "codex" } else { "claude" }.into(),
        model: None,
        effort: None,
    }
}
fn s(item: &str, phase: Phase, n: u32, x: u64) -> AttemptStart {
    AttemptStart::new(AttemptKey::new(item, phase, n), &role(phase), m(x), "none")
}
fn e(item: &str, phase: Phase, n: u32, x: u64, result: AttemptResult) -> AttemptEnd {
    AttemptEnd::new(AttemptKey::new(item, phase, n), m(x), result)
}
fn lines(text: &str, prefix: &str) -> Vec<String> {
    text.lines()
        .filter(|l| l.starts_with(prefix))
        .map(str::to_owned)
        .collect()
}
fn text(rows: Vec<JournalRow>, filter: Option<&str>) -> String {
    Numbers::of(&JournalRead::new("/j", rows, vec![]), filter).to_string()
}
fn j() -> Vec<JournalRow> {
    vec![
        S(s("a", Draft, 1, 0)),
        S(s("a", Red, 1, 1)),
        E(e("a", Red, 1, 9, EndOk)),
        E(e("a", Draft, 1, 10, EndOk).with_join(DraftJoin::new(Laid).with_counts(2, 1, 3))),
        S(s("a", Green, 1, 10).with_lock("L1")),
        E(e("a", Green, 1, 14, EndOk)),
        S(s("b", Draft, 1, 0)),
        S(s("b", Red, 1, 1)),
        E(e("b", Red, 1, 6, EndOk)),
        E(e("b", Draft, 1, 9, Failed)
            .with_join(DraftJoin::new(Skipped).with_reason("the draft session ended: exit 1"))),
        S(s("b", Green, 1, 9).with_lock("L2")),
        E(e("b", Green, 1, 12, WrongTest)),
        S(s("b", Red, 2, 12).with_repair(None)),
        E(e("b", Red, 2, 15, EndOk)),
        S(s("b", Green, 2, 15).with_lock("L2")),
        E(e("b", Green, 2, 20, EndOk)),
        S(s("c", Draft, 1, 0)),
        E(e("c", Draft, 1, 0, Failed)
            .with_join(DraftJoin::new(NotStarted).with_reason("x already exists"))),
        S(s("c", Red, 1, 1)),
        E(e("c", Red, 1, 6, EndOk)),
        S(s("c", Green, 1, 6)),
        E(e("c", Green, 1, 10, EndOk)),
        S(s("d", Red, 1, 0)),
        E(e("d", Red, 1, 7, EndOk)),
        S(s("d", Green, 1, 7)),
        E(e("d", Green, 1, 11, EndOk)),
        S(s("e", Red, 1, 0)),
        E(e("e", Red, 1, 2, Refused)),
        S(s("e", Red, 2, 3)),
        E(e("e", Red, 2, 9, EndOk)),
        S(s("e", Green, 1, 9)),
        E(e("e", Green, 1, 12, EndOk)),
    ]
}
const A: &str = "  draft: laid; join time 1m 00s; laid 2, conflicts 1, left out 3; GREEN sessions for the lock after the join 1; first GREEN after the join ok; repair REDs after the join 0; critical path 13m 00s";
const B: &str = "  draft: skipped (the draft session ended: exit 1); join time 3m 00s; laid 0, conflicts 0, left out 0; GREEN sessions for the lock after the join 2; first GREEN after the join wrong_test; repair REDs after the join 1; critical path 19m 00s";
const C: &str = "  draft: not_started (x already exists)";
const TRIAL: [&str; 9] = [
    "draft trial: items with a started draft 2, whose draft did not start 1, with no draft 2",
    "draft trial: started drafts by join outcome: laid 1, skipped 1, apply_failed 0, stopped 0, open or no join facts 0",
    "draft trial: join time median 2m 00s over 2 items",
    "draft trial: critical path median 16m 00s over 2 items with a started draft, 11m 30s over 2 items with no draft",
    "draft trial: RED attempt time median 5m 00s over 3 attempts of items with a started draft, 6m 00s over 3 attempts of items with no draft",
    "draft trial: RED attempts refused or failed 0 of 3 of items with a started draft, 1 of 3 of items with no draft",
    "draft trial: items with a started draft that needed more after the join 1; repair REDs after the join 1",
    "draft trial: tokens per item are each item's total line, which counts its draft attempts",
    concat!(
        "draft trial: not measured: locked cases failing at the join (",
        me!(),
        " runs no suite there; the GREEN sessions for the lock after the join stand for it), and escapes (no row links a fix item to the item it fixes; count by hand the fix items whose Fixes release: shipped a drafted item)"
    ),
];
fn includes(text: &str, expected: &[&str]) {
    let actual = lines(text, "draft trial:");
    for line in expected {
        assert!(
            actual.iter().any(|a| a == line),
            "missing {line}\nin {text}"
        );
    }
}

#[test] // 1
fn draft_lines_phases_and_positions() {
    let read = JournalRead::new("/j", j(), vec![]);
    let numbers = Numbers::of(&read, None);
    let t = numbers.to_string();
    assert_eq!(lines(&t, "  draft:"), [A, B, C]);
    let all: Vec<_> = t.lines().collect();
    for (index, line) in all.iter().enumerate() {
        if line.starts_with("  draft:") {
            assert_eq!(all[index - 1], "  human minutes: not measured");
            assert!(
                all[index + 1].starts_with("item ") || all[index + 1].starts_with("draft trial:")
            );
        }
    }
    let human: Vec<_> = all
        .iter()
        .enumerate()
        .filter(|(_, l)| **l == "  human minutes: not measured")
        .map(|(i, _)| i)
        .collect();
    assert_eq!(human.len(), 5);
    for i in &human[3..] {
        assert!(all[i + 1].starts_with("item ") || all[i + 1].starts_with("draft trial:"));
    }
    assert_eq!(lines(&t, "  phase draft: attempts 1 (").len(), 3);
    assert_eq!(lines(&t, "  phase draft:").len(), 3);
    assert_eq!(
        lines(&t, "  draft 1: claude; ok; attempt time 10m 00s;").len(),
        1
    );
    for (id, expected) in [("a", vec![Red, Green, Draft]), ("d", vec![Red, Green])] {
        let item = numbers.items().iter().find(|i| i.item() == id).unwrap();
        assert_eq!(
            item.phases().iter().map(|p| p.0).collect::<Vec<_>>(),
            expected
        );
    }
    assert_eq!(
        all[1],
        concat!(me!(), " report: items 5, attempts 16, skipped lines none")
    );
    assert!(!t.ends_with('\n'));
}
#[test] // 2
fn trial_lines_are_exact_and_precede_measurement_limits() {
    let t = text(j(), None);
    assert_eq!(lines(&t, "draft trial:"), TRIAL);
    assert!(t.contains(&format!(
        "  human minutes: not measured\n{}\nnot measured:",
        TRIAL.join("\n")
    )));
    assert_eq!(lines(&t, "not measured:").len(), 8);
}
#[test] // 3
fn no_draft_and_item_filters() {
    let rows = j()
        .into_iter()
        .filter(|r| r.key().phase() != Draft)
        .collect();
    let n = Numbers::of(&JournalRead::new("/j", rows, vec![]), None);
    for t in [n.to_string(), text(j(), Some("d"))] {
        for prefix in ["  draft:", "  phase draft:", "draft trial:"] {
            assert!(lines(&t, prefix).is_empty());
        }
    }
    assert_eq!(
        n.items()[0]
            .phases()
            .iter()
            .map(|p| p.0)
            .collect::<Vec<_>>(),
        [Red, Green]
    );
    let t = text(j(), Some("c"));
    assert_eq!(lines(&t, "  draft:"), [C]);
    let mut expected = vec![
        "draft trial: items with a started draft 0, whose draft did not start 1, with no draft 0",
        "draft trial: started drafts by join outcome: laid 0, skipped 0, apply_failed 0, stopped 0, open or no join facts 0",
        "draft trial: join time median unknown over 0 items",
        "draft trial: critical path median unknown over 0 items with a started draft, unknown over 0 items with no draft",
        "draft trial: RED attempt time median unknown over 0 attempts of items with a started draft, unknown over 0 attempts of items with no draft",
        "draft trial: RED attempts refused or failed 0 of 0 of items with a started draft, 0 of 0 of items with no draft",
        "draft trial: items with a started draft that needed more after the join 0; repair REDs after the join 0",
    ];
    expected.extend_from_slice(&TRIAL[7..]);
    assert_eq!(lines(&t, "draft trial:"), expected);
}
#[test] // 4
fn refused_first_green_needs_more_and_has_unknown_critical_path() {
    let mut rows = j();
    rows.extend([
        S(s("g", Draft, 1, 0)),
        S(s("g", Red, 1, 1)),
        E(e("g", Red, 1, 5, EndOk)),
        E(e("g", Draft, 1, 6, EndOk).with_join(DraftJoin::new(Laid).with_counts(1, 0, 1))),
        S(s("g", Green, 1, 6).with_lock("L3")),
        E(e("g", Green, 1, 9, Refused)),
    ]);
    let t = text(rows, None);
    assert_eq!(
        lines(&t, "  draft:"),
        [
            A,
            B,
            C,
            "  draft: laid; join time 1m 00s; laid 1, conflicts 0, left out 1; GREEN sessions for the lock after the join 1; first GREEN after the join refused; repair REDs after the join 0; critical path unknown"
        ]
    );
    includes(
        &t,
        &[
            "draft trial: items with a started draft 3, whose draft did not start 1, with no draft 2",
            "draft trial: started drafts by join outcome: laid 2, skipped 1, apply_failed 0, stopped 0, open or no join facts 0",
            "draft trial: join time median 1m 00s over 3 items",
            TRIAL[3],
            "draft trial: items with a started draft that needed more after the join 2; repair REDs after the join 1",
        ],
    );
}
#[test] // 5
fn open_draft_resume_close_and_open_green() {
    for closed in [false, true] {
        let mut rows = vec![
            S(s("f", Draft, 1, 0)),
            S(s("f", Red, 1, 1)),
            E(e("f", Red, 1, 4, EndOk)),
        ];
        if closed {
            rows.push(E(e("f", Draft, 1, 5, Interrupted)));
        }
        let t = text(rows, None);
        let outcome = if closed { "no join facts" } else { "open" };
        assert_eq!(
            lines(&t, "  draft:"),
            [format!(
                "  draft: {outcome}; join time unknown; laid 0, conflicts 0, left out 0; GREEN sessions for the lock after the join 0; first GREEN after the join none; repair REDs after the join 0; critical path unknown"
            )]
        );
        includes(
            &t,
            &[
                "draft trial: items with a started draft 1, whose draft did not start 0, with no draft 0",
                "draft trial: started drafts by join outcome: laid 0, skipped 0, apply_failed 0, stopped 0, open or no join facts 1",
            ],
        );
    }
    let t = text(
        vec![
            S(s("f", Draft, 1, 0)),
            S(s("f", Red, 1, 1)),
            E(e("f", Draft, 1, 3, Failed)
                .with_join(DraftJoin::new(Skipped).with_reason("the draft session ended: exit 1"))),
            S(s("f", Green, 1, 3).with_lock("L7")),
        ],
        None,
    );
    assert_eq!(
        lines(&t, "  draft:"),
        [
            "  draft: skipped (the draft session ended: exit 1); join time unknown; laid 0, conflicts 0, left out 0; GREEN sessions for the lock after the join 1; first GREEN after the join open; repair REDs after the join 0; critical path unknown"
        ]
    );
    includes(
        &t,
        &[
            "draft trial: join time median unknown over 0 items",
            "draft trial: items with a started draft that needed more after the join 0; repair REDs after the join 0",
        ],
    );
}
#[test] // 6
fn apply_failed_has_join_time_but_stopped_does_not() {
    let mut rows = j();
    rows.extend([
        S(s("i", Draft, 1, 0)),
        S(s("i", Red, 1, 1)),
        E(e("i", Red, 1, 5, EndOk)),
        E(e("i", Draft, 1, 7, Failed)
            .with_join(DraftJoin::new(ApplyFailed).with_reason("git apply failed"))),
        S(s("k", Draft, 1, 0)),
        S(s("k", Red, 1, 1)),
        E(e("k", Red, 1, 4, EndOk)),
        E(e("k", Draft, 1, 5, Interrupted)
            .with_join(DraftJoin::new(Stopped).with_reason("the run stopped before the join"))),
    ]);
    let t = text(rows, None);
    assert_eq!(
        lines(&t, "  draft:"),
        [
            A,
            B,
            C,
            "  draft: apply_failed (git apply failed); join time 2m 00s; laid 0, conflicts 0, left out 0; GREEN sessions for the lock after the join 0; first GREEN after the join none; repair REDs after the join 0; critical path unknown",
            "  draft: stopped (the run stopped before the join); join time unknown; laid 0, conflicts 0, left out 0; GREEN sessions for the lock after the join 0; first GREEN after the join none; repair REDs after the join 0; critical path unknown",
        ]
    );
    includes(
        &t,
        &[
            "draft trial: items with a started draft 4, whose draft did not start 1, with no draft 2",
            "draft trial: started drafts by join outcome: laid 1, skipped 1, apply_failed 1, stopped 1, open or no join facts 0",
            "draft trial: join time median 2m 00s over 3 items",
            TRIAL[3],
            "draft trial: RED attempt time median 4m 00s over 5 attempts of items with a started draft, 6m 00s over 3 attempts of items with no draft",
            TRIAL[6],
        ],
    );
}
#[test] // 7
fn first_started_draft_wins_on_rerun() {
    let t = text(
        vec![
            S(s("h", Draft, 1, 0)),
            E(e("h", Draft, 1, 0, Failed).with_join(
                DraftJoin::new(NotStarted).with_reason("/w/main.orq/draft-h already exists"),
            )),
            S(s("h", Red, 1, 1)),
            E(e("h", Red, 1, 3, Interrupted)),
            S(s("h", Draft, 2, 10)),
            S(s("h", Red, 2, 11)),
            E(e("h", Red, 2, 15, EndOk)),
            E(e("h", Draft, 2, 16, EndOk).with_join(DraftJoin::new(Laid).with_counts(1, 0, 0))),
            S(s("h", Green, 1, 16).with_lock("L4")),
            E(e("h", Green, 1, 20, EndOk)),
            S(s("h", Draft, 3, 21)),
            E(e("h", Draft, 3, 22, Interrupted)
                .with_join(DraftJoin::new(Stopped).with_reason("the run stopped before the join"))),
        ],
        None,
    );
    assert_eq!(
        lines(&t, "  draft:"),
        [
            "  draft: laid; join time 1m 00s; laid 1, conflicts 0, left out 0; GREEN sessions for the lock after the join 1; first GREEN after the join ok; repair REDs after the join 0; critical path 19m 00s"
        ]
    );
    assert_eq!(lines(&t, "  phase draft: attempts 3 (ok 1, failed 1, interrupted 1); attempt time 6m 00s for 2 of 3 attempts;").len(), 1);
    includes(
        &t,
        &[
            "draft trial: items with a started draft 1, whose draft did not start 0, with no draft 0",
            "draft trial: started drafts by join outcome: laid 1, skipped 0, apply_failed 0, stopped 0, open or no join facts 0",
            "draft trial: RED attempt time median 4m 00s over 1 attempts of items with a started draft, unknown over 0 attempts of items with no draft",
            "draft trial: RED attempts refused or failed 0 of 2 of items with a started draft, 0 of 0 of items with no draft",
        ],
    );
}
#[test] // 8
fn reasons_drop_controls_and_keep_tabs() {
    let mut rows = j();
    for row in &mut rows {
        if let E(end) = row {
            if end.key() == &AttemptKey::new("c", Draft, 1) {
                *end = end
                    .clone()
                    .with_join(DraftJoin::new(NotStarted).with_reason("a\u{1b}[2Jb"));
            } else if end.key() == &AttemptKey::new("b", Draft, 1) {
                *end = end
                    .clone()
                    .with_join(DraftJoin::new(Skipped).with_reason("x\ty\u{7}z"));
            }
        }
    }
    let t = text(rows, None);
    assert_eq!(
        lines(&t, "  draft: not_started"),
        ["  draft: not_started (a[2Jb)"]
    );
    assert_eq!(
        lines(&t, "  draft: skipped (x\tyz); join time 3m 00s;").len(),
        1
    );
}
#[test] // 9
fn sessions_and_repairs_before_join_and_other_locks_are_excluded() {
    let t = text(
        vec![
            S(s("n", Green, 1, 0).with_lock("L5")),
            E(e("n", Green, 1, 1, Interrupted)),
            S(s("n", Red, 1, 1).with_repair(None)),
            E(e("n", Red, 1, 2, Failed)),
            S(s("n", Draft, 1, 3)),
            S(s("n", Red, 2, 3)),
            E(e("n", Red, 2, 6, EndOk)),
            E(e("n", Draft, 1, 7, EndOk).with_join(DraftJoin::new(Laid).with_counts(1, 0, 0))),
            S(s("n", Green, 2, 7).with_lock("L5")),
            E(e("n", Green, 2, 9, EndOk)),
            S(s("n", Green, 3, 9).with_lock("L6")),
            E(e("n", Green, 3, 10, EndOk)),
        ],
        None,
    );
    assert_eq!(
        lines(&t, "  draft:"),
        [
            "  draft: laid; join time 1m 00s; laid 1, conflicts 0, left out 0; GREEN sessions for the lock after the join 1; first GREEN after the join ok; repair REDs after the join 0; critical path 8m 00s"
        ]
    );
    includes(
        &t,
        &[
            "draft trial: RED attempt time median 2m 00s over 2 attempts of items with a started draft, unknown over 0 attempts of items with no draft",
            "draft trial: RED attempts refused or failed 1 of 2 of items with a started draft, 0 of 0 of items with no draft",
            "draft trial: items with a started draft that needed more after the join 0; repair REDs after the join 0",
        ],
    );
}
#[test] // 10
fn even_median_floors_to_whole_seconds() {
    let mut rows = vec![S(AttemptStart::new(
        AttemptKey::new("f", Draft, 1),
        &role(Draft),
        ms(0),
        "none",
    ))];
    for (item, end) in [("u", 61), ("v", 62)] {
        rows.extend([
            S(AttemptStart::new(
                AttemptKey::new(item, Red, 1),
                &role(Red),
                ms(0),
                "none",
            )),
            E(AttemptEnd::new(
                AttemptKey::new(item, Red, 1),
                ms(30),
                EndOk,
            )),
            S(AttemptStart::new(
                AttemptKey::new(item, Green, 1),
                &role(Green),
                ms(30),
                "none",
            )),
            E(AttemptEnd::new(
                AttemptKey::new(item, Green, 1),
                ms(end),
                EndOk,
            )),
        ]);
    }
    includes(
        &text(rows, None),
        &[
            "draft trial: critical path median unknown over 0 items with a started draft, 1m 01s over 2 items with no draft",
            "draft trial: RED attempt time median unknown over 0 attempts of items with a started draft, 30s over 2 attempts of items with no draft",
        ],
    );
}
