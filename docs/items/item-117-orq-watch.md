# Item 117: orq watch shows an item's live agent events

Lane: behavior
Area: agent, app, cli, json, refusal
Branch: item/117-orq-watch

A new command asked for by the desktop app, not a fix of shipped behavior: no `Fixes release:` line, `shipcraft red` without `--fix`. Item 116 makes each agent session of a `--queue` run write its normalized events, as they arrive, to `<Q>.orq/events/<project>-<id>/<n>-<role>.jsonl`. Nothing reads them yet. This item adds `orq watch <file> <project> <id>`. It reads an item's kept events files and prints them in `seq` order, a page at a time, with whether a run holds the item lock. Under `--json` it prints one `orq-watch` document, version 1, in the contract the app accepted: `schema`, `version`, `events[]`, `next` (an opaque cursor), `more`, `live` and `dropped_before`. `--after=<cursor>` and `--limit=<n>` page through the events. `--follow` prints JSON lines for a terminal. Without either, it prints a short text view. An unknown queue file or project is an `orq-error` v1 document with enumerated codes. The command reads without writing and takes no lock a run waits for: it holds the item lock only as a shared lock for one read, as `orq status` does (item 035). Five golden files pin the v1 bytes, in item 085's style. 18 new cases; one locked case changes in place (item 093's list of refusal codes gains the two new codes).

Status: draft by Claude, written on 2026-12-13 at 7ba8638 (main after items 098, 118, 119 and 101 merged, release 0.44.0, the suite in GitHub Actions since d23d5db). It is built on item 116's Frozen interface, from the item 116 doc as amended by its pre-RED review (uncommitted on that date). Item 116's GREEN does not exist yet, and the scratch clone its gate used was deleted. So this item's pre-RED gate (Measured, facts 6 to 9) rebuilt a GREEN prototype of item 116 from that doc's Behavior section, as a first commit in a scratch clone at 7ba8638, then built this item's RED and GREEN on top of it (Process). The item measured 423 added product lines with the docs, 609.12 at 1.44x, so no split. The owner approved item 117's contract and item 116's storage rules beforehand. On 2026-12-11 the owner also gave the orchestrating session full autonomy over the architecture items and the desktop app's contract, so the session decides each open point with the recommended default and lists it. The orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the lane is behavior. `orq` gains a command, a v1 document, two refusal codes and one argument key. The new cases fail against stubs: `ItemEvents::read` returns an empty page, `orq_app::watch::watch` an empty page, `watch_document` `null`, and `orq watch` is still a usage error. Not a fix of a shipped release.
- choice 2: no split. The gate measured 423 added product lines with the docs (419 without) from its item 116 commit to its GREEN, 609.12 at 1.44x (fact 8), under 1,000. That is 18 new cases and 1 changed in place, 19, under 24. If a split is ever needed, the seam is `--follow` and the text view (criteria 14 to 16) against the document. Number 123 is the first one no doc file and no doc text uses as an item: 120 and 121 are the fallbacks of items 101 and 099, and 122 is item 116's split.
- choice 3: the title. The placeholder's title is accurate and under 60 characters, so it stays.
- choice 4: the order. This item reads what item 116 writes. Item 116's RED and GREEN merge first, and this item's RED starts from a main that has them (Process re-checks it). It adds to `crates/orq-adapter-agent/src/events.rs`, the module item 116 creates. Codex sessions show only their `session_start` and `session_end` until item 122 maps codex's events (item 116's L1). This item does not wait for 122, and the app is told so (L1; item 116's open decision (c) recommends either waiting or saying so).
- choice 5: the arguments. `<file>` is the queue file, read by the same reader `orq status` uses, so it is refused the same way. `<project>` is the project's name in the queue file, not its path as in `orq run`, because the item lock and the events folder are keyed by that name. `<id>` must be an item id (1 to 40 of `a` to `z`, `0` to `9` and `_`, not starting with `_`, as `orq run` checks it). Any other id, such as `../901`, is a usage error before any path is built. The project must be one the queue file names, else the refusal `watch_project_unknown` (choice 11). The item need not be an entry of the queue file: an item with no run gives no events, not an error (the contract).
- choice 6: the page. The page's events are the kept events with `seq` above the cursor, in `seq` order, at most `--limit` (default 100, `WATCH_LIMIT`; 1 to 1,000, `WATCH_LIMIT_MAX`). A page never holds a gap: it ends before an event whose `seq` is not one more than the one before it. `more` is true when a kept event follows the page's last one. `dropped_before` is the page's first `seq` when that `seq` is more than the cursor plus one, so the events between them were written but are no longer kept. Otherwise it is `null`. Item 116 drops events in three ways: a file's oldest lines at its cap, whole sessions by retention, and a failed write that took a `seq`. Each gap therefore shows exactly once, on the page that starts after it (item 116 choice 12 leaves this folding to this item). The red and the draft files interleave, so the reader merges every kept file of the item before it pages. Interleaving never shows as a gap.
- choice 7: the read. Item 116 takes each `seq` and appends its line under one lock, so an event with a higher `seq` is never in a file before every lower one is. A reader that reads the files one after another can still see a later event in one file and miss an earlier one written to another file meanwhile. So the reader scans the item's files twice. It keeps only the events up to the highest `seq` of the first scan. Each of those was appended before the first scan read it, so the second scan holds every one of them that is still kept, and a gap among them is a real drop. Events past it come on the next page. One page costs two reads of at most 3 files of 1 MiB.
- choice 8: the cursor. `next` is a string, opaque to the reader. It is the decimal `seq` of the page's last event, or the cursor the page was read after when the page is empty. `--after` takes only a cursor `next` gave: decimal digits that fit a `u64`. Anything else is a usage error, so `-1`, `x`, an empty value and `18446744073709551616` are all refused. A cursor above the highest kept `seq` reads from the start, as `--after=0` does, and `next` then names the new history. That happens once every kept file is gone (item 122's cleanup, or by hand), when item 116 numbers from 1 again. Without this rule, a reader holding an old cursor would wait forever. A reader sees the restart as a `seq` lower than its cursor.
- choice 9: `live`. It is true exactly when a run holds the item lock `<file>.orq/items/<project>-<id>.lock`, probed as `orq status` probes it, without taking it. A lock that cannot be read counts as not live (L4). The lock is probed before the events are read. A run writes its `session_end` before its process ends and drops the lock, so probing first rules out a run that ends between the two reads: `live: false` with no `session_end` then does not come from the reader looking between the last event and the release. A run that starts between the two reads can show its first events with `live: false` until the next page (L9). Apart from that, it means the session wrote no end: the run died (for example a SIGKILL), or item 116 turned the session's file off after a failed write (its choice 14; L9).
- choice 10: what the reader skips. It opens every file of `events/<project>-<id>/` whose name is `<n>-<role>.jsonl` (`<n>` digits, `<role>` not empty) with `O_NOFOLLOW` and `O_NONBLOCK`, in `<n>` order. It reads a file only when the opened file is a regular file, so a FIFO never blocks and a link is never followed. A file that cannot be opened or read is skipped, never an error. It reads at most 4 MiB of each file and drops the text after the last newline, which is a line still being written. A line is kept when it is a JSON object with `seq` an integer from 1, `at`, `role`, `agent`, `kind` and `summary` strings, `truncated` a boolean, `model` a string or `null`, and `text` and `result` strings when present. Only those keys are kept. The reader checks types only: it passes item 116's values through without checking their lengths, so the limits of `summary` and `text` in Frozen interface are item 116's writer's, and a line orq did not write can exceed them. When two lines share a `seq`, the first in `<n>` order and then line order wins. Every other line is skipped. Other names (`.tmp`, `notes.jsonl`, `x-red.jsonl`) are not read.
- choice 11: the refusals and their codes (ADR-012's amendment: a reader treats an unknown code as `refused`). Each is three lines on stderr, exit 1. Under `--json` each is an `orq-error` v1 document on stdout with `command` `watch` and an empty stderr. The queue file's own refusals keep their codes (`queue_file_missing`, `queue_file_unreadable`, `queue_file_invalid`, `queue_file_inside_project`) and texts. Two codes are new: `watch_project_unknown`, for a project the queue file does not name (args `file`, `project`), and `events_unreadable`, for an `events` folder or item folder that is a link or not a folder, or that cannot be listed (args `file`, `project`, `item`). A missing folder is no events, not a refusal. The new argument key is `project`. The texts are in Frozen interface. `argument_not_utf8` (item 082's argv check) applies as to every command.
- choice 12: the document. It has exactly the keys of the accepted contract: `schema` (`orq-watch`), `version` (1), `events`, `next`, `more`, `live` and `dropped_before`, printed as every v1 document is (pretty, keys sorted, one trailing newline). It does not echo the file, project or id, so the contract stays as accepted (open decision (f)). Each event is the line as item 116 wrote it, with the keys of choice 10. `model` can be `null` (item 116's open decision (i)), and `kind` and `result` are open sets. `review` is a role the contract lists that nothing writes yet (item 116's L5).
- choice 13: `--follow`. It prints each event after `--after` (default 0) as one compact JSON line, the event object alone with no document, and flushes after each. It reads again every 500 ms (`FOLLOW_POLL`) while the item lock is held. It ends with exit 0 once a read finds the lock not held and no event left after the cursor. When stdout cannot be written (a closed pipe), it stops at once with exit 0. A refusal is printed as three lines on stderr, exit 1. It is for a terminal, not a contract, and its lines carry no schema version (spec-04's version rule is for documents): it takes neither `--json` nor `--limit`, and either together with it is a usage error. The app pages with `--json`.
- choice 14: the text view, not a contract. The first line is `orq watch <project> <id>: live` (or `not live`). Then `events before seq <n> were dropped` when `dropped_before` is set. Then one line per event: `<seq> <at> <role> <kind> <summary>`, or `no events`. Then `more: orq watch <file> <project> <id> --after=<next>` when `more` is true.
- choice 15: where the code lives (ADR-012). The file reader is `ItemEvents::read` in `orq_adapter_agent::events`, beside item 116's writer, so one module owns the line's shape. The use case `orq_app::watch::watch` reads the queue file, checks the project, probes the item lock and reads the page. `follow` and `watch_text` are in `orq_app::watch`, and the builder `orq_app::json::watch_document` is in `orq_app::json`. `orq-cli` parses argv, prints and picks the exit code. The schema name, the version, the two codes and the argument key live in `orq-core`, beside `ERROR_SCHEMA` and `refusal_code`. `orq-app`'s new public items name no adapter type (item 099's guard): `WatchPage` holds `serde_json::Value`s, and the functions take paths and text.
- choice 16: `orq watch` runs inside an agent session. It reads only, like `orq status` and `orq pending`, so `ORQ_SESSION` does not refuse it.
- choice 17: the golden files. Five new files in `crates/orq-cli/tests/fixtures/json-v1/`, one per state the contract names: `orq-watch-live.json`, `orq-watch-finished.json`, `orq-watch-dead.json`, `orq-watch-no-run.json` and `orq-watch-paged.json`. They are pinned by a new test file, `crates/orq-cli/tests/watch_snapshots.rs`, with item 085's comparison and its `.seen.json` on failure. Item 085's locked `json_snapshots.rs` is left alone. The events files are written by hand with fixed `at` values, so the bytes are fixed. Criterion 18 checks that the reader reads what item 116's writer really writes, so the hand-written files cannot drift from the writer unnoticed. The RED adds the golden files and one sentence of the folder's README.
- choice 18: Area `agent, app, cli, json, refusal`. `json` is there because the item adds a v1 document, as the golden folder's README asks, and `refusal` because it adds two refusal codes to `orq-core`'s closed set, as item 093 did (the only earlier item to name `core` as an area is item 083). The GREEN edits `crates/orq-adapter-agent/src/events.rs`, `crates/orq-app/src/watch.rs` and `json.rs`, `crates/orq-cli/src/main.rs`, `crates/orq-core/src/lib.rs` and `docs/specs/spec-04-cli.md`, and the RED adds one line to `crates/orq-app/src/lib.rs`. Shared files:
  - `events.rs`, with item 116, which creates it. This item comes after item 116.
  - `crates/orq-app/src/lib.rs`, whose crate gains the public module `watch`. Item 099 (Area `app, arch`) judges `orq-app`'s public surface but edits `rules.rs`, `queue.rs` and `run.rs` there, so no hunk overlaps. The queue runs the two one after the other, since both have the area `app`.
  - `docs/specs/spec-04-cli.md`. Item 101 edited it and merged at 7ba8638, and this item edits other bullets.

Open decisions for Victor (the orchestrating session took them as above; each is raised in the PR):
- (a) choice 6: a page ends before a gap, and `dropped_before` names the gap on the page that starts after it. The alternatives were one `dropped_before` for the item's oldest loss only, which hides a capped file in the middle of the history, and pages that run across gaps with a list of gaps (a new key).
- (b) choice 8: a cursor above the highest kept `seq` reads from the start, against returning nothing until new events pass the old cursor, which loses them.
- (c) choice 11: an `events` folder or item folder that is a link or not a folder is refused with `events_unreadable`, against showing no events, which would hide a tampered folder behind "no run".
- (d) choice 9: an item lock that cannot be read shows `live: false`, against a refusal, which would make the whole page unreadable for a lock file problem that `orq status` already shows.
- (e) choices 6 and 13: `--limit` defaults to 100 with a maximum of 1,000, and `--follow` reads every 500 ms. The alternatives were a smaller page, or no maximum (one page could then be 3 MiB of events).
- (f) choice 12: the document has only the contract's keys, against also echoing `file`, `project` and `item` as `orq-answer` echoes `file` (allowed as an addition at any time).
- (g) choice 4: codex sessions show only their start and end until item 122, and this item does not wait for item 122.

The file is `docs/items/item-117-orq-watch.md`, so the branch is `item/117-orq-watch`. Run it with plain `orq run`, or a queue entry without `--draft`, from a main that has item 116's GREEN. This item needs item 116.

Sources:
- AGENTS.md (the Shipcraft block; format and lint), `.shipcraft/briefs/red.md` and `green.md`; `docs/README.md` (the items folder).
- ADR-012 and its amendments (`adr-012-amendment-json-errors.md`: the `orq-error` contract and new codes; `adr-012-amendment-json-snapshots.md`: golden files edited by a RED only; `adr-012-amendment-orq-app.md`: what lives in `orq-app`); ADR-011's command runner amendment (an agent session keeps its own supervision, which this item does not touch); `docs/specs/spec-04-cli.md` (the commands, the v1 rule, the `orq-error` document, exit codes, "What orq writes" and its link rules).
- Items 027 (the item lock), 028 (`orq status`'s read without writing), 064 (`ItemLockFiles::probe`), 082 and 093 (refusal codes, argument keys, `refusal_kinds.rs`), 085 (the golden files and their README), 098 and 119 (the latest JSON additions and the house format), 099 (`orq-app`'s public surface guard), 101 (non-blocking opens of a step file), 116 (the events file: its place, its line, `seq`, the cap, retention, its L1, L5 and open decisions (c) and (i)).
- Code read at 7ba8638: `crates/orq-adapter-agent/src/lib.rs` (`AgentCli`, `run_session`, `Drain`, `supervise`, `read_claude`, `DraftCli`), `crates/orq-app/src/lib.rs`, `read.rs` (`status`, the queue file read), `json.rs` (`refusal_document`, `usage_document`), `run.rs` (`wire`, `QueueRun`); `crates/orq-cli/src/main.rs` (`main`, `status`, `once`, `is_item_id`, `refuse`, `usage_error`, `show`), `answer.rs`, `pending.rs`; `crates/orq-core/src/lib.rs` (`refusal_code`, `RefusalCode`, `refusal_arg`, `Refusal`, `ERROR_SCHEMA`, `ToolError`), `crates/orq-core/src/pending.rs` (the open decisions heading); `crates/orq-adapter-journal/src/item_locks.rs` (`probe`, `held_items`); `crates/orq-platform/src/lib.rs` and `links.rs` (`open`, `OpenFlags`, `folders`); the tests `crates/orq-cli/tests/json_snapshots.rs`, `status_held_locks.rs` (holding a lock in a test), `fixtures/run_support.rs`, `fixtures/json-v1/README.md`, `crates/orq-core/tests/refusal_kinds.rs` and `refusal_codes.rs`, `crates/orq-adapter-agent/tests/fixtures/support.rs`.

## Discovery card

- Problem:
  - The desktop app wants to show what an item's RED or GREEN is doing while it runs. Item 116 writes the events, but no command reads them: the app would have to read orq's own files and guess their rules (the cap, retention, the interleaved files, a line still being written, a dead run).
- Success signal:
  - `orq watch --json` prints the `orq-watch` v1 document in the five states the contract names, byte for byte (criteria 1 to 5);
  - pages walk an item's whole history in `seq` order across interleaved files, each gap is named once by `dropped_before`, and a stale cursor starts again (criteria 6 to 8);
  - the reader keeps only whole, well-formed lines, and a FIFO or a link never blocks or redirects it (criteria 9 and 10);
  - a linked events folder, an unknown project and a bad queue file are `orq-error` documents with their codes, and bad arguments are usage errors (criteria 11 to 13);
  - the text view and `--follow` work as choices 13 and 14 say (criteria 14 to 16), and `orq watch` writes nothing and runs inside an agent session (criterion 17);
  - what item 116's writer writes reads back through the use case (criterion 18), and every locked case passes but item 093's list of codes, changed in place (criterion 19).
- Out of this item:
  - codex's event mapping and the cleanup of a merged item's events (item 122); review sessions' events (item 116's L5); the desktop app's own code; an MCP tool; events in `orq status` or `orq pending`.
- Process:
  - Pre-RED gate (the orchestrating session, on main at 7ba8638, in a scratch clone with its own target folder, deleted afterwards). Item 116's GREEN was not on main, so the gate first rebuilt a prototype of it as the clone's first commit (fact 6): item 116's Frozen interface and its Behavior for claude's stream, the masking, the cut, the cap, retention, the shared `seq`, the item lock's key and the `wire` change in `run.rs`, with the two argv cases changed in place. It did not write item 116's 18 new cases, which are item 116's own gate. Then it built this item's RED state as Behavior says, and its GREEN state on top. It checks: `cargo fmt --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` clean on both; at RED, `env -u ORQ_SESSION cargo test --workspace --locked --no-fail-fast` fails exactly criteria 1 to 19 and every other case passes; at GREEN the same run passes (when the one-minute load is below 10). It records `git diff --no-renames --numstat` from the item 116 commit to the GREEN, without tests. If the product lines times 1.44 exceed 1,000 (above 694 raw lines), or the cases exceed 24, it stops and reports.
  - Re-checks of this item's anchors at the RED's main, by text:
    - item 116's GREEN is merged: `crates/orq-adapter-agent/src/events.rs` exists with `ItemEvents::new(folder, key)`, the five constants and `mask`;
    - `<Q>.orq/events/<project>-<id>/<n>-<role>.jsonl` and the line's keys are as item 116's Frozen interface says, with `seq` taken and appended under one lock (its choice 7);
    - `ItemEvents` holds the queue folder and the key, and has no `read`;
    - `RefusalCode::ALL` holds 16 codes ending with `CommandDeadline`, `refusal_arg` ends with `ITEM`, and `crates/orq-core/tests/refusal_kinds.rs`' `every_kind_has_its_frozen_name` pins 16;
    - `orq-cli`'s `main` has no `watch` arm, and `once` and `is_item_id` are as at 7ba8638;
    - `crates/orq-cli/tests/fixtures/json-v1/` holds no `orq-watch-*` file;
    - `docs/items` holds no other `item-117-` file;
    - if item 099 merged first, `orq-arch`'s `app_surface.rs` judges `orq-app`'s public items, and `watch.rs`'s public items name no adapter type.

    If one moved, or item 116 changed its Frozen interface or its line, this file is amended before the RED.
  - The RED adds the stubs, in their final signatures (Frozen interface):
    - in `orq-core`, the constants `WATCH_SCHEMA`, `WATCH_VERSION`, `refusal_code::WATCH_PROJECT_UNKNOWN`, `refusal_code::EVENTS_UNREADABLE` and `refusal_arg::PROJECT`, but not the two `RefusalCode` variants, so criterion 19 fails;
    - in `events.rs`, `EventPage`, and `ItemEvents::read` returning an empty page with `after` 0;
    - in `orq-app`, `pub mod watch;` with the three constants, `WatchPage`, `cursor` returning `None`, `watch` returning an empty page, `follow` returning `Ok(())` and `watch_text` returning `""`, and `json::watch_document` returning `Value::Null`.

    It changes no other product code, and `orq-cli` gets no `watch` arm. It adds the five golden files and one sentence to the golden folder's README (Docs), and changes criterion 19's case in place. It writes `crates/orq-cli/tests/fixtures/watch_support.rs`, `watch_snapshots.rs` (criteria 1 to 5), `watch.rs` (criteria 6 to 17) and `crates/orq-app/tests/watch_use_case.rs` (criterion 18). It runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`, then `shipcraft red` (no `--fix`), and commits the tests, the golden files, the README, the stubs and the lock in one commit, `test: RED for item 117`.
  - The GREEN fills the stubs, adds the two `RefusalCode` variants and the `watch` arm, and edits `spec-04-cli.md`. It runs `cargo fmt`, clippy, and the affected tests with `--locked`:
    - `cargo test -p orq-core -p orq-adapter-agent -p orq-app -p orq-arch --locked`;
    - for `orq-cli`, `cargo test -p orq-cli --locked --test watch --test watch_snapshots --test json_snapshots --test json_errors --test status --test argv_utf8 --test short_flags`.

    Before committing, it records `git diff --no-renames --numstat` without tests, for the PR body. If the added product lines times 1.44 exceed 1,000 (above 694 raw lines), it stops with no commit and reports. Otherwise it makes one commit.
  - After the merge, the orchestrating session sends the desktop app's session the text of "For the desktop app" below. It also records in Hands-off that `orq watch` and `orq-watch` v1 exist, with the codes `watch_project_unknown` and `events_unreadable` (item 117).

## Measured for this item

Facts 1 to 5 were read at 7ba8638 on 2026-12-13. Facts 6 to 9 are the pre-RED gate, run on 2026-12-13 at 7ba8638, on macOS, in a scratch clone with its own target folder (deleted afterwards), with this file and item 116's doc copied into its `docs/items`.

1. Nothing reads `<Q>.orq/events/` at 7ba8638: item 116 is not merged, and `orq`'s `main` dispatches `run`, `report`, `status`, `queue`, `pending` and `answer` only. Any other first argument prints `orq: usage: orq run <project> <item> [--dry-run] | orq --version`, exit 2.
2. `RefusalCode::ALL` holds 16 codes, and `crates/orq-core/tests/refusal_kinds.rs`' `every_kind_has_its_frozen_name` pins that length and the names in order. `refusal_codes.rs`' `refusal_codes_and_document_names_are_frozen` lists its own constants and does not check that the list is complete, so it holds the new ones unchanged. `refusal_arg` has 7 keys, and `refusal_codes.rs` lists them without checking that the list is complete.
3. `ItemLockFiles::probe(project, id)` reads whether a lock is held without taking it, and returns `None` when no lock file exists. `orq status` reads `live` the same way (`held_items`).
4. Item 116's Frozen interface writes one JSON object per line ended by `\n`, keys by name (serde_json without `preserve_order`), and takes `seq` and appends its line under one item-wide lock (its choice 7). Its files are `<n>-<role>.jsonl` with `create_new`, and its cap rewrite renames a `.tmp` over the file (its choice 12).
5. The JSON documents of `orq` print pretty with sorted keys and one trailing newline (`show_json`). `serde_json::to_string_pretty` of the `json!` builder gives the same bytes as a hand-written file with two-space indents.
6. The gate's base: item 116's GREEN rebuilt from its doc in the scratch clone, as one commit on 7ba8638. It adds `events.rs` (599 lines), changes `lib.rs` (120 added, 14 removed) and `run.rs`'s `wire` (13 added, 2 removed), and changes `argv.rs`' two claude cases in place. `cargo fmt --check` and clippy are clean, and `cargo test -p orq-adapter-agent --locked` passed every case. It is not item 116's gated prototype (which was deleted): it was not checked against item 116's 18 new cases, which were not written here. It matches item 116's Frozen interface and its line, and criterion 18 checks that its file reads back.
7. The gate's RED state (the stubs of Process: `events.rs` 27 added lines with the `after` field, `orq-app` `watch.rs` 68, `json.rs` 5, `lib.rs` 1, `orq-core` 9; the five golden files, the four test files and criterion 19's change in place; the golden README's sentence, which Process puts in the RED, was added in the gate's GREEN state, and no case reads it):
   - `cargo fmt --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` were clean;
   - `env -u ORQ_SESSION cargo test --workspace --locked --no-fail-fast` (one-minute load about 4) passed 1,404 and failed 19 over 349 test binaries, exactly criteria 1 to 19. Criteria 1 to 17 failed on `orq watch`'s usage exit 2 (criterion 15 at once, with "no line for seq 2", since `orq` exited and closed stdout), criterion 18 on the stub's empty page, and criterion 19 on `16` against `18`.

   The `after` field of `EventPage` was added to the stub after that run and checked with fmt and clippy only. It is one field of a struct that no RED test reads.
8. The gate's GREEN state: fmt and clippy were clean. The 18 new cases and criterion 19 passed on their own first: `watch.rs` 12 in 1.41 s, `watch_snapshots.rs` 5 in 0.03 s, `watch_use_case.rs` 1 in 0.20 s. `git diff --no-renames --numstat` from the item 116 commit to the GREEN, without tests:
   - 423 added and 4 removed with the docs, 419 added and 1 removed without them; of these, the golden README's line (1 added, 1 removed) is the RED's, and the rest, 422 added and 3 removed from the item 116 commit to the GREEN without that line, still holds the RED's stubs and its `pub mod watch;` line, so the GREEN's own diff is smaller;
   - `crates/orq-adapter-agent/src/events.rs`: 147 added and 1 removed;
   - `crates/orq-app/src/watch.rs`: 181; `json.rs`: 13; `lib.rs`: 1;
   - `crates/orq-cli/src/main.rs`: 62;
   - `crates/orq-core/src/lib.rs`: 15;
   - `docs/specs/spec-04-cli.md`: 3 added and 2 removed; the golden folder's README: 1 changed line.

   423 x 1.44 = 609.12, under 1,000; 19 cases, under 24. Tests: 1,050 lines (`watch.rs` 430 with criterion 12's `--follow` refusal, added after the full runs and run alone at RED, where the file's 12 cases failed, and at GREEN, where they passed; `watch_support.rs` 169, `watch_use_case.rs` 121, `watch_snapshots.rs` 112, the five golden files 215, `refusal_kinds.rs` 3 added and 1 removed).
9. The gate's full GREEN run, with this file and item 116's doc in the clone's `docs/items`: `env -u ORQ_SESSION cargo test --workspace --locked --no-fail-fast` (one-minute load about 4) passed 1,423 and failed 0 over 349 test binaries. That includes `orq-arch` whole, `json_snapshots.rs`, `json_errors.rs`, every `status*`, `queue*`, `pending*`, `answer*` and `run_*` file, item 005's `argv.rs` and `outputs.rs`, and `repository_items_keep_loading_with_cards`. A first full run at the same load failed one case, item 030's `two_children_survive_invalid_file_and_queue_group_interrupt_without_starting_third` (`crates/orq-cli/tests/queue.rs`). Its 30 s wait for two live children timed out after its second child ended with exit 1. That case reads no event and no new code path; `queue.rs` run alone right after passed 3 times out of 3 (about 1.8 s each), and the RED's full run and the second full run passed it.

## Behavior

### `orq-core` (`crates/orq-core/src/lib.rs`)

- `WATCH_SCHEMA` (`"orq-watch"`) and `WATCH_VERSION` (1), beside `ERROR_SCHEMA`.
- `refusal_code::WATCH_PROJECT_UNKNOWN` and `refusal_code::EVENTS_UNREADABLE`, with the variants `RefusalCode::WatchProjectUnknown` and `RefusalCode::EventsUnreadable` appended to `ALL`, after `CommandDeadline`, in that order.
- `refusal_arg::PROJECT` (`"project"`).

### `orq-adapter-agent` (`crates/orq-adapter-agent/src/events.rs`)

- `EventPage` and `ItemEvents::read(after, limit)` as in Frozen interface. `read` scans the item's folder twice (choice 7). Each scan:
  - gives no events when `events` or `events/<key>` does not exist, or when the key is one item 116 refuses;
  - fails with `ToolError::Failed { what: "item events", detail }` when either path is a symlink (`<path> is a symlink`) or not a folder (`<path> is not a folder`), when its metadata cannot be read (`cannot read <path>: <error>`), or when the folder cannot be listed (`cannot list <path>: <error>`);
  - otherwise reads the files of choice 10. A listed file that cannot be opened or read (removed by item 116's retention after the listing, a link refused by the no-follow open, or any platform where the open is unsupported) is skipped, never an error.

  `read` then takes the events up to the first scan's highest `seq`. It reads a cursor above that `seq` as 0 (choice 8) and builds the page of choice 6 with `limit` at least 1. The page's `after` is the cursor it was read after.

### `orq-app`

- `watch.rs` (new, `pub mod watch`): the constants, `WatchPage`, `cursor`, `watch`, `follow` and `watch_text` as in Frozen interface.
  - `watch` reads the queue file with `QueueFile::new().read` (the queue file's refusals, unchanged), refuses a project the file does not name (choice 11), probes the item lock (`ItemLockFiles::probe`; an error or no lock file is not live), then calls `ItemEvents::new(&spec.folder(), "<project>-<id>").read(after, limit.clamp(1, WATCH_LIMIT_MAX))` and turns its error into `events_unreadable` with the error's detail as `why`. `next` is the last event's `seq`, else the page's `after`.
  - `follow` calls `watch` with `WATCH_LIMIT_MAX` from `after`, hands each event to `emit`, moves the cursor to `next`, reads again at once while `more` is true or while the lock is not held and the last page had events, sleeps `FOLLOW_POLL` while the lock is held, and returns once a page is empty with the lock not held, or when `emit` returns false.
  - `watch_text` is choice 14.
- `json.rs`: `watch_document(page)` builds `{schema, version, events, next, more, live, dropped_before}`.
- `lib.rs`: `pub mod watch;`. No `pub use` is added.

### `orq-cli` (`crates/orq-cli/src/main.rs`)

- `main` dispatches `watch` to a new `watch(args)`. `--json` may stand anywhere and repeat. `--follow`, `--after=<cursor>` (through `orq_app::watch::cursor`) and `--limit=<n>` (digits, 1 to `WATCH_LIMIT_MAX`) are each taken once. Any other argument starting with `-` is a usage error, and so are not exactly three positional arguments, an id that `is_item_id` refuses, and `--follow` with `--json` or `--limit`. Each usage error prints the usage line of Frozen interface through `usage_error("watch", json, …)`, exit 2.
- Without `--follow`, it prints `watch_document` through `show_json` under `--json`, else `watch_text` through `show`, exit 0. A refusal goes through `refuse("watch", json, …)`, exit 1.
- With `--follow`, it calls `follow` with an `emit` that writes the event's compact JSON and a newline to stdout and flushes, returning false when the write fails. It exits 0 when `follow` returns, or prints a refusal as three lines on stderr and exits 1.

### Docs

- In the RED commit: `crates/orq-cli/tests/fixtures/json-v1/README.md`'s first paragraph gains, after "…, each version 1.": "The five `orq-watch-*.json` files are what `orq watch --json` prints, version 1, for the fixed inputs of `crates/orq-cli/tests/watch_snapshots.rs`: live, finished, dead, no run and paged (item 117)."
- In the GREEN commit, `docs/specs/spec-04-cli.md`:
  - "## Behavior" gains, before the `orq doctor` bullet, this bullet:

    - `orq watch <file> <project> <id> [--json] [--after=<cursor>] [--limit=<n>] [--follow]`: the events that item 116 wrote for the item's agent sessions under `<file>.orq/events/<project>-<id>/`, in `seq` order, a page at a time (`--limit`, 1 to 1000, default 100), after the opaque cursor `--after` (a page's `next`), with whether a run holds the item lock (`live`); `<project>` is the queue file's name of the project. With `--json`, one `orq-watch` document, version 1: `events` (each as item 116 wrote it: `seq`, `at`, `role`, `agent`, `model`, a string or `null`, `kind`, an open set, `summary`, `truncated`, and `text` and `result` when present), `next`, `more`, `live` and `dropped_before` (the first event's `seq` when the events between the cursor and it are no longer kept, else `null`). A page never holds a gap: it ends before one, and the next page names it. An item with no run or no events gives `events: []` and `live: false`; a session that wrote no end (a run that died, or an events file turned off after a failed write) shows `live: false` with no `session_end`; a cursor past the highest kept `seq` reads from the start. `--follow` prints each event as one JSON line, for a terminal (not a contract), and ends once no run holds the item lock and no event is left; it takes neither `--json` nor `--limit`. Without either, a short text view. It reads without writing and takes no lock a run waits for (it holds the item lock only as a shared lock for one read, as `orq status` does, item 035), never follows a link under `events/`, and never reads a file there that is not a regular file and never waits on one; `--follow`'s lines are not a contract and carry no schema version; it runs inside an agent session. A project the queue file does not name is refused with code `watch_project_unknown`, an events folder that is a link or not a folder with `events_unreadable`, a queue file as `orq status` refuses it (item 117).
  - the v1 bullet's sentence "Golden files pin the bytes of `orq-status`, `orq-pending`, `orq-report`, `orq-error` and `orq-answer` v1 (`crates/orq-cli/tests/fixtures/json-v1/`, item 085)." becomes "Golden files pin the bytes of `orq-status`, `orq-pending`, `orq-report`, `orq-error` and `orq-answer` v1 (`crates/orq-cli/tests/fixtures/json-v1/`, item 085), and of `orq-watch` v1 in five states: live, finished, dead, no run and paged (item 117).";
  - the `--json` bullet's "Under `--json`, `orq status`, `orq pending`, `orq report` and `orq answer` print one document" becomes "Under `--json`, `orq status`, `orq pending`, `orq report`, `orq answer` and `orq watch` (item 117) print one document"; the rest of that bullet stays.

## Frozen interface

The command line:

```text
orq watch <file> <project> <id> [--json] [--after=<cursor>] [--limit=<n>] [--follow]
usage line (stderr, or the orq-error document with code usage under --json; exit 2):
orq: usage: orq watch <file> <project> <id> [--json] [--after=<cursor>] [--limit=<n>] [--follow]
exit codes: 0 a page, a text view or a follow that ended; 1 refused; 2 usage
```

The `orq-watch` document, version 1 (one document on stdout under `--json`, exit 0):

```text
schema: "orq-watch"           version: 1
events[]: each item 116 event, keys sorted: agent (string), at ("YYYY-MM-DDTHH:MM:SS.mmmZ"),
          kind (session_start | message | tool | result | session_end; open), model (string
          or null), result (ok | failed | refused | interrupted, open; session_end only), role
          (red | green | fix | review | draft; open; nothing writes review yet), seq (integer from 1), summary (one line, <= 300
          characters, masked), text (<= 2,000 characters, masked; when present), truncated (bool);
          the lengths are item 116's writer's, passed through unchecked
next: string, an opaque cursor for --after (today the decimal seq of the last event, or the
          cursor read after when events is empty)
more: bool, a kept event follows the last one
live: bool, a run holds the item lock
dropped_before: integer or null, the first event's seq when the events between the cursor and
          it are no longer kept
```

The refusals (stderr, exit 1; under `--json` an `orq-error` v1 document with `command` `watch`). `<file>` is the queue file's path as the queue file reader shows it, `<names>` the queue file's project names joined by `, `, and `<dir>` is `<file>.orq/events/<project>-<id>`:

```text
watch_project_unknown, args {file, project}:
orq refused: project <project> is not in queue file <file>
Why: orq watch reads the events of a project the queue file names, and it names <names>
Next: name one of its projects, or add <project> to the queue file

events_unreadable, args {file, project, item}:
orq refused: the events of <project> <id> in <file> cannot be read
Why: <path> is a symlink | <path> is not a folder | cannot read <path>: <error> | cannot list <path>: <error>
Next: check <dir>: orq writes it during a --queue run and never follows a link there
```

The golden files are pretty JSON with sorted keys, two-space indents and one trailing newline. `orq-watch-no-run.json`, verbatim:

```json
{
  "dropped_before": null,
  "events": [],
  "live": false,
  "more": false,
  "next": "0",
  "schema": "orq-watch",
  "version": 1
}
```

Each event in `events` is indented as in this one, `orq-watch-finished.json`'s last:

```json
    {
      "agent": "claude",
      "at": "2026-12-13T10:00:06.000Z",
      "kind": "session_end",
      "model": "claude-opus-5-5",
      "result": "ok",
      "role": "red",
      "seq": 6,
      "summary": "red session ended: ok",
      "truncated": false
    }
```

`--follow` (not a contract, no schema version): one compact JSON object per event, each followed by `\n`, no document.

In `orq-core` (library `orq_core`):

```rust
// crates/orq-core/src/lib.rs
/// Item 117: `orq watch --json`'s document.
pub const WATCH_SCHEMA: &str = "orq-watch";
pub const WATCH_VERSION: u32 = 1;
pub mod refusal_code {
    /// Item 117: `orq watch` names a project its queue file does not name.
    pub const WATCH_PROJECT_UNKNOWN: &str = "watch_project_unknown";
    /// Item 117: an item's events folder is a link, not a folder, or cannot be listed.
    pub const EVENTS_UNREADABLE: &str = "events_unreadable";
}
pub enum RefusalCode { /* …, CommandDeadline, */ WatchProjectUnknown, EventsUnreadable }
pub mod refusal_arg {
    /// Item 117: a project's name in the queue file.
    pub const PROJECT: &str = "project";
}
```

In `orq-adapter-agent` (library `orq_adapter_agent`), on top of item 116's Frozen interface:

```rust
// crates/orq-adapter-agent/src/events.rs
/// Item 117: a page of an item's kept events, as [`ItemEvents::read`] returns it.
#[derive(Debug, Clone, PartialEq)]
pub struct EventPage {
    /// Each event as its line holds it, with only the keys of the event shape.
    pub events: Vec<Value>,
    /// Kept events follow the last one of `events`.
    pub more: bool,
    /// The first event's `seq` when the events between the cursor and it are no longer kept.
    pub dropped_before: Option<u64>,
    /// The cursor the page was read after: `after`, or 0 when `after` is past the highest
    /// kept `seq` (the item's history started again).
    pub after: u64,
}

impl ItemEvents {
    /// Item 117: the kept events with `seq` above `after`, at most `limit` (1 or more), in
    /// `seq` order and with no gap inside the page (choice 6 of item 117). Missing folders
    /// give no events; a linked or unlistable folder is an error.
    pub fn read(&self, after: u64, limit: usize) -> Result<EventPage, ToolError>;
}
```

In `orq-app` (library `orq_app`):

```rust
// crates/orq-app/src/lib.rs
pub mod watch;

// crates/orq-app/src/watch.rs
/// Item 117: the events a page holds when `--limit` is not given.
pub const WATCH_LIMIT: usize = 100;
/// Item 117: the most events a page holds.
pub const WATCH_LIMIT_MAX: usize = 1_000;
/// Item 117: how often `follow` reads the events again.
pub const FOLLOW_POLL: Duration = Duration::from_millis(500);

/// Item 117: one page of an item's events (the `orq-watch` v1 document's values).
#[derive(Debug, Clone, PartialEq)]
pub struct WatchPage {
    pub events: Vec<Value>,
    /// The cursor to pass as `--after` for the next page.
    pub next: String,
    pub more: bool,
    /// A run holds the item lock.
    pub live: bool,
    pub dropped_before: Option<u64>,
}

/// Item 117: the `seq` a cursor `next` names; `None` for text that is no cursor.
pub fn cursor(text: &str) -> Option<u64>;
/// Item 117: the page of `project`'s item `item` of the queue file `file` after the cursor
/// `after`, at most `limit` events (taken as 1 to `WATCH_LIMIT_MAX`). `item` is an item id;
/// the caller checks its form.
pub fn watch(file: &Path, project: &str, item: &str, after: u64, limit: usize)
    -> Result<WatchPage, Refusal>;
/// Item 117: hands each event after `after` to `emit`, in order, reading again every
/// `FOLLOW_POLL`, until no run holds the item lock and no event is left, or `emit` returns
/// false.
pub fn follow(file: &Path, project: &str, item: &str, after: u64,
    emit: &mut dyn FnMut(&Value) -> bool) -> Result<(), Refusal>;
/// Item 117: the human view of `page` (not a contract).
pub fn watch_text(file: &Path, project: &str, item: &str, page: &WatchPage) -> String;

// crates/orq-app/src/json.rs
/// Item 117: the `orq-watch` v1 document of `page`.
pub fn watch_document(page: &crate::watch::WatchPage) -> Value;
```

Unchanged:
- item 116's writer, its file and its line;
- every other command's output, streams and exit codes;
- the five earlier v1 documents and their golden files;
- every earlier refusal code and its case;
- the queue file, the item lock and the journal.

`orq watch` writes no file and takes no lock a run waits for: it holds the item lock only as a shared lock for one read, as `orq status` does (item 035).

## Acceptance criteria (countable)

The fixture of criteria 1 to 17 is `crates/orq-cli/tests/fixtures/watch_support.rs`, on `fixtures/run_support.rs`'s `Case`, with these helpers:
- `W::new(name)` makes `<root>/p1` (a plain folder) and `queues/q.toml`, which holds `[projects.p1]` with its path and `now = ["p1 901"]`; `w.folder` is `queues/q.toml.orq`, and `w.dir` is `<folder>/events/p1-901`.
- `w.file(name, events)` writes one line per event, each ended by `\n`; `w.append(name, event)` appends one.
- `w.hold()` writes `items/p1-901.lock` with a holder line and keeps it locked, as `status_held_locks.rs` does.
- `w.command(args)` runs `orq watch <args>` in `queues/` with `PATH=/usr/bin:/bin` and `ORQ_SESSION` removed; `w.orq(args)` runs it and fails after 20 s.
- `w.watch(flags)` is `orq watch <q> p1 901 <flags>`; `w.json(flags)` adds `--json`, asserts exit 0 and an empty stderr, and parses stdout.
- `event(seq, kind, summary)` is item 116's line with role `red`, agent `claude`, model `claude-opus-5-5`, `truncated` false and `at` 2026-12-13 10:00 plus `seq` seconds; `start`, `message` (with `text`), `end` (with `result`) and `with(e, key, value)` build on it; `seqs(doc)` lists a document's `seq`s.

Criteria 1 to 5 are `#[test]` functions in `crates/orq-cli/tests/watch_snapshots.rs` (a new file, `#![cfg(unix)]`). Each runs `orq watch <q> p1 901 --json [flags]`, asserts exit 0 and an empty stderr, and compares stdout with `fixtures/json-v1/<name>.json` byte for byte. On a difference it writes `<name>.seen.json` in the target's temporary folder, as item 085 does. The first three files are `1-red.jsonl` with `start(1)`, the message `I will read the RED brief and item 901.` (2) and `Bash: cargo test -p orq-core --test gate_echo` (3).

1. `orq_watch_v1_live_mid_session_matches_its_golden_file`: the three, then `…gate_echo: failed` (4), with the item lock held: `live` true, `next` `"4"`, `more` false, `dropped_before` null. Fails at RED: usage exit 2.
2. `orq_watch_v1_finished_ok_matches_its_golden_file`: the three, `…gate_echo: ok` (4), `result: success` with `text` `The RED is committed.` (5) and `end(6, "ok")`, with no lock: `live` false, `next` `"6"`. Fails at RED.
3. `orq_watch_v1_dead_without_session_end_matches_its_golden_file`: the three alone, with no lock: `live` false, no `session_end`, `next` `"3"`. Fails at RED.
4. `orq_watch_v1_no_run_matches_its_golden_file`: no queue folder at all: `events` `[]`, `next` `"0"`, `more` false, `live` false, `dropped_before` null; afterwards `queues/q.toml.orq` still does not exist. Fails at RED.
5. `orq_watch_v1_paginated_matches_its_golden_file`: `1-red.jsonl` with `seq` 1, 2, 4 and 6 and `2-draft.jsonl` with the draft's `session_start` (3, model `null`, `draft session started: claude`) and a message (5), `--limit=3`: events 1, 2 and 3, `next` `"3"`, `more` true. Fails at RED.

Criteria 6 to 17 are `#[test]` functions in `crates/orq-cli/tests/watch.rs` (a new file, `#![cfg(unix)]`).

6. `pages_walk_the_whole_history_in_seq_order`: `1-red.jsonl` (1, 2, 4, 7), `2-draft.jsonl` (3, 5, 6) and `3-green.jsonl` (8, 9, 10). Walking from `--after=0` with `--limit=2` and each page's `next` gives the pages [1, 2], [3, 4], [5, 6], [7, 8] and [9, 10], each with `dropped_before` null and `live` false, the last with `more` false and `next` `"10"`. `--after=10` gives `events` `[]`, `next` `"10"` and `more` false. With no flag, all ten are given, the third with role `draft`. Fails at RED.
7. `a_gap_ends_a_page_and_names_dropped_before`: `2-red.jsonl` (4, 5, 6) and `3-green.jsonl` (9, 10):
   - no flag gives [4, 5, 6], `dropped_before` 4, `more` true and `next` `"6"`;
   - `--after=6` gives [9, 10], `dropped_before` 9 and `more` false;
   - `--after=9` gives [10] with `dropped_before` null;
   - `--limit=2` gives [4, 5], `dropped_before` 4 and `more` true.

   Fails at RED.
8. `a_cursor_past_the_kept_history_starts_again`: `1-red.jsonl` (1, 2, 3):
   - `--after=50` gives [1, 2, 3], `next` `"3"` and `dropped_before` null;
   - `--after=3` gives `[]` and `next` `"3"`;
   - once the item's folder is removed, `--after=50` gives `[]` and `next` `"0"`.

   Fails at RED.
9. `the_reader_keeps_only_whole_well_formed_lines`: `1-red.jsonl` holds, in order:
   - `start(1)`;
   - `not json`;
   - lines whose `seq` is `0` or `"9"`, whose `summary` is missing, whose `truncated` is `"no"`, or whose `model` is `7`;
   - `seq` 2 with an extra key `raw` holding `TOOL-OUTPUT-BODY`;
   - `[1,2]`;
   - `seq` 3 with no final newline.

   Beside it are `2-red.jsonl` (another `seq` 2), `2-red.jsonl.tmp`, `notes.jsonl` and `x-red.jsonl`. The events are exactly `start(1)` and `seq` 2 as written without `raw`, with `more` false. Then a file with one `model: null` line gives that line unchanged. Fails at RED.
10. `a_fifo_or_a_link_in_the_events_folder_never_blocks_or_redirects`: the item's folder holds a FIFO at `1-red.jsonl` (made with `mkfifo`), a symlink at `2-red.jsonl` to a file outside with `start(1)`, and `3-red.jsonl` (5, 6). `orq watch --json` ends within 15 s with exit 0, events [5, 6] and `dropped_before` 5. Fails at RED.
11. `an_events_folder_that_is_a_link_or_a_file_is_refused`: `<folder>/events` as a symlink to a folder holding `p1-901/1-red.jsonl`, then `events/p1-901` as a symlink, then `events/p1-901` as a regular file. Each gives exit 1, an empty stdout, and stderr exactly the three `events_unreadable` lines of Frozen interface. Each `Why` is `<path> is a symlink`, `<path> is a symlink` or `<path> is not a folder` in turn. Under `--json`, each gives an `orq-error` document with `command` `watch`, `code` `events_unreadable`, that `why`, and `args` exactly `{"file": <q>, "project": "p1", "item": "901"}`. Fails at RED.
12. `an_unknown_project_or_a_bad_queue_file_is_an_orq_error`:
    - `orq watch <q> p9 901` exits 1 with an empty stdout and stderr exactly the three `watch_project_unknown` lines, `<names>` being `p1`;
    - with `--follow`, it exits 1 with an empty stdout, and stderr starts with the same first line;
    - under `--json`, `code` is `watch_project_unknown`, `command` `watch`, and `args` exactly `{"file": <q>, "project": "p9"}`;
    - a queue file that does not exist gives `queue_file_missing`, and a queue file with no `[projects]` table but an entry gives `queue_file_invalid`, each with exit 1;
    - `queues/q.toml.orq` is never made.

    Fails at RED: usage exit 2.
13. `bad_arguments_are_usage_errors`: each argument list below exits 2 with an empty stdout and stderr exactly the usage line. With `--json` added, each exits 2 with an empty stderr and an `orq-error` document with `code` `usage`, `command` `watch` and `text` the usage line:
    - no argument; the file alone; no id; a fourth positional argument;
    - the ids `../901` and `Item`;
    - `--after=-1`, `--after=x`, `--after=`, two `--after`, and `--after=18446744073709551616`;
    - `--limit=0`, `--limit=1001` and `--limit=+5`;
    - `--follow --limit=5`, two `--follow`, and `--since=1`.

    `--follow --json` gives the `usage` document too. No queue folder is made. Fails at RED: the usage line is `orq run`'s.
14. `the_text_view_lists_the_events_and_the_next_command`: with no events, stdout is exactly `orq watch p1 901: not live\nno events\n`. With `2-red.jsonl` (a message `I will read the brief.` at 4, a tool at 5, `end(6, "failed")`), the lock held and `--limit=2`, stdout is exactly:

    ```text
    orq watch p1 901: live
    events before seq 4 were dropped
    4 <at(4)> red message I will read the brief.
    5 <at(5)> red tool Bash: cargo test -p orq-core --test gate_echo
    more: orq watch <q> p1 901 --after=5
    ```

    Fails at RED.
15. `follow_prints_each_event_as_a_json_line_until_the_run_ends`: `1-red.jsonl` (1, 2), the lock held, `orq watch <q> p1 901 --follow --after=1` started:
    - its first line, within 15 s, parses to event 2;
    - after `end(3, "ok")` is appended, its next line is exactly that event's compact JSON;
    - once the lock is released, it exits 0 within 15 s with no further line and an empty stderr.

    Fails at RED.
16. `follow_with_no_run_prints_what_is_kept_and_ends`: with no events, `--follow` exits 0 with empty stdout and stderr. With `1-red.jsonl` (1, 2) and no lock, it exits 0 and prints exactly the two events' compact JSON, one per line. Fails at RED.
17. `watch_runs_in_an_agent_session_and_writes_nothing`: with `ORQ_SESSION=901` set and no queue folder, `orq watch --json` exits 0 with `events` `[]` and `live` false, and no queue folder is made. Then, with the lock held and `1-red.jsonl` written, `live` is true, the item's folder holds only `1-red.jsonl`, and the file's bytes are unchanged. Fails at RED.

Criterion 18 is a `#[test]` function in `crates/orq-app/tests/watch_use_case.rs` (a new file, `#![cfg(unix)]`).

18. `a_session_the_writer_streamed_reads_back_through_watch`: a fake `claude` prints a five-line stream:
    - a `system` `init` line;
    - an `assistant` line with a `thinking` block (`THINKING-BODY`) and a `text` block;
    - an `assistant` `tool_use` `Bash` of `cargo test -p orq-core --test gate_echo`, a newline, and `echo SECOND-LINE-BODY`;
    - a `user` `tool_result` (`TOOL-OUTPUT-BODY`);
    - a `result` `success` with the final message `The RED is committed.`.

    It runs as a red session with model `claude-opus-5-5` through `AgentCli::with_programs(…).with_environment(&[("PATH", "/usr/bin:/bin")]).with_events(ItemEvents::new(<root>/q.toml.orq, "p1-901"))`. The `SessionEnd`'s final message is `The RED is committed.`. Then `orq_app::watch::watch(<root>/q.toml, "p1", "901", 0, 100)` gives exactly these `(seq, kind, summary)` rows:
    - `(1, session_start, red session started: claude claude-opus-5-5)`;
    - `(2, message, I will read the RED brief.)`;
    - `(3, tool, Bash: cargo test -p orq-core --test gate_echo)`;
    - `(4, tool, Bash: cargo test -p orq-core --test gate_echo: ok)`;
    - `(5, result, result: success)`;
    - `(6, session_end, red session ended: ok)`.

    Each row has role `red`, agent `claude`, the model and an `at` that `Timestamp::parse` reads, and the last has `result` `ok`. `next` is `"6"`, `more` false, `live` false and `dropped_before` `None`. None of the three bodies appears. Fails at RED: the stub's empty page.

At RED, all 18 fail (no control), and so does criterion 19.

### Locked cases changed in place

19. `crates/orq-core/tests/refusal_kinds.rs`, `every_kind_has_its_frozen_name` (item 093): its list of names gains `code::WATCH_PROJECT_UNKNOWN` and `code::EVENTS_UNREADABLE` after `code::COMMAND_DEADLINE`, and `RefusalCode::ALL.len()` is 18, not 16. Nothing else changes. Fails at RED: the stub adds the constants but not the variants, so `ALL` still has 16.

### Locked cases the change could affect

None other than criterion 19 is expected to fail. The ones that hold this change:
- `crates/orq-core/tests/refusal_kinds.rs`' other cases (each name reads back its kind, `with_code` takes a known name) and `refusal_codes.rs` (its lists are not exhaustive; fact 2);
- `crates/orq-cli/tests/json_snapshots.rs` and its five golden files, `json_errors.rs`, `status*.rs`, `pending*.rs`, `answer*.rs` and `queue*.rs`: no output of theirs changes;
- `crates/orq-cli/tests/argv_utf8.rs` and `short_flags.rs`: the top-level usage line `USAGE` does not change, and `orq watch` has its own;
- item 116's cases (`session_events.rs`, `run_events_file.rs`, `argv.rs`): `read` writes nothing and changes no writer path;
- `orq-arch` whole: no new dependency (`orq-app` already depends on the agent and journal adapters and `serde_json`), no OS-specific code outside `orq-platform` (the non-blocking, no-follow open goes through `orq_platform::open`), no `unwrap`, `expect` or `panic` in product code, and, when item 099 merged first, no adapter type in `orq-app`'s new public items;
- this file loads: `cargo test -p orq-adapter-item-files --locked` (`repository_items_keep_loading_with_cards`), run with this file added to the clone's `docs/items`.

Which case covers which boundary:
- the five states of the contract, byte for byte, 1 to 5;
- interleaved files, the cursor and `more`, 6;
- a gap: at the start, in the middle, and with a limit, 7;
- a stale cursor, with and without kept events, 8;
- bad lines, a partial last line, extra keys, a duplicate `seq`, other names and a `null` model, 9;
- a FIFO and a link, 10;
- a linked or wrong events folder, 11;
- an unknown project and the queue file's codes, 12;
- every usage error, 13;
- the text view, 14;
- `--follow` while live and after, 15 and 16;
- read-only, inside an agent session, 17;
- item 116's writer read back, 18;
- the closed set of codes, 19.

## Limits and open points for later items (not tested here)

- L1: a codex session shows only its `session_start` and `session_end` until item 122 maps codex's `--json` events. In this repository's `[roles]`, codex is the RED's agent, so a RED shows only its start and end.
- L2: the `review` role of the contract has no writer: `shipcraft pr` starts review sessions, not orq (item 116's L5).
- L3: the race of choice 7 is argued, not tested. No case writes to two files between two scans.
- L4: an item lock that cannot be read (for example a folder at `items/<project>-<id>.lock`) shows `live: false`, while `orq status` shows that lock's problem.
- L5: the reader reads at most 4 MiB of a file, 4 times the cap item 116 keeps. A longer file was not written by orq, and its tail past 4 MiB is not read.
- L6: `--follow` reads every 500 ms and re-reads the whole item each time, which is at most 6 MiB per read. A `stop` from the app is the app's own: it ends the process.
- L7: Windows: `orq_platform::open` is `unsupported()` there, so every file is skipped and an item shows no events.
- L8: `next` is the decimal `seq` today. The contract calls it opaque, so a later item may change its form, and readers must pass it back as given.
- L9: `live: false` with no `session_end` reads as a dead run, but it is also what a session shows when item 116 turned its file off after a failed write (its choice 14). Nothing tells the two apart. It is also what one page shows when a run takes the lock after the probe and writes its first events before the read (choice 9); the next page shows `live: true`.
- L10: the restart rule of choice 8 sees a restart only when the old cursor is above the new history's highest `seq`. A reader at `seq` 2 facing a restarted history already at 5 skips the new 1 and 2. That happens only once every kept file is gone, which only item 122's cleanup (or a person) does, so item 122 should keep an item's history from restarting under a reader (for example by never numbering below the removed history's last `seq`, or by an epoch in the cursor, which `next` being opaque allows).
- L11: not covered by a case: `--follow` stopping on a closed stdout (choice 13) and the race of choice 7 (L3). Item 099's judges did not run on `watch.rs` in the gate, since item 099 was not in the clone; `watch.rs`' public items name no adapter type by reading (choice 15).
- L12: the probe holds a shared lock on the item lock file for one read, as `orq status` does. A run that tries to take the lock at that moment retries (item 035, 20 tries), and is refused only if a reader holds it at every try. `--follow` probes every 500 ms and the app polls every 1 to 2 s, so this happens more often than with `orq status`; the risk stays small because each hold lasts one read.

## Expected size

18 new test cases (criteria 1 to 18), no control, and 1 locked case changed in place (criterion 19): 19, under the caps of 24 and 40. At RED, all 19 fail.

Product lines, measured by the pre-RED gate from its item 116 commit to its GREEN (fact 8): 419 added without the docs and 4 doc lines (`spec-04-cli.md` 3, the golden README 1, which is the RED's), 423 in all, 609.12 at 1.44x, under the 1,000-line split rule, so no split (choice 2). From the item 116 commit to the GREEN without the README line, 422 added and 3 removed, which still holds the RED's stubs; the GREEN's own diff is smaller, and its size gate stops above 694 raw lines. Removed in all: 4. Tests: 1,050 lines, for information only.

## For the desktop app

The text the orchestrating session sends the desktop app's session after the merge:

> `orq watch <queue file> <project> <id> --json [--after=<cursor>] [--limit=<n>]` prints one `orq-watch` v1 document: `schema`, `version`, `events[]`, `next`, `more`, `live` and `dropped_before`. `<project>` is the project's name in the queue file, and `<id>` the item id.
>
> - **Events.** Each event is the line item 116 wrote: `seq` (grows per item, across sessions and runs), `at`, `role`, `agent`, `model` (a string, or `null` when the role sets none), `kind`, `summary`, `truncated`, and `text` and `result` when present. Treat an unknown `kind`, `role` or `result` as a generic event.
> - **Paging.** Pass `next` back as `--after` exactly as given, to get only newer events. `more: true` means ask again at once. `--limit` is 1 to 1000, default 100.
> - **Gaps.** A page never spans a gap. `dropped_before: <seq>` means the events between your cursor and that `seq` were dropped (the 1 MiB cap, or the last-3-sessions retention). Show a marker, not an error.
> - **Restarts.** If events come back with a `seq` lower than your cursor, the item's history started again: drop what you hold for it. This is seen only when your cursor is above the new history's highest `seq` (L10), and today a history restarts only when every kept file of the item is removed.
> - **Live.** `live: true` means a run holds the item lock. `live: false` with no `session_end` as the last event means the session wrote no end: usually the run died, rarely its events file was turned off after a failed write. A run that just started can show that for one page, so treat it as dead only once it repeats. An item with no run gives `events: []` and `live: false`.
> - **Errors.** A queue file or project orq does not know is an `orq-error` v1 document with exit 1. The codes are `queue_file_missing`, `queue_file_unreadable`, `queue_file_invalid`, `queue_file_inside_project`, `watch_project_unknown` and `events_unreadable`; treat any other code as `refused`. Bad arguments give code `usage`, exit 2.
> - **Limits.** Codex sessions show only their start and end until item 122. Review sessions have no events. `--follow` is for terminals: poll with `--json` instead, every 1 to 2 s while `live` is true.
