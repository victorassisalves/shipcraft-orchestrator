//! Item 147: a message at a green PR opens a change round, never a push to a moved PR.
#![allow(dead_code)]
include!("../../shipmaster-cli/tests/fixtures/me.rs");
include!("fixtures/change_support.rs");

#[test]
fn a_change_goes_from_the_wait_to_the_wait() {
    cases(
        [(false, false), (false, true), (true, true)],
        |(mechanical, uncommitted)| {
            let r = ChangeRun::lane(mechanical);
            if uncommitted {
                *r.sessions.borrow_mut() = vec![Session {
                    dirty: paths(&[FIX_PATH]),
                    ..Session::nothing()
                }]
                .into();
            }
            let a = r.deliveries.borrow()[0].1[0].clone();
            let result = r.run();
            assert_eq!(r.requests.borrow().len(), 1, "{result:?}");
            let done = result.unwrap();
            assert_eq!(done.head(), sha(F1));
            assert_eq!(done.merge_commit(), sha(M));
            r.session(0, FixReason::Change, 1, H, Some(&a));
            assert_eq!(r.ends().len(), 1);
            assert_eq!(r.ends()[0].result(), AttemptResult::Ok);
            assert_eq!(r.ends()[0].fix_commit(), Some(sha(F1)));
            assert_eq!(r.waits(), 2);
            ordered(
                &r.calls(),
                &[
                    "shipmaster: waiting",
                    "pr:number",
                    "git:branch",
                    "git:head",
                    "git:tree",
                    "row:start",
                    "shipmaster: the answer change goes to this fix session",
                    "session",
                    "row:end",
                    "shipmaster: fix committed",
                    "pr:number",
                    "push",
                    "pr:branch",
                    &format!("statuses:{F1}"),
                    "shipmaster: ci passed",
                    "shipmaster: review approved",
                    "shipmaster: waiting",
                ],
            );
            assert!(
                !r.calls()
                    .iter()
                    .any(|s| ["ci:evidence", "review:evidence", "red"].contains(&s.as_str()))
            );
            let args = r.args.borrow();
            assert_eq!(args.len(), 1);
            let body = &args[0].1;
            if mechanical {
                assert!(!body.contains(CHANGE_BODY));
            } else {
                assert!(body.ends_with(&format!("\n\n{CHANGE_BODY}\n")), "{body}");
            }
            if uncommitted {
                let subject = format!("fix: change round 1 for item {}", r.f.spec.id());
                assert_eq!(
                    *r.commits.borrow(),
                    [if mechanical {
                        subject.clone()
                    } else {
                        format!("{subject}\n\n{COMMIT_BODY}")
                    }]
                );
                assert!(
                    r.lines()
                        .contains(&format!("shipmaster: commit: {subject}"))
                );
            } else {
                assert!(r.commits.borrow().is_empty());
            }
        },
    );
}

#[test]
fn what_the_pr_says_comes_before_the_message() {
    cases(
        ["merged", "pending-merge", "closed", "moved", "unread"],
        |mode| {
            let r = ChangeRun::new();
            *r.views.borrow_mut() = match mode {
                "merged" => vec![Ok(pr(PrState::Merged, H, Some(M)))],
                "pending-merge" => vec![
                    Ok(pr(PrState::Merged, H, None)),
                    Ok(pr(PrState::Merged, H, Some(M))),
                ],
                "closed" => vec![Ok(pr(PrState::Closed, H, None))],
                "moved" => vec![Ok(pr(PrState::Open, N, None))],
                _ => vec![
                    Err(fail("gh pr view", "offline")),
                    Ok(pr(PrState::Merged, H, Some(M))),
                ],
            }
            .into();
            let result = r.run();
            match mode {
                "closed" => assert_eq!(
                    result.unwrap_err(),
                    Refusal::new(
                        "shipmaster",
                        "PR #13 was closed without a merge",
                        "gh pr view 13 says CLOSED and gives no merge commit",
                        &format!(
                            "reopen it at {U} and merge it yourself with shipcraft merge 13, or start the item over as AGENTS.md says; shipmaster run does not resume"
                        )
                    )
                ),
                "moved" => assert_eq!(
                    result.unwrap_err(),
                    Refusal::new(
                        "shipmaster",
                        &format!("PR #13 has a new head {N} while shipmaster waited"),
                        &format!(
                            "shipcraft/ci and shipcraft/review were read at {H}, and nothing has judged {N} yet"
                        ),
                        &format!(
                            "run shipcraft pr on {B} to judge {N}, then merge it yourself with shipcraft merge 13"
                        )
                    )
                ),
                _ => assert_eq!(result.unwrap().head(), sha(H)),
            }
            assert!(r.requests.borrow().is_empty());
            assert!(r.rows.borrow().is_empty());
            assert!(r.args.borrow().is_empty());
            // No answer read after a non-open read of the PR, even with no merge SHA yet.
            let calls = r.calls();
            let first = calls.iter().position(|s| s == "pr:number").unwrap();
            assert!(!calls[first..].iter().any(|s| s == "answers"));
        },
    );
    let mut r = ChangeRun::new();
    r.with_answers = false;
    *r.views.borrow_mut() = vec![
        Ok(pr(PrState::Open, H, None)),
        Ok(pr(PrState::Merged, H, Some(M))),
    ]
    .into();
    assert_eq!(r.run().unwrap().head(), sha(H));
    assert!(r.requests.borrow().is_empty());
    assert!(r.rows.borrow().is_empty());
}
fn limit_refusal(minutes: u32) -> Refusal {
    Refusal::new(
        "shipmaster",
        &format!("PR #13 was not merged within {minutes} min"),
        &format!(
            "shipmaster read PR #13 open at {H} for {minutes} min or more, with no merge, no close and no new head (the limit --merge-wait gave); shipmaster never merges"
        ),
        &format!(
            "PR #13 stays open at {U}; merge it yourself with shipcraft merge 13 once you checked it, then run shipmaster run again: it reads the merge and ends the item; to wait longer before the merge, run the same command with a larger --merge-wait or without it, keeping its --ci-cap and --review-cap"
        ),
    )
}
#[test]
fn the_message_comes_before_the_limit() {
    for present in [true, false] {
        let mut r = ChangeRun::new();
        r.merge_wait = Some(1);
        *r.sessions.borrow_mut() = vec![Session::nothing()].into();
        *r.views.borrow_mut() = vec![Ok(pr(PrState::Open, H, None)); 12].into();
        r.deliveries.borrow_mut()[0].0 = 3; // Two 30-second polls elapsed.
        if !present {
            r.deliveries.borrow_mut().clear();
        }
        let result = r.run();
        assert_eq!(
            r.requests.borrow().len(),
            usize::from(present),
            "{result:?}"
        );
        assert_eq!(result.unwrap_err(), limit_refusal(1));
        assert_eq!(r.waits(), if present { 2 } else { 1 });
        assert_eq!(r.pr_reads.get(), if present { 6 } else { 3 });
    }
}
#[test]
fn only_a_message_for_the_last_row_opens_a_round() {
    cases(
        [
            "row",
            "item",
            "project",
            "future",
            "hold",
            "plain-retry",
            "plain-change",
            "ok",
            "refused",
            "failed",
            "wrong-test",
            "unread",
        ],
        |mode| {
            let mut r = ChangeRun::new();
            let a = r.deliveries.borrow()[0].1[0].clone();
            let mut answers = vec![a.clone()];
            match mode {
                "row" => {
                    answers = vec![
                        PendingAnswer::new(a.id(), Some(t(0)), a.choice(), a.at())
                            .with_note(a.note().unwrap().clone()),
                    ]
                }
                "item" | "project" => {
                    answers = vec![
                        PendingAnswer::new(
                            if mode == "item" {
                                "p1/003/merge_wait"
                            } else {
                                "p2/002/merge_wait"
                            },
                            a.at_row(),
                            a.choice(),
                            a.at(),
                        )
                        .with_note(a.note().unwrap().clone()),
                    ]
                }
                "future" => {
                    answers = vec![
                        PendingAnswer::new(a.id(), a.at_row(), a.choice(), t(1_000_000))
                            .with_note(a.note().unwrap().clone()),
                    ]
                }
                "hold" => answers.push(PendingAnswer::new(
                    a.id(),
                    a.at_row(),
                    PendingChoice::Hold,
                    t(31),
                )),
                "plain-retry" | "plain-change" => {
                    answers = vec![PendingAnswer::new(
                        a.id(),
                        a.at_row(),
                        if mode == "plain-retry" {
                            PendingChoice::Retry
                        } else {
                            a.choice()
                        },
                        a.at(),
                    )]
                }
                "ok" | "refused" | "failed" | "wrong-test" => {
                    add_round(
                        &mut r.prior,
                        FixReason::Change,
                        H,
                        match mode {
                            "ok" => AttemptResult::Ok,
                            "refused" => AttemptResult::Refused,
                            "failed" => AttemptResult::Failed,
                            _ => AttemptResult::WrongTest,
                        },
                        None,
                        Some(&a),
                    );
                }
                "unread" => {
                    r.answer_errors.set(4);
                }
                _ => unreachable!(),
            }
            r.deliveries
                .replace(vec![(if mode == "unread" { 3 } else { 1 }, answers)]);
            *r.sessions.borrow_mut() = vec![Session::nothing()].into();
            *r.views.borrow_mut() = vec![Ok(pr(PrState::Open, H, None)); 3]
                .into_iter()
                .chain([Ok(pr(PrState::Merged, H, Some(M)))])
                .collect();
            let result = r.run();
            assert_eq!(
                r.requests.borrow().len(),
                usize::from(mode == "unread"),
                "{mode}: {result:?}"
            );
            assert_eq!(result.unwrap().head(), sha(H));
            if mode == "unread" {
                assert_eq!(r.lines().iter().filter(|s| s.as_str() == "shipmaster: the answers cannot be read: badfile; this run goes on without them").count(), 1);
            } else {
                assert!(r.rows.borrow().is_empty());
            }
        },
    );
}
#[test]
fn a_round_that_left_nothing_waits_again() {
    cases(
        [
            ("ok", false),
            ("ok", true),
            ("exit", false),
            ("exit", true),
            ("timeout", false),
            ("timeout", true),
            ("missing", false),
            ("end-error", true),
        ],
        |(mode, final_message)| {
            let mut r = ChangeRun::new();
            let mut end = match mode {
                "exit" => SessionEnd::new(Some(1), false),
                "timeout" => SessionEnd::new(None, true),
                _ => session(),
            };
            if final_message {
                end = end.with_final_message("Nothing remains.\nNeeds a new item.");
            }
            let missing = mode == "missing";
            *r.sessions.borrow_mut() = vec![Session {
                end: if missing {
                    Err(ToolError::Missing {
                        program: "claude".into(),
                    })
                } else {
                    Ok(end)
                },
                ..Session::nothing()
            }]
            .into();
            *r.views.borrow_mut() = vec![
                Ok(pr(PrState::Open, H, None)),
                Ok(pr(PrState::Merged, H, Some(M))),
            ]
            .into();
            r.end_error = mode == "end-error";
            let result = r.run();
            assert_eq!(r.requests.borrow().len(), 1, "{result:?}");
            assert!(r.args.borrow().is_empty());
            if r.end_error {
                let e = result.unwrap_err();
                assert_eq!(e.next(), stop_next(H, B));
                assert!(r.lines().contains(&"shipmaster: journal: the end row of fix attempt 1 of item 002 was not written: disk full".into()));
                assert_eq!(r.waits(), 1);
                return;
            }
            assert_eq!(result.unwrap().head(), sha(H));
            assert_eq!(r.waits(), 2);
            let expected = if mode == "exit" || mode == "timeout" || missing {
                AttemptResult::Failed
            } else {
                AttemptResult::Refused
            };
            assert_eq!(r.ends()[0].result(), expected);
            let (what, why): (String, String) = match mode {
                "exit" => (
                    "the fix session did not end cleanly (claude, exit 1)".into(),
                    "shipmaster judges a fix only after a session that exited 0 within its time"
                        .into(),
                ),
                "timeout" => (
                    "the fix session did not end cleanly (claude, timed out after 3 s)".into(),
                    "shipmaster judges a fix only after a session that exited 0 within its time"
                        .into(),
                ),
                "missing" => (
                    "claude is not installed or not on PATH".into(),
                    "shipmaster run starts claude and could not find it".into(),
                ),
                _ => (
                    "the fix session changed nothing (claude, exit 0)".into(),
                    format!("no commit on {B} after {H} and no change in the working tree"),
                ),
            };
            let calls = r.calls();
            let refusal = Refusal::new("shipmaster", &what, &why, NOTHING_NEXT);
            let expected: Vec<&str> = refusal.text().lines().collect();
            let at = calls.iter().position(|s| s == expected[0]).unwrap();
            assert_eq!(&calls[at..at + 3], expected);
            ordered(
                &calls[at..],
                &[expected[0], "row:end", "shipmaster: waiting"],
            );
            if final_message {
                ordered(
                    &calls,
                    &[
                        "shipmaster: fix ended:",
                        "shipmaster: fix final message:",
                        "shipmaster: > Nothing remains.",
                        "shipmaster: > Needs a new item.",
                        expected[0],
                    ],
                );
            }
            if missing {
                assert!(
                    !r.lines()
                        .iter()
                        .any(|s| s.starts_with("shipmaster: fix ended:"))
                );
            }
        },
    );
}
#[test]
fn a_used_message_does_not_close_the_head() {
    let r = ChangeRun::new();
    *r.sessions.borrow_mut() = vec![Session::nothing(), Session::nothing()].into();
    *r.views.borrow_mut() = vec![
        Ok(pr(PrState::Open, H, None)),
        Ok(pr(PrState::Open, H, None)),
        Ok(pr(PrState::Merged, H, Some(M))),
    ]
    .into();
    // The second message addresses the first change's end row, whose timestamp is
    // captured when the store is read, independently of the runner's number of reads.
    let first = r.deliveries.borrow()[0].1[0].clone();
    let second = PendingAnswer::new(first.id(), Some(t(103)), PendingChoice::Change, t(31))
        .with_note(PendingNote::new("Try the other wording.").unwrap());
    // Use an end-row-aware store below rather than fixing a wall-clock call count.
    r.deliveries.borrow_mut().push((2, vec![second]));
    let result = run_with_dynamic_second_answer(&r);
    assert_eq!(r.requests.borrow().len(), 2, "{result:?}");
    assert_eq!(result.unwrap().head(), sha(H));
    assert!(r.lines().contains(&format!(
        "shipmaster: fix started: claude (change round 2) at {H}"
    )));
    for reason in [FixReason::Ci, FixReason::Review] {
        let mut next = ChangeRun::new();
        add_round(
            &mut next.prior,
            FixReason::Change,
            H,
            AttemptResult::Refused,
            None,
            Some(&first),
        );
        next.deliveries.borrow_mut().clear();
        next.statuses = vec![(
            H,
            if reason == FixReason::Ci {
                ci()
            } else {
                review()
            },
        )];
        *next.views.borrow_mut() = vec![Ok(pr(PrState::Merged, F1, Some(M)))].into();
        let result = next.run();
        assert_eq!(next.requests.borrow().len(), 1, "{result:?}");
        next.session(0, reason, 1, H, None);
        result.unwrap();
    }
}

#[test]
fn what_a_round_must_not_leave_ends_the_run() {
    cases(
        [
            "failed-commit",
            "failed-tree",
            "branch",
            "rewritten",
            "partial",
            "protected-tree",
            "protected-commit",
            "item-tree",
            "item-commit",
            "empty-commit",
            "git-error",
            "no-brief",
            "big-pack",
        ],
        |mode| {
            let mut r = ChangeRun::new();
            let mut s = Session::good(F1);
            match mode {
                "failed-commit" => s.end = Ok(SessionEnd::new(Some(1), false)),
                "failed-tree" => {
                    s = Session::nothing();
                    s.end = Ok(SessionEnd::new(Some(1), false));
                    s.dirty = paths(&[FIX_PATH]);
                }
                "branch" => s.branch = Some("person/topic"),
                "rewritten" => s.ancestor = false,
                "partial" => s.dirty = paths(&[FIX_PATH]),
                "protected-tree" | "item-tree" => {
                    s = Session::nothing();
                    s.dirty = paths(&[if mode == "item-tree" {
                        r.f.spec.path().unwrap()
                    } else {
                        TEST
                    }]);
                }
                "protected-commit" | "item-commit" => {
                    s.diff = paths(&[if mode == "item-commit" {
                        r.f.spec.path().unwrap()
                    } else {
                        TEST
                    }])
                }
                "empty-commit" => s.diff.clear(),
                "git-error" => s.git_error = true,
                "no-brief" => r.f.green_brief = queue(vec![None; 16]),
                "big-pack" => {
                    r.packs = true;
                    r.huge_pack = true;
                }
                _ => unreachable!(),
            }
            *r.sessions.borrow_mut() = vec![s].into();
            let result = r.run();
            let before = mode == "no-brief" || mode == "big-pack";
            assert_eq!(
                r.requests.borrow().len(),
                usize::from(!before),
                "{mode}: {result:?}"
            );
            let e = result.unwrap_err();
            assert!(r.args.borrow().is_empty());
            assert_eq!(r.waits(), 1);
            if before {
                assert!(r.rows.borrow().is_empty());
                assert_eq!(
                    e.what(),
                    if mode == "no-brief" {
                        "no GREEN brief for the fix session"
                    } else {
                        "the context pack for fix is too large to pass as an argument"
                    }
                );
                return;
            }
            assert_eq!(r.ends().len(), 1);
            let protected = mode.starts_with("protected") || mode.starts_with("item-");
            if protected {
                let own = mode.starts_with("item-");
                let name = if own { r.f.spec.path().unwrap() } else { TEST };
                let place = if mode.ends_with("tree") {
                    "left in the tree".into()
                } else {
                    format!("committed after {H}")
                };
                let p = protected_refusal(&[name], &place);
                assert_eq!(e.what(), p.what());
                assert_eq!(e.next(), p.next());
                assert_eq!(
                    e.why(),
                    format!(
                        "{}{}",
                        p.why(),
                        if own {
                            "; and a change never edits the item's own file, which says what behavior it may add"
                        } else {
                            ""
                        }
                    )
                );
            } else {
                assert_eq!(e.next(), stop_next(H, B));
                let (what, why): (String, String) = match mode {
                "failed-commit" | "failed-tree" => ("the fix session did not end cleanly (claude, exit 1)".into(), "shipmaster judges a fix only after a session that exited 0 within its time".into()),
                "branch" => (format!("the fix session left {B}: person/topic is checked out"), "shipmaster reads a fix's facts only on the item's branch".into()),
                "rewritten" => (format!("the fix session rewrote {B}"), format!("{H}, the PR head CI and review judged, is no longer an ancestor of HEAD {F1}; shipmaster judges only commits on top of it")),
                "partial" => ("the fix session left a partial fix (claude, exit 0)".into(), format!("it committed after {H} and left 1 changed path(s) uncommitted, and shipmaster cannot tell which belong with its commits")),
                "empty-commit" => (format!("the fix session's commits change nothing against {H}"), "its commits undo each other, so CI and review would judge the same tree again".into()),
                _ => ("git symbolic-ref failed".into(), "cannot read checkout".into()),
            };
                assert_eq!(e.what(), what);
                assert_eq!(e.why(), why);
            }
        },
    );
    // The item's own file is protected only for a behavior change round.
    for mechanical in [true, false] {
        let mut r = ChangeRun::lane(mechanical);
        let mut s = Session::good(F1);
        s.diff = paths(&[r.f.spec.path().unwrap()]);
        *r.sessions.borrow_mut() = vec![s].into();
        if !mechanical {
            r.deliveries.borrow_mut().clear();
            r.statuses = vec![(H, ci())];
            *r.views.borrow_mut() = vec![Ok(pr(PrState::Merged, F1, Some(M)))].into();
        }
        let result = r.run();
        assert_eq!(r.requests.borrow().len(), 1, "{result:?}");
        result.unwrap();
    }
}
#[test]
fn a_checkout_that_is_not_ready_holds_the_message() {
    cases(
        [
            "dirty",
            "branch",
            "head",
            "both",
            "unread",
            "limit",
            "changes-cause",
            "folder-controls",
        ],
        |mode| {
            let mut r = ChangeRun::new();
            let mut bad = Checkout::ready(B, H);
            match mode {
                "dirty" | "limit" | "changes-cause" => bad.dirty = paths(&[FIX_PATH]),
                "folder-controls" => {
                    r.f.root = Ok(PathBuf::from("/work/folder 'with\tspace\n\x07"));
                    bad.dirty = paths(&[FIX_PATH]);
                }
                "branch" => bad.branch = "other".into(),
                "head" => bad.head = N.into(),
                "both" => {
                    bad.branch = "other".into();
                    bad.dirty = paths(&[FIX_PATH]);
                }
                _ => bad.error = Some(fail("git", "a\tbad\n\x07read")),
            }
            let text = match mode {
                "dirty" | "limit" | "changes-cause" => "/work/project has changes".into(),
                "folder-controls" => "/work/folder 'with\tspace has changes".into(),
                "branch" | "head" | "both" => format!("/work/project is not on {B} at {H}"),
                _ => "/work/project cannot be read: a\tbadread".into(),
            };
            let second = if mode == "changes-cause" {
                Checkout::ready("another", H)
            } else {
                bad.clone()
            };
            *r.checkout_at_read.borrow_mut() =
                vec![(1, bad), (2, second), (3, Checkout::ready(B, H))].into();
            if mode == "limit" {
                r.merge_wait = Some(0);
            }
            *r.views.borrow_mut() = vec![Ok(pr(PrState::Open, H, None)); 4]
                .into_iter()
                .chain([Ok(pr(PrState::Merged, F1, Some(M)))])
                .collect();
            let result = r.run();
            let lines: Vec<_> = r
                .lines()
                .into_iter()
                .filter(|s| s.starts_with("shipmaster: the change asked for waits:"))
                .collect();
            assert_eq!(
                lines,
                [format!("shipmaster: the change asked for waits: {text}")]
            );
            if mode == "limit" {
                assert_eq!(result.unwrap_err(), limit_refusal(0));
                assert!(r.rows.borrow().is_empty());
            } else {
                assert_eq!(r.requests.borrow().len(), 1, "{result:?}");
                result.unwrap();
                ordered(
                    &r.calls(),
                    &[
                        "shipmaster: the change asked for waits:",
                        "pr:number",
                        "pr:number",
                        "session",
                    ],
                );
            }
        },
    );
}
fn moved_refusal(r: &ChangeRun, state: PrState, remote: &str, commit: &str) -> Refusal {
    let state = match state {
        PrState::Open => "open",
        PrState::Merged => "merged",
        _ => "closed",
    };
    let branch = r.f.branch();
    let id = r.f.spec.id();
    let keep = format!("git branch kept/{id}-{} {commit}", &commit[..12]);
    // Core-only tests choose literal queue/project placeholders: this API takes no queue-file path.
    let close = format!("shipmaster close <queue file> <project> {id} --pr=13");
    if remote == H {
        let next = if state == "merged" {
            format!(
                "if you want the change in a new item, keep it with {keep}; then remove the item's worktree and end the item with {close}; never run shipcraft pr on {branch} now: it would open a second PR"
            )
        } else {
            format!(
                "reopen PR #13 and run shipmaster run again, which pushes the change; or keep it with {keep}"
            )
        };
        Refusal::new(
            "shipmaster",
            &format!("PR #13 is {state} at {H} and does not hold the change"),
            &format!(
                "the change is commit {commit} on {branch}; this run read the PR before any push, and pushed nothing"
            ),
            &next,
        )
    } else {
        Refusal::new(
            "shipmaster",
            &format!("PR #13 is {state} at {remote}, not at the change"),
            &format!(
                "the change is commit {commit} on {branch}; this run pushed nothing, and cannot tell whether {remote} holds the change"
            ),
            &format!(
                "look at what is on PR #13; if the change is not there, keep it with {keep} and put the two together by hand; once PR #13 is merged, remove the item's worktree and end the item with {close}; do not run shipcraft pr on {branch} now: it can overwrite {remote} or open a second PR"
            ),
        )
    }
}
#[test]
fn a_pr_that_moved_gets_no_change() {
    cases(
        [
            (PrState::Merged, H, true),
            (PrState::Merged, H, false),
            (PrState::Closed, H, false),
            (PrState::Open, N, false),
            (PrState::Merged, N, true),
            (PrState::Closed, N, false),
            (PrState::Open, F1, false),
            (PrState::Merged, F1, true),
            (PrState::Merged, F1, false),
            (PrState::Closed, F1, false),
        ],
        |(state, head, merge)| {
            let r = ChangeRun::new();
            *r.views.borrow_mut() = vec![
                Ok(pr(PrState::Open, H, None)),
                Ok(pr(
                    state,
                    head,
                    (state == PrState::Merged && merge).then_some(M),
                )),
                Ok(pr(PrState::Merged, F1, Some(M))),
            ]
            .into();
            let result = r.run();
            assert_eq!(r.requests.borrow().len(), 1, "{result:?}");
            assert_eq!(r.ends()[0].fix_commit(), Some(sha(F1)));
            assert_eq!(r.ends()[0].result(), AttemptResult::Ok);
            if head != F1 {
                assert_eq!(result.unwrap_err(), moved_refusal(&r, state, head, F1));
                assert!(r.args.borrow().is_empty());
            } else if state == PrState::Closed {
                let e = result.unwrap_err();
                assert_eq!(e.what(), format!("PR #13 for {B} is closed, not open"));
                assert_eq!(
                    e.why(),
                    "shipmaster waits for the merge only on an open PR whose CI and review it read"
                );
                assert!(r.args.borrow().is_empty());
            } else {
                assert_eq!(result.unwrap().head(), sha(F1));
                assert_eq!(r.args.borrow().len(), usize::from(state == PrState::Open));
            }
        },
    );
    for following_fix in [false, true] {
        let mut r = ChangeRun::new();
        r.pr_number = 14;
        if following_fix {
            // First push stays on #13; the following CI fix opens #14.
            r.pr_number = 13;
            r.statuses = vec![(F1, ci())];
            *r.sessions.borrow_mut() = vec![Session::good(F1), Session::good(F2)].into();
        }
        let result = run_with_second_pr(&r, following_fix);
        assert_eq!(
            r.requests.borrow().len(),
            if following_fix { 2 } else { 1 },
            "{result:?}"
        );
        let c = if following_fix { F2 } else { F1 };
        assert_eq!(
            result.unwrap_err(),
            Refusal::new(
                "shipmaster",
                "shipcraft pr opened PR #14 for the change, not PR #13",
                &format!(
                    "PR #13 was no longer open when shipcraft pr ran; the change is commit {c} on {B}"
                ),
                &format!(
                    "check PR #14 on {U}: merge it yourself if you want the change, or close it; then remove the item's worktree and end the item with shipmaster close <queue file> <project> 002 --pr=<the PR that was merged>"
                )
            )
        );
    }
}
#[test]
fn a_change_not_pushed_goes_on_in_the_next_run() {
    let mut saved = vec![];
    for own in [false, true] {
        let r = ChangeRun::new();
        *r.views.borrow_mut() = vec![
            Ok(pr(PrState::Open, H, None)),
            Err(if own {
                refused()
            } else {
                fail("gh pr view", "offline")
            }),
        ]
        .into();
        let result = r.run();
        assert_eq!(r.requests.borrow().len(), 1, "{result:?}");
        let e = result.unwrap_err();
        if own {
            assert_eq!(e.text(), C);
        } else {
            assert_eq!(
                e,
                Refusal::new(
                    "shipmaster",
                    "gh pr view failed",
                    "offline",
                    &format!(
                        "run shipmaster run again: it reads PR #13 again, and pushes the change {F1} only when that PR can still take it; do not run shipcraft pr on {B} before that: it can open a second PR"
                    )
                )
            );
        }
        assert!(r.args.borrow().is_empty());
        saved = r.all_rows();
    }
    cases(
        [
            (PrState::Open, H),
            (PrState::Merged, H),
            (PrState::Closed, H),
            (PrState::Open, N),
            (PrState::Merged, N),
            (PrState::Open, F1),
            (PrState::Merged, F1),
            (PrState::Closed, F1),
        ],
        |(state, head)| {
            let mut r = ChangeRun::new();
            r.prior = saved.clone();
            r.checkout.borrow_mut().head = F1.into();
            r.initial = pr(state, head, (state == PrState::Merged).then_some(M));
            r.deliveries.borrow_mut().clear();
            *r.views.borrow_mut() = vec![Ok(pr(PrState::Merged, F1, Some(M)))].into();
            let result = r.run();
            assert!(r.requests.borrow().is_empty(), "{result:?}");
            assert!(r.rows.borrow().is_empty());
            match (state, head) {
                (PrState::Open, H) => {
                    assert_eq!(result.unwrap().head(), sha(F1));
                    assert!(
                        r.args.borrow()[0]
                            .1
                            .ends_with(&format!("\n\n{CHANGE_BODY}\n"))
                    );
                }
                (PrState::Open | PrState::Merged, F1) => {
                    assert_eq!(result.unwrap().head(), sha(F1));
                    assert!(r.args.borrow().is_empty());
                }
                (PrState::Closed, F1) => assert_eq!(
                    result.unwrap_err().what(),
                    format!("PR #13 for {B} is closed, not open")
                ),
                _ => {
                    assert_eq!(result.unwrap_err(), moved_refusal(&r, state, head, F1));
                    assert!(r.args.borrow().is_empty());
                }
            }
        },
    );
    for state in [PrState::Merged, PrState::Open] {
        let mut r = ChangeRun::new();
        r.prior = saved.clone();
        r.checkout.borrow_mut().head = F1.into();
        r.initial = pr(state, if state == PrState::Open { H } else { F1 }, None);
        r.pr_number = 14;
        r.deliveries.borrow_mut().clear();
        *r.views.borrow_mut() = vec![Ok(pr(PrState::Merged, F1, Some(M)))].into();
        let result = r.run();
        assert!(r.requests.borrow().is_empty());
        if state == PrState::Merged {
            assert_eq!(result.unwrap().head(), sha(F1));
            assert!(r.args.borrow().is_empty());
        } else {
            assert_eq!(
                result.unwrap_err(),
                Refusal::new(
                    "shipmaster",
                    "shipcraft pr opened PR #14 for the change, not PR #13",
                    &format!(
                        "PR #13 was no longer open when shipcraft pr ran; the change is commit {F1} on {B}"
                    ),
                    &format!(
                        "check PR #14 on {U}: merge it yourself if you want the change, or close it; then remove the item's worktree and end the item with shipmaster close <queue file> <project> 002 --pr=<the PR that was merged>"
                    )
                )
            );
        }
    }
}
#[test]
fn a_message_the_run_already_has_opens_the_round_first() {
    cases(
        [
            (PendingChoice::Change, false),
            (PendingChoice::Retry, false),
            (PendingChoice::Change, true),
            (PendingChoice::Retry, true),
        ],
        |(choice, packs)| {
            for route in ["resume", "push", "rerun"] {
                let mut r = ChangeRun::new();
                r.packs = packs;
                r.initial_absent = route == "push";
                r.lost_job = route == "rerun";
                let a = message(&r.prior, choice);
                r.deliveries.replace(vec![(0, vec![a.clone()])]);
                *r.views.borrow_mut() = vec![
                    Ok(pr(PrState::Open, H, None)),
                    Ok(pr(PrState::Merged, F1, Some(M))),
                ]
                .into();
                let result = r.run();
                assert_eq!(r.requests.borrow().len(), 1, "{result:?}");
                result.unwrap();
                r.session(0, FixReason::Change, 1, H, Some(&a));
                ordered(&r.calls(), &["session", "shipmaster: waiting"]);
                if route == "rerun" {
                    ordered(&r.calls(), &["actions:rerun", "session"]);
                }
                assert_eq!(
                    r.notices
                        .borrow()
                        .iter()
                        .filter(|n| n.kind().name() == "merge-wait")
                        .count(),
                    1
                );
            }
        },
    );
    for choice in [PendingChoice::Retry, PendingChoice::Change] {
        let mut r = ChangeRun::new();
        let a = message(&r.prior, choice);
        r.deliveries.replace(vec![(0, vec![a.clone()])]);
        r.statuses = vec![(H, ci())];
        *r.views.borrow_mut() = vec![Ok(pr(PrState::Merged, F1, Some(M)))].into();
        let result = r.run();
        assert_eq!(r.requests.borrow().len(), 1, "{result:?}");
        result.unwrap();
        r.session(
            0,
            FixReason::Ci,
            1,
            H,
            (choice == PendingChoice::Retry).then_some(&a),
        );
    }
    let mut r = ChangeRun::new();
    r.initial = pr(PrState::Merged, H, None);
    r.deliveries.borrow_mut()[0].0 = 0;
    *r.views.borrow_mut() = vec![Ok(pr(PrState::Merged, H, Some(M)))].into();
    assert_eq!(r.run().unwrap().head(), sha(H));
    assert!(r.requests.borrow().is_empty());
}
#[test]
fn the_counts_after_a_change() {
    cases(
        [
            "none",
            "good-ci",
            "good-review",
            "refused-ci",
            "refused-review",
            "refused-change",
            "good-change",
        ],
        |prior| {
            for failed in [FixReason::Ci, FixReason::Review] {
                let mut r = ChangeRun::new();
                r.caps = Caps { ci: 5, review: 5 };
                let (reason, end, start, commit) = match prior {
                    "good-ci" => (FixReason::Ci, AttemptResult::Ok, R, Some(H)),
                    "good-review" => (FixReason::Review, AttemptResult::Ok, R, Some(H)),
                    "refused-ci" => (FixReason::Ci, AttemptResult::Refused, H, None),
                    "refused-review" => (FixReason::Review, AttemptResult::Refused, H, None),
                    "refused-change" => (FixReason::Change, AttemptResult::Refused, H, None),
                    _ => (FixReason::Change, AttemptResult::Ok, R, Some(H)),
                };
                if prior != "none" {
                    add_round(&mut r.prior, reason, start, end, commit, None);
                }
                let a = message(&r.prior, PendingChoice::Change);
                r.deliveries.replace(vec![(1, vec![a.clone()])]);
                *r.sessions.borrow_mut() = vec![Session::good(F1), Session::good(F2)].into();
                *r.views.borrow_mut() = vec![
                    Ok(pr(PrState::Open, H, None)),
                    Ok(pr(PrState::Open, H, None)),
                    Ok(pr(PrState::Merged, F2, Some(M))),
                ]
                .into();
                r.statuses = vec![(
                    F1,
                    if failed == FixReason::Ci {
                        ci()
                    } else {
                        review()
                    },
                )];
                let result = r.run();
                assert_eq!(
                    r.requests.borrow().len(),
                    2,
                    "{prior} {failed:?}: {result:?}"
                );
                result.unwrap();
                let k = if prior == "refused-change" || prior == "good-change" {
                    2
                } else {
                    1
                };
                r.session(0, FixReason::Change, k, H, Some(&a));
                let count = if failed == FixReason::Review
                    && ["good-review", "refused-review"].contains(&prior)
                {
                    2
                } else {
                    1
                };
                r.session(1, failed, count, F1, None);
                assert!(
                    r.args
                        .borrow()
                        .iter()
                        .all(|(_, body)| body.ends_with(&format!("\n\n{CHANGE_BODY}\n")))
                );
                // Replay exactly through the successful change, excluding the next failure.
                let mut later = ChangeRun::new();
                later.caps = r.caps;
                later.prior = r
                    .prior
                    .iter()
                    .chain(r.rows.borrow()[..2].iter())
                    .cloned()
                    .collect();
                later.checkout.borrow_mut().head = F1.into();
                later.initial = pr(PrState::Open, F1, None);
                later.deliveries.borrow_mut().clear();
                later.statuses = r.statuses.clone();
                *later.sessions.borrow_mut() = vec![Session::good(F2)].into();
                *later.views.borrow_mut() = vec![Ok(pr(PrState::Merged, F2, Some(M)))].into();
                let result = later.run();
                assert_eq!(later.requests.borrow().len(), 1, "{result:?}");
                result.unwrap();
                later.session(0, failed, count, F1, None);
            }
        },
    );
    // A successful change resets consecutive CI failures, including under a low cap.
    let mut r = ChangeRun::new();
    add_round(
        &mut r.prior,
        FixReason::Ci,
        R,
        AttemptResult::Ok,
        Some(H),
        None,
    );
    let a = message(&r.prior, PendingChoice::Change);
    r.deliveries.replace(vec![(1, vec![a])]);
    *r.sessions.borrow_mut() = vec![Session::good(F1), Session::good(F2)].into();
    *r.views.borrow_mut() = vec![
        Ok(pr(PrState::Open, H, None)),
        Ok(pr(PrState::Open, H, None)),
        Ok(pr(PrState::Merged, F2, Some(M))),
    ]
    .into();
    r.statuses = vec![(F1, ci())];
    let result = r.run();
    assert_eq!(r.requests.borrow().len(), 2, "{result:?}");
    result.unwrap();
    r.session(1, FixReason::Ci, 1, F1, None);
    // A good change hides an earlier refused CI row at H, even at the lowest cap.
    let mut resumed = ChangeRun::new();
    add_round(
        &mut resumed.prior,
        FixReason::Ci,
        H,
        AttemptResult::Refused,
        None,
        None,
    );
    add_round(
        &mut resumed.prior,
        FixReason::Change,
        H,
        AttemptResult::Ok,
        Some(F1),
        None,
    );
    resumed.caps = Caps { ci: 1, review: 2 };
    resumed.checkout.borrow_mut().head = F1.into();
    resumed.initial = pr(PrState::Open, F1, None);
    resumed.deliveries.borrow_mut().clear();
    *resumed.views.borrow_mut() = vec![Ok(pr(PrState::Merged, F1, Some(M)))].into();
    let result = resumed.run();
    assert!(resumed.requests.borrow().is_empty(), "{result:?}");
    assert_eq!(result.unwrap().head(), sha(F1));
    // A CI row *after* a change at its head counts, in the live run and replay.
    for earlier in [false, true] {
        let mut r = ChangeRun::new();
        r.caps = Caps { ci: 5, review: 5 };
        if earlier {
            add_round(
                &mut r.prior,
                FixReason::Ci,
                R,
                AttemptResult::Ok,
                Some(H),
                None,
            );
        }
        add_round(
            &mut r.prior,
            FixReason::Change,
            H,
            AttemptResult::Refused,
            None,
            None,
        );
        r.deliveries.borrow_mut().clear();
        r.statuses = vec![(H, ci()), (F1, ci())];
        *r.sessions.borrow_mut() = vec![Session::good(F1), Session::good(F2)].into();
        *r.views.borrow_mut() = vec![Ok(pr(PrState::Merged, F2, Some(M)))].into();
        let result = r.run();
        assert_eq!(r.requests.borrow().len(), 2, "{result:?}");
        result.unwrap();
        r.session(0, FixReason::Ci, if earlier { 2 } else { 1 }, H, None);
        r.session(1, FixReason::Ci, if earlier { 3 } else { 2 }, F1, None);
        let mut later = ChangeRun::new();
        later.caps = r.caps;
        later.prior = r
            .prior
            .iter()
            .chain(r.rows.borrow()[..2].iter())
            .cloned()
            .collect();
        later.checkout.borrow_mut().head = F1.into();
        later.initial = pr(PrState::Open, F1, None);
        later.deliveries.borrow_mut().clear();
        later.statuses = vec![(F1, ci())];
        *later.sessions.borrow_mut() = vec![Session::good(F2)].into();
        *later.views.borrow_mut() = vec![Ok(pr(PrState::Merged, F2, Some(M)))].into();
        let result = later.run();
        assert_eq!(later.requests.borrow().len(), 1, "{result:?}");
        result.unwrap();
        later.session(0, FixReason::Ci, if earlier { 3 } else { 2 }, F1, None);
    }
}
#[test]
fn a_killed_round_gets_its_message_again() {
    cases(
        [(false, false), (false, true), (true, false), (true, true)],
        |(mechanical, ended)| {
            let mut r = ChangeRun::lane(mechanical);
            let a = r.deliveries.borrow()[0].1[0].clone();
            add_round(
                &mut r.prior,
                FixReason::Change,
                H,
                AttemptResult::Interrupted,
                None,
                Some(&a),
            );
            if !ended {
                r.prior.pop();
            }
            r.deliveries.replace(vec![(0, vec![a.clone()])]);
            *r.views.borrow_mut() = vec![
                Ok(pr(PrState::Open, H, None)),
                Ok(pr(PrState::Merged, F1, Some(M))),
            ]
            .into();
            let result = r.run();
            assert_eq!(r.requests.borrow().len(), 1, "{result:?}");
            result.unwrap();
            r.session(0, FixReason::Change, 2, H, Some(&a));
            assert_eq!(r.starts()[0].key().attempt(), 2);
            ordered(&r.calls(), &["session", "shipmaster: waiting"]);
        },
    );
    for mechanical in [false, true] {
        let mut r = ChangeRun::lane(mechanical);
        let a = r.deliveries.borrow()[0].1[0].clone();
        add_round(
            &mut r.prior,
            FixReason::Change,
            H,
            AttemptResult::Interrupted,
            None,
            Some(&a),
        );
        r.checkout.borrow_mut().head = F1.into();
        r.f.head_paths = paths(&[FIX_PATH]);
        r.deliveries.replace(vec![(0, vec![a])]);
        let e = r.run().unwrap_err();
        assert!(r.requests.borrow().is_empty());
        if mechanical {
            assert_eq!(
                e.what(),
                format!("PR #13 head {H} is not HEAD {F1} of {BRANCH}")
            );
            assert_eq!(
                e.why(),
                "shipmaster reads CI and review only for the commit whose lock closed"
            );
        } else {
            assert_eq!(e, contract::refusal("after_close", "002", B, LOCK, 0, ""));
        }
    }
    let mut r = ChangeRun::new();
    let a = r.deliveries.borrow()[0].1[0].clone();
    add_round(
        &mut r.prior,
        FixReason::Change,
        H,
        AttemptResult::Interrupted,
        None,
        Some(&a),
    );
    r.deliveries.replace(vec![(0, vec![a])]);
    r.initial = pr(PrState::Merged, H, Some(M));
    assert_eq!(r.run().unwrap().head(), sha(H));
    assert!(r.requests.borrow().is_empty());
}

#[test]
fn the_prompt_and_the_pack_of_a_change() {
    const RULES: [&str; 6] = [
        "A fix changes product code, dependencies or config only. Never change, add or delete a file matched by the test globs of .shipcraft.toml, a file its test_command or check names, .shipcraft.toml itself or anything under .shipcraft/: shipmaster checks your commits and stops if one does.",
        OLD_RULE,
        "If the fix needs a new or changed test, or a test looks wrong, change nothing, commit nothing, and say why: a person then starts a new RED, as AGENTS.md says.",
        "Stay on the checked-out branch: never switch, amend, rebase or reset it.",
        "Commit the fix on the checked-out branch once the tests it affects pass. If you cannot commit (for example in a sandbox that denies writes under .git), leave the change in the working tree and exit; shipmaster commits it.",
        "Never push, never run shipcraft red, shipcraft pr or shipcraft merge, and open no PR: shipmaster runs shipcraft pr after you.",
    ];
    cases(
        [(false, 1), (true, 1), (false, 255), (true, 255)],
        |(mechanical, round)| {
            let r = ChangeRun::lane(mechanical);
            let item = &r.f.spec;
            let path = item.path().unwrap();
            let evidence = FixEvidence::change(sha(H), 13);
            assert_eq!(evidence.reason(), FixReason::Change);
            assert_eq!(evidence.head(), sha(H));
            let line = format!(
                "Make the change a person asks for on the checked-out branch, at {H}: change round {round}."
            );
            let ev = format!(
                "PR #13 passed CI and the review at {H} and waits for the merge. A note from the person who runs this item is at the end of this prompt; make the change it asks for. If it asks for nothing that is still to do, change nothing, commit nothing, and say so."
            );
            let brief = if mechanical {
                "No brief: the item is on AGENTS.md's mechanical lane, with no RED and no lock."
                    .into()
            } else {
                format!(
                    "----- .shipcraft/briefs/green.md -----\n# brief\n----- end of .shipcraft/briefs/green.md -----\nThis is a fix after the lock closed: start from {H} on the checked-out branch, not from the RED commit; the tests the lock listed are protected as the lines below say."
                )
            };
            let interface = if mechanical {
                "No frozen interface: the mechanical lane changes no behavior."
            } else {
                "----- frozen interface (from the item file: the tests call it, and no phase changes it) -----\nfn run();\n----- end of frozen interface -----"
            };
            let mut rules = RULES;
            if !mechanical {
                rules[1] = CHANGE_RULE;
            }
            let tail = format!(
                "{ev}\n\n{}\n\nEnvironment variables (names only): none\nDo this fix only, and start no other session.",
                rules.join("\n")
            );
            let want = format!(
                "You are the FIX session, with the GREEN role. {line}\n\n{brief}\n\nItem {}: {}\nItem file: {path}\n\n{interface}\n\n{tail}",
                item.id(),
                item.title()
            );
            let mut prompt = FixPrompt::new(item, path, &evidence, round, 0);
            let mut pack = Pack::new(PackKind::Fix, item, path).with_fix(&evidence, round, 0);
            if !mechanical {
                prompt = prompt.with_brief("# brief\n\n");
                pack = pack.with_brief("# brief\n\n");
            }
            assert_eq!(prompt.to_string(), want);
            let stable_brief = if mechanical {
                "No brief: the item is on AGENTS.md's mechanical lane, with no RED and no lock."
            } else {
                "----- .shipcraft/briefs/green.md -----\n# brief\n----- end of .shipcraft/briefs/green.md -----"
            };
            let role = if mechanical {
                "You are the FIX session, with the GREEN role. Follow the project's rules and its blueprint below, for the item after them."
            } else {
                "You are the FIX session, with the GREEN role. Follow the project's rules, its blueprint and the phase brief below, for the item after them."
            };
            let after = if mechanical {
                "".into()
            } else {
                format!(
                    "This is a fix after the lock closed: start from {H} on the checked-out branch, not from the RED commit; the tests the lock listed are protected as the lines below say.\n"
                )
            };
            let want = format!(
                "{role}\n\nNo AGENTS.md in the checkout.\n\nNo architecture/blueprint.toml in the checkout.\n\n{stable_brief}\n\nItem {}: {}\nItem file: {path}\n\n{interface}\n\n===== end of the stable part of this pack; this attempt's part follows =====\n{line}\n{after}\n{tail}",
                item.id(),
                item.title()
            );
            assert_eq!(pack.text(), want);
            assert_eq!(pack.version(), PackVersion::of(want.as_bytes()));
            // A delivered note changes neither prompt nor pack/version; it is request input.
            let a = message(&r.prior, PendingChoice::Change);
            assert!(!pack.text().contains(a.note().unwrap().text()));
            assert!(!prompt.to_string().contains(a.note().unwrap().text()));
            let request = SessionRequest::new(
                &claude(),
                Phase::Fix,
                std::path::Path::new("/work/project"),
                &pack.text(),
                Duration::from_secs(3),
            )
            .with_input(&a.note().unwrap().block());
            assert_eq!(request.input(), Some(a.note().unwrap().block().as_str()));
        },
    );
    // There is no cap; the displayed round saturates at 255 while attempt keys grow.
    let mut r = ChangeRun::new();
    for _ in 0..256 {
        add_round(
            &mut r.prior,
            FixReason::Change,
            H,
            AttemptResult::Refused,
            None,
            None,
        );
    }
    let a = message(&r.prior, PendingChoice::Change);
    r.deliveries.replace(vec![(0, vec![a.clone()])]);
    *r.views.borrow_mut() = vec![
        Ok(pr(PrState::Open, H, None)),
        Ok(pr(PrState::Merged, F1, Some(M))),
    ]
    .into();
    let result = r.run();
    assert_eq!(r.requests.borrow().len(), 1, "{result:?}");
    result.unwrap();
    r.session(0, FixReason::Change, 255, H, Some(&a));
    assert_eq!(r.starts()[0].key().attempt(), 257);
}
