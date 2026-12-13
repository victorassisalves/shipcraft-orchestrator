//! Item 036: the session marker belongs only to the pr child.
#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_shipcraft::ShipcraftCli;
use shipmaster_core::{ShipcraftPr, ShipcraftRead, ShipcraftRed};
use std::fs;
use support::*;
fn fake(c: &Case) -> ShipcraftCli {
    let program = c.script(
        "shipcraft",
        &format!(
            r#"printf '%s\n' "$1" >> {}
/usr/bin/env > {}"$1"
case "$1" in
pr) exit 0 ;;
status) /bin/cat {}; exit 0 ;;
red) /bin/cat {}; exit 0 ;;
*) exit 97 ;;
esac"#,
            quote(&c.root.join("calls")),
            quote(&c.root.join("env-")),
            quote(&fixture("status.txt")),
            quote(&fixture("red-stdout.txt"))
        ),
    );
    ShipcraftCli::with_program(&c.project, &program)
}
fn marker(c: &Case, call: &str) -> Vec<String> {
    fs::read_to_string(c.root.join(format!("env-{call}")))
        .unwrap()
        .lines()
        .filter(|line| line.starts_with("ORQ_SESSION="))
        .map(str::to_owned)
        .collect()
}
fn own() -> Vec<String> {
    std::env::var_os("ORQ_SESSION")
        .map(|v| format!("ORQ_SESSION={}", v.to_string_lossy()))
        .into_iter()
        .collect()
}
#[test] // 10 ordinary
fn pr_gets_the_configured_marker_replacing_any_inherited_value() {
    let c = Case::new("036-pr-marker");
    assert_eq!(
        fake(&c)
            .with_session_marker("ORQ_SESSION", "marker-a")
            .pr("t", "b\n"),
        Ok(())
    );
    assert_eq!(marker(&c, "pr"), ["ORQ_SESSION=marker-a"]);
}
#[test] // 10 empty boundary
fn empty_marker_value_defaults_to_one() {
    let c = Case::new("036-pr-empty-marker");
    assert_eq!(
        fake(&c)
            .with_session_marker("ORQ_SESSION", "")
            .pr("t", "b\n"),
        Ok(())
    );
    assert_eq!(marker(&c, "pr"), ["ORQ_SESSION=1"]);
}
#[test] // 10 repeated builder boundary
fn later_marker_replaces_earlier_marker() {
    let c = Case::new("036-pr-replaced-marker");
    assert_eq!(
        fake(&c)
            .with_session_marker("ORQ_SESSION", "x")
            .with_session_marker("ORQ_SESSION", "marker-b")
            .pr("t", "b\n"),
        Ok(())
    );
    assert_eq!(marker(&c, "pr"), ["ORQ_SESSION=marker-b"]);
}
#[test] // 11 control
fn status_red_and_unconfigured_pr_keep_the_parent_environment() {
    let c = Case::new("036-status-red-marker");
    let cli = fake(&c).with_session_marker("ORQ_SESSION", "marker-a");
    assert!(cli.status().is_ok());
    assert!(cli.red().is_ok());
    assert_eq!(marker(&c, "status"), own());
    assert_eq!(marker(&c, "red"), own());
    let c = Case::new("036-pr-no-marker");
    assert_eq!(fake(&c).pr("t", "b\n"), Ok(()));
    assert_eq!(marker(&c, "pr"), own());
}
