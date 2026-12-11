# Item 066: item 053c, the evidence texts in `orq pending` (0.2 Flow)

Area: pending

A new behavior, not a fix of shipped behavior. `orq pending` (item 053) lists what waits for a person, with the paths of the evidence. The person still opens each path to read it. This item shows the evidence texts in the entry itself: the PR and the last refusal from the item's queue log, and the open decisions from the item file (the text view names their labels; `--json` carries their texts). It gives the `ok_end` entry a `next` text that names `shipcraft merge <n>` when the log names the PR. It also lists an item whose `orq run` waits for its merge right now. Like item 053, it only reads: no file is written, `gh` never runs, and nothing is fetched.

This is item 053's third slice, called 053c in item 053's file (its section "The third slice, 053c"). Its seed, written when item 053 was split before its RED, is kept in the owner's notes outside this repository. Every fact below was measured again at 7b2f87d. The criteria are numbered from 1.

Status: draft by Claude for the RED. Victor delegated the delivery of the 0.2 items autonomously (item 049's Status), and on 2026-12-11 said to go on autonomously with everything. So the orchestrating session takes the seed's choices below as the owner's, re-measured at 7b2f87d, and the PR lists them:
- choice 1: the item is numbered 066, not 053c. orq itself accepts `053c` as an id (fact 1), but the locked case `repository_items_keep_loading_with_cards` reads every item file's id as a number and panics on `053c` (`crates/orq-adapter-item-files/tests/item_card.rs:224`). Item 049b became item 050 the same way.
- choice 2: the scope is the seed's slice, and nothing else: the queue log's PR and last refusal (choice 3), the item file's open decisions (choice 4), the two `ok_end` texts (choice 5), and the live merge wait (choice 6).
- choice 3: the PR and the last refusal come from the item's queue log, `<file>.orq/logs/<project>-<item>.log`, from its last run: the text after its last `orq queue: starting ` line. They are read only when the log is not older than the item's last journal row, so a newer hand run does not get an older queue run's refusal. A run started by hand has no queue log, so its entry has no PR and no refusal.
- choice 4: open decisions are read from the item file `orq status` reads, from the first line that starts with `Open decisions for Victor`. They are shown only on an entry that waits for a person, the merge wait included. Decisions of an item that does not wait are not listed: nothing can close one yet (053b), and 25 item files hold 118 of them (fact 6).
- choice 5: the `ok_end` command stays the rerun (item 053 choice 9). Its `next` text has two forms. With a PR from the log, it names `PR #<n>` and `shipcraft merge <n>`, as orq run's own merge-wait line does. With no PR, it says that no queue log names the PR, and names no command. orq never merges (ADR-009).
- choice 6: an item whose `orq run` waits for its merge now gets an entry, `merge_wait`, read from its queue log while its item lock is held. It has no command: the merge is the person's judgment. Its `next` text names `shipcraft merge <n>`. This closes item 053's open decision (i).
- choice 7: only regular files are opened (symbolic links followed, as `orq status` follows them). Nothing else is opened, so a FIFO at the log path cannot make `orq pending` wait.
- choice 8: read-only, as item 053: no write, no lock, no `gh`, no fetch. The log is read from its end under a byte limit, and the item file from its start under a byte limit.
- choice 9: the no-PR `ok_end` text is item 053's locked text, changed. This is the declared contract change: exactly one locked case changes in place, under its own name (criterion 13). Items 032, 036, 038 and 065 are the precedents.
- choice 10: not a fix of shipped behavior, so there is no `Fixes release:` line. Item 053's no-PR text is not wrong: it tells the person to merge and then rerun, which is still the step. It is less exact, because it cannot name the PR. The Area line is `pending` alone (fact 10).
- choice 11: the JSON gains `pr`, `refusal` and `decisions` on every entry, under version 1, as item 053's JSON section announced. The reason `merge_wait` and the action `merge` are new values. Item 053's rule already tells a reader to treat an unknown action as `read_status`.

Open decisions for Victor, raised in the PR (each can be reversed by a later item):
- (a) choice 4: the open decisions of an item show only while it waits for a person, usually at its merge. Once merged they show nowhere. 053b lists every unanswered decision and lets `orq answer` close it.
- (b) choice 3: the PR and the refusal come only from queue logs. A hand run shows neither, and the person reads its terminal. The alternative, `gh pr list --head <branch>`, is a network call that `orq status` and `orq pending` have avoided so far.
- (c) choice 6: a `merge_wait` entry offers no command. The alternative is `shipcraft merge <n>` as its command. It runs in the project checkout and merges without a look at the PR.
- (d) Limits: a child refused before its first journal row is not listed. This is item 053's open decision (g), which item 053 moved to 053c and this item does not take. Listing it from its queue log is a later item of about 30 lines and one criterion.
- (e) Limits: the file reads stay in `crates/orq-cli/src/pending.rs`, to keep the Area line `pending` alone. The alternative is an adapter in `orq-adapter-journal`, which adds the area `journal`.

The file is `docs/items/item-066-pending-evidence.md`, so the branch is `item/066-pending-evidence`. Run it with plain `orq run` or a queue entry without `--draft`.

Sources:
- AGENTS.md (the Shipcraft block; format and lint), `.shipcraft/briefs/red.md` (two cases per rule; controls are fine) and `green.md`.
- Item 053 (`docs/items/item-053-pending-inbox.md`: its Behavior, JSON, criteria, open decisions (d) and (i), and its section "The third slice, 053c"), and the seed's parts moved out of item 053 before its RED.
- Items 020 (the merge wait and its notice), 028 (`orq status`), 030 and 036 (the queue's logs), 052 (the discovery card), 063 (no print macros in `pending.rs`), 064 (held item locks in `orq status` and `orq pending`), 065 (the merge row: a merged item is done and leaves `orq pending`).
- spec-04 (`orq pending`), spec-05 (its last open question), ADR-004, ADR-009.
- Code read at 7b2f87d:
  - `crates/orq-core/src/pending.rs`: `PendingEvidence` 11-18, `PendingEntry` 57-76 and its getters 101-155, `OK_END_NEXT` 190, `item_action` 201-239 (the `ok_end` arm 218), `pending_view` 250-389 (the `waits_for_person` filter 264, `last` 273, `log` 286, `item_file` 287-289), `shown` 392-394, `Display for PendingView` 400-446;
  - `crates/orq-cli/src/pending.rs`: `EvidenceFiles` 19-31, `pending` 33-70, `entry_json` 81-107, `view_json` 109-117;
  - `crates/orq-cli/src/main.rs`: `read_pr` 312-317, `finish` 414-432, `is_item_id` 681-688, the `--queue` item lock 926-936, `say` 1834-1837;
  - `crates/orq-core/src/lib.rs`: `Refusal::verbatim` 304-318;
  - `crates/orq-core/src/status.rs`: `ItemStatus::rows` 247, `is_item_id` 374-381, `branch_item` 384-388, `StatusEntry::person` 726-736, `word` 749, `running_text` 1029-1043, the `Running` arm 1090;
  - `crates/orq-core/src/journal.rs`: `Timestamp::from_unix_millis` 57, `unix_millis` 62, `AttemptStart::at` 271, `AttemptEnd::at` 350, `JournalRow` 399-404;
  - `crates/orq-core/src/pr.rs`: the PR line 448, the merged lines 198 and 1016, the merge-wait line 1073-1075, the resumed merged-at-head arm 779;
  - `crates/orq-core/src/queue_loop.rs`: the log path 403-404;
  - `crates/orq-adapter-agent/src/children.rs`: the log opened for append 70-75, the start line 87-92, the child's stdout and stderr 104-105, the end line 140;
  - `crates/orq-adapter-item-files/src/lib.rs`: `find`'s prefix 36, `card` 228, `valid_area` 410-417; `queue_file.rs`: `is_name` 286-291.
- Tests read at 7b2f87d: `orq-cli`'s `pending.rs` (its `Fixture`, `OK_END` 20, criterion 8's case 504-534), `status_held_locks.rs` (`lock_file` 80-85, `hold` 86-94), `status_merged.rs`, `closed_streams.rs` 297-314; `orq-core`'s `pending_parts.rs`; `orq-adapter-item-files`' `item_card.rs` 202-238 and `item_areas.rs`; `orq-cli`'s `run_resume_merged.rs` 246 and `fixtures/refusal.txt` (three lines: `shipcraft refused: the build failed …`, `Why: …`, `Next: …`).

## Discovery card

- Problem:
  - `orq pending` gives the path of the queue log and of the item file, and nothing of what they say. For a refused item the person opens the log, finds the last run, and reads the refusal. For an item at its merge, the person opens the item file to find the open decisions that should be read before the merge. After this item, the text view names which decisions are open (their labels) and `--json` carries their texts; the person still opens the item file to read them in the text view.
  - The `ok_end` entry cannot name the PR. Its `next` text says `shipcraft merge <n>, where <n> is the PR's number`, while the queue log holds the number (`orq: pr #105 https://github.com/<owner>/<repo>/pull/105 at <sha>` in a real log, fact 4).
  - An item whose `orq run` waits for its merge is `running` in `orq status`, so `orq pending` does not list it (fact 5). Yet it waits for one thing only: a person's merge.
- Success signal, with real git and the real binary:
  - `orq pending <q>` on a queue with a refused item prints the entry `p1/901/refused/red-1` with the three `refused:` lines from the last run of its queue log; with a log older than the last row, the same entry without them.
  - An `ok_end` item whose log names PR #80 shows `pr: #80 <url>` and a `next` text that names `shipcraft merge 80`.
  - An item whose run holds its item lock and whose log's last run waits for the merge of PR #80 shows one `p1/901/merge_wait` entry with its open decisions; after `orq: merged` in the log, no entry.
  - A FIFO at the log path does not make `orq pending` wait.
- Out of this item:
  - `orq answer`, the answers' store and the notifications (053b);
  - open decisions of items that do not wait, and decisions listed only in a PR body;
  - a child refused before its first journal row (open decision (d));
  - the PR of a hand run (open decision (b));
  - a backfill for items that merged before item 065 (Limits).
- Process:
  - The RED writes two new test files:
    - `crates/orq-core/tests/pending_evidence_parts.rs` (criteria 1 to 3);
    - `crates/orq-cli/tests/pending_evidence.rs` (criteria 4 to 12).
    It changes one locked case in place (criterion 13).
  - The stubs (Frozen interface; an unused argument takes a leading `_`):
    - in `crates/orq-core/src/pending.rs`: the two constants, the three new trait methods, `PendingDecision` and `PendingLogFacts` with their fields and getters as written; `pending_open_decisions` returns an empty `Vec`; `pending_log_facts` returns `PendingLogFacts::default()`; `PendingEntry`'s `pr` and `refusal` return `None` and `decisions` returns `&[]`;
    - in `crates/orq-cli/src/pending.rs`: `EvidenceFiles` implements the three new methods as stubs (`modified` returns `None`; `head_text` and `tail_text` return `Ok(None)`). The trait's new methods are required, so the crate does not build without them (fact 12).
  - At RED, criteria 1 to 10, 12 and 13 fail. Criterion 11 (the FIFO) is a control: today's `is_file` already refuses a FIFO. Only criterion 7 may split, into exactly two cases: its first step, and its second and third steps together; both fail against the stubs. Criteria 4, 8 and 12 stay one case each, because one of their steps passes at the base (a control) and another holds the failing assert. Each case keeps at least one assert that fails against the stubs, except criterion 11's. If any other criterion passes, or any other case fails, the RED stops and reports it before `shipcraft red`.
  - The RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`, then `shipcraft red`. It commits the tests, the stubs, the changed case and the lock in one commit, `test: RED for item 066`. It uses exactly the file and function names under Acceptance criteria; if it cannot, it stops and reports.
  - The GREEN changes the two `pending.rs` files, edits the docs (Behavior, "Docs"), runs `cargo fmt` and clippy, and makes one commit. `pending.rs` in `orq-cli` keeps no print macro (`closed_streams.rs` 297-314). The orchestrating session names `docs/specs/spec-04-cli.md`, `docs/specs/spec-05-queue-and-limits.md` and `docs/roadmap.md` in the GREEN's prompt.

## Measured for this item

Checked on 2026-12-11 on macOS (Darwin 27.2.0) with git 2.54.0 (Apple Git-157) and rustc 1.99.1. orq was built from a `git archive` copy of 7b2f87d in the session's scratch folder, with its own `CARGO_TARGET_DIR`, deleted afterwards. Nothing ran in the real checkout. No agent, `shipcraft` or `gh` ran.

1. The id. orq accepts `053c` everywhere it reads an id: `orq run` (`main.rs` 681-688), the queue file (`queue_file.rs` 286-291), the item file's lookup by the prefix `item-<id>-` (`orq-adapter-item-files/src/lib.rs` 36, so `053` does not match `item-053c-`), and the branch reader (`status.rs` 384-388). But with a copy of an item file named `item-053c-probe.md` in `docs/items`, `cargo test -p orq-adapter-item-files --test item_card` failed: `repository_items_keep_loading_with_cards` panicked at `item_card.rs:224:37`, which is `id.parse::<u32>().unwrap()`. So the id is 066 (choice 1).
2. The repository. `main` is at 7b2f87d, release 0.35.0, after item 065. `git worktree list` shows only the main checkout. The newest item file is item 065's. No item is in flight.
3. The queue log. Its path is `<file>.orq/logs/<project>-<item>.log` (`queue_loop.rs` 403-404). The queue opens it for append (`children.rs` 70-75), writes `orq queue: starting <program> <args>` before each child (87-92), and `orq queue: pid <n> ended with <exit>` after the child ends (140). The child's stdout and stderr go to it (104-105). `orq run` writes its rows during the run and its refusal last, in `finish` (`main.rs` 414-432). So a log written by the run that wrote the last row is never older than that row.
4. Real queue logs. The owner's queue has 14 logs (items 052 to 065), each with one run. Their shapes, with the owner and repository replaced:
   - the PR line `orq: pr #105 https://github.com/<owner>/<repo>/pull/105 at <sha>` (`pr.rs` 448), parsed by `read_pr` (`main.rs` 312-317): the number up to the first space, the URL up to the last ` at `;
   - the wait line `orq: waiting for your merge of PR #105 (shipcraft merge 105, or the button on <url>); orq never merges` (`pr.rs` 1073-1075), then `orq: merged <sha>` and `orq: done: item 065` (`pr.rs` 1016-1017), then `orq queue: pid <n> ended with exit 0`;
   - item 052's log: after the wait line, `orq: gh pr view failed: exit 1: check your internet connection or https://githubstatus.com; reading again in 30 s`, a line `orq: worktree <path> kept for item/052-…`, then the refusal `orq refused: PR #84 has a new head <sha> while orq waited`, `Why: …`, `Next: … merge it yourself with shipcraft merge 84`. The log ends there, with no `orq queue: pid` line;
   - item 058's log holds two lines that look like refusals and are not: `orq: shipcraft pr refused:` (nothing after `refused:`) and `orq: > shipcraft refused: PR #98 is not ready: review requested changes`, followed by `orq: > Why: …` and `orq: > Next: …`. By `Refusal::verbatim`'s rule (`lib.rs` 304-318: the text before ` refused: ` is not empty and holds no white space), neither is a refusal.
5. The live merge wait, on the scratch build. A project `p1` with item 901 (a worktree, rows `green 1` start and `ok` end), a queue file with Now `p1 901`, a lock file `F/items/p1-901.lock` with pid 4242 as `status_held_locks.rs` writes it, and a log whose last run ends with the wait line and a `gh pr view failed … reading again` line:
   - with the lock not held, `orq status` prints `now p1 901: waits for a person: green ended ok; areas *; last green 1 ok`, and `orq pending` lists `p1/901/ok_end/green-1`;
   - with the lock held by another process, `orq status` prints `now p1 901: running (pid 4242); areas *; last green 1 ok`, and `orq pending` prints `pending: 0 waiting for a person; …`.
   The `running` text is `running_text` (`status.rs` 1029-1043).
6. The item files at 7b2f87d. 25 of the 62 files in `docs/items` have a line that starts with `Open decisions for Victor`, each once. Under them, 118 lines start a decision (`- (` and a label `a` to `i`), with 9 continuation lines that start with spaces. 24 sections end at an empty line. Item 053's section ends at its line `- (b), (c) and (g) moved to item 053c …`, which is not a decision, so only its `(a)` is read (Limits). The longest decision line has 952 characters. The largest item file is item 049's, 122,927 bytes.
7. Item 065. A merged item that `orq run` saw has a merge row, so it is `done` and leaves `orq pending` (`status_merged.rs`). `ok_end` remains for: a PR stage that stopped before the merge (the cap, the merge-wait limit, a `gh` failure, a reboot); a merge by hand that no rerun has seen yet; a merged item that kept its worktree; and items merged before item 065, which have no merge row.
8. The locked case that changes. In the scratch copy, `OK_END_NEXT` (`pending.rs` 190) was set to this item's no-PR text, and `cargo test --workspace --locked --no-fail-fast` ran. Exactly one case failed: `pr_stage_in_now_and_next_explains_merge_then_rerun` in `crates/orq-cli/tests/pending.rs`, at its assert at line 516. Its constant `OK_END` (line 20) is used at lines 520 and 528. Every other case passed.
9. The other locked `orq pending` cases. `refused_item_has_exact_text_and_evidence_paths` and `repeated_reads_are_stable_never_write_fetch_or_call_gh_even_inside_a_session` write a log with no PR and no refusal, and item files with no open decisions, so their lines do not change. `json_has_the_versioned_schema_and_lossless_command` allows extra keys and visits only the kinds in its table. `status_held_locks.rs` and `status_merged.rs` list no item with a log.
10. The Area. `valid_area` accepts `pending` (`orq-adapter-item-files/src/lib.rs` 410-417). The code changes only `crates/orq-core/src/pending.rs` and `crates/orq-cli/src/pending.rs`, both item 053's module. `main.rs` and `lib.rs` do not change.
11. `clippy.toml` disallows only `std::env::args`. The bounded reads need `std::fs::File`, `Seek` and `Read`, which no rule forbids.
12. The stubs, compiled. In the scratch copy, the stubs of Process with this file's names: `cargo fmt --all` and `cargo clippy --workspace --all-targets --locked -- -D warnings` passed. A name test with `use orq_core::*` that used every new name passed. `cargo test -- --list` listed 1,068 cases. `pending.rs` (13 cases), `status_held_locks.rs` (12), `closed_streams.rs` (11), `status_merged.rs` (4) and `pending_parts.rs` (1) all passed with the stubs.

## Choices

1. Why 066 (choice 1). A file name `item-053c-…` breaks a locked case (fact 1). Changing that case for an id is not this item's work. The seed's text is kept; only the number changes.
2. Why the queue log, and why its age (choice 3). It is the only local record of a run's refusal and PR (fact 4). Only the last run counts: an older refusal was already acted on. The entry's command is a hand run, which writes rows but no queue log. Without the age check, the next `orq pending` would show the queue run's refusal under the hand run's new id. A log is never older than the rows of its own run (fact 3). Times are compared in whole seconds, because some file systems keep only seconds.
3. Why decisions only on waiting entries (choice 4). 118 decisions in 25 files, with no way to close one, would hide the few that need an answer now (fact 6). The merge is when they matter, so the merge wait shows them.
4. Why two `ok_end` texts (choice 5). `ok_end` covers a cap stop, the merge-wait limit and a reboot, and a merge by hand (fact 7). A merge by hand does not end the item: only a rerun that sees the merge does (`run_resume_merged.rs` 246, `merged_outside_orq_after_close_finishes_and_removes_worktree`). So both texts say merge, then run the command. The rerun stays the command, because `shipcraft merge` on a PR whose CI failed is wrong, and the rerun refuses again with the reason.
5. Why a live merge wait entry (choice 6). The person's only step is the merge, and `orq status` shows `running` (fact 5). Its item lock is the proof that a run is alive. The log's last run is the proof that it waits for the merge. Both are read already, so it costs about 40 lines.
6. Why regular files only (choice 7). `orq status`'s Limits name a FIFO at the journal as a way to make the view wait. `orq pending` checks each path before it opens it, and opens nothing else.
7. Why read from the ends (choice 8). A queue log grows with every run of its item; only its last run counts, and that is at its end. Open decisions are near the start of an item file. 256 KiB of log and 1 MiB of item file are far above what fact 4 and fact 6 measured.

## Behavior

### The port and the pure parts (`crates/orq-core/src/pending.rs`)

- `PendingEvidence` stays a read-only port. Its implementation never creates, writes or locks a file, and opens only a path for which `is_file` is true.
- `pending_open_decisions(text)`:
  - The section starts after the first line that starts with `Open decisions for Victor`. No such line: an empty list.
  - In the section, a line that starts with `- (`, then a label of 1 to 3 of `a-z` and `0-9`, then `) `, starts a decision. Its text is the rest of the line after `) `, with trailing white space removed.
  - A line that starts with a space or a tab and is not blank continues the current decision: its text gains `\n` and the line, trailing white space removed.
  - The section ends at the end of the text, at a blank line (empty or only white space), or at any other line.
  - Lines are split at `\n`; a trailing `\r` is removed from each line first.
- `pending_log_facts(text)`. Lines are split at `\n`; a trailing `\r` is removed from each line first.
  - The last run is the lines after the last line that starts with `orq queue: starting ` (that line excluded); with no such line, every line.
  - A refusal line is a line `<by> refused: <what>`, where `<by>` is the text before the first ` refused: `, not empty and with no white space (`Refusal::verbatim`'s rule).
  - `pr`: of the last run's lines that start with `orq: pr #` and parse as `read_pr` parses them (`u64::from_str` of the text up to the first space; the URL is the text up to the last ` at `), the last one. A line that does not parse is skipped.
  - `refusal`: the last refusal line of the last run. From that line, every line through the first line that starts with `Next: ` after the first later line that starts with `Why: `, all in the last run, every line kept. When that line has no later `Why: ` and `Next: `, `None`; an earlier refusal line is not used.
  - `merge_wait`: true when the last run has a line that starts with `orq: waiting for your merge of PR #`, and no line after the last such line starts with `orq: merged ` or `orq queue: pid `, or is a refusal line. Other lines after it (`orq: gh pr view failed: …`, `orq: worktree … kept …`) do not end the wait.

### `pending_view` (`orq-core`)

Item 053's steps stay, with these changes. `F` = `spec.folder()`, `last` = the item's last journal row (`ItemStatus::rows()`'s last), and `at(last)` its `at()` (`AttemptStart::at` or `AttemptEnd::at`).

1. The log's facts. For an item entry, after `log` is listed (it `is_file`): its facts are read only when there is no `last`, or when `evidence.modified(log)` is `Some(m)` and `m.unix_millis() / 1000 >= at(last).unix_millis() / 1000`. Then `pending_log_facts` of `tail_text(log, PENDING_LOG_TAIL_LIMIT)` gives the facts. When the facts are not read, or `tail_text` gives an `Err` or `Ok(None)`, the facts are `PendingLogFacts::default()`. The `log` path is listed either way. The entry's `pr` and `refusal` are the facts' `pr` and `refusal`.
2. The decisions. When `item_file` is listed: `decisions` = `pending_open_decisions` of `head_text(item_file, PENDING_ITEM_TEXT_LIMIT)`. An `Err` or `Ok(None)` gives none.
3. The `ok_end` row of the action table uses the facts' `pr` (next section).
4. The live merge wait. A `StatusEntry` `e` whose `word()` is `running` gets an entry when its log `is_file`, its facts are read under rule 1, `facts.merge_wait()` is true, and `facts.pr()` is `Some((n, url))`. In the view's order, with the other item entries:
   - `id` = `<project>/<item>/merge_wait`; `reason` = `merge_wait`; `phase` and `attempt` `None`; `list` = `e.list()`;
   - `why` = `e.text()` + `; orq run waits for your merge of PR #<n>`;
   - `action` = `merge`; no command; `next` from the table;
   - `pr` = `(n, url)`; `refusal` = the facts' `refusal`; `decisions` by rule 2;
   - `item_file`, `journal`, `log`, `worktree` and `branches` as for any item entry; no test and no wrong-test report.
   A `running` entry without all of this gets no entry, as today.
5. A project entry has no PR, refusal or decision.

### Actions (the rows that change or are new)

`<cmd>` and `REPAIR` are item 053's. `<n>` is the PR's number.

| reason | action | command | next |
|---|---|---|---|
| `ok_end`, with a PR | `pr_stage` | `<cmd>` | `the PR stage stopped; merge PR #<n> yourself once its checks pass (shipcraft merge <n>; orq never merges), then run the command, which sees the merge, ends the item and removes its worktree; run it before the merge and it waits for the merge again, starts a paid fix or review, or refuses again` |
| `ok_end`, no PR | `pr_stage` | `<cmd>` | `the PR stage stopped and no queue log names its PR; merge the item's PR yourself once its checks pass (orq never merges), then run the command, which sees the merge, ends the item and removes its worktree; run it before the merge and it waits for the merge again, starts a paid fix or review, or refuses again` |
| `merge_wait` | `merge` | none | `merge PR #<n> yourself once you checked it (shipcraft merge <n>, or the button on its page; orq never merges); the orq run that waits sees the merge, ends the item and removes its worktree` |

Every other row is item 053's, unchanged.

### The text

`Display for PendingView` gains three kinds of lines. Every outside text (the URL, the refusal lines, the labels) has control characters but tab dropped, as `shown` does today. The block of an entry is now:

```
<id>: <why>
  next: <next>
  run: <command text>                      only with a command
  pr: #<n> <url>                           only with a PR
  refused: <line>                          one per refusal line, only with a refusal
  test: <t>                                only with a test
  branches: <b>                            only with a branch
  item file: <path>                        each path only when listed
  journal: <path>
  log: <path>
  worktree: <path>
  wrong-test report: <path>
  decisions: (<label>), (<label>)          only with a decision
```

The first line, the last line and the left-out `run:` line are item 053's.

### The command line (`crates/orq-cli/src/pending.rs`)

`EvidenceFiles` gains three methods:
- `modified`: `std::fs::metadata(path)` (links followed); when it is a regular file, its `modified()` as a `Timestamp` (`Timestamp::from_unix_millis` of the milliseconds since the epoch); `None` when it is not a regular file, or on any error.
- `head_text`: `Ok(None)` when `is_file` is false; else at most `limit` bytes from the start, as lossy UTF-8.
- `tail_text`: `Ok(None)` when `is_file` is false; else at most `limit` bytes from the end, as lossy UTF-8. A text that does not start at byte 0 drops everything up to and including its first `\n`, unless the byte before the cut is `\n` (then nothing is dropped).
- A read error is `ToolError::Failed`, which `pending_view` treats as no text.

### The JSON, version 1

The entry gains three keys; two object kinds are new. A reader ignores keys it does not know (item 053).

| object | key: type |
|---|---|
| entry | item 053's keys, and `pr`: pr or null; `refusal`: [str] or null; `decisions`: [decision] |
| pr | `number`: int; `url`: str |
| decision | `label`: str; `text`: str |

- `action` may be `merge`, and `reason` may be `merge_wait`.
- Outside texts keep their control characters (serde_json escapes them).
- A project entry has `pr` and `refusal` `null` and `decisions` `[]`.

### Docs (mechanical, in the GREEN commit)

- spec-04, the `orq pending` line: ``(the wrong-test report, the journal, log, worktree and item file paths); read-only, as `orq status` (item 053).`` becomes ``(the last refusal and PR of its queue log, the wrong-test report, the item file's open decisions, the journal, log, worktree and item file paths), and each item whose orq run waits for its merge; read-only, as `orq status` (items 053 and 066).``
- The roadmap's inbox idea: ``- Shipped: `orq pending <file> [--json]` (item 053)`` becomes ``- Shipped: `orq pending <file> [--json]` (items 053 and 066)``, and ``- Open: `orq answer` and the notifications (053b); the queue log's refusal and PR and the item file's open decisions in `orq pending` (053c)`` becomes ``- Open: `orq answer` and the notifications (053b)``.
- spec-05's last open question gains: `Item 066: orq pending shows the PR its queue log names, and lists a merge that a live orq run waits for as merge_wait.`

## Limits and open points for later items (not tested here)

- Live check: one, tiny, read-only, by the orchestrating session after the merge: `orq pending <a queue file listing this checkout>` and `--json`. It reads only.
- A run started by hand writes no queue log: its own PR, refusal and merge wait are not shown. The entry's command is a `--queue` run, so a hand run of it takes the item lock (`main.rs` 926-936, item 027) and shows as `running`. If the last queue run died during its merge wait (a reboot: its log ends at the wait line, with no `orq queue: pid` line), that hand rerun is listed as `<project>/<item>/merge_wait` with the queue run's PR and refusal until it writes a row. Usually that is true, because the rerun resumes the wait; while it judges CI before a fix row, it is not. A hand rerun that refuses before it writes a row leaves the queue log newer than the last row, so the entry shows the queue run's older refusal under the same id; the `log:` path and the terminal tell them apart.
- A child refused before its first journal row leaves no row: a missing item file, a refused `--notify`, a missing agent program, or `--draft` for a project without `[roles] green_start = "beside-red"`. `orq status` shows such an item as `can start (fresh)`, and `orq pending` does not list it. Its queue log says why (open decision (d)).
- An item merged before item 065 has no merge row. If its worktree is gone and its branch deleted, it reads `ok_end`, and its log's last run names its PR, so the `next` text asks to merge a PR that is merged. The same holds for a merged item that kept its worktree (item 065 leaves it `ok_end`, fact 7): its log's last run has `orq: merged <sha>` after the PR line. The log's `orq: merged` line is not read for `ok_end`. The owner's queue file lists no such item now.
- Item 053's own section of open decisions ends at its line `- (b), (c) and (g) moved …` (fact 6). Item 053 has merged, so it never waits again.
- The PR body's decisions are not read; the item file's are, and the house style copies them into the PR.
- The text view lists the open decisions by label only (`decisions: (a), (b)`); their texts are in `--json`. Printing each decision's text in the text view is a later item.
- Dropping control characters from the PR's URL in the text view is not tested; criterion 10 tests it on the refusal lines only.
- The log is read from its last 256 KiB. Criterion 12 pins only that it is read from its end, under a limit between 72 KB and 720 KB. A run whose `orq queue: starting` line is further back is read from the cut, which starts at a whole line. That the cut drops a partial first line, and keeps the first line whole when the byte before the cut is `\n`, is not tested; the PR review checks it.
- The item file is read from its first 1 MiB (fact 6: the largest is 123 KB); `PENDING_ITEM_TEXT_LIMIT` is not tested. It is the project checkout's copy, as `orq status` reads it. An item file that `ItemFiles` cannot load gives no item file path and no decisions.
- `ok_end` cannot tell a cap stop, the merge-wait limit and a reboot apart from the journal. The refusal lines from the log tell them apart for a queue run. A journal row for a cap stop stays open (item 020's Limits).
- A log or item file swapped for a FIFO between `is_file` and the open is followed.
- A merge wait whose log names no PR (no `orq: pr #` line in its last run) gets no entry, and its `ok_end` has the no-PR text. orq prints that line before a wait it reaches through the PR steps (fact 4), but not on one path: a resumed run that finds the PR merged at its head with no merge commit yet (`pr.rs` 779, `(PrState::Merged, None) if pr.head() == head`) goes to the wait without the PR line. Reading `<n>` from the wait line itself is a later item of a few lines.
- A merge wait of an item the queue file does not list has no entry, as in `orq status`.
- The file reads live in the entry crate's evidence adapter, behind the core port (open decision (e)). Moving them to an adapter crate is mechanical and changes no case.

## Frozen interface

New in `crates/orq-core/src/pending.rs`, re-exported from `orq_core` as today (`pub use pending::*;`). Every new name starts with `Pending`, `pending_` or `PENDING_` (item 053 choice 14). Bodies are the GREEN's; the stubs are in Process.

```rust
/// The most bytes of an item file `pending_view` reads, from its start (item 066).
pub const PENDING_ITEM_TEXT_LIMIT: u64 = 1_048_576;
/// The most bytes of a queue log `pending_view` reads, from its end (item 066).
pub const PENDING_LOG_TAIL_LIMIT: u64 = 262_144;

pub trait PendingEvidence {
    // item 053's three methods, unchanged: common_dir, item_file, is_file
    /// Item 066: the modification time of the regular file at `path`; `None` when it is not
    /// one or cannot be read.
    fn modified(&self, path: &Path) -> Option<Timestamp>;
    /// Item 066: at most `limit` bytes from the start of the regular file at `path`, lossy
    /// UTF-8; `Ok(None)` when it is not a regular file.
    fn head_text(&self, path: &Path, limit: u64) -> Result<Option<String>, ToolError>;
    /// Item 066: at most `limit` bytes from the end of the regular file at `path`, lossy
    /// UTF-8; when cut, it starts at the first line that starts after the cut point, or at the
    /// cut point when that is a line start; `Ok(None)` when it is not a regular file.
    fn tail_text(&self, path: &Path, limit: u64) -> Result<Option<String>, ToolError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingDecision {
    label: String,
    text: String,
}
impl PendingDecision {
    pub fn label(&self) -> &str;
    pub fn text(&self) -> &str;
}
pub fn pending_open_decisions(text: &str) -> Vec<PendingDecision>;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PendingLogFacts {
    pr: Option<(u64, String)>,
    refusal: Option<Vec<String>>,
    merge_wait: bool,
}
impl PendingLogFacts {
    pub fn pr(&self) -> Option<(u64, &str)>;
    pub fn refusal(&self) -> Option<&[String]>;
    pub fn merge_wait(&self) -> bool;
}
pub fn pending_log_facts(text: &str) -> PendingLogFacts;

impl PendingEntry {
    // item 053's getters, unchanged, and:
    pub fn pr(&self) -> Option<(u64, &str)>;
    pub fn refusal(&self) -> Option<&[String]>;
    pub fn decisions(&self) -> &[PendingDecision];
}
```

`Timestamp` and `ToolError` are today's `orq_core` types. `PendingDecision` and `PendingLogFacts` have no public constructor; tests reach them only through the two functions.

The `orq` binary: `orq pending <file> [--json]`, unchanged usage line and exit codes (item 053).

Unchanged and called by the tests, as at 7b2f87d: `orq_core::pending_shell_quote`; `QueueFile::new`, `QueueFile::read`; the `orq` binary's `pending <file> [--json]`; `fixtures/run_support.rs`'s `Case` (`new`, `root`, `project`, `init_at`, `write_at`, `git_ok`, `clean_command`, `child_path`, `git_program`), `quote` and `text`; `std::fs::File::try_lock` and `File::set_modified`.

## Acceptance criteria (countable)

### The pure parts (`crates/orq-core/tests/pending_evidence_parts.rs`)

1. `pending_open_decisions`, in a case `open_decisions_start_at_the_section_and_end_at_a_blank_or_other_line`.
   - On `"# Item 9: t\n\n- (z) before the section.\nOpen decisions for Victor, raised in the PR (each can be reversed):\n- (a) keep the first way.  \n- (b) take the second way\n   - with a sub-point.\r\n- (c3) third.\n\n- (d) after the blank line.\nOpen decisions for Victor:\n- (e) a second section.\n"`: exactly three decisions, labels `a`, `b`, `c3`, texts `keep the first way.`, `take the second way\n   - with a sub-point.` and `third.`.
   - On `"Open decisions for Victor:\n- (a) one.\n- (b), (c) and (g) moved.\n- (d) after.\n"`: exactly one decision, `a`, `one.` (fact 6's line ends the section).
   - On `"Open decisions for Victor:\n- (abcd) four letters.\n- (e) after.\n"`, on `"Open decisions for Victor:\n- (a)no space.\n"` and on `"no section\n- (a) x.\n"`: no decision.
2. `pending_log_facts`, the PR and the refusal, in a case `log_facts_read_the_last_runs_last_pr_and_whole_last_refusal`. `S` = `68d2538787714139583150e290eeaac5d4742506`.
   - On `L1` = these lines, each with `\n`: `orq queue: starting /bin/orq run /p 901 --worktree --queue=/q.toml`, `orq: pr #7 https://x/pull/7 at S`, `shipcraft refused: old`, `Why: old why`, `Next: old next`, `orq queue: pid 11 ended with exit 1`, `orq queue: starting /bin/orq run /p 901 --worktree --queue=/q.toml`, `orq: pr #8 https://x/pull/8 at S`, `orq: pr #x9 https://x/pull/9 at S`, `orq: a progress line`, `orq refused: CI failed (round 2 of 2)`, `Why: w`, `Next: n`, `orq: red refused: not one`, `orq: shipcraft pr refused:`, `orq: > shipcraft refused: PR #8 is not ready`, `orq: > Why: w2`, `orq: > Next: n2`, `orq queue: pid 12 ended with exit 1`: `pr()` is `Some((8, "https://x/pull/8"))`, `refusal()` is `["orq refused: CI failed (round 2 of 2)", "Why: w", "Next: n"]`, and `merge_wait()` is false. The lines `orq: red refused: not one` and `orq: > shipcraft refused: …` are not refusals (their `<by>` holds a space), nor is `orq: shipcraft pr refused:` (fact 4).
   - On `L1` plus the lines `orq queue: starting /bin/orq run /p 901 --worktree --queue=/q.toml`, `orq refused: first`, `Why: a`, `Next: b`, `shipcraft refused: half`, `Why: only why`: `pr()` and `refusal()` are both `None` (the last refusal line is incomplete, and the complete one before it in the same run is not used).
   - On `"orq: pr #5 https://x/pull/5 at S\r\nshipcraft refused: the lock is open\ndetail line\nWhy: b\nmore why\nNext: c\nafter\n"` (no starting line): `pr()` is `Some((5, "https://x/pull/5"))` and `refusal()` is `["shipcraft refused: the lock is open", "detail line", "Why: b", "more why", "Next: c"]`.
3. `pending_log_facts`, the merge wait, in a case `merge_wait_holds_until_a_merge_refusal_or_end_line`. `W` = these lines, each with `\n`: `orq queue: starting /bin/orq run /p 901 --worktree --queue=/q.toml`, `orq: pr #80 https://x/pull/80 at S`, `orq: waiting for your merge of PR #80 (shipcraft merge 80, or the button on https://x/pull/80); orq never merges`, `orq: gh pr view failed: exit 1: check your internet connection; reading again in 30 s`.
   - On `W`: `merge_wait()` is true, `pr()` is `Some((80, "https://x/pull/80"))`, `refusal()` is `None`.
   - On `W` plus `orq: merged S\n`, and on `W` plus `orq queue: pid 13 ended with exit 0\n`: `merge_wait()` is false.
   - On `W` plus `orq: worktree /w kept for item/901-w\n`, `orq refused: PR #80 has a new head S while orq waited\n`, `Why: w\n`, `Next: n\n`: `merge_wait()` is false, and `refusal()` is those last three lines.
   - On `W` plus `orq queue: starting /bin/orq run /p 901 --worktree --queue=/q.toml\n` and `orq: red started: codex\n`: `merge_wait()` is false.

### The binary (`crates/orq-cli/tests/pending_evidence.rs`)

Fixtures: as in `crates/orq-cli/tests/pending.rs` (item 053's criteria list them), copied into this file: `Case` from `fixtures/run_support.rs` (`#[path = "fixtures/run_support.rs"] #[allow(dead_code)] mod support;`), `R`, `P1`, `P2`, `Q` = `R/queues/q.toml`, `F` = `R/queues/q.toml.orq`, `BINC`, `queue(…)`, `rows`, `start`, `end`, `wt(P, id)`, the `git` and `gh` shims, `pending(args)`, `ok`, `lines`, `block`, `json`, `q`, `RUN(P, id)` and `LAST(n)`, all as there. `S`, `T0` and `T1` as there. And:
- `item(P, id, extra)` writes `P/docs/items/item-<id>-w.md` as `# Item <id>: w\n\nLane: mechanical\n` followed by `extra`, and commits it (`git add --all`, `git commit -m item`). `DEC` = `"\nOpen decisions for Victor, raised in the PR:\n- (a) keep the first way.\n- (b) take the second way\n   - with a sub-point.\n\nBody.\n"`.
- `log(project, id, text)` writes `F/logs/<project>-<id>.log` (creating `F/logs`), then sets its modification time to `TL` = 2026-01-05T10:06:00Z with `File::set_modified`, unless a criterion says otherwise.
- `REF` = the three lines of `crates/orq-cli/tests/fixtures/refusal.txt` (`include_str!`, split at `\n`, its final newline removed).
- `LOG1` = these lines, each with `\n`: `orq queue: starting /bin/orq run <P1> 901 --worktree --queue=<Q>`, `orq: pr #7 https://github.com/o/r/pull/7 at S`, `orq refused: old`, `Why: old why`, `Next: old next`, `orq queue: pid 11 ended with exit 1`, `orq queue: starting /bin/orq run <P1> 901 --worktree --queue=<Q>`, `orq: red started: codex`, `orq: a progress line`, the three lines of `REF`, `orq queue: pid 12 ended with exit 1`.
- `LOG2(id)` = these lines, each with `\n`: `orq queue: starting /bin/orq run <P1> <id> --worktree --queue=<Q>`, `orq: pr #80 https://github.com/o/r/pull/80 at S`, `orq: waiting for your merge of PR #80 (shipcraft merge 80, or the button on https://github.com/o/r/pull/80); orq never merges`, `orq refused: gh pr view failed 5 times in a row while orq waited`, `Why: w`, `Next: n`, `orq queue: pid 13 ended with exit 1`.
- `WAIT(id)` = `LOG2(id)`'s first three lines, then `orq: gh pr view failed: exit 1: check your internet connection; reading again in 30 s`, each with `\n`.
- `hold(id)`: writes `F/items/p1-<id>.lock` (creating `F/items`) with `{"v":1,"pid":4242,"project":"p1","id":"<id>","areas":"*","since":"2026-12-06T14:03:07.120Z"}` and a newline, opens it read and write, and takes `File::try_lock`, as `status_held_locks.rs` 80-94 does. The lock is held while the returned `File` lives.
- `OK_PR` = `  next: the PR stage stopped; merge PR #80 yourself once its checks pass (shipcraft merge 80; orq never merges), then run the command, which sees the merge, ends the item and removes its worktree; run it before the merge and it waits for the merge again, starts a paid fix or review, or refuses again`. `OK_NO_PR` = `  next: the PR stage stopped and no queue log names its PR; merge the item's PR yourself once its checks pass (orq never merges), then run the command, which sees the merge, ends the item and removes its worktree; run it before the merge and it waits for the merge again, starts a paid fix or review, or refuses again`.

4. A refusal from the queue log, and its age, in a case `refusal_comes_from_the_last_run_of_a_log_not_older_than_the_last_row`. `item(P1, "901", "")`; `rows(P1, [start 901 red 1, end 901 red 1 refused])`; `log("p1", "901", LOG1)`; `queue([p1], ["p1 901"], [], [], [])`.
   - `ok`, and `lines` are exactly: `orq pending of <Q>`; `p1/901/refused/red-1: waits for a person: red ended refused`; `  next: read the evidence below; once the cause is fixed, run the command, which resumes the item or refuses again`; `RUN(P1, "901")`; `  refused: ` followed by each line of `REF`, three lines; `  item file: <P1>/docs/items/item-901-w.md`; `  journal: <P1>/.git/orq/journal.jsonl`; `  log: <F>/logs/p1-901.log`; `LAST(1)`. There is no `  pr: ` line: the PR line is in the earlier run only. In the JSON, `refusal` equals `REF` and `pr` is `null`.
   - Then the log's modification time is set to 2026-01-05T09:00:00Z (older than the end row): `lines` are the same without the three `  refused: ` lines, the `  log: ` line still there; in the JSON, `refusal` is `null` and `evidence.log` is `<F>/logs/p1-901.log`.
   - Then the age rule's boundary: `rows(P1, [start 901 red 1 at T0, end 901 red 1 refused at 2026-01-05T10:05:00.900Z])` and the log's modification time set to 2026-01-05T10:05:00.000Z (the same second, 900 ms before the row): the three `  refused: ` lines are back, and the JSON's `refusal` equals `REF`. A comparison in milliseconds, or with `>`, fails here.
   - Then the "no `last`" branch: `wt(P1, "903")` (no item file, no rows for 903, so `no_rows`), `log("p1", "903", LOG1)` with its modification time set to 2026-01-05T09:00:00Z, and `queue([p1], ["p1 901", "p1 903"], [], [], [])`: `block(lines, "p1/903/no_rows")` has the three `  refused: ` lines (the age rule is not applied when the item has no row), and the JSON entry with id `p1/903/no_rows` has `refusal` equal to `REF`.
5. Decisions only on waiting entries, in a case `open_decisions_show_only_on_an_entry_that_waits`. `item(P1, "901", DEC)`, `item(P1, "902", DEC)`; rows `start 901 red 1, end 901 red 1 refused`; Now `p1 901`, `p1 902` (902 is fresh). `ok`. The text has exactly one entry, `p1/901/refused/red-1`, whose block ends with `  decisions: (a), (b)` right before `LAST(1)`. Its JSON `decisions` is `[{"label":"a","text":"keep the first way."},{"label":"b","text":"take the second way\n   - with a sub-point."}]`.
6. The PR stage with and without a PR, in a case `pr_stage_names_the_pr_its_queue_log_names`. `item(P1, "901", "")`, `item(P1, "902", "")`; `wt(P1, "901")`, `wt(P1, "902")`; rows `start 901 red 1, end 901 red 1 ok, start 901 green 1, end 901 green 1 ok, start 902 fix 1, end 902 fix 1 ok`; `log("p1", "901", LOG2("901"))`; Now `p1 901`, Next `p1 902`. `ok`.
   - The block of `p1/901/ok_end/green-1` is exactly: `p1/901/ok_end/green-1: waits for a person: green ended ok`, `OK_PR`, `RUN(P1, "901")`, `  pr: #80 https://github.com/o/r/pull/80`, `  refused: orq refused: gh pr view failed 5 times in a row while orq waited`, `  refused: Why: w`, `  refused: Next: n`, `  branches: item/901-w`, `  item file: <P1>/docs/items/item-901-w.md`, `  journal: <P1>/.git/orq/journal.jsonl`, `  log: <F>/logs/p1-901.log`, `  worktree: <P1>.orq/item-901`.
   - The block of `p1/902/ok_end/fix-1` has `OK_NO_PR` as its second line and no `  pr: ` line.
   - In the JSON, entry 0's `pr` is `{"number":80,"url":"https://github.com/o/r/pull/80"}`, `list` `"now"`, `action` `"pr_stage"`; entry 1's `pr` is `null` and `list` `"next"`.
7. The live merge wait, in a case `live_merge_wait_is_listed_until_the_log_shows_the_merge`. `item(P1, "901", DEC)`; `wt(P1, "901")`; rows `start 901 green 1, end 901 green 1 ok`; `log("p1", "901", WAIT("901"))`; `queue([p1], ["p1 901"], [], [], [])`; `h = hold("901")`.
   - `ok`, and `lines` are exactly: `orq pending of <Q>`; `p1/901/merge_wait: running (pid 4242); orq run waits for your merge of PR #80`; `  next: merge PR #80 yourself once you checked it (shipcraft merge 80, or the button on its page; orq never merges); the orq run that waits sees the merge, ends the item and removes its worktree`; `  pr: #80 https://github.com/o/r/pull/80`; `  branches: item/901-w`; `  item file: <P1>/docs/items/item-901-w.md`; `  journal: <P1>/.git/orq/journal.jsonl`; `  log: <F>/logs/p1-901.log`; `  worktree: <P1>.orq/item-901`; `  decisions: (a), (b)`; `LAST(1)`. In the JSON, the entry has `"reason":"merge_wait"`, `"action":"merge"`, `"command":null`, `"phase":null`, `"attempt":null`, `"list":"now"`, `"refusal":null`, and two `decisions`.
   - Then `log("p1", "901", WAIT("901") + "orq: merged S\n")`, the lock still held: `lines` are exactly `orq pending of <Q>` and `LAST(0)`.
   - Then `log("p1", "901", WAIT("901"))` again and `h` dropped (the lock released): the text has exactly one entry, `p1/901/ok_end/green-1`, whose second line is `OK_PR` and which has the line `  pr: #80 https://github.com/o/r/pull/80`.
8. A merge wait needs a held lock and a fresh log, in a case `merge_wait_needs_the_lock_and_a_log_not_older_than_the_last_row`. As criterion 7's setup, with `item(P1, "901", "")`:
   - the log's modification time set to 2026-01-05T09:00:00Z, the lock held: `lines` are exactly `orq pending of <Q>` and `LAST(0)`;
   - `log("p1", "901", LOG2("901"))` (the wait ended with a refusal), the lock held: `lines` are exactly `orq pending of <Q>` and `LAST(0)`;
   - then the lock released, the same log: the text has exactly one entry, `p1/901/ok_end/green-1`, whose second line is `OK_PR` and which has the three `  refused: ` lines `orq refused: gh pr view failed 5 times in a row while orq waited`, `Why: w` and `Next: n`.
9. The JSON and its schema table, in a case `json_gains_pr_refusal_and_decisions_under_version_1`. `item(P1, "901", DEC)`, `item(P1, "902", "")`; `wt(P1, "902")`; rows `start 901 red 1, end 901 red 1 refused, start 902 red 1, end 902 red 1 ok, start 902 green 1, end 902 green 1 ok`; `log("p1", "901", LOG1)`, `log("p1", "902", LOG2("902"))`; `queue([p1], ["p1 901", "p1 902"], [], [], [])`. `v` = `json` of `pending <Q> --json` (`ok`). `check(v)` walks the document and asserts, for every object, that each key of its table row is present with its type (item 053's table, with this item's entry keys added and the rows `pr` and `decision`; a key not in the table is allowed), and records every object kind it visits. On `v` it has visited document, entry, command, pr, evidence and decision. Then `v["schema"] == "orq-pending"`, `v["version"] == 1`, `v["count"] == 2`; entry 0 has `"pr":null`, `refusal` equal to `REF` and two `decisions`; entry 1 has `pr.number` 80, `refusal` `["orq refused: gh pr view failed 5 times in a row while orq waited", "Why: w", "Next: n"]` and `"decisions":[]`.
10. Control characters, in a case `refusal_lines_drop_control_characters_only_in_the_text`. `item(P1, "901", "")`; rows `start 901 red 1, end 901 red 1 refused`; `log("p1", "901", …)` with one run whose lines are `orq queue: starting /bin/orq run <P1> 901 --worktree --queue=<Q>`, `orq refused: bad \u{1b}[31mred\u{1b}[0m`, `Why: w`, `Next: n`; Now `p1 901`. `ok`. The text's first `refused:` line is `  refused: orq refused: bad [31mred[0m`. In the JSON, `refusal[0]` is `orq refused: bad \u{1b}[31mred\u{1b}[0m`.
11. A FIFO is not opened (a control), in a case `fifo_log_is_never_opened`. `item(P1, "901", "")`; rows `start 901 red 1, end 901 red 1 refused`; `F/logs` created and `/usr/bin/mkfifo F/logs/p1-901.log` run by the test; Now `p1 901`. `pending <Q>` and `pending <Q> --json`, each started with `spawn` and polled with `try_wait` every 50 ms, each exit 0 within 10 s (the test kills a child still alive at 10 s and fails). The text has no `  log: ` and no `  refused: ` line; the JSON's `evidence.log` and `refusal` are `null`, read by index (`v["entries"][0]["refusal"].is_null()`, as `pending.rs` reads keys), so a missing key also reads as null and the control passes at the base.
12. The log is read from its end, in a case `log_is_read_from_its_end_under_the_limit`. `item(P1, "901", "")`; rows `start 901 red 1, end 901 red 1 refused`; Now `p1 901`; `log("p1", "901", T)` where `T` = `orq queue: starting /bin/orq run <P1> 901 --worktree --queue=<Q>\norq refused: early\nWhy: a\nNext: b\n` followed by 20,000 lines `orq: a filler line of the queue log\n` (720,000 bytes, more than `PENDING_LOG_TAIL_LIMIT` after the refusal). `ok`. The text has no `  refused: ` line and the JSON's `refusal` is `null`, while `evidence.log` is `<F>/logs/p1-901.log`. Then the same with 2,000 filler lines (72,000 bytes): the three `  refused: ` lines are `orq refused: early`, `Why: a` and `Next: b`.

Every binary run but criterion 11's is started with `output()`. No other criterion puts a FIFO or a device where `orq pending` or `orq status` reads, so no other run waits. Every log's modification time is set by the test, so no case depends on the clock.

### Locked case changed in place

13. `crates/orq-cli/tests/pending.rs`'s `pr_stage_in_now_and_next_explains_merge_then_rerun` keeps its name and its setup (no log, so no PR). Its constant `OK_END` (line 20) becomes `OK_NO_PR`'s text: `  next: the PR stage stopped and no queue log names its PR; merge the item's PR yourself once its checks pass (orq never merges), then run the command, which sees the merge, ends the item and removes its worktree; run it before the merge and it waits for the merge again, starts a paid fix or review, or refuses again`. Its asserts at lines 516 to 528 stay as they are. It fails at the base after the edit (fact 8). No other line of the file changes.

### Docs (no test; the orchestrating session checks them)

14. On the PR's head: `grep -c '(items 053 and 066)' docs/specs/spec-04-cli.md` prints 1; `grep -c 'Item 066:' docs/specs/spec-05-queue-and-limits.md` prints 1; `grep -c '053c' docs/roadmap.md` prints 0. A missing docs line is added on main after the merge as a docs-only commit, and the PR notes it.

### Locked cases the change could affect

One changes in place (criterion 13). None else is expected to fail (facts 8 and 9):
- `pending.rs`'s other twelve cases: their logs hold no PR and no refusal, their item files no open decision, and the schema case allows the new keys;
- `status_held_locks.rs`'s `pending_lists_unnamed_project_holding_a_lock`: a project entry, with no log;
- `status_merged.rs`: merged items leave `orq pending` as today; its `ok_end` entry is read by id only;
- `closed_streams.rs`: `pending.rs` keeps no print macro, and the exit codes do not change;
- `argv_utf8.rs`: the arguments do not change;
- `pending_parts.rs`: `pending_shell_quote` and `PendingCommand` do not change;
- `item_card.rs`, `item_areas.rs` and `item_shipped_fix.rs`: they load this file, whose `Area:` is valid, whose card is complete, and which has no `Fixes release:` line;
- `orq-arch`'s blueprint case: no crate and no dependency is added.

Which case covers which rule's boundary (red.md's "two cases per rule"):
- decisions: 1 (the section, labels, continuations, the ends), 5 (only waiting entries), 7 (the merge wait shows them);
- the last run, the PR and the refusal: 2 (an earlier run's PR and refusal, an incomplete last refusal after a complete one, a bad PR line, three lines that look like refusals, `\r\n`), 4 (the age rule both ways, its same-second boundary, and no row), 6 and 9 (with and without a PR), 10 (control characters), 12 (the tail limit);
- the merge wait: 3 (what ends it), 7 (listed, then merged, then released), 8 (an older log, a wait that ended with a refusal);
- regular files only: 11 (a control).

## Expected size

12 new test cases (criteria 1 to 12) and 1 locked case changed in place (criterion 13): 13 count toward the caps of 24 and 40. Only criterion 7 may split, into two cases (Process), so at most 13 new cases, 14 with the changed one. Eleven of the 12 new cases fail at the base; criterion 11 is a control.

Product lines (non-test code), predicted:
- `crates/orq-core/src/pending.rs`, about 270: the constants and the three port methods, 15; `PendingDecision` and `pending_open_decisions`, 50; `PendingLogFacts` and `pending_log_facts` (the last run, the PR, the refusal, the merge wait), 95; the entry's three fields and getters, 15; `pending_view`'s log facts with the age rule, the decisions, the two `ok_end` texts and the `merge_wait` entry, 75; the text's three kinds of lines, 20;
- `crates/orq-cli/src/pending.rs`, about 65: `modified`, `head_text` and `tail_text`, 50; the JSON's `pr`, `refusal` and `decisions`, 15;
- docs: 3 lines (spec-04, spec-05, the roadmap).

About 335 product lines, about 480 at 1.44x (item 049a's measured overrun in `orq-core`), under the 1,000-line split rule. Tests: about 500 lines, for information only. If the RED cannot cover a criterion within these cases, it stops before `shipcraft red` and reports.
