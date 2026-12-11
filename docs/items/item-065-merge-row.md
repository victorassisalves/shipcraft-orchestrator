# Item 065: orq journals the merge, so status says done without the branch (0.2 Flow)

Area: journal, run, resume, status, queue

A new behavior, not a fix of shipped behavior. When `orq run` sees an item's PR merged, it prints `orq: merged <sha>` and `orq: done: item <id>`, then writes nothing. `orq status`, `orq pending` and `orq queue` call an item done only while its branch still exists (item 022 choice 15). So once a person deletes a merged item's branch, the item reads `waits for a person: green ended ok` again, and `orq pending` tells the person to rerun it. This item makes `orq run` write one `merged` row to the attempt journal, and makes the three readers call an item done from that row, branch or not.

Status: draft by Claude for the RED. Victor chose on 2026-12-10 to open this item ("orq journals the merge, so status says done without the branch") and delegated the delivery of the 0.2 items autonomously (item 049's Status). So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: a new journal row kind `merged`, under `v: 1`, at most one per item. Its keys are exactly `v`, `kind`, `item`, `at`, `pr` (a number), `head`, `merge_commit`, `branch` and `lock` (a path or null). It has no `phase` and no `attempt`, because an item can merge with no attempt row (fact 6). Its identity is the item: a second write for the same item writes nothing, and on read the first one wins. A malformed `merged` line is skipped like any malformed line.
- choice 2: in the core, the merge stays out of `JournalRow`. `JournalRow::key()`, every exhaustive match on `JournalRow`, `last_row` and `orq report`'s numbers do not change. The read side gives the merge rows with their position among the read rows (`JournalRead::merges`). The write side gets one new port method, `Journal::append_merge`. The exact names are under Frozen interface.
- choice 3: the row is written once, in `resumable()`, right after it gets an `Ok(ItemRun)` and before the run lock is released. That covers the three merge paths: the merge wait, `PrStage::resume`, and item 034's (d2) `Decision::Merged`. It comes after today's `orq: merged` and `orq: done` lines, so stdout up to them does not change. When the append fails, orq prints one notice line (frozen under Frozen interface), and the run stays `Ok` with exit 0. `run_journaled` (`journaled()`, which the CLI does not call) does not change.
- choice 4: `orq status`, `orq pending` and `orq queue`'s planner call an item `Done` when its merge row comes after every other non-draft row of that item, it has no worktree, and it is not the old layout. This rule comes after the Running step (rule 2) and the no-facts step (rule 3), right before the `ended_reason` step (rule 4): the merge is the truth. Rule 5 (a kept branch) does not change. A merged item that keeps its worktree follows today's rules. A non-draft row after the merge row cancels it. No new JSON key, and the status text stays `done`.
- choice 5: out of scope, in Limits:
  - `orq report` and `NOT_MEASURED`, whose text does not change (the report does not read the row yet);
  - a refusal for a fresh `orq run` of a merged item;
  - a merge orq never saw;
  - the nine queue entries merged before this item;
  - an orq before this item, which reads a `merged` line as a line it cannot read and fails the project closed.
- choice 6: not a fix of shipped behavior, so there is no `Fixes release:` line. The area is `journal, run, resume, status, queue` (Choices 7).
- choice 7: eleven locked cases change in place, under their own names. They are the binary cases that read `journal.jsonl` after a merge (fact 4). This is the declared behavior change. Items 032 (choice 9), 036 (choice 8) and 038 (choice 8) are the precedents.
- choice 8: 12 new cases and 11 cases changed in place, 23 in all, under item caps of 24 and 40. About 250 product lines, about 360 at 1.44x, so no split (Expected size).
- a consequence of choice 4's order, stated here so the PR lists it: a merge row that follows a `refused`, `failed` or `wrong_test` end of the item makes it `done` (no worktree, not the old layout), because the merge step comes before rule 4. A person merged it by hand and orq saw the merge on a rerun (fact 11), so the merge is the truth (Choices 5, Outcomes, criterion 4's 906 and 907).

The file is `docs/items/item-065-merge-row.md`, so the branch is `item/065-merge-row`. Run it with plain `orq run` or a queue entry without `--draft`.

Sources:
- AGENTS.md (format and lint; locked tests);
- `.shipcraft/briefs/red.md` (two cases per rule; controls are fine) and `green.md`;
- spec-02 (the journal), spec-04 (`orq status` text and JSON; `orq pending`), spec-05 ("In progress, done, and waiting for a person");
- item 012 (the journal: choices 2, 6, 7, 8, 12 and 16), item 013 (resume), item 019 (`JournalReader`), item 022 (choice 15: done needs the branch), item 028 (the status JSON table: `last_row`), item 034 (rule (d2) and `Decision::Merged`), item 050 (a row kind older readers cannot read, under `v: 1`), item 053 (`orq pending`), and items 038 and 064 (structure).

Code read at 73db7fa (main):
- `crates/orq-core/src/journal.rs`: `WallClock` 131, `JournalRow` 399-412, `JournalRead` 414, `Journal` 478-481;
- `crates/orq-adapter-journal/src/lib.rs`: `VERSION` 21, `Identity` 27-35, `end_open_attempt` 95-114, `write_row` 140-190, `parse_row` 310-423, `parse_bytes` 450-485, `Journal for JournalFiles` 487-522, `JournalReader for JournalFiles` 700-714;
- `crates/orq-core/src/pr/journaled.rs`: `locked` 61-96, `journaled` 122-139, `open_journal` 144-170, `JournalRows::new` 212-232;
- `crates/orq-core/src/pr/journaled/resumable.rs`: `resumable` 50-124, `Decision::Merged` 297-308;
- `crates/orq-core/src/pr/journaled/resumable/fixes.rs`: `run_with_fixes` 9-27;
- `crates/orq-core/src/pr.rs`: `merged_at` and `PrDone::announce` 184-200, `PrStage::resume` 773-775, `PrStage::wait` 1015-1017, `Wait::wait` 1096-1098;
- `crates/orq-core/src/pr/item.rs`: `ItemRun` 58-112;
- `crates/orq-core/src/queue.rs`: `ItemFacts` 155-225, `merge_item` 385-406, `is_ok_end_after_red` 442, `ended_reason` 459, the held loop 545-552, `decide` 653-690;
- `crates/orq-core/src/status.rs`: `ItemStatus` 170-186 and `facts` 251-279, the journal read 450-468, the item's rows 573-578, the texts 1148 and 1185;
- `crates/orq-core/src/numbers.rs`: `JournalReader` 7-12, `NOT_MEASURED` 15-24;
- `crates/orq-core/src/pending.rs` 264;
- `crates/orq-core/src/worktree.rs`: `after_merge` 474-496;
- `crates/orq-cli/src/main.rs`: `SystemClock` 65-80, the core call 566, `row_json` 1671, `last_row` 1725;
- `crates/orq-adapter-item-files/src/lib.rs`: `valid_area` 410-417;
- the locked tests named under "Locked cases the change could affect".

## Discovery card

- Problem:
  - Every merge that `orq run` sees leaves only stdout lines. In the owner's queue, ten items reached `orq: merged` and `orq: done`, each in its log. Only the one whose branch was kept (061) reads `done`. The other nine read `waits for a person: green ended ok` (058: `fix ended ok`). `orq pending` lists them under `pr_stage` with a rerun command.
  - The planner cannot tell a merged item whose branch was deleted from an item whose PR stage stopped before the merge. Both have an `ok` green or fix end as their last row and no branch (`queue.rs` 667-681).
  - Following the pending advice for such an item may start a fresh run of an already merged item. Neither path reads the journal before it creates the branch: not the plain path (fact 8), and not the `--worktree` path that the pending command uses (fact 8b).
- Success signal, in tests with the adapter's real files and the real binary:
  - a run that merges writes exactly one `merged` line after its attempt rows. Its stdout is byte for byte today's, and its run lock is empty afterwards;
  - with that line last for the item, no branch and no worktree, `orq status` prints `now p1 901: done; areas a901; last green 1 ok`, and `orq pending` does not list the item;
  - a non-draft row after the merge row, or a kept worktree, gives today's state;
  - a journal with no `merged` line reads exactly as today.
- Out of this item: the items in choice 5; a backfill of the nine items (Limits).
- Process:
  - The RED writes four new test files, adds the stubs under Frozen interface, changes the eleven locked cases in place (criterion 13), runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`, then runs `shipcraft red`. It commits the tests, the stubs and the lock in one commit, `test: RED for item 065`. It uses exactly the file and function names under Acceptance criteria. If it cannot, it stops and reports.
  - The stubs compile and do nothing:
    - `MergeRow` as frozen (a plain data type);
    - `JournalRead::with_merges` keeps nothing, and `merges` returns `&[]`;
    - `Journal::append_merge` is the default `Ok(())`, and `JournalFiles` does not override it yet;
    - `ItemFacts::with_merged` returns `self` unchanged.
  - The GREEN fills them in as Behavior says, writes the two spec sentences under Docs, runs `cargo fmt` and clippy, and makes one commit. The orchestrating session names `docs/specs/spec-02-journal-resume.md` and `docs/specs/spec-05-queue-and-limits.md` in the GREEN's prompt.

## Measured for this item

Checked on 2026-12-11 on macOS (Darwin 27.2.0) with the pinned toolchain 1.99.1. All of it ran in throwaway folders under the session's scratch folder, each with its own `CARGO_TARGET_DIR`, deleted afterwards. orq was built from a `git archive` copy of 73db7fa (the base build). The prototype was a second copy with a first version of the change under Behavior. Nothing ran in the real checkout, and no real agent, `shipcraft` or `gh` ran.

1. The base build on a journal with `merged` lines, written by hand at items 901 to 908 (the same file as fact 3):
   - `orq status` prints `project p1 <tmp>/p1: cannot be read: the attempt journal <tmp>/p1/.git/orq/journal.jsonl has lines orq cannot read: 3, 6, 11, 14, 19, 22, 23; …`, and every entry `waits: project p1 cannot be read`;
   - `orq pending` lists `p1/project_unread`;
   - `orq queue --once` prints its `cannot be read` line and starts nothing.

   So an orq before this item fails the project closed on the first `merged` line (Limits). This follows from `parse_row` (it needs `phase` and `attempt` before `kind`, lib.rs 315-324) and from `status.rs` 450-460.
2. The prototype wrote the row in `resumable()` with `Journal::append_merge(&ItemRun)`: a default no-op in the core, and the adapter stamping `at` from the system clock. This was before the reader change. `cargo test --locked --no-fail-fast -p orq-core -p orq-cli -p orq-adapter-journal` then gave:
   - 153 test targets passed, with 752 tests;
   - 6 targets failed, with exactly 11 failing tests, all binary tests that read `journal.jsonl` after a merge (fact 4);
   - every `orq-core` test passed, `run_journaled.rs` included.

   With the reader change added, these targets were run again and all passed:
   - `orq-core`: `queue_plan`, `queue_loop`, `status_view`, `status_base`, `status_card`, `draft_rows_readers`;
   - `orq-cli`: `status`, `status_held_locks`, `status_card`, `pending`, `queue`.

   That first prototype's reader change included the adapter's parse of `merged` lines (fact 3 reads them).

   A second, separate prototype, built while this doc was reviewed (the default no-op `append_merge`, the write in `resumable()` with the notice, the adapter's write and first-wins parse with malformed lines skipped, `with_merges`/`merges`, `with_merged`, the `merge_item` change and the `decide` step, placed then after rule 4; no locked case builds merged facts, so the step's place does not change this result), ran `cargo test --locked --workspace --no-fail-fast`. Exactly the eleven tests of fact 4 failed, at the same lines; every other test of the workspace passed, `orq-arch` and the item-files tests (with this doc copied in) included. No test under `*/tests` is behind `#[ignore]` or a cfg. A grep agrees: no other test writes a `merged` line, or reads `orq status`, `orq pending` or `orq queue` after a merge.
3. The same prototype plus the reader change (Behavior) on the hand-written journal. `orq status` printed:
   - `now p1 901: done; areas a901; last green 1 ok` (merge last, no branch);
   - `now p1 902: waits for a person: green ended ok; areas a902; last green 2 ok` (green attempt 2 after the merge);
   - `now p1 903: waits for a person: green ended ok; areas a903; last green 1 ok` (no merge row, like the nine old items);
   - `now p1 904: done; areas a904` (a merge row and no attempt row);
   - `now p1 905: done; areas a905; last green 1 ok` (a draft start and end after the merge);
   - `now p1 906: done; areas a906; last green 1 ok` (merge, branch kept);
   - `now p1 907: waits for a person: green ended ok; areas a907; last green 1 ok` (merge, worktree kept: counted in work in progress, `907 (*)`);
   - `now p1 908: waits for a person: its worktree has no journal row; areas a908` (a merge row only, worktree kept: today's `NoRows`).

   `orq status --json` gave state `done` for 901, 904, 905 and 906, with the same entry keys as today. The prototype then placed the step after rule 4. No item here has a refused, failed or wrong-test end, so these results do not depend on the step's place. `orq pending` listed only 902 and 903, as `ok_end/green-<n>`. `orq queue --once` printed only its done line. Every command exited 0, and no fake ran.
4. The eleven cases of fact 2, by file and line of the failing assertion (each passes at the base):
   - `crates/orq-cli/tests/run_journal.rs` 746 and 767;
   - `run_fix.rs` 1021;
   - `run_pack.rs` 519 (the helper `packed_rows`, used by two cases);
   - `run_resume.rs` 895, 948, 1017 and 1081;
   - `run_resume_merged.rs` 281;
   - `run_worktree.rs` 527.

   Each one counts or compares the rows of `journal.jsonl`, or asserts it is empty, after `orq: done`. The run stopped each case at its first failing assertion, so criterion 13 also lists the later comparisons, read from the code. `run_caps.rs` and `run_merge_wait_worktree.rs` have their own `read_rows` and did not fail: either their runs do not merge, or they do not read the journal after a merge.
5. A first prototype took `at` from the core's `WallClock` (`journal.wall.now()` in `resumable()`). Seven more locked core cases then failed, because their fakes log `journal:now` or count clock reads:
   - `resume_merged.rs` (2, line 1203);
   - `run_resumable.rs` (1, line 821);
   - `run_with_fixes.rs` (2, line 1162);
   - `run_with_limits.rs` (2, lines 1639 and 1670).

   With the adapter stamping the time, all seven pass (Choices 2).
6. An item can be done with no attempt row. In `run_resume_merged.rs` 246-284 and `resume_merged.rs` 747-762 (`no_phase`), the (d2) path returns `Ok(ItemRun)` and writes no attempt row. So a merge row cannot borrow an attempt's key.
7. Every core `Journal` fake (12 files under `crates/orq-core/tests`, plus `fixtures/repair_gaps_support.rs`) implements only `open` and `append`. So a defaulted `append_merge` reaches none of them.
8. A fresh `orq run` without `--worktree` reads no earlier row before it makes the branch. `checkout_in` runs before any row is read for that decision (`resumable.rs` 73); `open_journal` (step 4) only prints skipped-line notices. So a refusal for a merged item needs its own rule (Limits).
8b. The `--worktree` path, which `orq pending`'s rerun command uses (`pending.rs` 302: `orq run <p> <id> --worktree --queue=<Q>`), reads no row either. `run_in_worktree` (`worktree.rs` 150-230) loads the item, lists the worktrees and, when the branch is gone, adds the worktree with a new branch from the base (step 5, `Row::Add`; `add` takes `from` = the base when the branch does not exist). Then `ports.checkout.run` runs `resumable()` in it on a fresh checkout.
9. The prototype's product change was 211 added and 11 removed lines after `cargo fmt`, without doc comments, in five files.
10. `valid_area` accepts any 1-to-40 character name in lowercase letters, digits, `-` and `_`, starting with a letter or a digit (`lib.rs` 410-417). No item is in flight: the only local `item/*` branch is 061's, merged and kept, and there is no other worktree. Item 064 is the newest item file, and every item in the owner's queue file's Now list has merged.
11. `resume_at` and `after_close_lock` (`resume.rs`) read no journal row: rule (d2) is decided from branch facts. So the (d2) `Decision::Merged` path, and `PrStage::resume`, can return `Ok(ItemRun)` when the item's last end is `refused`, `failed` or `wrong_test` (a person finished the fix by hand and merged it, as `fix_next` and the CI cap's Next tell them to). The merge row then follows that end. Traced in the code, not run.

## Choices

1. One write point, after the item is done. `resumable()` is where every `Ok(ItemRun)` of `run_with_fixes` passes (`fixes.rs` 9-27, the CLI's only run call, `main.rs` 566), with the run lock still held (`journaled.rs` 93-95).
   - Writing at the three announce sites would need a new `Rows` method and a `&mut` on `PrStage::wait`, and still leave the (d2) path outside `PrStage`.
   - An `ItemRun` is only ever a merge (`item.rs` 58-68), so `Ok` is the merge.
2. The adapter stamps `at`, and the core's port method takes the `ItemRun`.
   - The core's `WallClock` would add a `journal:now` port call to every merging run, and seven locked core cases pin those calls (fact 5).
   - The adapter reads the system clock the way the CLI's `SystemClock` does (`main.rs` 71-80): Unix milliseconds, 0 before 1970. Tests can then pin `at` only as a valid time between two reads of the clock, not as a value.
   - Rejected: a `with_wall` on `JournalFiles`. It is a second clock port for one key.
3. A default no-op `append_merge`. The core's fakes stay as they are (fact 7), the core's run lane needs no new port, and the CLI's `JournalFiles` overrides the method. A port that silently drops a row is the cost. The CLI wires `JournalFiles` directly (`main.rs` 550). Today `JournalFiles` is the only `Journal` implementation outside tests (grep); nothing enforces it.
4. The merge's position, not a flag.
   - `merges()` gives each merge row with the number of `rows()` read before it.
   - Status decides "after every other non-draft row of the item" from that number. A rerun's start or end after the merge then cancels it, and a draft row does not (item 050's rule).
   - The rows themselves, `last_row` and the `; last …` text do not change, because the merge is not a row of `rows()`.
5. The planner step comes after rule 2 (running) and rule 3 (no facts), right before rule 4 (owner's choice 4). Rule 3 is not affected: an entry of a project with no facts has no merge.
   - A refused, failed or wrong-test end after a merge: that end is a row after the merge, so the merge no longer counts, and rule 4 reads that end as today.
   - The reverse order is why the step comes before rule 4: a merge row right after a refused, failed or wrong-test end. The (d2) path and `PrStage::resume` write no attempt row and read none (fact 11), so a person who finishes such an item by hand and reruns it gets a merge row after that end. The merge is the truth: the item reads `done`, not `waits for a person: <phase> ended refused` (or `failed`, `wrong test`). Criterion 4's items 906 (a refused green end) and 907 (a wrong-test fix end, branch kept) pin it.
   - Running still wins (rule 2 first), and a kept worktree or the old layout skips the step, so rule 4 and the later rules read those items as today.
   - A kept worktree falls through to today's rules (fact 3: 907, 908). The held loop (`queue.rs` 545-552) still counts that worktree, so the item never reads `done` while it holds work in progress.
6. `merge_item` takes `merged` together with the rows. Two views of one item (an unlisted project and a listed one, item 064) give the item one rows-and-merge pair, never the rows of one and the merge of the other.
7. The area. The change touches `orq-adapter-journal` and `journal.rs` (`journal`), `resumable.rs` (`run`, and `resume` by this repository's convention: item 034, which added `Decision::Merged` there, declared `queue, resume`, as did items 037, 038, 039, 048 and 050), `status.rs` (`status`) and `queue.rs` (`queue`). No `crates/orq-cli/src` change (criterion 14), so no `cli`: the six orq-cli test files changed in place and `status_merged.rs` are tests only, as item 034's `run_resume_merged.rs` was under `queue, resume`.

## Behavior

### The journal adapter (`crates/orq-adapter-journal/src/lib.rs`)

- `append_merge(run)` on `JournalFiles`:
  - With nothing opened: `Err` with what `journal append` and detail `the journal is not open`.
  - After `end_open_attempt` (`closed`): writes nothing and returns `Ok(())`, as `append` does (item 012 choice 12).
  - When the item already has a merge row, read at `open` or written by this instance: writes nothing and returns `Ok(())`.
  - Otherwise it appends one line as `write_row` does (item 012 choice 6): a `\n` first when the file ends in a torn line, then the object and `\n` in one write, then `sync_data`. Write errors read `cannot write <path>: …` and sync errors `cannot sync <path>: …`, both under what `journal append`. A whole write counts the item as merged even when the sync fails.
- The object, `serde_json` with its keys in their usual sorted order. Exactly these nine keys:
  - `"v": 1`, `"kind": "merged"`;
  - `"item"`: the run's item id;
  - `"at"`: the system clock at the write, `YYYY-MM-DDTHH:MM:SS.mmmZ`;
  - `"pr"`: `run.number()`, a number;
  - `"head"` and `"merge_commit"`: the 40-hex shas;
  - `"branch"`: `run.branch()`;
  - `"lock"`: `run.lock()` or `null`.
- Reading (`parse_bytes`, used by `open` and by `JournalReader::read`): a line whose object has `"kind": "merged"` is a merge line.
  - It is read when `v` is 1, `item` and `branch` are strings, `at` parses as a `Timestamp`, `pr` is an unsigned integer, `head` and `merge_commit` are 40-hex shas, and `lock` is a string or null. Other keys are ignored.
  - A merge line that fails any of these is a skipped line, by its number, as today. A `v` above 1 still fails the whole read (`newer orq`).
  - The first merge line of each item is kept, with the number of attempt rows kept before it. Later merge lines of that item are ignored without being skipped.
  - `JournalRead::merges()` gives the kept merges in file order.
  - Start and end lines read exactly as today. `rows()` holds no merge.
- `open` also records each item with a kept merge, so a later `append_merge` of that item writes nothing.

### The core (`crates/orq-core/src/journal.rs`, `pr/journaled/resumable.rs`)

- `MergeRow`, `JournalRead::with_merges`, `JournalRead::merges` and `Journal::append_merge` are as under Frozen interface. `JournalRead::new` keeps no merges.
- `resumable()`, after its `match checked` and its `if result.is_err() { rows.close(progress) }`, when `result` is `Ok(run)`: `journal.journal.append_merge(&run)`.
  - On `Err(e)`, progress gets one line, `orq: journal: the merge of item <id> is not recorded: <safe(&tool(&e))>`, where `tool` is `crate::status::tool` (`<what> failed: <detail>` for a `Failed`) and `safe` is `pr.rs`'s control-character filter, as `open_journal`'s notices use it for the journal path. The result stays `Ok(run)`.
  - No other port is called there, `WallClock` included. So the port calls end `…, journal:append_merge, journal:release`, and stdout ends `orq: merged <m>`, `orq: done: item <id>`, then the notice only on a failure.
  - Under `orq run --worktree`, the worktree's `orq: worktree … removed …` line still comes after (`worktree.rs` 474-496), because the run lock is released before it.
- `journaled()` and `run_journaled` do not change.

### The readers (`crates/orq-core/src/status.rs`, `queue.rs`)

- `read_project` keeps the read's `merges()` next to its `rows`, under the same rule: the journal is read only when nothing was skipped (status.rs 450-468, unchanged).
- For each item, a private `merged: bool` on `ItemStatus` is true when the journal has a merge of that id at position `p`, and no row of `rows()` at index `p` or later is a non-draft row of that id. `ItemStatus::facts()` then adds `.with_merged()`.
- `ItemFacts` gets a private `merged: bool` (false in `new`) and `with_merged()`.
- `merge_item`: `if into.rows.is_empty() && !into.merged { into.rows = other.rows.clone(); into.merged = other.merged; }`. That replaces today's `if into.rows.is_empty()`, and the other fields are merged as today.
- `decide`, after rule 3 (no facts) and right before rule 4 (`ended_reason`): `if item.merged && !item.worktree && !item.old_layout { return EntryState::Done; }`. Rules 2 (running) and 3 (no facts) still come first; rule 4 and the later rules are unchanged and come after it.
- No text, JSON key or `orq pending` code changes. A `Done` entry prints `done` (status.rs 1185), and `orq pending` lists only `waits_for_person` entries (`pending.rs` 264).

### Outcomes (the contract)

| The item's facts | Today | After |
|---|---|---|
| merge row after an `ok` green or fix end, no branch, no worktree | waits for a person: `<phase>` ended ok | done |
| merge row only (no attempt row), no branch, no worktree | can start (fresh) | done |
| merge row after an `ok` green or fix end, branch kept, no worktree | done (rule 5) | done |
| merge row only, or after rows whose last is not an end that needs a person nor an `ok` green or fix end (red `ok`), branch kept, no worktree | waits for a person: branch exists | done |
| merge row after a `refused`, `failed` or `wrong_test` end, branch or not, no worktree | waits for a person: `<phase>` ended … (rule 4) | done: the merge step comes before rule 4 (owner's choice 4; criterion 4's 906 and 907) |
| merge row, then a non-draft row of the item | (no row today) | today's rule for the last row |
| merge row, then a draft row | (no row today) | done |
| merge row, worktree kept | (no row today) | today's rule (`ok_end`, `no_rows`, …) |
| merge row, item or run lock held | running | running |
| merge row, old layout | waits for a person: old layout | unchanged |
| no merge row | today's rules | unchanged |

### Docs

The GREEN adds two sentences, each ending `(item 065)`:
- `docs/specs/spec-02-journal-resume.md`, after the "Item 050" bullet under Behavior: when `orq run` sees the item's PR merged, it appends one `merged` row per item (item, time, PR number, head, merge commit, branch, lock) after its other rows.
- `docs/specs/spec-05-queue-and-limits.md`, after the bullet that starts "The queue never starts an item whose branch exists": an item whose `merged` row comes after every other non-draft row of it, and which has no worktree and is not in the old layout, is done whether or not its branch exists and whatever its last attempt row's result.

Item docs are not edited. What this item supersedes is listed under Limits.

## Limits and open points for later items (not tested here)

- An orq before this item reads a `merged` line as a line it cannot read (fact 1). Its `orq status`, `orq pending` and `orq queue` then refuse the whole project, and its `orq run` prints one skipped-line notice per merged line. This is item 050's cost again (item-050 Limits).
  - The fix is an orq at this item's release or later, on every machine and in every PATH that runs `orq status`, `orq pending` or `orq queue` on a project that ran this one.
  - A long-running `orq queue` started before the upgrade keeps the old binary. Stop it once no child runs and start it again after the upgrade. The PR notes say this too.
- The nine queue entries merged before this item (054, 055, 057, 058, 059, 060, 062, 063 and 064) have no merge row and no branch. They stay `waits for a person: green ended ok` (058: `fix ended ok`).
  - This item recommends that the person removes them from the queue file by hand, as its header says to move entries. It does not backfill them: a command that writes rows orq did not see would weaken "rows are what orq saw".
  - Their pending rerun command must not be followed (next bullet).
- A fresh `orq run` of a merged item whose branch is gone still starts from the base, with or without `--worktree` (facts 8 and 8b). No refusal reads the merge row yet. A later item (area `run`) may refuse it, for example "item `<id>` is done (merged `<sha>`)".
- First row wins. After a merge row, any later non-draft row of the item cancels it. A second `Ok(ItemRun)` for that item then writes nothing (owner's choice 1), so such an item never reads `done` from the journal again. Its kept branch can still make it `done` (rule 5). This is reached only by rerunning a merged item, which the previous bullet leaves out.
- A merge orq never saw writes no row: for example, the person merges, deletes the branch and never reruns. Such an item reads as today.
- After a signal sets `closed` (item 012 choice 12), `append_merge` writes nothing and returns `Ok`, so a merge seen in that window is not recorded and prints no notice.
- `orq report` reads the merge lines without a skipped-line notice and does not use them. `NOT_MEASURED` (numbers.rs 15-24) still says the journal has no row for the merge, which is now only partly true. A later item (area `report`) may read the row for lead time and update those two texts, which locked report tests pin.
- `at` is the adapter's system clock, not the core's `WallClock` (Choices 2). A test can bound it but not pin it.
- Item docs this item supersedes, by reference (not edited):
  - item 012 choice 8 and its Limits line 140 ("No row for … the merge"): orq now writes one row for the merge;
  - item 034 line 159 ("the journal still has no row that says done"): it now has one;
  - item 022 choice 15 ("`Done` only when its last row is an `ok` end"): a merge row is a second way to `Done`.
- Live check: none needed. Every path is covered by the adapter's real files and the real binary with fakes. No outside system is involved.

## Frozen interface

Added to `orq-core`, exported as today (`pub use` of each module):

```rust
// crates/orq-core/src/journal.rs
/// Item 065: orq run's record of an item's merged PR, one per item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeRow { /* private fields */ }
impl MergeRow {
    pub fn new(
        item: &str,
        at: Timestamp,
        pr: u64,
        head: Sha,
        merge_commit: Sha,
        branch: &str,
        lock: Option<&str>,
    ) -> MergeRow;
    pub fn item(&self) -> &str;
    pub fn at(&self) -> Timestamp;
    pub fn pr(&self) -> u64;
    pub fn head(&self) -> Sha;
    pub fn merge_commit(&self) -> Sha;
    pub fn branch(&self) -> &str;
    pub fn lock(&self) -> Option<&str>;
}
impl JournalRead {
    /// Item 065: each item's first merge, in file order, with the number of `rows()` read
    /// before it.
    pub fn with_merges(self, merges: Vec<(usize, MergeRow)>) -> JournalRead;
    pub fn merges(&self) -> &[(usize, MergeRow)];
}
pub trait Journal {
    fn open(&self, common_dir: &Path) -> Result<JournalRead, ToolError>; // unchanged
    fn append(&self, row: &JournalRow) -> Result<(), ToolError>; // unchanged
    /// Item 065: one `merged` row for `run`'s item, stamped by the journal; a second one
    /// for the same item writes nothing.
    fn append_merge(&self, _run: &ItemRun) -> Result<(), ToolError> {
        Ok(())
    }
}

// crates/orq-core/src/queue.rs
impl ItemFacts {
    /// Item 065: the journal's merge row comes after every other non-draft row of the item.
    pub fn with_merged(self) -> Self;
}
```

`JournalFiles` (`orq-adapter-journal`) overrides `append_merge`. Its `open` and its `JournalReader::read` give the merges. Its public API gains nothing else.

Unchanged, exactly as on main: `JournalRow` and `key()`, `JournalRead::new`, `rows()` and `skipped()`, `JournalReader`, `WallClock`, `ItemRun`, `run_journaled`, `run_resumable`, `run_with_fixes`, `plan_queue`, `status_view`, `gather_project`, `ItemStatus`'s public methods, `PersonReason`, `EntryState`, and the status and pending JSON.

The binary's commands, flags, usage lines and exit codes do not change. The new texts, exactly:
- the journal line: an object with the nine keys of Behavior, `"kind":"merged"`, followed by `\n`;
- the notice, on a failed append only: `orq: journal: the merge of item <id> is not recorded: <what> failed: <detail>` (control characters but tab dropped, as `safe` does), for example `orq: journal: the merge of item 901 is not recorded: journal append failed: cannot write <path>: No space left on device (os error 28)`.

## Acceptance criteria (countable)

Criteria 1 to 12 are each one `#[test]` function, in the file and with the name given. Criterion 13 is eleven locked functions changed in place. Criterion 14 has no test: the orchestrating session runs it. "Fails at the base" marks a case that must fail before the GREEN (with the stubs); "control" marks a case that passes before and after. `H` and `M` are two 40-hex shas, `L` is `.shipcraft/locks/66a3beb6a1da.json`.

### The adapter (`crates/orq-adapter-journal/tests/journal_merge.rs`)

The helpers make a temporary common dir, as `journal_files.rs` does. `run(id, lock)` is `ItemRun::new(ItemSpec::new(id, "w", Lane::Mechanical, None), "item/<id>-w", lock, 7, "https://example.invalid/pull/7", H, M)`.

1. `merge_row_is_one_line_with_nine_keys`. Open, append a green start and an `ok` end of 901, then read the system clock as `t0`, call `append_merge(&run("901", Some(L)))`, and read the clock as `t1`. The file has 3 lines. Line 3 parses as an object whose keys are exactly the nine of Behavior: `v` 1, `kind` `merged`, `item` `901`, `pr` 7, `head` H, `merge_commit` M, `branch` `item/901-w`, `lock` L. Its `at` parses, and `t0 <= at <= t1` to the millisecond. Then `append_merge(&run("902", None))` adds a 4th line whose `lock` is `null`. Fails at the base.
2. `second_merge_of_an_item_writes_nothing`. Setup: criterion 1's first merge, and an assertion that line 3 is 901's merged line (at the base the stub writes none, so the case fails there). Then the file bytes are compared after each step:
   - (a) a second `append_merge` of 901 on the same instance, with another merge sha, leaves the bytes unchanged and returns `Ok`;
   - (b) a new instance opened on the file does the same for 901. Then `append_merge(&run("902", None))` on that instance adds exactly one line, a merged line of 902;
   - (c) a third instance opened on the file appends a start of 903, calls `end_open_attempt`, then `append_merge(&run("903", None))` returns `Ok` and adds no merged line.

   Fails at the base.
3. `read_keeps_first_merge_of_each_item_and_skips_malformed`. Bytes written by hand, one line each:
   1. a start of 901, green 1;
   2. its `ok` end;
   3. merge A of 901;
   4. a start of 901, green 2;
   5. merge B of 901 (another merge sha);
   6. a merge of 902;
   7. a merge whose `pr` is the string `"7"`;
   8. a merge with no `head`;
   9. a merge whose `head` is `"xyz"`;
   10. a merge with `v` 0;
   11. a merge whose `lock` is 5.

   `open` gives `rows()` equal to lines 1, 2 and 4, `skipped()` `[7, 8, 9, 10, 11]`, and `merges()` `[(2, A), (3, merge of 902)]`, each compared as a whole `MergeRow`. `JournalReader::read` gives the same three. A following `append_merge` of 902 on the opened instance writes nothing. Fails at the base.

### The planner (`crates/orq-core/tests/queue_merged.rs`)

Through `plan_queue`. The file copies `queue_plan.rs`'s private helpers `now(p, i)`, `item(i, names)`, `facts(p, items)`, `s(i, phase, n)` and `e(i, phase, n, result)`. Each entry is in Now of one project with room under every limit.

4. `merged_item_without_worktree_is_done`. These are `Done`:
   - 901 with `with_merged()` and rows green 1 start, `ok` end;
   - 902 the same with fix rows;
   - 903 with `with_merged()` and no rows;
   - 904 with `with_merged()`, `with_branch()` and red 1 `ok` rows (rule 5 alone gives `BranchExists` there);
   - 906 with `with_merged()`, rows green 1 start and `refused` end, and no worktree (a merge row after a refused end: the merge step comes before rule 4, Choices 5). At the base, rule 4 reads it as `WaitsForPerson(Refused(Green))`;
   - 907 with `with_merged()`, `with_branch()`, rows fix 1 start and `wrong_test` end, and no worktree (the same boundary, another result and a kept branch). At the base, rule 4 reads it as `WaitsForPerson(WrongTest(Fix))`.

   905, with green `ok` rows and no merge, is `WaitsForPerson(OkEnd(Green))`. Fails at the base (901 to 904, 906 and 907).
5. `merged_item_with_worktree_lock_or_old_layout_keeps_todays_rules`. Each with `with_merged()`:
   - 901 with a worktree and green `ok` rows: `WaitsForPerson(OkEnd(Green))`;
   - 902 with a worktree and no rows: `WaitsForPerson(NoRows)`;
   - 903 with an item lock: `Running`;
   - 904 with `with_old_layout()`: `WaitsForPerson(OldLayout)`.

   Then a second, self-contained `plan_queue` call pins `merge_item`'s pair rule (Choices 6), with two `facts("p1", …)` views of the same project, in this order:
   - 906: the first view has green 1 start and `ok` end and no merge, the second `with_merged()` and no rows: `WaitsForPerson(OkEnd(Green))` (the first view's pair, rows without merge);
   - 907: the first view `with_merged()` and no rows, the second green 1 start and `ok` end and no merge: `Done` (the first view's pair, a merge with no rows).

   A GREEN that merges `merged` with `|=` fails at 906; a GREEN that takes the other view's rows and merge whenever the rows are empty (today's condition alone, applied to both fields) fails at 907. At the base (stubs), 906 passes and 907 reads `WaitsForPerson(OkEnd(Green))`, so this sub-case fails there. 901 to 904 and 906 are controls.

### The run (`crates/orq-core/tests/run_merge_row.rs`)

It includes `fixtures/repair_gaps_support.rs` as `repair_closed_lock.rs` does (`#![allow(dead_code)]`, `include!`). It adds `MergeJournal`, a `Journal` that sends `open` and `append` to the fixture's `JournalFake` and records `journal:append_merge:<item>` in the fake's calls. Its `append_merge` gives a set result. It also adds a copy of the fixture's `resume` helper, and of `JournalFake::run` (which builds `JournalPorts::new(&pr, self, self, self, self)` and calls `run_journaled`), each building `JournalPorts::new(&pr, j, &merge_journal, j, j)`: the `MergeJournal` in the third position, the `journal` port.

6. `merge_is_journaled_once_after_done_before_release`:
   - (a) the fixture's `mechanical()` item through `run_resumable` with `MergeJournal` returning `Ok`: the result is `Ok`. The progress lines equal those of the same run with the plain `JournalFake`, which ends `orq: done: item 901`. The calls after `orq: done: item 901` are exactly `journal:append_merge:901`, `journal:release`. The `ItemRun` given to `append_merge` equals the returned one in every field. The appended attempt rows equal the plain run's.
   - (b) a resumed run whose PR reads merged at HEAD on its first read, so it ends through `PrStage::resume` (`pr.rs` 773-775): the same three checks, against the same run with the plain `JournalFake`. The setup is `run_resumable.rs`'s `resumed_pr_reuses_lookup_handles_merged_and_mechanical_without_sessions`, its mechanical sub-case's rows with its sub-case 2's lookup:
     - `let mut f = resumed_pr(true); f.lookup = queue(vec![Ok(Some(pr(PrState::Merged, H, Some(M))))]);`
     - `set_rows(&mut j, vec![s("901", Phase::Green, 1, &claude(), 1), e("901", Phase::Green, 1, 1, AttemptResult::Ok, None)])`;
     - the copied `resume` helper with `Ok(None)` as the probe's result.

     On the mechanical lane `after_close_lock` gives nothing, so this is not (d2). A review built this at the base: the result is `Ok` with `lock` `None`, its progress ends `orq: merged <M>`, `orq: done: item 901`, and the only call after the done line is `journal:release`.

   Fails at the base.
7. `failed_merge_append_prints_one_notice_and_stays_ok`. (a) again, with `append_merge` returning `Err(fail("journal append", "cannot write X: No space left on device (os error 28)"))` (the fixture's `fail`). The result is `Ok`, equal to (a)'s. The progress lines are (a)'s, plus one last line, `orq: journal: the merge of item 901 is not recorded: journal append failed: cannot write X: No space left on device (os error 28)`. `journal:append_merge:901` is called once, and `journal:release` is the last call. Fails at the base.
8. `refused_run_and_run_journaled_journal_no_merge` (control):
   - (a) a run refused in its GREEN (the fixture's refused session) through `run_resumable` with `MergeJournal`: no `journal:append_merge` call;
   - (b) the `mechanical()` item through `run_journaled` with `MergeJournal`: the result is `Ok` and no `journal:append_merge` call is made.

### `orq status`, `orq pending` and `orq queue` (`crates/orq-cli/tests/status_merged.rs`)

Its helpers follow `status.rs` and `status_held_locks.rs`, keeping only what this file uses: `#[path = "fixtures/run_support.rs"] mod support;`, a `git` wrapper on `PATH`, and fakes `shipcraft`, `gh`, `codex` and `claude` that append their name to `<root>/ran` and exit 97.
- `p1` is a git checkout with `.shipcraft.toml` from `fixtures/shipcraft.toml` and one item file `docs/items/item-<id>-w.md` (`# Item <id>: w\n\nArea: a<id>\n`) per id used, committed.
- The queue file is written as `status_held_locks.rs`'s `queue(4, …)` writes it: `[limits]\nwip = 4\n[projects.p1]\npath = <P1>\n[queue]\nnow = [...]`, with the case's entries in Now. `p1` has no `wip` of its own (default 2; a project's `wip` cannot exceed 2, `queue_file.rs` 340).
- The journal `<p1>/.git/orq/journal.jsonl` is written by hand: start and `ok` end lines as `run_journal.rs`'s private `start_row` and `end_row` give them (copied; both fix `attempt` at 1, so an attempt-2 row sets `["attempt"] = 2`), and merge lines `{"v":1,"kind":"merged","item":<id>,"at":"2026-12-10T11:00:00.000Z","pr":7,"head":H,"merge_commit":M,"branch":"item/<id>-w","lock":null}`.

Every command exits 0 with empty stderr, and at the end `<root>/ran` does not exist. `SB` is `stale base: not checked; orq status never fetches`.

9. `merge_row_last_makes_item_done_without_branch`. Journal: green 1 of 901 and its merge; the merge of 904 alone.
   - `orq status <Q>` gives `orq status of <Q>`, `limits: work in progress 0 of 4, sessions 0 of 2, runners 0 of 1`, `project p1 <P1>: work in progress 0 of 2`, `now p1 901: done; areas a901; last green 1 ok`, `now p1 904: done; areas a904` and `SB`.
   - `orq status <Q> --json`: both entries have `state` `done` and `reason` null; item 901's `last_row` has `kind` `end`, `phase` `green` and `result` `ok`.
   - `orq pending <Q>` gives `orq pending of <Q>` and `pending: 0 waiting for a person; orq status <Q> shows the rest`.
   - `orq queue <Q> --once` gives only `orq queue: done (--once): every child this orq queue started has ended`.

   Fails at the base, where the stubbed adapter cannot read the merge line and the project reads `cannot be read`; after the GREEN it pins the rule.
10. `row_after_merge_cancels_done_but_draft_row_does_not`. Journal:
    - 902: green 1, its merge, then green 2 start and `ok` end;
    - 905: green 1, its merge, then a draft 1 start and `ok` end.

    `orq status <Q>`'s entry lines are `now p1 902: waits for a person: green ended ok; areas a902; last green 2 ok` and `now p1 905: done; areas a905; last green 1 ok`. `orq pending <Q> --json` has exactly one entry, whose `id` is `p1/902/ok_end/green-2`. Fails at the base (the base cannot read the merge line).
11. `merged_item_with_kept_worktree_waits_for_a_person`. Journal: green 1 of 907 and its merge. The worktree `<p1>.orq/item-907` is added on a new branch `item/907-w`. `orq status <Q>`:
    - its project line is `project p1 <P1>: work in progress 1 of 2: 907 (*)`;
    - its entry line is `now p1 907: waits for a person: green ended ok; areas a907; last green 1 ok`.

    Fails at the base (the base cannot read the merge line).
12. `ok_end_without_merge_row_keeps_todays_state` (control). Journal: green 1 of 903 and green 1 of 906, no merge line; branch `item/906-w` exists. `orq status <Q>`'s entry lines are `now p1 903: waits for a person: green ended ok; areas a903; last green 1 ok` and `now p1 906: done; areas a906; last green 1 ok`.

### Locked cases changed in place

13. The eleven functions of fact 4 keep their names. Each gets the edit below, written by the RED in its commit, and fails at the base after the edit. Two rules apply in every one:
    - the row count `<n>` becomes `<n> + 1`, and the new last row `rows[<n>]` gets two checks: `rows[<n>]["kind"] == "merged"` and `rows[<n>]["item"] == "<id>"`;
    - every comparison of all of `rows` compares `rows[..<n>]` instead, and a comparison of a tail `rows[k..]` compares `rows[k..<n>]`, with the same expected values as today.

    The cases, with the comparisons the second rule changes (read from the code at 73db7fa):
    - `run_journal.rs` `mechanical_binary_records_exact_two_rows_and_releases_lock_without_new_stdout`: 2 becomes 3, item `901`. Its comparisons are by index (`rows[0]`, `rows[1]`) and stay.
    - `run_journal.rs` `behavior_binary_records_red_commit_and_lock_again_before_green`: 4 becomes 5, item `002`. `assert_eq!(rows, [ … four rows … ])` becomes `assert_eq!(rows[..4], [ … ])`.
    - `run_fix.rs` `review_fix_round_end_to_end_journals_commit_and_repeats_pr`: 6 becomes 7, item `002`. Its comparisons are by index (`rows[4]`, `rows[5]`) and stay.
    - `run_pack.rs`'s helper `packed_rows`, used by `mechanical_pack_is_prompt_kept_under_common_dir_and_recorded` and `worktree_pack_reads_worktree_and_survives_its_removal`: 2 becomes 3, item `901`. `assert_eq!(rows, vec![start, end])` compares `rows[..2]`.
    - `run_resume.rs` `killed_after_red_commit_resumes_only_green_and_keeps_one_red`: 4 becomes 5, item `002`. `assert_eq!(rows, [ … ])` compares `rows[..4]`.
    - `run_resume.rs` `live_green_blocks_resume_without_rows_then_dead_green_gets_attempt_two`: 6 becomes 7, item `002`. `&rows[..3]` stays, and `&rows[3..]` becomes `&rows[3..6]`.
    - `run_resume.rs` `resumed_red_reads_vendor_change_before_red_commit_and_uses_codex_green`: 6 becomes 7, item `002`. `assert_eq!(rows, [ … six rows … ])` compares `rows[..6]`.
    - `run_resume.rs` `killed_merge_wait_reuses_open_pr_without_repeating_ci_review_or_session`: `assert_eq!(read_rows(&c), before)` becomes three checks:
      - `rows.len() == before.len() + 1`;
      - `rows[..before.len()] == before[..]`;
      - the last row's `kind` `merged`, with the item of the case's `orq: done: item <id>` line.
    - `run_resume_merged.rs` `merged_outside_orq_after_close_finishes_and_removes_worktree` (the (d2) path, no attempt row): `journal.jsonl == b""` becomes: the file is one line ending `\n`, parsed as an object whose keys are exactly the nine, with:
      - `kind` `merged`, `item` `002`, `branch` B, `merge_commit` M, `pr` 13;
      - `head` equal to `g`, the branch's head before the run;
      - `lock` `.shipcraft/locks/66a3beb6a1da.json` (the prototype wrote these values);
      - an `at` that parses.
    - `run_worktree.rs` `fresh_worktree_runs_all_tools_there_keeps_personal_work_and_removes_itself`: 2 becomes 3, item `901`. `assert_eq!(rows, vec![ … ])` compares `rows[..2]`.

    The RED checks each item id against the case's own `orq: done: item <id>` line, and if one differs it uses the case's. stdout assertions do not change: the notice prints only on a failure.

### Docs and design (no test; the orchestrating session checks them)

14. On the PR's head, each of these holds:
    - ``grep -c '(item 065)' docs/specs/spec-02-journal-resume.md`` and the same for `spec-05-queue-and-limits.md` each print 1;
    - ``grep -n 'wall.now()' crates/orq-core/src/pr/journaled/resumable.rs`` prints only today's line in step 7;
    - ``grep -c 'append_merge' crates/orq-core/src/pr/journaled.rs`` prints 0 (`journaled()` unchanged);
    - `git diff <merge base> -- crates/orq-cli/src` prints nothing.

    A missing spec sentence is added on main after the merge as a docs-only commit, and the PR notes it. A failed design check is a Blocking review finding.

### Locked cases the change could affect

Eleven change in place (criterion 13). None else is expected to fail (facts 2 and 3):
- every `orq-core` test. The run cases' `Journal` fakes do not override `append_merge` (fact 7), and `resumable()` calls no other port for it (fact 5). `run_journaled.rs` (`mechanical_journal_matches_twin_and_inserts_rows_between_facts`: `open, now, append:0, now, append:1, release`, `j.times == 3`) runs `journaled()`, which does not change. `resume_merged.rs`'s `no_phase` checks attempt rows only. `queue_plan.rs` (`branch_without_checkout_is_done_only_after_ok_green_or_fix`, `ok_after_red_requires_person_but_removed_checkout_can_start_fresh_otherwise`) builds no merged facts. `status_view.rs` and `status_base.rs` read journals with no merges;
- `orq-adapter-journal`'s `journal_files.rs` and `journal_reader.rs`: their journals have no `merged` line. The unknown phase `blue`, `v` 0, `v` 2 and torn lines read as today;
- the `orq-cli` status, pending and queue cases (`status.rs`, `status_held_locks.rs`, `status_card.rs`, `pending.rs`, `queue*.rs`): no `merged` line, so `merged` is false everywhere;
- `run_caps.rs`, `run_merge_wait_worktree.rs` and every other `orq run` case: their runs do not merge, or they do not read the journal after a merge;
- `numbers.rs`, `report.rs`, `report_shipcraft.rs`: `NOT_MEASURED` does not change, and no fixture has a merge line;
- `crates/orq-adapter-item-files/tests/item_areas.rs`, `item_card.rs`, `item_shipped_fix.rs`: they load this file, whose `Area:` names valid areas and which has no `Fixes release:` line;
- `orq-arch`'s blueprint case: no crate and no dependency is added.

Which case covers which rule's boundary (red.md's "two cases per rule"):
- the row's shape and identity: 1 (ordinary), 2 (the same item again, a new instance, after a signal), 3 (first wins on read, the position, malformed lines);
- the write point: 6 (both PrStage paths), 13's `run_resume_merged.rs` (the (d2) path), 7 (a failed append), 8 (control: no merge, and the unchanged lane);
- done from the row: 4 and 9 (ordinary), 4's 906 and 907 (a merge after a refused or wrong-test end: before rule 4), 10 (a row after the merge, and a draft row), 5 and 11 (a worktree, a lock, the old layout), 12 (control: today's rule 5 and rule 7);
- `merge_item`'s pair rule: 5's second `plan_queue` call (both orders of two views).

## Expected size

12 new test cases (criteria 1 to 12) and 11 locked functions changed in place (criterion 13), so 23 count toward the caps of 24 and 40. Ten of the 12 new cases fail at the base: 8 and 12 are controls, and 5 fails only in its `merge_item` sub-case (907).

Lines, predicted from the measured prototype (fact 9) plus doc comments and the notice:
- product code: about 125 in `orq-adapter-journal/src/lib.rs` (`append_merge`, the merge's write and parse, `parse_bytes`, `open` and `read`), about 75 in `journal.rs` (`MergeRow`, `JournalRead`'s field and two methods, the default method), about 15 in `resumable.rs`, about 15 in `queue.rs` and about 20 in `status.rs`; about 250 in all, about 360 at 1.44x, under the 1,000-line split rule;
- tests: about 140 in `journal_merge.rs`, 95 in `queue_merged.rs`, 130 in `run_merge_row.rs`, 190 in `status_merged.rs`, and about 50 changed lines in the six locked files; about 605;
- docs in the PR: two spec sentences.

About 855 lines in the PR, for information only. The split rule counts product lines (items 060, 061 and 062): about 360 at 1.44x, so no split. If the RED cannot cover a criterion within these 12 cases, it stops before `shipcraft red` and reports.
