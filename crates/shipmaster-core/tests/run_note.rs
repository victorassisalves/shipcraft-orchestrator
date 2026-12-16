//! Item 145: one answer reaches only the first session of a run.
#![allow(dead_code)]
include!("../../shipmaster-cli/tests/fixtures/me.rs");
include!("fixtures/repair_resume_support.rs");
struct Answers {
    value: Result<Vec<PendingAnswer>, ToolError>,
    reads: std::cell::Cell<usize>,
}
impl PendingAnswerStore for Answers {
    fn answers(&self) -> Result<Vec<PendingAnswer>, ToolError> {
        self.reads.set(self.reads.get() + 1);
        self.value.clone()
    }
    fn append(&self, _: &PendingAnswer) -> Result<(), ToolError> {
        panic!("a run only reads answers")
    }
}
fn answer(item: &str, row: Option<Timestamp>, note: bool) -> PendingAnswer {
    let answer = PendingAnswer::new(
        &format!("p1/{item}/refused/green-1"),
        row,
        PendingChoice::Retry,
        t(0),
    );
    if note {
        answer.with_note(PendingNote::new("author: keep the exact key=value\nnext line").unwrap())
    } else {
        answer
    }
}
fn store(a: PendingAnswer) -> Answers {
    Answers {
        value: Ok(vec![a]),
        reads: std::cell::Cell::new(0),
    }
}
fn noted(
    j: &JournalFake<'_>,
    x: &FixFake<'_>,
    k: Option<&KeptFake<'_>>,
    answers: Option<&Answers>,
    packs: bool,
) -> (Result<ItemRun, Refusal>, Vec<String>) {
    let f = j.f;
    let run = RunPorts::new(f, f, f, f, f, f, f);
    let green = GreenPorts::new(&run, f);
    let pr = PrPorts::new(&green, f, f, f);
    let journal = JournalPorts::new(&pr, j, j, j, j);
    let probe = Probe {
        f,
        result: Ok(None),
    };
    let resume = ResumePorts::new(&journal, &probe);
    let shipcraft = ShipcraftFixFake(x);
    let notes = NotesFake(x);
    let range = RangeFake(x);
    let mut ports =
        FixPorts::new(&resume, &shipcraft, &notes, &range).with_caps(Caps { ci: 3, review: 3 });
    if let Some(k) = k {
        ports = ports.with_repairs(k, k, k, k);
    }
    if let Some(a) = answers {
        ports = ports.with_answers(a, "p1");
    }
    if packs {
        ports = ports.with_packs(&Packs, &Packs);
    }
    let mut lines = vec![];
    let result = run_with_fixes(
        "/work/project",
        f.spec.id(),
        "main",
        Duration::from_secs(3),
        Duration::from_secs(30),
        &ports,
        &mut |line| {
            f.call(line);
            lines.push(line.into());
        },
    );
    (result, lines)
}
fn verify(f: &Fake, j: &JournalFake<'_>, a: &PendingAnswer, lines: &[String], phase: Phase) {
    let requests = f.requests.borrow();
    assert!(!requests.is_empty());
    assert_eq!(requests[0].phase(), phase);
    let block = a.note().map(PendingNote::block);
    assert_eq!(requests[0].input(), block.as_deref());
    for req in requests.iter().skip(1) {
        assert_eq!(req.input(), None);
    }
    let rows = j.rows.borrow();
    let starts: Vec<_> = rows
        .iter()
        .filter_map(|r| match r {
            JournalRow::Start(s) => Some(s),
            _ => None,
        })
        .collect();
    assert!(!starts.is_empty());
    assert_eq!(
        starts[0].answer(),
        Some(AnswerRef::new(
            a.at(),
            PendingChoice::Retry,
            a.note().is_some()
        ))
    );
    for s in starts.iter().skip(1) {
        assert_eq!(s.answer(), None);
    }
    let note_lines: Vec<_> = lines
        .iter()
        .filter(|l| l.contains("the answer retry goes to this"))
        .collect();
    if let Some(note) = a.note() {
        let expected = format!(
            "shipmaster: the answer retry goes to this {} session, with a note of {} bytes",
            phase.name(),
            note.text().len()
        );
        assert_eq!(note_lines, vec![&expected]);
        let calls = f.calls();
        let pos = calls.iter().position(|l| l == &expected).unwrap();
        assert_eq!(
            calls[pos + 1..]
                .iter()
                .find(|s| s.as_str() == "run" || s.starts_with("shipmaster:"))
                .map(String::as_str),
            Some("run")
        );
        assert!(!requests[0].prompt().contains(note.text()));
        assert!(!lines.join("\n").contains(note.text()));
    } else {
        assert!(note_lines.is_empty());
    }
}
#[test]
fn the_first_session_takes_the_answer() {
    for note in [false, true] {
        for mode in ["fresh-red", "green", "mechanical", "repair"] {
            let f = match mode {
                "fresh-red" => behavior(0),
                "green" => resumed_green(),
                "repair" => resumed(),
                _ => mechanical(),
            };
            let mut j = JournalFake::new(&f);
            let rows = match mode {
                "green" => vec![
                    s("002", Phase::Red, 1, &codex(), 0),
                    red_end(&session(), true),
                    e("002", Phase::Green, 1, 0, AttemptResult::Refused, None),
                ],
                "repair" => restart(None),
                _ => vec![],
            };
            let row = rows.last().map(row_at);
            set_rows(&mut j, rows);
            let a = answer(f.spec.id(), row, note);
            let answers = store(a.clone());
            let x = FixFake::new(&f);
            let r = RepairFake::empty(&f);
            *r.entries.borrow_mut() = vec![Ok(vec![]); 8].into();
            *r.reads.borrow_mut() = vec![Ok(None); 8].into();
            let k = KeptFake::new(&r);
            let (result, lines) = noted(
                &j,
                &x,
                (mode == "repair").then_some(&k),
                Some(&answers),
                true,
            );
            result.unwrap();
            verify(
                &f,
                &j,
                &a,
                &lines,
                if ["fresh-red", "repair"].contains(&mode) {
                    Phase::Red
                } else {
                    Phase::Green
                },
            );
            assert_eq!(answers.reads.get(), 1);
            // A note cannot change the kept pack or its version.
            let first = &f.requests.borrow()[0];
            let kind = if mode == "mechanical" {
                PackKind::Mechanical
            } else if first.phase() == Phase::Red {
                PackKind::Red
            } else {
                PackKind::Green
            };
            let mut pack = Pack::new(
                kind,
                &f.spec,
                if f.spec.id() == "002" {
                    "docs/items/item-002-rounds-and-sha.md"
                } else {
                    PATH
                },
            )
            .with_rules("# rules\nbe plain\n")
            .with_blueprint("version = 1\n")
            .with_env_names(&[]);
            if mode != "mechanical" {
                pack = pack.with_brief(if kind == PackKind::Red {
                    BRIEF
                } else {
                    GREEN_BRIEF
                });
            }
            if mode == "green" {
                pack = pack.with_red(LOCK, Some(sha(R)));
            }
            if mode == "repair" {
                pack = pack
                    .with_green_report("Test: t::b\nThe item says 4.")
                    .with_repair(LOCK, Some(sha(R)));
            }
            assert_eq!(first.prompt(), pack.text());
            let rows = j.rows.borrow();
            let start = rows
                .iter()
                .find_map(|r| match r {
                    JournalRow::Start(s) => Some(s),
                    _ => None,
                })
                .unwrap();
            if mode == "repair" {
                // The repair RED's start precedes building its pack (item 038).
                assert_eq!(start.pack(), "none");
            } else {
                assert_eq!(start.pack(), pack.version().to_string());
            }
        }
    }
}
#[test]
fn a_fix_under_its_cap_gets_the_note() {
    for reason in [FixReason::Ci, FixReason::Review] {
        let mut f = resumed_pr(false);
        f.branches = queue(vec![B.into(); 3]);
        f.dirty = queue(vec![vec![]; 3]);
        f.heads = queue([H, F1, F1, F2].map(|s| Ok(s.into())).to_vec());
        f.sessions = queue(vec![Ok(session()); 2]);
        f.lookup = queue(
            [H, F1, F2]
                .map(|h| Ok(Some(pr(PrState::Open, h, None))))
                .to_vec(),
        );
        f.statuses = queue(vec![
            Ok(if reason == FixReason::Ci {
                ci()
            } else {
                review()
            }),
            Ok(review()),
            Ok(good()),
        ]);
        f.views = queue(vec![Ok(pr(PrState::Merged, F2, Some(M)))]);
        let mut j = JournalFake::new(&f);
        let rows = baseline_rows("002");
        let row = rows.last().map(row_at);
        set_rows(&mut j, rows);
        let x = FixFake::new(&f);
        *x.ranges.borrow_mut() = vec![Ok(paths(&[FIX_PATH])); 2].into();
        *x.reviews.borrow_mut() = vec![Ok(Some(comment())); 2].into();
        let a = answer("002", row, true);
        let answers = store(a.clone());
        let (result, lines) = noted(&j, &x, None, Some(&answers), false);
        result.unwrap();
        verify(&f, &j, &a, &lines, Phase::Fix);
        assert_eq!(f.requests.borrow().len(), 2);
    }
}
#[test]
fn a_resumed_run_gives_the_note_again() {
    for fix in [false, true] {
        let mut f = if fix {
            resumed_pr(false)
        } else {
            resumed_green()
        };
        if fix {
            f.branches = queue(vec![B.into(); 2]);
            f.dirty = queue(vec![vec![]; 2]);
            f.heads = queue([H, F1].map(|s| Ok(s.into())).to_vec());
            f.lookup = queue(
                [H, F1]
                    .map(|h| Ok(Some(pr(PrState::Open, h, None))))
                    .to_vec(),
            );
            f.statuses = queue(vec![Ok(ci()), Ok(good())]);
            f.views = queue(vec![Ok(pr(PrState::Merged, F1, Some(M)))]);
            f.sessions = queue(vec![Ok(session())]);
        }
        let a = answer("002", Some(t(0)), true);
        let answers = store(a.clone());
        let mut j = JournalFake::new(&f);
        let mut rows = if fix {
            baseline_rows("002")
        } else {
            vec![
                s("002", Phase::Red, 1, &codex(), 0),
                red_end(&session(), true),
            ]
        };
        // The answer is to the last row before the killed attempt.
        let last = row_at(rows.last().unwrap());
        let a = PendingAnswer::new(a.id(), Some(last), a.choice(), a.at())
            .with_note(a.note().unwrap().clone());
        let answers = Answers {
            value: Ok(vec![a.clone()]),
            ..answers
        };
        let mut open = AttemptStart::new(
            AttemptKey::new("002", if fix { Phase::Fix } else { Phase::Green }, 1),
            &claude(),
            t(2),
            "none",
        )
        .with_answer(AnswerRef::new(a.at(), a.choice(), true))
        .with_lock(LOCK);
        if fix {
            open = open.with_fix(FixReason::Ci, sha(H));
        }
        rows.push(JournalRow::Start(open));
        set_rows(&mut j, rows);
        let x = FixFake::new(&f);
        let (result, lines) = noted(&j, &x, None, Some(&answers), false);
        result.unwrap();
        assert!(
            j.rows
                .borrow()
                .iter()
                .any(|r| matches!(r,JournalRow::End(e) if e.result()==AttemptResult::Interrupted))
        );
        verify(
            &f,
            &j,
            &a,
            &lines,
            if fix { Phase::Fix } else { Phase::Green },
        );
    }
}
#[test]
fn answers_that_cannot_be_read_do_not_stop_a_run() {
    for unreadable in [true, false] {
        let f = mechanical();
        let j = JournalFake::new(&f);
        let x = FixFake::new(&f);
        let answers = Answers {
            value: if unreadable {
                Err(fail(
                    "answers",
                    "cannot read /q/q.toml.orq/answers.jsonl: bad\n\x1bfile",
                ))
            } else {
                Ok(vec![PendingAnswer::new(
                    "p1/901/no_rows",
                    None,
                    PendingChoice::Retry,
                    t(10000),
                )])
            },
            reads: std::cell::Cell::new(0),
        };
        let (result, lines) = noted(&j, &x, None, Some(&answers), false);
        result.unwrap();
        let diagnostic = "shipmaster: the answers cannot be read: cannot read /q/q.toml.orq/answers.jsonl: badfile; this run goes on without them";
        assert_eq!(
            lines.iter().filter(|s| s.as_str() == diagnostic).count(),
            usize::from(unreadable)
        );
        if unreadable {
            assert_eq!(lines[0], diagnostic);
        }
        assert!(f.requests.borrow().iter().all(|r| r.input().is_none()));
        assert!(
            j.rows
                .borrow()
                .iter()
                .all(|r| !matches!(r,JournalRow::Start(s) if s.answer().is_some()))
        );
    }
}
#[test]
fn a_run_that_starts_no_session_keeps_the_answer() {
    for closed in [false, true] {
        let f = resumed_pr(false);
        if closed {
            *f.lookup.borrow_mut() = vec![Ok(Some(pr(PrState::Closed, H, None)))].into();
        }
        let mut j = JournalFake::new(&f);
        let rows = baseline_rows("002");
        let row = rows.last().map(row_at);
        set_rows(&mut j, rows);
        let mut a = answer("002", row, false);
        if let Ok(note) = PendingNote::new("kept") {
            a = a.with_note(note);
        }
        let answers = store(a);
        let x = FixFake::new(&f);
        let (result, lines) = noted(&j, &x, None, Some(&answers), false);
        assert_eq!(result.is_err(), closed);
        assert!(f.requests.borrow().is_empty());
        assert!(j.rows.borrow().is_empty());
        assert!(!lines.iter().any(|s| s.contains("the answer retry")));
    }
    let f = resumed();
    let mut j = JournalFake::new(&f);
    let mut rows = restart(None);
    let key = AttemptKey::new("002", Phase::Red, 2);
    *rows.last_mut().unwrap() = JournalRow::End(
        AttemptEnd::new(key, t(7), AttemptResult::Refused).with_session(&session()),
    );
    let row = rows.last().map(row_at);
    set_rows(&mut j, rows);
    let mut a = answer("002", row, false);
    if let Ok(note) = PendingNote::new("kept") {
        a = a.with_note(note);
    }
    let answers = store(a);
    let x = FixFake::new(&f);
    let r = RepairFake::empty(&f);
    let k = KeptFake::new(&r);
    let (result, lines) = noted(&j, &x, Some(&k), Some(&answers), false);
    assert!(result.unwrap_err().what().contains("wrong-test repair"));
    assert!(f.requests.borrow().is_empty());
    assert!(j.rows.borrow().is_empty());
    assert!(!lines.iter().any(|s| s.contains("the answer retry")));
}

fn row_at(row: &JournalRow) -> Timestamp {
    match row {
        JournalRow::Start(s) => s.at(),
        JournalRow::End(e) => e.at(),
        _ => panic!("session row expected"),
    }
}
