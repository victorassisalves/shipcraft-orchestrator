#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_shipcraft::ShipcraftCli;
use shipmaster_core::{Phase, ShipcraftBriefs, ShipcraftRed, ToolError};
use std::fs;
use support::*;
fn fake(c: &Case, stdout: &str, stderr: &str, code: i32) -> ShipcraftCli {
    let p = c.script(
        "shipcraft",
        &format!(
            "printf '%s\\n' \"$@\" > {}\npwd -P > {}\n/bin/cat {}\n/bin/cat {} >&2\nexit {code}",
            quote(&c.root.join("args")),
            quote(&c.root.join("cwd")),
            quote(&fixture(stdout)),
            quote(&fixture(stderr))
        ),
    );
    ShipcraftCli::with_program(&c.project, &p)
}
#[test] // AC 15
fn red_replays_live_output_and_runs_single_argument_in_project() {
    let c = Case::new("shipcraft-red");
    let cli = fake(&c, "red-stdout.txt", "red-stderr.txt", 0);
    assert_eq!(cli.red().unwrap(), ".shipcraft/locks/66a3beb6a1da.json");
    assert_eq!(fs::read_to_string(c.root.join("args")).unwrap(), "red\n");
    assert_eq!(
        fs::read_to_string(c.root.join("cwd")).unwrap().trim_end(),
        c.project.to_str().unwrap()
    );
}
#[test] // AC 16
fn red_preserves_refusal_and_rejects_missing_lock_bad_exit_and_missing_program() {
    let c = Case::new("shipcraft-errors");
    // Existing prefixed-refusal fixture is the live three lines after a diagnostic.
    match fake(&c, "empty.txt", "prefixed-refusal.txt", 1).red() {
        Err(ToolError::Refused(e)) => {
            assert_eq!(e.text(), include_str!("fixtures/refusal.txt").trim_end())
        }
        other => panic!("{other:?}"),
    }
    for (out, err, code) in [
        ("status.txt", "empty.txt", 0),
        ("empty.txt", "exit-two.txt", 2),
    ] {
        match fake(&c, out, err, code).red() {
            Err(ToolError::Failed { what, detail }) => {
                assert_eq!(what, "shipcraft red", "exit {code}, stdout {out}");
                assert!(!detail.is_empty(), "exit {code}, stdout {out}");
                if code == 2 {
                    assert!(detail.contains('2'), "exit 2: {detail}");
                    assert!(
                        detail.contains(include_str!("fixtures/exit-two.txt").trim_end()),
                        "exit 2: {detail}"
                    );
                }
            }
            other => panic!("{other:?}"),
        }
    }
    let missing = c.root.join("missing shipcraft");
    assert!(
        matches!(ShipcraftCli::with_program(&c.project,&missing).red(),Err(ToolError::Missing{program}) if program==missing.to_str().unwrap())
    );
}
#[test] // AC 17
fn briefs_are_exact_optional_and_read_errors_without_program_execution() {
    let c = Case::new("shipcraft-brief");
    let cli = fake(&c, "empty.txt", "empty.txt", 97);
    c.write(
        ".shipcraft/briefs/red.md",
        include_str!("fixtures/brief-red.md"),
    );
    assert_eq!(
        cli.brief(Phase::Red).unwrap().as_deref(),
        Some(include_str!("fixtures/brief-red.md"))
    );
    assert_eq!(cli.brief(Phase::Green).unwrap(), None);
    fs::remove_file(c.project.join(".shipcraft/briefs/red.md")).unwrap();
    fs::create_dir(c.project.join(".shipcraft/briefs/red.md")).unwrap();
    assert!(
        matches!(cli.brief(Phase::Red),Err(ToolError::Failed{what,..}) if what==".shipcraft/briefs/red.md")
    );
    assert!(!c.root.join("args").exists());
}
