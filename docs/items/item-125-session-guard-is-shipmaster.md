# Item 125: The session variables and guard are shipmaster

Lane: behavior
Area: agent, shipcraft, app, run, queue, answer, cli
Branch: item/125-session-guard-is-shipmaster

This item is a new behavior. It is the variables part of ADR-016's rename step R5, which the owner settled on 2026-12-13 (state on disk and the safety guards switch too). It does not fix shipped behavior, so it has no `Fixes release:` line and the RED runs `shipcraft red` without `--fix`. It is written against rename step R3 (the crates are `crates/shipmaster-*`), item 123 (the command is `shipmaster` and names itself) and item 124 (the JSON documents are `shipmaster-*`), and assumes all three are merged.

What changes:
- Every agent session the program starts gets `SHIPMASTER_SESSION=<item>`. For at least one release it also gets `ORQ_SESSION=<item>`, with the same value, so an older `orq` binary left on a session's PATH still refuses (choice 4).
- `shipcraft pr` gets both variables the same way.
- `shipmaster run` (not `--dry-run`), `shipmaster queue` and `shipmaster answer` refuse inside an agent session when either `SHIPMASTER_SESSION` or `ORQ_SESSION` is set. The refusal names both variables.
- Sessions keep `SHIPMASTER_*` variables from the program's environment, as they keep `ORQ_*`. Codex's shell keeps both families too.
- The build-time version variable `ORQ_VERSION` becomes `SHIPMASTER_VERSION`, which changes no output.

The rest of R5 moves to two later items (choice 2):
- item 130: the folders `<checkout>.orq`, `<file>.orq` and `<git-dir>/orq/`, and their one-time migration;
- item 131: the other `orq` names the program gives outside its state folders (choice 6): the temporary-folder prefixes `orq-codex-*`, `orq-c<pid>-*` and `orq-pr-body-*`, the thread names `orq-draft`, `orq-stderr`, `orq-stdout`, `orq-journal` and `orq-run`, and, unless it splits them out, the session files `orq-readings.md` and `orq-wrong-test.json` (open decision (i)).

Item 129, which is mechanical, runs before this RED: wherever a test removes `ORQ_SESSION` from a child's environment, it removes `SHIPMASTER_SESSION` too.

Size: 7 new cases, 1 of them a control, and 13 locked cases changed in place: 20 of 24. The GREEN adds 42 product lines and 9 doc lines: 51, which is 73.44 at 1.44x.

Status: draft by Claude, written on 2026-12-13 against `rename/r3-crates` at d22ce73. R3 has since merged on main as 3152a17 (#162). Items 123 and 124 are drafts and not merged, and items 126 to 129 do not exist yet. So the pre-RED gate first built a prototype of items 123 and 124's end state, and of item 129, and used it as the base (Measured, facts 6 and 7). The gate then built the RED and GREEN states on that base, in a scratch clone with its own target folder, deleted afterwards (facts 8 to 11).

The owner approved ADR-016's name on 2026-12-12 and the full switch, R5 included, on 2026-12-13. On 2026-12-11 the owner gave the orchestrating session full autonomy over the architecture items and the desktop app's contract, so it decides each open point with the recommended default and lists it. The orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the lane is behavior. The refusal's text, the variables a session and `shipcraft pr` get, and the variables that trigger the refusal all change. The desktop app reads the guard. This is not a fix of a shipped release.
- choice 2: the split.
  - R5 is three changes of different kinds:
    - the variables and the guard (this item);
    - the folders, with a migration of state on disk;
    - the temporary-folder prefixes and the thread name.
  - The folders alone touch about 220 test files (fact 4). Like items 123 and 124, they need their own mechanical pre-item that routes the folder names in tests through one definition. They also need migration cases. They cannot fit in this item's 24 cases.
  - The temporary prefixes change 5 locked cases in place (`session_sandbox.rs`, fact 8). With them, this item would hold 25 cases: 18 changed in place and 7 new. They also raise a length question for claude's folder (fact 3, open decision (e)).
  - So this item keeps the variables and the guard. Item 130 takes the folders and their migration, and item 131 takes the temporary prefixes, the thread names and the two session files of choice 6.
  - Item 129 is mechanical and runs before this RED. After this item merges, sessions started by `shipmaster` carry `SHIPMASTER_SESSION`. A test that removes only `ORQ_SESSION` before it runs the binary would then be refused inside every later RED and GREEN session, and in the commit hook's run of the locked tests.
  - Item 129 adds `SHIPMASTER_SESSION` wherever a test removes `ORQ_SESSION`: 44 `.env_remove("ORQ_SESSION")` calls in 39 files, and the removal lists of 4 files (fact 2). That is 51 added lines in 43 files. Nothing reads `SHIPMASTER_SESSION` before this GREEN, so item 129 changes no behavior, and every case passes before and after it (fact 6).
  - Numbers: items 126, 127 and 128 are reserved by items 123 and 124. No doc names 129 or later (fact 5). So this item reserves 129, 130 and 131. Item 130's own draft takes its pre-item's number from 132 on.
- choice 3: the refusal names both variables, and the core signatures stay.
  - `run_session_refusal`, `queue_session_refusal` and `pending_answer_session_refusal` keep `(marker: &str)`.
  - Their Why line becomes `<marker> or ORQ_SESSION is set, and shipmaster sets both in every agent session it starts; …`. Their Next line says `run unset <marker> ORQ_SESSION`.
  - The app passes `SESSION_MARKER` (`SHIPMASTER_SESSION`). So the text is the same whichever variable is set, and one `unset` clears both (an unset of an unset name does nothing in a POSIX shell).
  - `Environment { agent_session: bool }` stays as it is. `Environment::read` sets it when either variable is set, even when the value is empty, as today.
  - The core holds the old name as a private constant for one release.
  - The alternative of naming only the variable that is set would need a new field on `Environment`, which four test files build as a literal (open decision (b)).
- choice 4: sessions also get `ORQ_SESSION`, for at least one release.
  - A session the new binary starts may have an `orq` binary of an older release on its PATH. That binary reads only `ORQ_SESSION`.
  - Shipcraft 2.97.0 was measured passing `ORQ_SESSION` on to its review session, its local CI and `gh` (item 036). It was not measured with `SHIPMASTER_SESSION` (L3).
  - Claude's deny list already keeps `Bash(orq:*)` for one release (item 123, choice 8). Codex has no deny list, so for codex this variable is the only guard against an old binary.
  - So both variables carry the same value, the item id, or `1` when there is none. Every value inherited under either name is replaced (open decision (c)).
- choice 5: `SHIPMASTER_*` is kept, and `ORQ_*` stays, for at least one release.
  - `session_keeps` keeps the prefixes `LC_`, `SHIPMASTER_` and `ORQ_`.
  - Codex's `shell_environment_policy.include_only` ends `"LC_*","SHIPMASTER_*","ORQ_*"`.
  - Without `ORQ_*`, `ORQ_SESSION` would not reach codex's shell, and an older binary there would not refuse.
- choice 6: the inventory of `ORQ_*` (fact 1).
  - The program reads `ORQ_SESSION` only, in `Environment::read`. It sets `ORQ_SESSION` only, on sessions and on `shipcraft pr`. It keeps the `ORQ_*` family through `session_keeps` and codex's `include_only`.
  - `ORQ_VERSION` is a build-time variable that `build.rs` sets and `main.rs` reads through `env!`. It is renamed `SHIPMASTER_VERSION`, with no output change.
  - No product code reads or sets `ORQ_ITEM` or any other `ORQ_*` name. The `ORQ_ITEM005_CASE`, `ORQ_ITEM044_CHILD`, `ORQ_SLOT_HOLDER` and similar names are private to test harnesses: a test sets one on its own child process. They stay (open decision (h)).
  - The other `orq` names in product code that are neither variables, folders, schema names nor texts (fact 3), which item 123's open decision (g) left open:
    - the temporary-folder prefixes `orq-codex-*`, `orq-c<pid>-*` and `orq-pr-body-{pid}-{n}-{nanos}` (`crates/shipmaster-adapter-shipcraft/src/lib.rs`, under the temporary base, the same kind of name as `orq-codex-*`);
    - the thread names `orq-draft` (`crates/shipmaster-adapter-agent/src/lib.rs`), `orq-stderr` and `orq-stdout` (`crates/shipmaster-cli/src/main.rs`), `orq-journal` (`crates/shipmaster-app/src/run.rs`) and `orq-run` (`crates/shipmaster-platform/src/cancel.rs`);
    - the files a session writes in its checkout and its prompt names: `orq-readings.md` (`READINGS_FILE`, `crates/shipmaster-core/src/draft.rs`) and `orq-wrong-test.json` (`WRONG_TEST_FILE`, `crates/shipmaster-core/src/repair.rs`, read by the item-files adapter).
  - This item renames none of them. Item 131 takes all of them (open decision (i)).
- choice 7: the public surface.
  - `shipmaster_adapter_agent` gains `LEGACY_SESSION_MARKER` and `SESSION_MARKERS`, and `SESSION_MARKER` changes its value.
  - `ShipcraftCli` gains `with_session_markers`. `with_session_marker` keeps its signature and calls it with one name.
  - Every other public item is unchanged.
- choice 8: the title. "The session variables and guard are shipmaster" is 46 characters, 58 with its `# Item 125: ` prefix.
- choice 9: Area. The item touches the agent adapter (`agent`), the shipcraft adapter (`shipcraft`), the app's rules and run (`app`, `run`), the three refusals (`run`, `queue`, `answer`) and the CLI's tests (`cli`). It touches no golden file and no JSON document, so it does not declare `json`. Item 124's open decision (e) about the golden files' `.orq` paths now concerns item 130.

Open decisions for Victor (the orchestrating session took them as above; each is raised in the PR):
- (a) choice 2, the split: item 129 (mechanical, before this RED), this item, item 130 (folders and migration) and item 131 (temporary prefixes, thread names and session files, choice 6). The alternatives:
  - fold item 129 into item 128, if item 128 has not run yet: one mechanical item fewer, but item 128 then mixes JSON names and session variables;
  - let this RED add the 51 removal lines itself, as harness lines that change no expectation and are not counted as cases;
  - keep the temporary prefixes here under an explicit exception to the cap (25 cases).
- (b) choice 3: one text names both variables. The alternative names only the variable that is set: precise, but it needs a new `Environment` field (4 test files changed in place) and two refusals in a row when both are set.
- (c) choice 4: sessions and `shipcraft pr` also get `ORQ_SESSION` for at least one release. The alternative is `SHIPMASTER_SESSION` only, which is cleaner. But an older `orq` on a codex session's PATH would then run its write commands.
- (d) choices 4 and 5: this item does not say which item removes `ORQ_SESSION` from sessions, the `ORQ_*` family from the kept prefixes, and `ORQ_SESSION` from the guard. That would be a later cleanup item after the release that ships this, together with item 123's `Bash(orq:*)` and its queue-log reading (item 123, open decision (f)).
- (e) item 131: `shipmaster-c<pid>-<n>` in the canonical `/tmp` of macOS is 32 bytes for a 5-digit pid and a 1-digit `n`, and 33 bytes with a 2-digit `n`.
  - The locked `own_folder` check of `session_sandbox.rs` allows 30.
  - Claude uses the folder only up to 33 bytes for a 3-digit uid, and 32 for a 4-digit uid (item 046, fact 5). Past that, claude falls back to a shared `/tmp/claude-<uid>` folder.
  - Item 131 decides between a shorter prefix (against ADR-016's `shipmaster-*`) and a relaxed check with a bound on `n`. Its gate measures the choice.
- (f) item 130 inherits these constraints, which are not decided here:
  - `<checkout>.orq/item-<id>` folders are linked git worktrees, so a plain rename breaks their `gitdir` links (`git worktree repair` or `git worktree move`);
  - a symlinked `<checkout>.orq` is followed today (item 060), not refused, so "refused as today" holds only for `<file>.orq` and `<git-dir>/orq/`;
  - when both the old and the new name exist (an older binary recreated the old tree after the move), the program must refuse;
  - a lock held in the old tree (`run.lock`, `queue.lock`, the item locks) means an older binary is running, and the migration must not move under it;
  - a non-folder (a file or any other kind) at the old or the new name is refused, never moved and never moved over.
- (g) choice 6: `ORQ_VERSION` is renamed here, although it is invisible. The alternative is to leave it until a later cleanup.
- (h) choice 6: the test harnesses' private `ORQ_ITEM*`, `ORQ_SLOT_HOLDER` and similar names stay. A later mechanical item may rename them.
- (i) choice 6: item 131 takes every name of choice 6's last list, `orq-readings.md` and `orq-wrong-test.json` included, which answers item 123's open decision (g).
  - Those two files are part of the agent contract: a session's prompt names them, a session writes them in its checkout, and the program reads them back (`orq-wrong-test.json` through the item-files adapter). Item 131 decides whether the reader also accepts the old name for one release.
  - The alternative: a separate behavior item for the two files, numbered when it is drafted, if item 131 would pass 24 cases with them. Item 131's draft measures that.
- (j) Behavior: the doc comments that name only `ORQ_SESSION` stay as they are, as item 123 leaves comments to a later cleanup. The alternative is to update them in the GREEN, about 9 changed lines more, which the gate did not measure.

The file is `docs/items/item-125-session-guard-is-shipmaster.md`, so the branch is `item/125-session-guard-is-shipmaster`. Run it with plain `shipmaster run` (item 123 merged), or with a queue entry without `--draft`, from main once R3 and items 126, 123, 128, 124 and 129 have merged.

Sources:
- ADR-016 (R5, owner 2026-12-13: `ORQ_SESSION`, `ORQ_ITEM` and every other `ORQ_*` variable become `SHIPMASTER_*`; the guard refuses when either is set, for at least one release; folders and temporary prefixes switch too).
- AGENTS.md (the Shipcraft block; format and lint), `.shipcraft/briefs/red.md` and `green.md`.
- Item 029 (the session marker), item 030 (the queue's refusal), item 036 (`shipcraft pr`'s marker), item 044 (the kept variables and codex's `include_only`), item 045 (codex's temporary folder), items 046 and 047 (claude's folder and its sweep), item 060 (a symlinked `<checkout>.orq`), item 068 (refused links), item 069 (`answer`'s refusal), item 073 (`run`'s refusal), item 085 and `docs/adr/adr-012-amendment-json-snapshots.md` (golden files; none changes here), items 123 and 124 (the house format, their choices 6 and 9, and their reserved numbers).
- `docs/specs/spec-04-cli.md` (the three refusals, "What orq writes"), `docs/specs/spec-05-queue-and-limits.md` (the session marker, criterion 27), `docs/specs/spec-06-environment-contract.md` (points 3 and 5: the write set and the symlink rules that item 130 inherits), `docs/agents/README.md` (the allowlist).
- Code read at d22ce73:
  - `crates/shipmaster-adapter-agent/src/lib.rs` (`SESSION_MARKER`, `child_environment`, `CODEX_CUTS`, `KEPT_PREFIXES`, `session_keeps`, `OutputDir`, `ClaudeTmp`, `stale_pid`, the `orq-draft` thread);
  - `crates/shipmaster-adapter-shipcraft/src/lib.rs` (`with_session_marker`, `run_pr`);
  - `crates/shipmaster-app/src/rules.rs` (`Environment`, `session_refusal`) and `run.rs`;
  - `crates/shipmaster-core/src/lib.rs`, `pending.rs` and `queue_loop.rs` (the three refusals);
  - `crates/shipmaster-cli/build.rs` and `src/main.rs`;
  - every test that names `ORQ_SESSION` (fact 2).

## Discovery card

- Problem:
  - After items 123 and 124, the command, its texts and its documents are Shipmaster. But the variable every session carries, and the guard that keeps a session from starting runs, queues or answers, still say `ORQ_SESSION`.
  - The owner chose a full switch (ADR-016, R5) with a guard for at least one release.
- Success signal:
  - every session and `shipcraft pr` get `SHIPMASTER_SESSION` and `ORQ_SESSION` with the item id (criteria 1, 3, 6 and 7);
  - `run`, `queue` and `answer` refuse with one exact text when either is set, and write nothing (criterion 4 and the changed cases);
  - a dry run and the read commands still run (criterion 5);
  - sessions keep `SHIPMASTER_*` and `ORQ_*` (criterion 2 and the `argv.rs` cases).
- Out of this item:
  - the folders and their migration (item 130);
  - the temporary prefixes, the thread names and the session files `orq-readings.md` and `orq-wrong-test.json` (item 131, choice 6);
  - the removal of `ORQ_SESSION` and `ORQ_*` after a release (open decision (d));
  - the test harnesses' private `ORQ_ITEM*` names (open decision (h));
  - the command and its texts (item 123), the JSON documents (item 124), and the docs that name the command (item 127);
  - approved item docs and ADR bodies (history), `docs/escapes/` (records), `CHANGELOG.md` (release-please's).
- Process:
  - Before the RED: R3 is on main (3152a17). Items 126, 123, 128 and 124 merge, then item 129 (mechanical). Item 127 may merge before or after this item. The orchestrating session then re-checks the anchors below and amends this file if an anchor moved.
  - Item 129 (mechanical lane, committed directly once the tests it changes pass in one run):
    - after every `.env_remove("ORQ_SESSION")` in `crates/*/tests`, it adds `.env_remove("SHIPMASTER_SESSION")`;
    - after the `"ORQ_SESSION",` entry of the removal lists in `crates/shipmaster-cli/tests/answer_argv_utf8.rs`, `argv_utf8.rs`, `closed_streams.rs` and `run_session_refusal.rs`, it adds `"SHIPMASTER_SESSION",`;
    - it leaves `session_cuts.rs`' list alone: that list holds the names a session keeps, not names removed.

    It changes no product code and no expectation. It runs `cargo fmt` and clippy. Its tests run as the gate's two commands below. The prototype changed 51 lines in 43 files (fact 2).
  - Pre-RED gate (done, Measured, facts 6 to 11). It ran in a scratch clone of `rename/r3-crates` at d22ce73, with its own target folder, deleted afterwards.
    - Items 123, 124 and 129 do not exist yet as merged code, so the gate first built their end state as a prototype and committed it as the base (facts 6 and 7).
    - It then ran the GREEN's product change against the base's unchanged tests, to measure which locked cases change (fact 8).
    - The RED state is the base plus the 7 new cases, the 13 changed cases and the stubs. The GREEN state replaces the stubs with the product change and adds the doc edits.
    - It checked `cargo fmt --check` and `cargo clippy --workspace --all-targets --locked -j 4 -- -D warnings` on both states.
    - Each test run was split in two commands, as in item 124: `env -u ORQ_SESSION -u SHIPMASTER_SESSION cargo test --workspace --exclude shipmaster-cli --locked --no-fail-fast -j 4`, then the same with `-p shipmaster-cli`, each started when the one-minute load was below 10.
  - Re-checks of this item's anchors at the RED's main, by text:
    - `crates/shipmaster-adapter-agent/src/lib.rs` has `pub const SESSION_MARKER: &str = "ORQ_SESSION";`, `const KEPT_PREFIXES: [&str; 2] = ["LC_", "ORQ_"];` and codex's `include_only` ending `"LC_*","ORQ_*"]`;
    - `ShipcraftCli` has a `marker: Option<(String, String)>` field and `with_session_marker`;
    - `Environment::read` reads `SESSION_MARKER` alone;
    - `run.rs` calls `.with_session_marker(SESSION_MARKER, settings.session)`;
    - the three refusals' Why lines read `{marker} is set, and shipmaster sets it in every agent session it starts; …` (item 123 merged);
    - `crates/shipmaster-cli/build.rs` sets `ORQ_VERSION`;
    - `git grep -n 'env_remove("ORQ_SESSION")' -- 'crates/*/tests/*'` lists no line without a `SHIPMASTER_SESSION` removal next to it (item 129 merged);
    - `docs/items` holds no other `item-125-`, `item-129-`, `item-130-` or `item-131-` file.
  - The RED:
    - adds `crates/shipmaster-adapter-agent/tests/session_marker_names.rs` (criteria 1 and 2), `crates/shipmaster-adapter-shipcraft/tests/shipcraft_session_markers.rs` (criterion 3), `crates/shipmaster-cli/tests/session_guard_names.rs` (criteria 4 and 5), `run_pr_session_markers.rs` (criterion 6) and `run_session_markers.rs` (criterion 7);
    - changes the 13 cases of "Locked cases changed in place" exactly as listed there;
    - updates the unused `MARKER` constants of `crates/shipmaster-cli/tests/queue_card.rs`, `queue_restart.rs`, `queue_resume.rs`, `queue_signals.rs`, `queue_slots.rs`, `queue_wait_lines.rs` and `status_card.rs` to the new queue refusal. No case reads them (L4).
    - adds the stubs:
      - in `shipmaster_adapter_agent`, `pub const LEGACY_SESSION_MARKER: &str = "ORQ_SESSION";` and `pub const SESSION_MARKERS: [&str; 2] = [SESSION_MARKER, LEGACY_SESSION_MARKER];`, with `SESSION_MARKER` still `"ORQ_SESSION"`;
      - in `ShipcraftCli`, `pub fn with_session_markers(self, _names: &[&str], _value: &str) -> ShipcraftCli { self }`.

    It runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`, then `shipcraft red` (no `--fix`). It commits the tests, the stubs and the lock in one commit, `test: RED for item 125`.
  - The GREEN:
    - makes the product change of Behavior and the doc edits of "Docs";
    - runs `cargo fmt` and clippy, then the whole workspace once, in the gate's two commands, each when the one-minute load is below 10;
    - records `git diff --no-renames --numstat` without tests for the PR body;
    - makes one commit and edits no test.
  - From this item on, every gate and GREEN command unsets both variables (`env -u ORQ_SESSION -u SHIPMASTER_SESSION …`). A session that runs the binary's tests would otherwise be refused by the tests that do not remove them.
  - Release timing: this item may ship in a later release than items 123 and 124. An older binary and this one refuse inside each other's sessions through `ORQ_SESSION` (choice 4).
  - After the merge: the orchestrating session sends the desktop app's session the text of "For the desktop app" below. It records in Hands-off that sessions carry `SHIPMASTER_SESSION` and `ORQ_SESSION` and that the guard reads both (item 125).

## Measured for this item

Facts 1 to 5 were read on 2026-12-13 at d22ce73 (`rename/r3-crates`). Facts 6 to 11 are the pre-RED gate, run on 2026-12-13 on macOS, in a scratch clone of d22ce73 with its own target folder (deleted afterwards).

1. `ORQ_*` in product code (`crates/*/src`, `crates/*/build.rs`):
   - `crates/shipmaster-adapter-agent/src/lib.rs`:
     - `pub const SESSION_MARKER: &str = "ORQ_SESSION"`;
     - `child_environment` drops every inherited `SESSION_MARKER` and appends `SESSION_MARKER=<item or 1>`;
     - codex's `include_only` ends `"LC_*","ORQ_*"]`;
     - `KEPT_PREFIXES` is `["LC_", "ORQ_"]`.
   - `crates/shipmaster-app/src/rules.rs`: `Environment::read` is `var_os(SESSION_MARKER).is_some()`, and `session_refusal` passes `SESSION_MARKER` to the three core refusals.
   - `crates/shipmaster-app/src/run.rs`: `ShipcraftCli::with_session_marker(SESSION_MARKER, settings.session)`.
   - `crates/shipmaster-cli/build.rs` and `src/main.rs`: `ORQ_VERSION`.
   - Nothing else. No product code names `ORQ_ITEM`. `.github/`, `scripts/` and `architecture/` name no `ORQ_*`. The living docs that do are spec-04 (4 lines), spec-05 (3 lines) and `docs/agents/README.md` (1 line).
2. `ORQ_SESSION` in tests: 131 occurrences.
   - 44 are `.env_remove("ORQ_SESSION")` in 39 files.
   - 4 are entries of removal lists, in `answer_argv_utf8.rs`, `argv_utf8.rs`, `closed_streams.rs` and `run_session_refusal.rs`.
   - The rest set it to provoke a refusal, read it back from a fake, or pin a refusal text.
   - `ORQ_ITEM005_CASE` and 20 other names (the `ORQ_ITEM<nnn>_*` names, `ORQ_ITEM_096_CHILD`, `ORQ_ITEM_LOCK_TEST_RUN` and `ORQ_SLOT_HOLDER`) are private to test harnesses (choice 6). `ORQ_SESSIONS` and `ORQ_SESSION_ID` are data in `session_marker.rs`.
   - Item 129's prototype changed 51 added and 3 removed lines (the 3 are lines `cargo fmt` rewrapped) in 43 files.
3. Temporary prefixes and the other names of item 131:
   - codex's folder is `orq-codex-<pid>-<nanos>-<n>` under `std::env::temp_dir()`;
   - claude's folder is `orq-c<pid>-<n>` in the canonical `/tmp` (`/private/tmp` on macOS), and `stale_pid` sweeps old ones;
   - the draft thread is `orq-draft`.
   - Read again on 2026-12-13 at main 7b15382, whose crates are those of d22ce73 (R3, #162): the other names of choice 6's last list, `orq-pr-body-{pid}-{n}-{nanos}` (`crates/shipmaster-adapter-shipcraft/src/lib.rs:473`), the threads `orq-stderr` and `orq-stdout` (`crates/shipmaster-cli/src/main.rs:83,98`), `orq-journal` (`crates/shipmaster-app/src/run.rs:461`) and `orq-run` (`crates/shipmaster-platform/src/cancel.rs:91`), and the files `orq-readings.md` (`crates/shipmaster-core/src/draft.rs:13`) and `orq-wrong-test.json` (`crates/shipmaster-core/src/repair.rs:8`). No other `orq-` name is in `crates/*/src` outside schema names and comments.

   Tests name them in `session_sandbox.rs` (the `own_folder` helper, including `path.as_os_str().len() <= 30`, and a prefix check), `stale_claude_tmp.rs` (11 rows) and `fixtures/write_set.rs` (the `orq-codex-*/**` exclusion). `/private/tmp/shipmaster-c` is 25 bytes, so with a 5-digit pid the folder is 32 bytes for `n` up to 9 and 33 up to 99.
4. Folders (item 130's):
   - `.orq` is pushed onto a path in 8 product places (`rules.rs` twice, `queue_file.rs`, `draft.rs`, `queue_source.rs`, `status.rs` twice, `worktree.rs`);
   - `<git-dir>/orq` is built in 17 more places (`join("orq")`, `links::folders(…, "orq")`, `"orq/journal.jsonl"`, `"orq/run.lock"`, `"orq/items/…"`, `"orq/github-ci-<run>.log"`, `"orq/session.json"`);
   - in tests, 117 files name `.orq` (301 lines) and 104 files name the git dir's `orq` folder;
   - 3 golden files hold such paths: `orq-status.json`, `orq-pending.json` and `orq-report.json` (`<root>/p1.orq/item-<id>`, `<root>/p1/.git/orq/…`, `<root>/queues/q.toml.orq/…`). The watch files hold only the `<orq>` placeholder and data.
5. Item numbers: `grep -rhoiE 'item[s]? 1(2[4-9]|3[0-9])' docs AGENTS.md README.md` finds 124 to 128 only. Items 126 and 127 are reserved by item 123, and 128 by item 124. So 129, 130 and 131 are free, and this item reserves them.
6. The gate's base. The gate started from d22ce73 and committed three layers in this order.
   - Item 129's prototype (fact 2).
   - Items 123 and 124's end state, as a prototype built by a script:
     - Inside the Rust string literals of `crates/*/src` and `crates/*/tests`, the script renamed `orq` to `shipmaster` where it stands as a whole word not glued to `.`, `/`, `-`, `_`, `<` or `>`; a `\n` or `\t` escape before it counts as a boundary.
     - It kept a bare `"orq"` in `.join("orq")` and in `folders(…, "orq")`.
     - It renamed the schema names `orq-<doc>` to `shipmaster-<doc>`, and `CARGO_BIN_EXE_orq`.
     - It renamed and edited the ten golden files with the same rule. So `"by"` became `"shipmaster"`, while `.orq`, `.git/orq/` and `<orq>` stayed.
     - It renamed the `[[bin]]` to `shipmaster`, and added `Bash(orq:*)` after `Bash(shipmaster:*)` in `CLAUDE_SETTINGS` and its two test copies.
     - This changed 259 Rust files.
     - Twelve test files whose `orq` is data (a project or folder named `orq`, queue entries `orq 001`) were restored to their bare `"orq"` data. In 7 of them, only the program's phrases were renamed.
     - Item 123's and 124's new cases, `own` and the release config were not built: none of them touches a session variable.
   - The removal lists of fact 2.

   With `ORQ_SESSION` and `SHIPMASTER_SESSION` unset, the base passed all 1,485 cases:
   - Outside `shipmaster-cli`, a first run (one-minute load 6.29 at its start, 4 min 36 s) passed 1,111 and failed 33 cases in 11 binaries. All 33 failed on data names the script had renamed. After the restore, those 11 binaries passed alone (68 cases).
   - One more data name, in `queue_file_fifo.rs`, failed only in the next full run and was restored the same way.
   - So no single run of the base passed every case outside `shipmaster-cli`. Its clean confirmation is the RED run of fact 9, where every case outside `shipmaster-cli` other than this item's 12 passed.
   - In `shipmaster-cli`: 341 passed (load 4.61, 3 min 43 s).
7. The base's texts are item 123's rule applied by a script, not item 123's GREEN.
   - Wherever this item's texts quote the program, they follow item 123's Frozen interface (`shipmaster refused: shipmaster run …`).
   - The gate's tests checked exactly those texts.
   - If item 123's merged texts differ, the re-checks of Process catch it.
8. The GREEN's product change against the base's unchanged tests: 18 locked cases failed and every other case passed.
   - 13 are this item's changed cases.
   - 5 are `session_sandbox.rs`' `claude_gets_a_fresh_short_private_folder_and_removes_it`, `claude_replaces_given_tmpdir_without_writing_given_folder`, `stop_session_removes_claude_tmpdir`, `claude_tmpdir_is_private_and_removed_on_every_end` and `inherited_claude_tmp_is_replaced_for_claude_and_dropped_for_codex`. They failed only because that first prototype also renamed the claude folder (`own_folder`), which choice 2 moves to item 131.
   - The unused `MARKER` constants of 7 CLI test files did not fail (L4).
   - `fixtures/write_set.rs`' `orq-codex-*/**` exclusion made no case fail, because no case leaves a codex folder behind.
9. The gate's RED state (the base, the new and changed tests, the stubs):
   - `cargo fmt --check` and clippy were clean.
   - 1,492 cases (1,485 and the 7 new): 1,473 passed and 19 failed.
   - Outside `shipmaster-cli` (one-minute load 4.43 at its start, 5 min 22 s): 1,135 passed and 12 failed. The failures were criteria 1, 2 and 3, and 9 changed cases:
     - `argv.rs`' 3;
     - `session_marker.rs`' `public_marker_name_and_builder_are_available`;
     - `read_use_cases.rs`' `an_answer_in_an_agent_session_is_refused_first`;
     - `rules.rs`' `each_command_refuses_in_an_agent_session` and `the_session_refusal_comes_before_every_other_check`;
     - `queue_loop.rs`' `pure_request_exit_facts_and_session_refusal_contract`;
     - `run_session_refusal.rs`' `run_session_refusal_names_the_marker_in_three_lines`.
   - In `shipmaster-cli` (load 4.94, 4 min 5 s): 338 passed and 7 failed. The failures were criteria 4, 6 and 7, and 4 changed cases:
     - `answer.rs`' `inside_a_session_nothing_is_read_or_written`;
     - `queue.rs`' `session_marker_including_empty_refuses_before_reading_or_creating_anything`;
     - `queue_notify.rs`' `an_unusable_notify_program_refuses_orq_queue_before_its_lock`;
     - `run_session_refusal.rs`' `a_run_inside_an_agent_session_is_refused_before_anything_is_read_or_started`.
   - The control, criterion 5, passed. So did every other case.
10. The gate's GREEN state:
    - `cargo fmt --check` and clippy were clean.
    - 1,492 passed and 0 failed: 1,147 outside `shipmaster-cli` (load 6.15 at its start, 4.13 at its end, 5 min 53 s) and 345 in it (load 4.04, 4 min 12 s).
    - The binary printed the three refusals of Frozen interface with exit 1:
      - `run` with only `SHIPMASTER_SESSION=x`;
      - `queue` with only an empty `ORQ_SESSION`;
      - `answer … --json` with only `SHIPMASTER_SESSION`. Under `--json` this printed a `shipmaster-error` document with `"by": "shipmaster"`, `"code": "answer_in_agent_session"` and the same lines.
11. `git diff --no-renames --numstat` from the base to the GREEN, without tests and item docs: 51 added and 30 removed lines.
    - Product code, 42 and 21:
      - `crates/shipmaster-adapter-agent/src/lib.rs` 11 and 6;
      - `crates/shipmaster-adapter-shipcraft/src/lib.rs` 13 and 4;
      - `crates/shipmaster-app/src/rules.rs` 3 and 1, and `run.rs` 2 and 2;
      - `crates/shipmaster-core/src/lib.rs` 6 and 2, `pending.rs` 2 and 2, and `queue_loop.rs` 3 and 2;
      - `crates/shipmaster-cli/build.rs` 1 and 1, and `src/main.rs` 1 and 1.
    - Docs, 9 and 9: `docs/specs/spec-04-cli.md` 4, `docs/specs/spec-05-queue-and-limits.md` 3, `docs/agents/README.md` 1, `docs/adr/adr-016.md` 1.

    51 x 1.44 = 73.44.

    The RED's tests, from the base: 24 files, 742 added and 27 removed lines. Of these, 705 lines are the five new files and 9 are the stubs. The rest are the changed cases and the unused constants.

    Item 129's coverage: the GREEN state's tests were run once more with `SHIPMASTER_SESSION=gate` set and `ORQ_SESSION` unset, as a later session or the commit hook would run them. 1,147 passed outside `shipmaster-cli` (load 9.00 at its start, 3 min 38 s) and 345 in it (load 5.39, 3 min 21 s), 0 failed. So no test that runs the binary was left with only `ORQ_SESSION` removed. With `ORQ_SESSION` set instead, it is today's state, which item 129 does not change.

    With this file in the clone's `docs/items`, `cargo test -p shipmaster-adapter-item-files --locked -j 4` passed (84 passed, 0 failed).

## Behavior

### `shipmaster-adapter-agent`

- `SESSION_MARKER` is `"SHIPMASTER_SESSION"`. `LEGACY_SESSION_MARKER` is `"ORQ_SESSION"`. `SESSION_MARKERS` is `[SESSION_MARKER, LEGACY_SESSION_MARKER]`.
- A session's environment is its base environment (as today: the kept variables of the program's own environment, or the explicit one from `with_environment`, minus every `SHIPCRAFT_*`). The GREEN removes every variable named in `SESSION_MARKERS`, then appends `SHIPMASTER_SESSION=<v>` and `ORQ_SESSION=<v>`, where `<v>` is the item from `with_item`, or `1` when there is none or it is empty (choice 4).
- `session_keeps` keeps the names with prefix `LC_`, `SHIPMASTER_` or `ORQ_`, as well as today's exact names and login names (choice 5).
- Codex's `-c shell_environment_policy.include_only=[…]` ends `"LC_*","SHIPMASTER_*","ORQ_*"]`.
- Unchanged: the temporary folders and the `orq-draft` thread (item 131), the session file under `<git-dir>/orq/` (item 130), and `CLAUDE_SETTINGS` (item 123's).

### `shipmaster-adapter-shipcraft`

- `ShipcraftCli::with_session_markers(names, value)` makes `shipcraft pr` run with `<name>=<value>` for each name. An empty value gives `1`. A later call replaces every marker an earlier call set. `status`, `red`, `red --redo` and `check` get none, and keep the parent's environment as today.
- `with_session_marker(name, value)` is `with_session_markers(&[name], value)`.

### `shipmaster-app`

- `Environment::read`: `agent_session` is true when any name of `SESSION_MARKERS` is set, even to an empty value.
- `session_refusal` passes `SESSION_MARKER` to the three core refusals, as today.
- `run.rs`: `ShipcraftCli::new(path).with_session_markers(&SESSION_MARKERS, settings.session)`.

### `shipmaster-core`

- A private `LEGACY_SESSION_MARKER = "ORQ_SESSION"`.
- `run_session_refusal(marker)`, `queue_session_refusal(marker)` and `pending_answer_session_refusal(marker)` write the texts of Frozen interface, with `<marker>` in their Why and Next lines. `pending_answer_session_refusal` keeps its code `answer_in_agent_session`.

### `shipmaster-cli`

- `build.rs` sets `SHIPMASTER_VERSION` from `version.txt`, and `main.rs` prints `shipmaster {SHIPMASTER_VERSION}` (the same output).

### Doc comments

- The GREEN leaves the doc comments that name only `ORQ_SESSION` as they are (in the agent adapter's `lib.rs`, the app's `rules.rs`, `queue.rs` and `run.rs`), as item 123 leaves comments to a later cleanup (open decision (j)). Fact 11's line counts include no comment change.

### Docs (the GREEN's edits)

Each edit is described by text, so it applies whether item 127 merged first or not:
- `docs/specs/spec-04-cli.md`:
  - `run`'s line: "when `ORQ_SESSION` is set, before anything is read or started; `--dry-run` is not (item 073)" becomes "when `SHIPMASTER_SESSION` or `ORQ_SESSION` is set, before anything is read or started; `--dry-run` is not (items 073 and 125)";
  - `queue`'s line: "It refuses to run when `ORQ_SESSION` is set," becomes "It refuses to run when `SHIPMASTER_SESSION` or `ORQ_SESSION` is set,";
  - `answer`'s line: "Refused when `ORQ_SESSION` is set (item 069)." becomes "Refused when `SHIPMASTER_SESSION` or `ORQ_SESSION` is set (items 069 and 125).";
  - the Refusals line: "with `ORQ_SESSION` set," becomes "with `SHIPMASTER_SESSION` or `ORQ_SESSION` set,". The quoted refusal's first line stays as item 123 or 127 left it.
- `docs/specs/spec-05-queue-and-limits.md`:
  - "every agent session's environment gains `ORQ_SESSION`. Since item 073, `orq run` without `--dry-run` is refused when `ORQ_SESSION` is set." becomes "every agent session's environment gains `SHIPMASTER_SESSION` and, for at least one release, `ORQ_SESSION`, both set to the item id (item 125). Since item 073, `… run` without `--dry-run` is refused when either is set." The `… run` keeps the command name the line has.
  - "refuse to run when `ORQ_SESSION` is set, and every agent session gets that variable. orq sets `ORQ_SESSION=<item id>` on `shipcraft pr`, and Shipcraft 2.97.0 passes it to the review session, its local CI and `gh` (item 036, measured)." becomes "refuse to run when `SHIPMASTER_SESSION` or `ORQ_SESSION` is set, and every agent session gets both (item 125). <program> sets both to `<item id>` on `shipcraft pr`; Shipcraft 2.97.0 passes `ORQ_SESSION` to the review session, its local CI and `gh` (item 036, measured), and was not measured with `SHIPMASTER_SESSION` (item 125, L3)." `<program>` is the word the line uses for the program.
  - criterion 27: "with `ORQ_SESSION` set is refused in three lines, and every fake agent session sees `ORQ_SESSION` in its environment." becomes "with `SHIPMASTER_SESSION` or `ORQ_SESSION` set is refused in three lines, and every fake agent session sees both in its environment (item 125)."
- `docs/agents/README.md`, the environment line: "`LC_*`, `ORQ_*`," becomes "`LC_*`, `SHIPMASTER_*`, `ORQ_*`,".
- `docs/adr/adr-016.md`, its "Implementation at main" line gains at its end: "R5's variables are done too (item 125): sessions get `SHIPMASTER_SESSION` and, for at least one release, `ORQ_SESSION`; the write commands refuse when either is set; the build-time version variable is `SHIPMASTER_VERSION`." The rest of the ADR's body stays.
- Not changed: item docs, other ADR bodies, `docs/escapes/`, `CHANGELOG.md`. spec-04's "What orq writes" list is unchanged: this item writes nothing new.

## Frozen interface

The public items:

```rust
// shipmaster_adapter_agent
pub const SESSION_MARKER: &str = "SHIPMASTER_SESSION";
pub const LEGACY_SESSION_MARKER: &str = "ORQ_SESSION";
pub const SESSION_MARKERS: [&str; 2] = [SESSION_MARKER, LEGACY_SESSION_MARKER];
pub fn session_keeps(agent: &str, name: &std::ffi::OsStr) -> bool; // signature unchanged

// shipmaster_adapter_shipcraft
impl ShipcraftCli {
    pub fn with_session_markers(self, names: &[&str], value: &str) -> ShipcraftCli; // new
    pub fn with_session_marker(self, name: &str, value: &str) -> ShipcraftCli;      // unchanged
}

// shipmaster_core, signatures unchanged
pub fn run_session_refusal(marker: &str) -> Refusal;
pub fn queue_session_refusal(marker: &str) -> Refusal;
pub fn pending_answer_session_refusal(marker: &str) -> Refusal;

// shipmaster_app::rules, unchanged
pub struct Environment { pub agent_session: bool }
```

The refusals, exactly, with `<marker>` the argument (the app passes `SHIPMASTER_SESSION`):

```text
shipmaster refused: shipmaster run does not run inside an agent session that shipmaster started
Why: <marker> or ORQ_SESSION is set, and shipmaster sets both in every agent session it starts; a session must not start an item's run
Next: run shipmaster run from your own shell, outside every agent session; if this shell is not one, run unset <marker> ORQ_SESSION, then run shipmaster run again

shipmaster refused: shipmaster queue does not run inside an agent session that shipmaster started
Why: <marker> or ORQ_SESSION is set, and shipmaster sets both in every agent session it starts; a session must not start the queue or change what it runs
Next: run shipmaster queue from your own shell, outside every agent session; if this shell is not one, run unset <marker> ORQ_SESSION, then run shipmaster queue again

shipmaster refused: shipmaster answer does not run inside an agent session that shipmaster started
Why: <marker> or ORQ_SESSION is set, and shipmaster sets both in every agent session it starts; a session never answers for a person
Next: answer from your own shell, outside every agent session; if this shell is not one, run unset <marker> ORQ_SESSION, then run shipmaster answer again
```

When they apply:
- `shipmaster run <project> <item> …` without `--dry-run`, `shipmaster queue <file> …` and `shipmaster answer <file> <id> retry|hold …` print the refusal on stderr and exit 1 when `SHIPMASTER_SESSION` or `ORQ_SESSION` is set, to any value, the empty one included.
- They do so before anything is read or written, after usage errors (exit 2), as today.
- Under `answer --json`, the refusal is the `shipmaster-error` document with code `answer_in_agent_session` (item 124's names).
- `run --dry-run`, `status`, `pending`, `report`, `watch` and `--version` do not read either variable.

The environment of every agent session (codex and claude, every phase, and draft sessions, since `DraftCli::new` wraps an `AgentCli`) and of `shipcraft pr`:

```text
SHIPMASTER_SESSION=<item id, or 1>
ORQ_SESSION=<item id, or 1>
```

Both replace any inherited value under either name. `shipcraft status`, `red`, `red --redo` and `check` get neither and keep the parent's environment.

Codex's `include_only` entry, exactly:

```text
shell_environment_policy.include_only=["PATH","HOME","USER","LOGNAME","SHELL","TMPDIR","TMPPREFIX","TERM","LANG","TZ","XDG_CONFIG_HOME","GIT_CEILING_DIRECTORIES","GIT_TERMINAL_PROMPT","CARGO_HOME","RUSTUP_HOME","RUSTUP_TOOLCHAIN","LC_*","SHIPMASTER_*","ORQ_*"]
```

`session_keeps(agent, name)` is true for names that start with `LC_`, `SHIPMASTER_` or `ORQ_`, and otherwise as today.

The build-time variable: `crates/shipmaster-cli/build.rs` sets `SHIPMASTER_VERSION`. `shipmaster --version` prints `shipmaster <version.txt, trimmed>` as item 123 froze it.

Unchanged:
- every argument, flag, exit code and refusal code;
- every JSON key, schema name and golden file;
- every path the program writes: `<checkout>.orq`, `<file>.orq` and `<git-dir>/orq/` (item 130);
- the temporary prefixes `orq-codex-*`, `orq-c<pid>-*` and `orq-pr-body-*`, the thread names `orq-draft`, `orq-stderr`, `orq-stdout`, `orq-journal` and `orq-run`, and the session files `orq-readings.md` and `orq-wrong-test.json` (item 131, choice 6);
- `CLAUDE_SETTINGS`;
- every other public item.

## Acceptance criteria (countable)

Criteria 1 and 2 are in `crates/shipmaster-adapter-agent/tests/session_marker_names.rs` (a new file).

1. `every_session_gets_both_markers_replacing_inherited_values`: for codex and claude, and for `with_item("125")` and `with_item("")`, with an explicit environment holding `SHIPMASTER_SESSION=outer-new`, `ORQ_SESSION=outer-old` and `SHIPMASTER_SESSIONS=a`, the session's environment holds:
   - exactly `ORQ_SESSION=<v>` and `SHIPMASTER_SESSION=<v>` among the two names (`<v>` is `125`, or `1` for the empty item);
   - neither outer value;
   - `SHIPMASTER_SESSIONS=a` unchanged.

   Fails at RED: no `SHIPMASTER_SESSION=<v>`, and the outer value is kept.
2. `sessions_keep_shipmaster_and_orq_variables`: for the agents `codex`, `claude` and `other`, `session_keeps` is true for `SHIPMASTER_SESSION`, `SHIPMASTER_X`, `ORQ_SESSION` and `ORQ_X`, and false for `SHIPMASTERX`, `shipmaster_session` and `XSHIPMASTER_SESSION`. Fails at RED: `SHIPMASTER_*` is not kept.

Criterion 3 is in `crates/shipmaster-adapter-shipcraft/tests/shipcraft_session_markers.rs` (a new file).

3. `pr_gets_every_named_marker_and_status_and_red_keep_the_parent_environment`:
   - With `with_session_markers(&["SHIPMASTER_SESSION", "ORQ_SESSION"], v)` for `v` `125` and `""`, a fake `shipcraft pr` sees `ORQ_SESSION=<v'>` and `SHIPMASTER_SESSION=<v'>` (`<v'>` is `125`, or `1`). `status` and `red` see the test process's own values of both names.
   - After `.with_session_markers(&NAMES, "x").with_session_markers(&["SHIPMASTER_SESSION"], "y")`, `pr` sees `SHIPMASTER_SESSION=y` and only the inherited `ORQ_SESSION`, if any.

   Fails at RED: the stub sets nothing.

Criteria 4 and 5 are in `crates/shipmaster-cli/tests/session_guard_names.rs` (a new file). It uses the harness of `run_session_refusal.rs`, whose `command` also removes both variables before it sets the case's own.

4. `write_commands_refuse_when_either_session_variable_is_set`: for each of `SHIPMASTER_SESSION=125`, `SHIPMASTER_SESSION=` (empty), `ORQ_SESSION=125`, `ORQ_SESSION=` and both set to `125`, each of the following prints its refusal of Frozen interface on stderr with exit 1 and empty stdout, leaves the case's whole tree byte for byte unchanged, and starts no fake program:
   - `run <project> 901`;
   - `run <project> 901 --worktree`;
   - `queue <file>`;
   - `queue <file> --once`;
   - `answer <file> p1/901 retry`;
   - `answer <file> p1/901 hold`.

   Fails at RED: `SHIPMASTER_SESSION` alone is not read, and the texts differ.
5. `a_dry_run_and_the_read_commands_run_with_either_session_variable_set` (control): `run <project> 901 --dry-run`, `status <file>`, `pending <file>`, `report <project>` and `--version` give the same status, stdout and stderr under each of the five settings of criterion 4 as with neither variable set. Passes at RED. `report <project>` was added after the gate (fact 9 ran the control without it): `report` reaches `shipmaster_app::read::report` and never calls `Environment::read` (`crates/shipmaster-cli/src/main.rs`), so it passes at RED and at GREEN. `watch` is covered by the existing `watch_runs_in_an_agent_session_and_writes_nothing`.

Criteria 6 and 7 are in new files of `crates/shipmaster-cli/tests`, built from the harnesses of `run_pr_session_marker.rs` and `run_session_marker.rs`.

6. `run_pr_session_markers.rs`, `a_run_gives_shipcraft_pr_both_markers_and_its_reads_neither`: for the item given as `002` and as its path, a full approved run's fake `shipcraft` records `$1 ${SHIPMASTER_SESSION-unset} ${ORQ_SESSION-unset}` per call. The record is exactly `status unset unset`, `red unset unset`, `status unset unset`, `status unset unset`, `pr 002 002`. Fails at RED: `pr 002` sees `SHIPMASTER_SESSION` unset.
7. `run_session_markers.rs`, `a_run_gives_its_session_both_markers_with_the_resolved_item_id`: for `002` and its path, the fake codex of the RED session sees exactly two marker lines, `SHIPMASTER_SESSION=002` and `ORQ_SESSION=002`. Fails at RED.

At RED, criteria 1 to 4, 6 and 7 fail and the control, criterion 5, passes.

### Locked cases changed in place

8 to 20. Each fails at RED and passes at GREEN (fact 9):
- 8. `crates/shipmaster-adapter-agent/tests/session_marker.rs`, `public_marker_name_and_builder_are_available`: it asserts `SESSION_MARKER == "SHIPMASTER_SESSION"`, `LEGACY_SESSION_MARKER == "ORQ_SESSION"` and `SESSION_MARKERS == ["SHIPMASTER_SESSION", "ORQ_SESSION"]` (it imports the two new constants).
- 9 to 11. `crates/shipmaster-adapter-agent/tests/argv.rs`, `codex_absent_and_blank_options_add_no_defaults`, `codex_full_argv_canonicalizes_directory_and_cleans_output` and `codex_model_only_and_effort_only_keep_exact_values`: the pinned `include_only` entry ends `"LC_*","SHIPMASTER_*","ORQ_*"]` (one shared line).
- 12 and 13. `crates/shipmaster-app/tests/rules.rs`, `each_command_refuses_in_an_agent_session` and `the_session_refusal_comes_before_every_other_check`: their expected refusals are built with `"SHIPMASTER_SESSION"`.
- 14. `crates/shipmaster-app/tests/read_use_cases.rs`, `an_answer_in_an_agent_session_is_refused_first`: the same.
- 15. `crates/shipmaster-core/tests/queue_loop.rs`, `pure_request_exit_facts_and_session_refusal_contract`: it calls `queue_session_refusal("SHIPMASTER_SESSION")` and expects the queue text of Frozen interface.
- 16. `crates/shipmaster-core/tests/run_session_refusal.rs`, `run_session_refusal_names_the_marker_in_three_lines`: for `SHIPMASTER_SESSION` and `X_MARK`, it expects the run text of Frozen interface with that marker, built with `format!`. The old `replace("ORQ_SESSION", marker)` would also replace the second name.
- 17. `crates/shipmaster-cli/tests/answer.rs`, `inside_a_session_nothing_is_read_or_written`: its expected Why and Next.
- 18. `crates/shipmaster-cli/tests/queue.rs`, `session_marker_including_empty_refuses_before_reading_or_creating_anything`: its `MARKER` constant.
- 19. `crates/shipmaster-cli/tests/queue_notify.rs`, `an_unusable_notify_program_refuses_orq_queue_before_its_lock`: it calls `queue_session_refusal("SHIPMASTER_SESSION")`.
- 20. `crates/shipmaster-cli/tests/run_session_refusal.rs`, `a_run_inside_an_agent_session_is_refused_before_anything_is_read_or_started`: its `REFUSED` constant.

In each case, only the session variable's name and the Why and Next texts change. The variable these cases set to provoke the refusal stays `ORQ_SESSION`, so they also cover the legacy half of the guard. Criterion 4 covers the new half.

### Locked cases the change could affect

- Every case that sets `ORQ_SESSION` to provoke a refusal: it is still refused (choice 3).
- `session_marker.rs`' other cases, `run_session_marker.rs`, `run_pr_session_marker.rs` and `shipcraft_session_marker.rs` filter `ORQ_SESSION=` lines. `ORQ_SESSION` still carries the same value, so they pass unchanged (choice 4).
- `session_cuts.rs` (item 044's kept names) passes: `ORQ_*` is still kept.
- `crates/shipmaster-arch/tests/app_surface.rs` names `SESSION_MARKER` as an adapter constant. It passes, because the app still uses the constant by name.
- `fixtures/write_set.rs` and `session_sandbox.rs`: unchanged here (item 131).

Which case covers which boundary:

| Boundary | Cases |
|---|---|
| The constants | 8 |
| A session's environment | 1, 7, `session_marker.rs` |
| Kept variables and codex's shell | 2, 9 to 11 |
| `shipcraft pr` | 3, 6 |
| The guard and its text | 4, 12 to 20 |
| What the guard leaves alone | 5, `a_dry_run_inside_an_agent_session_prints_the_same_plan`, `watch_runs_in_an_agent_session_and_writes_nothing` |

## Limits and open points for later items (not tested here)

- L1: `ORQ_SESSION` stays in every session, in the guard and in the kept prefixes for at least one release. The item that removes them is not named (open decision (d)).
- L2: the guard reads presence, not value. An empty `SHIPMASTER_SESSION` refuses, as an empty `ORQ_SESSION` does today (criterion 4).
- L3: whether Shipcraft passes `SHIPMASTER_SESSION` on to its review session, its local CI and `gh` was not measured. Item 036 measured `ORQ_SESSION` only. Because `shipcraft pr` also gets `ORQ_SESSION` (choice 4), a write command inside Shipcraft's review session is still refused, by either binary.
- L4: seven CLI test files hold an unused copy of the queue refusal (`MARKER`). The RED updates them so no stale text is left. No case reads them, and they are not counted.
- L5: the test harnesses' private `ORQ_*` names stay (open decision (h)).
- L6: the gate built items 123 and 124 by a script (fact 6), not from their merged code. The re-checks of Process catch a text that moved.
- L7: the gate did not run `shipcraft red`. A lock with 7 new cases and 13 changed cases is ordinary.
- L8: an older binary and this one refuse inside each other's sessions: the older one through `ORQ_SESSION` (choice 4), and this one through either variable.
- L9: `fixtures/write_set.rs` excludes `orq-codex-*/**` from its snapshot of the temporary folder. Item 131, which renames that folder, updates the exclusion in its RED.

## Expected size

7 new test cases (criteria 1 to 7), 1 of them a control (criterion 5), and 13 locked cases changed in place (criteria 8 to 20): 20, under the caps of 24 and 40.

Product lines, measured by the pre-RED gate from its base to its GREEN (fact 11): 51 added (42 in `crates/*/src` and `build.rs`, 9 in docs), 73.44 at 1.44x, far under 1,000. Removed: 30. Tests: 742 added and 27 removed lines in 24 files, 705 of them in the five new files; these are for information only.

Split:
- item 129: mechanical, after item 124 and before this RED. Tests remove `SHIPMASTER_SESSION` wherever they remove `ORQ_SESSION` (51 lines in 43 files).
- item 130: behavior. `<checkout>.orq`, `<file>.orq` and `<git-dir>/orq/` become `.shipmaster`, with a one-time migration (a rename, never a copy) under the locks that protect each tree. It refuses when an older binary holds a lock in the old tree or when both names exist, and it keeps today's link rules (open decision (f)). It needs its own mechanical pre-item for the folder names in about 220 test files (fact 4), numbered from 132 on.
- item 131: behavior. The temporary prefixes `orq-codex-*`, `orq-c<pid>-*` and `orq-pr-body-*`, and the threads `orq-draft`, `orq-stderr`, `orq-stdout`, `orq-journal` and `orq-run`, become `shipmaster-*`. It also takes the session files `orq-readings.md` and `orq-wrong-test.json`, or splits them into their own item (open decision (i)). The sweep of stale claude folders also reads the old prefix for one release. It resolves claude's length bound (open decision (e)) and updates `write_set.rs`' exclusion.

This item reserves the numbers 129, 130 and 131.

## For the desktop app

The text the orchestrating session sends the desktop app's session after the merge:

> The session guard now reads two variables.
>
> - `shipmaster run` (not `--dry-run`), `shipmaster queue` and `shipmaster answer` refuse, exit 1, when `SHIPMASTER_SESSION` or `ORQ_SESSION` is set, even to an empty value.
> - Under `answer --json`, the refusal is a `shipmaster-error` document with code `answer_in_agent_session`, as before. Its Why and Next texts changed: they name both variables (`… run unset SHIPMASTER_SESSION ORQ_SESSION, then run shipmaster answer again`).
> - The app should not start a write command (`run` without `--dry-run`, `queue`, `answer`) when either variable is set in its own environment: it then runs inside an agent session, and the binary would refuse anyway.
> - Every agent session the binary starts, and `shipcraft pr`, now carry both `SHIPMASTER_SESSION` and `ORQ_SESSION`, with the item id. A check in the app for "inside a session" should read both.
> - Nothing else changed in the documents or the paths. The `.orq` folders are item 130's, and the temporary prefixes are item 131's.
