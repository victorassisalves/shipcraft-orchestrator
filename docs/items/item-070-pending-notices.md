# Item 070: item 053b's notifications, `orq queue` tells a person of each new wait (0.2 Flow)

Area: queue, pending, notify, cli

A new behavior, not a fix of shipped behavior. `orq pending` (items 053 and 066) lists what waits for a person, and `orq answer` (item 069) lets the person answer it, but nothing tells the person that a wait has started: they have to look. This item makes `orq queue` run the queue file's `--notify=<program>` (item 020's channel, no new one) as `<program> pending <id>` once for each new wait `orq pending` would list, after each plan, in memory per queue process. A wait held by an `orq answer … hold` is not notified, and neither is a live merge wait (its `orq run` child already sends item 020's `merge-wait` notice). A notify program that fails or runs past its 10 s is one queue line and never stops the queue. `Notice` gains a constructor without a PR (item 020's Limits).

This is the second half of item 053's second slice, called 053b in item 053's file (its section "The second slice, 053b", `docs/items/item-053-pending-inbox.md:233-242`, the notifications at :241), split out by item 069 (its choice 2 and its Limits L1, `docs/items/item-069-answers.md:203`), which left three questions to this item: whether held entries are notified, the dedup in memory per process, and item 020's synchronous 10 s notify. The criteria are numbered from 1.

Status: draft by Claude for the RED. Victor delegated the delivery of the 0.2 items autonomously (item 049's Status), and on 2026-12-11 said to go on autonomously with everything ("segue autonomo com tudo"). So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the pending ids reach the loop as data in its facts, not through a new port. `queue_loop` plans from `QueueFactsRead` and has no `StatusView` (`crates/orq-core/src/queue_loop.rs:125-159`, :453-469). The queue's gatherer in `orq-cli`, `GatheredFacts` (`crates/orq-cli/src/main.rs:1530-1541`), already holds the `ProjectView`s that `orq status` and `orq pending` build their views from (fact 4). When the queue has a notifier, it builds `status_view` from those same views. It then runs the new core function `pending_waits` and attaches the result with the new builder `QueueFactsRead::with_pending`, as `with_base` and `with_problem` attach data today. So the facts are gathered once per plan, `orq-core` defines every new type, and `orq-cli` wires them. The blueprint's layers do not change (`architecture/blueprint.toml`: core depends on nothing, `orq-cli` may use core and adapters). No port gains a required method: `QueueFacts`, `Notifier` and `Children` keep theirs (the locked fakes implement them).
- choice 2: `pending_waits` runs `pending_view` with a private evidence port that lists no file and reads nothing. An id and its `held` do not depend on evidence (fact 5): the id is the project, item, reason and the last row's phase and attempt; `held` is the item's answer and the action word, which the reason gives. The one entry evidence adds is a live merge wait (`merge_wait`, read from the item's queue log), which this item does not notify (choice 4). So a plan with `--notify` costs the queue no extra file read and no extra git call, and a plan without `--notify` builds no pending list at all.
- choice 3: the notice is `<program> pending <id>`, two arguments, through `Notice::pending(id)`: kind `NoticeKind::Pending` (name `pending`), `item()` the id, and `has_pr()` false. Item 020's five-argument notice does not change. `CommandNotifier` passes the PR's number, URL and head only when `has_pr()`; a pending notice's PR getters give `0`, `""` and forty zeros, which nothing passes on (open decision (a)).
- choice 4: what is notified: every wait `pending_waits` lists whose entry is not held (item 069's `hold`, `PendingEntry::held`, `crates/orq-core/src/pending.rs:925-931`) and whose action is not `merge` (item 066's live merge wait: its `orq run` child sends item 020's `merge-wait` notice, since the queue passes the same `--notify` flag to every child). Project waits (`project_unread`, `stale_base`) are notified too.
- choice 5: once per id per `orq queue` process. An id is remembered when its notice is tried, sent or failed, and is never tried again in that process, even after it leaves the list and comes back. A new `orq queue` process notifies every current wait again. Nothing is written to disk (open decision (c)).
- choice 6: when: in each plan, after the starts and the wait lines (`crates/orq-core/src/queue_loop.rs:493-570`), in the order `orq pending` lists the waits. So a slow notify program never delays a start of the same plan. The notices are synchronous, each up to item 020's 10 s (`crates/orq-adapter-notify/src/lib.rs:14`). The stop port is checked before each notice, and a stop seen there ends the plan as a stop before a start does today (open decision (d)). A first signal also stops the notifier at once, as `orq run`'s watcher does (`crates/orq-cli/src/main.rs:221-224`): `orq queue` gets the same kind of watcher thread when it has a notifier (Behavior, "`orq queue`"), so a running notify program's group is killed and no program outlives the queue.
- choice 7: the lines: `orq queue: notified pending <id>` after a sent notice, `orq queue: notify of <id> failed: <why>` after a failed one, as item 053's seed says (`docs/items/item-053-pending-inbox.md:241`). `<why>` is the error's detail as `orq run` prints a failed notice (`crates/orq-core/src/pr.rs:309-337`). A failure never stops the queue and is not retried in that process.
- choice 8: `orq queue` builds its notifier once, from the queue file's `--notify=` flag (the reader allows at most one, fact 7), after the queue file is read and before the queue lock. A program `CommandNotifier::new` refuses (not an absolute path, not an executable regular file) makes `orq queue` refuse with item 020's three lines and exit 1, writing nothing. Today such a queue runs and each child it starts refuses the flag before its item lock (`crates/orq-cli/src/main.rs:913`) and exits 1, so the queue starts children that do nothing (open decision (b)).
- choice 9: without `--notify` in the queue file, `orq queue` computes no pending list and prints exactly what it prints today (criterion 11). `QueuePorts::new` keeps its seven arguments; the notifier comes through a new optional builder, `QueuePorts::with_notifier`, as `with_stop` and `with_base_fetch` do.
- choice 10: additive only, but for choice 8's refusal of a queue file that today runs children that each refuse. No locked case changes (fact 9). No new crate, no new dependency, no `Cargo.toml`, `Cargo.lock` or blueprint change: `orq-cli` already depends on `orq-adapter-notify` (`crates/orq-cli/Cargo.toml:27`). Every new top-level name in `orq_core` starts with `Pending` or `pending_` (item 053 choice 14); `NoticeKind::Pending`, `Notice::pending`, `Notice::has_pr`, `QueueFactsRead::with_pending`, `QueueFactsRead::pending` and `QueuePorts::with_notifier` are not top-level names.
- choice 11: the Area line is `queue, pending, notify, cli`, every area the code changes (Behavior). `notify` is a new name, valid under item 023's rule (1 to 40 of `a-z`, `0-9`, `-`, `_`); it names `crates/orq-adapter-notify` and the `Notice` type in `crates/orq-core/src/lib.rs`, which no 0.2 item has held before.
- choice 12: not a fix of shipped behavior, so there is no `Fixes release:` line.

Open decisions for Victor, raised in the PR (each can be reversed by a later item):
- (a) choice 3: a pending notice has two arguments, `pending <id>`. spec-04:13 tells a program to ignore arguments after the fifth, not that it may get fewer; a program written for item 020 that reads `$3` to `$5` without checking `$1` gets empty values. The alternative is five arguments with placeholders in the PR positions, which item 053's seed rules out (`docs/items/item-053-pending-inbox.md:241`). spec-04 gains a line that says to switch on the event first.
- (b) choice 8: a queue file whose `--notify` names no usable program makes `orq queue` refuse at its start, where today it runs and every child refuses the flag. The alternative is one line, `--notify cannot be used`, and a queue that goes on without notices; that line would come before the queue lock, so a second `orq queue` that is then refused would print it too.
- (c) choice 5: an id is never notified twice in one process. A wait that clears and comes back with the same id (a stale base pulled, then behind again; a `retry` whose run refused before it wrote a row, item 069's L3) sends no second notice until the next `orq queue`. The alternative is to forget an id once it leaves the list, which would notify a project whose read fails now and then at each failing plan.
- (d) choice 6: notices are synchronous. N new waits in one plan can hold the loop up to N times 10 s, during which no child end is seen and nothing starts; a restart re-notifies every current wait in its first plan (L1), so 20 waits can hold that plan up to 200 s. A signal is not delayed: the watcher kills the running program at the first one (choice 6). The alternatives are a thread per notice or a cap per plan (for example 3 notices, the untried ids going out in the next plan, which keeps the once-per-id rule and bounds a plan's delay to 30 s, at the cost of one more core case). The person's program can already run concurrently today, since every `orq run --queue` child gets the same `--notify` (`crates/orq-core/src/queue_loop.rs:518-525`). Synchronous notices are kept for a bounded, predictable order of the queue's lines and no thread to join at a stop.
- (e) choice 4: a wait held by an answer is not notified, and a hold given after a notice does not undo it. A held wait that a new row ends gets a new id, which is notified.

The file is `docs/items/item-070-pending-notices.md`, so the branch is `item/070-pending-notices`. Run it with plain `orq run` or a queue entry without `--draft`.

Sources:
- AGENTS.md (the Shipcraft block; about 40 new cases; locked tests; format and lint), the cap of 24 the items use beside it (items 038 to 040, 065 to 069), `.shipcraft/briefs/red.md` (two cases per rule; controls are fine) and `green.md`.
- Item 053 (`docs/items/item-053-pending-inbox.md`: choice 4, the ids; the section "The second slice, 053b", lines 233-242), item 066 (the `merge` action), item 069 (`docs/items/item-069-answers.md`: choice 2, the split; its L1, line 203; the `hold`), item 020 (`docs/items/item-020-notify-timer.md`: the notify program, its Limits at lines 251, 258 and 259), items 030 to 032 and 036 (the loop, its stop and its wait lines), item 023 (area names).
- spec-04 (`--notify`, line 13; `orq queue`, line 21 and its lines, 44-59), spec-05 (the run flags, line 15), the roadmap's inbox idea (line 95), ADR-004 (ports and adapters; `architecture/blueprint.toml`).
- Code read at 411471e (main after item 069 and release 0.39.0; the release commit changes only `CHANGELOG.md`, `version.txt` and the release manifest, so every line below is as at d7385ae):
  - `crates/orq-core/src/lib.rs`: `NoticeKind` 2550-2568, `Notice` 2569-2603, `Notifier` 2604-2607;
  - `crates/orq-core/src/queue_loop.rs`: `QueueFactsRead` 125-159, `queue_facts_of` 160-177, `QueueFacts` 191-195, `QueuePorts` 243-295 (`new` 265-285, `with_stop` 287-290, `with_base_fetch` 291-294), `Started` 325-331, `Run` 334-354, `check` 362-364, `halt` 368-401, `plan` 426-572 (the gather 453-469, the plan 471-492, the starts 493-566, the wait lines 567-570), `idle` 902-931, `queue_loop` 1006-1086 (`--once` 1041-1057, the loop 1058-1085);
  - `crates/orq-core/src/pending.rs`: `PendingEvidence` 154-171, `pending_view` 437-623 (the filter 452-456, the log 462, the merge wait 467-471, the id 480-483, the answer 512, the project entries 566-618), `takes` 840-845, `PendingEntry::held` 925-931;
  - `crates/orq-core/src/status.rs`: `tool` 376-383, `status_view` 1264-1272, `build_view` 1287-1344 (the plan 1301-1308, which reads no slot);
  - `crates/orq-core/src/pr.rs`: `notify` 309-337;
  - `crates/orq-adapter-notify/src/lib.rs`: `NOTIFY_TIMEOUT` 14, `CommandNotifier::new` 75-93, `start` 122-158 (the five arguments 125-129), `notify` 189-222;
  - `crates/orq-cli/src/main.rs`: `orq run`'s signal watcher 200-224 (`notifier.stop()` at 221-224), `notify_refusal` 630-679, the run's notify check 913, `queue_view` 1410-1425, `gather_projects` 1469-1528, `GatheredFacts` 1530-1541, `watch_queue_signals` 1573-1586, `queue` 1592-1669 (the session check 1607-1610, the read 1611-1618, the ports 1635-1646);
  - `crates/orq-cli/src/pending.rs`: `EvidenceFiles` 30-31 and on, the `pending_view` call at 111;
  - `crates/orq-adapter-item-files/src/queue_file.rs`: the flags 388-411, `notify_place` 413 and on.
- Tests read at 411471e: `orq-core`'s `queue_loop.rs` (its fixture 14-250, case 8 at 583-629), `notice.rs`, `run_with_limits.rs` (the `nt` notices); `orq-adapter-notify`'s `notify_command.rs` (its `Case` and `script`, 13-79; criteria 11 and 12 at 130-196); `orq-cli`'s `answer.rs` (its fixture 99-315), `queue.rs`, `pending.rs` (840-848, `--notify` in a queue file's flags); `orq-adapter-item-files`' `queue_file.rs` (431-488, one `--notify` at most; 495-518, its place).

## Discovery card

- Problem:
  - When the queue stops an item for a person (a refusal, a failure, a wrong test, a PR stage that stopped, a branch with no worktree, a stale base), nothing reaches the person: they learn of it only by running `orq status` or `orq pending`. A queue left running overnight can sit on a wait for hours.
  - Item 020's `--notify` reaches a person only at a cap and at the merge wait, from inside one `orq run`. A run that refuses before its PR stage, and every wait the queue sees between runs, send nothing (item 020's Limits, `docs/items/item-020-notify-timer.md:258`).
- Success signal, with real git and the real binary:
  - `orq queue <q>` on a queue whose item 901 was refused and whose item 903 has a branch with no worktree runs the queue file's notify program twice, as `pending p1/901/refused/red-1` and `pending p1/903/branch_exists`, prints `orq queue: notified pending <id>` for each, and ends as today.
  - Item 902, held by `orq answer … hold`, is not notified.
  - A notify program that exits 3 gives `orq queue: notify of <id> failed: <program> exited with code 3`, and the queue ends as today, exit 0.
  - A queue file whose `--notify` is relative is refused before the queue lock.
- Out of this item:
  - a notice for a live merge wait from the queue (its child's item 020 notice covers it, choice 4);
  - a record on disk of what was notified, and a notice repeated after a restart (open decision (c));
  - a notice from `orq run` for a wait it ends in (a refused RED by hand still sends nothing; item 020's Limits);
  - a second channel (mail, chat): the `--notify` program is the channel;
  - answers to an item file's open decisions (item 069's L2).
- Process:
  - The RED writes four new test files, named under Acceptance criteria. It changes no existing test file.
  - Order with item 071 (fact 1): item 071 merges first. If it has merged, the RED re-reads the `crates/orq-cli/src/main.rs` ranges this file cites after line 789 (they move up by about one line) and its import list (17-25). No other cited file changes.
  - Stubs (Frozen interface; an unused argument takes a leading `_`):
    - in `crates/orq-core/src/lib.rs`: the variant `NoticeKind::Pending`, with `name()` returning `""` for it; `Notice::pending` returns `Notice::new(NoticeKind::Pending, "", 0, "", <forty zeros>)`; `Notice::has_pr` returns `true`;
    - in `crates/orq-core/src/pending.rs`: `PendingWait` with its fields, `new` and the getters as written but `notified`, which returns `false`; `pending_waits` returns `Vec::new()`;
    - in `crates/orq-core/src/queue_loop.rs`: `QueueFactsRead::with_pending` returns `self` unchanged and `QueueFactsRead::pending` returns `None`; `QueuePorts::with_notifier` returns `self` unchanged.
    - No stub in `orq-adapter-notify` or `orq-cli`: `CommandNotifier` and `orq queue` keep today's behavior until the GREEN.
  - At RED, criteria 5 and 11 are controls (they pass at the base: no notifier, no pending list, today's lines); every other criterion fails. If a control fails, another criterion passes, or a locked case fails, the RED stops and reports it before `shipcraft red`.
  - The RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`, then `shipcraft red`, and commits the tests, the stubs and the lock in one commit, `test: RED for item 070`.
  - The GREEN implements the stubs, changes `CommandNotifier::start` and the crate's doc comment (`crates/orq-adapter-notify/src/lib.rs:3-5`, which says the program always gets five arguments), changes `GatheredFacts`, `queue` and the queue's signal handling in `crates/orq-cli/src/main.rs`, edits the docs (Behavior, "Docs"), runs `cargo fmt` and clippy, and makes one commit. The orchestrating session names `docs/specs/spec-04-cli.md`, `docs/specs/spec-05-queue-and-limits.md` and `docs/roadmap.md` in the GREEN's prompt.

## Measured for this item

Checked on 2026-12-11 on macOS 27.2.1 with git 2.54.0 (Apple Git-157) and the pinned toolchain (rustc 1.99.1), in a `git archive` copy of main 411471e in the session's scratch folder, with its own target folder, deleted afterwards. Nothing ran in the real checkout. No agent, `shipcraft` or `gh` ran.

1. The repository. `main` is at 411471e: item 069 (d8e5480), its docs fix (d7385ae) and release 0.39.0. Item 071 (a queue run records the item lock's `since` at the try that takes it, `Area: cli, slots`, a fix of 0.39.0) is drafted beside this one. It shares the area `cli`, so the queue runs the two one after the other. It changes `orq run`'s item lock in `crates/orq-cli/src/main.rs` (near line 789) and the import at line 24, not `queue`, `GatheredFacts` or `notify_refusal`, which this item changes. Item 071 merges first (its choice 6): it fixes a shipped defect, it is about 31 product lines, and it makes the `retry` answers this item's waits depend on spent correctly. This item then starts from it, and its RED re-reads the `main.rs` ranges cited here (Process).
2. The id. `repository_items_keep_loading_with_cards` reads each item file's id as a number (`crates/orq-adapter-item-files/tests/item_card.rs:224`), so the item is 070, not 053b (item 069 choice 1).
3. Today's queue and `--notify`. The queue file's flags reach each child as arguments (`ChildRequest::args`). Each `orq run --queue` child checks `--notify` itself (`crates/orq-cli/src/main.rs:913`); `orq queue` never reads the flag. The setup, in the scratch copy's binary: a throwaway project `p1`; item 901 refused (`red 1`, with a worktree); item 902 ended `wrong_test` (`green 1`, with a worktree) and held by an answers line with `hold`; item 903 with a branch `item/903-w`, no worktree and no row; all three in Now; and `[run] flags = ["--notify=<an absolute script outside the project>"]`. There `orq pending <q>` listed `p1/901/refused/red-1` and `p1/903/branch_exists` with their blocks and `p1/902/wrong_test/green-1: waits for a person: green ended wrong_test; answered hold`, last line `pending: 2 waiting for a person, 1 held by an answer; …`. `orq queue <q>` printed exactly one line, `orq queue: done: no child runs, no item lock is held, and nothing in Now can start that this orq queue has not started already; orq status <q> says why the others wait`, exited 0 in 0.15 s, made `<q>.orq/queue.lock`, started no child and ran no notify program. With the flag changed to `--notify=rel/n`, it printed the same line and exited 0. Its base gate fetched nothing: it fetches only for a fresh start (`crates/orq-core/src/queue_loop.rs:704-711`), and none of the three can start.
4. One gathering. `GatheredFacts::gather` calls `gather_projects` and `queue_facts_of` (`crates/orq-cli/src/main.rs:1530-1541`); `queue_view`, which `orq status` and `orq pending` read, calls the same `gather_projects` with the same held item locks (1410-1425). `status_view`'s plan reads the projects' facts and no slot (`crates/orq-core/src/status.rs:1301-1308`), so `status_view(spec, &views, &[], &[])` gives the same entries `orq status` shows when the item locks can be listed. When they cannot, `orq status` and `orq pending` use `status_view_locks_unlisted` (1420-1423), and the queue's gatherer does not know the listing failed (`QueueFacts::gather` gets only `extra`, `crates/orq-core/src/queue_loop.rs:191-195`). That changes only the overall-limit reason's wording (`overall_unknown`, `crates/orq-core/src/status.rs:1151-1159`), which is not a wait for a person, so the ids are the same (L13). The loop's plan adds this process's starts (`StartedHere`), which matter only at step 10, after every wait for a person (item 069 fact 4).
5. What an id reads. In `pending_view` (`crates/orq-core/src/pending.rs:437-623`), the evidence port is read for the log (462), the journal path, the item file, the wrong-test report and the PR; the id (480-483) reads only the project, item, reason, phase and the last row's attempt, and the reason differs from the status entry's only for a live merge wait (467-471), which needs the log's facts. `held` (925-931) reads the item's answer (512) and the action word, which `item_action` takes from the reason. So an evidence port that lists no file gives every `waits_for_person` entry and every project entry with the id and `held` `orq pending` gives, and no `merge_wait` entry: a `running` entry with no log facts is skipped (470).
6. `Notice`. Its fields are private and it derives `Debug`, `Clone`, `PartialEq`, `Eq` (`crates/orq-core/src/lib.rs:2569-2603`); locked cases build it only with `Notice::new` and read `kind`, `item`, `number`, `url` and `head` (`crates/orq-core/tests/notice.rs:5-24`, `crates/orq-adapter-notify/tests/notify_command.rs:89-97` and 130-196, the `nt` notices of `run_with_limits.rs` and `replay_cap_count.rs`). `NoticeKind` is `#[non_exhaustive]`, and the only `match` on it is its own `name` (2559-2568, in `crates/orq-core/src/lib.rs`). `CommandNotifier::start` always passes five arguments (`crates/orq-adapter-notify/src/lib.rs:125-129`).
7. The flag. The queue file's reader refuses `--notify` twice and an empty value, and keeps a relative one for the child to judge. It refuses an absolute one inside a project or its `.orq` folder; that check covers its canonical path (a leaf link followed) and each ancestor link (`notify_place`, `crates/orq-adapter-item-files/src/queue_file.rs:413-436`; `crates/orq-adapter-item-files/tests/queue_file.rs:431-488` and 495-518). That is the place check `notify_refusal` makes per run (`crates/orq-cli/src/main.rs:650-676`). So a queue holds one `--notify` value at most, and only `CommandNotifier::new`'s checks are left for `orq queue` (an absolute path, an executable regular file, `crates/orq-adapter-notify/src/lib.rs:75-93`).
8. `orq run`'s notice lines: `orq: notified: <kind>` and `orq: notify failed: <why>`, `<why>` the `Failed` detail, `orq run starts <program> and could not find it` for `Missing`, and a refusal's first line (`crates/orq-core/src/pr.rs:322-335`).
9. The stubs, compiled. In the scratch copy at 411471e, the stubs of Process with this file's names, plus a name test in `orq-core` that uses every new name with `use orq_core::*`: `cargo fmt --all -- --check` printed nothing, and `cargo clippy --workspace --all-targets --locked -- -D warnings` exited 0. `cargo test --workspace --locked --no-fail-fast` ran 1,120 cases: 1,120 passed, 0 failed (the 1,119 locked cases and the name test). With this file in the copy's `docs/items`, `cargo test -p orq-adapter-item-files --locked` passed (`item_card.rs`, `item_areas.rs` and `item_shipped_fix.rs` load it). No locked test file runs `orq queue` with a `--notify` flag: a grep of `crates/*/tests` finds `--notify` only in `orq run` cases, `orq pending`'s quoting case (`crates/orq-cli/tests/pending.rs:840-848`), the queue file reader's cases, `argv_utf8.rs` and `closed_streams.rs`. So no locked case changes.
10. Sizes of the analogues, at 411471e: `with_base_fetch` and its use, 4 and 8 lines; the starts of `plan`, 74 lines (`queue_loop.rs:493-566`); item 020's `notify` in `pr.rs`, 28 lines; `CommandNotifier::start`, 37 lines.

## Choices

1. Why data in the facts (choice 1). A new port that gathered the pending view itself would read every project twice per plan, and the two reads could disagree. `QueueFactsRead` already carries data beside the facts (`with_base`, `with_problem`), and its builder is optional, so every locked fake that builds it with `new` stays valid. The alternative, rebuilding ids in the loop from its own plan, would copy `pending_view`'s id rule into a second place; an id the queue sends must be one `orq answer` takes (criterion 8 checks them equal).
2. Why no evidence (choice 2). The queue plans every 30 s and at each child end. Item 066's evidence reads up to 256 KB of each waiting item's log and 1 MB of its item file, and runs `git rev-parse` per entry (`PendingEvidence`, `crates/orq-core/src/pending.rs:154-171`); none of it changes an id (fact 5).
3. Why two arguments (choice 3, open decision (a)). The seed asks for the event and the id only, with no placeholder in the PR's positions. A program can tell the two forms by `$1`.
4. Why not a held or a merge wait (choice 4). A hold says the person has seen the wait and keeps it for later; a notice would ask for a look they already gave. A live merge wait has its own notice from the child that waits.
5. Why once per process (choice 5, open decision (c)). It is what the seed says, it needs no store, and it cannot repeat a notice at each plan.
6. Why after the starts (choice 6). A start is the queue's job; a notice must not delay it by up to 10 s.
7. Why refuse an unusable program (choice 8, open decision (b)). It is the check each child makes, said once and before anything is written.

## Behavior

### The notice (`crates/orq-core/src/lib.rs`)

- `NoticeKind::Pending`, `name()` `pending`. The four other kinds and their names do not change.
- `Notice::pending(id)`: kind `Pending`, `item()` = `id`, `has_pr()` `false`; `number()` `0`, `url()` `""`, `head()` = `Sha::parse` of forty `0`. Two pending notices are equal when their ids are.
- `Notice::new(…)` gives `has_pr()` `true`, and nothing else of it changes.

### The waits (`crates/orq-core/src/pending.rs`)

- `PendingWait::new(id, action, held)` keeps its arguments; `id()`, `action()`, `held()` return them.
- `notified()`: `!held() && action() != "merge"`.
- `pending_waits(spec, view)`: `pending_view(spec, view, <a private evidence port>, Path::new("orq"))`, then one `PendingWait::new(entry.id(), entry.action(), entry.held())` per entry, in order. The private port: `common_dir` is `Err`, `item_file` `None`, `is_file` `false`, `modified` `None`, `head_text` and `tail_text` `Ok(None)`. No file is opened and no program runs.

### The loop (`crates/orq-core/src/queue_loop.rs`)

- `QueueFactsRead::with_pending(waits)`: these facts' waits, in order; `pending()` returns them, or `None` when `with_pending` was not called. `queue_facts_of` does not call it.
- `QueuePorts::with_notifier(notifier)`: the queue's notices go through it. A second call replaces the first.
- `Run` keeps the ids it tried, for the life of the `queue_loop` call.
- At the end of `plan`, after the wait lines (step 2.6), when a notifier is set and the plan's facts have `pending()`: for each wait in order with `notified()` and an id not yet tried:
  1. `check()`; a stop gives `Err(signal)` (so `halt` runs, as for a stop seen before a start);
  2. the id is remembered as tried;
  3. `notifier.notify(&Notice::pending(id))`: `Ok` prints `orq queue: notified pending <id>`; `Err(e)` prints `orq queue: notify of <id> failed: <why>`, `<why>` as `orq run` builds it (fact 8; the `Missing` text is `orq queue starts <program> and could not find it`), control characters but tab dropped. Nothing else changes: no stop, no refusal, no exit code.
- This runs in every plan: the first, each plan after a child's end or a tick, and the one plan of `--once`. It runs also when the plan failed closed (a project that cannot be read, item locks that cannot be listed), and when the loop is stopping after a failed start.
- With no notifier, or facts with no `pending()`, the loop prints and does exactly what it does today.

### The program (`crates/orq-adapter-notify/src/lib.rs`)

- `CommandNotifier::start` passes `kind().name()` and `item()` (control characters dropped, as today), and then the number, the URL and the head only when `has_pr()`. So a pending notice runs `<program> pending <id>`. The streams, the folder `/`, the process group, the environment, the timeout and the errors do not change.
- The crate's doc comment (`crates/orq-adapter-notify/src/lib.rs:3-5`) says the five arguments are for a notice with a PR and `<program> pending <id>` for `orq queue`'s notices.

### `orq queue` (`crates/orq-cli/src/main.rs`)

- After the queue file is read (`crates/orq-cli/src/main.rs:1611-1618`) and before `current_exe` and the queue lock: when `spec.flags()` holds `--notify=<path>`, `CommandNotifier::new(Path::new(path))`. `Err(e)`: the refusal `orq refused: --notify names no program orq can run` / `Why: <e's detail, cleaned>` / `Next: give --notify the absolute path of an executable file outside the project and its .orq folder, or leave --notify out`, the same three lines `notify_refusal` gives (`crates/orq-cli/src/main.rs:630-649`; the GREEN may share the code), exit 1. Nothing is written: no `<file>.orq`, no queue lock.
- With a notifier, `QueuePorts` gains `.with_notifier(&notifier)`, and the queue's gatherer is `GatheredFacts` with its pending flag on: after `gather_projects`, it attaches `pending_waits(spec, &status_view(spec, &views, &[], &[]))` with `with_pending`. Without one, `GatheredFacts` gathers as today.
- With a notifier, `orq queue` also starts a watcher thread where it sets its signal flags (`watch_queue_signals`, `crates/orq-cli/src/main.rs:1573-1586`), as `orq run` does (`crates/orq-cli/src/main.rs:202-224`): `signal_hook::iterator::Signals` over `WATCHED`, SIGHUP left out when it was ignored (1577-1579), set up before the flags, and on the first signal it calls `stop()` on a clone of the notifier (clones share one stop state, `crates/orq-adapter-notify/src/lib.rs:34-42`, 103-111). It does nothing else: the flags keep item 032's first-signal and second-signal behavior. A running notify program's group is killed, and its notice gives `Err(ToolError::Failed { detail: "orq is stopping", .. })` (`crates/orq-adapter-notify/src/lib.rs:58-60`, 201-212), so it prints exactly one line, `orq queue: notify of <id> failed: orq is stopping`; the next `check()` then halts, and a later `notify` would start nothing (`stop`, 105-111). Without a notifier, no watcher is started. No case tests the wiring: the adapter's own cases test `stop()`, and a signal case in the binary would be timing-bound.
- The notifier is built once. A `--notify` flag that the queue file gains, loses or changes while the queue runs reaches the children the queue starts after that (they get the file's flags), and the queue's own notices keep the program it started with.
- The order of the checks: the arguments, `ORQ_SESSION` (1607-1610), the queue file, `--notify`, `current_exe`, the signal handlers (and the watcher), the queue lock.

### Docs (mechanical, in the GREEN commit)

- spec-04:13, the `--notify` sentence: after ``and at the merge-wait limit (`merge-timeout`)`` add ``; under `orq queue`, `<program> pending <id>` once for each new wait `orq pending` lists that is not held by an answer and is not a live merge wait (`pending`, two arguments: a program switches on its first argument) (item 070)``.
- spec-04:21, `orq queue`'s line: after ``prints one line when it starts a child and one when the child ends,`` add ``runs the file's `--notify` program once per new wait after each plan (item 070),``; and after ``It refuses to run when `ORQ_SESSION` is set`` add ``, when the file's `--notify` names no program orq can run (item 070)``.
- spec-04:59, `orq queue`'s Refusals bullet: after ``orq refused: orq queue does not run inside an agent session that orq started`` add ``; with a file whose `--notify` cannot be run, `orq refused: --notify names no program orq can run`, before the queue lock``. This line does not repeat the phrase of criterion 12's third grep.
- spec-04's list of `orq queue`'s lines (after line 54): ``- `orq queue: notified pending <id>` after each notice, `orq queue: notify of <id> failed: <why>` when the program cannot start, exits non-zero or runs past 10 s; the queue goes on and does not notify that id again (item 070).``
- spec-05:15: ``Each child checks their values with its own usage rules (item 020).`` gains after it: `` `orq queue` also checks `--notify` at its start and runs it for each new wait (item 070).``
- The roadmap's inbox idea (roadmap:95): ``- Open: the notifications (item 070); answers to an item file's open decisions`` becomes ``- Shipped: `orq queue` runs `--notify` with `pending <id>` for each new wait (item 070)`` and ``- Open: answers to an item file's open decisions``.

## Limits and open points for later items (not tested here)

- L1: each new `orq queue` process notifies every current wait again: a restart, a crash or a second queue run after `done` repeats the notices of waits a person already knows (choice 5). All of them go out in its first plan, one after the other (open decision (d)).
- L2: `--once` plans once, so a wait that starts when one of its children ends is not notified by that process.
- L3: a notice runs synchronously, up to 10 s; while it runs the loop sees no child end. A first signal kills the running program's group through the watcher, its notice prints one `failed: orq is stopping` line, and the loop halts at the next `check()`; later notices start nothing. A second signal still exits at once (item 032), after the first already killed the program. The watcher wiring has no case of its own (Behavior, "`orq queue`").
- L4: a held wait is never notified. If its hold ends without a new row (no case makes that today: a hold ends with a new row, or a later `retry` that is then spent, item 069 choice 5), the same id is notified then, once.
- L5: a live merge wait is notified only by its child, and only when the child got `--notify`: the queue passes the file's flags, so it always did. A merge wait seen by `orq pending` after its child ended (`pr_stage`) is a wait like any other and is notified. So a child that stops at a CI or review cap or at the merge-wait limit sends item 020's `ci-cap`, `review-cap` or `merge-timeout` notice (`crates/orq-core/src/pr.rs:878-880`, 962-963, 1147), and its run then ends with an `ok_end` wait that `orq pending` lists as `pr_stage` (`crates/orq-core/src/pending.rs:396-405`), which the queue notifies again as `pending <id>`: two notices for one stop. A program tells them apart by `$1`. No behavior changes for this.
- L6: the queue's notices are not logged to a file; only its stdout shows them. `orq pending` does not say which waits were notified.
- L7: the notify program gets the queue's environment minus `GH_*`, `GITHUB_*` and `SHIPCRAFT_*`, runs in `/`, and must treat its arguments as data (item 020). An id holds only `a-z`, `0-9`, `-`, `_` and `/` (item 053 fact 8).
- L8: `pending_waits` reads no file. If a later item makes an id or `held` depend on evidence, it must change `pending_waits` with it; criterion 8 pins the ids to `orq pending`'s in one setup. Since no file is read, `pending_waits` never lists a `merge` entry (a `running` entry with no log facts is skipped, `crates/orq-core/src/pending.rs:465-471`), so `notified()`'s `merge` test guards only a later `pending_waits` that reads evidence.
- L9: a flapping project read (a project that cannot be read at one plan and can at the next) is notified once per process, the first time (open decision (c)).
- L10: the pending list comes from the plan's gather, before the stale-base gate fetches (`crates/orq-core/src/queue_loop.rs:453-492`). A base found stale by that plan's own fetch is listed from the next plan only; a queue that ends on that plan, or a `--once` run, sends no `stale_base` notice for it.
- L11: a child refused before its first journal row is not listed by `orq pending` (item 053's Limits), so it gets no notice; its queue log says why.
- L12: live check: one, tiny, by the orchestrating session after the merge, on a throwaway queue file with a waiting item and a notify script that appends its arguments to a file in a scratch folder: `orq queue <file>` once. It writes that file, the queue lock and the script's file.
- L13: when the item locks cannot be listed, the queue's list is built as if they could (fact 4). Only the overall-limit reasons differ, and they are not waits for a person.

## Frozen interface

New in `crates/orq-core/src/lib.rs`:

```rust
pub enum NoticeKind {
    CiCap,
    ReviewCap,
    MergeWait,
    MergeTimeout,
    /// Item 070: a wait that `orq pending` lists, with no PR.
    Pending,
}
impl Notice {
    // `new` and the five getters, unchanged, and:
    /// Item 070: a wait that `orq pending` lists, named by its id, with no PR.
    pub fn pending(id: &str) -> Notice;
    /// Item 070: false for a `pending` notice.
    pub fn has_pr(&self) -> bool;
}
```

New in `crates/orq-core/src/pending.rs`, re-exported from `orq_core` as today (`pub use pending::*;`):

```rust
/// Item 070: one wait that `orq pending` lists, as `orq queue`'s notices read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingWait {
    id: String,
    action: String,
    held: bool,
}
impl PendingWait {
    pub fn new(id: &str, action: &str, held: bool) -> PendingWait;
    pub fn id(&self) -> &str;
    pub fn action(&self) -> &str;
    pub fn held(&self) -> bool;
    /// Item 070: whether `orq queue` sends a `pending` notice for it.
    pub fn notified(&self) -> bool;
}
/// Item 070: the waits `pending_view` lists for `view`, read with no file.
pub fn pending_waits(spec: &QueueSpec, view: &StatusView) -> Vec<PendingWait>;
```

New methods on today's types in `crates/orq-core/src/queue_loop.rs`:

```rust
impl QueueFactsRead {
    pub fn with_pending(self, waits: Vec<PendingWait>) -> Self;
    pub fn pending(&self) -> Option<&[PendingWait]>;
}
impl<'a> QueuePorts<'a> {
    pub fn with_notifier(self, notifier: &'a dyn Notifier) -> Self;
}
```

The `orq` binary: `orq queue <file> [--once]`, its usage line unchanged; the refusal and the lines under Behavior; exit codes as today, plus 1 for the `--notify` refusal. The program's arguments: `pending <id>`.

Not frozen: how `GatheredFacts` carries its pending flag, the private evidence port, and the error details that hold an OS error.

Unchanged and called by the tests, as at 411471e: `Notice::new` and its getters, `NoticeKind`'s four other variants, `Notifier`, `ToolError`, `Sha::parse`, `Timestamp`, `QueueSpec`, `QueueEntry`, `QueueProject`, `QueueFactsRead::new`, `ProjectFacts`, `ItemFacts` (`new`, `with_rows`, `with_worktree`, `with_areas`, `with_item_lock`, `with_recorded_areas`), `Areas`, `queue_loop`, `QueuePorts::new` and `with_stop`, `QueueEnd`, `QueueStop`, the fixture of `crates/orq-core/tests/queue_loop.rs`; `CommandNotifier::new` and `with_timeout`; the `orq` binary's `queue` and `pending`; `fixtures/run_support.rs`'s `Case`.

## Acceptance criteria (countable)

Each criterion is one `#[test]` function with the name given. "Fails at the base" holds for every criterion but the controls (5 and 11). `ID1` = `p1/901/refused/red-1`, `ID2` = `p1/903/branch_exists`, `ID3` = `p1/902/wrong_test/green-1`; `w(id, action, held)` = `PendingWait::new(id, action, held)`.

### The pure parts (`crates/orq-core/tests/pending_notice.rs`)

1. `a_pending_notice_names_its_wait_and_no_pr`. `NoticeKind::Pending.name()` is `pending`; `CiCap`, `ReviewCap`, `MergeWait` and `MergeTimeout` are still `ci-cap`, `review-cap`, `merge-wait` and `merge-timeout`. `Notice::pending(ID1)`: `kind()` `Pending`, `item()` `ID1`, `has_pr()` `false`, `number()` `0`, `url()` `""`, `head()` `Sha::parse("0000000000000000000000000000000000000000").unwrap()`; it equals `Notice::pending(ID1)` and differs from `Notice::pending(ID2)`. `Notice::new(NoticeKind::MergeWait, "002", 13, <a URL>, <a sha>).has_pr()` is `true`.
2. `a_wait_is_notified_unless_held_or_a_live_merge`. `w(ID1, "rerun", false)`: `id()` `ID1`, `action()` `rerun`, `held()` `false`, `notified()` `true`. `notified()` is `true` for the actions `pr_stage`, `judge_test`, `clean_branch`, `switch_back`, `read_status`, `pull`, `fix_base` and `fix_project`, each with `held` `false`; `false` for `w(ID1, "rerun", true)`, `w(ID3, "judge_test", true)` and `w("p1/904/merge_wait", "merge", false)`.

### The loop (`crates/orq-core/tests/queue_loop_notify.rs`)

The fixture of `crates/orq-core/tests/queue_loop.rs` (its `Shared`, `Time`, `Facts`, `Held`, `Children`, `Fixture` and helpers), copied, with two additions: `Notes`, a `Notifier` that records `(<simulated time>, notice)` for each call and returns a result the case scripts per id (`Ok(())` when none), and `Stop`, a `QueueStop` that returns `Some(2)` once a flag is set (`None` before). The copy's `run` passes `.with_notifier(&notes)` when the case asks for it, and `.with_stop(&stop)` always. `P(n)` = the facts closure's pending list at simulated time `n`, given with `with_pending`. If the copied fixture cannot keep the loop alive as a case says, the RED stops and reports.

3. `each_new_wait_is_notified_once_after_the_plan_s_starts`. Spec: Now `p1 901`, project `p1`, limit 2. Facts: `d("901", "a")` (fresh, startable) at every `n`, with `P(n)` = `[w(ID1, "rerun", false), w(ID3, "judge_test", true), w("p1/904/merge_wait", "merge", false), w("p1/stale_base", "pull", false)]` while `n` < 30000, then `[w(ID1, "rerun", false), w("p1/905/no_rows", "rerun", false), w(ID3, "judge_test", false)]`. `Held`: `[("p1", "999")]` while `n` < 60000 (keeps the loop planning, as in that file's case 8), then empty. `f.ends(&[("901", 1000, 0)])`. With the notifier:
   - (a) `queue_loop` without `--once` returns `Ok(QueueEnd::Idle)`. The notices, in order: `Notice::pending(ID1)` and `Notice::pending("p1/stale_base")`, both at time 0, then `Notice::pending("p1/905/no_rows")` and `Notice::pending(ID3)`, both at one time `t` with 30000 <= `t` < 60000; no other. The lines that start with `orq queue: notified pending ` are exactly those four ids in that order; the first comes after the line `orq queue: started p1 901 (fresh), pid 101, log …` (the copy's `start("p1", "901", "fresh", 101)`); no line names `p1/904` or, before `t`, `ID3`.
   - (b) the same with `--once`: `Ok(QueueEnd::Once)`, and the notices are exactly `Notice::pending(ID1)` and `Notice::pending("p1/stale_base")`, at time 0.
4. `a_failed_notice_is_one_line_and_is_never_tried_again`. As criterion 3 (a), with `P(n)` = `[w(ID1, "rerun", false), w("p1/stale_base", "pull", false)]` at every `n`, and `Notes` scripted to return `Err(ToolError::Failed { what: "notify".into(), detail: "/n exited with code 3".into() })` for `ID1`. `Ok(QueueEnd::Idle)`; the notices are exactly `Notice::pending(ID1)` and `Notice::pending("p1/stale_base")`, each once, at time 0; the lines hold exactly once `orq queue: notify of p1/901/refused/red-1 failed: /n exited with code 3`, followed by `orq queue: notified pending p1/stale_base`; `f.times("spawn")` is `[0]`, as without a notifier.
5. `no_notifier_or_no_waits_sends_nothing_and_prints_today_s_lines` (a control). Spec and facts of criterion 3 without `Held` (empty at every `n`), so the loop ends at its first plan after 901's end:
   - (a) with `P(n)` as in criterion 3 and no notifier: the lines are exactly the lines of (c);
   - (b) with the notifier and facts without `with_pending`: no notice, and the lines are exactly those of (c);
   - (c) with neither: `Ok(QueueEnd::Idle)` and the lines `start("p1", "901", "fresh", 101)`, `end("p1", "901", "exit 0", 101)` and the copy's idle line.
6. `a_stop_seen_before_a_notice_sends_no_more`. Spec and facts of criterion 3 with `P(n)` = `[w(ID1, "rerun", false), w("p1/905/no_rows", "rerun", false)]`; `Notes` sets `Stop`'s flag while it handles `ID1`. `queue_loop` returns `Ok(QueueEnd::Stopped { signal: 2 })`; the notices are exactly `Notice::pending(ID1)`; the lines hold `orq queue: notified pending p1/901/refused/red-1`, then a line `orq queue: p1 901 keeps running, pid 101, log …` and last a line that starts with `orq queue: stopped by SIGINT;`; no line names `p1/905`.

### The program (`crates/orq-adapter-notify/tests/notify_pending.rs`)

A new file with the `Case` and `script` helpers of `crates/orq-adapter-notify/tests/notify_command.rs` (13-79), copied. `S` = a script that appends `$#`, then each argument on a line of its own, to a file `out` in the case folder, and exits 0.

7. `a_pending_notice_runs_the_program_with_the_event_and_the_id_only`.
   - `CommandNotifier::new(&S)?.notify(&Notice::pending(ID1))` is `Ok(())`, and `out` holds exactly `2\npending\np1/901/refused/red-1\n`.
   - `Notice::pending("p1/9\u{7}01/refused/red-1")`: `out` gains exactly `2\npending\np1/901/refused/red-1\n` (control characters dropped, as for `item()` today).
   - `Notice::new(NoticeKind::MergeWait, "002", 13, <a URL>, <a sha>)`: `out` gains `5` and the five arguments as today.
   - A script that exits 3: `notify(&Notice::pending(ID1))` is `Err(ToolError::Failed { what: "notify".into(), detail: "<its path> exited with code 3".into() })`.
   - A script that sleeps 30 s, under `CommandNotifier::new(&it)?.with_timeout(Duration::from_millis(300))`: `notify(&Notice::pending(ID1))` returns within 10 s with `Err(ToolError::Failed { what: "notify".into(), detail: "<its path> did not end within 300 ms; orq killed its process group".into() })`.

### The binary (`crates/orq-cli/tests/queue_notify.rs`)

Fixtures: adapted from `crates/orq-cli/tests/answer.rs` and copied into this file: `Case` from `fixtures/run_support.rs` (`#[path = "fixtures/run_support.rs"] #[allow(dead_code)] mod support;`); its `Fixture` (`R` = `c.root`; `P1`, `Q`, `F`), `queue(…)` with flags, `item`, `wt`, `rows`, `command`, `ans`, `start`, `end` and `pair`, and its `git` and `gh` shims. `N` = `R/bin/notify`, a script that appends `$#:$*` and a newline to `R/notified` and exits 0. `WAITS` = `item(P1, "901")`, `wt(P1, "901")`, `item(P1, "902")`, `wt(P1, "902")`, `item(P1, "903")`, `git branch item/903-w` in `P1`, one `rows(P1, &[pair("901", "red", "refused"), pair("902", "green", "wrong_test")].concat())` (`rows` overwrites the journal, `crates/orq-cli/tests/answer.rs:186-192`), and `ans(&[(ID3, Some(T1), "hold", "2026-01-05T11:00:00.000Z")])` (`T1` as in `answer.rs`, the end of the `pair` rows). `DONE` = `orq queue: done: no child runs, no item lock is held, and nothing in Now can start that this orq queue has not started already; orq status <Q> says why the others wait`. `REF(what, why, next)` = the three lines.

8. `orq_queue_notifies_each_listed_wait_once_and_skips_held_ones`. `WAITS`; `queue([p1], ["p1 901", "p1 902", "p1 903"], [], [], ["--notify=<N>"])`.
   - `orq queue <Q>`: exit 0, empty stderr. `R/notified` holds exactly `2:pending p1/901/refused/red-1` and `2:pending p1/903/branch_exists`, in that order. stdout's lines that start with `orq queue: notif` are exactly `orq queue: notified pending p1/901/refused/red-1` and `orq queue: notified pending p1/903/branch_exists`; its last line is `DONE`; no line holds `p1/902` or `started`.
   - `orq pending <Q> --json`: the `id` of each entry whose `held` is `false` is, in order, `ID1` and `ID2`; the one entry with `held` `true` has `id` `ID3`.
   - A second `orq queue <Q>`: exit 0, and `R/notified` has gained the same two lines (four in all).
9. `a_failing_notify_program_is_one_line_and_the_queue_ends_as_today`. As criterion 8, with `N` changed to append its line and exit 3. `orq queue <Q>`: exit 0, empty stderr; stdout's lines are exactly `orq queue: notify of p1/901/refused/red-1 failed: <N> exited with code 3`, `orq queue: notify of p1/903/branch_exists failed: <N> exited with code 3` and `DONE`; `R/notified` holds exactly two lines.
10. `an_unusable_notify_program_refuses_orq_queue_before_its_lock`. `WAITS` with no answers file and `F` absent. `NEXT` = `give --notify the absolute path of an executable file outside the project and its .orq folder, or leave --notify out`. Each run exits 1 with empty stdout; `F` does not exist afterwards:
    - flags `["--notify=rel/n"]`: stderr exactly `REF("--notify names no program orq can run", "rel/n is not an absolute path", NEXT)` and a newline;
    - flags `["--notify=<R/bin/plain>"]`, a file with mode 0o644: Why `<R/bin/plain> is not an executable regular file`;
    - flags `["--notify=rel/n"]` with `ORQ_SESSION` = `070`: stderr exactly `queue_session_refusal("ORQ_SESSION")`'s three lines and a newline (the session check comes first).
11. `without_notify_the_queue_prints_what_it_printed` (a control). `WAITS`; `queue([p1], ["p1 901", "p1 902", "p1 903"], [], [], [])`. `orq queue <Q>`: exit 0, empty stderr, stdout exactly `DONE` and a newline (fact 3); `R/notified` does not exist.

Every binary run is started with `output()`. No case runs a real agent, and no case's queue starts a child (fact 3); if one does, the RED stops and reports.

### Docs (no test; the orchestrating session checks them)

12. On the PR's head, each of these commands prints the number after it:

    ```sh
    grep -c 'pending <id>` once for each new wait' docs/specs/spec-04-cli.md        # 1
    grep -c 'once per new wait after each plan (item 070)' docs/specs/spec-04-cli.md  # 1
    grep -c 'names no program orq can run (item 070)' docs/specs/spec-04-cli.md     # 1
    grep -c 'orq queue: notify of <id> failed' docs/specs/spec-04-cli.md            # 1
    grep -c 'orq refused: --notify names no program orq can run' docs/specs/spec-04-cli.md  # 1
    grep -c 'item 070' docs/specs/spec-05-queue-and-limits.md                       # 1
    grep -c 'Open: the notifications' docs/roadmap.md                               # 0
    ```

    A missing docs line is added on main after the merge as a docs-only commit, and the PR notes it.

### Locked cases the change could affect

None changes, and none is expected to fail (fact 9):
- `notice.rs` in `orq-core`: the four kinds and `Notice::new` do not change; `Notice`'s equality stays field-wise;
- `notify_command.rs` in `orq-adapter-notify`: a notice from `Notice::new` still runs with five arguments;
- `run_with_limits.rs`, `replay_cap_count.rs` and the other `orq run` cases with a fake notifier: `orq run` does not change;
- `queue_loop.rs`, `queue_plan.rs` and the other loop cases in `orq-core`: without `with_notifier`, the loop does not change; `QueueFactsRead::new` gives no pending list;
- `queue*.rs` in `orq-cli`: no queue file there has `--notify` (fact 9), so `orq queue` builds no notifier and no pending list;
- `pending.rs`, `pending_evidence.rs`, `answer.rs` and `status*.rs`: `pending_view`, `status_view` and their texts do not change;
- `queue_file.rs`: the reader does not change;
- `closed_streams.rs`: no print macro is added; `argv_utf8.rs` and `short_flags.rs`: the usage lines do not change;
- `item_card.rs`, `item_areas.rs` and `item_shipped_fix.rs`: this file loads, its `Area:` is valid, its card is complete, and it has no `Fixes release:` line;
- `orq-arch`'s blueprint case: no crate and no dependency is added.

Which case covers which rule's boundary (red.md's "two cases per rule"):
- the notice: 1 (the kind, the id, no PR), 7 (two arguments; five for a PR notice; an exit code; a timeout);
- what is notified: 2 (held, merge, the other actions), 3 (a held wait skipped then notified once unheld; a merge skipped), 8 (a held answer through the binary; the ids equal `orq pending`'s);
- once per process: 3 (a wait seen again is not notified again), 4 (a failed one is not tried again), 8 (a new process notifies again);
- when: 3 (after the starts; at a later plan; `--once`), 6 (a stop before a notice);
- failures never stop the queue: 4 (core), 9 (binary);
- the start check: 10 (relative, not executable, after the session check);
- no change without `--notify`: 5 (core), 11 (binary).

## Expected size

11 new test cases (criteria 1 to 11) and no locked case changed: 11, under the caps of 24 and 40. At RED, 9 fail and 2 pass (the controls, criteria 5 and 11). Each criterion is one case; none may split. If the RED cannot cover a criterion within that, it stops before `shipcraft red` and reports.

Product lines (non-test code), predicted against the analogues of fact 10:
- `crates/orq-core/src/lib.rs`, about 25: the variant and its name, a field for the PR's presence, `pending`, `has_pr`;
- `crates/orq-core/src/pending.rs`, about 70: `PendingWait` and its getters 35, the private evidence port 20, `pending_waits` 15;
- `crates/orq-core/src/queue_loop.rs`, about 70: the facts' field, builder and getter 12, the ports' field and builder 8, the tried ids 3, the notice step and its two lines 45;
- `crates/orq-adapter-notify/src/lib.rs`, about 12 (`start`'s arguments 10, the doc comment 2);
- `crates/orq-cli/src/main.rs`, about 65: the `--notify` check and its refusal shared with `notify_refusal` 25, `GatheredFacts`' flag and pending list 15, the builder 5, the signal watcher 15, the imports 5;
- docs: about 9 lines (spec-04, spec-05, the roadmap).

About 251 product lines, about 361 at 1.44x (item 049a's measured overrun in `orq-core`), under the 1,000-line split rule; item 069's L1 predicted about 180, about 260. No split. Tests: about 750 lines, for information only.
