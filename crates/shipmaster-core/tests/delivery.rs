//! Item 041 acceptance contract. All inputs are plain data; no external tool runs.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_core::Phase::{Green, Red};
use shipmaster_core::*;
use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    rc::Rc,
};
const NO_LOCK: &str = concat!(me!(), " recorded no lock for this item");
const NO_ROW: &str = concat!(
    "shipcraft report has no line ",
    me!(),
    " reads for this lock"
);
const BAD_PATH: &str = "not a lock path of the form .shipcraft/locks/<id>.json";
const NO_CONFIG: &str = concat!(
    "the project has no .shipcraft.toml, so ",
    me!(),
    " did not run shipcraft report"
);
const MISSING: &str = "shipcraft is not installed or not on PATH";
const USAGE2: &str = "shipcraft: error: invalid arguments: report --json; usage: shipcraft --version | shipcraft init [--lang python|node|go] [--github]";
const USAGE2B: &str =
    "     | shipcraft init --lang other --command <cmd> --glob <glob>... [--github]";
fn t(x: &str) -> Timestamp {
    Timestamp::parse(&format!("2026-12-06T{x}Z")).unwrap()
}
fn role(codex: bool) -> Role {
    Role {
        agent: if codex { "codex" } else { "claude" }.into(),
        model: codex.then(|| "gpt-6.1-sol".into()),
        effort: codex.then(|| "medium".into()),
    }
}
fn s(item: &str, phase: Phase, at: &str) -> AttemptStart {
    AttemptStart::new(
        AttemptKey::new(item, phase, 1),
        &role(phase == Red),
        t(at),
        "none",
    )
}
fn en(item: &str, at: &str) -> AttemptEnd {
    AttemptEnd::new(AttemptKey::new(item, Red, 1), t(at), AttemptResult::Ok)
}
fn lp(id: &str) -> String {
    format!(".shipcraft/locks/{id}.json")
}
fn j() -> JournalRead {
    use JournalRow::{End as E, Start as S};
    JournalRead::new(
        "/j/orq/journal.jsonl",
        vec![
            S(s("017", Red, "10:00:00.000")),
            E(en("017", "10:01:00.000").with_lock(&lp("2f681901527c"))),
            S(s("014", Green, "10:02:00.000")),
            S(s("034", Red, "10:03:00.000").with_lock(&lp("0f3aa6f2593d"))),
            S(s("031", Green, "10:04:00.000").with_lock(&lp("acf9929eea0f"))),
            S(s("050", Red, "10:05:00.000").with_lock(&lp("123456789abc"))),
            E(en("050", "10:06:00.000").with_lock("locks/x.json")),
            S(s("060", Green, "10:07:00.000").with_lock(&lp("0123456789ab"))),
        ],
        vec![],
    )
}
fn k2f() -> LockDelivery {
    LockDelivery::new("2f681901527c", "feature", "merged")
        .with_reviews(1, 2, 0)
        .with_first_review_approved(false)
        .with_red_to_merge(2737)
}
fn k60() -> LockDelivery {
    LockDelivery::new("607770c8f440", "feature", "merged")
        .with_reviews(1, 1, 0)
        .with_first_review_approved(false)
        .with_red_to_merge(1052)
}
fn kdd() -> LockDelivery {
    LockDelivery::new("dd9d9491528a", "feature", "merged")
        .with_reviews(1, 0, 0)
        .with_first_review_approved(true)
        .with_red_to_merge(407)
}
fn k0f() -> LockDelivery {
    LockDelivery::new("0f3aa6f2593d", "fix", "merged")
        .with_fixes_release("shipcraft-orchestrator-v0.2.0")
        .with_reviews(1, 1, 0)
        .with_first_review_approved(false)
        .with_red_to_merge(5095)
}
fn kac() -> LockDelivery {
    LockDelivery::new("acf9929eea0f", "feature", "merged")
        .with_reviews(1, 2, 1)
        .with_first_review_approved(false)
        .with_red_to_merge(2365)
}
fn kno() -> LockDelivery {
    LockDelivery::new("0123456789ab", "fix", "merge_not_observed")
        .with_redos(2)
        .with_unobserved(&["red", "close"])
}
fn p24() -> PrDelivery {
    PrDelivery::new(24, &["2f681901527c", "607770c8f440", "dd9d9491528a"], 3, 2)
        .with_first_round_approved(false)
        .with_red_to_merge(2737)
}
fn p37() -> PrDelivery {
    PrDelivery::new(37, &["0f3aa6f2593d", "ea925b199643"], 2, 1)
        .with_first_round_approved(false)
        .with_red_to_merge(5095)
}
fn p46() -> PrDelivery {
    PrDelivery::new(46, &["aa6acb09db07", "acf9929eea0f", "ff68a7b4abca"], 3, 2)
        .with_first_round_approved(false)
        .with_red_to_merge(2365)
}
fn d() -> DeliveryRead {
    DeliveryRead::new(
        vec![
            k2f(),
            k60(),
            kdd(),
            k0f(),
            kac(),
            kno(),
            k2f().with_redos(9),
        ],
        vec![
            p24(),
            p37(),
            p46(),
            PrDelivery::new(99, &["999999999999"], 1, 0),
            PrDelivery::new(24, &["0123456789ab"], 9, 9),
        ],
        vec![7, 8, 9],
    )
}
fn ins(text: &str, blocks: &[&str]) -> String {
    let mut blocks = blocks.iter();
    let mut lines = vec![];
    for line in text.split('\n') {
        lines.push(line);
        if line == "  human minutes: not measured" {
            lines.push(blocks.next().unwrap());
        }
    }
    assert!(blocks.next().is_none());
    lines.join("\n")
}
fn join(
    i: &ItemDelivery,
    want: &[(&str, bool, Option<LockDelivery>, Option<&str>)],
    prs: &[PrDelivery],
) {
    assert_eq!(i.not_measured(), None);
    assert_eq!(i.locks().len(), want.len());
    for (got, (id, recorded, row, reason)) in i.locks().iter().zip(want) {
        assert_eq!(got.lock(), *id);
        assert_eq!(got.recorded(), *recorded);
        assert_eq!(got.row(), row.as_ref());
        assert_eq!(got.not_measured(), *reason);
    }
    assert_eq!(i.prs(), prs);
}
#[test] // 1, including first-wins, extra locks, recorded second, and no PR.
fn joins_by_recorded_lock_and_keeps_journal_numbers_unchanged() {
    let b = Numbers::of(&j(), None);
    assert!(b.delivery().is_none());
    let n = b.clone().with_delivery(Ok(Some(d())));
    let dn = n
        .delivery()
        .expect("with_delivery attaches Shipcraft numbers");
    assert!(dn.used());
    assert!(dn.measured());
    assert_eq!(dn.reason(), None);
    assert_eq!(dn.skipped(), [7, 8, 9]);
    assert_eq!(
        dn.items()
            .iter()
            .map(ItemDelivery::item)
            .collect::<Vec<_>>(),
        ["017", "014", "034", "031", "050", "060"]
    );
    let i = dn.items();
    join(
        &i[0],
        &[
            ("2f681901527c", true, Some(k2f()), None),
            ("607770c8f440", false, Some(k60()), None),
            ("dd9d9491528a", false, Some(kdd()), None),
        ],
        &[p24()],
    );
    assert_eq!(i[1].not_measured(), Some(NO_LOCK));
    assert!(i[1].locks().is_empty());
    assert!(i[1].prs().is_empty());
    join(
        &i[2],
        &[
            ("0f3aa6f2593d", true, Some(k0f()), None),
            ("ea925b199643", false, None, Some(NO_ROW)),
        ],
        &[p37()],
    );
    join(
        &i[3],
        &[
            ("acf9929eea0f", true, Some(kac()), None),
            ("aa6acb09db07", false, None, Some(NO_ROW)),
            ("ff68a7b4abca", false, None, Some(NO_ROW)),
        ],
        &[p46()],
    );
    join(
        &i[4],
        &[
            ("123456789abc", true, None, Some(NO_ROW)),
            ("locks/x.json", true, None, Some(BAD_PATH)),
        ],
        &[],
    );
    join(&i[5], &[("0123456789ab", true, Some(kno()), None)], &[]);
    assert_eq!(n.items(), b.items());
    assert_eq!(n.path(), b.path());
    assert_eq!(n.skipped(), b.skipped());
}
#[test] // 2
fn measured_text_and_skipped_notices_match_the_literal_contract() {
    let b = Numbers::of(&j(), None);
    let n = b.clone().with_delivery(Ok(Some(d())));
    assert_eq!(
        n.to_string(),
        ins(
            &b.to_string(),
            &[INS_017, INS_014, INS_034, INS_031, INS_050, INS_060]
        )
    );
    assert_eq!(
        n.notices(),
        [7, 8, 9].map(|n| format!(
            "{me}: shipcraft report: skipped line {n}: not a line {me} reads",
            me = me!()
        ))
    );
}
#[test] // 2 boundary: journal notices precede Shipcraft notices even for no-lock items.
fn one_item_without_lock_keeps_notice_order_and_placement() {
    let js = JournalRead::new(
        "/j/orq/journal.jsonl",
        vec![JournalRow::Start(s("902", Green, "10:01:00.000"))],
        vec![4],
    );
    let b = Numbers::of(&js, None);
    let n = b.clone().with_delivery(Ok(Some(DeliveryRead::new(
        vec![LockDelivery::new("66a3beb6a1da", "feature", "closed")],
        vec![],
        vec![7],
    ))));
    assert_eq!(
        n.notices(),
        [
            concat!(
                me!(),
                ": journal: skipped line 4 of /j/orq/journal.jsonl: not a row ",
                me!(),
                " reads"
            ),
            concat!(
                me!(),
                ": shipcraft report: skipped line 7: not a line ",
                me!(),
                " reads"
            )
        ]
    );
    assert_eq!(n.to_string(), ins(&b.to_string(), &[INS_014]));
}
#[test] // 3: no config is silent, missing tool is not; a later read replaces an earlier one.
fn absent_config_and_missing_tool_have_distinct_report_states() {
    let b = Numbers::of(&j(), None);
    let absent = b.clone().with_delivery(Ok(None));
    let dn = absent.delivery().unwrap();
    assert!(!dn.used());
    assert!(!dn.measured());
    assert_eq!(dn.reason(), Some(NO_CONFIG));
    assert!(dn.items().is_empty());
    assert!(dn.skipped().is_empty());
    assert_eq!(absent.to_string(), b.to_string());
    assert_eq!(absent.notices(), b.notices());
    let n = b
        .clone()
        .with_delivery(Ok(Some(d())))
        .with_delivery(Err(ToolError::Missing {
            program: "shipcraft".into(),
        }));
    let dn = n.delivery().unwrap();
    assert!(dn.used());
    assert!(!dn.measured());
    assert_eq!(dn.reason(), Some(MISSING));
    assert!(dn.skipped().is_empty());
    assert_eq!(dn.items().len(), 6);
    for i in dn.items() {
        assert_eq!(i.not_measured(), Some(MISSING));
        assert!(i.locks().is_empty());
        assert!(i.prs().is_empty());
    }
    assert_eq!(
        n.to_string(),
        ins(
            &b.to_string(),
            &[format!("  shipcraft: not measured: {MISSING}").as_str(); 6]
        )
    );
    assert!(n.notices().is_empty());
    assert_eq!(n.with_delivery(Ok(None)).delivery(), absent.delivery());
}
#[test] // 3 boundary: whole-read failures and verbatim refusal notices.
fn failures_fold_lines_and_refusals_keep_their_notices() {
    let b = Numbers::of(&j(), None);
    let version = concat!(
        "its meta line has version 2; this ",
        me!(),
        " reads lines with no version or version 1"
    );
    for detail in [
        format!("exited with 2; stderr: {USAGE2}\n{USAGE2B}"),
        version.into(),
    ] {
        let n = b.clone().with_delivery(Err(ToolError::Failed {
            what: "shipcraft report".into(),
            detail: detail.clone(),
        }));
        let want = format!(
            "shipcraft report failed: {}",
            detail.lines().map(str::trim).collect::<Vec<_>>().join(" ")
        );
        assert_eq!(n.delivery().unwrap().reason(), Some(want.as_str()));
        assert!(n.notices().is_empty());
    }
    let r = Refusal::new(
        "shipcraft",
        "there is no .shipcraft.toml at the project root",
        "w",
        "n",
    );
    let n = b.clone().with_delivery(Err(ToolError::Refused(r)));
    let reason = "shipcraft refused: there is no .shipcraft.toml at the project root";
    assert_eq!(n.delivery().unwrap().reason(), Some(reason));
    assert_eq!(n.notices(), [reason, "Why: w", "Next: n"]);
    assert_eq!(
        n.to_string(),
        ins(
            &b.to_string(),
            &[format!("  shipcraft: not measured: {reason}").as_str(); 6]
        )
    );
}
#[test] // 4
fn text_cleans_controls_but_joined_data_keeps_original_values() {
    let jx = JournalRead::new(
        "/j/orq/journal.jsonl",
        vec![JournalRow::Start(
            s("0\u{1b}70", Red, "10:00:00.000").with_lock(".shipcraft/locks/a\u{1b}b.json"),
        )],
        vec![],
    );
    let dx = DeliveryRead::new(
        vec![
            LockDelivery::new("a\u{1b}b", "feat\u{7}ure", "mer\u{1b}ged")
                .with_unobserved(&["re\u{1b}d"]),
        ],
        vec![PrDelivery::new(5, &["a\u{1b}b"], 1, 0)],
        vec![],
    );
    let b = Numbers::of(&jx, None);
    let n = b.clone().with_delivery(Ok(Some(dx)));
    assert_eq!(
        n.to_string(),
        ins(
            &b.to_string(),
            &[
                "  shipcraft lock ab: feature; merged; redos 0; reviews passed 0, refused 0, error 0; first review approved unknown; red to merge unknown; unobserved red\n  shipcraft pr 5: review rounds 1, changes requested 0, first round approved unknown; red to merge unknown; locks ab"
            ]
        )
    );
    assert!(n.to_string().chars().all(|c| !c.is_control() || c == '\n'));
    let l = &n.delivery().unwrap().items()[0].locks()[0];
    assert_eq!(l.lock(), "a\u{1b}b");
    assert_eq!(l.row().unwrap().change_kind(), "feat\u{7}ure");
    assert_eq!(
        b.with_delivery(Err(ToolError::Failed {
            what: "shipcraft\u{1b} report".into(),
            detail: "a\n  \u{7}b\n\nc".into()
        }))
        .delivery()
        .unwrap()
        .reason(),
        Some("shipcraft report failed: a b c")
    );
}
type Calls = Rc<RefCell<Vec<String>>>;
struct Dirs(Calls);
impl VcsDirs for Dirs {
    fn common_dir(&self) -> Result<PathBuf, ToolError> {
        self.0.borrow_mut().push("common_dir".into());
        Ok("/w/.git".into())
    }
    fn git_dir(&self) -> Result<PathBuf, ToolError> {
        panic!("report must use common_dir")
    }
}
struct Reader(Calls, Result<Option<JournalRead>, ToolError>);
impl JournalReader for Reader {
    fn read(&self, dir: &Path) -> Result<Option<JournalRead>, ToolError> {
        self.0.borrow_mut().push(format!("read({})", dir.display()));
        self.1.clone()
    }
}
struct Shipcraft(Calls, Result<Option<DeliveryRead>, ToolError>);
impl ShipcraftReport for Shipcraft {
    fn delivery(&self) -> Result<Option<DeliveryRead>, ToolError> {
        self.0.borrow_mut().push("delivery".into());
        self.1.clone()
    }
}
#[test] // 5a
fn report_reads_journal_then_shipcraft_once_and_keeps_exact_filter() {
    for (filter, result) in [
        (None, Ok(Some(d()))),
        (Some("017"), Ok(Some(d()))),
        (
            None,
            Err(ToolError::Missing {
                program: "shipcraft".into(),
            }),
        ),
    ] {
        let calls = Calls::default();
        let dirs = Dirs(calls.clone());
        let reader = Reader(calls.clone(), Ok(Some(j())));
        let ship = Shipcraft(calls.clone(), result.clone());
        assert_eq!(
            report_numbers("/w", filter, &dirs, &reader, &ship),
            Ok(Numbers::of(&j(), filter).with_delivery(result))
        );
        assert_eq!(*calls.borrow(), ["common_dir", "read(/w/.git)", "delivery"]);
    }
}
#[test] // 5b control of the read sequence, with exact journal refusals.
fn journal_refusals_prevent_any_shipcraft_read() {
    for (filter, result) in [(None, Ok(None)), (Some("17"), Ok(Some(j())))] {
        let calls = Calls::default();
        let dirs = Dirs(calls.clone());
        let reader = Reader(calls.clone(), result);
        let ship = Shipcraft(calls.clone(), Ok(Some(d())));
        let want = journal_numbers("/w", filter, &dirs, &reader);
        assert!(want.is_err());
        calls.borrow_mut().clear();
        assert_eq!(report_numbers("/w", filter, &dirs, &reader, &ship), want);
        assert_eq!(*calls.borrow(), ["common_dir", "read(/w/.git)"]);
    }
}

const INS_017: &str = r#"  shipcraft lock 2f681901527c: feature; merged; redos 0; reviews passed 1, refused 2, error 0; first review approved no; red to merge 45m 37s
  shipcraft lock 607770c8f440 (not recorded for this item): feature; merged; redos 0; reviews passed 1, refused 1, error 0; first review approved no; red to merge 17m 32s
  shipcraft lock dd9d9491528a (not recorded for this item): feature; merged; redos 0; reviews passed 1, refused 0, error 0; first review approved yes; red to merge 6m 47s
  shipcraft pr 24: review rounds 3, changes requested 2, first round approved no; red to merge 45m 37s; locks 2f681901527c, 607770c8f440, dd9d9491528a"#;

const INS_034: &str = concat!(
    r#"  shipcraft lock 0f3aa6f2593d: fix of shipcraft-orchestrator-v0.2.0; merged; redos 0; reviews passed 1, refused 1, error 0; first review approved no; red to merge 1h 24m 55s
  shipcraft lock ea925b199643 (not recorded for this item): not measured: shipcraft report has no line "#,
    me!(),
    r#" reads for this lock
  shipcraft pr 37: review rounds 2, changes requested 1, first round approved no; red to merge 1h 24m 55s; locks 0f3aa6f2593d, ea925b199643"#
);

const INS_031: &str = concat!(
    r#"  shipcraft lock acf9929eea0f: feature; merged; redos 0; reviews passed 1, refused 2, error 1; first review approved no; red to merge 39m 25s
  shipcraft lock aa6acb09db07 (not recorded for this item): not measured: shipcraft report has no line "#,
    me!(),
    r#" reads for this lock
  shipcraft lock ff68a7b4abca (not recorded for this item): not measured: shipcraft report has no line "#,
    me!(),
    r#" reads for this lock
  shipcraft pr 46: review rounds 3, changes requested 2, first round approved no; red to merge 39m 25s; locks aa6acb09db07, acf9929eea0f, ff68a7b4abca"#
);

const INS_050: &str = concat!(
    r#"  shipcraft lock 123456789abc: not measured: shipcraft report has no line "#,
    me!(),
    r#" reads for this lock
  shipcraft lock locks/x.json: not measured: not a lock path of the form .shipcraft/locks/<id>.json
  shipcraft pr: not measured: shipcraft report lists no merged pull request with these locks (not merged, or merged where this machine's run log did not see it)"#
);

const INS_060: &str = r#"  shipcraft lock 0123456789ab: fix of an unknown release; merge_not_observed; redos 2; reviews passed 0, refused 0, error 0; first review approved unknown; red to merge unknown; unobserved red, close
  shipcraft pr: not measured: shipcraft report lists no merged pull request with these locks (not merged, or merged where this machine's run log did not see it)"#;

const INS_014: &str = concat!(
    "  shipcraft: not measured: ",
    me!(),
    " recorded no lock for this item"
);
