#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_shipcraft::ShipcraftCli;
use shipmaster_core::{ShipcraftRedo, ToolError};
use std::fs;
use support::*;
const L: &str = ".shipcraft/locks/50748085dc2e.json";
const REFUSAL: &str = concat!(
    "shipcraft refused: the suite no longer has case(s) of lock .shipcraft/locks/50748085dc2e.json: t::b\n",
    "Why: a redo repairs the RED's tests and keeps its contract: every case it locked stays locked\n",
    "Next: keep every locked case in the suite and run `shipcraft red --redo` again; a repair that drops or renames a case means rewriting the branch's history"
);
fn fake(c: &Case, out: &str, err: &str, code: i32) -> ShipcraftCli {
    fs::write(c.root.join("out"), out).unwrap();
    fs::write(c.root.join("err"), err).unwrap();
    let p=c.script("shipcraft",&format!("printf '%s\\n' \"$@\" > {}\n/bin/cat > {}\nprintf '%s' \"${{ORQ_SESSION:-none}}\" > {}\n/bin/cat {}\n/bin/cat {} >&2\nexit {code}\n",quote(&c.root.join("args")),quote(&c.root.join("stdin")),quote(&c.root.join("marker")),quote(&c.root.join("out")),quote(&c.root.join("err"))));
    ShipcraftCli::with_program(&c.project, &p)
}
#[test] // criterion 8
fn redo_parses_live_redone_unchanged_refusal_and_bad_exit_without_session_marker() {
    let c = Case::new("037-redo");
    let out = format!(
        "shipcraft: red compared with main (origin/HEAD is missing)\nshipcraft: red ran every suite: case without file\nshipcraft: controls: 0 passing case(s) of the changed test files; the hook runs them too\nshipcraft: RED redone at {L}: 2 file(s), 2 case(s), 2 failing: t::a, t::b\nshipcraft: cases added: none\nshipcraft: cases no longer failing at RED: none\nshipcraft: cases newly failing at RED: none\nshipcraft: commit the lock with the repaired tests, and nothing else; the hook checks the redo commit.\nshipcraft: next: the GREEN, in a new session ([roles] green not set)\n"
    );
    assert_eq!(
        fake(
            &c,
            &out,
            "shipcraft: running the suite ()\nshipcraft: running the suite ()\n",
            0
        )
        .with_session_marker("ORQ_SESSION", "037-marker")
        .redo(),
        Ok(Some(L.into()))
    );
    assert_eq!(
        fs::read_to_string(c.root.join("args")).unwrap(),
        "red\n--redo\n"
    );
    assert_eq!(fs::read(c.root.join("stdin")).unwrap(), b"");
    assert_ne!(
        fs::read_to_string(c.root.join("marker")).unwrap(),
        "037-marker"
    );
    assert_eq!(
        fake(
            &c,
            &format!(
                "shipcraft: RED unchanged: lock {L} already reads the same; nothing written.\n"
            ),
            "",
            0
        )
        .redo(),
        Ok(None)
    );
    match fake(&c, "", REFUSAL, 1).redo() {
        Err(ToolError::Refused(r)) => assert_eq!(r.text(), REFUSAL),
        other => panic!("{other:?}"),
    }
    for (out, err, code, want) in [
        (
            "shipcraft: x\n",
            "",
            0,
            "exited with 0 without a RED redone or RED unchanged line; stdout: shipcraft: x",
        ),
        (
            "",
            "shipcraft: running the suite ()\n",
            1,
            "exited with 1 without a refusal; stderr: shipcraft: running the suite ()",
        ),
    ] {
        assert_eq!(
            fake(&c, out, err, code).redo(),
            Err(ToolError::Failed {
                what: "shipcraft red --redo".into(),
                detail: want.into()
            })
        );
    }
    let missing = c.root.join("missing");
    assert_eq!(
        ShipcraftCli::with_program(&c.project, &missing).redo(),
        Err(ToolError::Missing {
            program: missing.to_str().unwrap().into()
        })
    );
}
