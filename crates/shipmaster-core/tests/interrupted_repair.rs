include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_core::*;
include!("fixtures/repair_signal_next.rs");
const B: &str = "item/002-rounds-and-sha";
const S: &str = "5555555555555555555555555555555555555555";
const H: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const KEPT: &str = "/work/project/.git/orq/items/002/wrong-test/green-1.json";
#[test] // criterion 3
fn interrupted_repair_names_saved_work_and_commit_and_filters_controls() {
    for (signal, session, stash, repaired) in [
        ("SIGINT", Some((Phase::Red, "codex")), Some(S), None),
        ("SIGHUP", None, None, None),
        ("SIGTERM", None, Some(S), Some(H)),
        ("SIGTERM", None, None, Some(H)),
    ] {
        let why = if session.is_some() {
            format!(
                "{me} got {signal} during the red session (codex) of the wrong-test repair and stopped that session's process group",
                me = me!()
            )
        } else {
            format!(
                "{me} got {signal} during the wrong-test repair, while no agent session ran",
                me = me!()
            )
        };
        let got = interrupted_repair_refusal(
            signal,
            session,
            B,
            stash.and_then(Sha::parse),
            repaired.and_then(Sha::parse),
            KEPT,
        );
        assert_eq!(
            got.to_string(),
            format!(
                "{me} refused: {me} run was interrupted\nWhy: {why}\nNext: {}",
                signal_next(B, stash, repaired, KEPT),
                me = me!()
            )
        );
        assert_ne!(got, interrupted_refusal(signal, session, Some(B), "main"));
    }
    assert_eq!(
        interrupted_repair_refusal(
            "SIGINT",
            Some((Phase::Red, "co\u{1b}dex")),
            "item/002\u{1b}x",
            Sha::parse(S),
            None,
            "/k\u{7}ept.json"
        ),
        interrupted_repair_refusal(
            "SIGINT",
            Some((Phase::Red, "codex")),
            "item/002x",
            Sha::parse(S),
            None,
            "/kept.json"
        )
    );
}
