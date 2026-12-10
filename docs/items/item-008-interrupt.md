# Item 008: orq stops the running agent session when it is interrupted (0.1 Pilot)

Status: proposal by Claude for the RED, revised after three reviews (contract, testability, interface). From item 005 (choice 13 and its Limits), item 006, item 007 (choice 16), spec-04, ADR-002, ADR-003 and ADR-004. Item 007 is merged on main (PR #12, 8e75fd7); this item branches from there.

Item 007 sent Ctrl-C forwarding here (its choice 16). It comes before the PR slice (item 009), so that an interrupt during the agent sessions no longer orphans them. The PR slice's own long waits (`shipcraft pr`, CI, the merge) are children in orq's own process group; item 009 adds their stop to the watcher this item builds.

## Discovery card

- Problem: `AgentCli` starts each session in its own process group (`process_group(0)`, item 005). The terminal sends Ctrl-C (SIGINT) to its foreground group, which holds orq but not the session. So orq dies from the SIGINT, and the codex or claude session keeps running, orphaned. It can still write files and commit on the item's branch after orq is gone. SIGTERM, and SIGHUP when the terminal closes, have the same effect. Item 006's live run also showed codex starting helper processes (a node plugin host, `codex-code-mode-host`) in process groups of their own.
- Success signal: in a temporary git repository with fake `shipcraft`, `codex` and `claude`, a SIGINT sent to `orq run`'s process group while the fake RED sleeps makes orq stop the fake's whole process group, print a three-line refusal and exit 130 within seconds. The fake is gone, its background child never writes its marker, and nothing is committed after the signal. SIGTERM gives 143 and SIGHUP 129, the same way.
- Out of this item: stopping programs orq starts in its own process group (git, `shipcraft status`, `shipcraft red`, the commit hook's suite) when the signal is sent to orq alone; following processes that left the session's group (codex's helpers, claude's tool processes if they do); recording the interruption in a journal (spec-02, the journal item); resuming an interrupted run; SIGQUIT, SIGTSTP (Ctrl-Z) and SIGKILL; Windows; `--dry-run` (it starts no session and keeps the default signal behavior).
- Process for this item's own RED: as in items 006 and 007, the Codex RED sandbox denies writes under `.git` and denies `/bin/ps`, and may deny the network. The RED session writes the tests and the stubs and stops. The stubs compile without the new dependency: adding `signal-hook` is the GREEN's job. The session the user talks to runs `shipcraft red` and the commit outside the sandbox, as AGENTS.md's handover steps say.

## Measured for this item

Checked on macOS (Darwin 27.2.0) with rustc 1.99.1, cargo 1.99.1 and git 2.54.0, in throwaway folders under the session's scratch folder, deleted afterwards. Nothing ran in the real checkout. Each git result below is a single run. Facts 2 to 7 were measured on 2026-12-05 with `signal-hook` 0.3.18; fact 1 was measured again on 2026-12-06 with 0.4.6.

1. `signal-hook` 0.4.6 (the current release; edition 2018, `rust-version = "1.66"`) is in the local cargo cache with `signal-hook-registry` 1.4.5 and `libc` 0.2.191. A throwaway crate with edition 2024, `rust-version = "1.99"`, `unsafe_code = "forbid"` and clippy's `all` lint group, depending on `signal-hook = "0.4"` and calling `flag::register` and `iterator::Signals::new([SIGINT, SIGTERM, SIGHUP])`, built with `cargo build --offline`, and `cargo clippy --offline -- -D warnings` found nothing. `unsafe_code = "forbid"` applies to our crate only, not to the dependency. The lock gained exactly three packages: `libc`, `signal-hook` and `signal-hook-registry`. Started in the background from a non-interactive bash script, the program exited 143 on SIGTERM and 130 on SIGINT: its handler replaced the SIGINT "ignore" that bash gives background jobs.
2. With 0.3.18, a thread reading `signals.forever()` received each signal's number. The program started `/bin/sh -c "( /bin/sleep 3; printf late > marker ) & exec /bin/sleep 300"` with `process_group(0)`. On the signal it ran `/bin/kill -s TERM -- -<pgid>`, wrote one line to stderr and called `std::process::exit(128 + n)`. SIGINT gave exit 130, SIGTERM 143 and SIGHUP 129. Each time the child's pid was gone and no marker existed 3.5 s later.
3. `ctrlc` 3.4.7 (also cached) takes a handler of type `FnMut()`. The handler gets no signal number, even with its `termination` feature. So orq could not tell SIGINT from SIGTERM, could not name the signal, and could not exit with 128 + its number.
4. `signal-hook-registry` 1.4.5 (the version both 0.3.18 and 0.4.6 use) calls a previous handler only when it is neither the default nor "ignore" (its source, lines 248 and 260), and unregistering never restores the default. It has no safe API to read whether a signal was ignored before. So once orq installs its handler, a SIGHUP that `nohup` set to "ignore" is caught (see Limits).
5. A `git commit` killed during a slow `commit-msg` hook, and during a slow `pre-commit` hook, left no `.git/index.lock`, with SIGKILL and with SIGTERM. A `git add` of 800 MB killed 0.7 s after its start, while `.git/index.lock` existed, left `.git/index.lock` behind after SIGKILL to its group, and removed it after SIGTERM.
6. `/bin/sh -c "trap '' TERM; exec /bin/sleep 300"` in its own group kept running after `/bin/kill -s TERM -- -<pgid>`: the ignored TERM survives `exec`. Only SIGKILL ended it (exit 137).
7. In a group whose leader exits on SIGTERM, a member whose TERM trap runs `/bin/sleep 0.5` and then writes a file finished its trap and wrote the file when nobody sent SIGKILL. `/bin/kill -0 -- -<pgid>` fails once the group is empty and reaped.
8. In 0.4.6's source (`iterator/backend.rs`, `Pending::next`), signals pending together are read by slot, so lowest number first, not in arrival order.

Measured by the reviewers on this Mac, not repeated here:

- A child that catches SIGINT and calls `exit(130)` does not stop a bash script: bash continues after it. A child that re-raises SIGINT with the default action does stop the script.
- A group holding only an unreaped zombie: `/bin/kill -s 0 -- -<pgid>` exits 1 (EPERM). `/bin/kill -0 <pid>` on that zombie exits 0.
- A terminal-like group SIGINT while orq's foreground child was `/bin/sleep`: the signal path won over the main thread's own refusal in 30 of 30 runs (without the gate of choice 7).
- A second `Signals::new` for the same signals returns `Ok`.
- `command -v setsid` finds nothing on macOS.

Also known before this item: item 006's live run of a codex RED, where codex's helpers ended together with codex at the run's normal end. They were not measured after a kill. The probe form `/bin/kill -s 0 -- -<pgid>` was run on macOS only; the Linux CI checks it through adapter criteria 3 and 4.

## Choices this item makes where the spec is silent

Each is the plainest reading. Change the item before the RED if one is wrong.

1. Signals: SIGINT (Ctrl-C), SIGTERM (`kill`, a supervisor stopping orq) and SIGHUP (the terminal closed). All three end orq by default and leave the session running, so all three get the same handling. SIGQUIT, SIGTSTP and SIGKILL are out (see Limits).
2. Mechanism: the crate `signal-hook`, version `"0.4"` (0.4.6, fact 1), through its safe `iterator::Signals` and `flag::register` APIs. Reasons: std has no signal API; `unsafe_code` is forbidden in our crates; `Signals` gives the signal's number, which the exit code and the Why line need; `ctrlc` does not (fact 3). It builds offline on this toolchain under the workspace lints (fact 1). 0.3.18 was measured too (facts 2 to 7) and is the fallback if 0.4 breaks a build.
3. One owner per job, and no signal code in an adapter:
    - `orq-cli` holds the `signal-hook` dependency and the watcher. A signal's handler covers the whole process, and only the process's entry point knows every long-running thing it started. Item 009 adds its own stop to the same watcher. ADR-004 and the blueprint allow it: the entry layer has no `external` list. No blueprint change is needed. The GREEN adds `signal-hook = "0.4"` to `crates/orq-cli/Cargo.toml` and commits `Cargo.lock` (CI runs `--locked`).
    - `orq-adapter-agent` gains `AgentCli::stop_session`. It owns the session's process group, so it alone stops it. It gets no dependency and no signal type.
    - `orq-core` gains one pure function, `interrupted_refusal`, that builds the refusal's text. No port, no state, no dependency; `run_red` and `run_green` do not change. This keeps docs/architecture.md's rule that an entry point adds no behavior: the text and its Next logic live in the core, the stop lives in the adapter, and the command line only wires them, as it wires the progress lines.
4. The core never sees the signal. The signal ends the process, so no state changes and no fact is applied. Reasons: a core "interrupted" outcome would need a new port, polled between every step of `run_red` and `run_green`, and changes to their frozen behavior; and once orq stops the session, orq must not continue from what the stopped session left (a codex RED's files would go to `shipcraft red` and a commit). This reverses item 007 choice 16's expectation of a new core outcome. The journal item (spec-02 lists "interrupted" as a result) brings the core in when it records attempts.
5. How the session is stopped: SIGTERM to the whole group first, then SIGKILL to the group after a grace of 3 s if anything is still in it. Reasons: a session may be in the middle of a git command, and SIGTERM lets git remove its `index.lock` while SIGKILL does not (fact 5); SIGTERM also gives codex and claude a chance to stop the processes they started outside the group, which SIGKILL never does; SIGKILL after the grace still ends a session that ignores SIGTERM (fact 6). 3 s is longer than git needs and short enough for a person waiting at a terminal.
    - orq probes the group with `/bin/kill -s 0 -- -<pgid>` every 10 ms and stops waiting when a probe ran and exited non-zero (the group is empty, or holds only an unreaped leader on macOS). A probe that cannot be started counts as "not empty": orq then waits the full grace and sends the SIGKILL. If the Linux CI shows that `-s 0` is not accepted there, the GREEN uses `/bin/kill -0 -- -<pgid>` instead.
    - While a stop is in progress or done, `run` sends no kill of its own: neither the group's SIGKILL after the leader's end (it does today, within 10 ms) nor the timeout's SIGKILL at the deadline. It only reaps the leader. So members get the whole grace (fact 7).
    - After the group is empty or the SIGKILL was sent, `stop_session` removes codex's `-o` folder of that session, since the stopped `run` never drops it.
6. Once `stop_session` was called, `run` never returns and no new session starts. `run` checks this under the runner's lock at its entry (before the agent, timeout, prompt and directory checks, and before it creates codex's `-o` folder), right before the spawn (the spawn and the recording of the new group happen under the same lock, so a session can never start unseen), and at every return. When it finds the runner stopped, it waits forever. Reason: if `run` returned, `run_red` or `run_green` would read the stopped session's leftovers as facts and could run `shipcraft red` and commit before the process exits. A second call of `stop_session`, or one made while the first is still waiting, returns `None` at once and sends nothing.
7. A signal while no session runs (during git, `shipcraft status`, `shipcraft red`, or the commit hook's suite): orq stops no process and ends at once, with the refusal and 128 + the signal's number. orq does not signal its own process group: when orq runs without job control (from a script), that group holds its parent too. A Ctrl-C from the terminal reaches those programs anyway, since they are in orq's foreground group; the program then dies too and the core returns its own refusal. One gate decides which refusal is written: the signal handler sets a flag at once; the main thread checks it before it writes any result and waits forever when it is set; the watcher and the main thread take one lock before they write, and whoever takes it first writes and exits while the other never writes. So orq writes exactly one refusal. Which one wins a terminal Ctrl-C depends on the kernel's order (see Limits).
8. A second signal while the first is handled is ignored. The refusal and the exit code name the first signal. Signals keep their handler until the process exits, so a second Ctrl-C cannot end orq by the default action midway and leave the session running. Signals read together come out lowest number first (fact 8).
9. The refusal, three lines on stderr, built by `orq_core::interrupted_refusal` with `Refusal::new`:
    - `orq refused: orq run was interrupted`
    - Why, with a session: `Why: orq got <SIGNAL> during the <phase> session (<agent>) and stopped that session's process group`, where `<phase>` is `Phase::name()` (`red` or `green`) and `<agent>` is `codex` or `claude`. With no session: `Why: orq got <SIGNAL> while no agent session ran`.
    - Next, when the item's branch exists: item 006 choice 17's line, verbatim, `Next: set aside the session's files (git stash push --include-untracked), then git switch <base> && git branch -D <branch> to start over (this drops any commit on <branch>), or finish the item by hand on <branch>`. The command line knows the branch: its progress callback receives the frozen line `orq: branch <branch> created from <base>` (orq-core's `run_red`, locked by items 006 and 007) and keeps `<branch>`. Otherwise: `Next: run orq run again; if it refuses because the item's branch exists, follow its Next line`.
10. The exit code is 128 + the signal's number: 130 for SIGINT, 143 for SIGTERM, 129 for SIGHUP. `$?` is then what the shell reports for a program ended by that signal. A script is not stopped by it: bash continues after a child that exited 130 (measured in review). Re-raising the signal after the refusal (`signal_hook::low_level::emulate_default_handler`) would stop a script, but it is not taken in 0.1: orq writes its own refusal and exits as every other refusal does, and the tests read an exit code. This extends spec-04's exit codes, so the PR changes spec-04's line to: `Exit codes: 0 ok, 1 refused with a reason and a next step, 2 usage, 128 + the signal's number when orq run is interrupted by SIGINT, SIGTERM or SIGHUP (after the three-line refusal)`.
11. The refusal is written best effort and the exit happens anyway. A SIGHUP from a closed terminal often means stderr is gone, and `eprintln!` panics when its write fails. So the watcher writes with `writeln!` and ignores the error. Its whole handling runs inside `std::panic::catch_unwind`, and it calls `std::process::exit` after it whatever happened, so a panic can never leave orq parked and deaf to signals.
12. The interface is additive and small: one method on `AgentCli` and one function in `orq-core`. No `signal-hook` type appears in it, so the RED's stubs compile without the crate. `AgentRunner` gains nothing. `run_red`, `run_green`, `AgentCli::run` on a runner whose `stop_session` was never called, and every existing public item keep their behavior, so every existing test keeps passing. `AgentCli` stays `Send + Sync`: the command line shares it with the watcher through an `Arc`.
13. Tests send real signals only to a child `orq` started in a process group of its own. The adapter's cases call `stop_session` in process and send no signal. No test signals its own process or its own group.

## Behavior

### `interrupted_refusal` (`orq-core`)

`interrupted_refusal(signal, session, branch, base)` returns `Refusal::new("orq", "orq run was interrupted", <why>, <next>)` with the Why and Next of choice 9. `signal` is written as given. `session` is `Some((phase, agent))` or `None`. `branch` is `Some(<branch>)` once the item's branch was created, else `None`; `base` is used only with a branch. It reads nothing and has no other effect.

### `AgentCli::stop_session` (`orq-adapter-agent`)

`AgentCli` holds, privately and behind one lock, the state of its session: idle, running (the group id, the phase, the agent and codex's `-o` folder), or stopped.

`stop_session()`:

1. Under the lock: if the state is already stopped, returns `None`. Otherwise marks it stopped, keeping what was running.
2. With no session running: returns `None` at once.
3. With a session running, outside the lock: `/bin/kill -s TERM -- -<pgid>`, run as `kill_group` runs its kill (standard input, output and error null, failure ignored). Then the probe of choice 5 every 10 ms until it says empty or 3 s pass. If 3 s pass, `/bin/kill -s KILL -- -<pgid>` once. Then it removes codex's `-o` folder (failure ignored) and returns `Some((phase, agent))`.

`AgentCli::run`:

- As choice 6 says: stopped at entry, before the spawn, or at return means it waits forever. A spawn records the running group, phase, agent and `-o` folder before it releases the lock. A normal return sets the state back to idle in the same locked step.
- While it supervises, if the state becomes stopped, it sends no kill at all and only reaps the leader. Otherwise it behaves as item 005 says (the group's SIGKILL after the leader's end, the timeout, the output grace).
- On a runner whose `stop_session` was never called, nothing changes.

### The command line

- `orq run <project> <item>` (not `--dry-run`) builds `Arc<AgentCli>`. Before `run_green`, it registers SIGINT, SIGTERM and SIGHUP with `signal_hook::flag::register` on one `AtomicBool` and with one `signal_hook::iterator::Signals`, then starts the watcher thread with `std::thread::spawn`. An error is refused with `orq refused: signal handlers cannot be installed`, `Why: <the error>`, `Next: run orq run again; if it fails again, report the detail`, exit 1, and nothing runs. No case checks it.
- The progress callback writes each line first. Then, when the line is `orq: branch <branch> created from <base>`, it keeps `<branch>` for the watcher.
- The watcher reads the first signal, maps it to its name and 128 + its number, calls `stop_session()`, builds `interrupted_refusal(<name>, <its result>, <kept branch>, BASE)`, takes the exit lock, writes the refusal to stderr with `writeln!` (error ignored), and calls `std::process::exit`. Choice 11's `catch_unwind` wraps all of it. Later signals are caught and do nothing.
- When `run_green` returns, `Ok` or `Err`, the main thread checks the flag: if it is set, it waits forever. Otherwise it takes the exit lock, checks the flag again (it waits forever, releasing the lock, if it is set now), writes its result as today and exits with 0 or 1 while it holds the lock.
- `--dry-run`, `--version` and the usage errors install nothing and do not change.

The stdout of a SIGINT during a codex RED, with the repository's roles, is exactly:

```text
orq: item <id>: <title>
orq: branch item/<id>-<slug> created from main
orq: red started: codex (gpt-6.1-sol, effort medium)
```

and stderr is exactly:

```text
orq refused: orq run was interrupted
Why: orq got SIGINT during the red session (codex) and stopped that session's process group
Next: set aside the session's files (git stash push --include-untracked), then git switch main && git branch -D item/<id>-<slug> to start over (this drops any commit on item/<id>-<slug>), or finish the item by hand on item/<id>-<slug>
```

The exit code is 130. No `red ended` line is printed.

### Limits and open points for later items (not tested here)

- Live check after the GREEN, by hand, recorded in the PR, on a throwaway clone with a throwaway item:
    - A real `orq run` with the real codex RED. While codex runs a command, `ps -A -o pid,ppid,pgid,sess,command` is saved. The leftovers to look for are the descendants of orq's agent child in that listing (codex, its helpers such as the node plugin host and `codex-code-mode-host`), by their pids, not by name: other codex or claude sessions of the user may be running. Then Ctrl-C in orq's terminal. The PR records orq's exit code and stderr, the time from Ctrl-C to orq's exit, and a second `ps` that shows none of those pids left. It also records `git status` and whether `.git/index.lock` exists.
    - The same with the real claude GREEN, Ctrl-C while claude runs a long Bash command (for example the tests), to see whether claude's tool processes run outside the session's group.
    - If a process is left, a follow-up item walks the process tree (`ps -A -o pid=,ppid=`) before the kill.
- Codex's helpers in other process groups get no signal from orq. SIGTERM gives codex the chance to stop them; whether it does was not measured (the live check measures it).
- claude's tool processes may run outside the session's group (not measured). A commit they make after orq exits stays. The live check measures it.
- Programs orq starts in its own process group (git, `shipcraft status`, `shipcraft red`, the commit hook's suite) are not stopped by orq. A Ctrl-C from the terminal reaches them too. A SIGTERM or SIGHUP sent to orq alone does not: they finish after orq exits. A `git commit` whose hook passes then lands its commit (and the hook may close a lock) with orq gone. Before following the Next line, check that no git or shipcraft started by that run is still running.
- Corrected by item 055: after the signal, the main thread parks at its next git, gh or shipcraft call and at its next progress line, so nothing is committed after the signal even while the watcher's bounded writes wait.
- With a terminal Ctrl-C while git or Shipcraft runs, the child dies too, and the core's own refusal (exit 1) races the interrupted one. The gate of choice 7 makes orq write exactly one. The flag is set in the signal handler, so the interrupted refusal wins whenever the handler ran before the main thread reaches its check; the signal path won 30 of 30 runs in review even without the flag. It is not guaranteed, and no case tests it (a case asserting the winner could be flaky). The same holds for a signal that arrives as `run_green` ends.
- A session stopped in the middle of a git command after the 3 s grace (SIGKILL) may leave `.git/index.lock` (fact 5). The user removes it after checking that no git process runs.
- A session that commits during the grace, after its SIGTERM, keeps that commit. The Next line's recovery covers it.
- `nohup orq run …` no longer ignores SIGHUP (fact 4): closing the terminal stops the run. Likewise `orq run … &` from a non-interactive script no longer inherits SIGINT as ignored (fact 1), so a Ctrl-C aimed at the script's foreground also stops it, and orq's children get the default disposition instead of the inherited "ignore". Use `tmux` or `screen` (or `setsid` on Linux) to keep a run alive after the terminal closes.
- SIGKILL to orq cannot be handled: the session stays orphaned, as before. SIGQUIT is not watched. Ctrl-Z (SIGTSTP) stops orq but not the session, which keeps running while orq is stopped.
- A signal that arrives after the branch was created and before the progress callback kept its name gets the "run again" Next line. The next run then refuses with item 006's "branch already exists" refusal, whose Next line gives the recovery.
- The probe and the grace's SIGKILL target a group id. If the group empties and its id is reused by a new group in the 10 ms between two probes, the SIGKILL can reach that group. This is item 005's accepted risk, with a wider window.
- "Stops waiting as soon as the group is empty" has no case: only an upper bound on time could check it, and that would be flaky.
- A runner tracks one running session. Two `run` calls at once on one `AgentCli` (not done in 0.1) would leave the first unseen by `stop_session`; the scheduler item makes the state a set of groups.
- Item 009 must add the stop of its own long-running children (for example `shipcraft pr`) to the watcher; as written, the watcher stops only the agent session.
- The tests' "the pid is gone" relies on a reaper of orphans (launchd on macOS, init on Linux). A container whose PID 1 does not reap would keep zombies, which answer `/bin/kill -0` (measured in review).
- Windows is not supported (the adapters already use Unix process groups and `/bin/kill`).
- The interruption is not recorded anywhere but on stderr and in the exit code. The journal item records it.

## Frozen interface

Additions only. Everything items 001 to 007 froze stays as it is.

Crate `orq-core`:

```rust
/// The refusal `orq run` writes when SIGINT, SIGTERM or SIGHUP interrupts it (item 008
/// choice 9). `signal` is the signal's name as written ("SIGINT"); `session` is the phase and
/// agent of the session that was stopped, or `None`; `branch` is the item's branch once it
/// was created, else `None`; `base` is used only with a branch. Pure: reads nothing.
pub fn interrupted_refusal(
    signal: &str,
    session: Option<(Phase, &str)>,
    branch: Option<&str>,
    base: &str,
) -> Refusal;
```

Crate `orq-adapter-agent`:

```rust
impl AgentCli {
    /// Marks this runner stopped. If it is running a session: sends SIGTERM to the session's
    /// process group, then SIGKILL to the group after 3 s if anything is left, removes codex's
    /// `-o` folder, and returns the phase and agent ("codex" or "claude") of that session once
    /// the group is empty or the SIGKILL was sent. Returns `None` at once when no session runs,
    /// and on any call after the first. From the first call on, `run` never returns and starts
    /// no session.
    pub fn stop_session(&self) -> Option<(Phase, &'static str)>;
}
```

`AgentCli` stays `Send + Sync`.

The RED's stubs: `interrupted_refusal` returns `Refusal::new("orq", "stub", "stub", "stub")`; `stop_session` returns `None` and does nothing. Both compile with the crates' current dependencies.

`orq-cli`'s interface: `orq run <project> <item> [--dry-run]` and `orq --version` as before; `orq run` without `--dry-run` exits 130, 143 or 129 after the three lines of choice 9 when it gets SIGINT, SIGTERM or SIGHUP. The PR changes spec-04's exit codes line as choice 10 says.

No blueprint change and no new crate. The new external packages are `signal-hook` in `orq-cli` and, through it, `signal-hook-registry` and `libc`. The PR names ADR-004.

Tests live in new files: `crates/orq-core/tests/interrupted_refusal.rs`, `crates/orq-adapter-agent/tests/stop_session.rs` (in process, item 005's fakes) and `crates/orq-cli/tests/run_interrupt.rs` (the `orq` binary with a real temporary repository and fakes). No locked file changes. No test runs a real codex, claude or Shipcraft, or a network.

How the temporary repositories, the fakes and the signals are built: exactly item 006's section of that name and item 007's additions, with these additions. A case that breaks it is a wrong test, whatever it asserts.

- `stop_session.rs` reuses item 005's locked helper through `#[allow(dead_code)] #[path = "fixtures/support.rs"] mod support;`, unchanged, as `process.rs` does. The runner is `Arc::new(case.runner(&fake))`. `run` is called on a thread started with `std::thread::spawn` (never `std::thread::scope`), which is never joined; when `run` returns, that thread writes a `returned` file in the case's root folder, ignoring any error.
- `run_interrupt.rs` reuses item 006's locked helper through `#[allow(dead_code)] #[path = "fixtures/run_support.rs"] mod support;`, unchanged. Every `git` goes through its `git_at`; every process (`orq`, `/bin/kill`) through its `clean_command`; every fake through its `script`; the child's `PATH` is its `child_path()`. `prepare` and the fakes of `run_green.rs` live in a locked test file and cannot be imported: `run_interrupt.rs` writes its own, following item 007's rules (the git guard, the `.calls` and `.runs` records, the fake `shipcraft` that compares the lock with `/usr/bin/cmp -s`, and every command-line case installing all three fakes).
- `orq` is started with `clean_command`, then `.env("TMPDIR", <case root>/tmp)` (a folder the test creates, so codex's `-o` folder lands inside the case), then `std::os::unix::process::CommandExt::process_group(0)`. So a wrong GREEN that signals its own group cannot reach the test harness.
- The ready record. A waiting fake writes `printf '%s\n' "$$" > <ready record>` as its last step before it waits: after its file writes, its traps and the start of its background children. The record's name is `ready` in the adapter's cases (support's `fake_at` runs `extra` last, so the record goes at the end of `extra`, before `exec /bin/sleep 300`; support's own `pid` record is written before `extra` and is never used to synchronise) and `<agent>.ready` or `shipcraft.ready` in the binary's cases. A record is parsed only when it ends with a newline and the rest is an integer greater than 1, so a partial record never becomes `-0` or `-1`. A background member that sets a trap writes a ready record of its own right after its trap, and the test waits for both.
- The test waits for the ready record by polling every 50 ms with a deadline of 30 s, never with a fixed sleep alone. While it waits, it fails at once without signalling if `returned` exists (adapter) or if `try_wait` says `orq` exited (binary).
- Before each signal it sends, the binary's test calls `try_wait` on `orq`. Only when that returns `Ok(None)` does it run `/bin/kill -s <INT|TERM|HUP> <orq pid>`, or `/bin/kill -s INT -- -<orq pid>` where a criterion says orq's group. If `orq` has exited, the test fails and sends nothing. `orq` is reaped only by that check or after the last signal.
- The test never blocks on `orq`: it polls `try_wait` every 50 ms with a deadline (15 s after the signal), then reads its output. Past the deadline it fails, and the guard cleans up.
- Cleanup guard: right after it starts `orq` or the `run` thread, before any assert, the test creates a guard value, declared after the `Case` so it drops first. On drop, if `orq` was not reaped yet, it runs `/bin/kill -s KILL -- -<orq pid>` (orq and any fake `shipcraft`), then `Child::kill` and `wait`. Then it runs `/bin/kill -s KILL -- -<pid>` for each armed agent record (an agent fake leads its group). A record is armed when the test reads it and disarmed once the test sees that process gone (`/bin/kill -0` fails), so a passing case sends no kill from the guard to a freed pid. The guard ignores every failure and never panics. At the RED, `stop_session` stops nothing and `orq` dies by the default action, leaving the fakes running, so the guard matters.
- "The pid is gone" means `/bin/kill -0 <pid>` fails, polled every 50 ms for at most 5 s after `stop_session` returned or `orq` exited. "The marker does not exist" is checked 5 s after that; the fake's background child writes it 3 s after the fake starts.
- `git status --porcelain=v1 -z --untracked-files=all`'s output is compared as bytes: the expected entry followed by one NUL byte.

## Acceptance criteria (countable)

In `orq-core` (`crates/orq-core/tests/interrupted_refusal.rs`):

1. The text. `interrupted_refusal("SIGINT", Some((Phase::Red, "codex")), Some("item/002-rounds-and-sha"), "main").to_string()` is exactly `orq refused: orq run was interrupted`, `Why: orq got SIGINT during the red session (codex) and stopped that session's process group`, `Next: set aside the session's files (git stash push --include-untracked), then git switch main && git branch -D item/002-rounds-and-sha to start over (this drops any commit on item/002-rounds-and-sha), or finish the item by hand on item/002-rounds-and-sha`, joined by `\n`. With `("SIGTERM", Some((Phase::Green, "claude")), Some("item/002-rounds-and-sha"), "main")` the Why line is `Why: orq got SIGTERM during the green session (claude) and stopped that session's process group` and the Next line the same. With `("SIGHUP", None, None, "main")` the three lines are `orq refused: orq run was interrupted`, `Why: orq got SIGHUP while no agent session ran`, `Next: run orq run again; if it refuses because the item's branch exists, follow its Next line`.

In `orq-adapter-agent` (`crates/orq-adapter-agent/tests/stop_session.rs`), in process, with a 60 s timeout and support's `PROMPT`:

2. A session running, two sub-cases, each in its own `Case`: a codex role with `Phase::Red`, and a claude role with `Phase::Green`. The fake's `extra` is `( /bin/sleep 3; printf late > "$rec/marker" ) &`, then the ready record, then `exec /bin/sleep 300`. After the ready record, the test calls `stop_session()`. It returns `Some((Phase::Red, "codex"))` (or `Some((Phase::Green, "claude"))`) within 10 s. The ready pid is gone. 5 s after it returned, `marker` and `returned` do not exist. For codex, support's `clean_output_path(&case.args(), &case.project)` holds (the `-o` folder was removed). A second `stop_session()` returns `None` within 1 s.
3. SIGTERM first, and the grace kept. Codex, `Phase::Red`. The fake's `extra` starts a member `( trap '/bin/sleep 0.5; printf done > "$rec/member.done"; exit 0' TERM; printf '%s\n' "$$" > "$rec/member.ready"; /bin/sleep 300 & wait ) &`, then runs `trap 'printf term > "$rec/leader.term"; exit 0' TERM`, writes the ready record, and runs `/bin/sleep 300 & wait`. The test waits for `ready` and `member.ready`. `stop_session()` returns `Some((Phase::Red, "codex"))` within 10 s. Right after it returns, `leader.term` and `member.done` both exist (SIGTERM was sent, and no SIGKILL reached the group while it was ending, neither from the grace nor from `run` after the leader's exit 0). 2 s later `returned` does not exist.
4. SIGKILL after the grace. Codex, `Phase::Red`. The fake's `extra` is `trap '' TERM`, then the ready record, then `exec /bin/sleep 300`. `stop_session()` returns `Some((Phase::Red, "codex"))` no sooner than 2.5 s and within 10 s after the call. The ready pid is gone.
5. No session running. On a fresh runner (support's `Fake::default()`), `stop_session()` returns `None` within 1 s, and a second call returns `None` too. Then `run` is called on a new thread (codex, `Phase::Red`). 2 s later `returned` does not exist and `case.never_ran()` holds.

The `orq` binary (`crates/orq-cli/tests/run_interrupt.rs`), with a real temporary repository whose one commit holds the live `.shipcraft.toml` (`red` codex, `green` claude), item 002 at `docs/items/item-002-rounds-and-sha.md`, `brief-red.md` and `brief-green.md` at `.shipcraft/briefs/`, and a `.gitignore`, as in item 007. orq runs as `orq run <project> 002`. Unless a criterion says otherwise, the fake `codex` as the RED writes `crates/demo/tests/red case.rs`, starts `( /bin/sleep 3; printf late > <case>/codex.marker ) &`, writes `codex.ready`, and runs `exec /bin/sleep 300`. Every fake not expected to run records its call and exits 97.

6. Ctrl-C during a codex RED: SIGINT to orq's group. orq exits with code 130 within 15 s. stdout is exactly the three lines under Behavior (title `CI and review rounds, tied to the commit SHA (0.1 Pilot)`, branch `item/002-rounds-and-sha`). stderr is exactly the three lines of criterion 1's first sub-case. Afterwards the codex pid is gone, `codex.marker` does not exist, `item/002-rounds-and-sha` is checked out, `git rev-list --count main..HEAD` is 0, the porcelain output is exactly `?? crates/demo/tests/red case.rs` and one NUL byte, the fake `shipcraft` recorded exactly `status`, `claude.runs` does not exist, and `<case root>/tmp` holds no entry.
7. The other two signals, each in its own repository, sent to orq's pid:
    - SIGTERM during a claude GREEN: the fake `codex` RED is item 006's (it writes its file, prints `codex-red-events.jsonl`, writes `codex-red-last-message.txt` to its `-o` path and exits 0). The fake `claude` writes `crates/demo/src/green.rs`, starts the same background marker writer with `claude.marker`, writes `claude.ready`, and runs `exec /bin/sleep 300`. orq exits with code 143 within 15 s. stdout is exactly item 007's seven RED lines, then `orq: green started: claude`. stderr is exactly the three lines of criterion 1's second sub-case. The claude pid is gone, `claude.marker` does not exist, `git rev-list --count main..HEAD` is 1 with HEAD's subject `test: RED for item 002`, the porcelain output is exactly `?? crates/demo/src/green.rs` and one NUL byte, and `shipcraft.calls` is `status`, `red`, `status`.
    - SIGHUP during a codex RED: as criterion 6, with exit code 129 and the Why line `Why: orq got SIGHUP during the red session (codex) and stopped that session's process group`.
8. A second signal. The fake `codex` writes its file, runs `trap '' TERM`, writes `codex.ready`, and runs `exec /bin/sleep 300`. The test sends SIGINT to orq's pid, waits 0.5 s, and sends SIGTERM to orq's pid (a higher number than SIGINT's, fact 8). orq exits with code 130 within 15 s, stderr is exactly the three lines of criterion 6 (one refusal, naming SIGINT), and the codex pid is gone.
9. A signal while no agent session runs, sent to orq's pid:
    - SIGHUP before the branch: the fake `shipcraft`, for `status`, writes `shipcraft.ready` and runs `exec /bin/sleep 300` (only in this sub-case). orq exits with code 129 within 15 s, with nothing on stdout. stderr is exactly the three lines of criterion 1's third sub-case. `main` is still checked out, no branch `item/002-rounds-and-sha` exists, and neither `codex.runs` nor `claude.runs` exists.
    - SIGTERM during `shipcraft red`: the fake `codex` RED is item 006's; the fake `shipcraft`, for `red`, writes `shipcraft.ready` and runs `exec /bin/sleep 300`. orq exits with code 143 within 15 s. stdout is exactly the first four RED lines (`item`, `branch`, `red started`, `orq: red ended: exit 0`). stderr is exactly `orq refused: orq run was interrupted`, `Why: orq got SIGTERM while no agent session ran`, and the Next line of criterion 1's first sub-case. `git rev-list --count main..HEAD` is 0 and `claude.runs` does not exist.
    In both, right after orq exits and before any assert, the test runs `/bin/kill -s KILL -- -<orq pid>`: the group still holds the sleeping fake `shipcraft`, so its id is not free (choice 7: orq does not stop it).

Expected size: 9 test cases, under the limit of 40 and this item's cap of 20, by this budget (cases per criterion):

- `orq-core` (`interrupted_refusal.rs`): 1 for criterion 1: 1.
- `orq-adapter-agent` (`stop_session.rs`): 1 for each of 2 to 5: 4.
- The `orq` binary (`run_interrupt.rs`): 1 for each of 6 to 9: 4.

A criterion's sub-cases go inside its cases, as in items 003 to 007. A packed case loops over its sub-cases with each assert labelled by its sub-case. Counted by distinct scenarios, these cases hold 14: 3 in the core, 5 in the adapter (2, 1, 1 and 1 for criteria 2 to 5) and 6 in the binary (1, 2, 1 and 2 for criteria 6 to 9). The PR says so once.

The RED may move a case between criteria but may not go past 20 cases in all, and it drops no criterion to fit. It changes no locked file. If it cannot cover a criterion within that, it stops before `shipcraft red` and reports.

## Review round 1 (PR #13, one Blocking finding)

The interface is unchanged. Choice 11 says "the refusal is written best effort and the exit happens anyway", but the watcher wrote the refusal to stderr with a blocking write before `process::exit`. Ignoring a write error does not help when the write never returns. When stderr is a pipe that is full and that nobody reads (a script's log consumer that stopped), orq never exited, and every later signal was ignored.

The rule is now: the exit never waits on the refusal's write for more than 1 s. The watcher hands the refusal to a writer (for example a thread of its own) and waits at most 1 s for it to finish, then calls `process::exit(128 + n)` whether or not the write finished. The same bound holds for the main thread's final write when `run_green` returns after a signal was seen. With a stderr that accepts the write, the refusal is still written in full before the exit, as criteria 3 to 9 check.

10. stderr is a full pipe that nobody reads. The test makes a pipe with `std::io::pipe()`, fills its write end from a helper thread that writes until it blocks (the thread is left blocked), and gives a clone of the write end to orq as stderr; stdout goes to a file in the case folder. With a fake `shipcraft` whose `status` records `ready` and then runs `exec /bin/sleep 60` (orq is idle in `shipcraft status`, as in criterion 9), the test sends SIGTERM to orq's pid once `ready` exists: orq exits with 143 within 4 s of the signal. The same with the fake `codex` of criterion 6 (a RED session running) and SIGINT: orq exits 130 within 7 s (the 3 s grace, the 1 s write bound and margin), and the fake codex's recorded pid is gone. The test never drains the pipe before orq exits; afterwards it kills the leftover `sleep` by the pid the fake recorded, and orq's process group, as criterion 9's guard does.

Size: 1 new case, 10 in all, in a new file `crates/orq-cli/tests/run_interrupt_blocked.rs` (the item's test files are locked), following the same rules for temporary repositories, fakes and signals.

## Review round 2 (PR #13, one Blocking finding)

The interface is unchanged. The watcher registered the flag handlers before the signal iterator. A signal that arrived between the two set the interrupted flag but never reached the iterator. The main thread then parked for good (choice 7's "ends at once" broke), and only a second signal ended orq. The review hit it in 7 of 600 launches with a SIGTERM sent 0.5 to 2 ms after the start.

The rule is now: no handled signal is lost at any moment after orq installs its handlers. Every signal that sets the flag also reaches the watcher, or the watcher sets the flag itself when it reads a signal. For example, register the iterator before the flag, or keep only the iterator and set the flag from the watcher. And a signal that arrives before the handlers are installed keeps its default action, so orq dies by it.

11. The startup race. The project has a `.shipcraft.toml` and nothing on PATH but `/usr/bin:/bin` (no `shipcraft`), so orq refuses quickly, as in the review's probe. The test starts `orq run <project> 002` 1000 times, each in its own folder under the case, with stdout and stderr to files. It sends SIGTERM to orq's pid at a delay that cycles from 0.3 ms to 1.5 ms in steps of 0.05 ms, unless orq has already exited. Each launch must end within 5 s of its signal. Any of these ends passes: exit 143; death by signal 15 (`status.signal() == Some(15)`, the default action before the handlers); and exit 1 with orq's usual refusal for a missing `shipcraft` on stderr, because orq may finish that refusal before the signal arrives, and `/bin/kill` still reaches a process that exited but is not yet reaped. Only a hang fails the case: this criterion checks that no signal is lost, not which of the two ends wins. Any launch still running 5 s after its signal fails the case, which then kills that orq's process group and reaps it. On the reviewed code, about 1 launch in 85 hangs, so 1000 launches fail the case every time in practice (a pass on that code needs no hit in 1000 tries, about 1 chance in 100,000; Shipcraft refuses a RED whose failure does not repeat, and 400 launches passed once under the full suite's load). Every launch is reaped before the case ends.

Size: 1 new case, 11 in all, in a new file `crates/orq-cli/tests/run_interrupt_startup.rs`, following the same rules for fakes and signals (no git repository is needed).
