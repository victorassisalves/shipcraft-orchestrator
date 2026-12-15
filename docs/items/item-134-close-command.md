# Item 134: A person closes an old item with shipmaster close

Lane: behavior
Area: journal, app, cli
Branch: item/134-close-command

This is a new behavior: the writing half of decision 2 of ADR-017 (`docs/adr/adr-017.md`). It has no line that names a release it fixes, and the RED runs `shipcraft red` without `--fix`.

What changes: a new command, `shipmaster close <file> <project> <id>... --from-report|--pr=<number>`. It appends one `closed` row (item 133) to the project's journal for each item a person names. The evidence comes from `shipcraft report`, or is a pull request number the person gives. No other command writes the row, and `shipmaster status` never does.

Order and release: item 133, then this item, then item 135. The three ship in one release: the release PR waits until item 135 is merged. No mechanical pre-item is needed.

Status: draft by Claude, 2026-12-15. The pre-RED gate passed on 2026-12-15, in a scratch clone at 97f1a2b with item 133's GREEN on top: the RED and the GREEN were built and run, and the sizes and every "Fails at RED" below are measured. It assumes that items 125 and 133 are merged.
- choice 1: the command takes the queue file and the project's name, as `shipmaster watch` does. Item locks live beside the queue file, so a project path alone could not show every run.
- choice 2: the person names each id. There is no "all" and no range. Ids outside 014 to 065 are accepted, because an item merged by hand has the same gap.
- choice 3: one evidence flag is required. `--from-report` takes one or more ids. `--pr=<number>` takes exactly one id.
- choice 4: with `--from-report`, the evidence is the last Shipcraft lock the journal recorded for the item, drafts left out, and `shipcraft report` must give that lock the state `merged`. The lock must belong to the item's latest work: a later start with no lock (a fresh RED, or a GREEN of the mechanical lane) refuses as no lock. An earlier merged lock is not enough, because the later work may be open.
- choice 5: `--pr` is the person's word. The command does not check it, calls no network, and the row's source `pr` says so.
- choice 6: all or nothing. Every id is checked before the first row is written, and the write itself checks that no named item got a new row since.
- choice 7: safe to repeat. An id that is already closed prints one line, writes nothing and does not fail the command. When nothing is left to close, `shipcraft` does not run.
- choice 8: an item with no journal row can be closed, only with `--pr`, and only when its item file exists. The file check catches a wrong id such as `64` for `064`.
- choice 9: no `--json`, no new refusal code and no new document. It is a one-time migration that a person runs in a shell. The refusals this item adds carry the generic code `refused`.
- choice 10: the writer is a port of its own, not a method of `Journal` with a default body. A default would hide a missing implementation.

Open decisions for Victor (the recommended answer is what this file does):
- (a) choice 2: ids outside 014 to 065 are accepted and their row also says `by: "migration"`, against a limit on the range.
- (b) choice 5: `--pr` is not checked, against a check through `gh`, which adds a network call and a login.
- (c) choice 8: an item with no journal row can be closed when its item file exists, against leaving every such item out of the history. An old id with neither a row nor an item file cannot be closed, and stays out.
- (d) choice 9: no `--json`, against a `shipmaster-close` document for the app.

Sources: ADR-017, decision 2; items 041 (Shipcraft's lock lines), 065, 069 and 125 (the session guard), 117 (the project refusal) and 133; `docs/specs/spec-04-cli.md`.

## Discovery card

- Problem:
  - Items delivered before the `merged` row existed, and items merged by hand, never read done. Nothing lets a person record that they were delivered.
- Success signal:
  - One `shipmaster close … --from-report` with the old ids whose latest work has a merged lock writes one row each, with the lock id as evidence. `shipmaster status` then reads them done. An old id with no lock takes its own `--pr` command.
  - The same command again writes nothing and exits 0.
  - A running, checked-out, merged or unknown item, or one whose lock did not merge, stops the command before it writes anything.
- Out of this item:
  - undoing a closing (a later attempt of the item cancels it, item 133);
  - checking a PR number; closing from the desktop app;
  - the OS lock for appends (ADR-017, decision 3).
- Process:
  - The RED and the GREEN as in item 133's Process, on main after item 133. The GREEN stops above 694 added product lines.
  - The RED needs stubs only for `shipmaster-core` and the journal adapter. `append_closed` gives `Ok(Written(vec![]))`, `close_open_ids` and `close_rows` give `Ok` with an empty list, and `close_session_refusal` gives a refusal with empty texts. A stub of `append_closed` that gives `Err` makes case 6 pass at RED. The app and the CLI need no stub: their cases run the program, which does not know `close` yet.
  - After the release, the person does these steps in order:
    1. install the new binary in every place an older `orq` or `shipmaster` is on the PATH;
    2. end any `shipmaster queue` that still runs on the older one (its children keep running), and start it again on the new one;
    3. only then run `shipmaster close`, for this repository in four commands (fact 8):
       - `--from-report` with the 47 ids: 016 to 020, 022 to 032 and 035 to 065;
       - `--pr=21` with 014 alone;
       - `--pr=22` with 015 alone;
       - `--pr=37` with 034 alone.

    Items 021 and 033 have neither a row nor an item file, so they stay out (choice 8).

    An older binary refuses the project once a closed row is in its journal (item 133, choice 3).

## Measured for this item

Facts 1 to 7, 9 and 10 were read at 97f1a2b, before item 133's lines; find each anchor again by its text.

1. `shipmaster answer` is the model: the session refusal comes first, then the queue file, the clock, the view, the decision and the write (`crates/shipmaster-app/src/read.rs:63`).
2. `gather_projects(spec, extra)` gathers ids the file does not list (`read.rs:174`). So the command sees the locks, worktree, rows and item file of any id a person names. Given a queue spec with only the named project and no entry, it reads no other project.
3. `Journal::open` creates a missing journal (`crates/shipmaster-adapter-journal/src/lib.rs:619`), and `append` answers `Ok(())` when it writes nothing (`:648`). The command uses neither, nor `links::folders`, which makes the folder.
4. `write_line` writes one line in one write, then syncs (`lib.rs:211`). When the file does not end with a line break, it adds one first. The reader takes a last line with no line break when it is a whole row, and does not put it in `skipped()`. So the writer needs its own check of the last byte.
5. `ShipcraftReport::delivery` runs `shipcraft report --json` once, read only. It gives `None` when the project has no `.shipcraft.toml` (`crates/shipmaster-adapter-shipcraft/src/lib.rs:997`). A lock line has a `state`, `merged` among its values (item 041, fact 2).
6. A fresh clone has no Shipcraft run log, and the adapter refuses that report (`lib.rs:934`). There, only `--pr` works.
7. `shipmaster-app` may re-export seven core names (`APP_CORE_NAMES`, `crates/shipmaster-arch/src/lib.rs:444`). So the use case takes plain arguments, and `None` stands for "from the report".
8. This repository's journal and `shipcraft report --json`, read on 2026-12-15. Of the items 014 to 065, 48 have rows and none has a `merged` row. 47 of them pass choice 4, each with a `merged` lock. Item 014 ran in the mechanical lane and recorded no lock; its commit on main names PR 21. Items 015 and 034 have an item file and no row; their commits name PR 22 and PR 37. The gate read only the journal again: 48 of these items have rows, and 47 have a lock for their latest work. It did not check the `merged` state again.
9. A start row holds a lock only when the run already had one: a fresh RED's does not (`crates/shipmaster-core/src/lib.rs:2003`), nor does a mechanical GREEN's (`crates/shipmaster-core/src/pr/item.rs:225`). A RED's lock is in its `ok` end row (`crates/shipmaster-core/src/pr/journaled.rs:316`).
10. `argv::decode` runs before the dispatch and knows six commands by name (`crates/shipmaster-cli/src/argv.rs:32-44`). An argument of any other command that is not UTF-8 prints the usage line of `run`.
11. The program writes JSON keys in alphabetical order, so the row's bytes are in the order shown under Frozen interface, not in the order of item 133's example. A reader does not depend on it.
12. The gate, RED: with the stubs of Process, fmt and clippy are clean, and all 22 cases fail, each at an assertion. The 15 CLI cases fail because the program prints `run`'s usage line, exit 2.
13. The gate, GREEN: fmt and clippy are clean, and the full suite passes: 1,163 cases without `shipmaster-cli` and 373 in it, `entry_layer.rs` and `app_surface.rs` included. No existing test file changes.
14. Case 17 is the first test that reads `ItemStatus::merged()` (item 133, fact 10).

## Behavior

### The order

1. Arguments. A wrong one is a usage error, exit 2, and nothing is read. The form of each id is checked here, in the CLI, with the `is_item_id` that `watch` uses. `ClosedRow::new` checks only the ref, so `shipmaster_app::close::close` expects ids of that form, each given once, from its caller.
2. The session guard. Inside an agent session, refuse.
3. The queue file, then the project's name in it.
4. The project's view, with every named id gathered, and no other project. A project that cannot be read refuses. A skipped journal line is one such cause.
5. The ids, in the rules below. The first rule that any id breaks refuses, and names every id that breaks it, in the order given:
   1. unknown: no counting merge or closing, no attempt row, and no item file that can be read. A missing file, several files for one id and a file that cannot be parsed all count (`ItemStatus::item_file_error`);
   2. running: its item lock is held, a run lock names it, or one of the two cannot be read;
   3. checked out: it has a worktree, or its branch is checked out in the project checkout;
   4. merged: a `merged` row of it counts.
6. Ids with a counting closing are already done and are left out. If none is left, print and exit 0.
7. The evidence. With `--pr`, the number. With `--from-report`, `shipcraft report` once, then the rules. A report that fails refuses before them:
   1. no lock: the item's rows hold no lock; the last lock they hold is not of the form `.shipcraft/locks/<id>.json`, or its `<id>` is not a valid `ref` (`ClosedRow::new` gives `None`); or a start row with no lock follows the last row that holds one. An earlier good lock does not help. Draft rows are ignored;
   2. not merged: the report has no line for the item's last lock, or its state is not `merged`.
8. The write. The journal is read again, once. An id that reads delivered by then is left out, and counts as already done. If any other id has a different number of non-draft rows than in step 4's view, the command refuses and writes nothing. Else each row is appended in order.

### The write

- It never creates the journal or its folder, and refuses a link there as `open` does.
- It refuses a journal with a line it cannot read, and one whose last line has no line break at its end, even when that line is a whole row (fact 4).
- A failed write or sync refuses. Rows already written stay, and running the command again goes on from there.
- A run that writes a `start` or `end` row of a named item between the view and the second read stops the command. This window is not small: `shipcraft report` runs inside it.
- Only the time between that second read and the append is left open (L2). A `start` row that lands in it stands before the closing and does not cancel it. A `start` row after the append cancels the closing (item 133). When a `merged` row lands at the same moment, both rows stand and the merge wins.

### Docs (the GREEN's edits)

- `docs/specs/spec-04-cli.md`: the command, in the command list, and the journal's entry in "What shipmaster writes".
- `docs/specs/spec-05-queue-and-limits.md`: `shipmaster close` joins the commands that refuse inside an agent session.

## Frozen interface

```text
shipmaster close <file> <project> <id>... --from-report|--pr=<number>
```

Arguments:
- `--from-report` and `--pr=<number>` may stand anywhere after `close`. Exactly one of them is given, once.
- `<number>` is 1 to 9 ASCII digits, the first not `0`.
- The other words are `<file>`, `<project>` and at least one `<id>`, in that order. Each `<id>` has the form of an item id: 1 to 40 of `a` to `z`, `0` to `9` and `_`, the first not `_`. A repeated id counts once, at its first place.
- `--pr` takes exactly one id, after repeats are dropped: `901 901 --pr=21` is one id.
- An argument that is not UTF-8 is handled as for `status`: a flag prints the usage line below, exit 2, and any other word gets the existing refusal `argument <text> is not UTF-8`, exit 1.
- Anything else, `--json` and `--pr 21` included, prints this on stderr, exit 2:

```text
shipmaster: usage: shipmaster close <file> <project> <id>... --from-report|--pr=<number>
```

Success, on stdout, exit 0, with one line per id in the order given, then the count:

```text
shipmaster: closed p1 901 by migration (shipcraft-report 66a3beb6a1da)
shipmaster: p1 902 is already done; nothing written
shipmaster: close: 1 closed, 1 already done
```

With `--pr=21` the first line ends `(pr 21)`.

Refusals, on stderr, exit 1, with nothing on stdout. `<ids>` is joined by `, `.

| When | Line 1, after `shipmaster refused: ` | Why | Next |
|---|---|---|---|
| In a session | `shipmaster close does not run inside an agent session that shipmaster started` | `<marker> or ORQ_SESSION is set, and shipmaster sets both in every agent session it starts; a session never closes an item for a person` | `run shipmaster close from your own shell, outside every agent session; if this shell is not one, run unset <marker> ORQ_SESSION, then run shipmaster close again` |
| Project not in the file | `project <project> is not in queue file <file>` | `shipmaster close closes items of a project the queue file names, and it names <names>` | `name one of its projects, or add <project> to the queue file` |
| Project unread | `<nothing>` | `project <project> cannot be read: <problem>` | `fix what the Why line says, then run shipmaster close again` |
| Unknown | `<nothing>` | `no journal row and no item file shipmaster can read in docs/items for: <ids>` | `write each id as its item file does, or fix that file, then run shipmaster close again` |
| Running | `<nothing>` | `running, or with a lock that cannot be read: <ids>` | `wait until their shipmaster run ends, then run shipmaster close again` |
| Checked out | `<nothing>` | `still checked out, in a worktree or in the project checkout: <ids>` | `check that checkout for unmerged work, remove it yourself, then run shipmaster close again` |
| Merged | `<nothing>` | `the journal already shows as merged: <ids>` | `leave these ids out, then run shipmaster close again` |
| No Shipcraft project | `<nothing>` | `the project has no .shipcraft.toml, so there is no shipcraft report` | `<pr>` |
| Shipcraft refused | Shipcraft's own refusal, all its lines as they are (ADR-003) | | |
| Report failed otherwise | `<nothing>` | `<the error, as shipmaster status words a tool's error>` | `fix what the Why line says, or <pr>` |
| No lock | `<nothing>` | `the journal holds no Shipcraft lock for the latest work of: <ids>` | `<pr>` |
| Not merged | `<nothing>` | `shipcraft report does not show the last lock as merged for: <id> (<lock>: <state>), …` (`no line` in place of `<state>` when the report has none) | `wait for the merge, or, if this machine did not see it, <pr>` |
| Changed meanwhile | `<nothing>` | `the journal got new rows while shipmaster close was checking: <ids>` | `run shipmaster close again; it checks every id again` |
| Write failed | `shipmaster close could not write the journal of project <project>` | `<the error>` | `fix what the Why line says, then run shipmaster close again; items already closed stay closed` |

- `<nothing>` is `shipmaster close closed nothing in project <project>`.
- `<pr>` is `close each item alone with --pr=<number>, the pull request that merged it`.
- `<marker>` is what the app passes, `SHIPMASTER_SESSION` (item 125).
- A refused queue file prints the refusal `shipmaster status` prints.
- `CloseEvidence::Pr` with a number that is not a valid ref (the CLI never gives one) refuses with `<nothing>`, the Why `<number> is not a pull request number of 1 to 9 digits` and the Next `<pr>`. No case pins this text.

```rust
// shipmaster_core
pub trait ClosedRows {
    /// Reads the journal again, then appends, in order, each row whose item is not delivered
    /// yet. The number beside a row is how many non-draft rows its item had when it was
    /// decided. Never creates the journal.
    fn append_closed(&self, common_dir: &Path, rows: &[(ClosedRow, usize)])
        -> Result<ClosedAppend, ToolError>;
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClosedAppend {
    /// One answer per row: whether it was written.
    Written(Vec<bool>),
    /// These undelivered items have another number of rows now; nothing was written.
    Changed(Vec<String>),
}
#[derive(Debug, Clone, PartialEq)]
pub enum CloseEvidence { Pr(u64), Report(Result<Option<DeliveryRead>, ToolError>) }

/// Step 4's unread project, then rules 5.1 to 5.4; the ids still to close, in order.
/// An id the view did not gather is unknown.
pub fn close_open_ids<'a>(project: &ProjectView, ids: &[&'a str]) -> Result<Vec<&'a str>, Refusal>;
/// Step 7; one row per id, in order, with the length of the item's `ItemStatus::rows()`.
pub fn close_rows(project: &ProjectView, ids: &[&str], evidence: &CloseEvidence, at: Timestamp)
    -> Result<Vec<(ClosedRow, usize)>, Refusal>;
pub fn close_session_refusal(marker: &str) -> Refusal;

// shipmaster_adapter_journal
impl ClosedRows for JournalFiles { /* … */ }

// shipmaster_app
pub enum SessionCommand { Run, Queue, Answer, Close }   // rules.rs, one new variant
/// close.rs; `pr: None` is `--from-report`. The text has no final newline.
pub fn close(file: &Path, project: &str, ids: &[&str], pr: Option<u64>, env: &Environment)
    -> Result<String, Refusal>;                          // shipmaster_app::close::close
```

The row is item 133's, exactly its six keys. `at` is the same for every row of one command. The line's bytes:

```json
{"at":"2026-12-16T12:00:00.000Z","by":"migration","evidence":{"ref":"66a3beb6a1da","source":"shipcraft-report"},"item":"901","kind":"closed","v":1}
```

No test calls the helpers that build the last two refusals of the table (in the gate, two public functions of `shipmaster-core`), so the GREEN is free to shape them.

Unchanged: the `Journal` trait, every other command, every JSON document and golden file, and every refusal code.

## Acceptance criteria (countable)

In `crates/shipmaster-core/tests/close.rs` (new), with views gathered through fakes as in `status_view.rs`:

1. `the_session_refusal_names_both_variables`: its three lines, for two markers. Fails at RED.
2. `the_last_recorded_lock_is_the_evidence`: an item with two locks, the last one merged, gives that lock's id; a lock named only by a `draft` row is ignored. Fails at RED.
3. `a_lock_that_did_not_merge_refuses`: no lock; a merged lock followed by a RED start with no lock, its attempt open, refused or interrupted; a merged lock followed by a GREEN start with no lock; a path of another form, alone and after a good lock; a lock id that is not a valid `ref`; no line in the report; `open`; `closed`; `merge_not_observed`; and the first of two locks merged but not the last. The refusal names every such id and no other. Fails at RED.
4. `no_report_refuses`: `Ok(None)`, `Missing` and `Failed` give their Why and Next; `Refused` gives Shipcraft's refusal unchanged. Fails at RED.

In `crates/shipmaster-adapter-journal/tests/journal_close.rs` (new):

5. `append_closed_writes_one_line_for_each_item_not_delivered`: the exact keys and bytes; `false` for an item already merged or closed and for a repeat in the same call; `true` for one that ran again after its closing, given its present number of rows. Fails at RED.
6. `append_closed_refuses_a_journal_it_cannot_trust`: a missing journal and a missing folder (nothing is created), a line it cannot read, a torn last line, a whole last line with no line break, a newer `v`, and a link in place of the file or of the folder. Each is an error, and the bytes are unchanged. Fails at RED.
7. `append_closed_writes_nothing_when_an_item_has_new_rows`: two items, one with a `start` row more than the number given: `Changed` names it alone, and the bytes are unchanged. A new `draft` row, or a new row of another item, does not count. An item that got a `merged` row gives `false`, not `Changed`. Fails at RED.

In `crates/shipmaster-cli/tests/close.rs` (new), with a fake `shipcraft`:

8. `closes_items_from_shipcraft_report`: two ids, one of them given twice, one not in the queue file and one with the unheld item lock file an ended run leaves: the output, the two rows, and no other file changed. `status` then reads the listed one done with its `closure`. Fails at RED.
9. `closes_one_item_with_a_pull_request`: the flag before the other words and after them, and an id given twice; `shipcraft` does not run. Fails at RED.
10. `an_item_with_no_row_needs_its_item_file_and_a_pull_request`: with the file, `--pr` closes it and `--from-report` refuses as no lock; without the file, or with one that cannot be parsed, both refuse as unknown. Fails at RED.
11. `closing_again_writes_nothing`: exit 0, the `already done` lines, the same journal bytes, and `shipcraft` does not run. Fails at RED.
12. `an_item_that_ran_again_can_be_closed_again`. Fails at RED.
13. `wrong_arguments_print_the_usage_line`: no flag; both flags; a flag twice; `--pr=0`, `--pr=021`, `--pr=`, `--pr=+21`, 10 digits and `--pr 21`; `--pr` with two ids; no id; a bad id; an empty one; `--json`. Exit 2, and nothing is read. Fails at RED.
14. `inside_a_session_nothing_is_read_or_written`: each of the two variables, also empty, even with a queue file that does not exist. Fails at RED.
15. `a_running_item_is_refused`: a held item lock, an item lock that cannot be read, and a run lock in its worktree. Fails at RED.
16. `a_checked_out_item_is_refused`: a worktree with no run, and the old layout. Fails at RED.
17. `a_merged_item_is_refused`: a counting merge refuses; a merge that a later attempt cancelled does not. Fails at RED.
18. `one_bad_id_stops_every_id`: a good id and a running one: the good one is not written. Fails at RED.
19. `a_project_that_cannot_be_used_is_refused`: not in the file; a journal line it cannot read; a refused queue file. Fails at RED.
20. `a_missing_journal_is_not_created`: with an item file and `--pr`, the write refuses, and the journal folder still does not exist. Fails at RED.
21. `an_argument_that_is_not_utf8_is_refused`: a flag prints the `close` usage line, exit 2; a file, a project and an id each get the refusal, exit 1. Nothing is read. Fails at RED.
22. `a_run_that_starts_meanwhile_stops_the_command`: the fake `shipcraft` appends a `start` row of one of two ids before it prints its report. The command refuses as changed meanwhile, and writes no closing. Fails at RED.

### Locked cases changed in place

None: the gate's full run needed no change. `every_usage_line_names_shipmaster` keeps its table; criterion 13 covers the new line.

### Locked cases the change could affect

- `crates/shipmaster-app/tests/rules.rs`: the new variant changes no existing one.
- `refusal_codes.rs` and `json_names.rs` pass unchanged (choice 9).
- `argv_utf8.rs` and `answer_argv_utf8.rs` pass unchanged: `decode` gains one command.
- `crates/shipmaster-arch/tests/entry_layer.rs` and `app_surface.rs` are controls.

| Boundary | Cases |
|---|---|
| Arguments | 9, 13, 21 |
| The session guard | 1, 14 |
| Evidence: good, missing, not merged | 2, 3, 4, 8, 9 |
| No rows; unknown id | 10 |
| Repeat; ran again | 5, 11, 12 |
| Running; checked out; merged | 15, 16, 17 |
| All or nothing | 18 |
| A row written meanwhile | 7, 22 |
| A journal it cannot trust | 6, 19, 20 |

## Limits and open points for later items (not tested here)

- L1: a wrong `--pr` number is recorded as given. Running the item again, or removing the line by hand, is the only way back.
- L2: no OS lock protects the time between the second read and the append. A run whose `start` row lands exactly there has that row before the closing, so the item reads done until the run writes its next row. ADR-017, decision 3, adds the lock; this writer must hold it from its second read to its last append.
- L3: an item lock beside another queue file that names the same project is not seen. Its worktree is, so such an item refuses as checked out or running once its worktree exists.
- L4: a write that fails partway prints no line for the rows it did write. The next run shows them as already done.

## Expected size

22 cases, all new, with no control. None is changed in place. The cap is 24.

Product lines, measured in the gate's GREEN with `git diff --no-renames --numstat`, without tests and this file: 512 added and 14 removed (core 263 and 2, journal adapter 81 and 3, app 95 and 3, CLI 70 and 4, docs 3 and 2). The limit is 694 added; at 1.44x, 512 is about 737. Tests: 1,067 lines in the three new files.

If the real GREEN passes 694 added lines (1,000 at 1.44x), the split is `--pr` first (with the guard, the rules and the writer), then `--from-report`.

## For the desktop app

> There is a new command, `shipmaster close <file> <project> <id>... --from-report|--pr=<number>`. A person runs it once, in a shell, to close old items.
>
> - It has no `--json`, and no document changes. The app should not call it.
> - Its effect shows in `shipmaster status --json`: the item's entry has `state` `"done"` and a `closure` that is not null (item 133).
> - It writes only to the project's attempt journal. An app that watches files sees that file change.
