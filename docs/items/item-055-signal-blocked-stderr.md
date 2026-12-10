# Item 055: after a signal, orq starts no new step, even with a blocked stderr (0.2 Flow)

Area: signal

Fixes release: shipcraft-orchestrator-v0.1.0

A fix of shipped behavior, and escape E1 of spec-06 (point 4). Item 008 says that a signal while no session runs ends orq "at once" and that "nothing is committed after the signal". The watcher thread does end orq, but it waits up to 1 s for each of its last writes, and the main thread keeps going in the meantime. When orq's stderr is a full pipe that nobody reads, that second is long enough for the main thread to commit the RED, print three more progress lines and announce the GREEN. This item stops the main thread at the next git, gh or shipcraft call and at the next progress line once the signal came. It also records the escape in `docs/escapes/`, so the fix can later be reverted on a copy to build a benchmark of real defects.

Status: draft by Claude for the RED. Victor approved this item on 2026-12-09 as step 0 of the defect-prevention work: fix the escape and record it, so that the fix can later be reverted to build a benchmark of real defects. Victor also delegated the delivery of the 0.2 items autonomously. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the gate sits in the three adapters that start programs for a run: `GitCli`, `GhCli` and `ShipcraftCli` each gain a builder `with_stop(&'static AtomicBool)`. Once the flag is set, every call that would start the program parks the calling thread for good. This follows item 008 choice 6, where `AgentCli::run` parks once stopped. It is not a decorator in `orq-cli` over the core's 22 port traits, and not a change to the core (item 012 choice 12 keeps the core blind to the signal).
- choice 2: reads are gated too, not only writes. The rule is "no new git, gh or shipcraft process after the signal". It is one line per spawn site, and a read after the signal has no use: the run will never act on it.
- choice 3: both progress closures of `orq run` park once the flag is set. Before parking they release stdout's lock and call `follow(line)`, so the watcher still learns the branch, worktree, stash or PR that the line reports. The line itself is not written. Today the `--worktree` closure drops the line without `follow`, and the plain one writes it.
- choice 4: spec-06 point 4 as the owner decided it (option A of the contract draft): no new step after the signal, and exit within the bounds today's constants give: 3 s with no session running, 15 s with sessions. No watchdog is added, and item 008 is not amended to allow a step.
- choice 5: a call already running when the signal comes still finishes (item 008 Limits). So `shipcraft red` may still write its lock into the working tree; orq does not commit it.
- choice 6: the `Fixes release:` line names `shipcraft-orchestrator-v0.1.0`. PR #13 (item 008) merged as 042d9f7, and `git tag --contains 042d9f7` lists `shipcraft-orchestrator-v0.1.0` first (fact 8). No `Reported at:` line: the escape record gives the recheck date (2026-12-09), not the time the defect was first reported.
- choice 7: `Area: signal`, as the orchestrating session set it. `valid_area` accepts it. No other item names it. The fix also edits `crates/orq-adapter-shipcraft/src/lib.rs` and `crates/orq-cli/src/main.rs`, which item 054 (`Area: report, shipcraft, cli`) and item 056 (`Area: shipcraft`) edit too. The area lock does not hold them apart, so the queue may run them together and the second to merge rebases (Limits). `Area: signal, cli, git, shipcraft` would serialize them; that is left to the owner.
- choice 8: the escape record (`docs/escapes/pr13-b858b2475231-F1.md`) and its row in `docs/escapes/README.md` go into the same docs commit on main that adds this item file, before the RED. Not into the GREEN commit: the benchmark later reverts the fix, and the record must survive that revert. The README has one table, in item 056's columns: this item adds one row to it, or creates it with item 056's text when it does not exist yet (Docs).
- choice 9: the binary cases make the order of events fixed. The fake call that runs at the signal returns only after the test saw the signal's effect, and orq's stderr is a full pipe, so the watcher's exit takes about 1 s. Today's code then commits in that second; the fixed code parks.
- choice 10: no locked case changes (Existing tests).
- choice 11: in `ShipcraftPr::pr`, the gate comes before the PR body's folder is made, so a stopped `pr` leaves no file behind.

The file is `docs/items/item-055-signal-blocked-stderr.md`, so the branch is `item/055-signal-blocked-stderr`.

Sources. AGENTS.md, `.shipcraft/briefs/red.md`, the roadmap's 0.2 idea "Signals, crash and restart", spec-04 (exit codes, three-line refusals), spec-06 (point 4 and its criterion 4, which this item enforces), ADR-004 (ports and adapters; the blueprint), item 008 (choices 6 and 7, Limits, review round 1's `WRITE_BOUND`, AC 9 and 10), item 012 choice 12 (the watcher ends the journal's open attempt), item 017 (the `--worktree` progress closure and the kept line), item 032, item 038 (the repair lines `follow` reads), item 040 (header rules, `shipcraft red --fix`), item 045 (structure of a shipped-fix item), item 049 (the draft thread), item 056 (the escapes folder and its README) and item 020 (structure). The escape record `pr13-b858b2475231-F1` and its probe evidence. Code read at a39c229: `crates/orq-cli/src/main.rs` (`WRITE_BOUND` 116, `end_open_attempt_bounded` 120, `write_stderr_bounded` 135, `write_stdout_bounded` 150, `watch_signals` 184, `follow` 363, `finish` 404, `slot_notice` 444, `run_item` 458, `Checkout::run` 548, the two progress closures 922 and 943), `crates/orq-core/src/lib.rs` (the RED handover, 1700 to 1820), `crates/orq-adapter-git/src/lib.rs` (`run_full` 62, its one spawn at 90, `at` 142, `changed_since` 334, `worktree_git_dir` 626), `crates/orq-adapter-github/src/lib.rs` (`run` 54, its one spawn at 74), `crates/orq-adapter-shipcraft/src/lib.rs` (spawns at 167, 249, 392, 668, 916 and 996; `pr` 434 and `body_folder` 347), `crates/orq-adapter-agent/src/lib.rs` (`STOP_GRACE` 40, `KILL_WAIT` 44, `stop_session` 75, `DraftCli::start` 1283), `crates/orq-adapter-item-files/src/lib.rs` (`valid_area` 295), and the tests `run_interrupt.rs`, `run_interrupt_blocked.rs`, `run_draft_interrupt.rs` and `run_worktree.rs`. On main (9200c29, then docs only up to 1bf8736) items 052 and 053 moved the `main.rs` lines: by 2 up to `Checkout::run`, and the closures now sit at 956 and 977. Item 052's `card_gate_refusal` (786 on main) and `item_lock` build their own `GitCli` before the watcher is installed (936 on main) and stay ungated. The three adapters are unchanged between a39c229 and main.

## Discovery card

- Problem:
  - With orq's stderr a full pipe, a SIGTERM to `orq run` while `shipcraft red` runs lets orq commit the RED, print `orq: commit:`, `orq: red committed:` and `orq: green started:`, and only then exit 143 (fact 1). Item 008 says nothing is committed after the signal.
  - The same holds when the signal comes during `shipcraft status` (orq then creates the item branch), during a git read right before the commit (no progress line comes between the read and the commit), during a git read right before `shipcraft status` (fact 10), and with `--worktree` (fact 2).
  - The window is every wait of the watcher before its exit: stopping a live `--draft` session (up to 6 s), ending the journal row (up to 1 s), and the stdout and stderr writes (up to 1 s each). A blocked stderr is only the easiest to reproduce. A script whose log reader stopped, or a supervisor whose pipe is full, is enough to get there.
- Success signal: with fakes and orq's stderr a full pipe that nobody reads:
  - a SIGTERM while `shipcraft red`, `shipcraft status` or a git read runs ends orq with 143 within 3 s, with no commit and no branch made after the signal, no progress line after the signal, and no git or shipcraft process started after the signal;
  - with stderr a regular file, the same signal gives today's result (a control);
  - `GitCli`, `GhCli` and `ShipcraftCli` built `with_stop` start no program once the flag is set, and do start it before.
- Out of this item: see Limits.
- Process:
  - Before the RED: the orchestrating session commits this file, `docs/escapes/pr13-b858b2475231-F1.md` and this item's row of `docs/escapes/README.md` on main (choice 8; Docs).
  - The RED writes four new test files: `crates/orq-cli/tests/run_interrupt_gate.rs`, `crates/orq-adapter-git/tests/git_stop.rs`, `crates/orq-adapter-github/tests/gh_stop.rs` and `crates/orq-adapter-shipcraft/tests/shipcraft_stop.rs`. No fixture is added, and no locked test changes.
  - The RED adds three stubs, one `with_stop` per adapter, each returning `self` unchanged (Frozen interface).
  - Before `shipcraft red`, the RED runs `cargo test -p orq-cli --no-fail-fast --test run_interrupt_gate` and `cargo test --no-fail-fast -p orq-adapter-git -p orq-adapter-github -p orq-adapter-shipcraft --test git_stop --test gh_stop --test shipcraft_stop`, and sees 8 cases fail and 1 pass across both commands. The failing ones: criteria 1 and 3 to 9. The passing one: criterion 2 (a control).
  - The RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`, then the exact command its prompt carries (item 040 choice 5), `shipcraft red --fix --fixes-release shipcraft-orchestrator-v0.1.0`, and commits the tests, the stubs and the lock in one commit, `test: RED for item 055`.
  - The GREEN adds the gate to the three adapters, builds them `with_stop(&INTERRUPTED)` in `orq-cli`, makes the two progress closures park, writes the docs of the GREEN (Docs), and makes one commit.

## Measured for this item

Facts 1 to 7 were checked on 2026-12-09 on macOS with the `orq` binary built from a39c229 (`cargo build -p orq-cli`). Facts 10 and 11 were checked the same day with `orq` built from main (code as at 9200c29). All runs used throwaway repositories under a scratch folder, all deleted afterwards. Only fakes ran: `shipcraft`, `codex` and `claude` scripts on PATH, and for some variants a `git` script that runs the real git. No codex or claude session started. stderr was a FIFO filled by `yes` and never read ("pipe"), or a regular file ("file").

1. The escape reproduces on a39c229. The escape record's script (Docs, the record's Reproduction) gave, in pipe mode (one run here; the record's own recheck had 3 of 3), exit 143 after 1.02 s, the RED commit on `item/002-rounds-and-sha` (1 commit after main), and these stdout lines after `orq: red ended: exit 0`, all printed after the signal: `orq: shipcraft red: locked .shipcraft/locks/66a3beb6a1da.json`, `orq: commit: test: RED for item 002`, `orq: red committed: lock .shipcraft/locks/66a3beb6a1da.json`, `orq: green started: claude`. In this item's own probe (fact 2), the fake `shipcraft` also recorded a second `status` call after the signal. `claude` never ran: `AgentCli::run` parks once stopped. In file mode: exit 143 after 0.01 s to 0.03 s, no commit, stdout ending at `orq: red ended: exit 0`, and the three-line refusal on stderr.
2. Three more variants, with a deterministic probe (a shell script, the model for criteria 1, 3, 5 and 6): the fake call that runs at the signal waits until the probe saw the journal's `interrupted` end row (or, before the branch, 0.3 s after the signal), then returns. 5 runs each, pipe and file; the loop counted the exit code and the commits or the branch, and one run of each printed the stdout, the calls and the journal quoted here:
   - `red` (the escape): pipe 5 of 5 committed; file 0 of 5.
   - `status`: the first `shipcraft status` holds. Pipe 5 of 5 created `item/002-rounds-and-sha` and printed the item, branch and `red started` lines after the signal; file 0 of 5 (no branch, empty stdout).
   - `worktree` (`orq run … --worktree`, signal during `shipcraft red`): pipe 5 of 5 committed the RED on the item branch in the worktree; the closure dropped the progress lines, so stdout looked right. File 0 of 5.
   - `lsread`: the fake codex writes the lock itself, so orq runs no `shipcraft red`; a `git` script on PATH holds orq's `git ls-tree … .shipcraft/locks/66a3beb6a1da.json` (the `is_committed` check right before the commit). Pipe 5 of 5 committed; the git calls after the held one were `add --all`, `commit -m test: RED for item 002`, `status`, `diff`, `rev-parse`. No progress line comes between that read and `git add`, so a gate on progress lines alone would not stop it. File 0 of 5.
3. In every pipe run, the journal's last row was the RED attempt's `end` row with `"result":"interrupted"` and `"red_commit":null`, while the repository held the RED commit: the journal and the repository disagreed.
4. Where the window comes from. After the signal the watcher (`watch_signals`) stops the draft and the agent session, stops a notify program, ends the journal's open attempt (at most `WRITE_BOUND`, 1 s), reads the branch, repair, PR and fix state that `follow` keeps, takes the exit lock, writes the kept-worktree line to stdout (at most 1 s, `--worktree` only) and the refusal to stderr (at most 1 s), then exits. The main thread reads `INTERRUPTED` only in `finish`, in `Checkout::run` after the inner run, in `slot_notice` and in the `--worktree` closure. Nothing stops it at a git, gh or shipcraft call.
5. The exit bounds from the constants. With no session running: at most 3 s (three bounded waits of 1 s). With one session: `STOP_GRACE` 3 s plus `KILL_WAIT` 3 s plus 3 s, about 9 s. With a draft and a session: about 15 s. These are spec-06 point 4's bounds. Measured with no session: 1.01 s to 1.03 s in pipe mode, 0.01 s to 0.03 s in file mode.
6. Spawn sites: `GitCli` starts git in one place (`run_full`; `at` and `worktree_git_dir` make new `GitCli` values for another folder, by struct literal). `GhCli` starts gh in one place (`run`). `ShipcraftCli` starts shipcraft in six places: `status`, `red` (and `red_fix`), `pr`, `redo`, `delivery` and `check`. `roles`, `brief` and `lock_files` read files and start nothing. `pr` makes the body's folder and writes the body before its spawn, and removes the folder only after the spawn returns. The draft thread (`DraftCli::start`) runs only `AgentCli::run`; every `DraftTree` git call runs on the main thread.
7. A first prototype of choices 1 to 3 on a copy of a39c229, never committed: 90 lines added and 12 removed in four files. With it:
   - every variant of fact 2 gave 0 of 5 commits in pipe and in file mode, and `status` gave no branch (the other three create the branch before the signal, as they should); stdout ended at `orq: red ended: exit 0` (`red`, `lsread`), was empty (`status`), or ended with the watcher's kept line (`worktree`); no git call followed the held `ls-tree`; the fake `shipcraft` recorded no call after the signal; the journal's last row stayed the interrupted `end` row; exit 143 after 1.01 s to 1.03 s;
   - the 16 `orq-cli` test files that send signals (`queue`, `queue_signals`, `run_draft_interrupt`, `run_fix`, `run_interrupt_startup`, `run_interrupt`, `run_interrupt_blocked`, `run_item_lock`, `run_mechanical`, `run_journal`, `run_queue`, `run_pr`, `run_repair_gaps`, `run_repair_resume`, `run_worktree`, `run_resume`; 79 cases) passed, and so did every test of `orq-adapter-git`, `orq-adapter-github`, `orq-adapter-shipcraft` and `orq-arch`;
   - `cargo clippy --workspace --all-targets --locked -- -D warnings` was clean; `cargo fmt` moved one `use` line;
   - criteria 1, 3, 5 and 6 were measured with the shell probe of fact 2, not as Rust tests. Criteria 7 to 9 were written as Rust tests against that prototype: each passed (criterion 9 3 of 3 runs), and each failed with its adapter's gate removed (a stopped call returned at once: `create_branch`, `blocking_review`, `red_fix`);
   - a first draft of criterion 9 failed on the prototype because `delivery()` returns `Ok(None)` before its spawn when the project has no `.shipcraft.toml`; criterion 9's project holds one.
8. The release. `git log -1 042d9f7` is "feat(cli): orq stops the running agent session when it is interrupted (#13)". `git tag --contains 042d9f7 --sort=v:refname` lists `shipcraft-orchestrator-v0.1.0` first.
9. `Area: signal`: `valid_area("signal")` holds (1 to 40 of `a`-`z`, `0`-`9`, `-`, `_`, starting with a letter). `item_areas` and `item_card` pass with this file in `docs/items/`.
10. The shipcraft gate needs its own case. The probe of criterion 4 (the session commits the RED itself, so orq runs no `shipcraft red`; a `git` script holds the second `git diff --name-only -z --no-renames refs/heads/main...HEAD --` after the session ended; release after the journal's interrupted row). On main, pipe mode, 4 of 4 runs: the fake `shipcraft` recorded `status` twice, stdout went on with `orq: red committed: lock .shipcraft/locks/66a3beb6a1da.json` and `orq: green started: claude`, exit 143 after 1.03 s to 1.21 s. In file mode: `status` once, stdout ending at `orq: red ended: exit 0`. The git calls before the held one were `symbolic-ref --quiet HEAD`, the first `diff`, and `status --porcelain=v1 …`. In the core, that second `changed_since` is followed directly by `ShipcraftRead::status`, with no line and no other call between them (lib.rs 1787 and 1788 at a39c229).
11. A second prototype, on main, never committed: choices 1 to 3, 11 and the follow-then-park closures, 79 lines added and 5 removed in the four files. With it:
    - the probe of criterion 4 gave, 3 of 3: `status` once, stdout ending at `orq: red ended: exit 0`, the held `diff` as the last git call, exit 143 after 1.01 s to 1.02 s. With `ShipcraftCli` left unwired in `run_item` (git and the closures gated), it recorded `status` twice: the case catches it;
    - the `--worktree` variant, in file mode on the code before the fix, recorded `status`, `status`, `red` before the signal (the outer run and the inner run each read the status once);
    - the same 16 signal test files (79 cases) and every test of `orq-adapter-git`, `orq-adapter-github`, `orq-adapter-shipcraft` and `orq-arch` passed;
    - not measured, reasoned from the code: the `pr` gate before `body_folder` leaves `<case root>/tmp` empty (criterion 9), and `worktree_git_dir` parks once its copied flag is set (criterion 7). No Rust test was written on this prototype.

## Choices

1. Where the gate sits (Status choice 1). The watcher cannot pause another thread, so the gate must be on the side of the thread that acts: the main thread (the draft thread only runs the agent, which already parks once stopped). Three places were weighed:
   - progress lines only: fact 2's `lsread` variant commits with no progress line between the signal and `git add`. Not enough alone.
   - a decorator in `orq-cli` over every port the run gets from `GitCli`, `ShipcraftCli` and `GhCli`: 22 traits and about 55 forwarding methods, plus the default methods each adapter overrides. Large, and a trait method added later would bypass it silently.
   - the adapters' spawn sites: 8 sites in all (fact 6). One builder per adapter, one gate per site. A method added later goes through the same sites. This is the choice, and it matches `AgentCli`, which already parks once stopped (item 008 choice 6).
   The flag is `orq-cli`'s `INTERRUPTED`, which the signal handler sets at once (item 008 choice 7). So the gate holds from the moment the signal arrives, before the watcher does anything.
2. Park, not fail (Status choice 1). A gated call never returns. If it returned an error, the core would build its own refusal, and on some paths it would act on the error first (for example remove a worktree or restore a stash). `finish` would then drop the refusal, but the action would already be done. A parked thread does nothing more, and the watcher's `process::exit` ends it.
3. Reads too (Status choice 2). Gating only the calls that write would need a list per adapter, and a mistake in it is silent. "No new process" needs no list. The cost is nothing: after the signal, orq will exit within the bounds of fact 5 whatever it reads.
4. The progress closures (Status choice 3). A progress line after the signal tells the person something happened that the run will not finish (fact 1 printed `orq: green started: claude`). Both closures check the flag before they write and park when it is set. They release stdout's lock before parking: the watcher writes the kept-worktree line under that lock (`write_stdout_bounded`), and a closure parked with the lock would make that line wait its full second and then be lost. They call `follow(line)` before parking: `follow` is the only writer of the branch, worktree, repair, PR and fix state the watcher reads for its refusal, and a line reports a step already done (a branch made, a stash pushed). Without it, a `git stash push` that was running at the signal would be missing from the refusal. `follow` only updates `orq-cli`'s statics and starts nothing. `slot_notice` keeps returning without a line (its callers then reach a gated call or the stopped agent runner).
5. What stays ungated. The watcher's own calls (`DraftRunner::stop`, `AgentCli::stop_session`, the notifier's stop, `end_open_attempt`, the bounded writes) use none of the three adapters, and must not wait on the gate: the journal must still end the open attempt as interrupted (criteria 1, 3, 4 and 6 check its last row). `AgentCli` keeps its own rule: it parks once `stop_session` ran. spec-06 lists "an agent start" among the calls that park; every session start comes after a gated git or shipcraft call, so this item does not gate `AgentCli` by the flag. The journal, the item files, the slot files and the notify program are not gated (Limits).
6. Values made from a gated `GitCli` keep the gate: `at(path)` (used by `DraftTree`) and `worktree_git_dir` copy the flag. Criterion 7 calls `DraftTree::head_at`, which goes through `at`, and `Worktrees::worktree_git_dir`.
7. The flag is read at each call, not when the adapter is built: the adapters are built before the run starts, long before any signal. Criteria 7 to 9 run a call first with the flag unset (it must start the program), then set the flag and call again.
8. The bounds (Status choice 4). No watchdog is added. The binary cases assert exit 143 within 3 s of the signal, with no session running, as spec-06 point 4 and its criterion 4 say: fact 5 gives at most 3 s, and the runs measured 1.01 s to 1.21 s. The locked cases of item 008 are looser (4 s idle and 7 s with a session in `run_interrupt_blocked.rs`). spec-06's 15 s bound with sessions gets no new case here (Limits).
9. The cases (Status choice 9). Fact 2's probe is the model. A fixed sleep in the fake would be fragile both ways: a signal sent late could find the call already returned, and the fixed code would then commit before the signal. So the held call waits for a release file that the test writes after the signal's first visible effect: the journal's interrupted `end` row when an attempt is open, else at once with a 0.3 s sleep in the fake. The buggy code then has the rest of the watcher's 1 s stderr wait to act, which facts 2 and 10 show it always uses. Each failing case also asserts the earliest effect, not only the commit: stdout has no later line, and the fake git or shipcraft recorded no later call.
10. Why adapter cases too (criteria 7 to 9). The binary cases reach git and shipcraft only. `GhCli` runs after a signal only in the PR stage, where a case would need the whole PR flow; criterion 8 locks its gate directly. Criterion 9 calls all six shipcraft sites, so a GREEN that gates only `status` and `red` fails. Criterion 4 is the binary case that fails when `run_item` does not pass the flag to `ShipcraftCli` (fact 11).
11. The release (Status choice 6). `--fixes-release` takes the first release that shipped the defect: the bounded write came with PR #13's review round 1, in v0.1.0.
12. The escape record (Status choice 8). The repository is public. The record holds the reproduction (the probe's source), the pre-fix sha, observed and expected output, the root cause, the files the fix changes, the tests that catch it and how to rebuild the defect, with `<tmp>` for temporary paths and no local or private detail. Item 056 also records an escape and defines the README's text and columns; this item uses them, so the folder has one table.
13. The rebuild recipe. PRs merge as one squashed commit that holds the tests, the lock and the code. Reverting that commit's product files would also remove the three `with_stop` stubs, and the tests would not compile. So the record says: restore the four files from the fix commit's parent, add the stubs back (their text is in the record), and keep the tests. The RED commit's sha is also recorded after the merge.

## Behavior

### The adapters (`orq-adapter-git`, `orq-adapter-github`, `orq-adapter-shipcraft`)

- `GitCli`, `GhCli` and `ShipcraftCli` each hold an optional stop flag, `None` by default. `with_stop(flag)` sets it.
- Right before each spawn site starts its program (fact 6), the adapter reads the flag with `Ordering::SeqCst`. When it is set, the calling thread parks for good (`loop { std::thread::park() }`): the call never returns, and no process starts. When it is unset, or when no flag was given, nothing changes.
- In `ShipcraftPr::pr`, the gate comes right after the project check and before the body's folder is made: a stopped `pr` makes no folder and writes no body.
- Other checks that come before the spawn today (a project that is not a directory, a missing `.shipcraft.toml` for `delivery`) stay where they are and keep their results.
- `GitCli::at` and `worktree_git_dir` copy the flag into the `GitCli` they make.
- No other behavior of the adapters changes: arguments, environment, working folder, errors and outputs are today's.

### The command line (`orq-cli`)

- `run_item` builds `ShipcraftCli`, `GitCli` and `GhCli` with `.with_stop(&INTERRUPTED)`. The `--worktree` path's own `GitCli` (given to `WorktreePorts`) gets it too.
- Only these do. `card_gate_refusal`, `item_lock`, `draft_refusal` and `orq run --dry-run` run before the watcher is installed and stay ungated. `orq status`, `orq report`, `orq queue` and `orq pending` do not build their adapters `with_stop` and do not change.
- Both progress closures of `orq run` (with and without `--worktree`) take stdout's lock, then read `INTERRUPTED`. When it is set, they release the lock, call `follow(line)`, and park for good; the line is not written. Otherwise they write the line and then call `follow(line)`, as today.
- The watcher, `follow`, `finish`, `Checkout::run` and `slot_notice` do not change.

After a SIGTERM while `shipcraft red` runs (no session running), with stderr a full pipe, stdout is exactly:

```text
orq: item 002: CI and review rounds, tied to the commit SHA (0.1 Pilot)
orq: branch item/002-rounds-and-sha created from main
orq: red started: codex (gpt-6.1-sol, effort medium)
orq: red ended: exit 0
```

No commit is made on `item/002-rounds-and-sha`. `shipcraft red` itself finishes and its lock file stays uncommitted in the working tree. orq exits 143 within 3 s. With stderr a regular file, stderr is item 008's refusal:

```text
orq refused: orq run was interrupted
Why: orq got SIGTERM while no agent session ran
Next: set aside the session's files (git stash push --include-untracked), then git switch main && git branch -D item/002-rounds-and-sha to start over (this drops any commit on item/002-rounds-and-sha), or finish the item by hand on item/002-rounds-and-sha
```

### Docs

In the docs commit before the RED (Status choice 8), by the orchestrating session:
- `docs/escapes/pr13-b858b2475231-F1.md`, exactly the text in "The escape record" below, without the outer four-backtick fences.
- `docs/escapes/README.md`:
  - if it exists, one row added at the end of its table, exactly the row below; no other line changes;
  - if it does not exist, it is created with item 056's text (item 056, Behavior, "Docs in the GREEN commit", `docs/escapes/README.md`), from its first line through the table's separator line `|---|---|---|---|---|---|---|`, followed by the row below. Item 056's own row is not written here.
- `docs/README.md`: if its folder table has no `escapes/` row, item 056's row is added right after the `items/` row, exactly: ``| `escapes/` | Defects that passed review and were found later, each with its reproduction and pre-fix sha, kept as a benchmark |``. If the row exists, nothing changes.
- The row, in item 056's columns (`Escape | Pre-fix sha | Probe sha | PR final sha | Severity | Release | Fixed by`):

```text
| [pr13-b858b2475231-F1](pr13-b858b2475231-F1.md): after SIGTERM with a blocked stderr, orq commits the RED and starts the next step | a39c229a5727 | b858b2475231 | 68d253878771 | wrong_result | shipcraft-orchestrator-v0.1.0 | item 055 |
```

- Check before the commit: `grep -rnE '/Users/|/home/|/private/|/var/folders/|/tmp/|~/' docs/escapes` prints nothing, and ``grep -c '^| `escapes/` |' docs/README.md`` prints 1.

In the GREEN commit (mechanical):
- `docs/specs/spec-04-cli.md`: the `- Exit codes:` bullet of the `orq run` section (the first one, which names "128 + the signal's number when orq run is interrupted") gains, at its end: "After the signal, `orq run` starts no new git, gh or shipcraft process and prints no new progress line; a call already running finishes. It then exits within 3 s with no session running and within 15 s with sessions (spec-06 point 4; item 055)."
- `docs/items/item-008-interrupt.md`: one line right after its Limits bullet that starts "- Programs orq starts in its own process group": "- Corrected by item 055: after the signal, the main thread parks at its next git, gh or shipcraft call and at its next progress line, so nothing is committed after the signal even while the watcher's bounded writes wait." Nothing else in that file changes.

After the merge, a mechanical commit fills the record's `Fix commit:` line with the merge commit's full sha and its `RED commit:` line with the RED commit's full sha from the PR's history. The README's table does not change then.

#### The escape record

````markdown
# pr13-b858b2475231-F1: after SIGTERM with a blocked stderr, orq commits the RED and starts the next step

- PR: #13 (item 008), merged as 042d9f7. The probe ran on b858b2475231; the PR's last head was 68d253878771.
- Pre-fix sha: a39c229a5727f1f4ba4aa7b54c2a1cbb35761d08 (main, rechecked on 2026-12-09). It reproduced 3 of 3 times there; the control passed.
- Shipped in: shipcraft-orchestrator-v0.1.0.
- Severity: wrong_result. An extra commit lands on the item branch after the signal. No crash and no data loss.
- Rule: `docs/items/item-008-interrupt.md`, choice 7 and the success signal: a signal while no session runs makes orq stop no process and end at once, with the refusal and 128 + the signal's number; "nothing is committed after the signal". spec-06 point 4 states it for every step.
- Fixed by: item 055 (`docs/items/item-055-signal-blocked-stderr.md`).
- Fix commit: pending.
- RED commit: pending.

## Reproduction

Run as `repro.sh <orq binary> <checkout>/crates/orq-cli/tests/fixtures` (pipe mode, the defect), and again with a third argument `file` (the control: stderr is a regular file). It uses only the `orq run` command line and fake `shipcraft`, `codex` and `claude` programs on PATH. It needs `bash`, `perl`, `git`, `mktemp`, `mkfifo`, `yes` and `pkill`.

```bash
#!/bin/bash
# Usage: repro.sh <orq binary> <orq checkout's crates/orq-cli/tests/fixtures> [file]
# SIGTERM to orq alone while the fake `shipcraft red` runs. stderr is a FIFO that is
# full and never read (default), or a regular file when the third argument is "file" (control).
ORQ=$1; FX=$2; MODE=${3:-pipe}
LOCK=.shipcraft/locks/66a3beb6a1da.json
R=$(mktemp -d); R=$(cd "$R" && pwd -P)
P="$R/project"; mkdir -p "$P" "$R/bin" "$R/hooks" "$R/home" "$R/tmp"
export HOME=$R/home XDG_CONFIG_HOME=$R/home GIT_CEILING_DIRECTORIES=$R
cd "$P"; git init -q -b main; git config user.name t; git config user.email t@e.invalid
git config commit.gpgsign false; git config core.hooksPath "$R/hooks"
cp "$FX/shipcraft.toml" .shipcraft.toml; mkdir -p docs/items .shipcraft/briefs
cp "$FX/item-002-rounds-and-sha.md" docs/items/; cp "$FX/brief-red.md" .shipcraft/briefs/red.md
cp "$FX/brief-green.md" .shipcraft/briefs/green.md; echo 'ignored/' > .gitignore
git add -A; git commit -qm baseline
cat > "$R/bin/shipcraft" <<S
#!/bin/sh
case "\$1" in
status) if [ -f '$LOCK' ] && /usr/bin/cmp -s '$LOCK' '$FX/lock-open.json'; then cat '$FX/status-open-lock.txt'; else cat '$FX/status.txt'; fi ;;
red) mkdir -p .shipcraft/locks; cp '$FX/lock-open.json' '$LOCK'; cat '$FX/red-stdout.txt'; cat '$FX/red-stderr.txt' >&2
     printf '%s\n' "\$\$" > "$R/shipcraft.ready"; /bin/sleep 0.5 ;;
*) exit 97 ;;
esac
S
cat > "$R/bin/codex" <<S
#!/bin/sh
mkdir -p crates/demo/tests; printf 'RED test\n' > 'crates/demo/tests/red case.rs'
out=; while [ \$# -gt 0 ]; do if [ "\$1" = -o ] && [ \$# -gt 1 ]; then out=\$2; fi; shift; done
cat '$FX/codex-red-last-message.txt' > "\$out"; cat '$FX/codex-red-events.jsonl'; exit 0
S
printf '#!/bin/sh\nprintf run >> "%s/claude.runs"\nexec /bin/sleep 300\n' "$R" > "$R/bin/claude"
chmod +x "$R/bin/"*
if [ "$MODE" = file ]; then exec 3>"$R/stderr"; else
  mkfifo "$R/err"; exec 3<>"$R/err"; ( exec yes xxxxxxxx >&3 ) & FILL=$!; sleep 1; fi
PATH="$R/bin:$PATH" TMPDIR=$R/tmp perl -e 'setpgrp(0,0); exec @ARGV' "$ORQ" run "$P" 002 >"$R/stdout" 2>&3 & ORQPID=$!
until [ -s "$R/shipcraft.ready" ]; do sleep 0.05; done
START=$(perl -MTime::HiRes=time -e 'print time')
kill -s TERM $ORQPID; wait $ORQPID; CODE=$?
END=$(perl -MTime::HiRes=time -e 'print time')
echo "mode: $MODE  exit: $CODE after $(perl -e "printf '%.2f', $END-$START")s"
echo "--- stdout"; cat "$R/stdout"
echo "--- branch: $(git branch --show-current)  commits main..HEAD: $(git rev-list --count main..HEAD)  subject: $(git log -1 --format=%s)"
[ "$MODE" = file ] && { echo "--- stderr"; cat "$R/stderr"; }
echo "--- claude.runs: $(cat "$R/claude.runs" 2>/dev/null || echo absent)"
[ -n "$FILL" ] && kill -9 $FILL 2>/dev/null; pkill -9 -g $ORQPID 2>/dev/null; exec 3>&-
rm -rf "$R"
```

The fake `shipcraft red` sleeps a fixed 0.5 s, so a heavily loaded machine can miss the window. The locked tests hold the call until the test saw the signal's effect instead.

## Observed at the pre-fix sha (pipe mode)

```text
mode: pipe  exit: 143 after 1.02s
--- stdout
orq: item 002: CI and review rounds, tied to the commit SHA (0.1 Pilot)
orq: branch item/002-rounds-and-sha created from main
orq: red started: codex (gpt-6.1-sol, effort medium)
orq: red ended: exit 0
orq: shipcraft red: locked .shipcraft/locks/66a3beb6a1da.json
orq: commit: test: RED for item 002
orq: red committed: lock .shipcraft/locks/66a3beb6a1da.json
orq: green started: claude
--- branch: item/002-rounds-and-sha  commits main..HEAD: 1  subject: test: RED for item 002
--- claude.runs: absent
```

The four lines after `red ended`, and the RED commit, all come after the SIGTERM. `claude` never runs, because the agent runner parks once stopped, but orq got as far as announcing it. The journal's last row is the RED attempt's `end` row with `"result":"interrupted"` and `"red_commit":null`, although the commit landed.

## Expected (what the control gives)

```text
mode: file  exit: 143 after 0.01s
--- stdout
orq: item 002: CI and review rounds, tied to the commit SHA (0.1 Pilot)
orq: branch item/002-rounds-and-sha created from main
orq: red started: codex (gpt-6.1-sol, effort medium)
orq: red ended: exit 0
--- branch: item/002-rounds-and-sha  commits main..HEAD: 0  subject: baseline
--- stderr
orq refused: orq run was interrupted
Why: orq got SIGTERM while no agent session ran
Next: set aside the session's files (git stash push --include-untracked), then git switch main && git branch -D item/002-rounds-and-sha to start over (this drops any commit on item/002-rounds-and-sha), or finish the item by hand on item/002-rounds-and-sha
--- claude.runs: absent
```

So: exit 143, and no progress line and no commit that orq starts after the signal, whatever stderr is.

## Root cause (line numbers at the pre-fix sha)

- `crates/orq-cli/src/main.rs:184` `watch_signals`: after the signal, the watcher stops the sessions, ends the journal's open attempt (at most 1 s, `end_open_attempt_bounded`, line 120), writes the kept-worktree line to stdout (at most 1 s) and the refusal to stderr (at most 1 s, `write_stderr_bounded`, line 135), then calls `std::process::exit`. With stderr a full pipe, that last wait takes the whole second. Stopping a live draft session can add up to 6 s more.
- The main thread is not stopped meanwhile. Only `finish` (line 404), `Checkout::run` (line 548), `slot_notice` (line 444) and the `--worktree` progress closure (line 922) read the interrupted flag. The plain progress closure (line 943) does not, and neither do the git, gh and shipcraft adapters that `run_item` (line 458) builds.
- So when `shipcraft red` returns, the core goes on: `crates/orq-core/src/lib.rs:1764-1769` stages and commits the RED, then prints `orq: commit:`, then `orq: red committed:` (line 1818), and starts the GREEN. It stops only where the agent runner parks.
- With stderr a regular file, the write returns at once and the process exits before `shipcraft red` returns, so the defect does not show.

Same root, also measured at the pre-fix sha: a SIGTERM during `shipcraft status` lets orq create the item branch; with `--worktree`, the closure drops the progress lines but the RED commit still lands; when the session left the lock itself, the commit follows a git read with no progress line in between; and when the session committed the RED itself, a second `shipcraft status` follows a git read with no progress line in between.

## The fix and its tests

Files the fix changes: `crates/orq-adapter-git/src/lib.rs`, `crates/orq-adapter-github/src/lib.rs`, `crates/orq-adapter-shipcraft/src/lib.rs` and `crates/orq-cli/src/main.rs`. Each adapter gains `with_stop`, and its spawn sites park once the flag is set; `orq run` passes its interrupted flag, and its progress closures park.

Tests that catch it: `crates/orq-cli/tests/run_interrupt_gate.rs` (criteria 1 and 3 to 6 of item 055; criterion 2 is a control), and `crates/orq-adapter-git/tests/git_stop.rs`, `crates/orq-adapter-github/tests/gh_stop.rs` and `crates/orq-adapter-shipcraft/tests/shipcraft_stop.rs` (criteria 7 to 9).

## Reverting for a benchmark

The PR merged as one squashed commit that holds the tests and the fix, so reverting that commit's product files would also remove the builders the tests call. On a copy of the repository, at the fix commit:

1. `git checkout <fix commit>^ -- crates/orq-adapter-git/src/lib.rs crates/orq-adapter-github/src/lib.rs crates/orq-adapter-shipcraft/src/lib.rs crates/orq-cli/src/main.rs`
2. Add back the RED's three stubs, each in its crate's `src/lib.rs`, with `use std::sync::atomic::AtomicBool;` at the top of each file:

```rust
impl GitCli {
    pub fn with_stop(self, _stop: &'static AtomicBool) -> GitCli {
        self
    }
}
impl GhCli {
    pub fn with_stop(self, _stop: &'static AtomicBool) -> GhCli {
        self
    }
}
impl ShipcraftCli {
    pub fn with_stop(self, _stop: &'static AtomicBool) -> ShipcraftCli {
        self
    }
}
```

3. Keep the tests. They build, and criteria 1 and 3 to 9 fail; criterion 2 passes. The same files at the RED commit (`git checkout <RED commit> -- <the four files>`) give the same result.
````

## Limits and open points for later items (not tested here)

- A call already running at the signal finishes (item 008 Limits). `shipcraft red` can still write its lock into the working tree, a `git commit` already running lands with its hook, and a `shipcraft pr` already running can push and open the PR (item 009 choice 4 keeps it running). Item 048's `shipcraft check` running at the signal may close the lock in the working tree; the close commit does not follow. The Next line's `git stash push --include-untracked` sets aside an uncommitted lock.
- A gate that read the flag just before the signal still starts its program: that call counts as one already running.
- The watcher reads the branch, repair, PR and fix state after it stopped the sessions and ended the journal row. A call that is still running then (a `git stash push` or `git stash pop` in a repair, a branch creation, `shipcraft pr`) can finish after the watcher read that state, so the refusal may not name what it made, or may name a stash already popped. This race exists today. Before following the Next line, check `git stash list` and `git branch`.
- Not gated, and no case: the journal rows the main thread writes between the signal and its next gated call; the slot files `--queue` takes (released when the process ends); the notify program: after the watcher stopped it, a gh read that was running at the signal can finish and the main thread can start a new notify program during the merge wait (item 020), so an orphan notification after the refusal is possible; file reads and writes of `ItemFiles` and the pack store. A later item can give `CommandNotifier` the same `with_stop`, or gate the others, if a probe shows a row or a notification after a signal.
- `orq queue` itself is unchanged: after a signal it starts no new child already (item 032), and its children are `orq run` processes, which get this fix.
- Every wait in the watcher is bounded, and when a writer thread cannot start the wait is skipped, so the watcher always reaches `process::exit`. The main thread must park holding none of the locks the watcher takes (`EXIT`, `BRANCH`, `REPAIR`, `PR_STAGE`, `FIX_ROUND`, `WORKTREE`, `WORKTREE_RUN`, stdout's lock, the journal's state). A GREEN keeps it so: no gated call while one of these is held.
- Exit bounds (Status choice 4): 3 s with no session running, checked by every binary case here. spec-06's 15 s bound with sessions has no new case: the locked `run_interrupt_blocked.rs` case `blocked_stderr_does_not_delay_idle_or_red_interrupt_exit` sends SIGINT while the fake codex session runs, with stderr a full pipe, and asserts exit 130 within 7 s and the codex process gone. It does not check that no session starts after the signal; here every binary case checks that `claude.runs` does not exist.
- The cases depend on the watcher's 1 s stderr wait to keep the pre-fix code alive long enough to show the defect. If `WRITE_BOUND` becomes shorter, the cases still pass on fixed code (they never require orq to stay alive), but they may stop failing on the reverted fix; the benchmark then needs a longer hold in the fakes.
- No case checks that `orq-cli` passes the flag to `GhCli` (PR stage only) or to the `--worktree` path's own `GitCli`, that the `--worktree` closure parks rather than returns, that a closure releases stdout's lock before it parks, or that it calls `follow` first. The review checks the two `with_stop(&INTERRUPTED)` calls and both closures in `main.rs`.
- This item edits `crates/orq-adapter-shipcraft/src/lib.rs` and `crates/orq-cli/src/main.rs` but declares only `signal`. Item 054 (`Area: report, shipcraft, cli`) edits both files, and item 056 (`Area: shipcraft`) edits the first and `docs/escapes/README.md`. The queue may run them together; the second to merge rebases. Items 052 and 053 are merged (9200c29, 4e6f01e); the RED starts from main after them.
- Live check: none needed. The rule is about orq's own threads and the programs it starts; the fakes stand for git, gh and shipcraft exactly where the gate sits, and no agent or network is involved.
- Windows is not supported (unchanged).

## Frozen interface

Three new public builders, one per adapter. The RED adds them as stubs that return `self` unchanged; the GREEN fills them. Each takes the flag by `&'static AtomicBool` (`std::sync::atomic::AtomicBool`), because the flag orq passes is the static `INTERRUPTED`.

```rust
// crates/orq-adapter-git/src/lib.rs
impl GitCli {
    /// Item 055: once `stop` is set, every call that would start git parks the calling thread
    /// for good instead, and no git starts; orq's signal watcher then ends the process. The
    /// flag is read at each call. Values this one makes for another folder keep the flag.
    /// Only for a process whose signal watcher exits it (orq run); a caller without one must
    /// not pass a flag.
    pub fn with_stop(self, stop: &'static AtomicBool) -> GitCli;
}

// crates/orq-adapter-github/src/lib.rs
impl GhCli {
    /// Item 055: once `stop` is set, every call that would start gh parks the calling thread
    /// for good instead, and no gh starts. The flag is read at each call. Only for a process
    /// whose signal watcher exits it (orq run).
    pub fn with_stop(self, stop: &'static AtomicBool) -> GhCli;
}

// crates/orq-adapter-shipcraft/src/lib.rs
impl ShipcraftCli {
    /// Item 055: once `stop` is set, every call that would start shipcraft parks the calling
    /// thread for good instead, and no shipcraft starts; a stopped `pr` writes no body. The
    /// flag is read at each call. Only for a process whose signal watcher exits it (orq run).
    pub fn with_stop(self, stop: &'static AtomicBool) -> ShipcraftCli;
}
```

A stub's argument is `_stop` (AGENTS.md). The tests also call, unchanged on main: `GitCli::with_program`, `GhCli::with_program`, `GhCli::with_environment`, `ShipcraftCli::with_program`, `ShipcraftCli::with_temp_dir`; the port methods `VcsRead::current_branch`, `VcsWrite::create_branch`, `VcsWrite::commit`, `DraftTree::head_at`, `Worktrees::worktree_git_dir`, `Hosting::pull_request`, `Hosting::pull_request_number`, `Hosting::statuses`, `ReviewNotes::blocking_review`, `ShipcraftRead::status`, `ShipcraftRed::red`, `ShipcraftRed::red_fix`, `ShipcraftPr::pr`, `ShipcraftRedo::redo`, `ShipcraftCheck::check`, `ShipcraftReport::delivery`; and `ShippedFix::new(None, None)`, `Sha::parse`.

The `orq` binary's interface does not change: `orq run <project> <item> [--worktree]`, its progress lines, its refusal texts and its exit codes (143 for SIGTERM). Only the timing rule changes: after the signal, no new line and no new git, gh or shipcraft process. The journal's format does not change. `architecture/blueprint.toml` does not change: the adapters depend on `std` only for the flag.

## Acceptance criteria (countable)

### The binary (`crates/orq-cli/tests/run_interrupt_gate.rs`)

The file starts like `run_interrupt_blocked.rs`: `#[allow(dead_code)] #[path = "fixtures/run_support.rs"] mod support;` and `use support::*;`. It copies what it needs of that file's `FullPipe` (a pipe whose write end is filled from a helper thread until it blocks, whose reader is never read before orq exits, and is closed on drop) and of its `Guard` (starts `orq` with `clean_command`, `PATH` = `c.child_path()`, `TMPDIR` = `<case root>/tmp`, stdout to `<case root>/stdout`, stderr to the given writer, `process_group(0)`; `finish(deadline)` polls `try_wait` every 50 ms and fails once the deadline passes; on drop it kills orq's process group and reaps orq). The support file does not change. No fixture is added.

Common setup, as `run_interrupt_blocked.rs`'s `prepare`: `c.init()`, the files `.shipcraft.toml`, `docs/items/item-002-rounds-and-sha.md`, `.shipcraft/briefs/red.md`, `.shipcraft/briefs/green.md` and `.gitignore` (`ignored/`) from the fixtures, one commit `baseline`, and the folder `<case root>/tmp`. `LOCK` is `.shipcraft/locks/66a3beb6a1da.json`.

Helpers in the test file:
- `HOLD(name)`: a shell snippet that writes the shell's pid and a newline to `<case root>/<name>.ready`, then polls every 50 ms for `<case root>/release`, for at most 30 s.
- The fake `shipcraft` appends each argument on its own line to `<case root>/shipcraft.calls`. `status` prints `status-open-lock.txt` when `LOCK` exists and equals `lock-open.json`, else `status.txt`. `red` copies `lock-open.json` to `LOCK`, prints `red-stdout.txt` to stdout and `red-stderr.txt` to stderr, then runs `HOLD("shipcraft")` where a criterion says so. Anything else exits 97.
- The fake `codex` writes `crates/demo/tests/red case.rs` (`RED test`), writes `codex-red-last-message.txt` to its `-o` file, prints `codex-red-events.jsonl`, and exits 0. The fake `claude` appends `run` to `<case root>/claude.runs` and exits 97.
- `ITEM` is `orq: item 002: CI and review rounds, tied to the commit SHA (0.1 Pilot)`, `BRANCH_LINE` is `orq: branch item/002-rounds-and-sha created from main`, `RED_STARTED` is `orq: red started: codex (gpt-6.1-sol, effort medium)`, `RED_ENDED` is `orq: red ended: exit 0`.
- `journal_interrupted(c)`: the last line of `<project>/.git/orq/journal.jsonl`, parsed as JSON, has `kind` `end`, `phase` `red` and `result` `interrupted`.
- The signal: once `<name>.ready` exists (polling every 50 ms, failing at once if orq exited, 30 s deadline), the test sends SIGTERM to orq's pid with `/bin/kill -s TERM <pid>`. Then, where an attempt is open (criteria 1 to 4 and 6), it polls every 10 ms until `journal_interrupted` holds (10 s deadline), and writes `<case root>/release`. Where none is open (criterion 5), it writes `release` at once and the fake sleeps 0.3 s after it.
- Every case: orq exits with code 143 within 3 s of the signal (spec-06 point 4), through `Guard::finish`; afterwards `claude.runs` does not exist.

1. The escape: no RED commit after a SIGTERM during `shipcraft red`, with stderr a full pipe. Fakes as above; the fake `shipcraft red` holds. stderr is a `FullPipe` filled before orq starts. After orq exits:
   - stdout is exactly `ITEM`, `BRANCH_LINE`, `RED_STARTED`, `RED_ENDED`, each followed by a newline;
   - `git rev-list --count main..item/002-rounds-and-sha` is `0`, and `git log -1 --format=%s item/002-rounds-and-sha` is `baseline`;
   - `<project>/.shipcraft/locks/66a3beb6a1da.json` exists and equals the fixture `lock-open.json`, and `git ls-files -- .shipcraft/locks/66a3beb6a1da.json` prints nothing;
   - `shipcraft.calls` is exactly `status\nred\n`;
   - `journal_interrupted` still holds (no row after it).
2. (a control, passes before and after the fix) The same with stderr a regular file `<case root>/stderr`. After orq exits: stdout and the commit count as in criterion 1, and stderr is exactly the three lines of item 008's refusal shown in Behavior, each followed by a newline.
3. (boundary of 1: no progress line between the read and the commit) The RED session leaves the lock itself, and a git read is held. The fake `codex` also runs `mkdir -p .shipcraft/locks` and copies `lock-open.json` to `LOCK`; the fake `shipcraft red` exits 97 (it must not run). A script `<case root>/bin/git` (written with `fs::write` and mode 755, with no working-folder check) appends its arguments joined by spaces as one line to `<case root>/git.calls`; when its arguments include both `ls-tree` and `.shipcraft/locks/66a3beb6a1da.json` and `<case root>/ls.once` does not exist, it creates `ls.once` and runs `HOLD("git")`; then it runs `exec <case root>/tools/git "$@"`. stderr is a `FullPipe`. After orq exits:
   - stdout is exactly `ITEM`, `BRANCH_LINE`, `RED_STARTED`, `RED_ENDED`, each followed by a newline;
   - the commit count is `0`, as in criterion 1;
   - in `git.calls`, the line that contains both `ls-tree` and `.shipcraft/locks/66a3beb6a1da.json` exists and is the last line;
   - `shipcraft.calls` is exactly `status\n`;
   - `journal_interrupted` still holds.
4. (boundary: the shipcraft gate, with no progress line between a git read and `shipcraft status`) The RED session commits the RED itself. The fake `codex` writes `crates/demo/tests/red case.rs`, runs `mkdir -p .shipcraft/locks`, copies `lock-open.json` to `LOCK`, runs `git add --all` and `git commit -q -m 'test: RED by session'` (each exits 97 on failure), creates `<case root>/codex.done`, then writes its `-o` file, prints the events and exits 0 as above. The fake `shipcraft red` exits 97. A script `<case root>/bin/git`, written as in criterion 3, appends its arguments to `git.calls`; when `<case root>/codex.done` exists and its arguments include both `diff` and `refs/heads/main...HEAD`, it adds 1 to the count in `<case root>/diff.count` (absent is 0), and on the second such call it runs `HOLD("git")`; then it runs `exec <case root>/tools/git "$@"`. stderr is a `FullPipe`. After orq exits:
   - stdout is exactly `ITEM`, `BRANCH_LINE`, `RED_STARTED`, `RED_ENDED`, each followed by a newline;
   - `git rev-list --count main..item/002-rounds-and-sha` is `1`, and `git log -1 --format=%s item/002-rounds-and-sha` is `test: RED by session`;
   - the last line of `git.calls` is `diff --name-only -z --no-renames refs/heads/main...HEAD --`;
   - `shipcraft.calls` is exactly `status\n`;
   - `journal_interrupted` still holds.
5. (before the branch) No branch after a SIGTERM during the first `shipcraft status`. The fake `shipcraft status`, on its first call only (marker `<case root>/status.once`), runs `HOLD("shipcraft")` and then `/bin/sleep 0.3` before it prints. stderr is a `FullPipe`. After orq exits:
   - stdout is empty;
   - `git branch --list item/002-rounds-and-sha` prints nothing and `git branch --show-current` is `main`;
   - `shipcraft.calls` is exactly `status\n`;
   - `<case root>/codex.runs` does not exist (the fake `codex` here appends `run` to it first).
6. (`--worktree`) No RED commit in the worktree. orq runs as `orq run <project> 002 --worktree`. `W` is `<project>.orq/item-002`, with `<project>` the canonical project path the test gives. The fakes are written with `fs::write` (mode 755); each first checks that `pwd -P` is the project or `W` and else exits 97. The fake `shipcraft red` holds. stderr is a `FullPipe`. After orq exits:
   - stdout is exactly these six lines, each followed by a newline: `orq: worktree <W> created for item/002-rounds-and-sha from main`, `ITEM`, `orq: resuming item 002 at red on item/002-rounds-and-sha`, `RED_STARTED`, `RED_ENDED`, and `orq: worktree <W> kept for item/002-rounds-and-sha; run the Next line's commands in <W>, not in <project> (there, git stash and git reset act on your own work), then go on with orq run <project> 002 --worktree`;
   - `git rev-list --count main..item/002-rounds-and-sha` (run in the project) is `0`;
   - `shipcraft.calls` is exactly `status\nstatus\nred\n` (the outer run and the inner run each read the status once, fact 11);
   - `journal_interrupted` still holds (the journal is in the project's `.git/orq/`).
   Afterwards the test removes the worktree with `git worktree remove --force <W>` before the case folder goes.

### The adapters

Each file starts like its crate's other tests: `#[allow(dead_code)] #[path = "fixtures/run_support.rs"] mod support;` and `use support::*;`. Each holds one test, which declares its own `static STOP: AtomicBool = AtomicBool::new(false);` inside its body. A "stopped call" runs on its own thread, built with an `Arc` of the adapter, and sends its name on an `mpsc` channel when the call returns, whatever it returns. "No stopped call returns" means: after all of them started, `recv_timeout(Duration::from_secs(2))` on the channel is `Err(RecvTimeoutError::Timeout)`, and then the calls file still does not exist. The parked threads are left parked; the test process ends anyway.

7. `GitCli` (`crates/orq-adapter-git/tests/git_stop.rs`). `c.script("git", …)` writes a fake that appends `"$*"` as one line to `<case root>/git.calls` and exits 0. The adapter is `GitCli::with_program(&c.project, &fake).with_stop(&STOP)`.
   - Control first, flag unset: `VcsRead::current_branch` returns (any result) and `git.calls` exists. The test removes `git.calls`.
   - Then `STOP.store(true, SeqCst)`. Stopped calls: `current_branch()`, `create_branch("item/055-x")`, `commit("m")`, `DraftTree::head_at(&c.project)` and `Worktrees::worktree_git_dir(&c.project)`. No stopped call returns, and `git.calls` does not exist.
8. `GhCli` (`crates/orq-adapter-github/tests/gh_stop.rs`). `c.script("gh", …)` writes a fake that appends `"$*"` as one line to `<case root>/gh.calls`, prints `[]` and exits 0. The adapter is `GhCli::with_program(&c.project, &fake).with_environment(&[("PATH", "/usr/bin:/bin")]).with_stop(&STOP)`.
   - Control first, flag unset: `Hosting::pull_request("item/055-x")` returns (any result) and `gh.calls` exists. The test removes it.
   - Then the flag is set. Stopped calls: `pull_request("item/055-x")`, `pull_request_number(13)`, `statuses(&Sha::parse("68d2538787714139583150e290eeaac5d4742506").unwrap())`, and `ReviewNotes::blocking_review(13, <that sha>)`. No stopped call returns, and `gh.calls` does not exist.
9. `ShipcraftCli` (`crates/orq-adapter-shipcraft/tests/shipcraft_stop.rs`). The project holds `.shipcraft.toml` from the crate's fixture `shipcraft.toml`, and the folder `<case root>/tmp` exists. `c.script("shipcraft", …)` writes a fake that appends `"$*"` as one line to `<case root>/shipcraft.calls` and prints the fixture `status.txt`. The adapter is `ShipcraftCli::with_program(&c.project, &fake).with_temp_dir(&<case root>/tmp).with_stop(&STOP)`.
   - Control first, flag unset: `ShipcraftRead::status` returns (any result) and `shipcraft.calls` exists. The test removes it.
   - Then the flag is set. Stopped calls, one per spawn site: `status()`, `red()`, `red_fix(&ShippedFix::new(None, None))`, `pr("t", "b")`, `redo()`, `check()` and `delivery()`. No stopped call returns, `shipcraft.calls` does not exist, and `<case root>/tmp` has no entry.

### Existing tests (none changes)

Locked cases that must keep passing, with the reason:
- item 008's `run_interrupt.rs`, `run_interrupt_blocked.rs` (AC 10: its fakes never return, so orq parks nowhere new) and `run_interrupt_startup.rs`: the refusals, exit codes and stdout they pin do not change.
- item 017's `run_worktree.rs` (`interrupt_names_worktree_and_preserves_personal_checkout`): the kept line is still written by the watcher.
- item 049's `run_draft_interrupt.rs` (criterion 20 keeps the draft folder): the main thread now parks at its next git call in the draft join (`head_at` and the like); the draft thread runs only `AgentCli::run`, which already parks once stopped; nothing removed the draft before either.
- items 009, 013, 015, 020, 027, 032 and 037 to 039: `run_pr.rs`, `run_resume.rs`, `run_fix.rs`, `run_journal.rs`, `run_mechanical.rs`, `run_item_lock.rs`, `run_queue.rs`, `queue.rs`, `queue_signals.rs`, `run_repair_gaps.rs`, `run_repair_resume.rs`: facts 7 and 11 ran them on both prototypes.
- every test of `orq-adapter-git`, `orq-adapter-github` and `orq-adapter-shipcraft`: no adapter is built `with_stop` there, so the flag is `None` and nothing changes.
- `orq-arch`'s blueprint test: no new crate and no new dependency.
- `crates/orq-adapter-item-files/tests/item_areas.rs` AC 10 loads every `docs/items/*.md`, this file among them: its header has one `Area:` line and one `Fixes release:` line with an existing tag; every other `Fixes release:` and `Reported at:` text here sits after the first `## ` heading or inside backticks. Item 008's new Limits line starts with `- Corrected`, after its first `## ` heading.

Which case is which rule's boundary (red.md's "two cases per rule"):
- criterion 2 is criterion 1's control: the same signal with a stderr that accepts the write gives today's result;
- criterion 3 is the boundary a gate on progress lines alone gets wrong: the commit follows a git read with no line in between;
- criterion 4 is the boundary a GREEN that wires only `GitCli` gets wrong: `shipcraft status` follows a git read with no line in between;
- criterion 5 is the step before the branch, and criterion 6 the `--worktree` path, where the closure already drops lines but the commit still lands;
- criteria 7 to 9 hold each adapter's gate at every spawn site, through the derived `GitCli` values (`head_at`, `worktree_git_dir`), and read at call time (the control call before the flag is set).

## Expected size

9 new test cases in four new files, and no changed case: 6 in `run_interrupt_gate.rs` (criteria 1 to 6) and 1 in each adapter file (criteria 7 to 9). Within the budget of 12. At RED, 8 fail and 1 passes (criterion 2). The RED may split a binary criterion into more cases within 12. Each adapter criterion stays one test in its file, with its own `static` flag: a split test sharing a flag would see another test's flag set. The RED drops no criterion to fit. If it cannot cover a criterion within that, it stops before `shipcraft red` and reports.

Product lines (non-test code), predicted per criterion, from the prototypes (facts 7 and 11):
- criteria 1, 2, 4 and 6: the two progress closures and the wiring of `with_stop(&INTERRUPTED)` in `run_item` and the `--worktree` path, about 20 lines of `main.rs`;
- criteria 3, 5 and 7: `GitCli`'s field, builder, gate and the two copies (`at`, `worktree_git_dir`), about 25 lines;
- criterion 8: `GhCli`'s field, builder and gate, about 20 lines;
- criterion 9: `ShipcraftCli`'s field, builder, one gate helper at the six spawn sites and before the body folder in `pr`, about 40 lines;
- docs in the GREEN commit: 2 sentences in spec-04 and 1 line in item 008.

About 105 lines in all (the prototypes: 90 added and 12 removed; 79 added and 5 removed), about 150 at the 1.44x overrun, far under the 1,000-line split rule. The docs commit before the RED adds about 150 lines of Markdown in `docs/escapes/` (not product code). Nothing to split: the three adapters' gates and the closures only stop the run together.
