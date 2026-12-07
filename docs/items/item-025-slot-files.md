# Item 025: Session and runner slots are OS file locks next to the queue file (0.2 Flow)

Area: journal, slots

Status: draft by Claude for the RED, revised after four reviews (contract, testability, interface, failure). Victor delegated the delivery of the 0.2 items autonomously. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: a port `Slots` in `orq-core`, with one method `try_take(kind, limit, session_dir) -> Result<Option<SlotGuard>, ToolError>`. `SlotKind` is `Session` or `Runner`. `SlotGuard` is a core type that runs the adapter's release once, when it is dropped. One adapter, `SlotFiles`, in a new module of `orq-adapter-journal`, next to the run lock (item 012). No decorator, no flag, no caller in this item.
- choice 2: a slot is an OS file lock (`File::try_lock`) on `<file>.orq/<kind>-<k>.lock`. `try_take` tries `k = 1..=limit` in order and takes the first free one. Indexes above the limit are never opened.
- choice 3: the holder text is one JSON line, `{"v":1,"pid":<pid>,"session_dir":"<absolute git dir>"}`, written right after the lock is taken. A normal release empties the text first, then frees the lock. The file is never removed. A slot path that is not a regular file (a symbolic link, a folder, a FIFO, a device) is never opened for writing.
- choice 4: one probe rule for both kinds. A slot whose kernel lock is free but whose text names a holder stays taken while the recorded pid's process group has a process, or while the recorded session dir's session file names a live group (item 013's `SessionProbe`). One exception: a recorded pid equal to this process's own pid counts as a dead group (the own-pid rule). `/bin/kill -s 0` exit 0 means live; ended by a signal means not judged; any other exit code means dead, as `AgentCli`'s probe.
- choice 5: fail closed. A text that is not a holder line orq wrote, a probe error, and an I/O error (a write error on the slot being taken included) make that index "not judged". It counts as taken. `try_take` still tries the next index, and returns `Err` naming the first such index only when no index is free. Three checks refuse the whole call at once instead: a folder that is not absolute, a session dir that is not absolute UTF-8 without control characters, and a folder that cannot be created.
- choice 6: `SlotFiles` gets its folder as an absolute path and the `SessionProbe` as an injected `Arc`. It runs `/bin/kill -s 0 -- -<pid>` itself. It creates the folder itself, one level only (`create_dir` with mode `0o700`, never `create_dir_all`).
- choice 8: additive only. No locked test changes. No new crate, no new dependency, no `Cargo.toml`, `Cargo.lock` or blueprint change.
- choice 9: the owner knowingly accepts one fail-open case. The recorded pid names `shipcraft pr`'s group only when orq leads its own process group. A run started without job control (a script, a VS Code task), or as a later command of a shell pipeline (recalled, not measured), does not. After a SIGKILL to that orq alone, its slots look free while `shipcraft pr` lives on (Limits).

The file is `docs/items/item-025-slot-files.md`, so the branch is `item/025-slot-files`.

From spec-05 (the queue, limits and area lock, 0.2 Flow), its section "Limits across processes", and the 0.2 slicing row for item 025, which this item follows and which is not in the repository ("Slot files. `Slots` port and `SlotFiles` (`<file>.orq/{session,runner}-<k>.lock`, try in order). Holder text with pid and `session_dir`. The orphan probe: a live recorded group means taken, and a SIGKILLed holder with a dead group means free. A normal release empties the text, so a live run that released its slot does not hold it. A lowered limit never reuses indexes at or above it"). Also from ADR-004 (ports and adapters, the blueprint), ADR-007 (process state lives in a local store outside git), item 012 (the run lock: an OS file lock whose text only names the holder, `release_file`), item 013 (the session file, `SessionProbe`, the `/bin/kill -s 0` probe and its rule that a group below 2 is never probed), item 022 (choice 13: slots, not the planner, enforce the session and runner limits) and item 024 (`QueueSpec::folder()` is `<file>.orq`; the bounds 1 to 2 for both limits). Items 001 to 024 are on main at 00e53f9. This item branches from 00e53f9.

Today nothing limits how many agent sessions or `shipcraft pr` calls run at once across `orq run` processes. Item 022's planner limits work in progress, not sessions. This item adds the slots that a run will take before each session and each `shipcraft pr` call. Item 026 makes `orq run --queue` take them.

## Discovery card

- Problem:
  - Two `orq run --queue` can each start a paid agent session or a `shipcraft pr` call at the same moment. spec-05 caps them at 2 sessions and 1 runner by default, and the cap must hold across processes, whoever started them.
  - A run killed with SIGKILL frees an OS lock at once (item 012 fact 3), but its agent session or its `shipcraft pr` may live on. A slot that only looks at the kernel lock would let a new session start beside the orphan, over the limit.
  - A slot that only looks at the text would stay taken forever after a crash, or while a live run that already released it keeps running.
- Success signal, through `SlotFiles::new(<F>, <probe>).try_take(..)` on temporary folders:
  - with limit 2, three tries give slot 1, slot 2, then `None`. The files are exactly `session-1.lock` and `session-2.lock`, each holding the line that names this process and the given session dir;
  - a dropped guard leaves an empty file, and the next try takes that slot again;
  - a holder process killed with SIGKILL whose process group lives on keeps its slot, with its text unchanged. Once the test ends that group, the next try takes the slot;
  - a text orq did not write makes `try_take` return `Err` naming the file, when no other index is free.
- Out of this item:
  - taking the slots around a session or a `shipcraft pr` call, the wait line, `ORQ_SESSION`, and the `--queue` flag (item 026: `SlottedAgents`, `SlottedPr` and `orq run --queue`);
  - spec-05 criteria 15 to 18 (binary cases with two `orq run --queue`): item 026. This item gives the adapter behavior they depend on;
  - the item lock `<file>.orq/items/<project>-<id>.lock` (item 027);
  - reading the slots without taking them, for `orq status` (item 028);
  - checking the limits' bounds (item 024 does).
- Process:
  - The RED writes two new test files, `crates/orq-core/tests/slot_types.rs` and `crates/orq-adapter-journal/tests/slot_files.rs`.
  - A new module `crates/orq-core/src/slots.rs` holds `SlotKind`, `SlotGuard` and `Slots` in full. `crates/orq-core/src/lib.rs` gains `mod slots;` and `pub use slots::*;` right after `pub use numbers::*;` (line 1991).
  - A new module `crates/orq-adapter-journal/src/slots.rs` holds `SlotFiles`, with `new` and `folder` in full and `try_take` as a stub that returns `Err(ToolError::Failed { what: "slot".into(), detail: "stub".into() })`. `crates/orq-adapter-journal/src/lib.rs` gains `mod slots;` and `pub use slots::SlotFiles;` at its end.
  - The RED changes no `Cargo.toml`, `Cargo.lock` or `architecture/blueprint.toml`. orq runs `shipcraft red` and commits `test: RED for item 025`, or the RED commits the tests, the stubs and the lock together.

## Measured for this item

Checked on 2026-12-07 (UTC) on macOS 27.2 with rustc 1.99.1, cargo 1.99.1 and cargo-nextest. Facts 1, 2 and 4 ran in scratch crates. Fact 9 and the count in fact 11 ran in a scratch copy of the tracked files at 00e53f9 (`git archive`). Fact 10 and the clippy notes of fact 11 ran earlier, on a scratch copy at a2c6928 (item 024's doc commit, now under main); item 024 added only new modules since, none that this item touches. Each ran with its own target folder under the session's scratch folder, deleted afterwards. Nothing ran in the real checkout but reads and the item-files tests (fact 11). No agent, `gh` or `shipcraft` ran.

1. A holder killed with SIGKILL, as criterion 15 runs it. A helper process, started by the test with `process_group(0)` (it re-ran the test binary with `--exact <test name>` and an environment variable), wrote a ready file and slept. The test then started `/bin/sleep 30` itself with `process_group(<helper pid>)`, so the sleep joined the helper's group and was the test's own child. After `Child::kill` and `wait` on the helper, `/bin/kill -s 0 -- -<helper pid>` exited 0 (the sleep kept the group). After `Child::kill` and `wait` on the sleep, the probe failed within about 1 ms. The same ran under `cargo test` and under `cargo nextest run`. No orphan is left for init or launchd to reap. An earlier version (at a2c6928) also showed that a holder's `File::try_lock` gave the test `WouldBlock` while it lived, and `Ok` at once after its SIGKILL and reap, with its text left as it was: Rust opens files with close-on-exec, so a child never holds the lock (item 012 fact 3).
2. The group probe and group leaders.
   - `/bin/kill -s 0 -- -<pid>` exits 0 only when a process group with that id exists. For a child started without `process_group(0)` it exits 1 (the child does not lead a group). Item 013 fact 7 measured the same.
   - On macOS a group that holds only an unreaped zombie probes dead (exit 1, EPERM; item 008 fact, and `group_is_empty` in `crates/orq-adapter-agent/src/lib.rs` line 621).
   - Under `cargo test`, the test process does not lead its group: the probe of its own pid exits 1. Under `cargo nextest run`, which this project's suite and CI use (`scripts/test-junit.sh`), it does: the probe exits 0.
   - So a holder line naming this very process would look like a live orphan under nextest. Choice 4's own-pid rule handles it, and criterion 9 fails under nextest without it (fact 10).
   - Not measured: Linux. nextest's group leadership there and the exit codes of Linux's `/bin/kill` were not run; CI (ubuntu, nextest) is the check, and the criteria poll with deadlines instead of assuming timing.
3. How a run's children are grouped (read).
   - `ShipcraftCli::run_pr` (`crates/orq-adapter-shipcraft/src/lib.rs` from line 360) runs `shipcraft pr` with `Command::output()` and no `process_group`, so `shipcraft pr` and its children stay in orq's process group.
   - `AgentCli::run` (`crates/orq-adapter-agent/src/lib.rs` from line 264) starts each session with `process_group(0)` and, when the request has a session dir, records the group in `<session dir>/orq/session.json` (item 013). `AgentCli`'s `SessionProbe::running(git_dir)` reads that file and probes its group. It returns `Err` for a file that is not a line orq wrote, and never probes a group below 2. It counts any non-success of `/bin/kill -s 0` as dead, a signal-ended `/bin/kill` included (lines 447 to 450).
   - spec-05 starts each child of `orq queue` in its own process group, so a child's pid is its group id. A run that a person starts from an interactive shell leads its own job's group when it is the first command of the job (shell job control; recalled, not measured). A run started by a script without job control does not (fact 2).
4. Folder and file errors (`std::fs`): `create_dir` of a folder whose parent is missing gives `No such file or directory (os error 2)`. `create_dir` of an existing folder or an existing regular file gives `AlreadyExists` (`File exists (os error 17)`). Opening `<regular file>/session-1.lock` for read and write gives `Not a directory (os error 20)`. Opening a folder for read and write gives `Is a directory (os error 21)`. Item 012 fact 7 measured the same texts.
5. The session dir. `GitCli::git_dir` (`crates/orq-adapter-git/src/lib.rs` line 429) calls `rev_parse_dir` (line 403), which runs `git rev-parse --path-format=absolute --git-dir` and refuses a path that is not UTF-8. So the git dir a run passes is absolute and UTF-8. `run_resumable` passes it to its rows (`pr/journaled/resumable.rs` line 88), and `run_with_fixes`, which every `orq run` uses (`orq-cli` `run_item`), does too (`pr/journaled/resumable/fixes.rs` line 294). Another process probes the recorded text from its own current folder, so a relative path would name another place.
6. Crates and layers (read). `architecture/blueprint.toml` lets an adapter depend on `core` only, so `orq-adapter-journal` cannot use `AgentCli`. `orq-adapter-journal` depends on `orq-core` and `serde_json` (`crates/orq-adapter-journal/Cargo.toml`). The run lock is `JournalFiles`'s `RunLock` (`crates/orq-adapter-journal/src/lib.rs`: `holder` at line 430, `release_file` at line 458, `impl RunLock for JournalFiles` at line 463): it opens the file for read and write without truncating, calls `try_lock`, writes its holder line after `set_len(0)`, and `release_file` empties the text, then unlocks.
7. Names. No `Slot`, `SlotKind`, `SlotGuard`, `Slots` or `SlotFiles` exists under `crates` or `docs` (`grep -rnw`). `orq-adapter-journal` has four test files (`journal_files.rs`, `journal_fix.rs`, `journal_packs.rs`, `journal_reader.rs`). At 00e53f9 the locked cases are 493 (`#[test]` in `crates/*/tests/*.rs`).
8. Item 024 is merged (#33). `QueueSpec::folder()` (`crates/orq-core/src/queue_source.rs` line 33) is the queue file's canonical path plus `.orq`. `SlotFiles` still takes the folder as a `&Path`: the adapter needs only the folder, and tests pass temporary folders without building a `QueueSpec`. Item 026 passes `spec.folder()`. Item 024's modules sit at the end of `crates/orq-core/src/lib.rs` (lines 2055 to 2059); this item's `mod` line goes after `pub use numbers::*;` (line 1991), apart from them.
9. The frozen interface below, with the RED's stubs, compiled at 00e53f9 in the scratch copy. A scratch test in `orq-cli` (which depends on both adapters) built `Arc<dyn SessionProbe + Send + Sync>` from `Arc<AgentCli>`, checked that `SlotFiles` is `Send + Sync` and that `SlotGuard` is `Send`. `SlotGuard` is not `Sync` (its `Box<dyn FnOnce() + Send>` is not), and nothing needs it to be. `cargo clippy --workspace --all-targets --offline --locked -- -D warnings` gave no warning, and `cargo nextest run --workspace --offline --locked` ran 494 cases (the 493 locked ones and the scratch one), all passing.
10. Earlier, at a2c6928, a scratch implementation of the Behavior and scratch tests close to the criteria (8 test functions) passed under `cargo nextest run` and `cargo test`. With the stub of this item instead, the core control passed and the 7 adapter functions failed; the scratch SIGKILL test then failed only at its 30 s deadline, because its helper panicked before the ready file, so criterion 15 takes and drops a slot first, and its ready poll stops as soon as the holder exits. While writing it, a first version wrote the new holder line with `write_all` after reading an orphan's text and `set_len(0)`. The file then began with as many NUL bytes as the old text had: the file's offset stayed at the end. So `try_take` must write at offset 0 (Behavior step 6), and criteria 8 and 9 compare the whole new file. With the own-pid rule removed, criterion 9's own-pid part failed under nextest and passed under `cargo test` (fact 2). That implementation is gone. The review's changes since (the regular-file check, the read cap, the relative folder, the write error, the `/bin/kill` status) were not run against it.
11. At a2c6928 the scratch tests needed two clippy fixes: `cloned_ref_to_slice_refs` flags `[x.clone()]` compared with a slice, and `zombie_processes` flags a spawned `Child` never waited on (criterion 15 now waits on every child). This file, at `docs/items/item-025-slot-files.md` in the real checkout, passed `cargo nextest run -p orq-adapter-item-files` (with a scratch target folder), so item 023's `real_items_load_and_item_023_declares_item_files_while_old_fixtures_hold_whole` loads it.

## Choices

1. A port with a guard (ADR-004).
   - `Slots::try_take(kind, limit, session_dir)` takes one slot or says none is free. The core never touches files. Item 026's `SlottedAgents` and `SlottedPr` take any `Slots`, so their tests can fake it with values.
   - The result is `Result<Option<SlotGuard>, ToolError>`: `Some` is the slot, `None` means wait (spec-05: "prints one wait line and waits"), `Err` means something a person may need to look at (choice 5). Item 026 decides what it prints for each (Limits).
   - The guard releases on drop. A run holds up to two slots at once (a session slot and a runner slot for `shipcraft pr`, spec-05), and must release each on every path, `?` and early returns included. A drop does that, where an explicit `release(kind)` on the port would need state per kind and a call on every path. `RunLock` has `acquire` and `release` because a run holds one lock for its whole life. A signal ends orq through `std::process::exit` (item 008's watcher), which runs no drop: the text then stays, as spec-05 says for a run that dies.
   - `SlotGuard` is a core type built from the adapter's release closure (`Box<dyn FnOnce() + Send>`), so a core fake can build one too. It is `Send`, not `Sync` (fact 9). Rejected: a `Box<dyn SlotHeld>` trait object (one more trait for one method), and a guard type per adapter (the core could not name it).
   - `SlotKind` tells the adapter which file prefix to use. The core sees only the kind, the index and the path. The limit is a plain `u32` from `QueueLimits` (item 022).
   - `session_dir` is required, not an `Option`. Every `orq run` goes through `run_with_fixes`, which always has the git dir (fact 5). So item 026 can pass it for a session request and for `shipcraft pr` (Limits).
   - Rejected: returning the holders when none is free. `orq status` "takes no lock" (spec-05), so it needs its own read-only port anyway (item 028).
2. Files, and the order of tries.
   - `<F>/session-<k>.lock` and `<F>/runner-<k>.lock`, with `<F>` the queue file's folder `<file>.orq` (item 024), as the slicing row says. One file per slot means one kernel lock per slot, which the kernel frees when its holder dies in any way (item 012 choice 3).
   - Indexes are 1-based: `session-1.lock` is the first. The slicing row's "at or above it" counts from 0, so here it is the same set: index `limit` is used, and `limit + 1` and up never are.
   - `k` goes from 1 to `limit`, in order, and the first free index is taken. Lower indexes fill first, so files above the limit stay unused after the limit is lowered.
   - Indexes above the limit are never opened, read or created. A lowered limit takes effect as the holders above it finish (Limits).
   - Limit 0 returns `None` and touches nothing. Item 024 bounds both limits to 1 or 2. The adapter does not check bounds: a larger limit opens, and may create, one file per index it walks.
3. The holder text.
   - `{"v":1,"pid":<this process's pid>,"session_dir":"<the given session dir>"}` and a newline, as the run lock's `{"v":1,…}` line (item 012 choice 2: `v` changes only for an incompatible line, and readers ignore keys they do not need). A reader accepts extra keys, as the run lock and the journal do (item 012), not as the session file (item 013, exactly 3 keys). Key order is not part of the contract (item 012 Behavior); `serde_json`'s `json!` writes the keys sorted.
   - `pid` names the group to probe (choice 4). `session_dir` names the session file to probe. Both are written for both kinds: a session slot held for `shipcraft pr` has no session running, and a runner slot's session file is simply empty.
   - The text is written right after the lock is taken, at offset 0, after `set_len(0)` (fact 10). A reader reads a text only while it holds the lock itself, so it never reads half a line from a live writer.
   - Release empties the text (`set_len(0)`), then frees the lock, as `release_file` does (item 012 choice 3). So a run that released its slot and still runs is not an orphan: an empty text is free (the slicing row).
   - The `session_dir` given must be absolute UTF-8 with no control character (fact 5), else `try_take` refuses before it touches anything. A relative path would be probed from another process's current folder.
   - A slot path that exists and is not a regular file is refused, never followed: a symbolic link could make `try_take` create or empty a file outside `<F>`, and a FIFO or a device could hang the read or fill memory. The opened file is checked again, and a read takes at most 4097 bytes. A holder line is far shorter.
4. When a slot is free. Index `k` is free exactly when:
   - the kernel lock is free (`try_lock` gives `Ok`), and
   - the text is empty, or the text is a holder line (choice 5) whose group is dead and whose session is not running. "Group dead": the recorded pid is this process's own pid, or `/bin/kill -s 0 -- -<pid>` exits with a code other than 0. "Session not running": `SessionProbe::running(<recorded session_dir>)` is `Ok(None)`.
   Reasons:
   - The group covers `shipcraft pr`: it runs in orq's group (fact 3), so after a SIGKILL to orq alone, `shipcraft pr` and its local CI and review keep the group alive. That holds for both kinds: spec-05 says "Each `shipcraft pr` call holds one session slot and one runner slot". A session probe alone would free that session slot while `shipcraft pr` runs its review session.
   - The session file covers agent sessions: they run in their own group (fact 3), which the recorded pid does not name.
   - The own-pid rule: a pid is not given to a new process while a process group with that id exists (POSIX; recalled, not measured here). So when the recorded pid is this process's pid, the recorded holder's group ended before this process started. Probing it would find this process's own group whenever it leads one (fact 2) and keep the slot taken for the rest of this run. The session probe still runs.
   - The `/bin/kill` status. Exit 0: the group lives. Ended by a signal (no exit code): not judged, since nothing was learned. Any other exit code: dead, as `AgentCli`'s probe (fact 3). That includes EPERM, when another user's process got the pid as a group id: it is not our holder. Exit 1 alone was rejected as the only "dead" code, because Linux's `/bin/kill` codes were not measured (fact 2), and a wrong guess there would keep every orphaned slot taken for good.
   - The group probe runs first. When it finds a live group, the session probe is not called.
   - A pid below 2 is never probed: such a text is not a holder line (choice 5). `/bin/kill -s 0 -- -1` would test every process of the user (item 013).
   - When a slot is judged taken with its kernel lock free, the adapter closes its file without writing, so the orphan's text stays for the next try. It never calls `release_file` there, which would empty the text and free the slot.
5. Fail closed.
   - A text that is not exactly one line orq wrote counts as taken: more than 4096 bytes, not UTF-8, a last byte that is not `\n`, another `\n` or any `\r`, a first byte that is not `{` or a byte before the final `\n` that is not `}` (so no whitespace around the object), not a JSON object, `v` not the integer 1, `pid` not an integer from 2 to 2147483647, or `session_dir` not a string that starts with `/` and holds no control character. A `v` that is an integer above 1 gets its own detail, `written by a newer orq (v <v>)`, as item 012's journal does, so nobody is asked to empty a line a newer orq wrote. So do an open, lock, read or write error, a slot path that is not a regular file, a `/bin/kill` that cannot start or ends by a signal, and a session probe `Err`. Item 013 made the same call for its session file: the case is ambiguous, so a person looks.
   - `try_take` goes on to the next index. When some index is free, it takes it: one edited file must not stop every run of the queue. When none is free and at least one index was not judged, it returns `Err(Failed { what: "slot", detail })` with the first such index's detail. When none is free and all were judged, `Ok(None)`.
   - A write error on the index being taken counts the same: that index is emptied, unlocked and not judged, and the next index is tried.
   - Three checks refuse the call before any index: a folder that is not absolute, a bad session dir, and a folder that cannot be created. They hold for every index alike.
   - Rejected: treating a bad text as free (it could free a slot whose session still runs), and returning `Err` at the first bad index (one bad file would block a free slot behind it).
6. The folder.
   - The folder given to `new` must be absolute, else `try_take` refuses before it touches anything. Exclusion across processes needs every run to name the same `<F>`; a relative folder would resolve against each process's own current folder. `QueueSpec::folder()` is absolute and canonical (item 024).
   - `SlotFiles` creates `<F>` itself, with `create_dir` and mode `0o700` (`DirBuilderExt`): one level, never `create_dir_all`. The queue file's folder exists (item 024 read the file there), so only `<F>` can be missing. A missing parent is an error, never a new tree. The mode keeps other local users from planting texts or links there.
   - An existing `<F>` is used as it is, also when it is a regular file: then each index fails its checks (fact 4), and `try_take` returns that `Err`.
   - The adapter does not check that `<F>` lies outside every project. Item 024 refuses a queue file inside a project or a `<project>.orq` folder, and `<F>` is the file's name plus `.orq`, next to it (Limits).
   - The session dir is never created or written by this item.
7. The adapter (ADR-004).
   - `SlotFiles` lives in `orq-adapter-journal`, beside the run lock it copies (fact 6): the same `try_lock`, the same holder line, the same `release_file` order. No new crate and no new dependency (`serde_json` is there).
   - `SessionProbe` is injected as `Arc<dyn SessionProbe + Send + Sync>`, because an adapter cannot depend on `orq-adapter-agent` (fact 6). Item 026 passes the `AgentCli` it already has (fact 9). Tests pass a fake.
   - The group probe is `/bin/kill -s 0 -- -<pid>` with all three streams `/dev/null`, run by `SlotFiles` itself, as `AgentCli`'s probe does (`unsafe_code` is forbidden, so no `libc::kill`). Tests use real process groups that they start and end.
8. Additive only. The core gains one module and the adapter one module. `RunLock`, `JournalFiles`, `SessionProbe` and every locked test stay as they are.
9. One accepted fail-open case. The recorded pid is orq's own, so it names `shipcraft pr`'s group only when orq leads its process group (facts 2 and 3). Recording `shipcraft pr`'s own group would need a way to rewrite the text after the spawn, which no caller has before item 026 (Limits). The owner accepts that a run whose group another process leads looks free after a SIGKILL to orq alone, while `shipcraft pr` lives on. Every other ambiguous case fails closed (choice 5).

## Behavior

### Types (`orq-core`, pure)

- `SlotKind::name()`: `Session` is `session`, `Runner` is `runner`.
- `SlotGuard::new(kind, index, path, release)` keeps its arguments. `kind()`, `index()` and `path()` return them. `release` is not called by `new` or by the accessors. Dropping the guard calls `release` exactly once. Its `Debug` text starts with `SlotGuard` and names the kind, the index and the path.

### `SlotFiles::try_take(kind, limit, session_dir)` (`orq-adapter-journal`)

`<F>` is the folder given to `SlotFiles::new`. `<k-path>` is `<F>/<kind.name()>-<k>.lock`, shown with `Path::display`. `<pid>` is `std::process::id()`. `NOT` is `not a slot holder orq wrote; empty it once no orq run holds it`.

1. The folder: when `<F>` is not absolute: `Err(Failed { what: "slot", detail: "slot folder <F> is not absolute" })`. Nothing is created or opened.
2. The session dir: when `session_dir` is not absolute, is not UTF-8, or holds a control character: `Err(Failed { what: "slot", detail: "session dir <shown> is not an absolute UTF-8 path without control characters" })`, where `<shown>` is `session_dir.display()` with control characters dropped. Nothing is created or opened.
3. `limit == 0`: `Ok(None)`. Nothing is created or opened.
4. Create `<F>` with `fs::DirBuilder::new().mode(0o700).create(<F>)` (one level). `Ok` or `AlreadyExists`: go on. Any other error: `Err(Failed { what: "slot", detail: "cannot create <F>: <io error>" })`.
5. For `k` from 1 to `limit`, judge `<k-path>`:
   - `fs::symlink_metadata(<k-path>)`. It exists and is not a regular file: not judged, `cannot take <k-path>: not a regular file`. An error other than `NotFound`: not judged, `cannot take <k-path>: <io error>`;
   - open it for read and write, created when missing, never truncated on open. An error: not judged, `cannot take <k-path>: <io error>`;
   - `file.metadata()` of the opened file: not a regular file: not judged, `cannot take <k-path>: not a regular file`; an error: not judged, `cannot take <k-path>: <io error>`;
   - `try_lock()`. `WouldBlock`: taken. Another error: not judged, `cannot take <k-path>: <io error>`;
   - read at most 4097 bytes. An error: not judged, `cannot read <k-path>: <io error>`;
   - an empty text: free;
   - a JSON object line whose `v` is an integer above 1: not judged, `cannot read <k-path>: written by a newer orq (v <v>)`;
   - any other text that is not a holder line (choice 5): not judged, `cannot read <k-path>: ` and `NOT`;
   - the recorded pid is not `<pid>`: run `/bin/kill -s 0 -- -<recorded pid>` with stdin, stdout and stderr `/dev/null`. It cannot start: not judged, `cannot run /bin/kill: <io error>`. Ended by a signal: not judged, `cannot run /bin/kill: <exit status>`. Exit 0: taken. Any other code: go on;
   - `probe.running(Path::new(<recorded session_dir>))`. `Ok(Some(_))`: taken. `Ok(None)`: free. `Err(Failed { what, detail })`: not judged, `cannot probe the session of <k-path>: <what>: <detail>`; any other `Err(e)`: not judged, `cannot probe the session of <k-path>: <e as {:?}>`.
   A slot that is taken or not judged is closed without any write: its text and its length stay as they were. The next `k` is tried.
6. The first free `k` is taken: with its lock still held, `set_len(0)`, then the line `{"v":1,"pid":<pid>,"session_dir":"<session_dir>"}` and `\n` written at offset 0 (fact 10). A write error: `set_len(0)` again (its error ignored), unlock and close the file, count `k` as not judged with `cannot write <k-path>: <io error>`, and go on to `k + 1` in step 5. Otherwise `Ok(Some(SlotGuard::new(kind, k, <k-path>, release)))`, where `release` holds the open file and, when called, runs `set_len(0)` (its error ignored) and then unlocks and closes the file.
7. No `k` was taken: when some `k` was not judged, `Err(Failed { what: "slot", detail: <the first such k's text> })`; else `Ok(None)`.

Each `try_take` opens its own file for each index, so two `SlotFiles` in one process, or two threads, exclude each other as two processes do (item 012 fact 3). One `SlotFiles` may hold several guards at once. `try_take` writes nothing in `session_dir`, never signals a process, and never removes a file. `SlotFiles::folder()` returns `<F>`.

### Limits and open points for later items (not tested here)

- The fail-open case of choice 9. The group probe sees `shipcraft pr` only when orq leads its process group (facts 2 and 3). Children of `orq queue` do (spec-05), and so does a run that is the first command of an interactive shell's job. A run started by a script without job control, or as a later command of a pipeline (`… | orq run …`), does not: after a SIGKILL to that orq alone, its runner slot and session slot look free while `shipcraft pr` lives on. Recording `shipcraft pr`'s own group would need a way to rewrite the text after the spawn (for example a new `SlotGuard` constructor with a second closure `record(pgid)`, or a new port method with a default body) and a holder line with a new key that readers must probe. Such a line needs `"v":2` (item 012 choice 2), since a v1 reader ignores extra keys. This item's reader then gives `written by a newer orq (v 2)`: not judged, which fails closed. Open for item 026: do that, or document that `--queue` runs start from `orq queue` or a shell.
- `Err` or `None` can depend on what other runs hold at that moment. With limit 2, a bad text in slot 1 gives `Err` while another run holds slot 2, and `Some(2)` once that run releases it. Open for item 026: treat `Err` as a wait, like `None`, and print its detail once per distinct text, as spec-05 does for the queue file's notice, never ending the run on it.
- Item 026 must pass a session dir for every take. Every `orq run` has it (fact 5). `SessionRequest::session_dir()` is an `Option` and `ShipcraftPr::pr` carries none, so `SlottedAgents` and `SlottedPr` get the run's git dir when they are built, or refuse a request without one.
- Pid reuse: after a holder's group ends, another program may get its pid as a new group id, and the slot looks taken until that program ends. This fails closed, but it can last as long as that program does: a person's shell job, a terminal, or a daemon that `shipcraft pr`'s local CI left in orq's group. `try_take` gives `Ok(None)` and the wait line names no holder, so item 028's status view must show each slot's holder text and probe result. The remedy is to empty the file once no orq run holds it. A stale text naming a git dir whose session file now names another live session (a later run in the same worktree, holding another slot) counts that session twice for the same time. Also closed, also temporary.
- A zombie holder. On macOS a group that holds only an unreaped leader probes dead (fact 2). That is right, since a zombie runs nothing. On Linux it was not measured: a zombie may probe live until it is reaped, which fails closed for a short time when the parent is `orq queue` or a shell. A container whose PID 1 does not reap orphans keeps them as zombies (item 008).
- A SIGKILL between an agent session's spawn and its session file's rename leaves the session unseen (item 013's Limits). A SIGKILL between `try_lock` and the holder line's write leaves an empty text: the slot is free, which is right, since the run had not started anything yet. A SIGKILL in the middle of that write can leave half a line: it is "not judged", and a person empties it.
- A lowered limit does not see holders above it. With `sessions` lowered from 2 to 1 while only slot 2 is held, the next run takes slot 1 at once, so two sessions run under a limit of 1 until slot 2's holder ends. This fails open, for the length of the sessions already running. Files above the limit stay and are never read again until the limit goes up.
- A person who deletes a held slot file, or swaps a link in between the checks of step 5, can give two holders of one index: the old holder still locks the removed file, and a new run locks a fresh file at the same path. Nothing in this item guards against edits by hand inside `<F>`; the mode `0o700` only keeps other users out.
- `Err` is returned only when no index is free. A run that finds a bad text in slot 1 and takes slot 2 says nothing about slot 1. Item 028's status view may show it.
- `try_take` never waits and prints nothing. The wait line, the poll, and the order "session slot first, then runner slot, never wait while holding one" are item 026's.
- The guard's drop runs on every normal path, a panic's unwinding included, but not on `std::process::exit` (a signal, item 008). Item 026 must drop a slot only after its session or `shipcraft pr` call has ended. It may keep its guards where the signal watcher can drop them before `exit`, as it keeps other run state there (`orq-cli/src/main.rs`); otherwise the text stays, and the probe frees the slot once the recorded group and session are gone (spec-05).
- Nothing checks that `<F>` is outside a project. A project folder named exactly `<queue file>.orq` would receive the slot files.
- `orq status` (item 028) must read the slots without `try_take`, which writes. It needs its own read-only port.
- The live check: none is needed here. The adapter's criteria use real OS locks, real process groups, and a real SIGKILL of a real holder process. No caller exists until item 026, whose live check runs two `orq run --queue` against real slot files.

## Frozen interface

```rust
// orq-core: new module `slots.rs`; `lib.rs` gains `mod slots;` and `pub use slots::*;`
// right after `pub use numbers::*;`.
use std::path::{Path, PathBuf};

/// Which limit a slot counts toward (spec-05).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SlotKind {
    /// An agent session, or a `shipcraft pr` call (spec-05: it holds both kinds).
    Session,
    /// A `shipcraft pr` call.
    Runner,
}
impl SlotKind {
    /// "session" or "runner": the start of the slot file's name.
    pub fn name(self) -> &'static str;
}

/// A slot this process holds. Dropping it runs `release` once. `Send`, not `Sync`.
pub struct SlotGuard { /* private: kind, index, path, release */ }
impl SlotGuard {
    pub fn new(
        kind: SlotKind,
        index: u32,
        path: &Path,
        release: Box<dyn FnOnce() + Send>,
    ) -> SlotGuard;
    pub fn kind(&self) -> SlotKind;
    /// From 1 to the limit the slot was taken under.
    pub fn index(&self) -> u32;
    /// The slot file.
    pub fn path(&self) -> &Path;
}
impl Drop for SlotGuard { /* calls `release` once */ }
impl std::fmt::Debug for SlotGuard { /* "SlotGuard { kind: .., index: .., path: .., .. }" */ }

/// Port: the session and runner slots of one queue file. Never gains a required method.
pub trait Slots {
    /// Tries indexes 1 to `limit` of `kind`, in order, and takes the first free one.
    /// `Ok(None)`: every index is taken. `Err`: the folder is not absolute, the session dir
    /// is not absolute UTF-8 without control characters, the folder cannot be created, or no
    /// index is free and at least one could not be judged. `session_dir`: the git dir whose
    /// session file the holder names.
    fn try_take(
        &self,
        kind: SlotKind,
        limit: u32,
        session_dir: &Path,
    ) -> Result<Option<SlotGuard>, ToolError>;
}

// orq-adapter-journal: new module `slots.rs`; `lib.rs` gains `mod slots;` and
// `pub use slots::SlotFiles;` at its end.
use orq_core::{SessionProbe, SlotGuard, SlotKind, Slots, ToolError};
use std::sync::Arc;

/// The slot files `<folder>/{session,runner}-<k>.lock` (item 025).
pub struct SlotFiles { /* private: folder, probe */ }
impl SlotFiles {
    /// Holds both; touches nothing. `folder`: `QueueSpec::folder()`, absolute (item 024).
    pub fn new(folder: &Path, probe: Arc<dyn SessionProbe + Send + Sync>) -> SlotFiles;
    pub fn folder(&self) -> &Path;
}
impl Slots for SlotFiles { /* Behavior */ }
```

`SlotFiles` is `Send + Sync`. Error values are `ToolError::Failed { what: "slot", detail }` with the details under Behavior. No other crate's interface changes. The PR names ADR-004.

The RED's stubs: `SlotKind`, `SlotGuard` and `Slots` in full (they are types and a trait); `SlotFiles::new` and `folder` in full; `SlotFiles::try_take` returns `Err(ToolError::Failed { what: "slot".into(), detail: "stub".into() })`.

## Acceptance criteria (countable)

### In `orq-core` (`crates/orq-core/tests/slot_types.rs`)

1. The types (a control: it passes before the GREEN, since the stubs hold these types in full). `SlotKind::Session.name()` is `session` and `SlotKind::Runner.name()` is `runner`. A guard built with `SlotGuard::new(SlotKind::Runner, 2, Path::new("/q.toml.orq/runner-2.lock"), release)`, where `release` adds 1 to a shared `Arc<AtomicUsize>`: `kind()` `Runner`, `index()` 2, `path()` that path; the counter is 0 after `new`, the accessors and `format!("{guard:?}")` (which starts with `SlotGuard`); it is 1 after `drop(guard)`.

### In `orq-adapter-journal` (`crates/orq-adapter-journal/tests/slot_files.rs`)

Fixtures:
- `C` is a new folder of the case under `CARGO_TARGET_TMPDIR`, canonicalized and removed at the end. `F` = `C/q.toml.orq`, not created by the test unless a criterion says so. `D` = `C/p/.git` and `R` = `C/w/.git`; neither is created.
- `P` = `std::process::id()`. `text(pid, dir)` = `json!({"v":1,"pid":<pid>,"session_dir":"<dir>"}).to_string()` and `\n`: the text a test writes itself. "A file is `holder(pid, dir)`" means: its bytes start with `{`, end in exactly one `\n` with no other `\n` or `\r`, and parse (`serde_json::from_slice`) to exactly the object `{"v":1,"pid":<pid>,"session_dir":"<dir>"}`. Key order is not part of the contract (item 012 Behavior). "Unchanged" compares the file's whole bytes with the bytes the test or the earlier take wrote.
- `FakeProbe` implements `SessionProbe`. It records each `git_dir` it is called with, and answers a value the test sets (default `Ok(None)`). `S` = `SlotFiles::new(&F, Arc::new(<a FakeProbe>))`. `A` and `B` are two `SlotFiles` on `F`, each with its own `FakeProbe`.
- Results: "is `Ok(None)`" means `matches!(r, Ok(None))`. "is `Err(e)`" means `r.err() == Some(e)`. "returns index k" means `Ok(Some(g))` with `g.index() == k`, and `g` is bound to a named variable and kept. Every guard a criterion takes is held until the criterion drops it, or until the case ends; a guard is never dropped by accident in the middle of a criterion (`SlotGuard` has no `PartialEq`).
- `group()` starts `/bin/sleep 30` with `process_group(0)` and stdin null, and returns the child: its pid is a live group id. `dead_pid()` starts `group()`, ends it with `Child::kill` and `wait`, and polls `/bin/kill -s 0 -- -<pid>` every 50 ms until it fails (5 s deadline), then returns that pid. It assumes that pid is not reused as a group id within the case (a small chance, accepted).
- Cleanup: every child a case starts is held by a guard with `Drop` that calls `Child::kill` and `wait` on its own `Child` only, also on a failure. A case never sends a signal to a raw group id or pid (`/bin/kill -s KILL …`). A `group()` sleep is alone in its group, so ending the child ends the group.
- `fail(detail)` = `ToolError::Failed { what: "slot".into(), detail }`. `NOT` = `not a slot holder orq wrote; empty it once no orq run holds it`.

2. The folder, the session dir and limit 0.
   - `SlotFiles::new(Path::new("q.toml.orq"), <a FakeProbe>).try_take(SlotKind::Session, 1, &D)` is `Err(fail("slot folder q.toml.orq is not absolute"))`, and `Path::new("q.toml.orq")` (relative to the test's current folder) does not exist.
   - `S.try_take(SlotKind::Session, 1, Path::new("p/.git"))` is `Err(fail("session dir p/.git is not an absolute UTF-8 path without control characters"))`.
   - `Path::new("/p/\u{1b}x")` and a non-UTF-8 path (`OsStr::from_bytes(b"/p/\xff")`): `Err(Failed { what: "slot", detail })` with `detail` ending `is not an absolute UTF-8 path without control characters`.
   - `S.try_take(SlotKind::Session, 0, &D)` is `Ok(None)`.
   - After all five calls, `F` does not exist, and no probe was called.
3. The folder.
   - `S.try_take(Session, 1, &D)` with `F` missing creates `F` and returns index 1, and `fs::metadata(&F).permissions().mode() & 0o777` is `0o700` (`std::os::unix::fs::PermissionsExt`).
   - `SlotFiles::new(&C.join("none/q.toml.orq"), <a FakeProbe>).try_take(SlotKind::Session, 1, &D)` is `Err(Failed { what: "slot", detail })` with `detail` starting `cannot create <C>/none/q.toml.orq: `, and `C/none` does not exist.
   - In a second case folder, `F` written as a regular file: `try_take(Session, 1, &D)` is `Err(Failed { what: "slot", detail })` with `detail` starting `cannot take <F>/session-1.lock: `, and `F` is still the same regular file with the same bytes.
4. Order, holder text and kinds. With `S`:
   - `try_take(Session, 2, &D)` returns a guard with `kind()` `Session`, `index()` 1 and `path()` `F/session-1.lock`, whose file is `holder(P, D)`;
   - a second call returns index 2 (`F/session-2.lock`, `holder(P, D)`), and a third is `Ok(None)`;
   - with both held, `try_take(Runner, 1, &D)` returns `kind()` `Runner`, index 1, `F/runner-1.lock`, `holder(P, D)`;
   - `F` then holds exactly `runner-1.lock`, `session-1.lock` and `session-2.lock`, and the probe was never called.
5. The kernel lock excludes other instances. `A` takes `Session` 1. `B.try_take(Session, 1, &R)` is `Ok(None)`, and the bytes of `F/session-1.lock` are unchanged (still `holder(P, D)`, byte for byte as `A` wrote them). A separate `OpenOptions` open of that file gives `Err(TryLockError::WouldBlock)` from `try_lock`. `B.try_take(Session, 2, &R)` returns index 2, whose file is `holder(P, R)`. Neither probe was called.
6. Release empties the text and frees the slot. `A` takes `Session` 1 and 2 under limit 2. `drop` of the first guard: `F/session-1.lock` exists and is empty, `F/session-2.lock` is still `holder(P, D)`. `B.try_take(Session, 2, &R)` returns index 1, whose file is `holder(P, R)`. After all guards are dropped, both files exist and are empty. The probes were never called (an empty text is free without a probe).
7. A lowered limit never reads indexes above it.
   - `A` takes `Session` 1 under limit 2. The test writes `garbage` into `F/session-2.lock`. `B.try_take(Session, 1, &D)` is `Ok(None)`, not `Err`, and `F/session-2.lock` is still `garbage`.
   - `B.try_take(Session, 2, &D)` is `Err(fail("cannot read <F>/session-2.lock: " + NOT))` (slot 1 held, slot 2 not judged), and `F/session-3.lock` does not exist.
   - After `A`'s guard is dropped, `B.try_take(Session, 1, &D)` returns index 1.
8. An orphan whose group lives. `g = group()`. The test creates `F` and writes `text(<g's pid>, R)` into `F/session-1.lock`. With a probe answering `Ok(None)`:
   - `try_take(Session, 1, &D)` is `Ok(None)`; the file's bytes are unchanged; the probe was never called;
   - `try_take(Session, 2, &D)` returns index 2;
   - the test ends `g` with `Child::kill` and `wait` and polls until its group is gone (5 s deadline). Then `try_take(Session, 1, &D)` returns index 1, the probe was called exactly once, with `R`, and the file is `holder(P, D)` (no byte of the old text is left, fact 10).
9. An orphan whose group is dead: the session decides.
   - `F/runner-1.lock` = `text(dead_pid(), R)`. With a probe answering `Ok(Some(LiveSession::new(4242, "x")))`: `try_take(Runner, 1, &D)` is `Ok(None)`, the probe was called exactly once, with `R`, and the bytes are unchanged.
   - The same file with a probe answering `Ok(None)`: `try_take(Runner, 1, &D)` returns index 1, the probe was called once with `R`, and the file is `holder(P, D)`.
   - Own pid: `F/session-1.lock` = `text(P, R)` (this very process, with no guard held), probe `Ok(None)`: `try_take(Session, 1, &D)` returns index 1, and the probe was called once with `R`. (Under `cargo nextest run`, the test process leads its group, fact 2, so this fails without choice 4's own-pid rule.)
   - Extra keys: `F/session-2.lock` = `{"v":1,"pid":<dead pid>,"session_dir":"<R>","item":"x"}` and `\n`, slot 1 held by a guard of this case, probe `Ok(None)`: `try_take(Session, 2, &D)` returns index 2, and the probe was called with `R`.
   - Each bullet of criterion 9 builds its own `FakeProbe` and its own `SlotFiles` on `F`, except the extra-keys bullet, which keeps the own-pid bullet's `SlotFiles` and its index-1 guard. "Called once" and "called with R" count only the calls made to that bullet's probe during that bullet's `try_take`.
10. A probe error does not free a slot. `F/session-1.lock` = `text(dead_pid(), R)`, with a probe answering `Err(ToolError::Failed { what: "session file".into(), detail: "boom".into() })`:
    - `try_take(Session, 1, &D)` is `Err(fail("cannot probe the session of <F>/session-1.lock: session file: boom"))`, and the bytes are unchanged;
    - `try_take(Session, 2, &D)` returns index 2.
11. A text orq did not write, by its shape. For each of these texts in `F/session-1.lock` (each written whole with `fs::write`): `garbage`; `\n` alone; `text(4242, R)` without its newline; `text(4242, R)` followed by a second line `{}\n`; the line followed by `\r\n` instead of `\n`; a space and then `text(4242, R)`; `[1]\n`; 3 bytes `\xff\xfe\n`; 5000 bytes of `a`:
    - `try_take(Session, 1, &D)` is `Err(fail("cannot read <F>/session-1.lock: " + NOT))`, and the bytes are unchanged;
    - `try_take(Session, 2, &D)` returns index 2, whose guard the case drops before the next text.
    The probe is never called.
12. A text orq did not write, by its values. The same two asserts for each of these lines, each followed by `\n`: `{"pid":4242,"session_dir":"<R>"}`; `{"v":0,"pid":4242,"session_dir":"<R>"}`; `{"v":1,"pid":1,"session_dir":"<R>"}`; `{"v":1,"pid":0,"session_dir":"<R>"}`; `{"v":1,"pid":2147483648,"session_dir":"<R>"}`; `{"v":1,"pid":"4242","session_dir":"<R>"}`; `{"v":1,"pid":4242}`; `{"v":1,"pid":4242,"session_dir":"w/.git"}`; `{"v":1,"pid":4242,"session_dir":""}`; `{"v":1,"pid":4242,"session_dir":"/w/\u0007"}` (a JSON escape for BEL). And for `{"v":2,"pid":4242,"session_dir":"<R>"}` and `\n`, the first assert is `Err(fail("cannot read <F>/session-1.lock: written by a newer orq (v 2)"))`, with the second assert the same. The probe is never called.
13. `Err` only when nothing is free, naming the first unjudged index. `F/session-1.lock` = `garbage`; `F/session-2.lock` is a folder (the test creates it):
    - `try_take(Session, 2, &D)` is `Err(fail("cannot read <F>/session-1.lock: " + NOT))`;
    - `try_take(Session, 3, &D)` returns index 3;
    - with index 3's guard held, `try_take(Session, 3, &D)` is still that same `Err` (index 1 first; index 2's `cannot take <F>/session-2.lock: not a regular file` is not the one returned).
14. Two threads. Two threads, each with its own `SlotFiles` on `F`, call `try_take(Session, 1, &D)` once each, after a `Barrier` of 2, and each returns its whole `Result<Option<SlotGuard>, ToolError>` through `join`. The main thread joins both before it drops anything: exactly one result is `Ok(Some(_))` with index 1, the other `Ok(None)`. Then it drops the guard.
15. A holder killed with SIGKILL (fact 1). The test fn first checks the variable `ORQ_SLOT_HOLDER`. When it is set, the same test fn acts as the holder: it builds `SlotFiles::new(<var>/q.toml.orq, <a FakeProbe>)`, takes `Session` 1 with session dir `<var>/p/.git`, keeps the guard, writes `<var>/ready.tmp`, renames it to `<var>/ready`, and sleeps 300 s. It starts no process. Otherwise, in parent mode:
    - the test first takes and drops `Session` 1 under `C/q.toml.orq` itself (so a stub fails at once);
    - it starts `std::env::current_exe()` with `--exact <this test's name> --nocapture`, `ORQ_SLOT_HOLDER=<C>`, all three streams null and `process_group(0)`, and waits for `C/ready`, polling every 50 ms with a 30 s deadline, and failing at once when `holder.try_wait()` shows the holder has exited;
    - it then starts `/bin/sleep 30` itself, with stdin null and `process_group(<holder pid>)`, so the sleep joins the holder's group and is the test's own child;
    - with `S` on `C/q.toml.orq` and a probe answering `Ok(None)`, `try_take(Session, 1, &D)` is `Ok(None)` (the kernel lock is held);
    - after `Child::kill` and `wait` on the holder, `try_take(Session, 1, &D)` is still `Ok(None)` (the sleep keeps the group), the file is `holder(<holder pid>, C/p/.git)`, and the probe was never called;
    - after `Child::kill` and `wait` on the sleep, and polling until `/bin/kill -s 0 -- -<holder pid>` fails (5 s deadline), `try_take(Session, 1, &D)` returns index 1; the probe was called exactly once, with `C/p/.git` (the holder's recorded dir, which is also `D`).
    The case's cleanup guards end the holder and the sleep with `Child::kill` and `wait` on every path, a failure included, and never signal a group id.
16. A slot path that is not a regular file is never followed. The test creates `F`.
    - `F/session-1.lock` is a symbolic link (`std::os::unix::fs::symlink`) to `C/elsewhere`, which does not exist: `try_take(Session, 1, &D)` is `Err(fail("cannot take <F>/session-1.lock: not a regular file"))`, and `C/elsewhere` does not exist; `try_take(Session, 2, &D)` returns index 2, whose guard the case then drops.
    - The link is replaced by one to `C/e`, an empty regular file the test creates: the same `Err` for limit 1, and `C/e` is still empty; with limit 2 the case returns index 2, and `C/e` is still empty.
    The probe is never called.

### Locked cases the change could affect

None changes, and none is expected to fail:
- `orq-arch`'s `every_crate_follows_the_blueprint` and the other blueprint cases: no crate, layer or dependency changes;
- `crates/orq-adapter-journal/tests/journal_files.rs` (the run lock, criterion 14 of item 012), `journal_fix.rs`, `journal_packs.rs`, `journal_reader.rs`: `JournalFiles` does not change; the new module shares no file with the run lock;
- `crates/orq-adapter-agent/tests/session_file.rs` (`SessionProbe` for `AgentCli`): `SessionProbe` does not change;
- `crates/orq-core/tests/queue_spec.rs`, `crates/orq-adapter-item-files/tests/queue_file.rs` and `queue_file_relative.rs` (item 024): `QueueSpec` and `QueueFile` do not change;
- `crates/orq-adapter-item-files/tests/item_areas.rs`'s `real_items_load_and_item_023_declares_item_files_while_old_fixtures_hold_whole`, which loads every file in `docs/items`: this file loads (fact 11);
- every other locked case: no existing type, function or text changes. `lib.rs` gains two lines in `orq-core` and two in `orq-adapter-journal`.

## Expected size

17 new test cases are planned (one per criterion, two for criterion 9), at most 23, and no changed case. One of them (criterion 1) is a control that passes before the GREEN. Budget per criterion:
- criterion 1: 1 case (control);
- criteria 2, 3, 4, 5, 6 and 7: 1 each, at most 2 each when split (at most 12);
- criteria 8, 10 and 14: 1 each (3);
- criterion 9: at most 2 (2);
- criteria 11 and 12: 1 each (2);
- criteria 13, 15 and 16: 1 each (3).

That is at most 23 cases, within the 30 this item allows. If the RED cannot cover a criterion within its budget, it stops before `shipcraft red` and reports.
