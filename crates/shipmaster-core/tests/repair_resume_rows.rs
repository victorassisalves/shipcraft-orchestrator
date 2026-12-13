use shipmaster_core::*;
const LOCK: &str = ".shipcraft/locks/66a3beb6a1da.json";
const R: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const F1: &str = "ffffffffffffffffffffffffffffffffffffffff";
const S: &str = "5555555555555555555555555555555555555555";
const KEPT: &str = "/work/project/.git/orq/items/002/wrong-test/green-1.json";
fn sha(s: &str) -> Sha {
    Sha::parse(s).unwrap()
}
fn start(id: &str, phase: Phase, n: u32) -> AttemptStart {
    AttemptStart::new(
        AttemptKey::new(id, phase, n),
        &Role {
            agent: "codex".into(),
            model: None,
            effort: None,
        },
        Timestamp::from_unix_millis(u64::from(n)),
        "none",
    )
}
fn end(phase: Phase, n: u32, result: AttemptResult) -> AttemptEnd {
    AttemptEnd::new(
        AttemptKey::new("002", phase, n),
        Timestamp::from_unix_millis(9),
        result,
    )
}

fn fresh() -> JournalRow {
    JournalRow::Start(start("002", Phase::Red, 1))
}
fn gs() -> JournalRow {
    JournalRow::Start(
        start("002", Phase::Green, 1)
            .with_lock(LOCK)
            .with_red_commit(sha(R)),
    )
}
fn wt() -> JournalRow {
    JournalRow::End(end(Phase::Green, 1, AttemptResult::WrongTest).with_wrong_test("t::b", KEPT))
}
fn repair() -> JournalRow {
    JournalRow::Start(start("002", Phase::Red, 2).with_repair(Some(sha(S))))
}
fn initial() -> Vec<JournalRow> {
    vec![
        fresh(),
        JournalRow::End(end(Phase::Red, 1, AttemptResult::Ok).with_red_commit(sha(R))),
        gs(),
        wt(),
    ]
}
#[test] // criterion 1
fn restarted_repairs_count_distinct_reporting_greens_until_a_fresh_red() {
    assert_eq!(repaired_reports_since_red(&[], "002"), 0);
    let mut rows = initial();
    rows.extend([
        repair(),
        JournalRow::End(end(Phase::Red, 2, AttemptResult::Refused)),
        JournalRow::Start(start("003", Phase::Red, 3)),
        JournalRow::Start(start("002", Phase::Red, 3).with_repair(None)),
        JournalRow::Start(start("002", Phase::Green, 2)),
        JournalRow::End(end(Phase::Green, 2, AttemptResult::WrongTest)),
    ]);
    assert_eq!(repaired_reports_since_red(&rows, "002"), 1);
    assert_eq!(repairs_since_red(&rows, "002"), 2);
    let mut distinct = initial();
    distinct.extend([
        repair(),
        JournalRow::End(end(Phase::Red, 2, AttemptResult::Ok)),
        JournalRow::Start(start("002", Phase::Green, 2)),
        JournalRow::End(end(Phase::Green, 2, AttemptResult::WrongTest)),
        JournalRow::Start(start("002", Phase::Red, 3).with_repair(None)),
    ]);
    assert_eq!(repaired_reports_since_red(&distinct, "002"), 2);
    distinct.push(fresh());
    assert_eq!(repaired_reports_since_red(&distinct, "002"), 0);
    assert_eq!(repaired_reports_since_red(&[fresh(), repair()], "002"), 1);
}
fn check(
    rows: &[JournalRow],
    aside: bool,
    result: Option<AttemptResult>,
    session: bool,
    commit: Option<Sha>,
) {
    let p = pending_repair(rows, "002").unwrap();
    assert_eq!(p.set_aside(), aside);
    assert_eq!(p.repair_end(), result);
    assert_eq!(p.repair_had_session(), session);
    assert_eq!(p.repaired(), commit);
}
#[test] // criterion 2
fn pending_repair_projects_last_repair_end_and_session_without_falling_back() {
    let mut rows = initial();
    check(&rows, false, None, false, None);
    rows.push(repair());
    check(&rows, true, None, false, None);
    rows.push(JournalRow::End(end(
        Phase::Red,
        2,
        AttemptResult::Interrupted,
    )));
    check(&rows, true, Some(AttemptResult::Interrupted), false, None);
    rows[5] = JournalRow::End(end(Phase::Red, 2, AttemptResult::Ok).with_red_commit(sha(F1)));
    check(&rows, true, Some(AttemptResult::Ok), false, Some(sha(F1)));
    rows[5] = JournalRow::End(end(Phase::Red, 2, AttemptResult::Interrupted));
    rows.push(JournalRow::Start(
        start("002", Phase::Red, 3).with_repair(Some(sha(S))),
    ));
    check(&rows, true, Some(AttemptResult::Interrupted), false, None);
    rows.push(JournalRow::End(
        end(Phase::Red, 3, AttemptResult::Refused)
            .with_red_commit(sha(F1))
            .with_session(&SessionEnd::new(Some(0), false).with_session_id("s-1")),
    ));
    check(
        &rows,
        true,
        Some(AttemptResult::Refused),
        true,
        Some(sha(F1)),
    );
    assert_eq!(pending_repair(&rows, "002").unwrap().stash(), Some(sha(S)));
    rows[7] = JournalRow::End(end(Phase::Red, 3, AttemptResult::Failed));
    check(&rows, true, Some(AttemptResult::Failed), false, None);
    rows.push(JournalRow::End(
        AttemptEnd::new(
            AttemptKey::new("003", Phase::Red, 3),
            Timestamp::from_unix_millis(10),
            AttemptResult::Ok,
        )
        .with_red_commit(sha(F1)),
    ));
    check(&rows, true, Some(AttemptResult::Failed), false, None);
    for session in [
        SessionEnd::new(None, true),
        SessionEnd::new(Some(1), false),
        SessionEnd::new(None, false).with_session_id("only-id"),
    ] {
        rows[7] = JournalRow::End(end(Phase::Red, 3, AttemptResult::Failed).with_session(&session));
        check(&rows, true, Some(AttemptResult::Failed), true, None);
    }
    rows[6] = JournalRow::Start(start("002", Phase::Red, 3).with_repair(None));
    assert!(pending_repair(&rows, "002").unwrap().set_aside());
    assert_eq!(pending_repair(&rows, "002").unwrap().stash(), None);
}
