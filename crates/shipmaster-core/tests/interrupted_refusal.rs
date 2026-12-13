include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_core::{Phase, interrupted_refusal};

#[test] // AC 1
fn interruption_refusal_names_session_and_selects_recovery() {
    let branch = "item/002-rounds-and-sha";
    let recovery = "Next: set aside the session's files (git stash push --include-untracked), then git switch main && git branch -D item/002-rounds-and-sha to start over (this drops any commit on item/002-rounds-and-sha), or finish the item by hand on item/002-rounds-and-sha";
    for (signal, session, branch, why, next) in [
        (
            "SIGINT",
            Some((Phase::Red, "codex")),
            Some(branch),
            concat!(
                "Why: ",
                me!(),
                " got SIGINT during the red session (codex) and stopped that session's process group"
            ),
            recovery,
        ),
        (
            "SIGTERM",
            Some((Phase::Green, "claude")),
            Some(branch),
            concat!(
                "Why: ",
                me!(),
                " got SIGTERM during the green session (claude) and stopped that session's process group"
            ),
            recovery,
        ),
        (
            "SIGHUP",
            None,
            None,
            concat!("Why: ", me!(), " got SIGHUP while no agent session ran"),
            concat!(
                "Next: run ",
                me!(),
                " run again; if it refuses because the item's branch exists, follow its Next line"
            ),
        ),
    ] {
        assert_eq!(
            interrupted_refusal(signal, session, branch, "main").to_string(),
            format!(
                "{me} refused: {me} run was interrupted\n{why}\n{next}",
                me = me!()
            ),
            "{signal}"
        );
    }
}
