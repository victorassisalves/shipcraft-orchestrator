# Item 068: orq's own files refuse a symlink before the write (0.2 Flow)

Area: journal, agent, slots, queue, cli

Fixes release: shipcraft-orchestrator-v0.2.0

A fix of shipped behavior, and the first later item of item 067 (its Limits, L1). spec-06 point 3 says a write that would land outside spec-04's list, "for example through a symlink, is refused before it happens". Item 067's audit of main found that orq's own files follow symlinks: `orq run` takes its run lock through a symlinked `<D>/orq/run.lock` and empties the file it points to, and opens its journal through a symlinked `<G>/orq` or `journal.jsonl`, creating a file outside the git dir. The session file, the wrong-test report's folder, the pack and readings folders, and the queue folder `<Q>.orq` with its lock, item lock, slot and log files have the same exposure. This item adds one small guard, duplicated in the two adapters that write these files: below a trusted root (a git dir as git prints it, or the queue folder), each folder is checked for a symlink before it is used or made, and each file orq opens there is opened with `O_NOFOLLOW`. A symlinked `<Q>.orq` itself is refused too. The two demonstrated breaches get escape records, which go into `docs/escapes/` before the RED.

Status: draft by Claude for the RED. Victor accepted every recommended default of the environment contract on 2026-12-09 (spec-06; point 3: a write that would land outside the list, for example through a symlink, is refused before it happens), delegated the delivery of the 0.2 items autonomously (item 049's Status), and on 2026-12-11 said to go on autonomously with everything. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the rule. Every write orq makes under a trusted root refuses a symlink on each path part below the root and on the leaf, before the write. The roots: `<G>` and `<D>` as git prints them (git resolves links in them; trusted as given, made when missing, as `create_dir_all` made them), and `<Q>.orq`, which is refused when it is itself a symlink (spec-06 point 5 follows only `<main checkout>.orq`). The leaf is opened with `O_NOFOLLOW`, so a link put on it between the check and the open is refused as well.
- choice 2: one guard, `links.rs`, in `orq-adapter-journal` and the same file in `orq-adapter-agent`. The blueprint lets an adapter depend only on the core (`architecture/blueprint.toml:15-18`), and the core does no file I/O (no `std::fs` in `crates/orq-core/src`), so the two adapters each hold a copy (about 80 lines), each with a header comment naming the other copy's path. The CLI's own check of `<Q>.orq` (`orq run --queue`, `crates/orq-cli/src/main.rs:737-741`) reads the folder with `symlink_metadata` in place of `metadata` and gains one `match` arm for a symlink.
- choice 3: `O_NOFOLLOW` and `ELOOP` come from `libc`, added as a direct dependency of both adapters (`libc = "0.2"`). `libc` 0.2.191 is already in `Cargo.lock` through `signal-hook` (`Cargo.lock:34-37`, 204, 214), so no new crate is downloaded; `Cargo.lock` gains two dependency lines. Reading the constants and passing them to `OpenOptionsExt::custom_flags` needs no `unsafe` (the workspace forbids it, `Cargo.toml:10-11`). Per-OS constants written by hand differ between macOS, Linux on x86-64 and Linux on ARM; `rustix` is not in `Cargo.lock`.
- choice 4: the texts. A new refusal names the symlinked part once, relative to its root: the Why line is the existing detail prefix, then `<part> is a symlink` (`cannot take <D>/orq/run.lock: orq/run.lock is a symlink`). A symlinked queue folder is `<Q>.orq is a symlink`, with the full path, since it is the root itself. The headline and Next lines are today's. The four queue-folder leaves that already refuse a symlink with `cannot take <path>: not a regular file` or `cannot open <path>: not a regular file` (items 025, 027 and 030) keep that text, and the race through `O_NOFOLLOW` gives the same text there. Locked cases pin it for the item lock, the slot and the log (Choices 4); the queue lock's text comes only from its code (`crates/orq-adapter-journal/src/queue_lock.rs:109-111`), kept to match the other three, and criterion 8(b) pins it.
- choice 5: no split. 16 new cases, no locked case changed (fact 6), and about 290 added product lines (283 measured in a scratch fix, fact 8, plus about 6 by reading for `empty_session_file`'s folder check): about 420 at 1.44x, under 1,000.
- choice 6: the `Fixes release:` line names `shipcraft-orchestrator-v0.2.0`. `Journal::open` and `RunLock::acquire` at main 798a231 (`crates/orq-adapter-journal/src/lib.rs:572-582` and 673-684) come whole from e20a338 (#18, item 012), by `git blame`; `git tag --contains e20a338 --sort=v:refname | head -1` prints `shipcraft-orchestrator-v0.2.0`. The other sites shipped later (Audit findings). No `Reported at:` line: the audit gives the date (2026-12-11), not a time of first report.
- choice 7: two escape records, one per demonstrated breach: `A1-item067` (the run lock, the audit's B1) and `A2-item067` (the journal, B2). The id form `A<n>-item<NNN>` is new: a defect found by an audit of main while item `<NNN>` was drafted, `<n>` the record's number among that audit's records. The docs commit adds the sentence to `docs/escapes/README.md`, as item 064 added the POC id sentence. B3 to B6 and C were found by the audit's reading and measured on the pre-fix build by this item's scratch cases (fact 3), with no standalone reproduction script; they are fixed here with no record of their own.
- choice 8: the area line is `journal, agent, slots, queue, cli`, the adapters and the queue folder's files this item changes. No item is in flight: item 067's L6 test-only PR merged as 2447167 (#111); it changed `crates/orq-cli/tests/argv_utf8.rs`, `closed_streams.rs`, `run_file_project.rs`, `fixtures/write_set.rs` and a doc comment in `crates/orq-adapter-git/src/lib.rs`, none of which this item changes. This item's binary cases use `fixtures/write_set.rs` unchanged.
- choice 9: the spec texts that describe the fix (spec-04's "Not yet enforced everywhere" line; spec-06 point 3's "Enforced by" line; a rule for `<file>.orq` under point 5 and its "Enforced by" line; spec-06 criterion 11) go in the GREEN commit, exactly as written under Behavior, as item 067 put spec-04's list in its GREEN: they describe what the fix makes true. The records, their README rows, the README's id sentence and spec-06 point 3's two new "Today:" bullets go in the docs commit before the RED (Process): they describe the defect, and must survive a benchmark revert of the fix.

Open decisions for Victor, raised in the PR (the orchestrating session took them as above):
- (a) choice 1's queue folder: refusing a symlinked `<Q>.orq` stops a queue folder kept on another disk through a link. spec-06 point 5 has no such use for `<Q>.orq` (it names only `<main checkout>.orq`), and the audit found nobody but a person or another process can plant it (`crates/orq-adapter-item-files/src/queue_file.rs:152-166` refuses a queue file inside a project or its `.orq` folder). `orq status` and `orq pending` still read through such a link (L4).
- (b) choice 7's id form `A<n>-item<NNN>`. The audit's own section A means "paths with no list entry", so `A` here reads "audit", not that section; the record says which audit finding it is.
- (c) hard links stay out of this item (L12): a hard link planted at `run.lock`, `journal.jsonl` or `session.json.tmp` passes both the symlink check and `O_NOFOLLOW`. Closing it adds a new refusal (a link count above 1 after the open) that spec-06 point 3's "for example through a symlink" does not name; a later item can add it.

The file is `docs/items/item-068-symlinked-writes.md`, so the branch is `item/068-symlinked-writes`. Run it with plain `orq run` (or a queue entry without `--draft`): `.shipcraft.toml` sets no `green_start = "beside-red"`. Item 067 merged as d60d0a5 and its L6 PR as 2447167, so main is 2447167 or later. Product code is the same at 798a231 and 2447167 apart from a doc comment moved in `crates/orq-adapter-git/src/lib.rs` (net 0 lines), so every line cited at 798a231 holds at 2447167.

Sources:
- AGENTS.md (the `--fix` rule; about 40 new cases; locked tests; format and lint), the cap of 24 the items use beside it (items 038 to 040, 065 to 067), `.shipcraft/briefs/red.md` (two cases per rule; controls are fine) and `green.md`.
- spec-06 point 3 (spec-06:51-72, its "Enforced by" line at 72) and point 5 (spec-06:86-104); spec-04's "What orq writes" (spec-04:69-84, the "Not yet enforced everywhere" line at 84).
- Item 067 (its Audit findings table and Limits L1, item-067-write-set.md:101-107 and 184), item 061 (an escape item's shape; the record in the docs commit before the RED, item-061-origin-symlink.md:19), item 064 (the POC id sentence in the escapes README), items 012 (journal and run lock), 013 (session file), 018 and 050 (packs and readings), 025, 027 and 030 (slot, item lock, queue lock and log files), 037 (the wrong-test report), 060 (a followed `<P>.orq`).
- The audit of main 765ffd7 (item 067's drafting, 2026-12-11), sections B and C, re-verified at 798a231 below.

Code read at 798a231. `git diff --stat 765ffd7 798a231 -- crates/orq-adapter-journal crates/orq-adapter-agent crates/orq-cli/src crates/orq-core/src/queue_loop.rs crates/orq-core/src/queue_source.rs crates/orq-core/src/pr/journaled.rs` touches only `crates/orq-cli/src/pending.rs`, so the audit's lines in those files still hold; each range below was printed at 798a231:
- `crates/orq-adapter-journal/src/lib.rs`: `journal_error` 119-124, `lock_error` 133-138, `Journal::open` 572-598, `release_file` 656-659, `RunLock::acquire` 662-728 and `release` 730-734, `PackStore::keep` 762-798, `probe_run_lock` 830-868, `keep_report` 886-914, `keep_readings` 946-986;
- `crates/orq-adapter-journal/src/queue_lock.rs` 87-161 (`take`), `item_locks.rs` 156-240 (`take`), `slots.rs` 41-76 (`judge`) and 207-274 (`try_take`);
- `crates/orq-adapter-agent/src/lib.rs`: `SessionFile` 545-590 (`prepare` 552-563, `record` 567-584, `discard` 587-589), `empty_session_file` 593-597, its callers 103-105 and 515-517, `prepare`'s caller 428-431; `crates/orq-adapter-agent/src/children.rs` 48-80;
- `crates/orq-cli/src/main.rs`: `queue_refusal`'s folder check 729-750, `orq queue`'s ports 1617-1620;
- `crates/orq-core/src/pr/journaled.rs` (the run lock refusal 78-86, `open_journal`'s refusal 150-158), `crates/orq-core/src/queue_loop.rs` (`log` 401-405, the queue lock refusal 982-991), `crates/orq-core/src/queue_source.rs:33-37` (`<Q>.orq` appended to the canonical queue file).

## Discovery card

- Problem:
  - With `<D>/orq/run.lock` a symlink to a file outside the git dir, `orq run` takes its lock through the link: it writes its holder line over the file's content, and the release empties it. A person's file is destroyed by a run that then refuses for an unrelated reason (A1-item067).
  - With `<G>/orq/journal.jsonl` (or `<G>/orq`) a symlink, `orq run` creates and appends to its journal outside the git dir (A2-item067).
  - The session file, the wrong-test report's folder and its copy on another file system, the pack and readings folders, and the queue folder with its files follow links the same way (Audit findings). A check before an open, where one exists, is followed by an open that still follows a link put there in between.
  - spec-06 point 3 forbids each of these, and spec-04's list says they are "not yet enforced".
- Success signal, with real local git and fake `shipcraft`, `gh`, `codex` and `claude`:
  - `orq run <p> 002` with `<p>/.git/orq/run.lock` a symlink to an outside file refuses with `orq refused: the run lock cannot be taken`, `Why: cannot take <p>/.git/orq/run.lock: orq/run.lock is a symlink` and today's Next line, exit 1; the outside file keeps its bytes.
  - The same with `journal.jsonl` a symlink refuses with the journal's three lines, and nothing is created outside.
  - `orq queue <q> --once` and `orq run <p> 002 --queue=<q>` with `<q>.orq` a symlink refuse with their three lines, and the link's target stays empty.
  - At the adapters, a symlink on any part below the root (for example `orq`, `orq/items`, `orq/items/<id>`, `packs`, `draft`, `wrong-test`, `items`) is refused before anything below it is written; a root given through a link, a link outside the walk and a link at a name orq replaces by a rename still work.
  - `docs/escapes/A1-item067.md` and `A2-item067.md`, their rows, the README's id sentence and spec-06 point 3's two "Today:" bullets exist on main before the RED, with no local path.
- Out of this item:
  - git's writes through linked ref and reflog folders (item 067's Limits, L2);
  - a link put on a folder between orq's check and its use (L1);
  - `<P>.orq` and the temporary folders, which stay followed (spec-04's list; item 067 choice 4);
  - the readers (`orq status`, `orq pending`, the probes), which write nothing (L4);
  - hard links planted at orq's files (L12);
  - the notes repository's tables (the orchestrating session updates them after the merge).
- Process:
  - Before the RED: the orchestrating session commits this file, the two records (`docs/escapes/A1-item067.md`, `docs/escapes/A2-item067.md`), their two README rows, the README's id sentence and spec-06 point 3's two "Today:" bullets, exactly as under Behavior, "Docs before the RED", on main (2447167 or later, not on another session's branch) as one docs commit, after `cargo test -p orq-adapter-item-files --locked` passes with this file in `docs/items/`. Not in the GREEN commit: the benchmark later reverts the fix, and the records must survive that revert (item 061 choice 10). It then checks criterion 17 on that commit.
  - After the merge, a mechanical commit fills each record's `Fix commit:` line with the merge commit's full sha and its `RED commit:` line with the RED commit's full sha from the PR's history, as item 064 did. The README's table does not change then.
  - This item is delivered by `orq run`. orq reads the `Fixes release:` line and runs `shipcraft red --fix --fixes-release shipcraft-orchestrator-v0.2.0` (item 040). If the RED session locks the RED itself, it runs that exact command.
  - No stub is needed: the tests call existing public items and the `orq` binary (Frozen interface). The RED commit holds the three new test files named under Acceptance criteria and the lock, `test: RED for item 068`. The RED changes no existing test file and writes no test that reads `docs/`; if it cannot, it stops and reports. Before `shipcraft red`, the RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`.
  - The GREEN adds `links.rs` to both adapters, changes the sites under Behavior, adds `libc` to both adapters' `Cargo.toml` and lets cargo add the two lines to `Cargo.lock` (one plain `cargo build`; the lint job runs with `--locked`, so the GREEN commits `Cargo.lock`), writes the spec texts under Behavior, "Specs in the GREEN commit", runs `cargo fmt` and clippy, and makes one commit.

## Measured for this item

Checked on 2026-12-11 on macOS (Darwin 27.2.0) with git 2.54.0 (Apple Git-157) and the pinned toolchain, in `git archive` copies of main 798a231 under the session's scratch folder with their own target folders, deleted afterwards. The fixed build is a copy with the guard and the site changes under Behavior, after `cargo fmt`. Nothing ran in the real checkout. No real agent, `shipcraft` or `gh` ran.

1. A1 reproduces at 798a231: the record's script (Behavior) printed exactly its "Observed at the pre-fix sha" block. `orq run` refused at the clean-tree check after taking the run lock, and the outside file went from 24 bytes to 0. On the fixed build the same script printed exactly the "Expected" block.
2. A2 reproduces at 798a231 the same way: the outside `outside.jsonl` was created. On the fixed build the script printed the "Expected" block. The audit's own demonstration linked `<G>/orq` to an outside folder (the journal was created there); criterion 4(a) covers that layout.
3. The audit's B3 to B6 and C hold at 798a231 at the lines in the table below. Measured on the pre-fix build through the scratch cases: a session file emptied through a link put on it during the session (criterion 12), the session's temporary file and `orq` folder followed (11), the pack, readings and wrong-test folders followed (5, 6), and the queue folder followed by the queue lock, the item locks, the slots and the logs (8 to 10, 13, 16).
4. Two first versions of the guard broke three locked cases in all, and Behavior's boundaries come from them: `run_lock_probe.rs`'s `held_run_parses_holder_but_left_and_shared_texts_are_free` and `draft_session_file.rs`'s `draft_writes_green_session_file_and_live_probe_tracks_its_process_group` pass a git dir that does not exist yet, so the root is made when missing; `journal_files.rs`'s `bad_paths_and_newer_schema_refuse_without_changing_existing_journal` passes a regular file as the root and wants `Not a directory`, so each folder below the root is made with `create_dir_all` (not `create_dir`), which keeps git's and the OS's errors as today.
5. Scratch versions of the 16 criteria, written as Acceptance criteria said before review: on the pre-fix build 14 failed and the 2 controls (3 and 7) passed; on the fixed build all 16 passed. Review then added sub-cases 6(b), 8(b) and 12(b) and the write-set snapshot on 14 to 16 (fact 10).
6. With the final guard, the scratch cases included: `orq-adapter-journal`, `orq-adapter-agent` and `orq-arch` passed (168 tests, the blueprint case included: `libc` is an external crate and adapters have no `external` list), and `orq-cli` passed (263 tests). An earlier version of the guard, with the same checks and the full path in place of the relative part in its texts, passed the full workspace suite (`cargo test --workspace --no-fail-fast`): 1,084 passed, 0 failed. `orq-core` is unchanged. So no locked case changes.
7. `cargo fmt` and `cargo clippy --workspace --all-targets -- -D warnings` were clean on the fixed copy, its scratch tests included. That run had no `--locked`; the GREEN runs the `--locked` form of AGENTS.md and `.github/workflows/ci.yml` once `Cargo.lock` has its two lines.
8. Sizes after `cargo fmt`: product code 123 lines added and 49 removed in nine files, plus `links.rs` at 80 lines in each adapter (283 added in all); `Cargo.lock` 2 lines. Tests: `symlinked_writes.rs` 307 lines, `symlinked_session_file.rs` 110, `run_symlinked_writes.rs` 137.
9. `cargo test -p orq-adapter-item-files --locked` passed with this file in a scratch copy's `docs/items/`: its header, its area and its card are read.
10. After review, on a `git archive` copy of main 2447167 (the pre-fix product), with scratch versions of the changed parts only:
    - criterion 6(b) (`green-1.json` an existing folder, so the rename fails with `EISDIR` on one file system and the copy fallback runs): `keep_report` gave `WRONG_TEST_FILE` with `cannot move it to <path>: Is a directory (os error 21)`, the report kept `{}\n`, and `wrong-test` held only `green-1.json`. It passes at the base, as the control half of a case that fails there;
    - criterion 8(b) (`q.toml.orq` a real folder, `queue.lock` a link to an outside file): `cannot take <f>/queue.lock: not a regular file`, and the outside file kept `keep\n`. It passes at the base, the control half of 8;
    - criterion 12(b) (`g/orq` renamed away during the session and replaced by a link to a folder holding `session.json` = `keep\n`): that file was empty after `run` (the scratch check asserted only that, and that `g/orq` was a link; not the exit code). It fails at the base;
    - criteria 14 to 16 under `write_set`'s snapshot: `before` accepted every link (each target is inside the case folder), and `after` failed at the base with `wrote outside spec-04's list: outside.txt` (14), `outside.jsonl` (15), `elsewhere/queue.lock` for `orq queue` and `elsewhere/items, elsewhere/items/p1-002.lock` for `orq run --queue` (16).
    
    The fixed side of these changes (6(b), 8(b), 12(b) and the snapshot on 14 to 16) was not measured: the fixed scratch copy of facts 5 to 8 was deleted before review. 6(b) and 8(b) pass on the fixed build by reading (the part file is removed on the rename's error; `O_NOFOLLOW` on the queue lock maps to today's text), and 12(b) by Behavior's `empty_session_file` row.

## Audit findings, re-verified at 798a231

| Finding | Where at 798a231 | Here |
|---|---|---|
| B1: `RunLock::acquire` makes `<D>/orq` with `create_dir_all` and opens `run.lock` with read, write and create, following a link on either; `release_file` then empties the file (`set_len(0)`) | `crates/orq-adapter-journal/src/lib.rs:673-684`, 656-659 | Fixed; record A1-item067 |
| B2: `Journal::open` makes `<G>/orq` and opens `journal.jsonl` with append and create, following a link on either | `crates/orq-adapter-journal/src/lib.rs:572-582` | Fixed; record A2-item067 |
| B3: `SessionFile::prepare` makes `<D>/orq` and truncates `session.json.tmp` with `File::create`; `empty_session_file` opens `session.json` for writing and empties it; the rename over `session.json` replaces a link and is safe | `crates/orq-adapter-agent/src/lib.rs:552-563`, 593-597 (rename 576) | Fixed |
| B4: `keep_report` makes `orq/items/<id>/wrong-test` with `create_dir_all`; its fallback on another file system (`fs::copy`) follows a link at the destination | `crates/orq-adapter-journal/src/lib.rs:903-910` | Fixed; the copy goes to a part file renamed over the name |
| B5: `keep` and `keep_readings` make their folders with `create_dir_all`; the leaf is safe (`create_new`, then a rename) | `crates/orq-adapter-journal/src/lib.rs:776`, 964 | Fixed |
| B6: `<Q>.orq` is checked with `fs::metadata`, which follows a link, or not at all: the queue lock, the item locks (also `items/`), the slots and the logs land at the link's target | `crates/orq-cli/src/main.rs:733-741`; `crates/orq-adapter-journal/src/queue_lock.rs:95-105`, `item_locks.rs:171-177`, `slots.rs:237-243`; `crates/orq-adapter-agent/src/children.rs:51-60` | Fixed |
| C: the queue folder's lstat-then-open sites open the leaf without `O_NOFOLLOW` | `crates/orq-adapter-journal/src/queue_lock.rs:110-123`, `item_locks.rs:181-193`, `slots.rs:45-57`; `crates/orq-adapter-agent/src/children.rs:64-75` | Fixed for the leaf; the folders stay check-then-use (L1) |
| B7: a symlinked `<P>.orq` is followed on purpose | `crates/orq-adapter-git/src/lib.rs:761-772` (`resolve`, item 060) | Unchanged (spec-06 point 5) |

## Choices

1. The rule and its roots (Status choice 1).
   - spec-06 point 3 forbids the write "through a symlink" before it happens. orq's own files live under three roots it does not build itself: `<G>` and `<D>`, which git prints (`rev_parse_dir`, `crates/orq-adapter-git/src/lib.rs:557-582`, and `VcsDirs` 585-590; a draft's session dir from `git_dir_at`, 1170-1174, called at `crates/orq-core/src/draft.rs:321`): absolute and resolved by git (a checkout reached through a link prints its real git dir, measured with git 2.54.0, and spec-06:98 says so), and `<Q>.orq`, appended to the canonical queue file (`crates/orq-core/src/queue_source.rs:33-37`; `crates/orq-adapter-item-files/src/queue_file.rs:75`).
   - A git dir is trusted as given: a project or worktree reached through a link already works (spec-06 point 5, "A project path given through a symlink already works"), and a separate git dir may be a link a person made. Below it, `orq/` and everything orq makes there are orq's own, so no link belongs there.
   - `<Q>.orq` is orq's own folder: nothing in spec-05 or spec-06 follows a link there, and spec-06 point 5 names only `<main checkout>.orq`. So the folder itself is refused when it is a symlink (open decision (a)).
2. Where the check runs (Status choice 2).
   - Each part below the root is read with `symlink_metadata` before it is made or used, made with `create_dir_all` when missing, and read again, so a link is refused before anything below it is touched, and a link made by someone else in the moment of the make is caught when it is already there. A link put on a folder after that read is not (L1): closing it needs `openat` from a folder handle, which `std` does not offer without `unsafe`.
   - The leaf is read the same way, then opened with `O_NOFOLLOW`. `ELOOP` from the open means a link appeared in between, and is refused with the same text.
   - The core does no file I/O, and an adapter may depend only on the core, so the guard is one file copied into the two adapters. Its text says so.
3. The texts (Status choice 4). The core already turns each adapter error into a three-line refusal (`crates/orq-core/src/pr/journaled.rs:78-86` for the run lock, 150-158 for the journal; `crates/orq-core/src/queue_loop.rs:982-991` for the queue lock; `crates/orq-cli/src/main.rs:744-751` for `--queue`). The headline and Next lines stay; only the Why line is new. A relative part names the link once: the detail's prefix already shows the full path.
4. Existing texts that stay.
   - A symlinked leaf of the queue lock, an item lock, a slot or a log already gives `cannot take <path>: not a regular file` or `cannot open <path>: not a regular file`. Locked cases pin it for the item lock, the slot and the log (`crates/orq-adapter-journal/tests/item_lock_files.rs:410-430`, `crates/orq-adapter-journal/tests/slot_files.rs:587-616`, `crates/orq-adapter-agent/tests/children.rs:233-241`). No locked case pins it for the queue lock: `crates/orq-adapter-journal/tests/queue_lock.rs:100-107` puts a folder at the leaf, not a link, and the text comes from `crates/orq-adapter-journal/src/queue_lock.rs:109-111`. The queue lock keeps it to match the other three, and criterion 8(b) pins it. `ELOOP` there maps to the same text.
   - A symlinked `logs` folder already gives `<logs> is not a folder` (`crates/orq-adapter-agent/src/children.rs:57-60`). It stays.
   - A root that is a regular file keeps git's or the OS's error (`crates/orq-adapter-journal/tests/journal_files.rs:295-304`).
5. The wrong-test copy (B4). The fallback runs on any `rename` error while the report still exists, not only `EXDEV` (`crates/orq-adapter-journal/src/lib.rs:904-909`). On another file system `rename` fails with `EXDEV`, and today's `fs::copy` writes through a link at the destination. The copy now goes into a part file opened with `create_new` (which never follows a link), then is renamed over `green-<k>.json`, as packs are (item 018). So a link at the destination is replaced on both paths and never followed, and the source is opened with `O_NOFOLLOW`. One file system reaches the fallback when `green-<k>.json` is a folder (`rename` fails with `EISDIR`), and criterion 6(b) uses that to check that the part file is removed and the report kept (fact 10). The `EXDEV` trigger itself has no case (L2).
   - The two paths treat a symlinked `orq-wrong-test.json` in the checkout differently: `rename` moves the link itself into `wrong-test/` (as today; nothing is read or written through it), while the copy path refuses it with `orq-wrong-test.json is a symlink`. Both write nothing outside the list (L2).
6. No new port, no core change: every site already returns `ToolError::Failed`, which the core prints.

## Behavior

### The guard (`links.rs`, private, in `orq-adapter-journal` and `orq-adapter-agent`)

One file, the same in both crates, declared `mod links;`. Its names and how its code is written are free; this item calls its parts `folders`, `open` and `real_root`.

1. `folders(root, below)`: for each part of the relative path `below`, in order (`orq`, then `orq/items`, …): when `root/<part>` is a symlink, the error names `<part>` (relative, `/` between names); otherwise `create_dir_all(root/<part>)` (its error is the error, unchanged; this also makes a missing root), then the symlink check again. Returns `root/below`.
2. `open(options, root, leaf)`: when `root/<leaf>` is a symlink (dangling or not), the error names `<leaf>`; otherwise opens it with `options` and `custom_flags(libc::O_NOFOLLOW)`; an open error with `raw_os_error() == Some(libc::ELOOP)` names `<leaf>` too; any other error is the error, unchanged.
3. `real_root(root)`: when `root` is a symlink, the detail `<root> is a symlink` (the full path, `Display`); a `symlink_metadata` error other than `NotFound` gives `cannot read <root>: <error>`; otherwise nothing.
4. A symlink error turns into the detail `<prefix>: <part> is a symlink`, and any other error into `<prefix>: <error>`, where `<prefix>` is the site's existing prefix (below).

### The sites

| Site | Root, folders below it, leaf | Detail of a refused symlink |
|---|---|---|
| `RunLock::acquire` (journal) | `<D>`; `orq`; `orq/run.lock`, read, write, create, no truncate | `cannot take <D>/orq/run.lock: orq is a symlink`, or `…: orq/run.lock is a symlink` (`what: "run lock"`) |
| `Journal::open` (journal) | `<G>`; `orq`; `orq/journal.jsonl`, read, append, create | `cannot open <G>/orq/journal.jsonl: <part> is a symlink` (`what: "journal"`) |
| `PackStore::keep` (journal) | `<G>`; `orq/items/<id>/packs`; the part file as today | `cannot write <path>: <part> is a symlink` (`what: "pack"`) |
| `ReadingsStore::keep_readings` (journal) | `<G>`; `orq/items/<id>/draft`; the part file as today | `cannot write <path>: <part> is a symlink` (`what: READINGS_FILE`) |
| `WrongTestStore::keep_report` (journal) | `<G>`; `orq/items/<id>/wrong-test`; the rename as today; on its failure with the report still there, the report opened read-only through `open` from the checkout root, copied into `.green-<k>.json.<pid>.part` (`create_new`, a part file left by an earlier signal removed first), synced, renamed over `green-<k>.json`, then the report removed; on an error the part file is removed | `cannot move it to <path>: <part> is a symlink` (`what: WRONG_TEST_FILE`; `<part>` may be `orq-wrong-test.json`) |
| `SessionFile::prepare` (agent) | `<D>`; `orq`; `orq/session.json.tmp`, write, create, truncate | `cannot write <D>/orq/session.json: <part> is a symlink` (`what: "session file"`); no process starts |
| `empty_session_file` (agent) | `<D>` (the path's folder's folder); `orq` read with `symlink_metadata` right before the open (checked, never made); `orq/session.json`, write, through `open` | none: a link on `orq` or on `session.json`, like every other error, is ignored as today, and nothing is written through it |
| `QueueLock::take` (journal) | `real_root(<Q>.orq)` after the `DirBuilder` make and before today's `metadata` check; the leaf open gains `O_NOFOLLOW` | `<Q>.orq is a symlink` (`what: "queue lock"`); the leaf keeps `cannot take <path>: not a regular file`, `ELOOP` included |
| `ItemLocks::take` (journal) | `real_root(<Q>.orq)` before the `items` make, `real_root(<Q>.orq/items)` after it; the leaf open gains `O_NOFOLLOW` | `<Q>.orq is a symlink` or `<Q>.orq/items is a symlink` (`what: "item lock"`); the leaf as above |
| `Slots::try_take` (journal) | `real_root(<Q>.orq)` after its make; the leaf open in `judge` gains `O_NOFOLLOW` | `<Q>.orq is a symlink` (`what: "slot"`); the leaf as above |
| `Children::spawn` (agent) | `real_root` of the log folder's parent (`<Q>.orq`) before the `logs` make; the log open gains `O_NOFOLLOW` | `<Q>.orq is a symlink` (`what: "child"`); `logs` and the log keep their texts |
| `queue_refusal` (CLI, `orq run --queue`) | `symlink_metadata` in place of `metadata` on `<Q>.orq` (`crates/orq-cli/src/main.rs:737`), and a new arm before the folder arm: a symlink gives the Why below; the folder, other and error arms keep their texts | Why `<Q>.orq is a symlink`, in today's refusal (below) |

Nothing else changes: the probes and readers, the part files' `create_new`, the renames, the holder texts, and every other error text.

### What the person sees (core unchanged)

```text
orq refused: the run lock cannot be taken
Why: cannot take <D>/orq/run.lock: orq/run.lock is a symlink
Next: fix what the Why line says (orq keeps its run lock in the checkout's git dir), then run orq run again
```

```text
orq refused: the attempt journal cannot be opened
Why: cannot open <G>/orq/journal.jsonl: orq/journal.jsonl is a symlink
Next: fix what the Why line says (orq keeps its attempt journal in the repository's git common dir), then run orq run again
```

```text
orq refused: the queue lock of <Q> cannot be taken
Why: queue lock failed: <Q>.orq is a symlink
Next: fix what the Why line says (orq keeps its queue lock and its logs in <Q>.orq), then run orq queue again
```

```text
orq refused: queue folder <Q>.orq cannot be used
Why: <Q>.orq is a symlink
Next: make <Q>.orq a folder orq can write, or run orq run without --queue
```

With `orq` in place of `orq/run.lock` (or `orq/journal.jsonl`) when the folder is the link. A session file refused at a session start reaches the person through the core's existing port refusal (`session file failed`, with this Why). There is no override: the person replaces the link with a real folder or file, and runs again.

### Specs in the GREEN commit

Line numbers below are as on main 2447167, before the docs commit; that commit adds two lines after spec-06:70, so the GREEN finds spec-06's :72, :98, :100 and :171 two lines lower.

1. `docs/specs/spec-04-cli.md`, "What orq writes": the line that starts `- Not yet enforced everywhere:` (spec-04:84) is replaced by exactly:

```text
- A write through a symlink on these paths is refused before it happens: for the base refs (item 061), an existing worktree folder (item 017), and orq's own files (item 068). For orq's own files, that is each folder orq makes or uses below `<G>` and `<D>`, as git prints them (git resolves links in them), and `<Q>.orq` itself with its `items/` and `logs/` folders. The files orq opens in place there (the journal, the run lock, `session.json.tmp`, the queue lock, item locks, slot files and logs) are opened with `O_NOFOLLOW`, so a link put on one between orq's check and its open is refused too; a link put on a folder in that moment is not (item 068's Limits). `session.json` is emptied at a session's end through `O_NOFOLLOW` as well, and a link there or on its folder is left as it is. A pack, a reading, `session.json` and a kept wrong-test report are renamed over their name (a pack, a reading, and a report the rename could not move, through a new part file), which replaces a link there and never follows it (items 013, 018, 037, 050 and 068). `<P>.orq` and the temporary folders are followed, as above. git's own writes through linked ref and reflog folders are a later item (item 067's Limits, L2).
```

2. `docs/specs/spec-06-environment-contract.md`, point 3: in the line that starts `Enforced by: item 067 adds the list` (spec-06:72), two sentences change. The sentence

```text
A write through a symlink is refused before it happens only on some of the list's paths (spec-04's list says which); item 067's Limits name the later items for the others.
```

is replaced by exactly

```text
A write through a symlink is refused before it happens on the base refs (item 061) and on orq's own files under the git dirs and the queue folder (item 068); git's writes through linked ref and reflog folders stay a later item (item 067's Limits, L2).
```

and the sentence

```text
The two breaches are fixed by item 061 (E7) and item 058 (E4).
```

is replaced by exactly

```text
The four breaches are fixed by item 061 (E7), item 058 (E4) and item 068 (A1-item067, A2-item067).
```

Nothing else on that line changes. (The two "Today:" bullets that make the breaches four are in the docs commit before the RED.)

3. The same file, point 5: right after the line `A project path given through a symlink already works, because git returns resolved paths.` (spec-06:98), and before `Today:` (spec-06:100), a blank line and:

```text
Rule for `<file>.orq`:
- orq refuses a symlinked queue folder `<file>.orq`, wherever it points, before any write; only `<main checkout>.orq` is followed (item 068).
```

and the line

```text
Enforced by: item 061 (E7) for the base refusal, and item 060 (E6) for `<project>.orq`.
```

becomes exactly

```text
Enforced by: item 061 (E7) for the base refusal, item 060 (E6) for `<project>.orq`, and item 068 for `<file>.orq`.
```

4. The same file, "Acceptance criteria": after criterion 10 (spec-06:171), this line:

```text
11. A symlinked `<D>/orq/run.lock`, `<G>/orq/journal.jsonl` or `<queue file>.orq`: orq refuses before the write, and criterion 10's snapshot shows no write outside the list (item 068).
```

### Docs before the RED (in the docs commit on main)

By the orchestrating session, in the commit that adds this file (Process):

1. `docs/escapes/README.md`: at the end of line 7 (the paragraph whose last sentence is the POC id sentence, ending with `none (found on main)` in backticks and a period), after one space, this sentence:

```text
A defect found by an audit of main while an item was drafted has the id `A<n>-item<NNN>`, with `<NNN>` that item's number and `<n>` the record's number among that audit's records; its Probe sha is the main the audit read, and its PR final sha is `none (found on main)`.
```

2. The same file: these two rows added as the last rows of its table, after every row already there, in this order. No other line changes.

```text
| [A1-item067](A1-item067.md): `orq run` takes its run lock through a symlinked `run.lock` and empties the file it points to | 798a231c513b | 765ffd7fb832 (item 067's audit, on main) | none (found on main) | data_or_access | shipcraft-orchestrator-v0.2.0 | item 068 |
| [A2-item067](A2-item067.md): `orq run` opens its journal through a symlinked `journal.jsonl` and creates the file outside the git dir | 798a231c513b | 765ffd7fb832 (item 067's audit, on main) | none (found on main) | data_or_access | shipcraft-orchestrator-v0.2.0 | item 068 |
```

3. `docs/specs/spec-06-environment-contract.md`, point 3: right after the line `- A relative program path or PATH entry runs a program from the session worktree (pr10-ab0a0a741908-F1).` (spec-06:70), these two lines, with no blank line between:

```text
- `orq run` takes its run lock through a symlinked `<D>/orq/run.lock` and empties the file it points to (A1-item067).
- `orq run` opens its journal through a symlinked `<G>/orq/journal.jsonl` or `<G>/orq` and creates the file outside the git dir (A2-item067).
```

No other spec line changes in this commit; the rest of the spec texts go in the GREEN (Specs in the GREEN commit).

4. `docs/escapes/A1-item067.md` and `docs/escapes/A2-item067.md`: exactly the records below, each between its outer four-backtick fences, without the fences.

The GREEN changes nothing under `docs/escapes/`.

`docs/escapes/A1-item067.md`:

````markdown
# A1-item067: `orq run` takes its run lock through a symlinked `run.lock` and empties the file it points to

- Found by: the write-set audit of main 765ffd7fb8321d2551ddc59704d9dfcb38eb76d7, run while item 067 was drafted (2026-12-11), as its finding B1. A scratch build of that main demonstrated it.
- Pre-fix sha: 798a231c513ba45dd0e1513537c763b29590004c (main; the script below printed the "Observed" block there on 2026-12-11).
- Shipped in: shipcraft-orchestrator-v0.2.0 (`orq run`'s run lock, item 012, PR #18, squashed as e20a338).
- Fixed by: item 068 (`docs/items/item-068-symlinked-writes.md`).
- Fix commit: pending.
- RED commit: pending.
- Severity: data_or_access. A file outside the git dir loses its content.
- Class: environment (a filesystem symlink in the git dir).

## Rule

spec-06, point 3: orq writes nothing outside spec-04's list, and "A write that would land outside the list, for example through a symlink, is refused before it happens." spec-04's list holds `<D>/orq/run.lock`, not the file a link there points to.

## Reproduction

Build `orq` at the pre-fix sha in a separate folder. From a clone of this repository, run `mkdir <tmp>/pre && git archive 798a231c513ba45dd0e1513537c763b29590004c | tar -x -C <tmp>/pre`, then in `<tmp>/pre` run `CARGO_TARGET_DIR=<tmp>/target cargo build --locked -p orq-cli`. This writes nothing in your checkout or its target folder. The toolchain is the one `rust-toolchain.toml` pins (1.99.1). The first build needs crates.io; with the registry already cached, add `--offline`.

Then run this script with the binary's path (`<tmp>/target/debug/orq`), absolute or relative to the folder you run it from. It needs git and a POSIX shell, and uses fake `shipcraft`, `gh`, `codex` and `claude`; no agent starts, since orq refuses at its clean-tree check.

```sh
#!/bin/sh
# Usage: repro.sh <path to a built orq binary, absolute or relative to the current folder>
ORQ=${1:?usage: repro.sh <orq binary>}
case $ORQ in /*) ;; *) ORQ=$(pwd)/$ORQ ;; esac
[ -x "$ORQ" ] || { echo "repro: $ORQ is not an executable orq binary" >&2; exit 2; }
GITDIR=$(dirname "$(command -v git)") || exit 1
T=$(mktemp -d); T=$(cd "$T" && pwd -P); cd "$T" || exit 1
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1 LC_ALL=C; unset ORQ_SESSION
g() { git -c user.name=t -c user.email=t@example.invalid -c commit.gpgsign=false "$@"; }
mkdir -p bin p1/docs/items p1/.shipcraft/briefs
# Fake tools: shipcraft answers status with no open lock; the agents and gh exit 97.
printf '#!/bin/sh\n[ "$1" = status ] && printf "shipcraft: branch main\\nshipcraft: open locks: none\\n"\nexit 0\n' > bin/shipcraft
for n in gh codex claude; do printf '#!/bin/sh\nexit 97\n' > bin/$n; done; chmod 755 bin/*
printf '[roles]\nred = "codex"\ngreen = "claude"\n' > p1/.shipcraft.toml
printf '# RED\n' > p1/.shipcraft/briefs/red.md; printf '# GREEN\n' > p1/.shipcraft/briefs/green.md
printf '# Item 901: w\n\n## Frozen interface\n\nNone.\n' > p1/docs/items/item-901-w.md
g init -q -b main p1; g -C p1 add -A; g -C p1 commit -q -m baseline
printf 'n\n' > p1/notes.txt   # an untracked file: orq refuses at the clean-tree check
# The run lock is a symlink to a file outside the repository.
printf 'a file orq does not own\n' > outside.txt
mkdir p1/.git/orq; ln -s ../../../outside.txt p1/.git/orq/run.lock
echo "outside before: $(wc -c < outside.txt | tr -d ' ') bytes"
PATH="$T/bin:$GITDIR:/usr/bin:/bin" HOME="$T" "$ORQ" run "$T/p1" 901 > out 2>&1
echo "exit: $?"; sed -e "s|$T|<tmp>|g" out
echo "outside after:  $(wc -c < outside.txt | tr -d ' ') bytes"
cd / && rm -rf "$T"
```

## Observed at the pre-fix sha

```text
outside before: 24 bytes
exit: 1
orq refused: the working tree has changes
Why: orq commits every change the RED session leaves, so the tree must be clean before it starts (1 changed path(s), the first notes.txt)
Next: commit the changes (the item file included) or stash them on main, then run again
outside after:  0 bytes
```

The run took its lock through the link (the holder line replaced the file's content), then refused for the untracked file and released the lock, which empties the file.

## Expected

The run lock is refused before any write, and the outside file keeps its bytes:

```text
outside before: 24 bytes
exit: 1
orq refused: the run lock cannot be taken
Why: cannot take <tmp>/p1/.git/orq/run.lock: orq/run.lock is a symlink
Next: fix what the Why line says (orq keeps its run lock in the checkout's git dir), then run orq run again
outside after:  24 bytes
```

## Root cause

`crates/orq-adapter-journal/src/lib.rs` at the pre-fix sha: `RunLock::acquire` (lines 662 to 728) makes `<git dir>/orq` with `fs::create_dir_all` and opens `orq/run.lock` with read, write and create (673 to 684), with no check for a symlink on either, so the open follows a link. It then writes the holder line with `set_len(0)` and `write_all` (719 to 721), and `release_file` (656 to 659) empties the file with `set_len(0)` when the run ends. Only the read-only probe (830 to 868) checks for a symlink.

## Fix

Below the git dir, as git prints it, each folder orq makes or uses is checked for a symlink before it is used, and `run.lock` is opened with `O_NOFOLLOW`; a symlink there is refused with `cannot take <path>: <part> is a symlink`, where `<part>` is `orq` or `orq/run.lock`. The same guard covers the journal (A2-item067), the session file, the wrong-test report, packs, readings, and the queue folder `<file>.orq` with its files.

The tests are in `crates/orq-adapter-journal/tests/symlinked_writes.rs`, `crates/orq-adapter-agent/tests/symlinked_session_file.rs` and `crates/orq-cli/tests/run_symlinked_writes.rs`.

## Reverting for a benchmark

On a copy of the repository, put back `fs::create_dir_all` and the plain open in `RunLock::acquire` (or build the pre-fix sha directly). Then `run_lock_refuses_a_symlinked_leaf_and_never_touches_its_target` and `run_lock_refuses_a_symlinked_orq_folder` in `symlinked_writes.rs`, and `symlinked_run_lock_refuses_the_run_and_keeps_the_outside_file` in `run_symlinked_writes.rs`, fail, and the reproduction prints the observed text again. `a_git_dir_given_through_a_symlink_is_trusted` is a control and still passes.
````

`docs/escapes/A2-item067.md`:

````markdown
# A2-item067: `orq run` opens its journal through a symlinked `journal.jsonl` and creates the file outside the git dir

- Found by: the write-set audit of main 765ffd7fb8321d2551ddc59704d9dfcb38eb76d7, run while item 067 was drafted (2026-12-11), as its finding B2. A scratch build of that main demonstrated it with `<common git dir>/orq` a symlink to an outside folder; the script below links the journal file itself.
- Pre-fix sha: 798a231c513ba45dd0e1513537c763b29590004c (main; the script below printed the "Observed" block there on 2026-12-11).
- Shipped in: shipcraft-orchestrator-v0.2.0 (`orq run`'s attempt journal, item 012, PR #18, squashed as e20a338).
- Fixed by: item 068 (`docs/items/item-068-symlinked-writes.md`).
- Fix commit: pending.
- RED commit: pending.
- Severity: data_or_access. orq creates, and later appends to, a file outside the git dir.
- Class: environment (a filesystem symlink in the git dir).

## Rule

spec-06, point 3: orq writes nothing outside spec-04's list, and "A write that would land outside the list, for example through a symlink, is refused before it happens." spec-04's list holds `<G>/orq/journal.jsonl`, not the path a link there points to.

## Reproduction

Build `orq` at the pre-fix sha in a separate folder. From a clone of this repository, run `mkdir <tmp>/pre && git archive 798a231c513ba45dd0e1513537c763b29590004c | tar -x -C <tmp>/pre`, then in `<tmp>/pre` run `CARGO_TARGET_DIR=<tmp>/target cargo build --locked -p orq-cli`. This writes nothing in your checkout or its target folder. The toolchain is the one `rust-toolchain.toml` pins (1.99.1). The first build needs crates.io; with the registry already cached, add `--offline`.

Then run this script with the binary's path (`<tmp>/target/debug/orq`), absolute or relative to the folder you run it from. It needs git and a POSIX shell, and uses fake `shipcraft`, `gh`, `codex` and `claude`; no agent starts, since orq refuses at its clean-tree check.

```sh
#!/bin/sh
# Usage: repro.sh <path to a built orq binary, absolute or relative to the current folder>
ORQ=${1:?usage: repro.sh <orq binary>}
case $ORQ in /*) ;; *) ORQ=$(pwd)/$ORQ ;; esac
[ -x "$ORQ" ] || { echo "repro: $ORQ is not an executable orq binary" >&2; exit 2; }
GITDIR=$(dirname "$(command -v git)") || exit 1
T=$(mktemp -d); T=$(cd "$T" && pwd -P); cd "$T" || exit 1
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1 LC_ALL=C; unset ORQ_SESSION
g() { git -c user.name=t -c user.email=t@example.invalid -c commit.gpgsign=false "$@"; }
mkdir -p bin p1/docs/items p1/.shipcraft/briefs
# Fake tools: shipcraft answers status with no open lock; the agents and gh exit 97.
printf '#!/bin/sh\n[ "$1" = status ] && printf "shipcraft: branch main\\nshipcraft: open locks: none\\n"\nexit 0\n' > bin/shipcraft
for n in gh codex claude; do printf '#!/bin/sh\nexit 97\n' > bin/$n; done; chmod 755 bin/*
printf '[roles]\nred = "codex"\ngreen = "claude"\n' > p1/.shipcraft.toml
printf '# RED\n' > p1/.shipcraft/briefs/red.md; printf '# GREEN\n' > p1/.shipcraft/briefs/green.md
printf '# Item 901: w\n\n## Frozen interface\n\nNone.\n' > p1/docs/items/item-901-w.md
g init -q -b main p1; g -C p1 add -A; g -C p1 commit -q -m baseline
printf 'n\n' > p1/notes.txt   # an untracked file: orq refuses at the clean-tree check
# The journal is a symlink to a path outside the repository, where no file exists yet.
mkdir p1/.git/orq; ln -s ../../../outside.jsonl p1/.git/orq/journal.jsonl
show() { if [ -e outside.jsonl ]; then echo "outside.jsonl $1: exists"; else echo "outside.jsonl $1: missing"; fi; }
show before
PATH="$T/bin:$GITDIR:/usr/bin:/bin" HOME="$T" "$ORQ" run "$T/p1" 901 > out 2>&1
echo "exit: $?"; sed -e "s|$T|<tmp>|g" out
show after
cd / && rm -rf "$T"
```

## Observed at the pre-fix sha

```text
outside.jsonl before: missing
exit: 1
orq refused: the working tree has changes
Why: orq commits every change the RED session leaves, so the tree must be clean before it starts (1 changed path(s), the first notes.txt)
Next: commit the changes (the item file included) or stash them on main, then run again
outside.jsonl after: exists
```

The run opened its journal through the link before its clean-tree check, which created the file outside the repository. A run that goes on appends its rows there.

## Expected

The journal is refused before any write, and nothing is created outside:

```text
outside.jsonl before: missing
exit: 1
orq refused: the attempt journal cannot be opened
Why: cannot open <tmp>/p1/.git/orq/journal.jsonl: orq/journal.jsonl is a symlink
Next: fix what the Why line says (orq keeps its attempt journal in the repository's git common dir), then run orq run again
outside.jsonl after: missing
```

## Root cause

`crates/orq-adapter-journal/src/lib.rs` at the pre-fix sha: `Journal::open` (lines 572 to 598) makes `<common git dir>/orq` with `fs::create_dir_all` and opens `orq/journal.jsonl` with read, append and create (577 to 582), with no check for a symlink on either, so the open follows a link and creates its target. Every later row is appended through the same open file.

## Fix

Below the common git dir, as git prints it, each folder orq makes or uses is checked for a symlink before it is used, and `journal.jsonl` is opened with `O_NOFOLLOW`; a symlink there is refused with `cannot open <path>: <part> is a symlink`, where `<part>` is `orq` or `orq/journal.jsonl`. The same guard covers the run lock (A1-item067) and orq's other files under the git dirs and the queue folder.

The tests are in `crates/orq-adapter-journal/tests/symlinked_writes.rs`, `crates/orq-adapter-agent/tests/symlinked_session_file.rs` and `crates/orq-cli/tests/run_symlinked_writes.rs`.

## Reverting for a benchmark

On a copy of the repository, put back `fs::create_dir_all` and the plain open in `Journal::open` (or build the pre-fix sha directly). Then `journal_refuses_a_symlinked_orq_folder_or_leaf` in `symlinked_writes.rs` and `symlinked_journal_refuses_the_run_and_creates_nothing_outside` in `run_symlinked_writes.rs` fail, and the reproduction prints the observed text again.
````

## Limits and open points for later items (not tested here)

- L1: a link put on a folder below a root, or on `<Q>.orq` itself, after orq's check and before its write is not caught. Each folder is checked before and after it is made, `empty_session_file` checks `orq` again right before its open, and each file orq opens is opened with `O_NOFOLLOW`, but the walk itself is check-then-use. `SessionFile::record`'s rename over `session.json` (`crates/orq-adapter-agent/src/lib.rs:576`), right after the spawn, also stays a true race on a relinked `orq`. Closing these needs `openat`, `mkdirat` and `renameat` from a folder handle; `std` has no safe form, and the workspace forbids `unsafe` (`Cargo.toml:10-11`). Who can plant such a link: an agent session for the git dirs (subject to its sandbox); only a person or another process for `<Q>.orq` (item 067's audit, "Who can plant the link").
- L2: no deterministic case tells a check before the open from `O_NOFOLLOW` (the race needs a link swapped in between), and no case makes `rename` fail with `EXDEV` (that needs a second file system). Criterion 6(b) reaches the copy fallback on one file system through `EISDIR` and checks that the part file is removed and the report kept; the reviewer checks by reading that every leaf open in the table under Behavior passes `O_NOFOLLOW` and maps `ELOOP` as written, and that the copy goes to a `create_new` part file renamed over the name. A symlinked `orq-wrong-test.json` in the checkout is moved as a link by `rename` (as today) but refused by the copy path (Choices 5); neither reads or writes through it.
- L3: spec-06 point 6 (spec-06:114-122) gives each path outcome one refusal template, filled per site as items touch them. A symlink now gets three texts: `is a symlink` (the new refusals), `not a regular file` (the four queue-folder leaves, Choices 4) and `is not a folder` (a symlinked `logs` folder). Unifying them changes locked cases; the item that moves these sites to point 6's helper can do it.
- L4: the readers are unchanged: `orq status`, `orq pending` and the probes (`probe_run_lock`, item lock and slot probes, `kept_report`) still read through a symlinked `<Q>.orq` or `orq/` folder, and write nothing (items 028, 053 and 038). So `orq status` can show a queue that `orq queue` now refuses (open decision (a)).
- L5: the session file's rename over `session.json` and the part files' renames over their names already replace a link and never follow it; they do not change. `empty_session_file` now ignores a link on `orq` or on `session.json` as it ignores every other error, so a session file, or its folder, replaced by a link during the session is left as it is, not emptied (criterion 12).
- L6: git's own writes through linked ref and reflog folders (`refs/heads/item`, `logs/refs/...`, `<G>/worktrees`) stay item 067's L2, and git's detached maintenance item 067's L3.
- L7: `<P>.orq` stays followed (spec-06 point 5, item 060), and so do the temporary folders (spec-04's list).
- L8: git prints `<G>` and `<D>` resolved (`crates/orq-adapter-git/src/lib.rs:557-590` and 1170-1174; spec-06:98), so a link at or above the root, such as a linked checkout, a linked `<G>/worktrees/item-<id>` or a worktree `.git` file whose `gitdir:` line someone rewrote, is resolved away by git and trusted: orq's files land wherever git points. That is git's own area, item 067's L2. A separate git dir is trusted as given (criterion 3). A person who links `<G>/orq` to keep orq's files on another disk now gets a refusal; there is no setting for that.
- L9: files this item shares with other work: `crates/orq-adapter-journal/src/lib.rs`, `crates/orq-adapter-agent/src/lib.rs` and `crates/orq-cli/src/main.rs` are large shared files. No item is in flight (item 067's L6 PR merged as 2447167 and changed none of them). If another item edits the same functions first, the second to merge rebases before its PR as a mechanical change and runs this item's three test files.
- L10: the `ELOOP` mapping and every case were measured on macOS only; Linux returns `ELOOP` for `O_NOFOLLOW` on a symlink too (`open(2)`), not measured here. CI runs the cases on `ubuntu-latest` (`.github/workflows/ci.yml:19` and 34), which checks the Linux mapping.
- L11: live check: none needed. The cases run the real adapters and the real binary against real local folders and repositories with fake outside programs.
- L12: hard links (open decision (c)). A hard link planted at `<D>/orq/run.lock`, `<G>/orq/journal.jsonl` or `<D>/orq/session.json.tmp` (same file system, write access to the `orq` folder) passes the symlink check and `O_NOFOLLOW`, and the run lock then writes and empties the linked file, A1-item067's harm. A later item can refuse a link count above 1 after the open (`MetadataExt::nlink`, no `unsafe`; `crates/orq-adapter-item-files/src/queue_file.rs:99` already reads it).
- L13: nothing checks that the two copies of `links.rs` stay the same; each names the other's path in its header comment (Status choice 2), and an item that changes one changes both.

## Frozen interface

Nothing public is added or changed. The tests call these existing items, whose signatures stay exactly as on main:

```rust
// orq-core, unchanged
pub trait Journal { fn open(&self, common_dir: &Path) -> Result<JournalRead, ToolError>; /* … */ }
pub trait RunLock {
    fn acquire(&self, git_dir: &Path, item: &str, since: Timestamp) -> Result<Option<RunHolder>, ToolError>;
    fn release(&self);
}
pub trait PackStore { fn keep(&self, common_dir: &Path, item: &str, pack: &Pack) -> Result<PathBuf, ToolError>; }
pub trait ReadingsStore { fn keep_readings(&self, common_dir: &Path, item: &str, attempt: u32, text: &str) -> Result<PathBuf, ToolError>; }
pub trait WrongTestStore { fn keep_report(&self, root: &Path, common_dir: &Path, item: &str, attempt: u32) -> Result<PathBuf, ToolError>; /* … */ }
pub trait QueueLock { fn take(&self, since: Timestamp) -> Result<QueueLockTake, ToolError>; }
pub trait ItemLocks { fn take(&self, project: &str, id: &str, areas: &Areas, since: Timestamp) -> Result<ItemLockTake, ToolError>; /* … */ }
pub trait Slots { fn try_take(&self, kind: SlotKind, limit: u32, session_dir: &Path) -> Result<Option<SlotGuard>, ToolError>; }
pub trait Children { fn spawn(&self, request: &ChildRequest) -> Result<u32, ToolError>; /* … */ }
pub trait AgentRunner { fn run(&self, request: &SessionRequest) -> Result<SessionEnd, ToolError>; /* … */ }
pub const READINGS_FILE: &str; pub const WRONG_TEST_FILE: &str;

// orq-adapter-journal: JournalFiles::new, QueueLockFile::new, ItemLockFiles::new, SlotFiles::new
// orq-adapter-agent: AgentCli::with_programs, ChildProcesses::new
```

Frozen values the tests check, each `ToolError::Failed { what, detail }`; `<part>` is relative to the root with `/` between names, and every path is its `Display`:
- run lock: `what: "run lock"`, `detail: format!("cannot take {D}/orq/run.lock: {part} is a symlink")`, `part` `orq` or `orq/run.lock`;
- journal: `what: "journal"`, `detail: format!("cannot open {G}/orq/journal.jsonl: {part} is a symlink")`, `part` `orq` or `orq/journal.jsonl`;
- pack: `what: "pack"`, `detail: format!("cannot write {path}: {part} is a symlink")`, `path` `<G>/orq/items/<id>/packs/<version>.txt`, `part` one of `orq/items`, `orq/items/<id>`, `orq/items/<id>/packs` (and `orq`);
- readings: `what: READINGS_FILE`, `detail: format!("cannot write {path}: {part} is a symlink")`, `path` `<G>/orq/items/<id>/draft/readings-<k>.md`;
- wrong-test report: `what: WRONG_TEST_FILE`, `detail: format!("cannot move it to {path}: {part} is a symlink")`, `path` `<G>/orq/items/<id>/wrong-test/green-<k>.json`;
- session file: `what: "session file"`, `detail: format!("cannot write {D}/orq/session.json: {part} is a symlink")`, `part` `orq` or `orq/session.json.tmp`;
- the queue folder: `detail: format!("{Q}.orq is a symlink")` with `what` `"queue lock"`, `"item lock"`, `"slot"` or `"child"`; and `format!("{Q}.orq/items is a symlink")` for `"item lock"`;
- the binary's lines under Behavior, "What the person sees", exactly.

Not frozen: the guard's names, its file name and how its code is written; the texts of errors that are not a symlink.

## Acceptance criteria (countable)

Criteria 1 to 16 are each one `#[test]` function, with the name given, in three new files. Criterion 17 has no test: the RED writes no test that reads `docs/`; the orchestrating session runs its commands. "Fails at the base" marks a case that must fail before the GREEN (measured on the pre-fix build, fact 5); "control" marks a case that passes before and after. Every symlink is made with `std::os::unix::fs::symlink(target, link)`. Each case makes its own folder under `CARGO_TARGET_TMPDIR`, canonical, removed on drop; "outside" means a path in that folder but outside the root, and "empty" means `read_dir` yields nothing. `T` is any fixed `Timestamp`.

### In `orq-adapter-journal` (`crates/orq-adapter-journal/tests/symlinked_writes.rs`)

A new file with its own `Case` (as `journal_packs.rs`'s) and `pk()` (the pack of `journal_packs.rs`, copied). `fail(what, detail)` builds `ToolError::Failed`. In criteria 8 to 10 and 13, `f` is `<case>/q.toml.orq`, and `elsewhere` an empty folder in the case folder.

1. `run_lock_refuses_a_symlinked_leaf_and_never_touches_its_target` (the escape A1). `g` a folder; `outside.txt` holding `keep\n`; `g/orq` a folder; `g/orq/run.lock` -> `../../outside.txt`. `JournalFiles::new().acquire(&g, "901", T)` is the run lock error with part `orq/run.lock`; after `release()`, `outside.txt` is still `keep\n`. Then remove `outside.txt` (the link dangles): the same error again, and `outside.txt` does not exist. Fails at the base.
2. `run_lock_refuses_a_symlinked_orq_folder` (boundary: a folder below the root). `g/orq` -> `../elsewhere` (an empty folder). `acquire` is the run lock error with part `orq`; `elsewhere` is empty. Fails at the base.
3. `a_git_dir_given_through_a_symlink_is_trusted` (control, boundary of 1 and 2: the root is trusted). `real` a folder, `g` -> `real`. `acquire(&g, "901", T)` is `Ok(None)`; after `release()`, `open(&g)` is `Ok`; `real/orq/run.lock` and `real/orq/journal.jsonl` are regular files.
4. `journal_refuses_a_symlinked_orq_folder_or_leaf` (the escape A2, and the audit's layout). (a) `g/orq` -> `../elsewhere`: `open(&g)` is the journal error with part `orq`, and `elsewhere` is empty. (b) In a second case folder, `g/orq` a folder and `g/orq/journal.jsonl` -> `../../outside.jsonl` (dangling): the journal error with part `orq/journal.jsonl`, and `outside.jsonl` does not exist (`symlink_metadata` fails). Fails at the base.
5. `packs_and_readings_refuse_a_symlinked_folder_below_the_git_dir`. For each `linked` of `orq/items`, `orq/items/002`, `orq/items/002/packs`, in its own case folder: its parent made, `g/<linked>` -> an empty `elsewhere` (absolute target); `keep(&g, "002", &pk())` is the pack error with `path` `g/orq/items/002/packs/<pk().version()>.txt` and part `linked`, and `elsewhere` is empty. Then readings: `g/orq/items/002/draft` -> an empty `elsewhere`; `keep_readings(&g, "002", 1, "r\n")` is the readings error with `path` `g/orq/items/002/draft/readings-1.md` and part `orq/items/002/draft`; `elsewhere` is empty. Fails at the base.
6. `wrong_test_move_refuses_a_symlinked_folder_and_keeps_the_report`. `w/orq-wrong-test.json` holding `{}\n`; `g/orq/items/002/wrong-test` -> an empty `elsewhere`. `keep_report(&w, &g, "002", 1)` is the wrong-test error with `path` `g/orq/items/002/wrong-test/green-1.json` and part `orq/items/002/wrong-test`; `w/orq-wrong-test.json` still holds `{}\n`; `elsewhere` is empty. (b) In a second case folder (the copy fallback, Choices 5): `w/orq-wrong-test.json` holding `{}\n`; `g/orq/items/002/wrong-test/green-1.json` an existing folder, so the rename fails. `keep_report(&w, &g, "002", 1)` is `Err(Failed { what, detail })` with `what` `WRONG_TEST_FILE` and `detail` starting with `cannot move it to <g>/orq/items/002/wrong-test/green-1.json: ` (the OS error after it is not checked); `w/orq-wrong-test.json` still holds `{}\n`; `wrong-test` holds only `green-1.json` (no `.part` file). (a) fails at the base; (b) passes there (fact 10).
7. `a_symlinked_leaf_name_is_replaced_and_a_link_outside_the_walk_is_ignored` (control, boundary of 5 and 6: only the parts below the root on the path are checked, and a name orq renames over is replaced). `outside.json` holding `keep\n`; `w/orq-wrong-test.json` holding `{}\n`; `g/orq/items/002/wrong-test` a folder with `green-1.json` -> `outside.json`; `g/orq/items/other` -> a folder `parked`. `keep_report(&w, &g, "002", 1)` is `Ok(<that green-1.json>)`, which is now a regular file; `outside.json` is still `keep\n`.
8. `queue_lock_refuses_a_symlinked_queue_folder`. `q.toml.orq` -> `elsewhere` (an empty folder). (a) `QueueLockFile::new(&f).take(T).err()` is `Some(fail("queue lock", "<f> is a symlink"))`; `elsewhere` is empty. (b) In a second case folder (control: the queue lock's leaf keeps today's text, Choices 4): `q.toml.orq` a real folder, `outside.txt` holding `keep\n`, `f/queue.lock` -> `outside.txt` (absolute target): `Some(fail("queue lock", "cannot take <f>/queue.lock: not a regular file"))`; `outside.txt` is still `keep\n`. (a) fails at the base; (b) passes there (fact 10).
9. `item_locks_refuse_a_symlinked_queue_folder_or_items_folder`. (a) `q.toml.orq` -> `elsewhere`: `ItemLockFiles::new(&f).take("p1", "901", &Areas::named(&["a"]), T).err()` is `Some(fail("item lock", "<f> is a symlink"))`; `elsewhere` is empty. (b) In a second case folder, `q.toml.orq` a real folder and `q.toml.orq/items` -> `../elsewhere`: `Some(fail("item lock", "<f>/items is a symlink"))`; `elsewhere` is empty. Fails at the base.
10. `slots_refuse_a_symlinked_queue_folder`. `q.toml.orq` -> `elsewhere`; a `SessionProbe` that answers `Ok(None)`. `SlotFiles::new(&f, probe).try_take(SlotKind::Session, 1, <case folder>).err()` is `Some(fail("slot", "<f> is a symlink"))`; `elsewhere` is empty. Fails at the base.

### In `orq-adapter-agent` (`crates/orq-adapter-agent/tests/symlinked_session_file.rs`)

A new file using `#[path = "fixtures/support.rs"] mod support;` (`Case`, `Fake`, `request`, `role`, `end`, `quote`, `PROMPT`), unchanged. `req(c, d)` is `request(&role("codex", None, None), Phase::Red, &c.project, PROMPT, 20).with_session_dir(d)`.

11. `session_file_refuses_a_symlinked_orq_folder_or_temporary_file_and_never_spawns`. (a) `g/orq` -> `../elsewhere` (empty): `c.runner(&Fake::default()).run(&req(&c, &g)).err()` is the session file error with part `orq`; `c.never_ran()`; `elsewhere` is empty. (b) In a second case, `g/orq` a folder, `outside.txt` holding `keep\n`, `g/orq/session.json.tmp` -> `../../outside.txt`: the session file error with part `orq/session.json.tmp`; `never_ran()`; `outside.txt` is still `keep\n`. Fails at the base.
12. `a_session_file_relinked_during_the_session_is_not_emptied_through_the_link` (B3's emptying). (a) `outside.txt` holding `keep\n`; the fake's `extra` waits until `g/orq/session.json` is not empty (at most 200 × 0.05 s, else exit 97), then removes it and links it -> `../../outside.txt`. `run` ends with exit code 0; `g/orq/session.json` is a symlink; `outside.txt` is still `keep\n`. (b) In a second case, `parked` a folder holding `session.json` = `keep\n`; the fake's `extra` waits the same way, then renames `g/orq` to `g/orq-old` and links `g/orq` -> `../parked`. `run` ends with exit code 0 (asserted by the RED; the scratch check of fact 10 did not assert it); `g/orq` is a symlink; `parked/session.json` is still `keep\n`. Fails at the base (each file is emptied through the link; (b) measured, fact 10).
13. `children_refuse_a_symlinked_queue_folder`. `q.toml.orq` -> `elsewhere`; `ChildProcesses::new(Path::new("/bin/echo")).spawn(&ChildRequest::new("p1", "901", <project>, <case>/q.toml, &[], <f>/logs/p1-901.log))` is `Err(Failed { what: "child", detail: "<f> is a symlink" })`; `elsewhere` is empty (no log, no child). Fails at the base.

### In `orq-cli` (`crates/orq-cli/tests/run_symlinked_writes.rs`)

A new file using `#[path = "fixtures/run_support.rs"] mod support;`. `prepare(c)`: `c.init()`; the fixtures `shipcraft.toml`, `item-002-rounds-and-sha.md`, `brief-red.md`, `brief-green.md` written as in `run_write_set.rs` and committed; `bin/shipcraft` answering `status` with `shipcraft: branch main` and `shipcraft: open locks: none`, exit 0; `bin/codex`, `bin/claude` and `bin/gh` appending their name to `<root>/ran` and exiting 97; then an untracked `notes.txt` (so a run that got past its lock and journal refuses at the clean-tree check). The file also declares `#[allow(dead_code)] #[path = "fixtures/write_set.rs"] mod write_set;` (item 067's fixture, unchanged), and `#[allow(dead_code)]` on the `support` module too. `orq(c, args)` runs the binary through `c.clean_command` from `<root>/bin`, with `PATH` = `c.child_path()`, `ORQ_SESSION` removed and `LC_ALL=C`, under the write-set snapshot of spec-06 criterion 10, as `run_write_set.rs`'s `invoke` does: `write_set::prepare(&mut cmd, &c.root)`, then `let snap = write_set::before(&cmd, &c.root, &["ran"])`, the run, then `snap.after()`, once per command (criterion 16 runs two). Every link these cases make points inside the case folder, which `before` requires. `G` is `<project>/.git`.

14. `symlinked_run_lock_refuses_the_run_and_keeps_the_outside_file` (A1 through the binary). `outside.txt` holding `keep\n` in the case folder; `G/orq` a folder; `G/orq/run.lock` -> `../../../outside.txt`. `orq run <project> 002`: exit 1, empty stdout, stderr exactly the run lock lines under Behavior with `<D>` = `G` and part `orq/run.lock`; `outside.txt` is still `keep\n`; `G/orq/journal.jsonl` does not exist; `<root>/ran` does not exist. Fails at the base (the clean-tree refusal, and the file emptied).
15. `symlinked_journal_refuses_the_run_and_creates_nothing_outside` (A2 through the binary). `G/orq` a folder; `G/orq/journal.jsonl` -> `../../../outside.jsonl` (dangling). Exit 1, stderr exactly the journal lines with `<G>` = `G` and part `orq/journal.jsonl`; `outside.jsonl` does not exist; `G/orq/run.lock` is empty (taken and released). Fails at the base.
16. `symlinked_queue_folder_refuses_orq_queue_and_orq_run_queue` (B6 through the binary). `queues/q.toml` holding `[projects.p1]`, `path = "<project>"`, `[queue]`, `now = []`; `queues/q.toml.orq` -> `../elsewhere` (empty). `orq queue <q> --once`: exit 1, stderr exactly the queue lock lines under Behavior. `orq run <project> 002 --queue=<q>`: exit 1, stderr exactly the `--queue` lines. `elsewhere` is empty and `<root>/ran` does not exist. Fails at the base (the queue exits 0 and writes `queue.lock` at the target).

### Docs (no test; the orchestrating session checks it before the RED)

17. On the docs commit on main that adds this file (Process), each of these holds:
    - `docs/escapes/A1-item067.md` and `docs/escapes/A2-item067.md` exist and equal, byte for byte (`diff`), their blocks under Behavior: the lines inside the four-backtick fence that follows each name, without the fences.
    - `grep -c '^| \[A1-item067\](A1-item067.md): ' docs/escapes/README.md` and the same for `A2-item067` each print 1; the two lines equal the rows under Behavior, item 2, and are the table's last two lines, A1 first; every row the README had before is still there.
    - `grep -c 'has the id `A<n>-item<NNN>`' docs/escapes/README.md` prints 1, in the paragraph of the POC id sentence.
    - `grep -rnE '/Users/|/home/|/private/|/var/folders/|/tmp/|~/' docs/escapes/A1-item067.md docs/escapes/A2-item067.md` prints nothing (this item file names those patterns only in this line).
    - `grep -c '(A1-item067)\.$' docs/specs/spec-06-environment-contract.md` and the same for `A2-item067` each print 1, and the two lines equal the bullets under Behavior, "Docs before the RED", item 3, right after the pr10 bullet of point 3's "Today:" list.
    - `cargo test -p orq-adapter-item-files --locked` passes with this file in `docs/items/`.

    A mismatch is fixed in that docs commit before the RED starts.

### Locked cases the change could affect

- None changes (fact 6). The cases fact 4 names pass because the root is made when missing and each folder is made with `create_dir_all`.
- The symlinked-leaf cases of the queue folder (`item_lock_files.rs:410-430`, `slot_files.rs:587-616`, `children.rs:233-241`) and the queue lock's folder-at-the-leaf and file-as-folder cases (`queue_lock.rs:100-114`) keep their texts (Choices 4).
- `journal_packs.rs:163-185` and `journal_draft_rows.rs:245-253` (a link at the pack's and the readings' name is replaced) still pass: the leaves do not change.
- `run_queue.rs:789` (`orq refused: queue folder <f> cannot be used`, `Why: <f> is not a folder`, for a regular file) still passes: a regular file is not a symlink.
- Item 067's `crates/orq-cli/tests/fixtures/write_set.rs`: the three binary cases run under its snapshot, unchanged; no new path is added to its allow-list (it already holds `orq/journal.jsonl`, `orq/run.lock` and `<queue>.orq/**`, `crates/orq-cli/tests/fixtures/write_set.rs:201`, 217 and 259). At the base the snapshot itself catches each outside write (fact 10).
- `crates/orq-adapter-item-files/tests/item_areas.rs` (item 023 criterion 10) and the card gate (item 052) load every `docs/items/*.md`, this file among them.
- `orq-arch`'s blueprint case: `libc` is an external crate, and the adapters' layer has no `external` list (`architecture/blueprint.toml:15-18`).

Which case is which rule's boundary (red.md's "two cases per rule"):
- "a symlinked leaf under a git dir is refused before the write": 1, 4(b), 11(b), 14 and 15 its ordinary cases; 12 its boundary (a link put on the leaf, or on `orq`, during the session); 8(b) the queue lock leaf's control;
- "a symlinked folder below a git dir is refused before anything below it": 2, 4(a), 5, 6 and 11(a); 3 and 7 its controls (the root is trusted; only the path's own parts; a renamed-over name is replaced); 6(b) the copy fallback's control;
- "a symlinked queue folder or `items` folder is refused": 8, 9, 10, 13 and 16, through every writer of the folder and both commands.

## Expected size

16 new test cases (criteria 1 to 16) and no locked case changed: 16, under the caps of 24 and 40. At RED, 14 fail and 2 pass (controls 3 and 7); the control halves 6(b) and 8(b) pass at the base inside functions that fail there. Budget per criterion: 1 case each; the sub-cases of criteria 4, 5, 6, 8, 9, 11 and 12 stay inside their one function. If the RED cannot cover a criterion within that, it stops before `shipcraft red` and reports.

Lines, predicted:
- product code: `links.rs` in two adapters (80 lines each), the sites under Behavior (123 added, 49 removed), `libc` in two `Cargo.toml` files and two lines in `Cargo.lock`: 283 added lines measured in the scratch fix (fact 8), plus about 6 by reading for `empty_session_file`'s folder check after review: about 290; at 1.44x, about 420, under the split rule's 1,000;
- tests: `symlinked_writes.rs` about 340 lines, `symlinked_session_file.rs` about 130, `run_symlinked_writes.rs` about 150 (measured in scratch before review at 307, 110 and 137, plus the sub-cases 6(b), 8(b) and 12(b) and the snapshot, by estimate);
- specs: in the GREEN commit, 3 changed lines and 4 added lines; in the docs commit before the RED, 2 added lines (Behavior);
- docs, in the docs commit before the RED: about 100 lines in each record, 2 rows and 1 sentence in `docs/escapes/README.md`.

About 1,100 lines in all.
