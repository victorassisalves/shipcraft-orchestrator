//! Item 151: a committed change is unsafe to merge until the PR was read with it.
#![allow(dead_code, unused_imports)]
include!("fixtures/pending_repaired_support.rs");
const H: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const C: &str = "cccccccccccccccccccccccccccccccccccccccc";
const D: &str = "dddddddddddddddddddddddddddddddddddddddd";
const U: &str = "https://example.invalid/pull/13";
const B: &str = "item/901-w";
const Q: &str = "/q/queue with space.toml";
fn sha(s: &str) -> Sha {
    Sha::parse(s).unwrap()
}
fn cases<T: std::fmt::Debug>(rows: impl IntoIterator<Item = T>, check: impl Fn(T)) {
    let mut failed = vec![];
    for row in rows {
        let name = format!("{row:?}");
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| check(row))).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
fn refusal(signal: &str, branch: &str, url: &str, change: &str) -> String {
    format!(
        "shipmaster refused: shipmaster run was interrupted\nWhy: shipmaster got {signal} after the change {change} was committed and before shipmaster read it on PR #13, so that PR may not hold the change\nNext: do not merge PR #13 yet: its checks can pass without the change ({url}); run shipmaster run again: it reads PR #13 again, and pushes the change {change} only when that PR can still take it; do not run shipcraft pr on {branch} before that: it can open a second PR"
    )
}
#[test]
fn the_interrupt_refusal_of_a_change_not_read_on_its_pr() {
    cases(["SIGINT", "SIGTERM", "SIGHUP"], |signal| {
        // Spaces and quotes are passed through, not shell-quoted.
        let branch = "item/901-a 'change'";
        let url = "https://example.invalid/pull/13?a='b'";
        assert_eq!(
            interrupted_change_refusal(signal, branch, (13, url), &sha(C)).text(),
            refusal(signal, branch, url, C)
        );
    });
}
fn start(reason: FixReason, head: &str) -> RunEvent {
    RunEvent::FixStarted {
        role: "claude".into(),
        reason,
        round: 1,
        cap: 2,
        head: sha(head),
    }
}
fn commit(head: &str) -> RunEvent {
    RunEvent::FixCommitted { head: sha(head) }
}
fn read(head: &str) -> RunEvent {
    RunEvent::PrRead {
        number: 13,
        url: U.into(),
        head: sha(head),
    }
}
fn wait_event() -> RunEvent {
    RunEvent::MergeWait {
        number: 13,
        url: U.into(),
    }
}
fn push() -> RunEvent {
    RunEvent::PrStarted {
        title: "change".into(),
    }
}
#[test]
fn the_run_state_holds_a_change_until_it_is_read() {
    let change = start(FixReason::Change, H);
    cases(
        vec![
            ("empty", vec![], None),
            ("running", vec![change.clone()], None),
            ("committed", vec![change.clone(), commit(C)], Some(sha(C))),
            (
                "pushing",
                vec![
                    change.clone(),
                    commit(C),
                    push(),
                    RunEvent::Line("shipcraft: PR #13".into()),
                ],
                Some(sha(C)),
            ),
            ("read", vec![change.clone(), commit(C), read(C)], None),
            (
                "waiting",
                vec![change.clone(), commit(C), wait_event()],
                None,
            ),
            (
                "second",
                vec![
                    change.clone(),
                    commit(C),
                    read(C),
                    start(FixReason::Change, C),
                    commit(D),
                ],
                Some(sha(D)),
            ),
            (
                "ci after read",
                vec![
                    change.clone(),
                    commit(C),
                    read(C),
                    start(FixReason::Ci, C),
                    commit(D),
                ],
                None,
            ),
            (
                "review after read",
                vec![
                    change.clone(),
                    commit(C),
                    read(C),
                    start(FixReason::Review, C),
                    commit(D),
                ],
                None,
            ),
            ("ci alone", vec![start(FixReason::Ci, H), commit(C)], None),
            (
                "nothing then ci",
                vec![change, wait_event(), start(FixReason::Ci, H), commit(C)],
                None,
            ),
        ],
        |(name, events, want)| {
            let mut state = RunState::default();
            for event in events {
                state.apply(&event);
            }
            assert_eq!(state.unread_change(), want, "{name}");
        },
    );
}
fn pr_line(head: &str) -> String {
    format!("shipmaster: pr #13 {U} at {head}\n")
}
fn wait_line() -> String {
    format!("{}\n", wait_event())
}
fn committed(head: &str) -> String {
    format!("shipmaster: fix committed at {head}\n")
}
fn careful(change: &str, number: bool) -> String {
    let (on, merge) = if number {
        ("PR #13", "PR #13")
    } else {
        ("the item's PR", "that PR")
    };
    format!(
        "the PR stage stopped after the change {change}, and no queue log shows that change on {on}; do not merge {merge} yet: its checks can pass without the change; when the refusal below names the change, do what its Next says; else run the command: it reads the PR, pushes the change if it is not there and waits for your merge, or it refuses and says what to do (it can start a paid fix or review)"
    )
}
fn today(number: bool) -> String {
    let prefix = if number {
        "the PR stage stopped; merge PR #13 yourself once its checks pass (shipcraft merge 13; shipmaster never merges)"
    } else {
        "the PR stage stopped and no queue log names its PR; merge the item's PR yourself once its checks pass (shipmaster never merges)"
    };
    format!(
        "{prefix}, then run the command, which sees the merge, ends the item and removes its worktree; run it before the merge and it waits for the merge again, starts a paid fix or review, or refuses again"
    )
}
struct Evidence {
    log: Option<String>,
    old: bool,
    unreadable: bool,
}
impl Evidence {
    fn log(s: String) -> Self {
        Self {
            log: Some(s),
            old: false,
            unreadable: false,
        }
    }
}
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
        Some(t(if self.old { -10_000 } else { 100_000 }))
    }
    fn head_text(&self, _: &Path, _: u64) -> Result<Option<String>, ToolError> {
        Ok(None)
    }
    fn tail_text(&self, _: &Path, _: u64) -> Result<Option<String>, ToolError> {
        if self.unreadable {
            Err(ToolError::Failed {
                what: "read log".into(),
                detail: "permission denied".into(),
            })
        } else {
            Ok(self.log.clone())
        }
    }
}
fn round(rows: &mut Vec<JournalRow>, reason: FixReason, head: &str, change: &str) {
    let n = rows
        .iter()
        .filter(|r| matches!(r, JournalRow::Start(s) if s.key().phase() == Phase::Fix))
        .count() as u32
        + 1;
    rows.push(JournalRow::Start(
        AttemptStart::new(
            AttemptKey::new("901", Phase::Fix, n),
            &Role {
                agent: "claude".into(),
                model: None,
                effort: None,
            },
            t(i64::from(n) * 2),
            "none",
        )
        .with_fix(reason, sha(head)),
    ));
    rows.push(JournalRow::End(
        AttemptEnd::new(
            AttemptKey::new("901", Phase::Fix, n),
            t(i64::from(n) * 2 + 1),
            EndOk,
        )
        .with_fix_commit(sha(change)),
    ));
}
fn rows() -> Vec<JournalRow> {
    vec![e("901", Green, 1, 0, EndOk)]
}
fn pending(rows: Vec<JournalRow>, evidence: &Evidence, busy: bool, layout: &str) -> PendingView {
    let mut f = Fakes::new("p1");
    f.item("901", Areas::whole());
    f.list(
        if layout == "old" { B } else { "main" },
        if layout == "worktree" { &["901"] } else { &[] },
    );
    f.branches(&[B]);
    f.rows(rows);
    let spec = QueueSpec::new(
        Path::new(Q),
        &[now("p1", "901")],
        &[f.project()],
        QueueLimits::new(2, 2, 1),
        &[],
    );
    let locks: &dyn ItemLocks = if busy { &Busy } else { &Locks };
    let ports = StatusPorts::new(&f.git, &f.journal, &Runs, locks, &f.items);
    let status = view(&spec, &[gather_project(&f.project(), &["901"], &ports)]);
    pending_view(&spec, &status, evidence, Path::new("shipmaster"))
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
#[test]
fn an_entry_does_not_call_a_change_ready_before_a_log_shows_it() {
    cases(
        [
            "killed",
            "before-line",
            "after-pr",
            "interrupted",
            "read-failed",
            "push-failed",
            "second-pr",
            "merged",
            "closed-next",
            "moved-next",
            "stopped-next",
            "missing",
            "old",
            "unreadable",
            "second-change",
        ],
        |name| {
            let mut rs = rows();
            round(&mut rs, FixReason::Change, H, C);
            let mut log = pr_line(H);
            if name != "before-line" {
                log += &committed(C);
            }
            match name {
                "after-pr" => {
                    log += "shipmaster: shipcraft pr started: change\nshipcraft: PR #13\n"
                }
                "interrupted" => log += &(refusal("SIGINT", B, U, C) + "\n"),
                "read-failed" => {
                    log += "shipmaster refused: gh pr view failed\nWhy: exit 1: HTTP 502\nNext: run shipmaster run again\n"
                }
                "push-failed" => {
                    log +=
                        "shipmaster refused: shipcraft pr failed\nWhy: offline\nNext: run again\n"
                }
                "second-pr" => {
                    log += &format!(
                        "shipmaster refused: shipcraft pr opened PR #14 for the change, not PR #13\nWhy: change {C}\nNext: check the PR\n"
                    )
                }
                "merged" => {
                    log += "shipmaster refused: PR #13 is merged and does not hold the change\n"
                }
                "closed-next" | "moved-next" | "stopped-next" => {
                    log += "shipmaster queue: starting p1 901\nshipmaster refused: PR is closed or moved\nWhy: stopped\nNext: check it\n"
                }
                "second-change" => {
                    log += &pr_line(C);
                    round(&mut rs, FixReason::Change, C, D);
                    log += &committed(D);
                }
                _ => {}
            }
            let mut ev = Evidence::log(log);
            ev.old = name == "old";
            ev.unreadable = name == "unreadable";
            if name == "missing" {
                ev.log = None;
            }
            let has_number = ![
                "closed-next",
                "moved-next",
                "stopped-next",
                "missing",
                "old",
                "unreadable",
            ]
            .contains(&name);
            let p = pending(rs, &ev, false, "worktree");
            let entry = &p.entries()[0];
            assert_eq!(
                entry.id(),
                if name == "second-change" {
                    "p1/901/ok_end/fix-2"
                } else {
                    "p1/901/ok_end/fix-1"
                }
            );
            assert_eq!(entry.action(), "pr_stage");
            assert_eq!(
                entry.command().unwrap().argv(),
                [
                    "shipmaster",
                    "run",
                    "/w/p1",
                    "901",
                    "--worktree",
                    "--queue=/q/queue with space.toml"
                ]
            );
            assert_eq!(
                entry.answer_choices(),
                [PendingChoice::Retry, PendingChoice::Hold]
            );
            assert_eq!(
                entry
                    .accepts()
                    .iter()
                    .map(|a| (a.choice(), a.note()))
                    .collect::<Vec<_>>(),
                [(PendingChoice::Retry, PendingNoteRule::Optional)]
            );
            assert_eq!(entry.pr(), has_number.then_some((13, U)));
            assert_eq!(
                entry.next(),
                careful(if name == "second-change" { D } else { C }, has_number)
            );
        },
    );
}
#[test]
fn an_entry_has_todays_text_once_the_change_was_read() {
    cases(
        [
            "read",
            "read-wait",
            "wait-only",
            "later-read",
            "ci-after",
            "ci-alone",
            "no-fix",
            "earlier-read",
            "review-after",
        ],
        |name| {
            let mut rs = rows();
            let mut log = pr_line(H);
            if !["ci-alone", "no-fix"].contains(&name) {
                round(&mut rs, FixReason::Change, H, C);
                log += &committed(C);
            }
            match name {
                "wait-only" => log += &wait_line(),
                "no-fix" => {}
                "ci-alone" => round(&mut rs, FixReason::Ci, H, D),
                _ => {
                    if name == "later-read" {
                        log += "shipmaster queue: starting p1 901\n";
                    }
                    log += &pr_line(C);
                }
            }
            if name == "read-wait" {
                log += &wait_line();
            }
            if ["ci-after", "review-after"].contains(&name) {
                round(
                    &mut rs,
                    if name == "ci-after" {
                        FixReason::Ci
                    } else {
                        FixReason::Review
                    },
                    C,
                    D,
                );
            }
            let number = !["earlier-read", "review-after"].contains(&name);
            if !number {
                log += "shipmaster queue: starting p1 901\nshipmaster: resuming item 901 at pr on item/901-w\n";
            }
            let p = pending(rs, &Evidence::log(log), false, "worktree");
            assert_eq!(p.entries()[0].next(), today(number));
        },
    );
}
#[test]
fn a_merge_entry_whose_worktree_cannot_be_used_takes_no_change() {
    cases(["worktree", "missing", "old"], |layout| {
        let p = pending(
            rows(),
            &Evidence::log(pr_line(H) + &wait_line()),
            true,
            layout,
        );
        let entry = &p.entries()[0];
        assert_eq!(entry.action(), "merge");
        if layout == "worktree" {
            assert_eq!(
                entry
                    .accepts()
                    .iter()
                    .map(|a| (a.choice(), a.note()))
                    .collect::<Vec<_>>(),
                [(PendingChoice::Change, PendingNoteRule::Required)]
            );
            return;
        }
        let mut failures = vec![];
        for note in [false, true] {
            let result = if note {
                pending_answer_with_note(
                    &p,
                    entry.id(),
                    PendingChoice::Change,
                    t(100),
                    &PendingNote::new("Please change it.").unwrap(),
                )
            } else {
                pending_answer(&p, entry.id(), PendingChoice::Change, t(100))
            };
            let error = result.unwrap_err();
            if error.code() != "answer_choice_not_taken"
                || error.text()
                    != format!(
                        "shipmaster refused: {} takes no answer change\nWhy: shipmaster pending '{}' --json lists in accepts what an entry takes, and this one does not list change now\nNext: do what its next line in shipmaster pending {Q} says",
                        entry.id(),
                        Q
                    )
            {
                failures.push(format!("note={note}: {error:?}"));
            }
        }
        assert!(
            entry.accepts().is_empty() && failures.is_empty(),
            "accepts={:?}, refusals={failures:?}",
            entry.accepts()
        );
    });
}
