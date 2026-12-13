#![allow(dead_code)]
include!("fixtures/repair_gaps_support.rs");
fn pack(f: &Fake, kind: PackKind) -> Pack {
    Pack::new(kind, &f.spec, "docs/items/item-002-rounds-and-sha.md")
        .with_rules("# rules\nbe plain\n")
        .with_blueprint("version = 1\n")
        .with_brief(if kind == PackKind::Red {
            BRIEF
        } else {
            GREEN_BRIEF
        })
        .with_env_names(&[])
}
fn pack_line(p: &Pack) -> String {
    format!(
        "orq: pack {} for {}: /work/project/.git/orq/items/002/packs/{}.txt",
        p.version(),
        p.kind().name(),
        p.version()
    )
}
#[test] // criterion 9
fn packed_repair_runs_four_sessions_with_report_and_durable_stash_before_pack() {
    let f = reporting();
    let j = JournalFake::new(&f);
    let x = FixFake::new(&f);
    let r = RepairFake::reporting(&f);
    let (result, p) = repairing_packs(&j, &x, &r, true);
    let old = behavior(0);
    let oj = JournalFake::new(&old);
    let ox = FixFake::new(&old);
    let (other, op) = fixing(&oj, &ox);
    same_result(result, other);
    let packs = [
        pack(&f, PackKind::Red),
        pack(&f, PackKind::Green)
            .with_red(LOCK, Some(sha(R)))
            .with_wrong_test_report(),
        pack(&f, PackKind::Red)
            .with_green_report("Test: t::b\nThe item says 4.")
            .with_repair(LOCK, Some(sha(R))),
        pack(&f, PackKind::Green)
            .with_red(LOCK, Some(sha(F1)))
            .with_wrong_test_report(),
    ];
    let split = at(&op, "orq: green ended: exit 0", 0) + 1;
    let mut expected = op[..split].to_vec();
    expected.extend(paths(&[
        "orq: green reported a wrong test: t::b",
        &format!("orq: set aside: stash {S}; report kept at {KEPT}"),
        "orq: repair red started: codex (gpt-6.1-sol, effort medium)",
        "orq: repair red ended: exit 0",
        &format!("orq: shipcraft red --redo: redone {LOCK}"),
        "orq: commit: test: repair the RED for item 002",
        &format!("orq: red repaired: lock {LOCK} at {F1}"),
        &format!("orq: restored: stash {S}"),
        "orq: green started: claude",
        "orq: green ended: exit 0",
    ]));
    expected.extend_from_slice(&op[split..]);
    let mut n = 0;
    let expected: Vec<_> = expected
        .into_iter()
        .flat_map(|line| {
            let start = line.starts_with("orq: red started:")
                || line.starts_with("orq: green started:")
                || line.starts_with("orq: repair red started:");
            if start {
                let pl = pack_line(&packs[n]);
                n += 1;
                vec![line, pl]
            } else {
                vec![line]
            }
        })
        .collect();
    assert_eq!(p, expected);
    let requests = f.requests.borrow();
    assert_eq!(requests.len(), 4);
    for (i, pack) in packs.iter().enumerate() {
        assert_eq!(requests[i].prompt(), pack.text());
    }
    let rows = j.rows.borrow();
    assert_eq!(rows.len(), 8);
    for (i, pack) in [(0, &packs[0]), (2, &packs[1]), (6, &packs[3])] {
        let JournalRow::Start(start) = &rows[i] else {
            panic!("start")
        };
        assert_eq!(start.pack(), pack.version().as_str());
        assert_eq!(
            start.guides(),
            Some(
                pack.guides()
                    .iter()
                    .map(|(p, v)| (p.clone(), v.to_string()))
                    .collect::<Vec<_>>()
                    .as_slice()
            )
        );
    }
    assert_eq!(rows[4], r2(Some(sha(S))));
    let mut expected_rows = oj.rows.borrow().clone();
    expected_rows[3] = wt_row(1, KEPT);
    expected_rows.extend([
        r2(Some(sha(S))),
        JournalRow::End(
            AttemptEnd::new(
                AttemptKey::new("002", Phase::Red, 2),
                t(7),
                AttemptResult::Ok,
            )
            .with_session(&SessionEnd::new(Some(0), false))
            .with_lock(LOCK)
            .with_red_commit(sha(F1)),
        ),
        JournalRow::Start(
            AttemptStart::new(
                AttemptKey::new("002", Phase::Green, 2),
                &claude(),
                t(8),
                "none",
            )
            .with_lock(LOCK)
            .with_red_commit(sha(F1)),
        ),
        e(
            "002",
            Phase::Green,
            2,
            9,
            AttemptResult::Ok,
            Some(&SessionEnd::new(Some(0), false)),
        ),
    ]);
    for (i, row) in rows.iter().enumerate() {
        if [0, 2, 6].contains(&i) {
            let JournalRow::Start(start) = row else {
                panic!("start")
            };
            let JournalRow::Start(want) = &expected_rows[i] else {
                panic!("start")
            };
            assert_eq!(start.key(), want.key());
            assert_eq!(start.role(), want.role());
            assert_eq!(start.at(), want.at());
            assert_eq!(start.lock(), want.lock());
            assert_eq!(start.red_commit(), want.red_commit());
        } else {
            assert_eq!(row, &expected_rows[i]);
        }
    }
    let calls = f.calls();
    let at = at(
        &calls,
        "orq: repair red started: codex (gpt-6.1-sol, effort medium)",
        0,
    );
    assert_eq!(
        &calls[at + 1..at + 3],
        &[pack_line(&packs[2]), "run".into()]
    );
}
struct FailingPacks;
impl PackStore for FailingPacks {
    fn keep(&self, d: &Path, i: &str, p: &Pack) -> Result<PathBuf, ToolError> {
        if p.text()
            .contains("This RED session is repairing a locked test")
        {
            Err(fail("pack store", "disk full"))
        } else {
            Packs.keep(d, i, p)
        }
    }
}
fn failing_pack_run(
    j: &JournalFake<'_>,
    x: &FixFake<'_>,
    r: &RepairFake<'_>,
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
    let ship = ShipcraftFixFake(x);
    let notes = NotesFake(x);
    let range = RangeFake(x);
    let ports = FixPorts::new(&resume, &ship, &notes, &range)
        .with_repairs(r, r, r, r)
        .with_packs(&Packs, &FailingPacks);
    let mut p = vec![];
    let result = run_with_fixes(
        "/work/project",
        "002",
        "main",
        Duration::from_secs(3),
        Duration::from_secs(30),
        &ports,
        &mut |s| {
            f.call(s);
            p.push(s.into());
        },
    );
    (result, p)
}
#[test] // criterion 10
fn repair_pack_failure_ends_attempt_and_keeps_recovery_with_or_without_stash() {
    for saved in [true, false] {
        let f = reporting();
        let j = JournalFake::new(&f);
        let x = FixFake::new(&f);
        let r = RepairFake::reporting(&f);
        if !saved {
            *r.entries.borrow_mut() = vec![Ok(vec![mine()]), Ok(vec![mine()])].into();
        }
        let (result, p) = failing_pack_run(&j, &x, &r);
        refusal(
            result,
            "pack store failed during the wrong-test repair",
            "disk full",
            &rn(if saved { 1 } else { 2 }, KEPT),
        );
        assert_eq!(
            p.last().unwrap(),
            "orq: repair red started: codex (gpt-6.1-sol, effort medium)"
        );
        assert!(p.contains(&if saved {
            format!("orq: set aside: stash {S}; report kept at {KEPT}")
        } else {
            format!("orq: set aside: nothing to stash; report kept at {KEPT}")
        }));
        assert_eq!(
            j.rows.borrow()[4],
            r2(if saved { Some(sha(S)) } else { None })
        );
        assert_eq!(
            j.rows.borrow()[5],
            e("002", Phase::Red, 2, 7, AttemptResult::Failed, None)
        );
        last_end(&j, Phase::Red, 2, AttemptResult::Failed);
        assert_eq!(f.count("run"), 2);
        no_after(&f, 1, &["redo", "stage_all", "commit:"]);
        let calls = f.calls();
        let after = at(&calls, "stash:entries", 1);
        assert!(!calls[after + 1..].iter().any(|s| s.starts_with("stash:")));
    }
}
