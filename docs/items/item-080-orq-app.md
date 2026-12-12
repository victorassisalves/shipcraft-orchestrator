# Item 080: the application layer crate `orq-app` exists, builds the `orq-status`, `orq-pending`, `orq-error` and `orq-answer` documents byte for byte as today, holds the pending evidence reader, and the system clock moves to the journal adapter (plan A2, part 1 of 4)

Lane: behavior
Area: app, arch, cli, json, journal, pending, status, answer
Branch: item/080-orq-app

A new behavior of the workspace's interface, not a fix of shipped behavior; no command prints one byte more or less. ADR-012 decides "A new crate, `orq-app`, is the application layer", which holds "the port wiring", "the JSON views" and "the safety rules that do not depend on the entry point", so that the desktop app and the MCP server call the same code as `orq` (`docs/adr/adr-012.md`, Decision). Today `orq-cli` holds all of it: it builds the five v1 JSON documents (`status_json`, `crates/orq-cli/src/main.rs:1828`; `error_json`, `main.rs:1965`, through `refuse` and `usage_error`, `main.rs:1922` and 1946; `report_json`, `main.rs:1289`; `view_json`, `crates/orq-cli/src/pending.rs:183`; the `orq-answer` document inline in `crates/orq-cli/src/answer.rs:61-67`, all at 1ce31c3), implements the core's `Clock` and `WallClock` ports itself (`SystemClock`, `main.rs:93-111`) and the pending evidence port (`EvidenceFiles`, `pending.rs:20-83`). The whole move of ADR-012 is about 2,000 product lines, about 2,900 at 1.44x (Measured, fact 4), so it is split in four items (choice 2). This item, the first: it creates the crate and the blueprint's `app` layer, moves the builders of four of the five documents into `orq_app::json` without changing their output, moves `EvidenceFiles` into `orq-app`, and moves `SystemClock` into `orq-adapter-journal`, which already holds the same clock in private (`ThreadClock` and `system_now`, `crates/orq-adapter-journal/src/lib.rs:75-89` and 206). Item 085's golden files hold every byte (`crates/orq-cli/tests/fixtures/json-v1/`); 11 new cases call the new interface.

Status: draft by Claude for the RED; its pre-RED prototype and size gate ran at 1ce31c3 (Measured, facts 1 to 3). On 2026-12-11 Victor gave the orchestrating session full autonomy over the architecture items (ADR-011, ADR-012): it decides each open point with the recommended default and lists it. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the lane is behavior. The crate's public functions and the journal's `SystemClock` are new interface that a second entry point will call; the RED's cases call them and fail against their stubs (documents that are `Value::Null`, a clock that reads 0 and does not sleep), and a source guard fails against today's `orq-cli`. Not a fix: no `Fixes release:` line, `shipcraft red` without `--fix`.
- choice 2: the split, measured (facts 1 and 4). A first prototype that moved all five documents measured 668 product lines, 961.9 at 1.44x, before the docs, the crate's tests stub and the evidence reader; 32 lines under the 694-line gate is too thin to carry (item 079 kept 65). The `orq-report` document is also the one tied to a use case of its own (`orq report` reads `shipcraft report --json` and prints notices on stderr, `main.rs:1057-1097`). So this item moves four documents, the evidence reader and the clock (503 product lines measured, about 517 with the docs, about 745 at 1.44x), and the other three parts follow, each drafted after the one before it merges, since each starts from the code the one before leaves:
  - item 093: `RefusalCode` becomes an enum held by `Refusal`, with `why` and `next` held as fields rather than read back from the text (the evaluation's recommendation, item 082's `why()` and `next()` parse the text, `crates/orq-core/src/lib.rs:382-399`), and the safety rules of `orq run`, `orq queue` and `orq answer` move to `orq-app` (the `ORQ_SESSION` refusals through an `Environment` value, `--draft`, `--queue`, `--notify`, the discovery card gate and the item lock, in today's order). Its file is `docs/items/item-093-refusal-kinds-and-rules.md`, written with this one; about 555 product lines estimated, about 800 at 1.44x, with its own pre-RED size gate.
  - item 094: the read use cases `status`, `pending`, `answer` and `report` in `orq-app`, with their wiring (`queue_view`, `gather_queue`, `gather_projects`, `GitBaseFetch`, `main.rs:1435-1557`), the `orq-report` document, and `EvidenceFiles` made private to them. About 560 product lines estimated, about 805 at 1.44x.
  - item 095: the `run` and `queue` use cases with their wiring (`Settings`, `QueueRun`, `run_item`, `Checkout`, `GatheredFacts`, the queue loop's ports, `main.rs:467-625` and 1559-1735), a run handle the signal watcher calls (stop the sessions, end the open attempt, notify, and pick the interrupt refusal from item 079's `RunState`), the re-exports of the core types the entry names, the final blueprint (`entry` may depend on `app` and `support` only), `orq-cli`'s dev-dependencies, and the three things item 079 hands to "item 080" (L7 here): the choice of the interrupt refusal (079's choice 7), the `&str` `run` kept beside `run_events` when `Checkout` moves (079's L7), and the "no run-state statics, no progress-line parsing" guard carried to the `app` layer or to `orq-arch` (079's L8). About 650 product lines estimated, about 935 at 1.44x; its own size gate may split it again (the next free number then, 097 or later: 096 is item 081's second part).
  - Then item 081 (a cancellable run, no `process::exit` outside `main`), as ADR-012 plans.
- choice 3: the number of each part. `080b` cannot load: the locked `repository_items_keep_loading_with_cards` parses each item id as a number (`crates/orq-adapter-item-files/tests/item_card.rs:213-224`; item 079 choice 12). 092 is promised to item 079's fallback split (its choice 2); 087 to 089 and up are taken by the architecture plan (refusal codes for `run` and `queue`, the core's `lib.rs` split, the concept comments and the test kit); 090 and 091 are taken. So the parts are 093, 094 and 095, free in `docs/items` at 1ce31c3.
- choice 4: the blueprint in two steps. ADR-012's "Blueprint change" gives the end state (`app` may depend on `core`, `adapters` and `support`, with `external` only serialization crates; `entry` only on `app` and `support`) and says the PR that creates the crate edits the file. That PR is this one, but `orq-cli` still wires the adapters until item 095, so this item adds the `app` layer in its final form and adds `app` to `entry`'s list, keeping `core`, `adapters` and `support` there; item 095 removes them. The exact text is in Behavior. A dated amendment to ADR-012 records the split, the two steps and choices 5 to 7; the orchestrating session commits it on main before the RED (Process, Appendix A), as items 078 and 082 had theirs committed before their REDs.
- choice 5: `refuse` and `usage_error` stay in `orq-cli`; their documents move. ADR-012 says a use case "never reads argv, prints or exits", and both functions print and return an exit code. The amendment `adr-012-amendment-json-errors.md` says item 080 "moves `refuse`, the usage document and the two document builders into `orq-app`"; this item reads it as the part that builds a document: `orq_app::json::refusal_document` and `usage_document` return the `orq-error` value, and `orq-cli`'s `refuse` and `usage_error` keep their signatures and print it. A second entry point calls the same two builders. Open decision (d).
- choice 6: `EvidenceFiles` goes to `orq-app`, not to an adapter crate. ADR-012 says it "goes to an adapter crate; item 080 names which", but it composes two adapters (`GitCli::common_dir` and `ItemFiles::load`, `pending.rs:72-79`) with plain file reads, and item 074 forbids an adapter that uses another adapter (`docs/architecture.md`, Rules). Composition is the application layer's (ADR-012: "`Checkout`, `GitBaseFetch` and `GatheredFacts` are composition. They move to `orq-app` with the wiring"). It is public here because `orq-cli`'s `orq pending` and `orq answer` still build their views; item 094's use cases make it private. Open decision (b).
- choice 7: `SystemClock` goes to `orq-adapter-journal`, as `orq_adapter_journal::SystemClock`. The journal already has a private `ThreadClock` (the `Clock` its `acquire` sleeps on, item 035) and a private `system_now` whose comment says it reads the clock "as the CLI's clock reads it" (item 065). The moved `SystemClock` replaces `ThreadClock` and its `now` calls `system_now`: one clock, in one crate, with the same readings. A crate of its own (`orq-adapter-clock`) would hold 20 lines and repeat `system_now`. Open decision (c).
- choice 8: the crate. `crates/orq-app`, library `orq_app`, `publish` from the workspace (false); dependencies `orq-core`, `orq-adapter-git`, `orq-adapter-item-files` (the evidence reader) and `serde_json`; dev-dependency `serde_json`. Its root holds item 075's block, which item 084's `every_crate_root_holds_the_panic_block` requires of every crate of the blueprint, and a second `forbid` of `clippy::print_stdout`, `clippy::print_stderr` and `clippy::dbg_macro` (the application layer returns values; only an entry point writes). The `app` layer's `external` is `["serde_json"]` (ADR-012: "only serialization crates").
- choice 9: the tests build each document from core values, with no files and no binary: an empty queue spec (`QueueSpec::new`, `status_view`, `pending_view` with a fake evidence reader), a refusal and a usage line, and two answers. They pin the new interface and the schema of each document; item 085's golden files keep pinning every byte through the binary, as its amendment says, and this item writes no snapshot test of its own (`docs/adr/adr-012-amendment-json-snapshots.md`).
- choice 10: the guard. One case reads `crates/orq-cli/src` and fails while a file there names one of the four schema constants (`STATUS_SCHEMA`, `PENDING_SCHEMA`, `ERROR_SCHEMA`, `ANSWER_SCHEMA`) or implements `PendingEvidence` or `WallClock`. It follows item 079's source guards in `crates/orq-cli/tests/run_state_source.rs`. Item 094 extends the same idea to `orq-report`; item 095 moves the rule to `orq-arch` with the final blueprint.
- choice 11: re-exports wait. ADR-012 says `orq-app` re-exports the core types an entry point names, such as `Refusal`. While `entry` may still depend on the core (choice 4), a re-export changes nothing, so item 095, which removes that dependency, adds them.
- choice 12: the order. After item 079, before item 093. This item needs no code of items 078 or 079 (the documents read `Refusal::code()` as text, and the clock is not a run path), but the plan runs 078, then 079, then this item, and item 079's Area `*` runs it alone anyway. The RED re-checks what 078 and 079 moved (Process).

Open decisions for Victor (the orchestrating session took them as above; each is raised in the PR):
- (a) choice 2: four items (080, 093, 094, 095), each under the 1,000-line rule, against one PR of about 2,900 lines at 1.44x.
- (b) choice 6: `EvidenceFiles` in `orq-app`, against splitting it into a file reader in an adapter and the composition in `orq-app`.
- (c) choice 7: `SystemClock` in `orq-adapter-journal`, against a new `orq-adapter-clock` crate.
- (d) choice 5: printing and exit codes stay in the entry point, against a typed reply (`stdout`, `stderr`, exit code) that `orq-app` would return.
- (e) ADR-012's open question: `orq-app` stays internal to the workspace (`publish = false`), with no semantic versioning, until a second repository depends on it.

The file is `docs/items/item-080-orq-app.md`, so the branch is `item/080-orq-app`. Run it with plain `orq run`, or a queue entry without `--draft`, from main once item 079 has merged and the amendment of Appendix A is on main.

Sources:
- AGENTS.md (the Shipcraft block; format and lint), `.shipcraft/briefs/red.md` and `green.md`.
- ADR-012 (`docs/adr/adr-012.md`, Decision, Blueprint change, Consequences, Open questions) and its two amendments (`adr-012-amendment-json-errors.md`: item 080 moves `refuse`, the usage document and the document builders; `adr-012-amendment-json-snapshots.md`: item 085's golden files guard the move, and item 080 writes no snapshot test); ADR-004 (one command interface); ADR-011 and its amendments (the support layer, `cfg` only there).
- `docs/architecture.md` and `architecture/blueprint.toml`; items 074 (layers; no adapter uses another; tests outside `src`), 075 and 084 (item 075's block in every crate root, a new crate's included), 085 (the five golden files, byte for byte), 091 (no OS-specific code outside `orq-platform`; `orq-app` uses none), 082 (`refuse`, `usage_error`, the `orq-error` and `orq-answer` documents, its L11 hand-off to this item), 079 (its choice 7, L7 and L8, which item 095 takes; L7 here), 078 (`refusal_code::COMMAND_DEADLINE`), 053 and 066 (the evidence reader), 035 and 065 (the journal's clock).
- Code read at 1ce31c3 (main after item 091 and the docs of items 078 and 079): `crates/orq-cli/src/main.rs` (lines 1-111, 1397-1452, 1737-2020), `pending.rs`, `answer.rs`, `argv.rs`; `crates/orq-adapter-journal/src/lib.rs` (lines 60-92, 200-212); `crates/orq-core/src/lib.rs` (lines 295-450, `Refusal`); the locked tests `crates/orq-cli/tests/closed_streams.rs:309-327`, `json_snapshots.rs`, `crates/orq-arch/tests/blueprint.rs`, `crate_roots.rs`, `os_specific.rs` and `crates/orq-adapter-item-files/tests/item_card.rs:202-239`. Items 078 and 079 run first and move lines of `main.rs`; every anchor here is named by its text as well as its line, and the RED and the GREEN find it by its text.

## Discovery card

- Problem:
  - `orq-cli` builds every JSON document an outside reader depends on, and implements two of the core's ports itself, so the desktop app and the MCP server of ADR-012 would each copy them, and three copies drift. There is no `orq-app` crate yet for them to call.
- Success signal:
  - `orq_app::json` builds the `orq-error` document of a refusal and of a usage line, the `orq-status` and `orq-pending` documents of a queue, and the `orq-answer` document of an answer (criteria 1 to 8);
  - `orq_adapter_journal::SystemClock` reads the wall clock and sleeps the thread (criteria 9 and 10);
  - no file of `crates/orq-cli/src` names a moved document's schema or implements `PendingEvidence` or `WallClock` (criterion 11);
  - every locked case passes unchanged, among them item 085's five golden files byte for byte, item 084's crate roots with the new root, item 074's blueprint with the new layer, and item 091's OS-specific scan over the new crate.
- Out of this item:
  - the `orq-report` document and the read use cases (item 094); `RefusalCode`, `why` and `next` as fields, and the safety rules (item 093); the `run` and `queue` use cases, the signal watcher's run handle, the re-exports and the final blueprint (item 095); a cancellable run (item 081); a typed reply instead of printing in the entry (open decision (d)).
- Process:
  - Before the RED, the orchestrating session commits the ADR-012 amendment of Appendix A as `docs/adr/adr-012-amendment-app-split.md`, with its row in `docs/README.md`'s table of decisions after the json-snapshots row, in a `docs:` commit on main (as item 078's amendment was). Before committing it, the orchestrating session checks on main after item 079 that each sentence the amendment quotes as replaced still reads as quoted in `docs/adr/adr-012.md` and the two earlier amendments (item 079 only drops "planned " from the Decision's `RunEvent` item, which the amendment does not quote), and fixes the quote first if one differs. The RED stops and reports if that file is missing or lacks the line `Implementation at main: not implemented; items 080, 093, 094 and 095 are planned.`
  - The RED starts from main after items 078 and 079 have merged (choice 12). It checks, each by its text, that these exist and read as at 1ce31c3: in `crates/orq-cli/src/main.rs`, the functions `areas_json`, `row_json`, `item_status_json`, `slot_json`, `status_json`, `refuse`, `usage_error`, `error_json`, `show_json` and the struct `SystemClock` with its `Clock` and `WallClock` impls; in `pending.rs`, `read_failed`, `EvidenceFiles` and its `PendingEvidence` impl, `path_json`, `entry_json`, `answer_json` and `view_json`; in `answer.rs`, the `show_json(&json!({ "schema": ANSWER_SCHEMA, … }))` call; in `crates/orq-adapter-journal/src/lib.rs`, `ThreadClock` (`clock: Arc::new(ThreadClock)` in `Default`) and `system_now`. It runs criterion 11's scan on `crates/orq-cli/src` with no limit on the output and stops and reports unless it names exactly `STATUS_SCHEMA` (`main.rs`, the import and `status_json`), `ERROR_SCHEMA` (`error_json`), `PENDING_SCHEMA` (`pending.rs`, the import and `view_json`), `ANSWER_SCHEMA` (`answer.rs`, the import and the document), `impl PendingEvidence` (`pending.rs`) and `impl WallClock` (`main.rs`), as at 1ce31c3 (9 lines, fact 2). What 078 and 079 move, re-checked: item 078 changes no file of `crates/orq-cli/src` (its Behavior) and adds `refusal_code::COMMAND_DEADLINE`, which `refusal_document` prints as text like any code, so no criterion changes; item 079 removes six statics and nine parser functions from `main.rs` and rewrites the end of its module comment (lines 10-11 at 1ce31c3, rewrapped by hand), where the last of this item's Docs edits sits, so the RED and the GREEN find each of those words across line breaks; and it adds `crates/orq-cli/tests/run_state_source.rs`, whose two scans this item's moves do not hit (they add no `static`, no `strip_prefix("orq: ` and no `starts_with("orq: `). If an anchor is gone or differs, it stops and reports. It takes the workspace's test count after 078 and 079 as the RED baseline (fact 3's numbers are before them).
  - The RED adds: the blueprint change of Behavior; `crates/orq-app/Cargo.toml` with `orq-core` and `serde_json` only (the two adapters come with the GREEN's evidence reader) and the dev-dependency `serde_json`; `crates/orq-app/src/lib.rs` in its final form but for `mod evidence;` and `pub use evidence::EvidenceFiles;`; `crates/orq-app/src/json.rs` with the five functions of the Frozen interface, each returning `Value::Null` (unused parameters with a leading `_`); and in `crates/orq-adapter-journal/src/lib.rs` a `pub struct SystemClock` whose `sleep` does nothing and whose `now` is `Timestamp::from_unix_millis(0)`, beside the untouched `ThreadClock` (with `WallClock` added to the `orq_core` import). It writes `crates/orq-app/tests/documents.rs` (criteria 1 to 8), `crates/orq-adapter-journal/tests/system_clock.rs` (criteria 9 and 10) and `crates/orq-cli/tests/app_documents_source.rs` (criterion 11), and lets `cargo build` add `orq-app` to `Cargo.lock`. It changes no other file. At RED, criteria 1 to 11 fail and every locked case passes (fact 2). Otherwise it stops and reports.
  - The RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`, then `shipcraft red` (no `--fix`), and commits the tests, the stubs, the blueprint, `Cargo.lock` and the lock in one commit, `test: RED for item 080`.
  - The GREEN moves the code (Behavior), adds `orq-adapter-git` and `orq-adapter-item-files` to `orq-app`'s manifest and `orq-app` to `orq-cli`'s, updates `Cargo.lock` with one build without `--locked` (3 more lock lines, fact 1), edits the docs, runs `cargo fmt`, clippy and the affected tests with `--locked`: `cargo test -p orq-app -p orq-adapter-journal -p orq-arch --locked`, and `cargo test -p orq-cli --locked` whole (the clock is read by every `orq run` and `orq queue` path, and the documents by `json_snapshots`, `json_errors`, `answer`, `answer_json`, `pending`, `pending_evidence`, the `status*` files, `argv_utf8` and `closed_streams`). Before committing it records `git diff --no-renames --numstat` without tests (for the PR body); if the added product lines times 1.44 exceed 1,000 (above 694 raw lines), it stops with no commit and reports. Otherwise it makes one commit.
  - After the merge, the orchestrating session records ADR-012's amendment and its "Implementation at main" change in Hands-off, the source of truth for ADRs (ADR-010), and drafts item 094 from the merged code (item 093's file is drafted already and re-checks this item's result).

## Measured for this item

Every fact below was measured at 1ce31c3 (main after item 091 and the docs of items 078 and 079; neither item has merged) in a scratch clone with its own target folder, deleted afterwards, with the pinned toolchain on macOS.

1. The GREEN prototype (Behavior without the docs edits; the code moved by a script that cuts whole functions, then `cargo fix` for the imports and `cargo fmt`). `git diff --no-renames --numstat` without tests: `crates/orq-app/src/json.rs` 321 (new), `crates/orq-app/src/evidence.rs` 76 (new), `crates/orq-app/src/lib.rs` 25 (new), `crates/orq-app/Cargo.toml` 18 (new), `crates/orq-adapter-journal/src/lib.rs` 14 added and 5 removed, `crates/orq-cli/src/main.rs` 16 added and 252 removed, `pending.rs` 5 and 146, `answer.rs` 6 and 13, `crates/orq-cli/Cargo.toml` 1, `architecture/blueprint.toml` 10 and 2, `Cargo.lock` 11: 503 added, 418 removed; 503 x 1.44 = 724.3. `cargo fmt --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` clean. Criteria 1 to 11 pass against it. The locked cases run on it pass: `orq-arch` whole (among them `every_crate_follows_the_blueprint`, `every_crate_root_holds_the_panic_block` and `only_the_support_layer_holds_os_specific_code`, over the new crate), `orq-adapter-journal` whole, and in `orq-cli` `json_snapshots` (the five golden files, byte for byte), `json_errors`, `answer`, `answer_json`, `pending`, `pending_evidence`, `status`, `argv_utf8` and `closed_streams`. Fact 3 gives the whole workspace.
2. The RED state, built from 1ce31c3 as Process says (no GREEN code): 79 product lines (`orq-app` 58: `Cargo.toml` 16, `lib.rs` 22, the `json.rs` stub 20; the journal stub 12 added and 1 changed; the blueprint 10 and 2; `Cargo.lock` 8). `cargo fmt --check` and clippy clean. Criteria 1 to 8 fail (each document is `null`), 9 and 10 fail (the clock reads 0; it does not sleep), and 11 fails naming 9 lines: `pending.rs` 8 and 185 (`PENDING_SCHEMA`), 31 (`impl PendingEvidence`), `answer.rs` 9 and 62 (`ANSWER_SCHEMA`), `main.rs` 53 and 1898 (`STATUS_SCHEMA`), 1975 (`ERROR_SCHEMA`) and 101 (`impl WallClock`). `orq-arch` and `orq-adapter-journal` pass whole: the stub crate meets the blueprint, the crate roots and the OS-specific scan. The other locked cases were not run on the RED state; that they pass is derived: the RED changes no source of `orq-core` or `orq-cli`, and in the journal it only adds a type beside the untouched `ThreadClock`.
3. The whole workspace on the GREEN prototype with the three test files: `env -u ORQ_SESSION cargo test --workspace --locked --no-fail-fast`, run when the one-minute load was below 10: 1,210 tests passed, 0 failed (before items 078 and 079, whose cases come on top).
4. The size of the whole of ADR-012's move, for the split (choice 2). A first prototype at 1ce31c3 moved all five documents and nothing else: 668 product lines (`json.rs` 593), 961.9 at 1.44x. The parts not prototyped, counted from the functions that move at 1ce31c3 (`grep -n '^fn '` boundaries of `main.rs`, `pending.rs` and `answer.rs`), with the cost of the new types and calls estimated: the refusal enum about 150 lines and the safety rules about 405 (item 093, about 555); the `orq-report` document 272 lines and the read use cases with their wiring about 290 (item 094, about 560); the `run` and `queue` use cases, the wiring, the run handle, the re-exports, the blueprint and the manifests about 650 (item 095). With this item's 517: about 2,280 lines, about 3,280 at 1.44x, or about 2,000 and 2,900 if item 079 has already removed the parser and the six statics, which the prototype on 1ce31c3 still carried. Each part has its own size gate before its RED.

## Behavior

### `orq-app` (`crates/orq-app`, new)

- `Cargo.toml`: package `orq-app`, version `0.0.0`, `edition`, `rust-version` and `publish` from the workspace; dependencies `orq-core`, `orq-adapter-git`, `orq-adapter-item-files` (paths `../orq-core` and so on) and `serde_json = "1"`; dev-dependency `serde_json = "1"`; `[lints] workspace = true`.
- `src/lib.rs`: a module comment that names the crate as ADR-012's application layer, says what it holds today and what items 093 to 095 add, and that it never reads argv, prints or exits; then the two `forbid` blocks of choice 8 (the print block with `reason = "the application layer returns values; only an entry point writes (ADR-012)"`, then item 075's block exactly as in every crate root); then `mod evidence; pub mod json; pub use evidence::EvidenceFiles;`.
- `src/json.rs`: `refusal_document` is the body of today's `refuse` under `--json` (the `args` map, then `error_json`); `usage_document` is the body of today's `usage_error` under `--json` (`what` is the line without `orq: usage: `, or the whole line when it does not start with it); `answer_document` is the object `answer.rs` builds today (`schema` `ANSWER_SCHEMA`, `version` `ANSWER_VERSION`, `file` the view's file, `answer`, `text`); `status_document` is `status_json` and `pending_document` is `view_json`, each moved with the private helpers they call (`areas_json`, `row_json`, `item_status_json`, `slot_json`, `error_json`, `path_json`, `entry_json`, `answer_json`), with no change to a key, a value or the order of keys. Every function returns a `serde_json::Value` and prints nothing.
- `src/evidence.rs`: `EvidenceFiles` and `read_failed`, moved from `pending.rs` with their imports, `EvidenceFiles` now `pub`. No line of its body changes.

### `orq-adapter-journal` (`crates/orq-adapter-journal/src/lib.rs`)

- `ThreadClock` becomes `pub struct SystemClock`, with the doc comment of the `Clock` and `WallClock` ports of the system, and gains `impl WallClock for SystemClock { fn now(&self) -> Timestamp { system_now() } }`. `JournalFiles::default` uses `Arc::new(SystemClock)`. `system_now` does not change. `WallClock` joins the `orq_core` import.

### `orq-cli` (`crates/orq-cli`)

- `Cargo.toml` gains `orq-app = { path = "../orq-app" }`. No dependency leaves before item 095.
- `main.rs`: `SystemClock` and its two impls go, and `orq_adapter_journal::SystemClock` is imported where they were used; `status_json` and its helpers and `error_json` go; `status` prints `orq_app::json::status_document`; `refuse` and `usage_error` keep their signatures, texts and exit codes, and under `--json` show `orq_app::json::refusal_document(command, refusal)` and `usage_document(command, line)`. `show_json` stays (it prints).
- `pending.rs` keeps the `orq pending` command (`pending`, `usage`, `PENDING_USAGE`; item 063's `closed_streams.rs` reads this file by name) and prints `orq_app::json::pending_document`; `read_failed`, `EvidenceFiles` and the four builders go; `pending_view` takes `&orq_app::EvidenceFiles`.
- `answer.rs` shows `orq_app::json::answer_document(&pending, &answer, &text)` under `--json`, reads `orq_adapter_journal::SystemClock.now()` and passes `&orq_app::EvidenceFiles`.
- No text, exit code or stream of any command changes.

### The blueprint (`architecture/blueprint.toml`, written by the RED)

Between `[layers.adapters]` and `[layers.entry]`, the new layer, and `entry`'s comment and list changed, exactly:

```toml
[layers.app]
# The application layer (ADR-012): what every entry point shares. It never reads argv,
# prints or exits.
crates = ["orq-app"]
may_depend_on = ["core", "adapters", "support"]
external = ["serde_json"]

[layers.entry]
# Command line, board and MCP server: thin translations to the core's commands. Until item
# 095, `orq-cli` also reaches the core and the adapters directly (ADR-012).
crates = ["orq-cli"]
may_depend_on = ["app", "core", "adapters", "support"]
```

### Docs (in the GREEN commit)

- `crates/orq-cli/src/main.rs`'s module comment: in "implements some ports itself (`SystemClock`, `Checkout`, `GitBaseFetch`, `GatheredFacts`, `SignalStop`)", `` `SystemClock`, `` goes; "builds the `orq-status`, `orq-report` and `orq-error` documents" becomes "builds the `orq-report` document (`orq-app` builds the others, item 080)"; the sentence "ADR-012 plans to move the wiring, the documents and the rules to `orq-app`." (item 079 rewrites the sentence before it and rewraps both by hand, its Docs) becomes "ADR-012 moves the wiring, the `orq-report` document and the rules to `orq-app` in items 093 to 095." The GREEN wraps the comment by hand under 100 columns (`cargo fmt` does not rewrap `//!`) and keeps item 063's print block the first thing after it (`closed_streams.rs:309-327`). Each is found by its words, read across line breaks and `//! ` prefixes; if the words differ, the GREEN stops and reports.
- `docs/architecture.md`, `## Layers`: the table gains, between `adapters` and `entry`, the row `` | app | `orq-app` | core, adapters, support | The JSON documents the entry points print and the composition they share (ADR-012, item 080; the use cases, the wiring and the safety rules follow in items 093 to 095) | ``; `entry`'s "May depend on" cell becomes `app, core, adapters, support (only app and support from item 095)`. `### Planned layers`: the paragraph "One layer is decided but not built. …" becomes "One layer is built in part. `orq-app` exists since item 080 (ADR-012 and its amendments).", the table's row keeps its columns with "Planned in" `items 093, 094, 095 and 081` and "What changes" starting "The use cases (run, queue, status, pending, answer, report), the port wiring, the `orq-report` document and the safety rules move out of `orq-cli`.", and the paragraph "Until item 080, `entry` may depend on …" becomes "Until item 095, `entry` may depend on `app`, `core`, `adapters` and `support`, and `orq-cli` holds work ADR-012 moves: it builds the adapters for each command, implements some ports itself (for example `Checkout` and `GatheredFacts`), builds the `orq-report` document and checks the `ORQ_SESSION`, `--notify` and `--queue` refusals."
- `docs/adr/adr-012.md`, the "Implementation at main" line: after item 079 it reads "… There is no `orq-app` crate or `app` layer yet; items 080 and 081 are planned. …" (item 079's Docs). That sentence becomes "Item 080 created the `orq-app` crate and the `app` layer, with the `orq-status`, `orq-pending`, `orq-error` and `orq-answer` documents and the pending evidence reader; items 093, 094, 095 and 081 are planned (`adr-012-amendment-app-split.md`)." The amendment's own "Implementation at main" line becomes "Implementation at main: partly implemented by item 080; items 093, 094 and 095 are planned." If either text differs, the GREEN stops and reports.

## Frozen interface

New crate `orq-app` (library `orq_app`):

```rust
// crates/orq-app/src/lib.rs
pub mod json;
pub use evidence::EvidenceFiles;

// crates/orq-app/src/json.rs (`Value` is `serde_json::Value`)
/// The `orq-error` document of `refusal`, refused by `command` (item 082).
pub fn refusal_document(command: &str, refusal: &orq_core::Refusal) -> Value;
/// The `orq-error` document with code `usage` for the usage `line` of `command` (item 082).
pub fn usage_document(command: &str, line: &str) -> Value;
/// The `orq-status` document (item 028).
pub fn status_document(spec: &orq_core::QueueSpec, view: &orq_core::StatusView) -> Value;
/// The `orq-pending` document (item 053).
pub fn pending_document(view: &orq_core::PendingView) -> Value;
/// The `orq-answer` document: `answer`, written for `view`'s queue file, and its `text` (item 082).
pub fn answer_document(view: &orq_core::PendingView, answer: &orq_core::PendingAnswer, text: &str)
    -> Value;

// crates/orq-app/src/evidence.rs
/// The evidence reader of `orq pending` and `orq answer` (items 053 and 066).
pub struct EvidenceFiles;
impl orq_core::PendingEvidence for EvidenceFiles;
```

New in `orq-adapter-journal`:

```rust
/// The `Clock` and `WallClock` ports of the system.
pub struct SystemClock;
impl orq_core::Clock for SystemClock;     // sleeps the thread
impl orq_core::WallClock for SystemClock; // the system clock as Unix milliseconds, 0 before 1970
```

Unchanged: every text, stream and exit code of `orq`; the five v1 documents byte for byte; `orq-cli`'s `refuse(command: &str, json: bool, refusal: &Refusal) -> ExitCode` and `usage_error(command: &str, json: bool, line: &str) -> ExitCode` (item 082), which no test calls. The tests call the five functions of `orq_app::json` and `orq_adapter_journal::SystemClock`; criterion 11 calls nothing and reads source files. `EvidenceFiles` is called by `orq-cli` only; its name is fixed here for item 094.

## Acceptance criteria (countable)

Criteria 1 to 8 are `#[test]` functions in `crates/orq-app/tests/documents.rs` (a new file), with the name given. Helpers: `FILE` = `/work/queue.toml`, `AT` = `2026-01-05T11:00:00.000Z`, `ROW` = `2026-01-05T10:05:00.000Z`, `t(text)` = `Timestamp::parse(text).unwrap()`; `spec()` = `QueueSpec::new(Path::new(FILE), &[], &[], QueueLimits::new(1, 2, 1), &[])`; `NoEvidence`, a `PendingEvidence` whose `modified` and `item_file` are `None`, `head_text` and `tail_text` `Ok(None)`, `common_dir(p)` `Ok(p.join(".git"))` and `is_file` false; `empty_pending()` = `pending_view(&spec(), &status_view(&spec(), &[], &[], &[]), &NoEvidence, Path::new("orq"))`. Each compares with `serde_json::json!` values.

1. `a_refusal_is_the_orq_error_document`: `refusal_document("status", r)` with `r` = `Refusal::new("orq", "queue file q.toml cannot be read", "y", "n").with_code(refusal_code::QUEUE_FILE_MISSING).with_arg(refusal_arg::FILE, "q.toml")` equals `{"schema": "orq-error", "version": 1, "command": "status", "code": "queue_file_missing", "by": "orq", "what": "queue file q.toml cannot be read", "why": "y", "next": "n", "text": "orq refused: queue file q.toml cannot be read\nWhy: y\nNext: n", "lines": [the three lines], "args": {"file": "q.toml"}}`. Fails at RED: `null`.
2. `a_tool_refusal_keeps_every_line`: with `text` = `shipcraft refused: x\nWhy: a\nb\nNext: c\nd`, `refusal_document("report", &Refusal::verbatim(text).unwrap())` equals `{"schema": "orq-error", "version": 1, "command": "report", "code": "refused", "by": "shipcraft", "what": "x", "why": "a", "next": "c", "text": text, "lines": ["shipcraft refused: x", "Why: a", "b", "Next: c", "d"], "args": {}}`. Fails at RED.
3. `a_usage_line_is_the_usage_document`: `usage_document("pending", "orq: usage: orq pending <file> [--json]")` equals `{"schema": "orq-error", "version": 1, "command": "pending", "code": "usage", "by": "orq", "what": "orq pending <file> [--json]", "why": "", "next": "", "text": <the line>, "lines": [<the line>], "args": {}}`. Fails at RED.
4. `a_usage_line_without_the_prefix_is_its_own_what`: `usage_document("status", "usage: orq status <file>")` has `what` and `text` both `usage: orq status <file>`. Fails at RED.
5. `an_empty_queue_is_an_orq_status_document`: `status_document(&spec(), &status_view(&spec(), &[], &[], &[]))` equals `{"schema": "orq-status", "version": 1, "file": FILE, "limits": {"wip": {"used": 0, "allowed": 1}, "sessions": {"used": 0, "allowed": 2}, "runners": {"used": 0, "allowed": 1}}, "projects": [], "slots": {"sessions": [], "runners": []}, "entries": [], "item_locks_error": null}`. Fails at RED.
6. `an_empty_queue_is_an_orq_pending_document`: `pending_document(&empty_pending())` equals `{"schema": "orq-pending", "version": 1, "file": FILE, "count": 0, "held": 0, "entries": []}`. Fails at RED.
7. `an_answer_is_the_orq_answer_document`: `answer_document(&empty_pending(), &PendingAnswer::new("p1/002", Some(t(ROW)), PendingChoice::Retry, t(AT)), "orq: answered p1/002: retry")` equals `{"schema": "orq-answer", "version": 1, "file": FILE, "answer": {"id": "p1/002", "choice": "retry", "at_row": ROW, "at": AT}, "text": "orq: answered p1/002: retry"}`. Fails at RED.
8. `an_answer_with_no_row_has_a_null_at_row`: with `PendingAnswer::new("p1/002", None, PendingChoice::Hold, t(AT))` and text `t`, the document's `answer` is `{"id": "p1/002", "choice": "hold", "at_row": null, "at": AT}`. Fails at RED.

Criteria 9 and 10 are `#[test]` functions in `crates/orq-adapter-journal/tests/system_clock.rs` (a new file). Helper: `millis()`, `SystemTime::now()` since `UNIX_EPOCH` in milliseconds.

9. `the_system_clock_reads_the_wall_clock`: `Timestamp::from_unix_millis(millis())` read before and after `SystemClock.now()` bound it: `before <= now <= after`. Fails at RED: 0.
10. `the_system_clock_sleeps_the_thread`: `SystemClock.sleep(50 ms)` takes at least 50 ms by `Instant`. Fails at RED: it returns at once.

Criterion 11 is a `#[test]` function in `crates/orq-cli/tests/app_documents_source.rs` (a new file). Helper: each `.rs` file under `crates/orq-cli/src`, found from `env!("CARGO_MANIFEST_DIR")` and read recursively as text (no shell, no OS-specific path); it asserts that `main.rs` is among them, and no count, so items 094 and 095 can move files out of `orq-cli` without changing it.

11. `orq_cli_builds_no_moved_document`: no line of any file contains `STATUS_SCHEMA`, `PENDING_SCHEMA`, `ERROR_SCHEMA`, `ANSWER_SCHEMA`, `impl PendingEvidence` or `impl WallClock`. A failure message names each file, line and text. Fails at RED: the 9 lines of fact 2.

### Locked cases changed in place

None.

### Locked cases the change could affect

None is expected to fail (facts 1 and 3). The ones that hold this change:
- item 085's `crates/orq-cli/tests/json_snapshots.rs`: the five golden files byte for byte, four of them through the moved builders; item 082's `json_errors.rs`, `answer_json.rs` and `argv_utf8.rs` (the `orq-error` document of every refusal and usage error under `--json`), `answer.rs`, `pending.rs`, `pending_evidence.rs` (the moved evidence reader), `status.rs` and the other `status_*.rs` files;
- `crates/orq-cli/tests/closed_streams.rs:309-327` (`print_macros_are_forbidden_in_the_binary`): it reads `main.rs` and `pending.rs` by name, so `pending.rs` stays, and checks that item 063's block is first after the module comment;
- `orq-arch`: item 074's `every_crate_follows_the_blueprint` (the new layer, `orq-app`'s dependencies within `core`, `adapters` and `external`, `orq-cli`'s on `app`), item 084's `every_crate_root_holds_the_panic_block` (the new root), item 091's `only_the_support_layer_holds_os_specific_code` (`orq-app` uses no `std::os`, `libc`, `"/bin/` or `"/tmp`), item 074's tests-outside-`src` and core purity rules;
- `orq-adapter-journal`'s cases of the run lock's wait (item 035), which sleep on the clock that `SystemClock` replaces, and every `orq run` and `orq queue` case that reads the wall clock through the binary (the merge wait, the item lock's `since`, `orq answer`'s `at`);
- item 079's `crates/orq-cli/tests/run_state_source.rs` (on main when this item runs): no `static`, once type or progress parse is added to `orq-cli`;
- this file loads (`cargo test -p orq-adapter-item-files --locked`, checked at 1ce31c3 in a clean scratch clone with only this file and item 093's added).

Which case covers which boundary: the `orq-error` document of an orq refusal with a code and an argument, 1, and of a tool's refusal of more than three lines with no code, 2; a usage line with and without its prefix, 3 and 4; the two queue documents, 5 and 6, on an empty queue (the golden files hold a full one); the answer document with and without the answered row, 7 and 8; the clock's reading and its sleep, 9 and 10; the moved code leaving `orq-cli`, 11; every byte the binary prints, the locked cases above.

## Limits and open points for later items (not tested here)

- L1: `orq-report`'s builder (`report_json` and its helpers, `main.rs:1103-1373`) stays in `orq-cli` until item 094 (choice 2). Criterion 11 does not name it.
- L2: `EvidenceFiles` is public in `orq-app` until item 094's use cases own it (choice 6).
- L3: until item 095, `entry` may still depend on `core` and `adapters` (choice 4), so `orq-arch` does not stop new wiring in `orq-cli`; review does, and criterion 11 holds what moved here.
- L4: criterion 11 reads names. A document built in `orq-cli` under another name passes it; the golden files still hold its bytes, and item 095's guard in `orq-arch` takes over.
- L5: criteria 5 and 6 build documents of an empty queue only; the golden files of item 085 hold a queue with projects, slots, entries and evidence. A document test with full inputs in `orq-app` would repeat them (choice 9).
- L6: `orq-app`'s functions are reached by `orq-cli` and the tests only. The desktop app and the MCP server do not use it yet; how the desktop app uses it is out of ADR-012.
- L7: item 079 hands three things to "item 080" by name, and this item moves no run state, no `Checkout` and no choice of refusal, so all three are item 095's (choice 2, Appendix A): the choice of the interrupt refusal, which ADR-012 moves to `orq-app` (079's choice 7); keeping the `&str` `ItemCheckout::run` implemented beside `run_events` when `Checkout` moves, for the core's locked fakes and test files (079's L7); and the guard "no run-state statics, no progress-line parsing", which 079's `crates/orq-cli/tests/run_state_source.rs` holds for `crates/orq-cli/src` only and which item 095 carries to the `app` layer or to `orq-arch` (079's L8). Item 095 has no file yet, so this line and Appendix A are their record until it is drafted.

## Appendix A: the ADR-012 amendment committed before the RED

The orchestrating session commits this text as `docs/adr/adr-012-amendment-app-split.md`, and the row `` | `adr/adr-012-amendment-app-split.md` | Amendment: `orq-app` lands in four items, with the blueprint in two steps (items 080, 093, 094 and 095) | `` in `docs/README.md`'s table of decisions, after the json-snapshots row, in one `docs:` commit on main:

> # ADR-012 amendment: orq-app lands in four items, with the blueprint in two steps
>
> Date: 2026-12-12. Status: approved by the owner on 2026-12-12 (the architecture plan, delegated to the orchestrating session).
>
> Implementation at main: not implemented; items 080, 093, 094 and 095 are planned.
>
> ## Change to the Decision section
>
> These sentences are replaced by the items below:
>
> - in the Decision, "From item 080, `orq-app` holds that state for a run and picks the interrupt refusal from it.";
> - in the Decision, "`SystemClock` and `EvidenceFiles` leave `orq-cli`. Each goes to an adapter crate; item 080 names which.";
> - in the Decision, "The move is planned items 079 (typed events), 080 (the crate, with the wiring, views and rules) and 081 (a cancellable run with no `process::exit` outside `main`). Each keeps the size split of the process.";
> - in the Blueprint change, the item "The layer `entry` changes from `may_depend_on = ["core", "adapters"]` to `may_depend_on = ["app"]` plus ADR-011's support layer …", as to when it is done, and its sentence "`orq-app` re-exports the core types an entry point names, such as `Refusal`.", as to which item adds them;
> - in `adr-012-amendment-json-errors.md`, "Item 080 moves `refuse`, the usage document and the two document builders into `orq-app` without changing their output, and re-exports what the entry points need.";
> - in `adr-012-amendment-json-snapshots.md`, "Item 080 moves the builders into `orq-app` with that test passing and the golden files unchanged.", as to which item moves which builder.
>
> Every other item of the Decision, of its Blueprint change and of the two earlier amendments stays as it is.
>
> - The move is items 079 (typed events), 080, 093, 094 and 095, then 081. Each keeps the size split of the process. Item 080 creates the crate and the `app` layer, and moves the `orq-status`, `orq-pending`, `orq-error` and `orq-answer` documents and the pending evidence reader. Item 093 makes the refusal code an enum that `Refusal` holds, with `why` and `next` held as fields, and moves the safety rules. Item 094 moves the read use cases (status, pending, answer, report) and the `orq-report` document. Item 095 moves the `run` and `queue` use cases and their wiring, and gives the signal watcher a run handle.
> - The run state of item 079 moves to `orq-app` in item 095, not 080: from item 095, `orq-app` holds that state for a run and picks the interrupt refusal from it. What item 079 hands to "item 080" goes with it to item 095: the choice of the interrupt refusal (item 079, choice 7), keeping the `&str` `run` beside `run_events` when `Checkout` moves (its L7), and the rule "no run-state statics, no progress-line parsing" carried to the `app` layer or to `orq-arch` (its L8).
> - Item 080 moves the builders of the `orq-status`, `orq-pending`, `orq-error` and `orq-answer` documents; item 094 moves the `orq-report` builder. Both move them with item 085's snapshot test passing and the golden files unchanged.
> - The filter that drops answers dated after the clock goes with the read use cases in item 094, which read the answers, not with the safety rules of item 093.
> - The blueprint changes in two steps. Item 080 adds the `app` layer as the Blueprint change says and adds `app` to `entry`'s `may_depend_on`, which keeps `core`, `adapters` and `support`. Item 095 leaves `entry` with `app` and `support` only, adds the re-exports, and moves `orq-cli`'s uses of the core and the adapters in its tests to dev-dependencies.
> - `EvidenceFiles` goes to `orq-app`, not to an adapter crate: it composes the git and item file adapters, and no adapter uses another (item 074). `SystemClock` goes to `orq-adapter-journal`, which already held the same clock in private.
> - `refuse` and the usage error keep printing and choosing the exit code in the entry point; `orq-app` builds their `orq-error` document, because a use case never prints or exits. Item 095 adds the re-exports, when `entry` loses the core.
>
> ## Why
>
> The whole move is about 2,000 product lines, about 2,900 at the 1.44 overrun the process plans for, against its 1,000-line split rule (item 080, Measured). Each part leaves the workspace working and the five v1 documents byte for byte, so the desktop app notices none of them.

## Expected size

11 new test cases (criteria 1 to 11) and no locked case changed: 11, under the caps of 24 and 40. At RED, all 11 fail.

Product lines, from fact 1 (the GREEN prototype at 1ce31c3, after `cargo fmt`): 503 added (`orq-app` 440: `json.rs` 321, `evidence.rs` 76, `lib.rs` 25, `Cargo.toml` 18; the journal 14; `orq-cli` 28; the blueprint 10; `Cargo.lock` 11), plus about 14 lines of docs (the module comment 3, `docs/architecture.md` about 8, ADR-012 and its amendment 1 each, and a wrap): about 517, about 744 at 1.44x (517 x 1.44 = 744.5), under the 1,000-line split rule; the GREEN's size gate (Process) stops above 694 raw lines, a margin of about 177. Removed: 418 (`main.rs` 252, `pending.rs` 146). Tests: 244 lines (`documents.rs` 180, `system_clock.rs` 24, `app_documents_source.rs` 40), for information only.
