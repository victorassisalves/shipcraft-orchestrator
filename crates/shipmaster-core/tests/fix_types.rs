include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_core::*;
const H: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const F1: &str = "ffffffffffffffffffffffffffffffffffffffff";
const L: &str = ".shipcraft/locks/66a3beb6a1da.json";
const U: &str = "https://github.com/victorassisalves/shipcraft-orchestrator/pull/13";
fn sha(s: &str) -> Sha {
    Sha::parse(s).unwrap()
}
#[test] // criterion 3
fn fix_phase_reason_rows_and_ci_record_accessors() {
    assert_eq!(Phase::Fix.name(), "fix");
    for (name, value) in [
        ("red", Phase::Red),
        ("green", Phase::Green),
        ("fix", Phase::Fix),
    ] {
        assert_eq!(Phase::parse(name), Some(value), "{name}");
    }
    for name in ["Fix", "fixes"] {
        assert_eq!(Phase::parse(name), None);
    }
    for (name, value) in [("ci", FixReason::Ci), ("review", FixReason::Review)] {
        assert_eq!(value.name(), name);
        assert_eq!(FixReason::parse(name), Some(value));
    }
    for name in ["CI", ""] {
        assert_eq!(FixReason::parse(name), None);
    }
    let role = Role {
        agent: "claude".into(),
        model: None,
        effort: None,
    };
    let key = AttemptKey::new("002", Phase::Fix, 1);
    let at = Timestamp::from_unix_millis(1234);
    let s = AttemptStart::new(key.clone(), &role, at, "none")
        .with_lock(L)
        .with_red_commit(sha(H));
    assert_eq!(s.fix(), None);
    let fixed = s.clone().with_fix(FixReason::Review, sha(H));
    assert_eq!(fixed.fix(), Some((FixReason::Review, sha(H))));
    assert_eq!(fixed.lock(), s.lock());
    assert_eq!(fixed.red_commit(), s.red_commit());
    assert_eq!(fixed.role(), s.role());
    let e = AttemptEnd::new(key, at, AttemptResult::Ok);
    assert_eq!(e.fix_commit(), None);
    assert_eq!(e.with_fix_commit(sha(F1)).fix_commit(), Some(sha(F1)));
    assert_eq!(AttemptEnd::interrupted(&fixed, at).fix_commit(), None);
    let r = CiRecord::new("suite-red", "r", &["a"], "/l");
    assert_eq!(r.code(), "suite-red");
    assert_eq!(r.reason(), "r");
    assert_eq!(r.failed(), ["a"]);
    assert_eq!(r.log(), "/l");
}
#[test] // criterion 4
fn interrupted_fix_has_exact_recovery_with_and_without_agent() {
    let branch = "item/002-rounds-and-sha";
    let next = format!(
        "Next: PR #13 stays open at {U}; the fix is not pushed: set its files aside with git stash push --include-untracked and, if git log {H}..HEAD lists commits, drop them with git reset --keep {H}, then run {me} run again; or check git diff --name-only {H} HEAD for test files, .shipcraft.toml and .shipcraft/, finish the fix by hand, run shipcraft pr on {branch} and merge it yourself with shipcraft merge 13",
        me = me!()
    );
    for (signal, session, why) in [
        (
            "SIGINT",
            Some((Phase::Fix, "claude")),
            concat!(
                me!(),
                " got SIGINT during the fix session (claude) for PR #13 and stopped that session's process group"
            ),
        ),
        (
            "SIGTERM",
            None,
            concat!(
                me!(),
                " got SIGTERM during a fix round for PR #13, while no agent session ran"
            ),
        ),
    ] {
        assert_eq!(
            interrupted_fix_refusal(signal, branch, (13, U), &sha(H), session).to_string(),
            format!(
                "{me} refused: {me} run was interrupted\nWhy: {why}\n{next}",
                me = me!()
            )
        );
    }
}
