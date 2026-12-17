//! Item 151: interruption follows the kind of round and the last read of its PR.
use shipmaster_app::run::interrupt_refusal;
use shipmaster_core::*;
const H: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const C: &str = "cccccccccccccccccccccccccccccccccccccccc";
const D: &str = "dddddddddddddddddddddddddddddddddddddddd";
const B: &str = "item/901-w";
const U: &str = "https://example.invalid/pull/13";
const S: Option<(Phase, &str)> = Some((Phase::Green, "claude"));
fn sha(s: &str) -> Sha {
    Sha::parse(s).unwrap()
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
fn commit(h: &str) -> RunEvent {
    RunEvent::FixCommitted { head: sha(h) }
}
fn read(h: &str) -> RunEvent {
    RunEvent::PrRead {
        number: 13,
        url: U.into(),
        head: sha(h),
    }
}
fn push() -> RunEvent {
    RunEvent::PrStarted {
        title: "change".into(),
    }
}
#[test]
fn an_interrupt_names_a_change_only_until_it_is_read() {
    let change = start(FixReason::Change, H);
    let made = vec![read(H), change.clone(), commit(C)];
    let mut failed = vec![];
    for (name, events, want) in [
        (
            "committed",
            made.clone(),
            interrupted_change_refusal("SIGINT", B, (13, U), &sha(C)),
        ),
        (
            "push",
            [made.clone(), vec![push()]].concat(),
            interrupted_change_refusal("SIGINT", B, (13, U), &sha(C)),
        ),
        (
            "second committed",
            [
                made.clone(),
                vec![read(C), start(FixReason::Change, C), commit(D)],
            ]
            .concat(),
            interrupted_change_refusal("SIGINT", B, (13, U), &sha(D)),
        ),
        (
            "change running",
            vec![read(H), change.clone()],
            interrupted_fix_refusal("SIGINT", B, (13, U), &sha(H), S),
        ),
        (
            "second running",
            [made.clone(), vec![read(C), start(FixReason::Change, C)]].concat(),
            interrupted_fix_refusal("SIGINT", B, (13, U), &sha(C), S),
        ),
        (
            "ci running",
            [made.clone(), vec![read(C), start(FixReason::Ci, C)]].concat(),
            interrupted_fix_refusal("SIGINT", B, (13, U), &sha(C), S),
        ),
        (
            "read",
            [made.clone(), vec![read(C)]].concat(),
            interrupted_pr_refusal("SIGINT", B, Some((13, U))),
        ),
        (
            "wait",
            [
                made.clone(),
                vec![RunEvent::MergeWait {
                    number: 13,
                    url: U.into(),
                }],
            ]
            .concat(),
            interrupted_pr_refusal("SIGINT", B, Some((13, U))),
        ),
        (
            "ci committed",
            [
                made.clone(),
                vec![read(C), start(FixReason::Ci, C), commit(D)],
            ]
            .concat(),
            interrupted_pr_refusal("SIGINT", B, Some((13, U))),
        ),
        (
            "ci push",
            [
                made.clone(),
                vec![read(C), start(FixReason::Ci, C), commit(D), push()],
            ]
            .concat(),
            interrupted_pr_refusal("SIGINT", B, Some((13, U))),
        ),
        (
            "no PR",
            vec![push(), change, commit(C)],
            interrupted_pr_refusal("SIGINT", B, None),
        ),
        (
            "repair",
            [
                made,
                vec![RunEvent::SetAside {
                    stash: Some(sha(D)),
                    report: "/work/report.md".into(),
                }],
            ]
            .concat(),
            interrupted_repair_refusal("SIGINT", S, B, Some(sha(D)), None, "/work/report.md"),
        ),
    ] {
        let mut state = RunState::default();
        state.apply(&RunEvent::BranchCreated {
            branch: B.into(),
            base: "main".into(),
        });
        for event in events {
            state.apply(&event);
        }
        let actual = interrupt_refusal("SIGINT", S, &state);
        if actual != want {
            failed.push(format!("{name}: got {actual:?}, expected {want:?}"));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}
