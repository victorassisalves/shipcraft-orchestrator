# Item 096: a cancelled `orq run` returns instead of parking, takes no step after the cancel, and releases what it holds (plan A3, part 2 of 2)

Lane: behavior
Area: *
Branch: item/096-cancelled-run-returns

A new behavior, not a fix of shipped behavior; what `orq run` prints and its exit codes do not change. Item 081 (`docs/items/item-081-cancellable-run.md`) makes the run's cancel a value, `orq_platform::Cancel`, runs the core's run on a worker thread through `orq_platform::until_cancelled`, and lets `main` return every exit code. It leaves the worker parked for good after a cancel, at the first gate it reaches (item 081, choice 9 and L1): the git, gh and shipcraft stop gates and item 078's `Ended::Cancelled` arms, the agent runner's three `wait_forever` calls, the progress sink and the worktree checkout. Those parks are what keep the core from taking a step after the signal today (items 008, 017 and 055). In `orq run` they cost nothing, because the process ends. In a process that lives on, the desktop app of ADR-012, each cancelled run leaves a parked thread that holds the run lock, the slots and the journal handle until the app exits, and a second run of the same checkout is refused while the first one's lock is held. This item replaces every park by a return: a cancelled call gives the core `ToolError::Cancelled`, which the core reads as a failure and which every later port call also gives, so the run returns with no step after the cancel, and the run use case then drops what the run held.

Status: draft by Claude, the second part of plan A3, split from item 081 (its choice 16). It is not ready for its RED: its facts depend on items 078 to 081, none of which is on main at 1ce31c3, so the interface and the criteria below are proposed, and its first Process step completes and freezes them against item 081's merged code. On 2026-12-11 Victor gave the orchestrating session full autonomy over the architecture items (ADR-011, ADR-012): it decides each open point with the recommended default and lists it. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the lane is behavior, with a RED and a GREEN; `shipcraft red` runs without `--fix`.
- choice 2: how a cancel reaches the core: a new variant `ToolError::Cancelled { what, detail }`, with `detail` always `cancelled`, returned by each adapter where item 081 parks. The core reads it as it reads `Failed`, with the same `what` and `detail`, as item 078 reads `TimedOut` (item 078, choice 8, and its 13 exhaustive matches joined by an or-pattern, fact 2 there). A `Refused` would be read as Shipcraft's or the hook's own refusal (item 078, choice 8); a `Failed` would be correct in behavior but would let a later reader take a cancel for a broken tool. The core needs no cancel of its own and no new port: once the cancel is set, every port call that runs or writes something returns `Cancelled` at once, so whatever path the core takes after the first one, each later step that goes through a gated port does nothing, and the run returns. Ports that write with no gate are the exception to check (choice 3). The refusal the core returns is not printed: the run use case returns its interrupted outcome (item 081, choice 7), whatever the core returned.
- choice 3: which calls return `Cancelled`, where item 081 parks: the git, gh and shipcraft gates and item 078's `Ended::Cancelled` arms of an adapter given `with_cancel` (an adapter given `with_stop` keeps parking, as item 055's locked `stop_is_read_at_each_call_and_parks_every_spawn_site` cases in `git_stop.rs`, `gh_stop.rs` and `shipcraft_stop.rs` and item 078's criteria 14, 16 and 18 assert; after item 081 the run use case wires every adapter with `with_cancel`, so `with_stop` is left for a caller that ends its process); `AgentCli`'s `run` before and after a stopped session and its spawn once stopped (`crates/orq-adapter-agent/src/lib.rs:315-331`, 464 at 1ce31c3), and the draft runner's, for a runner given the new `with_cancel` (a runner without it keeps parking, as the locked `crates/orq-adapter-agent/tests/stop_session.rs` asserts: "run returned" fails there, and `draft_runner.rs` stops a draft the same way); the progress sink of the run use case and `orq-cli`'s `progress_line`, which drop every event after the cancel and return (item 055: no line after the signal); `Checkout::run_events`, which returns the inner run's result. The journal needs no gate: the run use case ends its open attempt at the cancel, and `JournalFiles` appends nothing after that (`crates/orq-adapter-journal/src/lib.rs:61-62`). The notify program needs none: once stopped, no later one starts (item 070). Other writes have no gate today and the first Process step lists each one a run can reach after a cancelled call, with what it writes: the journal's context-pack and kept-report files (items 018 and 038, through `JournalFiles` and `ItemFiles` beside the journal rows), the slot files (`SlotFiles`, taken before a session or `shipcraft pr` and released by `SlotGuard`'s drop) and any other write of `orq-adapter-item-files` or `orq-adapter-journal` on a failure path; each one is either shown unreachable after a `Cancelled`, or gated by the run's `Cancel` in this item (the adapters may take it: the support layer is theirs), counted in Expected size.
- choice 4: the run's clock. The merge wait sleeps 30 s between reads and the slot waits sleep too (`Clock::sleep`). The run use case gives the run a clock whose `sleep` sleeps in steps of at most 100 ms and returns as soon as the cancel is set; the core's next port call then gives `Cancelled`. Every loop that sleeps is capped by its failed reads or its count (`FAILED_READS`, the merge-wait minutes counted in polls); the first Process step checks each one, because a loop capped by the wall clock alone would spin until its time is up (open decision (a)).
- choice 5: what the run use case waits for. It returns the interrupted outcome at once, as in item 081, and keeps the worker's handle. A caller that lives on can wait for the run to have returned (its locks released) through the outcome, with a bound; `orq-cli` does not wait (spec-06 point 4's 3 s bound). A long-class call already running (item 078, choice 7: `git commit`, `git switch`, `git worktree add`, `shipcraft red`, `check`, `pr`) still finishes or runs to its deadline first, so the wait can last up to that call's deadline.
- choice 6: the locks. The run lock is held by the journal's `JournalFiles` and released when its last handle drops, which now happens when the worker returns. The item lock of a `--queue` run stays forgotten in `orq-cli` (`main.rs:968` at 1ce31c3), since only `orq run` takes it and its process ends; the slots' guards drop with the worker.
- choice 7: the specs. spec-06 point 4's "Every port call that writes (git, shipcraft, gh, an agent start) parks instead of running." becomes "Every port call that writes (git, shipcraft, gh, an agent start) returns at once as cancelled instead of running, and the run returns (item 096); an adapter given the process-wide stop flag (`with_stop`) parks instead." and spec-04's sentence "After the signal, `orq run` starts no new git, gh or shipcraft process and prints no new progress line" stays as it is.
- choice 8: the order: after item 081 and after item 088, which the plan fixes right after item 081 and which splits the core's `lib.rs`, where most of this item's core arms are; so this item's RED re-anchors to 088's files. Area `*`: it crosses the core, four adapters, `orq-app` and `orq-cli`.
- choice 9: the number. `081b` cannot be used (item 081, choice 16); 092 is promised to item 079's fallback split and 093 to 095 to item 080's draft parts, so 096 is the first number above 092 that no item file, plan row or draft claims at 1ce31c3. If another draft takes it first, the orchestrating session renumbers this file and item 081's references to it.

Open decisions for Victor (the orchestrating session took them as above; each is raised in the PR):
- (a) a loop of the core that is capped only by the wall clock (choice 4): the first Process step lists each sleeping loop and its cap; if one has no cap but time, this item gives the clock's `now` a cancelled run's end, or splits that loop off.
- (b) whether the outcome's wait (choice 5) belongs to `orq_platform::until_cancelled`, which item 081 freezes without a handle, or to a new function beside it (the proposed interface below adds one, so item 081's locked cases stay unchanged).
- (c) the number 096 (choice 9).

The file is `docs/items/item-096-cancelled-run-returns.md`, so the branch is `item/096-cancelled-run-returns`. It runs from main once items 081 and 088 have merged and the first Process step has amended this file.

Sources:
- AGENTS.md (the Shipcraft block; format and lint), `.shipcraft/briefs/red.md` and `green.md`.
- ADR-012 and its amendments, among them the cancel amendment item 081 commits; ADR-011 and its amendments (the support layer, the command runner).
- Items 008, 017, 055 (the parks and the interrupt), 018 and 038 (the pack and kept-report files), 070 (the notify program's stop), 078 (`TimedOut`, its 13 matches and 5 wildcard sites, the classes of choice 7), 079 (`RunState`), 080 and its parts 093 to 095 in its draft (the run use case in `orq-app`), 081 (the token, `until_cancelled`, the parks it keeps), 088 (the split of the core's `lib.rs`).
- Code read at 1ce31c3: `crates/orq-cli/src/main.rs` (`progress_line` 505, `Checkout` 610-626, the item lock's `forget` 968), `crates/orq-adapter-agent/src/lib.rs` (`wait_forever` 315 and its callers 324, 330, 464), the three adapters' gates, `crates/orq-adapter-journal/src/lib.rs` (`end_open_attempt` 106, the run lock 670).

## Discovery card

- Problem:
  - After item 081, a cancelled run's thread parks for good at its next gate. A process that lives on (the desktop app) keeps that thread, the run lock and the slots until it exits, and cannot run the same checkout again.
- Success signal:
  - a cancelled run returns within 1 s of its last running call, with no git, gh, shipcraft or agent start and no progress line after the cancel, and its run lock is free once it has returned (criteria 1 to 16, proposed);
  - every locked case passes unchanged, among them every `orq run` interrupt case.
- Out of this item:
  - stopping a long-class call already running (item 078, open decision (e)); `orq queue`'s stop (item 081, open decision (b)); the child's descendants (item 078, L1).
- Process:
  - First step, after items 081 and 088 merge and before the pre-RED gate: the orchestrating session re-reads the parks item 081 left (its fact 2, by text), the core's reads of `ToolError` (item 078's fact 2, as items 078 and 088 left them), every loop that sleeps (choice 4), every write with no gate (choice 3), and item 080's and 081's run use case; it prototypes this item in a scratch copy with its own target folder, freezes the interface below (or amends it), makes the criteria below exact (names, files, fakes), measures the size, and amends this file. If the product lines times 1.44 exceed 1,000 or the cases exceed 24, it splits this item before the RED.
  - The pre-RED gate and the RED and GREEN steps then follow item 081's Process, with this item's names (`test: RED for item 096`), and `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings` before `shipcraft red` and before the GREEN's commit.
  - The merge waits for the PR's `windows-core` job, as item 081's does.

## Behavior (proposed)

- `orq-core`: `ToolError::Cancelled { what, detail }` (choice 2), read wherever `Failed` is read, with the same fields: at item 078's 13 exhaustive matches by an or-pattern with `Failed` (and `TimedOut`), and at its 5 wildcard sites beside `Failed`.
- The git, gh and shipcraft adapters: for an adapter given `with_cancel`, each gate and each `Ended::Cancelled` arm returns `Err(ToolError::Cancelled { what, detail: "cancelled" })` with the `what` the call's `Failed` has; an adapter given `with_stop` parks as before (choice 3).
- The agent adapter: `AgentCli::with_cancel(Cancel)` and the same on `DraftCli`; for a runner given it, `AgentRunner::run` and the draft's run return `Err(ToolError::Cancelled { what: "agent session", detail: "cancelled" })` where they park (once stopped by `stop_session` or `DraftRunner::stop`, or once the token is set), and the spawn site drops its folders and returns the same; a runner without it parks as before.
- `orq-app`'s run use case: the clock of choice 4; the progress sink of choice 3; `Checkout::run_events` returns the inner result; the interrupted outcome keeps the worker's handle (choice 5).
- `orq-cli`: `progress_line` drops the event after the cancel and returns; `wait_forever` goes.
- Docs: spec-06 point 4 (choice 7); the ADR-012 cancel amendment's Implementation line drops "item 096 makes a cancelled run return" for "a cancelled run returns (item 096)"; `docs/architecture.md`'s Rules gain nothing.

## Frozen interface (proposed; the first Process step freezes it)

```rust
// orq-core
#[non_exhaustive]
pub enum ToolError {
    Missing { program: String },
    Refused(Refusal),
    Failed { what: String, detail: String },
    TimedOut { what: String, detail: String }, // item 078
    /// Item 096: the run was cancelled before this call ran, or while it ran (short class).
    Cancelled { what: String, detail: String },
}

// orq-adapter-agent: a runner that returns `Cancelled` where it parks today
impl AgentCli { pub fn with_cancel(self, cancel: orq_platform::Cancel) -> AgentCli; }
impl DraftCli { pub fn with_cancel(self, cancel: orq_platform::Cancel) -> DraftCli; }

// orq-platform, beside item 081's `until_cancelled` (open decision (b))
pub struct Running<T> { /* private */ }
pub fn start_cancellable<T, F>(cancel: &Cancel, work: F) -> std::io::Result<Running<T>>
where
    T: Send + 'static,
    F: FnOnce() -> T + Send + 'static;
impl<T> Running<T> {
    /// `until_cancelled`'s wait: the result, or `Cancelled` within 10 ms of the cancel.
    pub fn wait(&self, cancel: &Cancel) -> Outcome<T>;
    /// After a cancel: true once the work has returned, within `bound`.
    pub fn returned_within(&self, bound: std::time::Duration) -> bool;
}
```

## Acceptance criteria (countable; proposed, made exact by the first Process step)

1. `start_cancellable_waits_like_until_cancelled`: a result, a cancel during the work, a cancel before (three parts, `crates/orq-platform/tests/running.rs`).
2. `returned_within_sees_a_work_that_returns_after_the_cancel`: a work that returns 300 ms after the cancel: false at 100 ms, true within 1 s.
3. `a_cancelled_git_call_returns_cancelled`: a cancelled token: `current_branch()` returns `Err(Cancelled { what: "git symbolic-ref", detail: "cancelled" })` within 1 s and the fake did not run (`crates/orq-adapter-git/tests/git_cancelled.rs`).
4. `a_git_call_cancelled_while_it_runs_returns_cancelled`: a short-class fake that sleeps; the token set once its pid is written: the pid is gone and the call returns `Cancelled` within 5 s.
5. `a_cancelled_gh_call_returns_cancelled` (gh, criterion 3).
6. `a_cancelled_shipcraft_call_returns_cancelled` (shipcraft, criterion 3, `status()`).
7. `a_long_class_call_finishes_and_the_next_returns_cancelled`: shipcraft `red()` with the token set while it runs finishes with its own result; the next `status()` returns `Cancelled`.
8. `a_stopped_agent_runner_returns_cancelled`: `AgentCli::new().with_cancel(..)`'s `run` after `stop_session` returns `Cancelled` within 1 s and starts no session (`crates/orq-adapter-agent/tests/agent_cancelled.rs`).
9. `a_session_stopped_while_it_runs_returns_cancelled`: a fake agent; `stop_session` while it runs: `run` returns `Cancelled` and the session's group is gone.
10. `the_core_takes_no_step_after_a_cancelled_call` (`crates/orq-core/tests/cancelled_run.rs`): with fakes whose every port call after the first `Cancelled` returns `Cancelled` and records it, a run cancelled at the RED's session, at the commit, at `shipcraft pr` and in the merge wait returns `Err`, and every port call after the first `Cancelled` is one of the recorded `Cancelled` calls (no call returns anything else).
11. `a_cancelled_read_ends_the_merge_wait_without_waiting`: the merge wait with a clock that counts sleeps: a `Cancelled` read ends the wait after at most `FAILED_READS` reads, each one `Cancelled`.
12. `a_cancelled_worktree_run_keeps_the_worktree`: `run_in_worktree_events` whose inner run returns a refusal after `Cancelled`, with git giving `Cancelled`: no worktree removal succeeds and no line follows the cancel.
13. `the_run_clock_wakes_on_the_cancel` (`orq-app`): a 30 s sleep returns within 200 ms of the cancel.
14. `the_progress_sink_drops_events_after_the_cancel_and_returns` (`orq-app` or `orq-cli`, where item 081 left the sink).
15. `a_cancelled_run_returns_and_frees_its_run_lock` (`orq-app`, fakes on a private `PATH` in a child process): a run cancelled during its RED session: the outcome is interrupted within 1 s, the run has returned within 5 s, the run lock is free, and the fakes record no call after the cancel.
16. `orq_cli_parks_no_thread` (`crates/orq-cli/tests/`, source): no file under `crates/orq-cli/src` contains `thread::park` or `wait_forever`.

The count: 16 proposed cases, under 24.

### Locked cases changed in place

None expected: item 081's cases call `until_cancelled`, which stays, and its adapter cases (its criteria 9 to 11) assert that a cancelled call starts nothing, not that it parks (item 081 wrote them so). Item 055's park cases (`git_stop.rs`, `gh_stop.rs`, `shipcraft_stop.rs`, each asserting "a stopped call returned" fails) and item 078's stop cases (its criteria 14, 16 and 18, "the thread has not returned 1 s later") assert a park; they build their adapters with `with_stop`, which keeps parking (choice 3), so they stay true; so do the agent adapter's `stop_session.rs` and `draft_runner.rs`, whose runners have no `with_cancel`. The first Process step re-reads each one; if one builds its adapter otherwise, it lists it here as a locked case changed in place, counted against the 24, before the RED.

### Locked cases the change could affect

Every `orq run` interrupt case (item 081, fact 3): `orq run`'s main returns at once on the cancel, as after item 081, and the worker's return happens after the writes or not at all before the exit, so stdout, stderr and the exit code are the same. The first Process step confirms it in the pre-RED gate.

## Limits and open points for later items (not tested here)

- L1: a long-class call already running when the cancel comes still runs to its end or its deadline (item 078, choice 7), so the run returns only then.
- L2: the child's descendants are not stopped (item 078, L1).
- L3: a core loop capped only by wall time (open decision (a)).

## Expected size

Proposed: 16 cases, no locked case changed (the park cases keep `with_stop`, Locked cases changed in place), under 24. Product lines estimated at 1ce31c3 without a prototype: the core about 150 (the variant and its arms, about as many as item 078's `TimedOut` took, 182 in item 078's gate), the four adapters about 80, `orq-platform` about 70 (`Running`), `orq-app` about 100 (the clock, the sink, the checkout, the handle), `orq-cli` about 20 removed and 10 added, docs about 5: about 415 to 450 added, about 650 at 1.44x (450 x 1.44 = 648), under 1,000. The first Process step measures it and splits if it is over.
