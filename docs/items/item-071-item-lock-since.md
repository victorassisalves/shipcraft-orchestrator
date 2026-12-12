# Item 071: a queue run records the item lock's `since` at the try that takes it (0.2 Flow)

Area: cli, slots

Fixes release: shipcraft-orchestrator-v0.39.0

A fix of shipped behavior: item 069's, which merged as d8e5480 (#114) and shipped in release 0.39.0 (`git tag --contains d8e5480 --sort=v:refname | head -1` prints `shipcraft-orchestrator-v0.39.0`). `orq run --queue` reads the item lock's `since` once, before its first try (`crates/orq-cli/src/main.rs:789`), and `take_item_lock` passes that same `since` to each of up to 20 tries, 50 ms apart (`crates/orq-core/src/item_lock.rs:112-203`). A run that waits for the lock, for example while `orq status`, `orq pending` or `orq answer` reads the lock, writes a `since` from before the wait. Item 069 spends a `retry` only when the lock's `since` is at or after the answer's `at` (`crates/orq-core/src/pending.rs:818-831`). So a `retry` given while a run waited for the lock is not spent by that run. If that run then ends with no new journal row, `orq status` still shows the `retry` and the queue starts the item once more. This also breaks the reason item 069 gives for its step 5 (`docs/items/item-069-answers.md:150`). This item adds `take_item_lock_now`, which reads a `WallClock` right before each try, and `orq run --queue` calls it.

Status: draft by Claude for the RED. Victor delegated the delivery of the 0.2 items autonomously (item 049's Status), and on 2026-12-11 said to go on autonomously with everything ("segue autonomo com tudo"). So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the fix reads the wall clock at each try, right before that try's `ItemLocks::take`, so the text the lock keeps names the try that took it. The port `ItemLocks` (`crates/orq-core/src/item_lock.rs:101-110`) and the adapter (`crates/orq-adapter-journal/src/item_locks.rs:155-249`) do not change.
- choice 2: a new core function, `take_item_lock_now(locks, clock, wall, project, id, areas)`, beside today's `take_item_lock`, which is kept as it is. The core's `Clock` port only sleeps and "Never gains a required method" (`crates/orq-core/src/pr.rs:108-111`). The time port is `WallClock` (`crates/orq-core/src/journal.rs:131-133`), and the binary's `SystemClock` implements both (`crates/orq-cli/src/main.rs:65-83`). The locked case file `crates/orq-core/tests/item_lock.rs` calls `take_item_lock` with a `since` (lines 111-120 and 179) and expects the same `since` at every try (`tries`, 124-130), as item 027 says (`docs/items/item-027-item-lock.md:173`). Changing that function's parameter would change locked cases and item 027's rule, so a new function is added. The binary then has to be shown to call it, which criterion 4 does.
- choice 3: the texts do not change. Every refusal of `take_item_lock` is the same text from `take_item_lock_now`, word for word; criteria 2 and 3 pin three of them (a lock that cannot be taken, a holder seen twice, a reader at every try). The holder line keeps its format. Its `since` is now the time of the try that took the lock, not the time the run began to wait.
- choice 4: the `Fixes release:` line names `shipcraft-orchestrator-v0.39.0`. The defect is item 069's: `pending_current_answer`'s spend by the lock's `since` (`crates/orq-core/src/pending.rs:828-829`) and the step 5 reasoning (`docs/items/item-069-answers.md:150`); `orq run --queue`'s `since` read before the tries (`crates/orq-cli/src/main.rs:789`) is item 027's, harmless until item 069 read it. Release 0.39.0 (411471e, #115) is the first tag that contains d8e5480; while this file was drafted no tag did yet, and the tag appeared before it was finished (fact 1). No `Reported at:` line: the independent check that found the defect gave a date (2026-12-11), not a time. orq reads the line and runs `shipcraft red --fix --fixes-release shipcraft-orchestrator-v0.39.0` (item 040).
- choice 5: no escape record in this item. The defect fits `docs/escapes/README.md`: it got past PR 114's RED, GREEN and review and shipped in 0.39.0, and the README's form for "a defect found by an audit of main while an item was drafted" fits the independent check, read as an audit made while this item was drafted: id `A1-item071`, Probe sha 411471e, PR final sha `none (found on main)`, Release `shipcraft-orchestrator-v0.39.0`, as item 068 did for `A1-item067` (`docs/items/item-068-symlinked-writes.md`, choice 7 and Process). The record is left out because the README asks each record for "a self-contained script with fake tools only" that reproduces at the pre-fix sha, and this item has none: the defect needs a reader holding a shared lock on the item lock file across the run's first tries, which criterion 4 does in Rust; a script would need its own lock holder and its own timing check, neither written nor measured here. Open decision (b).
- choice 6: the Area line is `cli, slots`, item 027's (the item lock) (`docs/items/item-027-item-lock.md:3`). Item 070 (the notifications, item 069's Limits L1) is drafted beside this item, not yet on main, with `Area: queue, pending, notify, cli`; the two share `cli` (`crates/orq-cli/src/main.rs`: item 070 changes `GatheredFacts` and `queue`, this item only `item_lock` and line 24). This item merges first and item 070 rebases over it: this item fixes a shipped defect, it is about 31 product lines against item 070's about 233 (its draft's Expected size), and item 070 notifies of waits whose `retry` answers this item makes spent correctly. Item 070's `main.rs` line citations after line 789 move up by one (the removed `since` line), so its RED re-reads them. Both items also change the `use orq_core::{...}` list (`crates/orq-cli/src/main.rs:17-25`): this item line 24, item 070 its imports (its Expected size), so item 070's GREEN may have to resolve a text conflict there. Item 070's draft says "Whichever merges second rebases" (its fact 1); the orchestrating session aligns it with this order.
- choice 7: item 069's step 5 sentence gains, in the GREEN commit, a clause naming this item (Behavior, "Docs"). It describes what the fix makes true, so it goes with the fix, as item 068 put its spec texts in its GREEN (item 068 choice 9).

Open decisions for Victor (the orchestrating session took them as above; (a) is raised in the PR, (b) is settled before the docs commit, since its yes changes that commit):
- (a) choice 1 narrows the race and does not close it (Limits, L1). Inside one try, the clock is read and then `take` makes its checks and its `try_lock` (`crates/orq-adapter-journal/src/item_locks.rs:163-208`). An `orq answer` whose `at` (a later millisecond), view and probe of this lock all fit in that gap still leaves the `retry` unspent. Today the gap is the whole wait, up to about 1 s. After this item it is one try's file checks, a few microseconds by reading, while the view runs git in every project. Closing it means reading the time after `try_lock` inside the adapter, which changes the port `ItemLocks::take` (`crates/orq-core/src/item_lock.rs:101-108`) and the locked adapter cases that call it with a `since` (`crates/orq-adapter-journal/tests/item_lock_files.rs`). A later item can do that.
- (b) choice 5: whether this defect, which got past PR 114's review and shipped in 0.39.0, gets the escape record `A1-item071` (the audit-of-main form of `docs/escapes/README.md`, as `A1-item067`). If yes, the orchestrating session decides it before the docs commit, not in the PR: the record, with a reproduction script adapted from criterion 4, and its README row (Release `shipcraft-orchestrator-v0.39.0`, Fixed by item 071) go in the docs commit before the RED, as item 068's did, so they survive a benchmark revert of the fix.

The file is `docs/items/item-071-item-lock-since.md`, so the branch is `item/071-item-lock-since`. Run it with plain `orq run`, or with a queue entry without `--draft`, from main at 411471e (release 0.39.0) or later. 411471e changes only `.release-please-manifest.json`, `CHANGELOG.md` and `version.txt` after d7385ae, so every line cited at d7385ae holds there.

Sources:
- AGENTS.md (the Shipcraft block; the `--fix` rule; about 40 new cases; locked tests; format and lint), the cap of 24 the items use beside it, `.shipcraft/briefs/red.md` (two cases per rule; controls are fine) and `green.md`.
- Item 069 (`docs/items/item-069-answers.md`: choice 6, how a `retry` is spent; step 5 at line 150; Limits L3, L4 and L13), item 027 (`docs/items/item-027-item-lock.md`: the holder text at 104-105, `take_item_lock` at 147-173, choice 5's refusals after the take at 21), item 028 (`held_areas`), item 040 (`Fixes release:`).
- Code read at d7385ae:
  - `crates/orq-core/src/item_lock.rs`: `ITEM_LOCK_POLL` and `ITEM_LOCK_TRIES` 5-6, `ItemHolder::since` 38-40, the port `ItemLocks` 101-110, `take_item_lock` 112-203 (the take 127, the sleep 200);
  - `crates/orq-core/src/pr.rs:108-111` (`Clock`), `crates/orq-core/src/journal.rs:131-133` (`WallClock`);
  - `crates/orq-core/src/pending.rs:818-831` (`pending_current_answer`, the spend at 828-829);
  - `crates/orq-core/src/status.rs`: `held_areas` 97-115 (the `since` compared with the last start row at 110-114), the lock's `since` passed to `pending_current_answer` 645-658;
  - `crates/orq-core/src/queue.rs`: step 2 (running; a live start of this process counts, 676-678, filled at 589-607), step 10 (`StartedHere`'s time against the `retry`, 726-735);
  - `crates/orq-core/src/queue_loop.rs:324-331` (`Started::at`, the wall clock before the spawn);
  - `crates/orq-cli/src/main.rs`: the import of `take_item_lock` 24, `SystemClock` 65-83, `item_lock` 761-798 (the areas 778-788, `since` 789, the call 790-797), its caller 933;
  - `crates/orq-cli/src/answer.rs:46-52` (`at`, then the view, then `pending_answer`);
  - `crates/orq-adapter-journal/src/item_locks.rs`: `take` 155-249 (the checks 163-207, `try_lock` 208, `Read` after a shared lock 211-219, the holder line 225-238), `probe` 251-280 (its shared lock 272).
- Tests read at d7385ae: `crates/orq-core/tests/item_lock.rs` (the fixture 12-131, criteria 1 to 3 of item 027), `crates/orq-cli/tests/run_item_lock.rs` (the holder checks 378-396 and 439-446, `read_lock` 406-410, the `since` bounds 488, the refusal after the take 659-677), `crates/orq-cli/tests/fixtures/run_support.rs` (`Case`, `clean_command`, `child_path`, `quote`, `fixture`, `text`).

## Discovery card

- Problem:
  - `orq run --queue` reads the item lock's `since` before its first try (`crates/orq-cli/src/main.rs:789`), and every try passes that same value (`crates/orq-core/src/item_lock.rs:127`). A run that finds the lock busy, held or read, sleeps 50 ms and tries again, up to 20 times. When it takes the lock, its text names when it began to wait.
  - Item 069 spends a `retry` when the lock's `since` is at or after the answer's `at` (`crates/orq-core/src/pending.rs:828-829`). A run waits when another process reads the lock at its try, as `orq status`, `orq pending` and the queue's own gathering do (`crates/orq-adapter-journal/src/item_locks.rs:211-219` and 272), or holds it with no readable line yet. An `orq answer` that reads its `at` and builds its view during that wait (`crates/orq-cli/src/answer.rs:46-52`) sees the item not running, so it is accepted, with an `at` later than the `since` the run already read. The run that then takes the lock does not spend it.
  - An answer ends at the item's next journal row (item 069 choice 5), so the leftover `retry` matters when that run ends with no new row. That happens when the run is refused after the take, for example on an item file it cannot read (`crates/orq-cli/tests/run_item_lock.rs:659-677`). Item 027 choice 5 lists the other refusals after the take; which of them write no row was not checked here. Then `orq status` and `orq pending` still show the item as answered `retry` and able to start, and `orq queue` starts it once more. Step 10 does not hold it, since that queue's start came before the answer (`crates/orq-core/src/queue.rs:726-735`).
  - Item 069's step 5 says a run that takes the lock after the view "records a `since` ... not older than `at`" (`docs/items/item-069-answers.md:150`). Today that is true only for a run that takes the lock at its first try.
- Success signal, with real git, a fake `shipcraft` and the real binary:
  - A shared lock held on `<Q>.orq/items/p1-901.lock` from before `orq run <p1> 901 --queue=<Q>` starts until 500 ms after it starts. The lock's kept text then has a `since` at or after a time the test read at 400 ms, while it still held the lock (criterion 4).
  - At the core, a `take_item_lock_now` that takes the lock at its n-th try passes the n-th clock reading to that try. Each try's take comes right after one clock read. The refusal texts are today's.
- Out of this item:
  - closing the last gap inside one try (Limits, L1; open decision (a));
  - a `retry` whose run is refused before it takes the item lock (item 069's L3);
  - the queue's start time (`Started::at`, `crates/orq-core/src/queue_loop.rs:324-331`), which stays the time before the spawn (Limits, L2);
  - the run lock's own `since` (item 012), which is not read with answers.
- Process:
  - Before the RED, the orchestrating session commits this file on main as one docs commit, after `cargo test -p orq-adapter-item-files --locked` passes with it in `docs/items/`.
  - The RED writes two new test files, `crates/orq-core/tests/item_lock_since.rs` and `crates/orq-cli/tests/run_item_lock_since.rs`, and changes no existing test file. If it cannot, it stops and reports.
  - Stub (Frozen interface), in `crates/orq-core/src/item_lock.rs`, with `WallClock` added to the file's `use crate::{...}` line: `take_item_lock_now` returns `take_item_lock(locks, clock, project, id, areas, wall.now())`. That is today's behavior, one read before the first try. No stub in `orq-cli`: the binary keeps calling `take_item_lock` until the GREEN.
  - At RED, criterion 2 is the control and passes with the stub. Criteria 1, 3 and 4 fail. If the control fails, another criterion passes, or a locked case fails, the RED stops and reports before `shipcraft red`.
  - The RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`, then, if it locks the RED itself, `shipcraft red --fix --fixes-release shipcraft-orchestrator-v0.39.0` (choice 4), and commits the tests, the stub and the lock in one commit, `test: RED for item 071`.
  - The GREEN implements `take_item_lock_now` (Behavior), changes `item_lock` in `crates/orq-cli/src/main.rs` to call it, edits item 069's step 5 (Behavior, "Docs"), runs `cargo fmt` and clippy, and makes one commit.

## Measured for this item

Checked on 2026-12-11 on macOS (Darwin 27.2.0) with the pinned toolchain (rustc 1.99.1), in a `git archive` copy of main d7385ae in the session's scratch folder, with its own target folder, deleted afterwards. Nothing ran in the real checkout. No agent, no real `shipcraft` and no `gh` ran; criterion 4's fake `shipcraft` did.

1. The release. When drafting began, `git tag --contains d8e5480` printed nothing and `origin/main` was d7385ae. After `git fetch --tags`, before this file was finished, it printed `shipcraft-orchestrator-v0.39.0`, and `origin/main` was 411471e, `chore(main): release shipcraft-orchestrator 0.39.0 (#115)`, whose diff from d7385ae touches only `.release-please-manifest.json`, `CHANGELOG.md` and `version.txt` (choice 4).
2. The defect, through the binary. Criterion 4, as written below, ran six times on the stub build, which behaves as main does here. Each run failed, with a `since` 114 to 251 ms before the test's 400 ms mark: the run read `since` about 150 ms after the spawn (about 290 ms in the first run after a rebuild) and then waited on the reader's lock. An earlier version of the case, with its mark at 700 ms and the release at 800 ms, failed three times out of three at the stub, 537 to 548 ms before the mark.
3. The fix. On a copy with the fix under Behavior, criterion 4 passed six times out of six. The `since` was 96 to 158 ms after the mark, so at most 58 ms after the release at 500 ms (about one 50 ms poll and the try's own work), and the run ended 43 to 182 ms later. The 700 and 800 ms version passed five times out of five, 123 to 155 ms after its mark. Criteria 1 to 3 passed. With the stub, criterion 2 passed and criteria 1 and 3 failed: each showed one clock read and the same `since` at the second try.
4. Locked cases. On the fixed copy, `cargo test --workspace --locked --no-fail-fast` ran 1,123 cases, the four new ones included (with the 700 and 800 ms timing): 1,123 passed, 0 failed. Criterion 4's final 400 and 500 ms timing ran only alone (facts 2 and 3), not under the whole workspace's load. `crates/orq-core/tests/item_lock.rs` passes since `take_item_lock` is unchanged. `cargo fmt --all -- --check` printed nothing, and `cargo clippy --workspace --all-targets --locked -- -D warnings` exited 0.
5. Sizes after `cargo fmt`. `crates/orq-core/src/item_lock.rs` gained 27 lines and lost 2: the new function, a private loop both functions share, and the `use` line. `crates/orq-cli/src/main.rs` gained 3 and lost 4: the import, the call, and the removed `since` line. Tests: `item_lock_since.rs` 185 lines, `run_item_lock_since.rs` 138.
6. The trigger. A shared lock held while a run tries gives `Read` at each try (`crates/orq-adapter-journal/src/item_locks.rs:211-219`), and `probe` takes exactly such a lock (272). `orq status`, `orq pending`, `orq answer` and `orq queue` read lock files through `probe` while they build their views. So the wait criterion 4 makes is one another reader causes. An `orq answer` alone does not trigger the defect: its `at` is read before its view (`crates/orq-cli/src/answer.rs:46-47`), and a run reads its `since` right before its first try (`crates/orq-cli/src/main.rs:789-790`). So when that answer's own probe is what first blocks the run, the `since` is already at or after the `at`, but for the gap of L1. The defect needs a wait that began before the answer's `at`.
7. `cargo test -p orq-adapter-item-files --locked` passed with this file, `Fixes release:` line included, in the `docs/items/` of a `git archive` copy of 411471e, so its header, its area, its release line and its card load.

## Choices

1. Why per try (choice 1). The kept text has to name the time the run took the lock: item 069 reads it as "this run started at or after the answer". The run's first journal row and its run lock come after the item lock (`docs/items/item-027-item-lock.md:105`; item 027's fact 5), so a `since` read right before the take that succeeds still comes before every row of the run. `held_areas` compares that `since` with the item's last start row (`crates/orq-core/src/status.rs:110-114`) and keeps working: a run's own start rows are still at or after its `since`.
2. Why not after the take (choice 1, open decision (a)). The adapter writes the holder line, `since` included, right after `try_lock` (`crates/orq-adapter-journal/src/item_locks.rs:208-238`). Reading the time after the lock is held means the adapter reads it, so the port `take(project, id, areas, since)` changes. That is a larger item, and it changes locked adapter cases.
3. Why a new function (choice 2). It keeps `take_item_lock`'s locked contract ("`since` is passed unchanged to every try") and its two call sites in the locked case file (`crates/orq-core/tests/item_lock.rs:112` and 179). One private loop serves both functions, so the texts and the tries stay the same code.
4. Why no queue change (Limits, L2). A start of this queue process that is still alive is `Running` at step 2 (`crates/orq-core/src/queue.rs:589-607` and 676-678), before step 10. Once that child has taken the lock with the fixed `since`, the `retry` is spent by item 069's rule, whatever step 10 says about the start's time.

## Behavior

### `take_item_lock_now` (`crates/orq-core/src/item_lock.rs`)

For try `n` from 1 to `ITEM_LOCK_TRIES`: `since` = `wall.now()`, then `locks.take(project, id, areas, since)`. Everything else is `take_item_lock` (`docs/items/item-027-item-lock.md:147-173`): the same answers, the same refusals and texts, the same `clock.sleep(ITEM_LOCK_POLL)` between tries, and `Ok(guard)` at the first `Taken`. `wall` is read exactly once per try, right before that try's take, and nowhere else. Nothing else is called, printed or written.

`take_item_lock` keeps its behavior. The GREEN may make both functions call one private loop that takes the `since` of each try from a closure. The measured copy did this: `take_item_lock` passes one that returns its `since`, and `take_item_lock_now` passes one that calls `wall.now()`.

### `orq run --queue` (`crates/orq-cli/src/main.rs`)

`item_lock` drops `let since = SystemClock.now();` and calls `take_item_lock_now(&ItemLockFiles::new(&spec.folder()), &SystemClock, &SystemClock, name, item, &areas)`. The import on line 24 names `take_item_lock_now` in place of `take_item_lock`, since nothing else in the binary calls `take_item_lock`. Nothing else in the binary changes.

### Docs (in the GREEN commit)

In `docs/items/item-069-answers.md`, step 5 (line 150), two edits:
- replace `` (`crates/orq-cli/src/main.rs:786`) `` (it occurs once in the file) with `` (`take_item_lock_now`, `crates/orq-core/src/item_lock.rs`) ``; the cited line was already stale (the read is at `main.rs:789`), and after the GREEN the binary has no such line;
- right after the sentence that ends "so it spends the `retry`.", add one space and this text, exactly:

```text
(This holds from item 071, which reads the item lock's `since` at the try that takes it; before item 071, a run that waited for the lock recorded the time it began to wait. A gap of one try's file checks stays: item 071's Limits, L1.)
```

Nothing else in that file changes. Fact 6 (line 88) keeps its "`since` = the wall clock then (`main.rs:786`)" as written: it is a fact measured at item 069's base, and step 5's new clause says what changed.

## Limits and open points for later items (not tested here)

- L1: the gap inside one try. Between `wall.now()` and `try_lock`, `take` checks the area names, the folder and the leaf, and opens the file (`crates/orq-adapter-journal/src/item_locks.rs:163-207`). An `orq answer` that reads `at` in a later millisecond and builds its whole view, including its probe of this lock, inside that gap leaves the `retry` unspent, as today. A process paused right there, for example a stopped `orq run`, makes the gap as long as the pause. Open decision (a).
- L2: the queue's start time (`Started::at`) stays the wall clock before the spawn (`crates/orq-core/src/queue_loop.rs:324-331`). It is used only by step 10, for a start that is no longer alive (Choices 4).
- L3: no binary case covers the whole chain with a refused item, an `orq answer`, a run that waits and a second plan. Criterion 4 pins the binary's `since`, and item 069's criteria 2 and 17 pin the spend for a given `since`.
- L4: criterion 4 depends on timing, with both margins measured (facts 2 and 3). At the base it fails only if the run reads its `since` before the 400 ms mark: measured about 150 ms after the spawn, about 290 ms on a first run after a rebuild, so a startup slower than 400 ms makes it pass at the base, and the RED reports that. On the fixed build it fails only if the test's own sleeps overshoot the run's twenty tries: the release at 500 ms against tries from the run's first try (about 150 ms) to about 950 ms after it, about 600 ms of slack. The mark and the release sit there to balance the two; the earlier 700 and 800 ms left about 540 ms at the base and about 310 ms on the fixed build. The 400 and 500 ms version was not run under the whole workspace's load (fact 4). No earlier point the test can observe exists to anchor the mark on instead of the spawn: without `--draft`, `draft_refusal` returns before it calls `shipcraft` (`crates/orq-cli/src/main.rs:825-828`), and nothing else of the run calls it before the item lock (895-933), which is the run's first action after its checks.

## Frozen interface

New in `crates/orq-core/src/item_lock.rs`, re-exported from `orq_core` as today (`pub use item_lock::*;`, `crates/orq-core/src/lib.rs:2533`):

```rust
/// Item 071: takes the item lock as `take_item_lock` does, with the holder's `since` read from
/// `wall` at each try, right before that try's take.
pub fn take_item_lock_now(
    locks: &dyn ItemLocks,
    clock: &dyn Clock,
    wall: &dyn WallClock,
    project: &str,
    id: &str,
    areas: &Areas,
) -> Result<ItemLockGuard, Refusal>;
```

The `orq` binary: `orq run <project> <item> --queue=<file>` as today. Its item lock's kept text is today's line, with `since` the time of the try that took the lock.

Unchanged and called by the tests, as at d7385ae: `take_item_lock`'s refusal texts, `ItemLocks`, `ItemLockTake`, `ItemLockGuard` (`new`, `path`), `ItemHolder::new`, `ItemLockState`, `Clock`, `WallClock`, `Timestamp` (`from_unix_millis`, `parse`, `unix_millis`, its `Display`), `Areas` (`named`, `whole`, `is_whole`, `names`), `Refusal`'s `Display`, `ToolError::Failed`, `ITEM_LOCK_POLL`, `ITEM_LOCK_TRIES`; `fixtures/run_support.rs`'s `Case`; `std::fs::File::try_lock_shared`.

## Acceptance criteria (countable)

Each criterion is one `#[test]` function with the name given. "Fails at the base" means with the stub of Process, and holds for every criterion but the control (2).

### The core (`crates/orq-core/tests/item_lock_since.rs`)

Fixture: a copy of `crates/orq-core/tests/item_lock.rs`'s `FakeLocks`, `FakeClock`, `Answer` (`Taken`, `Held`, `Read`, `Bad`), `h(pid)`, `LP` and the texts `RH` and `RB`, all writing to one shared log. `FakeLocks` logs `take <p> <i> <areas> <since>` and `FakeClock` logs `sleep <ms>`, as there. A `FakeWall` returns `t(50 * k)` at its k-th read, counting from 0, where `t(n)` = `Timestamp::from_unix_millis(1796565787120 + n)`, and logs `now <that time>`. The log is cloned out of its mutex before each comparison, so a failed comparison never holds the lock while a guard's release runs. Every call is `take_item_lock_now(&locks, &clock, &wall, "p1", "901", &Areas::named(&["cli", "slots"]))`. `tries(n)` is the log of `n` tries: for each k from 0 to n-1, `sleep 50` first unless k is 0, then `now t(50k)` and `take p1 901 cli,slots t(50k)`.

1. `the_try_that_takes_the_lock_records_the_clock_read_right_before_it`. For each of `[Read, Taken]`, `[Held(None), Taken]` and `[Held(Some(h(4141))), Held(Some(h(4242))), Read, Taken]`: the call returns a guard whose `path()` is `LP`, and the log is exactly `tries(n)`, `n` being the number of answers. After the guard is dropped, the log is `tries(n)` and `release`. Fails at the base: one `now`, and the second take carries `t(0)`.
2. `a_first_try_reads_the_clock_once` (control). `[Taken]`: the log is `tries(1)`. `[Bad("cannot take /q.toml.orq/items/p1-901.lock: Permission denied (os error 13)")]`: the refusal's text is exactly `orq refused: the item lock of item 901 of project p1 cannot be taken`, `Why: cannot take /q.toml.orq/items/p1-901.lock: Permission denied (os error 13)`, `Next: fix what the Why line says (orq keeps its item locks in the items folder next to the queue file), then run orq run again`, joined by newlines, and the log is `tries(1)`.
3. `refusals_after_several_tries_keep_their_texts`. `[Held(Some(h(4242))), Held(Some(h(4242)))]`: the refusal is `RH` and the log is `tries(2)`. Twenty `Read`: the refusal is `RB` and the log is `tries(20)`. Fails at the base: the log.

### The binary (`crates/orq-cli/tests/run_item_lock_since.rs`)

Fixture: `Case` from `fixtures/run_support.rs` (`#[path]`, `#[allow(dead_code)]`, as `run_item_lock.rs` does). `P1` = `<root>/p1`, made with `init_at`. In it go `.shipcraft.toml` (`fixtures/shipcraft.toml`), `.shipcraft/briefs/red.md` (`fixtures/brief-red.md`) and `.shipcraft/briefs/green.md` (`fixtures/brief-green.md`), as `crates/orq-cli/tests/run_item_lock.rs:51-63` does, `README.md` = `teh word\n`, and `docs/items/item-901-readme-word.md` = `fixtures/item-901-readme-word.md` with `Lane: mechanical` replaced by `Lane: mechanical\nArea: Bad Name!`, an item file `orq` cannot load. Then `git add --all` and `git commit -m baseline`. `<root>/bin/shipcraft` is a mode 755 script: `#!/bin/sh`, then `case "$1" in status) /bin/cat <quote(fixture("status.txt"))> ;; *) exit 97 ;; esac`. `Q` = `<root>/queues/q.toml` = `[limits]\nsessions = 1\nrunners = 1\n[projects.p1]\npath = <the JSON string of P1>\n`. `<root>/tmp` exists. `L` = `<root>/queues/q.toml.orq/items/p1-901.lock`, made with its folders, holding `{"v":1,"pid":4242,"project":"p1","id":"901","areas":"*","since":"2026-12-06T14:03:07.120Z"}` and a newline. The command is `clean_command(BIN, P1)` with `PATH` = `child_path()`, `TMPDIR` = `<root>/tmp`, `ORQ_SESSION` and the seven `GH_*`/`GITHUB_*` variables of `run_item_lock.rs`'s `command` removed, and arguments `run <P1> 901 --queue=<Q>`, with stdout and stderr piped.

4. `a_queue_run_that_waits_for_its_item_lock_records_the_time_it_took_it`.
   - The test opens `L` read-only and takes a shared lock on it with `try_lock_shared`, as `orq status` does while it reads.
   - It reads `Instant::now()`, spawns the command, and sleeps until 400 ms after that instant. It then reads `mark` = the wall clock in Unix milliseconds, sleeps until 500 ms after that instant, and drops its file, which releases the lock.
   - It waits for the run by polling `try_wait` up to a 30 s deadline, as `run_item_lock.rs`'s `finish_raw` does (`crates/orq-cli/tests/run_item_lock.rs:322-338`), and kills and reaps the child if the deadline passes or an assertion fails before it exits (as that file's `Drop`, 346-358); it reads stdout and stderr only after the child exits. Then it reads `after` = the wall clock in milliseconds.
   - The run exits 1 with empty stdout. Its first stderr line is `orq refused: item file docs/items/item-901-readme-word.md cannot be read`.
   - `L` parses as JSON with `pid` = the child's pid and `areas` = `*`. Its `since`, through `Timestamp::parse` and `unix_millis`, satisfies `mark <= since <= after`.
   - Fails at the base: the `since` comes before `mark` (fact 2).

### Locked cases the change could affect

None changes, and none is expected to fail:
- `crates/orq-core/tests/item_lock.rs`: `take_item_lock` is unchanged (fact 4);
- `crates/orq-cli/tests/run_item_lock.rs`: a run that takes the lock at its first try reads the clock once, right before the take, so `t <= since <= now()` (line 488) and the held refusal's `since` (447-452) still hold; `run_queue.rs`, `status_held_locks.rs` and `answer.rs` (item 069's criterion 17 writes its own `since`);
- `crates/orq-adapter-journal/tests/item_lock_files.rs`: the adapter is unchanged;
- `item_card.rs`, `item_areas.rs` and `item_shipped_fix.rs`: this file loads, its `Area:` is valid, its card is complete, and its `Fixes release:` line names a tag in the accepted form (choice 4);
- `closed_streams.rs`: no print macro is added; `orq-arch`'s blueprint case: no crate and no dependency is added.

Which case covers which rule's boundary (red.md's "two cases per rule"):
- the `since` of the try that takes the lock: 1 (after `Read`, after `Held` with and without a holder) and 4 (through the binary, a reader's wait);
- one read per try and unchanged texts: 2 (the control: the first try, a failed take) and 3 (two refusals after several tries).

## Expected size

4 new test cases (criteria 1 to 4) and no locked case changed: 4, under the caps of 24 and 40. At RED, 3 fail and 1 passes (the control, criterion 2). Each criterion is one case, and none may split.

Product lines (non-test code), as measured in fact 5: `crates/orq-core/src/item_lock.rs` about 27 added, `crates/orq-cli/src/main.rs` about 3 added and 4 removed, and 1 changed line of docs (item 069's step 5). About 31 product lines, about 45 at 1.44x, far under the 1,000-line split rule. Tests: about 325 lines, for information only.
