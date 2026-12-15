# Item 129: Tests that remove `ORQ_SESSION` remove `SHIPMASTER_SESSION` too

Mechanical (tests only, no behavior change), reserved by item 125 and done before item 125's RED, after item 124 merged.

- After every `.env_remove("ORQ_SESSION")` in `crates/*/tests`, the test also calls `.env_remove("SHIPMASTER_SESSION")`: 45 calls in 40 files. Item 125's draft measured 44 calls in 39 files; the one more is `program_name.rs`, which item 123 added.
- The removal lists of `answer_argv_utf8.rs`, `argv_utf8.rs`, `closed_streams.rs` and `run_session_refusal.rs` in `shipmaster-cli` gain `"SHIPMASTER_SESSION",` after `"ORQ_SESSION",`.
- Why: once item 125 merges, sessions that `shipmaster` starts carry `SHIPMASTER_SESSION`. A test that removed only `ORQ_SESSION` would then be refused inside every later RED and GREEN session, and in the commit hook's run of the locked tests.
- Not changed: product code (nothing reads `SHIPMASTER_SESSION` yet), expectations, and `session_cuts.rs`' list, which holds names a session keeps, not names removed.

Checks: `cargo fmt`, clippy clean; the full suite passes (1,495 cases, 0 failed).
