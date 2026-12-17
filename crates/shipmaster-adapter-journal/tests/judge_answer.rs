//! Item 146: a verdict persists the report it names, even without a note.
#![allow(dead_code, unused_imports)]
include!("fixtures/note_support.rs");
use shipmaster_adapter_journal::JournalFiles;
#[test]
fn verdict_lines_keep_the_judged_report_and_start_rows_keep_the_choice() {
    for choice in [PendingChoice::TestWrong, PendingChoice::TestRight] {
        for note in [None, Some("read the item. é")] {
            let c = Case::new();
            let folder = c.folder();
            let store = AnswerFiles::new(&folder);
            let mut answer =
                PendingAnswer::new("p1/901/wrong_test/green-2", Some(t(T1)), choice, t(A))
                    .with_judged(Some(&"a".repeat(64)));
            if let Some(text) = note {
                answer = answer.with_note(PendingNote::new(text).unwrap());
            }
            store.append(&answer).unwrap();
            let path = folder.join(PENDING_ANSWERS_FILE);
            let saved = fs::read_to_string(&path).unwrap();
            let v: Value = serde_json::from_str(saved.trim()).unwrap();
            assert_eq!(
                v,
                json!({"v":2,"id":answer.id(),"at_row":T1,"choice":choice.name(),"at":A,"note":note,"judged":"a".repeat(64)})
            );
            assert_eq!(store.answers().unwrap(), [answer.clone()]);
            for judged in [
                None,
                Some(json!(null)),
                Some(json!(7)),
                Some(json!({"digest":"a".repeat(64)})),
            ] {
                let mut bad = v.clone();
                if let Some(judged) = judged {
                    bad["judged"] = judged;
                } else {
                    bad.as_object_mut().unwrap().remove("judged");
                }
                fs::write(&path, format!("{bad}\n")).unwrap();
                assert_eq!(store.answers().unwrap(), [answer.clone().with_judged(None)]);
            }
            let reference = AnswerRef::new(t(A), choice, note.is_some());
            let row = JournalRow::Start(
                AttemptStart::new(
                    AttemptKey::new("901", Phase::Green, 3),
                    &Role {
                        agent: "codex".into(),
                        model: None,
                        effort: None,
                    },
                    t(A1),
                    "none",
                )
                .with_answer(reference),
            );
            let journal = JournalFiles::new();
            journal.open(&c.0).unwrap();
            journal.append(&row).unwrap();
            assert_eq!(JournalFiles::new().open(&c.0).unwrap().rows(), [row]);
            let line: Value = serde_json::from_str(
                fs::read_to_string(c.0.join("orq/journal.jsonl"))
                    .unwrap()
                    .trim(),
            )
            .unwrap();
            assert_eq!(
                line["answer"],
                json!({"at":A,"choice":choice.name(),"note":note.is_some()})
            );
        }
    }
    for choice in [PendingChoice::Retry, PendingChoice::Hold] {
        for note in [false, true] {
            let c = Case::new();
            let store = AnswerFiles::new(&c.folder());
            let mut answer = PendingAnswer::new("p1/901/refused/red-1", Some(t(T1)), choice, t(A))
                .with_judged(Some("ignored"));
            if note {
                answer = answer.with_note(PendingNote::new("a note").unwrap());
            }
            store.append(&answer).unwrap();
            let v: Value = serde_json::from_str(
                fs::read_to_string(c.folder().join(PENDING_ANSWERS_FILE))
                    .unwrap()
                    .trim(),
            )
            .unwrap();
            assert!(v.get("judged").is_none());
            assert_eq!(v["v"], if note { 2 } else { 1 });
            assert_eq!(store.answers().unwrap(), [answer]);
        }
    }
}
