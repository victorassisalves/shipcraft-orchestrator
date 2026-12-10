# Item 058: orq resolves the agent program itself, and a found program that cannot start is Failed (0.2 Flow)

Area: agent

Fixes release: shipcraft-orchestrator-v0.1.0

A fix of shipped behavior, and escape item E4. Two defects share one spawn site in the agent runner. First (escape F1): orq hands `Command::new` the program as it was given, then sets the child's working directory to the session worktree. So a relative program path, and a bare name found through a relative or empty `PATH` entry, are looked up in the worktree, not where orq runs. A `codex` file that a session wrote into the worktree can run as the next session's agent. Second (escape F3): every `ENOENT` from the start becomes `Missing`, so an existing program whose `#!` interpreter is missing is reported as "not installed". Spec-06 point 6 decides the rule. This item makes the agent runner follow it. Both escapes are recorded under `docs/escapes/` after the merge.

Status: draft by Claude for the RED. Victor accepted every recommended default of the environment contract on 2026-12-09 (spec-06), and delegated the delivery of the 0.2 items autonomously (item 049's Status). Spec-06 leaves this item some readings and texts to freeze. The orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: orq resolves the program at each run, before the start, and spawns an absolute path (spec-06 point 6). A program whose text holds a `/` is a path. A relative one is made absolute against orq's working directory with `std::path::absolute`, which does not touch the disk: it keeps `..` and a trailing `/`, drops `.` and repeated `/`, and resolves no symlink.
- choice 2: a program with no `/` is a bare name, also when it is given to `with_programs` (`with_programs("codex", …)` looks `codex` up on `PATH`, as today). This is the shell's rule and `execvp`'s. An empty program, `.` and `..` are `Missing { program: <as given> }`, with no lookup.
- choice 3: the lookup of a bare name, entry by entry of the `PATH` of the child's environment. An empty entry and a relative entry (`.` included) are skipped. The first entry where `<entry>/<name>` is a regular file with an execute bit wins. When no entry has one, the first entry where `<entry>/<name>` exists at all wins, so its start fails as `Failed` with the OS error. When nothing exists at any entry, or the child's environment has no `PATH`, or it is empty, the result is `Missing { program: <name> }`. orq never falls back to its own `PATH` or to a default path. The child's `PATH` is not changed.
- choice 4: `Missing` for a path shows the absolute path orq looked for (spec-06). A bare name that no entry holds keeps its name.
- choice 5: the texts. A found program whose start fails with `ENOENT` is `Failed { what: "<agent> session", detail: "cannot start <absolute path>: <io error>; the file exists, so its #! interpreter or its loader may be missing" }`. Any other start error is `Failed` with `cannot start <absolute path>: <io error>`, as today but with the absolute path.
- choice 6: the lookup runs right after the directory check (item 005 check 4) and before the temporary folders and the session file are created. So a bare name that no entry holds creates nothing.
- choice 7: the child's `argv[0]` stays what it is today for a bare name: the name (`std::os::unix::process::CommandExt::arg0`), as a shell and `execvp` pass it. For a path it is the absolute path orq spawns.
- choice 8: the resolver is private to `orq-adapter-agent`, written as one free function that does not use `AgentCli`, so the follow-up item can move it unchanged. No public item is added or changed; only doc comments change.
- choice 9: two records, one per escape (`docs/escapes/pr10-ab0a0a741908-F1.md` and `…-F3.md`), and their two rows in `docs/escapes/README.md`. The orchestrating session writes all four, from the exact text under Behavior, in one docs-only commit on main right after the merge (AGENTS.md's mechanical lane). The GREEN changes product code only. This departs from item 056, whose GREEN was asked to write its record: that GREEN left the record out, and it was added on main afterwards (dfec887). Every escape item adds rows to the same table, so rows written in item branches would conflict.
- choice 10: the `Fixes release:` line names `shipcraft-orchestrator-v0.1.0` (fact 13). No `Reported at:` line: the probe reports and the notes give the recheck date (2026-12-09) but no time of first report.
- choice 11: the area is `agent` only. The product change is in `crates/orq-adapter-agent/src/lib.rs`. No other escape item (055 to 062) changes that file (fact 14).

This item amends item 005: its Behavior check 5 ("or the path as given to `with_programs`"; "When that environment has no PATH, the lookup is the standard library's default and no case checks it") and its criterion 13 ("`Missing { program: <that path> }`"). From this item on, `Missing` carries the absolute path for a path, and a missing or empty `PATH` gives `Missing { program: <name> }`. Item 005's locked case for criterion 13 passes an absolute path, so it does not change (fact 11). The post-merge docs commit adds one line to item 005's Limits (criterion 10).

The file is `docs/items/item-058-spawn-errors.md`, so the branch is `item/058-spawn-errors`. Run it with plain `orq run` (or a queue entry without `--draft`).

Sources. AGENTS.md (the `--fix` rule; format and lint), `.shipcraft/briefs/red.md` (two cases per rule; controls are fine), spec-04 (refusals are three lines), spec-06 point 6 and its criterion 7, which this item enforces, ADR-004 and `architecture/blueprint.toml` (adapters depend on the core only; the core does no I/O), item 005 (Behavior "Starting a session", check 5, criterion 13), item 008 choice 6 (a stopped runner never returns), items 029 and 044 (the child's environment; `session_keeps` keeps `PATH`), item 046 fact 12 (claude fakes inside a sandbox), item 048 (a lock left open by a sandboxed hook), item 056 (the shape of an escape item and of `docs/escapes/`), item 040 (the `Fixes release:` line), item 023 (the `Area:` line). The escape records `pr10-ab0a0a741908-F1` and `pr10-ab0a0a741908-F3`, the escapes README and the contract draft's point 6, all in the notes repository. Code read on main dfec887, where `crates/orq-adapter-agent` is the same as at a39c229 (fact 12): `crates/orq-adapter-agent/src/lib.rs` (`new` 125, `with_programs` 135, `with_environment` 145, `child_environment` 169, `wait_forever` 237, `run` 245 to 256, `run_session` 261, the directory check 292 to 307, the temporary folders 309 to 326, the program 332 to 335, the session file 338, `Command::new` 343 to 352, the stopped check 355 to 361, the spawn arm 362 to 378, `KEPT_NAMES` 1104, `session_keeps` 1136), `crates/orq-adapter-agent/src/children.rs` (99), `crates/orq-adapter-agent/tests/process.rs` (the child rerun, 134 to 179), `crates/orq-core/src/lib.rs` (`tool_refusal` 521, `Stage::tool` 1068 to 1081), and the locked tests named under "Locked cases the change could affect".

## Discovery card

- Problem:
  - `AgentCli::with_programs(Path::new("bin/codex"), …)` runs the worktree's `bin/codex` when there is one, and says `Missing { program: "bin/codex" }` when only orq's working directory holds it.
  - Reachable today through `orq run`: `AgentCli::new()` runs the bare name `codex` with orq's own `PATH`. A relative entry (`bin`, `node_modules/.bin`) or an empty one (`:`, which means the current folder) is looked up in the session worktree. A session can leave a `codex` there that runs as the next session's agent.
  - An executable `codex` whose `#!` interpreter is missing gives `Missing`, so `orq run` says `codex is not installed or not on PATH` and asks the person to install it.
  - Both defects passed RED, GREEN and review of PR #10 and were found later by a probe. Nothing in the repository records them.
- Success signal, with fake programs only:
  - with orq's working directory and the worktree each holding `bin/codex`, `with_programs(Path::new("bin/codex"), …)` runs orq's;
  - with `PATH=bin:<abs>` in orq's own environment and `AgentCli::new()`, the `codex` in `<abs>` runs, never the worktree's or orq's `bin/codex`, and the child sees that `PATH` unchanged;
  - `PATH=:<abs>` and `PATH=.:<abs>` run `<abs>/codex`, never a `codex` in the worktree or in orq's folder; `PATH=` and `PATH=.` give `Missing { program: "codex" }`;
  - an executable file `#!/nonexistent/interp`, given by path or found on `PATH`, gives `Failed { what: "codex session", .. }` with the hint, for `claude` too;
  - no lookup ever reaches a program on orq's own `PATH` when the child's environment says otherwise.
- Out of this item:
  - git, gh and shipcraft spawns (spec-06: a later item moves them to the helper);
  - the slot children of `orq queue` (`children.rs`), which start orq's own absolute path;
  - a refusal that names a skipped `PATH` entry;
  - the tools the agent itself starts (they keep the child's `PATH` as given).
- Process:
  - This item is delivered by `orq run`. orq reads the `Fixes release:` line and runs `shipcraft red --fix --fixes-release shipcraft-orchestrator-v0.1.0` (item 040). If the RED session locks the RED itself, it runs that exact command.
  - No stub is needed: the interface exists and does not change. The RED commit holds one new test file and the lock, `test: RED for item 058`. The RED uses exactly the file name and the nine function names under Acceptance criteria; if it cannot, it stops and reports. Before `shipcraft red`, the RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`. The RED writes no test that reads `docs/`.
  - The GREEN changes `crates/orq-adapter-agent/src/lib.rs` only (the resolver, the spawn arm, `arg0`, the doc comments), runs `cargo fmt` and clippy, and makes one commit.
  - Claude fakes inside a sandbox. Criterion 7's `claude` part starts a claude fake, and orq first creates claude's folder in `/tmp`. Inside codex's sandbox and claude's, that creation fails with `cannot create claude's temporary directory under /tmp` (item 046 fact 12). So a codex RED that runs criterion 7 inside its sandbox sees that `Failed` instead of the hint; it checks the case outside the sandbox, or reads the codex part (which runs first) as the reason. A GREEN that sees this text inside its sandbox does not report criterion 7 as a wrong test. If the GREEN's commit leaves the lock open because the hook ran inside the sandbox, orq's item 048 check closes it outside. Every other case uses the `codex` agent only.
  - Right after the merge, the orchestrating session writes the docs commit of criterion 10 and runs its checks.

## Measured for this item

Checked on 2026-12-09 on macOS (Darwin 27.2.0) with the pinned toolchain 1.99.1, in throwaway folders under the session's scratch folder, deleted afterwards. Copies were made with `git archive`: a39c229 (the pre-fix sha) and main. The fixed build was the main copy with a prototype of choices 1 to 6 (56 lines added and 5 removed in `lib.rs`), after `cargo fmt`. The reproduction scripts build in their own temporary folder. Nothing ran in the real checkout. Only fake programs ran; no real `codex`, `claude`, `shipcraft`, `git` push or `gh` ran.

1. At a39c229, a driver built against `orq-core` and `orq-adapter-agent` (the F1 reproduction under Behavior), run from a folder `orq` that holds `bin/codex`, with a session folder `project`:
   - `with_programs("bin/codex", …)`, both folders holding `bin/codex`: the worktree's ran.
   - The same, only `orq` holding it: `Err(Missing { program: "bin/codex" })`.
   - `AgentCli::new()` with `PATH=bin:<tmp>/none`: the worktree's `bin/codex` ran.
   - `AgentCli::new()` with `PATH=:<tmp>/none`, the worktree holding `codex`: the worktree's `./codex` ran.
2. At a39c229, the F3 reproduction: an executable `<tmp>/bin/codex` holding `#!/nonexistent/interp` gives `Err(Missing { program: "<tmp>/bin/codex" })` through `with_programs`, and `Err(Missing { program: "codex" })` through `new()` with `PATH=<tmp>/bin`. A path with no file gives `Missing` with that path.
3. More cases at a39c229 (`with_environment`, `new()`): `PATH=bin:<abs>:/usr/bin:/bin` runs the worktree's `bin/codex`, not `<abs>/codex`. `PATH=` (empty) runs the worktree's `./codex`. No `PATH` in the child's environment gives `Missing { program: "codex" }`; the standard library then looks in its default path (`/usr/bin` and `/bin` here, which hold neither `codex` nor `claude`), not in the test process's `PATH`. A mode-644 `codex` alone on `PATH` gives `Failed { what: "codex session", detail: "cannot start codex: Permission denied (os error 13)" }`, and so does a folder named `codex`. Either one before an executable `codex` on `PATH` is passed over, and the executable runs. `with_programs("codex", …)` with `PATH=<abs>` runs `<abs>/codex` (a bare name goes through `PATH`).
4. `std::path::absolute` on 1.99.1, with the working directory `<w>`: `bin/codex` gives `<w>/bin/codex`; `./a/.././b//c/` gives `<w>/a/../b/c/`. The working directory is the real path (`getcwd`), so under macOS's `/var` symlink it starts with `/private/var`.
5. With the prototype, the same driver: `with_programs("bin/codex", …)` runs orq's `bin/codex` whether or not the worktree holds one. `new()` with `PATH=bin:/usr/bin:/bin` or `PATH=:/usr/bin:/bin` gives `Missing { program: "codex" }`; `PATH=bin:<abs>:/usr/bin:/bin` runs `<abs>/codex`. `PATH=` gives `Missing { program: "codex" }`. The bad-interpreter file gives `Failed { what: "codex session", detail: "cannot start <tmp>/bin/codex: No such file or directory (os error 2); the file exists, so its #! interpreter may be missing" }`, by path and through `PATH`. The mode-644 file and the folder give `Failed` with `cannot start <abs>/codex: Permission denied (os error 13)`. A missing path still gives `Missing` with that path. The frozen hint adds "or its loader" after this run (choice 5); nothing else in the text changed.
6. Both reproduction scripts, exactly as written under Behavior, run as `sh repro.sh <copy> --offline` against the a39c229 copy on 2026-12-09, printed exactly the "Observed at the pre-fix sha" blocks. The F1 script's `PATH` forms use an empty `<tmp>/none` folder instead of `/usr/bin:/bin`, and both scripts copy `rust-toolchain.toml` beside the driver; that final form was run at the base. The "Expected" blocks were printed by the prototype with the earlier form (`/usr/bin:/bin`, the hint without "or its loader"); the final blocks differ only in those labels and in the hint, and were not rerun.
7. The nine test functions of an earlier form of criteria 1 to 9, at a39c229: seven failed, each for its own reason (the worktree's fake ran, `Missing` instead of `Failed`, `cannot start codex` instead of the absolute path, or a child run that ended in `Missing`). Criteria 6 and 9 passed (controls). With the prototype, all nine passed. That file was 286 lines after `cargo fmt`, and clippy with `-D warnings` passed on it. The criteria below then changed after review, and were not rerun: criteria 4, 5, 6 and 8 run in a child with a decoy `PATH`, criteria 2 and 5 use `codex` instead of `claude`, criterion 6's no-`PATH` form uses `with_programs("orq-058-agent")`, criterion 8 adds the `with_programs("codex")` form, and criterion 4's child runs in orq's folder, which holds a `codex`. The split of seven failing and two controls was re-derived by hand from facts 1 to 3: none of these changes turns a failing case into a passing one at the base, or the reverse.
8. Reverting one escape on the prototype: with the `ENOENT` arm back to plain `Missing` (F3 only), criteria 7 and 8 fail and the other seven pass. With the lookup replaced by "spawn the program as stored" (F1 only), criteria 1 to 5 and 8 fail (8 because the bare name is not found by orq any more) and criteria 6, 7 and 9 pass. Re-derived by hand for the final criteria: the same split.
9. With the prototype, every test of `orq-adapter-agent` passes (`cargo test -p orq-adapter-agent --no-fail-fast`), and every test of `orq-cli` passes (191 tests in 51 test binaries), run with `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE` and `ORQ_SESSION` removed from the environment. `cargo clippy -p orq-adapter-agent --all-targets --locked -- -D warnings` passes. `orq-core` does not change.
10. The two production-path tests (`process.rs` `inherited_environment_and_open_stdin_use_the_production_path` and `session_marker.rs` `an_inherited_marker_is_replaced_on_the_production_path`) put an absolute fake folder first on the child's `PATH`; with the prototype both pass.
11. No locked test passes a relative program or a relative `PATH` entry. Every `Missing` assertion in `crates/orq-adapter-agent/tests` passes an absolute path (`argv.rs` 297, `draft_runner.rs` 119, `session_sandbox.rs` 233), and `std::path::absolute` returns an absolute path unchanged. No locked test asserts the text `cannot start <bare name>`: the only `cannot start` assertions are in `children.rs` (another spawn). No locked test reads a fake's `$0` or `argv[0]`.
12. `git diff --stat a39c229 dfec887 -- crates/orq-adapter-agent` is empty, so the line numbers cited here hold on main.
13. `git blame` at a39c229 on `lib.rs` 125 to 143 and 343 to 352 names 26b8a65 (PR #10, squashed; parent b1cdc6c) for most lines, among them `Command::new(program)` and `.current_dir(&dir)`; lines 130, 140 and 348 come from later items (042d9f7, a3b4202 and c6760c1 add fields and the environment). The `NotFound` arm (369 to 372) was moved by 9a1cb58 (#20); at 26b8a65 the same arm is line 179, after `Command::new(program)` and `.current_dir(&dir)` at 166 and 169. `git tag --contains 26b8a65` lists `shipcraft-orchestrator-v0.1.0` first.
14. The other escape records name these product files: E1 `orq-cli/src/main.rs` and `orq-core/src/lib.rs`; E3 `orq-cli/src/main.rs`; E5 to E7 `orq-adapter-git`, `orq-core`; E8 `orq-core`. None names `crates/orq-adapter-agent`. The drafts of items 055, 057, 059, 060, 062 and 063 declare `Area: signal`, `argv`, `run, branch`, `worktree`, `replay` and `stderr, cli, pending`; only 055 names `orq-adapter-agent/src/lib.rs`, as a source it reads, and 063 names `orq-adapter-agent/tests/children.rs` and `review_round1.rs`, which this item does not touch. Item 056 merged as 36c5534 (#88), and dfec887 added `docs/escapes/README.md` and its first record. The local item branch is `item/054-human-minutes`. `agent` passes `valid_area` (item 023), and no planned escape item proposes it.

## Choices

1. Resolve at each run, against orq's working directory (spec-06).
   - spec-06 decides it: "orq resolves the program before the spawn and spawns an absolute path."
   - At each run, not in `with_programs`: the constructor stays infallible and keeps its signature. orq never changes its own working directory, so both readings give the same path in production.
   - `std::path::absolute`, not `canonicalize`: it does not need the file to exist, so a missing program is still `Missing` with a path. It resolves no symlink, so the path shown is the one orq was given, made absolute.
2. A `/` makes a path; no `/` makes a bare name.
   - `new()` is `with_programs("codex", "claude")` in effect. One rule for both keeps today's behavior for a bare name given to `with_programs` (fact 3).
   - An empty name, `.` and `..` hold no `/`, but `<entry>/<name>` would be the entry folder or its parent, which exists and would be chosen. So they are `Missing` as given, with no lookup.
3. The lookup follows `execvp`, minus the unsafe entries.
   - Skipping empty and relative entries is spec-06's rule. `.` is a relative entry.
   - "First executable regular file, else the first thing that exists" keeps today's results for the cases of fact 3, when the execute bits apply to orq's user: a non-executable file or a folder is passed over when a later entry has a program, and is reported as `Failed` with the OS error when none has. The lookup reads mode bits only (Limits).
   - No `PATH` in the child's environment, or an empty one, is `Missing` by name: orq has no entry to look in. This drops the standard library's default path (fact 3), which item 005 left unchecked. orq never reads its own `PATH` when the child's environment is explicit: that `PATH` is not the one the child gets.
4. `Missing` shows the absolute path; a bare name keeps its name (spec-06 and its open question for point 6, confirmed here).
5. The `Failed` detail with the hint.
   - It keeps item 005's `Failed { what: "<agent> session", detail }` and today's `cannot start <program>: <io error>` start, so the core's refusal does not change: `orq refused: codex session failed`, the detail as Why, and `Next: fix what codex session reported, then run again`.
   - `ENOENT` for an existing file means the kernel could not find something the file names: its `#!` interpreter, or its loader (an ELF binary built for another libc or architecture). The hint names both.
   - "Exists" is `std::fs::metadata` on the absolute path after the failed start. It follows symlinks, so a dangling symlink is `Missing`, as today (criterion 9). The check runs after the start, so a file removed between the lookup and the start is `Missing`.
6. The lookup runs before the temporary folders and the session file.
   - Item 005's checks 1 to 4 already run before anything is created. A program that is not there is the same kind of pre-start fact. A bare name not found now creates and removes nothing.
   - A path is not checked for existence before the start: the start tells. Its `Missing` comes from the start, as today.
   - A stop is unaffected: `run` parks when the runner is stopped at its return, whatever `run_session` returned (lib.rs 245 to 256, item 008 choice 6). So a lookup failure during a stop parks too.
7. `argv[0]` stays the bare name.
   - Today `Command::new("codex")` passes `codex` as `argv[0]`, as a shell does. Programs that dispatch on `argv[0]` or re-run themselves through it keep working the same way. One `arg0` call keeps it; no case can see it, since the `#!/bin/sh` fakes see the script path as `$0` (Limits).
   - For a path, `argv[0]` is the absolute path: a relative one would resolve in the worktree if the program re-ran itself through it.
8. A private resolver, no new public API.
   - spec-06 wants one shared helper, landing first in the agent runner. The blueprint lets an adapter depend on the core only, so git, gh and shipcraft cannot call a function of `orq-adapter-agent`. The core stays pure (ADR-004; `[layers.core]` has no outside dependency and does no I/O), so it cannot hold a lookup that reads the disk. The follow-up item decides where the helper lives: a new crate in a layer the blueprint adds, which needs an ADR, or one copy per adapter. A public function now would be an interface that moves later.
   - The GREEN writes the resolver as one free function, given the program and the child's `PATH` value, that does not use `AgentCli`; for example `fn resolve_program(program: &Path, path: Option<&OsStr>) -> Result<PathBuf, Unresolved>` with a private error type. Its form is not frozen.
9. Tests through `AgentCli::run`, with a child process for orq's working directory and for orq's own `PATH`.
   - The process's working directory and environment are global, and tests in one file run in parallel. Each case that needs orq's working directory, or a known `PATH` in orq's own environment, reruns its own test function in a child process with `.current_dir(..)` and `PATH`, as `process.rs` and `session_marker.rs` already do. No test calls `std::env::set_current_dir` or `std::env::set_var`.
   - Criterion 3 runs `AgentCli::new()` with no `with_environment` in that child, so the `PATH` is orq's own: the path `orq run` takes.
   - Every lookup case runs in a child whose own `PATH` is a decoy folder holding `codex`, `claude` and `orq-058-agent` fakes that write `DECOY`. A GREEN that read orq's own `PATH` instead of the child's would run a decoy and fail, on every machine, and no case can reach a real agent on the developer's `PATH`.
10. Two records, written after the merge (Status choice 9).
    - F1 and F3 are two defects with two reverts (fact 8). One record each keeps one escape as one benchmark entry.
    - The GREEN's brief asks only for passing tests, and no test reads `docs/`; item 056's GREEN left its record out. Every escape item adds rows to `docs/escapes/README.md`. One docs-only commit by the orchestrating session after the merge avoids both problems.
11. The records name the pre-fix sha a39c229a5727f1f4ba4aa7b54c2a1cbb35761d08, where both reproductions were rechecked. The item branches from a later main; the code is the same there (fact 12). The repository is public: the scripts make their folder with `mktemp -d` and print it as `<tmp>`, use no system folder on `PATH` for the lookup, and no other local path appears.

## Behavior

### `AgentCli::run` (`orq-adapter-agent`)

Item 005's checks 1 to 4 (the agent, the timeout, the prompt, the directory) run first, unchanged. Then:

5. The program. The agent's program (`codex` or `claude` from `new()`, or the program given to `with_programs`) is resolved to an absolute path:
   - It holds a `/`: `std::path::absolute(program)`. If that fails (orq's working directory cannot be read), the result is `Failed { what: "<agent> session", detail: "cannot resolve <program as given>: <io error>" }`.
   - It is empty, `.` or `..`: `Missing { program: <as given> }`.
   - Otherwise it is a bare name. The `PATH` of the child's environment (from `with_environment` when it was called, else orq's own, which `session_keeps` keeps) is split with `std::env::split_paths`. Empty and relative entries are skipped. The result is the first `<entry>/<name>` that is a regular file with any execute bit (`std::fs::metadata`, which follows symlinks); else the first `<entry>/<name>` for which `metadata` succeeds; else `Missing { program: <name> }`. No `PATH` in the child's environment, or an empty one, is `Missing { program: <name> }`. orq's own `PATH` is never read when `with_environment` was called, and no default path is searched.
   - A failure here starts nothing and creates no temporary folder and no session file.
6. The temporary folders and the session file, as today.
7. The start: `Command::new(<absolute path>)`, with the arguments, the working directory, the environment and the process group as today. For a bare name, `arg0(<name>)`; for a path, `argv[0]` is the absolute path. The child's `PATH` is the one it had; orq does not change it. The stopped check before the spawn is unchanged.
   - A start error of kind `NotFound`: when `std::fs::metadata(<absolute path>)` succeeds, `Failed { what: "<agent> session", detail: "cannot start <absolute path>: <io error>; the file exists, so its #! interpreter or its loader may be missing" }`; otherwise `Missing { program: <absolute path> }`, which for a bare name is a file removed between steps 5 and 7.
   - Any other start error: `Failed { what: "<agent> session", detail: "cannot start <absolute path>: <io error>" }`.
   - `<absolute path>` is written with `Path::display` in a detail and `to_string_lossy` in `Missing`, as today.

### Outcomes (the contract)

| Program and `PATH` | Result |
|---|---|
| `with_programs("bin/codex")`, orq's folder holds `bin/codex` | orq's `bin/codex` runs, whatever the worktree holds |
| `with_programs("nope/codex")`, no such file under orq's folder | `Missing { program: "<orq's folder>/nope/codex" }`, even if the worktree holds `nope/codex` |
| a bare name, `PATH` with a relative entry (`bin`, `.`) or an empty one, and an absolute entry holding it | the absolute entry's program runs; the child sees the same `PATH` |
| a bare name, `PATH` with only relative or empty entries, or `PATH=`, or no `PATH` | `Missing { program: "<name>" }` |
| a bare name given to `with_programs` | looked up on `PATH`, as for `new()` |
| a bare name, first a non-executable file or a folder, later an executable file | the executable file runs |
| a bare name, only a non-executable file or a folder | `Failed`, `cannot start <that path>: Permission denied (os error 13)` |
| an existing executable file whose `#!` interpreter is missing, by path or on `PATH` | `Failed`, `cannot start <path>: No such file or directory (os error 2); the file exists, so its #! interpreter or its loader may be missing` |
| an absolute path with no file, or a dangling symlink (unchanged) | `Missing { program: "<that path>" }` |

Through `orq run`, a `Failed` start is `orq refused: codex session failed`, the detail as Why, and `Next: fix what codex session reported, then run again` (or the after-the-branch Next line of item 006 choice 17). A `Missing` start keeps `<program> is not installed or not on PATH`: the name for `new()`, which is what `orq run` uses, and the absolute path for a path. The core does not change.

### Docs (written after the merge by the orchestrating session)

The orchestrating session writes two files under `docs/escapes/` with the text below, between the outer four-backtick fences, without the fences; appends two rows to the table of `docs/escapes/README.md`; and adds one line to item 005's Limits. All in one docs-only commit on main (criterion 10). The GREEN writes none of this.

`docs/escapes/pr10-ab0a0a741908-F1.md`:

````markdown
# pr10-ab0a0a741908-F1: a relative agent program path, or a relative or empty PATH entry, resolves in the session worktree

- Found by: a probe of PR #10 (the agent runner) at its head ab0a0a741908, finding F1. It still reproduced at the PR's final head 01a8b160f439.
- Pre-fix sha: a39c229a5727f1f4ba4aa7b54c2a1cbb35761d08 (main, rechecked on 2026-12-09).
- Shipped in: shipcraft-orchestrator-v0.1.0 (PR #10, squashed as 26b8a65).
- Fixed by: item 058 (`docs/items/item-058-spawn-errors.md`).
- Severity: wrong_result, with an access angle: orq could run, as the next session's agent, a program that a session wrote into the worktree.
- Class: path.

## Rule

Spec-06, point 6: "orq resolves the program before the spawn and spawns an absolute path. A relative program path resolves against orq's working directory. A bare name resolves against PATH, skipping relative and empty entries. The child's PATH is not changed." Item 005 already said of `AgentCli::with_programs`: "Runs these programs".

## Reproduction

Get the pre-fix sha in a separate copy, so your own checkout and target folder stay as they are: `git worktree add --detach <tmp>/pre a39c229a5727f1f4ba4aa7b54c2a1cbb35761d08`. The toolchain is the one `rust-toolchain.toml` pins (1.99.1); the script copies that file beside its driver. Then run `sh repro.sh <tmp>/pre`, adding `--offline` when the registry is already cached. The script builds a small driver against the copy's `orq-core` and `orq-adapter-agent` and runs fake `codex` programs only; no system folder is on the `PATH` it looks up. It prints `<tmp>` for its own temporary folder.

```sh
#!/bin/sh
# Usage: repro.sh <orq checkout at the sha to test> [extra cargo build flags, such as --offline]
# Builds a small driver against the checkout's orq-core and orq-adapter-agent, then runs
# AgentCli with fake codex programs only. Prints <tmp> for the temporary folder.
W=${1:?usage: repro.sh <orq checkout> [cargo flags]}; shift
W=$(cd "$W" && pwd -P) || exit 2
T=$(mktemp -d); R=$(cd "$T" && pwd -P); D=$T/driver
mkdir -p "$D/src"; cp "$W/Cargo.lock" "$W/rust-toolchain.toml" "$D/"
cat > "$D/Cargo.toml" <<TOML
[package]
name = "escf1"
version = "0.0.0"
edition = "2024"
[dependencies]
orq-core = { path = "$W/crates/orq-core" }
orq-adapter-agent = { path = "$W/crates/orq-adapter-agent" }
[workspace]
TOML
cat > "$D/src/main.rs" <<'RS'
use orq_adapter_agent::AgentCli;
use orq_core::{AgentRunner, Phase, Role, SessionRequest};
use std::path::Path;
use std::time::Duration;
// escf1 <program, or "new"> <session folder>
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let cli = if a[1] == "new" {
        AgentCli::new()
    } else {
        AgentCli::with_programs(Path::new(&a[1]), Path::new(&a[1]))
    };
    let role = Role { agent: "codex".into(), model: None, effort: None };
    let req = SessionRequest::new(&role, Phase::Red, Path::new(&a[2]), "do the red",
        Duration::from_secs(30));
    match cli.run(&req) {
        Ok(end) => println!("Ok error={:?}", end.error()),
        Err(error) => println!("Err {error:?}"),
    }
}
RS
(cd "$D" && CARGO_TARGET_DIR="$T/target" cargo build -q "$@") || exit 1
P=$T/target/debug/escf1
fake() { # $1 path, $2 label: prints a codex turn.failed event naming the label
  printf '#!/bin/sh\nprintf "%%s\\n" "{\\"type\\":\\"turn.failed\\",\\"error\\":{\\"message\\":\\"ran %s\\"}}"\n' "$2" > "$1"
  chmod 755 "$1"; }
mkdir -p "$T/orq/bin" "$T/project/bin" "$T/none"
fake "$T/orq/bin/codex" "orq's bin/codex"
fake "$T/project/bin/codex" "the worktree's bin/codex"
cd "$T/orq" || exit 1
{
echo '--- A: with_programs(bin/codex); orq and the worktree each hold bin/codex'
"$P" bin/codex "$T/project"
rm "$T/project/bin/codex"
echo '--- B: with_programs(bin/codex); only orq holds bin/codex'
"$P" bin/codex "$T/project"
fake "$T/project/bin/codex" "the worktree's bin/codex"
echo '--- C: AgentCli::new() with PATH=bin:<tmp>/none'
PATH="bin:$T/none" "$P" new "$T/project"
fake "$T/project/codex" "the worktree's ./codex"
echo '--- D: AgentCli::new() with PATH=:<tmp>/none'
PATH=":$T/none" "$P" new "$T/project"
} 2>&1 | sed -e "s#$R#<tmp>#g" -e "s#$T#<tmp>#g"
cd / && rm -rf "$T"
```

## Observed at the pre-fix sha

```text
--- A: with_programs(bin/codex); orq and the worktree each hold bin/codex
Ok error=Some("ran the worktree's bin/codex")
--- B: with_programs(bin/codex); only orq holds bin/codex
Err Missing { program: "bin/codex" }
--- C: AgentCli::new() with PATH=bin:<tmp>/none
Ok error=Some("ran the worktree's bin/codex")
--- D: AgentCli::new() with PATH=:<tmp>/none
Ok error=Some("ran the worktree's ./codex")
```

C and D are the form `orq run` reaches: it builds `AgentCli::new()`, and the session gets orq's own `PATH`.

## Expected

```text
--- A: with_programs(bin/codex); orq and the worktree each hold bin/codex
Ok error=Some("ran orq's bin/codex")
--- B: with_programs(bin/codex); only orq holds bin/codex
Ok error=Some("ran orq's bin/codex")
--- C: AgentCli::new() with PATH=bin:<tmp>/none
Err Missing { program: "codex" }
--- D: AgentCli::new() with PATH=:<tmp>/none
Err Missing { program: "codex" }
```

## Root cause

`crates/orq-adapter-agent/src/lib.rs` at the pre-fix sha. `new` (lines 125 to 133) stores the bare names `codex` and `claude`; `with_programs` (135 to 143) stores the paths as given. `run_session` builds `Command::new(program).current_dir(&dir)` (343 to 346), with `dir` the canonical session folder and the child's `PATH` taken from orq's environment. On Unix the standard library changes to `dir` in the child before `exec`, so a relative program path, and a bare name found through a relative or empty `PATH` entry, resolve in the session worktree. Every start error of kind `NotFound` then becomes `Missing { program }` with the path as given (369 to 372), so B reports a file that exists where orq runs as missing.

## Fix

orq resolves the program before the start and spawns an absolute path. A program with a `/` is made absolute with `std::path::absolute`, against orq's working directory. A bare name is looked up on the child's `PATH`, skipping empty and relative entries: the first executable regular file wins, else the first entry where the name exists (its start then fails as `Failed`), else `Missing { program: <name> }`. The child's `PATH` is not changed, and a bare name keeps its name as `argv[0]`. `Missing` for a path shows the absolute path. The tests are in `crates/orq-adapter-agent/tests/program_lookup.rs`.

## Reverting for a benchmark

On a copy of the repository, make the runner spawn the program as stored (no lookup, no `std::path::absolute`), and keep the existence check after a failed start. Then these six tests fail: `relative_program_runs_from_orq_working_directory`, `relative_program_only_beside_orq_is_found_and_missing_is_absolute`, `relative_path_entry_is_skipped_on_the_production_path`, `empty_and_dot_path_entries_are_skipped`, `entries_that_cannot_run_are_passed_over_then_fail_by_path` and `missing_interpreter_found_on_path_is_failed` (orq no longer finds the bare name, so the existence check after the start has no path to test). `a_bare_name_on_no_path_entry_is_missing_by_name`, `missing_interpreter_is_failed_not_missing` and `dangling_symlink_program_stays_missing` still pass. At the pre-fix sha itself, where pr10-ab0a0a741908-F3 is present too, seven fail: these six and `missing_interpreter_is_failed_not_missing`. The reproduction prints the observed text again.
````

`docs/escapes/pr10-ab0a0a741908-F3.md`:

````markdown
# pr10-ab0a0a741908-F3: an agent program with a missing #! interpreter is reported as "not installed"

- Found by: a probe of PR #10 (the agent runner) at its head ab0a0a741908, finding F3. It still reproduced at the PR's final head 01a8b160f439.
- Pre-fix sha: a39c229a5727f1f4ba4aa7b54c2a1cbb35761d08 (main, rechecked on 2026-12-09).
- Shipped in: shipcraft-orchestrator-v0.1.0 (PR #10, squashed as 26b8a65).
- Fixed by: item 058 (`docs/items/item-058-spawn-errors.md`).
- Severity: message. No crash, no data loss and no state change; the error category and its advice are wrong.
- Class: spawn error category.

## Rule

Item 005, Behavior, check 5: "A program that cannot be found is `ToolError::Missing { program }` … Any other start error … is `Failed { what: "<agent> session", detail }`." Spec-06, point 6: "`Missing` means no file at the path, or none on PATH, as orq looks it up; `Failed` means the file was found but could not start, with the OS error and a hint (for example a missing `#!` interpreter)."

## Reproduction

Get the pre-fix sha in a separate copy, so your own checkout and target folder stay as they are: `git worktree add --detach <tmp>/pre a39c229a5727f1f4ba4aa7b54c2a1cbb35761d08`. The toolchain is the one `rust-toolchain.toml` pins (1.99.1); the script copies that file beside its driver. Then run `sh repro.sh <tmp>/pre`, adding `--offline` when the registry is already cached. The script builds a small driver against the copy's `orq-core` and `orq-adapter-agent`. No real agent runs. It prints `<tmp>` for its own temporary folder.

```sh
#!/bin/sh
# Usage: repro.sh <orq checkout at the sha to test> [extra cargo build flags, such as --offline]
# Builds a small driver against the checkout's orq-core and orq-adapter-agent, then runs
# AgentCli on an executable script whose #! interpreter does not exist. Fake programs only.
W=${1:?usage: repro.sh <orq checkout> [cargo flags]}; shift
W=$(cd "$W" && pwd -P) || exit 2
T=$(mktemp -d); R=$(cd "$T" && pwd -P); D=$T/driver
mkdir -p "$D/src" "$T/project" "$T/bin"; cp "$W/Cargo.lock" "$W/rust-toolchain.toml" "$D/"
cat > "$D/Cargo.toml" <<TOML
[package]
name = "escf3"
version = "0.0.0"
edition = "2024"
[dependencies]
orq-core = { path = "$W/crates/orq-core" }
orq-adapter-agent = { path = "$W/crates/orq-adapter-agent" }
[workspace]
TOML
cat > "$D/src/main.rs" <<'RS'
use orq_adapter_agent::AgentCli;
use orq_core::{AgentRunner, Phase, Role, SessionRequest};
use std::path::Path;
use std::time::Duration;
// escf3 <program, or "new" with PATH=<dir>> <session folder> [dir for PATH]
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let cli = if a[1] == "new" {
        AgentCli::new().with_environment(&[("PATH", a[3].as_str())])
    } else {
        AgentCli::with_programs(Path::new(&a[1]), Path::new(&a[1]))
    };
    let role = Role { agent: "codex".into(), model: None, effort: None };
    let req = SessionRequest::new(&role, Phase::Red, Path::new(&a[2]), "do the red",
        Duration::from_secs(30));
    println!("{:?}", cli.run(&req));
}
RS
(cd "$D" && CARGO_TARGET_DIR="$T/target" cargo build -q "$@") || exit 1
P=$T/target/debug/escf3
printf '#!/nonexistent/interp\n' > "$T/bin/codex"; chmod 755 "$T/bin/codex"
{
echo '--- the file exists and is executable'
ls -l "$T/bin/codex" | cut -c1-10
echo '--- with_programs(<tmp>/bin/codex)'
"$P" "$T/bin/codex" "$T/project"
echo '--- AgentCli::new() with PATH=<tmp>/bin'
"$P" new "$T/project" "$T/bin"
echo '--- control: with_programs(<tmp>/bin/none), no such file'
"$P" "$T/bin/none" "$T/project"
} 2>&1 | sed -e "s#$R#<tmp>#g" -e "s#$T#<tmp>#g"
cd / && rm -rf "$T"
```

## Observed at the pre-fix sha

```text
--- the file exists and is executable
-rwxr-xr-x
--- with_programs(<tmp>/bin/codex)
Err(Missing { program: "<tmp>/bin/codex" })
--- AgentCli::new() with PATH=<tmp>/bin
Err(Missing { program: "codex" })
--- control: with_programs(<tmp>/bin/none), no such file
Err(Missing { program: "<tmp>/bin/none" })
```

Through `orq run`, the second form is the refusal `orq refused: codex is not installed or not on PATH`, with `Next: install codex or put it on PATH, then run again`, although the file is on `PATH` and executable. The OS error text and number are macOS's; Linux gives the same.

## Expected

```text
--- the file exists and is executable
-rwxr-xr-x
--- with_programs(<tmp>/bin/codex)
Err(Failed { what: "codex session", detail: "cannot start <tmp>/bin/codex: No such file or directory (os error 2); the file exists, so its #! interpreter or its loader may be missing" })
--- AgentCli::new() with PATH=<tmp>/bin
Err(Failed { what: "codex session", detail: "cannot start <tmp>/bin/codex: No such file or directory (os error 2); the file exists, so its #! interpreter or its loader may be missing" })
--- control: with_programs(<tmp>/bin/none), no such file
Err(Missing { program: "<tmp>/bin/none" })
```

Through `orq run`: `orq refused: codex session failed`, the detail as Why, and `Next: fix what codex session reported, then run again`.

## Root cause

`crates/orq-adapter-agent/src/lib.rs` at the pre-fix sha, lines 369 to 372, in `run_session` after `command.spawn()` (362): every start error of kind `NotFound` becomes `ToolError::Missing`. On Unix, `exec` returns `ENOENT` both when the program is absent and when its `#!` interpreter (or its loader) is absent, so the error kind alone cannot tell "not found" from "found but cannot start". The code never checked whether the program itself exists.

## Fix

After a `NotFound` start error, orq checks the absolute path it started (`std::fs::metadata`, which follows symlinks). When the file exists, the result is `Failed { what: "<agent> session", detail: "cannot start <path>: <io error>; the file exists, so its #! interpreter or its loader may be missing" }`; otherwise it stays `Missing`. The PATH form needs orq's own lookup (pr10-ab0a0a741908-F1), so orq knows which file it started. The tests are in `crates/orq-adapter-agent/tests/program_lookup.rs`.

## Reverting for a benchmark

On a copy of the repository, make every `NotFound` start error `Missing` again, with no existence check, and keep orq's lookup. Then `missing_interpreter_is_failed_not_missing` and `missing_interpreter_found_on_path_is_failed` fail; the other seven tests of that file still pass. At the pre-fix sha itself, where pr10-ab0a0a741908-F1 is present too, seven fail (see that record). The reproduction prints the observed text again.
````

## Limits and open points for later items (not tested here)

- Files shared with other escape items: `docs/escapes/README.md` only, and only in the post-merge docs commit (Status choice 9). Every escape item appends rows to it; if two such commits meet, the later one rebases, and the rows do not depend on each other. The record files have distinct names. The product file `crates/orq-adapter-agent/src/lib.rs` and the test file `program_lookup.rs` are touched by no other escape item (fact 14).
- git, gh and shipcraft still map every `ENOENT` to `Missing` and run bare names through the standard library's lookup (`orq-adapter-git` `lib.rs` 112, `orq-adapter-github` `lib.rs` 89, the `NotFound` arms of `orq-adapter-shipcraft`). spec-06 gives them to a follow-up item, which also decides where the shared resolver lives (Choice 8). It goes to the follow-up list.
- Tools the agent itself starts still use the child's `PATH` as given (spec-06 keeps it unchanged), so a relative or empty entry still resolves in the worktree for them: `git`, the hook's `shipcraft` and `cargo` during a session's `git commit`. A session can still leave a `bin/git` that a later session's tools run. It goes to the follow-up list.
- The slot children of `orq queue` (`children.rs` 99) also start with `current_dir`, but their program is orq's own absolute path, so the defect does not apply. Their `ENOENT` stays `Failed` (`cannot start <orq> in <folder>`).
- A relative or empty `PATH` entry is skipped in silence. When it was the only place holding the agent, `orq run` says `codex is not installed or not on PATH`, which is true of orq's lookup but does not name the skipped entry. A later item may add the entry to the Why line. It goes to the follow-up list.
- The lookup reads mode bits only. A file with an execute bit that orq's user cannot run (execute bits for another user only, or a file on a `noexec` mount) is chosen, and its start fails as `Failed … Permission denied`, where `execvp` would go on to the next entry. No case covers it.
- A program path through a regular file (`<file>/codex`, `ENOTDIR`) and a symlink loop (`ELOOP`) stay `Failed { .. "cannot start <absolute path>: <io error>" }`, as today. No case checks them. The closed path outcomes of spec-06 point 6 for git, gh and shipcraft are left to the follow-up item.
- A session folder removed between the directory check and the start also gives `ENOENT` from the start (the change of folder in the child fails). With the program present, it reads as the interpreter hint. Today it reads as `Missing`, also wrong. It is a race, with no case.
- `argv[0]` is not observable through the `#!/bin/sh` fakes (the kernel passes the script path as `$0`), so choice 7 has no case. It keeps today's `argv[0]` for `new()`, which is what `orq run` uses.
- No case checks that a missing or empty `PATH` searches no default path, that a bare name not found creates no temporary folder and no session file, or that the lookup runs before them. The first would need a program in a system folder. The other two leave the same end state in either order (a failed start discards the session file and drops the folders), and other tests in the binary create `orq-c<pid>-*` and codex `-o` folders in parallel, so their absence cannot be asserted.
- An empty program, `.` and `..` (choice 2) and `cannot resolve <program>: <io error>` (orq's working directory cannot be read) have no case: `with_programs` is never given those in practice, and making the test process's working directory unreadable would affect the whole test binary. A file removed between the lookup and the start (`Missing` with the absolute path) has no case either: it is a race.
- The `Failed` texts quote the OS error. `No such file or directory (os error 2)` and `Permission denied (os error 13)` are the same on macOS and Linux. Running as root does not change criterion 5: `exec` needs an execute bit even for root.
- Live check: none needed. The change is a lookup in local folders and a spawn of a fake program; no outside system is involved, and no real agent is started. The production path is covered by criterion 3, which runs `AgentCli::new()` with orq's own environment. The real agents see the same `argv[0]` as today (choice 7), and their own `PATH` is unchanged.

## Frozen interface

No public item is added or removed, and no signature changes. The tests call these existing items:

```rust
// orq-core (crates/orq-core/src/lib.rs), unchanged
pub trait AgentRunner {
    fn run(&self, request: &SessionRequest) -> Result<SessionEnd, ToolError>;
}
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ToolError {
    Missing { program: String },
    Refused(Refusal),
    Failed { what: String, detail: String },
}

// orq-adapter-agent (crates/orq-adapter-agent/src/lib.rs): signatures unchanged, doc comments amended
impl AgentCli {
    /// `codex` and `claude`, looked up by orq before the start in the PATH of the child's
    /// environment, skipping empty and relative entries; the child gets that PATH unchanged,
    /// and the bare name as argv[0]. None found, no PATH, or an empty one:
    /// `Missing { program: "codex" }` or `"claude"`. A name found that cannot start is
    /// `Failed { what: "<agent> session", .. }` (item 058). The child gets the variables of
    /// orq's environment that `session_keeps` keeps for its agent (item 044), with
    /// `ORQ_SESSION` set as `with_item` says.
    // Not part of the comment: the TMPDIR, TMPPREFIX and CLAUDE_CODE_TMPDIR lines that follow
    // in today's doc comment of `new` stay as they are.
    pub fn new() -> AgentCli;
    /// Runs these programs. A path with a `/` is made absolute against orq's working
    /// directory at each run (`std::path::absolute`); a name with no `/` is looked up as
    /// `new` does. A path with no file is `Missing { program: <the absolute path> }`; a
    /// file that exists but cannot start is `Failed { what: "<agent> session", .. }`
    /// (item 058).
    pub fn with_programs(codex: &Path, claude: &Path) -> AgentCli;
    /// Today's comment, plus: its PATH, if any, is where orq looks up a bare program
    /// name; with no PATH, orq finds none (item 058).
    pub fn with_environment(self, vars: &[(&str, &str)]) -> AgentCli;
}
impl AgentRunner for AgentCli { /* run: Behavior steps 5 to 7 */ }
```

The frozen texts (Behavior):
- `Failed { what: "<agent> session", detail: "cannot start <absolute path>: <io error>; the file exists, so its #! interpreter or its loader may be missing" }` for a `NotFound` start of an existing file;
- `Failed { what: "<agent> session", detail: "cannot start <absolute path>: <io error>" }` for any other start error;
- `Failed { what: "<agent> session", detail: "cannot resolve <program as given>: <io error>" }` when `std::path::absolute` fails;
- `Missing { program: <absolute path> }` for a path, `Missing { program: <name> }` for a bare name (and for an empty program, `.` or `..`, as given).

## Acceptance criteria (countable)

Criteria 1 to 9 are each one `#[test]` function, with the name given, all in one new file. Criterion 10 has no test: the RED writes no test that reads `docs/`; the orchestrating session runs its commands. "Fails at the base" marks a case that must fail before the GREEN (measured at a39c229; main has the same adapter, fact 12); "control" marks a case that passes before and after.

### In `orq-adapter-agent` (`crates/orq-adapter-agent/tests/program_lookup.rs`)

A new file. It starts like `argv.rs`: `#[allow(dead_code)] #[path = "fixtures/support.rs"] mod support;` and `use support::*;`, and uses `Case`, `quote`, `role`, `request`, `end` and `PROMPT` from it. It imports `orq_adapter_agent::AgentCli`, `orq_core::{AgentRunner, Phase, SessionEnd, ToolError}` and `std::path::{Path, PathBuf}`. Programs given to `with_programs` are `&Path` (`Path::new("bin/codex")`, or a `PathBuf` borrowed). No fixture is added. `Case::new("058-<name>")` gives a canonical `<root>` and `<project>` = `<root>/project with spaces`. New helpers in this file:
- `marker(root: &Path, path: &Path, label: &str)` creates `path`'s parent folders and writes `path`, mode 755: `#!/bin/sh`, then a line that appends `<label>` and a newline to `<root>/ran`, then a line that writes `$PATH` (no newline) to `<root>/path`, then `exit 0`. It uses shell builtins only. Paths in the script are written with `quote`.
- `ran(root: &Path) -> String` is the text of `<root>/ran`, or `""` when it does not exist.
- `go(runner: AgentCli, agent: &str, project: &Path) -> Result<SessionEnd, ToolError>` is `runner.run(&request(&role(agent, None, None), Phase::Red, project, PROMPT, 20))`.
- `missing_interp(path: &Path)` creates the parent folders and writes `path` with exactly `#!/nonexistent/interp\n`, mode 755.
- `case_root() -> Option<PathBuf>`: `Some(<value of ORQ_ITEM058_CASE>)` when `ORQ_ITEM058_CHILD` is set, else `None`.
- `child(name: &str, root: &Path, cwd: &Path, path: Option<&str>)` runs `std::env::current_exe()` with the arguments `--exact <name> --nocapture`, the variables `ORQ_ITEM058_CHILD=1` and `ORQ_ITEM058_CASE=<root>`, `.current_dir(cwd)` and stdin null, waits for it, and asserts that it exited 0 and that its stdout holds `1 passed` (the child test really ran). With `Some(p)`, the child's `PATH` is `p`. With `None`, `child` first writes `marker(root, <root>/decoy/codex, "DECOY")`, the same for `<root>/decoy/claude` and `<root>/decoy/orq-058-agent`, sets the child's `PATH` to `<root>/decoy`, and after the child exits asserts that `ran(root)` does not contain `DECOY` (orq never looked up a program on its own `PATH` when the child's environment named another).

A test that uses `child` is a top-level function whose first lines are `if let Some(root) = case_root() { <the child part>; return; }`, as in `process.rs`. The child part derives `<project>`, `<orq>` and `<abs>` from `root` and never calls `Case::new`. No test calls `std::env::set_current_dir` or `std::env::set_var`. `<orq>` below is `<root>/orq`; `<abs>` is `<root>/abs`, written with `display()`. The parent part runs `Case::new`, writes the files, calls `child`, then makes its own assertions.

Relative program paths (F1):

1. `relative_program_runs_from_orq_working_directory`. Parent: `marker(<root>, <orq>/bin/codex, "ORQ")` and `marker(<root>, <project>/bin/codex, "WORKTREE")`, then `child(<this name>, <root>, <orq>, None)`. Child: `end(go(AgentCli::with_programs(Path::new("bin/codex"), Path::new("bin/codex")).with_environment(&[("PATH", "/usr/bin:/bin")]), "codex", <project>))`. Then the parent asserts `ran(<root>) == "ORQ\n"`. Fails at the base (`WORKTREE\n`).
2. `relative_program_only_beside_orq_is_found_and_missing_is_absolute` (boundary of 1). Parent: `marker(<root>, <orq>/bin/codex, "ORQ")` and `marker(<root>, <project>/nope/codex, "WORKTREE")`; the worktree has no `bin`, and `<orq>` has no `nope`. Then `child(<this name>, <root>, <orq>, None)`. Child: `end(go(AgentCli::with_programs(Path::new("bin/codex"), Path::new("bin/codex")).with_environment(&[("PATH", "/usr/bin:/bin")]), "codex", <project>))`; then `go(AgentCli::with_programs(Path::new("nope/codex"), Path::new("nope/codex")).with_environment(&[("PATH", "/usr/bin:/bin")]), "codex", <project>)` equals `Err(ToolError::Missing { program: <root>/orq/nope/codex as a string })`, asserted in the child. The parent asserts `ran(<root>) == "ORQ\n"` (the worktree's `nope/codex` never ran). Fails at the base (the child gets `Missing { program: "bin/codex" }`).

`PATH` entries (F1, the form `orq run` reaches):

3. `relative_path_entry_is_skipped_on_the_production_path`. Parent: `marker` at `<orq>/bin/codex` ("ORQ"), `<project>/bin/codex` ("WORKTREE") and `<abs>/codex` ("ABS"). `path` = `bin:<abs>`. `child(<this name>, <root>, <orq>, Some(path))`. Child: `end(go(AgentCli::new(), "codex", <project>))`, with no `with_environment` (orq's own environment, as in production). The parent asserts `ran(<root>) == "ABS\n"` (neither the worktree's nor orq's `bin/codex`) and the text of `<root>/path` equals `path` exactly (the child's `PATH` is unchanged). Fails at the base (`WORKTREE\n`).
4. `empty_and_dot_path_entries_are_skipped` (boundary of 3). Parent: `marker` at `<orq>/codex` ("ORQ"), `<project>/codex` ("WORKTREE") and `<abs>/codex` ("ABS"), then `child(<this name>, <root>, <orq>, None)`. Child: for each `PATH` of `:<abs>` and `.:<abs>`: remove `<root>/ran` if it exists, `end(go(AgentCli::new().with_environment(&[("PATH", <it>)]), "codex", <project>))`, and assert `ran(<root>) == "ABS\n"`. Then remove `<root>/ran`; for each `PATH` of `""` and `"."`, `go(AgentCli::new().with_environment(&[("PATH", <it>)]), "codex", <project>)` equals `Err(ToolError::Missing { program: "codex".into() })`; at the end `ran(<root>) == ""` (neither the worktree's nor orq's `codex` ran). Fails at the base (the worktree's `./codex` runs).
5. `entries_that_cannot_run_are_passed_over_then_fail_by_path` (boundary of the lookup order). Parent: `marker` at `<abs>/codex` ("ABS"); `<root>/nx/codex` is a file `#!/bin/sh\n` with mode 644; `<root>/dd/codex` is a folder. Then `child(<this name>, <root>, <root>, None)`. Child: with `PATH=<root>/nx:<root>/dd:<abs>`, `end(go(AgentCli::new().with_environment(..), "codex", <project>))` and `ran(<root>) == "ABS\n"`. Then with `PATH=<root>/nx:<root>/dd` the result equals `Err(ToolError::Failed { what: "codex session".into(), detail: "cannot start <root>/nx/codex: Permission denied (os error 13)" })`, and with `PATH=<root>/dd:<root>/nx` it equals the same with `<root>/dd/codex`. Fails at the base (`cannot start codex: …`).
6. `a_bare_name_on_no_path_entry_is_missing_by_name` (control). Parent: `child(<this name>, <root>, <root>, None)`. Child: `go(AgentCli::new().with_environment(&[("PATH", "<root>/none")]), "codex", <project>)` (a folder that does not exist) equals `Err(ToolError::Missing { program: "codex".into() })`. Then `go(AgentCli::with_programs(Path::new("orq-058-agent"), Path::new("orq-058-agent")).with_environment(&[("KEEP", "1")]), "codex", <project>)` (no `PATH`) equals `Err(ToolError::Missing { program: "orq-058-agent".into() })`: a bare name given to `with_programs` stays a name, and orq does not fall back to its own `PATH`, which holds a decoy `orq-058-agent`. At the end `ran(<root>) == ""`.

Start failures (F3):

7. `missing_interpreter_is_failed_not_missing`. No child. `missing_interp(<root>/bad/prog)`. For each agent of `codex` then `claude`, `go(AgentCli::with_programs(<root>/bad/prog, <root>/bad/prog).with_environment(&[("PATH", "/usr/bin:/bin")]), <agent>, <project>)` equals `Err(ToolError::Failed { what: "<agent> session", detail: "cannot start <root>/bad/prog: No such file or directory (os error 2); the file exists, so its #! interpreter or its loader may be missing" })`, the path written with `display()`. Fails at the base (`Missing`). Inside a sandbox that denies `/tmp`, the `claude` part gets `cannot create claude's temporary directory under /tmp` instead (Discovery card, Process).
8. `missing_interpreter_found_on_path_is_failed` (boundary of 7: the `PATH` form). Parent: `missing_interp(<root>/bad/codex)`, then `child(<this name>, <root>, <root>, None)`. Child: `go(AgentCli::new().with_environment(&[("PATH", "<root>/bad")]), "codex", <project>)` (one entry only, so no system folder is searched, before or after the fix) equals `Err(ToolError::Failed { what: "codex session", detail: "cannot start <root>/bad/codex: No such file or directory (os error 2); the file exists, so its #! interpreter or its loader may be missing" })`. Then `go(AgentCli::with_programs(Path::new("codex"), Path::new("codex")).with_environment(&[("PATH", "<root>/bad")]), "codex", <project>)` equals the same `Err` (a bare name given to `with_programs` is looked up on `PATH`). Fails at the base (`Missing { program: "codex" }`).
9. `dangling_symlink_program_stays_missing` (control, boundary of 7). No child. `<root>/dang` is a symlink (`std::os::unix::fs::symlink`) to `<root>/nothing`, which does not exist. `go(AgentCli::with_programs(<root>/dang, <root>/dang).with_environment(&[("PATH", "/usr/bin:/bin")]), "codex", <project>)` equals `Err(ToolError::Missing { program: <root>/dang as a string })`.

### Docs (no test; the orchestrating session writes and checks it after the merge)

10. On the PR's head, `git diff --name-only <base>...HEAD -- docs` prints nothing (the GREEN changed no doc). Right after the merge, the orchestrating session makes one docs-only commit on main (AGENTS.md's mechanical lane) that:
    - writes `docs/escapes/pr10-ab0a0a741908-F1.md` and `docs/escapes/pr10-ab0a0a741908-F3.md`, each equal, byte for byte (`diff`), to its block under Behavior: the lines inside the four-backtick fence that follows the file's name, without the fences;
    - appends these two rows, as the last two rows of the table in `docs/escapes/README.md`:

    ```text
    | [pr10-ab0a0a741908-F1](pr10-ab0a0a741908-F1.md): a relative agent program path, or a relative or empty PATH entry, resolves in the session worktree | a39c229a5727 | ab0a0a741908 | 01a8b160f439 | wrong_result | shipcraft-orchestrator-v0.1.0 | item 058 |
    | [pr10-ab0a0a741908-F3](pr10-ab0a0a741908-F3.md): an agent program with a missing #! interpreter is reported as "not installed" | a39c229a5727 | ab0a0a741908 | 01a8b160f439 | message | shipcraft-orchestrator-v0.1.0 | item 058 |
    ```

    - adds this line as the last bullet of the Limits section of `docs/items/item-005-agent-runner.md`:

    ```text
    - Corrected by item 058: orq looks up the agent program itself (relative paths against orq's working directory, PATH without relative or empty entries); `Missing` carries the absolute path for a path, and a found program that cannot start is `Failed`.
    ```

    Before writing the records, the orchestrating session runs both reproduction scripts against a copy of the merged main (`sh repro.sh <copy> --offline`) and diffs each output against its "Expected" block; the final blocks were not printed by a build (fact 6). A difference is fixed in the record text before the commit, and the PR notes it.

    After that commit, each of these holds on main:
    - `test -f docs/escapes/pr10-ab0a0a741908-F1.md && test -f docs/escapes/pr10-ab0a0a741908-F3.md` succeeds.
    - `grep -c 'pr10-ab0a0a741908-F[13]](' docs/escapes/README.md` prints 2.
    - `grep -rnE '/Users/|/home/|/private/|/var/folders/|/tmp/|~/' docs/escapes/pr10-ab0a0a741908-F1.md docs/escapes/pr10-ab0a0a741908-F3.md` prints nothing.
    - `cargo test -p orq-adapter-item-files --test item_areas` passes (item 005's file still loads).

    A mismatch found later is fixed on main as another docs-only commit, and the PR notes it.

### Locked cases the change could affect

None changes, and none is expected to fail (facts 9 to 11):
- `crates/orq-adapter-agent/tests/argv.rs`, item 005 criterion 13: `missing_program_and_invalid_directories_are_distinct_prestart_errors` (`Missing { program: <absolute path> }`, unchanged by `std::path::absolute`; an invalid directory still beats a missing program, since the lookup comes after the directory check).
- `crates/orq-adapter-agent/tests/draft_runner.rs` (the `Missing` assertion at line 119, absolute path) and `crates/orq-adapter-agent/tests/session_sandbox.rs` (line 233, `Missing { .. }`).
- The production-path cases `process.rs` `inherited_environment_and_open_stdin_use_the_production_path` (item 005 criterion 23) and `session_marker.rs` `an_inherited_marker_is_replaced_on_the_production_path` (item 029): their fake is in the first, absolute `PATH` entry.
- Every other case that passes `with_programs(<absolute fake>)` with `PATH=/usr/bin:/bin` (`argv.rs`, `outputs.rs`, `session_*.rs`, `stop_session.rs`, `review_round1.rs`, `stale_claude_tmp.rs`, `draft_*.rs`): an absolute path is spawned as before. The `queue*.rs` fakes that record `$0` only assert that the calls file is absent.
- Stop cases (item 008): `run` still parks at its return when the runner is stopped (Choice 6).
- `crates/orq-cli/tests/*` that put fake agents on `PATH` (absolute folders): all pass with the prototype (fact 9).
- `crates/orq-adapter-item-files/tests/item_areas.rs` (item 023 criterion 10) loads every `docs/items/*.md`, this file among them: its `Area:` line names one valid area and its `Fixes release:` line a well-formed tag.
- `orq-arch`'s blueprint case: no crate and no dependency is added.

Which case is which rule's boundary (red.md's "two cases per rule"): the rule "a relative path resolves where orq runs" has criterion 1 as its ordinary case and 2 as its boundary (only orq's folder holds it; `Missing` is absolute; the worktree's copy never runs). The rule "relative and empty entries are skipped, the child's `PATH` unchanged" has 3 (orq's own environment) and 4 (`:`, `.`, an empty `PATH`, with a `codex` in orq's folder too). The lookup order has 5, and 6 is the control for a name no entry holds, given to `new()` or to `with_programs`. The rule "found but cannot start is `Failed`" has 7 (by path, both agents) and 8 (on `PATH`, through `new()` and through `with_programs`), with 9 as the control for a path that does not lead to a file. The decoy of every `child(.., None)` call checks the rule "only the child's `PATH` is searched" in criteria 1, 2, 4, 5, 6 and 8.

## Expected size

9 new test cases (criteria 1 to 9, one function each), at most 12. No locked case changes. Seven fail at the base (criteria 1 to 5, 7 and 8); two are controls (6 and 9).

Lines, predicted:
- product code: about 80 lines in `crates/orq-adapter-agent/src/lib.rs` (the prototype added 56 and removed 5; plus `arg0`, the empty-name rule and about 14 lines of doc comments): the resolver for criteria 1 to 6 (about 45), the existence check and the hint for criteria 7 to 9 (about 15), `arg0` (about 3), the doc comments (about 14); at 1.44x, about 115;
- tests: about 330 lines in `program_lookup.rs` (criteria 1 to 9, helpers included; the measured earlier form was 286 after `cargo fmt`, and criteria 4, 5, 6 and 8 now run in a child with a decoy): helpers about 85, criteria 1 to 5 about 35 each, criteria 6 to 9 about 15 to 25 each;
- docs, in the post-merge commit: 122 lines in the F1 record, 112 in the F3 record, 2 rows and 1 line (criterion 10).

About 650 lines in all, about 935 at 1.44x, under the 1,000-line split rule. The GREEN's own share (product and tests) is about 410 lines, about 590 at 1.44x. If the RED cannot cover a criterion within 12 cases, it stops before `shipcraft red` and reports.
