use shipmaster_core::{Caps, Fact, Item, Lane, Outcome, Report, Rounds, Sha, State};

const CAPS: Caps = Caps { ci: 2, review: 2 };
const FACTS: [Fact; 8] = [
    Fact::Started,
    Fact::SpecReady,
    Fact::RedCommitted,
    Fact::GreenCommitted,
    Fact::PrOpened,
    Fact::CiPassed,
    Fact::ReviewApproved,
    Fact::Merged,
];
const STATES: [State; 11] = [
    State::Queued,
    State::Spec,
    State::Red,
    State::Green,
    State::Pr,
    State::Ci,
    State::Review,
    State::Merge,
    State::Done,
    State::Fix,
    State::Waiting,
];

fn sha(ch: char) -> Sha {
    let hex = ch.to_string().repeat(40);
    let parsed = Sha::parse(&hex);
    assert!(parsed.is_some(), "valid SHA must parse: {hex}");
    parsed.unwrap()
}

fn snapshot(item: &Item) -> (State, Option<Sha>, Rounds) {
    (item.state(), item.head(), item.rounds())
}

fn moved(item: &mut Item, report: Report, to: State) {
    let from = item.state();
    assert_eq!(item.report(report), Outcome::Moved { from, to });
    assert_eq!(item.state(), to);
}

fn fact_moves(item: &mut Item, fact: Fact, to: State) {
    let from = item.state();
    assert_eq!(item.apply(fact), Outcome::Moved { from, to });
    assert_eq!(item.state(), to);
}

fn ignored(item: &mut Item, report: Report) {
    let before = snapshot(item);
    assert_eq!(item.report(report), Outcome::Ignored { state: before.0 });
    assert_eq!(snapshot(item), before);
}

fn reports() -> [Report; 5] {
    let a = sha('a');
    [
        Report::Head(a),
        Report::Ci {
            sha: a,
            passed: true,
        },
        Report::Ci {
            sha: a,
            passed: false,
        },
        Report::Review {
            sha: a,
            approved: true,
        },
        Report::Review {
            sha: a,
            approved: false,
        },
    ]
}

// Setup uses only the frozen public API and checks each transition.
fn at(lane: Lane, caps: Caps, target: State) -> Item {
    let mut item = Item::tracked(lane, caps);
    assert_eq!(item.lane(), lane);
    assert_eq!(
        snapshot(&item),
        (
            State::Queued,
            None,
            Rounds {
                ci_failures: 0,
                review: 0
            }
        )
    );
    if target == State::Queued {
        return item;
    }
    let first = if lane == Lane::Behavior {
        State::Spec
    } else {
        State::Green
    };
    fact_moves(&mut item, Fact::Started, first);
    if target == first {
        return item;
    }
    if lane == Lane::Behavior {
        fact_moves(&mut item, Fact::SpecReady, State::Red);
        if target == State::Red {
            return item;
        }
        fact_moves(&mut item, Fact::RedCommitted, State::Green);
        if target == State::Green {
            return item;
        }
    }
    fact_moves(&mut item, Fact::GreenCommitted, State::Pr);
    if target == State::Pr {
        return item;
    }
    moved(&mut item, Report::Head(sha('a')), State::Ci);
    assert_eq!(item.head(), Some(sha('a')));
    if target == State::Ci {
        return item;
    }
    if matches!(target, State::Fix | State::Waiting) {
        moved(
            &mut item,
            Report::Ci {
                sha: sha('a'),
                passed: false,
            },
            target,
        );
        return item;
    }
    moved(
        &mut item,
        Report::Ci {
            sha: sha('a'),
            passed: true,
        },
        State::Review,
    );
    if target == State::Review {
        return item;
    }
    moved(
        &mut item,
        Report::Review {
            sha: sha('a'),
            approved: true,
        },
        State::Merge,
    );
    if target == State::Merge {
        return item;
    }
    fact_moves(&mut item, Fact::Merged, State::Done);
    assert_eq!(target, State::Done);
    item
}

fn ci(caps: Caps) -> Item {
    at(Lane::Behavior, caps, State::Ci)
}
fn review(caps: Caps) -> Item {
    at(Lane::Behavior, caps, State::Review)
}

#[test] // AC 1: also checks initialization, lane and every outcome.
fn tracked_behavior_path_reaches_done() {
    at(Lane::Behavior, CAPS, State::Done);
}

#[test] // AC 1: mechanical skips Spec and Red.
fn tracked_mechanical_path_reaches_done() {
    at(Lane::Mechanical, CAPS, State::Done);
}

#[test] // AC 2, 18: all reachable states, then the expected input still works.
fn unsigned_results_are_ignored_in_every_tracked_state() {
    for lane in [Lane::Behavior, Lane::Mechanical] {
        for state in STATES {
            if lane == Lane::Mechanical && matches!(state, State::Spec | State::Red) {
                continue;
            }
            let caps = if state == State::Waiting {
                Caps { ci: 1, review: 2 }
            } else {
                CAPS
            };
            let mut item = at(lane, caps, state);
            for fact in [Fact::PrOpened, Fact::CiPassed, Fact::ReviewApproved] {
                let before = snapshot(&item);
                assert_eq!(item.apply(fact), Outcome::Ignored { state });
                assert_eq!(snapshot(&item), before);
            }
            match state {
                State::Queued => fact_moves(
                    &mut item,
                    Fact::Started,
                    if lane == Lane::Behavior {
                        State::Spec
                    } else {
                        State::Green
                    },
                ),
                State::Spec => fact_moves(&mut item, Fact::SpecReady, State::Red),
                State::Red => fact_moves(&mut item, Fact::RedCommitted, State::Green),
                State::Green => fact_moves(&mut item, Fact::GreenCommitted, State::Pr),
                State::Pr | State::Fix => moved(&mut item, Report::Head(sha('b')), State::Ci),
                State::Ci => moved(
                    &mut item,
                    Report::Ci {
                        sha: sha('a'),
                        passed: true,
                    },
                    State::Review,
                ),
                State::Review => moved(
                    &mut item,
                    Report::Review {
                        sha: sha('a'),
                        approved: true,
                    },
                    State::Merge,
                ),
                State::Merge => fact_moves(&mut item, Fact::Merged, State::Done),
                State::Waiting | State::Done => {}
            }
        }
    }
}

#[test] // AC 3: reports cannot change either legacy lane or its next transition.
fn legacy_items_ignore_all_reports_through_both_paths() {
    for lane in [Lane::Behavior, Lane::Mechanical] {
        let mut item = Item::new(lane);
        let path: &[(Fact, State)] = if lane == Lane::Behavior {
            &[
                (Fact::Started, State::Spec),
                (Fact::SpecReady, State::Red),
                (Fact::RedCommitted, State::Green),
                (Fact::GreenCommitted, State::Pr),
                (Fact::PrOpened, State::Ci),
                (Fact::CiPassed, State::Review),
                (Fact::ReviewApproved, State::Merge),
                (Fact::Merged, State::Done),
            ]
        } else {
            &[
                (Fact::Started, State::Green),
                (Fact::GreenCommitted, State::Pr),
                (Fact::PrOpened, State::Ci),
                (Fact::CiPassed, State::Review),
                (Fact::ReviewApproved, State::Merge),
                (Fact::Merged, State::Done),
            ]
        };
        for step in 0..=path.len() {
            for report in reports() {
                ignored(&mut item, report);
            }
            assert_eq!(item.head(), None);
            assert_eq!(
                item.rounds(),
                Rounds {
                    ci_failures: 0,
                    review: 0
                }
            );
            if let Some(&(fact, to)) = path.get(step) {
                fact_moves(&mut item, fact, to);
            }
        }
    }
}

#[test] // AC 4
fn stale_ci_pass_is_ignored_then_current_pass_moves() {
    let mut item = ci(CAPS);
    ignored(
        &mut item,
        Report::Ci {
            sha: sha('b'),
            passed: true,
        },
    );
    moved(
        &mut item,
        Report::Ci {
            sha: sha('a'),
            passed: true,
        },
        State::Review,
    );
}

#[test] // AC 4: stale failure must not consume the single allowed failure.
fn stale_ci_failure_does_not_consume_cap() {
    let mut item = ci(CAPS);
    ignored(
        &mut item,
        Report::Ci {
            sha: sha('b'),
            passed: false,
        },
    );
    moved(
        &mut item,
        Report::Ci {
            sha: sha('a'),
            passed: false,
        },
        State::Fix,
    );
    assert_eq!(
        item.rounds(),
        Rounds {
            ci_failures: 1,
            review: 0
        }
    );
}

#[test] // AC 5: previous actual head, both approval and Blocking verdict.
fn previous_head_review_is_ignored_for_both_verdicts() {
    for approved in [true, false] {
        let mut item = review(CAPS);
        moved(&mut item, Report::Head(sha('b')), State::Ci);
        moved(
            &mut item,
            Report::Ci {
                sha: sha('b'),
                passed: true,
            },
            State::Review,
        );
        ignored(
            &mut item,
            Report::Review {
                sha: sha('a'),
                approved,
            },
        );
        moved(
            &mut item,
            Report::Review {
                sha: sha('b'),
                approved,
            },
            if approved { State::Merge } else { State::Fix },
        );
        assert_eq!(item.rounds().review, u8::from(!approved));
    }
}

#[test] // AC 6: new head preserves the count rather than clearing it.
fn first_ci_failure_recovers_on_new_head_with_count_preserved() {
    let mut item = ci(CAPS);
    moved(
        &mut item,
        Report::Ci {
            sha: sha('a'),
            passed: false,
        },
        State::Fix,
    );
    assert_eq!(
        item.rounds(),
        Rounds {
            ci_failures: 1,
            review: 0
        }
    );
    moved(&mut item, Report::Head(sha('b')), State::Ci);
    assert_eq!(item.head(), Some(sha('b')));
    assert_eq!(item.rounds().ci_failures, 1);
}

#[test] // AC 7
fn second_consecutive_ci_failure_reaches_waiting() {
    let mut item = ci(CAPS);
    moved(
        &mut item,
        Report::Ci {
            sha: sha('a'),
            passed: false,
        },
        State::Fix,
    );
    moved(&mut item, Report::Head(sha('b')), State::Ci);
    moved(
        &mut item,
        Report::Ci {
            sha: sha('b'),
            passed: false,
        },
        State::Waiting,
    );
    assert_eq!(
        item.rounds(),
        Rounds {
            ci_failures: 2,
            review: 0
        }
    );
}

#[test] // AC 8: the full fail/pass/review-fail/fail sequence.
fn ci_pass_resets_consecutive_failures_only() {
    let mut item = ci(CAPS);
    moved(
        &mut item,
        Report::Ci {
            sha: sha('a'),
            passed: false,
        },
        State::Fix,
    );
    moved(&mut item, Report::Head(sha('b')), State::Ci);
    moved(
        &mut item,
        Report::Ci {
            sha: sha('b'),
            passed: true,
        },
        State::Review,
    );
    assert_eq!(
        item.rounds(),
        Rounds {
            ci_failures: 0,
            review: 0
        }
    );
    moved(
        &mut item,
        Report::Review {
            sha: sha('b'),
            approved: false,
        },
        State::Fix,
    );
    moved(&mut item, Report::Head(sha('c')), State::Ci);
    moved(
        &mut item,
        Report::Ci {
            sha: sha('c'),
            passed: false,
        },
        State::Fix,
    );
    assert_eq!(
        item.rounds(),
        Rounds {
            ci_failures: 1,
            review: 1
        }
    );
}

#[test] // AC 9: a CI pass cannot reset review rounds.
fn second_blocking_review_reaches_waiting() {
    let mut item = review(CAPS);
    moved(
        &mut item,
        Report::Review {
            sha: sha('a'),
            approved: false,
        },
        State::Fix,
    );
    assert_eq!(item.rounds().review, 1);
    moved(&mut item, Report::Head(sha('b')), State::Ci);
    moved(
        &mut item,
        Report::Ci {
            sha: sha('b'),
            passed: true,
        },
        State::Review,
    );
    assert_eq!(item.rounds().review, 1);
    moved(
        &mut item,
        Report::Review {
            sha: sha('b'),
            approved: false,
        },
        State::Waiting,
    );
    assert_eq!(
        item.rounds(),
        Rounds {
            ci_failures: 0,
            review: 2
        }
    );
}

#[test] // AC 9 boundary: even an approval does not reset review rounds.
fn approval_and_head_changes_preserve_review_rounds() {
    let mut item = review(CAPS);
    moved(
        &mut item,
        Report::Review {
            sha: sha('a'),
            approved: false,
        },
        State::Fix,
    );
    moved(&mut item, Report::Head(sha('b')), State::Ci);
    moved(
        &mut item,
        Report::Ci {
            sha: sha('b'),
            passed: true,
        },
        State::Review,
    );
    moved(
        &mut item,
        Report::Review {
            sha: sha('b'),
            approved: true,
        },
        State::Merge,
    );
    assert_eq!(item.rounds().review, 1);
    moved(&mut item, Report::Head(sha('c')), State::Ci);
    moved(
        &mut item,
        Report::Ci {
            sha: sha('c'),
            passed: true,
        },
        State::Review,
    );
    moved(
        &mut item,
        Report::Review {
            sha: sha('c'),
            approved: false,
        },
        State::Waiting,
    );
    assert_eq!(item.rounds().review, 2);
}

#[test] // AC 10: includes both extremes of the other cap.
fn ci_cap_is_independent_of_review_cap() {
    for review in [0, u8::MAX] {
        let mut item = ci(Caps { ci: 1, review });
        moved(
            &mut item,
            Report::Ci {
                sha: sha('a'),
                passed: false,
            },
            State::Waiting,
        );
        assert_eq!(
            item.rounds(),
            Rounds {
                ci_failures: 1,
                review: 0
            }
        );
    }
}

#[test] // AC 10
fn review_cap_is_independent_of_ci_cap() {
    for ci in [0, u8::MAX] {
        let mut item = review(Caps { ci, review: 1 });
        moved(
            &mut item,
            Report::Review {
                sha: sha('a'),
                approved: false,
            },
            State::Waiting,
        );
        assert_eq!(
            item.rounds(),
            Rounds {
                ci_failures: 0,
                review: 1
            }
        );
    }
}

#[test] // AC 11: zero does not mean waiting at construction or on a pass.
fn zero_ci_cap_waits_on_first_failure() {
    let mut item = ci(Caps { ci: 0, review: 2 });
    moved(
        &mut item,
        Report::Ci {
            sha: sha('a'),
            passed: false,
        },
        State::Waiting,
    );
    assert_eq!(item.rounds().ci_failures, 1);
}

#[test] // AC 11: reaching Review proves CI success works with zero caps.
fn zero_review_cap_waits_on_first_blocking_verdict() {
    let mut item = review(Caps { ci: 0, review: 0 });
    moved(
        &mut item,
        Report::Review {
            sha: sha('a'),
            approved: false,
        },
        State::Waiting,
    );
    assert_eq!(item.rounds().review, 1);
}

#[test] // AC 12: approval invalidated from both eligible states.
fn new_head_in_review_or_merge_requires_ci_and_fresh_approval() {
    for state in [State::Review, State::Merge] {
        let mut item = at(Lane::Behavior, CAPS, state);
        moved(&mut item, Report::Head(sha('b')), State::Ci);
        assert_eq!(item.head(), Some(sha('b')));
        ignored(
            &mut item,
            Report::Review {
                sha: sha('a'),
                approved: true,
            },
        );
        moved(
            &mut item,
            Report::Ci {
                sha: sha('b'),
                passed: true,
            },
            State::Review,
        );
        ignored(
            &mut item,
            Report::Review {
                sha: sha('a'),
                approved: true,
            },
        );
        moved(
            &mut item,
            Report::Review {
                sha: sha('b'),
                approved: true,
            },
            State::Merge,
        );
    }
}

#[test] // AC 13: self-transition is Moved, stale results of both kinds count nothing.
fn new_head_in_ci_moves_to_ci_and_rejects_old_results() {
    let mut item = ci(CAPS);
    moved(&mut item, Report::Head(sha('b')), State::Ci);
    assert_eq!(item.head(), Some(sha('b')));
    for passed in [true, false] {
        ignored(
            &mut item,
            Report::Ci {
                sha: sha('a'),
                passed,
            },
        );
    }
    moved(
        &mut item,
        Report::Ci {
            sha: sha('b'),
            passed: true,
        },
        State::Review,
    );
}

#[test] // AC 14: case-insensitive equality applies to duplicate heads too.
fn same_head_is_ignored_in_ci_review_merge_and_fix() {
    for state in [State::Ci, State::Review, State::Merge, State::Fix] {
        let mut item = at(Lane::Behavior, CAPS, state);
        ignored(&mut item, Report::Head(sha('a')));
        ignored(&mut item, Report::Head(sha('A')));
    }
}

#[test] // AC 14: before Pr no head is recorded; terminal states keep their head.
fn heads_outside_allowed_states_are_ignored() {
    for state in [
        State::Queued,
        State::Spec,
        State::Red,
        State::Green,
        State::Waiting,
        State::Done,
    ] {
        let caps = if state == State::Waiting {
            Caps { ci: 1, review: 2 }
        } else {
            CAPS
        };
        let mut item = at(Lane::Behavior, caps, state);
        ignored(&mut item, Report::Head(sha('b')));
        if matches!(
            state,
            State::Queued | State::Spec | State::Red | State::Green
        ) {
            assert_eq!(item.head(), None);
        }
    }
}

#[test] // AC 15: neither early approval nor early Blocking verdict is buffered.
fn review_in_ci_is_ignored_and_must_be_reported_again() {
    for approved in [true, false] {
        let mut item = ci(CAPS);
        let report = Report::Review {
            sha: sha('a'),
            approved,
        };
        ignored(&mut item, report);
        moved(
            &mut item,
            Report::Ci {
                sha: sha('a'),
                passed: true,
            },
            State::Review,
        );
        assert_eq!(
            item.rounds(),
            Rounds {
                ci_failures: 0,
                review: 0
            }
        );
        moved(
            &mut item,
            report,
            if approved { State::Merge } else { State::Fix },
        );
    }
}

#[test] // AC 16: a late failure must not consume a cap or reset review rounds.
fn ci_results_in_review_are_ignored() {
    let mut item = review(CAPS);
    moved(
        &mut item,
        Report::Review {
            sha: sha('a'),
            approved: false,
        },
        State::Fix,
    );
    moved(&mut item, Report::Head(sha('b')), State::Ci);
    moved(
        &mut item,
        Report::Ci {
            sha: sha('b'),
            passed: true,
        },
        State::Review,
    );
    for passed in [true, false] {
        ignored(
            &mut item,
            Report::Ci {
                sha: sha('b'),
                passed,
            },
        );
    }
    assert_eq!(item.rounds().review, 1);
    moved(
        &mut item,
        Report::Review {
            sha: sha('b'),
            approved: true,
        },
        State::Merge,
    );
}

#[test] // AC 17: every successful report, including Head from Ci, moves once.
fn repeated_success_reports_move_once() {
    let mut item = at(Lane::Behavior, CAPS, State::Pr);
    for (report, to) in [
        (Report::Head(sha('a')), State::Ci),
        (Report::Head(sha('b')), State::Ci),
        (
            Report::Ci {
                sha: sha('b'),
                passed: true,
            },
            State::Review,
        ),
        (
            Report::Review {
                sha: sha('b'),
                approved: true,
            },
            State::Merge,
        ),
    ] {
        moved(&mut item, report, to);
        ignored(&mut item, report);
    }
}

#[test] // AC 17: duplicates in Fix and at the cap cannot increment again.
fn repeated_failures_count_once() {
    for cap in [1, 2] {
        let target = if cap == 1 { State::Waiting } else { State::Fix };
        let caps = Caps {
            ci: cap,
            review: cap,
        };
        let mut item = ci(caps);
        let report = Report::Ci {
            sha: sha('a'),
            passed: false,
        };
        moved(&mut item, report, target);
        ignored(&mut item, report);
        assert_eq!(item.rounds().ci_failures, 1);
        let mut item = review(caps);
        let report = Report::Review {
            sha: sha('a'),
            approved: false,
        };
        moved(&mut item, report, target);
        ignored(&mut item, report);
        assert_eq!(item.rounds().review, 1);
    }
}

fn terminal_ignores_all(mut item: Item) {
    for _ in 0..2 {
        for fact in FACTS {
            let before = snapshot(&item);
            assert_eq!(item.apply(fact), Outcome::Ignored { state: before.0 });
            assert_eq!(snapshot(&item), before);
        }
        for report in reports().into_iter().chain([
            Report::Head(sha('b')),
            Report::Ci {
                sha: sha('b'),
                passed: true,
            },
            Report::Ci {
                sha: sha('b'),
                passed: false,
            },
            Report::Review {
                sha: sha('b'),
                approved: true,
            },
            Report::Review {
                sha: sha('b'),
                approved: false,
            },
        ]) {
            ignored(&mut item, report);
        }
    }
}

#[test] // AC 18: Waiting through either cap preserves nonzero counters and head.
fn waiting_after_either_cap_ignores_every_fact_and_report() {
    terminal_ignores_all(at(
        Lane::Behavior,
        Caps { ci: 1, review: 2 },
        State::Waiting,
    ));
    let mut item = review(Caps { ci: 2, review: 1 });
    moved(
        &mut item,
        Report::Review {
            sha: sha('a'),
            approved: false,
        },
        State::Waiting,
    );
    terminal_ignores_all(item);
}

#[test] // AC 14 and terminal Done rule, both lanes.
fn done_ignores_every_fact_and_report() {
    for lane in [Lane::Behavior, Lane::Mechanical] {
        terminal_ignores_all(at(lane, CAPS, State::Done));
    }
}

#[test] // AC 19: both hash widths, mixed digits and letters, case-insensitive.
fn sha_accepts_both_widths_and_compares_without_case() {
    for len in [40, 64] {
        let lower = "0123456789abcdef".repeat(4)[..len].to_owned();
        let parsed = Sha::parse(&lower);
        assert!(parsed.is_some(), "valid {len}-digit SHA");
        assert_eq!(parsed, Sha::parse(&lower.to_uppercase()));
        assert_ne!(parsed, Sha::parse(&"b".repeat(len)));
    }
    assert_ne!(Sha::parse(&"a".repeat(40)), Sha::parse(&"a".repeat(64)));
}

#[test] // AC 19 control: no trimming, prefixes, non-ASCII or invalid lengths.
fn sha_rejects_invalid_lengths_and_non_ascii_hex() {
    for len in [0, 1, 39, 41, 63, 65] {
        assert_eq!(Sha::parse(&"a".repeat(len)), None);
    }
    for invalid in [
        format!("{}g", "a".repeat(39)),
        format!("{}é", "a".repeat(38)),
        format!(" {}", "a".repeat(40)),
        format!("{}\n", "a".repeat(40)),
        format!("0x{}", "a".repeat(38)),
        format!("{}\0", "a".repeat(63)),
    ] {
        assert_eq!(Sha::parse(&invalid), None, "{invalid:?}");
    }
}

#[test] // AC 20: includes recovery, ignored reports, terminal input and both lanes.
fn identical_tracked_inputs_have_identical_outcomes_and_snapshots() {
    for lane in [Lane::Behavior, Lane::Mechanical] {
        let mut first = Item::tracked(lane, CAPS);
        let mut second = Item::tracked(lane, CAPS);
        for fact in [
            Fact::Started,
            Fact::SpecReady,
            Fact::RedCommitted,
            Fact::GreenCommitted,
        ] {
            assert_eq!(first.apply(fact), second.apply(fact));
            assert_eq!(snapshot(&first), snapshot(&second));
        }
        for report in [
            Report::Head(sha('a')),
            Report::Ci {
                sha: sha('a'),
                passed: false,
            },
            Report::Head(sha('b')),
            Report::Ci {
                sha: sha('a'),
                passed: true,
            },
            Report::Ci {
                sha: sha('b'),
                passed: true,
            },
            Report::Review {
                sha: sha('b'),
                approved: false,
            },
            Report::Head(sha('c')),
            Report::Ci {
                sha: sha('c'),
                passed: true,
            },
            Report::Review {
                sha: sha('c'),
                approved: false,
            },
            Report::Head(sha('a')),
        ] {
            assert_eq!(first.report(report), second.report(report));
            assert_eq!(snapshot(&first), snapshot(&second));
            assert_eq!(first.lane(), lane);
            assert_eq!(second.lane(), lane);
        }
        assert_eq!(first.state(), State::Waiting);
        assert_eq!(
            first.rounds(),
            Rounds {
                ci_failures: 0,
                review: 2
            }
        );
    }
}

#[test] // Report eligibility: no head before Pr; neither verdict is accepted in Fix.
fn ci_and_review_reports_outside_their_states_change_nothing() {
    for state in [
        State::Queued,
        State::Spec,
        State::Red,
        State::Green,
        State::Pr,
        State::Fix,
        State::Merge,
    ] {
        let mut item = at(Lane::Behavior, CAPS, state);
        for report in reports().into_iter().skip(1) {
            ignored(&mut item, report);
        }
        if state == State::Fix {
            for fact in FACTS {
                let before = snapshot(&item);
                assert_eq!(item.apply(fact), Outcome::Ignored { state });
                assert_eq!(snapshot(&item), before);
            }
            moved(&mut item, Report::Head(sha('b')), State::Ci);
        }
    }
}
