include!("../../shipmaster-cli/tests/fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_shipcraft::ShipcraftCli;
use shipmaster_core::{LockFiles, ToolError};
use std::fs;
use support::*;
const LOCK: &str = ".shipcraft/locks/a1.json";
fn paths(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| (*s).into()).collect()
}
fn failed<T: std::fmt::Debug>(r: Result<T, ToolError>, command: &str) -> String {
    match r {
        Err(ToolError::Failed { what, detail }) => {
            assert_eq!(what, command);
            detail
        }
        other => panic!("expected {command} failure: {other:?}"),
    }
}
fn reader(c: &Case) -> ShipcraftCli {
    let program = c.script(
        "shipcraft",
        &format!("printf run > {}\nexit 97", quote(&c.root.join("ran"))),
    );
    ShipcraftCli::with_program(&c.project, &program)
}
#[test] // 15
fn lock_files_accepts_formats_five_six_and_refuses_unusable_locks_without_a_program() {
    let c = Case::new("049-locks");
    let cli = reader(&c);
    for format in [5, 6] {
        c.write(LOCK,&format!(r#"{{"format": {format}, "files": {{"tests/b.rs": "x", ".shipcraft.toml": "y", "tests/a.rs": "z"}}}}"#));
        let want = paths(&[".shipcraft.toml", "tests/a.rs", "tests/b.rs"]);
        assert_eq!(cli.lock_files(LOCK).unwrap(), want);
        assert_eq!(
            ShipcraftCli::new(&c.project).lock_files(LOCK).unwrap(),
            want
        );
    }
    c.write(
        LOCK,
        include_str!("../../shipmaster-cli/tests/fixtures/lock-open.json"),
    );
    let got = cli.lock_files(LOCK).unwrap();
    assert_eq!(got.len(), 62);
    assert_eq!(got[0], ".shipcraft.toml");
    c.write("src/a.json", "not JSON");
    assert_eq!(
        failed(cli.lock_files("src/a.json"), "shipcraft lock"),
        "src/a.json is not a lock path"
    );
    fs::remove_file(c.project.join(LOCK)).unwrap();
    assert!(
        failed(cli.lock_files(LOCK), "shipcraft lock")
            .starts_with(&format!("cannot read {LOCK}: "))
    );
    for (text, want) in [
        ("[]", format!("{LOCK} is not a JSON object")),
        (
            r#"{"format":7,"files":{}}"#,
            format!(
                "{LOCK} has format 7; {me} reads formats 5 and 6",
                me = me!()
            ),
        ),
        (
            r#"{"files":{}}"#,
            format!(
                "{LOCK} has format null; {me} reads formats 5 and 6",
                me = me!()
            ),
        ),
        (
            r#"{"format":6,"files":[]}"#,
            format!("{LOCK} has no files object"),
        ),
    ] {
        c.write(LOCK, text);
        assert_eq!(failed(cli.lock_files(LOCK), "shipcraft lock"), want);
    }
    assert!(!c.root.join("ran").exists());
}
#[test] // 21
fn draft_allowed_reads_only_the_explicit_valid_toml_opt_in_without_a_program() {
    let c = Case::new("049-key");
    let cli = reader(&c);
    assert!(!cli.draft_allowed().unwrap());
    let config = include_str!("../../shipmaster-cli/tests/fixtures/shipcraft.toml");
    for (text, want) in [
        (config.to_owned(), false),
        (
            config.replace("[roles]", "[roles]\ngreen_start = \"beside-red\""),
            true,
        ),
        (
            config.replace("[roles]", "[roles]\ngreen_start = \"after-red\""),
            false,
        ),
        ("shipcraft_min = \"2.95\"".into(), false),
    ] {
        c.write(".shipcraft.toml", &text);
        assert_eq!(cli.draft_allowed().unwrap(), want);
        assert_eq!(ShipcraftCli::new(&c.project).draft_allowed().unwrap(), want);
    }
    for value in ["true", "\"parallel\""] {
        c.write(
            ".shipcraft.toml",
            &config.replace("[roles]", &format!("[roles]\ngreen_start = {value}")),
        );
        assert_eq!(
            failed(cli.draft_allowed(), ".shipcraft.toml"),
            "[roles] green_start is not \"after-red\" or \"beside-red\""
        );
    }
    c.write(".shipcraft.toml", "roles = 3");
    assert_eq!(
        failed(cli.draft_allowed(), ".shipcraft.toml"),
        "[roles] must be a table"
    );
    c.write(".shipcraft.toml", "roles = [");
    failed(cli.draft_allowed(), ".shipcraft.toml");
    fs::remove_file(c.project.join(".shipcraft.toml")).unwrap();
    fs::create_dir(c.project.join(".shipcraft.toml")).unwrap();
    assert!(
        failed(cli.draft_allowed(), ".shipcraft.toml").starts_with("cannot read .shipcraft.toml: ")
    );
    assert!(!c.root.join("ran").exists());
}
