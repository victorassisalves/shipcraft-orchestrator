# Item 026: `orq run --queue` takes a session slot for each agent session and a session and a runner slot for each `shipcraft pr` (0.2 Flow)

Area: cli, slots

Status: draft by Claude for the RED, revised after four reviews (contract, testability, interface, failure). Victor delegated the delivery of the 0.2 items autonomously. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: two decorators in a new `orq-core` module, `SlottedAgents` (implements `AgentRunner`) and `SlottedPr` (implements `ShipcraftPr`), sharing one `SlotPorts` value: the `Slots` port, the limits, the queue file's path, `VcsDirs`, `Clock` and a notice sink. `run_with_fixes`, `run_in_worktree` and every other core function stay as they are. The CLI puts the decorators in `RunPorts` and `PrPorts` only when `--queue` is given.
- choice 2: an agent session takes one session slot. A `shipcraft pr` call takes the session slot first, then the runner slot. When the runner slot is busy, it releases the session slot before it waits. A slot is released only after the wrapped call returned. No slot is held while waiting. The run lock (item 012), and later item 027's item lock, are taken before any slot and held across a wait; a run never takes a lock while it holds a slot, so a lock and a slot never wait on each other.
- choice 3: a wait prints one line, once per decorated call, before its first sleep: `orq: no free <kind> slot in <file> (limit <n>); orq run waits and tries again every 5 s`. It names the kind that was busy at the first try. It does not start with `orq: waiting for`, which item 009's merge-wait line uses (fact 4).
- choice 4: the poll is `SLOT_POLL` = 5 s through the existing `Clock` port. Core tests use a fake clock; no core test sleeps.
- choice 5: `Err(Failed)` from `Slots::try_take` (a slot that cannot be judged, item 025 choice 5) is a wait, never the end of the run. Each distinct detail is printed once per call, `orq: slot notice: <detail>`. A `Refused` from the slots or the git dir is returned as a `Failed`, so `pr_steps` never reads it as Shipcraft's refusal. Any other `Err` ends the call with that error, after the decorator released what it held.
- choice 6: the slot's session dir is `VcsDirs::git_dir()` of the checkout the run works in, read once per decorated call before the first try. In a worktree run it is the worktree's git dir.
- choice 7: signals stay as item 008 made them. A wait is a `Clock::sleep` on the main thread, so the watcher ends the run at once. The watcher does not change: a slot held when a signal comes keeps its text, and item 025's probe frees it once the recorded group and session are gone (spec-05). A signal during a `shipcraft pr` slot wait gives item 009's PR-stage refusal (Limits).
- choice 8: `--queue=<file>` reads the queue file once, with item 024's `QueueFile`, before anything else of the run, the `--notify` check included. A bad file is refused with `QueueFile`'s three lines. The run's project must be listed: its canonical path must equal a `QueueProject::path`. Its path must hold no control character, and the slot folder `<file>.orq` must be a folder orq can create or use. Otherwise a three-line refusal. The lookup stays in the CLI, beside item 020's `notify_refusal`. The run reads only the limits from the file. It ignores the file's `[run]` flags, its lists and its work-in-progress limits.
- choice 9: `--queue=<file>` is a usage error when empty, when given twice, or when the item is not an item id (1 to 40 of `a` to `z`, `0` to `9` and `_`, starting with a letter or a digit, item 024 choice 5). The usage line does not change.
- choice 10: `--dry-run` with `--queue=<file>` reads no queue file and prints exactly what `--dry-run` prints without it. The usage rules of choice 9 still apply.
- choice 11: without `--queue`, nothing changes: the same ports, the same lines, no file under any `.orq` folder of a queue file (spec-05 criterion 29).
- choice 12: the item takes spec-05 criterion 18 too (a run killed with SIGKILL during a session whose group lives), as item 025 left it to this item, in one binary case. The slicing row names only 15 to 17 and 29.
- choice 13: group leadership is documented, not checked. The recorded pid names `shipcraft pr`'s group only when orq leads its process group (item 025 choice 9). `orq queue` starts each child in its own group (spec-05), and a run typed in a shell leads its job's group. orq neither refuses nor warns for a run that does not lead its group. spec-04 says it.
- choice 14: additive only. No locked test changes. No new crate, no new dependency, no `Cargo.toml`, `Cargo.lock` or blueprint change.

The file is `docs/items/item-026-slotted-run.md`, so the branch is `item/026-slotted-run`.

From spec-05 (the queue, limits and area lock, 0.2 Flow), its section "Limits across processes" and its criteria 15 to 18 and 29, and the 0.2 slicing row for item 026, which this item follows and which is not in the repository ("Slotted run (`orq run --queue`). The `SlottedAgents` and `SlottedPr` decorators: session then runner, never waiting while holding, one wait line, 5 s poll on `Clock`. `--queue=<file>` reads the limits; its usage errors (it needs an item id). Without the flag, no change. Criteria 15 to 17 and 29"). Also from ADR-001 (code owns timers), ADR-004 (ports and adapters), spec-04 (exit codes, three-line refusals), item 008 (signals), item 009 (the merge-wait line), item 013 (`SessionProbe`), item 017 (`--worktree`), item 020 (flags read as `--name=value`, the pinned usage line), item 024 (`QueueSource`, `QueueFile`, `QueueSpec::folder()`, the item id rule), item 025 (`Slots`, `SlotKind`, `SlotGuard`, `SlotFiles` and its Limits for this item) and item 029 (`ORQ_SESSION` and its test hygiene; it took `ORQ_SESSION` out of this item). Items 001 to 025 are on main at 68bed15 (v0.4.0 holds up to item 024); main is now at 04197e3, which adds only item 029's file. This item branches from main.

Today `SlotFiles` exists, but no run takes a slot. Two `orq run` processes can each start a paid agent session or a `shipcraft pr` call at once, whatever the queue file says. This item makes `orq run --queue=<file>` take the slots that file's folder holds.

## Discovery card

- Problem:
  - spec-05 caps agent sessions at 2 and `shipcraft pr` calls at 1 by default, across every run of one queue. Without a caller, item 025's slots limit nothing.
  - A run that waits while it holds a session slot can block another run that holds the runner slot and needs a session slot: a deadlock, and the local review would never start.
  - A wait that prints a line per poll floods the queue's log; a wait that prints nothing looks like a hang.
- Success signal, with the real binary, fake agents, fake `shipcraft` and fake `gh`:
  - two `orq run <P> 901 --queue=<Q>` under `sessions = 1`: their fake sessions never overlap, and the second run prints exactly one `orq: no free session slot in <Q> (limit 1); …` line for its wait, then runs once the first session ended;
  - a run waiting for the runner slot leaves its session slot file empty and unlocked;
  - SIGINT during a wait exits 130 at once with item 008's refusal, and the slot it waited for keeps its holder;
  - `orq run <P> 901` without `--queue` is as today.
- Out of this item:
  - the item lock `<file>.orq/items/<project>-<id>.lock` (item 027);
  - `orq status` and reading slots without taking them (item 028);
  - `ORQ_SESSION` (item 029);
  - `orq queue` and its loop (item 030), and the stale-base check (item 031);
  - work-in-progress limits and areas for a run (the planner, item 022, and the queue);
  - recording `shipcraft pr`'s own process group in the slot text (item 025 choice 9; Limits);
  - a slot for `shipcraft red` or the commit hook, which run the locked tests (Limits).
- Process:
  - The RED writes two new test files, `crates/orq-core/tests/slotted.rs` and `crates/orq-cli/tests/run_queue.rs`, and the stub module `crates/orq-core/src/slotted.rs`. `crates/orq-core/src/lib.rs` gains `mod slotted;` and `pub use slotted::*;` right after `pub use slots::*;` (line 1993).
  - The RED changes nothing in `orq-cli/src`. Before the GREEN, `--queue=<file>` is an unknown flag, a usage error, so the binary criteria fail but the usage control (criterion 13) and criterion 23 pass.
  - The RED changes no `Cargo.toml`, `Cargo.lock` or `architecture/blueprint.toml`. orq runs `shipcraft red` and commits `test: RED for item 026`, or the RED commits the tests, the stub and the lock together.
  - The GREEN adds one line to spec-04's `orq run` list (Behavior, "The command line"), and updates the `main.rs` comment "the notify program is checked before anything else of the run" to say that the `--queue` checks come first.

## Measured for this item

Checked on 2026-12-07 (UTC) on macOS 27.2 with rustc 1.99.1, cargo 1.99.1 and cargo-nextest, in scratch copies of the tracked files (`git archive`) with their own target folders, all deleted afterwards. Facts 1 to 10 ran at 68bed15; fact 11 and the second run of fact 10 ran at 04197e3 (which adds only item 029's file). Nothing ran in the real checkout but reads. No agent, `gh` or `shipcraft` ran; the binary runs used `run_mechanical.rs`'s fakes.

1. Ports and call sites (read).
   - `AgentRunner::run(&self, &SessionRequest)` (`crates/orq-core/src/lib.rs` 846) is reached only through `RunPorts::agents`: the RED session (`lib.rs` 1428), the GREEN session (1725), the mechanical session (`pr/item.rs` 215) and the fix session (`pr/journaled/resumable/fixes.rs` 297). `ShipcraftPr::pr(&self, title, body)` (`pr.rs` 7) is called once, in `pr_steps` (`pr.rs` 785). So one decorator in `RunPorts` and one in `PrPorts` cover every session and every `shipcraft pr` call, and no core function changes.
   - `pr_steps` reads `Err(ToolError::Refused(_))` from `ports.pr.pr` as Shipcraft's refusal (`orq: shipcraft pr ended: refused`, pr.rs 790). Hence choice 5's mapping.
   - `Clock` has only `sleep` (`pr.rs` 109). `VcsDirs::git_dir` (`journal.rs` 134) is what `locked` reads (`pr/journaled.rs` 73), and `GitCli` implements it (it compiled as `&dyn VcsDirs`).
   - `SessionProbe` stays on `ResumePorts` (`resumable.rs` 14), fed the raw `AgentCli`.
2. The journal's start row comes before the session. `rows.start(...)` runs right before `ports.agents.run(&request)` (`lib.rs` 1426 to 1428), and the progress line `orq: <phase> started: <role>` before that. `orq: shipcraft pr started: <title>` is printed right before `ports.pr.pr` (`pr.rs` 784). So a slot wait sits inside the phase's attempt: after its start row and its `started` line, before its end. The CLI's `follow` sets the PR stage from that `started` line (`main.rs` 284 to 291), so the watcher's refusal during a `shipcraft pr` slot wait is the PR-stage one (`main.rs` 186 to 199).
3. The interface below, with a scratch implementation of the Behavior and a scratch wiring of `--queue` in `main.rs`, compiled. `cargo clippy --workspace --all-targets --offline --locked -- -D warnings` gave no warning. `cargo nextest run --workspace --offline --locked` ran the 511 locked cases (`#[test]` in `crates/*/tests/*.rs` at 68bed15), all passing. So the wiring changes no locked case.
4. Scratch binary runs on the mechanical item 901, with the scratch wiring, the queue file `<root>/queue.toml` (`sessions = 1`, the project listed by absolute path) and the test holding `queue.toml.orq/session-1.lock` with `File::try_lock`, orq spawned with `process_group(0)`:
   - the wait line came 0.30 s after the spawn, after `orq: green started: claude`. No fake session ran;
   - after the test dropped its lock (7 s into the wait), orq took the slot at its next poll, ended 3.57 s later with exit 0 and `orq: done: item 901`. `session-1.lock` and `runner-1.lock` were then empty; `session-2.lock` did not exist;
   - a first count of `orq: waiting for` gave 2: the second was item 009's `orq: waiting for your merge of PR #13 …`. Hence choice 3's prefix;
   - SIGINT during the wait: exit 130 within 14 ms. stderr was `orq refused: orq run was interrupted`, `Why: orq got SIGINT while no agent session ran` and `Next: set aside the session's files (git stash push --include-untracked), then git switch main && git branch -D item/901-readme-word to start over (this drops any commit on item/901-readme-word), or finish the item by hand on item/901-readme-word`. The journal held the green attempt 1's start row and an `interrupted` end with `"session":null`. The slot file stayed empty, as the test had left it.
5. Scratch refusals:
   - a missing queue file gave exit 1 and `QueueFile`'s three lines: `orq refused: queue file <f> cannot be read`, `Why: <f> does not exist`, `Next: give orq the path of a queue file it can read`;
   - a queue file at the case root listing `path = "."` gave item 024's "is inside" refusal, not the "not listed" one: the case root holds the project. A queue file in `<root>/queues/` listing only `<root>/elsewhere` reached the "not listed" check, exit 1, and `<root>/queues/q.toml.orq` was not created;
   - `--dry-run` with a missing queue file: exit 0, the dry run's 7 lines, empty stderr.
6. Project paths. `QueueFile` gave the project `<root>/project with spaces` as its canonical path, and `fs::canonicalize` of the same argument matched it (fact 4 ran). `Case::new` canonicalizes the case root (item 020 fact 7). `QueueFile` checks control characters only in `[run]` flags (`queue_file.rs` 361), not in project paths (306 to 317), so a listed project whose path holds one passes item 024. `SlotFiles` refuses such a session dir on every take (`orq-adapter-journal/src/slots.rs` 172 to 186), and `DirBuilder::create` gives `AlreadyExists` for a regular file at the folder's path (188 to 194), so a later per-index open fails on every take. Hence the CLI checks of Behavior step 3 and 4 (read, not run).
7. Process groups. Under `cargo nextest run`, `/bin/kill -s 0 -- -<test pid>` exited 0: the test process leads its group (item 025 fact 2). `Guard::start` in `run_mechanical.rs` spawns orq with `process_group(0)`; `Command::output()` does not. The watcher stops the agent session and the notifier only, never `shipcraft pr` (`main.rs` 177 to 181). `AgentCli::stop_session` kills the session's group and empties its session file (`orq-adapter-agent/src/lib.rs` 62 to 89). `AgentCli::run` writes `session.json` after the spawn (lib.rs 304).
8. The command line (read, `main.rs` `fn run` from line 489, the flags at 495 to 520): `--dry-run`, `--worktree` and `--pack` are bare words; `--ci-cap=`, `--review-cap=`, `--merge-wait=` and `--notify=` take a value after `=` through `once`; any other argument that starts with `-` is a usage error. The usage line `orq: usage: orq run <project> <item> [--dry-run] | orq --version` is asserted exactly in `run_red.rs` 227, `run_worktree.rs` 730, `run_pack.rs` 598, `report.rs` 373 and `run_merge_wait.rs` 299. No locked case passes `--queue` to `orq run`. `ItemFiles` takes an item argument that holds `/` or ends in `.md` as a path (`orq-adapter-item-files/src/lib.rs` 55). `run_mechanical.rs`'s fakes write their calls to `<case root>/<name>.calls` (line 18).
9. Crates. `orq-cli` already depends on `orq-adapter-item-files` (`QueueFile`) and `orq-adapter-journal` (`SlotFiles`). The new core module needs no dependency.
10. This file, saved as `docs/items/item-026-slotted-run.md` in the scratch copy, passed `cargo nextest run -p orq-adapter-item-files real_items`, so item 023's `real_items_load_and_item_023_declares_item_files_while_old_fixtures_hold_whole` loads it.
11. The RED's stub (Frozen interface) compiled at 04197e3: with it and the two `lib.rs` lines, `cargo clippy -p orq-core --all-targets --offline --locked -- -D warnings` gave no warning. `SlottedAgents::run` names `self.inner`, `request` and the six `SlotPorts` fields in one `let _ = (...)`; `SlottedPr::pr` names `self.inner`, `self.ports`, `title` and `body`.

Not measured: criteria 17 to 22, 24 and 25 as written. Only one orq waiting on a lock the test held ran (fact 4); two `--queue` runs at once, a SIGKILL or a SIGINT during a session, `--worktree --queue` and the step 3 and 4 refusals rest on reads of items 013, 017 and 025 and of the code (facts 6 and 7), not on a run. The RED cannot run them either: until the GREEN, `--queue=` is a usage error. The core criteria were not run against the scratch implementation.

## Choices

1. Decorators in the core (ADR-004).
   - `SlottedAgents` wraps any `AgentRunner`, `SlottedPr` any `ShipcraftPr`. The core sees only the `Slots` port, so core tests fake every slot answer with values (fact 1).
   - Both share a `SlotPorts`: the `Slots`, the `QueueLimits`, the queue file's path (for the wait line), the `VcsDirs` (for the session dir), the `Clock` and a `notice: &dyn Fn(&str)`. `AgentRunner::run` and `ShipcraftPr::pr` have no progress callback, so the line goes through that sink. The CLI's sink writes stdout under its lock and writes nothing once a signal came, like `--worktree`'s progress closure.
   - `SlotPorts` holds no mutable state. The first-busy flag and the set of printed details belong to one decorated call.
   - Rejected: a slot step inside `run_with_fixes` (it would change a function every locked core case calls), and one type for both traits (one name for two jobs).
2. The take order.
   - An agent session: the session slot, `limits.sessions()`.
   - `shipcraft pr`: the session slot, then the runner slot, `limits.runners()`. It runs local CI and a local review session (spec-05).
   - Take all or none. When the runner slot is busy, the session slot is released before the wait line, before any notice and before the sleep. So no run waits while it holds a slot, and two runs cannot block each other on slots.
   - The run lock (item 012) is taken before any slot and held across a wait, and so will item 027's item lock. No lock is taken while a slot is held, so a lock and a slot never wait on each other.
   - Release in reverse order, runner then session, after the wrapped call returned, whatever it returned.
   - Rejected: holding the session slot while waiting for the runner (spec-05 forbids it), and taking the runner first (spec-05 fixes the order).
3. The wait line.
   - Once per decorated call that does not get its slots at the first try, before its first sleep. A later poll prints nothing, also when the busy kind changes (a `shipcraft pr` call that waited for a session slot, then for the runner slot). One call is one wait. spec-05 criterion 15's "prints its wait line exactly once" is read per wait.
   - The text names the kind, the queue file and the limit. It does not name a holder: `try_take` returns `None` without one (item 025 Limits). Item 028's status view shows holders.
   - Rejected: a line per poll (a 10 min wait would print 120 lines), and the prefix `orq: waiting for` (fact 4).
   - No line when the slots are finally taken. The next progress line (`orq: <phase> ended`, `orq: shipcraft pr ended`) shows the call went on.
4. The poll.
   - `SLOT_POLL` = 5 s, slept through `Clock::sleep` after each failed try. Core tests log the sleeps.
   - Binary cases wait for real. Each binary criterion waits at most a few polls.
5. `Err` from the ports.
   - `Err(Failed { detail, .. })` from `try_take`: item 025 returns it when no index is free and one could not be judged, and for its whole-call errors. It is a wait, like `None`, plus one `orq: slot notice: <detail>` line per distinct detail per call, after the wait line. A person reads the notice and empties the file; the run goes on by itself.
   - The whole-call errors that a run could hit at its start (a project path with a control character, a slot folder that cannot be created or is not a folder) are refused by the CLI before the run (Behavior step 3 and 4). What is left waits for good with one notice (Limits).
   - `Err(Refused(r))` from `try_take` or `git_dir` is returned as `Err(Failed { what: "slot", detail: <r.text()'s first line> })`. Reason: `pr_steps` reads a `Refused` from `ShipcraftPr::pr` as Shipcraft's own refusal (fact 1). No adapter returns `Refused` today.
   - Any other `Err` (`SlotFiles` gives none): the decorator releases what it holds and returns it. The core turns it into a port refusal, as for any `AgentRunner` error.
   - Control characters, tab included, are dropped from the notice and from the wait line's path.
6. The session dir.
   - `SlotPorts` calls `VcsDirs::git_dir()` once per decorated call, before the first try, and passes that path to every try of the call. Its `Err` is returned (a `Refused` as a `Failed`, choice 5): nothing taken, the wrapped call not made.
   - In the CLI, `dirs` is the `GitCli` of the checkout `run_item` runs in: the project, or the worktree with `--worktree`. That is the git dir whose `orq/session.json` `AgentCli` writes (item 013), so item 025's session probe finds the live session.
   - Rejected: `SessionRequest::session_dir()` (an `Option`, and `ShipcraftPr::pr` has no request), and a git dir read in the CLI before the run (it would need its own refusal).
7. Signals (item 008).
   - A wait is `Clock::sleep` on the main thread. The watcher thread stops the session (none runs), ends the open attempt as `interrupted`, writes the refusal and exits with 128 + n (fact 4). Nothing is released, because nothing is held.
   - A signal during a session or a `shipcraft pr` call exits without running the guards' drop (`std::process::exit`). The kernel frees the slot's lock, its text stays, and the probe frees it once the recorded group and session are gone: the watcher has just killed the session's group and emptied its session file (fact 7). The watcher does not change.
   - Rejected: dropping the guards in the watcher before `exit` (item 025's option). After a SIGTERM to orq alone, `shipcraft pr` lives on in orq's group (fact 7), and an emptied text would free its session and runner slots while it runs its CI and review. Leaving the text lets the group probe keep them taken.
   - A signal during a `shipcraft pr` slot wait (after `orq: shipcraft pr started:`) prints item 009's PR-stage refusal, which says `shipcraft pr` ran (fact 2). It did not start. The refusal's Next (check, then run `shipcraft pr` again) is still safe. This item does not change the watcher's text (Limits).
   - The interrupted attempt is recorded (fact 4). Two waits interrupted in a row count as two `interrupted` ends of that phase, which spec-05's queue resume rule counts (Limits).
8. The queue file and the project.
   - `--queue=<file>` reads the file with `QueueFile::read` (item 024), before anything else of the run. Its refusal is printed as it is, exit 1.
   - The run's project is found by path: `fs::canonicalize(<project>)` must equal the `path()` of one `QueueProject`. Item 024 stores canonical paths (fact 6). A project that is not listed, or whose path cannot be resolved, is refused in three lines (Behavior), exit 1. Reasons: item 024's location check guarantees only that the queue file is outside the listed projects, so a run of an unlisted project could keep the file where its sessions can write it; and item 027 needs the project's name for the item lock. The CLI keeps the matched `QueueProject` for that.
   - The lookup and its refusals stay in the CLI, as item 020's `notify_refusal` does. Rejected: a core function `queue_project(spec, project, canonical)`: one more public item for a check that criterion 16 pins through the binary. So item 024's note that `orq run --queue` "takes any `QueueSource`" is not followed here; items 028 and 030 still can.
   - The item does not need to be in a list. spec-05: the slots are shared by every run given `--queue`, "whether the queue started it or a person did".
   - The limits are read once, at the start. A later edit of the file does not change a running run's limits.
   - The file's `[run]` flags are not applied: the queue passes them on its children's command lines (spec-05). A run typed by a person takes only its own flags.
   - With `--worktree`, `<project>` is the main checkout, as today, and must be listed.
   - The checks run in this order: usage, then (without `--dry-run`) the queue file, the project, the project path, the slot folder, then item 020's `--notify` check. Item 027's item lock lives in the slot folder, so it comes after these checks.
   - Paths in the new refusals are shown as item 024 shows them (`escape_debug`), so one path reads the same in `QueueFile`'s refusal and in these.
9. Usage.
   - `--queue=<file>`: read like `--notify=` (fact 8), at most once, value not empty. A bare `--queue` is an unknown flag. The value may be relative; `QueueFile` resolves it.
   - With `--queue`, the item must be an item id by item 024's rule. A path (`docs/items/item-026-x.md`) is a usage error: the item lock (`<project>-<id>.lock`), the logs and the queue's entries name items by id.
   - The usage line stays pinned (fact 8), as for `--worktree`, `--pack` and the item 020 flags.
10. `--dry-run`. A dry run reads, prints a plan and starts nothing, and it already ignores `--worktree`, `--pack`, the caps and `--notify` (item 020 does not check the program on a dry run). With `--queue` it reads no queue file, creates no folder and prints exactly what it prints without the flag. So a dry run with `--queue` does not check the queue file or the project; `orq status` (item 028) is that check. Rejected: reading the file on a dry run (a second read path with its own tests).
11. Without `--queue`. `run_item` builds today's ports: no decorator, no `SlotFiles`, no queue read. So every locked case keeps its lines, calls and rows (fact 3), and nothing is created under any `.orq` folder of a queue file (spec-05 criterion 29). Criterion 29 rests on the locked cases (fact 3) and on criterion 23, a control.
12. Criterion 18. Item 025 tested the adapter's half (a SIGKILLed holder whose group lives keeps its slot). The binary half needs this item's flag, so it is criterion 20 here.
13. Group leadership. A check (`/bin/kill -s 0 -- -<own pid>`, fact 7) would cost one process per run, and a refusal would break runs from scripts. The gap: a run that does not lead its group, ended alone by any signal while its `shipcraft pr` lives, leaves both slots free. That is a SIGKILL, or a SIGINT, SIGTERM or SIGHUP sent to its pid only, which item 008's watcher handles without stopping `shipcraft pr` (fact 7). spec-04 says to start `--queue` runs from `orq queue` or as the first command of a shell job. The binary criteria spawn orq with `process_group(0)`.
14. Additive only. The core gains one module. The CLI gains one flag. No locked test changes.

## Behavior

### `SlotPorts`, `SlottedAgents`, `SlottedPr` (`orq-core`)

`W(kind, n)` is `orq: no free <kind.name()> slot in <queue> (limit <n>); orq run waits and tries again every 5 s`, where `<queue>` is the `queue` path given to `SlotPorts::new`, shown with `Path::display`, control characters (tab included) dropped. `limit(Session)` is `limits.sessions()`, `limit(Runner)` is `limits.runners()`. `slot(e)` is `e` itself, except that `Refused(r)` becomes `Failed { what: "slot", detail: <the first line of r.text()> }`.

`SlottedAgents::run(request)`:
1. `dir = dirs.git_dir()`. `Err(e)`: return `Err(slot(e))`. Nothing else happens.
2. `slots.try_take(Session, limit(Session), &dir)`:
   - `Ok(Some(guard))`: call `inner.run(request)`, then drop the guard, then return the inner result unchanged.
   - `Ok(None)`: busy.
   - `Err(Failed { detail, .. })`: busy, with `detail`.
   - any other `Err(e)`: return `Err(slot(e))`.
3. Busy: when this is the call's first busy try, `notice(W(Session, limit(Session)))`. When it carries a detail this call has not printed yet (compared after control characters, tab included, are dropped), `notice("orq: slot notice: <detail with control characters dropped>")`. Then `clock.sleep(SLOT_POLL)`, and step 2 again.

`SlottedPr::pr(title, body)`:
1. As step 1 above.
2. `try_take(Session, limit(Session), &dir)`. `Ok(None)` or `Err(Failed)`: busy with `Session` (step 4); the runner slot is not tried. Any other `Err(e)`: return `Err(slot(e))`.
3. With the session guard held, `try_take(Runner, limit(Runner), &dir)`:
   - `Ok(Some(runner))`: call `inner.pr(title, body)`, drop `runner`, then the session guard, then return the inner result unchanged.
   - `Ok(None)` or `Err(Failed)`: drop the session guard, then busy with `Runner` (step 4).
   - any other `Err(e)`: drop the session guard, return `Err(slot(e))`.
4. Busy: as step 3 of `run`, with the kind of this try in `W` (first busy try only), and the try's detail when it has one, then `clock.sleep(SLOT_POLL)`, then step 2 again. The wait line and the notices come after the session guard was dropped.

A decorated call holds at most one session slot and one runner slot, never sleeps or prints while it holds one, and prints at most one `W` line. The first-busy flag and the printed details belong to the call. The inner call's result, `Refused` included, is returned unchanged. The constructors call no port. Nothing else is logged, printed or written.

### The command line (`orq-cli`)

- `--queue=<file>`: accepted once, with a non-empty value, beside the other flags, in any order. A bare `--queue`, an empty value or a second `--queue=` is a usage error: the usage line on stderr, exit 2, nothing read or run.
- With `--queue=<file>`, an `<item>` that is not 1 to 40 bytes of `a` to `z`, `0` to `9` and `_`, with a first byte that is a letter or a digit, is the same usage error, with or without `--dry-run`.
- With `--dry-run`, `--queue=<file>` changes nothing: the file is not read.
- Without `--dry-run`, in this order, before item 020's `--notify` check. `show(x)` is `x.escape_debug()` (item 024's `show`); `<F>` is `show(spec.file())`, `<D>` is `show(spec.folder())`, `<project>` is `show` of the argument as given.
  1. `QueueFile::new().read(<file>)`. `Err(refused)`: `refused.refusal()` on stderr, exit 1.
  2. `<canonical>` is `fs::canonicalize(<project>)` when it succeeds, else `<project>` as given. When no `QueueProject` of the spec has `path() == Some(<canonical>)`, exit 1 with:
     - `orq refused: project <project> is not listed in queue file <F>`
     - `Why: orq run --queue takes its slots for a project of the queue file, and no project in <F> has the path <show(canonical)>`
     - `Next: add the project to [projects] in <F>, or run orq run without --queue`
  3. When `<canonical>` holds a control character (`char::is_control`, tab included), exit 1 with:
     - `orq refused: project <project> cannot take slots`
     - `Why: its path <show(canonical)> holds a control character, which a slot file cannot record`
     - `Next: move the project to a path without control characters, or run orq run without --queue`
  4. `DirBuilder::new().mode(0o700).create(spec.folder())`, `AlreadyExists` accepted, then `fs::metadata(spec.folder())` must be a folder. Otherwise exit 1 with:
     - `orq refused: queue folder <D> cannot be used`
     - `Why: <D> is not a folder` when the metadata says it is not one; else `Why: cannot create <D>: <io error>` or `Why: cannot read <D>: <io error>`
     - `Next: make <D> a folder orq can write, or run orq run without --queue`
  5. `SlotFiles::new(&spec.folder(), <the run's AgentCli as Arc<dyn SessionProbe + Send + Sync>>)`.
- `run_item` then builds `SlotPorts::new(&slot_files, spec.limits(), spec.file(), &git, &SystemClock, &notice)` with the `GitCli` of the checkout it runs in, and passes `SlottedAgents::new(agents, &slot_ports)` to `RunPorts::new` and `SlottedPr::new(&shipcraft, &slot_ports)` to `PrPorts::new`. `ResumePorts` keeps the raw `AgentCli` as its probe. `notice` writes its line and a newline to stdout under stdout's lock, unless a signal came.
- Without `--queue`, `run_item` builds exactly today's ports.
- spec-04 gains, under `orq run`: "`orq run <project> <item> --queue=<file>` takes the session and runner slots of that queue file's folder `<file>.orq` before each agent session and each `shipcraft pr` call, and waits for them; `<item>` must be an item id and the project must be listed in the file. The queue file and the project are checked before `--notify`. Start such a run from `orq queue` or as the first command of a shell job, so that it leads its process group (item 026)."

### Limits and open points for later items (not tested here)

- The wait is inside the phase's attempt (fact 2). `orq report`'s attempt time (item 019) counts the wait. A signal during a wait records an `interrupted` end with no session (fact 4); two in a row make spec-05's queue treat the item as waiting for a person (item 030 should know it). Moving the take before the start row would change `run_with_fixes`, which this item keeps.
- A signal during a `shipcraft pr` slot wait prints item 009's PR-stage refusal ("while shipcraft pr ran"), or in a fix round item 015's fix refusal, though `shipcraft pr` never started (choice 7). Its Next is still safe. Open for a later item: the notice sink could mark a slot wait so the watcher says "while orq waited for a slot".
- Criterion 21 pins the watcher's output for a signal during a session slot wait. What the watcher does with a held slot on a signal is not pinned here (criterion 25 checks only that the next run gets the slot), so a later signals item stays additive.
- Slot errors that remain wait for good with one notice: a slot file a person must empty, a folder orq cannot write once created (for example owned by another user), a git dir outside the project that holds a control character. A person reads the notice and acts; a signal ends the wait. Item 028 should show a run that waits on a slot notice, and item 030 should not count such a child as making progress.
- A `--queue` refusal (bad file, project not listed, project path, slot folder) happens before the run lock and the journal, so it leaves no row. Item 030 should treat such a child's exit 1 as "try again on a later plan", not restart it every tick (spec-05 criterion 20).
- The slot folder is created by the CLI check (Behavior step 4) before the `--notify` check, so a run refused for `--notify` leaves an empty `<file>.orq`.
- Criteria 17, 21, 22 and 25 check only the `session-*.lock` and `runner-*.lock` files directly in `F`, so item 027's `F/items/` does not change them. Criteria 13 to 16 and 24 check that `F` does not exist, or holds no slot file: each of those runs ends at usage, the queue read, the project checks or the folder check, before item 027 can name its lock. Item 027 keeps that order and takes its lock before the first decorated call.
- Limits are read once: raising or lowering a limit does not change a run that already started, waiting or not. Runs that read different limits share the same slot files, so the higher limit wins until those runs end. Item 025 also notes that a lowered limit does not see holders above it.
- Slots belong to one queue file. Runs given different queue files never exclude each other, even for one project.
- The fail-open case of item 025 choice 9 stays (choice 13): a run that does not lead its group, ended alone by any signal while its `shipcraft pr` lives, leaves both its slots free.
- A SIGKILL between an agent session's spawn and its session file's rename (item 013, fact 7) frees the session slot while the session lives. The window is one fsync and one rename.
- `shipcraft red` and the commit hook run the locked tests and take no runner slot. spec-05 limits only `shipcraft pr`.
- No fairness. Two waiting runs poll every 5 s; whichever tries first after a release wins. Two waits that collide once can keep colliding, since both sleep exactly 5 s; a session wait may then last as long as the `shipcraft pr` that holds the runner slot, because each of its polls takes the session slot for a moment. spec-05 leaves fairness and jitter to later specs.
- The run does not check its work-in-progress limits or areas. The queue does (items 022, 030); a person who runs by hand decides.
- The live check: criteria 17 to 22 and 25 are item 025's promised live check: two real `orq run --queue` processes on real slot files, real OS locks, real process groups and real signals, with fake agents. The first live use with paid agents comes with `orq queue` (item 030).

## Frozen interface

```rust
// orq-core: new module `slotted.rs`; `lib.rs` gains `mod slotted;` and `pub use slotted::*;`
// right after `pub use slots::*;`.
use crate::{
    AgentRunner, Clock, QueueLimits, SessionEnd, SessionRequest, ShipcraftPr, Slots, ToolError,
    VcsDirs,
};
use std::path::Path;
use std::time::Duration;

/// The sleep between two tries of a slot wait (item 026).
pub const SLOT_POLL: Duration = Duration::from_secs(5);

/// What `SlottedAgents` and `SlottedPr` share (item 026). Never grows.
pub struct SlotPorts<'a> { /* private: slots, limits, queue, dirs, clock, notice */ }
impl<'a> SlotPorts<'a> {
    /// `queue`: the queue file, for the wait line. `dirs`: the git dir each take records.
    /// `notice`: where the wait line and slot notices go.
    pub fn new(
        slots: &'a dyn Slots,
        limits: QueueLimits,
        queue: &'a Path,
        dirs: &'a dyn VcsDirs,
        clock: &'a dyn Clock,
        notice: &'a dyn Fn(&str),
    ) -> SlotPorts<'a>;
}

/// An `AgentRunner` that holds a session slot for each session (item 026).
pub struct SlottedAgents<'a> { /* private: inner, ports */ }
impl<'a> SlottedAgents<'a> {
    pub fn new(inner: &'a dyn AgentRunner, ports: &'a SlotPorts<'a>) -> SlottedAgents<'a>;
}
impl AgentRunner for SlottedAgents<'_> {
    fn run(&self, request: &SessionRequest) -> Result<SessionEnd, ToolError>; // Behavior
}

/// A `ShipcraftPr` that holds a session slot, then a runner slot, for each call (item 026).
pub struct SlottedPr<'a> { /* private: inner, ports */ }
impl<'a> SlottedPr<'a> {
    pub fn new(inner: &'a dyn ShipcraftPr, ports: &'a SlotPorts<'a>) -> SlottedPr<'a>;
}
impl ShipcraftPr for SlottedPr<'_> {
    fn pr(&self, title: &str, body: &str) -> Result<(), ToolError>; // Behavior
}

// orq-cli: `orq run <project> <item> [--queue=<file>]` beside the other flags; the usage line
// `orq: usage: orq run <project> <item> [--dry-run] | orq --version` does not change.
```

The texts are exactly those under Behavior. Every other public item keeps its signature and behavior. The PR names ADR-004.

The RED's stub (it compiled, fact 11): `SLOT_POLL`, `SlotPorts` (its six fields and `new`), `SlottedAgents::new` and `SlottedPr::new` in full; `SlottedAgents::run` and `SlottedPr::pr` return `Err(ToolError::Failed { what: "slot".into(), detail: "stub".into() })` and call no port. So that `-D warnings` finds no unread field, `run` names every field once (`let _ = (self.inner, request, self.ports.slots, self.ports.limits, self.ports.queue, self.ports.dirs, self.ports.clock, self.ports.notice);`) and `pr` names `let _ = (self.inner, self.ports, title, body);`, with no `#[allow]`.

## Acceptance criteria (countable)

### In `orq-core` (`crates/orq-core/tests/slotted.rs`)

Fixtures, with `use orq_core::*;`:
- `log`: one shared `Arc<Mutex<Vec<String>>>`. Every fake and the notice sink push to it, so the criteria compare one ordered list.
- `FakeSlots` implements `Slots`. Each `try_take(kind, limit, dir)` pushes `take <kind.name()> <limit> <dir.display()>`, then pops the next scripted answer (a test failure when none is left): `Free(k)` gives `Ok(Some(SlotGuard::new(kind, k, Path::new("/q.toml.orq/<kind>-<k>.lock"), release)))`, where `release` pushes `release <kind> <k>`; `Busy` gives `Ok(None)`; `Bad(d)` gives `Err(ToolError::Failed { what: "slot".into(), detail: d.into() })`; `Other` gives `Err(ToolError::Missing { program: "slot".into() })`; `Refuse` gives `Err(ToolError::Refused(Refusal::new("slot", "x", "y", "z")))`.
- `FakeDirs` implements `VcsDirs`. `git_dir` pushes `git_dir` and returns `Ok(PathBuf::from("/p/.git"))`, or, when set, `Err(ToolError::Failed { what: "git".into(), detail: "no dir".into() })`. `common_dir` returns `Err` and is never expected.
- `FakeClock` implements `Clock`. `sleep(d)` pushes `sleep <d.as_millis()>`.
- `FakeAgents` implements `AgentRunner`. `run(r)` pushes `run <r.prompt()>` and returns `Ok(SessionEnd::new(Some(0), false))`, or a set `Err`.
- `FakePr` implements `ShipcraftPr`. `pr(t, _)` pushes `pr <t>` and returns `Ok(())`, or a set `Err`.
- `notice` is a closure that pushes `notice <line>`.
- `L` = `QueueLimits::new(2, 2, 1)` unless a criterion says otherwise. `Q` = `Path::new("/q.toml")`. `ports` = `SlotPorts::new(&slots, L, Q, &dirs, &clock, &notice)`. `request` = `SessionRequest::new(&role, Phase::Green, Path::new("/p"), "go", Duration::from_secs(60))` with any `Role`.
- `W(kind, n)` = `notice orq: no free <kind> slot in /q.toml (limit <n>); orq run waits and tries again every 5 s`. `N(d)` = `notice orq: slot notice: <d>`. `T` = `take session 2 /p/.git`, `TR` = `take runner 1 /p/.git`, `S` = `sleep 5000`.

1. The constants and constructors (a control: it passes before the GREEN). `SLOT_POLL == Duration::from_secs(5)`. Building `ports`, `SlottedAgents::new(&agents, &ports)` and `SlottedPr::new(&pr, &ports)` pushes nothing to `log`.
2. A free session slot. Answers `[Free(1)]`. `SlottedAgents::run(&request)` is `Ok` and equals `SessionEnd::new(Some(0), false)`. `log` is exactly `[git_dir, T, run go, release session 1]`.
3. A busy session slot. Answers `[Busy, Busy, Free(2)]`. `run` is `Ok`. `log` is exactly `[git_dir, T, W(session, 2), S, T, S, T, run go, release session 2]`: one wait line for three tries, and `git_dir` once.
4. The inner result passes through, and the slot is released after it. `FakeAgents` returns `Err(ToolError::Missing { program: "claude".into() })`. Answers `[Free(1)]`. `run` returns that same `Err`. `log` is exactly `[git_dir, T, run go, release session 1]`.
5. Slots that cannot be judged wait, with one notice per distinct detail, compared after control characters are dropped. Answers `[Bad("a"), Bad("a"), Bad("b\u{7}"), Bad("b"), Free(1)]`. `run` is `Ok`. `log` is exactly `[git_dir, T, W(session, 2), N(a), S, T, S, T, N(b), S, T, S, T, run go, release session 1]`.
6. Errors that end the call.
   - Answers `[Other]`: `run` returns `Err(ToolError::Missing { program: "slot".into() })`, and `log` is exactly `[git_dir, T]`.
   - `FakeDirs` set to fail, no answers: `run` returns `Err(ToolError::Failed { what: "git".into(), detail: "no dir".into() })`, and `log` is exactly `[git_dir]`.
   - Answers `[Refuse]`: `run` returns `Err(ToolError::Failed { what: "slot".into(), detail: "slot refused: x".into() })`, and `log` is exactly `[git_dir, T]`. Again with `SlottedPr::pr("t", "b")` and answers `[Refuse]`: the same `Err` and the same new part of `log`.
7. `shipcraft pr` with both slots free. Answers `[Free(1), Free(1)]`. `SlottedPr::pr("t", "b")` is `Ok(())`, and `log` is exactly `[git_dir, T, TR, pr t, release runner 1, release session 1]`. Again with `FakePr` returning `Err(ToolError::Refused(Refusal::new("shipcraft", "w", "y", "n")))` and answers `[Free(1), Free(1)]`: `pr` returns that same `Err` (unchanged, still `Refused`), and the new part of `log` is the same six entries.
8. A busy runner slot releases the session slot before it waits.
   - Answers `[Free(2), Busy, Free(1), Free(1)]`. `pr` is `Ok(())`. `log` is exactly `[git_dir, T, TR, release session 2, W(runner, 1), S, T, TR, pr t, release runner 1, release session 1]`.
   - Again with answers `[Free(2), Bad("r"), Free(1), Free(1)]`: `pr` is `Ok(())`, and the new part of `log` is exactly `[git_dir, T, TR, release session 2, W(runner, 1), N(r), S, T, TR, pr t, release runner 1, release session 1]`.
9. A busy session slot never tries the runner. Answers `[Busy, Free(1), Free(1)]`. `log` is exactly `[git_dir, T, W(session, 2), S, T, TR, pr t, release runner 1, release session 1]`.
10. One wait line when the busy kind changes. Answers `[Busy, Free(1), Busy, Free(1), Free(1)]`. `log` is exactly `[git_dir, T, W(session, 2), S, T, TR, release session 1, S, T, TR, pr t, release runner 1, release session 1]`.
11. Each call is its own wait, slot errors on `shipcraft pr` wait, and other errors on the runner release the session.
    - Two calls of `run(&request)` in a row, answers `[Bad("a"), Free(1), Bad("a"), Free(1)]`: `log` is exactly `[git_dir, T, W(session, 2), N(a), S, T, run go, release session 1, git_dir, T, W(session, 2), N(a), S, T, run go, release session 1]`.
    - `pr` with answers `[Bad("s"), Free(1), Bad("r"), Free(1), Free(1)]` is `Ok(())`, and `log` is exactly `[git_dir, T, W(session, 2), N(s), S, T, TR, release session 1, N(r), S, T, TR, pr t, release runner 1, release session 1]`.
    - `pr` with answers `[Free(1), Other]`: returns `Err(ToolError::Missing { program: "slot".into() })`, and `log` is exactly `[git_dir, T, TR, release session 1]`, with no `S` and no notice.
12. The limits come from `QueueLimits`. With `QueueLimits::new(4, 1, 2)`, `pr` with answers `[Free(1), Busy, Free(1), Free(2)]`: `log` is exactly `[git_dir, take session 1 /p/.git, take runner 2 /p/.git, release session 1, notice orq: no free runner slot in /q.toml (limit 2); orq run waits and tries again every 5 s, S, take session 1 /p/.git, take runner 2 /p/.git, pr t, release runner 2, release session 1]`.

### In `orq-cli` (`crates/orq-cli/tests/run_queue.rs`)

Fixtures, built from `run_mechanical.rs`'s fakes for item 901 (its `prepare` in mode `committed`: a mechanical run that ends with exit 0 and `orq: done: item 901`):
- One case root `R` (`Case::new`). Two projects, `P1` = `R/p1` and `P2` = `R/p2`, each made with `Case::init_at` and the same files as `prepare` (`.shipcraft.toml`, item 901, the briefs, a baseline commit). One `bin` folder of fakes on `PATH` serves both. Each fake finds its project with `git rev-parse --show-toplevel`; `<n>` is that folder's name (`p1`, `p2`, or the worktree's name). Each fake appends its arguments to `R/calls-<n>/<name>.calls` (the folder made on first use) and keeps its counts (`gh.views` and the like) in `R/calls-<n>/`, so two runs never share a count. "No fake was called for `<n>`" means `R/calls-<n>` does not exist.
- `R/events` is one shared file. The fake `claude` appends `start <n>` when it starts and `end <n>` right before it exits. The fake `shipcraft pr` appends `pr-start <n>` and `pr-end <n>` the same way. Each appends one whole line with `>>`.
- Holds: while `R/hold-<n>` exists, the fake `claude` of `<n>` waits after its `start <n>` line (polling every 50 ms, giving up after 60 s with exit 97). While `R/hold-pr-<n>` exists, the fake `shipcraft pr` of `<n>` waits the same way after `pr-start <n>`. The test creates a hold before it spawns the run, and removes it to let the fake go on.
- Each fake appends its `end <n>` or `pr-end <n>` line before it writes anything to stdout, and records its own pid in `R/pid-<n>` (or `R/pid-pr-<n>`) when it starts, so the drop guard can end its process group, and a fake whose orq died (criterion 20) still records its end.
- `Q` = `R/queues/q.toml`, outside both projects, listing `[projects.p1]` and `[projects.p2]` with their absolute paths and the `[limits]` a criterion gives. `F` = `R/queues/q.toml.orq`.
- `run(P, extra)` spawns the real `orq` as `run <P> 901 <extra…>`, in `P`, with the fakes' `PATH`, `ORQ_SESSION` removed from its environment (item 029), stdout and stderr to files, stdin null and `process_group(0)` (fact 7). A drop guard kills any orq and any fake process group the case started, on every path.
- Every 'once ...' wait in criteria 17 to 22 and 25 polls every 50 ms, with a deadline of 30 s from its start. The case fails with a message naming the awaited condition when the deadline passes, and fails at once, with the run's exit code, stdout and stderr, when a run it waits on has already exited (`try_wait` is `Some`). 'Within N s' bounds are checked the same way. So before the GREEN, where `--queue=` is a usage error, each of these criteria fails within about a second and none hangs.
- `WL(kind, n)` = `orq: no free <kind> slot in <Q> (limit <n>); orq run waits and tries again every 5 s`. "A slot wait line" is any stdout line that starts `orq: no free ` and contains ` slot in `. "Green window" is the stdout lines strictly between `orq: green started: claude` and `orq: green ended: exit 0`; "pr window" is those strictly between the first `orq: shipcraft pr started: ` and the next `orq: shipcraft pr ended: exit 0`.
- "Slot files of `F`" are the entries directly in `F` whose names match `session-<k>.lock` or `runner-<k>.lock`. Other entries of `F` are never checked (item 027 adds `F/items/`).
- "No overlap": in `R/events`, read once both runs have exited, the lines come in pairs: each `start`/`pr-start` line is followed directly by its own `end`/`pr-end` line. "No `pr` overlap": the same, for the `pr-start` and `pr-end` lines alone.
- `holder(pid, dir)`: a file whose bytes end in one `\n` and parse (`serde_json`) to exactly `{"v":1,"pid":<pid>,"session_dir":"<dir>"}` (item 025).
- `USAGE` = `orq: usage: orq run <project> <item> [--dry-run] | orq --version\n`.

13. Usage (a control: it passes before the GREEN, where `--queue=` is an unknown flag). Each of these, run as `orq run <P1> 901 <flags>` (or with the item named instead of `901`) with `output()` from `P1`, exits 2 with stderr exactly `USAGE` and an empty stdout: `--queue`; `--queue=`; `--queue=<Q> --queue=<Q>`; `--queue=<Q>` with the item `docs/items/item-901-readme-word.md`, `901.md`, `Abc`, `_1`, and 41 bytes of `1`; and each of those item cases again with `--dry-run`. Afterwards no fake was called for `p1`, and `P1/.git/orq` and `F` do not exist.
14. `--dry-run` ignores `--queue`. `orq run <P1> 901 --dry-run --queue=<R/missing.toml>` gives the same exit code (0), stdout and stderr, byte for byte, as `orq run <P1> 901 --dry-run`, and `R/missing.toml.orq` does not exist.
15. A queue file orq cannot use.
    - `--queue=<R/missing.toml>`: exit 1, empty stdout, stderr exactly `orq refused: queue file <R>/missing.toml cannot be read\nWhy: <R>/missing.toml does not exist\nNext: give orq the path of a queue file it can read\n`.
    - `--queue=<R/missing.toml> --notify=/nonexistent`: the same exit, stdout and stderr (the queue file is checked before `--notify`).
    - `Q` with `[limits]` `sessions = 3`: exit 1, empty stdout, stderr's three lines start `orq refused: queue file <Q> is not valid`, then `Why: limits.sessions is 3; it must be from 1 to 2`, then `Next: fix the queue file and run again`.
    - After all three: no fake was called for `p1`, and `P1/.git/orq`, `F` and `R/missing.toml.orq` do not exist.
16. A project that is not listed. `Q` lists only `[projects.p2]`. `orq run <P1> 901 --queue=<Q>`: exit 1, empty stdout, stderr exactly `orq refused: project <P1> is not listed in queue file <Q>\nWhy: orq run --queue takes its slots for a project of the queue file, and no project in <Q> has the path <P1>\nNext: add the project to [projects] in <Q>, or run orq run without --queue\n`. No fake was called for `p1`, and `P1/.git/orq` and `F` do not exist.
17. Two sessions never overlap (spec-05 criterion 15). `sessions = 1`. `hold-p1` exists. `A = run(P1, --queue=<Q>)`; once `R/events` holds `start p1`, `B = run(P2, --queue=<Q>)`; once B's stdout holds a slot wait line, the test reads `F/session-1.lock`: it is `holder(<A's pid>, <P1>/.git)`. The test removes `hold-p1` 6 s after it saw that line (more than one poll). Both exit 0 within 60 s. Then:
    - no overlap;
    - B's green window holds exactly one slot wait line, and it is `WL(session, 1)`; B's stdout holds no slot wait line before `orq: green started: claude`. Lines after `orq: green ended: exit 0` are not counted, for A or for B: a later `shipcraft pr` call may wait once more;
    - A's stdout holds no slot wait line before its `orq: green ended: exit 0`;
    - every slot file of `F` is empty.
18. A session and `shipcraft pr` never overlap (spec-05 criterion 16). `sessions = 1`, `runners = 1`. `hold-pr-p1` exists. `A = run(P1, --queue=<Q>)`; once `R/events` holds `pr-start p1`, `B = run(P2, --queue=<Q>)`; once B's stdout holds `WL(session, 1)`, `R/events` holds no `start p2`. The test removes `hold-pr-p1`. Both exit 0 within 60 s. No overlap, `start p2` comes after `pr-end p1`, and B's green window holds exactly one slot wait line, `WL(session, 1)`.
19. Two `shipcraft pr` calls never overlap, and the waiting run holds no session slot (spec-05 criterion 17). `sessions = 2`, `runners = 1`. `hold-pr-p1` exists. `A = run(P1, --queue=<Q>)`; once `R/events` holds `pr-start p1`, `B = run(P2, --queue=<Q>)`. Once B's stdout holds `WL(runner, 1)`, the test reads at once: `F/session-2.lock` is empty, and its own `OpenOptions` open of that file gets `Ok` from `try_lock` (then the test drops it). The test removes `hold-pr-p1`. Both exit 0 within 60 s. Then: no `pr` overlap (B's session runs while A's `shipcraft pr` waits, so the session lines are not checked); `pr-start p2` comes after `pr-end p1`; B's pr window holds exactly one slot wait line, `WL(runner, 1)`; A's stdout holds no slot wait line.
20. A run killed with SIGKILL during a session whose group lives (spec-05 criterion 18). `sessions = 1`. `hold-p1` exists. `A = run(P1, --queue=<Q>)`; once `R/events` holds `start p1` and `<P1>/.git/orq/session.json` exists and is not empty, the test sends `SIGKILL` to A's pid alone (`/bin/kill -s KILL <pid>`, not its group) and reaps A. The fake `claude` lives on in its own group (`AgentCli`'s `process_group(0)`). `B = run(P2, --queue=<Q>)`. Once B's stdout holds `WL(session, 1)`, `R/events` holds no `start p2` for the next 6 s (more than one poll). The test removes `hold-p1`; once `R/events` holds `end p1`, `start p2` appears within 10 s (one poll and a margin). B exits 0 within 60 s, and its green window holds exactly one slot wait line.
21. A wait is interruptible and releases nothing it does not hold (item 008). `sessions = 1`. The test creates `F`, writes `{"v":1,"pid":4242,"session_dir":"/x/.git"}` and `\n` into `F/session-1.lock`, and holds it with `try_lock`. `B = run(P1, --queue=<Q>)`. Once its stdout holds `WL(session, 1)`, the test sends SIGINT to B's pid. B exits 130 within 2 s. Its stdout is exactly these five lines: `orq: item 901: Fix a word in the README (0.1 Pilot)`, `orq: branch item/901-readme-word created from main`, `orq: mechanical lane: no RED and no lock; the green session makes the change`, `orq: green started: claude` and `WL(session, 1)`. Its stderr is exactly `orq refused: orq run was interrupted\nWhy: orq got SIGINT while no agent session ran\nNext: set aside the session's files (git stash push --include-untracked), then git switch main && git branch -D item/901-readme-word to start over (this drops any commit on item/901-readme-word), or finish the item by hand on item/901-readme-word\n`. `R/events` does not exist. The only slot file of `F` is `session-1.lock`, with the same bytes the test wrote. The last journal row of `P1/.git/orq/journal.jsonl` is the green attempt 1's end with `"result":"interrupted"`.
22. A worktree run records the worktree's git dir. `sessions = 1`. `hold-item-901` exists. `A = run(P1, --worktree --queue=<Q>)`; once `R/events` holds `start item-901`, `F/session-1.lock` is `holder(<A's pid>, <G>)`, where `<G>` is `git -C <P1>.orq/item-901 rev-parse --path-format=absolute --git-dir`. The test removes the hold. A exits 0 within 60 s, its stdout holds no slot wait line, and every slot file of `F` is empty.
23. Without `--queue`, nothing changes (spec-05 criterion 29; a control: it passes before the GREEN). `Q` lists `p1` with `sessions = 1`. The test creates `F`, writes `{"v":1,"pid":4242,"session_dir":"/x/.git"}` and `\n` into `F/session-1.lock`, and holds it with `try_lock`. `orq run <P1> 901` (no `--queue`) exits 0 with `orq: done: item 901` last, and its stdout holds no slot wait line and no `orq: slot notice: ` line. `F` holds exactly `session-1.lock`, with the same bytes, still held by the test. Criterion 29 rests on the locked cases (fact 3) and this control.
24. A project or a slot folder that cannot take slots (Behavior step 3 and 4).
    - `P3` = `R/p\u{1}3` (a folder whose name holds the byte 0x01), made like `P1`, and `Q` lists it as `[projects.p3]` with its absolute path, the byte 0x01 written in the TOML string as the escape `\u0001` (in the Rust literal `\\u0001`), since TOML refuses a raw control character in a string (a raw byte gives item 024's `is not valid` refusal instead). `orq run <P3> 901 --queue=<Q>`: exit 1, empty stdout, stderr exactly `orq refused: project <R>/p\u{1}3 cannot take slots\nWhy: its path <R>/p\u{1}3 holds a control character, which a slot file cannot record\nNext: move the project to a path without control characters, or run orq run without --queue\n`, where `\u{1}` is written as those six ASCII characters (`escape_debug`), not the byte. `F` and `P3/.git/orq` do not exist.
    - `F` is a regular empty file. `orq run <P1> 901 --queue=<Q>`: exit 1, empty stdout, stderr exactly `orq refused: queue folder <F> cannot be used\nWhy: <F> is not a folder\nNext: make <F> a folder orq can write, or run orq run without --queue\n`. `F` is still a regular empty file; no fake was called for `p1`, and `P1/.git/orq` does not exist.
25. A signal during a session frees the slot for the next run (item 008). `sessions = 1`. `hold-p1` exists. `A = run(P1, --queue=<Q>)`; once `R/events` holds `start p1` and `<P1>/.git/orq/session.json` exists and is not empty, the test sends SIGINT to A's pid. A exits 130 within 10 s and is reaped. The test waits until the group in `R/pid-p1` is gone (`/bin/kill -s 0 -- -<pid>` fails, at most 10 s), then removes `hold-p1`. `B = run(P2, --queue=<Q>)` exits 0 within 60 s, `R/events` holds `start p2`, and B's stdout holds no slot wait line.

### Locked cases the change could affect

None changes, and none is expected to fail (fact 3):
- the usage asserts of `run_red.rs` 227, `run_worktree.rs` 730, `run_pack.rs` 598, `report.rs` 373, `run_merge_wait.rs` 299, `run_dry_run.rs` 226 and `short_flags.rs` 99: the usage line and every listed bad flag stay usage errors;
- every `orq-cli` run case (`run_*.rs`): without `--queue`, `run_item` builds today's ports;
- the `--notify` cases of `run_caps.rs` and `run_merge_wait.rs` (item 020): without `--queue`, the `--notify` check is still the first check of the run;
- `crates/orq-core/tests/slot_types.rs` and `crates/orq-adapter-journal/tests/slot_files.rs` (item 025), `queue_spec.rs` and `queue_file*.rs` (item 024): nothing they call changes;
- `orq-arch`'s `every_crate_follows_the_blueprint`: no crate or dependency changes;
- `crates/orq-adapter-item-files/tests/item_areas.rs`'s `real_items_load_and_item_023_declares_item_files_while_old_fixtures_hold_whole`, which loads every file in `docs/items`: this file loads (`Area: cli, slots`, fact 10).

## Expected size

25 new test cases are planned, one per criterion, at most 31, and no changed case. Three are controls that pass before the GREEN (criteria 1, 13 and 23). Budget per criterion:
- criteria 1 to 12 (`orq-core`): 1 each, at most 2 each for criteria 6, 7, 8 and 11 when split (at most 16);
- criteria 13 to 16 (`orq-cli`, refusals and usage): 1 each, at most 2 for criterion 15 (at most 5);
- criteria 17 to 22 (`orq-cli`, slots across processes): 1 each (6);
- criterion 23: 1 (1);
- criterion 24: 1, at most 2 when split (at most 2);
- criterion 25: 1 (1).

That is at most 31 cases, within the 36 this item allows. The binary criteria 17 to 22 and 25 each wait at most a few real 5 s polls; together they add about a minute and a half to the suite. If the RED cannot cover a criterion within its budget, it stops before `shipcraft red` and reports.
