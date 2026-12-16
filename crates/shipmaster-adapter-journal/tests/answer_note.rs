//! Item 145: notes live in answers, and only their reference lives in the journal.
#![allow(dead_code, unused_imports)]
include!("fixtures/note_support.rs");
use shipmaster_adapter_journal::JournalFiles;
#[test]
fn answer_lines_of_both_versions() {
    let c = Case::new();
    let f = c.folder();
    let p = f.join(PENDING_ANSWERS_FILE);
    let store = AnswerFiles::new(&f);
    let plain = a1();
    store.append(&plain).unwrap();
    let plain_line = format!("{}\n", value(&plain, "retry"));
    assert_eq!(fs::read_to_string(&p).unwrap(), plain_line);
    let text = "author: é\nquote \" and\ttab";
    let noted = plain.clone().with_note(PendingNote::new(text).unwrap());
    store.append(&noted).unwrap();
    let mut v = value(&plain, "retry");
    v["v"] = json!(2);
    v["note"] = json!(text);
    assert_eq!(
        fs::read_to_string(&p).unwrap(),
        format!("{plain_line}{v}\n")
    );
    let mut bytes = String::new();
    let mut expected = vec![];
    for (line, answer) in [
        (value(&plain, "retry"), plain.clone()),
        (v.clone(), noted.clone()),
        (
            {
                let mut x = v.clone();
                x["note"] = Value::Null;
                x
            },
            plain.clone(),
        ),
        (
            {
                let mut x = value(&plain, "retry");
                x["note"] = json!("ignored");
                x
            },
            plain.clone(),
        ),
    ] {
        bytes += &format!("{line}\n");
        expected.push(answer);
    }
    let mut bad = vec![];
    let mut missing = v.clone();
    missing.as_object_mut().unwrap().remove("note");
    bad.push(missing);
    for note in [json!(""), json!("  "), json!(23), json!("a".repeat(8193))] {
        let mut x = v.clone();
        x["note"] = note;
        bad.push(x);
    }
    for (key, val) in [("choice", json!("later")), ("v", json!(3))] {
        let mut x = v.clone();
        x[key] = val;
        bad.push(x);
    }
    for line in bad {
        bytes += &format!("{line}\n{v}\n");
        expected.push(noted.clone());
    }
    bytes += &v.to_string(); // a complete but unterminated last line is not read
    fs::write(&p, &bytes).unwrap();
    assert_eq!(store.answers().unwrap(), expected);
    assert_eq!(fs::read_to_string(&p).unwrap(), bytes);
}
fn start(attempt: u32) -> AttemptStart {
    AttemptStart::new(
        AttemptKey::new("901", Phase::Green, attempt),
        &Role {
            agent: "codex".into(),
            model: None,
            effort: None,
        },
        t(T1),
        "none",
    )
}
#[test]
fn the_start_row_names_its_answer() {
    let c = Case::new();
    let j = JournalFiles::new();
    j.open(&c.0).unwrap();
    let p = c.0.join("orq/journal.jsonl");
    let plain = JournalRow::Start(start(1));
    j.append(&plain).unwrap();
    let value: Value = serde_json::from_str(fs::read_to_string(&p).unwrap().trim()).unwrap();
    assert!(value.get("answer").is_none());
    for note in [true, false] {
        let reference = AnswerRef::new(t(A), PendingChoice::Retry, note);
        assert_eq!(
            (reference.at(), reference.choice(), reference.note()),
            (t(A), PendingChoice::Retry, note)
        );
        let row = JournalRow::Start(start(1).with_answer(reference));
        fs::write(&p, "").unwrap();
        let j = JournalFiles::new();
        j.open(&c.0).unwrap();
        j.append(&row).unwrap();
        let bytes = fs::read_to_string(&p).unwrap();
        let v: Value = serde_json::from_str(bytes.trim()).unwrap();
        assert_eq!(v["answer"], json!({"at":A,"choice":"retry","note":note}));
        assert_eq!(JournalFiles::new().open(&c.0).unwrap().rows(), &[row]);
    }
    let reference = json!({"at":A,"choice":"retry","note":true});
    let mut unknown = value.clone();
    unknown["answer"] = reference.clone();
    unknown["answer"]["choice"] = json!("later");
    fs::write(&p, format!("{unknown}\n")).unwrap();
    let read = JournalFiles::new().open(&c.0).unwrap();
    assert!(read.skipped().is_empty());
    assert_eq!(read.rows(), std::slice::from_ref(&plain));
    let mut bad = vec![json!(7), json!(null), json!("retry")];
    for key in ["at", "choice", "note"] {
        let mut x = reference.clone();
        x.as_object_mut().unwrap().remove(key);
        bad.push(x);
    }
    for (key, val) in [
        ("at", json!("no time")),
        ("at", json!(3)),
        ("choice", json!(3)),
        ("note", json!("true")),
    ] {
        let mut x = reference.clone();
        x[key] = val;
        bad.push(x);
    }
    let mut after = value.clone();
    after["attempt"] = json!(3);
    let after_row = JournalRow::Start(start(3));
    for answer in bad {
        let mut bad_row = value.clone();
        bad_row["attempt"] = json!(2);
        bad_row["answer"] = answer;
        fs::write(&p, format!("{value}\n{bad_row}\n{after}\n")).unwrap();
        let read = JournalFiles::new().open(&c.0).unwrap();
        assert_eq!(read.skipped(), [2], "{bad_row}");
        assert_eq!(read.rows(), &[plain.clone(), after_row.clone()]);
    }
}
