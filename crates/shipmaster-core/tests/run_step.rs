//! Item 098: typed steps, without parsing progress text.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_core::{FixReason, RunEvent, RunEvent::*, RunState, RunStep, RunStep::*, Sha};
const S: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const U: &str = "https://github.com/o/r/pull/13";
fn sha() -> Sha {
    Sha::parse(S).unwrap()
}
fn fold(events: impl IntoIterator<Item = RunEvent>) -> RunState {
    let mut state = RunState::default();
    for event in events {
        state.apply(&event);
    }
    state
}
fn red() -> RunEvent {
    RedStarted {
        role: "claude".into(),
    }
}
fn green() -> RunEvent {
    GreenStarted {
        role: "claude".into(),
    }
}
fn pr() -> RunEvent {
    PrStarted { title: "t".into() }
}
fn fix() -> RunEvent {
    FixStarted {
        role: "claude".into(),
        reason: FixReason::Ci,
        round: 1,
        cap: 2,
        head: sha(),
    }
}
fn resume(phase: &str) -> RunEvent {
    Resuming {
        id: "901".into(),
        phase: phase.into(),
        branch: "item/901-w".into(),
    }
}
#[test]
fn each_step_has_its_name() {
    for (step, name) in [
        (Red, "red"),
        (Draft, "draft"),
        (Green, "green"),
        (Fix, "fix"),
        (Pr, "pr"),
        (RunStep::MergeWait, "merge_wait"),
    ] {
        assert_eq!(step.name(), name);
        assert_eq!(RunStep::parse(name), Some(step));
    }
    for name in ["ci", "merge", "repair", "Red", "red ", ""] {
        assert_eq!(RunStep::parse(name), None);
    }
}
#[test]
fn the_step_events_print_todays_lines() {
    for (event, expected) in [
        (red(), concat!(me!(), ": red started: claude")),
        (
            RepairRedStarted {
                role: "claude".into(),
            },
            concat!(me!(), ": repair red started: claude"),
        ),
        (
            DraftWait,
            concat!(me!(), ": draft: waiting for the draft session"),
        ),
        (
            RunEvent::MergeWait {
                number: 13,
                url: U.into(),
            },
            concat!(
                me!(),
                ": waiting for your merge of PR #13 (shipcraft merge 13, or the button on https://github.com/o/r/pull/13); ",
                me!(),
                " never merges"
            ),
        ),
    ] {
        assert_eq!(event.to_string(), expected);
    }
}
#[test]
fn a_run_has_no_step_before_its_first() {
    assert_eq!(RunState::default().step(), None);
    assert_eq!(
        fold([
            BranchCreated {
                branch: "item/901-w".into(),
                base: "main".into()
            },
            Line(concat!(me!(), ": red started: claude").into()),
            Line(concat!(me!(), ": waiting for your merge of PR #13").into())
        ])
        .step(),
        None
    );
}
#[test]
fn a_red_start_is_the_red_step() {
    assert_eq!(fold([red()]).step(), Some(Red));
    assert_eq!(
        fold([
            green(),
            RepairRedStarted {
                role: "claude".into()
            }
        ])
        .step(),
        Some(Red)
    );
}
#[test]
fn a_green_start_is_the_green_step() {
    assert_eq!(fold([red(), green()]).step(), Some(Green));
}
#[test]
fn a_fix_start_is_the_fix_step() {
    assert_eq!(fold([green(), pr(), fix()]).step(), Some(Fix));
    assert_eq!(
        fold([fix(), FixCommitted { head: sha() }]).step(),
        Some(Fix)
    );
}
#[test]
fn a_pr_start_is_the_pr_step() {
    assert_eq!(fold([green(), pr()]).step(), Some(Pr));
    assert_eq!(
        fold([fix(), FixCommitted { head: sha() }, pr()]).step(),
        Some(Pr)
    );
}
#[test]
fn a_draft_wait_is_the_draft_step() {
    assert_eq!(fold([red(), DraftWait]).step(), Some(Draft));
    assert_eq!(fold([red(), DraftWait, green()]).step(), Some(Green));
}
#[test]
fn a_merge_wait_is_the_merge_wait_step() {
    assert_eq!(
        fold([
            pr(),
            PrRead {
                number: 13,
                url: U.into(),
                head: sha()
            },
            RunEvent::MergeWait {
                number: 13,
                url: U.into()
            }
        ])
        .step(),
        Some(RunStep::MergeWait)
    );
}
#[test]
fn a_resume_names_its_step_and_other_events_keep_it() {
    for (phase, step) in [("red", Red), ("green", Green), ("pr", Pr)] {
        assert_eq!(fold([resume(phase)]).step(), Some(step));
    }
    assert_eq!(fold([green(), resume("x")]).step(), Some(Green));
    for event in [
        PrRead {
            number: 13,
            url: U.into(),
            head: sha(),
        },
        SetAside {
            stash: None,
            report: "r".into(),
        },
        Restored { stash: sha() },
        RedRepaired {
            lock: "l".into(),
            head: S.into(),
        },
        WorktreeLeft {
            worktree: "w".into(),
            removed: true,
            line: "l".into(),
        },
        Line("x".into()),
    ] {
        assert_eq!(fold([green(), event]).step(), Some(Green));
    }
}
