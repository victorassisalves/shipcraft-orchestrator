//! Item 147: the merge entry and interrupt state follow each change round.
#![allow(dead_code, unused_imports)]
include!("fixtures/pending_repaired_support.rs");
const H: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const U: &str = "https://example.invalid/pull/13";
fn wait() -> String {
    format!(
        "shipmaster: waiting for your merge of PR #13 (shipcraft merge 13, or the button on {U}); shipmaster never merges\n"
    )
}
struct Busy;
impl ItemLocks for Busy {
    fn take(&self, _: &str, _: &str, _: &Areas, _: Timestamp) -> Result<ItemLockTake, ToolError> {
        panic!("read only")
    }
    fn probe(&self, _: &str, i: &str) -> Result<Option<ItemLockState>, ToolError> {
        Ok(Some(ItemLockState::new(
            true,
            Some(ItemHolder::new(4242, "p1", i, Areas::whole(), t(0))),
        )))
    }
}
struct Evidence(String);
impl PendingEvidence for Evidence {
    fn common_dir(&self, p: &Path) -> Result<PathBuf, ToolError> {
        Ok(p.join(".git"))
    }
    fn item_file(&self, p: &Path, i: &str) -> Option<PathBuf> {
        Some(p.join(format!("docs/items/item-{i}-w.md")))
    }
    fn is_file(&self, _: &Path) -> bool {
        true
    }
    fn modified(&self, _: &Path) -> Option<Timestamp> {
        Some(t(100_000))
    }
    fn head_text(&self, _: &Path, _: u64) -> Result<Option<String>, ToolError> {
        Ok(None)
    }
    fn tail_text(&self, _: &Path, _: u64) -> Result<Option<String>, ToolError> {
        Ok(Some(self.0.clone()))
    }
}
fn check_case(name: &str) {
    let h = Sha::parse(H).unwrap();
    if name == "names" {
        assert_eq!(PendingChoice::parse("change"), Some(PendingChoice::Change));
        assert_eq!(FixReason::parse("change"), Some(FixReason::Change));
        assert_eq!(PendingChoice::Change.name(), "change");
        assert_eq!(FixReason::Change.name(), "change");
        for text in ["Change", "CHANGE", " change", "change ", "changes"] {
            assert_eq!(PendingChoice::parse(text), None);
            assert_eq!(FixReason::parse(text), None);
        }
    } else if name == "state" {
        let mut s = RunState::default();
        let e = RunEvent::FixStarted {
            role: "claude".into(),
            reason: FixReason::Change,
            round: 1,
            cap: 0,
            head: h,
        };
        assert_eq!(
            e.to_string(),
            format!("shipmaster: fix started: claude (change round 1) at {H}")
        );
        s.apply(&e);
        assert_eq!(s.fix_round(), Some(h));
        assert_eq!(s.step(), Some(RunStep::Fix));
        s.apply(&RunEvent::MergeWait {
            number: 13,
            url: U.into(),
        });
        assert_eq!(s.fix_round(), None);
        assert_eq!(s.step(), Some(RunStep::MergeWait));
    } else if name == "held" {
        let a = PendingAnswer::new("p1/901/merge_wait", Some(t(1)), PendingChoice::Change, t(3));
        assert_eq!(
            pending_current_answer(std::slice::from_ref(&a), "p1", "901", Some(t(1)), None),
            None
        );
        let hold = PendingAnswer::new(a.id(), a.at_row(), PendingChoice::Hold, t(2));
        let answers = [hold.clone(), a];
        for lock in [None, Some(t(4))] {
            assert_eq!(
                pending_current_answer(&answers, "p1", "901", Some(t(1)), lock),
                Some(&hold)
            );
        }
    } else if name == "entry" {
        let mut f = Fakes::new("p1");
        f.item("901", Areas::whole());
        f.list("main", &["901"]);
        f.rows(vec![e("901", Green, 1, 1, EndOk)]);
        let spec = QueueSpec::new(
            Path::new("/q/queue with space.toml"),
            &[now("p1", "901")],
            &[f.project()],
            QueueLimits::new(2, 2, 1),
            &[],
        );
        let ports = StatusPorts::new(&f.git, &f.journal, &Runs, &Busy, &f.items);
        let status = view(&spec, &[gather_project(&f.project(), &["901"], &ports)]);
        let log = Evidence(format!("shipmaster: pr #13 {U} at {H}\n{}", wait()));
        let pending = pending_view(&spec, &status, &log, Path::new("shipmaster"));
        let entry = &pending.entries()[0];
        assert_eq!(entry.action(), "merge");
        assert!(entry.answer_choices().is_empty());
        assert!(!entry.held());
        assert_eq!(
            entry
                .accepts()
                .iter()
                .map(|a| (a.choice(), a.note()))
                .collect::<Vec<_>>(),
            [(PendingChoice::Change, PendingNoteRule::Required)]
        );
        let missing =
            pending_answer(&pending, entry.id(), PendingChoice::Change, t(3)).unwrap_err();
        assert_eq!(missing.code(), "answer_note_missing");
        assert_eq!(
            missing.text(),
            "shipmaster refused: the answer change needs a note\nWhy: the note is the change you ask for\nNext: give it on standard input with --note, then run shipmaster answer again"
        );
        assert_eq!(
            missing.args(),
            &[
                ("id", entry.id().to_owned()),
                ("choice", "change".to_owned())
            ]
        );
        let note = PendingNote::new("Keep é.").unwrap();
        let answer =
            pending_answer_with_note(&pending, entry.id(), PendingChoice::Change, t(3), &note)
                .unwrap();
        assert_eq!(answer.note(), Some(&note));
        assert_eq!(
            pending_change_text(entry, &answer),
            format!(
                "shipmaster: answered {} with change, for PR #13 at {H}; the shipmaster run that waits for the merge starts a fix session with it; do not merge until it waits again; its note of {} bytes goes to the next session of the item",
                entry.id(),
                note.text().len()
            )
        );
    } else {
        let mut log = format!("shipmaster: pr #13 {U} at {H}\n{}", wait());
        let start = format!("shipmaster: fix started: claude (change round 1) at {H}\n");
        assert!(pending_log_facts(&log).merge_wait());
        log += &start;
        assert!(!pending_log_facts(&log).merge_wait());
        log += "shipmaster refused: the fix session changed nothing (claude, exit 0)\nWhy: nothing left\nNext: ask again\n";
        log += &wait();
        let facts = pending_log_facts(&log);
        assert!(facts.merge_wait());
        assert!(facts.refusal().is_some());
        assert_eq!(facts.pr(), Some((13, U)));
        log += &start.replace("round 1", "round 2");
        assert!(!pending_log_facts(&log).merge_wait());
        log += &format!("shipmaster: fix committed at {H}\n{}", wait());
        let facts = pending_log_facts(&log);
        assert!(facts.merge_wait());
        assert_eq!(facts.refusal(), None);
        log += &format!("shipmaster: fix started: claude (ci round 1 of 2) at {H}\n");
        let facts = pending_log_facts(&log);
        assert!(facts.merge_wait());
        assert_eq!(facts.refusal(), None);
    }
}
#[test]
fn the_log_and_the_run_state_follow_a_change() {
    let mut failed = vec![];
    for name in ["names", "state", "held", "entry", "log"] {
        if std::panic::catch_unwind(|| check_case(name)).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed parts: {failed:?}");
}
