# Item 067: the write set in spec-04, and orq's `git status` read never writes the index (0.2 Flow)

Area: git, write-set

Fixes release: shipcraft-orchestrator-v0.1.0

The follow-up of spec-06 point 3, and a fix of shipped behavior. spec-06 point 3 says spec-04 holds one list of everything orq writes, orq writes nothing outside it, and its criterion 10 asks for a snapshot before and after each binary case of spec-06 that shows no write outside the list. Three audits of HEAD checked every write site against point 3's starting list: orq's own file writes, the git and other commands orq runs, and the binary cases under a before/after snapshot. This item does three things. It writes the list into spec-04, with each entry citing the item that made it. It adds the snapshot as one shared test fixture and wraps the repository-backed spec-06 binary cases with it. And it fixes the one breach the snapshot finds at HEAD that is small enough for this item: orq's `git status` read lets git refresh and rewrite the index. During `orq run --worktree` that index is the main checkout's, which orq does not otherwise touch, and in the main lane the read behind the dirty-tree refusal rewrites it. Every other breach the audits found is named under Limits and goes to later items.

Status: draft by Claude for the RED. Victor accepted every recommended default of the environment contract on 2026-12-09 (spec-06), delegated the delivery of the 0.2 items autonomously (item 049's Status), and on 2026-12-11 said to go on autonomously with everything. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the item is a behavior change with `shipcraft red --fix`, not the mechanical lane. The snapshot finds a write at HEAD that point 3 forbids (fact 2), and the fix changes what orq does. A list and a snapshot that only described today's writes would have changed no behavior, but they would have listed the main checkout's index under `--worktree`, a write that lands where it should not.
- choice 2: the fix is the `git status` read only: `changed_paths` runs git with `GIT_OPTIONAL_LOCKS=0` in its environment, through `run_with`'s `extra` (the form measured; the argv does not change), so git never takes the index lock for this read. No other git call changes: a locked case pins the environment of other calls (fact 5), and the conflict read after `git apply --3way` stays as it is (L8).
- choice 3: every other breach the audits found (a write a symlink can redirect with no check before it, or a write no list entry can hold) goes to later items, named under Limits (Audit findings, table). The concrete reason is Choices 3: the safe guard opens the leaf with `O_NOFOLLOW`, which needs a new dependency or per-OS constants; a leaf-only check before the open would fit one guard for B1, but it is finding C's racy pattern and leaves `orq/` itself followed.
- choice 4: spec-04's list names `<main checkout>.orq` and the temporary folders where they resolve: a symlinked `<main checkout>.orq` is followed by spec-06 point 5 (item 060), and that rule, not point 3's refusal, decides that link. The list says so in its own words (Behavior, "spec-04").
- choice 5: what a program orq starts writes on its own (git hooks, filters and credential helpers, git's background maintenance, Shipcraft's own files, the agents' and gh's state, the `--notify` program) is outside orq's bound. The list says it in one entry, and Limits names the parts later items can still bound.
- choice 6: the snapshot is one shared test file, `crates/orq-cli/tests/fixtures/write_set.rs`, and wraps the spawn sites of four locked test files in place, with no change to any `#[test]` body: 13 cases. The other three files of spec-06's binary cases (27 cases that write nothing at HEAD) are wrapped after the merge, in one mechanical commit in its own PR (choice 7).
- choice 7: the size cap. 2 new cases and 13 locked cases changed in place make 15, under the item caps of 24 and 40 as items 038, 039, 040, 065 and 066 count them, changed-in-place cases included (item-065-merge-row.md:20, item-066-pending-evidence.md:371). Wrapping all seven files at once would make 42, above both. The 27 cases of `argv_utf8.rs`, `closed_streams.rs` and `run_file_project.rs` pass at HEAD and after the fix (fact 3), so wrapping them changes no behavior: the mechanical lane, once this item is merged. Precedent: 0193105 (#50) changed three test files that item 031's lock (1a530ff) lists, as a test-only commit with no RED, in its own PR, and merged.
- choice 8: the `Fixes release:` line names `shipcraft-orchestrator-v0.1.0`. `changed_paths` and its `git status` argv come from 8af99b7 (#11; `git blame` on `crates/orq-adapter-git/src/lib.rs` 332 to 343), and the first tag that contains 8af99b7 is `shipcraft-orchestrator-v0.1.0`. That release's main-lane read before the branch already rewrote the index on a refusal (criterion 2). The `--worktree` site came with 6bd71b6 (#24, `crates/orq-core/src/worktree.rs:384`, first in v0.2.0). The line names the first release that shipped the defect, as items 060 and 063 do. No `Reported at:` line: the audits give the date (2026-12-11), not a time of first report.
- choice 9: the GREEN writes the spec-04 section from the exact text under Behavior, in the GREEN commit, beside the fix (the orchestrating session's decision 3). No escape record: no probe found this defect, so `docs/escapes/` does not change.
- choice 10: the area line is `git, write-set`. `git` names the adapter the fix changes; `write-set` names the list and the fixture. Neither is item 066's `pending`.

Open decisions for Victor, raised in the PR (the orchestrating session took them as above):
- (a) choice 4: spec-04's list names the resolved `<main checkout>.orq` and the resolved temporary folders, so point 5's followed link is not a point 3 breach. The other reading (refuse a symlinked `<main checkout>.orq`) reverses item 060.
- (b) choice 5: writes of the programs orq starts are declared outside orq's bound. Point 3 can also be read as "orq bounds them too"; then git's hooks, filters and maintenance need their own item.
- (c) choice 7: the split. Changed-in-place cases count against the caps of 24 and 40, as in items 038 to 066, so 27 cases wait for a mechanical commit in its own PR after the merge, as 0193105 (#50) did for item 031's locked files. Doing all 42 in this RED would exceed both caps.
- (d) the later items under Limits, and their order. The proposed next one refuses a symlink on orq's own write paths (Limits, L1), since a demonstrated write through `run.lock` replaces an outside file's content.

The file is `docs/items/item-067-write-set.md`, so the branch is `item/067-write-set`. Run it with plain `orq run` (or a queue entry without `--draft`): `.shipcraft.toml` sets no `green_start = "beside-red"`. Item 066 merged as be6fa4d and changed only spec-04's `orq pending` line (spec-04:22); main is now 6f5e7bc (release 0.36.0), and this item adds a new section before spec-04's `## Acceptance criteria`, still at spec-04:69 there.

Sources:
- AGENTS.md (the lanes; the `--fix` rule; 40 new cases; locked tests; format and lint), the cap of 24 the items use beside it (items 038 to 040, 065 and 066), `.shipcraft/briefs/red.md` (two cases per rule; controls are fine) and `green.md`.
- spec-06 (environment contract): point 2 ("A refusal before any write leaves nothing", spec-06:41), point 3 and its starting list (spec-06:51-72), point 5's rule for `<project>.orq` (spec-06:93-96), point 6's later item for git, gh and shipcraft (spec-06:112, 129), criterion 10 (spec-06:171).
- spec-04 (the command line; its `## Acceptance criteria` at spec-04:69), spec-05 (the queue folder; the base fetch "changes only remote-tracking refs").
- Items that made the list's entries: 005, 006 (the item branch, the checkout), 009 (`shipcraft pr`, the PR body folder), 012 (the journal, the run lock), 013 (the session file), 017 (worktrees, `git update-ref -d`, the empty `<P>.orq`), 018 (packs), 025, 027 and 030 (the queue folder's files), 031 (the base fetch), 037 (the wrong-test report and the stash, `shipcraft red --redo`), 040 (`shipcraft red --fix`), 045 (codex's folder), 046 and 047 (claude's folder and the sweep), 048 (`shipcraft check`), 049 and 050 (the draft, its readings), 060 (a symlinked `<P>.orq` is followed), 061 (the ref walk).
- Item 061 (an escape item's shape; its Limits: the fetch's reflog under `logs/refs/remotes/origin` "belongs to spec-06 point 3's write-set follow-up", item-061-origin-symlink.md:267), item 065 (cases changed in place counted against the cap, and changed in place under its RED: item-065-merge-row.md:19, 61), 0193105 (#50, a test-only commit to files a closed lock lists), item 064 (a spec fix after the merge as a docs-only commit, item-064-status-held-locks.md:459), items 060 and 063 (the `Fixes release:` rule), item 028's no-write snapshot (`crates/orq-cli/tests/status.rs:21-64`), the model for this fixture.
- The three audits of HEAD 765ffd7 (sweeps A, B and C), run by the orchestrating session on 2026-12-11; their findings are the table under "Audit findings".

Code read at 765ffd7. Main then moved to be6fa4d (item 066) and 6f5e7bc (release 0.36.0), and `git diff --stat 765ffd7 6f5e7bc -- crates docs/specs` touches only the pending files, spec-05 and spec-04:22, none of the code or test files below:
- `crates/orq-adapter-git/src/lib.rs`: `run` and `run_with` 70-82, `run_full` 85-163 (the `GIT_*` strip 126-133), `stdout` 175-186, `changed_paths` 332-356, `changed_since` 359-368, `changed_from` 531-545, `Worktrees` add and remove 611-648, `changed_at` 1138-1140, `lay_over` and its conflict read 1213-1275 (the `git diff --diff-filter=U` read at 1249), the draft removal 1277-1286;
- `crates/orq-core/src/lib.rs`: `VcsRead::changed_paths` 952, the main-lane read before the branch 1454 and its refusal 1455-1467; `crates/orq-core/src/worktree.rs`: the main checkout's read 384;
- `crates/orq-adapter-journal/src/lib.rs`: `Journal::open` 572-582, `RunLock::acquire` 673-683, the wrong-test move 899-911; `crates/orq-adapter-agent/src/lib.rs`: `SessionFile` 550-596, codex's `OutputDir` 756-795, claude's `ClaudeTmp` 802-838, `sweep_stale` 845-870; `crates/orq-adapter-shipcraft/src/lib.rs`: `body_folder` 370-415;
- tests: `crates/orq-cli/tests/fixtures/run_support.rs` (`Case`, `clean_command` 51-68), `run_post_checkout_hook.rs`, `run_interrupt_gate.rs`, `queue_symlinked_refs.rs`, `run_worktree_symlink.rs`, `argv_utf8.rs`, `closed_streams.rs`, `run_file_project.rs`, `crates/orq-adapter-git/tests/git_cli.rs:216-251` (the environment pin) and `remote_base.rs:97-101` (the shim's logged variables).

## Discovery card

- Problem:
  - spec-06 point 3 asks for one list of everything orq writes, in spec-04. No such list exists: the specs and item files name orq's writes in many places, and the audits found writes that no spec names (`session.json`, codex's temporary folder, the sweep of dead claude folders, reflogs, the worktrees' git dirs).
  - orq's `git status` read (`changed_paths`) runs plain `git status`, so git refreshes the index and rewrites it when a file's stat data changed. With `orq run --worktree`, that is the main checkout's `.git/index`, which a person may be using: a `git commit` there at the same moment can fail on `index.lock`. In the main lane, the read behind the refusal before the branch ("the working tree has changes") leaves a rewritten index: a read that writes. (That refusal is not "before any write" in spec-06 point 2's sense at HEAD for other reasons too: the run lock and the journal come first, L12.)
  - Criterion 10 of spec-06 has no test.
- Success signal, with real local git and fake `shipcraft`, `codex` and `claude`:
  - spec-04 has a section "What orq writes" with the list under Behavior, each entry naming its item.
  - With a tracked file whose stat data changed and whose content did not, `orq run <p> 002 --worktree` leaves the main checkout's `.git/index` byte for byte and with the same mtime, and `orq run <p> 002` refused for an untracked file does too.
  - The 13 wrapped spec-06 binary cases and the 2 new cases pass under the snapshot: no write outside the list for the command's lane.
- Out of this item:
  - refusing a write through a symlink on orq's own paths, git's ref and reflog folders, the race between a check and an open (Limits, L1 and L2);
  - git's background maintenance after a commit, the shipcraft adapter's environment (Limits, L3 and L4);
  - wrapping `argv_utf8.rs`, `closed_streams.rs` and `run_file_project.rs` (choice 7; Limits, L6);
  - the notes repository's tables (the orchestrating session updates them after the merge).
- Process:
  - Before the RED: the orchestrating session commits this file and the two spec-06 lines under Behavior, "spec-06", on main (at 6f5e7bc or later, not on another session's branch) as one docs commit, after `cargo test -p orq-adapter-item-files --locked` passes with this file in `docs/items/`.
  - This item is delivered by `orq run`. orq reads the `Fixes release:` line and runs `shipcraft red --fix --fixes-release shipcraft-orchestrator-v0.1.0` (item 040). If the RED session locks the RED itself, it runs that exact command.
  - No stub is needed: the tests run the `orq` binary and call no new product interface (Frozen interface). The RED commit holds the new fixture `crates/orq-cli/tests/fixtures/write_set.rs`, the new test file `crates/orq-cli/tests/run_write_set.rs`, the four wrapped files and the lock, `test: RED for item 067`. Before `shipcraft red`, the RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`. The RED edits no `#[test]` body of the four wrapped files and no other test file; if it cannot, it stops and reports. Locking test files that closed locks already list has precedent: item 065's RED changed eleven cases in six locked files in place (item-065-merge-row.md:19, 61).
  - The GREEN changes `changed_paths` in `crates/orq-adapter-git/src/lib.rs` (Behavior), adds the spec-04 section exactly as written under Behavior, runs `cargo fmt` and clippy, and makes one commit. It changes no other file.
  - After the merge: the orchestrating session wraps the three remaining files in one mechanical commit, in its own PR, as 0193105 (#50) did (Limits, L6).

## Measured for this item

Checked on 2026-12-11 on macOS (Darwin 27.2.0) with git 2.54.0 (Apple Git-157) and the pinned toolchain, in a `git archive` copy of HEAD 765ffd7 under the session's scratch folder with its own target folder, deleted afterwards. The fixed build is that copy with choice 2's change in `changed_paths` (an `extra` of `GIT_OPTIONAL_LOCKS=0` through `run_with`, with the exit check `stdout` does). The prototype fixture is the one Acceptance criteria describe. Nothing ran in the real checkout. No real agent or `gh` ran; the real `shipcraft` ran once, as `shipcraft status`, under the `orq run --dry-run` of fact 8 in the scratch copy (a read).

1. Raw git, in a throwaway repository with a tracked file whose mtime was moved forward: plain `git status --porcelain` rewrote `.git/index` (a new mtime); `GIT_OPTIONAL_LOCKS=0` (and `git --no-optional-locks`) left it unchanged. `git diff --name-only --diff-filter=U -z --` (the conflict read after `git apply --3way`, `crates/orq-adapter-git/src/lib.rs:1249`) rewrote it too, and did not with `GIT_OPTIONAL_LOCKS=0`. `git diff --name-only -z refs/heads/main...HEAD --` (`changed_since`, 359-368) compares commits and did not write it. orq's other git reads (`rev-parse`, `ls-tree`, `diff-tree`, `rev-list`, `cat-file`, `merge-base`, `show-ref`, `for-each-ref`, `symbolic-ref`, `worktree list`) read no working tree.
2. At HEAD, criterion 1's fixture (`orq run <p> 002 --worktree` with `README.md`'s mtime moved 10 s forward, content unchanged) and criterion 2's (`orq run <p> 002` with the same and an untracked `notes.txt`) each changed the main checkout's `.git/index`: a new mtime (here with the same bytes; the reviews' raw git 2.54.0 runs also saw the bytes change, as git stores new stat data). 3 runs of 3 for each. On the fixed build, both left it unchanged in 3 runs of 3, and the refusals and lines were as criteria 1 and 2 say. The read in the `--worktree` lane is the main checkout's (`crates/orq-core/src/worktree.rs:384`, item 017's check that the item file has no changes there); in the main lane it is the read before the branch (`crates/orq-core/src/lib.rs:1454`).
3. With the prototype fixture over all seven files of spec-06's binary cases (40 cases) and the 2 new cases, with cargo's default test threads:
   - on the fixed build: 42 of 42 passed, in 3 runs;
   - on HEAD's adapter: exactly 5 failed, in 5 runs of 5: criteria 1 and 2 (on their index checks), and, under the snapshot, `failing_hook_after_worktree_add_names_what_git_made` (`run_post_checkout_hook.rs`), `worktree_red_signal_leaves_no_commit` (`run_interrupt_gate.rs`) and `symlinked_orq_folder_run_removes_its_worktree_and_branch` (`run_worktree_symlink.rs`), each with exactly one path outside the list: `project with spaces/.git/index`. The other 37 passed, including all 27 cases of `argv_utf8.rs`, `closed_streams.rs` and `run_file_project.rs`.
   - Those three locked cases fail through git's racy-clean refresh: their fixture commits just before orq runs. `symlinked_orq_folder_kept_worktree_is_reused`, whose fixture adds a worktree after the commit, passed at HEAD. They failed in every run here, but the timing is git's; criteria 1 and 2 are the RED's deterministic reason.
4. The writes the snapshot saw on the fixed build, all on the list: the item branch and its reflog, git objects, `.git/worktrees/item-<id>/`, `<P>.orq/item-<id>` and `<P>.orq` itself, `.git/orq/journal.jsonl`, `.git/orq/run.lock`, `.git/orq/session.json`, `HEAD`, `logs/HEAD` and `index` in the main lane, the agent fakes' files in the checkout, the queue folder, and `refs/remotes/origin/main`. The harness-owned names each file passes (Acceptance criteria) were the only other changes.
5. `crates/orq-adapter-git/tests/git_cli.rs:216-251` runs `current_branch` through a fake git that dumps its environment and asserts the only `GIT_` variable is `GIT_CEILING_DIRECTORIES`. So `GIT_OPTIONAL_LOCKS=0` on every call in `run_full` would change a locked case; on `changed_paths` alone it changes none. `remote_base.rs`'s shim logs only `GIT_TERMINAL_PROMPT` and `GIT_CONFIG_*` (97-101), and its cases never reach `changed_paths`. The locked tests that run `git status` themselves (`run_mechanical.rs:517`, `run_interrupt.rs:322` and others) run their own git, not orq's.
6. The full workspace suite on the fixed build, with the prototype fixture wrapping all seven files and the 2 new cases (`cargo test --workspace --locked --no-fail-fast`): 1,072 passed, 0 failed. So no other locked case changes with the fix.
7. Two first prototypes failed, and the fixture's rules below come from them: creating `TMPDIR` and `HOME` folders inside the case folder broke `argv_utf8.rs`'s `non_utf8_queue_file_is_refused_and_starts_nothing`, which lists the case folder's entries (so they go beside it); and every `Case` links `tools/git` to the real git outside the case folder (`run_support.rs`), so a link to an executable regular file is allowed.
8. Sizes after `cargo fmt` in the scratch copy: the fix, 10 lines added and 1 removed in `changed_paths`; the prototype fixture, 340 lines; the two new cases with their setup, 108 lines; the wrapping of the four files of criteria 3 to 6, 83 diff lines in all (33, 16, 21 and 13), and of the three files of L6, 44 (9, 19 and 16). The prototype was not clippy clean (a duplicated `allow` attribute where the fixture and the `mod` line both allow dead code, and a collapsible `if`); the RED runs clippy with `-D warnings` and fixes such lines. `cargo test -p orq-adapter-item-files --locked` passed with this file in `docs/items/`, and `orq run --dry-run` read it as `lane behavior` with `shipcraft red --fix --fixes-release shipcraft-orchestrator-v0.1.0`.
9. Not re-run after the reviews: five fixture rules were added from code reading, after facts 3, 4 and 6 ran the prototype. `<G>/orq/run.lock` and `session.json` are allowed only in the main and draft lanes (a worktree run takes both in W's git dir: `crates/orq-core/src/worktree.rs:450-462`, and `crates/orq-cli/src/main.rs:577-587` runs the item at `run.dir()`, so the session file's git dir is W's too, `crates/orq-adapter-agent/src/lib.rs:428-429`); `prepare` turns git's auto maintenance off in the command's `HOME`; `Snap` removes its side folder on drop; an entry that vanishes during the walk counts as removed; and criterion 4 snapshots after its deadline assert. If one of them fails a control at the RED, the RED stops and reports (Expected size).

## Audit findings

Each write the audits found outside spec-06's starting list, and each write a symlink can redirect, is in one of three buckets. "Listed" entries go into spec-04's list (Behavior). "Fixed here" is choice 2. "Later" goes to the items under Limits.

| Finding | Where at HEAD | Bucket |
|---|---|---|
| `<D>/orq/session.json` and `session.json.tmp` (item 013) | `crates/orq-adapter-agent/src/lib.rs:550-596` | Listed |
| `<G>/orq/items/<id>/wrong-test/green-<k>.json`, moved out of the checkout (item 037) | `crates/orq-adapter-journal/src/lib.rs:899-911` | Listed |
| `<G>/orq/items/<id>/draft/readings-<k>.md` and its part file (item 050) | `crates/orq-adapter-journal/src/lib.rs:960-983` | Listed |
| codex's `orq-codex-<pid>-<nanos>-<n>/` under `TMPDIR` (item 045) | `crates/orq-adapter-agent/src/lib.rs:756-795` | Listed |
| `sweep_stale` removes empty `orq-c*` folders of dead pids (item 047) | `crates/orq-adapter-agent/src/lib.rs:845-870` | Listed |
| the empty `<P>.orq` removed with the last worktree (item 017 choice 7) | `crates/orq-adapter-git/src/lib.rs:644-647`, 1281-1284 | Listed |
| git's bookkeeping: reflogs, objects, `HEAD`, `COMMIT_EDITMSG`, `packed-refs`, `<G>/worktrees/<name>/` | the git calls at `crates/orq-adapter-git/src/lib.rs:399-424`, 611-668, 957-997, 1020-1062 | Listed |
| switching the main checkout to the item branch, and `stash push`'s clean and reset of the checkout | `crates/orq-adapter-git/src/lib.rs:399-401`, 1020-1038 | Listed |
| `git apply --3way` into the checkout (items 049, 050) | `crates/orq-adapter-git/src/lib.rs:1245` | Listed |
| the agent sessions' writes in the checkout they run in | every session start | Listed |
| `shipcraft status` and `shipcraft report --json` (not measured whether they write) | `crates/orq-adapter-shipcraft/src/lib.rs:193-196`, 960-963 | Listed, as programs orq starts |
| hooks, filters, credential helpers, the `--notify` program, gh's and the agents' state | git config; `crates/orq-adapter-notify/src/lib.rs:123-150` | Listed, as programs orq starts (choice 5) |
| `git status` rewrites the index on a read; the main checkout's index under `--worktree` | `crates/orq-adapter-git/src/lib.rs:332-343`; `crates/orq-core/src/worktree.rs:384`; `crates/orq-core/src/lib.rs:1454` | Fixed here |
| B1: `<D>/orq/run.lock` follows a symlinked leaf or `orq/` (a demo replaced an outside file's content, then truncated it) | `crates/orq-adapter-journal/src/lib.rs:673-683`, 656-659 | Later, L1 |
| B2: `<G>/orq/journal.jsonl` follows a symlinked `orq/` (a demo created the journal in an outside folder) | `crates/orq-adapter-journal/src/lib.rs:572-582` | Later, L1 |
| B3: `session.json.tmp`, `<D>/orq` and the emptying `set_len(0)` follow links | `crates/orq-adapter-agent/src/lib.rs:552-561`, 593-596 | Later, L1 |
| B4: the wrong-test move's folders, and its `fs::copy` fallback on EXDEV, follow links | `crates/orq-adapter-journal/src/lib.rs:903-909` | Later, L1 |
| B5: packs' and readings' ancestor folders follow links (the leaf is safe: `create_new`, then a rename) | `crates/orq-adapter-journal/src/lib.rs:776-789`, 964-977 | Later, L1 |
| B6: a symlinked `<file>.orq` passes the queue's folder check; its lock, item lock and slot files land at the target | `crates/orq-cli/src/main.rs:733-741`; `crates/orq-adapter-journal/src/queue_lock.rs:95-151`; `crates/orq-adapter-journal/src/item_locks.rs:170-229`; `crates/orq-adapter-journal/src/slots.rs:237-261` | Later, L1 |
| C: every lstat-then-open site opens without `O_NOFOLLOW`, so a link swapped in between is followed | `crates/orq-adapter-journal/src/queue_lock.rs:110-123`, `item_locks.rs:181-192` and `slots.rs:45-56`; `crates/orq-adapter-agent/src/children.rs:64-75` | Later, L1 |
| git writes through a linked `refs/heads/item` (`switch -c` created the branch outside; `update-ref -d` deleted an outside file), a linked `logs/refs/remotes/origin` (the fetch's reflog appended outside; item 061's open limit), a linked `logs/refs/stash`, and a linked `<G>/worktrees` (measured with raw git) | `crates/orq-adapter-git/src/lib.rs:399-401`, 661-668, 957-997, 1020-1038, 611-635 | Later, L2 |
| every `git commit` can start a detached `git maintenance run --auto` that outlives orq and writes after a signal (spec-06 point 4); the fetch already passes `--no-auto-maintenance` (975) | `crates/orq-adapter-git/src/lib.rs:408-424` | Later, L3 |
| the shipcraft adapter strips no `GIT_*` variable and sets no ceiling; git, gh and shipcraft are found by bare name with the checkout as the working folder | `crates/orq-adapter-shipcraft/src/lib.rs:53-54`, 193, 276, 419, 697, 960, 1041 | Later, L4 (spec-06:112, 129; item 058's known follow-up) |
| B7: a symlinked `<P>.orq` is followed on purpose; the PR body base and codex's base follow a linked `TMPDIR` | `crates/orq-adapter-git/src/lib.rs:700-709`; `crates/orq-adapter-shipcraft/src/lib.rs:370-415`; `crates/orq-adapter-agent/src/lib.rs:762` | Listed, as resolved (choice 4) |

## Choices

1. Behavior lane (Status choice 1).
   - AGENTS.md: "a mechanical change, one that changes no behavior … is committed directly"; "a behavior change takes the cycle". Not writing the index is a change of what orq does, measured at HEAD (fact 2).
   - It fixes shipped behavior, so the RED runs `shipcraft red --fix` with the release (choice 8).
2. The fix is `changed_paths` alone, with `GIT_OPTIONAL_LOCKS=0` (Status choice 2).
   - git's documentation: optional locks are the ones a read takes to refresh the index; with the variable at `0` git skips them. Commands that write the index (`add`, `commit`, `switch`, `stash`, `apply`) take the lock they need and are unaffected.
   - The environment variable keeps the argv as today, so no shim that logs argv changes; it is the form facts 2 and 6 measured, so it is the frozen form. Not on every call through `run_full`: `git_cli.rs:216-251` pins the environment of `current_branch` (fact 5).
   - `changed_at` (`crates/orq-adapter-git/src/lib.rs:1138-1140`) is `self.at(path).changed_paths()`, so the draft's read gets the same fix.
   - The conflict read after `git apply --3way` (1249) also refreshes the index (fact 1), but in the checkout `git apply` has just written, which the list holds (draft lane). It does not change here (Limits, L8).
3. Breaches that stay for later (Status choice 3). B1 to B6 and C share one fix: refuse a symlink on every part below a trusted root and open the leaf with `O_NOFOLLOW`, in the journal, agent and CLI crates. The git-side links need item 061's walk on more paths. The safe guard is the leaf opened with `O_NOFOLLOW`: neither `orq-adapter-journal` nor `orq-adapter-agent` depends on `libc`, and no `custom_flags` is used anywhere in `crates/*/src`, so it needs a new dependency, or per-OS constants that orq-arch's blueprint and a refusal text would have to cover. B1 alone could take a leaf-only check before the open (about 10 lines, as `queue_lock.rs:110-115` does), but that is finding C's racy pattern, and `RunLock::acquire` would still follow a linked `orq/` (`crates/orq-adapter-journal/src/lib.rs:673-683`). None is needed to make criterion 10 pass on the binary cases.
4. The list names resolved paths for `<P>.orq` and the temporary folders (Status choice 4). spec-06 point 5 follows a symlinked `<P>.orq` "to support worktrees on another disk"; point 3's example refusal ("for example through a symlink") cannot also apply to that link. The list holds the target, and the snapshot allows the target's `item-<id>` (`run_worktree_symlink.rs`).
5. Programs orq starts (Status choice 5). orq chooses what it asks git, Shipcraft, gh and the agents to do; what they then write on their own is their contract. The list names that boundary once, so the oracle does not flag a hook's write as orq's, and so a reader knows orq does not sandbox git.
6. The fixture (Status choice 6).
   - One file under `tests/fixtures`, used through `#[path = "fixtures/write_set.rs"] mod write_set;`, as `run_support.rs` is. Not in `run_support.rs`: 54 test files use it, and its `clean_command` also runs the fixtures' setup git (`run_support.rs:51-68`), so a hook there could not tell orq from setup.
   - The snapshot is taken right before orq is spawned and right after it is reaped, at the spawn sites, not in the `#[test]` bodies. A case's own assertions do not change.
   - The oracle is the list: the fixture's allow-list is spec-04's list, entry for entry, per lane (Acceptance criteria). The RED writes it; the GREEN never edits it.
7. The split (Status choice 7). 2 new and 13 changed in place: 15, under the caps of 24 and 40, counted as items 038 to 040, 065 and 066 count. The 27 cases left for the mechanical commit write nothing at HEAD (fact 3), and wrapping them is a test change with no behavior change.
8. Two new cases, one per lane, each its own rule's boundary.
   - Criterion 1 is the defect in the `--worktree` lane, where the snapshot alone would catch it. It also checks `index.lock` is gone.
   - Criterion 2 is the main lane, where the snapshot allows the index (orq switches and commits there), so it checks the index itself: orq's `git status` read never writes the index (this item's rule; spec-06 point 2 for this refusal stays open, L12). Its boundary: the read still reports the real change (`notes.txt`, 1 changed path) and not the stat-only one (`README.md`), so a GREEN that skips the read or mis-reads it fails.
   - Both move a tracked file's mtime forward with content unchanged, so git must refresh. They do not depend on git's racy-clean timing (fact 3).

## Behavior

### The fix (`orq-adapter-git`, `GitCli`, private)

`VcsRead::changed_paths` for `GitCli` (`crates/orq-adapter-git/src/lib.rs:332-356`) runs git with the same argv as today, `status --porcelain=v1 -z --untracked-files=all --no-renames`, and with `GIT_OPTIONAL_LOCKS=0` added to the child's environment after the `GIT_*` strip, through `run_with`'s `extra` (`crates/orq-adapter-git/src/lib.rs:74-82`, applied after 126-133). Its result, its errors (`what: "git status"`, a non-zero exit as `ended(&output)` gives it today) and its parsing do not change. No other method, argv or environment changes.

So:
- `orq run --worktree` never writes the main checkout's index; only git's own writes in the worktree (`<G>/worktrees/item-<id>/index`) and the main checkout's refs and objects that the list holds.
- A main-lane refusal before the branch leaves the index as it was.
- `git status` still reports what changed: a file whose stat data changed and whose content did not is not listed.

### spec-06 (in the docs commit before the RED)

By the orchestrating session, in the commit that adds this file, as item 061 did. Nothing else in spec-06 changes.

1. spec-06:72, the line that starts `Enforced by: no E-item adds the list to spec-04.`, becomes:

```text
Enforced by: item 067 adds the list to spec-04 with the snapshot of criterion 10, and stops orq's `git status` read from writing the index. A write through a symlink is refused before it happens only on some of the list's paths (spec-04's list says which); item 067's Limits name the later items for the others. The two breaches are fixed by item 061 (E7) and item 058 (E4).
```

2. spec-06:171, criterion 10: `(follow-up item)` at its end becomes `(item 067; the three files that write nothing are wrapped after it, item 067's Limits L6)`.

### spec-04 (in the GREEN commit)

The GREEN adds this section to `docs/specs/spec-04-cli.md`, exactly as below (the lines inside the outer four-backtick fence, without the fences), as the last section of `## Behavior`: right before the line `## Acceptance criteria`, with one blank line before and after it. Nothing else in spec-04 changes.

````markdown
### What orq writes (spec-06 point 3, item 067)

orq writes only what this list names. `<P>` is the main checkout and `<G>` its git common dir. `<W>` is the checkout the item runs in: `<P>`, or `<P>.orq/item-<id>` with `--worktree`. `<D>` is `<W>`'s own git dir. `<Q>` is a queue file. Each entry names the item that made it.

- In `<W>`: what the agent sessions write (items 005 and 006); what `shipcraft red` (with `--redo` and `--fix`), `shipcraft check` and `shipcraft pr` write (items 006, 009, 037, 040 and 048); what git writes when orq switches `<P>` to the item branch, adds and commits, sets the session's files aside with `git stash push --include-untracked` (which cleans and resets the checkout) and applies them back, and lays a draft over the RED with `git apply --3way` (items 006, 037 and 049). orq moves `orq-wrong-test.json` out of `<W>` when it keeps the report (item 037).
- In `<G>`: the item branch `refs/heads/item/<id>-<slug>` and its reflog; git objects (the commits on it, the stash's, the draft's); deleting the branch with `git update-ref -d` after a run that left no commit there, and `packed-refs` when git rewrites it (items 006 and 017); `refs/stash` and its reflog during a wrong-test repair (item 037).
- In `<D>`: the index, `HEAD`, `ORIG_HEAD`, `COMMIT_EDITMSG`, `AUTO_MERGE` (left by a stash apply that conflicts) and `logs/HEAD`, as git writes them for the steps above (item 006). With `--worktree`, `<D>` is `<G>/worktrees/item-<id>`, and orq writes nothing in `<P>`'s working tree or in its index `<G>/index`. orq's `git status` read takes no optional lock and never writes an index's content; on a split index, git freshens the shared index file's times, which orq puts back once git exits, but not when orq is stopped during the read (item 067).
- orq's own files: `<G>/orq/journal.jsonl` (item 012); under `<G>/orq/items/<id>/`, the packs in `packs/` (item 018), the kept wrong-test reports `wrong-test/green-<k>.json` (item 037) and the draft's readings `draft/readings-<k>.md` (item 050); `<D>/orq/run.lock` (item 012) and `<D>/orq/session.json` with its `session.json.tmp` (item 013).
- Next to the main checkout: the worktree `<P>.orq/item-<id>` and its git dir `<G>/worktrees/item-<id>` (item 017); the draft's worktree `<P>.orq/draft-<id>` and `<G>/worktrees/draft-<id>` (item 050); `<P>.orq` itself, made with the first worktree and removed when the last one leaves it empty (item 017). When `<P>.orq` is a symlink, these are where it points: spec-06 point 5 follows that link (item 060).
- Through `orq queue`: `refs/remotes/origin/main`, its reflog and the objects the fetch brings (item 031). The fetch changes only remote-tracking refs (spec-05).
- Next to a queue file: `<Q>.orq/` with `queue.lock` and `logs/<project>-<id>.log` (item 030), `items/<project>-<id>.lock` (item 027) and the slot files (item 025).
- Temporary folders: each claude session's own `orq-c<pid>-<n>` in the canonical `/tmp` (item 046), and the empty `orq-c<pid>-<n>` folders there of dead pids of the same user, which a claude session start removes (item 047); each codex session's `orq-codex-<pid>-<nanos>-<n>` under the system temporary folder (`TMPDIR`, else the platform's default) (item 045); the PR body folder `orq-pr-body-*` there too (item 009). orq removes its own. A symlinked temporary folder is followed.
- On the remote: the push of the item branch and the PR, through `shipcraft pr` (item 009).
- Programs orq starts write what they write, and orq does not bound it: git's hooks, filters and credential helpers and the background maintenance a commit can start; Shipcraft's own files (`shipcraft status` and `shipcraft report --json` included); gh's and the agents' own state; the `--notify` program (item 020).
- Never: a merge (ADR-009), a move of `main` (spec-05), a write to `<Q>`.
- Not yet enforced everywhere: a write through a symlink on these paths is refused before it happens for the base refs (item 061) and an existing worktree folder (item 017). The queue folder's lock, item-lock, slot and log files refuse a symlinked leaf by a check before the open (items 025, 027 and 030), which a link swapped in between still passes; a pack's or a reading's part file is replaced, never followed (items 018 and 050). The other paths are later items (item 067's Limits).
````

## Limits and open points for later items (not tested here)

- L1, the proposed next item: orq's own files refuse a symlink before the write. Findings B1 to B6 and C of the table: `run.lock`, `journal.jsonl`, `session.json` and its temporary file, the wrong-test move (and its `fs::copy` fallback on EXDEV), the ancestor folders of packs and readings, and the queue folder `<file>.orq` with its lock, item lock, slot and log files. One shared check: no symlink on any part below a trusted root (the git dir as git prints it, the queue file's canonical folder), and the leaf opened with `O_NOFOLLOW`. B1 and B2 were demonstrated by a scratch build of HEAD (sweep A): `RunLock::acquire` replaced an outside file's content through a linked `run.lock`. Who can plant the link: an agent session for the git dirs and `<P>.orq` (subject to its sandbox); only a person or another process for `<file>.orq`, which lies outside every project folder (`crates/orq-adapter-item-files/src/queue_file.rs:152-166`).
- L2: git's writes through linked ref and reflog folders. Measured with raw git (sweep B): a linked `refs/heads/item` let `git switch -c` create the item branch outside and `git update-ref -d` delete an outside file; a linked `logs/refs/remotes/origin` let the base fetch append its reflog outside (item 061's open limit, item-061-origin-symlink.md:267, now measured); a linked `logs/refs/stash` let `git stash push` append outside; a linked `<G>/worktrees` with a linked `refs/heads/item` made `git worktree add -b` exit 128 after it created the branch through the link. A linked `refs/stash` was not measured. The fix extends item 061's walk to these paths before each git step that writes them.
- L3: every `git commit`, `git stash` and `git worktree add` can start git's detached auto maintenance (traced for commit: `git maintenance run --auto --quiet --detach`), which can write after orq got a signal (spec-06 point 4). The fetch already passes `--no-auto-maintenance` (`crates/orq-adapter-git/src/lib.rs:975`). Not measured whether maintenance actually ran in the binary cases. In the tests, the fixture's `prepare` turns it off through `<HOME>/.gitconfig` (orq strips only `GIT_*`, so its git reads that `HOME`), as 0193105 (#50) did for item 031's fixtures after a CI flake: a detached maintenance run writing under `.git` while a case compared snapshots. That also hides orq's own commit-time maintenance from the snapshot, which is this limit's later item.
- L4: the shipcraft adapter passes `GIT_*` variables and sets no ceiling, unlike git's and gh's adapters (`crates/orq-adapter-git/src/lib.rs:126-133`; `crates/orq-adapter-github/src/lib.rs:66-114`), so an inherited `GIT_DIR` or `GIT_INDEX_FILE` reaches Shipcraft's git. The bare-name lookup of git, gh and shipcraft from the checkout is spec-06 point 6's known later item (spec-06:112, 129).
- L5: writes of programs orq starts are declared, not bounded (choice 5; open decision (b)).
- L6: `argv_utf8.rs`, `closed_streams.rs` and `run_file_project.rs` (27 cases) are wrapped after the merge, in one mechanical commit in its own PR (as 0193105, #50), with the spawn sites `argv_utf8.rs:59-78`, `closed_streams.rs:110-123` and 131-134, and `run_file_project.rs:82-102`, harness names `["ran"]`, `[]` and `["ran"]`, and `prepare` called at each (they set no `HOME`, and two set no `TMPDIR`). They passed under the prototype at HEAD and on the fixed build (fact 3). Then criterion 10 covers every spec-06 binary case. Criteria 7 and 9 of spec-06 have no binary case (item 058's adapter tests, item 062's core tests) and are not wrapped.
- L7: what a before/after snapshot cannot see:
  - transient writes: `session.json.tmp`, `index.lock`, a temporary folder orq removes, a worktree a run adds and removes (net, only what is left is seen);
  - the canonical `/tmp` (claude's folder) and anything outside the case folder and its `.write-set` side folder; no binary case runs claude or `shipcraft pr`;
  - the fixture fails a case whose fixture holds a symlink that points outside the case folder, except to an executable file (`tools/git`), so no write through a link escapes the walk unseen.
  A write log (a git shim plus a file tracer) would see transient writes; on macOS a tracer needs root. Not in this item.
- L8: the conflict read after `git apply --3way` (`crates/orq-adapter-git/src/lib.rs:1249`) also refreshes the index when it can (fact 1), in the checkout the apply just wrote. It is on the list and does not change here.
- L9: the three wrapped locked cases that fail at HEAD (fact 3) depend on git's racy-clean refresh. If one passes at the RED on another machine, `shipcraft red` locks it as a control, and it still passes after the GREEN. Criteria 1 and 2 fail at HEAD whatever the timing. If one of the three flips between `shipcraft red` and the commit hook's run, the RED stops and reports instead of retrying. The setup commits of each case run before `prepare` with the case's own `HOME`, and in `run_write_set.rs`, `run_post_checkout_hook.rs`, `run_interrupt_gate.rs`, `queue_symlinked_refs.rs` and `run_worktree_symlink.rs` that is `<root>/home`, which `prepare` then fills: a maintenance run detached by a setup commit can still be running when `before` walks, so a rare flake on a `<G>` path outside the list stays possible.
- L10: item 066 (merged as be6fa4d) changed spec-04:22, and release 0.36.0 (6f5e7bc) is main now; this item's section is a new block before spec-04:69, so the two do not overlap.
- L11: spec-04's list is the oracle only for what the snapshot sees, and only where a case writes. No wrapped case writes the stash refs, `packed-refs`, `ORIG_HEAD`, `COMMIT_EDITMSG`, packs, wrong-test reports, draft readings, the fetch's reflog or the `TMPDIR` folders, and no case runs the draft lane; those allowed paths are unexercised (fact 4 lists what the cases do write). The list's remote, `/tmp` and program entries have no case.
- L12: spec-06 point 2 for the main lane's dirty-tree refusal stays open. At HEAD, `orq run` takes the run lock (`crates/orq-core/src/pr/journaled.rs:72-78`, `RunLock::acquire` creates `<D>/orq/run.lock` and empties it on release, `crates/orq-adapter-journal/src/lib.rs:656-659`, 673-683) and opens the journal, which creates `<G>/orq/journal.jsonl` (`crates/orq-core/src/pr/journaled/resumable.rs:61`; `crates/orq-adapter-journal/src/lib.rs:572-582`), before `checkout_in` (resumable.rs:73) reaches the refusal (`crates/orq-core/src/lib.rs:1454-1467`); `run_post_checkout_hook.rs:76-77` already accepts an empty journal after such a refusal. Both files are on the list. Moving the read before them is a later item or an owner decision.
- L13: on a split index (`git update-index --split-index`), git freshens the shared index file's times on any read, `GIT_OPTIONAL_LOCKS=0` or not. orq puts them back after its `git status` read. When a signal stops orq during that read, the signal path exits before the times are put back, so they stay changed; the index content does not change. Found by the PR review (round 2); the spec-04 sentence says so. Putting them back on the signal path is a later item.
- The notes repository's tables (the follow-up of point 3 numbered 067) are updated by the orchestrating session after the merge, outside this repository.
- Live check: none needed. The fix is a local git environment variable, and the cases run the real binary with real git and fake outside programs.

## Frozen interface

Nothing public is added or changed in product code. The tests run the `orq` binary (`env!("CARGO_BIN_EXE_orq")`) and read files; they call no product item.

Frozen values the tests check:
- After `orq run <p> 002 --worktree` and after a main-lane refusal before the branch: `<p>/.git/index` has the same bytes and the same mtime as before the run, and `<p>/.git/index.lock` does not exist.
- The binary's lines, unchanged from today (criterion 1 with no `shipcraft` on `PATH`; criterion 2 the dirty-tree refusal of `crates/orq-core/src/lib.rs:1455-1467`), as Acceptance criteria give them.
- The fixture's interface, for the RED and the later mechanical commit (test code, not product):

```rust
// crates/orq-cli/tests/fixtures/write_set.rs, used as:
// #[allow(dead_code)] #[path = "fixtures/write_set.rs"] mod write_set;
pub struct Snap { /* private */ }
/// Sets TMPDIR and HOME, each only when the command does not set it, to
/// `<root>.write-set/tmp` and `<root>.write-set/home`, creating them; then writes
/// `maintenance.auto = false` and `gc.auto = 0` to `<HOME>/.gitconfig` when that file is missing.
pub fn prepare(cmd: &mut std::process::Command, root: &std::path::Path);
/// The snapshot before the spawn; `harness` lists the names, relative to `root`, that the
/// case's own fakes and test write (`*` within one part, `**` for any depth below).
pub fn before(cmd: &std::process::Command, root: &std::path::Path, harness: &[&str]) -> Snap;
impl Snap {
    /// The snapshot after the reap; removes `<root>.write-set`, then panics with each path
    /// outside the list.
    pub fn after(self);
}
// `Snap` also removes `<root>.write-set` when dropped without `after` (a case that panicked).
```

Not frozen: how the fixture is written inside, so long as it keeps the rules under Acceptance criteria.

## Acceptance criteria (countable)

Criteria 1 to 6 are `#[test]` functions: 1 and 2 are new, with the names given; 3 to 6 are the 13 locked cases of four files, changed in place only at their spawn helpers. Criterion 7 is the fixture the others use. Criterion 8 has no test: the RED writes no test that reads `docs/`. "Fails at the base" marks a case that fails before the GREEN (fact 2 and 3); "control" one that passes before and after.

### The fixture (`crates/orq-cli/tests/fixtures/write_set.rs`)

7. The fixture, as Frozen interface names it, with these rules:
   - The snapshot walks, without following links, every entry under `root` and under `<root>.write-set` when it exists. For each entry it keeps the kind (file, folder, link) and the mode; for a file its bytes and mtime; for a link its target as written. An entry that vanishes between listing its folder and reading it counts as removed, never a panic.
   - A change is an entry added, removed, or different: for a file any of kind, mode, bytes or mtime; for a link its kind or target; for a folder its kind or mode only (a folder's mtime changes with its entries, which are compared themselves).
   - Before the run, every link under `root` must point (its target joined to its folder, `..` resolved without touching the disk) inside `root` or `<root>.write-set`, or to an executable regular file; otherwise `before` panics with `write set: <link> points outside the case folder`.
   - The projects are the folders under `root` that hold a `.git` folder, at the time of `before`. For each project `<P>`, `<G>` is `<P>/.git` and `<O>` is `<P>.orq` as built (the folder's path plus `.orq`).
   - The lane comes from the command's arguments (read lossily): `run` with `--dry-run` is read-only; `run` with `--worktree` is the worktree lane, which also allows the draft lane's `draft-*` paths when `--draft` is given too; `run` with `--draft` alone is the draft lane; another `run` the main lane; `queue` the queue lane; any other command, or none, read-only. The queue file is `queue`'s first argument, or the value of `run`'s `--queue=`; a relative one is joined to the command's working folder.
   - Allowed, in every lane but read-only, for each project, under `<G>`: `objects/**`, `refs/heads/item/**`, `logs/refs/heads/item/**`, `packed-refs`, `refs/stash`, `logs/refs/stash`, `orq/journal.jsonl`, `orq/items/*/packs/**`, `orq/items/*/wrong-test/**`, `orq/items/*/draft/**`; and under the command's `TMPDIR`: `orq-codex-*/**` and `orq-pr-body-*/**`.
   - Allowed in the main and draft lanes (where `<D>` is `<G>`): every entry under `<P>` that is not under `<G>`; and `<G>/index`, `<G>/HEAD`, `<G>/ORIG_HEAD`, `<G>/COMMIT_EDITMSG`, `<G>/logs/HEAD`, `<G>/orq/run.lock`, `<G>/orq/session.json` and `<G>/orq/session.json.tmp`. In the worktree and queue lanes these three are W's, under `<G>/worktrees/item-*/` (fact 9).
   - Allowed in the worktree and queue lanes: `<O>` itself, `<O>/item-*/**`, the same below `<O>`'s resolved path when it resolves (`canonicalize` at `before`), `<G>/worktrees` and `<G>/worktrees/item-*/**`. In the draft lane the same with `draft-*` for `item-*`.
   - Allowed in the queue lane: `<G>/refs/remotes/origin/main` and `<G>/logs/refs/remotes/origin/main`.
   - Allowed whenever there is a queue file `<Q>` and the lane is not read-only: `<Q>.orq/**`. The read-only lane wins (`orq run --dry-run --queue=<f>` writes nothing, `crates/orq-cli/src/main.rs:894`).
   - A folder added or removed is also allowed when it lies on the way to an allowed path (its parts match the first parts of an allowed pattern), so `<G>/orq` and `<G>/logs/refs/heads/item` count with the files below them.
   - Changes to a `harness` name are skipped. Every other change outside the allowed paths is collected, and `after` panics with `write set: orq <args> wrote outside spec-04's list: <paths relative to root>`.
   - So never allowed: `<G>/index` outside the main and draft lanes, `<G>/FETCH_HEAD`, the queue file itself, and in the read-only lane anything at all.

### New cases (`crates/orq-cli/tests/run_write_set.rs`)

A new file. Its `prepare` is `run_post_checkout_hook.rs`'s (15-56) without the `hooks/post-checkout` script: `c.init()`, the five fixture files and `README.md` (`teh word\n`), `git add --all`, `git commit -m init`, the fake `shipcraft` in `<root>/bin` that prints `shipcraft: branch main` and `shipcraft: open locks: none` for `status`, the fake `codex` and `claude` that append their name to `<root>/ran` and exit 97, and `<root>/tmp`. Helpers:
- `touch_later(path)`: opens the file with `OpenOptions::new().write(true)` (no truncate, no create) and sets its mtime to now plus 10 s (`File::set_modified`), content unchanged.
- `index(c) -> (Vec<u8>, SystemTime)`: the bytes and mtime of `<p>/.git/index`.
- `invoke(c, path, args) -> Output`: `c.clean_command(orq, &c.project)` with `PATH` = `path`, `TMPDIR` = `<root>/tmp`, `ORQ_SESSION` removed, `args`; then `write_set::prepare`, `write_set::before(&cmd, &c.root, &[])`, `output()`, `after()`.

1. `worktree_read_leaves_the_main_index_untouched` (the defect, `--worktree` lane). `prepare`; `touch_later(<p>/README.md)`; `before = index(c)`; `out = invoke(c, <root>/tools, ["run", <p>, "002", "--worktree"])` (only git on `PATH`). Exit 1; stderr exactly `orq refused: shipcraft is not installed or not on PATH\nWhy: orq reads the project's state through Shipcraft and could not start it\nNext: install Shipcraft or put it on PATH, then run again\n`; stdout exactly `orq: worktree <w> created for item/002-rounds-and-sha from main\norq: worktree <w> removed and item/002-rounds-and-sha deleted: the run left no commit there; follow the refusal's Next on main, not on item/002-rounds-and-sha, then run orq run <p> 002 --worktree\n`, `<w>` = `<root>/project with spaces.orq/item-002`; `index(c) == before`; `<p>/.git/index.lock` does not exist. Fails at the base (the index's mtime).
2. `main_lane_refusal_before_the_branch_leaves_the_index_untouched` (boundary: the main lane, where the snapshot allows the index; the read still reports the real change). `prepare`; `touch_later(<p>/README.md)`; write `<p>/notes.txt` (`n\n`, untracked); `before = index(c)`; `out = invoke(c, c.child_path(), ["run", <p>, "002"])`. Exit 1; stdout empty; stderr exactly `orq refused: the working tree has changes\nWhy: orq commits every change the RED session leaves, so the tree must be clean before it starts (1 changed path(s), the first notes.txt)\nNext: commit the changes (the item file included) or stash them on main, then run again\n`; `git branch --show-current` is `main`; `<root>/ran` does not exist; `index(c) == before`; no `index.lock`. Fails at the base (the index's mtime).

### Locked cases changed in place (the spawn helpers only)

No `#[test]` body, assertion, fixture step or name changes. Each file gains the `write_set` module and calls `prepare` and `before` right before its spawn and `after` right after its reap. Measured at HEAD (fact 3): 3 of these 13 fail at the base, 10 pass.

3. `run_post_checkout_hook.rs` (item 059, 2 cases): `invoke` (57-80) builds its command into a variable, calls `prepare`, `before(&cmd, &c.root, &["ran"])`, `output()`, `after()`, then its checks as today. `failing_hook_after_worktree_add_names_what_git_made` fails at the base; `failing_hook_after_switch_gives_the_after_branch_next_on_both_lanes` is a control.
4. `run_interrupt_gate.rs` (item 055, 6 cases): `Guard` gains a field `snap: Option<write_set::Snap>`; `Guard::start` (277-295) calls `prepare` and `before(&command, &c.root, &["stdout", "stderr", "release", "*.ready", "*.runs", "*.done", "*.once", "*.count", "*.calls"])` after it adds `--worktree` and before the spawn; `Guard::finish` (329-340) calls `after()` (taking the field) after `try_wait` gives a status and after its deadline assert `orq exit exceeded 3 s` (333), right before `return status`, so the walk never counts against spec-06's 3 s. `Guard`'s `Drop` never calls `after`; the `Snap` drop removes the side folder. `worktree_red_signal_leaves_no_commit` fails at the base; the other five are controls.
5. `queue_symlinked_refs.rs` (item 061, 3 cases): `Fixture::run` (135-141) calls `prepare`, `before(&cmd, &self.c.root, &["git-calls", "calls", "hold/**"])`, `output()`, `after()`; the `orq status` spawn in `held` (248-257) builds its command into a variable and does the same with `&["git-calls", "calls"]`. All three are controls.
6. `run_worktree_symlink.rs` (item 060, 2 cases): `Guard` gains `snap: Option<write_set::Snap>`; `Guard::start` (29-42) calls `prepare` and `before(&cmd, &c.root, &[<name>.stdout, <name>.stderr])` before the spawn; `Guard::finish` (43-58) calls `after()` once the loop breaks with a status (no deadline assert follows the reap there), before it reads the output files. `symlinked_orq_folder_run_removes_its_worktree_and_branch` fails at the base; `symlinked_orq_folder_kept_worktree_is_reused` is a control.

### Docs (no test; the orchestrating session checks it on the PR's head)

8. On the PR's head:
   - `grep -c '^### What orq writes (spec-06 point 3, item 067)$' docs/specs/spec-04-cli.md` prints 1; the section equals, byte for byte, the block under Behavior, "spec-04"; the line after it, past one blank line, is `## Acceptance criteria`;
   - `git diff main -- docs/specs/spec-04-cli.md` adds only those lines;
   - `grep -nE '/Users/|/home/|/private/|/var/folders/' docs/specs/spec-04-cli.md` prints nothing.

   - on the docs commit before the RED: `grep -c '^Enforced by: item 067 adds the list' docs/specs/spec-06-environment-contract.md` prints 1, and `grep -cF "(item 067; the three files that write nothing are wrapped after it, item 067's Limits L6)" docs/specs/spec-06-environment-contract.md` prints 1.

   A mismatch is fixed as a docs commit: on main before the RED, or on main after the merge as a docs-only commit, since the GREEN makes one commit and `orq run` refuses commits after the lock closed (item-064-status-held-locks.md:459); the PR notes it. It changes no locked file.

### Locked cases the change could affect

- `crates/orq-adapter-git/tests/git_cli.rs:216-251`: pins `current_branch`'s environment; `changed_paths` is not called there (fact 5).
- `remote_base.rs`, `remote_base_symlinks.rs`: their shims log argv and four variables; they never reach `changed_paths`.
- Every binary case that reaches `changed_paths` (the `orq run` lanes): the read's result does not change, only whether git writes the index. In the scratch copy, `run_worktree.rs`, `run_mechanical.rs` and the git adapter's tests passed on the fixed build (fact 6).
- `crates/orq-adapter-item-files/tests/item_areas.rs`, `item_card.rs` and `item_shipped_fix.rs` load every `docs/items/*.md`, this file among them: its `Area:` line names valid areas, its `Fixes release:` line a well-formed tag, and its card has `Problem`, `Success signal` and countable criteria.
- `orq-arch`'s blueprint case: no crate and no dependency is added.

Which case is which rule's boundary (red.md's "two cases per rule"):
- "orq's `git status` read never writes the index": criterion 1 (the `--worktree` lane) and criterion 2 (the main lane, with the real change still reported);
- "every write is on the list": criteria 3 to 6, with 3 cases failing at the base and 10 controls, over both lanes, the queue and a symlinked `<P>.orq`.

## Expected size

2 new cases (criteria 1 and 2) and 13 locked cases changed in place (criteria 3 to 6): 15, under the caps of 24 and 40. At RED, 5 fail (criteria 1 and 2, and the three cases fact 3 names) and 10 pass. Budget per criterion:
- criteria 1 and 2: 1 case each in `run_write_set.rs` (2);
- criteria 3 to 6: 2, 6, 3 and 2 cases changed in place (13);
- criteria 7 and 8: no case.

If the RED cannot cover a criterion within that, or a rule fact 9 names fails a control, it stops before `shipcraft red` and reports.

Lines, predicted:
- product code: `changed_paths` only, 11 changed lines measured in the scratch fix (fact 8); at 1.44x, about 16. Far under the 1,000 of the split rule;
- docs: the spec-04 section, 17 lines, in the GREEN commit; 2 changed lines in spec-06, in the docs commit before the RED;
- tests: `fixtures/write_set.rs` about 360 lines after `cargo fmt` (the prototype's 340 plus fact 9's rules), `run_write_set.rs` about 110, and about 85 diff lines in the four wrapped files (fact 8).

About 580 lines in all.
