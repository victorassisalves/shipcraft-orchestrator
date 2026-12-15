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
    let mut values: Vec<_> = fs::read_to_string(c.root.join(format!("env-{call}")))
        .unwrap()
        .lines()
        .filter(|line| line.starts_with("ORQ_SESSION=") || line.starts_with("SHIPMASTER_SESSION="))
        .map(str::to_owned)
        .collect();
    values.sort();
    values
}
fn own() -> Vec<String> {
    let mut values: Vec<_> = ["ORQ_SESSION", "SHIPMASTER_SESSION"]
        .into_iter()
        .filter_map(|name| {
            std::env::var_os(name).map(|v| format!("{name}={}", v.to_string_lossy()))
        })
        .collect();
    values.sort();
    values
}
#[test]
fn pr_gets_every_named_marker_and_status_and_red_keep_the_parent_environment() {
    const NAMES: [&str; 2] = ["SHIPMASTER_SESSION", "ORQ_SESSION"];
    for value in ["125", ""] {
        let c = Case::new("125-pr-markers");
        let cli = fake(&c).with_session_markers(&NAMES, value);
        assert_eq!(cli.pr("t", "b\n"), Ok(()));
        let v = if value.is_empty() { "1" } else { value };
        assert_eq!(
            marker(&c, "pr"),
            [
                format!("ORQ_SESSION={v}"),
                format!("SHIPMASTER_SESSION={v}")
            ]
        );
        assert!(cli.status().is_ok());
        assert!(cli.red().is_ok());
        assert_eq!(marker(&c, "status"), own());
        assert_eq!(marker(&c, "red"), own());
    }
    let c = Case::new("125-replaced-markers");
    assert_eq!(
        fake(&c)
            .with_session_markers(&NAMES, "x")
            .with_session_markers(&["SHIPMASTER_SESSION"], "y")
            .pr("t", "b\n"),
        Ok(())
    );
    let mut expected: Vec<_> = own()
        .into_iter()
        .filter(|v| v.starts_with("ORQ_SESSION="))
        .collect();
    expected.push("SHIPMASTER_SESSION=y".into());
    assert_eq!(marker(&c, "pr"), expected);
}
