# Item 029: Every agent session orq starts carries `ORQ_SESSION=<item id>` (0.2 Flow)

Area: agent, cli

Status: draft by Claude for the RED. Victor delegated the delivery of the 0.2 items autonomously. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the value is the item id alone, as the slicing row says (`ORQ_SESSION=<item>`). No phase in it: the journal and the session file already name the phase.
- choice 2: `AgentCli` learns the item through a new builder, `with_item(&str)`, and the binary passes the id that its `ItemFiles` resolves. `SessionRequest` does not change, because three locked tests compare whole requests (fact 3). The slicing row names only the `agent` area. This item adds `cli`, because the binary changes.
- choice 3: every session `AgentCli` starts gets the variable: RED, GREEN, the mechanical lane's session and every fix session. `AgentCli` without `with_item`, or with an empty item, sets `ORQ_SESSION=1`, so no session ever lacks it.
- choice 4: a pre-existing `ORQ_SESSION` in the base environment (orq's own, or `with_environment`'s) is replaced. No other variable is added or removed: only the exact name is touched. This amends item 005's environment rule.
- choice 5: the review session is out, and this is a deviation from spec-05 that item 030 owns. `shipcraft pr` starts it, not `AgentCli`, so this item cannot mark it. The notify program (item 020) does not get the marker either. Neither adapter changes.
- choice 6: additive only. One public constant, `SESSION_MARKER`, and one builder, `with_item`. No locked test changes. No crate, dependency or blueprint line is added.

The file is `docs/items/item-029-session-marker.md`, so the branch is `item/029-session-marker`.

From spec-05 (the queue, limits and area lock, 0.2 Flow): "An `orq run` without `--queue` takes no slot and behaves as in 0.1. The only change is that every agent session's environment gains `ORQ_SESSION`", and "`orq queue` refuses to run when `ORQ_SESSION` is set, and every agent session gets that variable" (its criterion 27). Also from the 0.2 slicing row for item 029, which this item follows and which is not in the repository ("Session marker. `AgentCli` sets `ORQ_SESSION=<item>`. The existing environment tests keep passing; a new test pins the variable"), item 005 (choice 15: the child's environment is orq's minus `SHIPCRAFT_*`; `with_environment`; the child rerun of AC 23), item 009 (`shipcraft pr` runs local CI and the review session) and item 020 (the notify program's environment). Item 025's file names `ORQ_SESSION` as item 026's work; the slicing row gives it to this item, and item 026 no longer does it. Items 001 to 025 are on main at 68bed15 (item 025 merged in #34). This item branches from there.

Today an agent session that orq starts cannot tell that orq started it. A RED, GREEN or fix session could run `orq queue` and start more paid sessions from inside a session. This item marks every session that `AgentCli` starts. Item 030 makes `orq queue` refuse when the mark is set.

## Discovery card

- Problem:
  - A session can run any command its sandbox allows, `orq queue` included. Nothing in its environment says that orq started it.
  - A marker that only some sessions get (a fix session, a resumed one, one started in a worktree) leaves a hole that item 030 cannot close.
  - A marker inherited from an outer session would name the wrong item.
- Success signal:
  - through `AgentCli::with_programs(..).with_item("029")`, every fake session, codex and claude, RED, GREEN and fix, records `ORQ_SESSION=029` as its only `ORQ_SESSION=` line;
  - a base environment with `ORQ_SESSION=outer-marker` gives the same line, and `outer-marker` appears nowhere;
  - `orq run <project> 002`, and `orq run <project> docs/items/item-002-rounds-and-sha.md`, started with `ORQ_SESSION=outer-marker`, give the fake codex `ORQ_SESSION=002`.
- Out of this item:
  - `orq queue` refusing when `ORQ_SESSION` is set, and the rest of spec-05 criterion 27 (item 030);
  - the review session that `shipcraft pr` starts (item 030 owns the deviation, choice 5), and the notify program (choice 5);
  - removing the host session's variables (`CLAUDECODE`, `CLAUDE_CODE_*`) from the child (item 005 left it out; still out);
  - any slot, lock or `--queue` behavior (items 025 to 027).
- Process: the RED session writes two new test files, `crates/orq-adapter-agent/tests/session_marker.rs` and `crates/orq-cli/tests/run_session_marker.rs`, and the stub in `crates/orq-adapter-agent/src/lib.rs`: the constant `SESSION_MARKER` in full, a private field `item: Option<String>` (`None` in `new` and `with_programs`), and `with_item` in full (it stores the item). The stub does not touch `child_environment` or `crates/orq-cli/src/main.rs`. No `Cargo.toml`, `Cargo.lock` or `architecture/blueprint.toml` changes. orq runs `shipcraft red` and commits `test: RED for item 029`, or the RED commits the tests, the stub and the lock together.

## Measured for this item

Checked on 2026-12-07 (UTC) on macOS 27.2.1 with git 2.54.0, rustc 1.99.1 and shipcraft 2.97.0. Main is at 68bed15. Facts 1 to 5 are reads of the checkout at 68bed15. Facts 6, 8 and 9 ran at 7618218, and fact 7 at 68bed15, each in a scratch copy of the tracked files (`git archive`), with its own target folder, deleted afterwards. 7618218..68bed15 is item 025 and its release: it changes only `orq-adapter-journal` (slots), `orq-core`'s slots module and `lib.rs` exports, their two new test files, a lock, `CHANGELOG.md`, `version.txt` and the release manifest. None is read or changed here, and item 025's tests start no agent. The case counts in facts 6 and 8 are from 7618218, so they do not include item 025's cases. Nothing ran in the real checkout. No real agent, `gh` or `shipcraft pr` ran.

1. How `AgentCli` builds the child's environment (`crates/orq-adapter-agent/src/lib.rs`): `run_session` calls `env_clear()` then `envs(self.child_environment())`. `child_environment` takes `with_environment`'s variables, or `std::env::vars_os()` when none were given, and drops every name that starts with `SHIPCRAFT_`. It adds nothing. The same function serves every phase, so one change reaches RED, GREEN, the mechanical lane and fix sessions.
2. `AgentCli` cannot see the item. `SessionRequest` holds role, phase, dir, prompt, timeout, permission and session dir; no item. The binary builds one `AgentCli::new()` per run (`crates/orq-cli/src/main.rs` line 549), from the positional `<item>`, which `ItemFiles::load` accepts as an id, a relative path or an absolute path. The id is resolved only by `ItemFiles::load` (`spec.id()`). Without `--worktree`, the core loads the item through `ItemFiles::new(<project>)`, as the binary's `items` (line 530) is. With `--worktree`, `run_in_worktree` first loads it through the binary's `items` (`crates/orq-core/src/worktree.rs` line 152), and the inner run loads it again in the worktree. Both take the id from the file name (`item-<id>-*.md`, through `id_of`), so the id is the same.
3. A new field on `SessionRequest` would break locked tests. `crates/orq-core/tests/run_red.rs` line 287, `run_green.rs` line 379 and `run_item.rs` line 480 compare whole requests with `assert_eq!` through the derived `PartialEq`. A core that set an item on each request would fail them. So the item reaches `AgentCli` through the binary, not through the request.
4. The locked environment tests do not pin the full environment. `process.rs` AC 22 (`explicit_environment_is_exact_except_for_shipcraft_prefix_removal`) checks that four lines are present, that no line starts with `SHIPCRAFT_` or `CARGO_MANIFEST_DIR=`, and that a secret is absent. AC 23 (`inherited_environment_and_open_stdin_use_the_production_path`) checks `ORQ_ITEM005_CHILD=1` is present and no `SHIPCRAFT_` line. Neither forbids an extra variable, and AC 23 needs other `ORQ_*` names to pass through. No file under `crates` names `ORQ_SESSION` today. Item 025's `slot_files.rs` uses its own `ORQ_SLOT_HOLDER` child and reads no agent environment.
5. Other children:
   - `ShipcraftCli` starts `shipcraft` with orq's own environment (item 009). `shipcraft pr` runs local CI and starts the review session itself. What Shipcraft passes to that session was not measured: this item may not run `shipcraft pr`.
   - `CommandNotifier` (`crates/orq-adapter-notify/src/lib.rs` line 138) clears the environment and copies orq's own, minus `GH_*`, `GITHUB_*` and `SHIPCRAFT_*`. So it gets `ORQ_SESSION` only when orq itself has it, and this item does not change that.
   - `GitCli` and `GhCli` (`crates/orq-adapter-git/src/lib.rs` line 74, `crates/orq-adapter-github/src/lib.rs` line 79) clear the environment and copy orq's own minus `GIT_*`. They do not remove `ORQ_SESSION`.
   - The binary tests' `clean_command` (`crates/orq-cli/tests/fixtures/run_support.rs` lines 51 to 68) removes only `GIT_*` and sets `HOME`, `XDG_CONFIG_HOME` and `GIT_CEILING_DIRECTORIES`. Any other variable of the shell that runs the suite reaches the `orq` child.
6. The stub breaks nothing. With the stub below, all 493 existing cases of `cargo test --workspace --locked` passed (about 2 minutes on this Mac), and `cargo clippy --workspace --all-targets --locked -- -D warnings` printed nothing, the scratch tests included. That stub's private `item` field, written only by `with_item`, raised no warning.
7. This file loads as an item. Copied to `docs/items/item-029-session-marker.md` in a scratch copy at 68bed15 (re-run for this version of the file), item 023's locked `crates/orq-adapter-item-files/tests/item_areas.rs` passed (11 cases, criterion 10 included).
8. The criteria fail on the stub and pass on a scratch implementation. Scratch tests asserted criteria 1 to 6 of the first draft, in 6 cases. On the stub, criterion 1 passed and the other 5 failed, each on its `ORQ_SESSION` assertion (the binary case after it saw exit 1 and `orq: red ended: exit 97`). With a scratch implementation (about 8 lines in `child_environment`, 7 in `main.rs`), all 6 passed, the whole workspace passed 499 cases, and `cargo clippy --workspace --all-targets --locked -- -D warnings` printed nothing. Since then, criterion 4 gained one run (item before environment) and criteria 5 and 6 gained a guard that the fake ran. Both hold on that implementation by reading, and fail on the stub on the same `ORQ_SESSION` assertion; they were not re-run.
9. The binary case's run. With a fake `shipcraft` that prints the `status.txt` fixture, a fake codex that writes `/usr/bin/env` to a file and exits 97, and the locked `shipcraft.toml` fixture (RED by codex), `orq run <project> 002` exits 1 after `orq: red ended: exit 97`. The environment the fake codex recorded held `ORQ_SESSION=002` and nothing of `outer-marker`, also with the item given as `docs/items/item-002-rounds-and-sha.md`.

## Choices

1. The value is the item id.
   - It is what the slicing row writes, and it is stable across a run: every session of one `orq run` carries the same value. A person reading it sees which item's session it is. Item 030 may print the value as given, but only checks that the variable is set, and never reads it as an item id (Limits: the fallback `1`).
   - It is the id `ItemFiles` resolves (`spec.id()`), the same id as in the journal and the branch, whichever way the person named the item.
   - Rejected: the phase, or id and phase. The phase is in the journal and the session file already. A compound value invites parsing, and consumers only need to know the variable is set.
   - Rejected: `1` everywhere. It works for item 030, but it says nothing to a person reading it.
2. The carrier is `AgentCli::with_item`, set by the binary.
   - The binary loads the item with its own `ItemFiles` (fact 2), before it builds `AgentCli`, and passes `spec.id()`. When the load fails, it passes the argument as given: the core then refuses the item file before any session, so that value is never seen. No output, refusal or order changes.
   - No new public API cannot carry the item. `with_environment` replaces the whole base, so the binary would have to copy its own environment to use it. Setting `ORQ_SESSION` in orq's own process needs `std::env::set_var`, which is `unsafe` in edition 2024, and the workspace forbids unsafe code. So one builder, `with_item`, is the smallest addition.
   - Rejected: a field on `SessionRequest`. Three locked tests compare whole requests (fact 3). A custom `PartialEq` that skips the field would hide it from every other test.
   - Rejected: reading the id from the prompt or the working folder. Both are other items' text and layout, and either breaks in silence.
   - So this item touches the binary too. Its `Area:` line names `agent` and `cli`, although the slicing row names only `agent`. With `cli`, item 022's planner serializes this item with any item whose `Area:` names `cli`.
3. Every session gets it.
   - `child_environment` serves every session, whatever the phase (fact 1). So the fix sessions get it, and the sessions of a resumed or `--worktree` run too, from the one shared `AgentCli`.
   - Without `with_item`, or with an empty item, the value is `1`. An empty value would read as unset to `[ -n "$ORQ_SESSION" ]`, and an `AgentCli` used without the binary must still mark its sessions. The binary always passes a non-empty id, so only a direct library caller sees `1`.
4. Replace, never keep, a pre-existing value.
   - orq may itself run inside a session that has the variable. Its own sessions name its item, not the outer one. std's `Command` keeps one value per name, so the child has one `ORQ_SESSION` line whatever the order of inserts; the tests check its value and that `outer-marker` is gone.
   - Only the exact name `ORQ_SESSION` is replaced. `ORQ_SESSIONS`, `ORQ_SESSION_ID`, `orq_session` and every other `ORQ_*` name pass through, as AC 23's `ORQ_ITEM005_CHILD` must (fact 4). `SHIPCRAFT_*` is still removed.
   - The value is passed as given: spaces and `=` are kept.
   - This amends item 005's rule (its Behavior: the base "with nothing of orq's added", and "This item adds and removes nothing else"). From this item on, the child's environment is the base minus `SHIPCRAFT_*` and minus `ORQ_SESSION`, plus one `ORQ_SESSION` line. AC 22 still holds, since it checks named lines and `CARGO_MANIFEST_DIR=` only. Its name (`…_is_exact_except_for_shipcraft_prefix_removal`) now means "exact except for the `SHIPCRAFT_*` removal and the marker". The test is locked and keeps its name.
5. The review session and the notify program.
   - The review session: `shipcraft pr` starts it, and `AgentCli` never runs it, so this item cannot mark it. This is a deviation from spec-05 ("every agent session gets that variable", criterion 27). Item 030 owns it. Before it closes criterion 27, it either (a) sets `ORQ_SESSION=<item>` on the `shipcraft pr` child in `orq-adapter-shipcraft`, after a live check that Shipcraft passes its environment to the review session, or (b) records in spec-05 that the review session is exempt, and why. Option (a) also puts the marker in the local CI that `shipcraft pr` runs, so the suite then runs with it (Limits).
   - The notify program is a person's program, not a session. It keeps item 020's rule: orq's own environment minus `GH_*`, `GITHUB_*` and `SHIPCRAFT_*`. So it has `ORQ_SESSION` only when orq itself was started inside a session, and then with the outer value.
6. Additive only.
   - `orq-adapter-agent` gains `pub const SESSION_MARKER: &str = "ORQ_SESSION"` and `AgentCli::with_item`. Item 030 reads the constant in `orq-cli`, which already depends on this crate, and passes what it needs to any core refusal. The name is not copied anywhere else. (Core may not depend on adapters, so the constant does not go in a core refusal builder.)
   - `new`, `with_programs`, `with_environment`, `stop_session`, `AgentRunner` and `SessionProbe` keep their signatures.
   - The doc comment of `with_environment` becomes: "The child's base environment is exactly these variables, minus every `SHIPCRAFT_*` one and minus `ORQ_SESSION`; the child then gets `ORQ_SESSION` (see `with_item`)." The doc comment of `new` gains the sentence: "Every session gets `ORQ_SESSION` (see `with_item`), replacing any value in orq's environment."
   - No locked test changes. The new tests go in two new files.

## Behavior

### `AgentCli` (`orq-adapter-agent`)

The child's environment is built as today, then changed in one step:
1. The base is `with_environment`'s variables, or orq's environment when none were given.
2. Drop every variable whose name starts with `SHIPCRAFT_` (today's rule), and the variable named exactly `ORQ_SESSION`.
3. Add `ORQ_SESSION=<value>`. The value is the last `with_item` argument when it is not empty, else `1`. A value of only spaces is kept as given; only the empty string gives `1`.

This holds for codex and claude and for every phase. Nothing else changes: argv, folder, standard input, process group, session file, timeout, outputs and errors.

`with_item(item)` stores the item and returns the runner. A second call replaces the first. Its order with `with_environment` does not matter: `with_environment` never drops the item, and `with_item` never changes the base.

### `orq run` (`orq-cli`)

Without `--dry-run`, after the `--notify` check and before it builds `AgentCli`, the binary calls `items.load(<item>)` on its own `ItemFiles::new(<project>)`, the one it already builds for the run (line 530). `load` is `ItemSource`'s method, which `main.rs` does not import today, so the GREEN adds `ItemSource` to its `orq_core` import. It builds `AgentCli::new().with_item(<id>)`, where `<id>` is the loaded spec's `id()`, or the item argument as given when the load fails. The load's result is used for nothing else: output, refusals and exit codes do not change. `--dry-run` starts no session and does not load it.

### Limits and open points for later items (not tested here)

- Live check: none needed. The change is one environment variable on a child that orq already starts. Criterion 5 covers the inherited path with the real `AgentCli::new()`, and criterion 6 the real binary with fakes. The first live use is item 030's refusal.
- Nothing reads `ORQ_SESSION` yet. Item 030 makes `orq queue` refuse when it is set. Spec-05 names only `orq queue`; item 030 decides whether `orq run` also refuses when the marker is set. Item 030 should treat the variable as set when it is present, whatever its value, the empty string included.
- Test hygiene from this item on. Every RED, GREEN and fix session that orq starts runs `cargo test`, and Shipcraft's commit hook runs the locked tests, with `ORQ_SESSION=<item>` set. `clean_command` removes only `GIT_*` (fact 5). So item 030, and every later binary case that runs `orq queue` (or `orq run --queue`), must call `.env_remove(SESSION_MARKER)` on each child it expects to run, and set the variable itself in the refusal case. Otherwise those cases fail inside every orq session and pass in CI. No locked case of items 001 to 025 reads the variable. This item's criteria 2 to 4 use `with_environment`, and criteria 5 and 6 set the variable explicitly, so they pass inside an orq session too.
- The review session that `shipcraft pr` starts has no marker from this item (choice 5). How Shipcraft runs it (its permission mode, its environment) was not measured, so it may be able to run `orq queue`. Item 030 owns this deviation from spec-05. The PR lists it as an open question.
- When orq itself runs with `ORQ_SESSION=<outer>` (a hand `orq run` inside a session), only `AgentCli`'s sessions get this run's item. `shipcraft` (and through `shipcraft pr` its local CI and, if Shipcraft passes its environment on, its review session), `git`, `gh` and the notify program keep `<outer>`. The variable is still set in them, so item 030 still refuses `orq queue` there. Only the name is the outer item's.
- A session can unset or change the variable before it runs `orq queue`. The marker stops mistakes, not a session that means to get around it. The sandbox and the permission mode are the real limit.
- `--worktree` runs use the same `AgentCli`, so their sessions carry the same value. No case runs the binary with `--worktree`: the shared runner is the reason this is safe.
- The binary reads the item file once more, before the core does. The id comes from the file name in both reads, so the value is the id the run uses. If the file changes between the two reads, the value may name the old id; the run's own refusals still come from the core's read.
- The fallback `1` is also a possible item id (a file `item-1-x.md` has the id `1`). Only a direct library caller gets the fallback, since the binary always passes the id. Item 030 never needs the value to tell "no item" from item `1`: it only checks that the variable is set.
- `with_item`'s value goes to the child byte for byte. An id with a non-UTF-8 byte in its file name arrives with U+FFFD, as in the journal. A value with a NUL cannot reach the child: the spawn fails, and `run` returns today's start error, `Failed { what: "<agent> session", detail }`, so no session starts. Only a direct `with_item` caller can pass one, because item ids come from file names. No case checks it.
- `CLAUDECODE`, `CLAUDE_CODE_*` and the other host variables still pass to the child, as item 005 left them.
- Item 025's file (line 33) says item 026 adds `ORQ_SESSION`. This item does it instead. Item 026's draft must drop `ORQ_SESSION` from its scope; item 025's file is left as merged.
- `shipcraft pr` gets `ORQ_SESSION=<item id>` since item 036, and Shipcraft 2.97.0 passes it to the review session; `shipcraft status` and `shipcraft red` keep orq's own value.

## Frozen interface

```rust
// orq-adapter-agent (`crates/orq-adapter-agent/src/lib.rs`): additive only.

/// The variable every agent session's environment holds (item 029). `orq queue` refuses to
/// run when it is set (item 030).
pub const SESSION_MARKER: &str = "ORQ_SESSION";

impl AgentCli {
    /// Every session this runner starts gets `ORQ_SESSION=<item>`, replacing any value in the
    /// base environment. An empty item, or no call, gives `ORQ_SESSION=1`. A later call
    /// replaces an earlier one. Its order with `with_environment` does not matter.
    pub fn with_item(self, item: &str) -> AgentCli;
}

// `AgentCli` gains a private field `item: Option<String>`, `None` in `new` and
// `with_programs`. The child's environment: the base minus every `SHIPCRAFT_*` variable and
// minus `ORQ_SESSION`, plus `ORQ_SESSION=<item, or 1>`.

// orq-cli: no new public item. `orq run` without `--dry-run` builds
// `AgentCli::new().with_item(<ItemFiles::load(<item>)'s spec.id(), else <item> as given>)`.
```

The stub holds the constant and `with_item` in full and the field. It does not change `child_environment` or `main.rs`, so no session gets the variable yet.

## Acceptance criteria (countable)

Criteria 1 to 5 are in `crates/orq-adapter-agent/tests/session_marker.rs`. It starts like `process.rs`: `#[allow(dead_code)] #[path = "fixtures/support.rs"] mod support;` and `use support::*;`, and reuses the locked helpers `Case`, `Fake`, `role`, `request`, `end` and `PROMPT` unchanged. Helpers, defined in that file:
- `markers(env)` = the lines of `env` that start with `ORQ_SESSION=`, as a `Vec<&str>`.
- `run(case, runner, agent, phase)` = `end(runner.run(&request(&role(agent, None, None), phase, &case.project, PROMPT, 20)))`, asserted not timed out, then `case.text("env")`.
Each run uses a fresh `Case` and `case.runner(&Fake::default())` (the fakes record `/usr/bin/env` into `rec/env`).

Criterion 6 is in `crates/orq-cli/tests/run_session_marker.rs`. It starts like `run_red.rs`: `#[allow(dead_code)] #[path = "fixtures/run_support.rs"] mod support;`, and reuses the locked `Case`, `quote`, `fixture` and `text`.

1. The name (control; passes on the stub): `SESSION_MARKER == "ORQ_SESSION"`, and `AgentCli::new().with_item("029")` compiles and returns.
2. Every session gets the item. For each agent `codex` and `claude`, and each phase `Red`, `Green` and `Fix` (6 runs), with the runner `.with_environment(&[("PATH", "/usr/bin:/bin"), ("KEEP", "1")]).with_item("029")`:
   - `markers(env)` equals `["ORQ_SESSION=029"]`;
   - `env` has the lines `KEEP=1` and `PATH=/usr/bin:/bin`.
3. Replace, and touch only the exact name. For each agent, phase `Green`, with the runner `.with_item("stale-item-x").with_environment(&[("PATH", "/usr/bin:/bin"), ("ORQ_SESSION", "outer-marker"), ("ORQ_SESSIONS", "a"), ("ORQ_SESSION_ID", "b"), ("orq_session", "c"), ("SHIPCRAFT_ORQ", "d")]).with_item("item 029=x")`:
   - `markers(env)` equals `["ORQ_SESSION=item 029=x"]`;
   - `outer-marker` and `stale-item-x` appear nowhere in `env`;
   - `env` has the lines `ORQ_SESSIONS=a`, `ORQ_SESSION_ID=b` and `orq_session=c`;
   - no line starts with `SHIPCRAFT_`.
4. No item, and item before environment. For each agent, phase `Red`, four runners:
   - `.with_environment(&[("PATH", "/usr/bin:/bin")])` with no `with_item`; the same with `.with_item("")`; and `.with_environment(&[("PATH", "/usr/bin:/bin"), ("ORQ_SESSION", "outer-marker")])` with no `with_item`: each gives `markers(env)` equal to `["ORQ_SESSION=1"]`, and `outer-marker` appears nowhere;
   - `.with_item("029").with_environment(&[("PATH", "/usr/bin:/bin"), ("ORQ_SESSION", "outer-marker")])`: `markers(env)` equals `["ORQ_SESSION=029"]`, and `outer-marker` appears nowhere.
5. The inherited path. One top-level `#[test]` named `an_inherited_marker_is_replaced_on_the_production_path` (outside any `mod`), whose two halves are chosen by `ORQ_ITEM029_CHILD`:
   - Parent (`ORQ_ITEM029_CHILD` unset): makes a `Case`, writes its fake codex with `case.fake("codex", &Fake::default())`, then runs its own test binary (`std::env::current_exe()`, arguments `--exact an_inherited_marker_is_replaced_on_the_production_path --nocapture`, `.stdin(Stdio::null())`, `.output()`). On that child only it sets `ORQ_ITEM029_CHILD=1`, `ORQ_ITEM029_CASE=<case.root>`, `ORQ_SESSION=outer-marker` and `PATH=<case.root>/bin:/usr/bin:/bin` (a replacement, so no real codex can start). It asserts the child exits 0 and that `<case.rec>/argc` exists (message "the exact child test must actually run"), printing the child's stdout and stderr on failure, as AC 23 does. Then it reads `case.text("env")`: `markers(env)` equals `["ORQ_SESSION=029"]`, `env` has the line `ORQ_ITEM029_CHILD=1`, and `outer-marker` appears nowhere.
   - Child (`ORQ_ITEM029_CHILD` set): runs `AgentCli::new().with_item("029")`, no `with_programs` and no `with_environment`, with a codex role, phase `Fix`, in `<ORQ_ITEM029_CASE>/project with spaces`, timeout 20 s, and asserts `Ok` and not timed out. It makes no folder of its own.
6. `orq run` passes the resolved id (one case, two runs). For each item argument `002` and `docs/items/item-002-rounds-and-sha.md`, in a fresh `Case`:
   - setup: `c.init()`; write `.shipcraft.toml` from `fixtures/shipcraft.toml`, `docs/items/item-002-rounds-and-sha.md` from `fixtures/item-002-rounds-and-sha.md`, `.shipcraft/briefs/red.md` and `.shipcraft/briefs/green.md` from `fixtures/brief-red.md` and `fixtures/brief-green.md`; `git add --all`; `git commit -m baseline`. Scripts through `c.script`: `shipcraft` = `case "$1" in status) /bin/cat <fixture status.txt> ;; *) exit 97 ;; esac`; `codex` = `/usr/bin/env > <c.root>/codex.env` then `exit 97`; `claude` = `exit 97`. Paths written into scripts go through `quote`;
   - run: `c.clean_command(Path::new(env!("CARGO_BIN_EXE_orq")), &c.project)` with `.env("PATH", c.child_path())`, `.env("ORQ_SESSION", "outer-marker")` and the arguments `run <c.project> <item argument>`, `.output()`;
   - the exit code is 1 and stdout holds `orq: red ended: exit 97`;
   - `<c.root>/codex.env` exists (message "the fake codex must run in the project"), printing orq's stdout and stderr on failure;
   - the lines of `<c.root>/codex.env` that start with `ORQ_SESSION=` are exactly `["ORQ_SESSION=002"]`, and `outer-marker` appears nowhere in it.

On the stub, criterion 1 passes and criteria 2 to 6 fail, each on its `ORQ_SESSION` assertion (fact 8).

### Locked cases the change could affect

None changes, and none is expected to fail (facts 4 and 6):
- `crates/orq-adapter-agent/tests/process.rs` AC 22 and AC 23: they check presence and absence of named lines, not the full environment. The new line is `ORQ_SESSION=1` (no `with_item`), and `ORQ_ITEM005_CHILD` still passes.
- the other files of `crates/orq-adapter-agent/tests`: they read argv, outputs, the session file and the stop, not the environment.
- `crates/orq-core/tests/*`: `SessionRequest` does not change, so `run_red.rs`, `run_green.rs` and `run_item.rs` still compare equal requests. Item 025's `slot_types.rs` does not touch agents.
- `crates/orq-adapter-journal/tests/slot_files.rs` (item 025): its child is not an agent.
- the binary's cases in `crates/orq-cli/tests`: their fakes record no `ORQ_SESSION`, and the extra item load prints nothing. `item_errors`-style refusals come from the core's own load, in today's order.
- `crates/orq-adapter-notify/tests` and `crates/orq-adapter-shipcraft/tests`: neither adapter changes.
- `orq-arch`'s `every_crate_follows_the_blueprint`: no crate and no dependency is added.

## Expected size

6 new test cases are planned, at most 10, and no changed case. Budget per criterion:
- criteria 1 to 6: 1 case each (6).

The RED may split a criterion's runs into more cases within 10 (criterion 2 per agent, criterion 6 per item argument). If it cannot cover a criterion within that, it stops before `shipcraft red` and reports. The GREEN changes about 8 lines in `child_environment`, two doc comments, and about 7 lines in `crates/orq-cli/src/main.rs` (fact 8).
