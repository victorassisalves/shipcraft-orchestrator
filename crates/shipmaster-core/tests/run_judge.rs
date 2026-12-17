//! Item 146: verdict delivery, work preservation and report identity.
#![allow(dead_code)]
include!("../../shipmaster-cli/tests/fixtures/me.rs");
include!("fixtures/judge_run_support.rs");
#[test]
fn test_wrong_sets_the_work_aside_first() {
    for note in [false, true] {
        let w = World::new(true, true);
        w.answer(TestWrong, note);
        let (r, lines) = w.run(false);
        assert!(r.is_ok(), "{r:?}");
        order(
            &w,
            &[
                "report:kept",
                &format!("report:read-kept:{KEPT2}"),
                "stash:list",
                "stash:push",
                "stash:list",
                "row:start:red",
                "agent:red",
                "redo",
                "stage_all",
                "commit:test: repair the RED for item 002",
                "stash:restore",
                "agent:green",
            ],
        );
        let ss = starts(&w);
        assert_eq!(
            ss.iter().map(|s| s.key().phase()).collect::<Vec<_>>(),
            [Phase::Red, Phase::Green]
        );
        assert_eq!(ss[0].stash(), Some(sha(S)));
        assert_eq!(ss[0].answer(), Some(AnswerRef::new(t(20), TestWrong, note)));
        assert_eq!(ss[1].answer(), None);
        assert!(w.snapshots.borrow()[0].1.is_empty());
        assert_eq!(w.snapshots.borrow()[1].1, paths(&[GREEN_PATH]));
        assert!(w.saved.borrow().is_empty());
        let line = answer_line(TestWrong, "red", note);
        assert_eq!(
            lines
                .iter()
                .filter(|s| s.starts_with("shipmaster: the answer"))
                .collect::<Vec<_>>(),
            [&line]
        );
        let calls = w.calls();
        assert_eq!(calls[at(&calls, &line, 0) + 1], "agent:red");
    }
    let mut w = World::new(true, true);
    w.push_error = true;
    w.answer(TestWrong, false);
    let (r, _) = w.run(false);
    assert_eq!(
        r.unwrap_err().what(),
        "git stash push failed during the wrong-test repair"
    );
    assert!(w.requests.borrow().is_empty());
    assert!(w.appended.borrow().is_empty());
    assert!(!w.calls().contains(&"stash:restore".into()));
    assert_eq!(w.calls().iter().filter(|s| *s == "stash:push").count(), 1);
}
#[test]
fn test_wrong_with_nothing_saved() {
    let w = World::new(true, false);
    w.answer(TestWrong, false);
    let (r, lines) = w.run(false);
    assert!(r.is_ok(), "{r:?}");
    assert_eq!(starts(&w)[0].stash(), None);
    assert!(lines.contains(&format!(
        "shipmaster: set aside: nothing to stash; report kept at {KEPT2}"
    )));
    assert!(
        !w.calls()
            .iter()
            .any(|s| s == "stash:push" || s == "stash:restore")
    );
}
#[test]
fn test_wrong_finds_the_entry_a_crash_left() {
    let w = World::new(false, false);
    *w.saved.borrow_mut() = vec![mine(), w.entry()];
    w.answer(TestWrong, false);
    let (r, _) = w.run(false);
    assert!(r.is_ok(), "{r:?}");
    assert_eq!(starts(&w)[0].stash(), Some(sha(S)));
    assert!(!w.calls().contains(&"stash:push".into()));
    assert_eq!(*w.saved.borrow(), [mine()]);
    order(
        &w,
        &["stash:list", "agent:red", "stash:restore", "agent:green"],
    );
}
#[test]
fn test_wrong_after_a_repair_red_that_stopped() {
    for result in [AttemptResult::Refused, AttemptResult::Failed] {
        for recorded in [false, true] {
            for listed in [false, true] {
                if recorded && !listed {
                    continue;
                }
                let w = World::new(true, false);
                w.stopped_red(recorded.then(|| sha(S)), result);
                if listed {
                    w.saved.borrow_mut().push(w.entry());
                }
                w.answer(TestWrong, true);
                let (r, _) = w.run(false);
                assert!(
                    r.is_ok(),
                    "{result:?} recorded={recorded} listed={listed}: {r:?}"
                );
                assert_eq!(starts(&w)[0].stash(), listed.then(|| sha(S)));
                assert_eq!(starts(&w)[0].key().attempt(), 4);
                assert!(!w.calls().contains(&"stash:push".into()));
            }
        }
    }
}
fn pack(w: &World, kind: PackKind) -> Pack {
    Pack::new(kind, &w.f.spec, "docs/items/item-002-rounds-and-sha.md")
        .with_rules("# rules\nbe plain\n")
        .with_blueprint("version = 1\n")
        .with_brief(if kind == PackKind::Red {
            BRIEF
        } else {
            GREEN_BRIEF
        })
        .with_env_names(&[])
}
#[test]
fn the_repair_red_gets_no_green_code() {
    for packs in [false, true] {
        for note in [false, true] {
            let w = World::new(true, true);
            w.answer(TestWrong, note);
            let (r, _) = w.run(packs);
            assert!(r.is_ok(), "{r:?}");
            let reqs = w.requests.borrow();
            let red = &reqs[0];
            let expected = if packs {
                pack(&w, PackKind::Red)
                    .with_green_report("Test: t::b\nThe item says 4.")
                    .with_repair(LOCK, Some(sha(F1)))
                    .text()
            } else {
                RepairPrompt::new(
                    BRIEF,
                    &w.f.spec,
                    "docs/items/item-002-rounds-and-sha.md",
                    LOCK,
                    Some(sha(F1)),
                    &rep(),
                )
                .to_string()
            };
            assert_eq!(red.prompt(), expected);
            assert_eq!(
                red.input(),
                w.answers.borrow()[0]
                    .note()
                    .map(PendingNote::block)
                    .as_deref()
            );
            let all = format!("{}{}", red.prompt(), red.input().unwrap_or(""));
            for secret in [S, GREEN_PATH, "GREEN_PRIVATE_FINAL_146", "green.log"] {
                assert!(!all.contains(secret), "{secret}");
            }
            assert_eq!(reqs[1].input(), None);
        }
    }
}
#[test]
fn test_right_keeps_the_tree() {
    for dirty in [false, true] {
        let w = World::new(true, dirty);
        w.answer(TestRight, false);
        let before = w.dirty.borrow().clone();
        let (r, lines) = w.run(false);
        assert!(r.is_ok(), "{r:?}");
        assert_eq!(w.snapshots.borrow().as_slice(), [(F1.into(), before)]);
        assert_eq!(starts(&w).len(), 1);
        let s = &starts(&w)[0];
        assert_eq!(s.answer(), Some(AnswerRef::new(t(20), TestRight, false)));
        assert_eq!((s.lock(), s.red_commit()), (Some(LOCK), Some(sha(F1))));
        assert_eq!(
            w.requests.borrow()[0].input(),
            Some(decision(2, "t::b").as_str())
        );
        assert_eq!(
            w.requests.borrow()[0].prompt(),
            PhasePrompt::new(
                Phase::Green,
                GREEN_BRIEF,
                &w.f.spec,
                "docs/items/item-002-rounds-and-sha.md"
            )
            .with_wrong_test_report()
            .to_string()
        );
        order(&w, &["unstage_report", "row:start:green", "agent:green"]);
        assert!(
            !w.calls()
                .iter()
                .any(|s| s == "stash:push" || s == "stash:restore")
        );
        assert!(lines.contains(&answer_line(TestRight, "green", false)));
    }
    let mut w = World::new(true, true);
    w.unstage_error = true;
    w.answer(TestRight, false);
    let (r, _) = w.run(false);
    assert_eq!(r.unwrap_err().what(), "git reset failed");
    assert_no_action(&w);
}
#[test]
fn test_right_with_a_note() {
    for packs in [false, true] {
        let w = World::new(true, true);
        w.answer(TestRight, true);
        let (r, lines) = w.run(packs);
        assert!(r.is_ok(), "{r:?}");
        let block = w.answers.borrow()[0].note().unwrap().block();
        assert_eq!(
            w.requests.borrow()[0].input(),
            Some(format!("{}\n{block}", decision(2, "t::b")).as_str())
        );
        assert!(lines.contains(&answer_line(TestRight, "green", true)));
        assert_eq!(
            starts(&w)[0].answer(),
            Some(AnswerRef::new(t(20), TestRight, true))
        );
    }
}
#[test]
fn test_right_restores_what_was_set_aside() {
    for row in ["none", "null", "stash"] {
        for listed in [false, true] {
            if row == "stash" && !listed {
                continue;
            }
            let w = World::new(true, false);
            if row != "none" {
                w.stopped_red((row == "stash").then(|| sha(S)), AttemptResult::Refused);
            }
            if listed {
                w.saved.borrow_mut().push(w.entry());
            }
            w.answer(TestRight, false);
            let (r, _) = w.run(false);
            assert!(r.is_ok(), "{row} {listed}: {r:?}");
            assert_eq!(
                w.calls()
                    .iter()
                    .filter(|s| s.as_str() == "stash:restore")
                    .count(),
                usize::from(listed)
            );
            assert_eq!(w.requests.borrow().len(), 1);
            assert_eq!(w.requests.borrow()[0].phase(), Phase::Green);
            assert!(w.saved.borrow().is_empty());
            if listed {
                order(
                    &w,
                    &[
                        "stash:restore",
                        "unstage_report",
                        "row:start:green",
                        "agent:green",
                    ],
                );
            }
        }
    }
    let mut w = World::new(true, false);
    w.stopped_red(Some(sha(S)), AttemptResult::Refused);
    w.saved.borrow_mut().push(w.entry());
    w.restore_error = true;
    w.answer(TestRight, false);
    let (r, _) = w.run(false);
    let r = r.unwrap_err();
    assert_eq!(r.what(), format!("shipmaster could not restore stash {S}"));
    assert_eq!(
        r.next(),
        format!(
            "what the apply restored, if anything, is in /work/project; look at git -C /work/project status and git stash list, where git keeps \"{}\" after a failed apply; leave a clean tree, then run shipmaster run again with the same flags, which uses the same answer",
            w.subject()
        )
    );
    assert!(w.requests.borrow().is_empty());
    assert!(w.appended.borrow().is_empty());
    assert_eq!(w.saved.borrow().as_slice(), [w.entry()]);
}
#[test]
fn a_state_shipmaster_cannot_tell_is_refused() {
    for choice in [TestWrong, TestRight] {
        for mode in 1..=12 {
            let w = World::new(true, matches!(mode, 1 | 4 | 5 | 6));
            match mode {
                1 => w.saved.borrow_mut().push(w.entry()),
                2 => {
                    *w.saved.borrow_mut() = vec![w.entry(), (sha(N), w.subject())];
                }
                3 => w.stopped_red(Some(sha(S)), AttemptResult::Refused),
                4 => {
                    w.stopped_red(Some(sha(S)), AttemptResult::Refused);
                    w.saved.borrow_mut().push(w.entry());
                }
                5 => w.stopped_red(Some(sha(S)), AttemptResult::Refused),
                6 => w.stopped_red(None, AttemptResult::Refused),
                7 | 8 => {
                    w.open.set(false);
                    *w.dirty.borrow_mut() = paths(&[LOCK]);
                }
                9 | 10 => {
                    w.stopped_red(Some(sha(S)), AttemptResult::Refused);
                    w.saved
                        .borrow_mut()
                        .push((sha(S), "On main: a person's own work".into()));
                    if mode == 10 {
                        w.saved.borrow_mut().push((sha(N), w.subject()));
                    }
                }
                11 => {
                    w.stopped_red(None, AttemptResult::Refused);
                    *w.saved.borrow_mut() = vec![w.entry(), (sha(N), w.subject())];
                }
                12 => {
                    w.open.set(false);
                    w.dirty.borrow_mut().clear();
                }
                _ => unreachable!(),
            }
            w.answer(choice, false);
            let before = w.saved.borrow().clone();
            let (r, lines) = w.run(false);
            let r = r.unwrap_err();
            if matches!(mode, 7 | 8 | 12) {
                assert_eq!(
                    r.what(),
                    format!("lock {LOCK} is not open in /work/project")
                );
                assert_eq!(
                    r.why(),
                    format!(
                        "the last commit of {B} holds it open, and changes in the working tree closed or deleted it; shipmaster goes on with a reported test only while its lock is open"
                    )
                );
                assert_eq!(
                    r.next(),
                    format!(
                        "put the file back as that commit has it, with git -C /work/project restore --source=HEAD --staged --worktree -- {LOCK}; then run shipmaster run again with the same flags, which uses the same answer, or answer again if shipmaster pending lists the item"
                    )
                );
            } else {
                assert_eq!(r.what(), "the GREEN's work of item 002 cannot be set aside");
                let why = match mode {
                    1 => format!(
                        "/work/project has changes and git stash list already has \"{}\"",
                        w.subject()
                    ),
                    2 | 11 => format!("git stash list has 2 entries \"{}\"", w.subject()),
                    3 => format!("stash {S} is no longer in git stash list"),
                    4..=6 => {
                        "/work/project has changes after a repair RED, and they may be the RED's"
                            .into()
                    }
                    9 | 10 => format!(
                        "the journal names stash {S}, and git stash list has it with another subject than \"{}\"",
                        w.subject()
                    ),
                    _ => unreachable!(),
                };
                assert_eq!(r.why(), why);
                let next=match mode{3=>format!("while git still has that commit, git -C /work/project stash store -m '{}' {S} puts the entry back; then run shipmaster run again with the same flags, which uses the same answer; otherwise finish the item by hand on {B} as AGENTS.md says",w.subject()),9|10=>format!("shipmaster did not make that entry, so leave it as it is; finish the item by hand on {B} as AGENTS.md says"),_=>"look at git -C /work/project status and git stash list, keep what is yours, and leave a clean tree and at most one such entry; then run shipmaster run again with the same flags, which uses the same answer, or answer again if shipmaster pending lists the item".into()};
                assert_eq!(r.next(), next);
            }
            assert_no_action(&w);
            assert_eq!(*w.saved.borrow(), before);
            assert!(!lines.iter().any(|s| s.starts_with("shipmaster: item 002:")));
            // Keep each table row independent: no failed run changes a later row's facts.
        }
    }
    for choice in [TestWrong, TestRight] {
        let mut w = World::new(true, false);
        w.tree_lock = ".shipcraft/locks/eeeeeeeeeeee.json";
        w.answer(choice, false);
        let mut plain = World::new(true, false);
        plain.tree_lock = w.tree_lock;
        let (a, _) = w.run(false);
        let (b, _) = plain.run(false);
        assert_eq!(a.unwrap_err(), b.unwrap_err());
        assert_no_action(&w);
    }
}
#[test]
fn after_test_right_no_repair_starts_by_itself() {
    for second in [false, true] {
        for test in ["t::b", "another::case"] {
            let mut w = World::new(second, true);
            w.green_report = Some(WrongTestReport::new(test, "Still thinks it is wrong.").unwrap());
            w.green_commit = false;
            w.answer(TestRight, false);
            let (r, lines) = w.run(false);
            let r = r.unwrap_err();
            assert_eq!(
                r.what(),
                format!(
                    "the green session reported a wrong test after a person judged it right: {test}"
                )
            );
            assert_eq!(
                r.why(),
                "a person answered test_right since the last RED, so shipmaster starts no repair by itself"
            );
            let path = format!(
                "{COMMON}/orq/items/002/wrong-test/green-{}.json",
                if second { 3 } else { 2 }
            );
            assert_eq!(
                r.next(),
                format!(
                    "read the report in {path}, then answer the item's new entry in shipmaster pending, or repair the test by hand as AGENTS.md says"
                )
            );
            assert!(lines.iter().any(|s| s.contains("GREEN_PRIVATE_FINAL_146")));
            assert_eq!(w.requests.borrow().len(), 1);
            assert!(!w.calls().contains(&"stash:push".into()));
            let all = w
                .rows
                .borrow()
                .iter()
                .chain(w.appended.borrow().iter())
                .cloned()
                .collect::<Vec<_>>();
            assert!(judged_right(&all, "002"));
            assert!(!judged_right(&all, "003"));
        }
    }
}
#[test]
fn after_test_wrong_a_new_report_stops_as_today() {
    let mut w = World::new(true, true);
    w.green_report = Some(rep());
    w.green_commit = false;
    w.answer(TestWrong, false);
    let (r, _) = w.run(false);
    assert!(r.unwrap_err().what().contains("after shipmaster's repair"));
    assert_eq!(
        w.requests
            .borrow()
            .iter()
            .map(SessionRequest::phase)
            .collect::<Vec<_>>(),
        [Phase::Red, Phase::Green]
    );
    w.finish_run();
    let rows = w.rows.borrow();
    let p = pending_repair(&rows, "002").unwrap();
    assert_eq!(p.green_attempt(), 3);
    assert_eq!(p.red_commit(), Some(sha(F2)));
    drop(rows);
    w.answer(TestWrong, false);
    let (r, _) = w.run(false);
    assert!(r.unwrap_err().what().contains("after shipmaster's repair"));
    assert_eq!(
        w.requests
            .borrow()
            .iter()
            .map(SessionRequest::phase)
            .collect::<Vec<_>>(),
        [Phase::Red, Phase::Green]
    );
}
#[test]
fn a_new_red_gives_the_automatic_repair_back() {
    for had_verdict in [false, true] {
        let w = World::new(false, false);
        if had_verdict {
            let mut old = initial(false);
            old.push(JournalRow::Start(
                AttemptStart::new(
                    AttemptKey::new("002", Phase::Green, 2),
                    &claude(),
                    t(10),
                    "none",
                )
                .with_answer(AnswerRef::new(t(9), TestRight, false)),
            ));
            old.extend(initial(false));
            *w.rows.borrow_mut() = old;
        }
        // A first reporting GREEN that stopped before the automatic repair is handled as
        // before. Its stopped repair can resume with a clean tree and no verdict.
        w.rows.borrow_mut().push(r2(None));
        let (r, _) = w.run(false);
        assert!(r.is_ok(), "{r:?}");
        assert_eq!(
            w.requests
                .borrow()
                .iter()
                .map(SessionRequest::phase)
                .collect::<Vec<_>>(),
            [Phase::Red, Phase::Green]
        );
        assert!(!judged_right(&w.rows.borrow(), "002"));
    }
}
#[test]
fn a_verdict_the_branch_no_longer_fits_is_not_used() {
    for choice in [TestWrong, TestRight] {
        for stopped in [false, true] {
            for change in ["test", "row-and-test", "reason", "no-digest", "other-red"] {
                let w = World::new(true, false);
                if stopped {
                    w.stopped_red(Some(sha(S)), AttemptResult::Refused);
                    w.saved.borrow_mut().push(w.entry());
                }
                w.answer(choice, true);
                match change {
                    "test" | "row-and-test" => {
                        w.kept.borrow_mut().insert(
                            KEPT2.into(),
                            WrongTestReport::new("other::test", "The item says 4.").unwrap(),
                        );
                        if change == "row-and-test"
                            && let Some(JournalRow::End(e))=w.rows.borrow_mut().iter_mut().rev().find(|r|matches!(r,JournalRow::End(e) if e.result()==AttemptResult::WrongTest)){*e=e.clone().with_wrong_test("other::test",KEPT2);}
                    }
                    "reason" => {
                        w.kept.borrow_mut().insert(
                            KEPT2.into(),
                            WrongTestReport::new("t::b", "Another reason.").unwrap(),
                        );
                    }
                    "no-digest" => {
                        let a = w.answers.borrow()[0].clone().with_judged(None);
                        w.answers.borrow_mut()[0] = a;
                    }
                    "other-red" => {
                        let a = w.answers.borrow()[0]
                            .clone()
                            .with_judged(Some(&judged_report(2, sha(R), &rep())));
                        w.answers.borrow_mut()[0] = a;
                    }
                    _ => unreachable!(),
                }
                let before = w.saved.borrow().clone();
                let (r, lines) = w.run(false);
                let r = r.unwrap_err();
                assert_eq!(
                    r.what(),
                    format!(
                        "the answer {} is not for the report now in {KEPT2}",
                        choice.name()
                    )
                );
                assert_eq!(
                    r.why(),
                    "the report is not as shipmaster answer read it, so no session gets it or the answer"
                );
                assert_eq!(
                    r.next(),
                    format!(
                        "read {KEPT2} and find out what changed it; then answer again if shipmaster pending lists the item, or finish the item by hand on {B} as AGENTS.md says"
                    )
                );
                assert_no_action(&w);
                assert!(!w.calls().contains(&"stash:list".into()));
                assert_eq!(*w.saved.borrow(), before);
                assert!(!lines.iter().any(|l| l.contains("is not used")));
            }
        }
    }
    for choice in [TestWrong, TestRight] {
        for dirty in [false, true] {
            let w = World::new(true, dirty);
            w.answer(choice, true);
            w.kept.borrow_mut().remove(Path::new(KEPT2));
            let (_, lines) = w.run(false);
            let line = format!(
                "shipmaster: the answer {} is not used: {B} is not at {F1}, or its report is not kept; this run goes on without it",
                choice.name()
            );
            assert_eq!(lines.iter().filter(|l| **l == line).count(), 1);
            assert!(starts(&w).iter().all(|s| s.answer().is_none()));
            assert!(w.requests.borrow().iter().all(|r| r.input().is_none()));
        }
    }
}
#[test]
fn a_killed_session_gets_the_verdict_again() {
    for choice in [TestWrong, TestRight] {
        for interrupted in [false, true] {
            let w = World::new(true, choice == TestRight);
            w.answer(choice, true);
            let a = w.answers.borrow()[0].clone();
            let phase = if choice == TestRight {
                Phase::Green
            } else {
                Phase::Red
            };
            let mut s = AttemptStart::new(
                AttemptKey::new("002", phase, 3),
                &if phase == Phase::Red {
                    codex()
                } else {
                    claude()
                },
                t(21),
                "none",
            )
            .with_lock(LOCK)
            .with_red_commit(sha(F1))
            .with_answer(AnswerRef::new(a.at(), choice, true));
            if phase == Phase::Red {
                s = s.with_repair(Some(sha(S)));
                w.saved.borrow_mut().push(w.entry());
            }
            w.rows.borrow_mut().push(JournalRow::Start(s));
            if interrupted {
                w.rows
                    .borrow_mut()
                    .push(e("002", phase, 3, 22, AttemptResult::Interrupted, None));
            }
            let (r, _) = w.run(false);
            assert!(r.is_ok(), "{choice:?} {r:?}");
            assert_eq!(
                starts(&w)[0].answer(),
                Some(AnswerRef::new(a.at(), choice, true))
            );
            if choice == TestRight {
                assert!(!w.calls().contains(&"stash:list".into()));
                assert_eq!(
                    w.requests.borrow()[0].input(),
                    Some(
                        format!("{}\n{}", decision(2, "t::b"), a.note().unwrap().block()).as_str()
                    )
                );
            }
        }
    }

    for choice in [TestWrong, TestRight] {
        for mode in ["changed-report", "committed", "prior-stash", "top-report"] {
            if choice == TestWrong && ["prior-stash", "top-report"].contains(&mode) {
                continue;
            }
            let mut w = World::new(true, choice == TestRight && mode != "committed");
            if mode == "prior-stash" {
                w.stopped_red(Some(sha(S)), AttemptResult::Refused);
            }
            w.answer(choice, true);
            let a = w.answers.borrow()[0].clone();
            let phase = if choice == TestWrong {
                Phase::Red
            } else {
                Phase::Green
            };
            let s = AttemptStart::new(
                AttemptKey::new("002", phase, 4),
                &if phase == Phase::Red {
                    codex()
                } else {
                    claude()
                },
                t(21),
                "none",
            )
            .with_lock(LOCK)
            .with_red_commit(sha(F1))
            .with_answer(AnswerRef::new(a.at(), choice, true));
            let s = if phase == Phase::Red {
                w.saved.borrow_mut().push(w.entry());
                s.with_repair(Some(sha(S)))
            } else {
                s
            };
            w.rows.borrow_mut().push(JournalRow::Start(s));
            match mode {
                "changed-report" => {
                    w.kept.borrow_mut().insert(
                        KEPT2.into(),
                        WrongTestReport::new("t::b", "changed after the killed attempt").unwrap(),
                    );
                }
                "committed" => {
                    *w.head.borrow_mut() = if choice == TestWrong { F2 } else { H }.into();
                    w.open.set(choice == TestWrong);
                }
                "top-report" => w.stray_report = true,
                _ => {}
            }
            let (r, lines) = w.run(false);
            match mode {
                "changed-report" => {
                    assert_eq!(
                        r.unwrap_err().what(),
                        format!(
                            "the answer {} is not for the report now in {KEPT2}",
                            choice.name()
                        )
                    );
                    assert_no_action(&w);
                    assert!(!w.calls().contains(&"stash:list".into()));
                    w.finish_run();
                    w.kept.borrow_mut().insert(KEPT2.into(), rep());
                    let (r, _) = w.run(false);
                    assert!(r.is_ok(), "{r:?}");
                    assert_eq!(
                        starts(&w)[0].answer(),
                        Some(AnswerRef::new(a.at(), choice, true))
                    );
                }
                "committed" => {
                    assert!(r.is_ok(), "{r:?}");
                    assert!(!lines.iter().any(|s| s.contains("is not used")));
                    assert!(starts(&w).iter().all(|s| s.answer().is_none()));
                    assert!(w.requests.borrow().iter().all(|r| r.input().is_none()));
                    if choice == TestWrong {
                        order(&w, &["stash:restore", "agent:green"]);
                    } else {
                        assert!(w.requests.borrow().is_empty());
                    }
                }
                "prior-stash" => {
                    assert!(r.is_ok(), "{r:?}");
                    assert!(!w.calls().contains(&"stash:list".into()));
                    assert_eq!(
                        w.requests.borrow()[0].input(),
                        Some(
                            format!("{}\n{}", decision(2, "t::b"), a.note().unwrap().block())
                                .as_str()
                        )
                    );
                }
                "top-report" => {
                    assert!(
                        r.unwrap_err()
                            .what()
                            .contains("orq-wrong-test.json is already at the top of")
                    );
                    assert_no_action(&w);
                    w.finish_run();
                    w.stray_report = false;
                    let (r, _) = w.run(false);
                    assert!(r.is_ok(), "{r:?}");
                    assert_eq!(
                        starts(&w)[0].answer(),
                        Some(AnswerRef::new(a.at(), choice, true))
                    );
                }
                _ => unreachable!(),
            }
        }
    }
    // A killed repair may have left half a test; both the answer and the stash survive.
    let w = World::new(true, true);
    w.answer(TestWrong, false);
    let a = w.answers.borrow()[0].clone();
    w.rows.borrow_mut().push(JournalRow::Start(
        AttemptStart::new(
            AttemptKey::new("002", Phase::Red, 3),
            &codex(),
            t(21),
            "none",
        )
        .with_repair(Some(sha(S)))
        .with_answer(AnswerRef::new(a.at(), TestWrong, false)),
    ));
    w.saved.borrow_mut().push(w.entry());
    let (r, _) = w.run(false);
    assert_eq!(
        r.unwrap_err().why(),
        "/work/project has changes after a repair RED, and they may be the RED's"
    );
    assert_no_action(&w);
}
#[test]
fn a_repair_that_fails_stops_as_today() {
    for redo in [false, true] {
        let mut w = World::new(true, true);
        w.red_changes = redo;
        w.redo_error = redo;
        w.answer(TestWrong, true);
        let (r, _) = w.run(false);
        let r = r.unwrap_err();
        assert!(
            r.what().contains(if redo {
                "Shipcraft refused the repair"
            } else {
                "repair red session changed nothing"
            }),
            "{r:?}"
        );
        assert_eq!(w.requests.borrow().len(), 1);
        assert_eq!(w.requests.borrow()[0].phase(), Phase::Red);
        assert_eq!(w.saved.borrow().as_slice(), [w.entry()]);
        w.finish_run();
        w.answer(TestRight, false);
        let (r, _) = w.run(false);
        if redo {
            assert_eq!(
                r.unwrap_err().why(),
                "/work/project has changes after a repair RED, and they may be the RED's"
            );
            assert_no_action(&w);
        } else {
            assert!(r.is_ok(), "{r:?}");
            assert_eq!(w.requests.borrow().len(), 1);
            assert_eq!(w.requests.borrow()[0].phase(), Phase::Green);
            assert!(w.saved.borrow().is_empty());
        }
    }
}
fn answer_line(choice: PendingChoice, phase: &str, note: bool) -> String {
    format!(
        "shipmaster: the answer {} goes to this {phase} session{}",
        choice.name(),
        if note {
            format!(
                ", with a note of {} bytes",
                PendingNote::new("The item says four. é")
                    .unwrap()
                    .text()
                    .len()
            )
        } else {
            String::new()
        }
    )
}
