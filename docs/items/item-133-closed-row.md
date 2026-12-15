# Item 133: The journal has a closed row, and status reads it as done

Lane: behavior
Area: journal, status, app, json
Branch: item/133-closed-row

This is a new behavior: the reading half of decision 2 of ADR-017 (`docs/adr/adr-017.md`). It has no line that names a release it fixes, and the RED runs `shipcraft red` without `--fix`.

What changes:
- The attempt journal may hold a row of a new kind, `closed`. It says that an item was closed in the migration, and on what evidence. It is never a made-up `merged` row.
- An item whose `closed` row counts is done, by the same rule as a `merged` row.
- `shipmaster status` shows the evidence, in the text view and in a new JSON key, `closure`.

Nothing in this item writes the row. Item 134 adds the command that does.

Order and release: item 133 (this one), then item 134 (the command `shipmaster close`), then item 135 (done does not depend on the queue file). The three ship in one release: the release PR waits until item 135 is merged. With item 135 but no way to close, the Board would fill with old items that wait for a person. No mechanical pre-item is needed, because no public signature the tests call changes.

Status: draft by Claude, 2026-12-15. The pre-RED gate passed on 2026-12-15, in a scratch clone at 44b832e (item 125's branch): the RED and the GREEN were built and run, and the sizes and every "Fails at RED" below are measured. It assumes that item 125 is merged.
- choice 1: three items, not one. Together they hold 56 cases by this plan, over the cap of 24. The reader comes first, so no released or local binary of this series ever writes a row it cannot read.
- choice 2: the row stays outside `JournalRow`, beside `rows()`, as item 065 did for `merged`. A closed row has no phase and no attempt. So attempts, `last_row`, resume, repair and the report's sums do not see it.
- choice 3: the row has `"v": 1`. An older binary skips the line. Its `status`, `pending` and `answer` then show the project as unreadable, and its `queue` starts nothing fresh. Its `run` and `report` only print a skipped-line notice and go on. With `"v": 2` they would refuse too, but that moves the schema version, which ADR-017 keeps for item 130's tombstone.
- choice 4: `state` stays `"done"`. The events cleanup and readers of the JSON test that word. The evidence goes in a new key.
- choice 5: the key is `closure`, not `closed`: `closed` is already a count in `shipmaster-report`.
- choice 6: every well-formed closed row is kept, and the last one that counts is used. With "the first one wins" (the rule for `merged`), an item that ran again after its closing could never be closed again.
- choice 7: a counting `merged` row wins over a counting `closed` row, because `shipmaster run` saw that merge itself.
- choice 8: the text is English, like every text of the program. "Fechado na migração" is the desktop app's label for an entry with a `closure`.

Open decisions for Victor (the recommended answer is what this file does):
- (a) choice 3: `v: 1`, against `v: 2`, which also stops an older `run` and `report`.
- (b) choice 8: the Portuguese label lives in the app, against printing it in `shipmaster status`.

Sources: ADR-017, decisions 1 and 2 and question (b); ADR-012 (a v1 document only gains keys); items 022, 028, 065 and 085; `docs/specs/spec-02-journal-resume.md`, `spec-04-cli.md` and `spec-05-queue-and-limits.md`.

## Discovery card

- Problem:
  - Items 014 to 065 ran before the `merged` row existed (item 065). Most of them never read done from the journal, and there is no honest row that can say they were delivered.
- Success signal:
  - A journal with a `closed` row for an item, and no later attempt of it, makes `shipmaster status` print `done` with the evidence, whatever the item's last attempt ended as.
  - A journal with no `closed` row gives the same output as today, plus `"closure": null` in each status entry.
- Out of this item:
  - writing the row (item 134);
  - items that are not in the queue file, and the report's items (item 135);
  - an OS lock for appends, and export and import (ADR-017, decisions 3 and 5).
- Process:
  - Pre-RED gate, in a scratch clone of main after item 125: build the RED and GREEN states. Check that fmt and clippy are clean, that the RED fails exactly the criteria marked so, and that the GREEN passes everything. Record `git diff --no-renames --numstat` without tests. Run the item-files tests with this file in `docs/items`.
  - Stop and report if the added product lines pass 694 (1,000 at 1.44x) or the cases pass 24.
  - Find every anchor again by its text: item 125 moves line numbers.
  - The RED's `ClosedRow::new` stub builds the row without checking the ref. A stub that returns `None` makes cases 1 and 2 fail in their own setup, not at an assertion.
  - The RED commits the tests, the stubs and the lock in one commit. The GREEN is one commit. Both run `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`.

## Measured for this item

Read at bd5f82f. The line numbers below are the same at 44b832e, where the gate ran.

1. `parse_bytes` (`crates/shipmaster-adapter-journal/src/lib.rs:561`) handles `merged` in its own branch (`:582`) and gives every other kind to `parse_row`, which needs a phase. So a `closed` line goes to `skipped` today.
2. `read_project` refuses a project whose journal has a skipped line (`crates/shipmaster-core/src/status.rs:490-504`). `journal_numbers` does not: `Numbers::notices` prints one line for each (`crates/shipmaster-core/src/numbers.rs`).
3. `merged` counts while no later row of the item, drafts left out, follows it (`status.rs:622-629`). It reaches the planner through `ItemFacts::with_merged` (`crates/shipmaster-core/src/queue.rs:191`).
4. `decide` tests `merged` before the last attempt's result (`queue.rs:701-704`). So an item whose last attempt ended `refused` or `wrong_test` also reads done once the fact is set.
5. `merge_item` takes the rows and the merged fact of one view together (`queue.rs:433-438`). Feeding the closing through the same fact keeps that.
6. `EntryState::Done` carries no data. `status_entry` has the item at hand, so the evidence comes from there.
7. The gate, RED: the stubs compile with fmt and clippy clean. Twelve cases fail, 1 to 4 and 6 to 13, each at an assertion, and 5 passes. The stub of `ClosedRow::new` builds the row without checking the ref, and the other stubs give an empty answer. With a `None` from `new`, cases 1 and 2 would fail in their own setup instead.
8. The gate, GREEN: fmt and clippy are clean, and the full suite passes: 1,156 cases without `shipmaster-cli` and 358 in it. The GREEN changes no test file of the RED.
9. The text of a status entry is followed by the item's areas, as today. With the harness of `status_merged.rs`, item 901 has the area `a901`.
10. No case here calls `ItemStatus::merged()`; case 9 sees a merge only through a null `closure`. Item 134 is its first user, and its case for a merged item covers it.

## Behavior

### The row

```json
{"v":1,"kind":"closed","item":"901","at":"2026-12-16T12:00:00.000Z","by":"migration","evidence":{"source":"shipcraft-report","ref":"66a3beb6a1da"}}
```

- `item`: a non-empty string with no control character. The reader checks it; `ClosedRow::new` checks only the ref. (A `merged` row's `item` is read with no such check.)
- `at`: when the row was written, not when the item merged.
- `by`: exactly `migration`.
- `evidence.source`: `shipcraft-report` or `pr`.
- `evidence.ref`: always a string.
  - For `shipcraft-report`, the Shipcraft lock id: 1 to 64 ASCII letters, digits, `-` or `_`.
  - For `pr`, the pull request number: 1 to 9 ASCII digits, the first not `0`.
- Other keys are ignored.
- A `closed` line that breaks one of these rules is a skipped line, so status refuses the project, as it does for any line it cannot read.

### The fold

`JournalRead::delivered(item)` is the one place that says whether the journal shows an item as delivered:
- a `merged` or `closed` row of the item counts while no later `start` or `end` row of the item follows it; `draft` rows are ignored;
- it returns the merge when one counts, else the last closing that counts, else `None`.

### `shipmaster-core`

- `read_project` uses `delivered` for each item. `ItemStatus::merged()` is true when a merge counts. `ItemStatus::closure()` is the closing, when one counts and no merge does.
- `ItemStatus::facts` calls `with_merged` in both cases. So a kept worktree, the old layout, an item lock or a run lock still stops the item from reading done, as for a merge.
- An entry whose state is done and whose item has a closure carries it, and its text is `done, closed by migration (<source> <ref>)`. Every other done entry keeps the text `done`.

### `shipmaster-app`

- Each entry of the `shipmaster-status` document gains `closure`.

### Docs (the GREEN's edits)

- `docs/specs/spec-02-journal-resume.md`: one bullet for the `closed` row, after the `merged` one.
- `docs/specs/spec-04-cli.md`: the text of a closed entry, and the `closure` key.
- `docs/specs/spec-05-queue-and-limits.md`: the done rule names the `closed` row beside `merged`.

## Frozen interface

```rust
// shipmaster_core
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ClosedSource { ShipcraftReport, Pr }
impl ClosedSource {
    pub fn name(self) -> &'static str;               // "shipcraft-report", "pr"
    pub fn parse(name: &str) -> Option<ClosedSource>; // exact names only
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClosedRow { /* private */ }
impl ClosedRow {
    /// `None` when `reference` is not a valid ref of `source`.
    pub fn new(item: &str, at: Timestamp, source: ClosedSource, reference: &str) -> Option<ClosedRow>;
    pub fn item(&self) -> &str;
    pub fn at(&self) -> Timestamp;
    pub fn by(&self) -> &'static str;                // "migration"
    pub fn source(&self) -> ClosedSource;
    pub fn reference(&self) -> &str;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivered<'a> { Merged(&'a MergeRow), Closed(&'a ClosedRow) }

impl JournalRead {
    /// Every closed row in file order, each with the number of `rows()` read before it.
    pub fn with_closures(self, closures: Vec<(usize, ClosedRow)>) -> JournalRead;
    pub fn closures(&self) -> &[(usize, ClosedRow)];
    pub fn delivered(&self, item: &str) -> Option<Delivered<'_>>;
}
impl ItemStatus {
    pub fn merged(&self) -> bool;
    pub fn closure(&self) -> Option<&ClosedRow>;
}
impl StatusEntry {
    pub fn closure(&self) -> Option<&ClosedRow>;     // Some only when word() is "done"
}
```

The status entry's new key, `null` or:

```json
"closure": {"at": "2026-12-16T12:00:00.000Z", "by": "migration", "evidence": {"ref": "66a3beb6a1da", "source": "shipcraft-report"}}
```

The text line of such an entry:

```text
now p1 901: done, closed by migration (shipcraft-report 66a3beb6a1da); areas a901; last green 1 refused
now p1 902: done, closed by migration (pr 21); areas a902; last green 1 ok
```

Unchanged: `JournalRead::new`, `with_merges`, `JournalRow`, the `Journal` and `JournalReader` traits, `plan_queue`, `ItemFacts`, every other JSON key and value, every flag, refusal and exit code.

## Acceptance criteria (countable)

In `crates/shipmaster-core/tests/journal_delivered.rs` (new):

1. `a_counting_merge_wins_then_the_last_counting_closure`: no row gives `None`; a closing after an ended attempt, and a closing of an item with no attempt, give `Closed`; two closings give the last; a merge and a closing, in either order, give `Merged`. Fails at RED.
2. `a_later_attempt_cancels_a_closure_and_a_draft_does_not`: a later `start` of the item gives `None`; a later `draft` row, or a row of another item, keeps `Closed`; a new closing after the later attempt gives `Closed` again. Fails at RED.
3. `a_closed_row_takes_only_a_valid_reference`: refs of 1 and 64 characters and PR numbers `1` and `999999999` are taken. An empty ref, 65 characters, a `/`, `0`, `021`, `#21` and 10 digits give `None`. `ClosedSource::parse` takes its two names and nothing else. Fails at RED.

In `crates/shipmaster-adapter-journal/tests/journal_closed.rs` (new):

4. `closed_rows_are_read_beside_the_rows`: `open` and `read` give the same `closures()`, with their positions; `rows()` and `merges()` are what they are without the closed lines; `skipped()` holds the number, in the file, of each other line it cannot read, and of no closed line; an unknown extra key is ignored. Fails at RED.
5. `a_malformed_closed_line_is_skipped`: one line each with another `by`, an unknown `source`, no `evidence`, a number as `ref`, a bad `ref`, no `item`, an empty one, one with a control character, a bad `at` and no `v`: each line number is in `skipped()`, and `closures()` is empty. Control: passes at RED.

In `crates/shipmaster-cli/tests/status_closed.rs` (new), with the harness of `status_merged.rs`:

6. `a_closed_item_is_done_with_its_evidence`: items whose last attempt ended `ok`, `refused` and `wrong_test`, with no branch, each with a closing: the text lines and the `closure` object of Frozen interface, `state` `done`, `reason` null. Fails at RED: the project cannot be read.
7. `a_closed_item_that_is_checked_out_or_held_is_not_done`: with a kept worktree it waits for a person; with its item lock held it is running; both have `closure` null. `status_merged.rs` has no helper that holds an item lock; `status_held_locks.rs` has one to copy. Fails at RED: the project cannot be read (the held item already reads running there).
8. `an_attempt_after_the_closing_cancels_it`: the entry reads as it would with no closing, and `closure` is null. Fails at RED.
9. `a_merged_row_hides_the_closure`: text `done`, `closure` null. Fails at RED.
10. `the_queue_and_pending_treat_a_closed_item_as_done`: a Now item with only a closed row is not started by `queue --once`, and `pending` lists nothing. Fails at RED: `pending` lists the project as unread.
11. `status_writes_nothing_with_a_closed_row`: every byte under the case's folder is the same before and after `status`, with and without `--json`, and both exit 0 with the project read (`problem` null in the JSON). Fails at RED only on that `problem`: an unread project writes nothing either.
12. `report_reads_a_closed_row_without_a_notice`: stderr is empty and `skipped_lines` is `[]`. Fails at RED. The harness's command helper does not fit: it passes the queue file, and it fails when an external tool ran. So this case makes its own call, `report <project path> --json`, in a project whose `.shipcraft.toml` it removes first; with that file, `report` would run `shipcraft`.

### Locked cases changed in place

13. `crates/shipmaster-cli/tests/json_snapshots.rs`, `orq_status_v1_matches_its_golden_file`: `fixtures/json-v1/shipmaster-status.json` gains `"closure": null` in its 5 entries. The `.rs` file does not change. The golden file is compared byte for byte and the program prints sorted keys, so in each entry the `closure` line goes right after the last line of `area`, before `holder`, never before `answer`. The RED checks the order by sorting the file's keys again: nothing may change. Fails at RED.

### Locked cases the change could affect

- `status_merged.rs`, `queue_merged.rs`, `journal_merge.rs` and `queue_events_cleanup.rs` pass unchanged. `ok_end_without_merge_row_keeps_todays_state` is the control for a journal with no closing.
- The key tables in `status.rs` and `status_card.rs` allow extra keys. No other case compares a whole status entry: the gate's full run needed no other change.

| Boundary | Cases |
|---|---|
| A good row, a malformed row | 4, 5 |
| A valid ref, an invalid ref | 3 |
| The closing counts, a later attempt, a draft | 1, 2, 8 |
| Merge and closing together | 1, 9 |
| A free item, a checked-out or held one | 6, 7 |
| Queue, pending, report, no write | 10, 11, 12 |

## Limits and open points for later items (not tested here)

- L1: an older binary that meets a `closed` row tells the person to fix or remove the line it cannot read. Removing it loses the evidence. So the new binary is installed everywhere before any row is written (item 134, Process).
- L2: `at` is the time of the closing. All old items closed on one day share that date. The row does not hold the merge's own time.
- L3: the import of ADR-017, decision 5, needs an identity for a closed row. Because an item may have several, it is the item and `at`, not the item alone.

## Expected size

13 cases: 12 new, 1 of them a control, and 1 changed in place.

Product lines, measured in the gate's GREEN with `git diff --no-renames --numstat`, without tests and this file: 219 added and 28 removed (core 164 and 16, journal adapter 37 and 5, app 14 and 4, docs 4 and 3). The limit is 694 added; at 1.44x, 219 is about 315. Tests: 609 lines in the three new files, and 5 in the golden file.

## For the desktop app

> Each entry of the `shipmaster-status` document (still version 1) gains `closure`: `null`, or `{"at": <time>, "by": "migration", "evidence": {"source": "shipcraft-report" | "pr", "ref": <string>}}`.
>
> - It is not null only when `state` is `"done"`. `state` has no new value.
> - Show such an entry as "fechado na migração", with its evidence: for `shipcraft-report`, `ref` is a Shipcraft lock id; for `pr`, it is the pull request number as a string, with no `#`.
> - `at` is when the item was closed, not when it merged. Do not show it as the merge date.
> - Treat a `source` you do not know as plain text.
