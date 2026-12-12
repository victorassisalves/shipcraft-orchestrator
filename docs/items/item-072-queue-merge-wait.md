# Item 072: the queue file accepts `--merge-wait=<minutes>` in its run flags (0.2 Flow)

Area: item-files, queue, run, cli

A new behavior, not a fix of shipped behavior: the owner chose it. Today a queue file's `[run] flags` accepts only `--pack`, `--draft`, `--ci-cap=`, `--review-cap=` and `--notify=` (`crates/orq-adapter-item-files/src/queue_file.rs:384-411`), and refuses `--merge-wait=5` (`crates/orq-adapter-item-files/tests/queue_file.rs:459`, item 024's Choices 4: "spec-05 lists four flags"). So a child that `orq queue` starts waits for the merge with no limit, while `orq run --merge-wait=<minutes>` (item 020) can stop that wait. This item lets the queue file carry `--merge-wait=<minutes>`. The reader checks the value with the rule `orq run` uses, moved to `orq-core` as `merge_wait_minutes` so both call one function, and refuses a bad value in its usual three lines. So `orq queue` refuses before it starts anything, as it does for any invalid queue file. A good value reaches each child's arguments as written, like the other flags. At the limit the child hands the merge to a person and ends, which frees its item lock, but not the item's place in the WIP limits or its areas: its worktree stays (Choices 5).

Status: draft by Claude for the RED. Victor decided the change in chat on 2026-12-11 ("Aceitar --merge-wait": a child started by `orq queue` may have a merge-wait limit, set in the queue file's `[run] flags` as `--merge-wait=<min>`). He delegated the delivery of the 0.2 items autonomously (item 049's Status), and on 2026-12-11 said to go on autonomously with everything ("segue autonomo com tudo"). So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the queue file checks `--merge-wait`'s value when it loads, not the child. Item 024 left every value to the child, so the rules would not be written twice and drift (`docs/items/item-024-queue-file.md:109`). Here the rule is written once: `orq run`'s private `wait_value` (`crates/orq-cli/src/main.rs:610-616` at 7819bad) moves to `orq-core` as `merge_wait_minutes`. `orq run` and the queue file's reader both call it. The blueprint allows that: an adapter may depend on the core (`architecture/blueprint.toml`, `[layers.adapters] may_depend_on = ["core"]`), and `orq-cli` already calls core names by their full path (`orq_core::DEFAULT_CAPS`, `crates/orq-cli/src/main.rs:956`). So a bad value refuses `orq queue` before its queue lock and before any child. Left to the child, it would cost one child per Now item, each exiting 2 with the general usage line (`crates/orq-cli/tests/run_merge_wait.rs:299-327`).
- choice 2: the refusal is the reader's three-line form (`invalid`, `crates/orq-adapter-item-files/src/queue_file.rs:45-52`), with this `Why:` text: ``run.flags has `<flag>`; --merge-wait= takes one to five digits, 0 to 10080 minutes, as orq run does``. `orq run` has no text to reuse: it answers a bad value with the usage line and exit 2 (item 020). The rule is the same (choice 1). Only the queue file gets a sentence that says it.
- choice 3: the order inside `flags()` stays name and shape first (`FLAGS_WHY`), then the name twice, then the value. The value check sits where the `--notify` place check sits (`crates/orq-adapter-item-files/src/queue_file.rs:401-408`). So `--merge-wait=` (no value) keeps the `FLAGS_WHY` text, and a second `--merge-wait=…` is refused as twice before its value is read.
- choice 4: `FLAGS_WHY` (`crates/orq-adapter-item-files/src/queue_file.rs:17-18`) becomes `the only flags are --pack and --draft, and --ci-cap=, --review-cap=, --merge-wait= or --notify= with a value`. Two locked cases pin today's text, AC 11b and AC 16 of `crates/orq-adapter-item-files/tests/queue_file.rs`. They change in place and keep their names, as item 050 changed the same two when it added `--draft` (item 050, its choice 11 and criteria 16 and 17). In AC 11b, the `--merge-wait=5` row moves from refused to accepted. The case asserts it is read and kept, and keeps a refused check for an invalid value, `--merge-wait=10081`. Every other locked case stays as it is (fact 3).
- choice 5: this item changes item 024's choice 4 (only four valued flags, every value left to the child). The GREEN appends one sentence to that line of item 024's Status (Behavior, "Docs"), as item 071 edited item 069's step 5 in its GREEN (item 071 choice 7). `--ci-cap=` and `--review-cap=` keep item 024's rule: their values stay the child's to check. Open decision (a).
- choice 6: spec-04 does not change. It names no list of queue flags: `orq queue` passes "the file's run flags" (`docs/specs/spec-04-cli.md:21`, 58 and 64), and its `--merge-wait` sentence describes `orq run` (line 13). spec-05's list (`docs/specs/spec-05-queue-and-limits.md:15`) and the README's queue example comment (`README.md:49`) change (Behavior, "Docs").
- choice 7: the Area line is `item-files, queue, run, cli`: item 024's `item-files, queue` (`docs/items/item-024-queue-file.md:3`) for the reader and spec-05, `run` for the run setting's rule in `orq-core`, and `cli` for `orq run`'s call. Every name is already in use by earlier items.
- choice 8: not a fix of shipped behavior, so there is no `Fixes release:` line. `shipcraft red` runs without `--fix`.
- choice 9: the order. Item 071 merged as 7819bad (#116). Item 070 is delivered next. This item runs after item 070 merges, from main at that merge or later (Process). Both items edit `docs/specs/spec-05-queue-and-limits.md:15` and `crates/orq-cli/src/main.rs`. So this item's spec edit is anchored on phrases that item 070's edit keeps (Behavior, "Docs"), and `main.rs` changes only the lines of `wait_value` and its one call, not the `use orq_core::{...}` list (`crates/orq-cli/src/main.rs:17-25`) that items 071 and 070 both edit.

Open decisions for Victor (the orchestrating session took them as above; each is raised in the PR and can be reversed by a later item):
- (a) choice 5: after this item the queue file checks one value, `--merge-wait`'s, and still passes `--ci-cap=9` to each child, which exits 2 with the usage line (`crates/orq-adapter-item-files/tests/queue_file.rs:430-442`, AC 11a, locked, "leave values to the child"). The same move (the caps' rule `cap_value`, `crates/orq-cli/src/main.rs:602-608`, to `orq-core`) would close that for the caps too. It changes AC 11a, so it is left to a later item. Item 024's own open question asked for this (`docs/items/item-024-queue-file.md:213`).
- (b) choice 1: a bad `--merge-wait` value makes the whole file invalid, so every reader of the file refuses it with the same three lines: `orq queue` at its start, `orq run --queue` (`queue_refusal`, `crates/orq-cli/src/main.rs:695-702`), `orq status` and `orq pending`. A file edited to a bad value while `orq queue` runs is handled as any invalid content: the queue starts nothing new, keeps its children and prints one notice per distinct content (`docs/specs/spec-05-queue-and-limits.md:60`). The alternative, leaving the value to the child, keeps those readers working, at the cost of one failed child per Now item.
- (c) the merge-timeout refusal's `Next:` line says "run the same command with a larger --merge-wait or without it" (`crates/orq-core/src/pr.rs:1160-1162`, pinned by locked core cases, `crates/orq-core/tests/run_with_limits.rs:1292`, and by the locked binary case `crates/orq-cli/tests/run_merge_wait.rs:443`). Under a queue, the value is the file's, and the child's command is the queue's: the command `orq pending` shows for the stopped item carries the file's `--merge-wait=<v>` (`crates/orq-core/src/pending.rs:503-505`), so it disagrees with that `Next:` line. This item does not change that text (Limits, L2).

The file is `docs/items/item-072-queue-merge-wait.md`, so the branch is `item/072-queue-merge-wait`. Run it with plain `orq run`, or with a queue entry without `--draft`, from main after item 070 merges.

Sources:
- AGENTS.md (the Shipcraft block; about 40 new cases; locked tests; format and lint), the cap of 24 the items use beside it, `.shipcraft/briefs/red.md` (two cases per rule; controls are fine) and `green.md`.
- Item 024 (`docs/items/item-024-queue-file.md`: choice 4 at line 9; Choices 4 at 107-109, the `--merge-wait=…` refusal and "Rejected: checking the values here too"; its open question at 213), item 020 (the `--merge-wait` flag and its usage rule), item 050 (the precedent for `FLAGS_WHY` and the two locked cases, `docs/items/item-050-draft-slot-and-metrics.md:297` and 646-653), item 071 (choice 7, an earlier item's text edited in the GREEN; choice 6, the order), item 070 (`docs/items/item-070-pending-notices.md`: its spec-05 edit at 146 and its docs check at 288).
- spec-05 (`docs/specs/spec-05-queue-and-limits.md:15` and 60), spec-04 (`docs/specs/spec-04-cli.md:13`, 21, 58 and 64), `README.md:49`, ADR-004 (ports and adapters; `architecture/blueprint.toml`).
- Code read at 7819bad (main after item 071):
  - `crates/orq-adapter-item-files/src/queue_file.rs`: the module comment 1-4, `FLAGS_WHY` 17-18, `invalid` 45-52, `flags` 384-411 (the valued prefixes 390-392, the name check 393-400, twice 401-405, the `--notify` place 406-408), `notify_place` 413-436;
  - `crates/orq-core/src/lib.rs:2547-2548` (`DEFAULT_CAPS`);
  - `crates/orq-cli/src/main.rs`: the `use orq_core::{...}` list 17-25, `cap_value` 602-608, `wait_value` 610-616, `once` 618-627, `queue_refusal` 695-702, `run`'s flags 845-886 (`--merge-wait=` at 870-871), `merge_wait` passed on at 959, `queue` 1591-1617 (the read at 1611);
  - `crates/orq-core/src/queue_loop.rs:515-522` (each child gets `self.spec.flags()`, as written);
  - `crates/orq-core/src/pr.rs:1144-1163` (the merge-wait limit: the `merge-timeout` notice and the refusal);
  - `crates/orq-core/src/queue.rs:529` and 698-712 (a Green or Fix attempt that ended ok waits for a person as `OkEnd`).
- Tests read at 7819bad: `crates/orq-adapter-item-files/tests/queue_file.rs` (`Temp` 9-46, `invalid` 52-57, `check_invalid` 87-89, the unknown key `run.merge-wait` 252, AC 11a 430-442, AC 11b 444-493, AC 16 681-704), `crates/orq-cli/tests/run_merge_wait.rs` (`USAGE` 299, criterion 15's two cases 301-351), `crates/orq-cli/tests/queue.rs` (its `Fixture` 17-188, case 22 at 482-527, the child's log line 504-512).

## Discovery card

- Problem:
  - A queue child waits for its PR's merge with no limit: the queue file cannot pass `--merge-wait=` (`crates/orq-adapter-item-files/src/queue_file.rs:390-400`), and item 024 refused it on purpose ("spec-05 lists four flags", `docs/items/item-024-queue-file.md:108`). The owner wants the queue's children to stop that wait after a set time, as `orq run --merge-wait=<minutes>` does (item 020).
  - Left to the child, a bad value would start a child per Now item that exits 2 with the general usage line and no reason (`crates/orq-cli/tests/run_merge_wait.rs:299-327`). And a second copy of the rule in the adapter would drift from `orq run`'s, which is why item 024 rejected checking values (`docs/items/item-024-queue-file.md:109`).
- Success signal, with real files, the real binary and a fake `shipcraft`:
  - a queue file with `[run] flags = ["--merge-wait=060"]` reads, and `orq queue` starts its child as `… --worktree --queue=<file> --merge-wait=060`; the child gets past its flag check and calls `shipcraft` (criterion 5);
  - a queue file with `--merge-wait=10081` makes `orq queue` and `orq run <P> 901 --queue=<file>` refuse with the same three lines, exit 1, before any folder, lock or program (criterion 6);
  - `merge_wait_minutes` accepts exactly what `orq run` accepted: one to five ASCII digits, 0 to 10080, leading zeros allowed (criteria 1 and 2, and the locked `run_merge_wait.rs` criterion 15).
- Out of this item:
  - checking `--ci-cap=` and `--review-cap=` values in the queue file (open decision (a));
  - a merge-wait limit per project or per item: the file's flags apply to every child (spec-05:54);
  - the merge-timeout's `Next:` text under a queue (open decision (c));
  - a `[run] merge-wait = <n>` key: still an unknown key (`crates/orq-adapter-item-files/tests/queue_file.rs:252`).
- Process:
  - Before the RED, the orchestrating session commits this file on main as one docs commit, after `cargo test -p orq-adapter-item-files --locked` passes with it in `docs/items/`.
  - The RED starts from main after item 070 merges. It re-reads every `crates/orq-cli/src/main.rs` line this file cites (items 071 and 070 both changed that file; the cited lines are at 7819bad), and the spec-05 line 15 text item 070 left.
  - The RED writes three new test files, `crates/orq-core/tests/merge_wait_minutes.rs`, `crates/orq-adapter-item-files/tests/queue_merge_wait.rs` and `crates/orq-cli/tests/queue_merge_wait.rs`, and changes two locked cases in place, AC 11b and AC 16 of `crates/orq-adapter-item-files/tests/queue_file.rs` (criteria 7 and 8). It changes no other existing test. If it cannot, it stops and reports.
  - Stub (Frozen interface), in `crates/orq-core/src/lib.rs` right after `DEFAULT_CAPS`: `merge_wait_minutes` returns `None`. The stub's parameter is `_text` (AGENTS.md: a stub's unused argument takes a leading `_`); the GREEN names it `text`. A parameter's name is not part of the interface the tests call. No stub in `orq-cli` or in `orq-adapter-item-files`: `orq run` keeps its `wait_value`, and the reader keeps refusing `--merge-wait=`, until the GREEN.
  - At RED, criterion 2 is the control and passes with the stub. Criteria 1 and 3 to 8 fail. If the control fails, another criterion passes, or another locked case fails, the RED stops and reports before `shipcraft red`.
  - The RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`, then, if it locks the RED itself, `shipcraft red` (no `--fix`, choice 8), and commits the tests, the stub and the lock in one commit, `test: RED for item 072`.
  - The GREEN implements `merge_wait_minutes`, makes `orq run` call it and deletes `wait_value`, changes the reader (Behavior), edits the docs (Behavior, "Docs"), runs `cargo fmt` and clippy, and makes one commit. The orchestrating session names `docs/specs/spec-05-queue-and-limits.md`, `README.md` and `docs/items/item-024-queue-file.md` in the GREEN's prompt.

## Measured for this item

Checked on 2026-12-11 on macOS (Darwin 27.2.0) with the pinned toolchain (rustc 1.99.1), in `git archive` copies of main in the session's scratch folder, each with its own target folder, deleted afterwards. Nothing ran in the real checkout. No agent, no real `shipcraft` and no `gh` ran; criterion 5's fake `shipcraft` did.

1. The base. Drafting began at d053074. Item 071 merged as 7819bad (#116) before this file was finished. Its diff touches `crates/orq-cli/src/main.rs` only at the import (line 24) and in `item_lock` (789-795), so `wait_value` and `cap_value` keep their lines, and the lines after 795 moved up by one. `crates/orq-core/src/lib.rs`, `queue_file.rs` and its test file are the same at d053074 and 7819bad. Every line cited above is at 7819bad.
2. The fix, prototyped on a copy of d053074 and again on a copy of 7819bad: `merge_wait_minutes` beside `DEFAULT_CAPS` (`orq_core`'s top level), `orq run`'s `--merge-wait=` arm calling `orq_core::merge_wait_minutes(value)` and `wait_value` deleted, and in the reader `--merge-wait=` added to the valued prefixes, the value check after the twice check, and `FLAGS_WHY` as choice 4 says. `cargo fmt --all -- --check` printed nothing, and `cargo clippy --workspace --all-targets --locked -- -D warnings` exited 0.
3. Locked cases. On the d053074 copy with the fix and no test changed, `cargo test --workspace --locked --no-fail-fast` ran 1,119 cases: 1,117 passed and 2 failed, AC 11b (`flags_refuse_unknown_missing_values_controls_and_duplicate_names`) and AC 16 (`first_fault_follows_schema_projects_location_limits_flags_then_entries`), both on the `FLAGS_WHY` text. `run_merge_wait.rs`'s criterion 15 cases passed, so `orq run`'s rule is unchanged. With the six new cases and the two locked cases changed as criteria 7 and 8 say, the copy of 7819bad ran the whole workspace (fact 7).
4. The stub. On the d053074 copy with only the stub of Process and the new test files, criterion 2 passed, and criteria 1, 3, 4, 5 and 6 failed: 1 on `None` for `"0"`, 3 on the reader's refusal of `--merge-wait=0`, 4 and 6 on the `FLAGS_WHY` text where the rule's text was expected, 5 on the queue's refusal at its start. The 30 locked cases of `queue_file.rs` passed unchanged there.
5. Sizes after `cargo fmt`. `crates/orq-core/src/lib.rs` gained 8 lines (the function and its doc comment). `crates/orq-cli/src/main.rs` gained 1 and lost 8 (`wait_value` and the call). `crates/orq-adapter-item-files/src/queue_file.rs` gained 13 and lost 3 (`FLAGS_WHY` on one line, the prefix list, the value check). Tests: `merge_wait_minutes.rs` 26 lines, `queue_merge_wait.rs` (item-files) 99, `queue_merge_wait.rs` (cli) 153, and the two locked cases 14 more lines.
6. Today's queue file and the child. A queue file's flags reach each child as written (`crates/orq-core/src/queue_loop.rs:515-522`), after `--worktree --queue=<file>` (`crates/orq-cli/tests/queue.rs:504-512`). `orq run --queue` reads the queue file through the same reader before anything else of its run (`crates/orq-cli/src/main.rs:695-702`), so it refuses the same file with the same three lines (criterion 6 ran on the fixed copy).
7. The whole workspace on 7819bad. With the fix, the six new cases and criteria 7 and 8, `cargo test --workspace --locked --no-fail-fast` ran 1,129 cases: 1,129 passed, 0 failed (the 1,123 locked cases at 7819bad, two of them changed as criteria 7 and 8 say, and the six new ones). `cargo fmt --all -- --check` printed nothing there, and clippy as in fact 2 exited 0.
8. `cargo test -p orq-adapter-item-files --locked` passed with this file in the `docs/items/` of the 7819bad copy, so its header, its area and its card load.

## Choices

1. Why one rule in the core (choice 1). The rule is item 020's, and `orq run` keeps it word for word: `merge_wait_minutes` is `wait_value`'s body (`crates/orq-cli/src/main.rs:610-616`). An adapter cannot call `orq-cli` (the blueprint), and the core already holds run settings that both the binary and the core read (`DEFAULT_CAPS`, `crates/orq-core/src/lib.rs:2547-2548`). A copy in the adapter would be item 024's rejected option.
2. Why at load (choice 1, open decision (b)). The queue file is the person's own text, read before the queue lock. A bad value there is a mistake in the file, like `sessions = 3`, which the reader already refuses (item 024 choice 3). Refused there, it names the flag and the rule. Refused by each child, it is one exit 2 per Now item in the logs, with only the usage line.
3. Why `--merge-wait=` with no value keeps `FLAGS_WHY` (choice 3). The shape check comes first for every valued flag (`crates/orq-adapter-item-files/src/queue_file.rs:390-400`), and `--ci-cap=` and `--notify=` with no value give that text in AC 11b. `--merge-wait=` follows them.
4. Why the twice check before the value (choice 3). It keeps one refusal per name, as today, and matches `--notify=`, whose place is checked after the twice check (406-408).
5. What a queue child does at the limit. At the limit, the child sends item 020's `merge-timeout` notice when it has `--notify`, and refuses (`crates/orq-core/src/pr.rs:1144-1163`). Its last journal row is then an ok end of a Green or Fix attempt, which the queue reads as `OkEnd` and holds for a person (`crates/orq-core/src/queue.rs:529` and 698-712). It does not start it again. `orq pending` lists it, and `orq answer … retry` (item 069) or a merge and a rerun go on from there. No code of this item changes that, but five facts follow from it that a person running a queue with the limit meets:
   - (a) The limit frees no capacity. While it waits, the child holds its item lock but no session or runner slot: slots belong to agent sessions and `shipcraft pr` calls (`docs/specs/spec-05-queue-and-limits.md:45-46`). After the stop, the item's worktree keeps it held (`crates/orq-core/src/queue.rs:565-572`), so it still counts toward the project and overall limits (`queue.rs:772-784`) and still holds its areas. So `--merge-wait` does not let the queue start more items.
   - (b) The queue can end on its own. With no live child, no item lock held and nothing that can start, `orq queue` prints its `done` line and exits 0 (`crates/orq-core/src/queue_loop.rs:902-911`). Before this item, a child in its merge wait kept the queue alive; after it, the queue may be gone when the person answers `retry`, and the answer then needs a new `orq queue` to act.
   - (c) A merge alone does not finish the item. `Done` needs no worktree (`crates/orq-core/src/queue.rs:683-686`); with its worktree the item still falls to step 7 and waits as `OkEnd` (`queue.rs:708-712`), listed by `orq pending` as `pr_stage`. Nothing reads the PR until a rerun or a `retry`.
   - (d) A rerun or a `retry` before the merge waits again for the same limit and may cost a paid round. The child gets the file's same `--merge-wait=<v>` (`crates/orq-core/src/queue_loop.rs:515-522`), and the timer starts again on each run (`crates/orq-core/src/pr.rs:1086-1088`; item 020, `docs/items/item-020-notify-timer.md:249`). `orq pending`'s own text says such a run "starts a paid fix or review" when one is due (`OK_END_RERUN`, `crates/orq-core/src/pending.rs:367`).
   - (e) `orq status` and `orq pending` do not name the limit as the cause. `orq status` says `ended ok` (`crates/orq-core/src/status.rs:1201`) and `orq pending` says "the PR stage stopped" (`crates/orq-core/src/pending.rs:396-405`). The cause shows only in the refusal lines `orq pending` takes from the child's log (`pending.rs:115-130`).
   - With `--notify=` in the file, one stop sends two notices once item 070 is in: the child's `merge-timeout` (`crates/orq-core/src/pr.rs:1145-1153`), then the queue's `pending <id>` for the `pr_stage` wait, which item 070 notifies because only a live merge wait (action `merge`) is skipped (item 070 choice 4 and its L5). A `retry` that stops at the limit again writes no new journal row (the PR stage writes none, item 020), so the wait keeps its id, and the same `orq queue` process sends no second `pending` notice for it (item 070 choice 5); only the child's `merge-timeout` goes out (Limits, L5).
   - `--merge-wait=0` in the file makes every child read its PR once and stop if it is open (item 020, `docs/items/item-020-notify-timer.md:127`), so each item ends right after its PR stage and (a) to (e) apply to every item.

## Behavior

### `merge_wait_minutes` (`crates/orq-core/src/lib.rs`)

`merge_wait_minutes(text)` is `Some(n)` when `text` is 1 to 5 bytes, every byte an ASCII digit, and its decimal value `n` is at most 10080; otherwise `None`. Leading zeros count as digits (`060` is 60, `00000` is 0). It is `wait_value`'s body, moved (`crates/orq-cli/src/main.rs:610-616`).

### `orq run` (`crates/orq-cli/src/main.rs`)

The `--merge-wait=` arm of `run`'s flag loop (870-871) calls `orq_core::merge_wait_minutes(value)`, by its full path, in place of `wait_value(value)`, and `wait_value` (610-616) is deleted. The `use orq_core::{...}` list (17-25) does not change. Nothing else changes: `orq run`'s accepted values, its usage line and exit 2 for a bad or second value are today's (`crates/orq-cli/tests/run_merge_wait.rs:301-351`).

### The queue file (`crates/orq-adapter-item-files/src/queue_file.rs`)

- `FLAGS_WHY` is `the only flags are --pack and --draft, and --ci-cap=, --review-cap=, --merge-wait= or --notify= with a value`.
- In `flags`, the valued prefixes are `--ci-cap=`, `--review-cap=`, `--merge-wait=` and `--notify=`. For each flag, in file order:
  1. a control character, or not one of the allowed shapes: ``run.flags has `<show(flag)>`; <FLAGS_WHY>``, as today;
  2. a name an earlier flag had: `run.flags has <name> twice`, as today;
  3. new: a `--merge-wait=<v>` whose `merge_wait_minutes(v)` is `None`: ``run.flags has `<show(flag)>`; --merge-wait= takes one to five digits, 0 to 10080 minutes, as orq run does``;
  4. a `--notify=<v>`: its place check, as today.
- An accepted `--merge-wait=<v>` is kept as written, in its place among the flags: `--merge-wait=060` stays `--merge-wait=060`. Each child then reads it with the same rule.
- Every refusal is `invalid(f, <why>)`, the reader's three lines. Nothing else of the reader changes.

### `orq queue` and `orq run --queue`

No code changes. `orq queue` reads the file before its queue lock (`crates/orq-cli/src/main.rs:1611-1617`) and prints the reader's refusal, exit 1. Each child gets the file's flags after `--worktree --queue=<file>` (`crates/orq-core/src/queue_loop.rs:515-522`), so a child started from a file with `--merge-wait=<v>` runs `orq run <project path> <id> --worktree --queue=<file> … --merge-wait=<v> …` and stops its merge wait at that limit.

### Docs (in the GREEN commit)

- `docs/specs/spec-05-queue-and-limits.md`, line 15 (re-read after item 070, which appends a sentence to that line):
  - replace `` `--review-cap` and `--notify`. `` (it occurs once in the file) with `` `--review-cap`, `--merge-wait` and `--notify`. ``;
  - at the end of that line, after one space, add exactly: ``The reader also checks `--merge-wait`'s value with `orq run`'s rule before any child starts, so a bad one makes the file invalid (item 072).``
  - This keeps item 070's sentence and its docs check (`grep -c 'item 070' docs/specs/spec-05-queue-and-limits.md` still prints 1, `docs/items/item-070-pending-notices.md:288`).
- `README.md:49`: the comment `# only --pack, --draft, --ci-cap=, --review-cap= and --notify=` becomes `# only --pack, --draft, --ci-cap=, --review-cap=, --merge-wait= and --notify=`.
- `docs/items/item-024-queue-file.md`, its Status, the line that starts `- choice 4:` (line 9): at its end, after one space, add exactly: ``Item 072 changes this choice: the file also passes `--merge-wait=<v>`, and the reader checks that value with `orq run`'s rule (`merge_wait_minutes` in `orq-core`).`` Nothing else in that file changes.

## Limits and open points for later items (not tested here)

- L1: `--ci-cap=` and `--review-cap=` values are still left to the child (open decision (a)).
- L2: the merge-timeout's `Next:` line tells a person to rerun "the same command with a larger --merge-wait or without it". Under a queue, the command `orq pending` shows for the stopped item carries the file's `--merge-wait=<v>` (`crates/orq-core/src/pending.rs:503-505`): run before the merge, it waits `<v>` minutes again and stops again, and so does `orq answer … retry` (Choices 5 (d)). To wait longer for one item, the person runs that command by hand without `--merge-wait=` or with a larger value. Changing the queue file's flag changes it for every child (L3). The text is pinned by locked core cases (`crates/orq-core/tests/run_with_limits.rs:1292` and `crates/orq-core/tests/replay_cap_count.rs:1292`) and by the locked binary case `crates/orq-cli/tests/run_merge_wait.rs:443`, so it is left to a later item (open decision (c)).
- L3: one limit for every child of the file, every project included, as with the other flags.
- L4: no binary case runs a queue child to its merge-wait limit. Item 020's cases cover the limit inside `orq run` (`crates/orq-cli/tests/run_merge_wait.rs`, `run_merge_wait_worktree.rs`), and criterion 5 shows the queue child gets the flag and gets past its flag check.
- L5: with item 070 in, a queue child that stops at the limit sends two notices for one stop (the child's `merge-timeout` and the queue's `pending <id>`), and a `retry` that stops again in the same `orq queue` process sends only the child's `merge-timeout` (Choices 5; item 070 choices 4 and 5, its L5). No behavior changes for this.

## Frozen interface

New in `crates/orq-core/src/lib.rs`, at `orq_core`'s top level, right after `DEFAULT_CAPS`:

```rust
/// Item 072: the value rule of `--merge-wait=<minutes>` (item 020), for `orq run` and the queue
/// file: one to five ASCII digits, 0 to 10080. Any other text is `None`.
pub fn merge_wait_minutes(text: &str) -> Option<u32>;
```

The queue file: `[run] flags` may hold `--merge-wait=<v>` once; a bad `<v>` is refused with ``run.flags has `<flag>`; --merge-wait= takes one to five digits, 0 to 10080 minutes, as orq run does``, and `FLAGS_WHY` is choice 4's text, both in the reader's three lines (`orq refused: queue file <f> is not valid` / `Why: …` / `Next: fix the queue file and run again`).

The `orq` binary: `orq queue <file> [--once]` and `orq run <project> <item> [--queue=<file>] [--merge-wait=<minutes>] …` as today; their usage lines and exit codes do not change.

Unchanged and called by the tests, as at 7819bad: `QueueFile::new`, `QueueSource::read`, `QueueSpec::flags`, `QueueRefused::refusal`, `Refusal::text`; `fixtures/run_support.rs`'s `Case` (`new`, `clean_command`, `init_at`, `write_at`, `git_ok`), `quote`, `text`; the fixtures `shipcraft.toml`, `brief-red.md` and `brief-green.md`.

## Acceptance criteria (countable)

Each criterion is one `#[test]` function with the name given. "Fails at the base" means with the stub of Process, and holds for every criterion but the control (2).

### The rule (`crates/orq-core/tests/merge_wait_minutes.rs`)

1. `merge_wait_minutes_reads_one_to_five_digits_up_to_10080`. `merge_wait_minutes` gives `Some(0)` for `"0"`, `Some(5)` for `"5"`, `Some(60)` for `"060"`, `Some(0)` for `"00000"`, `Some(9999)` for `"09999"` and `Some(10080)` for `"10080"`. Fails at the base: `None`.
2. `merge_wait_minutes_refuses_every_other_text` (control). `None` for each of `""`, `"10081"`, `"99999"`, `"123456"`, `"000000"`, `"-1"`, `"+5"`, `" 5"`, `"5 "`, `"x"`, `"1_0"`, `"0x10"`, `"\u{0665}"` (ARABIC-INDIC DIGIT FIVE), `"\u{FF15}"` (FULLWIDTH DIGIT FIVE) and `"\u{FFFD}"`.

### The queue file (`crates/orq-adapter-item-files/tests/queue_merge_wait.rs`)

Fixture: a copy of `crates/orq-adapter-item-files/tests/queue_file.rs`'s `ORQ`, `Temp` (its folder prefix `item072-`), `invalid`, `refused` and `check_invalid` (lines 9-60 and 87-89; `check_invalid` calls `refused`, 58-60), with its `use` lines (1-7) trimmed to what the copy uses. `RULE` = `--merge-wait= takes one to five digits, 0 to 10080 minutes, as orq run does`. `FLAGS_WHY` = choice 4's text.

3. `merge_wait_in_run_flags_is_kept_as_written`. For each `<v>` of `0`, `5`, `060` and `10080`: `t.read` of `<ORQ>[run]\nflags = ["--pack", "--merge-wait=<v>", "--ci-cap=9"]\n` is `Ok`, and its `flags()` is exactly `["--pack", "--merge-wait=<v>", "--ci-cap=9"]`. Fails at the base: the reader refuses `--merge-wait=0`.
4. `a_bad_merge_wait_value_refuses_the_queue_file_with_the_rule`.
   - For each `<v>` of `10081`, `123456`, `-1`, `+5`, `x` and `\u{0665}`: `check_invalid` of `<ORQ>[run]\nflags = ["--pack", "--merge-wait=<v>"]\n` with ``run.flags has `--merge-wait=<v>`; <RULE>``. For `\u{0665}` the TOML text holds the character itself (a Rust `\u{0665}` in the test's string, not a TOML `\u` escape), and the expected `Why:` shows it raw: `escape_debug` leaves a printable digit unchanged (`crates/orq-adapter-item-files/src/queue_file.rs:39-41`).
   - `[run]\nflags = ["--merge-wait="]\n` gives ``run.flags has `--merge-wait=`; <FLAGS_WHY>``.
   - `[run]\nflags = ["--merge-wait=5", "--merge-wait=99999"]\n` gives `run.flags has --merge-wait twice`.
   - Fails at the base: the `FLAGS_WHY` text of today, where `RULE` or the new `FLAGS_WHY` is expected.

### The binary (`crates/orq-cli/tests/queue_merge_wait.rs`)

Fixture: `Case` from `fixtures/run_support.rs` (`#[path]`, `#[allow(dead_code)]`, as `crates/orq-cli/tests/queue.rs:1-4` does). `<root>/queues`, `<root>/tmp` and `<root>/bin` exist. `<root>/bin/shipcraft` is a mode 755 script: `#!/bin/sh`, then `echo "$*" >> <quote(<root>/shipcraft.calls)>`, then `exit 97`. `<root>/bin/gh`, `<root>/bin/codex` and `<root>/bin/claude` are mode 755 scripts that each append `$0 $*` to `<root>/calls` and exit 97, as `queue.rs`'s fakes do (`crates/orq-cli/tests/queue.rs:44-46`): CI's `ubuntu-latest` has a real `gh` in `/usr/bin`, which `PATH` below reaches. `P` = `<root>/p1`, made with `init_at`, holding `.shipcraft.toml` (`fixtures/shipcraft.toml`), `.shipcraft/briefs/red.md` (`fixtures/brief-red.md`), `.shipcraft/briefs/green.md` (`fixtures/brief-green.md`), `README.md` = `teh word\n` and `docs/items/item-901-w.md` = `# Item 901: w\n\nArea: a\n`, then `git add --all` and `git commit -m baseline`. `Q` = `<root>/queues/q.toml` = `[projects.p1]\npath = <the JSON string of P>\n[queue]\nnow = ["p1 901"]\n[run]\nflags = <the JSON array of the case's flags>\n`. `D` = `<root>/queues/q.toml.orq`. The command is `clean_command(BIN, <root>/queues)` with `PATH` = `<root>/bin:/usr/bin:/bin`, `TMPDIR` = `<root>/tmp`, and `ORQ_SESSION` and the seven `GH_*`/`GITHUB_*` variables of `queue.rs`'s `command` (`crates/orq-cli/tests/queue.rs:95-123`) removed, run with `output()`.

5. `orq_queue_passes_merge_wait_to_its_child_as_written`. Flags `["--merge-wait=060"]`. `orq queue <Q>`:
   - exits 0 with empty stderr; stdout is three lines: the first starts with `orq queue: started p1 901 (fresh), pid `, the second with `orq queue: p1 901 ended with exit 1, pid `, and the third is exactly `orq queue: done: no child runs, no item lock is held, and nothing in Now can start that this orq queue has not started already; orq status <Q> says why the others wait` (`queue.rs`'s `idle()`, `crates/orq-cli/tests/queue.rs:149-154`, as its case 22 asserts at 494);
   - the first line of `D/logs/p1-901.log` is exactly `orq queue: starting <canonical BIN> run <P> 901 --worktree --queue=<Q> --merge-wait=060`;
   - the log does not contain `orq: usage:`, and its last line ends with `ended with exit 1`;
   - `<root>/shipcraft.calls` exists: the child got past its flag check and reached `shipcraft`;
   - `<root>/calls` does not exist: no `gh`, `codex` or `claude` ran.
   - Fails at the base: `orq queue` refuses the file and exits 1.
6. `a_bad_merge_wait_refuses_orq_queue_and_a_queue_run_before_any_write`. Flags `["--pack", "--merge-wait=10081"]`. `W` = `orq refused: queue file <Q> is not valid`, ``Why: run.flags has `--merge-wait=10081`; --merge-wait= takes one to five digits, 0 to 10080 minutes, as orq run does``, `Next: fix the queue file and run again`, joined by newlines, and a newline. For each of `queue <Q>` and `run <P> 901 --queue=<Q>`: exit 1, empty stdout, stderr exactly `W`; afterwards `D`, `<root>/shipcraft.calls`, `<root>/calls` and `<P>/.git/orq` do not exist. Fails at the base: today's `FLAGS_WHY` text.

### Locked cases changed in place (`crates/orq-adapter-item-files/tests/queue_file.rs`)

This item's intent changes them; their names stay (item 007 fact 1), as item 050's criteria 16 and 17 changed the same two:

7. AC 11b, `flags_refuse_unknown_missing_values_controls_and_duplicate_names` (444-493):
   - every expected refusal text in its loop reads ``run.flags has `<shown>`; the only flags are --pack and --draft, and --ci-cap=, --review-cap=, --merge-wait= or --notify= with a value`` (line 474);
   - the row `"--merge-wait=5"` (line 459) is replaced by `"--merge-wait"` (the name with no `=`, still refused with that text);
   - after its last check, two more: `check_invalid` of `[run]\nflags = ["--merge-wait=10081"]\n` with ``run.flags has `--merge-wait=10081`; --merge-wait= takes one to five digits, 0 to 10080 minutes, as orq run does``, and `t.read("[run]\nflags = [\"--merge-wait=5\"]\n").unwrap().flags()` equals `["--merge-wait=5"]` (the row moved from refused to accepted).
   - Every other row and check stays. Fails at the base: the text.
8. AC 16, `first_fault_follows_schema_projects_location_limits_flags_then_entries` (681-704): its last expected text (702) reads ``run.flags has `--x`; the only flags are --pack and --draft, and --ci-cap=, --review-cap=, --merge-wait= or --notify= with a value``. Nothing else changes. Fails at the base: the text.

### Locked cases the change could affect

None other changes, and none is expected to fail (fact 3):
- `crates/orq-adapter-item-files/tests/queue_file.rs`' other 28 cases: AC 11a (430-442) still passes `--ci-cap=9` and `--review-cap=x` to the child (open decision (a)); the unknown key `run.merge-wait` (252) is still refused;
- `crates/orq-cli/tests/run_merge_wait.rs`' criterion 15 (301-351): `orq run` keeps its accepted values (`10080`, `060`) and its usage for `10081`, `-1`, `123456` and a second `--merge-wait`; `argv_utf8.rs` (`--merge-wait=` with a non-UTF-8 value, 188) and `run_merge_wait_worktree.rs` (`--merge-wait=0`, 521);
- `crates/orq-cli/tests/queue*.rs`: no queue file there holds `--merge-wait`;
- `crates/orq-core/tests/run_with_limits.rs` and `replay_cap_count.rs`: the merge-timeout texts do not change;
- `item_card.rs`, `item_areas.rs` and `item_shipped_fix.rs`: this file loads, its `Area:` is valid, its card is complete, and it has no `Fixes release:` line (fact 8);
- `closed_streams.rs`: no print macro is added; `orq-arch`'s blueprint case: no crate and no dependency is added.

Which case covers which rule's boundary (red.md's "two cases per rule"):
- the value rule: 1 (accepted, the leading zeros and both ends) and 2 (the control: just past each end, signs, spaces, other digits);
- the queue file's flag: 3 (kept as written, in its place) and 4 (refused: the rule's text, no value, twice), with 7 and 8 for the changed list text;
- the binary: 5 (the child's argv) and 6 (the refusal through `orq queue` and through `orq run --queue`).

## Expected size

6 new test cases (criteria 1 to 6) and 2 locked cases changed in place (criteria 7 and 8): 8, under the caps of 24 and 40. At RED, 7 fail and 1 passes (the control, criterion 2). Each criterion is one case, and none may split.

Product lines (non-test code), as measured in fact 5: `crates/orq-core/src/lib.rs` about 8 added, `crates/orq-cli/src/main.rs` about 1 added and 8 removed, `crates/orq-adapter-item-files/src/queue_file.rs` about 13 added and 3 removed, and 3 changed lines of docs (spec-05, the README, item 024). About 25 product lines added (22 of code, 3 of docs), about 36 at 1.44x, far under the 1,000-line split rule. Tests: about 300 lines, for information only (fact 5's 292, plus the fakes and checks review added to criteria 5 and 6 and the `refused` helper in the item-files fixture, not measured).
