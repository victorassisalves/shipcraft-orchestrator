# Item 135: Done does not depend on the queue file

Lane: behavior
Area: queue, status, pending, report, app, json, item-files
Branch: item/135-done-outside-the-queue-file
Fixes release: shipcraft-orchestrator-v0.6.0

This is a fix of shipped behavior: decision 1 of ADR-017 (`docs/adr/adr-017.md`). The RED runs `shipcraft red --fix --fixes-release shipcraft-orchestrator-v0.6.0`.

What changes:
- `shipmaster status` shows the queue file's entries and also every item the journal knows, for each project the file lists. An item a person takes out of the file keeps its state, done included.
- Each status entry gains `listed`: `true` when the queue file names it, else `false`.
- An item that is not listed never starts. Being known only from the journal uses no work-in-progress slot and holds no area.
- The events cleanup also removes the events of done items that are not listed.
- `shipmaster report` lists every item the journal knows, and says whether each was delivered, by the same fold as status.

Order and release: item 133 (the `closed` row), item 134 (`shipmaster close`), then this item. The three ship in one release: the release PR waits for this one. Without the closing, this item would fill the Board with old items that wait for a person. No mechanical pre-item is needed.

Status: draft by Claude, 2026-12-15. The pre-RED gate ran on 2026-12-15, in a scratch clone at 36f6100 with the GREEN of items 133 and 134 on top: the RED and the GREEN were built and run, and the sizes, the times and every "Fails at RED" below are measured. All of it passed, with the cheaper read of decision (e). It assumes that items 125, 133 and 134 are merged.
- choice 1: the release. `shipmaster status` came with item 028 (b11222c), and the first tag that holds it is `shipcraft-orchestrator-v0.6.0`. That tag's `status_view` already plans `spec.entries()` only. No time is recorded for the first report, only the day, so there is no `--reported-at`.
- choice 2: work in progress. **The owner decided it on 2026-12-15, and ADR-017, decision 1, was amended with it.** The ADR first said an unlisted item "holds no WIP slot". Read word for word, that would have freed the slot and areas of an item whose run goes on after a person took it out of Now, and a conflicting item could start over it. It would also change locked cases (fact 8). So this item reads it as: *the journal alone gives no slot; a held lock, a running child, a worktree or the old layout counts as today, listed or not*.
- choice 3: `list` of an unlisted entry is a new string, `"unlisted"`. `null` would change the key's type, and `"later"` would be false.
- choice 4: an unlisted entry that nothing else explains waits with a reason of its own, `not_listed`.
- choice 5: the journal's items are its ids with at least one `start` or `end` row that is not a draft's, or a `merged` or `closed` row, and with the form of an item id. An id of another form is left out with no message. If it were kept, its lock probe would fail, and it would read as running and hold the whole project.
- choice 6: an item found only through a lock or a worktree, with no journal row, gets no entry, as today. It still shows in `projects[].items` and in the project's work in progress.
- choice 7: `pending`, its notices and `answer` stay on listed entries. Else every old wait would reach the person, and `answer … retry` would promise a start that never comes.
- choice 8: the text view stays short. It prints one line for each unlisted item that is not done, and one line with the count of those that are. The JSON has them all.
- choice 9: "report uses the same fold" means the same journal items and the same `JournalRead::delivered` (item 133). It does not mean status's word `done`, which also needs git facts that report does not read.
- choice 10: this replaces item 122's choice 7, "an item the queue file no longer names is never seen done".

Open decisions for Victor (the recommended answer is what this file does):
- (a) choice 2: decided by the owner on 2026-12-15 as this file does it. A live run or a kept checkout of an unlisted item still holds its slot and areas.
- (b) choice 8: the text view counts unlisted done items, against one line each.
- (c) choice 5: ids of another form are left out with no message, against naming them.
- (d) choice 1: `shipcraft-orchestrator-v0.6.0`, against `shipcraft-orchestrator-v0.35.0`, the first release where done came from a journal row (item 065).
- (e) taken by the orchestrating session on 2026-12-15 as recommended: the time of the read (fact 11): `ItemFiles::find` checks a file's name before it asks the disk what the file is, a change of 5 lines with the same results. Against leaving it as it is and raising the limit at 1,000 items to 1.5 s.
- (f) taken by the orchestrating session on 2026-12-15 as recommended: L8: an unlisted item whose lock file cannot be read holds its whole project, as a listed one does. Against ignoring that error for an unlisted item, which could let another item resume beside a run that shipmaster cannot see.

Sources: ADR-017, decision 1 and question (c); ADR-012; items 019, 022, 028, 053, 064, 065, 070, 122, 133 and 134; `docs/specs/spec-04-cli.md` and `spec-05-queue-and-limits.md`.

## Discovery card

- Problem:
  - On 2026-12-13 a person took merged entries out of `now`, and the app's done column went empty, although the journal still held every merge.
  - The same cause leaves the events of such items to the 7-day rule.
- Success signal:
  - Taking a merged item out of the queue file changes its entry from `listed: true` to `listed: false` and nothing else about its state.
  - The queue starts exactly what it starts today (but for L8), and `pending` lists exactly what it lists today.
- Out of this item:
  - items of a project the file does not list; items with no journal row;
  - a missing journal, which still reads as an empty history (ADR-017, decision 4);
  - the app's Board and its "só esta fila" filter, which are the app's own work.
- Process:
  - Pre-RED gate, the RED and the GREEN as in item 133's Process, on main after item 134, with the `--fix` command above. The GREEN stops above 694 added product lines.
  - The RED needs stubs only in `shipmaster-core`: the two new variants with their words and texts, `StatusEntry::listed` that gives `true`, and `ItemNumbers::delivered` that gives `None`. `decide` still answers `NotInNow`.
  - The gate also measured (facts 9 to 13):
    - the locked cases: one full run of the GREEN state;
    - the time of `shipmaster status`, of a queue pass (one each 30 s, `QUEUE_TICK`) and of `close`'s read, before and after. Each journal item costs a lock probe and an item-file read. The limit, a proposal, is 100 ms added at 90 items and 1 s added at 1,000. The first GREEN passed the second one, and open decision (e) is the cheaper read.
  - Before the release PR: a mechanical text change of its own corrects the two lines of L5, with the tests that pin them.
  - After the release, the person closes the old items first (item 134, Process).

## Measured for this item

Facts 1 to 8 were read at 36f6100, before the lines of items 133 and 134; find each anchor again by its text. Facts 9 to 13 are the gate's.

1. `build_view` plans `spec.entries()` only (`crates/shipmaster-core/src/status.rs:1313-1334`), and `gather_projects` takes its ids from the same entries and the held locks (`crates/shipmaster-app/src/read.rs:189-200`).
2. `read_project` has the whole journal at hand, but adds only worktrees, the old layout and the main run lock to those ids (`status.rs:568-574`).
3. `plan_queue` counts as held every gathered item with a worktree, the old layout or a lock, and skips the others (`crates/shipmaster-core/src/queue.rs:585-591`). So an item known only from the journal holds nothing, with no change there.
4. `decide` starts an entry only when its list is Now (`queue.rs:741`). The queue loop plans `spec.entries()` (`crates/shipmaster-core/src/queue_loop.rs:498`), which this item does not change.
5. `pending_view` walks the view's entries (`crates/shipmaster-core/src/pending.rs:468`). `answer` and the notices read that view, so one filter covers the three.
6. The cleanup takes each view entry whose word is `done` (`crates/shipmaster-app/src/queue.rs:122-128`), so it follows with no change of its own.
7. `Numbers::of` builds its items from attempt rows only (`crates/shipmaster-core/src/numbers.rs:307`). An item with only a `merged` or `closed` row is missing, and `report <project> <id>` refuses it. The Why line of that refusal names every item of `Numbers::of` as one with attempts (`numbers.rs:694-712`).
8. Locked cases that pin choice 2: `unlisted_items_count_and_project_reason_precedes_overall` (core, `queue_plan.rs`); and, in the CLI's tests, `run_locks_discover_items_and_slot_holders_are_shown` (`status.rs`), `held_ids_outside_now_and_unreadable_projects_block_fresh_cli_starts` (`queue.rs`) and `held_lock_of_item_not_in_file_holds_whole_project` (`status_held_locks.rs`).
9. RED: with the stubs of Process, fmt and clippy are clean. 16 of the 21 cases fail, each at an assertion, and the 5 controls pass, as each criterion says.
10. GREEN: fmt and clippy are clean, and the full suite passes: 1,169 cases without `shipmaster-cli` and 384 in it. No locked case changes outside criteria 18 to 21. Without the filter in `pending_view`, criteria 4 and 8 fail, so control 4 does test it.
11. Time, with release builds: the median of 15 runs each, in turns, on a machine with 16 cores and a load of 4 to 6. The made-up project has one item file of about 15 kB and one free lock file for each journal item, about 4.5 rows for each, and 5 items in the queue file. `find` lists `docs/items` once for each item, and today it asks the disk about every file there.

    | Read | Before | After, `find` as today | After, with decision (e) |
    |---|---|---|---|
    | `status --json`, 90 items | 87 ms | 102 ms | 94 ms |
    | `queue --once`, 90 items | 88 ms | 103 ms | 97 ms |
    | `close`, refused as unknown, 90 items | 83 ms | 99 ms | 91 ms |
    | `status --json`, 1,000 items | 112 ms | 1,370 ms | 526 ms |
    | `queue --once`, 1,000 items | 116 ms | 1,358 ms | 524 ms |
    | `close`, refused as unknown, 1,000 items | 92 ms | 1,348 ms | 503 ms |

    The limit at 90 items holds either way. The limit at 1,000 holds only with decision (e): 414 ms added, against 1,258 ms.
12. `shipcraft red --fix --fixes-release shipcraft-orchestrator-v0.6.0` (Shipcraft 2.99.0) was tried in a disposable clone. It locks, and the lock holds the tag and the kind `fix`. A name that does not match `release_tags` (`sh*-v*`) is refused before any test runs. The tag is in the remote repository too, and the item-file reader accepts this file's header line.
13. `QueueSpec::projects()` is in the order of the names, not of the file's text: the TOML reader sorts the tables. `status` already prints the projects that way.

## Behavior

### `shipmaster-core`

- `read_project` adds the journal's items (choice 5) to the ids it gathers. A project with a problem adds none. `shipmaster close` gathers through the same function, so it reads them too; its answers do not change.
- `status_view` and `status_view_locks_unlisted` plan the file's entries and then the unlisted ones. Unlisted entries come after every entry of the file, by project in the order of `QueueSpec::projects()` (fact 13), then by id in byte order.
- An unlisted entry goes through the same rules as a listed one that is not in Now. It can read running, done or waiting for a person. Where a Next or Later entry would read `waits: not in Now`, it reads `waits: not in the queue file`, reason `not_listed`.
- `pending_view` skips entries that are not listed.
- `queue_loop` still plans the file's entries only. Its starts, wait lines and end do not change, except as L8 says.

### `shipmaster-adapter-item-files`

- `find` looks at the file's name first, and asks the disk only about a file whose name fits (decision (e)). Its answers do not change.

### `shipmaster status`, the text view

- After the file's entries: one line for each unlisted entry that is not done, in the usual form with `unlisted` as the list.
- Then, when at least one unlisted entry is done: `unlisted: <n> done; shipmaster status <file> --json lists them`, with the queue file's path for `<file>`. With none done there is no such line.
- Then the `stale base` line. With no unlisted entry, the text is today's, byte for byte.

### `shipmaster report`

- Its items are those with an attempt row, as today, in today's order, then those with only a `merged` or `closed` row, in the order of their first such row. `JournalRead` keeps merges and closings in two lists, each with its place among the attempt rows; at one place, merges come before closings. An id is shown as the journal writes it, also one that choice 5 leaves out of status.
- The `items <n>` of the report's second line, and the draft trial's `with no draft` count, include the items with no attempt. The medians do not change.
- An item with no attempt has zero attempts, no phases and no locks. `shipmaster report <project> <id>` accepts it.
- When the report was read from Shipcraft, or failed, `shipcraft.items` still has one entry for each item of `items`, in the same order. With the report read, an item with no attempt has the existing reason `shipmaster recorded no lock for this item`.
- The refusal of an unknown id keeps its texts. Its Why line names only items with at least one attempt, and reads `the journal holds no attempt` when there is none.
- Each JSON item gains `delivered`. The text of an item with attempts does not change.

### Docs (the GREEN's edits)

- `docs/specs/spec-04-cli.md`: the status bullet and its section (unlisted entries, `listed`, the two text lines, the new `list` and `reason` values), the report bullet and the line on `report --json` (`delivered`), and the cleanup sentence in "What shipmaster writes".
- `docs/specs/spec-05-queue-and-limits.md`: done and the view no longer depend on the file; what an unlisted item holds (choice 2).

The GREEN does not edit `docs/adr/adr-017.md`: its sentence is amended before the RED (Process).

## Frozen interface

```rust
// shipmaster_core
pub enum QueueList { Now, Next, Later, Unlisted }   // one new variant; no queue file writes it
pub enum WaitReason { /* as today, and */ NotListed }
impl StatusEntry {
    pub fn list(&self) -> &'static str;             // also "unlisted"
    pub fn listed(&self) -> bool;                   // false only for "unlisted"
}
impl ItemNumbers {
    pub fn delivered(&self) -> Option<&'static str>; // "merged", "closed"
}
```

The signatures of `plan_queue`, `gather_project`, `status_view`, `StatusPorts::new`, `pending_view`, `pending_waits` and `Numbers::of` do not change.

`shipmaster-status`, version 1, each entry:

| Key | Value |
|---|---|
| `listed` | new: `true` or `false` |
| `list` | `"now"`, `"next"`, `"later"`, or the new `"unlisted"` exactly when `listed` is `false` |
| `state` | unchanged; never `can_start` when `listed` is `false` |
| `reason` | as today, or the new `"not_listed"`, with the text `waits: not in the queue file` |
| `closure` | item 133's, listed or not |

`projects[].items` gains the journal's items; their keys do not change. `title` is there as for any item: the item file's title, or `null` when the file is missing or cannot be read. `projects[].in_progress` and every `wip` count keep today's meaning.

`shipmaster-report`, version 1, each item of `items`: the new key `delivered`, `"merged"`, `"closed"` or `null`.

The text view, with 901 the file's only entry (`<file>` stands for the queue file's path):

```text
now p1 901: done; areas a901; last green 1 ok
unlisted p1 903: waits for a person: green ended ok; areas a903; last green 1 ok
unlisted p1 905: waits: not in the queue file; areas a905; last red 1 interrupted
unlisted: 2 done; shipmaster status <file> --json lists them
stale base: not checked; shipmaster status never fetches
```

The report's text of an item with no attempt, when the report has no Shipcraft lines:

```text
item 904: red attempts 0, green attempts 0, fix attempts 0; shipmaster fix rounds: ci 0, review 0
  locks shipmaster recorded: none
  total: attempts 0 (); attempt time unknown for 0 of 0 attempts; cost unknown for 0 of 0 attempts; tokens none reported
  human minutes: not measured
```

Unchanged: every flag, exit code and refusal text (`report` with the id of an item that has only a `merged` or `closed` row now succeeds); the `shipmaster-pending`, `shipmaster-answer`, `shipmaster-error` and `shipmaster-watch` documents; what the queue starts, except as L8 says.

## Acceptance criteria (countable)

In `crates/shipmaster-core/tests/queue_unlisted.rs` (new):

1. `an_unlisted_entry_never_starts`: unlisted entries whose facts would start fresh, resume, or resume through a `retry` answer give no start and read `NotListed`. The listed entries' states, the starts and `in_progress` are the same with and without them. Fails at RED.

In `crates/shipmaster-core/tests/status_unlisted.rs` (new), with the fakes of `status_view.rs`:

2. `the_journals_items_are_gathered`: ids with an attempt, only a merge, or only a closing are gathered once each. An id with only draft rows, and the ids `a-b`, `A1`, the empty one and one of 41 characters, are not. One of 40 characters is. Fails at RED.
3. `unlisted_entries_follow_the_files_entries`: the order over two projects, given to `QueueSpec` in an order that is not the order of their names or of the views; an item in the file's Later is listed; an item with only a worktree or a held lock has no entry. Fails at RED.
4. `pending_lists_no_unlisted_entry`: unlisted entries that wait for a person, and an unlisted run in its merge wait, are in neither `pending_view` nor `pending_waits`. Control: passes at RED, where there is no such entry yet.

In `crates/shipmaster-cli/tests/status_unlisted.rs` (new), with the harness of `status_merged.rs`:

5. `a_merged_item_taken_out_of_the_file_stays_done`: with the item in the file, then out of it, the JSON entry differs only in `list` and `listed`. The same for a closed item and its `closure`. Out of the file, both still have their object in `projects[].items`, with the `title` of the item file; with that file deleted, `title` is `null`. Fails at RED.
6. `the_text_view_counts_unlisted_done_items`: the lines of Frozen interface, and no count line while no unlisted item is done. Fails at RED.
7. `the_text_view_is_unchanged_when_every_item_is_listed`: no `unlisted` line. Control: passes at RED.
8. `an_unlisted_wait_is_not_answered`: the item waits in `status`; `pending` lists nothing; `answer` with the id it would have refuses, and writes nothing. Fails at RED: `status` has no entry.
9. `journal_items_hold_no_slot_and_no_area`: with a limit of 1 and an unlisted waiting item that shares the area, a Now item can start and work in progress is 0. Control: passes at RED.
10. `an_unlisted_kept_worktree_still_holds_its_slot`: work in progress is 1, a Now item that shares its area waits, and the entry waits for a person with `listed` false. Fails at RED: no entry.
11. `a_running_item_taken_out_of_the_file_still_runs`: with its item lock held and a journal row, it reads `running`, `listed` false, and work in progress is 1. Fails at RED: no entry.
12. `a_project_that_cannot_be_read_has_no_unlisted_entry`: a journal with a bad line adds none, and the listed entries read `project_unread`. Control: passes at RED.
13. `reading_unlisted_items_writes_nothing`: every byte under the case's folder is the same after `status`, `status --json` and `pending`. `status` shows the unlisted item. Fails at RED.

In `crates/shipmaster-cli/tests/queue_unlisted.rs` (new):

14. `the_queue_starts_no_unlisted_item`: with a free slot and an unlisted item whose worktree could resume, `queue --once` starts nothing. Control: passes at RED.
15. `the_cleanup_removes_the_events_of_unlisted_done_items`: those of an unlisted merged item and of a closed one go; those of an unlisted item that waits for a person, and of an id with no journal row, stay. Fails at RED.

In `crates/shipmaster-core/tests/report_delivered.rs` (new):

16. `the_report_lists_every_item_the_journal_knows`: the order, with a merge and a closing at one place, the item filter on a merge-only id, and the text of an item with no attempt. With a Shipcraft report read, that item has an entry in the delivery items with the no-lock reason. An unknown id's Why line names only the items with attempts, and reads `the journal holds no attempt` when the journal has only merges and closings. Fails at RED.
17. `delivered_is_the_journals_fold`: `merged`; `closed`; both, which gives `merged`; neither; and either one followed by a later attempt, which gives `None`. Fails at RED.

### Locked cases changed in place

18. `crates/shipmaster-cli/tests/json_snapshots.rs`, `orq_status_v1_matches_its_golden_file`: `shipmaster-status.json` gains `"listed": true` in its 5 entries.
19. The same file, `orq_report_v1_matches_its_golden_file`: `shipmaster-report.json` gains `delivered` in each item of `items`.

Cases 18 and 19 change only the golden files. Both files are compared byte for byte and the program prints sorted keys: `listed` goes right after `list`, and `delivered` goes at its sorted place in each item. The RED checks the order by sorting each file's keys again: nothing may change. Two more compare a whole report item, or its exact keys, and gain `delivered`:

20. `crates/shipmaster-cli/tests/report.rs`, `report_json_contains_attempts_sums_rounds_and_filtered_items`: the object of item 902 gains `"delivered": null`.
21. `crates/shipmaster-cli/tests/report_shipcraft.rs`, `measured_edge_json_preserves_item_objects_and_text_inserts_after_human_minutes`: the object of item 902 and the list of keys gain `delivered`.

### Locked cases the change could affect

- `queue_events_cleanup.rs` keeps `p1-950`: it has no journal row.
- The cases of fact 8, which hold an unlisted item through a lock or a worktree, pass under choice 2.
- `repeated_text_and_json_keep_every_path_unchanged_and_never_fetch` passes: status still writes nothing.
- The other cases of `report.rs` and `report_shipcraft.rs`, and `numbers.rs`, pass unchanged.

| Boundary | Cases |
|---|---|
| In the file, out of it | 5, 7 |
| Which ids count | 2, 3 |
| Never starts | 1, 14 |
| Slot: the journal alone, a checkout, a run | 9, 10, 11 |
| Pending and answer | 4, 8 |
| A project that cannot be read | 12 |
| Cleanup: done, not done | 15 |
| Report | 16, 17 |

## Limits and open points for later items (not tested here)

- L1: `listed` means "in this queue file". When two queue files name the same project, each shows the other's items as unlisted.
- L2: an unlisted item that stopped with its worktree kept still holds a slot and is not in `pending`. `status` is where it shows.
- L3: ids are compared as written: `65` and `065` are two items.
- L4: a done item with a kept branch and no `merged` row stops being done when the branch is deleted, as today.
- L5: two lines of the report's "not measured" list become wrong: "items delivered without shipmaster run: they have no row and are not listed" (an item closed with `--pr` has a row and is listed), and the one that says the journal has no row for the merge. Their texts are pinned in `report.rs`, `report_shipcraft.rs`, core's `numbers.rs` and the report's golden file, so changing them here would pass the cap of 24. A mechanical text change after this item corrects both before the release PR (Process).
- L6: the release tag in the header has the program's old name. Shipcraft takes it (fact 12).
- L7: the status entry of a merged item does not name its PR, though its `merged` row holds it; a closed one shows its evidence in `closure`. A later item may add a key for the merge.
- L8: the item lock file of an unlisted item that cannot be read (for example, a folder stands in its place) already stops every fresh start, because the locks cannot be listed. Now the item also reads running and holds its whole project, as a listed one does, so another item of that project with a worktree no longer resumes until a person fixes the lock file. The gate saw it.

## Expected size

21 cases: 17 new, 5 of them controls (4, 7, 9, 12 and 14), and 4 changed in place. The cap is 24. The gate found no further case to change in place, so the report part (16, 17, 19, 20 and 21) stays in this item.

Product lines, measured in the gate's GREEN with `git diff --no-renames --numstat`, without tests and this file: 138 added and 23 removed (core 123 and 13, item-files adapter 5 and 4, app 2 and 0, docs 8 and 6). The limit is 694 added; at 1.44x, 138 is about 199. Tests: 1,094 lines in the five new files, and 12 added in the four changed ones.

## For the desktop app

> `shipmaster-status` (still version 1) now also has entries for items that are not in the queue file.
>
> - Each entry gains `listed`, a boolean. `list` is `"unlisted"` exactly when `listed` is `false`; otherwise it is `"now"`, `"next"` or `"later"` as before.
> - Unlisted entries come after the file's entries, by project in the order of `projects`, then by id. Their `state` is `"done"`, `"waits_for_person"`, `"running"` or `"waits"`, never `"can_start"`. A new `reason`, `"not_listed"`, has the text `waits: not in the queue file`.
> - The Board shows `state: "done"` entries whatever their `listed` value. The filter "só esta fila" keeps only `listed: true`. A screen that keeps only `list: "now"` does not show unlisted entries, and one that groups by `list` meets a value it does not know.
> - Show an entry with a `closure` as "fechado na migração" (item 133).
> - An older binary sends no `listed`. Read a missing key as `true`.
> - `projects[].items` is longer: it holds the journal's items too. Each one has its `title`, from the item file; it is `null` when there is no file that can be read. Take the items in progress from `projects[].in_progress`, not from the length of `items`.
> - `shipmaster-pending` is unchanged: it lists only items of the queue file.
> - `shipmaster-report`: each item of `items` gains `delivered`: `"merged"`, `"closed"` or `null`. It also lists items with no attempt, and `shipcraft.items`, when it is not empty, has an entry for each of them too.
