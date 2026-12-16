# Item 143: Shipmaster start runs the queue in the background

Lane: behavior
Area: agent, app, cli, journal, queue
Branch: item/143-start-the-queue

This is a new behavior, with no line that names a release it fixes. The RED runs `shipcraft red` without `--fix`.

What changes:
- `shipmaster start <file>` starts today's `shipmaster queue <file>` in the background and returns once that queue holds its lock, in about 0.1 s. When a queue already runs on the file, it says so, with exit 0 too.
- The queue lock tells a queue from a reader. Until now nothing in shipmaster read that lock; `start` and item 144 do, for a moment, with a shared lock. Without this change such a reader can make `shipmaster queue` refuse and name a queue that ended long ago (fact 6).

What does not change: the lines, exit codes and refusal texts of `shipmaster queue`. Only when a reader alone holds the lock, it tries again instead of refusing at once. One queue per queue file, the limits, and what a run does stay too. There is no new daemon, pid file, variable or JSON document.

Order and release: after item 142. Case 18 needs it, and both change `queue` in `main.rs` and the command list of spec-04. Item 144 needs this item's `probe`. No mechanical pre-item is needed.

Status: draft by Claude, 2026-12-16. The pre-RED gate ran on macOS, in a scratch clone on item 142's own gate prototype: the 19 cases were written from this file, 18 failed at RED and the control passed, and all 19 passed at GREEN. The whole workspace suite passed (1,637 cases, none failed). No existing test file changed. Not run: Linux, and case 18 on the item 142 that will be merged.
- choice 1: `queue.lock` stays the only proof that a queue lives. `start` writes no state of its own. So it also sees a queue that a person typed, and a queue that dies leaves nothing to clean.
- choice 2: the queue gets a process group of its own, through the function the queue's children already use. It needs no shell, `nohup` or new platform code (facts 2 and 3).
- choice 3: `start` waits for the lock before it says "started". A queue that cannot start is then a refusal at once, and not a surprise later.
- choice 4: a queue that ended with exit 0 did start: it ends with 0 only after it held its lock (fact 5). So a queue with nothing to do gives the same text as any other, and its log says the rest.
- choice 5: the path is always typed, as for `shipmaster queue`. The list of item 142 serves only commands that read, so it can never lead to a flag or a `--notify` program.
- choice 6: agent sessions of the pipeline are refused before the file is read.
- choice 7: `queue`'s own checks run first, also when a queue already runs. A broken file is then said at once.

Open decisions for Victor (the recommended answer is what this file does):
- (a) what the "already runs" text promises. A live queue may leave an item at `can start` for as long as it lives, in three cases: it already started that item once, and the run ended before it left anything behind; it was typed with `--once`; or it could not start or watch a child, and waits for its other children to end. The lock shows none of them (fact 8). Recommended: the text says only that a queue runs, and its Next line says what to do when an item is not started: read the logs, fix the cause, and run `start` again once that queue has ended. The other way is that the queue writes in its lock whether it still starts items, which changes the text of the lock.
- (b) two `start` at the same moment, when the queue has nothing to do: one can be refused, since the other's queue has already ended when it looks (fact 7). Recommended: keep it: nothing was left to start, and running `start` again is right. The other way is that `start` tries once more by itself.
- (c) a queue that does not take its lock in 15 s. Recommended: leave it running, and name its pid and log. The other way is to stop it, at the risk of stopping a queue that has just started an item.
- (d) after a reboot or a logout. Recommended: nothing restarts by itself; `start` is run again. A system service would be an item of its own.
- (e) the queue ends by itself when nothing is left to do, as today, and `start` is run again for the next item. Recommended: keep it. The other way is a queue that stays alive, which is a service.
- (f) no `--json`. Recommended: leave it out: the exit code and two lines are enough for an agent. The other way is a `shipmaster-start` document now.

Sources: items 027, 030, 032, 035, 068, 073, 125 and 142; ADR-009, ADR-011 and ADR-012; `docs/specs/spec-04-cli.md`; `docs/specs/spec-05-queue-and-limits.md`.

## Discovery card

- Problem:
  - `shipmaster queue` stays in the foreground for hours. An agent session that manages items must hold a process of its own for it, and the queue ends with the terminal it was typed in.
- Success signal:
  - `shipmaster start <file>` returns while the queue runs on, and closing the terminal does not end that queue.
  - A second `start`, or a `start` beside a queue typed by hand, never gives a second queue, and says which one runs.
  - When the queue cannot start, the command exits with 1 and names the cause or the log that has it.
- Out of this item:
  - finding the file from the project (choice 5), and `--json`;
  - `--once` with `start`;
  - a command that stops the queue (`kill -INT <pid>` does it, as today);
  - a restart after a reboot;
  - waiting for an item (item 144).
- Process:
  - The pre-RED gate ran (Status). The terminal close of fact 3 was measured on macOS only; the queue stays in the terminal's session, so Linux is worth one try by hand.
  - The RED starts once item 142 is on `main`: without it case 18 cannot pass.
  - RED stubs: the types and functions of Frozen interface. `probe` gives `Ok(false)`, `holder` gives `None`, `start` gives a refusal with the text `not implemented`, and `started_text` an empty string. The CLI does not know `start` yet, so it prints the program's own usage line with exit 2. `take` is as today. `spawn_queue`, `SessionCommand::Start` and `start_session_refusal` need no stub: no test calls them.
  - The GREEN makes one commit and stops above 694 added product lines.

## Measured for this item

"Read" is in the code at 31f288c. "Run" used a prototype, or the program built from main where it says main. The gate ran facts 2 to 4 and 6 to 11 again with its own prototype, but for the last part of fact 8 (a queue that could not start or watch a child). All runs were on macOS, with fake tools.

1. Read: a child of the queue gets its own process group, stdin null, and a private log opened for append that may not be a link (`crates/shipmaster-adapter-agent/src/children.rs`). `spawn_queue` shares that body.
2. Run: SIGHUP, SIGINT and SIGTERM to the process group that ran `start` do not reach the queue.
3. Run: `start` typed in an interactive shell on a terminal, which was then closed: the queue went on, with nothing to run and also with a run alive, which went on too. `shipmaster queue` typed in the same way ended.
4. Run: `start` took 0.06 s with an empty `now` (15 runs of a debug build), and 0.33 s the first time that program ran. With a queue already running it took 0.01 s or less.
5. Read: the queue ends with exit 0 only from its loop, after it took the lock; a signal gives 128 + n, and a refusal 1 (`crates/shipmaster-core/src/queue_loop.rs`).
6. Run, on main: with the text of a queue that ended and only a reader (a shared lock) on `queue.lock`, `shipmaster queue` is refused at once as `another shipmaster queue runs on <file> (pid <old pid>, since <old time>)`. With the change, it tries for 1 s and starts when the reader leaves. When the reader stays, it is refused with today's other text, which names no pid.
7. Run: two `start` at once. With a queue that lives on, 130 times of 130, 60 of them over the text of a dead queue: one says started, one says already runs, both exit 0 and both name the same pid. In the review of this item, two starts gave the same in 2,500 rounds of 2,500; with 8 to 10 starts at once, 3 rounds of 700, and later 6 of 200, had an answer that was text 2 with no pid, since the new queue had the lock and had not written its text yet (L12). With nothing to do, one says started, and the other says one of three things, by the moment it looks: that a queue already runs, the refusal `ended with exit 1` (its log says that another queue runs), or started, with a second pid, one queue after the other. Of 40 times each, the first prototype gave 0, 33 and 7, and the gate 30, 9 and 1.
8. Run: a queue starts an item only once (a `retry` answer allows one more start, item 069). With an item lock of another item held, the project of the item in `now` had no `.shipcraft.toml`: its run ended with exit 1 and left nothing. Over 2 minutes later the same queue lived on, `status` said `can start (fresh)`, and `queue.log` had only `started` and `ended with exit 1`; the cause was only in the item's log. A new queue, after that one ended, started the item again. Run: `start` beside `shipmaster queue <file> --once` says already runs. Read: a `--once` queue plans once and never reads the file again. A queue that could not start or watch a child does not read it again either, and keeps its lock until its other children end (`stopping` in `queue_loop.rs`). Run in the review of this draft, on main: such a queue was still alive over 50 s after a new item was put in `now`, had not started it, and `shipmaster status` said `can start (fresh)`.
9. Run: a `queue.lock` that is a folder, a link or a FIFO is refused by the first look at the lock, so no queue is started. To see a real queue end before it takes its lock, make `queue.lock` a file with mode 0400: `start` can read it and the queue cannot write it.
10. Run: after kill -9 of the queue with its run alive, `start` works, the new queue waits for that run's item lock, and the run goes on.
11. Run: a caller that gives `start` an extra open descriptor, such as a pipe on descriptor 3, gives it to the queue too. That pipe then stays open while the queue lives. Stdout and stderr do not: both reach their end when `start` exits.

## Behavior

`shipmaster start <file>` does this, in order:

1. The usage check. Then the entry point finds the program's own path, which `start` takes as an argument; so that refusal comes before the next ones, while `shipmaster queue` gives it after them. Then the session refusal, when `SHIPMASTER_SESSION` or `ORQ_SESSION` is set, even to nothing. Then the checks and refusals of `shipmaster queue` before its lock: the file, then its `--notify` program.
2. It probes `queue.lock`. When a queue holds it: text 2, exit 0. Nothing is written or started.
3. It reads what the lock's text names now, without a lock.
4. It makes `<file>.orq` with mode 0700 when it is missing, opens `<file>.orq/queue.log` (append, mode 0600 when new, a regular file and no link) and writes `shipmaster start: starting <program> queue <file>`.
5. It starts `<program> queue <file>` in a process group of its own, with stdin null, stdout and stderr to that log, the working directory `/`, and the caller's environment plus `GIT_TERMINAL_PROMPT=0`. `<program>` is its own canonical path, and `<file>` the queue file's.
6. It looks every 50 ms for 15 s, measured by the clock, so that a slow look does not stretch the wait. Each look takes the first row that fits:

| # | The child | The lock | Result |
|---|---|---|---|
| 1 | ended with exit 0 | not looked at | text 1, exit 0 |
| 2 | ended in any other way | a queue holds it | text 2, exit 0 |
| 3 | ended in any other way | free, or it cannot be probed | refusal `ended with` |
| 4 | alive | its text names the child's pid, and differs from step 3 | text 1, exit 0 |
| 5 | alive | anything else | the next look; after the last one, refusal `in 15 s`, and the child is not stopped |

When the system cannot say whether the child ended, the result is the refusal with that error as `<why>`; no case covers it. Row 3 also covers a queue that took its lock and was then stopped by a signal before the next look. The comparison in row 4 is for an old text with the same pid, after the system used that number again; no case covers it.

`start` writes three kinds of lines to the log, and nothing else: the one of step 4; `shipmaster start: cannot start: <error>` when the program cannot be started; and, only when `start` sees the child end, `shipmaster queue: pid <pid> ended with exit <n>` (or `signal <n>`), the line the queue writes for its own children.

### The lock

- `probe`: whether a queue holds the lock, by one try of a shared lock, which it lets go at once. No file: `false`. Another reader: `false`. It creates nothing and never waits, on a FIFO either.
- `holder`: what the text names, held or not, by the rules of today's text. `None` when there is no file, no line that shipmaster wrote, or a file or folder that `probe` refuses.
- `take`, when the exclusive try would block: it tries a shared lock at once. When that works, only a reader was there: it lets go and gives `Held` with no pid and no since. When that would block too, today's answer. The queue loop does not change: it already tries again after a `Held` with no pid, 20 times, 50 ms apart.

### Docs (the GREEN's edits)

- `docs/specs/spec-04-cli.md`: a `shipmaster start <file>` bullet and its part under "The queue commands, as shipped" (usage, exit codes, texts, what to do when it refuses); `queue.log` in "What shipmaster writes" and in the list of files opened with `O_NOFOLLOW`.
- `docs/specs/spec-05-queue-and-limits.md`: `start` beside "one foreground process"; `start` in the list of commands no session receives; in "Running by hand", that a queue from `start` outlives its terminal and that `kill -INT <pid>` stops it; in "Open questions", `start` beside the `nohup`, `tmux` or `screen` advice for a closed terminal.
- `README.md`: a `shipmaster start <file>` bullet beside `queue`; in the paragraph "Run the queue in a terminal that stays open", `start` as the first way, with the others for a queue typed by hand; and `start` in the example below it.

## Frozen interface

Usage, on stderr with exit 2: `shipmaster: usage: shipmaster start <file>`. It takes one argument that does not start with `-`, and no flag. An argument that is not UTF-8 is treated as for `shipmaster queue`: usage when it starts with `-`, else that refusal.

`<file>` is the queue file's canonical path, `<log>` is `<file>.orq/queue.log`. Paths in these texts lose control characters, as in the queue's lines. In a command of a `Next:` line (`shipmaster status <file>`, `shipmaster start <file>`), `<file>` is quoted for a shell by `PendingCommand::text`, as in `shipmaster pending`: a path of safe characters stays as it is, and one with a space gets single quotes. All else is not quoted: the first lines, the `Why:` lines, and the log paths of a `Next:` line. `shipmaster queue`'s own refusals, which `start` gives too, stay as they are.

Text 1, on stdout:

```
shipmaster start: started shipmaster queue <file>, pid <pid>, log <log>
Next: shipmaster status <file> shows each item and why it waits
```

Text 2, on stdout:

```
shipmaster start: a shipmaster queue already runs on <file> (pid <pid>, since <since>)
Next: shipmaster status <file> shows each item and why it waits; if one says can start for over 2 minutes, read <file>.orq/queue.log and <file>.orq/logs/<project>-<id>.log, if they exist, for why it did not start, and fix that; a queue starts an item only once, so run shipmaster start <file> again once that queue has ended; if pid <pid> is still that shipmaster queue (ps -p <pid>), kill -INT <pid> stops it (its children keep running)
```

In text 2, `<project>-<id>` is printed as it stands here: `start` does not know which item the reader means. A queue typed by hand has no `queue.log` of its own.

Text 2 when the holder cannot be read. `holder` gives a pid and a since, or neither, so there is no third form:

```
shipmaster start: a shipmaster queue already runs on <file>
Next: shipmaster status <file> shows each item and why it waits; if one says can start for over 2 minutes, read <file>.orq/queue.log and <file>.orq/logs/<project>-<id>.log, if they exist, for why it did not start, and fix that; a queue starts an item only once, so wait for that queue to end, then run shipmaster start <file> again
```

Refusals, on stderr with exit 1 and an empty stdout. Their code is `refused`; no new code is added.

```
shipmaster refused: shipmaster queue <file> did not start
Why: <why>
Next: read <log>, fix the cause, then run shipmaster start <file> again
```

`<why>` is one of:

- `pid <pid> ended with exit <n>`, or `pid <pid> ended with signal <n>`
- `pid <pid> still runs and did not take <file>.orq/queue.lock in 15 s`
- for the lock: `cannot read <file>.orq/queue.lock: not a regular file` (a folder, a link, a FIFO), `cannot read <file>.orq/queue.lock: <error>`, `<file>.orq is a symlink`, or `<file>.orq is not a folder`
- for the log: `cannot open <log>: not a regular file` (a folder, a link, a FIFO), `cannot open <log>: <error>`, `cannot write <log>: <error>`, or `cannot create <file>.orq: <error>`
- for the program: `cannot start <program> in /: <error>`, or `cannot wait for pid <pid>: <error>`

```
shipmaster refused: shipmaster start does not run inside an agent session that shipmaster started
Why: SHIPMASTER_SESSION or ORQ_SESSION is set, and shipmaster sets both in every agent session it starts; a session must not start the queue or change what it runs
Next: run shipmaster start from your own shell, outside every agent session; if this shell is not one, run unset SHIPMASTER_SESSION ORQ_SESSION, then run shipmaster start again
```

When the program cannot find its own path: `shipmaster queue`'s refusal, with `start` in place of `queue`. No case covers it.

```rust
// shipmaster_adapter_journal
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueueHolder { pub pid: u32, pub since: Timestamp }
impl QueueLockFile {
    pub fn probe(&self) -> Result<bool, ToolError>;   // a queue holds the lock
    pub fn holder(&self) -> Option<QueueHolder>;      // what the text names; takes no lock
}
// shipmaster_adapter_agent
impl ChildProcesses {
    pub fn spawn_queue(&self, file: &Path, log: &Path) -> Result<u32, ToolError>;
}
// shipmaster_app::queue
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Started {      // `file`: the queue file's canonical path
    Started { file: PathBuf, pid: u32, log: PathBuf },
    AlreadyRuns { file: PathBuf, pid: Option<u32>, since: Option<Timestamp> },
}
pub fn start(file: &Path, program: &Path, env: &Environment) -> Result<Started, Refusal>;
pub fn started_text(started: &Started) -> String;     // the two lines, no newline at the end
// shipmaster_app::rules: SessionCommand gains Start
// shipmaster_core
pub fn start_session_refusal(marker: &str) -> Refusal;
```

The errors of `probe` are `ToolError::Failed { what: "queue lock", detail }`, with the `<why>` texts of the lock as `detail`.

Files written by `start`: `<file>.orq` and `<file>.orq/queue.log`. All else is what `shipmaster queue` writes, the list of item 142 included.

## Acceptance criteria (countable)

Every case uses a folder of its own, with its own `HOME`, and ends every queue, run and fake program it started, by pid, also when it fails. "A queue that stays" is one with an empty `now` while the test holds an item lock under `<file>.orq/items/`, as in `queue.rs`.

In `crates/shipmaster-adapter-journal/tests/queue_lock_probe.rs` (new):

1. `probe_says_whether_a_queue_holds_the_lock`: no folder, and a folder with no file: `false`, no holder, and nothing is created. Held by a `take`: `true`, and the holder is its pid and since. After its release: `false`, and the same holder. A shared lock of the test: `false`. Garbage text: no holder, held or not. A folder, a link and a FIFO at `queue.lock`: the `not a regular file` error, no holder, and no wait. `<file>.orq` as a link: the `is a symlink` error. Fails at RED on the held lock.
2. `take_tells_a_reader_from_a_queue`: a shared lock of the test over the text of a released take, which names a pid: `Held` with no pid and no since, and the text does not change. Once the reader is gone, `take` takes it. An exclusive lock over the same text still gives its pid and since. Fails at RED on the first: today it names the old pid.

In `crates/shipmaster-app/tests/start_queue.rs` (new), where `start` gets a fake program, a small shell script. The queue file's name has a space, so the exact texts also say where the path is quoted:

3. `how_the_program_ends_decides_the_answer`: exit 0 without a word in the lock: `Started`, and the script saw the arguments `queue <file>`, the folder `/`, `GIT_TERMINAL_PROMPT=0`, the caller's `HOME`, an empty stdin and a process group of its own. Exit 3, and an end by SIGTERM: the two `ended with` refusals, each with its line in the log. A program that does not exist: the `cannot start` refusal, with its line in the log. Fails at RED.
4. `a_queue_that_lost_the_lock_says_who_holds_it`: the script waits, the test takes the lock, and the script then ends with exit 3: `AlreadyRuns` with the test's pid and since. A second `start`, while the test holds the lock over garbage text: `AlreadyRuns` with neither. `started_text` gives the exact text 2 of each, with both logs, the second with no pid and no `kill`. That second call starts nothing. Fails at RED.
5. `a_queue_that_never_takes_its_lock_is_left_running`: a script that sleeps: the `in 15 s` refusal, and its pid is still alive. This case takes about 16 s. Fails at RED.

In `crates/shipmaster-cli/tests/queue_start.rs` (new), with the real program and fake tools, as in `queue_signals.rs`:

6. `start_returns_while_the_queue_runs`: text 1 and exit 0, with the program's stdout and stderr read to their end through pipes while the queue still lives. The pid is the one in `queue.lock`, it leads its own process group, and the log has mode 0600 and starts with the line of step 4. A relative `<file>`, given from the queue file's own folder, outside every project, gives the canonical path in both lines (a relative path with `..` from inside a project works since item 140, which the gate's base did not have, so it was not run with `start`). Fails at RED.
7. `a_signal_to_the_starters_group_does_not_reach_the_queue`: a shell in its own group runs `start` and stays; SIGHUP, SIGINT and SIGTERM go to that group, each with a queue of its own. Each queue stays alive, and no `stopped by` line is in its log. The case does not wait for the shell to die: when the tests themselves were started with SIGINT ignored, as by a background job of a script, the shell lives on. Fails at RED.
8. `start_beside_a_running_queue_changes_nothing`: a queue from `start`, and one typed by hand: the exact text 2, with its pid and since in the first line and its pid in the second, exit 0, and no file changes (content, mode and time, taken once the queue printed its `waiting for item locks` line). A `shipmaster queue` beside the one from `start` gets today's three lines. Fails at RED.
9. `two_starts_at_once_give_one_queue`: with a queue that stays: both exit 0, one has text 1 and the other text 2, both name the same pid, and one queue lives. Text 2 with no pid is possible here by L12; it did not happen in 2,500 rounds. Fails at RED.
10. `the_text_of_a_dead_queue_is_not_a_running_queue`: `queue.lock` names a queue that was killed with -9, no run is alive: text 1 with a new pid. Here and in case 11, `start` runs only once `ps -p` no longer lists the killed pid (a command line that no longer matches is too early). A `start` in the same moment as the kill can still find the lock held, and then gives text 2 with the killed pid (run: 1 of 400 under load). Fails at RED.
11. `a_queue_killed_with_its_run_alive_is_started_again`: the run goes on, the new queue waits for its item lock, and no second run starts while it lives. Fails at RED.
12. `a_queue_with_nothing_to_do_did_start`: text 1 and exit 0. Once the queue has ended, its log has the line of step 4 and then the queue's `done` line. The line `ended with exit 0` may follow: whether `start` sees the end is a race. Fails at RED.
13. `a_queue_that_is_refused_says_so_in_its_log`: `queue.lock` is a file with mode 0400 (the tests do not run as root): the `ended with exit 1` refusal. The log has, in order, the line of step 4, the queue's own refusal (`the queue lock of <file> cannot be taken`) and the `ended with exit 1` line. Fails at RED.
14. `unsafe_files_are_refused_and_nothing_starts`: at `queue.lock`, a folder, a link and a FIFO; at `queue.log`, the same three (no helper of the case may read the FIFO, also at its end); `<file>.orq` as a link. Each gives the refusal with its `<why>`. No file changes, and the link's target gets nothing. Fails at RED.
15. `start_refuses_what_queue_refuses`: a missing file, an invalid file, a file inside its project, and a `--notify` program that does not exist, the last also while a queue runs. Stdout, stderr and exit code are those of `shipmaster queue` on the same file, and no file changes. Fails at RED.
16. `start_refuses_inside_an_agent_session`: each of the two variables, with a value and empty, with a good file and with a missing one: the session refusal, and no file changes. With a wrong flag too: the usage line. Fails at RED.
17. `start_has_one_usage`: no argument, two files, `<file> --once`, `--json` and an argument that is not UTF-8 and starts with `-`: the usage line and exit 2. A path that is not UTF-8: that refusal and exit 1. Fails at RED.
18. `a_started_queue_is_in_the_list`: after `start`, the list of item 142, `$HOME/.shipmaster/queues` in the case's `HOME`, holds the file's canonical path once, and `shipmaster status` with no path, from the project, shows that file. Fails at RED.
19. `a_second_queue_typed_by_hand_is_refused_as_today`: the first is `shipmaster queue <file> --once` with its run alive; the second, with `--once` and without, gets today's three lines with the first one's pid. Control: passes at RED.

### Locked cases the change could affect

None changes. The gate ran them all on top of item 142.

- `queue_lock.rs`: its `Held` cases hold an exclusive lock, so the shared try blocks too and today's answer stays.
- `children.rs`: `spawn` keeps its log lines, its errors and their order.
- `queue.rs`, `queue_signals.rs` and `queue_restart.rs`: the queue loop does not change.
- `rules.rs`: it lists commands one by one, so a new one breaks nothing.
- `app_surface.rs` and `entry_layer.rs`: `Started` holds no adapter type, and the CLI names no core function.
- `fixtures/write_set.rs` does not know `start`, and the new cases do not use it: the queue goes on writing after `start` returned.

| Boundary | Cases |
|---|---|
| Lock: free, held, a reader, unsafe, old text | 1, 2, 8, 10, 14 |
| Child: exit 0, another exit, a signal, never ready | 3, 5, 12, 13 |
| Two queues | 4, 8, 9, 19 |
| Life after `start`: exit, signals, kill -9 | 6, 7, 11 |
| Refused before anything is written | 14, 15, 16, 17 |

## Limits and open points for later items (not tested here)

- L1: a queue that is about to end still holds its lock. An item put in `now` after that queue last read the file is then not started, though `start` said "already runs". `shipmaster status <file>` shows it as `can start`; run `start` again.
- L2: "already runs" does not say that the queue will start a new item. A queue starts an item only once, so an item whose run ended before it left anything behind stays at `can start` while that queue lives. A queue typed with `--once`, and one that could not start or watch a child, start nothing more while their children run, which can take hours (fact 8). Text 2's Next line says what to do in all three: the cause of the first is in the item's log, and the last two may leave none there. `queue.log` can also hold the lines of an earlier queue.
- L3: two `start` at once with nothing to do: one can be refused, or both say started, with the pids of two queues that ran one after the other (decision (b), fact 7). There are never two queues at once.
- L4: the refusal's Next line always names the log, also when the lock or the log itself is the cause and no log was written. The Why line then has the cause.
- L5: a queue that takes its lock and ends at once with a refusal of its own counts as started or as `ended with exit 1`, by the moment of the look. Its log says which. A reader that stays on the lock for over 1 s, such as a stopped process, also gives `ended with exit 1` (run).
- L6: nothing restarts after a reboot or a logout (decision (d)).
- L7: the queue keeps the environment of the shell or agent that ran `start`, for as long as it lives, and so do its runs. A relative folder in `PATH` or `TMPDIR` is then read from `/`. A queue started inside a tool's sandbox stays in that sandbox. Extra open descriptors stay open (fact 11).
- L8: `queue.log` is only appended to, and nothing removes it.
- L9: a `start` that finds a queue running writes nothing, so a queue started before item 142 is not added to its list by it.
- L10: Windows: the queue file reader already refuses with the WSL text, so `start` does too. No new `cfg` is needed, and the new test files are for Unix only.
- L11: when the list of item 142 cannot be written, or the file's project holds it, the queue's line about it is only in `<log>`, and `start` does not show it. `shipmaster status <file>`, as text 1 gives it, still works; `status` with no path may not find the file. While another process holds the list's lock, the queue waits about 1 s for it, and so does `start` (run).
- L12: text 2 can have no pid, or the pid of the queue before, when another queue has just taken the lock and has not written its text yet: `start` reads the text once (fact 7). Run `start` again to see the pid. The `ps -p <pid>` of the Next line guards the `kill` against an old pid.
- L13: a `start` that a signal such as Ctrl-C ends after step 5 prints nothing, and the queue it started runs on (run). Run `start` again to see its pid.

## Expected size

19 cases: 18 new behavior and 1 control (19). The cap is 24.

Product lines of the gate's prototype, formatted and clean under clippy, on top of item 142 with `git diff --no-renames --numstat`, without tests and docs: 355 added and 55 removed (app 145 and 5, journal 77 and 1, agent 65 and 37, CLI 55 and 12, core 13 and 0). The limit is 694 added; at 1.44x, 355 is about 511. The docs: 21 added and 8 removed. The three new test files: 1,248 lines.

It meets item 142 in `queue` of `crates/shipmaster-cli/src/main.rs`: that item's call that records the file comes right before the code that finds the program's own path, which this item moves to a function shared with `start`. The order stays.
