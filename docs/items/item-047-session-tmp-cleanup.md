# Item 047: a session's folder is removed only after its process group is gone, and a killed orq's empty claude folders are swept (0.2 Flow)

Area: agent, run

Fixes release: shipcraft-orchestrator-v0.1.0

Small fixes from the item 046 check-green (AGENTS.md: "Small fixes from one request go in one PR"). Two defects are fixed, and one point is kept in Limits. First, when a session ends, times out or is stopped, orq sends one SIGKILL to the session's process group and removes the session's temporary folder at once (claude's `CLAUDE_CODE_TMPDIR` folder, codex's `-o` folder with its `tmp`). A member that was being forked while the kill went out survives it, and can write the folder again after the removal, so session data stays in `/tmp`. orq now sends SIGKILL again until the group is empty, for at most 3 s, and only then removes the folder. Second, an orq killed with SIGKILL never removes its `orq-c<pid>-<n>` folder; four locked test cases do exactly that, so every full test run leaves five empty folders in `/private/tmp`. A claude session start now removes the empty `orq-c<pid>-<n>` folders whose orq is dead.

Status: draft by Claude for the RED. Victor delegated the delivery of the 0.2 items autonomously. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: after orq's SIGKILL to a session's group (the leader's end, a failed `try_wait`, the timeout, the session-file failure), `run` probes the group every 10 ms and sends SIGKILL again while it is not empty, through the same locked step as today's kill, for at most 3 s (`KILL_WAIT`). Only then does it read the rest of the output and remove the session's folder. Past 3 s it removes the folder anyway, as today, and reports nothing (Choice 1).
- choice 2: `stop_session` does the same after its own SIGKILL (the end of its 3 s TERM grace): it sends SIGKILL again until the group is empty, for at most 3 s more, then removes the folder. Its doc comment changes (Frozen interface). Criterion 4 tests it.
- choice 3: the sweep. When a claude session creates its own folder, orq removes every other folder in the canonical `/tmp` named exactly `orq-c<pid>-<n>` (as orq writes it) that is a real directory (not a link), owned by the same user as orq's new folder, empty, and whose `<pid>` names no process: `/bin/kill -s 0 <pid>` failed with "No such process". Any other probe result counts as alive, an EPERM too. Only `fs::remove_dir`: a folder with anything in it is never touched (Choice 4). Every claude session start sweeps; a failure is ignored and never fails the session.
- choice 4: the sweep keeps folders that hold files, although a killed orq leaves those too. All four leaking test cases kill orq while its session group lives on (fact 4), and a sweep keyed on orq's pid alone would remove a live orphan session's folder (fact 6). Claude makes its own `claude-<uid>` folder in `CLAUDE_CODE_TMPDIR` (read from its strings, item 046 fact 5, not measured), so a real session's folder is expected not to be empty: such folders stay (Limits). Empty-only does not fully protect an orphan: its folder can be removed while it is still empty (open decision (a)).
- choice 5: codex's `-o` folders are not swept. The follow-up named claude's folders only, and the test suite leaks none of codex's: the `orq-cli` cases set orq's `TMPDIR` to a folder of their case (fact 4). Item 045's Limits line about a killed orq's `orq-codex-*` folders stays.
- choice 6: point 3 of the follow-up (an override of the base folder for tests, such as `ORQ_CLAUDE_TMP_BASE`) is not taken. Inside claude's sandbox the suite would still fail, and the variable would be a test seam in product code that can move claude's folder off the short path in production (Choice 6). It stays in Limits.
- choice 7: no locked case changes. No public signature changes, no new crate, no new dependency, no `Cargo.toml`, `Cargo.lock` or blueprint change.
- choice 8: the `Fixes release:` line names v0.1.0, the oldest release with the defect of choice 1: the adapter's first commit (26b8a65, #10, item 005) removed codex's `-o` folder right after the group's SIGKILL. The PR body names v0.21.0 too: item 046 (c6760c1, #72) added claude's folder and with it the leak of choice 3. This clone has no tag `shipcraft-orchestrator-v0.21.0` (`git tag -l` stops at v0.20.0), so item 040's T1 would refuse that line. No `Reported at:` line: the follow-up notes give the date (2026-12-09), not the time.

Open decisions for Victor, raised in the PR (the orchestrating session took them as above; each can be reversed by a later item):
- (a) The sweep removes empty folders only (choice 4). A killed orq's folder that a real claude session wrote into stays in `/tmp` until removed by hand. The other option, removing it whole once its orq is dead, can pull the folder from under a session that outlives its orq. The empty-only sweep has that cost too, while the folder is empty: an orphan session (orq killed, group alive; item 032) that has written nothing yet loses its folder when another claude session starts (fact 6). Its name is then free in the shared `/tmp`. What claude does next is not measured: it may recreate the folder with mode 0755, its commands may fail, or it may fall back to the shared `/tmp/claude-<uid>` with only a warning (item 046 fact 5). Another local user may also create the folder first. Item 046's private folder then no longer holds for that orphan. A later item can mark a folder as in use (for example a lock the session inherits) so the sweep skips it.
- (b) Criteria 1 to 4 are timing tests. Before the GREEN they fail with high probability on this Mac (fact 2: run together, as the RED runs them, a round was not clean 10 to 17 times in 32 for criteria 3 and 4 and 16 to 17 in 20 for criteria 1 and 2, and every case failed in each of four runs). Criterion 4 is the weakest, about 3 rounds in 10, so it runs 12 rounds (a chance pass about 1 in 80). With the prototype no round failed on this Mac in 180 rounds under `cargo test` and `cargo nextest` (fact 2). After the GREEN they can fail only if a member survives 3 s of SIGKILLs. Linux is not measured, before or after: there they may pass before the GREEN, as controls, and GitHub's test job (nextest, ubuntu-latest) on the PR is the Linux check after it, as item 042's open decision (b) did.
- (c) The sweep removes a dead orq's empty folder at once, whatever its age. A rule such as "modified at least 10 minutes ago" would shrink the window of (a), but criterion 6 and fact 5's "nothing left after a run" would no longer hold, and it was not prototyped. It is not taken.

The file is `docs/items/item-047-session-tmp-cleanup.md`, so the branch is `item/047-session-tmp-cleanup`.

Sources. AGENTS.md, `.shipcraft/briefs/red.md` ("two cases per rule", passing controls), the item 046 lines of `shipcraft-orchestrator-notes/followups.md` (the leak, the "1/40" race, step 3, Limits), item 046 (choice 4, facts 3, 5, 10 and 12, the Limits bullets on killed orqs and on criterion 7, the "Measured on claude 2.1.332" note), item 045 (the `-o` folder's `tmp`, its Limits on removal, choice 6 on the `Fixes release:` tag), item 008 (choice 5: TERM, the 3 s grace, the probe, `run` sends no kill once stopped; its Limits on group id reuse), item 032 (orphaned groups), items 020 and 042 (structure). Code read at ce7a796 (main, the 0.21.0 release): `crates/orq-adapter-agent/src/lib.rs` (`Running` 43, `stop_session` 61 to 97, `run` 235, `run_session` 251 to 425, `OutputDir` 639 to 680, `ClaudeTmp` 683 to 720, `kill_group` 778, `group_kill` 783, `signal_group` 793, `group_is_empty` 799, `kill_group_unless_stopped` 806, `supervise` 820 to 856), its tests (`fixtures/support.rs`, `process.rs`, `stop_session.rs`, `session_sandbox.rs`, `session_tmp.rs`), the four `orq-cli` cases of fact 4, `run_interrupt.rs`, `run_interrupt_startup.rs` and `.config/nextest.toml`.

## Discovery card

- Problem:
  - A session's group can still hold a live member when orq removes the session's folder. orq sends one SIGKILL and goes on. On macOS a member forked while that kill went out survives it (fact 2). Such a member can create the folder again and write into it, after orq removed it. Then a folder with the session's files stays in `/tmp` (claude) or in the system temporary folder (codex), and no orq removes it. `stop_session`'s SIGKILL has the same gap.
  - An orq killed with SIGKILL never runs `Drop`, so its claude folder `orq-c<pid>-<n>` stays in `/tmp`. Four locked cases kill orq on purpose; a full test run leaves five empty folders, and a day of runs left 41 (fact 3).
- Success signal: with fake agents:
  - when `run` returns after a session's exit or its timeout, and when `stop_session` returns, the session's process group is empty, and one second after `run` returns the session's folder still does not exist, although members forked during the kill tried to write it;
  - a claude session start removes empty `orq-c<pid>-<n>` folders of dead pids in `/tmp`, and keeps a folder with files, a live pid's folder, a pid it may not signal, names orq does not write, a regular file and a link;
  - after an orq is killed while its claude session runs, the next claude session (any orq) removes the killed orq's folder once it is empty, and never a folder with files.
- Out of this item: see Limits.
- Process:
  - Criteria 1 to 4 ran as written against ce7a796 and against a prototype of choices 1 and 2 (fact 2). Criteria 5 and 6 ran in the draft's earlier form (fact 7); their later changes (the staged folder, the rows `orq-c1-<d>` and `orq-c0<d>-0`, the `swept` record, the fallible reads) were not re-run.
  - Inside a sandbox that denies `/tmp` (a codex RED, a claude GREEN; item 046 fact 12), criteria 1, 3, 4, 5 and 6 fail for that reason, not for this item's: they start claude fakes, and 5 and 6 create entries in `/tmp` themselves. Such a failure is not a wrong test. The proof is the run outside: `shipcraft red` for the RED, and the hook on orq's commit outside for the GREEN (item 046 Choice 5). This is the cost of choice 6.
  - The RED writes two new test files, `crates/orq-adapter-agent/tests/session_group_wait.rs` (criteria 1 to 4) and `crates/orq-adapter-agent/tests/stale_claude_tmp.rs` (criteria 5 and 6). No fixture is added, `support.rs` does not change, and no locked case changes.
  - No stub: no signature changes (Frozen interface). The RED changes no product code.
  - Before `shipcraft red`, the RED runs `cargo test -p orq-adapter-agent --no-fail-fast --test session_group_wait --test stale_claude_tmp` and sees all 6 cases fail. Criteria 1 to 4 fail with high probability, not certainty (open decision (b)): if one of them passes, the RED runs it once more and reports both runs; two passes in a row stop the RED (the race did not show on this machine). If `shipcraft red` reports one of criteria 1 to 4 passing, the RED stops, reports it, and does not commit.
  - The RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`, then `shipcraft red --fix --fixes-release shipcraft-orchestrator-v0.1.0` (choice 8). orq builds that command from this file's `Fixes release:` line when it runs the RED. The tests and the lock go in one commit, `test: RED for item 047`.
  - The GREEN changes `crates/orq-adapter-agent/src/lib.rs` (`supervise`, `run_session`'s session-file branch, `stop_session`, `ClaudeTmp::create`, a new constant and two private functions, and their doc comments, `Running.output`'s among them) and `docs/agents/README.md` (Docs), and makes one commit.

## Measured for this item

Checked on 2026-12-09 on macOS 27.2.1 with rustc and cargo 1.99.1, at ce7a796. No codex or claude ran. Everything ran with fake agents, in the real checkout only as `cargo test` with `CARGO_TARGET_DIR` in the session's scratch folder, and otherwise in a scratch copy of the tracked files (`git archive`), deleted afterwards. The probes ran as one-off test files in that copy. Before and after the runs of fact 2, `/private/tmp/orq-c*` and the system temporary folder's `orq-codex-*` were listed: none was left, and no `sleep 30` process remained.

1. Where the folder goes today. `supervise` sends one SIGKILL to the group (`kill_group_unless_stopped`) when the leader ended or the deadline passed, waits for the pipes (`OUTPUT_GRACE`), and returns. `run_session` then drops `ClaudeTmp` or `OutputDir`, whose `Drop` runs `fs::remove_dir_all`. Nothing waits for the group in between. It drops them even when the runner was stopped, while `stop_session` may still be in its grace. `stop_session` waits for the group only during its TERM grace; after its SIGKILL it removes the folder at once.
2. The race, with a fake claude (`claude-green-result.json`, exit 0, timeout 20 s) whose member forks up to 300 children with their streams on `/dev/null`, then exits once 5 are forked. The group is probed with `/bin/kill -s 0 -- -<pgid>` right after `run` returns:
   - children that only sleep (`/bin/sleep 30`): the group was not empty in 21 of 30 runs and in 11 of 20 runs; in every such run one process was still in the group 300 ms later. So a member survives the single SIGKILL; it does not just die late.
   - children that sleep 0.3 s, then `mkdir -p "$CLAUDE_CODE_TMPDIR"` and write a file in it: the group was not empty in 17 of 20 runs, and 1 s after `run` returned the folder existed again, with files, in 16 of 20 runs.
   - four members that write into the folder in a tight loop without forking (40 runs at exit, 40 at a 2 s timeout), and the sleeping fork loop under 24 busy loops (40 runs): no survivor and no folder left in any of these 120 runs. So the follow-up's "1 in 40" is not reproduced as written; the forking member is.
   - the helpers of criteria 1 to 4 below, exactly as written there (children that write, then `exec /bin/sleep 30`; criterion 4's children only sleep), with the round's cleanup loop. Group not empty / folder back, before:
     - each case alone under `cargo test`, 20 rounds each (8 for criterion 4): claude exit 18 and 15, codex exit 19 and 15, claude timeout 10 and 7, `stop_session` 4 of 8 (no folder came back, as its children do not write). Under `cargo nextest run --no-capture` (one test at a time), 20 rounds each of criteria 1 to 3: 18 and 16, 20 and 18, 16 and 11.
     - the four cases together in one binary, with the rounds of the criteria (5, 5, 8 and 8), three runs of `cargo test` and one parallel `cargo nextest run`, summed: claude exit 17 and 13 of 20, codex exit 16 and 13 of 20, claude timeout 17 and 6 of 32, `stop_session` 10 of 32 (1, 4, 2 and 3 per run). Every case had a round that was not clean in every run.
     - every `run` and `stop_session` result was as the criteria expect.
   - a prototype of choices 1 and 2 (send SIGKILL again every 10 ms until the probe says empty, at most 3 s; `supervise` only when not stopped): 0 and 0 in every one of 180 rounds (the alone runs: 60 and 8 under `cargo test`, 60 under nextest; the together runs: 26 under `cargo test`, 26 under parallel nextest). The longest `run` was 0.31 s at exit and 1.05 s at the 1 s timeout; the longest `stop_session` 3.05 s (3.03 s before).
3. Which locked case leaks. Each test binary ran alone with a listing of `/private/tmp/orq-c*` before and after. New folders that stayed came from 4 binaries (the other binaries ran once and left none); each case of those 4 binaries then ran alone twice. The leak is exact and repeatable:
   - `orq-cli` `queue_slots.rs` `killed_runner_keeps_session_slot_until_surviving_session_group_ends`: two folders per run;
   - `orq-cli` `run_journal.rs` `sigkill_releases_kernel_lock_without_end_row_while_session_is_alive`: one;
   - `orq-cli` `run_queue.rs` `sigkill_of_orq_keeps_slot_until_orphan_session_group_ends`: one;
   - `orq-cli` `run_resume.rs` `live_green_blocks_resume_without_rows_then_dead_green_gets_attempt_two`: one.
   No other case of those binaries left a folder. Five per full run, as item 046's fact 10 counted.
4. All four kill orq with SIGKILL while its claude session's group still runs, and the test then lets or makes that group end. No `orq-codex-*` folder was left in `/private/tmp` or in the system temporary folder after these runs: the `orq-cli` cases give orq a `TMPDIR` inside their case folder, which they remove, and the adapter's own cases never kill the test process.
5. A prototype sweep that removed every `orq-c<pid>-<n>` folder of a dead pid (`remove_dir_all`): a full `cargo test --workspace --locked --no-fail-fast` passed every case, and afterwards no `orq-c*` folder was left in `/private/tmp`: the claude sessions of later cases removed the four cases' folders during the same run. It also removed 20 older empty folders of earlier runs, 5 of them made before this session.
6. A live orphan. A child test process started a claude session whose fake slept 6 s, and was killed with SIGKILL; then another process started a claude session. With an empty-only sweep (`fs::remove_dir`): the orphan's folder stayed while the fake had written a file into it, and was removed while it was empty, the orphan still alive in both runs. With `remove_dir_all`, the first folder would go as well, from under a running session.
7. The prototype of choices 1 to 3 (with the empty-only sweep, its probe reading the exit status only) was 76 added or changed lines of `src/lib.rs` without comments, after `cargo fmt`; `cargo clippy -p orq-adapter-agent --all-targets --locked -- -D warnings` printed nothing. A second full `cargo test --workspace --locked --no-fail-fast` with it: every case passed, and no `orq-c*` folder was left in `/private/tmp` afterwards. Criteria 5 and 6 in their earlier form ran three times each, the two binaries in parallel: at ce7a796 criterion 5 kept every path and criterion 6 failed 3 of 3; with the prototype exactly the two empty dead-pid folders went, and criterion 6 passed 3 of 3.
8. The probe's text. On this Mac, as uid 501, `LC_ALL=C /bin/kill -s 0 99998` (no such process) printed `kill: 99998: No such process` and exited 1; `LC_ALL=C /bin/kill -s 0 1` printed `kill: 1: Operation not permitted` and exited 1. So the exit status alone cannot tell a dead pid from one orq may not signal. On Linux, procps and util-linux `kill` print the same `strerror` text in the C locale; that is not checked here, and CI's run is its check.
9. The 44-byte limit (item 046 fact 5) for a base override, uid 501:
   - under the session's own folder: `/private/tmp/orq-c99999-0/orq-c99999-0/claude-501` is 49 bytes, over the limit;
   - under claude's default root `/private/tmp/claude` (item 046 fact 6): `/private/tmp/claude/orq-c99999-0/claude-501` is 43 bytes, and 45 with `n` = 100.
   - item 046's helper `own_folder` asserts that the folder's parent is the canonical `/tmp` and that its path is at most 30 bytes. Its criteria 2, 3, 5, 6 and 7 call it.

## Choices

1. Why send SIGKILL again (choice 1):
   - Waiting alone does not help: the survivor of fact 2 is alive, not dying, and would outlive a wait of any length. A second SIGKILL reaches it, because by then it is an ordinary member of the group.
   - Probe first, then kill: the loop ends as soon as the group is empty, so a group that died with the first SIGKILL costs one probe (one `/bin/kill`, a few milliseconds).
   - Through `kill_group_unless_stopped`: once `stop_session` runs, `run` sends no kill of its own (item 008 choice 5). The loop stops at its next kill, within one poll, and `stop_session` takes the lock between two kills and owns the group from then on.
   - 3 s, the same as `STOP_GRACE`: long enough for hundreds of members to die, short enough for a person at a terminal.
   - The rest of the output is read after the loop (`OUTPUT_GRACE` counts from then), so the end is read the same way as today.
   - Past the bound orq removes the folder anyway and returns as today. A member that outlives 3 s of SIGKILLs (a process stuck in an uninterruptible wait, or one that keeps escaping) may then write the folder again. orq does not report it: adding an error to an otherwise good `SessionEnd` (`with_error`) would change how the core reads that session's outcome, which is out of this item's scope (Limits).
   - `timed_out` keeps its rule: the leader's status is read before the loop, as today.
2. Why `stop_session` too (choice 2): its SIGKILL after the grace has the same gap, and criterion 4 shows it (fact 2: about 3 rounds in 10 before). Its doc comment says it returns "once the group is empty or the SIGKILL was sent"; it now returns once the group is empty, or 3 s after the SIGKILL. The worst case grows from 3 s to 6 s. The locked callers allow 5 s (`run_interrupt_startup.rs` `EXIT_LIMIT`, `run_interrupt.rs` `gone`, `stop_session.rs` `Guard::gone`) to 10 s. Their groups empty at the first SIGKILL, so the extra wait costs them one probe.
3. Why a sweep in orq, not a cleanup in the four cases (choice 3):
   - The cause is not a test bug. The four cases kill orq on purpose (fact 4), and so can a person, a crash with `panic = "abort"` or a power loss. A cleanup in the tests would change four locked cases and leave the product leak.
   - At a claude session start: that is when orq is about to add a folder to `/tmp` anyway, and the rest of the run then leaves nothing behind (fact 5).
   - Every claude session start, not once per process: simpler, and cheap (one directory read; one `/bin/kill` only for an empty folder of a matching name of another pid).
   - After creating its own folder: its owner gives orq's own uid without `libc` (`unsafe_code` is forbidden).
   - The name rule is exact, as orq writes the name: `orq-c`, a decimal number with no leading zero, `-`, a decimal number with no leading zero, nothing else. Its own pid is skipped. A pid outside `1..=i32::MAX` is skipped: `kill -0 0` would probe orq's own group. Pid 1 is kept in range on purpose: it is always alive, and as a non-root user its probe fails with EPERM, which criterion 5 uses to check the next rule.
   - Dead means "No such process" only. `/bin/kill` exits non-zero for ESRCH and EPERM alike (fact 8). EPERM means the process exists: another user's process that reuses a dead orq's pid, or a live orq that a sandbox keeps orq from signalling (item 046 fact 3: claude's macOS profile allows `signal` only `(target same-sandbox)`). Counting EPERM as dead would remove a live session's empty folder. So the probe runs with `LC_ALL=C`, its standard error is read, and any other result (exit 0, other text, a probe that cannot start) counts as alive.
   - Empty first, then the probe: a folder with files is skipped before any `/bin/kill`, so the folders that stay for good (choice 4) cost no spawn at each session start.
   - `symlink_metadata`, not `metadata`: a link named like a folder is never followed or removed.
4. Why empty folders only (choice 4): facts 3, 4 and 6. Every measured leak is an empty folder. An orphan session (orq killed, group alive, as in all four cases and in item 032's restart) may still use its folder; `fs::remove_dir` never removes one with files, and `rmdir` fails at once if a file appears. It does not protect an orphan whose folder is still empty (fact 6): that cost is open decision (a).
5. Why not codex (choice 5): fact 4. The `-o` folders of a killed orq stay under orq's `TMPDIR`, as item 045's Limits say.
6. Why no base override (choice 6, the follow-up's point 3):
   - It would not make the suite pass inside claude's sandbox. Set only where the tests run inside a sandbox, it changes no locked case (the cases do not set it), but item 046's criteria 2, 3, 5, 6 and 7 (`own_folder`: parent is the canonical `/tmp`, at most 30 bytes; criterion 5 scans `/tmp`) still fail there (fact 9). So the gain is partial.
   - It is a test seam that product code reads. Set by mistake in production, it moves claude's folder away from the short `/tmp` path item 046 sized for the 44-byte limit (fact 9): only claude's own `/private/tmp/claude` stays under it, with at most 1 byte of room. Past the limit claude silently falls back to the shared `/tmp/claude-<uid>`, the cut item 046 closed.
   - A GREEN that touches this crate inside claude's sandbox still gets its commit through orq's fallback outside (item 046 Choice 5), which is the path the follow-up describes.
7. Which locked cases (choice 7): none changes. Existing tests lists those that must keep passing.

## Behavior

### The group wait (`supervise`, `run_session`, `stop_session`)

- A new private constant `KILL_WAIT` = 3 s, and a private function `kill_until_empty(pgid, kill)`: in a loop, it probes the group with `group_is_empty`; if empty, it returns; if `KILL_WAIT` has passed since the loop began, it returns; otherwise it calls `kill()`, which sends SIGKILL to the group and says whether it did; if it did not, it returns; then it sleeps `POLL` (10 ms).
- `supervise`: after its loop ends (the leader's status read, after its SIGKILL, on every path: the leader's end, a failed `try_wait`, the timeout), and before the pipes are finished: unless the runner is stopped, `kill_until_empty(pgid, || self.kill_group_unless_stopped(pgid))`. So each re-sent SIGKILL goes through that locked step and is never sent once `stop_session` set the state. Then `until = now + OUTPUT_GRACE`, as today.
- `run_session`, the session-file failure branch: after `kill_group(pgid)` and `child.wait()`, `kill_until_empty(pgid, || { kill_group(pgid); true })`, then the folders are dropped, as today.
- `stop_session`: when the grace ends with a SIGKILL, it then calls `kill_until_empty(pgid, || { kill_group(pgid); true })`, then removes the folder and empties the session file, as today. When the group emptied during the grace, nothing changes.
- When the runner is stopped, `run_session` still drops its folder as today, while `stop_session` may still be waiting; `stop_session`'s removal after the group is empty (or past its bound) is the last one. The GREEN corrects `Running.output`'s doc comment, which says a stopped `run` never removes it.
- Past `KILL_WAIT`, every path goes on as today: the folder is removed (best effort) and `run` or `stop_session` returns its result. Nothing new is printed or returned.

### The sweep (`ClaudeTmp::create`)

After its own folder `orq-c<pid>-<n>` exists with mode 0700, and before it returns, `ClaudeTmp::create` reads the canonical `/tmp` (the same `base`). So the sweep runs at the session's start, before claude is started. For each entry, in any order, every step must hold, or the entry is skipped:
- its name is valid UTF-8 and is exactly `orq-c<p>-<m>`, where `<p>` and `<m>` are each one or more ASCII digits, nothing follows `<m>`, `<p>` parses as a `u32` and its text equals that number printed back (no leading zero), and `<m>` parses as a `u64` and its text equals that number printed back;
- `<p>` is in `1..=i32::MAX` and is not `std::process::id()`;
- `fs::symlink_metadata` of the entry says a directory (not a link), whose `uid` equals the `uid` of orq's new folder;
- `fs::read_dir(entry)` opens and yields no entry;
- `/bin/kill -s 0 <p>`, with `LC_ALL=C`, standard input and output null and standard error read, ran, exited non-zero, and its standard error contains `No such process`;
- then `fs::remove_dir(entry)`; an error (not empty, gone, permission) is ignored.
A failure to read `/tmp` or the new folder's metadata ends the sweep silently. The sweep never fails `create`. Codex sessions do not sweep.

### Docs (mechanical, in the GREEN commit)

- `docs/agents/README.md`, the environment bullet on claude's `CLAUDE_CODE_TMPDIR` (item 046) gains: "A claude session start also removes the empty `orq-c<pid>-<n>` folders in `/tmp` whose orq is no longer running, such as those an orq killed with SIGKILL leaves (item 047). A folder with files in it stays."
- The "Details" list gains: "When a session ends, times out or is stopped, orq sends SIGKILL to its process group until the group is empty, for at most 3 s, and only then removes the session's temporary folder (item 047)."
- No other item record changes.

## Limits and open points for later items (not tested here)

- Past `KILL_WAIT`, a member still alive can write the folder after its removal. orq does not report it (Choice 1). A later item could add a line to `SessionEnd`'s error.
- The 3 s bound and the order (empty group, then removal) are reviewed, not tested: every fake's group empties under SIGKILL, and a re-kill within 10 ms beats the fake's 0.3 s write.
- The wait after the session-file failure (`record` fails after the spawn) and after a failed `try_wait` is reviewed, not tested: no fake can make `record` or `try_wait` fail, and in the session-file branch the kill lands before any member forks.
- A member that leaves the group (`setsid`, `setpgid`) is never killed or waited for, as today, and can write the folder after its removal.
- Re-sending SIGKILL to a group id widens item 008's accepted risk: if the group empties and its id is reused between a probe and the next kill, that kill reaches the new group. The loop probes before each kill, so each window is as small as item 008's, but there can be up to 300 of them.
- The race was measured on macOS only (fact 2). On Linux, `fork` checks for a pending kill, so a survivor may be rarer, and criteria 1 to 4 may pass there before the GREEN. On Linux a killed member stays in the group as a zombie until it is reaped, and the probe still answers. Where nothing reaps orphans (orq or a non-reaping shell as pid 1 in a container without an init), the probe never says empty: every session end whose group had members waits the full 3 s, `stop_session` up to 6 s, and criteria 1 to 4 fail on `alive`. Run orq and the tests under an init (`docker run --init`); CI's ubuntu-latest runner reaps them.
- Where `/bin/kill` cannot be started, the group is never seen empty: each session end waits the full 3 s, then goes on as today (orq could not kill the group there before this item either). The sweep then removes nothing.
- A killed orq's claude folder that holds files stays in `/tmp` (choice 4, open decision (a)). Real claude sessions write `claude-<uid>` into it, so after a real session the sweep leaves it. Remove such folders by hand once no claude runs.
- The sweep can remove the empty folder of an orphan session that still runs (fact 6, open decision (a)). orq does not detect it.
- The sweep runs only when a claude session starts. Until then, the folders of the last killed orq stay: after a full test run, the folders of the four cases of fact 3 stay only if no claude session started after them.
- A dead pid can be reused. A folder whose pid now names an unrelated live process stays until that process ends, another user's process too (EPERM counts as alive).
- Sandboxes and containers that share `/tmp` across pid namespaces: a live orq in another namespace is not seen. If the probe says "No such process" for it, its folder is removed when empty, which can break that session's commands. orq does not run in such setups today.
- The uid rule, the own-pid skip and "a probe that cannot start counts as alive" are reviewed, not tested: the own pid is alive anyway, and the uid rule needs a second user. "Codex sessions do not sweep" is reviewed too: a case that checks it would fail whenever a concurrent claude session (another case, another binary under nextest) sweeps.
- A test run killed during criterion 5 leaves its kept entries in `/tmp` for good, since by design the sweep never removes them. Criterion 5 removes any entry of its names before it creates them. If the dead pid `d` is reused by a new process during the case (rare: criteria 1 to 3 fork thousands of processes, and macOS wraps pids at 99998), criterion 5 may keep a folder it expects removed.
- `orq-codex-*` folders of a killed orq are not swept (choice 5); item 045's Limits bullet stays.
- Inside claude's sandbox, the `orq-adapter-agent` and `orq-cli` cases that start a claude fake still fail: they create `orq-c*` folders in `/tmp`, which that sandbox denies (item 046 fact 12, step 3). No base override is added (Choice 6). A GREEN that touches these crates inside the sandbox sees the hook refuse, leaves its files, and orq commits them outside, where the hook runs again.

### Live check

None needed: no codex or claude argv, environment or prompt changes, and the change is in how orq kills and cleans up its own children, which the fakes exercise fully. Optional, under USD 0.10: after the merge, one real `orq run --worktree` of a small item with a claude GREEN, then check that no `orq-c*` folder of that orq is left in `/private/tmp`.

## Frozen interface

No new public item and no signature change. The RED adds no stub. The tests call these, verbatim from `crates/orq-adapter-agent/src/lib.rs`, `crates/orq-adapter-agent/tests/fixtures/support.rs` and `crates/orq-core/src/lib.rs` at ce7a796:

```rust
impl AgentCli {
    pub fn with_programs(codex: &Path, claude: &Path) -> AgentCli;
    pub fn with_environment(mut self, vars: &[(&str, &str)]) -> AgentCli;
    pub fn stop_session(&self) -> Option<(Phase, &'static str)>;
}
pub trait AgentRunner {
    fn run(&self, request: &SessionRequest) -> Result<SessionEnd, ToolError>;
}
impl SessionEnd {
    pub fn exit_code(&self) -> Option<i32>;
    pub fn timed_out(&self) -> bool;
}
// support.rs: Case { root, project, rec }, Case::new, Case::text, Case::args, Case::fake,
// Case::runner, Fake { stdout, stderr, message, extra, code }, role, request, quote, PROMPT.
// Unchanged too: AgentCli::new, with_item, SESSION_MARKER, session_keeps, SessionProbe::running.
```

The interface the tests call:
- a session's process group, named by the fake's `rec/pid` record (the leader's pid is the group's id): `/bin/kill -s 0 -- -<pgid>` exits non-zero right after `run` returns from a session's exit or timeout, and right after `stop_session` returns;
- the session's folder (claude: the `CLAUDE_CODE_TMPDIR` line of `rec/env`; codex: the parent folder of the argv entry after `-o`) does not exist 1 s after `run` returns;
- `/tmp` when a claude session's fake starts, and after its `run` returned: the Behavior's sweep has run.

Private, for the GREEN (names may differ; behavior may not): `const KILL_WAIT: Duration = Duration::from_secs(3);`, `fn kill_until_empty(pgid: u32, kill: impl Fn() -> bool)`, `fn sweep_stale(base: &Path, own: &Path)`.

Doc comments (the GREEN writes them):
- `stop_session`: "returns the phase and agent … once the group is empty or the SIGKILL was sent" becomes "… once the group is empty, or 3 s after the SIGKILL if the group still holds a process (item 047)", and the SIGKILL is "sent again every 10 ms until the group is empty".
- `supervise`: add "After its SIGKILL it sends SIGKILL again until the group is empty, for at most 3 s, unless the runner is stopped (item 047)."
- `Running.output`: "which a stopped `run` never removes" becomes "which `stop_session` removes once the group is empty; a stopped `run` may remove it earlier (item 047)".
- `ClaudeTmp`: add "Creating one also removes the empty `orq-c<pid>-<n>` folders in `/tmp` of pids that no longer exist (item 047)."

`orq run`'s flags, progress lines, refusal texts and exit codes do not change. The journal's format does not change.

## Acceptance criteria (countable)

Both files start like `argv.rs`: `#[allow(dead_code)] #[path = "fixtures/support.rs"] mod support;` and `use support::*;`. Each imports, from `orq_adapter_agent::AgentCli`, `orq_core::{AgentRunner, Phase, SessionEnd, ToolError}`, `std::fs`, `std::path::{Path, PathBuf}`, `std::process::{Command, Stdio}`, `std::sync::Arc`, `std::thread` and `std::time::{Duration, Instant}`, only those it uses (clippy runs with `-D warnings`; a tuple type with a `Result` in it needs a `type` alias). `support.rs` does not change. No fixture is added. No case needs macOS: CI runs on Linux.

### The group wait (`crates/orq-adapter-agent/tests/session_group_wait.rs`)

Names and helpers in the test file:
- `forking(var)`: the shell text, for `Fake::extra`, of a member that forks while the session ends. Exactly, with `<var>` replaced by `CLAUDE_CODE_TMPDIR` or `TMPDIR`:
  ```
  d="$<var>"
  ( i=0; while [ $i -lt 300 ]; do ( /bin/sleep 0.3; /bin/mkdir -p "$d" && printf x > "$d/late.$i"; exec /bin/sleep 30 ) </dev/null >/dev/null 2>&1 & i=$((i+1)); [ $i -eq 5 ] && : > "$rec/forking"; done ) </dev/null >/dev/null 2>&1 &
  while [ ! -e "$rec/forking" ]; do :; done
  ```
  (`rec` is the fake script's own variable). The fake then exits with its code.
- `forking_late(var)`: the same first line, then `/bin/sleep 0.7`, then the same second line without its `[ $i -eq 5 ] && : > "$rec/forking";` part, then `exec /bin/sleep 300` (no wait for `forking`).
- `STOP_FORK`: the shell text, for `Fake::extra`, of a session that ignores TERM and forks when `stop_session`'s grace ends. Exactly:
  ```
  trap '' TERM
  : > "$rec/ready"
  /bin/sleep 2.7
  ( i=0; while [ $i -lt 300 ]; do ( /bin/sleep 30 ) </dev/null >/dev/null 2>&1 & i=$((i+1)); done ) </dev/null >/dev/null 2>&1 &
  exec /bin/sleep 300
  ```
- `group_alive(pgid)`: `/bin/kill -s 0 -- -<pgid>` with standard streams null, run with `.status()`; `true` when it exited 0.
- `cleanup(pgid, folder)`: while `group_alive(pgid)`, for at most 10 s, it sends `/bin/kill -s KILL -- -<pgid>` (standard streams null, result ignored) and sleeps 10 ms. Only then, if `folder` is known, it removes it with `fs::remove_dir_all` (result ignored). It never asserts.
- `folder(case, agent) -> Option<PathBuf>`: for `claude`, the value of the one line of `rec/env` that starts with `CLAUDE_CODE_TMPDIR=`; for `codex`, the parent folder of the entry after `-o` in the `arg.<n>` records. Every record is read with `fs::read_to_string(..).ok()`: a missing record gives `None`, never a panic.
- `pgid(case) -> Option<String>`: `rec/pid` read with `fs::read_to_string(..).ok()`, trimmed (the leader's pid is its group's id: orq starts it with `process_group(0)`; the `pgid` record is not used, because `/bin/ps` may not run inside a sandbox).
- `round(agent, extra, stdout, seconds) -> (bool, bool, Duration, Result<SessionEnd, ToolError>)`: a fresh `Case`; `started = Instant::now()`; `case.runner(&Fake { stdout, extra, ..Fake::default() })` runs `request(&role(agent, None, None), Phase::Green, &case.project, PROMPT, seconds)`; at once `took = started.elapsed()`, `alive = group_alive(pgid)` (`true` when `pgid` is `None`); then it sleeps 1 s; `left = folder(case, agent).exists()` (`true` when `None`); then, before returning and before any assertion, `cleanup(pgid, folder)` (no kill when `pgid` is `None`). It returns `(alive, left, took, result)`.
- A case runs all its rounds first and asserts after the last one. The cleanup loop leaves no process and no folder, even when the product's kill misses a member.

1. A claude session's exit. 5 rounds of `round("claude", &forking("CLAUDE_CODE_TMPDIR"), &["claude-green-result.json"], 20)`. In every round: the result is `Ok(end)` with `end.exit_code() == Some(0)`, `alive` is `false`, `left` is `false`, and `took` is under 10 s. The assertion message names the round and both flags.
2. (the other agent) A codex session's exit. 5 rounds of `round("codex", &forking("TMPDIR"), &["codex-red-events.jsonl"], 20)`. The same four checks per round.
3. (boundary of 1: the timeout path) 8 rounds of `round("claude", &forking_late("CLAUDE_CODE_TMPDIR"), &["claude-green-result.json"], 1)`. In every round: the result is `Ok(end)` with `end.timed_out()`, `alive` is `false`, `left` is `false`, and `took` is under 10 s.
4. (the stop path, choice 2) 12 rounds. Each round: a fresh `Case`; `runner = Arc::new(case.runner(&Fake { stdout: &["claude-green-result.json"], extra: STOP_FORK, ..Fake::default() }))`; a spawned thread runs `runner.run(&request(&role("claude", None, None), Phase::Green, &case.project, PROMPT, 60))` and is never joined (a stopped `run` never returns); the case polls every 5 ms, for at most 30 s, until `rec/ready` exists (the wait never panics); then `started = Instant::now()`, `got = runner.stop_session()`, `took = started.elapsed()`, at once `alive = group_alive(pgid)` (`true` when `pgid` is `None`); then `cleanup(pgid, folder(case, "claude"))`. After all rounds, in every round: `got == Some((Phase::Green, "claude"))`, `alive` is `false`, and `took` is under 10 s.

### The sweep (`crates/orq-adapter-agent/tests/stale_claude_tmp.rs`)

Names and helpers in the test file:
- `tmp()`: `fs::canonicalize("/tmp").unwrap()`.
- `dead_pid()`: spawns `/usr/bin/true` (standard streams null), waits for it, and returns its `id()`.
- `claude_run(case, extra) -> Result<SessionEnd, ToolError>`: `case.runner(&Fake { stdout: &["claude-green-result.json"], extra, ..Fake::default() })` runs `request(&role("claude", None, None), Phase::Green, &case.project, PROMPT, 20)`, and returns the result; the case asserts it is `Ok` after its cleanup.
- `group_alive(pgid)`: as in `session_group_wait.rs` (each file has its own copy).
- `kind(path)`: `fs::symlink_metadata(path)` as `"dir"`, `"file"`, `"link"` or `"none"` (not found).
- Each case removes every path it created in `tmp()`, and kills and waits for every process it started, before its first assertion. Every record it reads is read with `fs::read_to_string(..).ok()`.

5. The sweep removes empty folders of dead orqs and nothing else, at the session's start. `d = dead_pid()`; `live` = a started `/bin/sleep 60` (standard streams null), `l = live.id()`; a fresh `Case`; the folder `<case root>/target` exists. First the case removes any existing entry of the names below, and `orq-c<d>-1.stage`, in `tmp()` (`fs::remove_dir_all` or `fs::remove_file`, results ignored). Then it creates in `tmp()`:
   - removed: the empty directories `orq-c<d>-0` and `orq-c<d>-47`;
   - kept: the directory `orq-c<d>-1` holding the file `data` with the text `x`, made as `orq-c<d>-1.stage` (a name the rule never matches), `data` written in it, then `fs::rename`d to `orq-c<d>-1`, so it is never empty under its final name; the empty directory `orq-c<l>-0` (a live pid); the empty directory `orq-c1-<d>` (pid 1: a non-root probe fails with EPERM, so the pid counts as alive; `<d>` keeps the name unique across concurrent runs); the empty directory `orq-c0<d>-0` (a leading zero); the empty directory `orq-c<d>-x`; the empty directory `orq-c<d>-5-6`; the regular file `orq-c<d>-2`; the symbolic link `orq-c<d>-3` pointing to `<case root>/target`.
   Then `claude_run(&case, extra)`, where `extra` is `if [ -e <path> ]; then printf yes; else printf no; fi > "$rec/swept"` and `<path>` is `quote(&tmp().join(format!("orq-c{d}-0")))`. Then it records every `kind` below and the text of `orq-c<d>-1/data`, removes every path it created, kills and waits for `live`, and asserts: the result is `Ok`; `rec/swept` reads `no` (the fake runs after `create` returned, so the sweep ran at the session's start); `kind` of `orq-c<d>-0` and `orq-c<d>-47` is `"none"`; `kind` of `orq-c<d>-1`, `orq-c<l>-0`, `orq-c1-<d>`, `orq-c0<d>-0`, `orq-c<d>-x` and `orq-c<d>-5-6` is `"dir"`; of `orq-c<d>-2` `"file"`; of `orq-c<d>-3` `"link"`; `orq-c<d>-1/data` read `x`; and `<case root>/target` is a directory.
6. An orq killed during its claude session (the production path, as the four cases of fact 3). A top-level test named `killed_orq_folder_is_swept_when_empty_and_kept_with_files`, run again as a child with `--exact` and `--nocapture`, as item 046's criterion 5 does.
   - The child (`ORQ_ITEM047_CHILD` set) never builds a `Case`. It takes `root` from `ORQ_ITEM047_CASE` and `fake = root.join("bin").join("claude")`, runs `AgentCli::with_programs(&fake, &fake).with_environment(&[("PATH", "/usr/bin:/bin")])` on `request(&role("claude", None, None), Phase::Green, &root.join("project with spaces"), PROMPT, 60)`, and returns (it is killed before that).
   - The parent, for each of two fresh `Case`s, `a` then `b`: calls `case.fake("claude", &Fake { stdout: &["claude-green-result.json"], extra, ..Fake::default() })`, where `extra` is, for `a`, `printf data > "$CLAUDE_CODE_TMPDIR/data"` then a new line, and for both then `printf '%s\n' "$$" > "$rec/ready"` and a new line and `exec /bin/sleep 300`. It starts `std::env::current_exe()` with `.spawn()`, arguments `--exact killed_orq_folder_is_swept_when_empty_and_kept_with_files --nocapture`, `stdin` null, and the variables `ORQ_ITEM047_CHILD=1`, `ORQ_ITEM047_CASE=<case root>` and `PATH=/usr/bin:/bin` added. It polls every 50 ms, for at most 30 s, until `rec/ready` exists, and stops waiting at once if `child.try_wait()` says the child exited (the wait never panics). Then it reads the case's folder (the `CLAUDE_CODE_TMPDIR` line of `rec/env`, as `fa` and `fb`, `None` when missing) and `rec/pid` (`None` when missing), and records whether the folder exists, while the child orq still runs (so no sweep can have removed it yet). Only then it kills the child with `child.kill()` and `child.wait()`.
   - For `b` only, if its pid was read, it then sends `/bin/kill -s KILL -- -<pgid of b>` and polls every 50 ms for at most 5 s until `group_alive` says no. `a`'s session keeps running (an orphan).
   - Then a third fresh `Case` runs `claude_run(&case, "")`. It records the result, `kind(fa)`, `kind(fb)` and the text of `fa/data`. Then, for `a` if its pid was read, it sends `/bin/kill -s KILL -- -<pgid of a>` every 10 ms while `group_alive`, for at most 5 s; it removes `fa` with `fs::remove_dir_all` and `fb` if it exists; and only then asserts. If `a` or `b` never wrote `rec/ready`, the first assertion fails with the message `claude session did not start (inside a sandbox that denies /tmp this is expected; see Process)`. Otherwise: the result is `Ok`; both folders existed while their orq ran; `kind(fb)` was `"none"`; `kind(fa)` was `"dir"` and `fa/data` read `data`.

### Existing tests (none changes)

Locked cases that do not change and must keep passing (the prototype of fact 7 ran the whole workspace):
- `stop_session.rs` AC 2 to 5: `stop_session` may now take up to 3 s more after its SIGKILL; their groups empty at the first SIGKILL (the leader alone, `exec sleep`), so the extra wait costs one probe. AC 3 (a member's TERM trap needs 0.5 s after the leader exits) holds because `run` sends no kill once stopped. AC 4 still returns no sooner than 2.5 s.
- `process.rs`: the timeout and normal-exit cases kill their groups at the first SIGKILL and allow 15 s.
- `session_sandbox.rs` criteria 2, 3, 5, 6 and 7 (`own_folder`): the sweep touches only empty folders of pids that do not exist, never the session's own; criterion 5's scan of `/tmp` for the child's prefix holds.
- `session_tmp.rs`, `session_cuts.rs`, `session_marker.rs`, `review_round1.rs`, `outputs.rs`, `children.rs`, `session_file.rs`, `session_fix.rs`, `session_id.rs`, `argv.rs`.
- The four `orq-cli` cases of fact 3 and every other `orq-cli` case: their sessions end with the first SIGKILL. The interrupt cases allow 5 s (`run_interrupt_startup.rs` `EXIT_LIMIT`, `run_interrupt.rs` `gone`) to 10 s.
- `crates/orq-adapter-item-files/tests/item_areas.rs` AC 10 loads every `docs/items/*.md`, this file among them: its `Area:` and `Fixes release:` lines parse. The tag `shipcraft-orchestrator-v0.1.0` exists in this clone (`git tag -l`), so item 040's T1 accepts it when orq runs the RED.

Which case is which rule's boundary (red.md's "two cases per rule"):
- criterion 1 is the ordinary exit; criterion 2 the other agent and its `-o` folder; criterion 3 the timeout, where the leader is killed by orq, not ended by itself; criterion 4 the stop path, after `stop_session`'s grace. Each also bounds the wait (`took` under 10 s). The children of `forking` and `STOP_FORK` sleep 30 s, so a GREEN that only waits, without sending SIGKILL again, keeps a non-empty group past any bound: it fails `alive` (a bounded wait) or `took` (an unbounded one).
- criterion 5 holds the rule and its boundaries in one run (so the kept paths are not kept by a sweep that never ran), and `swept` pins the sweep to the session's start. The boundaries: a folder with a file, a live pid, a pid that answers EPERM (a non-root run), a leading zero, two names that do not match. The file and the link are controls: any `remove_dir` keeps them. The uid rule, the own-pid skip and the failed-probe rule are reviewed, not tested (Limits).
- criterion 6 is the production path: a killed orq, an orphan that still uses its folder, and one whose group ended.

## Expected size

6 new test cases in two new files, no locked case changed: 6 of the cap of 24. At RED all 6 fail; criteria 1 to 4 with the probabilities of fact 2 (Process).

Product lines (non-test code), predicted, per criterion:
- criteria 1 to 3: `KILL_WAIT`, `kill_until_empty`, its call in `supervise`, about 20 lines;
- criterion 4: the call in `stop_session`, about 4 lines;
- no criterion (Limits): the call in the session-file branch, about 2 lines;
- criteria 5 and 6: `sweep_stale` with its name rule, the emptiness check and the probe with its standard error, and its call in `ClaudeTmp::create`, about 60 lines;
- doc comments: about 12 lines (`stop_session`, `supervise`, `Running.output`, `ClaudeTmp`, the new items);
- docs: about 4 lines of `docs/agents/README.md`.

About 100 lines in all (the prototype changed 76 lines of `src/lib.rs` without comments, fact 7), far under the 1,000-line split rule. If this slice must shrink, the sweep (criteria 5 and 6) moves to its own item: the group wait closes the folder with session data, the sweep only empty ones.
