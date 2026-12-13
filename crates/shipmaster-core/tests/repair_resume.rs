#![allow(dead_code)]
include!("../../shipmaster-cli/tests/fixtures/me.rs");

include!("fixtures/repair_resume_support.rs");
fn expected_calls(stash: bool) -> Vec<String> {
    let mut calls = paths(&[
        "report:kept:/work/project/.git:002:1",
        &format!("report:read-kept:{KEPT}"),
        "stash:entries",
        "brief:Red",
        "run",
    ]);
    if stash {
        calls.push("stash:entries".into());
    }
    calls.extend(paths(&[
        "redo",
        "stage_all",
        "commit:test: repair the RED for item 002",
    ]));
    if stash {
        calls.extend(paths(&["stash:entries", &format!("stash:restore:{S}")]));
    }
    calls.extend(paths(&["report:read:/work/project", "run"]));
    calls
}
fn resume_prefix(stash: bool) -> Vec<String> {
    paths(&[
        concat!(me!(), ": item 002: A title"),
        &format!("{me}: resuming item 002 at repair on {B}", me = me!()),
        &if stash {
            format!(
                "{me}: set aside: stash {S}; report kept at {KEPT}",
                me = me!()
            )
        } else {
            format!(
                "{me}: set aside: nothing to stash; report kept at {KEPT}",
                me = me!()
            )
        },
        concat!(
            me!(),
            ": repair red started: codex (gpt-6.1-sol, effort medium)"
        ),
        concat!(me!(), ": repair red ended: exit 0"),
        &format!("{me}: shipcraft red --redo: redone {LOCK}", me = me!()),
        concat!(me!(), ": commit: test: repair the RED for item 002"),
        &format!("{me}: red repaired: lock {LOCK} at {F1}", me = me!()),
    ])
}
fn pack(f: &Fake) -> Pack {
    Pack::new(
        PackKind::Red,
        &f.spec,
        "docs/items/item-002-rounds-and-sha.md",
    )
    .with_rules("# rules\nbe plain\n")
    .with_blueprint("version = 1\n")
    .with_brief(BRIEF)
    .with_env_names(&[])
    .with_green_report("Test: t::b\nThe item says 4.")
    .with_repair(LOCK, Some(sha(R)))
}
#[test] // criterion 4
fn restart_resumes_recorded_repair_under_newer_stash_with_packs_crash_or_no_session() {
    for case in 0..4 {
        let f = resumed();
        let mut j = JournalFake::new(&f);
        let mut rows = restart(Some(sha(S)));
        if case == 2 {
            rows.pop();
        }
        if case == 3 {
            rows[5] = e("002", Phase::Red, 2, 7, AttemptResult::Failed, None);
        }
        set_rows(&mut j, rows);
        let x = FixFake::new(&f);
        let r = RepairFake::empty(&f);
        *r.entries.borrow_mut() = vec![Ok(vec![mine(), (sha(S), SUB.into())]); 3].into();
        let k = KeptFake::new(&r);
        let (result, p) = repairing_kept(&j, &x, &k, case == 1);
        let result = result.unwrap();
        assert_eq!(result.branch(), B);
        assert_eq!(result.lock(), Some(LOCK));
        let mut want = resume_prefix(true);
        want.extend(paths(&[
            &format!("{me}: restored: stash {S}", me = me!()),
            concat!(me!(), ": green started: claude"),
        ]));
        if case == 1 {
            let pack = pack(&f);
            want.insert(
                4,
                format!(
                    "{me}: pack {} for red: /work/project/.git/orq/items/002/packs/{}.txt",
                    pack.version(),
                    pack.version(),
                    me = me!()
                ),
            );
            assert_eq!(f.requests.borrow()[0].prompt(), pack.text());
        } else {
            assert_eq!(
                f.requests.borrow()[0].prompt(),
                RepairPrompt::new(
                    BRIEF,
                    &f.spec,
                    "docs/items/item-002-rounds-and-sha.md",
                    LOCK,
                    Some(sha(R)),
                    &rep()
                )
                .to_string()
            );
        }
        if case == 2 {
            want.insert(0, notice("red", 2, "002"));
        }
        assert!(p.starts_with(&want), "case {case}: {p:?}");
        assert!(
            !p.iter()
                .any(|s| s.starts_with(concat!(me!(), ": green reported a wrong test")))
        );
        let calls = relevant(&f);
        assert_eq!(&calls[..expected_calls(true).len()], expected_calls(true));
        assert!(
            !calls
                .iter()
                .any(|s| s.starts_with("stash:push:") || s.starts_with("report:keep:"))
        );
        let written = j.rows.borrow();
        let offset = usize::from(case == 2);
        if case == 2 {
            assert_eq!(
                written[0],
                e("002", Phase::Red, 2, 2, AttemptResult::Interrupted, None)
            );
        }
        let JournalRow::Start(start) = &written[offset] else {
            panic!("repair start")
        };
        assert_eq!(start.key(), &AttemptKey::new("002", Phase::Red, 3));
        assert_eq!(start.role(), &codex());
        assert_eq!(start.lock(), Some(LOCK));
        assert_eq!(start.red_commit(), Some(sha(R)));
        assert!(start.is_repair());
        assert_eq!(start.stash(), Some(sha(S)));
        assert_eq!(start.pack(), "none");
        let JournalRow::End(end) = &written[offset + 1] else {
            panic!("repair end")
        };
        assert_eq!(end.result(), AttemptResult::Ok);
        assert_eq!(end.lock(), Some(LOCK));
        assert_eq!(end.red_commit(), Some(sha(F1)));
        let JournalRow::Start(green) = &written[offset + 2] else {
            panic!("green start")
        };
        assert_eq!(green.key(), &AttemptKey::new("002", Phase::Green, 2));
        assert_eq!(green.lock(), Some(LOCK));
        assert_eq!(green.red_commit(), Some(sha(F1)));
    }
}
#[test] // criterion 5
fn restart_without_recorded_stash_requires_no_unrecorded_orq_entry() {
    for unrecorded in [false, true] {
        let f = resumed();
        let mut j = JournalFake::new(&f);
        set_rows(&mut j, restart(None));
        let x = FixFake::new(&f);
        let r = RepairFake::empty(&f);
        let k = KeptFake::new(&r);
        *r.entries.borrow_mut() = vec![Ok(if unrecorded {
            vec![(sha(N), SUB.into())]
        } else {
            vec![mine()]
        })]
        .into();
        let (result, p) = repairing_kept(&j, &x, &k, false);
        if unrecorded {
            assert_eq!(result.unwrap_err(), r1(&noredo(), &rn(2, KEPT)));
            assert_eq!(relevant(&f), expected_calls(false)[..3]);
            assert!(j.rows.borrow().is_empty());
            assert!(
                !p.iter()
                    .any(|s| s.starts_with(concat!(me!(), ": resuming")))
            );
        } else {
            assert!(result.is_ok(), "{result:?}");
            let mut want = resume_prefix(false);
            want.push(concat!(me!(), ": green started: claude").into());
            assert!(p.starts_with(&want));
            assert_eq!(
                &relevant(&f)[..expected_calls(false).len()],
                expected_calls(false)
            );
            assert!(
                matches!(&j.rows.borrow()[0], JournalRow::Start(s) if s.is_repair() && s.stash().is_none())
            );
        }
    }
}
#[test] // criterion 6
fn restart_keeps_r1_when_report_stash_session_or_red_facts_do_not_prove_resume() {
    for case in 0..11 {
        let mut f = resumed();
        let mut rows = restart(Some(sha(S)));
        match case {
            3 => {
                rows.truncate(4);
            }
            4 => {
                rows[5] = JournalRow::End(
                    AttemptEnd::new(
                        AttemptKey::new("002", Phase::Red, 2),
                        t(7),
                        AttemptResult::Ok,
                    )
                    .with_lock(LOCK)
                    .with_red_commit(sha(F1)),
                );
                rows.extend([
                    s("002", Phase::Green, 2, &claude(), 8),
                    wt_row(
                        2,
                        "/work/project/.git/orq/items/002/wrong-test/green-2.json",
                    ),
                ]);
                f.heads = queue(vec![Ok(F1.into())]);
            }
            5 | 6 => {
                rows[5] = e(
                    "002",
                    Phase::Red,
                    2,
                    7,
                    if case == 5 {
                        AttemptResult::Refused
                    } else {
                        AttemptResult::Failed
                    },
                    Some(&session()),
                )
            }
            8 => {
                f.status = queue(vec![Ok(ProjectStatus::new(B, &[OTHER])); 2]);
                f.committed = queue(vec![paths(&[OTHER, TEST])]);
                f.head_paths = paths(&[OTHER]);
            }
            9 => {
                rows[1] = red_end(&session(), false);
                rows[2] = JournalRow::Start(
                    AttemptStart::new(
                        AttemptKey::new("002", Phase::Green, 1),
                        &claude(),
                        t(4),
                        "none",
                    )
                    .with_lock(LOCK),
                );
            }
            10 => rows = restart(None),
            _ => (),
        }
        let mut j = JournalFake::new(&f);
        set_rows(&mut j, rows);
        let x = FixFake::new(&f);
        let r = RepairFake::empty(&f);
        let k = KeptFake::new(&r);
        *r.entries.borrow_mut() = vec![match case {
            2 => Ok(vec![mine()]),
            7 | 10 => Err(fail("git stash list", "exit 128")),
            _ => Ok(own()),
        }]
        .into();
        if case == 0 {
            *r.kepts.borrow_mut() = vec![Ok(None)].into();
        }
        if case == 1 {
            *k.kept_reads.borrow_mut() = vec![Err(fail(
                WRONG_TEST_FILE,
                "orq-wrong-test.json is not a regular file",
            ))]
            .into();
        }
        let (result, p) = repairing_kept(&j, &x, &k, false);
        let why = match case {
            4 => format!("green attempt 2 reported t::b as a wrong test, and no redo commit followed {F1}; {me} does not resume a repair before its redo commit", me = me!()),
            8 => format!("green attempt 1 reported t::b as a wrong test against lock {LOCK}, and the open lock is now {OTHER}; a repair keeps {LOCK}"),
            9 => concat!("green attempt 1 reported t::b as a wrong test, and no redo commit followed the RED commit; ", me!(), " does not resume a repair before its redo commit").into(),
            _ => noredo(),
        };
        let next = if case == 4 {
            rn(
                2,
                "/work/project/.git/orq/items/002/wrong-test/green-2.json",
            )
            .replace("green 1", "green 2")
        } else {
            rn(
                match case {
                    2 => 4,
                    3 | 10 => 2,
                    _ => 1,
                },
                KEPT,
            )
        };
        assert_eq!(result.unwrap_err(), r1(&why, &next), "case {case}");
        let expected = match case {
            3 | 4 => vec![],
            5 | 6 | 8 | 9 => paths(&["stash:entries"]),
            0 => paths(&["report:kept:/work/project/.git:002:1", "stash:entries"]),
            _ => expected_calls(false)[..3].to_vec(),
        };
        assert_eq!(relevant(&f), expected, "case {case}");
        assert!(j.rows.borrow().is_empty());
        assert!(
            !p.iter()
                .any(|s| s.starts_with(concat!(me!(), ": resuming")))
        );
    }
}
#[test] // criterion 7
fn restarted_repair_stops_before_session_or_on_unchanged_tests_without_green_message() {
    for unchanged in [false, true] {
        let f = resumed();
        if unchanged {
            f.dirty.borrow_mut()[2] = vec![];
            *f.heads.borrow_mut() = vec![Ok(R.into()); 6].into();
        } else {
            *f.red_briefs.borrow_mut() = vec![None].into();
        }
        let mut j = JournalFake::new(&f);
        set_rows(&mut j, restart(Some(sha(S))));
        let x = FixFake::new(&f);
        let r = RepairFake::empty(&f);
        let k = KeptFake::new(&r);
        *r.entries.borrow_mut() = vec![Ok(vec![mine(), (sha(S), SUB.into())]); 3].into();
        let (result, p) = repairing_kept(&j, &x, &k, false);
        let expected = if unchanged {
            Refusal::new(
                me!(),
                "the repair red session changed nothing (codex, exit 0)",
                &format!(
                    "no commit after {R} and no change in the working tree; its final message above may say why"
                ),
                &rn(1, KEPT),
            )
        } else {
            Refusal::new(
                me!(),
                "no RED brief (.shipcraft/briefs/red.md)",
                "the repair RED's prompt starts with Shipcraft's RED brief",
                &rn(1, KEPT),
            )
        };
        assert_eq!(result.unwrap_err(), expected);
        assert!(
            !p.iter()
                .any(|s| s.starts_with(concat!(me!(), ": green final message:")))
        );
        last_end(
            &j,
            Phase::Red,
            3,
            if unchanged {
                AttemptResult::Refused
            } else {
                AttemptResult::Failed
            },
        );
        if !unchanged {
            assert_eq!(f.count("run"), 0);
            assert_eq!(p.last(), resume_prefix(true).get(2));
            let rows = j.rows.borrow();
            let JournalRow::End(end) = rows.last().unwrap() else {
                panic!()
            };
            assert_eq!(end.exit_code(), None);
            assert_eq!(end.session_id(), None);
        }
        assert!(!relevant(&f).iter().any(|s| s == "redo"
            || s == "stage_all"
            || s.starts_with("commit:")
            || s.starts_with("stash:restore:")));
    }
}
#[test] // criterion 8
fn resumed_attempt_does_not_spend_a_second_repair_in_wrong_test_cap() {
    let mut f = resumed();
    f.heads = queue(vec![
        Ok(R.into()),
        Ok(R.into()),
        Ok(F1.into()),
        Ok(F1.into()),
        Ok(F1.into()),
        Ok(F1.into()),
    ]);
    f.dirty.borrow_mut()[4] = paths(&[GREEN_PATH, WRONG_TEST_FILE]);
    let rows = restart(Some(sha(S)));
    let mut j = JournalFake::new(&f);
    set_rows(&mut j, rows.clone());
    let x = FixFake::new(&f);
    let r = RepairFake::empty(&f);
    let k = KeptFake::new(&r);
    *r.entries.borrow_mut() = vec![Ok(own()); 3].into();
    *r.reads.borrow_mut() = vec![Ok(None), Ok(Some(rep()))].into();
    let (result, _) = repairing_kept(&j, &x, &k, false);
    refusal(
        result,
        concat!(
            "the green session reported a wrong test after ",
            me!(),
            "'s repair: t::b"
        ),
        &format!(
            "{me} ran 1 repair(s) since the RED of lock {LOCK}, and it runs one per RED; this one needs a person",
            me = me!()
        ),
        &format!(
            "read the report in /work/project/.git/orq/items/002/wrong-test/green-2.json and the item file; repair the test by hand as AGENTS.md says, or fix the item file on main and start over with git switch main && git branch -D {B}"
        ),
    );
    let all: Vec<_> = rows
        .into_iter()
        .chain(j.rows.borrow().iter().cloned())
        .collect();
    assert_eq!(repairs_since_red(&all, "002"), 2);
    last_end(&j, Phase::Green, 2, AttemptResult::WrongTest);
    assert!(!f.calls().iter().any(|s| s.starts_with("stash:push:")));
}
