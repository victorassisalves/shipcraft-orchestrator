# Item 034: A FIFO queue file is refused at once, and a rerun ends an item merged after the lock closed (0.2 Flow)

Area: queue, resume

Status: draft by Claude for the RED. Victor delegated the delivery of the 0.2 items autonomously. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: two small behavior fixes found while delivering items 022 and 024 go in one item and one PR (AGENTS.md: "Small fixes from one request go in one PR").
- choice 2: `QueueFile::read` checks the canonical path's kind with `fs::metadata` before it opens the file. A path that is not a regular file is refused with item 024's "cannot be read" refusal, and nothing opens it. The check on the open handle stays. No `O_NONBLOCK`, no new dependency.
- choice 3: a resumed `orq run` that meets rule (d2) of item 013 (commits after the lock closed) reads HEAD and the branch's PR. When the PR is merged at HEAD with a merge commit, the run ends done, as item 013's merged path does, and item 017 removes the worktree. When a read fails, orq prints one line that says so, then the (d2) refusal. In every other case the (d2) refusal is returned exactly as today.
- choice 4: `resume_at` keeps its signature, results and texts. The rule (d2) test is written once, in a crate-visible helper that `resume_at` and the resume path both call.
- choice 5: only rule (d2) gets the check. The other refusals of `resume_at` (dirty tree, uncommitted lock, commits after the RED commit, no lock, open locks, mechanical locks, not judged) read no PR, as today.
- choice 6: additive only. No public item is added or changed. No locked test changes.
- choice 7: both parts fix shipped behavior. Part (b) is in `shipcraft-orchestrator-v0.2.0` (item 013) and part (a) is in `shipcraft-orchestrator-v0.4.0` (item 024) (fact 11). `shipcraft red` records one release. So the RED runs `shipcraft red --fix --fixes-release shipcraft-orchestrator-v0.2.0` (the older defect), adding `--reported-at <time>` only if the orchestrating session knows when the defect was first reported, and the PR body names v0.4.0 for part (a). The RED runs it and commits itself, since orq's own RED step runs a plain `shipcraft red`.
The file is `docs/items/item-034-queue-fifo-and-merged-resume.md`, so the branch is `item/034-queue-fifo-and-merged-resume`.

From item 024 (the queue file reader; its Behavior step 1: "Not a regular file: `UNREADABLE("<f> is not a regular file")`"; its Limits accepted only a swap between `canonicalize` and `open`), item 013 (resume; rule (d2) and choice 9, the PR merged at HEAD ends the item), item 015 (choice 13, a good fix's commit at HEAD), item 017 (the worktree is removed after the merge), spec-04 (three-line refusals) and spec-05 (the queue will read its file every tick). Items 001 to 025 are on main at 68bed15 (item 025 merged as #34; release 0.4.0 at ce6647e holds items up to 024).

Today two things go wrong. `QueueFile::read` on a FIFO never returns: it opens the file for reading before it checks its kind, and that open waits for a writer. And `orq run <project> <item> --worktree`, run again after the PR was merged outside orq, refuses with "commits after lock … closed" when the branch has a commit after the lock-closing commit. That happened on item 022: a style commit came after the lock closed, the PR was merged with `shipcraft merge` (which checks CI and review at the PR head), and the rerun refused instead of ending the item and removing its worktree.

## Discovery card

- Problem:
  - The queue loop (spec-05; item 030) will read the queue file every 30 s. A FIFO at that path would hang `orq queue` forever, with no refusal and no line, though item 024 says a path that is not a regular file is refused.
  - When an item is finished outside orq (one more commit after the lock closed, then `shipcraft merge`), orq cannot end it. The rerun refuses, keeps the worktree, and its Next line tells the person to move or drop commits that are already merged.
- Success signal:
  - `QueueFile::new().read(<a FIFO>)` returns `orq refused: queue file <f> cannot be read`, `Why: <f> is not a regular file`, `Next: give orq the path of a queue file it can read` within 5 s, with no writer.
  - In a temporary git repository with fake `shipcraft` and `gh`, a branch whose last commit comes after the lock-closing commit, its worktree at `<P>.orq/item-002`, and `gh` answering the PR merged at HEAD: `orq run <P> 002 --worktree` exits 0 with `orq: merged <m>`, `orq: done: item 002` and `orq: worktree <W> removed; item/002-rounds-and-sha stays`, and runs no agent.
  - With `gh` answering the PR open at HEAD, the same run refuses exactly as today.
- Out of this item:
  - `orq queue`, `orq status` and the queue's notices (items 028 and 030);
  - the other refusals of `resume_at`, a merged PR on the mechanical lane, and a PR merged at a head other than HEAD (Limits);
  - a journal row for "done" (item 012 choice 8: the PR stage writes no row);
  - changing item 013's (d2) text, which locked cases pin.
- Process:
  - The RED session writes three new test files: `crates/orq-adapter-item-files/tests/queue_file_fifo.rs`, `crates/orq-core/tests/resume_merged.rs` and `crates/orq-cli/tests/run_resume_merged.rs`. It needs no stub: no public item changes. It runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`, then `shipcraft red --fix --fixes-release shipcraft-orchestrator-v0.2.0` (choice 7), and commits the tests with the lock in one commit.
  - The GREEN changes `crates/orq-adapter-item-files/src/queue_file.rs` (`read_bytes`), `crates/orq-core/src/resume.rs` (the rule (d2) helper, choice 4), `crates/orq-core/src/pr.rs` (the merged-at-HEAD helper, choice 4) and `crates/orq-core/src/pr/journaled/resumable.rs` (`resume`). No `Cargo.toml`, `Cargo.lock` or `architecture/blueprint.toml` change.

## Measured for this item

Checked on 2026-12-07 (UTC) on macOS 27.2 with git 2.54.0 and rustc 1.99.1. Facts 1, 2, 7, 13 and 14 ran in a scratch copy of the tracked files at 7618218 (`git archive`), with its own target folder, built `--offline --locked`, and deleted afterwards. From 7618218 to 68bed15 only item 025's files and the 0.4.0 release changed: `git diff 7618218 68bed15` touches none of `crates/orq-core/src/pr*`, `resume.rs`, `worktree.rs`, `crates/orq-adapter-item-files` or the orq-cli fixtures, and adds only `slot_types.rs` under `crates/orq-core/tests`. A reviewer's scratch copy of 68bed15 with a rough part (b) fix passed every `orq-core` case. Nothing ran in the real checkout but reads. No agent, no real `gh` and no `shipcraft` ran.

1. The FIFO.
   - `read_bytes` (`crates/orq-adapter-item-files/src/queue_file.rs` lines 67 to 93) runs `fs::canonicalize`, then `File::open(&canonical)`, then the handle's metadata and the regular-file check. A read-only open of a FIFO waits until a writer opens it.
   - A scratch test made a FIFO with `/usr/bin/mkfifo` and called `QueueFile::new().read` on a thread. After 3 s it had not returned. Opening the FIFO with `OpenOptions::new().read(true).write(true)` (which does not wait) freed the reader; `read` then returned the "is not a regular file" refusal from the handle check.
   - With `fs::metadata(&canonical)` checked before the open, the same read returned that refusal at once, with `content()` `None`. A link to the FIFO gave the same refusal, naming the link's path as given. Every case of `orq-adapter-item-files` passed with that change.
2. Other special files.
   - Today a Unix socket gives `Why: cannot read <f>: Operation not supported on socket (os error 102)` on macOS (the open fails). With the check before the open it gives `Why: <f> is not a regular file`. The open's error text on Linux, CI's system, is not measured here.
   - `/dev/null` already gives `Why: /dev/null is not a regular file` (its open succeeds, the handle check refuses).
   - A socket path must be shorter than 104 bytes on macOS. A test root under `CARGO_TARGET_TMPDIR` in a worktree can pass that, so no case binds a socket (Limits).
3. Dependencies. `libc` is in `Cargo.lock` only as another crate's dependency. `orq-adapter-item-files` depends on `orq-core` and `toml` only. An `O_NONBLOCK` open needs `libc::O_NONBLOCK` or a per-system number written by hand; std has no such constant.
4. Item 022's branch (read with `git log`): `origin/item/022-queue-planner` ends with `ba0f83f` docs, `337e5f8` the RED, `b952de6` the GREEN, `c91a23e chore(shipcraft): close lock 4442c9777857` (only the lock changed) and `8ee9db0 style: rustfmt and clippy in test files, so the lint check passes again`. Main holds it as `55119ab` (#28), a squash merge with one parent. So HEAD's commit changed no lock, and `git diff refs/heads/main...HEAD` still lists the branch's files. The journal has the RED's and the GREEN's start and end rows for 022, and no other. Item 019's fact 4: in this repository the orchestrating session runs `shipcraft merge`; no recorded fact tells a person's merge from an agent's.
5. Where the refusal fires (read).
   - `resume` (`crates/orq-core/src/pr/journaled/resumable.rs` lines 141 to 261) reads the facts (`changed_paths`, `changed_since`, `status`, `is_committed` for each committed lock path, `changed_by_head`), then decides with `resume_at` (line 207). A refusal returns at once, before the item's lines and before any PR read.
   - `resume_at` (`crates/orq-core/src/resume.rs` lines 131 to 200): behavior lane, rule (a) (an open lock in the dirty list and not committed), rule (b) (a dirty tree), then the branch locks (committed lock paths in HEAD's tree). With no open lock and at least one branch lock, HEAD's commit must change one of them (rule (d), resume at `pr`), or the result is `after_close` (rule (d2)), naming the first branch lock (`branch_locks.first()`).
   - The merged check is item 013 choice 9's, in `PrStage::resume` (`crates/orq-core/src/pr.rs` lines 711 to 760): HEAD, then `Hosting::pull_request(branch)` once; merged at HEAD with a merge commit prints `orq: merged <m>` and `orq: done: item <id>` and returns a `PrDone` whose URL is `safe(pr.url())` (`safe`, line 176: every control character but tab dropped). It runs only after `resume_at` chose `pr`. So rule (d2) wins over a merged PR. There, a failed HEAD read is `Stage::AfterBranch`'s tool refusal, a HEAD that is not a commit id is "HEAD of <branch> is not a commit id", and a failed PR read is the port refusal with `pr_next`'s Next line ("… run shipcraft pr on <branch> again …").
   - Item 015 choice 13 already skips `resume_at` when HEAD is a good fix's commit (lines 185 to 197). It reads HEAD only when a good fix row exists; when HEAD is not that commit, its text is dropped today.
6. The worktree (read, `crates/orq-core/src/worktree.rs` lines 207 to 220 and 457 to 476): on any `Ok` of the run in `W`, step 7 removes `W` when it is on the item's branch at the run's head, and prints `orq: worktree <W> removed; <B> stays`. On a refusal, step 8 prints the kept line. So a done result at HEAD is enough for item 017. The merge commit is never read there.
7. A scratch fix of part (b): in `resume`, when `resume_at` refused and the facts were rule (d2)'s, read `head`, then `pull_request(branch)`; merged at HEAD with a merge commit gave the four lines and `Ok(ItemRun)`; anything else returned the refusal with no line.
   - Every case of `orq-core` and `orq-cli` passed with it, among them the locked cases that reach rule (d2) through a run (the section "Locked cases the change could affect" below).
   - A scratch core case built from the locked `replay_same_head.rs`'s fakes gave, through both `run_resumable` and `run_with_fixes`, exactly the calls `…, changed_by_head, head, pull_request, <the four lines>, journal:release`. On the unchanged code it gave the (d2) refusal.
   - A scratch `orq-cli` case (the setup of criterion 5) printed exactly criterion 5's six lines, exit 0, `W` gone, the branch kept, `gh` called once, `shipcraft` called only with `status`, no agent, and an empty journal. With the open-PR view it printed criterion 6's lines and exit 1. On the unchanged code both exited 1 with the (d2) refusal.
   - That scratch fix printed no line on a failed read. The line of Behavior step 4 came after review; criteria 3 (f) to (h) as written now did not run (Limits).
8. The hosting port: `Hosting::pull_request(branch)` is `gh pr view <branch> --json number,state,headRefOid,mergeCommit,url` (`crates/orq-adapter-github/src/lib.rs` line 242); item 013's merged path already relies on it finding a merged PR.
9. Locked cases that reach rule (d2). A reviewer logged every call of `Refuse::after_close` during `cargo test --workspace --offline --locked` at 68bed15: it fired in exactly these three, and in no orq-cli case.
   - `crates/orq-core/tests/run_resumable.rs` AC 12 (`refused_decisions_start_nothing_and_clean_mechanical_resume_runs_session`), subcase 3: `behavior(0)`, whose `heads` queue is `[R, H, H]` and `lookup` `[open at H]`. It asserts the refusal, an empty progress and `no_phase` (no `run`, `create_branch`, `brief:*`, `red`, `stage_all`, `pr`, `commit:*`, no row). It counts no `head` and no `pull_request`.
   - `crates/orq-core/tests/run_with_fixes.rs` criterion 16 (`resume_after_fix_uses_successful_commit_preserves_dirty_and_open_lock_rules`), subcase 2 (the fix row left open): `heads [F1]`, `lookup [open at H, open at F1]`. It compares the result with a twin run through `run_resumable` and asserts `f.count("head") == old.count("head")`; both make the same new `head` call.
   - `crates/orq-core/tests/resume_decision.rs` `behavior_decision_uses_committed_lock_and_head_in_table_order` and the fixture `resume_contract.rs` call `resume_at` only, whose results do not change.
10. No name is taken: `queue_file_fifo.rs`, `resume_merged.rs` and `run_resume_merged.rs` exist nowhere under `crates`.
11. Releases (read with `git merge-base --is-ancestor` and `git tag --contains`): item 013's merge `9a1cb58` is first in `shipcraft-orchestrator-v0.2.0` (not in v0.1.0). Item 024's merge `00e53f9` is first in `shipcraft-orchestrator-v0.4.0` (release commit `ce6647e`). At 68bed15 the locked cases are 511 (`#[test]` in `crates/*/tests/*.rs`).
12. CI runs on `ubuntu-latest` (`.github/workflows/ci.yml`, read). That `/usr/bin/mkfifo` exists there, as on this Mac, is not measured here (Ubuntu's coreutils install it there). That the runner's user is not root, so that a read-write open of a mode `0o444` file fails there, is not measured here either; on this Mac (not root) it fails.
13. This file loads as an item. At 68bed15, with this file saved as `docs/items/item-034-queue-fifo-and-merged-resume.md` in the checkout (target folder in scratch, deleted afterwards), every case of `orq-adapter-item-files` passed, among them item 023's AC 10, which loads every file in `docs/items` with `ItemFiles::load`. An earlier version of this file, loaded at 7618218, gave id `034`, lane `Behavior`, `Areas` `queue` and `resume`, and a frozen interface that starts with the Frozen interface code block.
14. Criteria 2 to 4, as first drafted (with no line on a failed read and four subcases in criterion 4), ran in the scratch copy at 7618218: with the scratch fix all three passed; on the unchanged code criteria 2 and 3 failed and criterion 4 passed (a control). At 68bed15, in a scratch `git archive` with no product change, criterion 4 as written now (all seven subcases, on the copied prelude of `replay_same_head.rs`) passed, and so did criterion 1's read-only control (a `0o444` `ro.toml` in the `Temp` root reads `Ok` with `projects()[0].path() == Some(t.p("orq"))`). Not run as written now: criteria 3 (f) to (h) with the line of Behavior step 4, and criteria 5 and 6 with the copied `Guard` and the fakes that record before the cwd check.

## Choices

1. One item for both fixes. Each is a few lines of product code and a few cases. AGENTS.md puts small fixes from one request in one PR.
2. (a) Check the kind before the open.
   - `fs::metadata(&canonical)` follows no link (the path is canonical), never opens the file, and never waits. A path that is not a regular file is refused before any open: FIFO, socket, device, folder. The test is `!is_file()`, not "is a FIFO".
   - Item 024's choice 9 still holds for the handle: its kind, size and link count come from the open handle. The kind is now also checked on the path, before the open, so a FIFO is never opened. A file swapped between the two steps is still refused when its open returns. Only a swap in that window to something whose open waits still blocks (Limits). Item 024 accepted that window already; it is now smaller.
   - A socket's refusal changes from "cannot read <f>: <io error>" to "<f> is not a regular file" (fact 2). Both are the "cannot be read" form; the new text is the one item 024's Behavior names.
   - Rejected: `O_NONBLOCK` on the open. It needs `libc` or a hand-written number per system (fact 3), and a non-blocking read of a FIFO would still need the kind check.
   - Rejected: opening read-write. It does not wait on a FIFO, but it fails on a queue file the person can only read, and it opens the FIFO.
3. (b) A merged PR before the (d2) refusal.
   - Rule (d2) exists because Shipcraft's hook judges no commit made after a lock closes, so orq must not open or judge a PR at such a head. A PR that is already merged needs no judgment. orq does not merge here: ADR-009 (as amended on 2026-12-05) keeps the merge a typed action, and automatic merge is a per-project setting no item builds yet. This item only reads that the merge happened, a fact the hosting reports (ADR-001).
   - The check is item 013 choice 9's: the PR merged at HEAD, with a merge commit. A PR merged at another head means the local branch and the PR's head differ: the branch moved after the merge, or the merged head has commits this checkout never fetched (a suggestion or "Update branch" on GitHub, a commit from another clone). orq cannot tell these apart without a fetch, so the refusal stays.
   - It reads HEAD once and the PR once. When item 015's check already read HEAD in this run, that text is used and HEAD is not read again.
   - A failed read is shown, not hidden. A HEAD that cannot be read or is not a commit id, or a PR read that fails, prints one line, `orq: could not check whether the PR of <branch> is merged: <why>`, then returns the (d2) refusal. The (d2) refusal is still true, so it stays the result. Item 013's own refusals for these reads are not used: the PR read's Next line tells the person to run `shipcraft pr` again, which is wrong at a head no hook judged. The line tells the person that a merged PR may not have been seen, and a rerun once `gh` and git work ends the item.
   - No PR, a PR open or closed, merged at another head, or merged with no merge commit yet: the (d2) refusal, unchanged, with no line.
   - The done path prints item 013's lines: the item line, the resume line at `pr`, `orq: merged <m>`, `orq: done: item <id>`. The result's lock is the lock the (d2) refusal names. No row is written.
   - Rejected: resuming at `pr` and letting `PrStage::resume` read HEAD and the PR again. It doubles both reads, and on an open PR it would go on to judge a head Shipcraft's hook never judged.
   - Rejected: reading the PR before `resume_at` on every resume. It adds two port calls to every resumed run and changes the call logs that locked cases compare.
4. One place for each rule.
   - `resume_at` keeps its signature, results and texts; `resume_decision.rs` pins its table.
   - The GREEN adds one crate-visible helper in `resume.rs`, for example `pub(crate) fn after_close_lock(facts: &BranchFacts) -> Option<String>`, which returns the lock rule (d2) names exactly when rule (d2) applies. `resume_at` uses it for its (d2) branch, and the resume path calls the same helper. So rule (d2) is written once. It is `pub(crate)`, so the public interface does not change.
   - The GREEN moves the merged-at-HEAD branch of `PrStage::resume` into one crate-visible helper in `pr.rs` that, given the PR, HEAD and the id, prints `orq: merged <m>` and `orq: done: item <id>` and returns the `PrDone` when the PR is merged at HEAD with a merge commit. Both paths call it, so the URL is `safe(pr.url())` in both.
   - The item and resume lines come from `resume`'s existing step 3, through a private decision value, not a new variant of the public `#[non_exhaustive] ResumeAt`.
   - These names and shapes are the GREEN's; no test calls them.
5. Only rule (d2). It is the case seen. A merged PR with commits after the RED commit and the lock still open (rule (f)), or on the mechanical lane before orq judged the session, is unusual and not measured; those refusals keep their texts and read no PR (criterion 4, Limits).
6. Additive only. The tests call today's public interface. No public item changes.
7. `shipcraft red --fix --fixes-release shipcraft-orchestrator-v0.2.0`, as in the Status. One lock records one release; the older one is recorded, and the PR body names `shipcraft-orchestrator-v0.4.0` for part (a). Two REDs with two locks in the one PR would record both; it is left to the owner (open point below).

## Behavior

### `QueueFile::read` (`orq-adapter-item-files`)

Item 024's Behavior step 1 changes only here. After `canonicalize`, and before the file is opened:
1. `fs::metadata(<the canonical path>)`. A `NotFound` error is `UNREADABLE("<f> does not exist")`, as after `canonicalize`. Any other error is `UNREADABLE("cannot read <f>: <the io error>")`.
2. When it is not a regular file (`!is_file()`): `UNREADABLE("<f> is not a regular file")`, with no open.
3. Then, as today: the open, the handle's metadata, the same regular-file check on the handle, the size and the read.

`<f>` is the path as given, shown as item 024 shows it (`escape_debug` of its display text). Every such refusal is `QueueRefused::new(<refusal>, None)`. Every other step of item 024 is unchanged.

### A resumed `orq run` (`orq-core`)

In the resume path of `run_resumable`, and so of `run_with_fixes` (`orq run`), when no good fix's commit is at HEAD (item 015 choice 13) and `resume_at` refuses, orq checks whether the facts are rule (d2)'s. These are exactly the facts on which `resume_at` returns `after_close`:
- the lane is behavior;
- no open lock is in the dirty list and missing from the committed list (rule (a)), and the working tree has no changed path (rule (b));
- `shipcraft status` lists no open lock;
- at least one branch lock exists (a committed lock path that `is_committed` found in HEAD's tree);
- HEAD's commit (`changed_by_head`) changed none of the branch locks.

When they are not, the refusal is returned as today, with no new call and no line.

When they are, before the refusal:
1. HEAD: the text item 015's check read in this run, if it read one; otherwise orq reads `history.head()` once. When the read fails, or `Sha::parse` refuses the text, go to step 4. No PR is read. When item 015's own HEAD read failed (a good fix row exists), that failure is kept, not returned at once: on rule (d2)'s facts it goes to step 4 with that error and HEAD is not read again; on any other facts the run returns item 015's refusal for it, the same text as today (review round 1).
2. orq reads `hosting.pull_request(<branch>)` once. An `Err`: go to step 4.
3. When it is `Ok(Some(pr))` with `pr.state()` `Merged`, `pr.merge_commit()` `Some(m)` and `pr.head()` equal to HEAD, orq prints, in this order:
   - `orq: item <id>: <title>`
   - `orq: resuming item <id> at pr on <branch>`
   - `orq: merged <m>`
   - `orq: done: item <id>`

   and returns `Ok(ItemRun::new(<the item>, <branch>, Some(<L>), pr.number(), <safe(pr.url())>, <HEAD>, m))`, where `<L>` is the lock the (d2) refusal names and `safe` drops every control character but tab. Anything else (`Ok(None)`, a PR open or closed, merged at another head, or merged with no merge commit): the (d2) refusal, unchanged, with no line.
4. A failed read prints exactly one line, `orq: could not check whether the PR of <branch> is merged: <why>`, then returns the (d2) refusal, unchanged. `<why>` has every control character but tab dropped, and is:
   - for `ToolError::Failed { what, detail }`: `<what> failed: <the first line of detail>`;
   - for `ToolError::Missing { program }`: `<program> is not installed or not on PATH`;
   - for `ToolError::Refused(r)`: the first line of `r`'s text;
   - for a HEAD that `Sha::parse` refuses: `HEAD is not a commit id: <the first line of the text>`.

No row is appended on any outcome. The run lock is released as after any end of the run. On these paths no `statuses`, `pull_request_number`, `sleep`, `pr` (`shipcraft pr`), `run` (session) or `commit` call is made.

### `orq run --worktree` (`orq-cli`, unchanged code)

With `--worktree`, the done result above goes through item 017's step 7: `orq: worktree <W> removed; <B> stays` when `W` is on `<B>` at HEAD. The refusal goes through step 8, as today (the kept line).

### Limits and open points for later items (not tested here)

- A swap between `fs::metadata` and the open, to a FIFO or to a link to a device whose open waits (a serial tty on macOS), still blocks the read. Only someone who can write the queue file's folder can do it, and that folder is outside every project (item 024 accepted the same window between `canonicalize` and the open).
- A regular file whose read itself blocks (a procfs or FUSE file, a stalled network mount) passes the kind check and can still block. Out of scope.
- No case binds a Unix socket: its path must be shorter than 104 bytes on macOS (fact 2). The socket's new text follows from Behavior step 2. No case tells `!is_file()` from a FIFO-only test, so the PR review checks that the GREEN tests `!is_file()`.
- `NotFound` from `fs::metadata` (the file removed after `canonicalize`) is not tested; no case can time that window.
- A PR merged at HEAD with no merge commit yet keeps the (d2) refusal. Its Next line then names commits that are already merged; GitHub fills the merge commit within seconds, so the person only runs `orq run` again. Item 013's resume path waits for the merge commit instead; this path does not enter the wait, since the head was never judged.
- A PR merged at a head other than HEAD keeps the (d2) refusal, also when HEAD is behind the merged head (choice 3). Its Next line then names work that is already merged. Reading the merged head's ancestry needs a fetch and is left to a later item.
- Like item 013, neither path checks the PR's base: a PR merged at HEAD into another base would also end the item.
- With `gh` failing, a merged item gets the line of Behavior step 4 and the (d2) refusal; a rerun once `gh` works ends it. Of step 4's forms, only `Failed` and a bad HEAD are tested.
- HEAD is reused from item 015's check when it read one (Behavior step 1). No case pins that: the cases with a good fix row whose commit is not HEAD are not built here.
- With more than one branch lock, `<L>` is the first in `changed_since`'s order, as the (d2) refusal names it. That may not be the lock the first RED opened, which `ItemRun::lock()` documents. Item 013's rule (d) has the same gap.
- The other refusals of `resume_at` read no PR: commits after the RED commit with the lock open (rule (f)), a mechanical branch with commits orq did not judge, mechanical locks, a dirty tree, an uncommitted lock, no lock, open locks. A merged PR there still needs a person.
- If the person's local base branch came to contain HEAD (a merge commit instead of a squash, then a pull), `changed_since` is empty and `resume_at` resumes at `red`: orq would start a new RED session on a merged item. This project squashes (fact 4), so it is not reached here. Not measured; a later item may read the PR before that decision too.
- After a done through this path, the journal still has no row that says done (item 012 choice 8), so `orq report` shows the item as it shows any merged item.
- The PR read is `gh pr view <branch>`. That `gh` finds the merged PR of a branch whose remote branch was deleted by the merge is item 013's assumption (fact 8), not measured here with a real `gh`.
- The live check, by hand, after the GREEN, recorded in the PR: a throwaway clone with no remote, Shipcraft's hooks installed, a behavior item whose branch has a commit after the lock-closing commit, its worktree under `<clone>.orq`, a fake `gh` answering the PR merged at HEAD: `orq run <clone> <item> --worktree` exits 0 with `orq: done` and removes the worktree; and `mkfifo <scratch>/q.toml` read by a scratch program through `QueueFile::read` returns the refusal at once.
- Open point for the owner: the `Area:` line names `queue` and `resume` as the task gave them. Part (a) changes `queue_file.rs`, which item 024 declared under `item-files` too; adding `item-files` would keep this item apart from a concurrent item-files item.

## Frozen interface

```rust
// No public item is added or changed. The tests call these, as they are at 68bed15.

// orq-adapter-item-files
impl QueueFile {
    pub fn new() -> QueueFile;
}
impl orq_core::QueueSource for QueueFile {
    fn read(&self, file: &Path) -> Result<QueueSpec, QueueRefused>;
}

// orq-core
impl QueueRefused {
    pub fn refusal(&self) -> &Refusal;
    pub fn content(&self) -> Option<&[u8]>;
}
pub fn run_resumable(
    project: &str,
    item: &str,
    base: &str,
    timeout: Duration,
    poll: Duration,
    ports: &ResumePorts<'_>,
    progress: &mut dyn FnMut(&str),
) -> Result<ItemRun, Refusal>;
pub fn run_with_fixes(
    project: &str,
    item: &str,
    base: &str,
    timeout: Duration,
    poll: Duration,
    ports: &FixPorts<'_>,
    progress: &mut dyn FnMut(&str),
) -> Result<ItemRun, Refusal>;
impl ItemRun {
    pub fn new(
        item: ItemSpec,
        branch: &str,
        lock: Option<&str>,
        number: u64,
        url: &str,
        head: Sha,
        merge_commit: Sha,
    ) -> ItemRun;
}
/// Unchanged results: still refuses rule (d2) with item 013's text.
pub fn resume_at(
    id: &str,
    base: &str,
    branch: &str,
    facts: &BranchFacts,
) -> Result<ResumeAt, Refusal>;

// orq-cli: `orq run <project> <item> --worktree`, unchanged flags and usage line.
// New progress line (Behavior step 4), on stdout through `progress`:
//   orq: could not check whether the PR of <branch> is merged: <why>
```

The lines and refusals are exactly those under Behavior. Every public item keeps its signature. The RED needs no stub.

Test files, all new. No locked file changes:
- `crates/orq-adapter-item-files/tests/queue_file_fifo.rs` (criterion 1);
- `crates/orq-core/tests/resume_merged.rs` (criteria 2 to 4), copying everything before the first `#[test]` of the locked `crates/orq-core/tests/replay_same_head.rs` (its `Fake`, `JournalFake`, `Probe`, `FixFake`, `behavior`, `mechanical`, `resume`, `fixing`, `no_phase`, `pr`, `sha`, `paths`, `queue`, the `contract` module from `fixtures/resume_contract.rs`, and the constants `B`, `BRANCH`, `LOCK`, `TEST`, `R`, `H`, `M`, `U`), with `#![allow(dead_code)]` at the top;
- `crates/orq-cli/tests/run_resume_merged.rs` (criteria 5 and 6), using the locked `fixtures/run_support.rs`, a copy of the `Guard` of the locked `run_worktree.rs` (with `kill` and `pid_at`), and the fixtures `shipcraft.toml`, `item-002-rounds-and-sha.md`, `brief-red.md`, `brief-green.md`, `lock-open.json`, `lock-closed.json`, `status.txt`, `pr-view-13-merged.json` and `pr-view-13-open-made.json`.

Test safety (items 006 to 024's rules):
- Every folder is under the case's folder in `CARGO_TARGET_TMPDIR`, canonicalized and removed at the end (`Case` in orq-cli; in the adapter test a `Temp` like the locked `queue_file.rs`'s).
- The FIFO test never waits without a deadline (the `bounded` helper below). A thread that sent its message is joined. A thread still blocked after both deadlines is left detached and never waited for; it ends with the test process.
- orq runs as a child in its own process group (`process_group(0)`), through the copied `Guard`: the test waits at most 15 s for it to exit, and on a timeout fails with `orq exit deadline`; the `Guard`'s drop kills the group (`/bin/kill -s KILL -- -<pgid>`).
- The only programs the tests start are orq, git through `c.git_at`, `/bin/kill` and `/usr/bin/mkfifo`. Every fake is a `/bin/sh` script in the case's `bin` that calls only `/bin/*`, `/usr/bin/*` and the case's `git`, and writes only in the case folder. No real `gh`, codex, claude or Shipcraft runs.
- orq runs with `PATH` = the case's `bin` and `tools`, `TMPDIR` the case's `tmp`, stdin null, and the `GH_*` and `GITHUB_*` variables removed.

## Acceptance criteria (countable)

### In `orq-adapter-item-files` (`crates/orq-adapter-item-files/tests/queue_file_fifo.rs`)

`t` is a `Temp` (a canonical root under `CARGO_TARGET_TMPDIR`, removed on drop). `unreadable(f, why)` = `"orq refused: queue file <f> cannot be read\nWhy: <why>\nNext: give orq the path of a queue file it can read"`, where `<f>` is `escape_debug` of the path's `display()` text (the test's paths contain no character it changes).

`bounded(path)` runs `QueueFile::new().read(&path)` on a new thread, which sends a `Result<(String, bool), String>` through a channel: `Ok((refusal text, content().is_none()))` for an `Err`, and `Err(<the Debug text of the value>)` for an unexpected `Ok`. The test waits with `recv_timeout(Duration::from_secs(5))`.
- On a message, it joins the thread and returns the message, and the case asserts it is `Ok(<the expected pair>)`.
- On a timeout, it opens `path` with `OpenOptions::new().read(true).write(true)` (this open never waits on a FIFO), keeps that handle, and waits once more with `recv_timeout(Duration::from_secs(5))`. It drops the handle. It joins the thread only if that second wait received a message; otherwise it drops the `JoinHandle`, leaving the thread detached. Then it fails with `QueueFile::read blocked on a FIFO`.

1. A FIFO is refused without blocking.
   - `t.p("q.toml")` made with `Command::new("/usr/bin/mkfifo").arg(<it>)` (its exit status is success): `bounded(<it>)` is `Ok((unreadable(<t.p("q.toml")>, "<t.p("q.toml")> is not a regular file"), true))`.
   - `t.p("link.toml")`, a symbolic link to `t.p("q.toml")`: `bounded(<it>)` is `Ok((unreadable(<t.p("link.toml")>, "<t.p("link.toml")> is not a regular file"), true))` (the path as given, not the FIFO's).
   - Afterwards `t.p("q.toml")` is still a FIFO (`FileTypeExt::is_fifo`): orq neither removed nor replaced it.
   - A control: `t.write("ro.toml", "[projects.orq]\npath = \"orq\"\n")` (the content of the locked `queue_file.rs` AC 10c, which reads `Ok`), set to mode `0o444` with `PermissionsExt::from_mode`: `QueueFile::new().read(<it>)` is `Ok`, and its first project's path is `t.p("orq")`. The mode goes back to `0o644` before `t` drops. (A read-write open fails here for a user that is not root, fact 12.)

### In `orq-core` (`crates/orq-core/tests/resume_merged.rs`)

`d2(head, lookup)` is `behavior(0)` with: `branches` `[B]`; `dirty` `[[]]`; `committed` `[[LOCK, TEST, "crates/demo/src/green.rs", "README.md"]]`; `head_paths` `["README.md"]`; `status` `[B with no open lock, B with no open lock]`; `heads` `[Ok(head)]`; `lookup` the given list. These are rule (d2)'s facts (the locked `resume_contract.rs` case `after_close`). `D2` = `contract::refusal("after_close", "002", B, LOCK, 0, "")`. "After the facts" means the entries of `f.calls()` after the first `changed_by_head`. `C(why)` = `"orq: could not check whether the PR of item/002-rounds-and-sha is merged: " + why`.

2. Merged at HEAD ends the item. For each entry, `resume(&j, Ok(None))` and `fixing(&j, &FixFake::new(&f))` (each on its own `d2(R, [Ok(Some(pr(PrState::Merged, R, Some(M))))])`):
   - the result is exactly `Ok(ItemRun::new(f.spec.clone(), B, Some(LOCK), 13, U, sha(R), sha(M)))`;
   - the progress is exactly `orq: item 002: A title`, `orq: resuming item 002 at pr on item/002-rounds-and-sha`, `orq: merged <M>`, `orq: done: item 002`;
   - after the facts the calls are exactly `head`, `pull_request`, the four progress lines, `journal:release`;
   - `no_phase(&f, &j)` holds (no session, no `shipcraft pr`, no commit, no row appended), and there is no `statuses`, `pull_request_number` or `sleep` call.
3. Every other answer keeps the (d2) refusal. Through `resume(&j, Ok(None))`, for each of:
   - (a) `d2(R, [Ok(Some(pr(PrState::Open, R, None)))])`;
   - (b) `d2(R, [Ok(Some(pr(PrState::Merged, H, Some(M))))])` (merged at another head);
   - (c) `d2(R, [Ok(Some(pr(PrState::Merged, R, None)))])` (no merge commit yet);
   - (d) `d2(R, [Ok(Some(pr(PrState::Closed, R, None)))])`;
   - (e) `d2(R, [Ok(None)])`;

   the result is exactly `Err(D2)`, the progress is empty, `no_phase(&f, &j)` holds, and after the facts the calls are exactly `head`, `pull_request`, `journal:release`. And for:
   - (f) `d2(R, [Err(ToolError::Failed { what: "gh".into(), detail: "x".into() })])`: the progress is exactly `C("gh failed: x")`, and after the facts the calls are exactly `head`, `pull_request`, that line, `journal:release`;
   - (g) `d2("nope", [Ok(Some(pr(PrState::Merged, R, Some(M))))])` (HEAD is not a commit id): the progress is exactly `C("HEAD is not a commit id: nope")`, and after the facts the calls are exactly `head`, that line, `journal:release` (no `pull_request`);
   - (h) `d2(R, …)` with `heads` `[Err(ToolError::Failed { what: "git rev-parse".into(), detail: "x".into() })]` and the same `lookup` as (g): the progress is exactly `C("git rev-parse failed: x")`, and after the facts the calls are exactly `head`, that line, `journal:release` (no `pull_request`);

   and in each of (f) to (h) the result is exactly `Err(D2)` and `no_phase(&f, &j)` holds.
4. The other refusals read no PR (a control: it passes before the GREEN). Each subcase has `heads` `[Ok(R)]`, `lookup` `[Ok(Some(pr(PrState::Merged, R, Some(M))))]` and `status` twice the branch with the open locks listed.
   - On `behavior(0)` with `branches` `[B]`:
     - dirty `["notes.txt"]`, committed `[]`, open `[]`, head paths `[LOCK]`: `contract::refusal("dirty", "002", B, LOCK, 1, "notes.txt")`;
     - dirty `[LOCK, TEST]`, committed `[]`, open `[LOCK]`, head paths `[LOCK]`: `"uncommitted"`;
     - dirty `[]`, committed `[LOCK, TEST, "crates/demo/src/wip.rs"]`, open `[LOCK]`, head paths `["crates/demo/src/wip.rs"]`: `"after_red"`;
     - dirty `[]`, committed `[TEST]`, open `[]`, head paths `[LOCK]`: `"no_lock"`;
     - dirty `[]`, committed `[LOCK, TEST]`, open `[LOCK, ".shipcraft/locks/aaaaaaaaaaaa.json"]`, head paths `[LOCK]`: `contract::refusal("other", "002", B, &format!("{LOCK}, .shipcraft/locks/aaaaaaaaaaaa.json"), 0, "")` (the open locks joined with `, `, as in the locked `resume_contract.rs`).
   - On `mechanical()` with `branches` `[BRANCH]` (the locked `run_resumable.rs` AC 12 rows 5 and 6):
     - dirty `[]`, committed `["README.md"]`, open `[]`, head paths `[LOCK]`: `contract::refusal("unjudged", "901", BRANCH, LOCK, 0, "")`;
     - dirty `[]`, committed `[LOCK]`, open `[]`, head paths `[LOCK]`: `contract::refusal("mechanical_locks", "901", BRANCH, LOCK, 0, "")`.

   `resume(&j, Ok(None))` returns exactly that refusal, the progress is empty, `no_phase(&f, &j)` holds, and `f.count("pull_request")` and `f.count("head")` are 0.

### In `orq-cli` (`crates/orq-cli/tests/run_resume_merged.rs`)

The setup `setup(c, view)`, on a new `Case`:
- `c.init()`; write `.shipcraft.toml` (fixture `shipcraft.toml`), `docs/items/item-002-rounds-and-sha.md` (fixture), `.shipcraft/briefs/red.md` and `.shipcraft/briefs/green.md` (fixtures) and `.gitignore` (`ignored/\n`); commit `baseline` on `main`.
- `git switch -c item/002-rounds-and-sha`; write `crates/demo/tests/red case.rs` (`RED test\n`) and `.shipcraft/locks/66a3beb6a1da.json` (fixture `lock-open.json`), commit `test: RED for item 002`; write `crates/demo/src/green.rs` (`GREEN code\n`), commit `feat: GREEN`; replace the lock with fixture `lock-closed.json`, commit `chore(shipcraft): close lock 66a3beb6a1da`; write `crates/demo/src/green.rs` (`GREEN code, formatted\n`), commit `style: after the lock closed`; `git switch main`.
- `git worktree add <W> item/002-rounds-and-sha`, `W` = `<case root>/project with spaces.orq/item-002`.
- Fakes in `<case root>/bin`, each `#!/bin/sh`. Each first appends its arguments, one per line, to `<case root>/<name>.calls`, then exits 97 unless `$(pwd -P)` is `W`:
  - `shipcraft`: `status` prints fixture `status.txt`; anything else exits 97;
  - `gh`: exits 97 unless its arguments are exactly `pr view item/002-rounds-and-sha --json number,state,headRefOid,mergeCommit,url`; then appends `view` to `<case root>/gh.views` and prints fixture `<view>` with every `68d2538787714139583150e290eeaac5d4742506` replaced by `git rev-parse HEAD`;
  - `codex` and `claude`: exit 97.
- `mkdir <case root>/tmp`.
- The command is `c.clean_command(<orq>, <P>)` with `PATH` the case's `bin` and `tools`, `TMPDIR` the case's `tmp`, stdin null, the `GH_*` and `GITHUB_*` variables removed, and the arguments `run <P> 002 --worktree`. It runs through the copied `Guard` (`Guard::start(c, cmd, "run").finish()`).

`g` = `git rev-parse item/002-rounds-and-sha` before the run. `M` = `042d9f72856b2055767864d16ee947dea750d7c3`. `TITLE` = `CI and review rounds, tied to the commit SHA (0.1 Pilot)`. `L` = `.shipcraft/locks/66a3beb6a1da.json`.

5. Merged outside orq after the lock closed. `setup(c, "pr-view-13-merged.json")`, then the command:
   - exit 0, empty stderr;
   - stdout is exactly, each with a newline: `orq: worktree <W> reused for item/002-rounds-and-sha`, `orq: item 002: <TITLE>`, `orq: resuming item 002 at pr on item/002-rounds-and-sha`, `orq: merged <M>`, `orq: done: item 002`, `orq: worktree <W> removed; item/002-rounds-and-sha stays`;
   - `W` does not exist; `git worktree list --porcelain` lists one worktree; `git rev-parse item/002-rounds-and-sha` is still `g`;
   - `gh.views` is `view\n`; `shipcraft.calls` has no line `pr`; `codex.calls` and `claude.calls` do not exist; `fs::read(<P>/.git/orq/journal.jsonl)` is `Ok` with no bytes (the journal read creates the file; no row is written).
6. The same branch with the PR still open. `setup(c, "pr-view-13-open-made.json")`, then the command:
   - exit 1;
   - stderr is exactly `orq refused: item/002-rounds-and-sha has commits after lock <L> closed\nWhy: Shipcraft's hook judges no commit made after a lock closes, and orq opens a PR only at the commit that closed the lock\nNext: check git log main..item/002-rounds-and-sha; move the later commits to a new RED and GREEN as AGENTS.md says, or drop them, then run orq run again\n`;
   - stdout is exactly `orq: worktree <W> reused for item/002-rounds-and-sha` and then item 017's kept line, `orq: worktree <W> kept for item/002-rounds-and-sha; run the Next line's commands in <W> (git switch main fails there), then go on with orq run <P> 002 --worktree; to start over, once no orq run or session uses it: git worktree remove <W> && git branch -D item/002-rounds-and-sha (this drops every commit on item/002-rounds-and-sha)`, each with a newline;
   - `W` exists, on `item/002-rounds-and-sha` at `g`; `gh.views` is `view\n` (the PR was read once); `codex.calls` and `claude.calls` do not exist.

### Review round 1 (`crates/orq-core/tests/resume_merged_after_fix.rs`)

7. Item 015's failed HEAD read on rule (d2)'s facts (1 case, 2 subcases). The test copies the fakes of `crates/orq-core/tests/resume_merged.rs` (the prelude of `replay_same_head.rs`) into the new file; it changes no locked file.
   - (a) The facts of criterion 2 (rule (d2): behavior lane, clean tree, no open lock, a branch lock in HEAD's tree that HEAD's commit did not change), plus a journal with a good fix row (a `fix` start and an `ok` end, its commit not HEAD), and `heads` `[Err(ToolError::Failed { what: "git rev-parse".into(), detail: "x".into() })]` (`repeat_head`), `lookup` empty: through `run_with_fixes`, the result is the (d2) refusal, exactly as criterion 3 expects it; the progress holds exactly one line, `orq: could not check whether the PR of <branch> is merged: git rev-parse failed: x`; `head` was called exactly once and `pull_request` never.
   - (b) The same good fix row and the same failing `heads`, on facts that are not rule (d2)'s (the tree is dirty, so `resume_at` refuses with another refusal, or item 015's check is reached and the facts lead elsewhere: the RED picks facts on which today's code returns item 015's own refusal for the failed read, `after.tool(e)`): the result is that refusal, text unchanged from the base commit `68bed15`; no `pull_request` call and no new progress line. This subcase passes before the GREEN (a control).

Which case is which rule's boundary (red.md's "two cases per rule"):
- criterion 1's link is its FIFO's boundary (the path as given is shown, not the target); its read-only file is the control that a regular file still reads with a read-only open;
- criterion 3 is criterion 2's (every PR answer that is not "merged at HEAD with a merge commit", and the failed reads); criterion 4 is the rule's other side (refusals other than (d2) never read the PR), a control;
- criterion 6 is criterion 5's (the same branch, the PR open).

### Locked cases the change could affect

None changes, and none is expected to fail (fact 7 ran them all with a scratch fix; fact 9 lists every case that reaches rule (d2)):
- `crates/orq-core/tests/run_resumable.rs` AC 12, subcase 3: rule (d2) through `run_resumable`. It now makes a `head` call (the fake answers `R`) and a `pull_request` call (the fake answers open at `H`), and still gets the (d2) refusal with an empty progress (both reads succeed, so no line). It counts neither call, and `no_phase` checks `pr` (`shipcraft pr`), not `pull_request`;
- `crates/orq-core/tests/run_with_fixes.rs` criterion 16, subcase 2: rule (d2) through `run_with_fixes`, compared with a twin through `run_resumable`. The fix row is interrupted, so item 015's check reads no HEAD. Both make the same new `head` and `pull_request` calls (`heads [F1]`, the first lookup open at `H`), so the results and `head` counts stay equal;
- `crates/orq-core/tests/resume_decision.rs` (item 013's decision table, `after_close` among it): `resume_at`'s results do not change;
- `crates/orq-core/tests/run_green.rs` AC 8 (`deleted_lock_dirty_commit_and_commit_after_close_are_refused`): the GREEN phase's own post-close check (items 007 and 008), not the resume path; unchanged;
- every other resume case in `run_resumable.rs`, `run_with_fixes.rs`, `replay_same_head.rs`, `run_with_packs.rs` and `run_with_limits.rs`, and in orq-cli `run_resume.rs`, `run_worktree.rs` and `run_fix.rs`: their facts are not rule (d2)'s, so no call is added;
- item 024's `crates/orq-adapter-item-files/tests/queue_file.rs` criterion 15 (a), which reads a folder as `<queues> is not a regular file`: the same text, now from the check before the open; and its other cases read regular files, which the new check passes.

## Expected size

6 new test cases are planned (one per criterion), at most 9, and no changed case; review round 1 adds criterion 7 (1 case), at most 10. Budget per criterion:
- criterion 1: at most 2 (the FIFO with its link, the read-only control);
- criterion 2: at most 2 (`run_resumable`, `run_with_fixes`);
- criterion 3: at most 2;
- criteria 4, 5 and 6: 1 each (3).

That is at most 9, under the item's limit of 12. If the RED cannot cover a criterion within that, it stops before `shipcraft red` and reports. If the item must be split, part (a) (criterion 1) and part (b) (criteria 2 to 6) become two items.
