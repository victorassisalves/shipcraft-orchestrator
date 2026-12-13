#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_shipcraft::ShipcraftCli;
use shipmaster_core::*;
use support::*;
fn cli(c: &Case) -> ShipcraftCli {
    ShipcraftCli::with_program(&c.project, &c.root.join("missing-program"))
}
#[test] // criterion 7
fn protected_strips_only_leading_dot_slash_from_command_tokens() {
    let c = Case::new("dot-slash");
    c.write(
        ".shipcraft.toml",
        "test_globs = [\"crates/*/tests/**\"]\ntest_command = \"./scripts/test-junit.sh {junit}\"\ncheck = \"sh ././lint.sh ./.hidden.sh ../up.sh ./\"\n",
    );
    let paths = [
        "scripts/test-junit.sh",
        "lint.sh",
        ".hidden.sh",
        "up.sh",
        "src/lib.rs",
        "sh",
        "crates/a/tests/ok.sh",
    ]
    .map(String::from);
    assert_eq!(cli(&c).protected(&[]), Ok(vec![]));
    assert_eq!(
        cli(&c).protected(&paths),
        Ok([
            "scripts/test-junit.sh",
            "lint.sh",
            ".hidden.sh",
            "sh",
            "crates/a/tests/ok.sh"
        ]
        .map(String::from)
        .to_vec())
    );
}
