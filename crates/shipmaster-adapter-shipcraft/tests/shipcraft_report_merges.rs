#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_shipcraft::ShipcraftCli;
use shipmaster_core::{DeliveryRead, ShipcraftReport, ToolError};
use std::fs;
use support::*;
const FX: &str = include_str!("fixtures/shipcraft-report.jsonl");
fn fake(c: &Case, out: &str, body: &str) -> ShipcraftCli {
    fs::write(c.root.join("out.jsonl"), out).unwrap();
    let p = c.script(
        "shipcraft",
        &format!(
            "printf '%s\\n%s\\n' \"$(pwd -P)\" \"$*\" >> {}\n{body}",
            quote(&c.root.join("log"))
        ),
    );
    ShipcraftCli::with_program(&c.project, &p)
}
fn cat(c: &Case) -> String {
    format!("exec /bin/cat {}", quote(&c.root.join("out.jsonl")))
}
fn run(out: &str) -> Result<Option<DeliveryRead>, ToolError> {
    let c = Case::new("041-report-parse");
    c.write(".shipcraft.toml", "any text");
    fake(&c, out, &cat(&c)).delivery()
}
fn lines(parts: &[&str]) -> String {
    format!("{}\n", parts.join("\n"))
}
#[test] // AC 5: real values and malformed optional values that must not skip a line.
fn merge_and_waiting_are_optional_bounded_seconds() {
    let d = run(FX).unwrap().unwrap();
    assert_eq!(d.skipped(), [7, 8, 9]);
    assert_eq!(
        d.locks()
            .iter()
            .map(|l| (l.lock(), l.merge_at(), l.waiting()))
            .collect::<Vec<_>>(),
        [
            ("66a3beb6a1da", None, None),
            ("2f681901527c", Some(1796600199), Some(213)),
            ("607770c8f440", Some(1796600199), Some(213)),
            ("dd9d9491528a", Some(1796600199), Some(213)),
            ("0f3aa6f2593d", Some(1796675750), Some(4222)),
        ]
    );
    let f: Vec<_> = FX.lines().collect();
    for (changed, expected) in [
        (
            f[2].replace("\"waiting\":213", "\"waiting\":2.5"),
            (Some(1796600199), None),
        ),
        (
            f[2].replace("\"waiting\":213", "\"waiting\":-1"),
            (Some(1796600199), None),
        ),
        (
            f[2].replace("\"waiting\":213", "\"waiting\":\"213\""),
            (Some(1796600199), None),
        ),
        (
            f[2].replace("\"merge_at\":1796600199", "\"merge_at\":null"),
            (None, Some(213)),
        ),
        (
            f[2].replace("\"merge_at\":1796600199", "\"merge_at\":253402300800"),
            (None, Some(213)),
        ),
        (
            f[2].replace(
                "\"merge_at\":1796600199",
                "\"merge_at\":18446744073709551615",
            ),
            (None, Some(213)),
        ),
        (
            f[2].replace("\"merge_at\":1796600199,", "")
                .replace(",\"waiting\":213", ""),
            (None, None),
        ),
    ] {
        let d = run(&lines(&[f[0], &changed])).unwrap().unwrap();
        assert!(d.skipped().is_empty(), "{changed}");
        assert_eq!(d.locks().len(), 1);
        let l = &d.locks()[0];
        assert_eq!(l.lock(), "2f681901527c");
        assert_eq!((l.merge_at(), l.waiting()), expected, "{changed}");
    }
}
