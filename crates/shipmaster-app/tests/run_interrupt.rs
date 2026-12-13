//! Item 095: refusal precedence and the kept worktree line from typed run events.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_app::run::{PreparedRun, RunHandle, interrupt_refusal, worktree_kept_line};
use shipmaster_core::{FixReason, Phase, Refusal, RunEvent, RunState, Sha};

const SIG: &str = "SIGTERM";
const S: Option<(Phase, &str)> = Some((Phase::Green, "claude"));
const B: &str = "item/002-x";
const U: &str = "https://github.com/o/r/pull/13";
const H: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const X: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const C: &str = "cccccccccccccccccccccccccccccccccccccccc";
const R: &str = "/work/p/.git/orq/report-002.md";

fn sha(text: &str) -> Sha {
    Sha::parse(text).unwrap()
}
fn fold(events: &[RunEvent]) -> RunState {
    let mut state = RunState::default();
    for event in events {
        state.apply(event);
    }
    state
}
fn pick(events: &[RunEvent]) -> Refusal {
    interrupt_refusal(SIG, S, &fold(events))
}
fn branch() -> RunEvent {
    RunEvent::BranchCreated {
        branch: B.into(),
        base: "main".into(),
    }
}
fn started() -> RunEvent {
    RunEvent::PrStarted {
        title: "feat: item 002".into(),
    }
}
fn read() -> RunEvent {
    RunEvent::PrRead {
        number: 13,
        url: U.into(),
        head: sha(H),
    }
}
fn fix() -> RunEvent {
    RunEvent::FixStarted {
        role: "claude".into(),
        reason: FixReason::Ci,
        round: 1,
        cap: 2,
        head: sha(H),
    }
}
fn aside() -> RunEvent {
    RunEvent::SetAside {
        stash: Some(sha(C)),
        report: R.into(),
    }
}
fn made() -> RunEvent {
    RunEvent::WorktreeCreated {
        worktree: "/work/w".into(),
        branch: B.into(),
        base: Some("main".into()),
    }
}
fn left(removed: bool) -> RunEvent {
    RunEvent::WorktreeLeft {
        worktree: "/work/w".into(),
        removed,
        line: concat!(me!(), ": worktree /work/w removed").into(),
    }
}
fn line(project: &str, item: &str) -> String {
    format!(
        "{me}: worktree /work/w kept for {B}; run the Next line's commands in /work/w, not in {project} (there, git stash and git reset act on your own work), then go on with {me} run {project} {item} --worktree",
        me = me!()
    )
}

#[test]
fn an_empty_run_gets_the_plain_refusal() {
    assert_eq!(
        pick(&[]),
        shipmaster_core::interrupted_refusal(SIG, S, None, "main")
    );
}
#[test]
fn a_created_branch_is_named_in_the_plain_refusal() {
    assert_eq!(
        pick(&[branch()]),
        shipmaster_core::interrupted_refusal(SIG, S, Some(B), "main")
    );
}
#[test]
fn a_started_pr_gets_the_pr_refusal() {
    assert_eq!(
        pick(&[branch(), started()]),
        shipmaster_core::interrupted_pr_refusal(SIG, B, None)
    );
}
#[test]
fn a_read_pr_is_named_in_the_pr_refusal() {
    assert_eq!(
        pick(&[branch(), started(), read()]),
        shipmaster_core::interrupted_pr_refusal(SIG, B, Some((13, U)))
    );
}
#[test]
fn a_fix_round_after_a_read_pr_gets_the_fix_refusal() {
    assert_eq!(
        pick(&[branch(), read(), fix()]),
        shipmaster_core::interrupted_fix_refusal(SIG, B, (13, U), &sha(H), S)
    );
}
#[test]
fn a_fix_round_with_no_read_pr_keeps_the_pr_refusal() {
    assert_eq!(
        pick(&[branch(), started(), fix()]),
        shipmaster_core::interrupted_pr_refusal(SIG, B, None)
    );
}
#[test]
fn a_kept_repair_comes_before_the_fix_refusal() {
    assert_eq!(
        pick(&[
            branch(),
            read(),
            fix(),
            aside(),
            RunEvent::RedRepaired {
                lock: "l.json".into(),
                head: sha(X).as_str().to_owned()
            }
        ]),
        shipmaster_core::interrupted_repair_refusal(SIG, S, B, Some(sha(C)), Some(sha(X)), R)
    );
}
#[test]
fn a_repair_without_a_branch_gets_the_plain_refusal() {
    assert_eq!(
        pick(&[aside()]),
        shipmaster_core::interrupted_refusal(SIG, S, None, "main")
    );
}
#[test]
fn a_pr_without_a_branch_gets_the_plain_refusal() {
    for events in [vec![started()], vec![read()]] {
        assert_eq!(
            pick(&events),
            shipmaster_core::interrupted_refusal(SIG, S, None, "main")
        );
    }
    assert_eq!(
        pick(&[RunEvent::Resuming {
            id: "002".into(),
            phase: "pr".into(),
            branch: B.into()
        }]),
        shipmaster_core::interrupted_pr_refusal(SIG, B, None)
    );
}
#[test]
fn a_kept_worktree_gives_the_kept_line() {
    assert_eq!(
        worktree_kept_line(&fold(&[made()]), Some(("/work/p", "002"))),
        Some(line("/work/p", "002"))
    );
}
#[test]
fn no_kept_line_without_worktree_or_after_removal() {
    assert_eq!(worktree_kept_line(&fold(&[made()]), None), None);
    assert_eq!(
        worktree_kept_line(&fold(&[]), Some(("/work/p", "002"))),
        None
    );
    assert_eq!(
        worktree_kept_line(&fold(&[made(), left(true)]), Some(("/work/p", "002"))),
        None
    );
    assert_eq!(
        worktree_kept_line(&fold(&[made(), left(false)]), Some(("/work/p", "002"))),
        Some(line("/work/p", "002"))
    );
}
#[test]
fn the_kept_line_drops_control_characters_from_argv() {
    assert_eq!(
        worktree_kept_line(&fold(&[made()]), Some(("/work/p\u{1b}[2J", "002\u{7}"))),
        Some(line("/work/p[2J", "002"))
    );
}
#[test]
fn the_prepared_run_and_its_handle_can_move_to_a_thread() {
    fn moves<T: Send + 'static>() {}
    moves::<PreparedRun>();
    moves::<RunHandle>();
}
