include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_core::*;
const RED: &str = include_str!("fixtures/brief-red.md");
const GREEN: &str = include_str!("fixtures/brief-green.md");
const LOCK: &str = ".shipcraft/locks/66a3beb6a1da.json";
const R: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const S: &str = "5555555555555555555555555555555555555555";
const KEPT: &str = "/work/project/.git/orq/items/002/wrong-test/green-1.json";
fn item(i: Option<&str>) -> ItemSpec {
    ItemSpec::new("002", "A title", Lane::Behavior, i)
}
fn sha(s: &str) -> Sha {
    Sha::parse(s).unwrap()
}
fn rep() -> WrongTestReport {
    WrongTestReport::new("t::b", "The item says 4.").unwrap()
}
const LINES: &str = concat!(
    "If a locked test looks wrong, do not work around it: write the file orq-wrong-test.json at the top of the checkout, holding one JSON object {\"test\": \"<the case as the open lock lists it>\", \"reason\": \"<why the item file says it is wrong>\"}, quote no code in it, commit nothing even though the brief says Commit, and stop.\n",
    "If the frozen interface itself looks wrong, report it the same way, with a test that shows it.\n",
    concat!(
        me!(),
        " then sets your work aside, has a new RED session repair the test with shipcraft red --redo, restores your work and starts a new GREEN session.\n\n"
    )
);
#[test] // criterion 1
fn report_filters_and_caps_utf8_and_only_green_gains_reporting_lines() {
    assert_eq!(WRONG_TEST_FILE, "orq-wrong-test.json");
    for (test, reason, t, r) in [
        (
            "  t::\u{1b}b\n",
            "The item says 4.\u{1b}[0m\n\n",
            "t::b",
            "The item says 4.[0m",
        ),
        ("a\tb", " x\n\ty ", "ab", "x\n\ty"),
    ] {
        let got = WrongTestReport::new(test, reason).unwrap();
        assert_eq!(got.test(), t);
        assert_eq!(got.reason(), r);
        assert!(!got.cut());
    }
    for (t, r) in [
        ("", "r"),
        (" \n\t", "r"),
        ("t", ""),
        ("t", " \n\t\u{7}"),
        (&"a".repeat(1025), "r"),
    ] {
        assert_eq!(WrongTestReport::new(t, r), None);
    }
    assert!(WrongTestReport::new(&"a".repeat(1024), "r").is_some());
    let cut = WrongTestReport::new("t", &format!("a{}", "é".repeat(16384))).unwrap();
    assert_eq!(cut.reason(), format!("a{}", "é".repeat(16383)));
    assert!(cut.cut());
    let exact = WrongTestReport::new("t", &"é".repeat(16384)).unwrap();
    assert_eq!(exact.reason().len(), 32768);
    assert!(!exact.cut());
    let base = || PhasePrompt::new(Phase::Green, GREEN, &item(Some("fn run();")), "p.md");
    let expected = base().to_string().replace(
        "Environment variables (names only): none",
        &format!("{LINES}Environment variables (names only): none"),
    );
    assert_eq!(base().with_wrong_test_report().to_string(), expected);
    let expected = expected.replace("names only): none", "names only): A, B");
    assert_eq!(
        base()
            .with_env_names(&["B", "A"])
            .with_wrong_test_report()
            .to_string(),
        expected
    );
    assert_eq!(
        base()
            .with_wrong_test_report()
            .with_env_names(&["B", "A"])
            .to_string(),
        expected
    );
    for phase in [Phase::Red, Phase::Fix] {
        let base = PhasePrompt::new(phase, RED, &item(None), "p.md");
        assert_eq!(
            base.clone().with_wrong_test_report().to_string(),
            base.to_string()
        );
    }
}
fn expected_prompt(interface: bool, commit: Option<&str>, report: &WrongTestReport) -> String {
    let mut lines = vec![
        "You are the RED session, repairing a locked test that a GREEN session reported wrong. Follow the phase brief below, for the item after it.".to_owned(),
        "".into(), "----- .shipcraft/briefs/red.md -----".into(), RED.trim_end_matches(['\n','\r']).into(),
        "----- end of .shipcraft/briefs/red.md -----".into(), "".into(), "Item 002: A title".into(),
        "Item file: docs/items/item-002-a.md".into(), "".into(),
    ];
    if interface {
        lines.extend(["----- frozen interface (from the item file: the tests call it, and no phase changes it) -----", "fn run();", "----- end of frozen interface -----"].map(str::to_owned));
    } else {
        lines.push("No frozen interface in the item file.".into());
    }
    lines.extend(["".into(), "----- the GREEN's report: a locked test looks wrong; repair it from the item file and this report, never from GREEN code -----".into(), format!("Test: {}",report.test()), report.reason().into()]);
    if report.cut() {
        lines.push("(cut at 32768 bytes)".into());
    }
    lines.extend([
        "----- end of the GREEN's report -----".into(), "".into(),
        format!("Lock {LOCK} is open, and the RED commit {} holds its tests. Repair the test the report names, from the item file. The GREEN's work is set aside: never look for it.",commit.unwrap_or("at HEAD")),
        "Keep every case the lock lists, under its name, and change only test files: shipcraft red --redo refuses a repair that drops or renames a case, and its commit takes no stub, product code or config.".into(),
        concat!("Never run shipcraft red, shipcraft red --replace or git stash. If you leave the repaired tests uncommitted, ", me!(), " runs shipcraft red --redo and commits them with the lock.").into(),
        "If the repair needs a renamed or dropped case, a changed stub, or a different interface, change nothing and say so in your final message: that needs a person.".into(),
        "".into(), "Environment variables (names only): none".into(), "Do this phase only, and start no other session.".into(),
    ]);
    lines.join("\n")
}
#[test] // criterion 2
fn repair_prompt_is_exact_with_absent_interface_commit_and_cut_reason_boundaries() {
    for (interface, commit, report) in [
        (true, Some(R), rep()),
        (false, None, rep()),
        (
            true,
            Some(R),
            WrongTestReport::new("t", &"a".repeat(32769)).unwrap(),
        ),
    ] {
        let got = RepairPrompt::new(
            RED,
            &item(interface.then_some("fn run();")),
            "docs/items/item-002-a.md",
            LOCK,
            commit.map(sha),
            &report,
        )
        .to_string();
        assert_eq!(got, expected_prompt(interface, commit, &report));
        assert!(!got.contains("You are the GREEN session."));
        assert!(!got.ends_with('\n'));
    }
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
#[test] // criterion 3
fn journal_repair_projection_uses_file_order_item_and_latest_repair() {
    let fresh = || JournalRow::Start(start("002", Phase::Red, 1));
    let gs = || {
        JournalRow::Start(
            start("002", Phase::Green, 1)
                .with_lock(LOCK)
                .with_red_commit(sha(R)),
        )
    };
    let wt = || {
        JournalRow::End(
            end(Phase::Green, 1, AttemptResult::WrongTest).with_wrong_test("t::b", KEPT),
        )
    };
    let repair = || JournalRow::Start(start("002", Phase::Red, 2).with_repair(Some(sha(S))));
    assert_eq!(pending_repair(&[], "002"), None);
    assert_eq!(repairs_since_red(&[], "002"), 0);
    assert_eq!(
        pending_repair(
            &[
                fresh(),
                gs(),
                JournalRow::End(end(Phase::Green, 1, AttemptResult::Ok))
            ],
            "002"
        ),
        None
    );
    let mut rows = vec![
        fresh(),
        JournalRow::End(end(Phase::Red, 1, AttemptResult::Ok).with_red_commit(sha(R))),
        gs(),
        wt(),
    ];
    let p = pending_repair(&rows, "002").unwrap();
    assert_eq!(p.green_attempt(), 1);
    assert_eq!(p.lock(), Some(LOCK));
    assert_eq!(p.red_commit(), Some(sha(R)));
    assert_eq!(p.test(), Some("t::b"));
    assert_eq!(p.report(), Some(KEPT));
    assert_eq!(p.stash(), None);
    rows[2] = JournalRow::Start(start("002", Phase::Green, 1).with_lock(LOCK));
    assert_eq!(
        pending_repair(&rows, "002").unwrap().red_commit(),
        Some(sha(R))
    );
    rows[1] = JournalRow::End(end(Phase::Red, 1, AttemptResult::Ok));
    assert_eq!(pending_repair(&rows, "002").unwrap().red_commit(), None);
    rows.push(repair());
    rows.push(JournalRow::End(end(Phase::Red, 2, AttemptResult::Refused)));
    assert_eq!(pending_repair(&rows, "002").unwrap().stash(), Some(sha(S)));
    assert_eq!(repairs_since_red(&rows, "002"), 1);
    rows.push(JournalRow::Start(start("003", Phase::Red, 3)));
    assert!(pending_repair(&rows, "002").is_some());
    assert_eq!(repairs_since_red(&rows, "002"), 1);
    rows.push(JournalRow::Start(
        start("002", Phase::Red, 3).with_repair(None),
    ));
    assert_eq!(pending_repair(&rows, "002").unwrap().stash(), None);
    for after in [
        JournalRow::Start(start("002", Phase::Green, 2)),
        JournalRow::Start(start("002", Phase::Red, 3)),
    ] {
        let mut r = rows.clone();
        r.push(after);
        assert_eq!(pending_repair(&r, "002"), None);
    }
    rows.push(JournalRow::Start(start("002", Phase::Green, 2)));
    rows.push(JournalRow::End(end(
        Phase::Green,
        2,
        AttemptResult::WrongTest,
    )));
    assert_eq!(repairs_since_red(&rows, "002"), 2);
    rows.push(fresh());
    assert_eq!(repairs_since_red(&rows, "002"), 0);
    let plain = start("002", Phase::Red, 1);
    assert!(!plain.is_repair());
    assert_eq!(plain.stash(), None);
    for stash in [None, Some(sha(S))] {
        let s = plain.clone().with_repair(stash);
        assert!(s.is_repair());
        assert_eq!(s.stash(), stash);
    }
    let plain = end(Phase::Green, 1, AttemptResult::WrongTest);
    assert_eq!(plain.wrong_test(), None);
    assert_eq!(plain.wrong_test_report(), None);
    let e = plain.with_wrong_test("t::b", KEPT);
    assert_eq!(e.wrong_test(), Some("t::b"));
    assert_eq!(e.wrong_test_report(), Some(KEPT));
}
