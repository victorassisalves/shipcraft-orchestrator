//! Item 146: only a usable kept report can be judged by a person.
#![allow(dead_code)]
include!("fixtures/pending_repaired_support.rs");
use PendingChoice::{Hold, Retry, TestRight, TestWrong};
const LP: &str = ".shipcraft/locks/4defac81cc18.json";
fn sha(c: char) -> Sha {
    Sha::parse(&c.to_string().repeat(40)).unwrap()
}
fn start(i: &str, phase: Phase, n: u32, at: i64, red: Option<Sha>) -> AttemptStart {
    let mut s = AttemptStart::new(
        AttemptKey::new(i, phase, n),
        &Role {
            agent: "codex".into(),
            model: None,
            effort: None,
        },
        t(at),
        "none",
    )
    .with_lock(LP);
    if let Some(r) = red {
        s = s.with_red_commit(r);
    }
    s
}
fn rows(i: &str, mode: &str) -> Vec<JournalRow> {
    let mut r = vec![
        JournalRow::Start(start(i, Red, 1, 0, None)),
        JournalRow::End(
            AttemptEnd::new(AttemptKey::new(i, Red, 1), t(1), EndOk)
                .with_lock(LP)
                .with_red_commit(sha('a')),
        ),
        JournalRow::Start(start(i, Green, 1, 2, Some(sha('a')))),
        JournalRow::End(
            AttemptEnd::new(AttemptKey::new(i, Green, 1), t(3), WrongTest)
                .with_wrong_test("demo::says_four", kept(i, 1).to_str().unwrap()),
        ),
    ];
    if mode == "second" {
        r.extend([
            JournalRow::Start(start(i, Red, 2, 4, None).with_repair(None)),
            JournalRow::End(
                AttemptEnd::new(AttemptKey::new(i, Red, 2), t(5), EndOk)
                    .with_lock(LP)
                    .with_red_commit(sha('b')),
            ),
            JournalRow::Start(start(i, Green, 2, 6, Some(sha('b')))),
            JournalRow::End(
                AttemptEnd::new(AttemptKey::new(i, Green, 2), t(7), WrongTest)
                    .with_wrong_test("demo::says_four", kept(i, 2).to_str().unwrap()),
            ),
        ]);
    } else if ["refused", "failed", "no-session", "repaired", "interrupted"].contains(&mode) {
        r.push(JournalRow::Start(
            start(i, Red, 2, 4, None).with_repair(None),
        ));
        let result = match mode {
            "failed" | "no-session" => Failed,
            "interrupted" => AttemptResult::Interrupted,
            _ => Refused,
        };
        let mut end = AttemptEnd::new(AttemptKey::new(i, Red, 2), t(5), result);
        if mode != "no-session" {
            end = end.with_session(&SessionEnd::new(Some(3), false));
        }
        if mode == "repaired" {
            end = end.with_red_commit(sha('b'));
        }
        r.push(JournalRow::End(end));
    }
    r
}
struct Evidence;
impl PendingEvidence for Evidence {
    fn common_dir(&self, p: &Path) -> Result<PathBuf, ToolError> {
        Ok(p.join(".git"))
    }
    fn item_file(&self, p: &Path, i: &str) -> Option<PathBuf> {
        (i != "905").then(|| p.join(format!("docs/items/item-{i}-w.md")))
    }
    fn is_file(&self, _: &Path) -> bool {
        true
    }
    fn modified(&self, _: &Path) -> Option<Timestamp> {
        None
    }
    fn head_text(&self, _: &Path, _: u64) -> Result<Option<String>, ToolError> {
        Ok(None)
    }
    fn tail_text(&self, _: &Path, _: u64) -> Result<Option<String>, ToolError> {
        Ok(None)
    }
}
fn setup(ids: &[(&str, &str)]) -> Fakes {
    let mut f = Fakes::new("p1");
    for (id, _) in ids {
        f.item(id, Areas::whole());
    }
    f.list("main", &ids.iter().map(|(i, _)| *i).collect::<Vec<_>>());
    f.rows(ids.iter().flat_map(|(i, m)| rows(i, m)).collect());
    f
}
fn gather(
    f: &Fakes,
    entries: &[QueueEntry],
    answers: &[PendingAnswer],
) -> (QueueSpec, StatusView, PendingView) {
    let spec = QueueSpec::new(
        Path::new("/q/person's queue.toml"),
        entries,
        &[f.project()],
        QueueLimits::new(20, 20, 20),
        &[],
    );
    let ids = entries.iter().map(QueueEntry::item).collect::<Vec<_>>();
    let projects = [gather_project(
        &f.project(),
        &ids,
        &f.ports().with_answers(answers),
    )];
    let status = view(&spec, &projects);
    let pending = pending_view(&spec, &status, &Evidence, Path::new("shipmaster"));
    (spec, status, pending)
}
fn kept(i: &str, n: u32) -> PathBuf {
    PathBuf::from(format!(
        "/w/p1/.git/orq/items/{i}/wrong-test/green-{n}.json"
    ))
}
fn report() -> WrongTestReport {
    WrongTestReport::new("demo::says_four", "The item says 4.").unwrap()
}
fn offer(v: PendingView, s: &StatusView, i: &str, n: u32, c: char) -> PendingView {
    let id = v
        .entries()
        .iter()
        .find(|e| e.item() == Some(i))
        .unwrap()
        .id()
        .to_owned();
    v.with_judge(
        s,
        &id,
        &JudgeRead::new(
            &format!("item/{i}-w"),
            sha(c),
            Some((&kept(i, n), &report())),
        ),
    )
}
fn expected_next(file: &Path, id: &str, test: &str) -> String {
    let file = pending_shell_quote(file.to_str().unwrap());
    let id = pending_shell_quote(id);
    format!(
        "decide whether {test} is wrong; the report says why the GREEN thinks so; then run shipmaster answer {file} {id} test_wrong, and a new RED session repairs the test, or shipmaster answer {file} {id} test_right, and a new GREEN session keeps it; both take a note with --note; the repair by hand that AGENTS.md describes also works"
    )
}
#[test]
fn a_reported_test_takes_a_verdict() {
    let f = setup(&[
        ("901", "second"),
        ("902", "first"),
        ("903", "first"),
        ("906", "refused"),
        ("907", "failed"),
    ]);
    let entries = ["901", "902", "903", "906", "907"].map(|i| now("p1", i));
    let (_, _, initial) = gather(&f, &entries, &[]);
    let held = &initial.entries()[2];
    let hold = PendingAnswer::new(held.id(), held.at_row(), Hold, t(20));
    let (_, status, before) = gather(&f, &entries, &[hold]);
    assert_eq!(
        before.judge_checkouts(&status),
        before
            .entries()
            .iter()
            .map(|e| (
                e.id().into(),
                w(e.item().unwrap()),
                if e.item() == Some("901") { 2 } else { 1 }
            ))
            .collect::<Vec<_>>()
    );
    let mut after = before.clone();
    for (i, n, c) in [
        ("901", 2, 'b'),
        ("902", 1, 'a'),
        ("903", 1, 'a'),
        ("906", 1, 'a'),
        ("907", 1, 'a'),
    ] {
        after = offer(after, &status, i, n, c);
    }
    for (b, a) in before.entries().iter().zip(after.entries()) {
        let i = a.item().unwrap();
        let n = if i == "901" { 2 } else { 1 };
        let c = if n == 2 { 'b' } else { 'a' };
        assert_eq!(
            a.accepts()
                .iter()
                .map(|a| (a.choice(), a.note().name()))
                .collect::<Vec<_>>(),
            [(TestWrong, "optional"), (TestRight, "optional")]
        );
        assert_eq!(
            a.next(),
            expected_next(after.file(), a.id(), "test demo::says_four")
        );
        assert_eq!(
            (
                a.id(),
                a.action(),
                a.reason(),
                a.answer_choices(),
                a.command(),
                a.held(),
                a.answer(),
                a.at_row()
            ),
            (
                b.id(),
                b.action(),
                b.reason(),
                b.answer_choices(),
                b.command(),
                b.held(),
                b.answer(),
                b.at_row()
            )
        );
        assert_eq!(
            (
                a.branches(),
                a.item_file(),
                a.journal(),
                a.log(),
                a.worktree(),
                a.pr(),
                a.refusal(),
                a.decisions(),
                a.merged()
            ),
            (
                b.branches(),
                b.item_file(),
                b.journal(),
                b.log(),
                b.worktree(),
                b.pr(),
                b.refusal(),
                b.decisions(),
                b.merged()
            )
        );
        assert_eq!(a.wrong_test(), Some("demo::says_four"));
        assert_eq!(a.wrong_test_report(), Some(kept(i, n).as_path()));
        for choice in [TestWrong, TestRight] {
            let answer = pending_answer(&after, a.id(), choice, t(30)).unwrap();
            assert_eq!(
                answer.judged(),
                Some(judged_report(n, sha(c), &report()).as_str())
            );
            assert_eq!(
                pending_answer_with_note(
                    &after,
                    a.id(),
                    choice,
                    t(30),
                    &PendingNote::new("keep the contract").unwrap()
                )
                .unwrap()
                .judged(),
                answer.judged()
            );
            assert!(!a.answer_choices().contains(&choice));
        }
        assert_eq!(
            pending_answer(&after, a.id(), Hold, t(30))
                .unwrap()
                .judged(),
            None
        );
    }
    assert!(after.entries()[2].held());
    assert_eq!(
        after
            .to_string()
            .lines()
            .filter(|l| l.starts_with("p1/903/"))
            .count(),
        1
    );
    let mut f = setup(&[("901", "first")]);
    if let JournalRow::End(e) = f.journal.rows.last_mut().unwrap() {
        *e = AttemptEnd::new(e.key().clone(), e.at(), WrongTest);
    }
    let (_, status, v) = gather(&f, &[now("p1", "901")], &[]);
    let v = offer(v, &status, "901", 1, 'a');
    assert_eq!(
        v.entries()[0].next(),
        expected_next(v.file(), v.entries()[0].id(), "the reported test")
    );
    assert_eq!(
        judged_report(1, sha('a'), &report()),
        "ef0a02d292132c107bf5dd96b8417e57a412aea4130406dcaf784e864bf88b02"
    );
    for other in [
        judged_report(2, sha('a'), &report()),
        judged_report(1, sha('b'), &report()),
        judged_report(
            1,
            sha('a'),
            &WrongTestReport::new("demo::other", "The item says 4.").unwrap(),
        ),
        judged_report(
            1,
            sha('a'),
            &WrongTestReport::new("demo::says_four", "Another reason.").unwrap(),
        ),
    ] {
        assert_ne!(other, judged_report(1, sha('a'), &report()));
    }
    for choice in [TestWrong, TestRight] {
        assert_eq!(PendingChoice::parse(choice.name()), Some(choice));
    }
    for choice in [Hold, Retry] {
        assert_eq!(
            PendingAnswer::new("p1/901/refused/red-2", Some(t(5)), choice, t(30))
                .with_judged(Some("ignored"))
                .judged(),
            None
        );
    }
    // Only the cleaned strings a session sees contribute to the digest.
    let clean = WrongTestReport::new(" demo::says_four\x01 ", " The item says 4. ").unwrap();
    assert_eq!(
        judged_report(1, sha('a'), &clean),
        judged_report(1, sha('a'), &report())
    );
    let long = "x".repeat(32768);
    assert_eq!(
        judged_report(1, sha('a'), &WrongTestReport::new("t", &long).unwrap()),
        judged_report(
            1,
            sha('a'),
            &WrongTestReport::new("t", &format!("{long}not sent to a session")).unwrap()
        )
    );
    let retry = pending_answer_with_note(
        &after,
        after.entries()[3].id(),
        Retry,
        t(30),
        &PendingNote::new("don't lose me").unwrap(),
    )
    .unwrap_err();
    assert_eq!(retry.code(), "answer_note_not_taken");
    assert_eq!(
        retry.why(),
        "the item stopped in a wrong-test repair, and a retry does not go on with it, so no session would read the note"
    );
    assert_eq!(
        retry.next(),
        "give the note with the answer test_wrong or test_right"
    );
}
#[test]
fn what_a_run_cannot_use_is_not_offered() {
    for mode in [
        "old",
        "no-worktree",
        "no-file",
        "no-red",
        "no-session",
        "repaired",
        "interrupted",
        "green-refused",
        "merged",
        "branch",
        "head",
        "missing",
        "different-test",
        "unknown",
    ] {
        let item = if mode == "no-file" { "905" } else { "901" };
        let row_mode = if ["no-session", "repaired", "interrupted"].contains(&mode) {
            mode
        } else if mode == "merged" {
            "refused"
        } else {
            "first"
        };
        let mut f = setup(&[(item, row_mode)]);
        if mode == "old" {
            f.list("item/901-w", &[]);
        }
        if mode == "no-worktree" {
            f.list("main", &[]);
            f.branches(&["item/901-w"]);
        }
        if mode == "no-red" {
            f.journal.rows[1] = e(item, Red, 1, 1, EndOk);
            f.journal.rows[2] = JournalRow::Start(start(item, Green, 1, 2, None));
        }
        if mode == "green-refused" {
            *f.journal.rows.last_mut().unwrap() = e(item, Green, 1, 3, Refused);
        }
        if mode == "interrupted" {
            f.journal.rows.extend([
                JournalRow::Start(start(item, Red, 3, 6, None).with_repair(None)),
                e(item, Red, 3, 7, AttemptResult::Interrupted),
            ]);
        }
        let (_, status, mut v) = gather(&f, &[now("p1", item)], &[]);
        if mode == "merged" {
            v = v.with_merges(
                &status,
                "p1",
                &DeliveryRead::new(
                    vec![LockDelivery::new("4defac81cc18", "behavior", "merged")],
                    vec![],
                    vec![],
                ),
                Path::new("shipmaster"),
            );
        }
        let id = v.entries()[0].id().to_owned();
        let other = WrongTestReport::new("another::test", "why").unwrap();
        let path = kept(item, 1);
        let rep = if mode == "different-test" {
            &other
        } else {
            &report()
        };
        let branch = format!("item/{item}-w");
        let read = JudgeRead::new(
            if mode == "branch" {
                "item/901-other"
            } else {
                &branch
            },
            sha(if mode == "head" { 'c' } else { 'a' }),
            if mode == "missing" {
                None
            } else {
                Some((&path, rep))
            },
        );
        assert_eq!(
            v.clone().with_judge(
                &status,
                if mode == "unknown" {
                    "p1/999/no_rows"
                } else {
                    &id
                },
                &read
            ),
            v,
            "{mode}"
        );
    }
}
#[test]
fn a_verdict_passes_a_wrong_test_end() {
    for mode in ["first", "refused", "failed"] {
        for choice in [TestWrong, TestRight] {
            let f = setup(&[("901", mode)]);
            let entries = [now("p1", "901")];
            let (_, _, p) = gather(&f, &entries, &[]);
            let e = &p.entries()[0];
            let a = PendingAnswer::new(e.id(), e.at_row(), choice, t(20));
            let (_, status, _) = gather(&f, &entries, std::slice::from_ref(&a));
            assert!(
                matches!(
                    plan(&status).entries()[0].state(),
                    EntryState::CanStart(StartKind::Resume)
                ),
                "{mode} {choice:?}"
            );
            assert_eq!(plan(&status).starts().len(), 1);
            assert_eq!(
                pending_carried_answer(std::slice::from_ref(&a), "p1", "901", &f.journal.rows),
                Some(&a)
            );
            let mut killed = f.journal.rows.clone();
            killed.push(JournalRow::Start(
                start("901", Green, 2, 21, Some(sha('a'))).with_answer(AnswerRef::new(
                    a.at(),
                    choice,
                    false,
                )),
            ));
            assert_eq!(
                pending_carried_answer(std::slice::from_ref(&a), "p1", "901", &killed),
                Some(&a)
            );
            killed.push(e_row("901", Green, 2, 22, AttemptResult::Interrupted));
            assert_eq!(
                pending_carried_answer(std::slice::from_ref(&a), "p1", "901", &killed),
                Some(&a)
            );
            for answers in [
                vec![],
                vec![
                    a.clone(),
                    PendingAnswer::new(e.id(), e.at_row(), Hold, t(21)),
                ],
                vec![PendingAnswer::new(e.id(), Some(t(-1)), choice, t(20))],
            ] {
                let (_, status, _) = gather(&f, &entries, &answers);
                assert!(plan(&status).starts().is_empty());
            }
            assert!(
                pending_current_answer(
                    std::slice::from_ref(&a),
                    "p1",
                    "901",
                    e.at_row(),
                    Some(t(20))
                )
                .is_none()
            );
        }
    }
    let f = setup(&[("901", "first")]);
    let (_, _, p) = gather(&f, &[now("p1", "901")], &[]);
    let e = &p.entries()[0];
    let a = PendingAnswer::new(e.id(), e.at_row(), Retry, t(20));
    let (_, s, _) = gather(&f, &[now("p1", "901")], &[a]);
    assert!(plan(&s).starts().is_empty());
    let a = PendingAnswer::new(e.id(), e.at_row(), TestRight, t(20));
    let (_, s, _) = gather(&f, &[QueueEntry::new("p1", "901", QueueList::Next)], &[a]);
    assert!(plan(&s).starts().is_empty());
    // The verdict shares retry's scheduling and area gates, and an older start is spent.
    let base = || {
        ItemFacts::new("901")
            .with_worktree()
            .with_rows(&rows("901", "first"))
            .with_verdict(t(20))
    };
    for (at, can_start) in [(19, true), (20, false), (21, false)] {
        let started = StartedHere::new(
            QueueStart::new("p1", "901", StartKind::Resume, Areas::whole()),
            false,
        )
        .with_at(t(at));
        let result = plan_queue(
            &[now("p1", "901")],
            &[QueueProject::new("p1", 2)],
            &[ProjectFacts::new("p1").with_item(base())],
            &QueueLimits::new(2, 2, 2),
            &[started],
        );
        assert_eq!(result.starts().len(), usize::from(can_start));
    }
    let result = plan_queue(
        &[now("p1", "901"), now("p1", "902")],
        &[QueueProject::new("p1", 2)],
        &[ProjectFacts::new("p1")
            .with_item(base())
            .with_item(ItemFacts::new("902").with_worktree().with_item_lock())],
        &QueueLimits::new(2, 2, 2),
        &[],
    );
    assert!(matches!(
        result.entries()[0].state(),
        EntryState::Waits(WaitReason::AreaHeld { .. })
    ));
    let result = plan_queue(
        &[now("p1", "901")],
        &[QueueProject::new("p1", 2)],
        &[ProjectFacts::new("p1").with_item(base().with_old_layout())],
        &QueueLimits::new(2, 2, 2),
        &[],
    );
    assert!(result.starts().is_empty());
}
fn e_row(i: &str, p: Phase, n: u32, d: i64, r: AttemptResult) -> JournalRow {
    e(i, p, n, d, r)
}

fn plan(s: &StatusView) -> QueuePlan {
    let facts = s
        .projects()
        .iter()
        .filter_map(ProjectView::facts)
        .collect::<Vec<_>>();
    let entries = s
        .entries()
        .iter()
        .map(|e| e.entry().clone())
        .collect::<Vec<_>>();
    plan_queue(
        &entries,
        &[QueueProject::new("p1", 20)],
        &facts,
        &s.limits(),
        &[],
    )
}
