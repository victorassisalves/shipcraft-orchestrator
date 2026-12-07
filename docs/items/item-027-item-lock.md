# Item 027: `orq run --queue` holds the item's lock `<file>.orq/items/<project>-<id>.lock` and records the item's areas in it (0.2 Flow)

Area: cli, slots

Status: draft by Claude for the RED, revised after four reviews (contract, testability, interface, failure). Victor delegated the delivery of the 0.2 items autonomously. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: a new port `ItemLocks` in a new `orq-core` module, with `take` and `probe`, the pure values `ItemHolder`, `ItemLockGuard`, `ItemLockState` and `ItemLockTake`, and one core function `take_item_lock` that retries through `Clock` and builds the refusals. One adapter, `ItemLockFiles`, in a new module of `orq-adapter-journal`, beside `SlotFiles`. Not an extension of `SlotFiles`: the item lock has no orphan probe, keeps its text, and has no limit or index.
- choice 2: the CLI takes the item lock right after item 020's `--notify` check, before the agent runner, the signal watcher, the worktree, the run lock and the journal. The usage check, item 026's queue checks and the `--notify` check only refuse; only item 026's folder check creates `<file>.orq` before the lock. So the lock is the run's first step after its checks, and "right after the notify check" (the slicing row) and "before anything else of its run" (spec-05) name the same point.
- choice 3: the holder text is one JSON line, `{"v":1,"pid":<pid>,"project":"<name>","id":"<id>","areas":"<areas>","since":"<timestamp>"}`. `areas` is the sorted names joined by `,`, or `*` for the whole project, as item 023 planned (its line 86).
- choice 4: the text is kept. A release only unlocks; nothing ever empties or removes the file. The run never releases it: the process exit does. Unlike the slots (item 025) and the run lock (item 012).
- choice 5: every `--queue` run writes the text when it takes the lock. The areas come from the item file the run's sessions will read: with `--worktree`, the item's worktree `<P>.orq/item-<id>` when that folder exists, else the project checkout. So a resume records them again, a person's uncommitted edit in the main checkout never reaches a resumed worktree's text, and no resume code path is needed. An item file that cannot be loaded records `*` (fail closed).
- choice 6: a reader never refuses a run, and a refusal names a pid only after reading it twice. A reader takes a shared lock on a read-only descriptor. A take that meets a reader, or a holder whose text is not written yet, tries again after 50 ms, at most 20 takes. A take that meets a run refuses only when two takes in a row read the same holder (or at the 20th take).
- choice 7: `probe` is the read-only view for item 028. It never creates a file or a folder, never writes, and never takes an exclusive lock.
- choice 8: the refusals are three lines. The held one names the pid and guards its `kill` hint; the busy one says how to find the reader.
- choice 9: the file is `<file>.orq/items/<project>-<id>.lock`, in a folder `items` made with mode `0o700`, one level; a lock path that is not a regular file is refused.
- choice 10: additive only. No locked test changes. No new crate, no new dependency, no `Cargo.toml`, `Cargo.lock` or blueprint change. Without `--queue`, nothing changes.
- choice 11: what the text means for item 028 (the "current run" rule below), which replaces item 022's "newer than the item's last start row".

Open decisions for Victor, raised in the PR:
- (a) choice 7: the probe holds a shared lock for one read. spec-05 says `orq status` "takes no lock". Proposed spec-05 amendment: "`orq status` takes no lock a run waits for: it may hold a shared item lock for one read."
- (b) choice 11: item 028 uses the recorded areas when the item lock is held, or when both the item lock and the run lock are free and the item's last start row is at or after the text's `since`; else the whole project. A text written by a run refused before its first start row therefore fails closed (`*`) once its lock is free. Item 022's Limits say `shipcraft pr` writes no row, so a resume that starts at the PR stage writes no start row either; under (b), a worktree stopped after such a resume (for example in the merge wait) holds the whole project. The simpler alternative, "use the text whenever both locks are free", avoids that, keeps a stopped worktree's areas after such a refusal and accepts that a finished hand run without `--queue` inherits them.
- (c) choice 5: a run refused after the take (item 017, item 013's live-session probe, the run lock, the signal handlers) has already rewritten the text with its own pid and `since`. Its areas are those of the file the sessions read, so they are the same as before unless the item's branch changed its `Area:` line. Rejected for now: restoring the previous text on such a refusal (a new guard method, and the CLI cannot see whether an attempt started).

The file is `docs/items/item-027-item-lock.md`, so the branch is `item/027-item-lock`.

From spec-05 (the queue, limits and area lock, 0.2 Flow), its sections "Areas", "In progress, done, and waiting for a person" and "`orq queue` and `orq status`", its criterion 7 and the second half of its criterion 24, and the 0.2 slicing row for item 027, which this item follows and which is not in the repository ("Item lock. With `--queue`, the run takes `<file>.orq/items/<project>-<id>.lock` right after the notify check. Its holder text (pid, areas, since) is kept after exit. A resume records the areas again. A second run is refused naming the pid"). Also from ADR-004 (ports and adapters), ADR-007 (process state outside git), spec-04 (three-line refusals, exit codes), item 012 (the run lock and its holder line, `Timestamp`), item 013 (resume), item 017 (`--worktree`), item 020 (the `--notify` check), item 022 (`ItemFacts::with_item_lock` and `with_recorded_areas`, and its Limits for item 028), item 023 (`ItemSpec::areas`, the area name rule), item 024 (`QueueSpec::folder()`, the project name and item id rules), item 025 (`SlotFiles`, the folder mode, the holder line rules) and item 026 (`orq run --queue`, its order of checks and its Limits for this item). Items 001 to 026, 029 and 034 are on main at e12a293 (v0.4.0 holds up to item 024). This item branches from e12a293.

Today `orq run --queue` takes slots, but nothing records which items run or which areas they hold. This item gives each `--queue` run an item lock that names its pid and the areas it holds.

## Discovery card

- Problem:
  - Two `orq run --queue` of the same item are told apart today only by item 012's run lock. That lock is taken late (after the worktree step) and in the checkout, so the queue (item 030) and the status view (item 028) cannot see an item that runs but has no run lock yet.
  - spec-05 freezes an item's areas when its run starts. Today nothing records them, so an edit of the `Area:` line during a run would change what the queue thinks the item holds.
  - Item 028 and item 030 must tell whether an item runs without stopping a run that starts at that moment.
- Success signal, with the real binary and fakes:
  - while `orq run <P1> 901 --queue=<Q>` runs, `<Q>.orq/items/p1-901.lock` is locked and holds `{"v":1,"pid":<its pid>,"project":"p1","id":"901","areas":"cli,slots","since":"<timestamp>"}`; after exit 0 the lock is free and the text is the same;
  - a second `orq run <P1> 901 --queue=<Q>` during the first exits 1 with three lines that name the first run's pid, and runs nothing;
  - after a person edits the main checkout's `Area:` line while the item's worktree is kept, a resume with `--worktree` records the worktree's areas, not the edit.
- Out of this item:
  - `orq status`, the facts it gathers and its JSON (item 028). It will call `probe` and apply choice 11's rule;
  - `orq queue`, its children and its exit rule (item 030), with its own listing port (Limits);
  - the planner's use of the recorded areas (item 022, merged);
  - a lock for a run without `--queue` (spec-05: a hand run without `--queue` counts only through its worktree, its branch or its run lock).
- Process:
  - The RED writes three new test files: `crates/orq-core/tests/item_lock.rs`, `crates/orq-adapter-journal/tests/item_lock_files.rs` and `crates/orq-cli/tests/run_item_lock.rs`.
  - A new module `crates/orq-core/src/item_lock.rs` holds the constants, `ItemHolder`, `ItemLockGuard`, `ItemLockState`, `ItemLockTake` and `ItemLocks` in full, and `take_item_lock` as a stub. `crates/orq-core/src/lib.rs` gains `mod item_lock;` and `pub use item_lock::*;` right after `pub use slotted::*;` (line 1995).
  - A new module `crates/orq-adapter-journal/src/item_locks.rs` holds `ItemLockFiles` with `new` and `folder` in full and `take` and `probe` as stubs. `crates/orq-adapter-journal/src/lib.rs` gains `mod item_locks;` and `pub use item_locks::ItemLockFiles;` at its end.
  - The RED changes nothing in `orq-cli/src`. Before the GREEN, a `--queue` run takes no item lock, so the binary criteria fail and criterion 18 (a control) passes.
  - The RED changes no `Cargo.toml`, `Cargo.lock` or `architecture/blueprint.toml`. orq runs `shipcraft red` and commits `test: RED for item 027`, or the RED commits the tests, the stubs and the lock together.
  - The GREEN adds one sentence to spec-04's `orq run --queue` line (Behavior, "The command line").

## Measured for this item

Checked on 2026-12-07 (UTC) on macOS 27.2.1 with rustc 1.99.1, cargo 1.99.1 and cargo-nextest, in a scratch crate and in scratch copies of the tracked files at e12a293 (`git archive`), with their own target folders, all deleted afterwards. Nothing ran in the real checkout but reads. No agent, `gh` or `shipcraft` ran; the binary runs used `run_queue.rs`'s fakes.

1. `flock` through `std::fs::File` (scratch crate, one process, separate descriptors on one file):
   - a shared lock on a read-only descriptor (`File::open`, `try_lock_shared`) gives `Ok`;
   - while it is held, `try_lock` on another descriptor gives `WouldBlock`, and `try_lock_shared` on that descriptor gives `Ok`;
   - after the reader unlocks, `try_lock` gives `Ok`;
   - while a descriptor holds the exclusive lock, both `try_lock` and `try_lock_shared` on another descriptor give `WouldBlock`;
   - `try_lock` on a read-only descriptor gives `Ok`;
   - `File::open` of a missing file gives `No such file or directory (os error 2)` and creates nothing.
   So a reader that takes a shared lock makes a run's exclusive take fail for a moment, and the run can tell a reader (shared `Ok`) from a run (shared `WouldBlock`). `std::fs::File` offers no way to test a lock without trying one (no `F_GETLK`), and `unsafe_code` is forbidden. Choices 6 and 7.
2. A SIGINT and a resume with `--worktree --queue` (scratch test in a copy of `run_queue.rs`, `sessions = 1`, the item file of 901 with `Area: b, cli` committed after `Lane: mechanical`):
   - run A, `orq run <P1> 901 --worktree --queue=<Q>`, reached `start item-901`, wrote `orq/session.json` in the worktree's git dir, got SIGINT and exited 130 within 10 s. Its stderr began `orq refused: orq run was interrupted`, and its last stdout line was `orq: worktree <P1>.orq/item-901 kept for item/901-readme-word; …`. The session's process group ended, and `<P1>.orq/item-901` stayed;
   - the test then changed the main checkout's line to `Area: c`, uncommitted;
   - run B, the same command, printed `orq: worktree <P1>.orq/item-901 reused for item/901-readme-word` and `orq: resuming item 901 at green on item/901-readme-word`. `R/events` then held two `start item-901` lines. After the hold file was removed, B exited 0 with empty stderr, its last stdout line `orq: worktree <P1>.orq/item-901 removed; item/901-readme-word stays`. The main checkout kept ` M docs/items/item-901-readme-word.md`.
   So a resume of a kept worktree passes no item-file check on the main checkout, and criterion 17 uses both runs.
3. With an uncommitted `Area: c` in the main checkout and no worktree, a `--worktree --queue` run exits 1 within 54 ms with item 017's refusal, first line `orq refused: item file docs/items/item-901-readme-word.md has changes in <P1>` (measured for the first draft of this item).
4. A run of `orq run <P1> 901 --queue=<Q>` (no `--worktree`) with `Area: Bad Name!` committed after `Lane: mechanical` exited 1 with empty stdout and stderr in three lines: `orq refused: item file docs/items/item-901-readme-word.md cannot be read`, a Why line naming line 4's area `Bad Name!`, and `Next: fix the item file and run again`; wrote no `start p1` event and made no `<P1>/.git/orq`. Criterion 19 uses it.
5. Reads at e12a293:
   - `orq-cli/src/main.rs`: `run` checks usage (with `--queue`, the item must be an item id, `is_item_id`, line 651), then `queue_refusal` (552 to 608, which canonicalizes the project path, line 559), then `notify_refusal`, then loads the item file with the project's `ItemFiles` for `ORQ_SESSION` (item 029), then builds `AgentCli`, the slots, the journal, the watcher (`watch_signals`), and runs `run_in_worktree` or `run_item`. So the item lock fits between the `--notify` check and `AgentCli::new`.
   - The run lock (item 012) is taken inside the core's `locked` (`pr/journaled.rs` lines 77 to 79, step 3), with its own `since`, after the item lock and before any journal row. Journal start rows carry `at` and no pid (`AttemptStart`, `journal.rs` 203).
   - `run_in_worktree` (`worktree.rs` 143) loads the item from the project's `ItemFiles`, puts `W` at `<main worktree>.orq/item-<id>`, and checks the item file (`changed_paths`, `holds`) only in `add` (rows 8 and 9). Row 5 (`Reuse`) checks nothing of the main checkout's file. `Checkout::run` (`main.rs` 437) calls `run_item(run.dir(), …)`, so the sessions read `W`'s item file.
   - `queue_refusal` returns only the `QueueSpec`; the matched `QueueProject`'s name must be found again (the same canonical path match) or returned beside it. That is code behind the CLI, not part of the interface.
   - `finish` ends the process with `std::process::exit`, and the watcher does too. So a guard kept in `run` is never dropped; the exit frees the lock (item 012 fact 3).
   - `Refusal::what()` exists (`lib.rs` 322). `ToolError` has `Missing`, `Refused(Refusal)` and `Failed`.
6. Names and ids. `QueueFile` accepts project names of 1 to 40 of `a` to `z`, `0` to `9` and `-`, first a letter or a digit (`queue_file.rs` 277 to 292). An item id is 1 to 40 of `a` to `z`, `0` to `9` and `_`, first a letter or a digit (`is_item_id`, item 024). A name has no `_` and an id has no `-`, so `<project>-<id>.lock` splits at its last `-` in one way only. `ItemFiles::load(<id>)` finds `item-<id>-*.md` and its `ItemSpec::id()` is the part between `item-` and the next `-` (`id_of`), so with `--queue` the argument and the loaded id are the same.
7. Areas. `Areas::named` drops empty names, sorts and dedups, and gives the whole project for `*` (`queue.rs` 103 to 115). `ItemFiles` lowercases names and refuses names outside item 023's set; `ItemSpec::with_areas` does not check. The planner uses `recorded_areas` for every item in progress, also one whose locks are free and whose worktree is kept (`queue.rs` 505 to 516). So the text must outlive the run: choice 4.
8. The frozen interface below, with the RED's stubs and the two `lib.rs` lines, compiled at e12a293 in a scratch copy (first draft; the revision changed no signature). `cargo fmt --check` found nothing in them, and `cargo clippy --workspace --all-targets --offline --locked -- -D warnings` gave no warning. A scratch test in `orq-cli` checked that `ItemLockFiles` is `Send + Sync`, that `ItemLockGuard` and `ItemLockTake` are `Send`, and that `&ItemLockFiles` coerces to `&dyn ItemLocks`.
9. At e12a293 the locked cases are 552 (`#[test]` in `crates/*/tests/*.rs`). `grep -rn` finds no `ItemLock`, `ItemHolder` or `take_item_lock` under `crates`, and no module `item_lock`. The name `item_lock` exists only as item 022's `ItemFacts` field and its builder `with_item_lock` (`crates/orq-core/src/queue.rs`, `crates/orq-core/tests/queue_plan.rs`).
10. This file, saved as `docs/items/item-027-item-lock.md` in a scratch copy, passed `cargo test --offline -p orq-adapter-item-files --test item_areas real_items`, so item 023's `real_items_load_and_item_023_declares_item_files_while_old_fixtures_hold_whole` loads it.
11. Criterion 18's three bullets ran against the current binary (scratch test in a copy): without `--queue`, exit 0 and no `F`; `--dry-run --queue=<Q>`, exit 0 and no `F`; `--queue=<Q> --notify=/nonexistent`, exit 1, empty stdout, stderr's first line `orq refused: --notify names no program orq can run`, `F` a folder, no `F/items`, no `P1/.git/orq`, no `R/calls-p1`. So the control passes before the GREEN.

This revision ran facts 2, 4 and 10 and re-read the code of fact 5; facts 1, 3, 6 to 9 and 11 stand from the first draft, which ran them the same way.

Not measured: Linux's `flock` for fact 1 (CI, ubuntu, is the check), and the GREEN's code. The binary criteria rest on facts 2 to 4 and 11 and on item 026's fixtures.

## Choices

1. A port and an adapter (ADR-004).
   - `ItemLocks::take` takes the lock or says who has it. `ItemLocks::probe` reads it without taking it. The core never touches files, and item 028's status view can fake the port with values.
   - `take_item_lock` is a core function, so its retry runs on `Clock` (no core test sleeps) and its refusals are pinned with fakes, as `locked` pins the run lock's (item 012).
   - `ItemLockFiles` lives in `orq-adapter-journal`, beside the run lock and `SlotFiles`, which it copies: `try_lock`, a JSON holder line, a folder made with mode `0o700`. No new crate. `serde_json` is there.
   - Rejected: methods on `SlotFiles` (`Slots` never gains a required method, and the item lock has none of the slot rules: no limit, no index, no orphan probe, kept text), and a lock taken inside `run_with_fixes` (it would change a function every locked core case calls, and the lock must come before the run lock and the worktree).
2. Where the run takes it.
   - After the usage check, item 026's queue checks (file, project, path, slot folder) and item 020's `--notify` check. Before `AgentCli`, the watcher, the worktree, the run lock, the journal and the first slot.
   - Those checks only refuse; only item 026's folder check may create the empty `<file>.orq`. Item 029's item load before the lock only reads. So no run step comes before the lock, which is what spec-05 asks.
   - The lock needs the project's name from the queue file, so it cannot come before the queue checks. It comes after `--notify` so that a run refused for `--notify` writes no item text, and item 026's order stays as its Limits asked ("Item 027 keeps that order and takes its lock before the first decorated call").
   - The run lock comes later and slots later still: a run takes the item lock, then the run lock, then slots. A run never takes a lock while it holds a slot (item 026 choice 2).
   - `--dry-run` takes no lock: it reads no queue file (item 026 choice 10).
   - A refusal there is printed by the CLI with exit 1, before any signal handler is installed. A signal that comes between the take and the watcher ends the process by its default action; the kernel frees the lock and the text stays, as for any exit.
3. The holder text.
   - `{"v":1,"pid":<pid>,"project":"<project>","id":"<id>","areas":"<areas>","since":"<since>"}` and a newline, written right after the lock is taken, at offset 0, after `set_len(0)` (item 025 fact 10).
   - `pid` names the run for the refusal and for a person. `since` is the run's `WallClock::now()` in item 012's form, taken before the take, so it comes before every journal row of the run. `project` and `id` repeat the file name, so a reader can check that the text belongs to this file.
   - `areas`: `ItemSpec::areas()` as item 023 planned: `*` for the whole project, else the names, sorted and joined by `,` (fact 7). Names hold only `a` to `z`, `0` to `9`, `-` and `_`, so no quoting is needed. The adapter refuses a name outside that set before it writes (item 023's Limits).
   - A reader accepts extra keys and a `v` of 1 only. Unlike item 025, a text with another `v` gives no holder (no "newer orq" line): the item lock never treats it differently from a text orq did not write, and item 028 then holds the whole project for the item. Key order is not part of the contract.
   - Rejected: a JSON array for the areas (item 023 planned the joined form, and one string reads the same in a log or a refusal), and `[]` for the whole project (it reads as "no areas").
4. The text is kept.
   - spec-05: "An item in progress with no recorded areas holds the whole project", and the planner reads the recorded areas of an item whose worktree is kept while no run holds its lock (fact 7). So the areas must outlive the run.
   - Release unlocks only. The CLI never releases: it keeps the guard until the process exits, also by a signal (fact 5). The kernel frees the lock.
   - So a free lock with a text is normal: the item ran once. Whether its text still counts is choice 11.
5. A resume records the areas again, from the file the sessions read.
   - Every `--queue` run, fresh or resumed, takes the lock and writes the whole text. So the areas are read again at each start, and the text names the run that holds the lock now.
   - The file: with `--worktree`, `<P>.orq/item-<id>`'s item file when that folder exists, with `<P>` the project path as item 026's check canonicalized it (item 017's `W` when `<P>` is the main checkout). Else the project's item file, the one the CLI already loads for `ORQ_SESSION` (item 029).
   - Why: a resume of a kept worktree runs its sessions on `W`'s committed item file and checks nothing of the main checkout (fact 2, fact 5). Reading the main checkout would record a person's uncommitted edit, which spec-05 criterion 7 forbids. A fresh `--worktree` run has no `W` yet; item 017 refuses it when the main checkout's item file has changes (fact 3), so the file it reads is the committed one.
   - A load that fails (a missing file, an invalid `Area:` line) records `*` (fail closed). The run then refuses with its own refusal, as today (fact 4). Rejected: refusing at the lock (a second path for the item file's refusals).
   - An edit of the `Area:` line during a run changes nothing: the run wrote the text once. An edit committed on the item's branch is a deliberate change, recorded at the next resume.
6. Readers and a holder read twice.
   - A reader that took an exclusive lock could not be told from a run: the run would be refused, naming a stale pid from the kept text. A shared lock on a read-only descriptor can be told apart (fact 1).
   - `ItemLocks::take` makes one try and returns one of three outcomes: `Taken`, `Held` (a run holds it), `Read` (only readers hold it).
   - Because the text is kept, a take can meet a new holder in the two system calls between its `try_lock` and its write, and read the previous run's pid or an empty text. So `take_item_lock` refuses on `Held { holder: Some(h) }` only when the take just before gave `Held` with an equal holder, or at the last take. `Read` and `Held { holder: None }` try again too. Each try again sleeps `ITEM_LOCK_POLL` (50 ms), at most `ITEM_LOCK_TRIES` (20) takes in all.
   - A reader holds its lock for one read, so 1 s of readers in a row is a stuck reader; the run is then refused as busy, and the refusal says how to find it.
7. The probe.
   - `probe(project, id)`: `Ok(None)` when the lock file does not exist; else whether a run holds it and the holder its text names. It opens the file read-only, takes a shared lock, reads, and closes.
   - It never creates `<file>.orq`, `items/` or the file, never writes, and never blocks. spec-05 says `orq status` "takes no lock". A held `flock` cannot be seen without trying one (fact 1), so this item reads it as "takes no lock a run waits for": the shared lock lasts one read and never makes a run wait or refuse (choice 6). It is a reading of spec-05, not its words: open decision (a).
   - Its error texts and its parse rules are pinned here, so item 028 adds no rule to this adapter.
8. Refusals.
   - Held, with a holder: `orq refused: another orq run holds item <id> of project <project> (pid <pid>, since <since>)`, then the lock's path, and a Next line whose `kill -INT` hint asks the person to check the pid first, since a pid may be reused.
   - Held, without a readable holder (a text orq did not write, or a holder that wrote nothing within 1 s): the same without a pid, like item 012's "whose holder is not written yet".
   - Busy readers, and errors of the port: their own three lines.
   - Paths are shown with `escape_debug`, as item 026's refusals show them.
9. Files and folder.
   - `<F>/items/<project>-<id>.lock`, with `<F>` the queue file's folder (`QueueSpec::folder()`, item 024). The name is unambiguous (fact 6).
   - `ItemLockFiles` creates `<F>/items` with `create_dir` and mode `0o700`, one level, never `create_dir_all`, as `SlotFiles` creates `<F>` (item 025 choice 6). `<F>` must exist: item 026's CLI check creates it.
   - A lock path that is not a regular file when checked is refused, as item 025 does.
   - The folder must be absolute, as item 025's.
10. Without `--queue`, `run` builds no `ItemLockFiles` and reads nothing under `<file>.orq`. Every locked case keeps its lines (the CLI's change is additive behind the flag).
11. What the text means for item 028 (open decision (b)).
   - Item 022's Limits ask item 028 to pass recorded areas "only when the item lock's text belongs to the current run (newer than the item's last start row)". That cannot hold as written: `since` is taken before the run lock and the journal (fact 5), so a run's own start rows all come at or after its `since`. Start rows carry no pid, so a row cannot be tied to a text.
   - The rule item 028 uses with this item's fields: the recorded areas count when the item lock is held; or when the item lock and the run lock are both free and the item's last start row's `at` is at or after the text's `since`. In every other case the item holds the whole project. That covers a hand run without `--queue` that runs now (run lock held, item lock free), and a text written by a run refused before its first start row.
   - Remaining gap: a hand run without `--queue` that resumed a kept worktree after a queue run, and has ended, inherits the queue run's areas. Its sessions read the same `W` file (choice 5), so the areas differ only after a commit of the `Area:` line on the branch.
   - This item gives the fields; item 028 pins the rule with its own cases.

## Behavior

### `take_item_lock` (`orq-core`)

`<p>` is `project.escape_debug()`, `<i>` is `id.escape_debug()`, `<path>` is `path.display().to_string().escape_debug()`.

For try `n` from 1 to `ITEM_LOCK_TRIES`, `locks.take(project, id, areas, since)`. "Again" means: `clock.sleep(ITEM_LOCK_POLL)` and the next try.
- `Ok(Taken(guard))`: return `Ok(guard)`.
- `Ok(Held { path, holder: Some(h) })`: when try `n - 1` gave `Held { holder: Some(h0) }` with `h0 == h`, or `n == ITEM_LOCK_TRIES`, return `Err(Refusal::new("orq", what, why, next))` with
  - what `another orq run holds item <i> of project <p> (pid <h.pid()>, since <h.since()>)`,
  - why `one orq run --queue per item; it holds the item lock <path>`,
  - next `wait for that run to end, or, if pid <h.pid()> is still that orq run (ps -p <h.pid()>), stop it with kill -INT <h.pid()> (it stops its session and records the attempt as interrupted), then run orq run again`.
  Else again.
- `Ok(Held { path, holder: None })`: when `n == ITEM_LOCK_TRIES`, return the refusal with
  - what `another orq run holds item <i> of project <p>`,
  - why `one orq run --queue per item; it holds the item lock <path>, whose holder is not written yet or is not a line orq wrote`,
  - next `wait for that run to end, then run orq run again`.
  Else again.
- `Ok(Read { path })`: when `n == ITEM_LOCK_TRIES`, return the refusal with
  - what `the item lock of item <i> of project <p> is busy`,
  - why `other processes read <path> at each of orq's 20 tries`,
  - next `find the process that holds a read lock on <path> (lsof lists the processes that have it open; a stopped orq status is one), let it end, then run orq run again`.
  Else again.
- `Err(e)`: return the refusal with
  - what `the item lock of item <i> of project <p> cannot be taken`,
  - why: for `Failed { detail, .. }` the `detail`; for `Refused(r)` `r.what()`; else `format!("{e:?}")`,
  - next `fix what the Why line says (orq keeps its item locks in the items folder next to the queue file), then run orq run again`.

`since` is passed unchanged to every try. Nothing else is called, printed or written.

### `ItemLockFiles` (`orq-adapter-journal`)

`<F>` is the folder given to `new`. `<L>` is `<F>/items/<project>-<id>.lock`, shown with `Path::display`. `fail(d)` is `ToolError::Failed { what: "item lock", detail: d }`. A name check uses `<x>` = `x.escape_debug()`.

Checks shared by `take` and `probe`, in this order, before any file is touched:
1. `<F>` not absolute: `fail("item lock folder <F> is not absolute")`.
2. `project` not 1 to 40 of `a` to `z`, `0` to `9` and `-`, first a letter or a digit: `fail("project name <x> is not 1 to 40 of a to z, 0 to 9 and -, starting with a letter or digit")`.
3. `id` not 1 to 40 of `a` to `z`, `0` to `9` and `_`, first a letter or a digit: `fail("item id <x> is not 1 to 40 of a to z, 0 to 9 and _, starting with a letter or digit")`.

`take(project, id, areas, since)`:
4. Each name of `areas` (none when whole) must be 1 to 40 of `a` to `z`, `0` to `9`, `-` and `_`, first a letter or a digit; the first that is not: `fail("area <x> is not 1 to 40 of a to z, 0 to 9, - and _, starting with a letter or digit")`.
5. `DirBuilder::new().mode(0o700).create(<F>/items)`. `Ok` or `AlreadyExists`: go on. Else `fail("cannot create <F>/items: <io error>")`.
6. `symlink_metadata(<L>)`: exists and not a regular file: `fail("cannot take <L>: not a regular file")`; an error other than `NotFound`: `fail("cannot take <L>: <io error>")`. Open `<L>` for read and write, created when missing, never truncated on open; an error: `fail("cannot take <L>: <io error>")`. The opened file's metadata not a regular file: the same "not a regular file" error.
7. `try_lock()`:
   - `Ok`: `set_len(0)`, then write the line (choice 3) and `\n` at offset 0. A write error: `set_len(0)` (its error ignored), unlock, `fail("cannot write <L>: <io error>")`. Else `Ok(Taken(ItemLockGuard::new(<L>, release)))`, where `release` holds the open file and only unlocks and closes it: the text stays.
   - `WouldBlock`: `try_lock_shared()` on the same file. `WouldBlock`: read at most 4097 bytes and return `Ok(Held { path: <L>, holder })`, with `holder` the parse of the text (below), `None` on a read error. `Ok`: unlock, close, `Ok(Read { path: <L> })`. Another error: `fail("cannot take <L>: <io error>")`.
   - Another error: `fail("cannot take <L>: <io error>")`.
   A `Held` or a `Read` writes nothing.

`probe(project, id)`:
4. `symlink_metadata(<L>)`: `NotFound` (also when `<F>` or `<F>/items` is missing): `Ok(None)`. Not a regular file: `fail("cannot read <L>: not a regular file")`. Another error: `fail("cannot read <L>: <io error>")`.
5. `File::open(<L>)` (read-only, never creates). `NotFound`: `Ok(None)`. Another error: `fail("cannot read <L>: <io error>")`. The opened file's metadata not a regular file: the same "not a regular file" error.
6. `try_lock_shared()`: `Ok` means not held, `WouldBlock` means held; another error: `fail("cannot read <L>: <io error>")`.
7. Read at most 4097 bytes (a read error gives no holder), close the file, and return `Ok(Some(ItemLockState::new(held, holder)))`.
   `probe` never creates a folder or a file, never writes, and never takes an exclusive lock.

The parse of a text into an `ItemHolder`, the same for `take` and `probe`: `None` unless the text is at most 4096 bytes, ends in exactly one `\n` with no other `\n` and no `\r`, starts with `{` and has `}` right before the `\n`, and parses to a JSON object where `v` is the integer 1, `pid` an integer from 2 to 2147483647, `project` and `id` strings equal to the `project` and `id` asked for, `areas` either `*` (the whole project) or names joined by `,` each passing step 4's rule (then `Areas::named` of them), and `since` a string `Timestamp::parse` accepts. Extra keys are ignored.

`ItemLockFiles::folder()` returns `<F>`. Two `ItemLockFiles` in one process, or two threads, exclude each other as two processes do: each take opens its own descriptor.

### The command line (`orq-cli`)

- With `--queue=<file>` and without `--dry-run`, right after item 020's `--notify` check and before anything else:
  - `<P>` is the project path as item 026's check canonicalized it. `dir` is `<P>.orq/item-<item>` when the run has `--worktree` and that path is a folder; else the project path as given.
  - `areas` is `ItemFiles::new(dir).load(<item>)`'s `areas()` when the load succeeds, else `Areas::whole()`.
  - `name` is the name of the `QueueProject` whose path matched in item 026's check.
  - `take_item_lock(&ItemLockFiles::new(&spec.folder()), &SystemClock, name, <item>, &areas, SystemClock.now())`.
  - `Err(refusal)`: the refusal on stderr, nothing on stdout, exit 1. No agent runner, watcher, worktree, run lock, journal or slot is made.
  - `Ok(guard)`: the guard is kept until the process exits and never dropped before.
- Without `--queue`, or with `--dry-run`, nothing changes: no `ItemLockFiles`, nothing read or written under `<file>.orq/items`.
- spec-04's `orq run --queue` line gains: "After the queue file, project and `--notify` checks, and before anything else of the run, it takes the item lock `<file>.orq/items/<project>-<id>.lock` until it exits, and records its pid, the item's areas and its start time there; a second `--queue` run of the same item is refused in three lines naming that pid (item 027)."

### Limits and open points for later items (not tested here)

- Live check: none beyond the criteria. Criteria 15 to 17 and 19 run the real binary with real OS locks, two real processes and real files; the first live use with paid agents comes with `orq queue` (item 030).
- The stale-pid window: a take can read the previous run's kept text between the new holder's `try_lock` and its write. Choice 6's second read closes it unless the holder stalls 50 ms between two system calls; then the refusal names the old pid, and the Next line asks the person to check it first. `probe` can likewise return `held()` true with the previous run's holder in that window; item 028 shows it once and corrects it on the next read.
- Two runs of one item that start together may each see the other's shared step as a reader. The window is one system call per try; the worst case is the busy refusal after 1 s.
- A run refused after the take has rewritten the text (open decision (c)). With choice 11, its text fails closed once its lock is free.
- A run that dies keeps its text and frees its lock, so "held" means "a run is alive now". A dead run's item stays in progress through its worktree or branch (spec-05), not through this lock. After a SIGKILL, a second run of the item takes the lock and is then refused by item 013's session probe while the orphaned session lives; that refusal rewrites the text with the same areas (choice 5). Slots (item 025) count that session against the limits.
- `dir` with `--worktree` is `<P>.orq/item-<id>`. When `<P>` is not the main checkout's top folder, item 017's `W` lies elsewhere and the areas come from `<P>`'s file. When the folder exists but is not the item's worktree, item 017 refuses the run after the take.
- A free lock is free, whatever pid its text names; the pid is only shown, and the Next line guards the `kill` hint.
- A reader that holds its shared lock longer than 1 s makes runs of that item refuse as busy. `probe` holds it for one read of at most 4097 bytes.
- `probe` returns no holder for an empty text, garbage, a `v` other than 1, or a text with another `project` or `id` than its file name (a file copied or renamed by hand). Item 028 reads no holder as no recorded areas: the whole project while the item is in progress (item 022). `ItemLockState` carries no path and does not tell an empty text from a foreign one; item 028 rebuilds the path from `ItemLockFiles::folder()`.
- Nothing removes old lock files. One file per item that ever ran under a queue stays in `<F>/items`, a few hundred bytes each. A person may delete one when no run holds it; the next run makes it again.
- A person who deletes or swaps a held lock file can give two holders of one item, as item 025 says for slots. A swap between the check and the open is followed, as in item 025; the mode `0o700` keeps other users out. A `<F>/items` made by someone else keeps its mode, and a link named `items` is followed.
- Item 030 needs a listing of `items/` for its exit rule and to count children after a restart. It adds that as its own port (for example `ItemLockList::held_items() -> Result<Vec<(String, String)>, ToolError>`), which `ItemLockFiles` implements additively. It splits each name at its last `-` (fact 6) and ignores names that do not split into a valid project and id. `ItemLocks` stays as frozen here: a defaulted listing method would return an empty list and fail open.
- The run lock (item 012) does not tell a reader from a run: its `acquire` refuses on any `WouldBlock`. A read-only probe of the run lock for item 028 therefore needs item 012's adapter to take this item's shared-lock retry (an additive change with its own item) or another way to read it.
- Item 030 must treat a child's exit 1 from this refusal as "try again on a later plan", as item 026's Limits say for its refusals.
- Runs given different queue files never exclude each other, even for one item. One queue file per machine is the expected setup (spec-05).

## Frozen interface

```rust
// orq-core: new module `item_lock.rs`; `lib.rs` gains `mod item_lock;` and
// `pub use item_lock::*;` right after `pub use slotted::*;`.
use crate::{Areas, Clock, Refusal, Timestamp, ToolError};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The sleep between two takes that try again (item 027).
pub const ITEM_LOCK_POLL: Duration = Duration::from_millis(50);
/// How many takes `take_item_lock` makes in all (item 027).
pub const ITEM_LOCK_TRIES: u32 = 20;

/// What an item lock's text records (item 027).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemHolder { /* private: pid, project, id, areas, since */ }
impl ItemHolder {
    pub fn new(pid: u32, project: &str, id: &str, areas: Areas, since: Timestamp) -> ItemHolder;
    pub fn pid(&self) -> u32;
    pub fn project(&self) -> &str;
    pub fn id(&self) -> &str;
    pub fn areas(&self) -> &Areas;
    pub fn since(&self) -> Timestamp;
}

/// An item lock this process holds. Dropping it runs `release` once. `Send`, not `Sync`.
pub struct ItemLockGuard { /* private: path, release */ }
impl ItemLockGuard {
    pub fn new(path: &Path, release: Box<dyn FnOnce() + Send>) -> ItemLockGuard;
    /// The lock file.
    pub fn path(&self) -> &Path;
}
impl Drop for ItemLockGuard { /* calls `release` once */ }
impl std::fmt::Debug for ItemLockGuard { /* "ItemLockGuard { path: .., .. }" */ }

/// What `probe` saw: whether a run holds the lock, and the holder its text names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemLockState { /* private: held, holder */ }
impl ItemLockState {
    pub fn new(held: bool, holder: Option<ItemHolder>) -> ItemLockState;
    pub fn held(&self) -> bool;
    pub fn holder(&self) -> Option<&ItemHolder>;
}

/// One take's outcome.
#[derive(Debug)]
pub enum ItemLockTake {
    /// This process holds the lock and wrote its text.
    Taken(ItemLockGuard),
    /// A run holds it; `holder` is its text, when that is a line orq wrote.
    Held { path: PathBuf, holder: Option<ItemHolder> },
    /// Only readers hold it, for a moment.
    Read { path: PathBuf },
}

/// Port: the item locks of one queue file (item 027). Never gains a required method.
pub trait ItemLocks {
    /// One try; writes the text only when `Taken`.
    fn take(
        &self,
        project: &str,
        id: &str,
        areas: &Areas,
        since: Timestamp,
    ) -> Result<ItemLockTake, ToolError>;
    /// Read-only: `Ok(None)` when the lock file does not exist.
    fn probe(&self, project: &str, id: &str) -> Result<Option<ItemLockState>, ToolError>;
}

/// The item lock, tried again on `Read`, on `Held` without a holder, and on a holder not yet
/// read twice in a row (at most `ITEM_LOCK_TRIES` takes, `ITEM_LOCK_POLL` apart); every other
/// outcome but `Taken` is a refusal (item 027).
pub fn take_item_lock(
    locks: &dyn ItemLocks,
    clock: &dyn Clock,
    project: &str,
    id: &str,
    areas: &Areas,
    since: Timestamp,
) -> Result<ItemLockGuard, Refusal>;

// orq-adapter-journal: new module `item_locks.rs`; `lib.rs` gains `mod item_locks;` and
// `pub use item_locks::ItemLockFiles;` at its end.
use orq_core::{Areas, ItemLockState, ItemLockTake, ItemLocks, Timestamp, ToolError};

/// The item locks `<folder>/items/<project>-<id>.lock` (item 027).
pub struct ItemLockFiles { /* private: folder */ }
impl ItemLockFiles {
    /// Holds it; touches nothing. `folder`: `QueueSpec::folder()`, absolute (item 024).
    pub fn new(folder: &Path) -> ItemLockFiles;
    pub fn folder(&self) -> &Path;
}
impl ItemLocks for ItemLockFiles { /* Behavior */ }

// orq-cli: no new flag; `orq run <project> <item> --queue=<file>` takes the item lock.
```

`ItemLockFiles` is `Send + Sync` (fact 8). Error values are `ToolError::Failed { what: "item lock", detail }` with the details under Behavior. The texts are exactly those under Behavior. Every other public item keeps its signature and behavior. The PR names ADR-004.

The RED's stubs (they compiled, fact 8): the constants, `ItemHolder`, `ItemLockGuard`, `ItemLockState`, `ItemLockTake` and `ItemLocks` in full; `take_item_lock` names its six arguments in one `let _ = (...)` and returns `Err(Refusal::new("orq", "stub", "stub", "stub"))`; `ItemLockFiles::new` and `folder` in full; `take` and `probe` take `_`-prefixed arguments and return `Err(ToolError::Failed { what: "item lock".into(), detail: "stub".into() })`.

## Acceptance criteria (countable)

### In `orq-core` (`crates/orq-core/tests/item_lock.rs`)

Fixtures, with `use orq_core::*;`:
- `log`: one shared `Arc<Mutex<Vec<String>>>`.
- `FakeLocks` implements `ItemLocks`. `take(p, i, a, s)` pushes `take <p> <i> <a> <s>`, where `<a>` is `*` for a whole `Areas` and the names joined by `,` otherwise, then pops the next scripted answer (a test failure when none is left): `Taken` gives `Ok(Taken(ItemLockGuard::new(Path::new("/q.toml.orq/items/p1-901.lock"), release)))`, where `release` pushes `release`; `Held(h)` gives `Ok(Held { path: PathBuf::from("/q.toml.orq/items/p1-901.lock"), holder: h })`; `Read` gives `Ok(Read { path: <the same> })`; `Bad(d)` gives `Err(ToolError::Failed { what: "item lock".into(), detail: d.into() })`; `Other` gives `Err(ToolError::Missing { program: "x".into() })`. `probe` is never expected (a test failure).
- `FakeClock` implements `Clock`; `sleep(d)` pushes `sleep <d.as_millis()>`.
- `T0` = `Timestamp::from_unix_millis(1796565787120)` (`2026-12-06T14:03:07.120Z`). `A` = `Areas::named(&["cli", "slots"])`. `call` = `take_item_lock(&locks, &clock, "p1", "901", &A, T0)`. `TK` = `take p1 901 cli,slots 2026-12-06T14:03:07.120Z`. `S` = `sleep 50`. `LP` = `/q.toml.orq/items/p1-901.lock`.
- `H` = `ItemHolder::new(4242, "p1", "901", Areas::whole(), Timestamp::from_unix_millis(1796565787000))` (`2026-12-06T14:03:07.000Z`). `H2` = `ItemHolder::new(4141, "p1", "901", Areas::whole(), Timestamp::from_unix_millis(1796565787000))`.
- `RH` = `orq refused: another orq run holds item 901 of project p1 (pid 4242, since 2026-12-06T14:03:07.000Z)\nWhy: one orq run --queue per item; it holds the item lock /q.toml.orq/items/p1-901.lock\nNext: wait for that run to end, or, if pid 4242 is still that orq run (ps -p 4242), stop it with kill -INT 4242 (it stops its session and records the attempt as interrupted), then run orq run again`.
- `RN` = `orq refused: another orq run holds item 901 of project p1\nWhy: one orq run --queue per item; it holds the item lock /q.toml.orq/items/p1-901.lock, whose holder is not written yet or is not a line orq wrote\nNext: wait for that run to end, then run orq run again`.
- `RB` = `orq refused: the item lock of item 901 of project p1 is busy\nWhy: other processes read /q.toml.orq/items/p1-901.lock at each of orq's 20 tries\nNext: find the process that holds a read lock on /q.toml.orq/items/p1-901.lock (lsof lists the processes that have it open; a stopped orq status is one), let it end, then run orq run again`.
- "20 takes" means `log` holds exactly 39 lines: `TK`, then 19 times `S` and `TK`.

1. The values (a control: it passes before the GREEN). `ITEM_LOCK_POLL == Duration::from_millis(50)` and `ITEM_LOCK_TRIES == 20`. `H`'s accessors return its arguments (`areas()` is whole). `ItemLockState::new(true, Some(H.clone()))`: `held()` true, `holder()` `Some(&H)`; `ItemLockState::new(false, None)`: false, `None`. A guard built with `ItemLockGuard::new(Path::new(LP), release)`, where `release` adds 1 to an `Arc<AtomicUsize>`: `path()` is `LP`, the counter is 0 after `new`, `path()` and `format!("{guard:?}")` (which starts with `ItemLockGuard`), and 1 after `drop(guard)`.
2. Taken at the first try. Answers `[Taken]`. `call` is `Ok(g)` with `g.path() == LP`; `log` is exactly `[TK]`; after `drop(g)`, `log` is `[TK, release]`. With `Areas::named(&["x"])` instead of `A`, the logged areas are `x`.
3. Held, refused after the same holder is read twice. Each `call` is checked with `r.to_string()` exactly as given:
   - answers `[Held(Some(H)), Held(Some(H))]`: `Err(r)`, `r` is `RH`, `log` is exactly `[TK, S, TK]`;
   - answers `[Held(Some(H2)), Held(Some(H)), Held(Some(H))]`: `Err(r)`, `r` is `RH`, `log` is `[TK, S, TK, S, TK]`;
   - answers `[Held(Some(H)), Taken]`: `Ok(g)`, and `log` is `[TK, S, TK]` before `drop(g)`.
4. Held without a holder, and readers, at most 20 takes:
   - answers `[Read, Read, Taken]`: `Ok`, and `log` is exactly `[TK, S, TK, S, TK]`;
   - answers `[Held(None), Held(Some(H)), Held(Some(H))]`: `Err(r)`, `r` is `RH`, `log` is `[TK, S, TK, S, TK]`;
   - twenty `Held(None)`: `Err(r)`, `r` is `RN`, `log` is 20 takes;
   - twenty `Read`: `Err(r)`, `r` is `RB`, `log` is 20 takes;
   - nineteen `Read`, then `Held(Some(H))`: `Err(r)`, `r` is `RH`, `log` is 20 takes.
5. Port errors. Answers `[Bad("cannot create /q.toml.orq/items: boom")]`: `r.to_string()` exactly `orq refused: the item lock of item 901 of project p1 cannot be taken\nWhy: cannot create /q.toml.orq/items: boom\nNext: fix what the Why line says (orq keeps its item locks in the items folder next to the queue file), then run orq run again`, `log` `[TK]`. Answers `[Other]`: the same first and third lines, and the Why line `Why: Missing { program: "x" }`.

### In `orq-adapter-journal` (`crates/orq-adapter-journal/tests/item_lock_files.rs`)

Fixtures:
- `C` is a new folder of the case under `CARGO_TARGET_TMPDIR`, canonicalized and removed at the end. `F` = `C/q.toml.orq`, created by the test (`fs::create_dir`) unless a criterion says otherwise. `I` = `F/items`. `L` = `I/p1-901.lock`. `S` = `ItemLockFiles::new(&F)`; `X` and `Y` are two more `ItemLockFiles::new(&F)`.
- `P` = `std::process::id()`. `T0` as in the core fixtures; `T1` = `Timestamp::from_unix_millis(1796565800000)`. `A` = `Areas::named(&["slots", "cli"])`.
- `line(pid, project, id, areas, since)` = `json!({"v":1,"pid":pid,"project":project,"id":id,"areas":areas,"since":since}).to_string()` and `\n`, with `since` as its `to_string()`: the text a test writes itself. "`L` is `text(pid, project, id, areas, since)`" means: its bytes start with `{`, end in exactly one `\n` with no other `\n` or `\r`, and parse (`serde_json::from_slice`) to exactly that object. "Unchanged" compares whole bytes.
- `fail(d)` = `ToolError::Failed { what: "item lock".into(), detail: d.into() }`. `ItemLockTake` has no `PartialEq`: "is `Ok(Held { path: p, holder: h })`" means the result matches `Ok(ItemLockTake::Held { path, holder })` with `path == p` and `holder == h`, and "is `Ok(Read { path: p })`" likewise. "is `Taken`" means `Ok(ItemLockTake::Taken(g))` with `g.path() == L` (or the path the criterion names), and `g` is kept in a named variable until the criterion drops it.
- `hold(path)` opens `path` for read and write (no create) and calls `try_lock()`, which must be `Ok`; `read_lock(path)` opens it with `File::open` and calls `try_lock_shared()`, which must be `Ok`. Each returns the `File`, which keeps the lock until dropped.

6. Checks before any file. Each of these is `Err` with exactly that `fail`, for `take(.., &A, T0)` and, where no area is involved, for `probe` too:
   - `ItemLockFiles::new(Path::new("orq-027-relative.orq"))`, project `p1`, id `901`: `fail("item lock folder orq-027-relative.orq is not absolute")`. A drop guard removes `orq-027-relative.orq` (relative to the test's current folder) on every path, and the case asserts it does not exist before the guard runs;
   - `S`, project `P1`: `fail("project name P1 is not 1 to 40 of a to z, 0 to 9 and -, starting with a letter or digit")`; project `p_1`: the same with `p_1`;
   - `S`, id `9-1`: `fail("item id 9-1 is not 1 to 40 of a to z, 0 to 9 and _, starting with a letter or digit")`;
   - `S.take("p1", "901", &Areas::named(&["Cli"]), T0)`: `fail("area Cli is not 1 to 40 of a to z, 0 to 9, - and _, starting with a letter or digit")` (no probe for this one).
   Afterwards `I` does not exist.
7. The first take and its text. `S.take("p1", "901", &A, T0)` is `Taken`; `I` exists with `mode() & 0o777 == 0o700`; `L` is `text(P, "p1", "901", "cli,slots", T0)`. `S.take("p2", "901", &Areas::whole(), T0)` is `Taken` with path `I/p2-901.lock`, which is `text(P, "p2", "901", "*", T0)`. `I` then holds exactly those two files. In a second case folder where `F` is not created: `ItemLockFiles::new(&<F2>).take("p1", "901", &A, T0)` is `Err(Failed { what: "item lock", detail })` with `detail` starting `cannot create <F2>/items: `, and `F2` does not exist.
8. A second take is `Held`. `X` takes `p1`/`901` with `A`, `T0`. `Y.take("p1", "901", &Areas::whole(), T1)` is `Ok(Held { path: L, holder: Some(ItemHolder::new(P, "p1", "901", Areas::named(&["cli", "slots"]), T0)) })`, and `L` is unchanged. `Y.probe("p1", "901")` is `Ok(Some(ItemLockState::new(true, Some(<that holder>))))`.
9. Texts orq did not write give no holder. The test creates `I`. With `L` written whole by the test and held by `hold(L)`, `S.take("p1", "901", &A, T0)` is `Ok(Held { path: L, holder: None })` and `L` is unchanged, for each of: an empty file; `garbage`; `line(4242, "p1", "901", "cli", T0)` without its newline; the line with `"v":2`; the line with `"project":"p2"`; the line with `"id":"902"`; the line with `"areas":""`; the line with `"areas":"Cli"`; the line with `"pid":1`; the line with `"since":"yesterday"`. And for `line(4242, "p1", "901", "cli", T0)` with an extra key `"x":1`: `Held` with `Some(ItemHolder::new(4242, "p1", "901", Areas::named(&["cli"]), T0))`. For the texts with `"project":"p2"` and `"areas":"Cli"`, and for the extra-key text, `S.probe("p1", "901")` is `Ok(Some(ItemLockState::new(true, <the same holder as take gave>)))`. Each `hold` is dropped before the next text.
10. Release keeps the text; the next take rewrites it whole (a resume). `S` takes `p1`/`901` with `A`, `T0`, and the test reads `L`'s bytes `b1`. After `drop` of the guard: `L` is still `b1`; `S.probe("p1", "901")` is `Ok(Some(ItemLockState::new(false, Some(ItemHolder::new(P, "p1", "901", Areas::named(&["cli", "slots"]), T0)))))`; `hold(L)` succeeds and is dropped. Then `S.take("p1", "901", &Areas::whole(), T1)` is `Taken`, and `L` is `text(P, "p1", "901", "*", T1)` (shorter than `b1`; the whole-file parse shows no byte of `b1` is left). After its drop, `L`'s bytes are unchanged.
11. A reader never makes a take refuse. `S` takes and drops `p1`/`901` (`A`, `T0`); `b1` is `L`'s bytes. With `r = read_lock(L)` held: `S.take("p1", "901", &Areas::whole(), T1)` is `Ok(Read { path: L })`, `L` is still `b1`, and `S.probe("p1", "901")` is `Ok(Some(ItemLockState::new(false, Some(..))))` (a reader is not a holder). After `drop(r)`, `S.take("p1", "901", &Areas::whole(), T1)` is `Taken`.
12. The probe creates nothing. With `F` missing (a second case folder): `probe("p1", "901")` is `Ok(None)` and `F` does not exist. With `F` present and `I` missing: `Ok(None)`, and `I` does not exist. With `I` present (`fs::create_dir`) and `L` missing: `Ok(None)`, and `L` does not exist. While `X` holds `p1`/`901`, `S.probe("p1", "901")` returns `held() == true` and `L` is unchanged.
13. A lock path that is not a regular file is refused. `I` is created by the test. `L` is a symbolic link to `C/elsewhere`, which does not exist: `S.take("p1", "901", &A, T0)` is `Err(fail("cannot take <L>: not a regular file"))`, `S.probe("p1", "901")` is `Err(fail("cannot read <L>: not a regular file"))`, and `C/elsewhere` does not exist. `L` replaced by a folder: the same two `Err`.
14. Two threads. Two threads, each with its own `ItemLockFiles::new(&F)`, call `take("p1", "901", &A, T0)` once each, after a `Barrier` of 2, and return their whole `Result<ItemLockTake, ToolError>` through `join`. The main thread joins both before it drops anything: exactly one is `Taken` with path `L`, the other is `Ok(Held { path: L, holder })` with `holder` either `None` or `Some` with `pid() == P` (the loser may read before the winner wrote).

### In `orq-cli` (`crates/orq-cli/tests/run_item_lock.rs`)

Fixtures: `run_queue.rs`'s `QueueCase`, `Run`, `kill`, `read`, `exact` and fakes for item 901 (the RED copies them into this file; they are not shared). Additions:
- `F` = `R/queues/q.toml.orq`, `I` = `F/items`, `L` = `I/p1-901.lock`, `Q` as in item 026, `W` = `R/p1.orq/item-901`.
- `area(P, text)` replaces the line `Lane: mechanical` of `P/docs/items/item-901-readme-word.md` by `Lane: mechanical` and a new line `text`. `commit(P)` runs `git add --all` and `git commit -m area` in `P`.
- `lock_text(path)`: the file's bytes, which must end in exactly one `\n` with no other `\n`, parsed with `serde_json` to an object with exactly the keys `v`, `pid`, `project`, `id`, `areas`, `since`; returns `(pid, project, id, areas, since)` and checks `v == 1` and that `Timestamp::parse(since)` is `Some`.
- `free(path)`: the test's own read-and-write open of `path` gets `Ok` from `try_lock()` (then drops it). `taken(path)`: it gets `Err(TryLockError::WouldBlock)`.
- `mode(path)` = `fs::metadata(path).permissions().mode() & 0o777`.
- `line`, `T0`, `hold(path)` and `read_lock(path)` are the adapter fixtures', copied. `<L>` in a text is `L.display()`.
- Every orq run is started with `Run::start` (its pid is `run.child.id()`, its stdout and stderr are its files) and never with `output()`. Every wait polls every 50 ms with a deadline (30 s unless a criterion says otherwise), and fails at once with the run's output when the run it waits on has exited, as item 026's `Run::once` does. An end is `finish(Some(code), seconds)`, except where a criterion asks for another last line: then the test uses its own `try_wait` loop with that deadline, as `run_queue.rs`'s criterion 22 does, and checks empty stderr. Each `Run` gets its own name, and its guard ends every orq and fake group it started, on every path.
- Where a criterion says "the test creates `I`", it calls `fs::create_dir_all(I)` before its first run.

15. A run holds the lock until it exits and keeps its text. `area(P1, "Area: Slots, cli")`, `commit(P1)`; `sessions = 1`. `hold-p1` and `hold-pr-p1` exist. `t0` = now in Unix milliseconds. `A = Run::start(.., &[<Q flag>], "p1")`; once `R/events` holds `start p1`: `mode(I) == 0o700`; `lock_text(L)` is `(<A's pid>, "p1", "901", "cli,slots", s)` with `t0 <= s.unix_millis() <= now`; `taken(L)`; the test keeps `L`'s bytes `b`. The test removes `hold-p1`. Once `R/events` holds `pr-start p1`: `taken(L)` and `L` is still `b`. The test removes `hold-pr-p1`. `A.finish(Some(0), 60)`. Then `L`'s bytes are still `b`, `free(L)`, and `I` holds exactly `p1-901.lock`.
16. A second run of a held item is refused, naming the holder's pid (spec-05 criterion 24, second half). `sessions = 2`. `hold-p1` exists. `A = Run::start(.., &[<Q flag>], "p1")`; once `R/events` holds `start p1`, the test reads `(pid, _, _, _, s) = lock_text(L)` (`pid` is A's pid) and `j` = the bytes of `P1/.git/orq/journal.jsonl`. `B = Run::start(.., &[<Q flag>], "p1-b")`, `B.finish(Some(1), 30)`: B's stdout is empty and its stderr is exactly `orq refused: another orq run holds item 901 of project p1 (pid <pid>, since <s>)\nWhy: one orq run --queue per item; it holds the item lock <L>\nNext: wait for that run to end, or, if pid <pid> is still that orq run (ps -p <pid>), stop it with kill -INT <pid> (it stops its session and records the attempt as interrupted), then run orq run again\n`. Then `R/events` holds exactly one `start p1` line and no other line, `P1/.git/orq/journal.jsonl` is still `j`, `L` is unchanged, and no file under `F` is named `session-2.lock` or `runner-1.lock`. The test removes `hold-p1`; `A.finish(Some(0), 60)`.
17. Areas are frozen at the start, and a resume records them again from the worktree's file (spec-05 criterion 7; fact 2). `area(P1, "Area: b, cli")`, `commit(P1)`; `sessions = 1`. The test creates `I` and writes `line(4242, "p1", "901", "a,zzzzzzzzzzzzzzzzzzzzzzzzzzzzzz", T0)` into `L` (a kept text of an ended run, longer than the next one; not locked). `hold-item-901` exists.
    - `A = Run::start(.., &["--worktree", <Q flag>], "item-901")`. Once `R/events` holds `start item-901`: `lock_text(L)` is `(<A's pid>, "p1", "901", "b,cli", s)` (so the whole file is the new line), `taken(L)`, and the test keeps `L`'s bytes `b`.
    - Once `orq/session.json` in `W`'s git dir (`git rev-parse --path-format=absolute --git-dir` in `W`) is not empty, the test reads the session's pid from `R/pid-item-901`, sends SIGINT to A, and `A.finish(Some(130), 10)`; A's stderr starts `orq refused: orq run was interrupted`. The test waits, with a 10 s deadline, until that session's process group is gone (`kill -0 -<pid>` fails), as `run_queue.rs`'s criterion 25 does. Then `W` exists, `L` is still `b`, and `free(L)`.
    - The test replaces the line `Area: b, cli` by `Area: c` in `P1/docs/items/item-901-readme-word.md` (the main checkout), without a commit.
    - `B = Run::start(.., &["--worktree", <Q flag>], "item-901-b")`. Once `R/events` holds exactly two `start item-901` lines: `lock_text(L)` is `(<B's pid>, "p1", "901", "b,cli", s2)` with `s2` any valid time, `taken(L)`, and the test keeps `L`'s bytes `b2`. The test removes `hold-item-901`. B ends within 60 s with exit 0, empty stderr, and the last stdout line `orq: worktree <W> removed; item/901-readme-word stays`. Then `L` is still `b2` and `free(L)`.
18. Without `--queue`, with `--dry-run`, or refused before the lock, no item lock (a control: it passes before the GREEN). `Q` lists `p1`.
    - `orq run <P1> 901` (no `--queue`): exit 0 with `orq: done: item 901` last, and `F` does not exist.
    - In a second case: `orq run <P1> 901 --dry-run --queue=<Q>`: exit 0, and `F` does not exist.
    - In a third case: `orq run <P1> 901 --queue=<Q> --notify=/nonexistent`: exit 1, empty stdout, stderr's first line starts `orq refused: --notify names no program orq can run`; `F` is a folder (item 026's check made it), `I` does not exist, no fake was called for `p1` (`R/calls-p1` does not exist), and `P1/.git/orq` does not exist.

Criterion 16 holds a real run. Criterion 19 pins the binary's refusals on a lock the test holds itself, then a run that takes it, then an item file that cannot be loaded:

19. The test creates `I`. Bullets (a) to (c) each start `Run::start(.., &[<Q flag>], "p1-<a|b|c>")` while the test holds its lock, then `finish(Some(1), 30)`; the run's stdout is empty and its stderr is exactly the text given.
    - (a) `L` = `line(4242, "p1", "901", "*", T0)`, held by `hold(L)`: `orq refused: another orq run holds item 901 of project p1 (pid 4242, since 2026-12-06T14:03:07.120Z)\nWhy: one orq run --queue per item; it holds the item lock <L>\nNext: wait for that run to end, or, if pid 4242 is still that orq run (ps -p 4242), stop it with kill -INT 4242 (it stops its session and records the attempt as interrupted), then run orq run again\n`.
    - (b) `L` = `garbage`, held by `hold(L)`: `orq refused: another orq run holds item 901 of project p1\nWhy: one orq run --queue per item; it holds the item lock <L>, whose holder is not written yet or is not a line orq wrote\nNext: wait for that run to end, then run orq run again\n`.
    - (c) `L` = `line(4242, "p1", "901", "*", T0)`, not held, and the test holds `read_lock(L)` for the whole run: `orq refused: the item lock of item 901 of project p1 is busy\nWhy: other processes read <L> at each of orq's 20 tries\nNext: find the process that holds a read lock on <L> (lsof lists the processes that have it open; a stopped orq status is one), let it end, then run orq run again\n`.
    After each of (a) to (c): `L` is unchanged, `R/calls-p1` does not exist, `P1/.git/orq` does not exist, and `F` holds no `session-*.lock` or `runner-*.lock` file; the test drops its lock before the next bullet.
    - (d) With no lock of the test left, `D = Run::start(.., &[<Q flag>], "p1-d")`, `D.finish(Some(0), 60)`, and `lock_text(L)` is `(<D's pid>, "p1", "901", "*", s)`, with `free(L)`.
    - (e) In a second, fresh `QueueCase` (the second case of criterion 19): `area(P1, "Area: Bad Name!")`, `commit(P1)`. `E = Run::start(.., &[<Q flag>], "p1-e")`, `E.finish(Some(1), 30)`: E's stdout is empty, its stderr's first line is exactly `orq refused: item file docs/items/item-901-readme-word.md cannot be read` (fact 4), `lock_text(L)` is `(<E's pid>, "p1", "901", "*", s)`, `free(L)`, `R/events` holds no `start p1` line, and `P1/.git/orq` does not exist.

### Locked cases the change could affect

None changes, and none is expected to fail:
- `crates/orq-cli/tests/run_queue.rs` (item 026). Criteria 13 to 16 and 24 end at usage, the queue checks or the folder check, before the item lock, so `F` still does not exist where they say so. Criteria 17 to 22 and 25 run `p1` and `p2` (two lock files, never one item twice), and their slot checks look only at `session-<k>.lock` and `runner-<k>.lock` directly in `F` (item 026 Limits), so `F/items/` changes nothing. Criterion 21's single run takes `p1-901.lock`, which no one holds. Criterion 22's `--worktree` run is fresh, so `W` does not exist at the take and the areas come from `p1`. Criterion 23 runs without `--queue`.
- the `--notify` cases of `run_caps.rs` and `run_merge_wait.rs` (item 020), and every other `run_*.rs` case: without `--queue`, `run` is as today;
- `crates/orq-core/tests/slot_types.rs`, `slotted.rs`, `queue_*.rs`, and `crates/orq-adapter-journal/tests/slot_files.rs` and `journal_*.rs`: nothing they call changes;
- `orq-arch`'s `every_crate_follows_the_blueprint`: no crate or dependency changes;
- `crates/orq-adapter-item-files/tests/item_areas.rs`'s `real_items_load_and_item_023_declares_item_files_while_old_fixtures_hold_whole`, which loads every file in `docs/items`: this file loads (`Area: cli, slots`, fact 10).

## Expected size

19 criteria, one test case each, except criterion 19, which is two cases (bullets (a) to (d), and bullet (e) in its own fresh case): 20 new cases, the most this item allows, and no changed case (552 locked cases stay). Two are controls that pass before the GREEN (criteria 1 and 18). Budget per criterion:
- criteria 1 to 5 (`orq-core`): 1 each (5);
- criteria 6 to 14 (`orq-adapter-journal`): 1 each (9);
- criteria 15 to 17 (`orq-cli`, real runs): 1 each (3);
- criterion 18 (`orq-cli`, control): 1 (1);
- criterion 19 (`orq-cli`, test-held locks and a run; an unreadable item file): 2 (2).

That is 20 cases, the budget this item allows. Criterion 19's bullets (b) and (c) each wait about 1 s for orq's 20 tries; criteria 15 to 17 each take a few seconds of fake runs. If the RED cannot cover a criterion within its budget, it stops before `shipcraft red` and reports.
