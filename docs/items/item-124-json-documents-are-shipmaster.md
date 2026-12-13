# Item 124: The JSON documents are named shipmaster

Lane: behavior
Area: app, arch, cli, json, status, pending, report, answer, watch
Branch: item/124-json-documents-are-shipmaster

This item is a new behavior. It is ADR-016's rename step R4 as the owner settled it on 2026-12-13: everything switches now, and each `shipmaster-*` document is a new schema at version 1. It does not fix shipped behavior, so it has no `Fixes release:` line and the RED runs `shipcraft red` without `--fix`. It is written against rename step R3 (the crates are `crates/shipmaster-*`) and item 123 (the command is `shipmaster` and names itself), and it assumes both are merged.

What changes:
- The six JSON documents' schema names become `shipmaster-status`, `shipmaster-pending`, `shipmaster-report`, `shipmaster-error`, `shipmaster-answer` and `shipmaster-watch`, each still version 1.
- The `"by"` of the program's own error documents (its refusals and its usage errors) becomes `"shipmaster"`. Item 123's mapping, which writes `"orq"` for `shipmaster`, is removed.
- The RED renames the ten golden files in `crates/shipmaster-cli/tests/fixtures/json-v1/` from `orq-*.json` to `shipmaster-*.json`. It edits their `schema` values and `orq-error.json`'s `"by"`, and updates the folder's README.
- The core constants (`STATUS_SCHEMA`, `PENDING_SCHEMA`, `ANSWER_SCHEMA`, `ERROR_SCHEMA`, `WATCH_SCHEMA`), the report document's schema literal and spec-04 follow.

Nothing else in the documents changes: no key, no type, no version and no other value. The expected text of the tests that name a schema or the program's own `"by"` reaches them through one definition that item 128 adds before this RED (choice 2).

Size: 3 new cases (1 of them a control) and 10 locked cases changed in place (their golden files). Another 34 locked cases change their expectations through item 128's definition, which this RED flips.

Status: draft by Claude, written on 2026-12-13 against `rename/r3-crates` at d22ce73. R3 has since merged on main as 3152a17 (#162), whose `crates`, `architecture`, `Cargo.toml` and `Cargo.lock` are identical to d22ce73's. Its pre-RED gate ran at d22ce73 (Measured, facts 7 to 11). The gate built the RED and GREEN states in a scratch clone of that branch, with their own target folder, deleted afterwards. Item 123 builds this item's base and is not merged yet, so the gate first applied item 123's end state as a prototype (fact 7). The GREEN measured 20 added product lines with the docs, 28.8 at 1.44x. Revised on 2026-12-13 after a read-only review (the key `orq_actions` given an owner, choice 11 and L7; the release timing in Process; the GREEN's two test commands; the ADR-016 Consequences line). The Frozen interface did not change, so the gate was not re-run.

The owner approved ADR-016's name on 2026-12-12 and the full switch, R4 included, on 2026-12-13. On 2026-12-11 the owner gave the orchestrating session full autonomy over the architecture items and the desktop app's contract, so it decides each open point with the recommended default and lists it. The orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the lane is behavior. Every `--json` document the binary prints changes its `schema` value, and the program's own error documents change their `"by"`. The desktop app reads both. This is not a fix of a shipped release.
- choice 2: the case cap (24) and item 128.
  - 44 locked cases expect a schema name or the program's own `"by"` (fact 3): the 10 golden cases and 34 others. With the 3 new cases that is 47, about twice the cap. A split by document does not work: one helper or one case often checks several documents (for example `json_errors.rs`' `error_document` and the `orq-status` table walk).
  - So this item follows item 123's split (item 126). Item 128 is mechanical and runs before this RED. It is the next free number after item 123's reserved 126 and 127.
  - In item 128, every test expectation, test helper and golden file name in which `orq` is the prefix of a schema name, or the `"by"` of the program's own error document, takes it from one definition. That definition is a `macro_rules!` macro (for example `json_name!()`) in the file that holds item 126's `me!()`. It still expands to `"orq"` and is usable in `concat!` (`concat!(json_name!(), "-status")`, `concat!("\"", json_name!(), "-error\"")`).
  - Item 128 covers the 34 cases of fact 3, including:
    - item 123's criterion 4;
    - the `"by"` mapping of item 123's two `error_document` helpers (`if r.by() == me!() { json_name!() } else { r.by() }`, the identity once both are `"shipmaster"`);
    - the golden file names in `json_snapshots.rs` and `watch_snapshots.rs`' `check` and `golden` calls;
    - `entry_layer.rs`' five schema needles, so they do not turn vacuous.
  - Item 128 changes no product code, no golden file and no case's meaning; every case passes before and after it.
  - Names that are not a schema name or the program's own `"by"` stay literal: a tool's `"by"` (`shipcraft`, `git`, `gh`), the `<orq>` placeholder, the key `orq_actions`, paths (`.orq`, `.git/orq/`) and test function names.
  - This RED flips that definition to `"shipmaster"` (one line). It renames and edits the golden files, which the definition cannot express: 10 cases changed in place (criteria 4 to 13). With the 3 new cases that makes 13, under 24 (open decision (a)).
- choice 3: no split for size. The GREEN adds 8 product code lines and 12 doc lines (fact 10): 20, which is 28.8 at 1.44x.
- choice 4: the title. "The JSON documents are named shipmaster" is 39 characters, 51 with its `# Item 124: ` prefix.
- choice 5: a new schema, not a renamed key. ADR-012 says a v1 document only gains keys, and item 085's README says a golden file is never part of a rename. Here the owner decided (ADR-016, R4) that each `shipmaster-*` document is a new schema at version 1, with exactly the keys, types and other values of its `orq-*` predecessor. So the versions stay `1`. The RED's README edit states this as a one-time decision of the owner and not a precedent for renaming a key (Behavior, RED).
- choice 6: `"by"`.
  - Item 082's rule holds unchanged: `by` is the word before ` refused:` on the text's first line, and `usage` documents are the program's own.
  - So `refusal_document` writes `refusal.by()` as it is, and `usage_document` writes `"shipmaster"`. Item 123's mapping in `error_json` is removed, and so is `usage_document`'s literal `"orq"`.
  - A tool's `by` (`shipcraft`, `git`, `gh`) is unchanged. A text read back verbatim that starts `orq refused:` still gives `"by": "orq"`: there is no mapping in either direction (criterion 2).
- choice 7: no `REPORT_SCHEMA` constant. The `orq-report` document has no constant today (`crates/shipmaster-app/src/json.rs`, `"schema": "orq-report"`, `"version": 1`). The GREEN changes the literal and adds no public item (open decision (b)).
- choice 8: test names stay. Case names that say `orq` keep it:
  - `orq_status_v1_matches_its_golden_file` and the other nine golden cases;
  - `a_refusal_is_the_orq_error_document` and the other `documents.rs` cases;
  - item 123's `refusals_say_shipmaster_and_the_error_document_keeps_by_orq`, whose body checks `"by": "shipmaster"` after the flip.

  A renamed case is a dropped locked case and an added one (open decision (c)).
- choice 11: the key `orq_actions` stays. `report_document` prints it in each item of `outside_waits` (`crates/shipmaster-app/src/json.rs`, `"orq_actions": {`; `orq-report.json` twice; `report_outside_waits.rs`). Item 123's choice 6 leaves it out of its rename, ADR-016's R4 and R5 do not name it, and no other item takes it. It is a key, not a name of the program in a value, and the task of R4 is the schema names and `"by"` with nothing else in the documents changed. So `shipmaster-report` version 1 keeps `orq_actions` for good: under ADR-012 a later rename of a key needs a new version or a new schema (L7, open decision (g)).
- choice 9: only one name is printed. The binary prints only the `shipmaster-*` names and `"by": "shipmaster"`. It does not print both names, and it adds no flag for the old names. The desktop app accepts both prefixes and both `"by"` values for one release, so the old names do not need to be kept on the program's side (open decision (d)).
- choice 10: Area. The item touches the six documents (`json`, `status`, `pending`, `report`, `answer`, `watch`, item 085's rule), `shipmaster-app`'s `json.rs` (`app`), `shipmaster-arch`'s entry-layer needles through item 128 (`arch`) and the CLI's tests (`cli`). It must not run beside item 125: that item also edits golden files (the `.orq` and `.git/orq/` paths in `orq-status.json` and the `orq-watch-*.json` files), and `json` keeps the two apart if item 125 declares it. Item 125 should declare `json` (open decision (e)).

Open decisions for Victor (the orchestrating session took them as above; each is raised in the PR):
- (a) choice 2: the 24-case cap is kept by item 128 first, a mechanical change that routes schema names and the program's own `"by"` in tests through one definition. This RED then changes 10 cases in place and flips the definition for 34 more. The alternatives:
  - fold item 128's definition into item 126, if item 126 has not run yet: one mechanical item instead of two, but item 126 would then carry two definitions that flip in different items;
  - one RED that changes all 44 cases under an explicit exception to the cap.
- (b) choice 7: no public `REPORT_SCHEMA`; the alternative is a constant for symmetry with the other five, which adds a public item.
- (c) choice 8: case names that say `orq` keep their names. A later mechanical item may rename them all at once, or never.
- (d) choice 9: only the new names are printed. The alternative is to print the old names under a flag or a variable for one release, which would be product behavior for the desktop app's sake, and the desktop app already accepts both.
- (e) choice 10: this item and item 125 both edit `crates/shipmaster-cli/tests/fixtures/json-v1/`, and whichever merges second rebases its golden files. Recommended: item 125 declares `json` and runs after this item, so its RED edits `shipmaster-*.json` files.
- (f) item numbers: item 128 is reserved by this item. If item 125's draft splits too, it takes its numbers from 129 on. The orchestrating session records the reservation before item 125's draft is finished.
- (g) choice 11: `orq_actions` stays in `shipmaster-report` version 1 for good. The alternative is to rename it now (for example to `shipmaster_actions`), as part of R4's new schema, the one moment a key rename costs little because the document is a new schema and the desktop app switches in the same release. It would add 1 product line, 1 golden line (2 in `shipmaster-report.json`), 3 test expectations in `report_outside_waits.rs`, 1 case changed in place or added, and a line in "For the desktop app". After this item ships, the rename needs a new version or a new schema.

The file is `docs/items/item-124-json-documents-are-shipmaster.md`, so the branch is `item/124-json-documents-are-shipmaster`. Run it with plain `shipmaster run` (item 123 merged), or a queue entry without `--draft`, from main once R3, items 126, 123 and 128 have merged.

Sources:
- ADR-016 (R4, owner 2026-12-13: the schema names become `shipmaster-*`, each a new schema at version 1, and `"by"` becomes `"shipmaster"`; the desktop app switches in the same release).
- AGENTS.md (the Shipcraft block, format and lint), `.shipcraft/briefs/red.md` and `green.md`.
- ADR-012 (`docs/adr/adr-012.md`: a v1 document only gains keys) and its amendment `docs/adr/adr-012-amendment-json-snapshots.md` (only a RED edits a golden file).
- Item 085 (the snapshot test and the README rule), item 117 (the `orq-watch` document and its five golden files), item 082 (`orq-error`, `by`), item 080 (the builders in `shipmaster-app`), and item 123 (its choice 7 `"by"` mapping, its criteria 4 and 15 to 19, and its item 126).
- `docs/specs/spec-04-cli.md` (lines on JSON output, `orq-error`, `orq-status`, `orq-answer` and `orq-watch`) and `docs/specs/spec-06-environment-contract.md` (the non-UTF-8 refusal's document).
- Code read at d22ce73:
  - `crates/shipmaster-core/src/lib.rs` (`ERROR_SCHEMA`, `ERROR_VERSION`, `WATCH_SCHEMA`, `WATCH_VERSION`), `status.rs` (`STATUS_SCHEMA`), `pending.rs` (`ANSWER_SCHEMA`, `PENDING_SCHEMA`);
  - `crates/shipmaster-app/src/json.rs` (`refusal_document`, `usage_document`, `answer_document`, `error_json`, `status_document`, `pending_document`, `report_document`, `watch_document`);
  - every test that names a schema or `"by"` (fact 3).

## Discovery card

- Problem:
  - The product is Shipmaster and, after item 123, so is the command. But every `--json` document still says `orq-*`, and the program's own error documents say `"by": "orq"`.
  - The owner chose a full switch (ADR-016, R4).
- Success signal:
  - each of the six documents prints its `shipmaster-*` schema at version 1 (criteria 1 and 4 to 13);
  - the program's own error documents say `"by": "shipmaster"`, and a tool's `by` is unchanged (criterion 2 and the cases of choice 2);
  - the golden files are the ten `shipmaster-*.json` files, each named for its schema, with no `orq-*.json` left (criterion 3);
  - every other byte of every golden file is unchanged (criteria 4 to 13).
- Out of this item:
  - the `ORQ_*` variables, the `.orq` folders, `<git-dir>/orq/` and the temporary-folder prefixes (item 125);
  - the command and its texts (item 123);
  - the docs that name the command (item 127);
  - the test definition (item 128);
  - case names that say `orq` (choice 8);
  - approved item docs and ADR bodies (history);
  - `CHANGELOG.md` (release-please's).
- Process:
  - Before the RED: R3 is on main (3152a17). Item 126 merges, then item 123, then item 128 (mechanical). Item 127 may merge before or after this item. The orchestrating session then re-checks the anchors below and runs the flip check below, and amends this file if an anchor moved or the check gives other numbers.
  - Release timing: items 128 and 124 merge before the first release PR after item 123 is merged, so the release that ships the command `shipmaster` also ships the `shipmaster-*` documents (ADR-016, R4; item 123's text for the desktop app). If they cannot, the orchestrating session holds that release PR and tells the desktop app's session, whose acceptance of both prefixes and both `"by"` values lasts one release.
  - Pre-RED gate (done, Measured, facts 7 to 11). It ran in a scratch clone of `rename/r3-crates` at d22ce73, with its own target folder, deleted afterwards.
    - Items 123, 126 and 128 do not exist yet, so the gate first applied item 123's end state as a prototype (fact 7) and staged it as the base. It then built item 128's end state directly: the test literals that name a schema or the program's own `"by"` were changed to `shipmaster`, the same expectations the flipped definition gives.
    - The RED state is that plus the renamed and edited golden files, the README and the 3 new cases, with product code as in the base. The GREEN state adds the product and doc changes of choices 6 and 7.
    - It checked `cargo fmt --check` and `cargo clippy --workspace --all-targets --locked -j 4 -- -D warnings` on both states.
    - At RED it checked that exactly criteria 1 and 2, the 10 golden cases and the 33 failing cases of choice 2 fail, and every other case passes, the control 3 included. At GREEN every case passes.
    - It recorded `git diff --no-renames --numstat` from the base to the GREEN, without tests.
  - Re-checks of this item's anchors at the RED's main, by text:
    - the five constants hold `"orq-status"`, `"orq-pending"`, `"orq-answer"`, `"orq-error"` and `"orq-watch"`;
    - `report_document` writes `"schema": "orq-report"`;
    - `error_json` maps `"shipmaster"` to `"orq"`, and `usage_document` passes `"orq"` (item 123's choice 7);
    - `crates/shipmaster-cli/tests/fixtures/json-v1/` holds exactly `README.md` and the ten `orq-*.json` files;
    - item 128's definition exists and expands to `"orq"`, and no test file outside the golden files holds the literal `"orq-status"`, `"orq-pending"`, `"orq-report"`, `"orq-error"`, `"orq-answer"`, `"orq-watch"` or `"by":"orq"` / `"by": "orq"`, except in comments;
    - `docs/items` holds no other `item-124-` file.
  - The flip check, after item 128 merged. In a scratch clone of main with its own target folder, change only item 128's definition to `"shipmaster"`, with no golden file, README or new case. Run `env -u ORQ_SESSION cargo test --workspace --locked --no-fail-fast -j 4` with the one-minute load below 10.
    - It must fail exactly 43 of the 1,492 cases (item 123 merged: 1,485 and its 7 new): the 33 of fact 8 and the 10 golden cases, which then look for `shipmaster-*.json` files that do not exist yet. It must pass the other 1,449.
    - With the definition back to `"orq"`, every case passes.
    - These numbers are derived from fact 8, not measured. Any other count is a misplaced name in item 128, which is fixed there (or this file amended) before the RED. The clone is deleted afterwards.
  - The RED:
    - changes item 128's definition to `"shipmaster"` and edits no other test expectation;
    - runs `git mv` on each of the ten golden files from `orq-<name>.json` to `shipmaster-<name>.json`, and edits in them only each `"schema": "orq-<doc>"` (to `"shipmaster-<doc>"`) and `shipmaster-error.json`'s `"by": "orq"` (to `"shipmaster"`), 11 lines (criteria 4 to 13);
    - edits the folder's README (Behavior, RED);
    - adds `crates/shipmaster-app/tests/json_names.rs` (criteria 1 and 2) and `crates/shipmaster-cli/tests/json_names.rs` (criterion 3);
    - needs no product stub: the new cases compile against today's public items.

    It runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`, then `shipcraft red` (no `--fix`). It commits the tests, the renamed golden files, the README and the lock in one commit, `test: RED for item 124`.
  - The GREEN:
    - makes the product change of choices 6 and 7 and the doc edits of Behavior, GREEN;
    - runs `cargo fmt`, clippy and, since about 21 test binaries change their expectations (the 19 files of fact 3 and the 2 new `json_names.rs`), the whole workspace once, in the gate's two commands (fact 9), each when the one-minute load is below 10: `env -u ORQ_SESSION cargo test --workspace --exclude shipmaster-cli --locked -j 4`, then `env -u ORQ_SESSION cargo test -p shipmaster-cli --locked -j 4`;
    - records `git diff --no-renames --numstat` without tests for the PR body, then makes one commit.

    It edits no golden file and no test.
  - After the merge: the orchestrating session sends the desktop app's session the text of "For the desktop app" below and records in Hands-off that the JSON documents are `shipmaster-*` (item 124).

## Measured for this item

Facts 1 to 6 were read on 2026-12-13 at d22ce73 (`rename/r3-crates`). Facts 7 to 11 are the pre-RED gate, run on 2026-12-13 at d22ce73 on macOS, in a scratch clone with its own target folder (deleted afterwards).

1. The schema names in product code:
   - `crates/shipmaster-core/src/status.rs`: `STATUS_SCHEMA = "orq-status"`;
   - `crates/shipmaster-core/src/pending.rs`: `ANSWER_SCHEMA = "orq-answer"` and `PENDING_SCHEMA = "orq-pending"`;
   - `crates/shipmaster-core/src/lib.rs`: `ERROR_SCHEMA = "orq-error"` and `WATCH_SCHEMA = "orq-watch"`.

   Each has a `*_VERSION` of 1. `crates/shipmaster-app/src/json.rs` uses those five constants and writes `"schema": "orq-report"`, `"version": 1` in `report_document`. No other product file writes a `"schema"` key. A grep of `_SCHEMA` and of the six names in `crates/*/src` finds only these constants and `json.rs`'s writers, so no product code reads a schema name back. Nothing on disk (journal, answers, events, session or lock files) carries a schema name, so no state migrates.
2. `"by"`: `refusal_document` passes `refusal.by()`, `usage_document` passes `"orq"`, and `error_json` writes `"by": by`. After item 123, `error_json` writes `"orq"` when `by` is `"shipmaster"` and `usage_document` still passes `"orq"` (item 123's choice 7).
3. Tests at d22ce73 that pin a schema name or the program's own `"by"`: 19 test files, and item 123's `program_name.rs`.
   - 33 cases in addition to the 10 golden cases:
     - `crates/shipmaster-app/tests/documents.rs`: 6;
     - `report_document.rs`: 1;
     - `crates/shipmaster-arch/tests/entry_layer.rs`: 1 (the five schema needles);
     - `crates/shipmaster-core/tests/refusal_codes.rs`: 1;
     - `status_view.rs`: 1;
     - in `crates/shipmaster-cli/tests`: `answer.rs` 1, `answer_json.rs` 3 (2 through its `error_document` helper), `argv_utf8.rs` 1, `json_errors.rs` 4 (3 through its helper), `pending.rs` 2, `pending_evidence.rs` 1, `report.rs` 2, `status.rs` 3 (2 through its `check`), `status_card.rs` 1, `status_project_key.rs` 2, `status_stale_base.rs` 1, `watch.rs` 2 (through `refusal` and `usage_json`).
   - Item 123's criterion 4 adds one: 34 in all.
   - The golden cases are `json_snapshots.rs`' 5 (`orq_status_v1_matches_its_golden_file`, `orq_pending_…`, `orq_report_…`, `orq_error_…`, `orq_answer_…`) and `watch_snapshots.rs`' 5 (`orq_watch_v1_live_mid_session_…`, `…_finished_ok_…`, `…_dead_without_session_end_…`, `…_no_run_…`, `…_paginated_…`).
   - `crates/shipmaster-app/tests/watch_use_case.rs` reads `WATCH_SCHEMA` itself and changes with it.
4. The golden files: `crates/shipmaster-cli/tests/fixtures/json-v1/` holds `README.md` and ten files: `orq-status.json`, `orq-pending.json`, `orq-report.json`, `orq-error.json`, `orq-answer.json` and `orq-watch-{live,finished,dead,no-run,paged}.json`.
   - Each has one `"schema"` line, and `orq-error.json` has the one `"by": "orq"` line (a refusal by the program, code `answer_choice_not_taken`).
   - Keys print sorted (item 085, fact 4), so a changed value leaves every line in place.
5. Living docs that name a schema:
   - `docs/specs/spec-04-cli.md`, 7 lines;
   - `docs/specs/spec-06-environment-contract.md`, 1 (line 41);
   - `README.md`, 2 (the `orq-answer` and `orq-error` sentences);
   - `docs/architecture.md`, 1 (the app row);
   - `docs/README.md`, 1: the row that describes `adr-012-amendment-json-errors.md`, a title of history, left as it is.

   No file under `architecture/`, `.github/`, `docs/agents/` or `docs/escapes/` names one.
6. Item numbers: item 123 names items 126 and 127 as reserved, and no doc names an item 128 (`grep -rhoiE 'item[s]? 1(2[4-9]|3[0-9])' docs AGENTS.md README.md`). So 128 is the next free number.
7. The gate's base, item 123's end state as a prototype:
   - A script renamed every whole-word `orq` inside string literals of `crates/*/src` and `crates/*/tests`, where it is not glued to `.`, `/`, `-`, `_`, `<` or `>` (a `\n` or `\t` escape before it counts as a boundary). It kept a bare `"orq"` in `.join("orq")`, in `folders(…, "orq")` and after `"by":`. It changed 572 product lines in 44 files and test literals in 212 files.
   - Ten adapter test files whose `orq` is data were restored and renamed only where a program line is quoted: a project named `orq`, and a git dir's `orq` folder in "orq is a symlink".
   - On top of that: the `[[bin]]` renamed `shipmaster`, `CARGO_BIN_EXE_shipmaster`, the deny list with `Bash(shipmaster:*)` and `Bash(orq:*)`, item 123's `"by"` mapping in `error_json` and in the two test helpers, and the 17 golden lines of item 123's fact 8.
   - Of item 123's new cases it holds only criterion 4 (in `crates/shipmaster-cli/tests/program_name.rs`). Its other cases, `own` and the release config touch no JSON document.
   - With `env -u ORQ_SESSION`, 1,486 passed and 0 failed (1,485 and criterion 4): 1,144 outside `shipmaster-cli` and 342 in it.
8. The gate's RED state (the base, item 128's end state as literals, the renamed and edited golden files, the README, the 3 new cases; product code as in the base):
   - `cargo fmt --check` and clippy were clean.
   - 1,489 cases: 1,444 passed and 45 failed.
   - Outside `shipmaster-cli` (one-minute load 4.54 at its start, 3 min 31 s): 1,135 passed and 11 failed. The failures were criteria 1 and 2, the 6 `documents.rs` cases, `an_empty_journal_is_the_orq_report_document`, `refusal_codes_and_document_names_are_frozen` and `getters_slot_templates_and_repeat_reads_are_stable`.
   - In `shipmaster-cli` (load 3.55, 3 min 19 s): 309 passed and 34 failed. The failures were the 10 golden cases and 24 others:
     - `a_bad_key_refuses_every_reader_of_the_queue_file`;
     - `a_non_utf8_argument_under_json_prints_the_error_document`;
     - `an_events_folder_that_is_a_link_or_a_file_is_refused`;
     - `answer_json_prints_the_answer_document_and_writes_the_same_line`;
     - `answer_json_refusals_print_the_error_document`;
     - `bad_arguments_are_usage_errors`;
     - `json_gains_pr_refusal_and_decisions_under_version_1`;
     - `json_has_the_versioned_schema_and_lossless_command`;
     - `json_walks_every_schema_table_and_preserves_unknown_counts_and_discovered_items`;
     - `missing_journal_refuses_without_creating_it`;
     - `non_utf8_status_pending_and_report_arguments_are_refused`;
     - `pending_entries_list_the_answers_orq_answer_takes`;
     - `queue_refusal_matches_queue_source_without_writes`;
     - `queue_refusals_match_the_reader_and_create_nothing`;
     - `refusals_say_shipmaster_and_the_error_document_keeps_by_orq` (item 123's criterion 4);
     - `repeated_text_and_json_keep_every_path_unchanged_and_never_fetch`;
     - `report_json_contains_attempts_sums_rounds_and_filtered_items`;
     - `report_json_prints_the_error_document_on_stdout`;
     - `status_and_pending_json_print_the_error_document_on_stdout`;
     - `status_json_gives_each_project_its_key_and_each_item_its_display_id`;
     - `status_names_last_fetched_behind_current_and_no_origin_and_allows_resume`;
     - `status_text_and_version_one_json_show_gate_and_card_even_when_off`;
     - `usage_errors_read_and_write_nothing`;
     - `usage_under_json_prints_the_usage_document`.
   - The control (criterion 3), `the_entry_layer_holds_no_moved_work`, `a_session_the_writer_streamed_reads_back_through_watch` and every other case passed.
   - Item 123's helper cases 15, 18 and 19 pass at its own RED, but they fail here, because the base maps `"shipmaster"` to `"orq"` and the flipped helper expects `r.by()`.
9. The gate's GREEN state: `cargo fmt --check` and clippy were clean. 1,489 passed and 0 failed.
   - Outside `shipmaster-cli` (one-minute load 3.72 at its start, 4.88 at its end, 5 min 11 s): 1,146 passed.
   - In `shipmaster-cli` (load 4.65, 3 min 57 s): 343 passed.
   - Those two runs came before the GREEN's doc edits. Both were run again with the doc edits of fact 10 in place: 1,146 passed outside `shipmaster-cli` (load 2.44, 3 min 19 s) and 343 in it (load 3.64, 3 min 16 s), 0 failed.
   - Each run of facts 7 to 9 was split into these two commands, `cargo test --workspace --exclude shipmaster-cli` and `cargo test -p shipmaster-cli`, each with `--locked --no-fail-fast -j 4` and `ORQ_SESSION` unset. One command for the whole workspace runs close to the ten-minute limit of one foreground call in the gate's environment. Together the two commands run the same cases.
10. `git diff --no-renames --numstat` from the base to the GREEN, without tests: 20 added and 20 removed lines.
    - Product code, 8 and 8: `crates/shipmaster-app/src/json.rs` 3 and 3 (`usage_document`'s `by`, `error_json`'s `by`, the report schema), `crates/shipmaster-core/src/lib.rs` 2 and 2, `pending.rs` 2 and 2, `status.rs` 1 and 1.
    - Docs, 12 and 12: `docs/specs/spec-04-cli.md` 7, `README.md` 2, `docs/specs/spec-06-environment-contract.md` 1, `docs/architecture.md` 1, `docs/adr/adr-016.md` 1.

    20 x 1.44 = 28.8.
11. The RED's tests (from the base):
    - 60 added and 59 removed lines in 30 existing files: the golden files 11 and 11, the README 2 and 1, and the rest item 128's end state as literals;
    - the 10 golden file renames;
    - two new files of 59 and 48 lines.

    With this file in the clone's `docs/items`, `cargo test -p shipmaster-adapter-item-files --locked -j 4` passed (84 passed, 0 failed).

## Behavior

### `shipmaster-core`

- `STATUS_SCHEMA` is `"shipmaster-status"`, `PENDING_SCHEMA` is `"shipmaster-pending"`, `ANSWER_SCHEMA` is `"shipmaster-answer"`, `ERROR_SCHEMA` is `"shipmaster-error"` and `WATCH_SCHEMA` is `"shipmaster-watch"`. Every `*_VERSION` stays `1`.

### `shipmaster-app`

- `json.rs`:
  - `report_document` writes `"schema": "shipmaster-report"`, `"version": 1`;
  - `error_json` writes `"by": by` as given (item 123's mapping is removed);
  - `usage_document` strips `shipmaster: usage: ` as today and passes `"shipmaster"` as `by`.
- Every other key and value of the six documents is unchanged.

### The RED's files (under `test_globs`)

- The ten golden files are renamed `orq-<name>.json` to `shipmaster-<name>.json`, and only their `schema` lines and `shipmaster-error.json`'s `"by"` line change.
- `crates/shipmaster-cli/tests/fixtures/json-v1/README.md`, described by text so it applies whether item 127 has edited the file or not:
  - in its first paragraph, the five schema names `orq-status`, `orq-pending`, `orq-report`, `orq-error` and `orq-answer` become `shipmaster-*`, and "the five `orq-watch-*.json` files" becomes "the five `shipmaster-watch-*.json` files";
  - one bullet is added before the bullet "The test compares bytes", exactly: "Item 124 (ADR-016, rename step R4) renamed these files from `orq-*.json` to `shipmaster-*.json` and changed, in its RED, each `schema` from `orq-<name>` to `shipmaster-<name>` and the program's own `"by"` from `"orq"` to `"shipmaster"`. The owner made each `shipmaster-*` document a new schema at version 1, with the keys and the other values of the `orq-*` one; it is not a rename of a key, and a later item may not take it as one."
  - Nothing else in the README changes here. Its `orq` naming the command and its `crates/orq-cli` paths are item 127's.

### Docs (the GREEN's edits)

Each edit is described by text, so it applies whether item 127 merged first or not:
- `docs/specs/spec-04-cli.md`:
  - every schema name `orq-status`, `orq-pending`, `orq-report`, `orq-error`, `orq-answer` and `orq-watch` becomes `shipmaster-*`, with "an `orq-…`" becoming "a `shipmaster-…`" (7 lines);
  - the JSON output line on golden files ends with: "Until item 124 these documents were named `orq-*`, with `"by": "orq"` for the program's own refusals; ADR-016 (rename step R4) made each `shipmaster-*` document a new schema at version 1 with the same keys, so a reader that knew the `orq-*` name reads the `shipmaster-*` one the same way."
  - the `--json` line that lists the error document's keys gains, before "`code` is a snake_case name": "`by` is the word before ` refused:` on the text's first line, `shipmaster` for the program's own refusals and for `usage` (item 124), else the tool's name (`shipcraft`, `git`, `gh`);".
- `docs/specs/spec-06-environment-contract.md` (line 41): "the `orq-error` document" becomes "the `shipmaster-error` document".
- `README.md`: "an `orq-answer` document" becomes "a `shipmaster-answer` document" and "an `orq-error` document" becomes "a `shipmaster-error` document".
- `docs/architecture.md`, the app row: "the `orq-report` document" becomes "the `shipmaster-report` document".
- `docs/adr/adr-016.md`: its "Implementation at main" line gains, at its end: "R4 is done too: the JSON documents are `shipmaster-status`, `shipmaster-pending`, `shipmaster-report`, `shipmaster-error`, `shipmaster-answer` and `shipmaster-watch`, each version 1, and the program's own `"by"` is `"shipmaster"` (item 124)." If item 127 has not merged yet and the line still says "every output, file and name on disk is unchanged", the GREEN also changes that clause to "every file and name on disk is unchanged". The line's statement about the command is item 127's. Likewise, if its Consequences line still says "Every `orq` in spec-04 other than its product-name line is the command and its output contract, and stays." (item 127 not merged), the GREEN adds before its period: ", except the JSON schema names (item 124)". The rest of the ADR's body stays.
- Not changed: `docs/README.md`'s row on `adr-012-amendment-json-errors.md` (an amendment's title), item docs, other ADR bodies, `CHANGELOG.md`.

## Frozen interface

The schema names and versions, exactly:

```text
shipmaster status <file> --json            -> "schema": "shipmaster-status",  "version": 1
shipmaster pending <file> --json           -> "schema": "shipmaster-pending", "version": 1
shipmaster report <project> [<item>] --json -> "schema": "shipmaster-report", "version": 1
shipmaster answer <file> <id> <choice> --json -> "schema": "shipmaster-answer", "version": 1
shipmaster watch <file> <project> <id> --json -> "schema": "shipmaster-watch", "version": 1
any of them on exit 1 or 2 under --json    -> "schema": "shipmaster-error",   "version": 1
```

The public constants (`shipmaster_core`, names and types unchanged):

```rust
pub const STATUS_SCHEMA: &str = "shipmaster-status";   // STATUS_VERSION: u32 = 1
pub const PENDING_SCHEMA: &str = "shipmaster-pending"; // PENDING_VERSION: u32 = 1
pub const ANSWER_SCHEMA: &str = "shipmaster-answer";   // ANSWER_VERSION: u32 = 1
pub const ERROR_SCHEMA: &str = "shipmaster-error";     // ERROR_VERSION: u32 = 1
pub const WATCH_SCHEMA: &str = "shipmaster-watch";     // WATCH_VERSION: u32 = 1
```

No `REPORT_SCHEMA` is added. `shipmaster_app::json::report_document` writes `"schema": "shipmaster-report"`, `"version": 1`.

`"by"` of a `shipmaster-error` document:
- `shipmaster_app::json::refusal_document(command, refusal)` writes `refusal.by()` unchanged: `"shipmaster"` for the program's own refusals (`Refusal::new("shipmaster", …)`, item 123), and the tool's name otherwise (`"shipcraft"`, `"git"`, `"gh"`, or `"orq"` for a verbatim text that starts `orq refused:`).
- `shipmaster_app::json::usage_document(command, line)` writes `"by": "shipmaster"`, `"code": "usage"`, and `"what"` as `line` without its `shipmaster: usage: ` prefix.

Both signatures are unchanged.

The golden files, exactly (`crates/shipmaster-cli/tests/fixtures/json-v1/`):

```text
README.md
shipmaster-answer.json  shipmaster-error.json  shipmaster-pending.json  shipmaster-report.json  shipmaster-status.json
shipmaster-watch-dead.json  shipmaster-watch-finished.json  shipmaster-watch-live.json  shipmaster-watch-no-run.json  shipmaster-watch-paged.json
```

Unchanged:
- every key, its type and its order, the key `orq_actions` of `shipmaster-report` included (choice 11);
- every other value (`text`, `lines`, `what`, `why`, `next` as item 123 left them; the paths with `.orq` and `.git/orq/`, which are item 125's);
- every command, argument, flag, exit code and refusal code;
- the `<orq>` placeholder and the other replacements of the snapshot tests;
- every test function name (choice 8);
- `ORQ_SESSION` and every `ORQ_*` name.

## Acceptance criteria (countable)

Criteria 1 and 2 are `#[test]` functions in `crates/shipmaster-app/tests/json_names.rs` (a new file). They use literal names and do not use item 128's definition.

1. `every_schema_constant_names_a_shipmaster_document_at_version_1`: `[(STATUS_SCHEMA, STATUS_VERSION), (PENDING_SCHEMA, …), (ANSWER_SCHEMA, …), (ERROR_SCHEMA, …), (WATCH_SCHEMA, …)]` equals `[("shipmaster-status", 1), ("shipmaster-pending", 1), ("shipmaster-answer", 1), ("shipmaster-error", 1), ("shipmaster-watch", 1)]`. Fails at RED: `orq-*`.
2. `the_programs_own_error_documents_say_by_shipmaster_and_others_keep_their_by`:
   - `refusal_document("status", &Refusal::new("shipmaster", "w", "y", "n"))` has `schema` `shipmaster-error`, `by` `shipmaster` and `text` `shipmaster refused: w\nWhy: y\nNext: n`;
   - `usage_document("status", "shipmaster: usage: shipmaster status <file> [--json]")` has `schema` `shipmaster-error`, `by` `shipmaster` and `what` `shipmaster status <file> [--json]`;
   - for each of `shipcraft`, `git`, `gh` and `orq`, the document of `Refusal::verbatim("<by> refused: x\nWhy: a\nNext: c")` has `schema` `shipmaster-error` and `by` equal to that word.

   Fails at RED: `orq-error`, and `"orq"` for the program's own.

Criterion 3 is in `crates/shipmaster-cli/tests/json_names.rs` (a new file).

3. `the_golden_files_are_the_shipmaster_documents_named_for_their_schema` (control): the names in `fixtures/json-v1/` are exactly the eleven of Frozen interface. In each `.json` file, `schema` is the file's stem (`shipmaster-watch` for the five `shipmaster-watch-*` files) and `version` is `1`. Passes at RED, because the RED renamed and edited the files.

At RED, criteria 1 and 2 fail and the control 3 passes.

### Locked cases changed in place

4 to 13. These are the golden cases:
- `crates/shipmaster-cli/tests/json_snapshots.rs`' `orq_status_v1_matches_its_golden_file`, `orq_pending_v1_matches_its_golden_file`, `orq_report_v1_matches_its_golden_file`, `orq_error_v1_matches_its_golden_file` and `orq_answer_v1_matches_its_golden_file`;
- `crates/shipmaster-cli/tests/watch_snapshots.rs`' `orq_watch_v1_live_mid_session_matches_its_golden_file`, `orq_watch_v1_finished_ok_matches_its_golden_file`, `orq_watch_v1_dead_without_session_end_matches_its_golden_file`, `orq_watch_v1_no_run_matches_its_golden_file` and `orq_watch_v1_paginated_matches_its_golden_file`.

Their golden files are renamed to `shipmaster-*.json`. In each, `"schema": "orq-<doc>"` becomes `"shipmaster-<doc>"`, and in `shipmaster-error.json` `"by": "orq"` becomes `"shipmaster"`: 11 lines, values only (item 085's rule; choice 5 for the rename). The test files do not change at the RED: they read the file name through item 128's definition. Each case fails at RED and passes at GREEN.

The 34 other cases of fact 3 are not changed in place: their expectations name the schema and the program's own `"by"` through item 128's definition, which the RED flips (choice 2). 33 of them fail at RED and pass at GREEN (fact 8). `the_entry_layer_holds_no_moved_work` passes at both, because no entry-layer source holds a schema name.

### Locked cases the change could affect

- Every case of fact 3: covered above.
- `crates/shipmaster-app/tests/watch_use_case.rs`' `a_session_the_writer_streamed_reads_back_through_watch` reads `WATCH_SCHEMA` and `WATCH_VERSION` themselves; it passes at RED and GREEN.
- Item 123's criteria 1 to 3 and 5 to 7 hold no schema name or `"by"`; they are unchanged.
- `shipmaster-arch` as a whole: no dependency, file or public item changes.

Which case covers which boundary:

| Boundary | Cases |
|---|---|
| The constants | 1, `refusal_codes_and_document_names_are_frozen`, `getters_slot_templates_and_repeat_reads_are_stable` |
| `"by"` | 2, `error_document`'s cases, `usage_under_json_prints_the_usage_document`, the `documents.rs` cases |
| The golden files' names | 3 |
| Every byte of each document | 4 to 13 |
| Each command's document under `--json` | the 24 CLI cases of fact 8 |

## Limits and open points for later items (not tested here)

- L1: a reader that requires an `orq-*` schema name or `"by": "orq"` stops reading these documents once this item ships. The desktop app accepts both for one release. No other reader is known.
- L2: item 128's definition stays in the tests after the flip. A later mechanical item may inline it, together with item 126's.
- L3: case names that say `orq` stay (choice 8, open decision (c)).
- L4: the golden files keep their `.orq` and `.git/orq/` paths and the `<orq>` placeholder. Those are item 125's, and the snapshot tests' (open decision (e)).
- L5: the flip check of Process is derived from the gate's RED (fact 8), not run. It is run after item 128 merges.
- L6: the gate did not run `shipcraft red`. It was not checked whether `shipcraft red` and the commit hook accept ten golden files renamed under `test_globs` in one RED commit, and how the lock records a renamed file. If either refuses, the RED stops with no commit and reports.
- L7: the key `orq_actions` keeps the old name in `shipmaster-report` version 1 (choice 11, open decision (g)). After this item, renaming it needs a new version or a new schema under ADR-012.

## Expected size

3 new test cases (criteria 1 to 3), 1 of them a control (3), and 10 locked cases changed in place (criteria 4 to 13): 13, under the caps of 24 and 40. 34 more locked cases change their expected text through item 128's one definition (choice 2, open decision (a)). 44 locked cases in all expect a new schema name or `"by"` (fact 3).

Product lines, measured by the pre-RED gate from its base to its GREEN (fact 10): 20 added (8 in `crates/*/src` and 12 in docs), 28.8 at 1.44x, far under 1,000. Removed: 20. Tests: 60 added and 59 removed lines in 30 files, 10 renames and 107 lines in two new files, mostly item 128's; these are for information only.

Split: item 128 (mechanical, after item 123 and before this RED: the schema names and the program's own `"by"` in tests through one definition, the golden file names, item 123's two helpers and criterion 4, and `entry_layer.rs`' needles). Its number is reserved by this item.

## For the desktop app

The text the orchestrating session sends the desktop app's session after the merge:

> The JSON documents are now named `shipmaster-status`, `shipmaster-pending`, `shipmaster-report`, `shipmaster-error`, `shipmaster-answer` and `shipmaster-watch`, each `"version": 1`.
>
> - Each one has exactly the keys, types and other values of the `orq-*` document it replaces.
> - A `shipmaster-error` document of the program's own refusal or usage error says `"by": "shipmaster"`. A tool's refusal keeps the tool's name (`"shipcraft"`, `"git"`, `"gh"`).
> - The binary prints only the new names. Keep accepting both `orq-*` and `shipmaster-*` and both `"by"` values for this release, as planned, for a binary older than this one.
> - The golden files in `crates/shipmaster-cli/tests/fixtures/json-v1/` were renamed to `shipmaster-*.json` in this item's commit. In each, only the `"schema"` line changed, plus `"by"` in `shipmaster-error.json`.
> - The `.orq` paths in the documents and the `ORQ_*` variables are item 125's.
