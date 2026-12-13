# Item 126: Tests name the program through one definition

Lane: mechanical
Area: *
Branch: item/126-test-program-name

A mechanical change to the tests only, reserved by item 123 (choice 2) and done before item 123's RED. Every test expectation, test input and test helper in which `orq` names the program, or one of its commands, now takes the name from one definition, so item 123's RED can rename the program in the tests by changing one line. No product code (`crates/*/src`), no golden file, no `Cargo.toml` and no case name changes, and no case changes its meaning: every case passes before and after. There is no RED, no lock and no new test.

## What changed

- The definition: `crates/shipmaster-cli/tests/fixtures/me.rs` holds `macro_rules! me { () => { "orq" } }` (with `#[allow(unused_macros)]`). It is under `test_globs`, and cargo does not take it for a test target. It works in `concat!`, as a `format!` argument and in `env!(concat!("CARGO_BIN_EXE_", me!()))`.
- 203 test roots pull it in with one `include!` line before their first item (and so before any `#[path] mod support;`, since a `macro_rules!` scope is textual): `include!("fixtures/me.rs");` in `shipmaster-cli`, `include!("../../shipmaster-cli/tests/fixtures/me.rs");` in the other crates.
- The binary: all 83 `env!("CARGO_BIN_EXE_orq")` in 80 test files are `env!(concat!("CARGO_BIN_EXE_", me!()))`. `git grep CARGO_BIN_EXE_orq -- crates` finds nothing.
- Names of the program in test literals: 3,357 occurrences in 2,634 literals. A literal in the format-string place of `format!`, `write!`, `println!`, `panic!` or an assert message has `{me}` in place of the word and a `me = me!()` argument (1,249 literals; implicit captures such as `{U}` do not work in a format string that a macro builds). Every other literal becomes `concat!(…, me!(), …)`, or `me!()` when it is the whole word (1,385 literals): constants, `assert_eq!` operands, `json!` values, `starts_with`, `Refusal::new("orq", …)` and `assert_eq!(r.by(), "orq")` (the refusal's first word, which names the program).
- The two source scans of item 123 (choice 2), `app_run_state.rs`' `the_app_layer_keeps_no_run_state_in_statics_and_reads_no_progress_line` and `run_state_source.rs`' `orq_cli_reads_no_progress_line_back`, build their exemption `strip_prefix("orq: usage: ")` and their three patterns with `concat!(r#"…"#, me!(), r#"…"#)`, so after the flip they look for the new name instead of going vacuous.
- Left literal (1,033 occurrences), as data that only looks like the name: `.orq` folders and `<git-dir>/orq/` paths (`.join("orq")`, `t.p("orq")`, `/j/orq/…`), the `orq-*` schema and file names (`orq-error`, `orq-wrong-test.json`, `orq-core`), temporary prefixes, `ORQ_*` variables, `<orq>` in `json_snapshots.rs`, the `"by": "orq"` of an error document, the project called `orq` in the queue-file tests (`[projects.orq]`, `orq = …`, `"orq 001"`, `entry("orq", …)`, `QueueProject::new("orq", …)`, `inside(…, "orq")`), `/bin/orq` in a queue log's start line, the git identity `orq test` / `orq@example.invalid`, the deny entry `"Bash(orq:*)"` (item 123 changes it in place, criteria 12 to 14), the byte string `b"orq\xff"` (an argv[0] that `concat!` cannot build), and comments.
- 211 test files in all (210 changed, 1 new); `cargo fmt` reflowed the longer lines.

## Measured

On 2026-12-13, at main c1692ba plus this change, on macOS, with `-j 4`:

1. `cargo fmt --check` and `cargo clippy --workspace --all-targets --locked -j 4 -- -D warnings`: clean.
2. `env -u ORQ_SESSION cargo test --workspace --locked --no-fail-fast -j 4`: 1,485 passed, 0 failed (1,483 cases; one case re-runs itself twice as a child process, which libtest counts again). The case names are the same as `cargo test -- --list` gave before the change.
3. The flip check of item 123 ("Before the RED"): in a scratch copy with its own target folder (deleted afterwards), with only the definition changed to `"shipmaster"` and the `[[bin]]` of `crates/shipmaster-cli/Cargo.toml` renamed `shipmaster`, the same command compiled every test crate and gave 646 failed and 839 passed. That is item 123's expected count: the 644 cases of its fact 9 and its criteria 16 and 17 (`report_json_prints_the_error_document_on_stdout`, `a_non_utf8_argument_under_json_prints_the_error_document`). Its criteria 15, 18 and 19, the four golden cases (8 to 11), the three deny-list cases (12 to 14), the five watch golden cases and the two source scans passed. The flip is in no commit.
