//! Item 147: change is a value of existing journal, answer and report fields.
#![allow(dead_code, unused_imports)]
include!("fixtures/note_support.rs");
use shipmaster_adapter_journal::JournalFiles;
const H: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const F: &str = "ffffffffffffffffffffffffffffffffffffffff";
const L: &str = ".shipcraft/locks/66a3beb6a1da.json";
fn sha(s: &str) -> Sha {
    Sha::parse(s).unwrap()
}
fn role() -> Role {
    Role {
        agent: "claude".into(),
        model: None,
        effort: None,
    }
}
fn round(
    n: u32,
    reason: FixReason,
    head: &str,
    result: AttemptResult,
    commit: Option<&str>,
) -> [JournalRow; 2] {
    let key = AttemptKey::new("002", Phase::Fix, n);
    let mut start = AttemptStart::new(key.clone(), &role(), t(T1), "none")
        .with_fix(reason, sha(head))
        .with_lock(L);
    if reason == FixReason::Change {
        start = start.with_answer(AnswerRef::new(t(A), PendingChoice::Change, true));
    }
    let mut end = AttemptEnd::new(key, t(A1), result);
    if let Some(h) = commit {
        end = end.with_fix_commit(sha(h));
    }
    [JournalRow::Start(start), JournalRow::End(end)]
}
#[test]
fn a_change_row_is_written_and_read() {
    let c = Case::new();
    let j = JournalFiles::new();
    j.open(&c.0).unwrap();
    let path = c.0.join("orq/journal.jsonl");
    let rows = round(1, FixReason::Change, H, AttemptResult::Refused, None);
    j.append(&rows[0]).unwrap();
    let expected = json!({"v":1,"kind":"start","item":"002","phase":"fix","attempt":1,"agent":"claude","model":null,"effort":null,"at":T1,"pack":"none","red_commit":null,"lock":L,"reason":"change","head":H,"answer":{"at":A,"choice":"change","note":true}});
    assert_eq!(fs::read_to_string(&path).unwrap(), format!("{expected}\n"));
    // Run the answer reader independently, even when the journal reader is still RED.
    let folder = c.folder();
    let answers = AnswerFiles::new(&folder);
    let a = PendingAnswer::new(
        "p1/002/merge_wait",
        Some(t(T1)),
        PendingChoice::Change,
        t(A),
    )
    .with_note(PendingNote::new("Keep é.\nNext line.").unwrap());
    answers.append(&a).unwrap();
    let mut expected_answer = value(&a, "change");
    expected_answer["v"] = json!(2);
    expected_answer["note"] = json!(a.note().unwrap().text());
    assert_eq!(
        fs::read_to_string(folder.join(PENDING_ANSWERS_FILE)).unwrap(),
        format!("{expected_answer}\n")
    );
    let read = JournalFiles::new().open(&c.0).unwrap();
    assert!(
        read.skipped().is_empty(),
        "change is a known reason: {:?}",
        read.skipped()
    );
    assert_eq!(read.rows(), &rows[..1]);
    assert_eq!(answers.answers().unwrap(), [a]);
    j.append(&rows[1]).unwrap();
    let mut unknown = expected.clone();
    unknown["attempt"] = json!(9);
    unknown["reason"] = json!("later");
    let mut file = OpenOptions::new().append(true).open(&path).unwrap();
    writeln!(file, "{unknown}").unwrap();
    drop(file);
    let read = JournalFiles::new().open(&c.0).unwrap();
    assert_eq!(read.skipped(), [3]);
    assert_eq!(read.rows(), rows);
    // Two changes at H form one report round; they neither count as CI nor review.
    let mut all = vec![JournalRow::Start(AttemptStart::new(
        AttemptKey::new("002", Phase::Green, 1),
        &role(),
        t(T1),
        "none",
    ))];
    all.extend(round(
        1,
        FixReason::Ci,
        &"a".repeat(40),
        AttemptResult::Ok,
        Some(H),
    ));
    all.extend(round(
        2,
        FixReason::Review,
        &"c".repeat(40),
        AttemptResult::Ok,
        Some(H),
    ));
    all.extend(round(3, FixReason::Change, H, AttemptResult::Refused, None));
    all.extend(round(4, FixReason::Change, H, AttemptResult::Refused, None));
    all.extend(round(
        5,
        FixReason::Change,
        F,
        AttemptResult::Ok,
        Some(&"e".repeat(40)),
    ));
    let read = JournalRead::new(path.to_str().unwrap(), all, vec![]);
    let report = Numbers::of(&read, None);
    let item = &report.items()[0];
    assert_eq!((item.ci_fix_rounds(), item.review_fix_rounds()), (1, 1));
    let changes: Vec<_> = item
        .rounds()
        .iter()
        .filter(|r| r.reason() == FixReason::Change)
        .collect();
    assert_eq!(changes.len(), 2);
    assert_eq!(
        (
            changes[0].reason().name(),
            changes[0].head(),
            changes[0].attempts(),
            changes[0].last(),
            changes[0].fix_commit()
        ),
        ("change", sha(H), 2, Some(AttemptResult::Refused), None)
    );
    assert_eq!(
        (
            changes[1].head(),
            changes[1].attempts(),
            changes[1].last(),
            changes[1].fix_commit()
        ),
        (
            sha(F),
            1,
            Some(AttemptResult::Ok),
            Some(sha(&"e".repeat(40)))
        )
    );
}
