#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_shipcraft::ShipcraftCli;
use shipmaster_core::{LockCheck, ShipcraftCheck, ToolError};
use std::fs;
use support::*;
const L: &str = ".shipcraft/locks/b8ef73fe3ad3.json";
const RUN: &str = "shipcraft: running the suite ()\n";
fn fake(c: &Case, out: &str, err: &str, code: i32) -> ShipcraftCli {
    fs::write(c.root.join("out"), out).unwrap();
    fs::write(c.root.join("err"), err).unwrap();
    let p=c.script("shipcraft",&format!("printf '%s\\n' \"$@\" > {}\n/bin/cat > {}\nprintf '%s' \"${{ORQ_SESSION:-none}}\" > {}\n/bin/cat {}\n/bin/cat {} >&2\nexit {code}\n",quote(&c.root.join("args")),quote(&c.root.join("stdin")),quote(&c.root.join("marker")),quote(&c.root.join("out")),quote(&c.root.join("err"))));
    ShipcraftCli::with_program(&c.project, &p)
}

fn failed(detail: &str) -> Result<LockCheck, ToolError> {
    Err(ToolError::Failed {
        what: "shipcraft check".into(),
        detail: detail.into(),
    })
}
#[test]
fn closes_without_marker_or_input() {
    let c = Case::new("048-closes");
    assert_eq!(
        fake(
            &c,
            &format!("shipcraft: all locked cases pass; lock {L} closes in this commit.\n"),
            RUN,
            0
        )
        .with_session_marker("ORQ_SESSION", "048-marker")
        .check(),
        Ok(LockCheck::Closes { lock: L.into() })
    );
    assert_eq!(fs::read_to_string(c.root.join("args")).unwrap(), "check\n");
    assert_eq!(fs::read(c.root.join("stdin")).unwrap(), b"");
    assert_ne!(
        fs::read_to_string(c.root.join("marker")).unwrap(),
        "048-marker"
    );
}
#[test]
fn exit_zero_can_leave_lock_open() {
    let c = Case::new("048-open");
    assert_eq!(
        fake(
            &c,
            &format!("shipcraft: locked cases still fail; lock {L} stays open.\n"),
            RUN,
            0
        )
        .check(),
        Ok(LockCheck::StaysOpen { lock: L.into() })
    );
}
#[test]
fn no_open_lock_and_first_matching_line() {
    let c = Case::new("048-first");
    assert_eq!(
        fake(&c, "shipcraft: no open lock; commit allowed.\n", "", 0).check(),
        Ok(LockCheck::NoOpenLock)
    );
    assert_eq!(fake(&c, &format!("shipcraft: note\nshipcraft: locked cases still fail; lock {L} stays open.\nshipcraft: all locked cases pass; lock {L} closes in this commit.\n"), "", 0).check(), Ok(LockCheck::StaysOpen { lock: L.into() }));
}
#[test]
fn absent_verdict_and_hook_wording_are_not_a_close() {
    let c = Case::new("048-verdict");
    assert_eq!(
        fake(&c, "shipcraft: x\n", RUN, 0).check(),
        failed("exited with 0 without a lock line; stdout: shipcraft: x")
    );
    match fake(
        &c,
        &format!("shipcraft: all locked cases pass; lock {L} closes right after this commit.\n"),
        "",
        0,
    )
    .check()
    {
        Err(ToolError::Failed { what, detail }) => {
            assert_eq!(what, "shipcraft check");
            assert!(detail.starts_with("exited with 0 without a lock line; stdout: "));
        }
        other => panic!("{other:?}"),
    }
}
#[test]
fn exit_one_preserves_refusal_or_reports_missing_refusal() {
    let c = Case::new("048-refused");
    let refusal = "shipcraft refused: suite . did not write the JUnit report: `sh run_tests.sh {junit}` wrote to stderr: boom\nWhy: shipcraft judges the suite by its report; without it, locked cases cannot be checked\nNext: run the suite manually (check and test_command in .shipcraft.toml), fix the error and try again";
    match fake(&c, "", &format!("{RUN}{refusal}\n"), 1).check() {
        Err(ToolError::Refused(r)) => assert_eq!(r.text(), refusal),
        other => panic!("{other:?}"),
    }
    assert_eq!(
        fake(&c, "", RUN, 1).check(),
        failed("exited with 1 without a refusal; stderr: shipcraft: running the suite ()")
    );
}
#[test]
fn other_exit_missing_program_and_invalid_directory() {
    let c = Case::new("048-errors");
    assert_eq!(
        fake(&c, "", "boom\n", 2).check(),
        failed("exited with 2; stderr: boom")
    );
    let missing = c.root.join("missing");
    assert_eq!(
        ShipcraftCli::with_program(&c.project, &missing).check(),
        Err(ToolError::Missing {
            program: missing.to_str().unwrap().into()
        })
    );
    let d = Case::new("048-directory");
    fake(&d, "", "", 0);
    match ShipcraftCli::with_program(&d.root.join("no-such-dir"), &d.root.join("bin/shipcraft"))
        .check()
    {
        Err(ToolError::Failed { what, detail }) => {
            assert_eq!(what, "shipcraft check");
            assert!(detail.ends_with(" is not a directory"));
        }
        other => panic!("{other:?}"),
    }
    assert!(!d.root.join("args").exists());
}
