# Item 032: `orq queue` stops on a signal and leaves its children running, and a restarted queue adopts them (0.2 Flow)

Area: cli, queue

On SIGINT, SIGTERM or SIGHUP, `orq queue` starts nothing more and sends no signal to its children. It prints one line for each child that keeps running, with its pid and log, then exits with 128 + n. A second signal ends it at once. A queue started under `nohup` keeps ignoring SIGHUP. A queue started later counts the children that still run through their item locks and worktrees, as item 030 already does. This item pins that, end to end, for a queue killed with SIGKILL after a spawn, for a queue and its children killed between the RED commit and the GREEN, for a run killed during a session whose group lives on, and for a Now item moved to Later while its child runs.

Status: draft by Claude for the RED, revised after four reviews (contract, testability, interface, failure), and re-validated against main at 1a530ff once items 031 and 035 merged. Victor delegated the delivery of the 0.2 items autonomously. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: no split. 16 criteria, 16 to 22 cases, within the 24 the task allows. Two cases stay free for open decision (b).
- choice 2: a new core port `QueueStop`, a new optional builder `QueuePorts::with_stop` and a new variant `QueueEnd::Stopped { signal }` (item 030's additive rules: its Frozen interface named this variant). Without the builder, `queue_loop` is items 030's and 031's.
- choice 3: the CLI installs `signal-hook` flags (already a dependency of `orq-cli`) right before `queue_loop`. The loop polls them; there is no self-pipe and no thread. A second signal exits at once with 128 + its number, through `signal-hook`'s conditional shutdown (fact 4).
- choice 4: on the stop, the loop looks once more at its children, prints item 030's end line for each one that ended, one `keeps running` line for each one that did not, and one `stopped by` line, all on stdout, then returns `Stopped`. The CLI exits `128 + n`. The queue never calls `kill`.
- choice 5: the loop checks for a stop before each take of the queue lock, right after the item-lock listing and the gather return, before and after each fetch of item 031, before each spawn, at the top of each loop turn and after each sleep. A stop wins over item 030's "stopping" refusal.
- choice 6: the spawn gap is accepted in this item, not closed. A restarted queue sees a child once the child holds its item lock. With item 035, a fresh child runs three read-only git commands before that, about 20 ms (fact 1, a proxy). In that window a second child can start. Item 027's item lock then refuses one of the two before any worktree, journal row or session (fact 2). This is a deviation from spec-05 criterion 13's "0 duplicate children" for that window only. Item 030's Limits and item 035's doc both expected this item to close the gap, so the closing option is open decision (b), with two cases of budget kept free for it.
- choice 7: adoption needs no new state. Item 030's loop already lists held item locks and gathers worktrees, and item 022's planner counts them. This item pins it with real processes (criteria 13 to 16, controls).
- choice 8: SIGHUP is handled like SIGINT, except under `nohup`. Before it registers its handlers, `orq queue` runs `/bin/sh -c 'kill -HUP $$'`. When that exits 0, SIGHUP was inherited as ignored, and the queue registers only SIGINT and SIGTERM. So `nohup orq queue` still runs past a closed terminal (facts 5 and 14).
- choice 9: one locked case changes in place, under its own name: item 030's `two_children_survive_invalid_file_and_queue_group_interrupt_without_starting_third` in `crates/orq-cli/tests/queue.rs`. It pins the interim behavior that item 030's choice 10 announced would change (death by signal 2 and no line after the SIGINT). The file's import of `ExitStatusExt`, which only that case's `signal()` used, goes with it (criterion 12). Item 007's choice 14 is the precedent. "Additive only" holds for the interface; this one test changes (open decision (e)).
- choice 10: criteria 13 to 16 are controls that pass before the GREEN: main's `orq queue` already does what spec-05 criteria 13, 14, 18 and 22 ask (facts 3, 7, 8 and 9). This item pins them with real processes. Criterion 7 is a control too: a stop port that never stops leaves item 030's loop as it is.
- choice 11: every new binary case of this item records each fake `shipcraft` and `gh` call and checks that none merges anything (spec-05 criterion 28, ADR-009), as the task scopes it. The other spec-05 binary files are not audited again here (Limits).
- choice 12: the code lives in `queue_loop.rs` and `orq-cli`'s `main.rs`. No adapter, no new crate, no new dependency, no `Cargo.toml`, `Cargo.lock` or blueprint change.
- choice 13: spec-05's open question on Ctrl-C is settled as spec-05 already says: only new starts stop, and no signal is forwarded. Its question on the merge wait after a reboot is not settled here: it stays with the inbox spec. The hands-off proposals pending Victor's approval keep their rules: #17 (no retry of an item in one process: item 030 choice 7), #20 (one failed start stops every later start: item 030 choice 6) and #21 (`GIT_TERMINAL_PROMPT=0` on each child: item 030 choice 4). A stop keeps their start rules. It changes one exit: a queue that stopped starting after a failed start (#20) and then gets a signal exits 128 + n instead of 1 with the stopping refusal (open decision (i)).
- choice 14: the RED runs a plain `shipcraft red`, not `--fix`. v0.7.0 shipped item 030's signal behavior on purpose (item 030 choice 10, and spec-04's line "Until a later item, a signal ends it at once"). This item adds the planned feature and fixes no defect.

Open decisions for Victor, raised in the PR:
- (a) choice 8, SIGHUP under `nohup`. Taken: the `/bin/sh` probe, so `nohup` keeps working and `kill -HUP` without `nohup` gets the lines and 129. Its cost is one `sh` process at each start. Not taken:
  - always handle SIGHUP: `nohup orq queue` would then stop on a closed terminal (fact 4);
  - leave SIGHUP unhandled: a closed terminal or `kill -HUP` ends the queue with no lines and no 129, and spec-05 names SIGHUP;
  - handle SIGHUP only when stdout is a terminal: a queue with redirected stdout and no `nohup` would die on a hangup by the default action, and criterion 9's queue writes to a file;
  - read the disposition with `sigaction`: needs `unsafe`, which the workspace forbids, or a new dependency.
- (b) choice 6, the spawn gap. The way to close it, if Victor wants it now: `ChildProcesses::spawn` takes `File::try_lock()` (safe `std`, an exclusive `flock`) on the log it already opens, before it spawns. The child shares that open file as its stdout and stderr, so the lock lives as long as the child, past a SIGKILL of the queue (fact 13). A restarted queue then counts a held log as a running child of its item, with no marker, no grace time and no pid rule.
  - Costs: it changes the `Children` adapter and the CLI's gather (against choice 12). The probe of a held log needs the same reader rule as item 027's probe. Every process that inherits the log's descriptor keeps the lock: `git`, `shipcraft` and the agents get pipes, and the notify program gets `/dev/null`. One more criterion: a SIGKILL of the queue with the child held before its item lock, then a new queue that starts 0 children.
  - Rejected: a pending-spawn marker under `<file>.orq`. It needs a stale rule, a grace time and pid-reuse rules, and the log lock does the same job without them.
- (c) choice 3: a second signal ends the queue at once, without the keep-running lines. A gather or an item 031 fetch that hangs (item 031's open decision (b)) delays the first signal's stop until it returns; the second signal is the way out (criterion 11).
- (d) choice 4: the queue exits with code 128 + n, as `orq run` does (item 008). The alternative was to print the lines and then die by the same signal again, which a calling shell also shows as 128 + n and which tells a shell loop that the program was interrupted. It was not taken: `orq run` exits with a code, and spec-05 and the criteria say "exits 130".
- (e) choice 9: the changed locked case. Its other checks stay: two children start, the invalid file prints one notice, no signal reaches a child, and the third item never starts.
- (f) item 035's open decision (d), the fresh item's areas in `gather_project`, is not taken here. It is an area rule, not a signal or a restart, and it changes item 028's view. It stays open for a later item.
- (g) the Area line is `cli, queue`, as the task fixed it, though the core module `queue_loop.rs` changes too (as item 030's open decision (g)).
- (h) choice 11: spec-05 criterion 28 says "across every binary case of this spec". This item audits its own binary cases. Whether the spec closing review audits the binary files of items 024 to 031 again is Victor's call.
- (i) choice 5: a stop wins over item 030's stopping refusal. After a failed start (hands-off #20, pending), a signal makes the queue exit 128 + n, not 1 with the three-line refusal; the failed-start line was already printed (criterion 4). The alternative, keeping the refusal and exit 1 after a failed start, would hide that the person stopped the queue. Victor confirms it with #20.

The file is `docs/items/item-032-signals-crash-restart.md`, so the branch is `item/032-signals-crash-restart`.

Sources. From spec-05 (the queue, limits and area lock, 0.2 Flow): its signal bullet ("On SIGINT, SIGTERM or SIGHUP, the queue stops starting items and does not signal its children. It prints one line for each child that keeps running, with its pid and log, then exits with 128 + n. A queue started later counts those children through their item locks and worktrees."), its criteria 13, 14, 18 (end to end), 22, 23 and 28, and its open questions on Ctrl-C, on a closed terminal and on the merge wait after a reboot. Also the 0.2 slicing row for item 032, which is not in the repository ("Signals, crash and restart. Signals stop starts and leave children alive; keep-running lines; 128 + n. Measure whether children survive a closed terminal on macOS before the RED. Adoption after a queue SIGKILL, the spawn gap, the RED/GREEN kill, the resume rule end to end, Now to Later with a live child, and no merge in any fake call. Criteria 13, 14, 18 (end to end), 22, 23 and 28. Depends on 030, 031"). Also from:
- spec-04: exit codes and three-line refusals;
- ADR-001 (code owns timers), ADR-004 (ports and adapters) and ADR-009 (orq never merges);
- item 008: `orq run`'s signals, `watch_signals`, `WATCHED`, `signal_name` and its exit 128 + n;
- item 012: the run lock, whose text a signal or a SIGKILL leaves;
- item 013: the resume, which picks the phase from facts;
- item 017: `--worktree`;
- item 025 and item 026: slots, and a slot whose recorded group lives;
- item 027: the item lock, taken before anything else of a `--queue` run, and its held refusal;
- item 030: `queue_loop`, its steps and lines, `QueueEnd`, `QueuePorts`, the fixtures of `queue_loop.rs` and `queue.rs`, its choice 10 and its Limits;
- item 031 (merged, PR 46, with its two review rounds): its interface, its loop's steps 2a and 3a and their lines, and its Limits line for item 032;
- item 035 (merged, PR 44): its run lock retry, which a resume after a SIGKILL meets, and its three git commands before the item lock.

Items 001 to 031, 034 and 035 are merged on main at 1a530ff (item 030 is PR 42, item 035 PR 44, item 031 PR 46). This item builds on item 031's merged interface (`QueuePorts::with_base_fetch`, `BaseFetch`, `BaseState`, `QueueFactsRead::with_base`, `BASE_BRANCH`, steps 2a and 3a and their lines), which matches the draft this item was first written on. Its Frozen interface was compiled as the RED's stubs against 1a530ff (fact 11).

Today a Ctrl-C ends `orq queue` at once, with no line. Its children run on in their own process groups, but the person sees nothing about them, and the exit is a death by signal 2, not `orq run`'s 128 + n. Restarts after a crash already work through item locks, worktrees and the resume rule, but no test runs them with a real queue, real children and fake agents.

## Discovery card

- Problem:
  - A person who presses Ctrl-C on `orq queue` does not know which items still run, where their logs are, or whether a new queue will start them again.
  - A queue that dies (SIGKILL, a crash, a closed laptop lid followed by a kill) leaves children and worktrees. A new queue must not start the same work twice, and must resume what the resume rule allows (spec-05 criteria 13 and 14).
  - Spec-05 asks whether children survive a closed terminal on macOS; item 030 measured it without job control only.
- Success signal, with the real binary, real git, real locks and fake `shipcraft`, `codex`, `claude` and `gh`:
  - with two blocking children, a Ctrl-C to the queue's process group makes it print two `keeps running` lines and a `stopped by SIGINT` line, and exit 130; both children and their fakes keep running and record no signal; a new `orq queue <Q> --once` starts nothing;
  - a queue under `nohup` ignores SIGHUP and still stops on SIGINT;
  - a queue killed with SIGKILL while its child waits at `git worktree add`: a new queue starts nothing and says it waits for the item lock `p1/901`; the child then makes exactly one worktree;
  - a queue and its child killed with SIGKILL after the RED commit: a new `orq queue <Q> --once` resumes the item, and the branch ends with exactly one RED commit and one GREEN commit;
  - no fake `gh` or `shipcraft` call merges anything.
- Out of this item:
  - closing the spawn gap (open decision (b));
  - a timeout for a hung gather or fetch (item 031's open decision (b));
  - resuming the merge wait after a reboot (the inbox spec);
  - a daemon, `launchd` or `tmux` setup;
  - item 035's open decision (d).
- Process:
  - Item 035 is merged. Before the RED, the orchestrating session measures fact 1 again on main (the spawn to the item lock's text, with item 035's three git commands) and writes the numbers into fact 1 and choice 6.
  - The RED writes five new test files and changes one locked case:
    - `crates/orq-core/tests/queue_stop.rs` (criteria 1 to 7);
    - `crates/orq-cli/tests/queue_signals.rs` (criteria 8 to 11);
    - `crates/orq-cli/tests/queue_restart.rs` (criteria 13 and 14);
    - `crates/orq-cli/tests/queue_resume.rs` (criterion 15);
    - `crates/orq-cli/tests/queue_slots.rs` (criterion 16);
    - in place: `crates/orq-cli/tests/queue.rs`'s case for item 030's criterion 23 (criterion 12 here).
    The four `orq-cli` files reach the shared fixtures as `report.rs` does: `#[path = "fixtures/run_support.rs"] #[allow(dead_code)] mod support;`.
  - Stubs, in `crates/orq-core/src/queue_loop.rs`: the trait `QueueStop` in full; the variant `QueueEnd::Stopped { signal: i32 }` in full, with `exit_code` returning 0 for it; a field `stop: Option<&'a dyn QueueStop>` in `QueuePorts`, set to `None` by `new`, and `with_stop` in full; `queue_loop` reads `ports.stop` once (`let _ = ports.stop;`) and is otherwise unchanged.
  - The RED changes nothing in `orq-cli/src`. Before the GREEN, `orq queue` installs no handler, so criteria 8 to 12 fail (death by signal, no lines), and criteria 1 to 6 fail (the stub). Criteria 7, 13, 14, 15 and 16 are controls that pass before the GREEN (facts 3, 7, 8 and 9; criterion 7 by the stub).
  - The RED changes no `Cargo.toml`, `Cargo.lock` or `architecture/blueprint.toml`. It runs a plain `shipcraft red` (choice 14). orq runs `shipcraft red` and commits `test: RED for item 032`, or the RED commits the tests, the stubs and the lock together.
  - The GREEN edits spec-04's and spec-05's lines (Behavior, "Docs").

## Measured for this item

Checked on 2026-12-07 and 2026-12-08 (UTC) on macOS (Darwin 27.2.0, 16 cores) with rustc and cargo 1.99.1, git 2.54.0, python 3, perl and zsh. The runs used `orq` built from 127258e into a scratch target folder. 127258e is a commit of item 035's branch; its tracked files differ from main's a5dc2d2 only in `CHANGELOG.md`, `version.txt` and `.release-please-manifest.json` (the 0.7.0 release), so every code fact held for main at a5dc2d2. The runs used throwaway repositories under the scratch folder with `GIT_CONFIG_GLOBAL=/dev/null` and `GIT_CONFIG_NOSYSTEM=1`, fakes written as the criteria below write them, a scratch crate on `signal-hook` 0.4.6, a scratch Rust program, and a scratch copy of the tracked files (`git archive`). All were deleted afterwards. Nothing ran in the real checkout but reads and a build into the scratch target folder. No real agent, `gh` or `shipcraft` ran.

Items 035 and 031 merged after these runs. On 2026-12-08 the facts were re-read against main at 1a530ff (line numbers below are 1a530ff's), not re-run, except facts 11 and 12, which were redone there. Facts 1, 3, 7, 8 and 9 ran without items 031 and 035: the criteria's projects (`Case::init_at`) have no `origin` remote, so item 031's queue makes no fetch for them, and item 035 adds only read-only git commands before a fresh child's item lock.

1. The spawn gap. A python driver started `orq run <P1> 901 --worktree --queue=<Q>` as `ChildProcesses` does (its own process group, stdin `/dev/null`), then read `<Q>.orq/items/p1-901.lock`'s text, without any lock, until it named the child's pid. Without item 035, from the spawn's return to that text, over 40 runs: median 1.9 ms, 90th percentile 2.2 ms, maximum 9.0 ms. Under 32 busy loops on 16 cores: median 4.6 ms, 90th percentile 7.3 ms, maximum 10.0 ms.
   - Item 035 adds three read-only git commands (`symbolic-ref`, `show-ref`, `cat-file`) before the item lock (its Limits). As a proxy, those three commands, run one after the other from python in an empty repository, took median 20.9 ms, 90th percentile 21.8 ms, maximum 24.2 ms over 40 runs. So the window is about 20 to 35 ms with item 035. This is not a measure of item 035's code; it is measured again before the RED (Process).
   - A first driver that probed with `flock(LOCK_SH | LOCK_NB)` instead saw outliers of 59, 60 and 296 ms. Its own shared lock made the child's take meet a reader, and item 027's `take` then sleeps `ITEM_LOCK_POLL` (50 ms) and tries again (`crates/orq-adapter-journal/src/item_locks.rs` 199 to 211, `item_lock.rs` 124). Item 027's `probe`, which the queue's listing and gather (and `orq status`) use, takes the same shared lock (`item_locks.rs` 263). So a restarted queue's own probes can push a fresh child's take back by 50 ms per collision.
   - A new `orq queue <Q> --once` printed its first start line 59 to 83 ms after its exec (median 71 ms, 20 runs). But a queue that already retries the queue lock reaches its listing right after its next `take` succeeds, within 50 ms of the old queue's death. Such a queue can probe inside the window. Timing does not make the gap rare on that path; item 027's refusal (fact 2) is the guarantee (choice 6).
2. What a duplicate child does. With the first child held inside `git worktree add` (a `git` wrapper, as criterion 13 writes it), a hand `orq run <P1> 901 --worktree --queue=<Q>` exited 1 with item 027's refusal `orq refused: another orq run holds item 901 of project p1 (pid <N>, since <S>)`, and its Why and Next lines. The wrapper recorded no second `git worktree add`, no fake was called, and no journal row was written. The refusal comes from `item_lock` in `orq-cli/src/main.rs`, which runs right after the `--queue` and `--notify` checks. Without item 035 that is before the first git call; with item 035, the loser first runs its three read-only git commands. Either way it makes no worktree, no journal row and no session.
3. A SIGKILL after a spawn (spec-05 criterion 13), with the child held at `git worktree add` after its item lock: after `kill -s KILL` to the queue alone, the child lived and `<P1>.orq` did not exist. A new `orq queue <Q> --once` printed only `orq queue: done (--once): every child this orq queue started has ended` and exited 0. A new `orq queue <Q>` printed only `orq queue: waiting for item locks: p1/901; orq status <Q> shows their holders` within 1.5 s. After the hold was released, the wrapper had recorded exactly one `worktree add`, and `git worktree list` showed one item worktree. No signal reached the fake.
4. `signal-hook` 0.4.6 (the version in `Cargo.lock`) in a scratch crate. For each of SIGINT, SIGTERM and SIGHUP it called `register_conditional_shutdown(sig, 128 + sig, flag)`, `register_usize(sig, first, sig)` and `register(sig, flag)`, in that order, then polled `first` every 50 ms.
   - One SIGHUP: the program saw 1, did its own work for 800 ms, and exited 129.
   - Under `nohup`, one SIGHUP: the same, exit 129. `signal-hook-registry` (1.4.5 in `Cargo.lock`) chains a previous handler only when it is a function, never `SIG_IGN` (`lib.rs` 248 to 260). So the handler replaces `nohup`'s ignore.
   - Two SIGINTs 200 ms apart: exit 130 at the second, before the first's work ended.
5. Reading the inherited SIGHUP disposition. `std` and `signal-hook`'s `low_level` have no call for it, macOS `ps` has no keyword for it (`ps: sigignore: keyword not found`), and `sigaction` needs `unsafe`. But an ignored disposition survives `exec`. A scratch Rust program ran `/bin/sh -c 'kill -HUP $$'` through `std::process::Command::status` with null stdin, stdout and stderr. Run plainly, the status was death by signal 1. Run under `nohup`, the status was exit 0. `std`'s spawn resets only SIGPIPE in the child, so the probe sees what the queue inherited (choice 8).
6. A closed terminal, with job control. python's `pty.fork` ran `zsh -f -i`. Its foreground job was `orq queue <Q>` (main's, no handler; `ps` showed `S+`), with its stdout on the terminal and two children blocked in the fake `shipcraft`. Closing the master side (as a closed window does) ended the queue and the shell (status 1, not signaled). Both fakes and both children lived on and recorded no INT, TERM or HUP. A stand-in foreground job with traps recorded exactly one HUP, no TERM and no CONT, and its write to the terminal after the hangup failed. So the children survive a closed terminal; the queue gets one SIGHUP; its lines after it go nowhere. Not measured: a Terminal.app window, which this session cannot open.
7. Now to Later (spec-05 criterion 22), with main's `orq queue`: items `901` and `904` share area `a901`. Now was `901`, `902`; Later `903`. After both children started, the file was rewritten to Now `902`, `904` and Later `901`, `903`, and `902` was released. The queue printed `902`'s end line and no start: `904` waited for the area of `901`, which was in Later and still ran. After `901` was released, the queue printed its end line, started `904`, printed its end line and the done line, and exited 0. `903` never started, and no signal reached a fake.
8. The RED and GREEN kill (spec-05 criterion 14), with main's `orq queue` and the behavior-lane fakes of criterion 15. The fake `shipcraft` held at its first `status` call after `red`. At that point `git -C <P1>.orq/item-002 log --format=%s main..HEAD` printed `test: RED for item 002`, and `shipcraft.calls` was `status`, `status`, `red`, `status`. After `kill -s KILL` to the queue and to the child's group, a new `orq queue <Q> --once` printed `started p1 002 (resume)`, `p1 002 ended with exit 1` and the done line. The child's log shows `orq: journal: red attempt 1 of item 002 was left open; recorded as interrupted`, `orq: resuming item 002 at green`, the GREEN, and `orq refused: shipcraft pr failed` (the fake `pr` exits 97). The branch held exactly `chore(shipcraft): close lock 66a3beb6a1da`, `feat: GREEN by the fake claude` and `test: RED for item 002` over `main`. `codex` and `claude` ran once each, `red` was called once, and `gh` was never called. A third `orq queue <Q> --once` printed only the done line. This ran without item 035.
9. A run killed during a session whose group lives (spec-05 criterion 18, end to end), with main's `orq queue`, two projects, `sessions = 1`, and the mechanical-lane fakes of criterion 16. One child's session started (here `p2`'s) and the other child's log held `orq: no free session slot in <Q> (limit 1); orq run waits and tries again every 5 s`. After `kill -s KILL` to the first child's group, the queue printed `orq queue: p2 901 ended with signal 9, ...`. The fake `claude`'s own group lived on. For 6.5 s no other session started. After its hold was released, it committed and ended, and the other session started within 1.5 s. The queue did not start `p2 901` again.
10. Code read at a5dc2d2 and again at 1a530ff:
    - `crates/orq-cli/tests/queue.rs` lines 577 to 581: item 030's criterion 23 asserts `q.ended().signal() == Some(2)` and that the lines did not change after the SIGINT. Both fail once the queue handles SIGINT (choice 9).
    - item 022's planner counts each alive `StartedHere` as held, whatever list its entry is in (`crates/orq-core/src/queue.rs` 526 to 546). So a moved item still holds its areas and its place in the limits (fact 7).
    - `ShipcraftCli::run_pr` returns `Failed` for an exit other than 0 and 1, and `run_pr`'s loop then returns item 009's port refusal at once, with no `gh` call and no fix round (`orq-adapter-shipcraft/src/lib.rs` 383 to 395, `orq-core/src/pr.rs` 800 to 809). The merge wait polls every 30 s (`orq-cli/src/main.rs` 50), so criterion 15 ends at `shipcraft pr` instead.
    - `GitCli` runs `git` from `PATH` (`orq-adapter-git/src/lib.rs` 24 and 79), so a wrapper first on `PATH` sees each `git` call of the queue and of its children.
    - `AgentCli` starts each session in its own process group; `shipcraft` runs in orq's group.
    - `ChildProcesses::spawn` opens the child's log, writes `orq queue: starting ...`, and passes two clones of that file as the child's stdout and stderr; the queue keeps the file until it reaps the child (`crates/orq-adapter-agent/src/children.rs` 60 to 120).
    - item 030's `look()` sets a child's `alive` to false when `try_wait` fails, after it prints `pid <pid> may still run` (`crates/orq-core/src/queue_loop.rs` 658 to 673).
    - `orq-cli`'s `WATCHED` is SIGINT, SIGTERM and SIGHUP, and `signal_name` names them `SIGINT`, `SIGTERM` and `SIGHUP`, and any other `a signal` (`main.rs` 73 and 153 to 160).
    - Item 031's Limits: "Item 032 must check its stop port before each `fetch` call and again before step 2.4".
11. The stubs of the Frozen interface, exactly as written, in a scratch copy of 1a530ff (`git archive`): `cargo build --workspace --all-targets --locked` had no warning, `cargo fmt --check` passed after `cargo fmt` (rustfmt writes the new variant on three lines), `cargo clippy --workspace --all-targets --locked -- -D warnings` was clean, item 030's 11 `queue_loop.rs` cases, item 031's 8 core `queue_stale_base.rs` cases, item 030's 8 `queue.rs` cases, item 031's 7 binary `queue_stale_base.rs` cases and `orq-arch`'s 8 cases passed.
    - A throwaway prototype of this item's Behavior in that copy (core and CLI; not the GREEN) passed criteria 1 to 6 as written, the exit codes, lines and child survival of criteria 8 to 11 (without their fake-call audits), criterion 12 as written, and item 030's and item 031's cases above. Criterion 12's change alone leaves `ExitStatusExt` unused in `queue.rs`, a warning that `-D warnings` refuses, so criterion 12 drops that import too.
12. At 1a530ff the locked cases are 663 (`#[test]` in `crates/*/tests/*.rs`; 624 at a5dc2d2, and items 031 and 035 added 39). `grep` finds no `QueueStop`, `with_stop`, `Stopped`, `queue_stop`, `queue_signals`, `queue_restart`, `queue_resume` or `queue_slots` under `crates`.
13. A lock that a child inherits. A python parent took `flock(LOCK_EX | LOCK_NB)` on a log file, started `/bin/sh -c 'sleep 1.5'` in its own process group with that file as its stdout and stderr, and exited at once. Another process then probed with `LOCK_SH | LOCK_NB` and got "held"; after the child ended it got "free" (open decision (b)).
14. The test environment's SIGHUP. In this session's shell SIGHUP was at its default (python's `signal.getsignal` printed 0). `/usr/bin/perl -e '$SIG{HUP}="DEFAULT"; exec @ARGV'` run under `nohup` reset the ignore: the scratch program of fact 5 then saw death by signal 1. `/usr/bin/nohup` and `/usr/bin/perl` exist on this macOS. So criterion 9 can force the default and criterion 10 can force the ignore, whatever the test runner inherits.

Not measured: Linux (CI); a Terminal.app window closed with `orq queue` in it; this item's own code, except fact 11's throwaway prototype (the measures ran main's `orq queue`, which has no handler, a scratch crate and a scratch program); item 035's code (fact 1's second bullet is a proxy); the race of fact 1 itself (only its loser's behavior, fact 2); a Ctrl-C in the instant a child is spawned; `/usr/bin/perl` and `/usr/bin/nohup` on CI's `ubuntu-latest` runners (`.github/workflows/ci.yml`), which criteria 9 and 10 call by those paths.

## Choices

1. Split or not. 16 criteria, one case each, at most 22 with splits (Expected size), within the 24 the task allows. No split.
2. The stop port.
   - `QueueStop::stopped() -> Option<i32>`: the number of the first stop signal, or `None`. It never blocks, so the loop can call it as often as it likes.
   - `QueuePorts::with_stop(&dyn QueueStop)`, item 030's builder rule. Without it the loop never stops by itself, so item 030's and item 031's core cases keep their behavior.
   - `QueueEnd::Stopped { signal }`, with `exit_code` 128 + signal. Item 030's Frozen interface named this variant.
   - Rejected: a `Result` variant for the stop (a stop is not a refusal: spec-04's three-line refusals exit 1); a stop channel or thread in the core (the loop already polls every 250 ms).
3. The handler.
   - Signals: SIGINT, SIGTERM and SIGHUP, as spec-05 names them and as `orq run` watches them (`WATCHED`, item 008). SIGHUP is left out when it was inherited as ignored (choice 8).
   - Flags, not a self-pipe. For each registered signal, in `WATCHED`'s order: `flag::register_conditional_shutdown(sig, 128 + sig, armed)`, `flag::register_usize(sig, first, sig)`, `flag::register(sig, armed)`. The first signal stores its number and arms; a second finds `armed` true and exits at once with 128 + its own number (fact 4).
   - How the loop wakes: it does not need to. It sleeps at most `QUEUE_POLL` (250 ms) or `QUEUE_LOCK_POLL` (50 ms) at a time, and checks after each sleep. `std::thread::sleep` sleeps its whole time after a signal, so a stop is seen within 250 ms plus the port call that runs (a gather, a fetch).
   - Installed right before `queue_loop`, after the usage check, the `ORQ_SESSION` check, the first read and the program path. A signal before that ends the queue by its default action, before it holds a lock or starts a child.
   - Rejected: `signal_hook::iterator::Signals` and a watcher thread, as `orq run` has (the loop would need a channel; a thread that exits the process would skip the keep-running lines); `setsid` for the children (needs `pre_exec`, which is `unsafe`, and fact 6 shows it is not needed).
4. The stop.
   - One last look at the children still watched, in start order: a child that ended gets item 030's end line; a child that did not, or whose `try_wait` fails in this look, counts as running. Without this look, a child that ended in the last 250 ms would be called running. A child whose watch failed earlier is no longer watched: it already printed item 030's `may still run` line, and it gets no `keeps running` line (Limits).
   - One `keeps running` line per running child, in start order, with its pid and log, then one `stopped by` line with the signal's name, the count of this queue's children still running, and `orq status <F>`. The count names only this queue's children, because a restarted queue that adopted children of a dead queue has none of its own: "children this orq queue started still running: 0" is then true, and `orq status` shows what runs.
   - All on stdout, with the queue's other event lines. After a SIGHUP the terminal may be gone and the writes fail (fact 6); errors are ignored, as item 030 does, and `orq status <F>` shows the same children.
   - The queue lock guard drops on return, so a new queue can start at once. The children keep their item locks and their own process groups. The queue never calls `kill` and never touches a child's group.
   - Rejected: forwarding the signal to the children (spec-05's open question). An `orq run` that gets SIGINT stops its session and writes an `interrupted` row (item 008), and the next queue resumes it as a new paid session, at most once more (spec-05's resume rule). A Ctrl-C meant for the queue must not cost a session.
5. Where the loop checks.
   - Before each take of the queue lock, the first one included. A queue stopped before it holds the lock prints only the `stopped by` line.
   - In a plan: right after `held_items()` returns, right after `gather()` returns (before any line either prints), before each spawn.
   - With item 031's fetch: before each `fetch` call and right after each one returns, before its line. A Ctrl-C at the terminal also reaches the queue's own `git` (it runs in the queue's process group), so a gather or fetch that returns during a stop often carries a failure; the check keeps its notice out.
   - In the loop: at the top of each turn (before item 030's stopping exit and idle check) and right after each `QUEUE_POLL` sleep. With `--once`: before and after each sleep.
   - A stop wins over item 030's stopping refusal: a queue that stopped starting because of a failed start, and then gets a signal, returns `Stopped` and exits 128 + n (criterion 4). Its failed-start line was already printed.
   - The idle and `--once` ends are final: once the done line is printed, a later signal finds the process exiting, and it exits 0.
6. The spawn gap (spec-05 criterion 13).
   - A child takes its item lock first among its writes (item 027). Once it holds it, a new queue lists it, gathers it as in progress, and starts nothing for it (fact 3). Its worktree may not exist yet; the lock is enough.
   - Before the lock there is a window after the spawn: about 2 to 10 ms without item 035, and about 20 to 35 ms with it (fact 1, a proxy, measured again before the RED). It grows by 50 ms each time a probe of the new queue (its listing, its gather) or of `orq status` meets the child's take, because item 027's `take` waits out a reader. A queue already retrying the queue lock reaches its listing within 50 ms of the old queue's death, so it can probe in that window.
   - A restarted queue that probes in that window starts a second child. The two children race for the lock, one gets it, and item 027 refuses the other before any worktree, journal row or session; with item 035 it may first run read-only git commands (fact 2). The queue that started the loser prints its end line (`exit 1`) and, by item 030's choice 7, never starts it again.
   - So no work is ever done twice, and "no extra work in progress" always holds. "0 duplicate children" holds once the child holds its lock, which is how criterion 13 tests it.
   - Not taken here: closing the window with a lock on the child's log (open decision (b)); a pending-spawn marker (rejected there); a settle delay at the queue's start (it shortens the window but proves nothing).
7. Adoption.
   - Item 030 lists the held item locks and passes them to the gather; item 028 gathers each item's worktree, item lock and run lock; item 022's planner holds them and their areas. A child of a dead queue therefore counts, and its item does not start again while it runs.
   - The new queue does not record adopted children as its own starts. When an adopted child ends and leaves no trace (item 030 fact 11), a later plan of the new queue can start that item again: it is a later process, as item 030's choice 7 allows. When it leaves a journal row, the resume rule decides.
   - The new queue sees an adopted child's end only at its next 30 s plan, not at once (it does not watch that process). Its idle exit waits for the item lock, with item 030's waiting line.
   - No new line: `orq status <F>` shows adopted children as running with their holder pid.
8. A closed terminal and `nohup`.
   - Children survive a closed terminal (fact 6, with job control; item 030 fact 5 without). No `setsid`.
   - Without `nohup`, the queue gets SIGHUP and stops as for SIGINT, exit 129. Its lines are lost with the terminal; the children's logs and `orq status` remain.
   - With `nohup`, the queue sees the inherited ignore through the `/bin/sh` probe (fact 5) and does not register SIGHUP, so it keeps running past the hangup and still stops on SIGINT or SIGTERM (criterion 10). The probe runs before any registration, because a caught signal is reset to its default at `exec` and would hide the ignore.
   - The probe's rule: `Command::new("/bin/sh").args(["-c", "kill -HUP $$"])` with stdin, stdout and stderr null, through `status()`. `Ok(s)` with `s.success()` means ignored. Any other result (a death by signal 1, a spawn error, another exit) registers all three. So a probe that fails for another reason errs toward handling SIGHUP, as spec-05 asks, and then replaces an ignore it could not see.
9. The changed locked case. Item 030's criterion 23 case sends SIGINT to the queue's group and pins death by signal 2 and no new line. Spec-05 says exit 130 and keep-running lines. Item 030's choice 10 announced that a later item adds them. The RED changes exactly two assertions of that case and drops the file's then unused `ExitStatusExt` import (criterion 12), and keeps its name; the hook allows an in-place change of a test whose lock is closed (item 007 fact 1). It counts toward this item's cases.
10. End-to-end criteria as controls. Facts 3, 7, 8 and 9 show that main's `orq queue` already does what spec-05 criteria 13, 14, 18 and 22 ask, through items 022, 026, 027, 028 and 030. This item pins them with real processes so that later items keep them. They pass before the GREEN.
11. The merge audit (spec-05 criterion 28, ADR-009). Every new binary case of this item records each fake `shipcraft` and `gh` call, one line per call with its arguments joined by single spaces. At its end it checks that no word of any recorded call equals `merge`, and that no word starts with `--` and contains `merge` (so `pr --auto-merge` counts). Criterion 15 is the case that reaches `shipcraft pr`; the others pin that no merge call happens before the fake's first refusal. The changed case (criterion 12) gets no audit: its fake `gh` writes to `R/calls`, which item 030's `Drop` already requires to be absent.
12. Where the code lives. Core: `QueueStop`, `with_stop`, `Stopped` and every line the stop prints, in `queue_loop.rs`. Its private `<SIG>` names 1, 2 and 15 as `orq-cli`'s `signal_name` does; any other number prints `signal <n>`, which the CLI cannot reach (it registers only `WATCHED`). CLI: the probe, the registrations over `WATCHED`, a private `QueueStop` over them, and the exit code. No adapter changes, no new crate and no new dependency (`signal-hook` is already `orq-cli`'s).
13. Rules kept, and spec-05's open questions.
    - Ctrl-C: settled as spec-05 says (choice 4's last bullet).
    - The merge wait after a reboot: not settled here. After a reboot the children are gone too; the resume rule decides, and an `ok` end after the PR stage waits for a person (criterion 15's last bullet). The inbox spec decides whether the queue resumes the merge wait by itself.
    - Hands-off #17 (no retry in one process), #20 (one failed start stops the queue) and #21 (`GIT_TERMINAL_PROMPT=0`) keep their start rules; a stop adds a way to end, and after a failed start it exits 128 + n instead of 1 (open decision (i)).
14. `shipcraft red`, not `--fix`: see the Status line. v0.7.0 is item 030's release; its signal behavior was the announced interim one.

## Behavior

`<x>` below is a text with its control characters kept. Paths in lines are their `display()` texts with control characters dropped except tab, as item 030 writes them. `F` is the queue file, `L(p, i)` is `<F>.orq/logs/<p>-<i>.log`, as in item 030.

### Pure parts (`orq-core`)

- `QueueEnd::Stopped { signal }.exit_code()`: `128 + signal` when `signal` is from 1 to 127; 255 for any other value. `Idle` and `Once` stay 0.
- `<SIG>` for a signal number: `SIGHUP` for 1, `SIGINT` for 2, `SIGTERM` for 15, and `signal <n>` for any other (private; choice 12).

### `queue_loop` with a stop port (`orq-core`)

Everything here runs only when the ports were given `with_stop(stop)`. Without it, `queue_loop` is item 030's, with item 031's additions.

"A check" calls `stop.stopped()`. When it returns `Some(n)`, the loop does "the stop" with `n` and returns; it never calls another port before that, except as the stop says.

The stop with `n`:
1. For each child that is still watched (alive in item 030's sense), in start order: `children.try_wait(pid)`.
   - `Ok(Some(exit))`: print item 030's end line, `orq queue: <project> <item> ended with <exit>, pid <pid>, log <L>`. The child is not running.
   - `Ok(None)` or `Err(_)`: the child is running. Nothing is printed for an `Err`.
2. For each running child, in start order: print `orq queue: <project> <item> keeps running, pid <pid>, log <L>`.
3. Print `orq queue: stopped by <SIG>; it starts nothing more and sends no signal to a child; children this orq queue started still running: <k>; orq status <F> shows what still runs`, where `<k>` is the number of running children of step 2.
4. Return `Ok(QueueEnd::Stopped { signal: n })`. The queue lock guard, when taken, drops.

The checks, added to item 030's steps (and item 031's step 3a):
- Step 1, the lock: a check before each `lock.take`, the first one included. A stop there prints only step 3's line, with `<k>` 0.
- Step 2, a plan:
  - a check right after `held.held_items()` returns, before its notice;
  - a check right after `facts.gather(..)` returns, before its problem lines and item 031's step 2a lines;
  - with item 031's `with_base_fetch`: a check before each `fetch.fetch(..)` call, and one right after each returns, before the line its result prints;
  - a check before each `children.spawn(..)`.
- Step 3, `--once`: a check before and after each `clock.sleep(QUEUE_POLL)`.
- Step 4, the loop: a check at the top of each turn, before item 030's stopping exit and idle check, and one right after each `clock.sleep(QUEUE_POLL)`, before the look.
- A check runs whether or not the loop is stopping (item 030 choice 6). A stop returns `Stopped`, never the stopping refusal.
- After item 030's done line (`Idle` or `Once`) is printed, no check runs. A signal after the last check gives the normal end and exit 0; no child of this queue runs then.

The loop never sends a signal and calls no new port but `stop`.

### The command line (`orq-cli`)

- After the program path (item 030) and right before `queue_loop`:
  1. The probe (choice 8): `/bin/sh -c 'kill -HUP $$'` with stdin, stdout and stderr null, through `status()`. `ignored` is true when it returns `Ok(s)` with `s.success()`.
  2. Two shared atomics, `armed` (a bool, false) and `first` (a number, 0). For each signal of `WATCHED` (SIGINT, SIGTERM, SIGHUP), in that order, leaving out SIGHUP when `ignored`: `signal_hook::flag::register_conditional_shutdown(sig, 128 + sig, armed)`, then `register_usize(sig, first, sig)`, then `register(sig, armed)`.
- A registration error: stderr `orq refused: orq queue cannot install its signal handlers`, `Why: <io error>`, `Next: report the detail; orq queue does not start without them`, exit 1, and nothing started. (Not tested: it cannot be made to fail.)
- A private `QueueStop`: `stopped()` reads `first`; 0 is `None`, any other value `Some(<it>)`.
- `queue_loop(&spec, once, &QueuePorts::new(..).with_base_fetch(&GitBaseFetch).with_stop(&<it>), <out>)`. `Ok(end)` exits `end.exit_code()`, so a stop exits 129, 130 or 143. A second signal exits at once with 128 + its number (the conditional shutdown), with no more lines.
- `orq run`, `orq status` and `orq report` do not change.

### Docs (the GREEN)

- spec-04's `orq queue` line: "Until a later item, a signal ends it at once and its children keep running (item 030)." becomes "On SIGINT, SIGTERM or SIGHUP it starts nothing more, sends no signal to its children, prints one `keeps running` line per live child with its pid and log and one `stopped by` line, and exits 128 + n; a second signal ends it at once; under `nohup` it ignores SIGHUP (item 032)."
- spec-04's exit codes line gains, after "(after the three-line refusal)": "and when `orq queue` is stopped by one of them, after its `keeps running` and `stopped by` lines on stdout, with no refusal (item 032)".
- spec-05's signal bullet gains: "The lines are `orq queue: <project> <item> keeps running, pid <pid>, log <log>` and `orq queue: stopped by <signal>; ...`. A second signal ends the queue at once. Under `nohup` the queue ignores SIGHUP (item 032)."
- spec-05 criterion 13 becomes: "SIGKILL the queue right after a spawn, before the worktree exists, then restart it: 0 duplicate children once the child holds its item lock, and no extra work in progress. A second child started in the moments before that is refused by item 027's lock before any worktree, journal row or session (item 032)." (Unless Victor takes open decision (b); then the criterion stays as it is.)
- spec-05's open questions:
  - Ctrl-C gains: "Settled as specified: only new starts stop, and no signal is forwarded (item 032)."
  - The closed terminal: "Children survive it (item 030, fact 5); `orq queue` itself should run in a terminal that stays open, or under `nohup` or `tmux`." becomes "Children survive it (item 030 fact 5, item 032 fact 6). Without `nohup`, `orq queue` stops on the hangup as on SIGINT (exit 129), and its lines are lost; `orq status <file>` shows the children. To keep the queue running past a closed terminal, run it under `nohup`, `tmux` or `screen` (item 032)."
  - The merge wait after a reboot: unchanged.

### Limits and open points for later items (not tested here)

- Live check: one, tiny, by the orchestrating session after the merge: `orq queue <file>` with one Now item of this checkout in a real terminal, a Ctrl-C once the child's session started, then `orq status <file>`. Expect the `keeps running` line, exit 130 (`echo $?`), the session alive, and `running` in the view. No paid session needs to finish: the person stops the child with `kill -INT <pid>` afterwards, which writes `interrupted` (item 008); then the person removes the item from Now, or removes its worktree, before the next `orq queue`, or that queue resumes it as a new paid session. A Terminal.app window closed with a queue in it is part of the same check if the person wants it (fact 6 used a pty).
- The spawn gap (choice 6, open decision (b)). A restarted queue that probes in the window before a fresh child takes its item lock (about 20 to 35 ms with item 035, more when its own probes meet the child's take, 50 ms each) can start a second child. One of the two is refused at its item lock, exits 1, and its queue never starts that item again in that process.
- Crash points, each with the rule that decides it today:
  - a SIGKILL of the queue before the child's item lock: the spawn gap above;
  - after the item lock and before the worktree: criterion 13;
  - after `git worktree add` and before the first journal row: the worktree has no row, so item 022's resume rule gives `WaitsForPerson(NoRows)` (`crates/orq-core/src/queue.rs` 452 to 455); the item waits for a person and is not resumed;
  - an `orq run` killed alone, not with its group, during a session: the agent's group lives; a new queue plans a resume, and the child is refused at item 013's probe, "a session of an earlier orq run may still run (process group N)" (`crates/orq-core/src/pr/journaled/resumable.rs` 129), before any row; by item 030's choice 7 that queue never starts the item again; no second session runs;
  - between the RED commit and the GREEN: criterion 15;
  - during or after `shipcraft pr`: the last row is an `ok` end of green, so the item waits for a person (`WaitsForPerson(OkEnd(..))`, `queue.rs` 641), and no second `pr` and no merge runs (criterion 15's last bullet). The same rule for a kill during the merge wait was read, not run;
  - during item 031's fetch: the queue's own `git fetch` may live on, orphaned; a new queue's fetch may then fail on a ref lock and print item 031's notice;
  - after a reboot: slot texts and session files name process groups that new processes may reuse; items 025 and 013 fail closed on them, which can stall a slot or refuse a resume until their remedies.
- A stop is seen within 250 ms plus the port call that runs. A gather or an item 031 fetch that hangs delays it until git returns (item 031's open decision (b)); a second signal exits at once (open decision (c), criterion 11).
- A Ctrl-C at the terminal also reaches the queue's own `git` calls. A gather or fetch interrupted that way returns a failure; the check right after it keeps its notice out. A `git` that ignores SIGINT is not handled specially.
- A signal during `children.spawn` lets that spawn finish; the child is counted and gets a `keeps running` line. A Ctrl-C to the queue's group in the instant of a spawn is not measured: `std` moves the child into its own group at spawn, and a fork-then-exec fallback would leave a moment in the queue's group.
- A signal that arrives between the registrations of one signal (after its conditional shutdown, before its `register_usize`) does nothing; a second Ctrl-C then stops the queue.
- `try_wait`'s error during the stop's last look is not printed: the child is called running (it may still run, item 030's watch rule). A child whose watch failed earlier gets no `keeps running` line and is not counted in `<k>`; its earlier line said that it may still run.
- A signal before the handlers are installed (during the usage check, the first read or the program path) ends the queue by its default action. It holds no lock and has no child then.
- `SIGQUIT`, `SIGTSTP` and the other signals keep their default actions. A `kill -STOP` or Ctrl-Z freezes the queue, not its children, and the queue keeps its queue lock; item 030's refusal says `kill -INT <pid>`, which then waits until the queue gets `kill -CONT <pid>`.
- When the queue exits, its children's process groups become orphaned. The kernel sends SIGHUP and SIGCONT to an orphaned group only when it has a stopped member, so "0 signals" holds for children that are not stopped.
- Closing a Terminal.app window may deliver two SIGHUPs (the shell forwards one, the kernel sends one). The second exits at once with 129 and no lines, which were lost anyway. Fact 6 saw one SIGHUP with a pty only.
- The `stopped by` and `keeps running` lines go to stdout through the queue's `out`, which is not bounded as `orq run`'s signal writes are. A closed terminal or pipe fails fast and the lines are lost; a stdout that blocks (a paused pipe reader) delays the stop, and the queue lock's release, until it drains or a second signal ends the queue at once.
- Under `nohup`, `kill -HUP` does nothing to the queue; SIGINT or SIGTERM stops it. Criterion 9 forces SIGHUP's default through `perl` and criterion 10 forces the ignore through `nohup` (fact 14), so neither depends on what the test runner inherits.
- What a stop leaves on disk: nothing beyond the item locks. `orq status` shows each kept child's holder pid; its log is `<F>.orq/logs/<p>-<i>.log` by item 030's rule, and that log gets no end line from any queue (only a reap writes it). Whether a queue runs is in `<F>.orq/queue.lock`'s `flock`, whose text stays after a release, and no view reads that lock yet. Item 033 and the board need a read-only queue-lock probe for that; this item adds none.
- An adopted child's end is seen at the next 30 s plan of the new queue, not at once (choice 7). A new queue may start an adopted item again after it ends with no trace; it never starts it twice in one process.
- Zombies of the stopped queue's ended children are reaped by `launchd` (item 030's Limits).
- The resume after a SIGKILL meets item 012's kept run-lock text. Criterion 15 does not need item 035: it passed without it (fact 8), and `--once` gathers before its spawn, so no reader overlaps the resume's `acquire`. With item 035, a reader during `acquire` waits instead of refusing.
- Spec-05 criterion 28: this item audits its own binary cases (choice 11). The binary files of items 024 to 031 are not audited again here (open decision (h)).

## Frozen interface

```rust
// orq-core `queue_loop.rs` (item 030), additive.

/// How `queue_loop` ended without a refusal (item 030).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum QueueEnd {
    Idle,
    Once,
    /// Item 032: stopped by the signal `signal`; children keep running.
    Stopped {
        signal: i32,
    },
}
impl QueueEnd {
    /// 0 for `Idle` and `Once`; for `Stopped`, 128 + signal when it is from 1 to 127, else 255.
    pub fn exit_code(&self) -> u8;
}

/// Port: whether `orq queue` was asked to stop (item 032). Never gains a required method.
pub trait QueueStop {
    /// The number of the first SIGINT, SIGTERM or SIGHUP received; `None` before one. Never
    /// blocks.
    fn stopped(&self) -> Option<i32>;
}

impl<'a> QueuePorts<'a> {
    /// Item 032: the loop checks it and stops as its Behavior says; without it, as items 030
    /// and 031.
    pub fn with_stop(self, stop: &'a dyn QueueStop) -> Self;
}

// orq-cli (private): the SIGHUP probe, the `signal-hook` registrations over `WATCHED` right
// before `queue_loop`, a `QueueStop` over them, `with_stop`, and `end.exit_code()` as the
// exit code.
```

Every other public item keeps its signature and behavior. The PR names ADR-004.

The RED's stubs: `QueueStop` in full; the variant `Stopped { signal: i32 }` in full, with `exit_code` returning 0 for it (`QueueEnd::Stopped { .. } => 0`); a private field `stop: Option<&'a dyn QueueStop>` in `QueuePorts`, `None` in `new`; `with_stop` in full (it stores the port); `queue_loop` gains `let _ = ports.stop;` as its first line and nothing else. Fact 11 compiled exactly these.

## Acceptance criteria (countable)

### In `orq-core` (`crates/orq-core/tests/queue_stop.rs`)

Fixtures: item 030's `crates/orq-core/tests/queue_loop.rs` fixtures, copied under their names there: `F`, `D`, `IDLE`, `ONCE`, `NEXT`, `t()`, `fail`, `pj(p)` (path `/w/<p>`, project limit 2), `now`, `spec(es, ps, limit)` (it builds `QueueLimits::new(limit, 2, 1)`), `d`, `pf`, `s3()`, `fs3()`, `log(p, i)`, `start(p, i, kind, pid)`, `end(p, i, exit, pid)`, `held(pid)`, the shared virtual time and log (`Shared`, `note`, `time`), `Time` (the `Clock` and `WallClock`), `Facts`, `Held`, and `Fixture` (the `QueueSource`, `QueueLock` and `Children`, with its `facts`, `held`, `takes`, `ends`, `spawn_errors`, `ends(..)`, `times(kind)` and `logs()`). Its `try_wait` panics when a pid is looked at twice at one time. New:
- `Stop`: `stopped()` returns a scripted function of the virtual time and the log so far, default `None`. It writes no log line, and the criteria never count its calls.
- `Fetch`, an item 031 `BaseFetch`: `fetch(project, base)` logs `fetch@<now> <project.name()> <base>` and returns a scripted function of the project's name; a call with no script panics.
- `run(sp, once)` = `Fixture::run` with `QueuePorts::new(..).with_stop(&stop)`. `runf(sp, once)` = the same with `.with_base_fetch(&fetch).with_stop(&stop)`.
- `KEEP(p, i, pid)` = `orq queue: <p> <i> keeps running, pid <pid>, log <log(p, i)>`.
- `STOPPED(sig, k)` = `orq queue: stopped by <sig>; it starts nothing more and sends no signal to a child; children this orq queue started still running: <k>; orq status /q/q.toml shows what still runs`.
- `logged(prefix)` = the stop answers `Some(n)` once the log holds a line that starts with `prefix`: `held@`, `gather@`, `spawn@`, `fetch@`, or `take ` (with a space: the lock's fake logs `take <since>`).

1. The pure parts. `QueueEnd::Stopped { signal: 1 }.exit_code()` is 129, `signal: 2` gives 130, `signal: 15` gives 143, and `signal: 0` gives 255. `QueueEnd::Idle.exit_code()` and `QueueEnd::Once.exit_code()` are 0.
2. A stop with live children (spec-05 criterion 23, in the core). `s3()`, facts `fs3()`. Ends: `901` at 10 000 `Code(1)`, `903` at 20 000 `Code(0)`; `902` never ends. The stop answers `Some(2)` from time 20 000. `run(.., false)` is `Ok(QueueEnd::Stopped { signal: 2 })`, and:
   - `lines` is exactly `start(p1, 901, fresh, 101)`, `start(p1, 902, fresh, 102)`, `end(p1, 901, exit 1, 101)`, `start(p1, 903, fresh, 103)`, `end(p1, 903, exit 0, 103)`, `KEEP(p1, 902, 102)`, `STOPPED(SIGINT, 1)`;
   - `times(gather)` is `[0, 10000]`, `times(read)` is `[10000]`, `times(spawn)` is `[0, 0, 10000]`; the log has exactly 80 `sleep 250` lines and no other `sleep`, and its last line is `release`. (`903`'s end comes from the stop's last look, at 20 000.)
3. A stop with `--once`. `s3()`, `fs3()`; `901` and `902` never end. The stop answers `Some(15)` from time 5 000. `run(.., true)` is `Ok(QueueEnd::Stopped { signal: 15 })`; `lines` is exactly `start(p1, 901, fresh, 101)`, `start(p1, 902, fresh, 102)`, `KEEP(p1, 901, 101)`, `KEEP(p1, 902, 102)`, `STOPPED(SIGTERM, 2)`; the log has exactly one `gather@` line, no `read@` line, 20 `sleep 250` lines, and ends with `release`.
4. A stop inside a plan, and a stop while stopping. Each bullet uses `s3()`.
   - `logged("gather@")` with `Some(1)`; facts `fs3().with_problem("p1", "git rev-parse failed: x")`. `run(.., false)` is `Ok(Stopped { signal: 1 })`; `lines` is exactly `STOPPED(SIGHUP, 0)` (no problem line); the log is exactly `format!("take {}", t())`, `held@0`, `gather@0 -`, `release`.
   - `logged("held@")` with `Some(2)`; `held` answers `Err(fail("item lock", "cannot list /q/q.toml.orq/items: denied"))`. `lines` is exactly `STOPPED(SIGINT, 0)` (no listing notice); the log is exactly `format!("take {}", t())`, `held@0`, `release`.
   - `logged("spawn@")` with `Some(2)`, facts `fs3()`. `lines` is exactly `start(p1, 901, fresh, 101)`, `KEEP(p1, 901, 101)`, `STOPPED(SIGINT, 1)`; the log has exactly one `spawn@` line, `spawn@0 p1 901`.
   - A watch error in the stop's last look. `ends` holds `901` = `(1000, Err(fail("child", "cannot wait for pid 101: x")))`; `902` never ends; the stop answers `Some(2)` from time 1 000. `run(.., false)` is `Ok(Stopped { signal: 2 })`. `lines` is exactly `start(p1, 901, fresh, 101)`, `start(p1, 902, fresh, 102)`, `KEEP(p1, 901, 101)`, `KEEP(p1, 902, 102)`, `STOPPED(SIGINT, 2)` (no `cannot be watched` line). The log holds exactly one `wait@1000 101` line and one `wait@1000 102` line (the stop's look; the check after the sleep to 1 000 comes before item 030's look).
   - A failed start, then a stop. `spawn_errors` holds `902` = `fail("child", "cannot start /bin/orq: denied")`; `901` never ends; the stop answers `Some(2)` from time 1 000. `run(.., false)` is `Ok(Stopped { signal: 2 })` (not item 030's stopping refusal). `lines` is exactly `start(p1, 901, fresh, 101)`, `orq queue: p1 902 cannot start: child failed: cannot start /bin/orq: denied; this orq queue starts nothing more`, `KEEP(p1, 901, 101)`, `STOPPED(SIGINT, 1)`. `times(spawn)` is `[0, 0]`, and the log's last line is `release`.
5. A stop during the queue lock (step 1). `s3()`.
   - The stop answers `Some(2)` from the start: `run(.., false)` is `Ok(Stopped { signal: 2 })`, `lines` is exactly `STOPPED(SIGINT, 0)`, and the log is empty (no `take`, no `release`).
   - `takes` holds one `held(Some(4242))`, and `logged("take ")` with `Some(2)`: `lines` is exactly `STOPPED(SIGINT, 0)`; the log is exactly `format!("take {}", t())`, `sleep 50` (no second take, no `release`).
6. A stop around item 031's fetch. `spec(&[now("p1", "901"), now("p2", "951")], &[pj("p1"), pj("p2")], 4)`; facts `QueueFactsRead::new(vec![pf("p1", vec![d("901", "a")]), pf("p2", vec![d("951", "x")])]).with_base("p1", Ok(BaseState::Current)).with_base("p2", Ok(BaseState::Current))` at every time; `fetch` of `p1` answers `Ok(BaseState::Behind(1))`, of `p2` `Ok(BaseState::Current)`.
   - `logged("fetch@")` with `Some(2)`: `runf(.., false)` is `Ok(Stopped { signal: 2 })`; `lines` is exactly `STOPPED(SIGINT, 0)` (no `stale("p1", 1)` line of item 031's core `queue_stale_base.rs`); the `fetch@` lines are exactly `fetch@0 p1 main`; there is no `spawn@` line.
7. A stop port that never stops (a control: it passes before the GREEN). Item 030's `project_limit_counts_gathered_child_once_and_replans_on_each_end` (`queue_loop.rs` case 4), word for word (its spec, facts, ends and expected result, lines, `times(gather)`, `times(read)` and kept requests), but run with `.with_stop(&stop)` and a stop that always answers `None`: the same result and the same lines.

### In `orq-cli`, signals (`crates/orq-cli/tests/queue_signals.rs`)

Fixtures: item 030's `crates/orq-cli/tests/queue.rs` fixtures, copied under their names there (`Fixture` with `new`, `fake`, `project`, `queue`, `command`, `run`, `spawned`, `idle`, `log`, `start`, `end`, `no_children` and its `Drop`; `hold`, `lines`, `pid`, `alive`, `kill_group`, `kill_if_group`, `Running` with `lines`, `until`, `ended` and its `Drop`; `ONCE`, `BIN`). `R` is `f.c.root`, `Q` is `f.q`, `D` is `f.d`, `P1` is `f.p`, and `LOG(i)` is `f.log(i)`. The fake `shipcraft` holds while `R/hold/item-<i>.hold` exists and writes its pid to `R/hold/item-<i>.pid` (`n` is the worktree's folder name). Changes in the copy: the fake `shipcraft` also appends `$*` and a newline to `$d/shipcraft.calls` as its first command, and its hold loop allows 1200 turns (60 s) instead of 600; `gh` appends to `$d/gh.calls` as well as to `$d/calls`. New:
- `KEEP(i, n)` = `orq queue: p1 <i> keeps running, pid <n>, log <LOG(i)>`; `STOPPED(sig, k)` = `orq queue: stopped by <sig>; it starts nothing more and sends no signal to a child; children this orq queue started still running: <k>; orq status <Q> shows what still runs`; `WAITING(list)` = `orq queue: waiting for item locks: <list>; orq status <Q> shows their holders`.
- `fake_pid(i)` = the number in `R/hold/item-<i>.pid`.
- `spawned_once(tag)` = `spawned(tag)` with `--once` after `<Q>`. Every `--once` run in these files is `spawned_once(tag)` then `ended()`; its stdout is `lines(R/out-<tag>)` and its stderr `R/err-<tag>`, so its `Running` guard kills its children's groups on a panic.
- `spawned_via(tag, prefix)` = `spawned(tag)`'s command with `prefix` first: the program `prefix[0]`, then `prefix[1..]`, `<BIN>`, `queue`, `<Q>`, with the same environment, working directory, process group 0 and output files, and stdin null.
- `orq(args)` = `Fixture::command`'s environment and working directory without `.arg("queue")`: the program `<BIN>` and `args`.
- `wait_for(what, check)`: polls every 50 ms, fails after 30 s, and watches no queue. Every wait after the queue it would watch has ended uses it.
- `no_merge()`: no line of `R/shipcraft.calls` (when it exists) has a word that equals `merge` or that starts with `--` and contains `merge`, and `R/gh.calls` does not exist (spec-05 criterion 28).
- `clean(i)`: `LOG(i)` holds no line that contains `orq run was interrupted` or `orq got SIG` (no signal reached that `orq run`).
- Signals are sent with `/bin/kill -s <SIG> -- <pid>` (the queue alone) or `-- -<pid>` (its process group, as a terminal's Ctrl-C does). `ended()` waits at most 30 s.

8. SIGINT with two live children (spec-05 criterion 23). `project(&[("901", "a"), ("902", "b"), ("903", "c")])`, `queue(&["901", "902", "903"])`, and the test creates `R/hold/item-901.hold`, `item-902.hold` and `item-903.hold`. `q = spawned("1")`; `q.until` `q.lines()` has 2 lines and `R/hold/item-901.pid` and `R/hold/item-902.pid` exist; `q.lines()` is exactly `start("901", N1)`, `start("902", N2)`.
   - SIGINT to `q`'s process group. `q.ended().code()` is `Some(130)`. `q.lines()` is exactly `start("901", N1)`, `start("902", N2)`, `KEEP("901", N1)`, `KEEP("902", N2)`, `STOPPED(SIGINT, 2)`; `R/err-1` is empty. The test waits 500 ms; then `alive(N1)`, `alive(N2)`, `alive(fake_pid("901"))` and `alive(fake_pid("902"))` are true, and `R/signals` does not exist.
   - `spawned_once("2")`: exit 0, empty `R/err-2`, `lines(R/out-2)` exactly `ONCE` (no duplicate: `901` and `902` hold their item locks, and the limit 2 holds `903`).
   - `q3 = spawned("3")`; `q3.until` `q3.lines()` is exactly `WAITING("p1/901, p1/902")`. SIGTERM to `q3`'s pid alone. `q3.ended().code()` is `Some(143)`; `q3.lines()` is exactly `WAITING("p1/901, p1/902")`, `STOPPED(SIGTERM, 0)`. `alive(N1)` and `alive(N2)` are still true.
   - The test removes `R/hold/item-901.hold` and `item-902.hold`; `wait_for` `alive(N1)` and `alive(N2)` are false. `clean("901")` and `clean("902")` hold; `R/hold/item-903.pid` does not exist, `R/signals` does not exist, and `no_merge()` holds.
9. SIGHUP to the queue alone, with SIGHUP at its default. `project(&[("901", "a")])`, `queue(&["901"])`, `R/hold/item-901.hold`. `q = spawned_via("1", ["/usr/bin/perl", "-e", "$SIG{HUP}=\"DEFAULT\"; exec @ARGV or exit 127"])`; `q.until` `q.lines()` has 1 line and `R/hold/item-901.pid` exists. SIGHUP to `q`'s pid alone. `q.ended().code()` is `Some(129)`; `q.lines()` is exactly `start("901", N)`, `KEEP("901", N)`, `STOPPED(SIGHUP, 1)`; `R/err-1` is empty. The test waits 500 ms; then `alive(N)` and `alive(fake_pid("901"))` are true. The test removes the hold; `wait_for` `alive(N)` is false. `clean("901")` holds, `R/signals` does not exist, and `no_merge()` holds.
10. SIGHUP under `nohup`. `project(&[("901", "a")])`, `queue(&["901"])`, `R/hold/item-901.hold`. `q = spawned_via("1", ["/usr/bin/nohup"])`; `q.until` `q.lines()` has 1 line and `R/hold/item-901.pid` exists. SIGHUP to `q`'s pid alone. The test waits 1 s; then `q` still runs (`try_wait` is `None`) and `q.lines()` is exactly `start("901", N)`. SIGINT to `q`'s pid alone. `q.ended().code()` is `Some(130)`; `q.lines()` is exactly `start("901", N)`, `KEEP("901", N)`, `STOPPED(SIGINT, 1)`; `R/err-1` is empty. `alive(N)` is true. The test removes the hold; `wait_for` `alive(N)` is false. `clean("901")` holds, `R/signals` does not exist, and `no_merge()` holds.
11. A second signal ends the queue at once. `project(&[("901", "a")])`, `queue(&["901"])`, and no `item-901.hold`. `R/bin/git`, written with `fs::write` and mode `0o755`: `#!/bin/sh`; when `R/hold/gather.hold` exists and `R/hold/gather.pid` does not: write `$$` to `R/hold/gather.pid.tmp`, rename it to `R/hold/gather.pid`, then wait while `R/hold/gather.hold` exists, every 0.05 s, at most 1200 times (else `exit 98`); then, for every call, `exec <f.c.git_program, single-quoted> "$@"`. The test creates `R/hold/gather.hold`. `q = spawned("1")`; `q.until` `R/hold/gather.pid` exists (the queue's first gather is the first `git` call; the queue file reader runs no git).
    - SIGINT to `q`'s pid alone. The test waits 300 ms; `q` still runs (its stop waits for the gather's `git`).
    - SIGTERM to `q`'s pid alone. `q.ended().code()` is `Some(143)`; `q.lines()` is empty (no `keeps running` and no `stopped by` line); `R/err-1` is empty.
    - The test removes `R/hold/gather.hold`; `wait_for` the pid in `R/hold/gather.pid` is not alive. `R/hold/item-901.pid` does not exist, and `no_merge()` holds. The case's guard kills that pid if it still runs, also on panic.

### In `orq-cli`, the changed locked case (`crates/orq-cli/tests/queue.rs`)

12. Item 030's criterion 23 case, `two_children_survive_invalid_file_and_queue_group_interrupt_without_starting_third`, keeps its name, its fixtures and every step but two assertions, and the file loses one import:
    - `assert_eq!(q.ended().signal(), Some(2));` becomes `assert_eq!(q.ended().code(), Some(130));`.
    - `assert_eq!(q.lines(), ls);` becomes: `q.lines()` is exactly `ls` followed by `orq queue: p1 902 keeps running, pid <n2>, log <f.log("902")>` and `orq queue: stopped by SIGINT; it starts nothing more and sends no signal to a child; children this orq queue started still running: 1; orq status <f.q> shows what still runs`.
    - `ExitStatusExt`, used only by that `signal()`, leaves the import: `use std::os::unix::{fs::PermissionsExt, process::CommandExt};` (as rustfmt writes it), or `cargo clippy -- -D warnings` fails on an unused import.
    Nothing else in `queue.rs` changes.

### In `orq-cli`, restarts (`crates/orq-cli/tests/queue_restart.rs`)

Fixtures: as criterion 8's file (the same copies and additions). New for criterion 13: `R/bin/git`, written with `fs::write` and mode `0o755`: `#!/bin/sh`; when `$1` is `worktree` and `$2` is `add`: append `add $$` and a newline to `R/git-adds`, write `$$` to `R/hold/git-add.pid.tmp` and rename it to `R/hold/git-add.pid`, then wait while `R/hold/git-add.hold` exists, every 0.05 s, at most 1200 times (else `exit 98`); then, for every call, `exec <f.c.git_program, single-quoted> "$@"`.

13. A SIGKILL after the child's item lock, before the worktree exists (spec-05 criterion 13; a control). `project(&[("901", "a")])`, `queue(&["901"])`, the wrapper above, and the test creates `R/hold/git-add.hold` and `R/hold/item-901.hold`. `q = spawned("1")`; `q.until` `q.lines()` has 1 line and `R/hold/git-add.pid` exists. `q.lines()` is exactly `start("901", N)`; `<P1>.orq/item-901` does not exist.
    - `/bin/kill -s KILL -- <q's pid>`; `q.ended().signal()` is `Some(9)`; `alive(N)` is true.
    - `spawned_once("2")`: exit 0, empty `R/err-2`, `lines(R/out-2)` exactly `ONCE`.
    - `q3 = spawned("3")`; `q3.until` `q3.lines()` is exactly `WAITING("p1/901")`. Then SIGKILL to `q3`'s pid; `q3.ended()`; `q3.lines()` is still exactly that one line.
    - A hand duplicate: `orq(["run", <P1>, "901", "--worktree", "--queue=<Q>"])` with working directory `P1`, run with `output()`: exit 1, empty stdout, and stderr's first line starts with `orq refused: another orq run holds item 901 of project p1 (pid <N>, since `. `R/git-adds` has exactly 1 line.
    - The test removes `R/hold/git-add.hold`; `wait_for` `R/hold/item-901.pid` exists; `git -C <P1> worktree list --porcelain` lists exactly 2 worktrees, `P1` and `<P1>.orq/item-901`. The test removes `R/hold/item-901.hold`; `wait_for` `alive(N)` is false. `R/git-adds` still has exactly 1 line, `R/signals` does not exist, and `no_merge()` holds.
14. A Now item moved to Later while its child runs (spec-05 criterion 22; a control). `project(&[("901", "a"), ("902", "b"), ("903", "c"), ("904", "a")])`. `Q` = `[projects.p1]\npath = <json string of P1>\n[queue]\nnow = ["p1 901", "p1 902"]\nlater = ["p1 903"]\n`, written by the test. The test creates `R/hold/item-901.hold`, `item-902.hold` and `item-903.hold`, not `item-904.hold`. `q = spawned("1")`; `q.until` `q.lines()` has 2 lines and `R/hold/item-901.pid` and `R/hold/item-902.pid` exist.
    - The test writes `R/queues/q.tmp` = the same file with `now = ["p1 902", "p1 904"]` and `later = ["p1 901", "p1 903"]`, renames it over `Q`, then removes `R/hold/item-902.hold`. `q.until` `q.lines()` has 3 lines, the third `end("902", N2)`. Then `alive(N1)` and `alive(fake_pid("901"))` are true.
    - The test removes `R/hold/item-901.hold`. `q.ended()` is code 0 and `R/err-1` is empty. `q.lines()` is exactly `start("901", N1)`, `start("902", N2)`, `end("902", N2)`, `end("901", N1)`, `start("904", N4)`, `end("904", N4)`, `f.idle()` (`904` shares area `a` with `901`, so it starts only once `901` ended; `901` ended with `exit 1`, not by a signal).
    - `R/hold/item-903.pid` does not exist, `R/signals` does not exist, and `no_merge()` holds.

### In `orq-cli`, the RED and GREEN kill (`crates/orq-cli/tests/queue_resume.rs`)

Fixtures: criterion 8's copies and additions, built this way: `f = Fixture::new("032-resume")`; `R` is `f.c.root`; `P1` = `f.p`, made with `f.c.init_at(&f.p)` instead of `project()`. `P1` holds `.shipcraft.toml` (`fixtures/shipcraft.toml`), `.shipcraft/briefs/red.md` and `green.md` (`fixtures/brief-red.md` and `fixtures/brief-green.md`), `docs/items/item-002-rounds-and-sha.md` (`fixtures/item-002-rounds-and-sha.md`) and `.gitignore` = `ignored/\n`, committed as `baseline`. The test writes `Q` = `f.q` = `[projects.p1]\npath = <json string of P1>\n[queue]\nnow = ["p1 002"]\n` by hand. `W` = `<P1>.orq/item-002`, `B` = `item/002-rounds-and-sha`, `LOCK` = `.shipcraft/locks/66a3beb6a1da.json`, `LOG` = `f.log("002")`. The test overwrites `R/bin/shipcraft`, `codex`, `claude` and `gh`, each with `fs::write` and mode `0o755`, each starting `#!/bin/sh` and a guard `t=$(git rev-parse --show-toplevel) || exit 97` followed by `case "$t" in <P1>|<W>) ;; *) exit 97;; esac` (paths single-quoted), as fact 8 ran them:
- `shipcraft`: appends `$*` to `R/shipcraft.calls`. `status`: when `R/shipcraft.calls` holds a line `red`, the lines after the first `red` hold exactly one `status`, and `R/hold/between.hold` exists, it writes `$$` to `R/hold/between.pid` (through a `.tmp` and a rename) and waits while `R/hold/between.hold` exists, every 0.05 s, at most 1200 times (else `exit 98`). Then it prints `fixtures/status-open-lock.txt` when `LOCK` exists and equals `fixtures/lock-open.json`, else `fixtures/status.txt`. `red`: creates `.shipcraft/locks`, copies `fixtures/lock-open.json` to `LOCK`, prints `fixtures/red-stdout.txt` and, on stderr, `fixtures/red-stderr.txt`. `pr` and anything else: `exit 97`.
- `codex`: appends `$*` to `R/codex.calls` and `run` to `R/codex.runs`; exits 97 when its arguments hold `You are the GREEN session.`; else writes `crates/demo/tests/red case.rs` = `RED test\n`, writes `fixtures/codex-red-last-message.txt` to the path after `-o`, prints `fixtures/codex-red-events.jsonl` and exits 0 (as `run_resume.rs`'s `codex_result`).
- `claude`: appends `$*` to `R/claude.calls` and `run` to `R/claude.runs`; writes `crates/demo/src/green.rs` = `GREEN code\n`; `git add --all`; commits `feat: GREEN by the fake claude`; copies `fixtures/lock-closed.json` to `LOCK`, adds it and commits `chore(shipcraft): close lock 66a3beb6a1da`; prints `fixtures/claude-green-result.json`; exits 0 (each step `|| exit 97`).
- `gh`: appends `$*` to `R/gh.calls` and exits 97.

15. A SIGKILL between the RED commit and the GREEN, then a restart (spec-05 criterion 14; a control). The test creates `R/hold/between.hold`. `q = spawned("1")`; `q.until` `R/hold/between.pid` exists.
    - `q.lines()` is exactly `orq queue: started p1 002 (fresh), pid <N>, log <LOG>`. `git -C <W> log --format=%s main..HEAD` is exactly `test: RED for item 002`. `R/shipcraft.calls` has exactly one line `red`.
    - `/bin/kill -s KILL -- <q's pid>`, then `/bin/kill -s KILL -- -<N>`. `q.ended().signal()` is `Some(9)`; `wait_for` `alive(N)` and `alive(<the pid in R/hold/between.pid>)` are false. The test removes `R/hold/between.hold`.
    - `spawned_once("2")`: exit 0, empty `R/err-2`, `lines(R/out-2)` exactly `orq queue: started p1 002 (resume), pid <M>, log <LOG>`, `orq queue: p1 002 ended with exit 1, pid <M>, log <LOG>`, `ONCE`, with the same `<M>` twice.
    - `git -C <P1> log --format=%s main..<B>` is exactly `chore(shipcraft): close lock 66a3beb6a1da`, `feat: GREEN by the fake claude`, `test: RED for item 002`: one RED commit and one GREEN commit. `R/codex.runs` and `R/claude.runs` are each exactly `run\n`. `R/shipcraft.calls` has exactly one line `red` and exactly one line whose first word is `pr`, and `no_merge()` holds.
    - `spawned_once("3")`: exit 0, `lines(R/out-3)` exactly `ONCE` (the item waits for a person after its PR stage). `R/codex.runs`, `R/claude.runs` and the `red` and `pr` counts are unchanged, and `no_merge()` holds.

### In `orq-cli`, a slot whose group lives (`crates/orq-cli/tests/queue_slots.rs`)

Fixtures: criterion 8's copies and additions, built this way: `f = Fixture::new("032-slots")`; `R` is `f.c.root`; two projects `P1` = `R/p1` and `P2` = `R/p2`, each made with `f.c.init_at`, holding `.shipcraft.toml`, the two briefs, `docs/items/item-901-readme-word.md` (`fixtures/item-901-readme-word.md`), `README.md` = `teh word\n` and `.gitignore` = `ignored/\n`, committed as `baseline`. The test writes `Q` = `f.q` = `[limits]\nsessions = 1\nrunners = 1\n[projects.p1]\npath = <json of P1>\n[projects.p2]\npath = <json of P2>\n[queue]\nnow = ["p1 901", "p2 901"]\n` by hand. `LOG(p)` = `<D>/logs/<p>-901.log`. `WL` = `orq: no free session slot in <Q> (limit 1); orq run waits and tries again every 5 s`. The test overwrites `R/bin/claude`, `shipcraft`, `codex` and `gh`; each starts with `#!/bin/sh`, `root=<R single-quoted>`; `claude` and `shipcraft` then run `t=$(git rev-parse --show-toplevel) || exit 97` and a `case` that sets `n=p1` for `$root/p1` or `$root/p1.orq/item-901`, `n=p2` for `$root/p2` or `$root/p2.orq/item-901`, else `exit 97`:
- `claude`: appends `$*` to `$root/claude-$n.calls`; exits 97 unless its arguments hold `You are the MECHANICAL session.`; writes `$$` to `$root/pid-$n`; appends `start $n` to `$root/events`; waits while `$root/hold-$n` exists, every 0.05 s, at most 1200 times (else `exit 97`); writes `README.md` = `the word\n`, `git add --all`, commits `docs: fix a word in the README`; appends `end $n` to `$root/events`; prints `fixtures/claude-green-result.json`.
- `shipcraft`: appends `$*` to `$root/shipcraft-$n.calls`; `status` prints `fixtures/status.txt`; anything else `exit 97`.
- `codex` and `gh`: append `$*` to `$root/<name>.calls` and exit 97, with no guard.
The case's guard also kills the process group of each pid in `R/pid-p1` and `R/pid-p2` while it leads one, also on panic.

16. A child killed with SIGKILL during a fake session whose group lives (spec-05 criterion 18, end to end; a control). The test creates `R/hold-p1` and `R/hold-p2`. `q = spawned("1")`; `q.until` `R/events` has a line. `X` is the project in its first line, `start <X>`, and `Y` the other one. `q.lines()` is exactly `orq queue: started p1 901 (fresh), pid <N1>, log <LOG(p1)>` and `orq queue: started p2 901 (fresh), pid <N2>, log <LOG(p2)>`. `NX` is `X`'s pid among them, and `A` the pid in `R/pid-<X>`.
    - `q.until` `LOG(Y)` holds the line `WL`.
    - `/bin/kill -s KILL -- -<NX>`. `q.until` `q.lines()` has 3 lines, the third `orq queue: <X> 901 ended with signal 9, pid <NX>, log <LOG(X)>`. `/bin/kill -s 0 -- -<A>` exits 0 (the session's group lives).
    - For the next 6 s, polled every 50 ms (more than one `SLOT_POLL` of 5 s), `R/events` holds no line `start <Y>`.
    - The test removes `R/hold-<X>`. `q.until` `/bin/kill -s 0 -- -<A>` fails (the session's group ended). Then, within 6 s (one `SLOT_POLL` of 5 s, plus 1 s), `R/events` holds a line `start <Y>`, and then exactly one such line.
    - `q.lines()` still has exactly those 3 lines (the queue does not start `<X> 901` again). No line of `R/shipcraft-p1.calls` or `R/shipcraft-p2.calls` has a word that equals `merge` or that starts with `--` and contains `merge`; `R/gh.calls` and `R/codex.calls` do not exist.

Every binary case removes `ORQ_SESSION` (item 029's test hygiene). Every wait polls every 50 ms with a 30 s deadline; `Running::until` also fails at once when its queue has exited, and `wait_for` watches no queue. Criterion 16's 6 s windows and the fixed waits of criteria 8 to 11 (500 ms, 1 s, 300 ms) are the only other times. Every fake hold that spans several steps allows 1200 turns (60 s), so it outlives each 30 s deadline. Every process a case starts, and every process group a fake records, is killed by a guard if it still runs at the end, also on panic.

### Locked cases the change could affect

One changes in place, none else is expected to fail:
- changed: item 030's `crates/orq-cli/tests/queue.rs` case for its criterion 23 (criterion 12 here, choice 9);
- item 030's other `queue.rs` cases: none sends a signal to the queue; their `orq queue` runs end by the idle exit, `--once`, a refusal or the guard's SIGKILL, which no handler catches. The SIGHUP probe adds one `/bin/sh` process at each start, which none of them counts;
- item 030's `crates/orq-core/tests/queue_loop.rs` (11) and item 031's `crates/orq-core/tests/queue_stale_base.rs` (8): they never call `with_stop`, so the loop is theirs. `QueueEnd` gains a variant; it is `#[non_exhaustive]`, and they only compare values;
- item 031's `crates/orq-cli/tests/queue_stale_base.rs` (7): its `orq queue` runs end by `--once` or the idle exit, with no signal; its `git` wrapper logs each `git` call, and the SIGHUP probe runs `/bin/sh`, not `git`;
- item 031's `status_stale_base.rs`, `status_base.rs` and `remote_base.rs`: `orq status` and the git adapter do not change;
- item 035's `run_lock_reader.rs`, `run_start_areas.rs`, `start_areas.rs`, `branch_files.rs`, `item_texts.rs`, `run_lock_readers.rs` and `slot_take_text.rs`: `orq run` and the adapters do not change;
- item 030's `children.rs`, `item_lock_list.rs` and `queue_lock.rs`: no adapter changes;
- `run_interrupt*.rs`, `run_resume*.rs`, `run_queue.rs` and every `orq run` case: `orq run` does not change;
- `orq-arch`'s `every_crate_follows_the_blueprint`: no crate or dependency changes (fact 11);
- `crates/orq-adapter-item-files/tests/item_areas.rs`'s `real_items_load_and_item_023_declares_item_files_while_old_fixtures_hold_whole`: this file loads with `Area: cli, queue`.

## Expected size

16 criteria, one case each: 15 new cases and 1 changed case. The RED may split criterion 4 into five cases (one per bullet), criterion 5 into two, and criterion 8 into two (its first two bullets, then the last two in a fresh fixture that sets up the same two held children). That gives at most 22. No other case changes (663 locked cases at 1a530ff).
- Criteria 7, 13, 14, 15 and 16 are controls that pass before the GREEN (facts 3, 7, 8 and 9).
- Every other case fails before the GREEN.

Budget per criterion:
- criteria 1 to 7 (`orq-core`): 1 each, at most 5 for criterion 4 and 2 for criterion 5 (at most 12);
- criteria 8 to 11 (signals): 1 each, at most 2 for criterion 8 (at most 5);
- criterion 12 (the changed case): 1 (1);
- criteria 13 to 16 (restarts, resume and slots): 1 each (4).

That is at most 22, within the 24 this item allows; 2 stay free for open decision (b). The core criteria run on item 030's fake clock in milliseconds. The binary criteria run the real `orq` with real git: criteria 8 to 11, 13 and 14 take a few seconds each, criterion 15 a few seconds, and criterion 16 about 12 s (the 6 s window and one slot poll). If the RED cannot cover a criterion within its budget, it stops before `shipcraft red` and reports.
