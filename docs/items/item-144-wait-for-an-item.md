# Item 144: Shipmaster wait returns when an item needs someone

Lane: behavior
Area: app, cli, queue, status
Branch: item/144-wait-for-an-item

This is a new command, with no line that names a release it fixes. The RED runs `shipcraft red` without `--fix`.

What changes: `shipmaster wait [<file>] <project> <id>` waits until the item needs someone, then prints two lines and ends. The exit code says why:

| Exit | Meaning |
|---|---|
| 0 | the item is done |
| 10 | its PR is ready to merge |
| 11 | it needs a person |
| 12 | it stopped: nothing will start it, or a queue runs and has not started it in 120 s |
| 20 | the time limit came first |
| 1, 2 | refused, usage, as for every command |

It reads what `shipmaster status` reads, every 5 s. It writes nothing and makes no network call.

Order and release: after items 142 and 143, which must be on main. It uses `find::queue_file` of item 142 and `QueueLockFile::probe` of item 143, and its texts name `shipmaster start`. No mechanical pre-item is needed.

Status: draft by Claude, 2026-12-16. The pre-RED gate ran on macOS, in a scratch clone of main at 400683e, which has item 141 and the docs of items 142 and 143, with the gate prototypes of items 142 and 143 on top: the 22 cases fail at RED and pass at GREEN, with the whole workspace suite (1,699 cases, none failed). The gate's first round ran on main at 2803542. A review of it then changed the texts of exit 10, of row 9 and of exit 20, the path in `<again>`, and the path that is read after the first good read; cases 1, 8, 12, 13, 16, 17, 20 and 21 hold the new texts. On that newer main, only `docs/specs/spec-04-cli.md` conflicted, in the lines that items 141, 142 and 143 edit: the RED starts from a main that has all three, and the GREEN places its edits on the text they leave. No existing test file changed. Every combination that a case names was run, and the states of the core cases were checked apart from the wait. Not run: Linux, Windows, a real sleep of the machine, the real `shipcraft merge`, and items 142 and 143 as they will be merged. The facts below were read at 31f288c, or run with a binary of 865b017, unless they say otherwise; the cases hold the ones the table needs.
- choice 1: one fixed table says when to return (Behavior). It reads the words and reasons of `status` and adds no rule about items of its own.
- choice 2: "needs a person", "stopped" and the refusal of an unknown item need the same row of the table at two reads in a row (row 9 needs 120 s of them). One odd read is normal, for example between two steps of a run (fact 8).
- choice 3: time is counted, not read from the clock. Each turn counts what the clock moved, at least 5 s and at most 60 s. So each sleep of the machine counts as at most one minute, and a night with no wake in it counts as one. A prototype that used the clock gave up after 8.6 h of sleep and 12 reads.
- choice 4: after "ready to merge" the caller merges and runs the command again with `--after-merge`. The run can take 30 s to see the merge, and until then its step still says that it waits for it (fact 6).
- choice 5: a run with no `--queue` is followed too. It records no step, so "ready to merge" cannot be seen; the time limit's line says so.
- choice 6: an item that can start, while a queue runs, gets 120 s. The queue plans every 30 s, so that is enough when nothing slows a plan. Two states look the same here. An item the queue has already started once reads `can start` and is not started again (fact 5). And a plan fetches `origin` before its first fresh start, which can take up to 5 minutes for each project, and starts nothing meanwhile (fact 17). `wait` cannot tell them apart, so the second line of row 9 covers both: the logs give a reason, or the same command is run again.
- choice 7: with a typed path the command also works inside a pipeline session, as `status` and `watch` do, since it only reads. With no path a session gets the usage line (item 142).
- choice 8: the PR's number comes from the item's log (`<file>.orq/logs/<project>-<id>.log`), through the core's `pending_view`, and only at the end with exit 10. `read::pending` is not used, since it starts `shipcraft report`.

Open decisions for Victor (the recommended answer is what this file does):
- (a) choice 5: follow a run with no `--queue`, against refusing it at once. The refusal tells the caller sooner, but loses done, needs a person and stopped. Recording the step of every run would close the gap, in an item of its own.
- (b) choice 4: the flag `--after-merge`, against asking GitHub, which breaks the rule of no network.
- (c) the default time limit: 60 minutes counted, so a forgotten wait ends, against no limit. The limit is looked at between two reads, so it does not end a read that never returns (L13). A caller whose tool allows 5 minutes passes `--timeout=4`.
- (d) no `--json`, against a document of its own. The exit code and two lines are enough for an agent, and another entry point can call the use case.
- (e) choice 7: allow a typed path inside a pipeline session, against refusing it because a session that waits for its own item wastes its time.
- (f) an item a person set aside with `hold` still ends the wait with exit 11, against waiting on. Nothing starts a held item, so waiting on would only reach the time limit.

Sources: items 028, 030, 053, 064, 065, 066, 069, 072, 098, 117, 133, 135, 138, 142 and 143; ADR-009 and ADR-012; `docs/specs/spec-04-cli.md`.

## Discovery card

- Problem:
  - An agent session that looks after an item is not told when the item waits for the merge: neither the run nor the queue ends then. It must poll `status --json` and know its words, or the item stays open after its PR is ready.
- Success signal:
  - A session that starts an item and runs `shipmaster wait` gets its control back within about 10 s of the moment the item is ready to merge, needs a person or is done. An item that will not start ends the wait too, within about two minutes.
  - The two lines and the exit code are enough to choose the next step.
- Out of this item:
  - `--json`; waiting for any item of the file; the step of a run with no `--queue`;
  - asking GitHub; merging; starting anything;
  - the text of AGENTS.md that teaches the command: a docs PR after this item.
- Process:
  - Pre-RED gate, done: see Status. By hand, with fake tools: one item from `start` to done with `--after-merge`; `--timeout=1`, exit 20 after 61 s; the same with a run that cannot write its step, which gives the clause about the step; a queue whose fetch takes 170 s (fact 17); and a `wait` stopped for 130 s with `kill -STOP`, in place of a real sleep, whose end carries the sleep clause.
  - RED stubs: the types and functions of Frozen interface. `wait_loop` reads nothing and gives `StillGoing` with an empty text; the app's `wait` gives the same; `exit_code` gives 1. The entry point does not know `wait` yet, so each call prints today's general usage line, exit 2.
  - The GREEN makes one commit and stops above 694 added product lines. The gate's prototype has 611, so there is little room (Expected size).

## Measured for this item

1. `status` gives an entry to each item the queue file names, and to each item the journal has a row of. A held lock alone gives none: an unlisted item whose run holds the item lock, or the run lock, with no row yet, is among the project's items, with its lock and step, but not among the entries (run). So the table looks at both locks before it says that nothing is known.
2. When the held item locks cannot be listed, for example because the lock file of another item is a folder, an unlisted item with no row is in no list at all, unless it is asked for by id (run). So `wait` always adds its own project and id to what it gathers.
3. `decide` (`crates/shipmaster-core/src/queue.rs`) looks at a held lock first, then at done, then at the reasons that need a person, and only then at the list. So an item in `next`, or not in the file, that ended refused reads `waits_for_person`, not `not_in_now` (run).
4. `shipmaster answer … retry` lets an item pass the reasons `refused`, `failed`, `two_interrupts`, `no_rows` and `ok_end`, and no other. Run, for `refused`: in `now` with its worktree it reads `can_start` (resume), in `next` `not_in_now`, out of the file `not_listed`. With the worktree gone and the branch kept it reads `branch_exists`.
5. `status_view` passes no "started here", so the reason `started_already` never appears. A child refused before its first row leaves `can start (fresh)`, and its reason only in its log (run with a real queue).
6. A real queue with fake tools: the step `merge_wait` was there at the second read. After the merge it stayed for about 30 s, then the item read `done` (run).
7. The PR number, for an item whose run holds its lock in the merge wait (run):

   | Item and its log | `pending_view` |
   |---|---|
   | listed, log not older than the last row | the number |
   | listed, no log, or a log older than the last row | no entry |
   | listed, the log's last run has ended | no entry |
   | not listed, any log | no entry |
8. At the end of a run with no `--queue`, between the `merged` row and the removal of the worktree, one read showed `waits for a person: green ended ok`; the next one showed `done` (run). The run lock is let go and taken again there. A `--queue` run holds its item lock to its end.
9. A run killed with -9 (run): in its GREEN it leaves `can start (resume)` when `now` names the item, and `waits: not in the queue file` when the file does not. In its merge wait it leaves `waits for a person: green ended ok`, named or not.
10. `GatheredFacts` in `crates/shipmaster-app/src/queue.rs` removes the events folder of each done item (run: gone after `queue`, kept after `status`). So `wait` must not gather through it.
11. `gather_projects` gives a project that the file does not name, but whose item lock is held, as one that cannot be read. So the check that the file names the project comes before the gathering, at each read.
12. `QueueFile` refuses a file whose entry names a project it does not list (run). So `unknown_project` and `no_facts` cannot come from a real file, only from a hand-built view.
13. One `status` of a project with one item took 81 ms, the start of the program included.
14. `shipmaster wait` today prints the general usage line, exit 2 (run).
15. Two states where a queue starts nothing, ends at once with exit 0 and leaves no log of the item (run):
   - `origin` is set but was never fetched, and the fetch fails. `status` says `can start (fresh)` before and after; only the queue's own output says why. The queue counts this as a stale base, `status` does not.
   - A fresh item in `now` shares an area with an item that has a worktree and no run. It reads `area_held` before and after.
16. A run never goes from its merge wait back to a fix round. `Wait::wait` (`crates/shipmaster-core/src/pr.rs`) returns on the merge, or with a refusal, for example for a new head or a closed PR; the run then ends (read).
17. `base_gate` (`crates/shipmaster-core/src/queue_loop.rs`) fetches `origin` for each project with a fresh start, one after the other, before the plan starts any item. A git command has a limit of 5 minutes (`SHORT_DEADLINE`; read). Run with a fake `git` whose `fetch` takes 170 s: the first `wait` ended after 123 s with exit 12 of row 9, `queue.log` held only the line of `shipmaster start`, and there was no item log. The same `wait`, run again at once, gave exit 10 after 54 s.
18. A run drops the error when it cannot write its step (`crates/shipmaster-app/src/run.rs`; read). With the steps folder made unwritable, the item's log ended with the wait for the merge, and `wait --timeout=1` gave exit 20 with no step (run).

## Behavior

### The command

`shipmaster wait [<file>] <project> <id> [--after-merge] [--timeout=<minutes>]`

- Three words are the file, the project and the id. Two are the project and the id, and the file is the one `find::queue_file("wait", …)` finds; when that gives `None`, the answer is this command's usage line, and its refusals are printed as they are.
- `<project>` is the queue file's name of the project. `<id>` has the form of an item id.
- `--timeout` takes digits only, 1 to 1440. The default is 60. Leading zeros are accepted, and `<n>` in the texts is the number, not the text typed: `007` gives `--timeout=7`, and `0060` is the default. Each flag stands at most once. Anything else is the usage line, exit 2.
- An argument that is not UTF-8 is handled as for `queue`: the usage line for a flag, else the refusal.
- It prints only at its end. It installs no signal handler, and killing it loses nothing.

### One read

1. Read the queue file, with all its checks: the first time by the path given, and after the first good read by the canonical path that read gave. So the folder a relative path was typed in can go away, as an item's worktree does after the merge.
2. Refuse when it does not name the project.
3. Gather as `status` does, with the held item locks plus this project and id, and with no slot probe: `gather_projects`, then `status_view(…, &[], &[])`, or `status_view_locks_unlisted` when the held locks cannot be listed.
4. Ask `QueueLockFile::probe` whether a queue runs.

A refusal in 1 or 2, or an error in 4, is a failed read. Nothing else is: a project or a lock that cannot be read is part of the view. A failed first read ends the command at once with its refusal, exit 1. Later, the 12th failed read in a row does. A good read sets that count back to 0.

### The table

The first row that matches wins. "The item" is the project's item with this id in the view, and "the entry" its entry. "Twice" means that the same row matched at the good read just before, with no failed read between; the text is that of the later read.

| # | What the read shows | End | Exit |
|---|---|---|---|
| 1 | item lock held, step `merge_wait`, no `--after-merge` | ready to merge | 10 |
| 2 | item lock held, anything else, with an entry or with none | goes on | |
| 3 | entry `running`; or no entry, and the item's run lock is held, or one of its two locks cannot be read | goes on | |
| 4 | entry `done` | done | 0 |
| 5 | entry `waits_for_person`, twice | needs a person | 11 |
| 6 | entry waits for `stale_base` or `project_unread`, twice | needs a person | 11 |
| 7 | no queue runs; entry `can_start`, or waits for `area_held`, `project_limit` or `overall_limit`, twice | stopped | 12 |
| 8 | a queue runs; entry waits for `area_held`, `project_limit` or `overall_limit` | goes on | |
| 9 | a queue runs; entry `can_start` | goes on; stopped once 120 s are counted since the first of an unbroken line of such reads | 12 |
| 10 | entry waits for any other reason, twice | stopped | 12 |
| 11 | no entry, and the project cannot be read, twice | needs a person | 11 |
| 12 | no entry otherwise, twice | refused: nothing is known | 1 |
| 13 | no row above ended it, and the counted time has reached the limit | still going | 20 |

Row 13 is looked at after a good read only. A failed read breaks the line of row 9. A `hold` answer changes nothing in row 5.

### Time

The wall clock is read before each read. Between two reads the command sleeps 5 s. Each turn, a read and its sleep, counts what the clock moved since the turn before: at least 5 s, at most 60 s. The limit and the 120 s use this count. What a turn moved beyond 60 s is added up apart, for the sleep clause.

### Docs (the GREEN's edits)

- `docs/specs/spec-04-cli.md`: the command in the list, a section with the exit codes and the texts, the codes 10, 11, 12 and 20 in the "Exit codes" bullet, for this command only, and `shipmaster wait` in item 142's bullet on the form with no `<file>`.
- `docs/specs/spec-05-queue-and-limits.md`: item 142's sentence on who reads the list of queue files names `shipmaster wait` too.
- `README.md`: one line in the list of commands.

## Frozen interface

```rust
// shipmaster_core (new module `wait`, its names re-exported as the others are)
pub const WAIT_POLL: Duration;                    // 5 s
pub struct WaitRequest<'a> {
    pub project: &'a str, pub item: &'a str,
    pub typed_file: bool, pub after_merge: bool, pub minutes: u32,
}
pub struct WaitRead { pub view: StatusView, pub queue_runs: bool }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WaitEnd { Done, ReadyToMerge, NeedsPerson, Stopped, StillGoing }
impl WaitEnd { pub fn exit_code(self) -> u8; }    // 0, 10, 11, 12, 20
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waited { pub end: WaitEnd, pub text: String }   // two lines, no final newline
pub fn wait_loop(request: &WaitRequest<'_>,
    read: &mut dyn FnMut() -> Result<WaitRead, Refusal>,   // Err: a failed read
    pr: &dyn Fn(&StatusView) -> Option<u64>,               // called once, for exit 10 only
    clock: &dyn Clock, wall: &dyn WallClock) -> Result<Waited, Refusal>;

// shipmaster_app::wait (new module)
pub fn wait(file: &Path, typed_file: bool, project: &str, item: &str,
    after_merge: bool, minutes: u32) -> Result<Waited, Refusal>;
```

The entry point uses `waited.end.exit_code()` and `waited.text` and names no core type, so the app re-exports nothing new. `wait_loop` makes the refusal of row 12; the app's `read` makes the one for the project. `pr` gets a view only, so the app keeps the spec of the last good read for `pending_view`.

Usage line: `shipmaster: usage: shipmaster wait [<file>] <project> <id> [--after-merge] [--timeout=<minutes>]`

### The texts

On stdout, two lines. In them:
- `<file>` is the view's path, the canonical one, also when a relative path was typed.
- `<status>` is the entry's text, as `status` prints it after the id, without areas or an answer.
- `<log>` is `<file>.orq/logs/<project>-<id>.log`, and `<queue log>` is `<file>.orq/queue.log`, which `shipmaster start` writes (item 143). A queue typed by hand prints to its own terminal instead.
- `<folder>` is the project's path in the view (`ProjectView::path()`), quoted for a shell by `pending_shell_quote`. `shipcraft merge` and `gh pr view` act on the repository of the folder they run in, and `wait` can be typed anywhere.
- `<again>` is `shipmaster wait`, the view's path when a file was typed (with none typed it is left out), the project, the id, `--after-merge`, and `--timeout=<n>` when it is not 60. It works in `<folder>`, also when a relative path was typed or the folder it was typed in is gone. Only exit 10 gives it, so it always has `--after-merge`.
- Each command (`<again>`, `shipmaster pending …`, `shipmaster start …`, `shipmaster status …`, `gh pr view …`) is quoted by `PendingCommand::text`. Control characters but a tab are dropped from each line.

| Exit | First line | Second line |
|---|---|---|
| 0 | `<project> <id>: <status>` | `Next: nothing; this item is finished` |
| 10, number known | `<project> <id>: ready to merge: PR #<n>` | `Next: check it and merge it (in <folder>: shipcraft merge <n>), then run <again>` |
| 10, no number, the item has exactly one branch | `<project> <id>: ready to merge: the PR of branch <branch>` | `Next: check it and merge it (in <folder>: gh pr view <branch> gives its number), then run <again>` |
| 10, neither | `<project> <id>: ready to merge: its PR` | `Next: check it and merge it (in <folder>: shipcraft merge with its number), then run <again>` |
| 11, the file names the item | `<project> <id>: needs a person: <status>` | `Next: shipmaster pending <file> shows the evidence and what to do` |
| 11, row 11 | `<project> <id>: needs a person: project <project> cannot be read: <problem>` | the same |
| 11, the file does not name the item | `<project> <id>: needs a person: <status>` | `Next: read the output of its shipmaster run, or add "<project> <id>" to now in <file> and run shipmaster pending <file>` |
| 12 | `<project> <id>: stopped: <status>; <cause>` | see below |
| 20 | `<project> <id>: still <status>, step <step>, after <n> min` | `Next: run the same command again` |

`<cause>` is `no queue runs on <file>` when none runs. With a queue it is `the queue has not started it in 120 s` (row 9) or `the queue does not start it while this holds` (row 10).

The second line of exit 12:
- `not_in_now` and `not_listed`: `Next: put "<project> <id>" in now in <file>, then run shipmaster start <file>`
- Row 7, `can_start`: `Next: read <queue log> and <log>, if they exist, for why it did not start, and fix that; then run shipmaster start <file>`
- Row 7, `area_held`, `project_limit` and `overall_limit`: `Next: shipmaster status <file> shows what is in progress; if that can start, run shipmaster start <file> (<queue log> says why when it does not); if not, finish or clear it first`
- Row 9: `Next: read <queue log> and <log>, if they exist, for why it did not start; if they give no reason, the queue may still be fetching, so run the same command again; if they do, fix that and run shipmaster start <file> when this queue has ended, since a queue starts an item only once`
- The rest of row 10: `Next: fix what the line above says, then run shipmaster start <file>, which says so when a queue already runs`

Exit 20: `<n>` is the limit given. `, step <step>` stands only when the view has a step. With no entry, `<status>` is `running` when row 2 or 3 matched, and `without an entry in shipmaster status` when row 11 or 12 matched, but not twice. When the item lock is not held and the run lock is, the first line ends with `; its run has no --queue, so shipmaster cannot see when it waits for your merge`. When the item lock is held and the view has no step, it ends with `; its run has recorded no step, and without one shipmaster cannot see when it waits for your merge: read <log>, or its own output when no queue started it`. A run records its first step once its worktree is ready, before it waits for a session slot.

The sleep clause: when more than 60 s were added up apart, the first line of every end gains, last, `; the clock moved <k> min more, so this machine probably slept`, with `<k>` in whole minutes, rounded down.

Examples:

```
p1 901: ready to merge: PR #13
Next: check it and merge it (in /w/p1: shipcraft merge 13), then run shipmaster wait /q/queue.toml p1 901 --after-merge --timeout=4
```
```
p1 901: stopped: can start (resume); no queue runs on /q/queue.toml
Next: read /q/queue.toml.orq/queue.log and /q/queue.toml.orq/logs/p1-901.log, if they exist, for why it did not start, and fix that; then run shipmaster start /q/queue.toml
```

The refusals, exit 1, on stderr, with the code `refused`. The queue file's own refusals stay as they are, with their codes.

```
shipmaster refused: project <project> is not in queue file <file>
Why: shipmaster wait follows an item of a project the queue file names, and it names <names>
Next: name one of its projects, or add <project> to the queue file
```
```
shipmaster refused: nothing is known of item <id> of project <project>
Why: <file> does not name it, the project's journal has no row of it, and no run holds its lock
Next: check the id, or put "<project> <id>" in now in <file> and run shipmaster start <file>
```
```
shipmaster refused: the queue lock of <file> cannot be read
Why: <detail of the tool error>
Next: fix what the Why line says (shipmaster keeps its queue lock in <file>.orq), then run shipmaster wait again
```

`<names>` are joined by `, `, sorted by name: that is the order in which the reader gives the projects, whatever the file's order.

Unchanged: every other command, text, document and exit code; `status_view`, `pending_view`, `decide`; the list of refusal codes.

## Acceptance criteria (countable)

In `crates/shipmaster-core/tests/wait_loop.rs` (new). The views come from `gather_project` and `status_view` through fakes, as in `status_unlisted.rs`, never from a hand-made entry. `read` gives a list of reads; the fake `sleep` moves the fake wall clock, and a read can move it too. Each case checks the end, its exit code, both lines and the number of reads. All fail at RED: the stub gives an empty text.

1. `a_merge_wait_ends_at_the_first_read`: item lock held with the step `merge_wait`: an item in `now`, in `later`, one with a row that the file does not name, one with no entry, and one of a project that cannot be read. `pr` gives a number, then `None` with one branch, with two and with none. `<again>` with a typed file, with none, with a path that needs quotes, and with a limit other than 60. `<folder>` with a space in it. `pr` is called once, and never in any other case.
2. `a_run_that_goes_on_is_followed`: each of these holds for three reads, then the item reads done. Item lock held with each other step and with none, with an entry and with none; `merge_wait` with `--after-merge`; the run lock held, with an entry and with none; a run lock and an item lock that cannot be read, with an entry and with none.
3. `a_done_item_ends_at_once`: by a merge, by a `closed` row (`done, closed by …`), and by an `ok` GREEN whose branch is kept with no worktree; in the file and not in it.
4. `each_reason_that_needs_a_person_ends_at_the_second_read`: the table below, once named by the file and once not, with the two second lines. A `hold` answer on the first six changes nothing.

   | Reason | Rows | Checkout |
   |---|---|---|
   | `refused`, `failed`, `wrong_test` | the last one ended so | worktree |
   | `ok_end` | GREEN ended `ok` | worktree |
   | `two_interrupts` | two GREENs ended `interrupted` | worktree |
   | `no_rows` | none; for an unlisted item a `closed` row alone, since with no row at all it has no entry | worktree |
   | `branch_exists` | a RED start | branch, no worktree |
   | `old_layout` | a RED start | the project checkout is on the item's branch |
5. `a_stale_base_or_an_unread_project_needs_a_person`: `stale_base` (a fresh item in `now`, main behind) and `project_unread`, each with a queue and with none.
6. `with_no_queue_an_item_that_could_start_is_stopped`: no queue runs, and the item is in `now`: `can_start` fresh, fresh with a base that was never fetched, resume (a worktree with a RED start), and after a `retry` of a `refused` end with its worktree; `area_held`, `project_limit` and `overall_limit` on a fresh item, each made once by an earlier entry of `now` that can start, and once by an unlisted item with a worktree and no run. For `project_limit` that holder's item lock is free and still names another area, and its RED start is not older than that text; else it holds the whole project and gives `area_held` (`held_areas` in `status.rs`). For `overall_limit` it is in another project. Each has its own second line of row 7.
7. `with_a_queue_a_full_queue_is_waited_for`: the same three waits with a queue: no end until the limit, then exit 20. When the queue ends meanwhile, exit 12 at the second read without it.
8. `a_queue_gets_120_seconds_to_start_an_item`: `can_start` with a queue: no end at 115 s, exit 12 at 120 s. One read of another row (`area_held`), and one failed read, start the 120 s again. The second line is the one for both states of choice 6.
9. `any_other_wait_is_stopped`: each with a queue and with none, with its cause and its second line: `card` (a gated project), `not_in_now` (in `next` and in `later`, and after a `retry`), `not_listed` (a RED start and a worktree, and after a `retry`), `overall_unknown` (another project cannot be read; the locks cannot be listed), and, from a view gathered with no project, `no_facts`.
10. `an_item_with_no_entry`: the project cannot be read: exit 11 at the second read. It can: the refusal, at the second read, for an unknown id and for an unlisted item with a worktree and no row.
11. `one_odd_read_ends_nothing`: between reads of a running item, one read of each of the rows 5, 6, 7, 10, 11 and 12; two reads in a row of two different rows, 5 then 7; and two reads of row 5 with a failed read between them.
12. `the_limit_ends_with_exit_20`: after 1 minute, 13 reads: with a step, with none (the clause about the step, with an entry and with no entry), with a step while the project checkout's run lock is held too (no clause: a `--queue` run with no `--worktree`), for a run lock with the clause about `--queue`, with an entry and with none. The limit of 1 minute is reached on a failed read: the next good read ends it. The read that reaches the limit is the first of row 11, and the first of row 12: exit 20, and the line does not say `running`.
13. `a_night_asleep_counts_one_minute`: with a limit of 2 minutes the clock moves 9 h in one turn. The command goes on, and its end carries the clause with 539 minutes. A turn of 60 s more than the most that counts adds no clause; 61 s more does. The clause stands on an end with exit 10 too.
14. `a_slow_read_counts_and_a_clock_set_back_does_not_stop_time`: reads of 20 s count 25 s a turn; a clock set back by an hour counts 5 s.
15. `failed_reads`: a failed first read gives its refusal after one read. Later, 11 failed reads and a good one go on, and 11 more after it too; 12 in a row give the last one's refusal.

In `crates/shipmaster-cli/tests/wait.rs` (new, Unix only), with real locks, journals and git, and fake `gh`, `shipcraft` and agents. All fail at RED: the program prints today's general usage line.

16. `a_queue_child_is_followed_to_done`: `shipmaster start` on a file with one mechanical item in `now`. `wait`, with a relative path, ends with exit 10 and the number the fake `gh` gives. The test then turns the fake's PR to merged, and the command the second line prints, run in the project's folder as it is printed, with the program's path, ends with exit 0.
17. `a_run_typed_by_hand_with_a_queue_is_seen`: `shipmaster run … --worktree --queue=<file>`, of an item the file does not name: exit 10 with its branch. The same for an item in `later` whose log names another PR and is older than the item's last row: the test sets the log's time back by a minute, since the two are compared in whole seconds. And a held lock with the step `merge_wait` of an item with no row, while the held locks cannot be listed (fact 2): exit 10.
18. `a_plain_run_is_followed_to_its_end`: `shipmaster run … --worktree` with no `--queue`. `wait` starts once the run has its first row, and is still running while the run waits for the merge. After the merge it ends with exit 0.
19. `a_killed_run_ends_the_wait`: a `--queue` run killed with -9, and no queue. Killed in its GREEN: exit 12, with `can start (resume)` when `now` names the item and `waits: not in the queue file` when the file does not. Killed in its merge wait: exit 11, with `waits for a person: green ended ok`, for both. The test stops the agent session the kill leaves behind.
20. `it_writes_nothing_and_calls_no_one`: a file with a done item that has an events folder, an item that ended `refused`, and one whose held lock has the step `merge_wait`. `wait` on each gives 0, 11 and 10. No file of the project, its git folder or the queue's folder changes, and the events folder is still there. With a relative path the second line still holds the canonical one. `--timeout=007` gives `--timeout=7` in `<again>`, and `--timeout=0060` gives no flag. Last, after those checks: a `wait` with a relative path follows the held lock at the step `green`, the folder it runs in is removed after its first read, and the step becomes `merge_wait`: exit 10, and `<again>` has the canonical path. A recording `git` sees no `fetch`, and no `gh`, `shipcraft` or agent runs.
21. `the_file_is_found_from_the_project`: after `shipmaster queue --once` recorded the file, `wait <project> <id>` from the project gives the same end as with the path, and its `<again>` holds no file. With each session marker set it is this command's usage line and shows no path, while the typed path works.
22. `usage_and_refusals`: the usage line, exit 2, for: no word, one word, four words, `--timeout=` with nothing, `0`, `1441`, `+5` and `4m`, each flag twice, an unknown flag, `--json`, a bad id, and a flag that is not UTF-8. A project that is not UTF-8 gets `queue`'s refusal. Exit 1 for a project the file does not name (its three projects in the file's order p1, p2, p0 are shown sorted; also while a lock of that name is held), a missing file, and a `queue.lock` that is a folder.

No case is a control. The existing suites of `status`, `pending` and `queue` hold what must not change.

Time, measured: the core file takes under 0.1 s and the CLI file about 40 s, its cases side by side. Cases 16 and 18 each wait for the run's own 30 s look at the PR.

No CLI case reaches exit 20, since the shortest limit is a minute; case 12 covers it, and the gate ran it by hand. `started_already` and `unknown_project` have no case: `status_view` cannot give the first, and the reader refuses a file that would give the second (facts 5 and 12). Both fall in row 10.

| Boundary | Cases |
|---|---|
| Ready to merge, with and without `--after-merge` | 1, 2, 16, 17 |
| Named by the file, or not; an entry, or none | 1, 2, 3, 4, 10, 17, 19 |
| A queue, none, one that ends | 5, 6, 7, 8, 9 |
| `--queue` run, plain run, killed run | 2, 12, 17, 18, 19 |
| `hold` and `retry` | 4, 6, 9 |
| One read against two; failed reads | 8, 11, 15 |
| The limit, sleep, a slow read, a clock set back | 12, 13, 14 |
| Typed path, found path, session | 20, 21, 22 |

### Locked cases the change could affect

None changes: the gate ran them all. The closest:
- `crates/shipmaster-arch/tests/entry_layer.rs` and `app_surface.rs`: the app re-exports no new name, and the entry point names no core type.
- `os_specific.rs`: no `cfg` outside `shipmaster-platform`.
- `exits.rs`: the entry point returns its code.
- `argv_utf8.rs` of `shipmaster-cli`: `wait` joins the commands `argv.rs` knows; the others keep their answers.

On Windows the core cases run. The command refuses there, as every command that reads a queue file does.

## Limits and open points for later items (not tested here)

- L1: `done` is what `status` calls done. That includes an item whose GREEN ended `ok` and whose worktree a person removed, with the branch kept, merged or not.
- L2: a run typed by hand must be under way before `wait` starts. A `--queue` run holds its item lock almost at once. A plain run takes its run lock only after `shipcraft status`; until then the item reads as if no run were there, and two such reads, 5 s apart, end the wait: exit 11 for a listed item whose new worktree has no row yet (`no_rows`), 12 for a listed item with no worktree, 1 when nothing is known.
- L3: `--after-merge` is the caller's word that the PR is merged. When the PR stays open and unchanged, only the time limit ends the wait. Its line then still says `step merge_wait`: run the command without the flag to be told again. When the PR gets a new head or is closed, the run ends (fact 16) and the wait gives exit 11. If someone has started the item again before the second read, the wait follows the new run, and with the flag it does not stop at its merge wait.
- L4: `area_held` and the two limits are waited for as long as a queue runs, also when the item that holds them waits for a person or will not be started again. The line at the time limit names the holder or the count.
- L5: a listed item run by hand after a queue and its run both died in the merge wait, with no new journal row, shows the number in the old log, which then has no end line and still counts as fresh.
- L6: `shipmaster pending` folds a held entry to one line, so the Next of exit 11 leads there to less; `shipmaster pending <file> --json` has the rest.
- L7: after a kill -9 the agent session can live on for a while. `wait` does not look for it; the next run does what it does today.
- L8: each sleep of the machine counts as at most a minute, so a night with many short wakes can use up the limit. The clause stands only when more than a minute was left out in all, so many short sleeps can give none. A read that itself takes more than 60 s counts as 60 s. When the rest passes a minute, the clause blames sleep for it.
- L9: when no queue file can be chosen, the Next of item 142's refusals says `shipmaster wait <file>`, without the project and the id.
- L10: it follows one item. For two, run two.
- L11: when `shipmaster queue` cannot add the file to the list, its line still says that "status and pending need its path" (item 142, whose cases hold that text). `wait` needs it too.
- L12: each call counts from zero, so with `--timeout=1` row 9's 120 s are never reached. Use 3 minutes or more.
- L13: a read that never returns is not ended by `--timeout`. A FIFO in place of the project's journal holds `wait`, and `shipmaster status` too, for good (run): the journal reader opens the file without a check. An item of its own: that reader refuses a file that is not a regular one and opens it without waiting, as the lock readers do.
- L14: when a run recorded a step and cannot write a later one, the old step stays, so exit 20 names it with no clause. Only a run with no step at all gets the clause (fact 18).
- L15: a queue typed by hand writes no `queue.log`, and an older one can be there from an earlier `shipmaster start`. The reason for row 9 is then in that queue's terminal.
- L16: `shipmaster pending` gives `shipcraft merge <n>` with no folder. Its text stays as it is here.

## Expected size

22 new cases, none a control and none changed in place. The cap is 24.

Product lines of the gate's prototype, formatted and clean under clippy, on top of items 142 and 143 with `git diff --no-renames --numstat`, without tests and docs, the RED's stubs included: 611 added and 7 removed (core 420 and 0, app 116 and 3, CLI 75 and 4). The limit is 694 added. At 1.44x, 611 is about 880, so a GREEN that grows as much as that passes the limit and stops. In the core, the texts take 151 lines, and the table, the time and the loop the rest. A split before the RED is possible but poor: the texts are half of what the command is for.

Docs: 19 added and 3 removed. Tests: 1,928 lines in two new files.
