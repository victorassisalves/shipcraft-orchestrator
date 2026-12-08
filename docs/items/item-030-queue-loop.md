# Item 030: `orq queue <file> [--once]`, the queue loop, part a (0.2 Flow)

Area: cli, queue

`orq queue <file> [--once]` holds the queue file's lock, plans from the facts `orq status` gathers, starts each item it can as an `orq run --worktree --queue` child in its own process group with its output in a log, and plans again when it starts, when a child ends and every 30 s. It never starts one item twice, keeps its children when the file goes bad, stops starting when a start fails, and exits 0 when nothing runs, no item lock is held and nothing can start.

Status: draft by Claude for the RED, revised after four reviews. Victor delegated the delivery of the 0.2 items autonomously. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: no split. This item is spec-05's "part a" of the queue loop and takes the whole slicing row: 23 criteria, at most 29 cases. That is within the 36 the task allows and under spec-05's threshold ("over 40 cases in its RED review"). If the RED review goes over 36, the item splits before its RED: 030a takes the Children port, the logs, the queue lock, the tick, the idle exit and the wiring (criteria 1 to 8, 11 to 16, 18 to 22, and 23 up to its first bullet's two start lines), with `--once` accepted as a flag; 030b takes the `--once` behavior with children, the invalid file and `ORQ_SESSION` (criteria 9, 10 and 17, and the rest of 23). Deviation from spec-05's split text: `--once` is parsed and ends after one plan in 030a already, because criteria 2, 16, 20 and 21 use it as a race-free way to see one plan; 030b pins its waiting and its refusal (criterion 9). `queue_session_refusal`'s text (criterion 1) is locked in 030a and only used by 030b. Deviation from spec-05's split text: "no restart" stays in 030a, because item 022's step 10 gives it as soon as the loop passes its starts as `started_here`, which spec-05 criterion 12 (criterion 6 here) needs anyway. 030a's usage line is already `orq queue <file> [--once]`, so 030b changes no locked text.
- choice 2: the command line is `orq queue <file> [--once]`, with its own usage line. Exit 0 at the idle exit and at the end of `--once`, whatever the children's exits; 1 with a three-line refusal (a start or a watch that failed included, choice 6); 2 with the usage line. The file is read once by the CLI with item 024's `QueueFile`; a refused file prints item 024's lines unchanged (spec-05 criteria 19 and 26 come from that reader).
- choice 3: `orq queue` refuses when `ORQ_SESSION` is present in its environment, whatever its value (the empty string included), before it reads anything. `orq run` does not refuse. The review session that `shipcraft pr` starts gets no marker from this item: this item takes item 029's option (b) and the GREEN records in spec-05 that it is exempt until a live check shows that Shipcraft passes its environment on. The refusal does not depend on it (Choices 3).
- choice 4: a new core port `Children` (spawn, try_wait) and its adapter `ChildProcesses` in a new module of `orq-adapter-agent`. The child program is `std::env::current_exe()`, canonicalized once when `orq queue` starts. Each child gets `GIT_TERMINAL_PROMPT=0`.
- choice 5: the loop plans with item 028's gathering, through a new port `QueueFacts`, and with item 028's `plan_queue_failing_closed`, passing its children as `started_here`. The CLI gathers each project with item 028's `gather_project` exactly as item 028's `gather_queue` does, without the slot probes, and turns the views into the loop's input with a new pure core function `queue_facts_of`, which keeps item 028's `status_view` rule. The loop also passes the held item locks as extra ids, which `orq status` does not (Limits).
- choice 6: a start that fails, or a child that cannot be watched, stops every later start of this process. The loop keeps watching its other children, plans no more, and returns a three-line refusal (exit 1) once none is alive. A queue-wide failure (no log folder, a missing program) then never reads as "done".
- choice 7: spec-05's "the queue does not start the same item twice in one process" wins over the notes of items 026, 027 and 028 ("treat a child's exit 1 as try again on a later plan"). A child that ended, however it ended, is never started again by the same `orq queue`; "later" means a later `orq queue` process.
- choice 8: the idle exit needs a valid file, no live child, no failed start or watch, a gather with no unreadable project, a listing of `<file>.orq/items/` that worked and shows no held lock, and a last plan that started nothing. A failed listing counts as an unreadable project: nothing fresh starts while it fails. While the idle exit waits only for item locks, the queue says so once per distinct list.
- choice 9: a new core port `QueueLock` and its adapter `QueueLockFile` in `orq-adapter-journal` for `<file>.orq/queue.lock`; the refusal names the holder's pid and since once two takes in a row read the same pid.
- choice 10: SIGINT, SIGTERM and SIGHUP: no handler in this item. The default action ends `orq queue` at once; its children run in their own process groups, so a Ctrl-C at the terminal never reaches them, they keep their item locks, and a later `orq queue` counts them through those locks. A later item (031 or 032; the slicing table names them together) adds the keep-running lines and the exit 128 + n, through the additive rules of the Frozen interface.
- choice 11: the line that says why the first blocked Now item waits is not printed by this item; `orq status <file>` shows it, and the idle line names that command. This is a deviation from spec-05 ("it says why that one waits"), which the GREEN records in spec-05.
- choice 12: the queue passes `--queue=<QueueSpec::file()>`, the file's absolute canonical path, to every child. A hand `--queue=<relative path>` keeps item 026's rule: it is resolved from the run's working directory as the kernel resolves `..` (after symbolic links), which can differ from a shell's logical path (fact 7). No code changes for it; spec-04 says it.
- choice 13: additive only. No locked test changes. No new crate, no new dependency, no `Cargo.toml`, `Cargo.lock` or blueprint change. `USAGE`, `REPORT_USAGE`, `orq run`, `orq report` and `orq status` do not change; item 028's private `gather_queue` may be split into its project part and its slot part, with no change to `orq status`'s output.

Open decisions for Victor, raised in the PR:
- (a) choice 7: an `orq queue` whose child was refused at once (for example item 027's item lock refusal, item 028's run lock window, or a project with no `.shipcraft.toml`) does not try that item again until a person starts a new `orq queue`. This amends the Limits of items 026 (its line on `--queue` refusals), 027 (its line on the item lock refusal) and 028 (its run lock window and `.shipcraft.toml` lines). The alternative, a retry of a child that ended with exit 1 and left no journal row, needs a fact the loop does not have (whether the child reached a paid session), and risks a loop of paid starts.
- (b) choice 3: the review session that `shipcraft pr` starts is exempt from `ORQ_SESSION` until a live check, which this item cannot run (no `shipcraft pr` here). Fact 6 says it probably inherits `shipcraft pr`'s environment. A small follow-up item can set the marker on the `shipcraft pr` call after a live check on Shipcraft 2.97.0 with a fake `claude` that records its environment.
- (c) choice 11: spec-05 says the queue "says why that one waits". Until a later item prints wait lines, only `orq status <file>` says it. No item in the repository owns it yet.
- (d) choice 6: one failed start stops every later start of the process, also when the cause is one item's (for example its project folder removed). The alternative, skipping that item and going on, can turn a queue-wide failure into an exit 0 that says "done".
- (e) choice 4's `GIT_TERMINAL_PROMPT=0`: a child's git then fails where a hand `orq run` would prompt. Without it, a git prompt in a background process group stops the child and the queue counts it as running with no line (Limits).
- (f) item 028's open decision (b), the run lock window: this item does not wait for the `acquire` retry item (Limits).
- (g) the Area line is `cli, queue` as the task fixed it, though this item also adds modules to `orq-adapter-agent` and `orq-adapter-journal` (item 029 declared `agent` when it changed that crate).

The file is `docs/items/item-030-queue-loop.md`, so the branch is `item/030-queue-loop`.

From spec-05 (the queue, limits and area lock, 0.2 Flow), its sections "`orq queue` and `orq status`", "In progress, done, and waiting for a person" and "Limits across processes", its criteria 1 to 3, 12, 19, 20, the first half of 24, 26 and 27, its open question on a closed terminal, and the 0.2 slicing row for item 030, which this item follows and which is not in the repository ("`orq queue` loop, part a. `Children` port in `orq-adapter-agent`: spawn in its own group, stdin `/dev/null`, append to the log, start and end lines. Queue lock, ticks (start, child exit, 30 s on `Clock`), `--once`, idle exit through item locks, no restart within one process, invalid file mid-run (one notice per hash), `ORQ_SESSION` refusal. Criteria 1 to 3, 12, 19, 20, 24 (first half), 26 and 27. Depends on 028, 029"). Also from spec-04 (exit codes, three-line refusals), ADR-001 (code owns timers), ADR-004 (ports and adapters), ADR-009 (merge and external calls are typed actions of the orchestrator, out of the sessions' reach), item 022 (`plan_queue`, `StartedHere`, step 10 `StartedAlready`), item 024 (`QueueFile`, `QueueSpec::file()` and `folder()`, `QueueRefused::content()`, its notes for this item), item 025 (folder mode `0o700`), item 026 (`orq run --queue`, its Limits for this item), item 027 (item locks, `probe`, its Limits for this item), item 028 (`gather_project`, `ProjectView`, `plan_queue_failing_closed`, `gather_queue`, its Limits and open decision (d) for this item) and item 029 (`SESSION_MARKER`, its choice 5, its test hygiene).

Items 001 to 027, 029 and 034 are merged on main at 833de63, which also holds item 028's file. Item 028 (`orq status`) merged after this item was drafted (b11222c, PR 41) with its Frozen interface unchanged; the measured facts below were taken at 833de63. This item builds on item 028's Frozen interface exactly as `docs/items/item-028-status-view.md` writes it (`gather_project`, `StatusPorts`, `ProjectGit`, `RunLockProbe`, `ItemBranches`, `ProjectView::facts` and `problem`, `plan_queue_failing_closed`, and the private `gather_queue(spec, extra)` in `orq-cli`), so the loop plans from the same gathering the view shows. Item 028's code is on main, so the RED uses it and stubs none of it.

Today a person starts each `orq run` by hand, and the planner (item 022) and the status view (item 028) only describe what could start. This item adds the loop that starts it: one foreground process per queue file that pulls from Now within the limits, keeps a log per child, and stops by itself when nothing is left to do.

## Discovery card

- Problem:
  - The queue file, the limits, the item locks and the view exist, but nothing starts an item. A person still reads `orq status` and types `orq run` for each item.
  - Started by hand, two runs of one item, or a run past a limit, are easy mistakes. The planner prevents them only if one process starts every run and counts a child before its worktree exists (spec-05 criterion 12).
  - An agent session could start `orq queue` and so start paid sessions; spec-05 says no session receives a write command of orq, and ADR-009 keeps the orchestrator's actions out of the sessions' reach.
- Success signal, with the real binary, real git, real locks and a fake `shipcraft`:
  - with three Now items of `p1` whose areas are `a`, `b` and `c`, and a fake `shipcraft` that blocks, `orq queue <Q>` prints exactly two start lines and starts no third child;
  - after the file is made invalid and one child ends, it prints one end line and one notice, and starts nothing new; a Ctrl-C to its process group ends it, and the other child and its session keep running and get no signal;
  - a second `orq queue <Q>` meanwhile is refused in three lines that name the first one's pid;
  - with one Now item whose child ends at once, `orq queue <Q>` prints a start line, an end line and the done line, exits 0, does not start the item again, and the child's output is in `<Q>.orq/logs/p1-901.log`.
- Out of this item:
  - the keep-running lines and the exit 128 + n on a signal, spec-05 criterion 23 (a later item, 031 or 032; choice 10);
  - the stale-base check (item 031) and the wait lines (no owner yet; choice 11);
  - adopting children of a queue that died, spec-05 criteria 13 and 14 (a later item, 031 or 032): this item only waits on their item locks;
  - spec-05 criteria 4 to 11, 15 to 18, 21 to 23, 25, 28 and 29 (items 022, 025 to 028 and later items; criterion 28 is kept by this item's fakes);
  - retrying a child that ended (choice 7);
  - the marker on the review session (open decision (b));
  - a daemon, `nohup` or `tmux` setup (fact 5 answers spec-05's open question for the children only).
- Process:
  - The RED writes five new test files: `crates/orq-core/tests/queue_loop.rs`, `crates/orq-adapter-agent/tests/children.rs`, `crates/orq-adapter-journal/tests/item_lock_list.rs`, `crates/orq-adapter-journal/tests/queue_lock.rs` and `crates/orq-cli/tests/queue.rs`. `queue.rs` reaches the shared fixtures as `report.rs` does: `#[path = "fixtures/run_support.rs"] #[allow(dead_code)] mod support;`.
  - A new module `crates/orq-core/src/queue_loop.rs` holds the frozen items: the constants, `ChildRequest` with its getters in full, `ChildExit`, `QueueEnd`, `QueueFactsRead` in full, the four ports, `QueueLockGuard`, `QueueLockTake` and `QueuePorts` in full; `ChildRequest::args`, `ChildExit`'s `Display`, `QueueEnd::exit_code`, `queue_facts_of`, `queue_session_refusal` and `queue_loop` as stubs. `crates/orq-core/src/lib.rs` gains `mod queue_loop;` and `pub use queue_loop::*;` right after item 028's `pub use status::*;`.
  - Stubs in the adapters: a new module `crates/orq-adapter-agent/src/children.rs` with `ChildProcesses` (`new` and `program` in full) and its `Children` impl, and `mod children;` and `pub use children::ChildProcesses;` at the end of `crates/orq-adapter-agent/src/lib.rs`; a new module `crates/orq-adapter-journal/src/queue_lock.rs` with `QueueLockFile` (`new` and `folder` in full) and its `QueueLock` impl, and `mod queue_lock;` and `pub use queue_lock::QueueLockFile;` at the end of `crates/orq-adapter-journal/src/lib.rs`; `impl orq_core::ItemLockList for ItemLockFiles` at the end of `crates/orq-adapter-journal/src/item_locks.rs`.
  - The RED changes nothing in `orq-cli/src`. Before the GREEN, `orq queue` is an unknown command: it prints `orq run`'s usage line and exits 2, and every binary criterion of `queue.rs` fails.
  - The RED changes no `Cargo.toml`, `Cargo.lock` or `architecture/blueprint.toml`. orq runs `shipcraft red` and commits `test: RED for item 030`, or the RED commits the tests, the stubs and the lock together.
  - The GREEN adds the `orq queue` line to spec-04 and the spec-05 notes (Behavior, "The command line").

## Measured for this item

Checked on 2026-12-07 (UTC) on macOS (Darwin 27.2.0) with rustc and cargo 1.99.1, git 2.54.0 and python 3, in a scratch crate and scratch copies of the tracked files at 833de63 (`git archive`), with their own target folders, all deleted afterwards. Nothing ran in the real checkout but reads. No agent, `gh` or `shipcraft` ran, and no `orq queue` exists yet.

1. Spawning a child as `ChildProcesses` will (scratch crate): `Command::process_group(0)`, `stdin(Stdio::null())`, and stdout and stderr both set to clones of one `File` opened with `create(true).append(true)`. The child's `ps -o pgid= -p $$` equalled its pid. `ls -l /dev/fd/0` showed the character device `0x3000002`, which is `/dev/null`, and `[ /dev/fd/0 -ef /dev/null ]` is true with stdin `/dev/null` and false with a pipe. The log held the parent's start line, then the child's `out` and `err` lines in order, then the parent's end line; a second run appended after the first. `Child::try_wait` polled every 50 ms gave `code() Some(3)` for `exit 3`, and `code() None`, `signal() Some(15)` for a child that ran `kill -TERM $$`. `Command::spawn` of a missing program gave `Err` with kind `NotFound`.
2. `std::env::current_exe()` run through a symbolic link to the binary returned the link's path, not the binary's. So the queue canonicalizes it once at its start (choice 4); a later change of the link does not change the children's program.
3. Signals and the queue lock (scratch crate, driven by python): a parent that held an exclusive `flock` on `queue.lock` (through `File::try_lock`) and started a child with `process_group(0)` was sent SIGINT to its own process group, as a terminal's Ctrl-C does. The parent ended by signal 2; the child lived on, ran to its end and recorded no INT or HUP trap. While the child lived, another process took `LOCK_EX | LOCK_NB` on `queue.lock` at once: Rust opens files close-on-exec, so a child never keeps the queue lock.
4. Item locks are the right idle signal: a child takes its item lock right after its checks and keeps it until it exits (item 027 choice 2 and its Limits), so a listing of held item locks counts the children of this queue, of a queue that died, and `--queue` runs started by hand, once each has taken its lock.
5. A closed terminal (spec-05's open question), through python's `pty.fork`, not a Terminal.app window: a non-interactive `zsh -c` session leader started a process that started a child with `process_group=0`; the pty's master was then closed. The child in its own group ran its 6 s loop to the end and got no SIGHUP. Whether the queue process itself dies on a closed terminal was not measured reliably (the first try's quoting was wrong, and the second could not tell a zombie from a live process). So: children survive; `orq queue` itself is run in a terminal that stays open, or under `nohup` or `tmux` (spec-05's open question, answered for the children only).
6. The review session (read, not run): Shipcraft's source at `~/projects/shipcraft-v2` (18ba6ee, 2026-11-18) starts the local review in `nucleo/src/revisao.rs` with `Command::new(agent)` and no `env_clear` or `env_remove`, `claude` with `--permission-mode bypassPermissions`, and its local CI in `suite.rs` with `sh -c`, removing only `HOOK_GIT_ENV`. So both probably inherit the environment of `shipcraft pr`. The installed binary is 2.97.0 (db70f608245d); it was not checked, and `shipcraft pr` was not run. Item 029 choice 5 allows its option (a) only after a live check, so this item takes option (b) (choice 3).
7. Relative paths through a link (item 026's nit): from a working directory reached through a link `b/link -> a/deep`, both `cat ../q.toml` and python's `realpath('../q.toml')` named `a/q.toml`, while the shell's logical path was `b/link`. `QueueFile` canonicalizes the path as given (`queue_file.rs` 75), so a hand `--queue=../q.toml` follows the kernel, not the shell. The queue passes absolute canonical paths only (choice 12).
8. Code read at 833de63:
   - item 022's planner gives `Waits(StartedAlready)` (step 10) to every entry with a `StartedHere` of its item, alive or not, and counts only the alive ones as held (`queue.rs` 526 to 546, 650 to 657). Step 10 compares the project by name. So no restart (choice 7) needs no new rule.
   - The planner counts as in progress every item of the facts with a worktree, an item lock or a run lock, whether or not it is an entry (`queue.rs` 505 to 525), with its recorded areas or the whole project. So an extra id whose item lock is held blocks its areas (criteria 8 and 21).
   - `ItemFacts::new` holds the whole project until `with_areas` (`queue.rs` 156 to 166), so the facts a gather sends must carry each item's declared areas, as item 028's `gather_project` does.
   - `Clock` has only `sleep` (`pr.rs` 109 to 112) and "never gains a required method"; `WallClock::now` gives `Timestamp`. `SystemClock` in `orq-cli` implements both.
   - Item 028's `gather_project` is public and takes trait-object ports, so a core test could build `ProjectView`s over fakes; this item tests `queue_facts_of` through the binary instead (criterion 21), which is cheaper and also covers the CLI's wiring.
   - `queue_refusal` in `orq-cli` creates `<file>.orq` with mode `0o700` (`main.rs` 552 to 608); item 027's `ItemLockFiles` creates `items` the same way and splits nothing yet.
   - Item 017's step 8 removes a worktree it made, and deletes the branch it made, when the run left no commit (`worktree.rs` 480 to 525). Fact 11 saw it.
   - `dry_run` reads `.shipcraft.toml` first, then runs `shipcraft status` (`lib.rs` 532 to 547): a fake `shipcraft` that blocks holds a child before any agent session. `GhCli` and `AgentCli` run nothing before that call (`main.rs` 375 to 379, 732), so a run stopped at `shipcraft status` calls no `gh`, `codex` or `claude`.
   - Item 024's reader (`orq-adapter-item-files/src/queue_file.rs` 314 to 321) checks only that a project path is an existing folder, so it accepts one that is not a git checkout; item 028's criterion 27 shows such a project as `cannot be read: git rev-parse failed: ...`. A project folder that does not exist refuses the whole file (item 024).
9. The frozen interface below, without `queue_facts_of` (item 028's `ProjectView` is not at 833de63), compiled as stubs in a scratch copy at 833de63, with `pub use queue_loop::*;` after `pub use item_lock::*;`; `cargo fmt --check` and `cargo clippy --workspace --all-targets --offline --locked -- -D warnings` were clean.
10. At 833de63 the locked cases are 572 (`#[test]` in `crates/*/tests/*.rs`); item 028 adds at most 34. `grep` finds no locked test that runs `orq queue`, and no `ChildRequest`, `ChildExit`, `QueueEnd`, `Children`, `QueueFacts`, `QueueFactsRead`, `ItemLockList`, `QueueLock`, `QueuePorts`, `queue_loop`, `queue_facts_of`, `queue_session_refusal`, `ChildProcesses` or `QueueLockFile` under `crates`. `QueueRun` exists as a private type in `main.rs`; this item does not use the name.
11. The real child chain that criteria 22 and 23 use, with the real `orq` built from the scratch copy (833de63's `orq run`), in a throwaway repository `p1` made as criterion 22's fixtures say (`.shipcraft.toml` and briefs from `crates/orq-cli/tests/fixtures`, items `# Item <id>: w\n\nArea: <a>\n` with no `Lane:` line), a queue file listing `p1`, criterion 22's fake `shipcraft`, and `PATH` = the fake's folder, a folder with a link to git, `/usr/bin` and `/bin`:
    - `orq run <p1> 901 --worktree --queue=<q.toml>` with no hold file exited 1. Its stdout was `orq: worktree <p1>.orq/item-901 created for item/901-w from main` and `orq: worktree <p1>.orq/item-901 removed and item/901-w deleted: the run left no commit there; ...`; its stderr `orq refused: shipcraft status failed`, `Why: exited with 97; stderr:`, `Next: fix shipcraft status and run again`. The fake wrote `hold/item-901.pid` (its `$PWD` basename was `item-901`). Afterwards `git worktree list` showed only the main checkout, no `item/901-w` branch, no `<p1>.orq` folder and no `<p1>/.git/orq` (so no journal row), and `<q.toml>.orq/items/p1-901.lock` held `{"areas":"a","id":"901","pid":<pid>,"project":"p1","since":"<time>","v":1}` and was free. So a later `orq queue` sees item 901 as fresh again, and only choice 7 keeps the same process from starting it twice.
    - Two such runs, 901 and 902, started at once with hold files: both fakes wrote their pid files within the wait, `git worktree list` listed both worktrees, and after the hold files were removed both ended with the same refusal and left only the main checkout and `main`. No signal reached either fake.
12. This file, saved as `docs/items/item-030-queue-loop.md` in the scratch copy, passed `cargo test -p orq-adapter-item-files --test item_areas real_items`, and `orq-arch`'s 8 cases passed with the stubs.

Read in full for this item: spec-04, spec-05, item 028, the planner (`queue.rs`), `queue_source.rs`, `item_lock.rs`, `slots.rs`, `orq-cli/src/main.rs`, `item_locks.rs`, the blueprint. Read in part: item 027 (Status, Discovery card, its command line, Limits and Frozen interface head), item 026 (Status and Limits), item 024 (Status and the notes this item takes), item 029 (choice 5 and the lines on item 030), item 020 (Status, for the structure), ADR-001 and ADR-009 (the lines named above), `worktree.rs`, `dry_run`, Shipcraft's `revisao.rs`, `suite.rs` and `processo.rs`. Only grepped: the roadmap, the PRD, spec-01 to 03, items 012, 013, 017, 019 and 022.

Not measured: Linux (CI, ubuntu, is the check for `process_group`, `/dev/fd/0 -ef /dev/null`, `ps -o pgid=` and `flock`); a real `orq queue` with paid agents; a Terminal.app window closed with `orq queue` in it; Shipcraft 2.97.0's review environment; a child that reads the terminal from a background process group (SIGTTIN, from POSIX job control).

## Choices

1. Split or not. The slicing row asks about 32 cases; Expected size below counts 23 criteria and at most 29 cases, within the task's 36 and under spec-05's 40, so the item stays whole. The planned split (Status, choice 1) keeps every text the first part locks unchanged in the second.
2. The command line.
   - `orq queue <file> [--once]`. `--once` may come anywhere after `queue` and may repeat. Any other argument that starts with `-` is a usage error. Exactly one positional argument.
   - Usage errors print `orq: usage: orq queue <file> [--once]` on stderr and exit 2. `USAGE` does not change, so `orq frobnicate` still prints `orq run`'s usage line.
   - Then the `ORQ_SESSION` check (choice 3), then `QueueFile::new().read(<file>)`: a `QueueRefused` prints its refusal unchanged on stderr, nothing on stdout, exit 1, and nothing is created. Limits out of bound (spec-05 criterion 19) and a file inside a project or a `<project>.orq` folder (criterion 26) are item 024's refusals; this item only pins that `orq queue` prints them and starts nothing.
   - Then the child program (choice 4), then `queue_loop`. `Ok(end)` exits `end.exit_code()` (0 for both ends of this item); `Err(refusal)` prints it on stderr and exits 1.
   - Output: one line per event on stdout, flushed; a closed stdout is ignored. Children's output never reaches the queue's stdout or stderr.
   - Rejected: a `--tick` flag or an environment knob for the 30 s (a second way to set a timer the spec fixes; tests use the fake clock).
3. `ORQ_SESSION`.
   - `orq queue` checks `std::env::var_os(SESSION_MARKER).is_some()` right after its usage check and before any read: present means refused, whatever its value, the empty string included (item 029's Limits). It reads `SESSION_MARKER` from `orq-adapter-agent`, so the name is written once, and prints the core's `queue_session_refusal(SESSION_MARKER)`, so a later board or MCP server prints the same three lines (ADR-004).
   - `orq run` does not refuse. Every locked binary case runs `orq run` without removing the variable, so a refusal would fail them inside each orq session; and a phase session already receives `orq run` only through the person's own commands.
   - The review session. Item 029 choice 5 lets item 030 close spec-05 criterion 27 either by (a) setting the marker on the `shipcraft pr` child after a live check, or (b) recording in spec-05 that the review session is exempt, and why. The live check needs a `shipcraft pr` run, which this item cannot make (fact 6). So this item takes (b): the GREEN writes in spec-05 that the review session that `shipcraft pr` starts is exempt until a live check shows that Shipcraft passes its environment on, because orq does not start that session and Shipcraft's environment rules were read, not measured. Item 029's Limits line ("`shipcraft` ... keep `<outer>`") stays true.
   - The refusal does not depend on the review session: it refuses any process that has the variable, and a review session without it could start `orq queue` (open decision (b)).
   - Rejected: option (a) without the live check (item 029 forbids it); marking every Shipcraft call (it also reaches `shipcraft red`'s hook and the local CI, and widens the item beyond its area).
4. The children.
   - Port `Children` in the core: `spawn(&ChildRequest) -> Result<u32, ToolError>` gives the child's pid; `try_wait(pid) -> Result<Option<ChildExit>, ToolError>` never waits, and reaps.
   - `ChildRequest` carries the project, the item, the project's canonical path, the queue file's canonical path, the file's run flags and the log path; `args()` is `run <path> <item> --worktree --queue=<file>` then the flags, as spec-05 writes it.
   - Adapter `ChildProcesses` in `orq-adapter-agent`, which already starts processes in their own groups (`process_group(0)`) and which `orq-cli` already depends on. Rejected: a new crate (a blueprint change for one module), and `orq-adapter-journal` (it starts no process).
   - The program is the canonical `current_exe()`, read once (fact 2). A failure is a three-line refusal, exit 1. Rejected: `orq` from PATH (another orq could answer), and an environment override for tests (a second way to choose what runs with the person's rights; binary tests use the real `orq` with a fake `shipcraft`).
   - Each child: its own process group, stdin `/dev/null`, stdout and stderr appended to `<folder>/logs/<project>-<id>.log` (`logs` made with mode `0o700`, the log `0o600`), working directory the project's canonical path, and the queue's environment with `GIT_TERMINAL_PROMPT=0` added (replacing an inherited value). A start line and an end line of the adapter's own frame the child's output in the log.
   - `GIT_TERMINAL_PROMPT=0`: a child runs in a background process group of the terminal, so a git credential prompt would stop it (SIGTTIN) and the queue would count it as running with no line. With the variable, git fails instead and the child's log says why. Rejected: a new session per child (`setsid` needs `pre_exec`, which is unsafe, or an unstable API).
5. Facts and plan.
   - Port `QueueFacts::gather(spec, extra) -> QueueFactsRead`: the facts of every readable project and, for each project that cannot be read, its name and its problem. `QueueFactsRead` grows by builders, so a later item adds data (for example the views, for wait lines) without changing the port.
   - The CLI implements it by gathering each project with item 028's `gather_project`, exactly as item 028's `gather_queue` does but without the slot probes (the loop uses no slot state, and a slot probe can make a child's `try_take` see a taken slot for one poll, which spec-05 criterion 15's "exactly once" counts). Then it calls the pure core `queue_facts_of(views)`: the `facts()` of each view that has some, in order, and a problem for each view whose `problem()` is `Some`. That is item 028's `status_view` rule (`unread` when any project has a problem; the facts of the others), kept in the core next to it.
   - `extra` is the listing of held item locks (choice 8), so a `--queue` run of an item that is not in the file counts (item 028's Limits). `orq status` passes no extra ids, so the view can show `can start` for an entry the loop holds back because of an area held by such a run (Limits).
   - The plan is `plan_queue_failing_closed(spec.entries(), spec.projects(), read.facts(), &spec.limits(), started_here, unread)`, with one `StartedHere` per start of this process, alive while its child runs (spec-05 criterion 12: a child counts before its worktree exists). `unread` is `read.unread()` or a failed listing.
   - Rejected: copying the gathering into the core loop (two places for one rule, item 022); a port that returns `ProjectView`s (the core tests would need item 028's fakes for every loop case).
6. The tick, and a failed start.
   - `QUEUE_POLL` = 250 ms of `Clock::sleep` between two looks at the live children, in start order. After each look: when a child ended, or when the sleeps since the last read reach `QUEUE_TICK` = 30 s, the loop reads the file again and, when it is valid, plans. The count restarts at every read, valid or not.
   - So the queue plans at its start, after each child's end (within 250 ms), and at least every 30 s plus the time a plan takes.
   - A start that fails (the spawn returned `Err`, or the project has no path), or a child that cannot be watched, puts the loop in "stopping": it prints one line that ends `this orq queue starts nothing more`, spawns none of the plan's other starts, never reads, gathers, lists or plans again, keeps looking at its live children every 250 ms, and returns a three-line refusal once none is alive. The same holds with `--once`. "Started" in every rule below means `spawn` returned `Ok`.
   - Why stop: the spawn's errors (the log folder, the log, the program, the working directory) are mostly the queue's, not the item's. Going on would mark every Now item "cannot start" in one tick and then exit 0 with "done". A child that cannot be watched may still run before it holds its item lock, so the loop cannot count it, and stops instead of starting around it.
   - Rejected: a new clock port with `now()` for monotonic time (the `Clock` port never gains a method, `WallClock` can jump); one thread per child blocked in `wait` (a channel and threads in the adapter, and no fake clock for the core); skipping a failed item and going on (open decision (d)).
7. No restart. The loop passes every start of the process to the planner, alive or not, so the planner's step 10 gives the item `StartedAlready` (fact 8). Exit 1 of a child is not "try again later" in this process (open decision (a)). The idle line says "that this orq queue has not started already", so it does not claim that `orq status`'s `can start` entries cannot start.
8. The idle exit.
   - After each plan (never while stopping), the loop exits 0 when the file read was valid, no child of this process is alive, the gather had no problem, `ItemLockList::held_items()` worked and listed nothing, and that plan started nothing. It prints one done line that names `orq status <file>`.
   - When all of that holds but the listing is not empty, the loop prints `orq queue: waiting for item locks: <p>/<i>, ...; orq status <F> shows their holders` when that text differs from the last such line it printed. A hand `--queue` run, or a child of a queue that died, then never keeps the queue alive in silence.
   - Port `ItemLockList::held_items()`, implemented by `ItemLockFiles`: each `<folder>/items/<project>-<id>.lock` whose name splits at its last `-` into a valid project and id, probed with item 027's `probe`; the held ones, sorted. `ItemLocks` stays as item 027 froze it (its Limits).
   - A listing that fails counts as an unreadable project: nothing fresh starts and the queue does not end while it fails, with one notice per distinct text while it fails. A project that cannot be read likewise: one notice per distinct line, and no idle exit, because overall work in progress is unknown (item 028 choice 5). Both clear when a later listing or gather works.
   - While the file is not valid, the queue does not exit, even with no child (spec-05: "When the file is valid again, the queue goes on"). A person fixes the file or stops the queue.
9. `--once`. The loop plans once (the first plan, from the spec the CLI read), starts what it can, then only looks at its children until every one has ended, prints one done line and exits 0. It never reads the file again, never gathers again, never lists the item locks again and never plans again. A failed start or watch makes it return the stopping refusal instead (choice 6).
10. The invalid file mid-run.
    - Each plan after the first reads `QueueSpec::file()` of the first read again with the `QueueSource` port. A `QueueRefused` means: no gather, no plan, no start, and the children are left alone.
    - A valid read whose `file()` differs from the first read's (the path now resolves elsewhere, for example through a new symbolic link) is handled the same way, with a refusal of the loop's own: the loop keeps its locks and logs in the first folder, and its children were given the first path.
    - The notice's key is `QueueRefused::content()` when it is `Some`, else the refusal's text (item 024's note). A notice is printed only for a key not seen since the last valid read; a valid read forgets every key. So 10 ticks of one bad content give 1 notice, a second content 1 more, and the first content again none, until a valid read.
    - The notice is four lines: one of the queue's own, then the refusal's three lines.
11. The queue lock.
    - Port `QueueLock::take(since)` and adapter `QueueLockFile`: `<folder>/queue.lock`, an exclusive `flock`, with the holder line `{"v":1,"pid":<pid>,"since":"<timestamp>"}` (keys as serde_json writes them) and a newline, written after the take. The text is kept when the lock is released; nothing empties or removes it. The adapter makes `<folder>` with mode `0o700` when it is missing, as item 026's check does.
    - `queue_loop` takes it before anything else and holds the guard until it returns. A held lock with a holder pid is refused once two takes in a row read the same pid; a held lock with no readable holder is tried again every 50 ms, at most 20 takes. This is item 027 choice 6's rule: it avoids naming the pid of a previous holder whose text is still there.
    - The refusals are three lines; the held one names the pid and since, as item 027's refusal does, guards its `kill` hint, and says the children keep running.
    - `QueueLockTake` is `#[non_exhaustive]`: a later variant (for example a take that meets a reader, as item 027's `Read`) is handled as `Held` with no holder.
12. Signals (choice 10). No handler is installed. Measured: a SIGINT to the queue's group ends the queue and leaves an own-group child running, and a later process takes the queue lock at once (fact 3). The children keep their item locks, so a new `orq queue` waits for them before its idle exit and does not start their items (they are `Running`). The later signal item adds a `QueueEnd` variant (for example `Stopped { signal }`, exit 128 + n) and a stop port through a `QueuePorts` builder, so it changes no signature of this item.
13. Where the code lives. Core: the constants, `ChildRequest`, `ChildExit`, `QueueEnd`, `QueueFactsRead`, `queue_facts_of`, `queue_session_refusal`, the four ports, the lock guard, `QueuePorts` and `queue_loop` with every line it prints. Adapters: `ChildProcesses`, `QueueLockFile`, `ItemLockList for ItemLockFiles`. CLI: the arguments, the `ORQ_SESSION` check, the first read, the program path, the `QueueFacts` wiring over `gather_project` and `queue_facts_of`, and the output.

## Behavior

`<x>` below is a text with its control characters kept. Paths in lines are their `display()` texts with control characters dropped except tab. `tool(e)` is item 028's: for `Failed { what, detail }`, `<what> failed: <detail>`; for `Missing { program }`, `<program> is not installed or not on PATH`; for `Refused(r)`, `r.what()`; for any later variant, `format!("{e:?}")`.

### Pure parts (`orq-core`)

- `ChildRequest::args()`: `run`, `<path>`, `<item>`, `--worktree`, `--queue=<file>`, then each flag as given, as `OsString`s; `<path>` and `<file>` keep their bytes.
- `ChildExit`'s `Display`: `Code(n)` is `exit <n>`, `Signal(n)` is `signal <n>`.
- `QueueEnd::exit_code()`: 0 for `Idle` and `Once`.
- `QueueFactsRead`: `new(facts)` has no problem; `with_problem(p, text)` appends `(p, text)`; `unread()` is true when some problem was added.
- `queue_facts_of(views)`: `QueueFactsRead::new(<view.facts() of each view where it is Some, in order>)`, then `with_problem(view.name(), problem)` for each view, in order, whose `problem()` is `Some(problem)`.
- `queue_session_refusal(marker)`: `Refusal::new("orq", "orq queue does not run inside an agent session that orq started", "<marker> is set, and orq sets it in every agent session it starts; a session must not start the queue or change what it runs", "run orq queue from your own shell, outside every agent session; if this shell is not one, run unset <marker>, then run orq queue again")`.

### `queue_loop` (`orq-core`)

`queue_loop(spec, once, ports, out)`. `F` is `spec.file()`, `D` is `spec.folder()`, `L(p, i)` is `D/logs/<p>-<i>.log`. Each line is one call of `out`, without a newline. `STOP` is the text `this orq queue starts nothing more`.

1. The lock. Up to `QUEUE_LOCK_TRIES` takes of `lock.take(wall.now())`, with `clock.sleep(QUEUE_LOCK_POLL)` between two takes:
   - `Taken(guard)`: kept until `queue_loop` returns; go to step 2.
   - `Held { path, pid: Some(p), since }`: when the previous take was also `Held` with `Some(p)`, or this is the last take: return `Err(Refusal::new("orq", "another orq queue runs on <F> (pid <p>, since <since>)", "one orq queue per queue file; it holds <path>", "wait for it to end, or, if pid <p> is still that orq queue (ps -p <p>), stop it with kill -INT <p> (its children keep running), then run orq queue again"))`; with `since` `None`, the what is `another orq queue runs on <F> (pid <p>)`.
   - `Held { path, pid: None, .. }`, or any later variant, at the last take: `Err(Refusal::new("orq", "another orq queue runs on <F>", "one orq queue per queue file; it holds <path>, whose holder is not written yet or is not a line orq wrote", "wait for it to end, then run orq queue again"))` (a later variant names `D/queue.lock` as `<path>`).
   - `Err(e)`: at once, `Err(Refusal::new("orq", "the queue lock of <F> cannot be taken", "<tool(e)>", "fix what the Why line says (orq keeps its queue lock and its logs in <D>), then run orq queue again"))`.
   Nothing else is read before the lock is taken.
2. The first plan, from `spec` as given (no read). A plan:
   1. `held.held_items()`: `Ok(list)` sets the held list and marks the listing working; `Err(e)` sets it empty, marks the listing failed, and prints `orq queue: item locks cannot be listed: <tool(e)>; nothing fresh starts and this orq queue does not end while they cannot` when that text was not printed since the last listing that worked.
   2. `read = facts.gather(<spec>, <the held list>)`. For each `(p, text)` of `read.problems()`, in order: prints `orq queue: project <p> cannot be read: <text>; nothing fresh starts while it cannot` when that line was not printed since the last gather with no problem. A gather with no problem forgets every printed problem line.
   3. `plan_queue_failing_closed(<spec>.entries(), <spec>.projects(), read.facts(), &<spec>.limits(), <one StartedHere per start so far, in start order, alive while its child is alive>, read.unread() || <the listing failed>)`.
   4. For each of the plan's starts, in order: `path` is the `QueueProject::path()` of the start's project in `<spec>`. `children.spawn(&ChildRequest::new(<project>, <item>, path, F, <spec>.flags(), L(<project>, <item>)))`:
      - `Ok(pid)`: prints `orq queue: started <project> <item> (<kind>), pid <pid>, log <L>`, `<kind>` `fresh` or `resume`; the start is recorded and alive.
      - `Err(e)`, or no path (then `<tool(e)>` is `the queue file gives no path for project <project>`): prints `orq queue: <project> <item> cannot start: <tool(e)>; STOP`; the start is recorded, not alive; the loop is stopping with the refusal `Refusal::new("orq", "orq queue stopped starting items: it could not start <project> <item>", "<tool(e)>", "fix what the Why line says; orq status <F> shows what still runs; then run orq queue again")`; the plan's other starts are not spawned.
3. With `once`: after the first plan, while a child is alive: `clock.sleep(QUEUE_POLL)`, then the look of step 4.1 (stopping on a watch error as there). Then, when stopping, return `Err(<the stopping refusal>)`; else print `orq queue: done (--once): every child this orq queue started has ended` and return `Ok(QueueEnd::Once)`.
4. Without `once`, repeat:
   - When stopping and no child is alive: return `Err(<the stopping refusal>)`.
   - The idle check, right after each plan: when the last read was valid, no child is alive, the last gather had no problem, the last listing worked, and the last plan started nothing:
     - the listing is empty: print `orq queue: done: no child runs, no item lock is held, and nothing in Now can start that this orq queue has not started already; orq status <F> says why the others wait` and return `Ok(QueueEnd::Idle)`;
     - else: print `orq queue: waiting for item locks: <p>/<i>, ...; orq status <F> shows their holders` (the pairs as listed, joined by `, `) when that text differs from the last such line printed.
   - `clock.sleep(QUEUE_POLL)`.
   1. The look: for each alive child, in start order, `children.try_wait(pid)`:
      - `Ok(None)`: still alive.
      - `Ok(Some(exit))`: prints `orq queue: <project> <item> ended with <exit>, pid <pid>, log <L>`; not alive any more.
      - `Err(e)`: prints `orq queue: <project> <item> cannot be watched: <tool(e)>; pid <pid> may still run; STOP`; not alive any more, never looked at again; the loop is stopping (if it was not already) with `Refusal::new("orq", "orq queue stopped starting items: it cannot watch <project> <item> (pid <pid>)", "<tool(e)>", "fix what the Why line says; orq status <F> shows what still runs; then run orq queue again")`.
   2. When not stopping, and a child ended in this look or the sleeps since the last read reach `QUEUE_TICK`: `source.read(F)`.
      - `Ok(new)` with `new.file()` equal to `F`: every notice key is forgotten; `new` replaces the spec; a plan (step 2's plan) is made from it.
      - `Ok(new)` with another `file()` `X`: handled as `Err` with the refusal `Refusal::new("orq", "queue file <F> now resolves to <X>", "this orq queue keeps its locks and logs in <D>", "put <F> back as it was, or stop this orq queue and run orq queue <X>")` and no content (its key is that text).
      - `Err(refused)`: no plan. The key is `refused.content()`'s bytes when `Some`, else the bytes of `refused.refusal().text()`. When the key is not among the keys kept since the last valid read, it is kept and four lines are printed: `orq queue: <F> cannot be used now; nothing new starts until it reads again; children still running: <n>` (`<n>` the alive children), then the refusal's three lines.
      - The sleep count restarts in each case.

`queue_loop` never sends a signal, never calls a write port but `spawn` and the lock's `take`, and calls `facts`, `held` and `source` only as above. The guard is dropped when it returns.

### `ChildProcesses` (`orq-adapter-agent`)

`<prog>` is `program()`. Errors are `Failed { what: "child", detail }`.
- `spawn(r)`:
  1. `<logs>` is `r.log()`'s parent. Create it with mode `0o700` (one level). An error other than `AlreadyExists`: `cannot create <logs>: <io error>`. Then `symlink_metadata(<logs>)` must be a folder, else `<logs> is not a folder`.
  2. `symlink_metadata(r.log())`: a file that is not a regular file (a folder, a link, a FIFO): `cannot open <log>: not a regular file`. Open it with `create(true).append(true)` and mode `0o600`; an error: `cannot open <log>: <io error>`.
  3. Append `orq queue: starting <prog> <args>` and a newline, `<args>` being `r.args()` joined by single spaces (`to_string_lossy`). An error: `cannot write <log>: <io error>`.
  4. Start `<prog>` with `r.args()`, working directory `r.path()`, `process_group(0)`, stdin `/dev/null`, stdout and stderr two clones of the log's handle, the environment unchanged but `GIT_TERMINAL_PROMPT=0` set. An error: append `orq queue: cannot start: <io error>` and a newline to the log (its own error ignored), then `cannot start <prog> in <path>: <io error>`.
  5. Keep the `Child` by its pid; `Ok(pid)`.
- `try_wait(pid)`: a pid it does not keep: `no child with pid <pid>`. `Child::try_wait`: `Ok(None)`: `Ok(None)`. `Ok(Some(status))`: `Code(status.code())`, else `Signal(status.signal())`; append `orq queue: pid <pid> ended with <exit>` and a newline to its log (an error ignored); forget the child; `Ok(Some(exit))`. `Err(e)`: forget the child; `cannot wait for pid <pid>: <io error>`.
- It never signals, kills or waits on a child in its `Drop`.

### `ItemLockList for ItemLockFiles` (`orq-adapter-journal`)

- The folder must be absolute: else item 027's `item lock folder <folder> is not absolute`.
- `read_dir(<folder>/items)`: `NotFound` (also when `<folder>` is missing): `Ok(vec![])`; another error: `Failed { what: "item lock", detail: "cannot list <items>: <io error>" }`. Nothing is created.
- Each entry whose name is UTF-8, ends with `.lock`, and whose stem splits at its last `-` into a project and an id that item 027's rules accept; every other name is skipped. For each, `self.probe(project, id)`: `Ok(Some(state))` with `state.held()`: listed; `Ok(None)` or not held: skipped; `Err(e)`: return `Err(e)`.
- `Ok` with the listed pairs sorted.

### `QueueLockFile` (`orq-adapter-journal`)

`<L>` is `<folder>/queue.lock`. Errors are `Failed { what: "queue lock", detail }`.
1. The folder must be absolute, else `queue lock folder <folder> is not absolute`. Create it with mode `0o700` (one level); an error other than `AlreadyExists`: `cannot create <folder>: <io error>`; then `metadata(<folder>)` must be a folder, else `<folder> is not a folder`.
2. `symlink_metadata(<L>)`: exists and not a regular file: `cannot take <L>: not a regular file`. Open read and write, `create(true)`, no truncate, mode `0o600`; an error: `cannot take <L>: <io error>`; the opened file not a regular file: the same "not a regular file".
3. `try_lock()`: `WouldBlock`: read at most 4097 bytes; `Held { path: <L>, pid, since }`, `pid` and `since` both `Some` only when the text is one line `{...}` and a newline, of at most 4096 bytes, whose JSON object has `v` 1, `pid` from 2 to 2147483647 and a `since` that `Timestamp::parse` reads; else both `None`. Another error: `cannot take <L>: <io error>`.
4. `Ok`: empty the file and write `json!({"v":1,"pid":<this pid>,"since":<since>.to_string()})` and a newline; an error: unlock, `cannot write <L>: <io error>`. `Taken(QueueLockGuard::new(<L>, <unlock and close>))`. The text is kept after the release.

### The command line (`orq-cli`)

- `orq queue <file> [--once]` (choice 2). Usage errors: stderr `orq: usage: orq queue <file> [--once]`, exit 2, nothing else done.
- `ORQ_SESSION` present: `queue_session_refusal(SESSION_MARKER)` on stderr, so exactly `orq refused: orq queue does not run inside an agent session that orq started`, `Why: ORQ_SESSION is set, and orq sets it in every agent session it starts; a session must not start the queue or change what it runs`, `Next: run orq queue from your own shell, outside every agent session; if this shell is not one, run unset ORQ_SESSION, then run orq queue again`; nothing on stdout; exit 1; nothing read or created.
- `QueueFile::new().read(Path::new(<file>))`: `Err(refused)`: `refused.refusal()` on stderr, nothing on stdout, exit 1.
- The program: `std::env::current_exe()` then `std::fs::canonicalize`; an error: `orq refused: orq queue cannot find its own program`, `Why: <io error>`, `Next: run orq queue through the full path of the orq program, then report the detail if it fails again`; exit 1.
- `queue_loop(&spec, once, &QueuePorts::new(&QueueFile::new(), &<facts>, &ItemLockFiles::new(&spec.folder()), &QueueLockFile::new(&spec.folder()), &ChildProcesses::new(<program>), &SystemClock, &SystemClock), <out>)`, where `<facts>` implements `QueueFacts`: `queue_facts_of(<the views of item 028's gather_queue project part for (spec, extra)>)`, that is `gather_project` per project exactly as item 028's `gather_queue` calls it, with the extra ids, and no slot probe. `<out>` writes the line and a newline to stdout under its lock and flushes; errors are ignored. `Ok(end)`: exit `end.exit_code()`. `Err(refusal)`: stderr, exit 1.
- No signal handler is installed.
- spec-04 gains: `` `orq queue <file> [--once]` pulls from Now within the queue file's limits: it starts each item it can as `orq run <project> <id> --worktree --queue=<file>` plus the file's run flags, in its own process group, with its output appended to `<file>.orq/logs/<project>-<id>.log`, prints one line when it starts a child and one when the child ends, plans again when a child ends and every 30 s, never starts one item twice, and exits 0 when no child runs, no item lock is held and nothing can start; `--once` plans once and waits for its children. It refuses to run when `ORQ_SESSION` is set or when another `orq queue` holds `<file>.orq/queue.lock`, and exits 1 when a start fails, once its other children ended. Until a later item, a signal ends it at once and its children keep running (item 030). `` The `--queue` line gains: "A relative `<file>` is resolved from the working directory as the kernel resolves `..`; `orq queue` always passes an absolute path (item 030)."
- spec-05 gains three notes. After "`orq queue` refuses to run when `ORQ_SESSION` is set, and every agent session gets that variable": "The review session that `shipcraft pr` starts is exempt until a live check shows that Shipcraft passes its environment on: orq does not start it (item 030, item 029 choice 5)." After "it says why that one waits": "Until a later item, only `orq status <file>` says it; the queue's done line names that command (item 030)." Its open question on a closed terminal gains "Children survive it (item 030, fact 5); `orq queue` itself should run in a terminal that stays open, or under `nohup` or `tmux`."

### Limits and open points for later items (not tested here)

- Live check: one, tiny, by the orchestrating session after the merge: the first real use with paid agents, one Now item of this repository, `orq queue <file> --once`. The review session's environment is open decision (b).
- Between `spawn` and the child's item-lock take, a SIGKILLed queue leaves a child that no listing sees; a new queue may start the item again, and item 027's lock refuses one of the two (exit 1), with item 012's run lock behind it. Spec-05 criterion 13 closes this in a later item (031 or 032), through a `QueuePorts` builder and, if needed, a `ChildRequest` builder; this item's signatures stay.
- Item 028's run lock window (its open decision (b)): the loop gathers at every plan. A child that resumes a worktree left by a signal takes its item lock and then its run lock; a gather that probed its item lock just before and its run lock exactly during that `acquire` makes the child refuse once. Choice 7 then leaves that item until the next `orq queue`. The window is one system call wide and opens only at a plan; the retry item item 028 proposes closes it. This item does not wait for it (open decision (f)).
- The view and the loop: the loop passes the held item locks as extra ids and `orq status` does not, so the view can show `can start` for an entry the loop holds back because of an area held by a `--queue` run of an item that is not in the file. The view also passes no `started_here`, so it shows `can start` for an item this queue ran and will not run again; the idle line says so.
- A project folder that disappears makes item 024 refuse the whole file. The queue then handles it as an invalid file: nothing starts in any project, its children are kept, one notice per content, and no idle exit. So this item does not need item 028's reader mode that keeps a missing project (its open decision (d)).
- A child that waits on a slot or its notice (item 026) is counted as alive; its log shows why. The queue does not read logs, so it does not show such a wait: a deviation from item 026's and item 028's Limits, left to a later item.
- A project renamed in the file while its child ran (same path, new name) is a new project to step 10, so a resumable item of it can start again in the same process. Its item lock path changes with the name, so only item 012's run lock stops a second live run. A person who renames a project stops the queue first.
- The idle exit waits for item locks held by `--queue` runs that are not this queue's children; the queue plans every 30 s meanwhile and says once which locks it waits for. A hand run without `--queue` holds no item lock and does not keep the queue alive.
- A project that cannot be read, or an item lock listing that fails, keeps the queue alive with no fresh start (choice 8). A project that stays unreadable keeps it alive until a person fixes the project or the file, or stops the queue.
- The tick is 30 s of sleeps plus the time plans take, not 30 s of wall time.
- The log and lock paths are checked before they are opened; a swap between the check and the open is followed (as items 027 and 028 say for their files). A FIFO put at the log path in that window can make a spawn wait.
- Logs grow: each run of an item appends. Nothing rotates or removes them; a person may delete a log no child writes. A full disk under `<file>.orq/logs` can make a child's own output fail mid-run, where a hand run wrote to a terminal.
- An end line can come up to 250 ms after the child's exit. Ends found in one look are printed in start order.
- `current_exe()` is read once: a rebuilt binary at the same path runs in children started afterwards (the path is the same file name).
- The queue's environment goes to every child, the person's `GH_*` and `SHIPCRAFT_*` variables included, as for an `orq run` typed in the same shell, plus `GIT_TERMINAL_PROMPT=0`. Another program that opens the terminal from a child's process group (an ssh passphrase prompt) still stops it (SIGTTIN); the queue then shows it as running, and if the queue dies, the kernel sends that orphaned group SIGHUP and SIGCONT. Not measured.
- A closed terminal: children survive (fact 5); whether `orq queue` itself does is not measured, and the later signal item decides what it prints on SIGHUP. Until then, `kill -TERM` and SIGHUP act as SIGINT does: the queue ends at once.
- A queue that dies leaves zombies of ended children to `launchd` (`init`), which reaps them.
- Removing `<file>.orq` while a queue runs voids its queue lock and its children's item locks (they stay on unlinked files); a second `orq queue` can then take fresh ones, and only item 012's run lock still stops a second run of one item. The first queue's next spawn fails (stopping).
- Two queue files can list one project. Each file has its own queue lock, item locks and slots, so BR-1's limits do not hold across files; their children meet only at the worktree and item 012's run lock.
- A project path or queue file path that is not UTF-8 reaches the child as bytes, and the child's `std::env::args()` panics on it; such a child ends with an end line and its log shows the panic.
- Review round 1 added a rule (e1f7cf3, squashed into 254745e, shipped in v0.7.0): a held item lock of a project the file does not name makes that project unreadable, so the plan fails closed and nothing fresh starts while the lock is held, even when its holder is this queue's own child.
- Since item 032 a stopped queue leaves its children running, so stopping the queue before a rename is not enough: wait until no item lock of the old name is held.

## Frozen interface

```rust
// orq-core: new module `queue_loop.rs`; `lib.rs` gains `mod queue_loop;` and
// `pub use queue_loop::*;` right after item 028's `pub use status::*;`.
use crate::{
    Clock, ProjectFacts, ProjectView, QueueSource, QueueSpec, Refusal, Timestamp, ToolError,
    WallClock,
};
use std::ffi::OsString;
use std::fmt;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The queue plans at least this often with no other event (spec-05).
pub const QUEUE_TICK: Duration = Duration::from_secs(30);
/// The sleep between two looks at the children (item 030).
pub const QUEUE_POLL: Duration = Duration::from_millis(250);
/// The sleep between two takes of the queue lock (item 030).
pub const QUEUE_LOCK_POLL: Duration = Duration::from_millis(50);
/// The most takes of the queue lock before a refusal (item 030).
pub const QUEUE_LOCK_TRIES: u32 = 20;

/// What the queue asks its `Children` port to start (item 030). `new` never gains an
/// argument; a later field comes as a `with_<field>(self, ..) -> Self` builder, and
/// `args()` changes only when that builder is called.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChildRequest { /* private: project, item, path, file, flags, log */ }
impl ChildRequest {
    pub fn new(
        project: &str,
        item: &str,
        path: &Path,
        file: &Path,
        flags: &[String],
        log: &Path,
    ) -> ChildRequest;
    pub fn project(&self) -> &str;
    pub fn item(&self) -> &str;
    pub fn path(&self) -> &Path;
    pub fn file(&self) -> &Path;
    pub fn flags(&self) -> &[String];
    pub fn log(&self) -> &Path;
    /// `run <path> <item> --worktree --queue=<file>`, then the flags.
    pub fn args(&self) -> Vec<OsString>;
}

/// How a child ended (item 030).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ChildExit {
    Code(i32),
    Signal(i32),
}
/// `exit <n>` or `signal <n>`.
impl fmt::Display for ChildExit { /* Behavior */ }

/// How `queue_loop` ended without a refusal (item 030). A later item adds variants
/// (for example `Stopped { signal }`, exit 128 + n).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum QueueEnd {
    Idle,
    Once,
}
impl QueueEnd {
    /// 0 for `Idle` and `Once`.
    pub fn exit_code(&self) -> u8;
}

/// Port: the queue's children (item 030). Never gains a required method.
pub trait Children {
    /// Starts the child in its own process group; its pid.
    fn spawn(&self, request: &ChildRequest) -> Result<u32, ToolError>;
    /// `Ok(Some(exit))` once the child ended (it is reaped then); never waits.
    fn try_wait(&self, pid: u32) -> Result<Option<ChildExit>, ToolError>;
}

/// What one gather of a queue file's projects found (item 030). Later data comes as
/// `with_<x>` builders; `new` never gains an argument.
#[derive(Debug, Clone, PartialEq)]
pub struct QueueFactsRead { /* private: facts, problems */ }
impl QueueFactsRead {
    pub fn new(facts: Vec<ProjectFacts>) -> Self;
    /// A project that cannot be read, and why.
    pub fn with_problem(self, project: &str, problem: &str) -> Self;
    pub fn facts(&self) -> &[ProjectFacts];
    /// `(project, problem)`, in the order added.
    pub fn problems(&self) -> &[(String, String)];
    /// Some project cannot be read.
    pub fn unread(&self) -> bool;
}

/// Item 028's `status_view` rule: the facts of each view that has some, and each problem.
pub fn queue_facts_of(views: &[ProjectView]) -> QueueFactsRead;

/// `orq queue`'s refusal when `marker` is set (item 030).
pub fn queue_session_refusal(marker: &str) -> Refusal;

/// Port: the facts of a queue file's projects, as `orq status` gathers them (item 030).
/// Never gains a required method.
pub trait QueueFacts {
    /// `extra`: `(project, id)` pairs to gather besides the file's entries.
    fn gather(&self, spec: &QueueSpec, extra: &[(String, String)]) -> QueueFactsRead;
}

/// Port: the item locks held now (item 030). Never gains a required method.
pub trait ItemLockList {
    /// `(project, id)` of each held item lock, sorted.
    fn held_items(&self) -> Result<Vec<(String, String)>, ToolError>;
}

/// The queue lock, held until this guard is dropped (item 030).
pub struct QueueLockGuard { /* private: path, release */ }
impl QueueLockGuard {
    pub fn new(path: &Path, release: Box<dyn FnOnce() + Send>) -> QueueLockGuard;
    pub fn path(&self) -> &Path;
}
impl Drop for QueueLockGuard { /* runs `release` once */ }
impl fmt::Debug for QueueLockGuard { /* the path */ }

/// What one take of the queue lock found (item 030).
#[derive(Debug)]
#[non_exhaustive]
pub enum QueueLockTake {
    Taken(QueueLockGuard),
    /// `pid` and `since` from the holder line, both `Some` or both `None`.
    Held {
        path: PathBuf,
        pid: Option<u32>,
        since: Option<Timestamp>,
    },
}

/// Port: the queue lock `<file>.orq/queue.lock` (item 030). Never gains a required method.
pub trait QueueLock {
    fn take(&self, since: Timestamp) -> Result<QueueLockTake, ToolError>;
}

/// The ports `queue_loop` uses (item 030). `new` never gains an argument; a later port
/// comes as an optional `with_<port>(self, &'a dyn <Port>) -> Self` builder, and the loop
/// behaves as in this item without it.
pub struct QueuePorts<'a> { /* private */ }
impl<'a> QueuePorts<'a> {
    pub fn new(
        source: &'a dyn QueueSource,
        facts: &'a dyn QueueFacts,
        held: &'a dyn ItemLockList,
        lock: &'a dyn QueueLock,
        children: &'a dyn Children,
        clock: &'a dyn Clock,
        wall: &'a dyn WallClock,
    ) -> Self;
}

/// `orq queue`'s loop (item 030): `Ok(end)` for `end.exit_code()`, `Err` for a three-line
/// refusal and exit 1.
pub fn queue_loop(
    spec: &QueueSpec,
    once: bool,
    ports: &QueuePorts<'_>,
    out: &mut dyn FnMut(&str),
) -> Result<QueueEnd, Refusal>;

// orq-adapter-agent: new module `children.rs`; `lib.rs` gains `mod children;` and
// `pub use children::ChildProcesses;` at its end.
pub struct ChildProcesses { /* private: program, the children by pid */ }
impl ChildProcesses {
    /// Holds it; starts nothing. `program`: the orq program, absolute.
    pub fn new(program: &Path) -> ChildProcesses;
    pub fn program(&self) -> &Path;
}
impl orq_core::Children for ChildProcesses { /* Behavior */ }

// orq-adapter-journal: new module `queue_lock.rs`; `lib.rs` gains `mod queue_lock;` and
// `pub use queue_lock::QueueLockFile;` at its end.
pub struct QueueLockFile { /* private: folder */ }
impl QueueLockFile {
    /// Holds it; touches nothing. `folder`: `QueueSpec::folder()`, absolute.
    pub fn new(folder: &Path) -> QueueLockFile;
    pub fn folder(&self) -> &Path;
}
impl orq_core::QueueLock for QueueLockFile { /* Behavior */ }
// At the end of `item_locks.rs`:
impl orq_core::ItemLockList for ItemLockFiles { /* Behavior */ }

// orq-cli (private): a new command `orq queue <file> [--once]`; a `QueueFacts` over item
// 028's `gather_project` (as `gather_queue` calls it, without slot probes) and
// `queue_facts_of`.
```

Every other public item keeps its signature and behavior. The PR names ADR-004.

The RED's stubs: the constants, `ChildRequest::new` and its getters, `QueueFactsRead` in full, `QueueLockGuard` (with its `Drop` and `Debug`), `QueueLockTake`, the ports and `QueuePorts::new` in full; `ChildRequest::args` returns an empty `Vec`; `ChildExit`'s `Display` writes `stub`; `QueueEnd::exit_code` returns 0; `queue_facts_of` returns `QueueFactsRead::new(vec![])` after `let _ = views;`; `queue_session_refusal` returns `Refusal::new("orq", "stub", "stub", "stub")`; `queue_loop` returns `Err(Refusal::new("orq", "stub", "stub", "stub"))` after `let _ = (spec, once, out);` and reading each port field once. `ChildProcesses::new` and `program`, `QueueLockFile::new` and `folder` in full; `spawn`, `try_wait` and `take` return `Err(Failed { what: <"child" or "queue lock">, detail: "stub" })`; `held_items` returns `Err(Failed { what: "item lock", detail: "stub" })`. Unused arguments take a leading `_`. Fact 9 compiled exactly these, but `queue_facts_of`.

## Acceptance criteria (countable)

### In `orq-core` (`crates/orq-core/tests/queue_loop.rs`)

Fixtures, with `use orq_core::*;`:
- `T0` = `Timestamp::from_unix_millis(1796565787120)` (it displays as `2026-12-06T14:03:07.120Z`). `F` = `/q/q.toml`, `D` = `/q/q.toml.orq`, `P1` = `/w/p1`, `P2` = `/w/p2`, `P3` = `/w/p3`. `L(p, i)` = `D/logs/<p>-<i>.log`.
- `pj(name, path)` = `QueueProject::new(name, 2).with_path(path)`. `now(p, i)`, `next(p, i)`, `later(p, i)` = `QueueEntry::new(p, i, QueueList::Now)` and likewise. `spec(entries, projects, limits)` = `QueueSpec::new(F, entries, projects, limits, &["--pack"])`.
- `d(i, area)` = `ItemFacts::new(i).with_areas(Areas::named(&[area]))`. `pf(p, items)` = `ProjectFacts::new(p)` with each item. `fr(list)` = `QueueFactsRead::new(list)`. Rows `s(..)` and `e(..)` as `queue_plan.rs` builds them.
- A virtual time `now` in ms, shared by the fakes, starting at 0. A log of strings, shared by the fakes. Both are `Arc<Mutex<..>>`, so the lock's release closure is `Send`.
- `FakeClock`: `sleep(d)` logs `sleep <ms>`, adds `d` to `now`, and panics when `now` passes 3 600 000. `FakeWall`: `now()` is `T0`. Every fake counts its calls and panics `too many calls` past 200 000 in all.
- `FakeLock`: `take(since)` logs `take <since>` and returns the next scripted answer; once the script is used up, `Taken(QueueLockGuard::new(D/queue.lock, <a release that logs release>))`.
- `FakeHeld`: `held_items()` logs `held@<now>` and returns a scripted function of `now`, default `Ok(vec![])`.
- `FakeFacts`: `gather(spec, extra)` logs `gather@<now> <extra as p/i joined by ,>`, with `-` for an empty `extra`, and returns a scripted function of `now`, default `fr(vec![])`.
- `FakeSource`: `read(file)` logs `read@<now> <file>` and returns a scripted function of `now`, default `Ok(<the case's spec>)`.
- `FakeChildren`: `spawn(r)` logs `spawn@<now> <project> <item>`, keeps `r`, and returns a scripted `Err` for that item, else `Ok(<100 + the number of successful spawns so far>)` (101, 102, ...). `try_wait(pid)` returns, for the item spawned with that pid, its scripted answer once `now` reaches its scripted end time (`Ok(Some(exit))` or `Err`), else `Ok(None)`. It panics `looked at twice` when called for a pid after it gave `Some` or `Err`, `looked twice without a sleep` when called twice for one pid at the same `now`, and `no such pid` for a pid it never returned.
- `run(spec, once)` = `queue_loop(&spec, once, &QueuePorts::new(&source, &facts, &held, &lock, &children, &clock, &wall), &mut |l| lines.push(l.to_owned()))`. `times(kind)` = the `<now>` of each log line that starts with `<kind>@`.
- `start(p, i, k, pid)` = `orq queue: started <p> <i> (<k>), pid <pid>, log <L(p, i)>`; `end(p, i, x, pid)` = `orq queue: <p> <i> ended with <x>, pid <pid>, log <L(p, i)>`; `IDLE` = `orq queue: done: no child runs, no item lock is held, and nothing in Now can start that this orq queue has not started already; orq status /q/q.toml says why the others wait`; `ONCE` = `orq queue: done (--once): every child this orq queue started has ended`; `bad(n)` = `orq queue: /q/q.toml cannot be used now; nothing new starts until it reads again; children still running: <n>`; `NEXT` = `Next: fix what the Why line says; orq status /q/q.toml shows what still runs; then run orq queue again`.
- `S3` = `spec([now(p1, 901), now(p1, 902), now(p1, 903)], [pj(p1, P1)], QueueLimits::new(2, 2, 1))` with facts `fr([pf(p1, [d(901, a), d(902, b), d(903, c)])])` by default.

1. The pure parts. `ChildRequest::new("p1", "901", P1, F, &["--pack".into(), "--ci-cap=3".into()], &L(p1, 901))`: its `args()` are exactly `run`, `/w/p1`, `901`, `--worktree`, `--queue=/q/q.toml`, `--pack`, `--ci-cap=3`, and each getter returns what was given. With no flags, the first five only. `ChildExit::Code(0)`, `Code(1)` and `Signal(9)` display as `exit 0`, `exit 1` and `signal 9`. `QueueEnd::Idle.exit_code()` and `QueueEnd::Once.exit_code()` are 0. `fr(vec![pf(p1, [])]).with_problem("p2", "x")`: `facts()` is `[pf(p1, [])]`, `problems()` is `[("p2", "x")]`, `unread()` is true; `fr(vec![])`'s `unread()` is false. `queue_session_refusal("ORQ_SESSION").text()` is exactly `orq refused: orq queue does not run inside an agent session that orq started`, `Why: ORQ_SESSION is set, and orq sets it in every agent session it starts; a session must not start the queue or change what it runs`, `Next: run orq queue from your own shell, outside every agent session; if this shell is not one, run unset ORQ_SESSION, then run orq queue again`.
2. Nothing in Now (spec-05 criterion 2). `spec([next(p1, 901), later(p2, 951)], [pj(p1, P1), pj(p2, P2)], QueueLimits::new(2, 2, 1))`, facts `fr([pf(p1, [d(901, a)]), pf(p2, [d(951, x)])])`. `run(.., false)` is `Ok(QueueEnd::Idle)`; `lines` is exactly `[IDLE]`; the log is exactly `take 2026-12-06T14:03:07.120Z`, `held@0`, `gather@0 -`, `release`. With `once` true: `Ok(QueueEnd::Once)`, `lines` is exactly `[ONCE]`, and the log has no `sleep`.
3. The queue lock. Each bullet uses `S3`; each refused `run` returns `Err(r)` whose `r.text()` is exactly the three lines given, and its log has no `held`, `gather`, `read` or `spawn` line:
   - answers `Held { path: D/queue.lock, pid: Some(4242), since: Some(T0) }` twice: `orq refused: another orq queue runs on /q/q.toml (pid 4242, since 2026-12-06T14:03:07.120Z)`, `Why: one orq queue per queue file; it holds /q/q.toml.orq/queue.lock`, `Next: wait for it to end, or, if pid 4242 is still that orq queue (ps -p 4242), stop it with kill -INT 4242 (its children keep running), then run orq queue again`; 2 `take` lines and 1 `sleep 50`;
   - answers with pids `Some(4242)`, `Some(4343)`, `Some(4343)` (each with `since` `Some(T0)`): the same lines with 4343; 3 `take` lines and 2 `sleep 50`;
   - 20 answers `Held { path: D/queue.lock, pid: None, since: None }`: `orq refused: another orq queue runs on /q/q.toml`, `Why: one orq queue per queue file; it holds /q/q.toml.orq/queue.lock, whose holder is not written yet or is not a line orq wrote`, `Next: wait for it to end, then run orq queue again`; 20 `take` lines and 19 `sleep 50`;
   - the answer `Err(Failed { what: "queue lock", detail: "cannot create /q/q.toml.orq: denied" })`: `orq refused: the queue lock of /q/q.toml cannot be taken`, `Why: queue lock failed: cannot create /q/q.toml.orq: denied`, `Next: fix what the Why line says (orq keeps its queue lock and its logs in /q/q.toml.orq), then run orq queue again`; 1 `take` line;
   - answers `Held { .., pid: None, since: None }`, then the default `Taken`, with criterion 2's spec: `Ok(QueueEnd::Idle)`, `lines` `[IDLE]`, 2 `take` lines, then `held@50`.
4. spec-05 criterion 1. `S3` with `QueueLimits::new(4, 2, 1)`. Facts: before 10 000, the default; from 10 000 to 19 999, `fr([pf(p1, [d(901, a), d(902, b).with_worktree().with_item_lock().with_recorded_areas(Areas::named(&["b"])), d(903, c)])])`; from 20 000, the default. Ends: `901` at 10 000 `Ok(Some(Code(0)))`, `902` at 20 000 `Code(0)`, `903` at 25 000 `Code(1)`. `run(.., false)` is `Ok(QueueEnd::Idle)`, and:
   - `lines` is exactly `start(p1, 901, fresh, 101)`, `start(p1, 902, fresh, 102)`, `end(p1, 901, exit 0, 101)`, `start(p1, 903, fresh, 103)`, `end(p1, 902, exit 0, 102)`, `end(p1, 903, exit 1, 103)`, `IDLE`;
   - the kept requests are exactly `ChildRequest::new("p1", <i>, P1, F, &["--pack".into()], &L(p1, <i>))` for `901`, `902`, `903`, in that order;
   - `times(gather)` is `[0, 10000, 20000, 25000]`, `times(read)` is `[10000, 20000, 25000]` and every `read` line names `/q/q.toml`; every `sleep` line is `sleep 250`.
5. spec-05 criterion 3. `spec([now(p1, 901), now(p2, 951), now(p1, 902), now(p2, 952)], [pj(p1, P1), pj(p2, P2)], QueueLimits::new(2, 2, 1))`, facts `fr([pf(p1, [d(901, a), d(902, b)]), pf(p2, [d(951, x), d(952, y)])])`. Ends: `901` at 40 000, `951` at 41 000, `902` and `952` at 50 000, all `Code(0)`. `lines` is exactly `start(p1, 901, fresh, 101)`, `start(p2, 951, fresh, 102)`, `end(p1, 901, exit 0, 101)`, `start(p1, 902, fresh, 103)`, `end(p2, 951, exit 0, 102)`, `start(p2, 952, fresh, 104)`, `end(p1, 902, exit 0, 103)`, `end(p2, 952, exit 0, 104)`, `IDLE`; between any two lines, at most 2 children are started and not ended; `times(gather)` is `[0, 30000, 40000, 41000, 50000]`.
6. spec-05 criterion 12, and the tick. `S3` with the default facts at every time (no child ever shows a worktree or a lock). Ends: `901` at 100 000, `902` at 140 000, `903` at 150 000, all `Code(0)`. `lines` is exactly `start(p1, 901, fresh, 101)`, `start(p1, 902, fresh, 102)`, `end(p1, 901, exit 0, 101)`, `start(p1, 903, fresh, 103)`, `end(p1, 902, exit 0, 102)`, `end(p1, 903, exit 0, 103)`, `IDLE`. `times(spawn)` is `[0, 0, 100000]`; `times(gather)` is exactly `[0, 30000, 60000, 90000, 100000, 130000, 140000, 150000]`; the log has 600 `sleep 250` lines and no other `sleep`.
7. No restart, a failed start, and a child that cannot be watched (choice 6).
   - `spec([now(p1, 901), now(p1, 902), now(p1, 903)], [QueueProject::new("p1", 3).with_path(P1)], QueueLimits::new(3, 2, 1))`, facts `fr([pf(p1, [d(901, a), d(902, b), d(903, c)])])` at every time; `spawn` of `902` answers `Err(Failed { what: "child", detail: "cannot start /bin/orq: denied" })`; `901` ends at 5 000 `Code(1)`. `run(.., false)` is `Err(r)`, and `lines` is exactly `start(p1, 901, fresh, 101)`, `orq queue: p1 902 cannot start: child failed: cannot start /bin/orq: denied; this orq queue starts nothing more`, `end(p1, 901, exit 1, 101)`. `r.text()` is exactly `orq refused: orq queue stopped starting items: it could not start p1 902`, `Why: child failed: cannot start /bin/orq: denied`, `NEXT`. The log's `spawn` lines are exactly those of `901` and `902`; `times(gather)` is `[0]`; it has no `read` line, one `held` line, and ends with `release`.
   - `S3`, default facts, no failed spawn. Ends: `901` at 5 000 `Code(1)`; `902`'s answer at 8 000 is `Err(Failed { what: "child", detail: "cannot wait for pid 102: x" })`; `903` (started at 5 000, once `901` no longer counts) at 9 000 `Code(0)`. `run(.., false)` is `Err(r)`; `lines` is exactly `start(p1, 901, fresh, 101)`, `start(p1, 902, fresh, 102)`, `end(p1, 901, exit 1, 101)`, `start(p1, 903, fresh, 103)`, `orq queue: p1 902 cannot be watched: child failed: cannot wait for pid 102: x; pid 102 may still run; this orq queue starts nothing more`, `end(p1, 903, exit 0, 103)`. `r.text()` is exactly `orq refused: orq queue stopped starting items: it cannot watch p1 902 (pid 102)`, `Why: child failed: cannot wait for pid 102: x`, `NEXT`. `times(gather)` is `[0, 5000]` (no restart of `901` at 5 000, no plan after 8 000); the log has exactly one `spawn` line per item, and `try_wait` is never called for 102 after 8 000 (the fake panics otherwise).
8. The idle exit waits for item locks and a listing that works (choice 8). `spec([now(p1, 901)], [pj(p1, P1)], QueueLimits::new(2, 2, 1))`. `held_items()`: before 30 000, `Err(Failed { what: "item lock", detail: "cannot list /q/q.toml.orq/items: denied" })`; from 30 000 to 59 999, `Ok([("p1", "950")])`; from 60 000, `Ok([])`. Facts: before 60 000, `fr([pf(p1, [d(901, a), d(950, a).with_item_lock().with_recorded_areas(Areas::named(&["a"]))])])`; from 60 000, `fr([pf(p1, [d(901, a)])])`. `901` ends at 61 000 `Code(0)`. `run(.., false)` is `Ok(QueueEnd::Idle)`; `lines` is exactly `orq queue: item locks cannot be listed: item lock failed: cannot list /q/q.toml.orq/items: denied; nothing fresh starts and this orq queue does not end while they cannot`, `orq queue: waiting for item locks: p1/950; orq status /q/q.toml shows their holders`, `start(p1, 901, fresh, 101)`, `end(p1, 901, exit 0, 101)`, `IDLE`. The `gather` lines are exactly `gather@0 -`, `gather@30000 p1/950`, `gather@60000 -`, `gather@61000 -`; `times(read)` is `[30000, 60000, 61000]`; `times(spawn)` is `[60000]` (at 0 the failed listing blocks the fresh start, at 30 000 the area).
9. `--once`. `S3`, default facts; ends `901` at 10 000 `Code(0)`, `902` at 20 000 `Code(1)`; facts from 10 000 on would let `903` start. `run(.., true)` is `Ok(QueueEnd::Once)`; `lines` is exactly `start(p1, 901, fresh, 101)`, `start(p1, 902, fresh, 102)`, `end(p1, 901, exit 0, 101)`, `end(p1, 902, exit 1, 102)`, `ONCE`; the log has exactly one `held`, one `gather`, two `spawn` lines, no `read` line, and 80 `sleep 250` lines. With `spawn` of `901` answering `Err(Failed { what: "child", detail: "boom" })`: `run(.., true)` is `Err(r)` with `r.text()` exactly `orq refused: orq queue stopped starting items: it could not start p1 901`, `Why: child failed: boom`, `NEXT`; `lines` is exactly `orq queue: p1 901 cannot start: child failed: boom; this orq queue starts nothing more`; the log has one `spawn` line and no `sleep`.
10. spec-05 criterion 20.
    - `S3`, default facts. Ends: `901` and `902` at 400 000, `903` at 420 000, all `Code(0)`. `R1` = `Refusal::new("orq", "queue file /q/q.toml is not valid", "r1", "n")`, `R2` the same with `r2`, `R3` = `Refusal::new("orq", "queue file /q/q.toml cannot be read", "r3", "n")`. Reads: from 30 000 to 300 000, `Err(QueueRefused::new(R1, Some(b"x")))`; at 330 000 `Err(QueueRefused::new(R2, Some(b"y")))`; at 360 000 `Err(QueueRefused::new(R1, Some(b"x")))`; at 390 000 and 400 000 `Ok(S3)`; at 420 000 and 450 000 `Err(QueueRefused::new(R3, None))`; from 480 000 `Ok(S3)`. `run(.., false)` is `Ok(QueueEnd::Idle)`; `lines` is exactly `start(p1, 901, fresh, 101)`, `start(p1, 902, fresh, 102)`, `bad(2)`, R1's three lines, `bad(2)`, R2's three lines, `end(p1, 901, exit 0, 101)`, `end(p1, 902, exit 0, 102)`, `start(p1, 903, fresh, 103)`, `end(p1, 903, exit 0, 103)`, `bad(0)`, R3's three lines, `IDLE`; `times(read)` is every 30 000 from 30 000 to 390 000 (13 reads), then `400000`, `420000`, `450000` and `480000`; `times(gather)` is `[0, 390000, 400000, 480000]`; `times(spawn)` is `[0, 0, 400000]`: over the 10 bad reads from 30 000 to 300 000, 0 spawns and both children still alive.
    - `S1` = `spec([now(p1, 901)], [pj(p1, P1)], QueueLimits::new(2, 2, 1))`, default facts `fr([pf(p1, [d(901, a)])])`; `901` ends at 1 000 `Code(0)`. Reads: at 1 000, `Ok(QueueSpec::new(Path::new("/q/other.toml"), <S1's entries>, <S1's projects>, QueueLimits::new(2, 2, 1), &["--pack"]))`; from 2 000, `Ok(S1)`. `run(S1, false)` is `Ok(QueueEnd::Idle)`; `lines` is exactly `start(p1, 901, fresh, 101)`, `end(p1, 901, exit 0, 101)`, `bad(0)`, `orq refused: queue file /q/q.toml now resolves to /q/other.toml`, `Why: this orq queue keeps its locks and logs in /q/q.toml.orq`, `Next: put /q/q.toml back as it was, or stop this orq queue and run orq queue /q/other.toml`, `IDLE`; `times(read)` is `[1000, 31000]` and `times(gather)` is `[0, 31000]`.
11. A project that cannot be read (item 028 choice 5; choice 8). `spec([now(p1, 901), now(p2, 951)], [pj(p1, P1), pj(p2, P2), pj(p3, P3)], QueueLimits::new(2, 2, 1))`. `G` = `[pf(p1, [d(901, a)]), pf(p2, [d(951, x).with_worktree().with_recorded_areas(Areas::named(&["x"])).with_rows(&[s(951, Green, 1, T0), e(951, Green, 1, T0, Interrupted)])])]`. Facts: before 2 000, `fr(G).with_problem("p3", "git rev-parse failed: x")`; from 2 000, `fr(G)`. Ends: `951` at 1 000, `901` at 32 000, both `Code(0)`. `run(.., false)` is `Ok(QueueEnd::Idle)`; `lines` is exactly `orq queue: project p3 cannot be read: git rev-parse failed: x; nothing fresh starts while it cannot`, `start(p2, 951, resume, 101)`, `end(p2, 951, exit 0, 101)`, `start(p1, 901, fresh, 102)`, `end(p1, 901, exit 0, 102)`, `IDLE`. `times(gather)` is `[0, 1000, 31000, 32000]` (no exit at 1 000 while `p3` cannot be read, and no second notice); `times(spawn)` is `[0, 31000]`.

### In `orq-adapter-agent` (`crates/orq-adapter-agent/tests/children.rs`)

Fixtures: `C` is a new folder of the case under `CARGO_TARGET_TMPDIR`, canonicalized and removed at the end. `P` = `C/p1` (created), `F` = `C/q.toml` (never created), `D` = `C/q.toml.orq` (created by the test), `LOGS` = `D/logs`, `LOG` = `LOGS/p1-901.log`. `r` = `ChildRequest::new("p1", "901", &P, &F, &["--pack".into()], &LOG)`. `fake(name, body)` writes `C/bin/<name>` with `fs::write` and mode `0o755`: `#!/bin/sh`, then `d=<C, single-quoted>`, then `body`. `wait(f)` polls `f` every 50 ms and panics after 30 s. `x` = `ChildProcesses::new(&C/bin/fake-orq)` with `fake("fake-orq", ..)` = `printf '%s\n' "$@" > "$d/args"`, `pwd -P > "$d/cwd"`, `ps -o pgid= -p $$ | tr -d ' ' > "$d/pgid"`, `if [ /dev/fd/0 -ef /dev/null ]; then echo null; else echo other; fi > "$d/stdin"`, `printf '%s' "${GIT_TERMINAL_PROMPT-unset}" > "$d/gtp"`, `echo $$ > "$d/pid.tmp"`, `mv "$d/pid.tmp" "$d/pid"`, `echo to-stdout`, `echo to-stderr >&2`, then a loop that waits while `$d/go` is missing, every 0.05 s, at most 600 times (else `exit 98`), then `exit 3`. The test runs with `GIT_TERMINAL_PROMPT` as the test process has it. A `Drop` guard, which also runs on panic, sends SIGKILL to the process group of each pid `spawn` returned for which `try_wait` never returned `Some`, while `ps -o pgid= -p <pid>` prints that pid.

12. Spawn, group, stdin, log. `x.program()` is `C/bin/fake-orq`. `x.spawn(&r)` is `Ok(n)`. After `wait(C/pid exists)`: `C/pid` holds `n`; `C/pgid` holds `n`; `C/args` is exactly the lines `run`, `<P>`, `901`, `--worktree`, `--queue=<F>`, `--pack`; `C/cwd` is `<P>`; `C/stdin` is `null`; `C/gtp` is `0`. `x.try_wait(n)` is `Ok(None)`. The test creates `C/go`; `wait(x.try_wait(n) is not Ok(None))` ends with `Ok(Some(ChildExit::Code(3)))`. `LOG` is exactly `orq queue: starting <C>/bin/fake-orq run <P> 901 --worktree --queue=<F> --pack\n`, `to-stdout\n`, `to-stderr\n` and `orq queue: pid <n> ended with exit 3\n`; `LOG`'s mode `& 0o777` is `0o600` and `LOGS`'s is `0o700`. `x.try_wait(n)` is then `Err(Failed { what: "child", detail: "no child with pid <n>" })`. A second `x.spawn(&r)` (`C/go` exists, so it ends at once) and its `wait` give `Code(3)`, and `LOG` then starts with the whole first text and has exactly 2 lines that start with `orq queue: starting `.
13. Failures and signals.
    - `ChildProcesses::new(&C/bin/term)`, `fake("term", "kill -TERM $$")`: `spawn` `Ok(n)`, then `wait` gives `Ok(Some(ChildExit::Signal(15)))`, and `LOG`'s last line is `orq queue: pid <n> ended with signal 15`.
    - `ChildProcesses::new(&C/bin/missing)` (no such file): `spawn(&r)` is `Err(Failed { what: "child", detail })` with `detail` starting `cannot start <C>/bin/missing in <P>: `, and `LOG`'s last line starts `orq queue: cannot start: `.
    - With `LOG` a folder made by the test: `x.spawn(&r)` is `Err(Failed { what: "child", detail: "cannot open <LOG>: not a regular file" })` and `C/pid` does not exist. With `LOG` a symbolic link to `C/elsewhere` (missing): the same `Err`, and `C/elsewhere` does not exist.
    - With `LOGS` a regular file made by the test: `Err(Failed { what: "child", detail: "<LOGS> is not a folder" })`.
    - `x.try_wait(1)` on a new `x`: `Err(Failed { what: "child", detail: "no child with pid 1" })`.

### In `orq-adapter-journal` (`crates/orq-adapter-journal/tests/item_lock_list.rs`)

Fixtures: `C` as above; `D` = `C/q.toml.orq`; `T0` as above; `hold(path)` as item 028's (opens for read and write, no create, `try_lock()` must be `Ok`, returns the `File`).

14. The held item locks. `ItemLockFiles::new(&D).held_items()` is `Ok([])` with `D` missing, and `D` does not exist afterwards; with `D/items` an empty folder, `Ok([])`. Another `ItemLockFiles::new(&D)` takes `("p1", "901", Areas::named(&["a"]), T0)` and `("my-proj", "77", Areas::whole(), T0)` and keeps both guards, and takes `("p1", "902", Areas::whole(), T0)` and drops it. The test writes `D/items/bad.lock`, `D/items/p1-903.txt`, `D/items/P1-904.lock` and `D/items/p1-.lock` and keeps `hold` on each. `held_items()` is exactly `Ok([("my-proj", "77"), ("p1", "901")])`. After both guards drop: `Ok([])`. With `D/items/p1-905.lock` a folder: `Err(Failed { what: "item lock", detail: "cannot read <D>/items/p1-905.lock: not a regular file" })`. `ItemLockFiles::new(Path::new("rel")).held_items()` is `Err(Failed { what: "item lock", detail: "item lock folder rel is not absolute" })`.

### In `orq-adapter-journal` (`crates/orq-adapter-journal/tests/queue_lock.rs`)

Fixtures as criterion 14; `L` = `D/queue.lock`; `P` = `std::process::id()`; `T1` = `T0` plus 1000 ms.

15. The queue lock file. With `D` missing, `QueueLockFile::new(&D).take(T0)` is `Ok(Taken(g))` with `g.path()` `L`; `D` is a folder whose mode `& 0o777` is `0o700`; `L` is one line and a newline, whose JSON is exactly the object `{"v":1,"pid":<P>,"since":"2026-12-06T14:03:07.120Z"}`. While `g` is kept, another `QueueLockFile::new(&D).take(T1)` is `Ok(Held { path: L, pid: Some(P), since: Some(T0) })` and `L` is unchanged. After `g` drops, `L` is unchanged, `hold(L)` succeeds and the test drops that handle at once; then a take is `Taken` again with `since` `T1` in `L`. With `L` = `garbage` and `hold(L)` kept: `Held { path: L, pid: None, since: None }`; with `L` = `{"v":2,"pid":4242,"since":"2026-12-06T14:03:07.120Z"}` and a newline, held: the same. With `L` a folder: `Err(Failed { what: "queue lock", detail: "cannot take <L>: not a regular file" })`. With `D` a regular file: `Err(Failed { what: "queue lock", detail: "<D> is not a folder" })`. `QueueLockFile::new(Path::new("rel")).take(T0)` is `Err(Failed { what: "queue lock", detail: "queue lock folder rel is not absolute" })`.

### In `orq-cli` (`crates/orq-cli/tests/queue.rs`)

Fixtures: `Case` from `fixtures/run_support.rs`. `R` = the case root (canonical). `P1` = `R/p1`, made with `init_at`. `project(items)` writes in `P1` `.shipcraft.toml` (`fixtures/shipcraft.toml`), `.shipcraft/briefs/red.md` and `green.md` (`fixtures/brief-red.md`, `brief-green.md`), `README.md` = `teh word\n`, and for each `(id, area)` `docs/items/item-<id>-w.md` = `# Item <id>: w\n\nArea: <area>\n`, then `git add --all` and `git commit -m baseline`. `Q` = `R/queues/q.toml`, `D` = `R/queues/q.toml.orq`, `LOG(i)` = `D/logs/p1-<i>.log`. `queue(now)` writes `Q` = `[projects.p1]\npath = <json string of P1>\n[queue]\nnow = [<"p1 <id>" for each>]\n`. `R/queues`, `R/tmp` and `R/hold` are created by the test. Whenever a case rewrites `Q` while a queue runs, it writes `R/queues/q.tmp` and renames it over `Q`.
- `R/bin/shipcraft` is written with `fs::write` and mode `0o755`: `#!/bin/sh`, `d=<R, single-quoted>`, `n=$(basename "$PWD")`, `echo $$ > "$d/hold/$n.pid.tmp"`, `mv "$d/hold/$n.pid.tmp" "$d/hold/$n.pid"`, a `trap` for each of `INT`, `TERM` and `HUP` that appends `<SIG> $n` to `$d/signals`, then a loop that waits while `$d/hold/$n.hold` exists, every 0.05 s, at most 600 times (else `exit 98`), then `exit 97`.
- `R/bin/gh`, `R/bin/codex` and `R/bin/claude` are written the same way: `#!/bin/sh`, `echo "$0 $*" >> '<R>/calls'`, `exit 97`. At the end of every case of this file, `R/calls` does not exist (0 calls; spec-05 criterion 28).
- `orq(args)`: `clean_command(BIN, R/queues)` with `PATH` = `R/bin:R/tools:/usr/bin:/bin`, `TMPDIR` = `R/tmp`, `ORQ_SESSION` removed and the `GH_*`, `GITHUB_*` variables `run_queue.rs` removes removed, and `queue` then `args`.
- `spawned(args, tag)`: `orq(args)` with `process_group(0)` (the queue leads its own group, as in a terminal), stdout to the new file `R/out-<tag>` and stderr to `R/err-<tag>`, started, kept in a guard. The guard's `Drop`, which also runs on panic, sends SIGKILL to the process group of the queue and of each pid of a start line in `R/out-<tag>`, each only while `ps -o pgid= -p <pid>` prints that pid, then waits for the queue. The fakes run in their child's group, so they go with it.
- `until(what, f)`: polls `f` every 50 ms; panics with `what`, the case's `R/out-*` and `R/err-*` after 30 s, or at once when the spawned queue has exited and `f` is still false.
- `lines(tag)`: `R/out-<tag>` split at `\n`, with its final newline removed. `alive(pid)`: `/bin/kill -s 0 -- <pid>` exits 0. `EXE` = `CARGO_BIN_EXE_orq`, canonicalized. `IDLE(Q)` = `orq queue: done: no child runs, no item lock is held, and nothing in Now can start that this orq queue has not started already; orq status <Q> says why the others wait`. `ONCE` as in the core fixtures. `<X>` in a text is `X.display()`.

16. Usage. Each of `queue` with no argument, `queue a b`, `queue --bogus <Q>` and `queue <Q> -o` exits 2 with empty stdout and stderr exactly `orq: usage: orq queue <file> [--once]\n`. With `queue([])` (and `project([])`), `queue <Q> --once --once` exits 0 with empty stderr and stdout exactly `ONCE` and a newline. `orq frobnicate` still exits 2 with stderr `orq: usage: orq run <project> <item> [--dry-run] | orq --version\n` (a control).
17. spec-05 criterion 27, first half. `project([("901", "a")])`, `queue(["901"])`. With `ORQ_SESSION=x` and with `ORQ_SESSION=` (empty), each of `queue <Q>`, `queue <Q> --once` and `queue <R>/queues/none.toml` exits 1, stdout is empty, and stderr is exactly `orq refused: orq queue does not run inside an agent session that orq started\nWhy: ORQ_SESSION is set, and orq sets it in every agent session it starts; a session must not start the queue or change what it runs\nNext: run orq queue from your own shell, outside every agent session; if this shell is not one, run unset ORQ_SESSION, then run orq queue again\n`. `D` does not exist afterwards and `R/hold` is empty.
18. spec-05 criterion 19. `project([("901", "a")])`; `Q` = `queue(["901"])` followed by `[limits]\nsessions = 3\n`. `queue <Q>` exits 1, stdout is empty, stderr is exactly `format!("{}\n", QueueFile::new().read(&Q).unwrap_err().refusal())`, `D` does not exist, and `R/hold` is empty (0 children). The same for `queue <R>/queues/none.toml`, which does not exist.
19. spec-05 criterion 26. `project([("901", "a")])`. A queue file `P1/q.toml` listing `p1` with path `.`, and one at `<P1>.orq/q.toml` (folder made by the test) listing `p1` with the path of `P1`, both with Now `p1 901`: `queue <file>` exits 1, stdout is empty, stderr is exactly `QueueFile`'s refusal of that file and a newline, `<file>.orq` does not exist, and `R/hold` is empty.
20. spec-05 criterion 24, first half. `project([])`; `queue([])`. The test creates `D/items` and writes `D/items/p1-950.lock` = `{"v":1,"pid":4242,"project":"p1","id":"950","areas":"*","since":"2026-12-06T14:03:07.120Z"}` and a newline, and keeps `hold` on it. `q = spawned([<Q>], "1")`; `until` `lines("1")` is exactly `orq queue: waiting for item locks: p1/950; orq status <Q> shows their holders` (the first plan ran, and the queue waits for the held item lock, choice 8). `<N>` is `q`'s pid and `<S>` the `since` of `D/queue.lock`'s JSON, whose `pid` is `<N>`. Then `orq([<Q>])` and `orq([<Q>, "--once"])`, each with `output()`: exit 1, empty stdout, stderr exactly `orq refused: another orq queue runs on <Q> (pid <N>, since <S>)\nWhy: one orq queue per queue file; it holds <D>/queue.lock\nNext: wait for it to end, or, if pid <N> is still that orq queue (ps -p <N>), stop it with kill -INT <N> (its children keep running), then run orq queue again\n`. `q` still runs, and `lines("1")` is still exactly that one line.
21. The wiring: extra ids and an unreadable project (choice 5). Each bullet runs `orq([<Q>, "--once"])` with `output()`.
    - `project([("901", "a")])`, `queue(["901"])`. The test creates `D/items` and writes `D/items/p1-950.lock` = `{"v":1,"pid":4242,"project":"p1","id":"950","areas":"a","since":"2026-12-06T14:03:07.120Z"}` and a newline, and keeps `hold` on it. Exit 0, empty stderr, stdout exactly `ONCE` and a newline; `D/logs` does not exist and `R/hold` is empty (901 waits: area `a` is held by 950, which is not in the file).
    - `project([("901", "a")])`; `R/p2` is a plain folder made with `create_dir`; `Q` = `[projects.p1]\npath = <json string of P1>\n[projects.p2]\npath = <json string of R/p2>\n[queue]\nnow = ["p1 901"]\n`. Exit 0, empty stderr; stdout is exactly two lines: the first starts with `orq queue: project p2 cannot be read: git rev-parse failed: ` and ends with `; nothing fresh starts while it cannot`, the second is `ONCE`. `D/logs` does not exist, `R/hold` is empty, and `R/p2` holds no file or folder.
22. Real children, no restart, logs (spec-05 criterion 2's exit 0 with a child). `project([("901", "a")])`, `queue(["901"])`, no hold file. `spawned([<Q>], "1")` exits within 30 s with code 0 and an empty `R/err-1`, and `lines("1")` is exactly `orq queue: started p1 901 (fresh), pid <N>, log <LOG(901)>`, `orq queue: p1 901 ended with exit 1, pid <N>, log <LOG(901)>`, `IDLE(Q)`, with the same `<N>` twice. `R/hold/item-901.pid` exists (the fake ran in the child's worktree). `LOG(901)`'s first line is `orq queue: starting <EXE> run <P1> 901 --worktree --queue=<Q>` and its last line `orq queue: pid <N> ended with exit 1`; its mode `& 0o777` is `0o600`, and `D/logs`'s is `0o700`. `D/items/p1-901.lock` exists, and `hold` on it succeeds; the test drops that handle at once, before the next step. `spawned([<Q>], "2")` gives the same three lines in `lines("2")` with its own `<N2>`, and `LOG(901)` then starts with the whole first text and has exactly 2 lines that start with `orq queue: starting `.
23. Two blocking children, the file made invalid, and a Ctrl-C (spec-05 criteria 1 and 20 with real processes; choice 10). `project([("901", "a"), ("902", "b"), ("903", "c")])`, `queue(["901", "902", "903"])`; the test creates `R/hold/item-901.hold`, `item-902.hold` and `item-903.hold`. `q = spawned([<Q>], "1")`. `until` `R/hold/item-901.pid` and `R/hold/item-902.pid` exist. Then `lines("1")` is exactly `orq queue: started p1 901 (fresh), pid <N1>, log <LOG(901)>` and `orq queue: started p1 902 (fresh), pid <N2>, log <LOG(902)>`.
    - The test writes `[queue\n` to `R/queues/q.tmp`, renames it over `Q`, and removes `R/hold/item-901.hold`. `until` `lines("1")` has 7 lines and one of them is the end line `orq queue: p1 901 ended with exit 1, pid <N1>, log <LOG(901)>`. Then the first two are the start lines above, and the other five are that end line and the notice: `orq queue: <Q> cannot be used now; nothing new starts until it reads again; children still running: <k>` followed at once by the three lines of `QueueFile::new().read(&Q).unwrap_err().refusal()`. Normally the end line comes first and `<k>` is 1; when a 30 s tick read the bad file before `901` ended, the notice comes first and `<k>` is 2. Either order passes; nothing else does. `alive(<N2>)` and `alive(<the pid in R/hold/item-902.pid>)` are true; `R/hold/item-903.pid` does not exist.
    - The test sends SIGINT to `q`'s process group, `/bin/kill -s INT -- -<q's pid>`, as a terminal's Ctrl-C does, and waits up to 30 s for `q` to end; its status's `signal()` is `Some(2)`. Then `alive(<N2>)` and `alive(<the 902 fake's pid>)` are still true, `R/signals` does not exist, and `lines("1")` still has those 7 lines. The test removes `R/hold/item-902.hold`; within 30 s `alive(<N2>)` is false. `R/hold/item-903.pid` still does not exist.

Every binary case removes `ORQ_SESSION` (item 029's test hygiene) except where criterion 17 sets it. Every wait polls every 50 ms with a 30 s deadline and fails at once when the process it waits on has exited. No case sleeps for a fixed time. Every process a case starts is killed by its guard if it still runs at the end.

### Locked cases the change could affect

None changes, and none is expected to fail:
- `run_dry_run.rs`, `short_flags.rs` and other usage asserts: `USAGE` does not change, and no locked case runs `orq queue` (fact 10);
- `run_session_marker.rs`, `run_item_lock.rs`, `run_queue.rs` and every case with a fake `shipcraft`: `orq run` does not change;
- `item_lock_files.rs`, `run_item_lock.rs`: `ItemLockFiles` only gains a trait impl; `take` and `probe` do not change;
- `queue_plan.rs`, `queue_spec.rs`, `slotted.rs`, item 028's `status_view.rs` and `status.rs`: no planner, reader, slot or view behavior changes; a split of `gather_queue` keeps `orq status`'s output;
- `orq-arch`'s `every_crate_follows_the_blueprint`: no crate or dependency changes (fact 9);
- `crates/orq-adapter-item-files/tests/item_areas.rs`'s `real_items_load_and_item_023_declares_item_files_while_old_fixtures_hold_whole`: this file loads (`Area: cli, queue`, fact 12).

## Expected size

23 criteria, one test case each: 23 new cases. If the RED splits criteria 3, 7, 10, 13, 21 and 23 into two cases each, at most 29, within the 36 this item allows, and no changed case (572 locked cases at 833de63, plus item 028's). No criterion is a control that passes before the GREEN; criterion 16's last check is a control inside a failing case. Budget per criterion:
- criteria 1 to 11 (`orq-core`): 1 each, at most 2 each for criteria 3, 7 and 10 (at most 14);
- criteria 12 and 13 (children): 1 each, at most 2 for criterion 13 (at most 3);
- criteria 14 and 15 (item lock list, queue lock): 1 each (2);
- criteria 16 to 23 (`orq queue`): 1 each, at most 2 each for criteria 21 and 23 (at most 10).

That is at most 29 cases. The core criteria run on a fake clock in milliseconds. The binary criteria run the real `orq` with real git; criteria 20, 22 and 23 start real processes and wait on files, a few seconds in all. If the RED cannot cover a criterion within its budget, it stops before `shipcraft red` and reports.
