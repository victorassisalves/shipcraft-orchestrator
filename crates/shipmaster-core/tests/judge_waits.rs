//! Item 146: a person's repair is a rerun wait, automatic repairs are not.
use shipmaster_core::*;
const LOCK: &str = ".shipcraft/locks/aaaaaaaaaaaa.json";
fn t(min: u64) -> Timestamp {
    Timestamp::from_unix_millis(1_796_000_000_000 + min * 60_000)
}
fn s(phase: Phase, n: u32, min: u64) -> AttemptStart {
    AttemptStart::new(
        AttemptKey::new("146", phase, n),
        &Role {
            agent: "codex".into(),
            model: None,
            effort: None,
        },
        t(min),
        "none",
    )
    .with_lock(LOCK)
}
fn e(phase: Phase, n: u32, min: u64, result: AttemptResult) -> JournalRow {
    JournalRow::End(
        AttemptEnd::new(AttemptKey::new("146", phase, n), t(min), result).with_lock(LOCK),
    )
}
#[test]
fn the_wait_for_a_verdict_counts() {
    for second in [false, true] {
        for (choice, killed) in [
            (Some(PendingChoice::TestWrong), false),
            (Some(PendingChoice::TestWrong), true),
            (Some(PendingChoice::TestRight), false),
            (None, false),
        ] {
            let mut rows = vec![
                JournalRow::Start(s(Phase::Red, 1, 0)),
                e(Phase::Red, 1, 1, AttemptResult::Ok),
                JournalRow::Start(s(Phase::Green, 1, 1)),
                e(Phase::Green, 1, 2, AttemptResult::WrongTest),
            ];
            if second {
                rows.extend([
                    JournalRow::Start(s(Phase::Red, 2, 2).with_repair(None)),
                    e(Phase::Red, 2, 3, AttemptResult::Ok),
                    JournalRow::Start(s(Phase::Green, 2, 3)),
                    e(Phase::Green, 2, 4, AttemptResult::WrongTest),
                ]);
            }
            let end = if second { 4 } else { 2 };
            let n = if second { 3 } else { 2 };
            let phase = if choice == Some(PendingChoice::TestRight) {
                Phase::Green
            } else {
                Phase::Red
            };
            let mut start = s(phase, n, end + 600);
            if phase == Phase::Red {
                start = start.with_repair(None);
            }
            if let Some(choice) = choice {
                start = start.with_answer(AnswerRef::new(t(end + 599), choice, false));
            }
            rows.push(JournalRow::Start(start.clone()));
            if killed {
                rows.push(e(phase, n, end + 601, AttemptResult::Interrupted));
                rows.push(JournalRow::Start(
                    s(phase, n + 1, end + 602)
                        .with_repair(None)
                        .with_answer(start.answer().unwrap()),
                ));
            }
            rows.push(e(
                phase,
                if killed { n + 1 } else { n },
                end + 603,
                AttemptResult::Ok,
            ));
            if phase == Phase::Red {
                rows.extend([
                    JournalRow::Start(s(Phase::Green, n, end + 603)),
                    e(Phase::Green, n, end + 604, AttemptResult::Ok),
                ]);
            }
            let numbers = Numbers::of(&JournalRead::new("/j", rows, vec![]), None).with_delivery(
                Ok(Some(DeliveryRead::new(
                    vec![
                        LockDelivery::new("aaaaaaaaaaaa", "feature", "merged")
                            .with_merge_at(t(end + 610).unix_millis() / 1000)
                            .with_waiting(0)
                            .with_redos(if phase == Phase::Red { n } else { n - 1 }),
                    ],
                    vec![],
                    vec![],
                ))),
            );
            let all = numbers.outside_waits();
            let waits = all[0].as_ref().unwrap();
            assert_eq!(
                waits.waited_ms(),
                if choice.is_some() { 36_000_000 } else { 0 },
                "second={second} choice={choice:?} killed={killed}"
            );
            assert_eq!(waits.reruns(), u32::from(choice.is_some()));
            assert_eq!(waits.hand_repairs(), 1);
            assert_eq!(
                waits.repairs(),
                u32::from(second)
                    + if phase == Phase::Red {
                        1 + u32::from(killed)
                    } else {
                        0
                    }
            );
            if choice.is_some() {
                let wait = &waits.waits()[0];
                assert_eq!(wait.from(), t(end));
                assert_eq!(wait.until(), Some(t(end + 600)));
                assert_eq!(wait.end(), OutsideWaitEnd::Rerun);
                assert_eq!(wait.ms(), Some(36_000_000));
                assert!(numbers.to_string().contains(&format!(
                    "green {} wrong_test at {}, until the rerun at {}: 10h 00m 00s",
                    if second { 2 } else { 1 },
                    t(end),
                    t(end + 600)
                )));
            } else {
                assert!(!waits.waits().iter().any(|w| matches!(
                    w.start(),
                    OutsideWaitStart::Stop {
                        result: AttemptResult::WrongTest,
                        ..
                    }
                )));
            }
        }
    }
}
