# Item 054: `orq report` measures the waits outside orq per item, and says that human minutes stay not measured (0.2 Flow)

Area: report, shipcraft, cli

Today `orq report` prints `  human minutes: not measured` for every item, and its JSON has `"human_minutes": null`. Victor wants the gain of orq over the earlier flow, where a Claude session did every step, and the key number is a person's time. orq cannot see when a person works. It can see when an item stopped for someone outside orq and when it moved again. This item measures that, from facts orq already reads:
- the journal's end rows that stop an item for a person (`refused`, `failed`, `wrong_test`), and the next start row of the item, which is a rerun;
- Shipcraft's `merge_at` and `waiting` on each lock line of `shipcraft report --json`, which orq reads today but drops.

With it:
- each item with such a wait, or with a merge, gets one line per wait and one summary line, right before its `  human minutes: not measured` line: the minutes it waited, the merges whose wait Shipcraft did not give, the merges, reruns and hand repairs done outside orq, and orq's own sessions;
- the report gets two header lines: the median wait over the merged items, with the items left out of it and why, and the statement that human minutes (effort) stay not measured, with the reason;
- `--json` gets a top-level `outside_waits` key with the same numbers;
- a report with no measured Shipcraft read, or with no wait and no merge, prints today's text and JSON byte for byte.

No journal row is added. The waits are latency, not effort.

Status: draft by Claude for the RED. Victor delegated the delivery of the 0.2 items autonomously (item 049's Status). So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: a wait outside orq starts at an end row of phase `red`, `green` or `fix` whose result is `refused`, `failed` or `wrong_test`. A `wrong_test` row whose next start is orq's own repair RED starts none. `ok`, `interrupted` and every `draft` end row start none.
- choice 2: the wait ends at the item's earliest start row at or after it (a rerun, of any phase, `draft` included), or at the item's earliest merge at or after it, whichever comes first. A tie is a rerun. With neither, the wait is open.
- choice 3: the merge wait is Shipcraft's own: from `merge_at - waiting` to `merge_at`, one per recorded merged lock. Shipcraft's `waiting` starts at the last passed CI, so it includes the review that `shipcraft pr` runs after CI. The header says so.
- choice 4: an item's minutes are the length of the union of its closed waits, so overlaps count once.
- choice 5: actions outside orq are counted as merges (distinct `merge_at` of the item's recorded merged locks), reruns (waits ended by a start row) and hand repairs (Shipcraft's `redos` of the item's recorded locks, less orq's repair REDs that ended `ok`, at least 0). orq's own actions are its sessions (attempts with a start row, every phase) and, among them, repair REDs. Answers are not counted (item 053b).
- choice 6: nothing new is printed unless Shipcraft's read was measured (`DeliveryNumbers::measured()`). Without a merge time an open wait may have ended at a merge orq cannot see.
- choice 7: the per-item lines go right before `  human minutes: not measured`, which stays. The two report lines go right after the header's second line. `NOT_MEASURED` does not change, in the text or the JSON.
- choice 8: `"human_minutes"` stays `null`. The JSON gets a top-level `"outside_waits"` key, present only when at least one item has an entry.
- choice 9: the Shipcraft adapter reads `merge_at` and `waiting` as optional. Anything but a non-negative integer is unknown, and so is a `merge_at` above 253402300799 (Timestamp's last second). Neither ever makes the line a skipped line.
- choice 10: the words are "outside orq", not "a person": the delivery of the 0.2 items is delegated (item 049's Status), so the session that drives the items may merge and rerun them, and a wait may end by a session's act.
- choice 11: the median is over the items with at least one merge, no open wait, and a merge wait from Shipcraft for every merge, with item 051's rule (an even count halves the two middle values' sum, floored by `duration_text`). The header counts the items left out for an open wait and for a merge with no wait from Shipcraft.
- choice 12: six locked cases change in place (Measured fact 7, criteria 8 and 9). The RED changes them, keeping their names.
- choice 13: the `Area:` line is `report, shipcraft, cli`, as item 041's: the two keys are read in `orq-adapter-shipcraft` (`shipcraft`), and `crates/orq-cli/src/main.rs` changes `report_json` (`cli`). So the queue keeps this item apart from any other item that edits `main.rs`.

Open decisions for Victor, raised in the PR (each can be reversed by a later item):
- (a) choice 3: the merge wait counts from the last passed CI, so it holds the review. On this repository that review is most of it: median 249 s of `waiting` against 24 s from `shipcraft pr` passing to the merge (Measured fact 5). It is an upper bound. It is also the number Shipcraft gives for a project with no orq, so a baseline from the earlier flow reads the same way. The alternatives: a Shipcraft item that adds the last passed `pr` time to its lock line (orq would read it when present), or an orq journal row at the start of the merge wait (it touches `pr.rs`, the journal and the planner's last-row rules: its own item).
- (b) choice 6: with no measured Shipcraft read, no wait is shown, even a rerun wait the journal alone gives. The alternative shows journal-only waits; it changes more locked texts (`numbers.rs`, `numbers_draft.rs`, `report.rs`), and it would show open waits that a merge already ended.
- (c) choice 8: `human_minutes` stays reserved for effort (item 019 typed it `<number> | null`, minutes). The alternative fills it with the waited minutes, which would call latency human minutes.
- (d) choice 7: this departs from the task's words "replace `human minutes: not measured`". The item's line `  human minutes: not measured` and `NOT_MEASURED`'s first line stay, and now read as the effort statement; the measured lines come before them. The reason is the locked cases:
  - `json_and_text_keep_fix_redos_errors_unobserved_and_missing_rows` (item 041) splits item 901's text at `  human minutes: not measured` and pins the footer byte for byte against `TEXT_E`. Item 901 has a wait here.
  - item 019's `numbers.rs` case 1 and `report.rs` case 11 pin `NOT_MEASURED`.
  `NOT_MEASURED[0]` ("the merge, a round run by hand and the time between runs have no row") and `[7]` stay true of the journal alone; the waits come from Shipcraft's lines and the journal's stop rows (Limits). The alternative rewrites them only in a measured report with a wait; it changes those locked cases in place.

The file is `docs/items/item-054-human-minutes.md`, so the branch is `item/054-human-minutes`.

Sources:
- AGENTS.md (the Shipcraft block, and the format and lint rules) and `.shipcraft/briefs/red.md`.
- The PRD (G1: "Less of Victor's time per item: human minutes per item", grepped), the roadmap (the idea "Numbers per item", read), spec-04 (the `orq report` lines, grepped), ADR-003 ("adds only what Shipcraft cannot see: tokens, cost and human minutes", grepped), ADR-009 and its amendment (merge is orq's typed action; automatic merge, read).
- Items 019 (its choice 8 and its JSON contract, grepped), 041 (its Area line and locked cases, through its tests), 051 (read: the median, the house style), 053 (read: Status, Discovery card, facts), 020 (its headings, for the structure), 007, 015 and 017 (their changed locked cases, read), 049 (its Status), 052 (its Area line). Items 012, 013, 037 and 039 are cited through the code and item 053's facts.
- The notes page `~/projects/shipcraft-orchestrator-notes/gains.md` ("Minutos humanos: … Item 054 mede isso").
- Code read at a39c229 and checked again at 9200c29: `crates/orq-core/src/numbers.rs` (all), `delivery.rs` (all), `draft_trial.rs` (`median`, `write_trial`), `journal.rs` (rows, `Timestamp`), `queue.rs` (`ended_reason`, `resume_refusal`), `pr.rs` (`Wait::wait`), `repair.rs` (the repair RED's prompt), `pr/journaled/resumable.rs` (step 7, the interrupted rows), `pr/journaled/resumable/fixes.rs` (`ended_at`); `crates/orq-adapter-shipcraft/src/lib.rs` (`lock_line`, `uint`, `parse_report`); `crates/orq-cli/src/main.rs` (`report`, `item_json`, `report_json`).
- Shipcraft's report code, read in `~/projects/shipcraft-public` at f6e8ec2 (Shipcraft 2.98.0): `nucleo/src/relatorio/flow.rs` (`lock_row`, `waiting`), `docs/spec/item-79.md` (`--github`).
- Tests at 9200c29: `crates/orq-core/tests/numbers.rs`, `numbers_draft.rs`, `delivery.rs`; `crates/orq-cli/tests/report.rs`, `report_shipcraft.rs` and their fixtures; `crates/orq-adapter-shipcraft/tests/shipcraft_report.rs` and its fixture.

## Discovery card

- Problem:
  - PRD G1 asks for human minutes per item. Item 019 left them not measured: no row has a person on either end. So the gains page has no number for Victor's time.
  - The journal and Shipcraft already hold when an item stopped and when it moved again: 36 items on this repository, 34 of them merged (fact 6). Nothing reads it.
- Success signal, with real git, the real binary and Shipcraft's real output as a fixture:
  - `orq report` on item 017's real rows and Shipcraft's real lines prints `wait outside orq 1: fix 1 refused at 2026-12-06T23:15:09.231Z, until the merge at 2026-12-06T23:36:39.000Z: 21m 29s` and the median `21m 29s over 1 merged items`.
  - The same journal with no `.shipcraft.toml` prints today's text and JSON.
  - After the merge, `orq report` on this repository prints a median close to fact 6's `10m 52s over 34 merged items`.
- Out of this item:
  - effort, the minutes a person worked (Limits);
  - a journal row for the merge wait's start, or a Shipcraft key for it (open decision (a));
  - `orq answer` and its time (item 053b);
  - rounds fixed by hand (a CI or review round) as counted actions (Limits);
  - the gains page itself (`tools/gains.py` in the notes folder reads the new JSON key later);
  - any change to `orq run`, the journal, its rows or the planner.
- Process:
  - Before the RED starts, the session the user talks to re-runs fact 10's check on this file: criteria 1 to 9 written as cases in a scratch clone pass against a prototype of Behavior, and each fails against the stubs. This revision changed literals by hand after fact 10 (fact 11). A literal that differs is a contract bug and is fixed in this file before the RED.
  - The item runs with `orq run` (no `--draft`).
  - The RED writes three new test files:
    - `crates/orq-core/tests/outside_waits.rs` (criteria 1 to 4);
    - `crates/orq-adapter-shipcraft/tests/shipcraft_report_merges.rs` (criterion 5);
    - `crates/orq-cli/tests/report_outside_waits.rs` (criteria 6 and 7).
  - The RED changes two locked files in place (criteria 8 and 9): `crates/orq-adapter-shipcraft/tests/shipcraft_report.rs` (its helpers `k2f` and `dfx` only) and `crates/orq-cli/tests/report_shipcraft.rs` (two cases' expected text).
  - Stubs (Frozen interface; an unused argument takes a leading `_`):
    - in `crates/orq-core/src/delivery.rs`: the two fields of `LockDelivery`, set to `None` by `LockDelivery::new`, with their builders and getters as written (they are data, so the stub is the real code);
    - a new module `crates/orq-core/src/outside_waits.rs`, with `mod outside_waits;` and `pub use outside_waits::*;` right after `pub use delivery::*;` in `lib.rs`: the constant, the enums with `name` and `kind`, the structs with their getters as written; `Numbers::outside_waits` returns one `None` per item; `outside_median` returns an `OutsideMedian` with `median_ms()` `None` and every count 0.
    - No stub in `orq-adapter-shipcraft` or `orq-cli`: they compile as they are.
  - At RED, criteria 1 to 9 fail: each case has at least one assert that fails against the stubs. Criterion 3 holds subcases that pass today (the gate); they share the case with subcases that fail (the filtered medians). If any other case passes, or any existing locked case other than the six of criteria 8 and 9 fails, the RED stops and reports it before `shipcraft red`.
  - The RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`, then `shipcraft red`. It commits the tests, the two changed files, the stubs and the lock in one commit, `test: RED for item 054`.
  - The GREEN changes `crates/orq-core/src/outside_waits.rs`, `crates/orq-core/src/numbers.rs` (the two calls in `Display` and `ItemNumbers::write`), `crates/orq-adapter-shipcraft/src/lib.rs` (`lock_line`), `crates/orq-cli/src/main.rs` (`report_json`), `docs/specs/spec-04-cli.md` and `docs/roadmap.md` (Behavior, "Docs"). One commit.

## Measured for this item

Checked from 2026-12-09 to 2026-12-10 (UTC) on macOS 27.2.1 (`sw_vers`) with git 2.54.0 (Apple Git-157) and Shipcraft 2.98.0, at a39c229, then at 4e6f01e, then read again at 9200c29. No codex or claude ran. Every scratch clone, script and target folder was in the session's scratch folder and was deleted afterwards.

1. The repository. This file was drafted at a39c229 (release 0.26.0, then the item files of 052 and 053). `main` is now at 9200c29: item 053 (`orq pending`, 4e6f01e), release 0.27.0 (b46bfa3) and item 052 (9200c29) merged; release 0.28.0 waits on its release branch. From b46bfa3 to 9200c29 nothing changed in `numbers.rs`, `delivery.rs`, `orq-adapter-shipcraft` or the report tests (`git diff --stat`); `main.rs` gained 39 lines, none in `report_json`; `lib.rs` gained `mod card; pub use card::*;`, and no public name of `orq-core` starts with `Outside` or `outside_` (grepped).
2. Today's report (read):
   - `ItemNumbers::write` prints `  human minutes: not measured` after the `  total:` line. Item 051's `  draft:` line comes right after it, and item 041's Shipcraft lines after the item's block. `Display` prints the draft trial's lines and then the eight `not measured:` lines.
   - `NOT_MEASURED[0]` is `human minutes: the journal records no person's action; the merge, a round run by hand and the time between runs have no row`. It is pinned by `numbers.rs` case 1, by `report.rs` case 11's JSON, and through `TEXT_E` by `report_shipcraft.rs`'s `json_and_text_keep_fix_redos_errors_unobserved_and_missing_rows`, whose item 901 has a wait here.
   - `item_json` writes `"human_minutes": null`. Item 019's JSON contract types it `<number> | null` ("minutes; always null in this item") and keeps it for "the first fact with a person on one end".
   - `report_json` has the top-level keys `schema`, `version`, `journal`, `skipped_lines`, `items`, `not_measured`, `shipcraft`, printed with `to_string_pretty`. So `not_measured`'s fourth string, `rounds outside orq: …`, is a line of every `--json` stdout. No locked case compares the whole document.
3. The journal and the stops (read):
   - It has start and end rows only, each with `at`. `Numbers::of` keeps the first start and the first end per attempt key. An attempt may have an end row and no start row (item 019's `green 2: no start row`).
   - The planner's last-row rule (`queue.rs`, `resume_refusal`): an item waits for a person after a `refused`, `failed` or `wrong_test` end of `red`, `green` or `fix`; after an `ok` end of `green` or `fix` (`ok_end`); never after a `draft` end.
   - A `failed` or `refused` fix ends the run, and a second fix session at the same head needs "a person changed something" (`fixes.rs`, `ended_at`, item 015 choice 13).
   - orq's own repair writes a repair RED start right after a GREEN's `wrong_test` row (item 037). Its prompt forbids `shipcraft red --replace` (`repair.rs`). A `wrong_test` row is the last row only after W1, W2, W3 or W14, whose Next lines ask for a hand repair (item 053, fact 9).
   - An `interrupted` end row is written by the next run, at that run's own time (`resumable.rs`, step 7). Its `at` is when the item moved again, not when it stopped.
   - An item with no recorded lock has an `ItemDelivery` with no locks and the reason `orq recorded no lock for this item` (`delivery.rs`); its stop rows are still in the journal.
4. Shipcraft's merge facts:
   - `shipcraft report --json` on this repository printed 62 lock lines. Each has `merge_at` (unix seconds, or null) and `waiting` (seconds, or null). Every non-null value was an integer.
   - `waiting` is the merge time minus the last passed `ci` row at or before it (`flow.rs`, `lock_row`). With `ci = "github"` it is null unless `report --github` (Shipcraft item 79); orq runs `report --json` without it (`lib.rs`). So in such a project every merge has no `waiting`.
   - orq's `lock_line` reads neither key. It reads every key it does read with `?`, so a key it required would make an older Shipcraft's lines skipped lines. Its `uint` is `as_u64`, so any u64 passes; `Timestamp::from_unix_millis` clamps only the millis it is given.
   - Both fixtures (`crates/orq-adapter-shipcraft/tests/fixtures/shipcraft-report.jsonl` and `crates/orq-cli/tests/fixtures/shipcraft-report.jsonl`) hold both keys: locks 2f681901527c, 607770c8f440 and dd9d9491528a `merge_at` 1796600199, `waiting` 213; 0f3aa6f2593d `merge_at` 1796675750, `waiting` 4222; 66a3beb6a1da both null.
5. What `waiting` holds. Shipcraft's run log for lock 2f681901527c: `ci` passed 23:33:06, `review` passed 23:36:22, `pr` passed 23:36:25, `merge` 23:36:39. So its `waiting` is 213 s, of which 14 s come after `shipcraft pr` passed. Over the 58 merged locks with a `waiting` and a passed `pr` row: median `waiting` 249 s, median from the last passed `pr` to the merge 24 s, median difference 196 s. The merge wait of choice 3 is an upper bound (open decision (a)).
6. The rule on this repository's real journal (174 rows, 36 items), by a script and then by a prototype binary (fact 7), with the median rule of the first draft (an item counted with no open wait and at least one merge):
   - at a39c229: median 11m 12s over 33 merged items; at 2026-12-10T01:30Z, after one more merge Shipcraft saw: `median 10m 52s over 34 merged items`;
   - 7 items have a wait from a stop row (017, 019, 026, 037, 043, 047, 048), 8 waits in all; 2 ended by a rerun (037, 047), 6 by the merge; no wait is open;
   - hand repairs (choice 5): 1 each for items 026, 037 and 043, 0 for the others;
   - item 047: `green 1 failed at 2026-12-09T12:04:20.872Z, until the rerun at 2026-12-09T15:23:57.821Z: 3h 19m 36s`, then `green 2 refused … until the merge …: 11m 26s`, and 3h 31m 03s in all;
   - item 017: 21m 29s (criterion 6); the largest merge wait is item 036's, 213 min;
   - the 4 repair REDs all follow a `wrong_test` row and start no wait; item 043's `wrong_test` (no repair start after it) waits until the merge.
7. A prototype of the first draft's Behavior, in a scratch clone at a39c229:
   - `cargo fmt --all` and `cargo clippy --workspace --all-targets --locked -- -D warnings` printed nothing.
   - `cargo nextest run --workspace --locked --no-fail-fast` ran 910 cases: 904 passed, 6 failed. The 6: `orq-adapter-shipcraft::shipcraft_report` `reads_fixture_lock_and_pr_lines_in_order_and_records_skipped_lines`, `rejects_unreadable_headers_and_kinds_but_accepts_supported_meta`, `skips_bad_shapes_overflow_and_repeats_without_losing_later_valid_rows`, `checks_config_before_spawn_and_ignores_success_stderr` (each compares a parsed `DeliveryRead` with `dfx()` or `k2f()`, built without the two keys); `orq-cli::report_shipcraft` `measured_text_joins_real_item_and_runs_shipcraft_once_in_each_checkout` and `measured_edge_json_preserves_item_objects_and_text_inserts_after_human_minutes` (exact text).
   - With `.with_merge_at(…)` and `.with_waiting(…)` added to `k2f` and `dfx` as criterion 8 says, `shipcraft_report.rs` passed 5 of 5.
   - It printed the wait lines, times, durations and numbers of 017 and 901 used in criteria 6, 7 and 9 (fact 11 says which words changed since).
   - With the item file copied to `docs/items/`, `cargo test -p orq-adapter-item-files --test item_areas` passed 11 of 11.
   - Every case of `numbers.rs`, `numbers_draft.rs`, `delivery.rs` and `report.rs` passed: they build no measured Shipcraft read, or one with no merge time and no stop row.
   - Its product diff was about 445 lines: the new module about 330, `main.rs` about 75, `delivery.rs` 20, `numbers.rs` 13, `lock_line` 7. Hand repairs added about 15 more.
8. Names. No public name in `orq-core` starts with `Outside` or `outside_`, so `use orq_core::*` meets no ambiguous glob. A method named `from` with `&self` passed clippy.
9. Who ran the redos. Shipcraft's run log has 8 passed `red` rows with `redo` true. Matched by time to the journal's RED attempts: 4 fall inside a repair RED (items 039, 043, 049, 052), 4 inside no RED session (locks 852574d3307e of item 026, 93ec8bdcdb6c of item 037, 23f4e670d378 of item 043, and d8e2d0dceea1, whose item has no row). None falls inside a plain RED of its own item. Item 037's redo (13:55:46) lies between its GREEN's refusal (13:52:21) and its rerun (14:02:56): a hand repair, then a rerun.
10. The RED of the first draft, measured. In the scratch clone moved to 4e6f01e, criteria 1 to 5 were written as cases, with criterion 8's helper change:
    - against the prototype, all 5 new cases and the 5 cases of `shipcraft_report.rs` passed;
    - against the first draft's stubs: `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` printed nothing; `cargo nextest run --workspace --locked --no-fail-fast` ran 929 cases: 920 passed, 9 failed, exactly the 5 new cases and the 4 changed cases of criterion 8.
    Criteria 6, 7 and 9 were not written as cases.
11. What this revision changed after facts 7 and 10, computed by hand from Behavior and not run (Process's first step runs it):
    - an item with a merge and no stop wait is now an entry; the median leaves out an item with a merge whose wait Shipcraft did not give, and the header counts the items left out (four reviewers: an item merged with no `waiting` vanished, which biases the median in a `ci = "github"` project, fact 4);
    - the header's first line, the summary line (`merge waits unknown <u>`), the open line (`no merge Shipcraft saw`), and the JSON keys `left_out_open`, `left_out_merge_wait_unknown` and `merge_waits_unknown`;
    - `OutsideWaits::item`, `OutsideWaitStart::kind`, `OutsideMedian`;
    - the over-range `merge_at`, the `waiting > merge_at` guard and `saturating_mul`;
    - the journals `W` and `Y`: lock B's redos, lock C's merge time, item c's draft, item h's repair start, items i and j; and criterion 7's open wait and item 902.

## Choices

1. Which rows start a wait (choice 1).
   - These are the end rows after which the planner holds an item for a person (fact 3). orq's run stops there, and only someone outside orq moves the item again.
   - A `wrong_test` row followed by a repair start is orq's own step: the repair starts within the same run.
   - `ok` ends are left out. After a GREEN `ok`, orq goes on to the PR and its fix rounds by itself; the wait that follows is the merge wait, which Shipcraft measures (choice 3).
   - `interrupted` ends are left out: their `at` is the rerun's time (fact 3), so they hold no wait.
   - `draft` ends never stop an item.
   - An end row with no start row still starts a wait: the stop is the end row.
2. How a wait ends (choice 2).
   - "Moved again" is a rerun or the merge. A rerun is the next start row of the item, at or after the stop, of any phase. A merge by hand ends the item even with no rerun (fact 6: six of eight stop waits ended so).
   - "At or after" uses each row's `at`, not the file order: `Numbers` keeps attempts, not rows. A start whose `at` is before the stop (a clock moved back) is not a rerun.
   - A tie is a rerun: the rerun is orq's own row, the merge time is Shipcraft's, rounded to the second.
3. Why Shipcraft's `waiting` (choice 3). orq writes no row when it starts to wait for the merge, and adding one changes `pr.rs`, the journal and the planner (open decision (a)). Shipcraft already measures the wait before every merge, for every project. It includes the review; the header says so.
4. Why the union (choice 4). A stop wait that ends at the merge overlaps that merge's wait (item 017: 21m 29s and 3m 33s). Adding both would count the same minutes twice. Waits of different items are not merged: two items waiting at once both count.
5. Why these actions (choice 5).
   - orq never merges today (`pr.rs`: "orq never merges"; ADR-009 and its amendment make merge orq's typed action, and automatic merge is not built), so each merge of the item's recorded lock is an act outside orq. Locks merged together share a `merge_at` and count once.
   - A rerun is counted only when it wrote a start row.
   - Shipcraft counts every `shipcraft red --redo` per lock. orq's own repair RED runs one and ends `ok`. The rest are redos outside orq. Fact 9 checked this on this repository: of 8 redos, 4 fall inside orq's repair REDs and 4 inside no RED session.
   - Sessions count every phase, `draft` included: each is a session orq started.
6. Why the gate (choice 6). Without Shipcraft's merge times, a wait that a merge ended looks open, and an item's total misses its merge wait. orq runs only in projects with Shipcraft (`orq run` needs it), so the gate costs little in real use. It also keeps item 019's and item 051's locked texts as they are.
7. Why the lines go before `  human minutes: not measured` (choice 7).
   - Effort is still not measured. The line stays and keeps its meaning.
   - Three locked files place their lines right after it (item 041's `ins` in `delivery.rs` and `report_shipcraft.rs`, item 051's draft line), and one splits the text at it and pins the footer (open decision (d)). Lines before it keep them valid.
   - The header lines go after the header's second line, so the median is the first number a reader sees, and no locked case that reads the end of an item's block meets them.
8. Why a new key (choice 8). Item 019 typed `human_minutes` as minutes of a person's work. A wait is not that. A new key keeps both meanings apart. Under `"version": 1` a later item may add keys (item 019). The key is left out when no item has an entry, so such a report prints today's JSON byte for byte.
9. Why optional keys (choice 9). A required key would turn an older Shipcraft's lock lines into skipped lines and drop their Shipcraft lines (fact 4). The cap keeps `merge_at * 1000` inside `Timestamp`'s range; past it the time is not a date orq can write.
10. Why "outside orq" (choice 10). Victor asked for his own time. The facts show a stop and a move, not who moved. With the delivery delegated, the orchestrating session may merge and rerun too. A gains page that calls these waits Victor's would overstate them.
11. Why the median leaves items out, and counts them (choice 11). An unmerged item has not finished waiting, and an open wait has no end. A merge with no `waiting` has an unknown wait before it; counting it as 0 would pull the median down. A median over them would mix partial sums. Printing the two left-out counts keeps the median honest where Shipcraft gives no `waiting` (fact 4: every merge with `ci = "github"`).
12. Why change six locked cases (choice 12). Four compare a parsed Shipcraft read with builders that lack two values Shipcraft 2.98.0 prints and their own fixture holds (fact 4). Two pin an exact text that this item extends. Items 007, 015 and 017 changed locked cases in place the same way, keeping their names.

## Behavior

### Shipcraft's lock line (`orq-adapter-shipcraft`, `lock_line`)

- After today's keys, `merge_at` and `waiting` are read when present. A non-negative integer sets `with_merge_at(secs)` or `with_waiting(secs)`, except a `merge_at` above 253402300799, which stays unknown. A missing key, `null`, a float, a negative number or any other type leaves it unknown.
- These two keys never make a line a skipped line, and nothing else in `parse_report` changes.

### The waits (`orq-core`, `outside_waits.rs`)

`Numbers::outside_waits()` returns one entry per item, in `items()` order. Every entry is `None` unless `delivery()` is `Some` and `measured()` is true. Then item `i` is read with its `ItemDelivery`, `delivery().items()[i]`, as below (an item with no recorded lock has no merge times, and is still read for its stop waits). Its entry is `None` when it has no wait and no merge time.

- Merge times: for each lock of `ItemDelivery::locks()` whose `recorded()` is true, whose `row()` is `Some` with `state()` `"merged"` and with `merge_at()` `Some(s)`: the time `Timestamp::from_unix_millis(s.saturating_mul(1000))`. Locks not recorded for the item (a PR's other locks, item 041) and locks in any other state are not read.
- Stop waits, in `attempts()` order: each attempt with an end row whose phase is `red`, `green` or `fix` and whose result is `refused`, `failed` or `wrong_test`, with or without a start row. Its `from` is the end row's `at`. Then:
  - the next start is the earliest start row (by `at`) of any other attempt of the item, of any phase, whose `at` is not before `from`;
  - when the result is `wrong_test` and the next start `is_repair()`, there is no wait;
  - the merge is the earliest merge time not before `from`;
  - the wait ends at the next start (`Rerun`) or the merge (`Merge`), the earlier one; when both are at the same time, `Rerun`; with neither, it is `Open` and has no `until`.
- Merge waits, after the stop waits, in `ItemDelivery::locks()` order: each lock read for the merge times whose `waiting()` is `Some(w)` with `w <= s`: `from` `(s - w).saturating_mul(1000)` ms, `until` `s.saturating_mul(1000)` ms, `Merge`, start `OutsideWaitStart::Merge { lock }` with the lock's id. A merge wait with the same `from` and `until` as an earlier merge wait of the item is left out (a stop wait never suppresses one). A lock whose `waiting` is `None` or above `s` lists no merge wait.
- `ms()` is `until - from` in ms (from the two `Timestamp`s' `unix_millis()`), `None` when open.
- `waited_ms()` is the length of the union of the closed waits' spans `[from, until]`.
- `item()`: the item's id. `open()`: the open waits. `merges()`: the distinct merge times. `merge_waits_unknown()`: the distinct merge times that no listed merge wait ends (its `until`). `reruns()`: the waits that end `Rerun`. `hand_repairs()`: the sum (`saturating_add`) of `redos()` over the rows of the item's recorded locks (any state), less the attempts whose start `is_repair()` and whose end is `ok`, at least 0. `sessions()`: the attempts with a start row, every phase. `repairs()`: those whose start `is_repair()`.
- `OutsideWaitStart::kind()` is `"stop"` or `"merge"`; `OutsideWaitEnd::name()` is `"rerun"`, `"merge"` or `"open"`.

`outside_median(all)` reads the `Some` entries:
- counted: `merges() > 0`, `open() == 0` and `merge_waits_unknown() == 0`. Their `waited_ms()`, sorted; the median is the middle value, or for an even count the two middle values' sum halved and floored. `median_ms()` is `None` when none is counted; `items()` is the count.
- `open_items()`: the entries with `open() > 0`.
- `unknown_items()`: the entries with `open() == 0`, `merges() > 0` and `merge_waits_unknown() > 0`.

### The text

When at least one entry of `outside_waits()` is `Some`, two lines come right after the header's second line (`orq report: items …`):
```
orq report: waits outside orq: median <m> over <k> merged items; left out: <o> with an open wait, <u> merged with no wait from Shipcraft (latency, not effort; a merge wait counts from the last passed CI, so it includes the review)
orq report: human minutes: not measured: orq knows when an item stopped and when it moved again, not when a person worked
```
`<m>` is `duration_text` of `median_ms()`, or `unknown`; `<k>`, `<o>` and `<u>` are `items()`, `open_items()` and `unknown_items()`. The second line is `orq report: human minutes: not measured: ` and `OUTSIDE_EFFORT`.

For an item whose entry is `Some`, these lines come right before its `  human minutes: not measured` line, one per wait in the order above, numbered from 1, then the summary:
- a closed stop wait: `  wait outside orq <k>: <phase> <attempt> <result> at <from>, until the <rerun|merge> at <until>: <duration>`;
- an open stop wait: `  wait outside orq <k>: <phase> <attempt> <result> at <from>, open: no later start row and no merge Shipcraft saw`;
- a merge wait: `  wait outside orq <k>: merge of lock <id>, from its last passed CI at <from>, until the merge at <until>: <duration>`;
- the summary: `  waits outside orq: <total> in all over <n> waits, overlaps counted once; open <o>; merge waits unknown <u>; actions outside orq: merges <m>, reruns <r>, hand repairs <h>; orq sessions <s>, repairs <p>`.

Times are `Timestamp`'s written form; durations are `duration_text`. The lock id goes through `shown` (control characters but tab dropped). Nothing else in the text changes: an item whose entry is `None` prints today's block, and `NOT_MEASURED` is unchanged.

### The JSON (`orq-cli`, `report_json`)

When at least one entry is `Some`, the document gets the top-level key `"outside_waits"`:
```
"outside_waits": {
  "median_ms": <number> | null,
  "median_items": <number>,
  "left_out_open": <number>,
  "left_out_merge_wait_unknown": <number>,
  "effort_not_measured": OUTSIDE_EFFORT,
  "items": [ {
    "item": <id>,
    "waits": [ {"kind": "stop" | "merge", "phase": <name> | null, "attempt": <number> | null,
                "result": <name> | null, "lock": <id> | null, "from": <time>, "until": <time> | null,
                "ended_by": "rerun" | "merge" | "open", "ms": <number> | null} ],
    "waited_ms": <number>, "open": <number>, "merge_waits_unknown": <number>,
    "outside_actions": {"merges": <number>, "reruns": <number>, "hand_repairs": <number>},
    "orq_actions": {"sessions": <number>, "repairs": <number>}
  } ]
}
```
`items` holds only the entries that are `Some`, in report order, each with its `item()`. `kind` is `kind()`, `ended_by` is `name()`, `phase` and `result` are `Phase::name` and `AttemptResult::name`. A stop wait has `phase`, `attempt` and `result` and a null `lock`; a merge wait the reverse. An open wait has `until` and `ms` null. Strings keep their characters (no `shown`), as item 041's JSON does. Without a `Some` entry the key is absent. `"human_minutes"` stays `null` on every item, and `"not_measured"` is unchanged.

### Docs (in the GREEN commit)

- `docs/specs/spec-04-cli.md`:
  - the `orq report` line adds: "and, when Shipcraft's read is measured, each item's waits outside orq (the stop rows to the next rerun or the merge, and Shipcraft's wait before each merge) with a median over the merged items; human minutes, the effort, stay not measured (item 054)";
  - the `orq report --json` line adds: "and a top-level `outside_waits` key when an item has a wait or a merge (item 054)";
  - the line that ends "human minutes stay open (roadmap)" ends instead "human minutes, the effort, stay not measured; waits outside orq are under `outside_waits` (item 054)".
- `docs/roadmap.md`, under "Idea: Numbers per item": `- Human minutes per item` becomes `- Human minutes per item: waits outside orq measured (item 054); effort stays not measured`.

## Limits and open points for later items (not tested here)

- Effort is not measured. orq knows when an item stopped and when it moved again. It does not know when a person read, worked or did something else. A measure of effort needs a person to record it, for example an answer with its time (item 053b).
- The footer's `not measured: human minutes: …` and `not measured: lead time …` lines stay in a report that now shows waits. They speak of the journal alone, which still has no row for a merge or for the time between runs; the waits come from Shipcraft's lines and the journal's stop rows (open decision (d)).
- "Outside orq" is not "Victor". A merge or a rerun by the orchestrating session counts the same as one by Victor.
- The merge wait counts from the last passed CI, so it holds the review (fact 5: median 196 s). The per-item line and the JSON's `"kind": "merge"` do not repeat this; only the header says so. A reader of the JSON takes a merge wait as an upper bound.
- With `ci = "github"` Shipcraft gives no `waiting` without `--github`; such a merge has no merge wait. It still ends stop waits and counts as a merge, and the item is left out of the median and counted in `<u>`. A merge Shipcraft did not see (`merge_not_observed`) has no `merge_at`: the item's stop waits may stay open, and the open line says "no merge Shipcraft saw".
- `merge_at` is whole seconds and a stop row's `at` has milliseconds. A merge in the same second as a stop, but after it, reads as before the stop: the wait stays open or ends at a later merge.
- After an `ok` end, a stop that writes no row (a cap, the merge-wait limit, a refusal before the next start row) is not a wait here. Only Shipcraft's merge wait covers the end of an item.
- A rerun that refuses before writing a row does not end a wait, and is not counted. A rerun after the merge writes no row (it cleans up), so it is not counted either.
- An `interrupted` end holds no wait: the time an item stood still after a crash is not counted.
- A hand repair is a redo outside orq's repair REDs. A RED session that ran `shipcraft red --redo` inside itself would count as one; none did among the 8 redos of fact 9. A repair RED that ran its redo and then did not end `ok` makes the count one too high. Rounds fixed by hand and answers are not counted as actions.
- If a later item adds automatic merge (ADR-009's amendment), its merges must be marked, or they count here as merges outside orq.
- Waits of two items at once both count; the report has no per-person timeline.
- Items before 0.2's pilot are in the median when Shipcraft saw their merge and its `waiting`.
- Live check: the change is a pure function of the journal and Shipcraft's lines, tested on Shipcraft's real output and real rows. After the merge, one tiny check: `orq report` on this repository prints the two header lines, and a median within a few minutes of fact 6's `10m 52s over 34` (newer items may move it, and fact 6 used the first draft's median rule). If it does not, the PR's author reports it before the next item.

## Frozen interface

In `crates/orq-core/src/delivery.rs`, added to `LockDelivery` (two private fields, `None` from `new`):
```rust
impl LockDelivery {
    /// Shipcraft's `merge_at`, unix seconds.
    pub fn with_merge_at(self, secs: u64) -> Self;
    /// Shipcraft's `waiting`, seconds from the last passed CI to the merge.
    pub fn with_waiting(self, secs: u64) -> Self;
    pub fn merge_at(&self) -> Option<u64>;
    pub fn waiting(&self) -> Option<u64>;
}
```

In the new `crates/orq-core/src/outside_waits.rs` (`mod outside_waits; pub use outside_waits::*;` after `pub use delivery::*;`):
```rust
pub const OUTSIDE_EFFORT: &str =
    "orq knows when an item stopped and when it moved again, not when a person worked";

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum OutsideWaitStart {
    Stop { phase: Phase, attempt: u32, result: AttemptResult },
    Merge { lock: String },
}
impl OutsideWaitStart {
    /// "stop", "merge".
    pub fn kind(&self) -> &'static str;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum OutsideWaitEnd {
    Rerun,
    Merge,
    Open,
}
impl OutsideWaitEnd {
    /// "rerun", "merge", "open".
    pub fn name(self) -> &'static str;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutsideWait { /* private: start, from, until, end */ }
impl OutsideWait {
    pub fn start(&self) -> &OutsideWaitStart;
    pub fn from(&self) -> Timestamp;
    pub fn until(&self) -> Option<Timestamp>;
    pub fn end(&self) -> OutsideWaitEnd;
    /// `until - from` in ms; `None` when open.
    pub fn ms(&self) -> Option<u64>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutsideWaits { /* private */ }
impl OutsideWaits {
    pub fn item(&self) -> &str;
    pub fn waits(&self) -> &[OutsideWait];
    pub fn waited_ms(&self) -> u64;
    pub fn open(&self) -> u32;
    pub fn merges(&self) -> u32;
    pub fn merge_waits_unknown(&self) -> u32;
    pub fn reruns(&self) -> u32;
    pub fn hand_repairs(&self) -> u32;
    pub fn sessions(&self) -> u32;
    pub fn repairs(&self) -> u32;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutsideMedian { /* private */ }
impl OutsideMedian {
    pub fn median_ms(&self) -> Option<u64>;
    /// The entries counted in the median.
    pub fn items(&self) -> u32;
    /// Left out: an open wait.
    pub fn open_items(&self) -> u32;
    /// Left out: no open wait, a merge with no wait from Shipcraft.
    pub fn unknown_items(&self) -> u32;
}

impl Numbers {
    /// One entry per item, in `items()` order (Behavior).
    pub fn outside_waits(&self) -> Vec<Option<OutsideWaits>>;
}

/// The median and the left-out counts over the entries (Behavior).
pub fn outside_median(all: &[Option<OutsideWaits>]) -> OutsideMedian;
```

`impl fmt::Display for Numbers` prints the text under Behavior. `orq report [--json]` keeps its arguments, exit codes and stderr. Unchanged and used by the tests: `Numbers::of`, `Numbers::with_delivery`, `Numbers::items`, `Numbers`'s `Clone`, `DeliveryRead::new`, `LockDelivery::new`, `LockDelivery::with_redos`, `PrDelivery::new`, `JournalRead::new`, `JournalRow::{Start, End}`, `Role`'s public fields `agent`, `model`, `effort`, `AttemptKey::new`, `AttemptStart::new`, `AttemptStart::with_lock`, `AttemptStart::with_repair`, `AttemptEnd::new`, `AttemptEnd::with_lock`, `Timestamp::from_unix_millis`, `ToolError::Missing`.

## Acceptance criteria (countable)

### The waits (`crates/orq-core/tests/outside_waits.rs`)

The preamble, exactly as below once `cargo fmt` has formatted it (one `#[test]` per criterion):
```rust
use AttemptResult::{Failed, Interrupted, Ok as EndOk, Refused, WrongTest};
use JournalRow::{End as E, Start as S};
use Phase::*;
use orq_core::*;

const T0: u64 = 1_796_000_000;
fn m(x: u64) -> Timestamp {
    Timestamp::from_unix_millis((T0 + x * 60) * 1000)
}
fn role() -> Role {
    Role {
        agent: "claude".into(),
        model: None,
        effort: None,
    }
}
fn s(item: &str, phase: Phase, n: u32, x: u64) -> AttemptStart {
    AttemptStart::new(AttemptKey::new(item, phase, n), &role(), m(x), "none")
}
fn e(item: &str, phase: Phase, n: u32, x: u64, result: AttemptResult) -> AttemptEnd {
    AttemptEnd::new(AttemptKey::new(item, phase, n), m(x), result)
}
fn lock(id: &str) -> String {
    format!(".shipcraft/locks/{id}.json")
}
/// A merged lock line: merged at minute `x`, with `w` minutes of waiting when given.
fn merged(id: &str, x: u64, w: Option<u64>) -> LockDelivery {
    let d = LockDelivery::new(id, "feature", "merged").with_merge_at(T0 + x * 60);
    match w {
        Some(w) => d.with_waiting(w * 60),
        None => d,
    }
}
fn numbers(
    rows: Vec<JournalRow>,
    locks: Vec<LockDelivery>,
    prs: Vec<PrDelivery>,
    f: Option<&str>,
) -> Numbers {
    Numbers::of(&JournalRead::new("/j", rows, vec![]), f)
        .with_delivery(Ok(Some(DeliveryRead::new(locks, prs, vec![]))))
}
fn lines(text: &str, prefix: &str) -> Vec<String> {
    text.lines()
        .filter(|l| l.starts_with(prefix))
        .map(str::to_owned)
        .collect()
}
```
`x` is in minutes. In this file `m(0)` is `2026-11-30T00:53:20.000Z`, so `m(x)` written out is that time plus `x` minutes (`m(2)` `2026-11-30T00:55:20.000Z`, `m(10)` `2026-11-30T01:03:20.000Z`). The waits below are written `Stop { … }` for `OutsideWaitStart::Stop { … }`, `Merge { lock: … }` for `OutsideWaitStart::Merge { lock: … }`, and `Rerun`, `Merge`, `Open` (as an end) for `OutsideWaitEnd::Rerun`, `OutsideWaitEnd::Merge`, `OutsideWaitEnd::Open`; the test writes them qualified. A row "start" is `S(s(…))`, "end" is `E(e(…))`.

The ids: `A` `aaaaaaaaaaaa`, `B` `bbbbbbbbbbbb`, `C` `cccccccccccc`, `D` `dddddddddddd`. The journal `W` holds, in this file order:
- item `a`: `red 1` start `m(0)`, end `refused` `m(2)`; `red 2` start `m(10)`, end `ok` `m(14)` `.with_lock(&lock(A))`; `green 1` start `m(15)` `.with_lock(&lock(A))`, end `ok` `m(20)`;
- item `b`: `red 1` start `m(0)`, end `ok` `m(5)` `.with_lock(&lock(B))`; `green 1` start `m(5)` `.with_lock(&lock(B))`, end `wrong_test` `m(8)`; `red 2` start `m(8)` `.with_repair(None)`, end `ok` `m(9)`; `green 2` start `m(9)` `.with_lock(&lock(B))`, end `failed` `m(12)`;
- item `c`: `draft 1` start `m(0)`, end `ok` `m(1)`; `red 1` start `m(0)`, end `ok` `m(4)` `.with_lock(&lock(C))`; `green 1` start `m(4)`, end `ok` `m(8)`; `fix 1` start `m(9)`, end `refused` `m(10)`;
- item `d`: `red 1` start `m(0)`, end `ok` `m(3)` `.with_lock(&lock(D))`; `green 1` start `m(3)`, end `ok` `m(6)`;
- item `e`: `draft 1` start `m(0)`, end `failed` `m(1)`; `red 1` start `m(0)`, end `interrupted` `m(2)`; `red 2` start `m(3)`, end `ok` `m(4)`.

Its Shipcraft locks `WL`: `merged(A, 40, Some(5))`, `merged(B, 30, Some(10)).with_redos(2)`, `LockDelivery::new(C, "feature", "closed").with_merge_at(T0 + 50 * 60)`, `merged(D, 20, None)`; no PR. "`n(W)`" is `numbers(W, WL, vec![], None)`.

1. The waits of `W`. `n(W).outside_waits()` has 5 entries:
   - `a`: `Some`, `item()` `"a"`, with 2 waits:
     - start `Stop { phase: Red, attempt: 1, result: Refused }` (its `kind()` `"stop"`), `from` `m(2)`, `until` `Some(m(10))`, end `Rerun`, `ms` `Some(480000)`;
     - start `Merge { lock: "aaaaaaaaaaaa".into() }` (its `kind()` `"merge"`), `from` `m(35)`, `until` `Some(m(40))`, end `Merge`, `ms` `Some(300000)`;
     - `waited_ms` 780000, `open` 0, `merges` 1, `merge_waits_unknown` 0, `reruns` 1, `hand_repairs` 0, `sessions` 3, `repairs` 0.
   - `b`: `Some`, `item()` `"b"`, with 2 waits (the `wrong_test` before the repair start is none):
     - `Stop { phase: Green, attempt: 2, result: Failed }`, `from` `m(12)`, `until` `Some(m(30))`, `Merge`, `ms` `Some(1080000)`;
     - `Merge { lock: "bbbbbbbbbbbb".into() }`, `from` `m(20)`, `until` `Some(m(30))`, `Merge`, `ms` `Some(600000)`;
     - `waited_ms` 1080000 (the overlap counts once), `open` 0, `merges` 1, `merge_waits_unknown` 0, `reruns` 0, `hand_repairs` 1 (redos 2 less one repair), `sessions` 4, `repairs` 1.
   - `c`: `Some`, `item()` `"c"`, with 1 wait: `Stop { phase: Fix, attempt: 1, result: Refused }`, `from` `m(10)`, `until` `None`, end `Open`, `ms` `None`; `waited_ms` 0, `open` 1, `merges` 0 (its closed lock has a merge time; it is not a merge), `merge_waits_unknown` 0, `reruns` 0, `hand_repairs` 0, `sessions` 4 (the draft counts), `repairs` 0.
   - `d`: `Some`, `item()` `"d"`, with no wait: `waited_ms` 0, `open` 0, `merges` 1, `merge_waits_unknown` 1 (a merge with no `waiting`), `reruns` 0, `hand_repairs` 0, `sessions` 2, `repairs` 0.
   - `e`: `None` (`draft`, `interrupted` and `ok` ends start no wait, and it has no lock).
   - `OutsideWaitEnd::{Rerun, Merge, Open}` are named `rerun`, `merge`, `open`.
2. The text of `W`. `n(W).to_string()`:
   - its third and fourth lines are exactly:
     - `orq report: waits outside orq: median 15m 30s over 2 merged items; left out: 1 with an open wait, 1 merged with no wait from Shipcraft (latency, not effort; a merge wait counts from the last passed CI, so it includes the review)`
     - `orq report: human minutes: not measured: orq knows when an item stopped and when it moved again, not when a person worked`
   - `lines(_, "  wait")` is exactly, in this order:
     - `  wait outside orq 1: red 1 refused at 2026-11-30T00:55:20.000Z, until the rerun at 2026-11-30T01:03:20.000Z: 8m 00s`
     - `  wait outside orq 2: merge of lock aaaaaaaaaaaa, from its last passed CI at 2026-11-30T01:28:20.000Z, until the merge at 2026-11-30T01:33:20.000Z: 5m 00s`
     - `  waits outside orq: 13m 00s in all over 2 waits, overlaps counted once; open 0; merge waits unknown 0; actions outside orq: merges 1, reruns 1, hand repairs 0; orq sessions 3, repairs 0`
     - `  wait outside orq 1: green 2 failed at 2026-11-30T01:05:20.000Z, until the merge at 2026-11-30T01:23:20.000Z: 18m 00s`
     - `  wait outside orq 2: merge of lock bbbbbbbbbbbb, from its last passed CI at 2026-11-30T01:13:20.000Z, until the merge at 2026-11-30T01:23:20.000Z: 10m 00s`
     - `  waits outside orq: 18m 00s in all over 2 waits, overlaps counted once; open 0; merge waits unknown 0; actions outside orq: merges 1, reruns 0, hand repairs 1; orq sessions 4, repairs 1`
     - `  wait outside orq 1: fix 1 refused at 2026-11-30T01:03:20.000Z, open: no later start row and no merge Shipcraft saw`
     - `  waits outside orq: 0s in all over 1 waits, overlaps counted once; open 1; merge waits unknown 0; actions outside orq: merges 0, reruns 0, hand repairs 0; orq sessions 4, repairs 0`
     - `  waits outside orq: 0s in all over 0 waits, overlaps counted once; open 0; merge waits unknown 1; actions outside orq: merges 1, reruns 0, hand repairs 0; orq sessions 2, repairs 0`
   - each `  waits outside orq:` line is followed by `  human minutes: not measured`; the line before `e`'s `  human minutes: not measured` starts with `  total:`;
   - `lines(_, "  human minutes: not measured")` has 5 lines, and the text has exactly 8 lines that start with `not measured:`;
   - `outside_median(&n(W).outside_waits())` has `median_ms()` `Some(930000)`, `items()` 2, `open_items()` 1, `unknown_items()` 1.
3. The gate and the filter. Let `P` be `Numbers::of(&JournalRead::new("/j", W, vec![]), None)`:
   - `P.outside_waits()` is 5 `None`; `P.clone().with_delivery(Ok(None))` and `P.clone().with_delivery(Err(ToolError::Missing { program: "shipcraft".into() }))` give 5 `None` too;
   - `P.clone().with_delivery(Ok(None)).to_string()` equals `P.to_string()`; in all three texts no line starts with `orq report: waits`, `orq report: human minutes`, `  wait outside orq` or `  waits outside orq`;
   - `numbers(W without items a, b, c and d, WL, vec![], None)` (only `e`): 1 `None`, and no such line;
   - `numbers(W, WL, vec![], Some("a"))`: its third line is `orq report: waits outside orq: median 13m 00s over 1 merged items; left out: 0 with an open wait, 0 merged with no wait from Shipcraft (latency, not effort; a merge wait counts from the last passed CI, so it includes the review)`;
   - `numbers(W, WL, vec![], Some("c"))`: its third line is `orq report: waits outside orq: median unknown over 0 merged items; left out: 1 with an open wait, 0 merged with no wait from Shipcraft (latency, not effort; a merge wait counts from the last passed CI, so it includes the review)`, and `outside_median` gives `median_ms()` `None`, `items()` 0, `open_items()` 1, `unknown_items()` 0;
   - `numbers(W, WL, vec![], Some("d"))`: its third line is `orq report: waits outside orq: median unknown over 0 merged items; left out: 0 with an open wait, 1 merged with no wait from Shipcraft (latency, not effort; a merge wait counts from the last passed CI, so it includes the review)`.
4. The boundaries. The ids: `F` `ffffffffffff`, `F2` `f2f2f2f2f2f2`, `G` `gggggggggggg`, `H` `"h\u{7}h"`, `J` `jjjjjjjjjjjj`, `X` `eeeeeeeeeeee`. The journal `Y`, in this file order:
   - item `f`: `red 1` start `m(0)`, end `ok` `m(2)` `.with_lock(&lock(F))`; `green 1` start `m(2)` `.with_lock(&lock(F))`, end `wrong_test` `m(5)`; `green 2` start `m(30)` `.with_lock(&lock(F))` (not a repair), end `ok` `m(35)` `.with_lock(&lock(F2))`;
   - item `g`: `red 1` start `m(0)`, end `ok` `m(1)` `.with_lock(&lock(G))`; `green 1` start `m(1)`, end `refused` `m(10)`;
   - item `h`: `red 1` start `m(0)`, end `refused` `m(8)`; `red 2` start `m(5)` `.with_repair(None)` (before the stop), end `ok` `m(9)` `.with_lock(&lock(H))`;
   - item `i` (no lock): `red 1` end `refused` `m(1)`, with no start row; `red 2` start `m(2)`, end `failed` `m(3)`;
   - item `j`: `red 1` start `m(0)`, end `ok` `m(1)` `.with_lock(&lock(J))`.
   With the locks `merged(F, 30, Some(0)).with_redos(2)`, `merged(F2, 30, Some(0))`, `merged(X, 25, Some(20))`, `merged(G, 5, Some(2))`, `merged(H, 20, Some(1))`, `merged(J, 20, None).with_waiting(T0 + 21 * 60)` (a `waiting` above its `merge_at`) and the PR `PrDelivery::new(7, &[F, X], 1, 0)`, `numbers(Y, …, None)` gives:
   - `f`: waits `Stop { phase: Green, attempt: 1, result: WrongTest }` from `m(5)` until `m(30)` `Rerun` (the tie with the merge is a rerun), then `Merge { lock: F.into() }` from `m(30)` until `m(30)`, `ms` `Some(0)`; F2's equal span is left out, and X (not recorded) is not read; `waited_ms` 1500000, `open` 0, `merges` 1, `merge_waits_unknown` 0, `reruns` 1, `hand_repairs` 2, `sessions` 3, `repairs` 0;
   - `g`: `Stop { phase: Green, attempt: 1, result: Refused }` from `m(10)`, `Open` (the merge at `m(5)` is before it), then `Merge { lock: G.into() }` from `m(3)` until `m(5)`; `waited_ms` 120000, `open` 1, `merges` 1, `merge_waits_unknown` 0, `reruns` 0, `hand_repairs` 0, `sessions` 2, `repairs` 0;
   - `h`: `Stop { phase: Red, attempt: 1, result: Refused }` from `m(8)` until `m(20)` `Merge` (the start at `m(5)` is not a rerun), then `Merge { lock: "h\u{7}h".into() }` from `m(19)` until `m(20)`; `waited_ms` 720000, `open` 0, `merges` 1, `merge_waits_unknown` 0, `reruns` 0, `hand_repairs` 0 (redos 0 less one repair, at least 0), `sessions` 2, `repairs` 1;
   - `i`: `Some` (an item with no lock still has its stop waits), `Stop { phase: Red, attempt: 1, result: Refused }` from `m(1)` until `m(2)` `Rerun`, `ms` `Some(60000)`, then `Stop { phase: Red, attempt: 2, result: Failed }` from `m(3)`, `Open`; `waited_ms` 60000, `open` 1, `merges` 0, `merge_waits_unknown` 0, `reruns` 1, `hand_repairs` 0, `sessions` 1 (the end with no start is not a session), `repairs` 0;
   - `j`: `Some`, no wait (its `waiting` is above its `merge_at`), `merges` 1, `merge_waits_unknown` 1, `waited_ms` 0, `open` 0, `reruns` 0, `hand_repairs` 0, `sessions` 1, `repairs` 0;
   - the text has the line `  wait outside orq 2: merge of lock hh, from its last passed CI at 2026-11-30T01:12:20.000Z, until the merge at 2026-11-30T01:13:20.000Z: 1m 00s`, and its third line is `orq report: waits outside orq: median 18m 30s over 2 merged items; left out: 2 with an open wait, 1 merged with no wait from Shipcraft (latency, not effort; a merge wait counts from the last passed CI, so it includes the review)`.

### Shipcraft's two keys (`crates/orq-adapter-shipcraft/tests/shipcraft_report_merges.rs`)

The file copies `shipcraft_report.rs`'s `support` module line, `FX`, `fake`, `cat`, `run` and `lines` as they are.

5. `run(FX)`:
   - its locks, in order, give `(merge_at(), waiting())`: `66a3beb6a1da` `(None, None)`; `2f681901527c`, `607770c8f440` and `dd9d9491528a` `(Some(1796600199), Some(213))`; `0f3aa6f2593d` `(Some(1796675750), Some(4222))`; its `skipped()` is `[7, 8, 9]`;
   - with `lines(&[f[0], <f[2] changed>])`, where `f` is FX's lines and `f[2]` is lock `2f681901527c`'s line, changed in turn to `"waiting":2.5`, `"waiting":-1`, `"waiting":"213"`, `"merge_at":null`, `"merge_at":253402300800` and `"merge_at":18446744073709551615`, and with both keys removed: each read gives exactly one lock, `2f681901527c`, an empty `skipped()`, and the changed value `None` (both `None` for the last), the other value as in FX.

### The command (`crates/orq-cli/tests/report_outside_waits.rs`)

The file copies `report_shipcraft.rs`'s `support` module line, `BIN`, `E`, `REAL`, `FX`, `CONFIG`, `SN`, `common`, `put`, `invoke`, `report`, `notices`, `value`, `config`, `fake` and `fixture_fake` as they are. `p` is `c.project.to_str().unwrap()`, and a call is written `report(&c, &[p, "017", "--json"])`, as in `report_shipcraft.rs`. A subcase may use its own `Case`.

6. Item 017. A case with `config`, `fixture_fake` and `put(REAL)`: `value(&report(&c, &[p, "017", "--json"]), SN)`:
   - `v["outside_waits"]` equals `{"median_ms":1289769,"median_items":1,"left_out_open":0,"left_out_merge_wait_unknown":0,"effort_not_measured":"orq knows when an item stopped and when it moved again, not when a person worked","items":[{"item":"017","waits":[{"kind":"stop","phase":"fix","attempt":1,"result":"refused","lock":null,"from":"2026-12-06T23:15:09.231Z","until":"2026-12-06T23:36:39.000Z","ended_by":"merge","ms":1289769},{"kind":"merge","phase":null,"attempt":null,"result":null,"lock":"2f681901527c","from":"2026-12-06T23:33:06.000Z","until":"2026-12-06T23:36:39.000Z","ended_by":"merge","ms":213000}],"waited_ms":1289769,"open":0,"merge_waits_unknown":0,"outside_actions":{"merges":1,"reruns":0,"hand_repairs":0},"orq_actions":{"sessions":3,"repairs":0}}]}`;
   - `v["items"][0]["human_minutes"]` is `null`.
7. The edge journal, an open wait, and no key without an entry or without Shipcraft. One case.
   - With `config`, `fixture_fake` and `let j = put(&c, E)`: `value(&report(&c, &[p, "--json"]), &(notices(&j) + SN))`: `v["outside_waits"]` equals `{"median_ms":null,"median_items":0,"left_out_open":0,"left_out_merge_wait_unknown":0,"effort_not_measured":"orq knows when an item stopped and when it moved again, not when a person worked","items":[{"item":"901","waits":[{"kind":"stop","phase":"fix","attempt":1,"result":"failed","lock":null,"from":"2026-12-06T10:12:30.500Z","until":"2026-12-06T10:20:00.000Z","ended_by":"rerun","ms":449500}],"waited_ms":449500,"open":0,"merge_waits_unknown":0,"outside_actions":{"merges":0,"reruns":1,"hand_repairs":0},"orq_actions":{"sessions":6,"repairs":0}}]}`; both items' `"human_minutes"` are `null`.
   - The same setup, `value(&report(&c, &[p, "902", "--json"]), &(notices(&j) + SN))`: no `"outside_waits"` key (a measured read with no entry).
   - With `config`, `fixture_fake` and `put(REAL)`, and `c.root.join("fx.jsonl")` rewritten as `json_and_text_keep_fix_redos_errors_unobserved_and_missing_rows` rewrites it, from FX with its line `f[2]` (lock `2f681901527c`) changed: `"state":"merged"` to `"state":"closed"` and `"merge_at":1796600199` to `"merge_at":null`: `value(&report(&c, &[p, "017", "--json"]), SN)["outside_waits"]` equals `{"median_ms":null,"median_items":0,"left_out_open":1,"left_out_merge_wait_unknown":0,"effort_not_measured":"orq knows when an item stopped and when it moved again, not when a person worked","items":[{"item":"017","waits":[{"kind":"stop","phase":"fix","attempt":1,"result":"refused","lock":null,"from":"2026-12-06T23:15:09.231Z","until":null,"ended_by":"open","ms":null}],"waited_ms":0,"open":1,"merge_waits_unknown":0,"outside_actions":{"merges":0,"reruns":0,"hand_repairs":0},"orq_actions":{"sessions":3,"repairs":0}}]}`.
   - With no `.shipcraft.toml` and `put(REAL)`: `value(&report(&c, &[p, "017", "--json"]), "")` has no `"outside_waits"` key (`v.get("outside_waits")` is `None`), and its stdout does not contain the substring `"outside_waits"`.
   - With `config` and no `shipcraft` on the case's `PATH` (no `fake`), `put(REAL)`: `value(&report(&c, &[p, "017", "--json"]), "")` has no key and no such substring, as above.

### Locked cases changed in place

8. `crates/orq-adapter-shipcraft/tests/shipcraft_report.rs` (item 041). Only its helpers change, so its four cases that call them (`reads_fixture_lock_and_pr_lines_in_order_and_records_skipped_lines`, `rejects_unreadable_headers_and_kinds_but_accepts_supported_meta`, `skips_bad_shapes_overflow_and_repeats_without_losing_later_valid_rows`, `checks_config_before_spawn_and_ignores_success_stderr`) expect the two keys:
   - `k2f()` ends with `.with_merge_at(1796600199).with_waiting(213)`;
   - in `dfx()`, `607770c8f440` and `dd9d9491528a` end with `.with_merge_at(1796600199).with_waiting(213)`, and `0f3aa6f2593d` with `.with_merge_at(1796675750).with_waiting(4222)`; `66a3beb6a1da` stays `LockDelivery::new("66a3beb6a1da", "feature", "closed")`.
   No other line of the file changes.
9. `crates/orq-cli/tests/report_shipcraft.rs` (item 041). Two cases keep their names and change only their expected text. Let `H1(m, k, o, u)` be the two header lines of Behavior with those values, `R` the line `orq report: items 1, attempts 3, skipped lines none` and `R2` `orq report: items 2, attempts 8, skipped lines 4, 9`.
   - `measured_text_joins_real_item_and_runs_shipcraft_once_in_each_checkout`: `expected` gets `H1("21m 29s", 1, 0, 0)` right after `R`, and these lines right before `  human minutes: not measured`, in both checkouts:
     - `  wait outside orq 1: fix 1 refused at 2026-12-06T23:15:09.231Z, until the merge at 2026-12-06T23:36:39.000Z: 21m 29s`
     - `  wait outside orq 2: merge of lock 2f681901527c, from its last passed CI at 2026-12-06T23:33:06.000Z, until the merge at 2026-12-06T23:36:39.000Z: 3m 33s`
     - `  waits outside orq: 21m 29s in all over 2 waits, overlaps counted once; open 0; merge waits unknown 0; actions outside orq: merges 1, reruns 0, hand repairs 0; orq sessions 3, repairs 0`
   - `measured_edge_json_preserves_item_objects_and_text_inserts_after_human_minutes`: its text gets `H1("unknown", 0, 0, 0)` right after `R2`, and right before item 901's `  human minutes: not measured`:
     - `  wait outside orq 1: fix 1 failed at 2026-12-06T10:12:30.500Z, until the rerun at 2026-12-06T10:20:00.000Z: 7m 29s`
     - `  waits outside orq: 7m 29s in all over 1 waits, overlaps counted once; open 0; merge waits unknown 0; actions outside orq: merges 0, reruns 1, hand repairs 0; orq sessions 6, repairs 0`
     Its JSON asserts do not change (`human_minutes` stays `null`; the nine item keys and `SC_E` hold).
   - Do not edit `TEXT_E`, `TEXT_REAL_017`, `INS_REAL`, `ins` or any other constant or helper: four other locked cases use them. In the two cases only, build the expected text from the constant with a new helper that inserts the `H1` lines after `R` (or `R2`) and the wait lines before the right `  human minutes: not measured`. The rest of the file does not change.

### Which case is which rule's boundary

- 1: every start rule (a rerun, a merge, an open wait, the repair after `wrong_test`, `draft`, `interrupted` and `ok` ends, a merge with no `waiting`), a closed lock with a merge time, the union, every count, hand repairs less a repair, `item()`, `kind()`, and a draft counted as a session.
- 2: the text, its places, an even median, the left-out counts, an entry with no wait, and that nothing else moves.
- 3: the gate (no Shipcraft, no config, a missing tool, a measured read with no entry), an odd median, `unknown over 0` for an open wait and for an unknown merge wait.
- 4: the tie, a merge before the stop, a clock moved back, a lock not recorded, two locks merged together, a 0 s wait, hand repairs and their floor at 0, `shown` on a lock id, an item with no lock, two stop waits in order, an end with no start, a `waiting` above `merge_at`.
- 5: the two keys, the shapes that leave them unknown without a skip, and the `merge_at` cap.
- 6 and 7: the JSON on real rows and Shipcraft's real lines, an open wait in the JSON, and the key's absence.
- 8 and 9: the locked cases that change (choice 12).
- Not pinned: the order of two stop waits whose attempts tie in `attempts()` order (none can); the JSON key order (item 019: serde_json's); a `draft` start that ends a stop wait as a rerun; a repair RED that did not end `ok`; a control character in a lock id in the JSON (kept as is).

### Locked cases the change could affect

- Changed in place (criteria 8 and 9): four cases of `crates/orq-adapter-shipcraft/tests/shipcraft_report.rs` through its helpers, and two cases of `crates/orq-cli/tests/report_shipcraft.rs`. The prototype found no other failing case among 910 (fact 7).
- Unchanged and passing (fact 7, and read again for this revision):
  - `crates/orq-core/tests/numbers.rs` and `numbers_draft.rs`: no Shipcraft read, so no new line; `NOT_MEASURED` is pinned and unchanged;
  - `crates/orq-core/tests/delivery.rs`: its locks have no `merge_at`, and its journal no stop row, so every entry is `None`; its `ins` anchor `  human minutes: not measured` still follows each block's last line before the Shipcraft lines;
  - `crates/orq-cli/tests/report.rs`: no `.shipcraft.toml`, so today's text and JSON;
  - the other cases of `report_shipcraft.rs`: `measured_real_json_contains_all_joined_lock_and_pr_fields` reads only `v["shipcraft"]`, which does not change; `json_and_text_keep_fix_redos_errors_unobserved_and_missing_rows` splits at `  human minutes: not measured\n` (the new header line has `report: human minutes: not measured:`, which does not match) and reads the lines after it, which do not change; the missing, failing, no-config and refusal cases have no measured read.
- `crates/orq-adapter-item-files/tests/item_areas.rs` AC 10 loads this file: its `Area:` line parses.
- `orq-arch`'s blueprint test: no new crate and no new dependency.

## Expected size

7 new test cases in three new files (criteria 1 to 7: core 4, adapter 1, command 2) and 6 changed cases (criteria 8 and 9): 13 of the budget of 18. Budget per criterion: criteria 1 to 7, one case each; criterion 8, four changed cases; criterion 9, two changed cases; 5 spare. Criterion 4 may split in two; criterion 7 stays one case, since its no-key subcases pass at RED. At RED all 13 fail (criterion 3's gate subcases pass today and share the case with its filtered medians). If the RED cannot cover a criterion within the budget, it stops before `shipcraft red` and reports.

Product lines (non-test code), predicted, per criterion:
- criteria 1 and 4: the stop waits, their ends, the merge waits, the union and the counts, hand repairs and unknown merge waits included, about 235 lines;
- criteria 2 and 3: the text, the header lines, the gate, the median and its left-out counts, about 155 lines (`numbers.rs` about 13 of them);
- criterion 5: two optional keys and the cap in `lock_line`, and the two fields with builders and getters in `delivery.rs`, about 32 lines;
- criteria 6 and 7: `report_json`'s new key, about 80 lines;
- criteria 8 and 9: no code past the above;
- docs: spec-04's three lines and the roadmap's one, about 6 lines.

About 500 product lines and 6 doc lines, the prototype's diff (about 460 with hand repairs, fact 7) plus this revision's additions (fact 11). At 1.44x (item 049a's overrun in `orq-core`) this item is about 720 lines, under the 1,000-line split rule, so it is not split. After the RED nothing moves.
