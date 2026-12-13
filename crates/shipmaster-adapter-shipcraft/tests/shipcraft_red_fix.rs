#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_shipcraft::ShipcraftCli;
use shipmaster_core::{ReleaseTag, ReportedAt, ShipcraftRed, ShippedFix, ToolError};
use std::fs;
use support::*;
fn fake(c: &Case, out: &str, err: &str, code: i32) -> ShipcraftCli {
    fs::write(c.root.join("out"), out).unwrap();
    fs::write(c.root.join("err"), err).unwrap();
    let p=c.script("shipcraft",&format!("printf '%s\\n' \"$@\" > {}\n/bin/cat > {}\nprintf '%s' \"${{ORQ_SESSION:-none}}\" > {}\n/bin/cat {}\n/bin/cat {} >&2\nexit {code}\n",quote(&c.root.join("args")),quote(&c.root.join("stdin")),quote(&c.root.join("marker")),quote(&c.root.join("out")),quote(&c.root.join("err"))));
    ShipcraftCli::with_program(&c.project, &p)
}

const TAG: &str = "v0.1.0";
const AT: &str = "2026-12-08T10:00-03:00";
fn fix() -> ShippedFix {
    ShippedFix::new(ReleaseTag::parse(TAG), ReportedAt::parse(AT))
}
const TAGERR: &str = "shipcraft: --fixes-release v0.1.0 is not a release tag of this project (release tags: foo-v*)\nWhy: report counts a fix only against a release it reads, so this lock would name a release report never counts.\nNext: pass the tag of the release that shipped the defect, or set [report] release_tags in .shipcraft.toml, then run red again.\n";

const L: &str = ".shipcraft/locks/5f55a5209ff0.json";
const OUT: &str = "shipcraft: red ran every suite: case without file\nshipcraft: RED locked at .shipcraft/locks/5f55a5209ff0.json: 2 file(s), 1 case(s), 1 failing: t::a\nshipcraft: commit the lock with the tests; the hook checks the RED commit.\n";
fn failed(detail: &str) -> Result<String, ToolError> {
    Err(ToolError::Failed {
        what: "shipcraft red --fix".into(),
        detail: detail.into(),
    })
}
#[test] // 12
fn red_fix_passes_separate_arguments_and_reads_real_lock_output_without_marker() {
    let c = Case::new("040-red-fix-args");
    assert_eq!(
        fake(&c, OUT, "", 0)
            .with_session_marker("ORQ_SESSION", "040-marker")
            .red_fix(&fix()),
        Ok(L.into())
    );
    assert_eq!(
        fs::read_to_string(c.root.join("args")).unwrap(),
        "red\n--fix\n--reported-at\n2026-12-08T10:00-03:00\n--fixes-release\nv0.1.0\n"
    );
    assert!(fs::read(c.root.join("stdin")).unwrap().is_empty());
    assert_ne!(
        fs::read_to_string(c.root.join("marker")).unwrap(),
        "040-marker"
    );
    assert_eq!(
        fake(&c, OUT, "", 0).red_fix(&ShippedFix::new(None, None)),
        Ok(L.into())
    );
    assert_eq!(
        fs::read_to_string(c.root.join("args")).unwrap(),
        "red\n--fix\n"
    );
    assert_eq!(
        fake(&c, "shipcraft: done\n", "", 0).red_fix(&fix()),
        failed("exited with 0 without a `RED locked at` line; stdout: shipcraft: done")
    );
}
#[test] // 13
fn red_fix_keeps_shipcraft_refusals_and_classifies_other_errors() {
    let c = Case::new("040-red-fix-errors");
    assert_eq!(
        fake(&c, "", TAGERR, 2).red_fix(&fix()),
        failed(&format!("exited with 2; stderr: {}", TAGERR.trim_end()))
    );
    let refusal = format!(
        "shipcraft refused: there is already an open lock on this branch: {L}\nWhy: one cycle at a time on the same branch: the current RED has not turned green yet\nNext: finish the current cycle (the commit where locked cases pass closes the lock), or open the new RED on another branch\n"
    );
    match fake(&c, "", &refusal, 1).red_fix(&fix()) {
        Err(ToolError::Refused(r)) => assert_eq!(r.text(), refusal.trim_end()),
        other => panic!("{other:?}"),
    }
    assert_eq!(
        fake(&c, "", "boom\n", 1).red_fix(&fix()),
        failed("exited with 1 without a refusal; stderr: boom")
    );
    let missing = c.root.join("missing");
    assert_eq!(
        ShipcraftCli::with_program(&c.project, &missing).red_fix(&fix()),
        Err(ToolError::Missing {
            program: missing.to_str().unwrap().into()
        })
    );
    let not_dir = c.write("file", "x");
    assert_eq!(
        ShipcraftCli::with_program(&not_dir, &missing).red_fix(&fix()),
        failed(&format!("{} is not a directory", not_dir.display()))
    );
}
