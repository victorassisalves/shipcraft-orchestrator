# Item 128: Tests name the JSON schemas and the program's own `"by"` through one definition

Mechanical (tests only, no behavior change), reserved by item 124 (choice 2) and done before item 124's RED, after item 123 merged.

- `crates/shipmaster-cli/tests/fixtures/me.rs` gains `json_name!()`, next to item 126's `me!()`. It expands to `"orq"`, the prefix of the schema names (`orq-status`, `orq-pending`, `orq-report`, `orq-error`, `orq-answer`, `orq-watch`) and the `"by"` of the program's own error documents. Item 124's RED flips it to `"shipmaster"`.
- Every test expectation, helper and golden-file name that holds one of those names takes it from `json_name!()` (20 test files in `shipmaster-cli`, `shipmaster-app`, `shipmaster-core` and `shipmaster-arch`), including the two `error_document` helpers (`if r.by() == me!() { json_name!() } else { r.by() }`), the golden names in `json_snapshots.rs` and `watch_snapshots.rs`, and `entry_layer.rs`' five needles. `shipmaster-arch`'s `entry_layer.rs` and `shipmaster-cli`'s `program_name.rs` now include `me.rs`.
- Not changed: product code, golden files, a tool's `"by"` (`shipcraft`, `git`, `gh`), paths, `orq_actions`, placeholders, test function names, comments.

Checks: `cargo fmt`, clippy clean; the full suite passes (1,492 cases). Item 124's flip check, run before the merge in a scratch copy with its own target folder (load about 4): with `json_name!()` set to `"shipmaster"`, exactly 43 cases fail and 1,449 pass, the numbers item 124 derived; back at `"orq"`, all 1,492 pass. The scratch copy was deleted.
