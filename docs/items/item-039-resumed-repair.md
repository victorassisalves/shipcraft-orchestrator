# Item 039: `orq run` resumes a stopped wrong-test repair and opens the PR after a finished one (0.2 Flow)

Area: run, cli, resume, shipcraft, item-files

The third slice of AGENTS.md's wrong-test repair (items 037 and 038). A restart before the redo commit no longer stops at R1 when the repair RED was stopped by a signal, a crash, or a stop before its session ran. It starts a new repair RED from the report orq kept and the stash orq recorded. That counts as the same repair. A repair that stops after its redo commit records that commit. So once a GREEN closes the lock later (by hand, after W10 or W11), `orq run` opens the PR instead of telling the person to open it by hand. A report that is a directory no longer slips past item 038's step 0, or past the repair's stray check.

Status: draft by Claude for the RED. Victor delegated the delivery of the 0.2 items autonomously. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: this slice takes the task's points 1 to 3 (16 new cases and two locked cases edited, so 18 toward the cap of 24). Point 4 (the `(None, Some(H))` signal Next) is listed for later: its text is pinned exactly. Point 5 (a fix session's report, `shipcraft red --replace`) is listed for later.
- choice 2: a restart before the redo commit resumes the repair only when all of these hold: the journal shows the set-aside ran (a repair RED start row follows the `wrong_test` row); the last repair RED ended `interrupted`, or `failed` with no session; orq finds and reads the kept report; and the GREEN's work is where the journal says. Every other case keeps item 037's R1, with its text.
- choice 3: the kept report is found through item 038's `WrongTestStore::kept_report`, then read through a new default-bodied method, `WrongTestFiles::read_kept`. Both defaults give `Ok(None)`, which keeps R1. `ItemFiles` implements `read_kept` with `read`'s checks.
- choice 4: orq finds the recorded stash by its id anywhere in `git stash list` (item 037 choice 5). So when `refs/stash` no longer names it (a person's entry pushed on top, as item 013's rule (b) Next says to do), the repair resumes as usual. When the id is not in the list at all, orq does not resume: it refuses R1 with item 037's K4 text. A repair whose restore must fail is not started.
- choice 5: the restarted repair prints the set-aside line again, unchanged in form. The signal watcher (item 038) follows it, so a signal during a restarted repair names the stash and the report with no CLI change.
- choice 6: item 038's open decision (d) is kept: a restarted repair is the same repair. Its wording said `repairs_since_red` would count distinct reporting GREENs. This item keeps that rule but puts it in a new pure function, `repaired_reports_since_red`, which W3 now uses. `repairs_since_red` stays as it is, because the locked `wrong_test.rs` pins its result.
- choice 7: the redo commit is recorded in the existing `red_commit` key of the repair RED's end row, when the repair stops after the `orq: red repaired` line. No journal key is added.
- choice 8: two locked cases change in place: the restart at the end of item 038's criterion 16 (`run_repair_gaps.rs`) is removed, and item 037's criterion 17 (`run_repair.rs`) expects W11's new Next. Items 007, 032, 036 and 038 did the same.
- choice 9: the interface is additive: four `PendingRepair` methods, one pure function and one default-bodied port method. No flag, no journal key.
- choice 10: the Area line lists every area the item changes. The task gave `run, cli, resume, shipcraft`; `item-files` is added for `read_kept`.

Open decisions for Victor, raised in the PR:
- (a) choice 4: a stash that left `git stash list` stops the resume. The alternative, a repair that ends at W10, would add a commit to the branch first.
- (b) choice 3: a missing or unreadable kept report keeps R1's locked text. Its Why ("orq does not resume a repair before its redo commit") no longer says why in that case.
- (c) choice 5: the reprinted line says `set aside` though this run pushed nothing.
- (d) two pinned texts are now partly false and kept: item 038's signal Nexts say `in any other state it refuses`, but a clean restart at the RED commit now resumes the repair; and point 4's `(None, Some(H))` Next. Each is pinned exactly by locked cases (Limits). A later item can change them with declared edits. W11's Next is changed here (choice 8), because it would now tell the person something false.
- (e) two locked cases change in place (choice 8). The function of item 038's criterion 16 keeps its name, `signal_in_repair_names_stash_and_report_and_restart_preserves_both`, though it no longer restarts: a rename would change the lock's case name. Criteria 13 and 14 here hold the restart.
- (f) a new refusal, R1 (set aside), for a finished repair whose stash is still listed when the lock closed.
- (g) choice 2: an `interrupted` repair RED is resumed, and so is a `failed` one whose end row has no session (no exit code, no timeout, no session id): no brief, a missing agent, a pack too big, a port error before the session. After W4 to W9, or a session that failed or timed out, the session or Shipcraft said something a person must read, so a restart keeps R1. The alternative, a resume after any stop, would start a new repair RED on every `orq run` after W7 ("that needs a person").
- (h) a resumed repair RED that wrongly runs `git stash pop` takes the top entry. With choice 4 that may be a person's entry, or, in a queue run, another item's (`refs/stash` is shared by every worktree, fact 3). Item 037's step 7 checks only `<S>`. This item lists it in Limits instead of checking every entry, because another run may drop its own entry while this repair runs.

The file is `docs/items/item-039-resumed-repair.md`, so the branch is `item/039-resumed-repair`.

Sources. AGENTS.md (the repair and its stop paths), `.shipcraft/briefs/red.md` ("two cases per rule", passing controls), items 037 and 038 (their Limits list this slice; item 038's open decision (d) fixes the counting rule; its Choice 1 says W11's Next changes with this slice), item 020 (structure), and the code of items 013 (`resume`, and `resume_at`'s refusals as `resumable.rs` calls them), 015 (`last_good_fix`), 022 (the queue's resume rule) and 032 and 038 (the watcher). Code read at d325d70: `crates/orq-core/src/repair.rs`, `crates/orq-core/src/pr/journaled/resumable.rs`, `.../resumable/repairs.rs`, `crates/orq-core/src/pr/journaled.rs`, `crates/orq-core/src/pr.rs`, `crates/orq-core/src/pr/item.rs`, `crates/orq-core/src/lib.rs`, `crates/orq-core/src/journal.rs`, `crates/orq-core/src/queue.rs`, `crates/orq-adapter-item-files/src/lib.rs`, `crates/orq-adapter-journal/src/lib.rs`, `crates/orq-adapter-github/src/lib.rs`, and the watcher in `crates/orq-cli/src/main.rs`. Items 001 to 038 are on main at d325d70 (v0.13.0).

## Discovery card

- Problem:
  - A signal, a crash or a stop during the repair RED leaves the GREEN's work in orq's stash and the report in the item folder. Every restart refuses R1, even with a clean tree at the RED commit. Spec-02 says a new attempt starts.
  - After W10 or W11 the repair commit is on the branch. The person finishes the GREEN by hand, and its commit closes the lock. `orq run` then refuses R1 and says to open the PR by hand: nothing in the journal shows the redo commit.
  - Item 038's step 0 reads a report among the dirty paths only when the path is exactly `orq-wrong-test.json`. A directory of that name shows as `orq-wrong-test.json/<file>` (fact 1). Rule (b) then refuses and tells the person to stash the tree, which hides the report, and the next restart opens the PR.
- Success signal, in a temporary git repository with fake `shipcraft`, `codex` and `gh`:
  - SIGINT during the repair RED, then a person's own stash entry, then a second `orq run`: it prints `orq: resuming item 002 at repair on item/002-rounds-and-sha`, starts a new repair RED, redoes and commits the test, restores orq's stash from under the person's entry, and runs the new GREEN until the lock closes. `git stash list` then shows only the person's entry.
  - A fake `shipcraft red --redo` that drops orq's stash gives W10. The journal's last row records the repair commit. The test commits the GREEN by hand. A fake `gh pr view` says no PR exists. `orq run` then resumes at pr and calls `shipcraft pr`.
  - A GREEN that commits and leaves a directory `orq-wrong-test.json/`: the first run refuses W2, the second R2, not item 013's rule (b).
- Out of this item: see Limits.
- Process:
  - The RED session writes the new test files and the stubs in `orq-core`: `PendingRepair::set_aside`, `PendingRepair::repair_end`, `PendingRepair::repair_had_session`, `PendingRepair::repaired` and `repaired_reports_since_red` are `unimplemented!()`; `WrongTestFiles::read_kept` has its default body (`Ok(None)`), and `ItemFiles` does not implement it yet. No new crate; `architecture/blueprint.toml` and the `Cargo.toml` files do not change.
  - The RED also edits two locked tests (choice 8, "Locked cases").
  - It may stop without committing. orq then runs `shipcraft red` and commits `test: RED for item 039` (item 006). If the RED commits, the tests, the stubs, the edited tests and the lock go in one commit.
  - The RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings` before `shipcraft red` (AGENTS.md).

## Measured for this item

Checked on 2026-12-08 (UTC) on macOS 27.2 with git 2.54.0 (Apple Git-157). Facts 1 and 3 ran in throwaway repositories under the session's scratch folder, deleted afterwards. Nothing ran in the real checkout but reads. No agent, no `shipcraft` and no `gh` ran. Item 037's facts 1 to 6 and item 038's facts 1 and 2 still hold; they are not repeated.

1. A report that is a directory.
   - With `orq-wrong-test.json/x` untracked, `git status --porcelain=v1 -z --untracked-files=all --no-renames` (`changed_paths`) printed `?? orq-wrong-test.json/x`. Plain `git status --porcelain` printed `?? orq-wrong-test.json/`.
   - `git stash push --include-untracked` took it: the directory was gone, and `git stash show --include-untracked --name-only stash@{0}` printed `orq-wrong-test.json/x`.
   - Committed, `git diff --name-only HEAD~1 HEAD` printed `orq-wrong-test.json/x`.
   - An empty `orq-wrong-test.json/` printed nothing in `changed_paths`.
2. The code (read at d325d70):
   - `report_before_rules` (`repairs.rs`) matches `path == WRONG_TEST_FILE` in the dirty and the committed paths. The repair's step 8 stray check matches `path.as_str() == WRONG_TEST_FILE` the same way. `ItemFiles::read` gives `Failed { what: "orq-wrong-test.json", detail: "orq-wrong-test.json is not a regular file" }` for a directory. `GreenFacts::check` step 9a reads the report whatever git lists.
   - `guard` (`repairs.rs`), on `ResumeAt::Green { lock }`: R1 when the reported lock differs, when `red_commit()` is `None`, or when HEAD is `red_commit()`. Its R1 reads `stash_entries` once when `stash()` is `Some`, to choose K1 or K4; with `None` it reads nothing (K2). On `ResumeAt::Pr`: R1 (closed lock) at once, with no read.
   - `report_gate` is `Off` whenever `pending_repair` is `Some`. So with a repair pending, item 038's steps 0 and 1 read nothing.
   - `pending_repair` gives `stash()` from the last repair RED start row after the `wrong_test` row, flattened: a start row with no stash and no start row both give `None`.
   - `repairs_since_red` counts repair RED starts since the last RED start that is not a repair. The locked `wrong_test.rs` asserts 2 for two repair starts after one `wrong_test` row (its line 228).
   - The repair (`Repairs::repair`) runs W1 and W3 after the `wrong_test` row, then the set-aside, then steps 3 to 10; `green_after_red`'s step 4 then ends the repair RED's row `ok` with the lock and `<F>` before the new GREEN starts (item 037's step 11). A stop before step 5 prints the GREEN's final message; after it, the repair RED's.
   - After `orq: red repaired`, the stops that end the repair RED's row are W10, W11 and a W0 at step 10. `JournalRows::close` writes `refused` (a session with exit 0, not timed out) or `failed` (otherwise, and always when no session ran) with the session when there was one, and no `red_commit`.
   - The journal adapter writes `red_commit` on every end row (`null` when absent) and reads it back on any end row. Only `pending_repair` reads an end row's `red_commit`, and only on `red` `ok` rows.
   - `WrongTestStore::kept_report` (journal adapter, item 038) checks the item id and gives `<common_dir>/orq/items/<id>/wrong-test/green-<k>.json` when that path exists.
   - A resume at pr (`PrStage::resume`, `pr.rs`) reads the branch's PR (`gh pr view`) before `shipcraft pr`. The github adapter gives `Ok(None)` only for exit 1 with stderr starting `no pull requests found for branch `. A resumed GREEN (`Resumed::green`, `pr/item.rs`) goes on to `behavior_pr`, which does not read the PR first.
   - The watcher keeps the repair state from any line that starts `orq: set aside: ` and forgets it at `orq: restored: stash ` or `orq: green started: `. `resumed_branch` takes the text between ` at ` and ` on ` as the phase; only `pr` changes the watcher's state.
   - The queue's resume rule (`queue.rs`, `resume_refusal`) resumes an item whose last row is a `red` end `interrupted`, unless its last two `red` ends are both `interrupted` (`TwoInterrupts`). A `failed` or `refused` last row waits for a person.
   - Locked cases that pin R1 before a redo commit: `run_repair.rs` criterion 18 cases 0 to 2 (core), with a `RepairFake` that implements neither `kept_report` nor `read_kept`; `run_repair_gaps.rs` criterion 16 (CLI), whose second `orq run` would now resume and whose fake repair RED sleeps on every run. The core cases pin exactly one `stash:entries` call (none in case 1) and no `report:` call.
   - W11's Next ends `then open the PR by hand with shipcraft pr (orq run refuses an item whose GREEN reported a wrong test once its lock closed)`. `run_repair.rs` pins it in criterion 17 (the conflict, an in-run W11) and criterion 19 case 3 (a restart's restore, with no redo commit recorded).
   - Pinned texts this item leaves partly false: the signal Nexts (`fixtures/repair_signal_next.rs` for `interrupted_repair.rs` criterion 3; its copy in `run_repair_gaps.rs` for criteria 16 and 18).
3. `refs/stash` is shared by the worktrees of one repository. An entry pushed with `-m mine` in a linked worktree on branch `b` showed in the main worktree's `git stash list --format=%gs` as `On b: mine`.

## Choices

1. Scope (Status choice 1). Points 1 to 3 fit in 18 cases. Point 4 changes a text that `interrupted_repair.rs` and its fixture pin exactly; the task allows it only without a locked break. Point 5 needs the fix prompt's report lines and a protected-path rule for a fix session's report; it is not trivial.
2. When a restart resumes the repair (Status choice 2).
   - Only on item 037's R1 "no redo commit followed `<R>`" Why: HEAD is the reporting GREEN's `red_commit()`, and the lock is the reported one. A changed lock or a `None` RED commit keeps item 037's R1, with its one `stash_entries` read when a stash is recorded, and no `kept_report` or `read_kept` call.
   - Only when the last repair RED ended `interrupted` (a signal, or an attempt left open that the restart records as `interrupted`), or `failed` with no session (open decision (g)). A `refused` end, or a `failed` one with a session, means W4 to W9 or a failed session, whose message a person must read first.
   - Only when `set_aside()`: the journal shows a repair RED start after the `wrong_test` row. Without it, orq cannot tell whether a push ran (a crash between the push and the start row). This also keeps W3's state from looking like a repair to resume: W3 writes the `wrong_test` row and stops before any set-aside.
   - Only when `kept_report` finds the kept file and `read_kept` reads it. The repair RED's prompt is built from it, never from the GREEN's code. The path comes from the store's own rule, not from the journal row, so a row a session edited cannot point the read at another file.
   - Only when the GREEN's work is where the journal says: the recorded stash is listed, or, with none recorded, no entry in `git stash list` has orq's subject for this GREEN. An unrecorded entry with that subject is K2's case.
   - The recorded stash is looked up by id, wherever it sits in the list (Status choice 4). A failed list read keeps R1, with K1 when a stash is recorded and K2 when not, as today's guard words them.
   - The kept report is read before `stash_entries`, so a refusal reads the list once, as today.
3. The restarted repair is item 037's steps 3 to 10, with the recorded stash, then the GREEN loop from its step 4. No push, no `keep_report`, no new `wrong_test` row. W1 and W3 are not checked: HEAD is the RED commit, and it is the same repair. Its start row repeats `<S>`, so `pending_repair().stash()` (which reads the last repair start) still names it. No GREEN session ran in this run, so a stop before step 5 prints no final message.
4. The resume line follows item 013 choice 12's `at <phase>`: `orq: resuming item <id> at repair on <branch>`. The watcher reads the branch from it as from any resume line; its phase is not `pr`. Then the set-aside line, reprinted (Status choice 5).
5. The count (Status choice 6). One repair per RED stays. A repair RED start counts for the last reporting GREEN before it; restarts of the same repair count once. W3 keeps its texts; only `<n>` uses the new count.
6. The redo commit (Status choice 7). `red_commit` on a repair RED's end row means the commit that `orq: red repaired` named. A `refused` or `failed` end row now carries it after that line. Nothing else reads a non-`ok` end row's `red_commit` today. Item 019's report does not read an end row's `red_commit`; a later reader must treat a non-`ok` repair RED end row's `red_commit` as the redo commit, not a RED commit.
7. The PR after a finished repair. With a recorded redo commit `<F>`, a closed lock at HEAD (rule (d) or item 015's bypass) is a GREEN after the repair. orq still checks:
   - `<F>` is on the branch (`contains`), else R1 (closed lock), as today;
   - the GREEN's work is not still set aside: the recorded stash is not listed, else the new R1 (set aside);
   - no report: item 038's steps 0 and 1 run as when no repair is pending. The reporting GREEN's own row is `wrong_test`, so step 1's kept-report lookup skips it; a report the hand GREEN left at the top is R2.
   - Without a recorded `<F>`, nothing changes: R1 (closed lock), with no read. Item 037 criterion 18 case 4 pins that.
8. W11's Next (Status choice 8). Once the redo commit is recorded, the end of W11's Next is false: after the person drops the entry and finishes the GREEN, `orq run` opens the PR. So W11's Next has two endings. With a recorded redo commit (every in-run W11, and a restart's W11 when `p.repaired()` is `Some`), it ends `then run orq run again, which opens the PR once that entry is gone from git stash list, or open the PR by hand with shipcraft pr`. With none (a restart's W11 after a redo by hand), it keeps today's ending. Locked criterion 19 case 3 is that second side, unchanged.
9. The directory. Step 0 also matches a path whose first component is `orq-wrong-test.json` (`orq-wrong-test.json/<rest>`), in the dirty and the committed paths. `read` then refuses it as not a regular file: R2 (unreadable). A path like `orq-wrong-test.jsonx/y` or `docs/orq-wrong-test.json/x` does not match. An empty directory is not in git's paths; only step 1's read on the pr path sees it, as today. The repair's step 8 stray check takes the same match, so a repair RED that leaves `orq-wrong-test.json/<rest>` is W9, not part of the redo commit.
10. `read_kept`'s errors keep `read`'s texts (`what` `orq-wrong-test.json`, details that name `orq-wrong-test.json`), for parity with `read`. Today every error of `read_kept` becomes R1, so no person sees them. A later item that shows them names the kept path.
11. Locked cases (Status choice 8). Gaps criterion 16 and item 037's criterion 17 change. Core criterion 18 cases 0 to 2 keep passing: their fake has no `kept_report`, so the default `Ok(None)` keeps R1 before the single `stash:entries` read, with no `report:` call logged.

## Behavior

### Pure (`orq-core`, `repair.rs`)

The "repair ends" of a `PendingRepair` are the item's `red` end rows after the `wrong_test` row that `pending_repair` took, whose attempt (same `AttemptKey`) has its start row also after that `wrong_test` row, with `is_repair()`.

- `PendingRepair::set_aside()`: true when a `red` start row of the item with `is_repair()` comes after that `wrong_test` row.
- `PendingRepair::repair_end()`: the result of the last repair end; `None` when there is none. A repair start with no end row after the last repair end does not change it.
- `PendingRepair::repair_had_session()`: true when the last repair end has an exit code, a timeout or a session id; false when it has none, or when there is no repair end.
- `PendingRepair::repaired()`: the last repair end's `red_commit()`. `None` when there is no repair end, or when the last one has none.
- `repaired_reports_since_red(rows, item)`: in the item's rows after its last `red` start that is not a repair (all rows when there is none), each repair `red` start belongs to the last `green` end row `WrongTest` of the item before it in that span, or to none. The result is the number of distinct green attempts they belong to, plus the repair starts that belong to none.

### The kept report (`orq-adapter-item-files`)

`ItemFiles::read_kept(path)`: the checks of `read`, on `path` instead of `<root>/orq-wrong-test.json`, with the same `Failed` values (`what` `orq-wrong-test.json`, the same details, choice 10). Missing: `Ok(None)`. Nothing is moved or written.

### The repair (`run_with_fixes` with `with_repairs`)

- W3's `<n>` is `repaired_reports_since_red(rows, id)`. Its texts and the `n >= 1` rule do not change.
- After the `orq: red repaired: lock <L> at <F>` line, a stop that ends the repair RED's attempt `refused` or `failed` (W10, W11, W0 at step 10) writes that end row with `red_commit` `<F>`. Before that line, the end row has no `red_commit`, as today. The `ok` row that ends it before the new GREEN is unchanged.
- W11's Next ends as choice 8 says. In the run, the redo commit is always recorded, so the new ending applies.
- Step 8's stray check also matches a dirty path whose first component is `orq-wrong-test.json` (choice 9). Its W9 text is item 037's: What `the repair left no redo commit of lock <L> on <branch>`, Why `the repair left <path>; a repair rewrites only <L> and the tests`.

### The restart (`resume`, with `with_repairs`)

0. The report gate. `report_gate` is `Unread` on the behavior lane with the repair ports when `pending_repair` is `None`, or when it is `Some(p)` with `p.repaired()` `Some`. Otherwise it is `Off`, as today. It reads nothing to decide. On a `Green` decision step 0 does nothing (a lock is open), and step 1 runs only on `Pr`.

With `pending_repair(rows, id)` `Some(p)`, where `rows` are the rows read plus those that closed open attempts (item 013 step 7):

1. Decision `ResumeAt::Green { lock }`, and item 037's guard would refuse R1 with the "no redo commit followed `<R>`" Why (`p.red_commit()` is `Some(<R>)`, HEAD is `<R>`, and `p.lock()` is `None` or `lock`). When `p.set_aside()`, and `p.repair_end()` is `Some(Interrupted)`, or `Some(Failed)` with `!p.repair_had_session()`:
   - a. `store.kept_report(common_dir, <id>, p.green_attempt())`, once. `Ok(None)` or `Err(_)`: item 037's R1, unchanged (its one `stash_entries` read when `p.stash()` is `Some`). `Ok(Some(<P>))`: `files.read_kept(<P>)`, once. `Ok(None)` or `Err(_)`: the same R1.
   - b. `Ok(Some(report))`: `stash_entries`, once. Error: item 037's R1, with K1 when `p.stash()` is `Some` and K2 when it is `None`; no second read.
     - `p.stash()` `Some(<S>)` not listed: R1 with K4 (item 037's text), from this read. Listed anywhere in the list (on top or under other entries): go on.
     - `p.stash()` `None` and an entry whose subject is `<sub>` (`On <branch>: orq: item <id> green <k> set aside for a wrong-test repair`): R1 with K2.
     - Otherwise the repair resumes (step 4 below).
   - Without `set_aside()`, with another `repair_end()`, or with a `failed` end that has a session: item 037's R1, unchanged, with no `kept_report` or `read_kept` call.
2. Every other R1 of item 037's guard is unchanged.
3. Nothing starts and no row is written in a refusal of steps 1 and 2.
4. The resumed repair:
   - the item's lines: `orq: item <id>: <title>`, then `orq: resuming item <id> at repair on <branch>`;
   - the set-aside line: `orq: set aside: stash <S>; report kept at <P>`, or `orq: set aside: nothing to stash; report kept at <P>`;
   - item 037's steps 3 to 10, with `<k>` = `p.green_attempt()`, `<R>`, `<L>` = `lock`, the report read in 1a, the report path `<P>`, and `<S>` (or none) as saved. Step 3's start row: attempt one above the item's highest `red`, the `[roles] red` role, `lock` `<L>`, `red_commit` `<R>`, `with_repair(<S> or None)`. With `with_packs`, step 5's pack is item 038's repair pack, from this report.
   - It makes exactly the reads of those steps, then enters the GREEN loop at its step 4 (the HEAD read that ends the repair RED's row `ok` with `<F>`), as the run does after a repair.
   - A stop before step 5 prints no final message. After step 5, the repair RED's, as today. The Nexts are item 037's (K1 when `<S>` was saved, K2 when not).
   - The new GREEN is attempt `<k> + 1` from `<F>`, as today.
5. Decision `ResumeAt::Pr` (from `resume_at` or item 015's bypass), with `p.repaired()` `Some(<F>)`:
   - a. `history.contains(<F>)`, once. False: R1 (closed lock), item 037's text. An error: item 013's tool refusal.
   - b. When `p.stash()` is `Some(<S>)`: `stash_entries`, once. `<S>` listed: R1 (set aside) below. An error: item 013's tool refusal. Nothing is written.
   - c. Then item 038's step 1 (`report_before_pr`): the top report, then the kept report of the item's highest green attempt when its end row is not `wrong_test`. R2 as item 038 words it.
   - d. Then today's resume at pr: `orq: item <id>: <title>`, `orq: resuming item <id> at pr on <branch>`, and the PR.
   - With `p.repaired()` `None`: item 037's R1 (closed lock), unchanged, with no read.
6. A restart's W11 (item 037's resume step 3) ends its Next as choice 8 says: the new ending when `p.repaired()` is `Some`, today's when it is `None`.
7. Item 038's step 0 matches a dirty or committed path that is `orq-wrong-test.json` or starts with `orq-wrong-test.json/`.

R1 (set aside), `<F>` and `<S>` written out, `<reported>` as item 037's R1 words it (`reported <test> as a wrong test`):
- What: `item <id> stopped in a wrong-test repair on <branch>`
- Why: `green attempt <k> <reported>, and the repair commit <F> is on <branch>, but stash <S> still holds the GREEN's work; orq opens no PR while the GREEN's work is set aside`
- Next: `check whether the commits on <branch> already hold the work in <S> (git stash show --include-untracked -p <S>); if they do, or the GREEN that closed the lock replaces it, drop the entry (git stash drop stash@{<n>} with the n git stash list shows for it) and run orq run again, which opens the PR if nothing else stops it; otherwise git stash apply <S>, finish the item by hand on <branch> and open the PR with shipcraft pr`

W11's Next with a recorded redo commit (`<F>`, `<sub>` written out):
`the repair commit <F> is on <branch>; what the apply restored, if anything, is in the working tree, and git keeps "<sub>" in git stash list after a failed apply; resolve it (git status), drop that entry once its changes are in the tree (git stash drop stash@{<n>} with the n git stash list shows for it), finish the GREEN by hand (its commit closes the lock), then run orq run again, which opens the PR once that entry is gone from git stash list, or open the PR by hand with shipcraft pr`

### The command line

No change in `orq-cli`'s code: `run_item` passes `&items` as `WrongTestFiles` and the journal files as `WrongTestStore`, so `kept_report` and `read_kept` are reached. The watcher follows the reprinted set-aside line as it is.

## Limits and open points for later items (not tested here)

- Point 4: the `(None, Some(H))` Next of `interrupted_repair_refusal` could name an entry whose message ends `set aside for a wrong-test repair`. Its text is pinned by `fixtures/repair_signal_next.rs` (`interrupted_repair.rs` criterion 3) and by the copy in `run_repair_gaps.rs`.
- Point 5: a fix session that finds a locked test wrong (the fix prompt has no report lines; a fix's report file is a protected-path question), and `shipcraft red --replace`, which stays a refusal's Next.
- Partly false pinned texts (open decision (d)): item 038's signal Nexts say `in any other state it refuses`; a clean restart at the RED commit now resumes the repair.
- A signal after `orq: red repaired` ends the repair RED `interrupted` with no `red_commit`; the watcher knows `<H>` but does not record it. A W11 during a restart's restore writes no row. A redo done by hand writes no row. In those cases a closed lock still refuses R1, and the Next says to open the PR by hand.
- In a direct `orq run`, a repair RED that is interrupted again is resumed again; each resume follows a person's or a crash's stop. In a queue run, item 022's resume rule resumes the repair after one interrupted repair RED, and puts the item to wait for a person after two in a row (`TwoInterrupts`). A repair RED that ended `failed` with no session is resumed only by a direct `orq run`: the queue waits for a person on any `failed` row. This item adds no queue case.
- An agent killed outside orq by a signal, with no session id, writes a `failed` end with no exit code; it looks like a stop before the session and is resumed (open decision (g)).
- The resume needs a clean tree. A repair RED that left changes meets item 013's rule (b) first, with its locked text. Its Next says to `git stash push` and run again; that run now starts a new repair RED, and the person's entry (which may hold a partial repair by hand) stays in `git stash list` without orq naming it. A step 4 stop (paths the stash did not take) is `failed` with no session: after the person stashes those paths, a restart resumes and restores only `<S>`, as today's restart after the redo commit does.
- A resumed repair RED that wrongly pops a stash takes the top entry, which may not be orq's (open decision (h)). Step 7 checks only `<S>`.
- After W10 or W11 and a GREEN finished by hand, the item's last row is still the repair RED's `refused` or `failed` end. Spec-05 then keeps it "waiting for a person" in `orq queue` and `orq status`. Only a direct `orq run` opens the PR.
- A repair RED that committed something other than a redo, then stopped, leaves HEAD past `<R>`; item 037's guard then restores the stash and starts a GREEN. Unchanged here.
- A missing or unreadable kept report gives R1 with item 037's Why, which does not say the report is the reason (open decision (b)).
- `repairs_since_red` stays public and locked, but the run no longer uses it.
- A repair in the mechanical lane (no lock).
- The live check, a tiny one, by hand after the GREEN, recorded in the PR: criterion 13's flow in a throwaway clone with Shipcraft's real hooks and a fake `codex` (no real agent): SIGINT during the repair RED, then `orq run` again; check that `git stash list` is as before and the lock closed.

## Frozen interface

```rust
// crates/orq-core (new public items; existing signatures do not change)

impl PendingRepair {
    /// Item 039: a repair RED start row of this item follows the `wrong_test` row: the
    /// set-aside ran and was recorded.
    pub fn set_aside(&self) -> bool;
    /// Item 039: the result of the last end row of a repair RED (an attempt whose start row
    /// is a repair, after the `wrong_test` row); `None` when there is none.
    pub fn repair_end(&self) -> Option<AttemptResult>;
    /// Item 039: that last repair RED end row has an exit code, a timeout or a session id;
    /// false when it has none or there is none.
    pub fn repair_had_session(&self) -> bool;
    /// Item 039: the `red_commit` of that last repair RED end row (the commit
    /// `orq: red repaired` named); `None` when there is none.
    pub fn repaired(&self) -> Option<Sha>;
}

/// Item 039: the distinct reporting GREENs of `item` that a repair RED followed, since its
/// last RED start that is not a repair. A restarted repair counts once (item 038 decision (d)).
pub fn repaired_reports_since_red(rows: &[JournalRow], item: &str) -> u32;

/// Port: the wrong-test report a GREEN leaves in its checkout, or a kept copy at a path
/// `WrongTestStore` gave. Never gains a required method.
pub trait WrongTestFiles {
    // fn read(..) as item 037 froze it.

    /// Item 039: the report kept at `path` (as `WrongTestStore::kept_report` found it),
    /// with `read`'s checks and errors; `Ok(None)` when it does not exist. Default: `Ok(None)`.
    fn read_kept(&self, path: &Path) -> Result<Option<WrongTestReport>, ToolError> {
        let _ = path;
        Ok(None)
    }
}

// crates/orq-adapter-item-files: `impl WrongTestFiles for ItemFiles` gains `read_kept`.
```

No other signature changes. `run_with_fixes`, `FixPorts::with_repairs`, `WrongTestStore` and the other ports keep their signatures. The journal's JSON keys do not change (`red_commit` already exists on end rows). `orq run`'s flags, usage line and exit codes do not change. The doc comment of `FixPorts::with_repairs` gains "a restart resumes a repair before its redo commit, and opens the PR after a recorded one".

## Acceptance criteria (countable)

Shared names, as in items 037 and 038. `B` = `item/002-rounds-and-sha`. `LOCK` = `.shipcraft/locks/66a3beb6a1da.json`. `R` = forty `a`s; `H` = forty `b`s; `F1` = forty `f`s; `S` = forty `5`s; `N` = forty `c`s. `KEPT` = `/work/project/.git/orq/items/002/wrong-test/green-1.json`. `SUB` = `On item/002-rounds-and-sha: orq: item 002 green 1 set aside for a wrong-test repair`. `rep()` = `WrongTestReport::new("t::b", "The item says 4.").unwrap()`. `R1(why, next)` = `orq refused: item 002 stopped in a wrong-test repair on item/002-rounds-and-sha`, `Why: <why>`, `Next: <next>`. `NOREDO` = `green attempt 1 reported t::b as a wrong test, and no redo commit followed <R>; orq does not resume a repair before its redo commit`. `CLOSED` = item 037 criterion 18 case 4's Why and Next (closed lock, `KEPT`). `RESUME` = `orq: resuming item 002 at repair on item/002-rounds-and-sha`. `TOOLNEXT` = `set aside the session's files (git stash push --include-untracked), then git switch main && git branch -D item/002-rounds-and-sha to start over (this drops any commit on item/002-rounds-and-sha), or finish the item by hand on item/002-rounds-and-sha`. `W11DONE` = W11's Next with a recorded redo commit (Behavior), with `F1` and `SUB`.

The core files of criteria 4 to 12 start with `include!("fixtures/repair_gaps_support.rs")`, as the locked `repair_closed_lock.rs` does. It gives the fakes, `RepairFake` (with `kepts` for `kept_report`, logged `report:kept:<common>:<item>:<attempt>`), `resumed_green`, `resumed_pr`, `reporting`, `prior`, `r2`, `wt_row`, `own`, `mine`, `session`, `s`, `e`, `rn`, `nextc`, `refusal`, `last_end`, `fixing`, `repairing` and `repairing_packs`. Where a criterion needs `read_kept`, its file adds `KeptFake<'a> { r: &'a RepairFake<'a>, kept_reads }`. It implements the four port traits by delegation to `r` (`kept_report` included), and adds `read_kept`: it logs `report:read-kept:<path>` and pops `kept_reads` (`Ok(None)` when empty). `repairing_kept(j, x, k, packs)` is a copy of `repairing_packs` that passes `k` to `with_repairs`.

### In `orq-core`, pure (`crates/orq-core/tests/repair_resume_rows.rs`)

The `start` and `end` functions and the `fresh`, `gs`, `wt` and `repair` closures of the locked `wrong_test.rs` criterion 3 are copied.

1. `repaired_reports_since_red`.
   - `[]`: 0.
   - `fresh()`, red 1 end `ok` with `R`, `gs()`, `wt()`, `repair()`, red 2 end `refused`, item 003's red 3 start, item 002's red 3 start `with_repair(None)`, green 2 start, green 2 end `wrong_test`: 1, where `repairs_since_red` gives 2.
   - (boundary) `fresh()`, red 1 end `ok`, green 1 start, green 1 end `wrong_test`, a repair red 2 start, red 2 end `ok`, green 2 start, green 2 end `wrong_test`, a repair red 3 start: 2.
   - (boundary) The same rows, then `fresh()` (a RED that is not a repair): 0. `fresh()`, then a repair red start with no `wrong_test` row before it: 1.
2. `PendingRepair::set_aside`, `repair_end`, `repair_had_session` and `repaired`.
   - `fresh()`, red 1 end `ok` with `R`, `gs()`, `wt()`: `set_aside()` false, `repair_end()` `None`, `repair_had_session()` false, `repaired()` `None`.
   - Then `repair()` (red 2 with `Some(S)`): `set_aside()` true, `repair_end()` `None`, `repaired()` `None`. Then red 2 end `interrupted`: `repair_end()` `Some(Interrupted)`, `repair_had_session()` false, `repaired()` `None`.
   - Then red 2's end replaced by `ok` with `red_commit` `F1` (a stop between the `ok` row and GREEN 2's start): `repair_end()` `Some(Ok)`, `repaired()` `Some(F1)`.
   - Back to red 2 `interrupted`, then a repair red 3 start with `Some(S)` and red 3 end `refused` with `red_commit` `F1` and the session `SessionEnd::new(Some(0), false).with_session_id("s-1")`: `repair_end()` `Some(Refused)`, `repair_had_session()` true, `repaired()` `Some(F1)`, and `stash()` `Some(S)`.
   - (boundary) Then red 3 end replaced by `failed` with no `red_commit` and no session: `repair_end()` `Some(Failed)`, `repair_had_session()` false, `repaired()` `None` (the last repair end has none). An end row of item 003's red 3 with `red_commit` `F1` after it changes nothing. A `failed` end with `SessionEnd::new(None, true)` (a timeout): `repair_had_session()` true.
   - (boundary) Red 2 end `interrupted`, then a repair red 3 start with no end row: `repair_end()` `Some(Interrupted)`.
   - (boundary) A repair start with `with_repair(None)`: `set_aside()` true and `stash()` `None`.

### In `orq-adapter-item-files` (`crates/orq-adapter-item-files/tests/wrong_test_kept.rs`)

3. `read_kept`. The `Temp` of the locked `wrong_test_file.rs`, copied; `f = ItemFiles::new(&c.root)`; `k = c.root.join("green-1.json")`.
   - No file: `Ok(None)`.
   - `{"test":"t::b","reason":"The item says 4.","x":1}` at `k`: `Ok(Some(rep()))`. The file is unchanged and still there.
   - (boundary) A directory at `k`: `Err(Failed { what: "orq-wrong-test.json", detail: "orq-wrong-test.json is not a regular file" })`. `[]`: the `orq-wrong-test.json is not a JSON object with the strings test and reason` detail. 65,537 bytes: the `orq-wrong-test.json is over 65536 bytes` detail. Each is exactly what `f.read(&c.root)` gives for the same entry at `<root>/orq-wrong-test.json`.

### In `orq-core`, the restart (`crates/orq-core/tests/repair_resume.rs`)

`RESTART` = `prior(Some(sha(S)))` then `e("002", Phase::Red, 2, 7, AttemptResult::Interrupted, None)`. HEAD is `R` at the guard's read.

`RESUMED` is `resumed_green()` with these queues (each entry names the read it serves, in order):
- branches `[B, B, B]`: the resume's, the repair's step 6, GREEN 2's facts;
- heads `[R, R, F1, F1, H, H]`: the guard, step 6, step 9, the GREEN loop's step 4, GREEN 2's facts (the last repeats);
- dirty `[[], [], [TEST], [], []]`: the resume's facts, step 4, step 8, after the repair commit, GREEN 2's facts;
- status `[open LOCK, open LOCK, open LOCK, none open]` (`ProjectStatus::new(B, &[LOCK])` three times, then `ProjectStatus::new(B, &[])`): the two before the guard, step 9, after GREEN 2;
- sessions: two `Ok(SessionEnd::new(Some(0), false))` (the repair RED, GREEN 2).
The other queues are `resumed_green()`'s. `RepairFake::empty(&f)` with `kepts` `[Ok(Some(PathBuf::from(KEPT)))]`; the `KeptFake` with `kept_reads` `[Ok(Some(rep()))]`.

The relevant calls are those of item 037 criterion 9's filter (`run`, `brief:Red`, `redo`, `stage_all`, `report:*`, `stash:*`, `commit:*`).

4. The restart resumes the repair. Rows `RESTART`; `RESUMED`; the stash entries give `[mine(), (sha(S), SUB)]` at each of three reads: a person's entry is on top, so `refs/stash` does not name `<S>`.
   - (a) The result is `Ok`, with branch `B` and lock `LOCK`. The progress starts exactly: `orq: item 002: A title`, `RESUME`, `orq: set aside: stash <S>; report kept at <KEPT>`, `orq: repair red started: codex (gpt-6.1-sol, effort medium)`, `orq: repair red ended: exit 0`, `orq: shipcraft red --redo: redone <LOCK>`, `orq: commit: test: repair the RED for item 002`, `orq: red repaired: lock <LOCK> at <F1>`, `orq: restored: stash <S>`, `orq: green started: claude`. It has no `orq: green reported a wrong test` line.
     - The relevant calls, from the first `report:` call to GREEN 2's `run`, are exactly: `report:kept:/work/project/.git:002:1`, `report:read-kept:<KEPT>`, `stash:entries`, `brief:Red`, `run`, `stash:entries`, `redo`, `stage_all`, `commit:test: repair the RED for item 002`, `stash:entries`, `stash:restore:<S>`, `report:read:/work/project`, `run`. No `stash:push` and no `report:keep` call.
     - The repair RED's request (`f.requests` first entry) has the prompt `RepairPrompt::new(BRIEF, &f.spec, "docs/items/item-002-rounds-and-sha.md", LOCK, Some(sha(R)), &rep()).to_string()`.
     - The rows written: red 3 start (role `codex()`, lock `LOCK`, `red_commit` `R`, `is_repair()`, `stash()` `Some(S)`, pack `none`); red 3 end `ok` with lock `LOCK` and `red_commit` `F1`; green 2 start with lock `LOCK` and `red_commit` `F1`; then GREEN 2's rows as in item 037 criterion 19 case 0.
   - (b) The same with `repairing_kept(…, true)`: the line `orq: pack <v> for red: /work/project/.git/orq/items/002/packs/<v>.txt` comes right after the `orq: repair red started:` line, and the repair RED's prompt is `pack(&f, PackKind::Red).with_green_report("Test: t::b\nThe item says 4.").with_repair(LOCK, Some(sha(R))).text()`, with `pack` copied from the locked `repair_pack_run.rs`. Red 3's start row has pack `none`.
   - (c) The crash path: rows `prior(Some(sha(S)))` (red 2 left open). The result is `Ok`. The progress starts exactly with `orq: journal: red attempt 2 of item 002 was left open; recorded as interrupted`, `orq: item 002: A title`, `RESUME`, `orq: set aside: stash <S>; report kept at <KEPT>`. The first rows written are red 2 end `interrupted`, then red 3 start with `stash()` `Some(S)`.
   - (d) A stop before the session: rows `prior(Some(sha(S)))` then `e("002", Phase::Red, 2, 7, AttemptResult::Failed, None)`. The result, the progress and the relevant calls are (a)'s.
5. Nothing recorded. Rows `prior(None)` then red 2 `interrupted`; `RESUMED`.
   - (a) The stash entries give `[mine()]`, read once. The result is `Ok`. The progress starts with `orq: item 002: A title`, `RESUME`, `orq: set aside: nothing to stash; report kept at <KEPT>`, and `orq: red repaired: lock <LOCK> at <F1>` is followed directly by `orq: green started: claude`. The relevant calls are exactly `report:kept:/work/project/.git:002:1`, `report:read-kept:<KEPT>`, `stash:entries`, `brief:Red`, `run`, `redo`, `stage_all`, `commit:test: repair the RED for item 002`, `report:read:/work/project`, `run` up to GREEN 2's `run`. Red 3's start row has `is_repair()` and `stash()` `None`.
   - (b) (boundary) The stash entries give `[(sha(N), SUB)]` (an entry with orq's subject that the journal does not name). The result is exactly `R1(NOREDO, rn(2, KEPT))`. Calls: one `report:kept`, one `report:read-kept`, one `stash:entries`, no `run`. No row is written, and there is no `orq: resuming` line.
6. Stays R1. Rows `RESTART`, `RESUMED`'s queues, `kepts` and `kept_reads` as `RESUMED` says, and stash entries `[Ok(own())]`, unless named. In each: no `run` call, no row written, no `orq: resuming` line, no `stash:push`, `stash:restore` or `report:keep` call.
   - (a) `kepts` gives `Ok(None)`: exactly `R1(NOREDO, rn(1, KEPT))`; calls exactly `report:kept:/work/project/.git:002:1` then one `stash:entries`; no `report:read-kept`.
   - (b) `kept_reads` gives `Err(fail("orq-wrong-test.json", "orq-wrong-test.json is not a regular file"))`: the same result; calls exactly one `report:kept`, one `report:read-kept:<KEPT>`, then one `stash:entries`.
   - (c) The stash entries give `[mine()]`: exactly `R1(NOREDO, rn(4, KEPT))`; one `report:kept`, one `report:read-kept`, one `stash:entries`.
   - (d) (boundary) Rows `prior(Some(sha(S)))` without its last row (`r2`), then nothing: exactly `R1(NOREDO, rn(2, KEPT))`; no `report:` and no `stash:` call.
   - (e) (boundary, W3's state) Rows `prior(Some(sha(S)))`, red 2 end `ok` with lock `LOCK` and `red_commit` `F1`, green 2 start (`s("002", Phase::Green, 2, &claude(), 8)`), green 2 end `wrong_test` (`wt_row(2, <green-2 path>)`); HEAD `F1`: exactly R1 with Why `green attempt 2 reported t::b as a wrong test, and no redo commit followed <F1>; orq does not resume a repair before its redo commit` and Next K2's text for green 2 (as `rn(2, …)` writes it, with `<green-2 path>` and `SUB` reading `green 2` for `green 1`); no `report:` and no `stash:` call. `<green-2 path>` is `/work/project/.git/orq/items/002/wrong-test/green-2.json`.
   - (f) (boundary) Rows `prior(Some(sha(S)))` then red 2 end `refused` with `session()` (W7's row, no `red_commit`); and the same with red 2 end `failed` with `session()`: each exactly `R1(NOREDO, rn(1, KEPT))`; no `report:` call, and exactly one `stash:entries` (today's K1 read).
   - (g) The stash entries read gives `Err(fail("git stash list", "exit 128"))`: exactly `R1(NOREDO, rn(1, KEPT))`; one `report:kept`, one `report:read-kept`, one `stash:entries`.
   - (h) (boundary, another lock) Status `[OTHER]` at both reads before the guard, committed `[OTHER, TEST]`, `head_paths` `[OTHER]`: exactly R1 with Why `green attempt 1 reported t::b as a wrong test against lock <LOCK>, and the open lock is now <OTHER>; a repair keeps <LOCK>` and Next `rn(1, KEPT)`; no `report:` call, exactly one `stash:entries`.
   - (i) (boundary, no RED commit) As `RESTART`, but red 1's end is `red_end(&session(), false)` and the green 1 start has no `red_commit` (`AttemptStart::new(green 1, &claude(), t(4), "none").with_lock(LOCK)`): exactly R1 with Why `green attempt 1 reported t::b as a wrong test, and no redo commit followed the RED commit; orq does not resume a repair before its redo commit` and Next `rn(1, KEPT)`; no `report:` call, exactly one `stash:entries`.
   - (j) Rows `prior(None)` then red 2 `interrupted`, and the stash entries read gives `Err(fail("git stash list", "exit 128"))`: exactly `R1(NOREDO, rn(2, KEPT))`; one `report:kept`, one `report:read-kept`, one `stash:entries`.
7. A restarted repair that stops. Rows `RESTART`; `RESUMED`; the entries give `[mine(), (sha(S), SUB)]`.
   - (a) `f.red_briefs` gives `[None]` (the repair's RED brief read): exactly `orq refused: no RED brief (.shipcraft/briefs/red.md)`, Why `the repair RED's prompt starts with Shipcraft's RED brief`, Next `rn(1, KEPT)`. The progress ends with the set-aside line. No line starts `orq: green final message:` or `orq: repair red`. The rows written are red 3 start and red 3 end `failed` with no session (`exit_code()` `None`, `session_id()` `None`). No `run` call.
   - (b) (boundary) The session leaves nothing (step 8's dirty read gives `[]`, HEAD still `R`): exactly item 037's W7 (nothing): `the repair red session changed nothing (codex, exit 0)`, Why `no commit after <R> and no change in the working tree; its final message above may say why`, Next `rn(1, KEPT)`. Red 3's end row is `refused` with the session. No line starts `orq: green final message:`. No `redo`, `stage_all`, `commit:` or `stash:restore` call.
8. The count after a restarted repair. Criterion 4 (a)'s setup, but heads `[R, R, F1, F1, F1, F1]` (GREEN 2 does not commit, as item 037 criterion 13 sets it), GREEN 2's facts dirty read gives `[GREEN_PATH, WRONG_TEST_FILE]`, and `RepairFake`'s `reads` are `[Ok(None), Ok(Some(rep()))]` (GREEN 2's step 4a read, then its step 9a read). `keep_report` keeps its default path.
   - The result is exactly W3: `orq refused: the green session reported a wrong test after orq's repair: t::b`, Why `orq ran 1 repair(s) since the RED of lock <LOCK>, and it runs one per RED; this one needs a person`, Next `read the report in /work/project/.git/orq/items/002/wrong-test/green-2.json and the item file; repair the test by hand as AGENTS.md says, or fix the item file on main and start over with git switch main && git branch -D <B>`.
   - The journal's rows (read ones and written ones) give `repairs_since_red` 2. The last row is green 2's `wrong_test` end. There is no `stash:push` call.

### In `orq-core`, the redo commit (`crates/orq-core/tests/repair_redo_commit.rs`)

`DONE(stash)` = `prior(stash)` then red 2 end `refused` with `session()` and `red_commit` `F1`. `OKDONE` = `prior(None)` then red 2 end `ok` with lock `LOCK` and `red_commit` `F1` (a stop after that row and before GREEN 2's start). "The twin" is `fixing` (no `with_repairs`) on a second, identical setup with the same rows. `rule_b(first)` is the locked `repair_closed_lock.rs`'s `rule_b()`, copied, with `first` in place of `orq-wrong-test.json` in its Why.

9. The end row records the redo commit. `reporting()` and `RepairFake::reporting` as item 037 criterion 17 sets them.
   - (a) W10 (item 037 criterion 17, the missing stash): the last row is red 2 end `refused` with `red_commit()` `Some(F1)`. The refusal is item 037's, with Next `nextc(4)`.
   - (b) W11 (the conflicting restore): the same row. The refusal is What `orq could not restore stash <S>`, Why `git stash apply: exit 1: no changes added to commit`, Next `W11DONE`.
   - (c) (boundary) Item 037 criterion 16's case 6 (W9, `HEAD's commit <F1> does not change <LOCK>`): the last row is red 2 end `refused` with `red_commit()` `None`.
   - (d) (boundary, the stray directory) Step 8's dirty read (`reporting()`'s sixth dirty entry) gives `[TEST, "orq-wrong-test.json/x"]`: exactly What `the repair left no redo commit of lock <LOCK> on <B>`, Why `the repair left orq-wrong-test.json/x; a repair rewrites only <LOCK> and the tests`, Next `rn(1, KEPT)`. No `redo`, `stage_all` or `commit:test: repair the RED for item 002` call. The last row is red 2 end `refused` with `red_commit()` `None`.
   - (e) Step 10's stash read (`RepairFake::reporting`'s fourth entries read) gives `Err(fail("git stash list", "exit 128"))`: the refusal's What is `git stash list failed during the wrong-test repair`; the last row is red 2 end `refused` (the session exited 0) with `red_commit()` `Some(F1)`.
10. A finished repair opens the PR. `resumed_pr(false)` (today's run resumes at pr with lock `LOCK`); the ancestor read gives `true` (the run with repairs makes one more `contains:<F1>` read than its twin, so its `ancestor` queue holds one more `true`); `report:read` gives `Ok(None)`.
    - (a) Rows `DONE(Some(sha(S)))`; the stash entries give `[mine()]`. The result, the progress and the rows equal the twin's. The call log equals the twin's with `contains:<F1>`, `stash:entries` and `report:read:/work/project` inserted, in that order, right before the `orq: item 002: A title` entry, and no `report:kept` call.
    - (b) Rows `OKDONE`: the same, with only `contains:<F1>` and `report:read:/work/project` inserted.
11. Boundaries of criterion 10. In each: no `pr` or `pull_request` call, no `orq: item 002: A title` line, and no row written.
    - (a) The stash entries give `own()`: exactly `R1("green attempt 1 reported t::b as a wrong test, and the repair commit <F1> is on <B>, but stash <S> still holds the GREEN's work; orq opens no PR while the GREEN's work is set aside", "check whether the commits on <B> already hold the work in <S> (git stash show --include-untracked -p <S>); if they do, or the GREEN that closed the lock replaces it, drop the entry (git stash drop stash@{<n>} with the n git stash list shows for it) and run orq run again, which opens the PR if nothing else stops it; otherwise git stash apply <S>, finish the item by hand on <B> and open the PR with shipcraft pr")`, `<n>` written literally as `<n>`. No `report:` call.
    - (b) The ancestor read gives `false`: exactly `R1(CLOSED)`. No `stash:` and no `report:` call.
    - (c) `report:read` gives `Ok(Some(rep()))` (entries `[mine()]`): exactly item 038's R2 (report): What `item 002 has orq-wrong-test.json at the top of /work/project, and its lock closed on <B>`, Why `the file reports t::b as a wrong test; orq opens no PR for a GREEN that reported a wrong test`, Next `r2next()` (copied from the locked `repair_closed_lock.rs`).
    - (d) Rows `prior(Some(sha(S)))` then red 2 end `refused` with no `red_commit`: exactly `R1(CLOSED)`; no `contains:`, `stash:` or `report:` call (item 037's behavior). The same rows with the first dirty read `[WRONG_TEST_FILE]`: exactly `rule_b("orq-wrong-test.json")`, and no `report:` call (the gate stays `Off`).
    - (e) Rows `DONE(Some(sha(S)))` with the first dirty read `[WRONG_TEST_FILE]` and `report:read` giving `Err(fail("orq-wrong-test.json", "orq-wrong-test.json is not a JSON object with the strings test and reason"))`: exactly item 038's R2 (unreadable), not item 013's rule (b). There is no `contains:` call.
    - (f) Rows `DONE(Some(sha(S)))` and the stash entries read gives `Err(fail("git stash list", "exit 128"))`: exactly `orq refused: git stash list failed`, Why `exit 128`, Next `TOOLNEXT`. No `report:` call.

### In `orq-core`, step 0 and a directory (`crates/orq-core/tests/repair_report_dir.rs`)

`w2rows`, `r2next` and `rule_b` of the locked `repair_closed_lock.rs`, copied, with `rule_b(first)` as criterion 9's file has it. `DIR` = `orq-wrong-test.json/x`. `NOTREG` = `Err(fail("orq-wrong-test.json", "orq-wrong-test.json is not a regular file"))`.

12. `repairing` on `resumed_pr(false)`, rows `w2rows(false)`, `RepairFake::empty`.
    - (a) The dirty paths `[DIR]`; `report:read` gives `NOTREG`. The result is exactly R2 (unreadable): What `item 002 has orq-wrong-test.json at the top of /work/project, and its lock closed on <B>`, Why `orq-wrong-test.json is not a regular file; orq opens no PR for a GREEN that left a report`, Next `r2next()`. Exactly one `report:read:/work/project` call.
    - (b) Rule (d2)'s facts as item 038 criterion 5 case 4: dirty `[]`, committed `[LOCK, TEST, DIR]`, `head_paths` `[GREEN_PATH]`, and `NOTREG`: exactly (a)'s R2.
    - (c) (boundary) The dirty paths `[orq-wrong-test.jsonx/y]`: exactly `rule_b("orq-wrong-test.jsonx/y")`, and no `report:` call.
    - (d) (boundary) The dirty paths `[docs/orq-wrong-test.json/x]`: exactly `rule_b("docs/orq-wrong-test.json/x")`, and no `report:` call.
    - In each: no `orq: item 002: A title` line, no `pr`, `run` or `stash:` call, and no row written.

### In `orq-cli` (`crates/orq-cli/tests/run_repair_resume.rs`)

The setup is the locked `run_repair_gaps.rs`'s `prepare_repair(c, false)`, copied with its helpers (`invoke`, `red_lines`, `report_path`, `journal`, `stash_id`, `edit_codex`, `signal_next`, `Guard`, `prepare_signal`, `stop_repair`, and what they call), with the changes each criterion names. `<kept>` = `report_path(c)`. `PRFAIL` = `orq refused: shipcraft pr failed`, `Why: exit 97`, `Next: check gh pr view item/002-rounds-and-sha (shipcraft pr may have pushed the branch and opened its PR), fix what failed, then run shipcraft pr on item/002-rounds-and-sha again and merge the PR yourself` (item 038 criterion 15's stderr).

13. A signal during the repair RED, then a restart that finishes the repair under a person's entry. As `prepare_signal(c, 0)` (its `tmp` folder included), but the wait it inserts in the repair branch is wrapped in `if [ ! -e '<case root>/slept' ]; then touch '<case root>/slept'; <the wait>; fi` (written on separate lines, since the wait ends with a newline), so it waits only on the first repair RED. The first `orq run` is stopped as in item 038 criterion 16 (`stop_repair`), with the same stdout and stderr.
    - Then the test writes `notes.txt` in the project and runs `git stash push -q --include-untracked -m mine`.
    - A second `orq run <project> 002`: exit 1, stderr exactly `PRFAIL`.
    - Its stdout starts exactly with `orq: item 002: CI and review rounds, tied to the commit SHA (0.1 Pilot)`, `orq: resuming item 002 at repair on item/002-rounds-and-sha`, `orq: set aside: stash <S>; report kept at <kept>`, `orq: repair red started: codex (gpt-6.1-sol, effort medium)`, `orq: repair red ended: exit 0`, `orq: shipcraft red --redo: redone <LOCK>`, `orq: commit: test: repair the RED for item 002`, `orq: red repaired: lock <LOCK> at <F>`, `orq: restored: stash <S>`, `orq: green started: codex (gpt-6.1-sol, effort medium)`, where `<F>` is the commit whose subject is `test: repair the RED for item 002`. Later it holds, in order, `orq: commit: feat: GREEN for item 002` and `orq: green committed: lock <LOCK> closed`.
    - The rows the second run wrote start with red 3 start (`"repair":{"stash":"<S>"}`), then red 3 end `ok` with `red_commit` `<F>`, then green 2 start. `git stash list --format=%gs` is exactly `On item/002-rounds-and-sha: mine`; `git status --porcelain` prints nothing. `repair.prompt` holds `Test: demo::red_case` and `The item says 4.`. `codex.runs` is five `run` lines.
14. (boundary of 13) A signal during the restarted repair RED. `prepare_signal(c, 0)` unchanged (the repair RED waits on every run). After the first stop, the test removes `<case root>/codex.ready`, starts `orq run` again with the copied `Guard`, waits for `guard.ready("codex")` and sends SIGINT to `orq run` alone.
    - Exit 130. Stdout is exactly `orq: item 002: CI and review rounds, tied to the commit SHA (0.1 Pilot)`, `orq: resuming item 002 at repair on item/002-rounds-and-sha`, `orq: set aside: stash <S>; report kept at <kept>`, `orq: repair red started: codex (gpt-6.1-sol, effort medium)`.
    - Stderr is exactly `orq refused: orq run was interrupted`, `Why: orq got SIGINT during the red session (codex) of the wrong-test repair and stopped that session's process group`, `Next: ` and `signal_next(BRANCH, Some(<S>), None, <kept>)`.
    - The journal's last two rows are red 3 start with `"repair":{"stash":"<S>"}` and red 3 end `interrupted`. `git stash list --format=%H%x09%gs` is exactly `<S>`, a tab, `SUB`. `git status --porcelain` prints nothing.
15. W10, a GREEN by hand, then the PR. `prepare_repair(c, false)`, with the fake `shipcraft red --redo` branch running `git stash drop -q || exit 97` before it copies the redone lock.
    - The first `orq run`: exit 1. Stderr is exactly `orq refused: stash <S> is no longer in git stash list`, `Why: orq restores only its own entry, by id, after it checks the list`, `Next: the repair commit <F> is on item/002-rounds-and-sha; stash <S> is no longer in git stash list (git fsck --unreachable may still find it), and the GREEN's report is in <kept>; then, if git stash list shows "<SUB>", git stash apply that entry, drop it and finish the GREEN by hand (its commit closes the lock) and open the PR with shipcraft pr; otherwise run orq run again for a new GREEN from the repair commit`, where `<F>` is `git rev-parse HEAD` after the run. The journal's last row is red 2 end `refused` with `"red_commit":"<F>"`.
    - The test writes `crates/demo/src/green.rs` as the fake GREEN does, runs `git add crates/demo/src/green.rs` and `git commit -q -m 'feat: GREEN for item 002'` (the post-commit hook closes the lock).
    - The test rewrites `<case root>/bin/gh`. It still records its arguments in `gh.calls`. For `pr view` it writes `no pull requests found for branch item/002-rounds-and-sha` to stderr and exits 1; for anything else it exits 97.
    - The second `orq run`: exit 1, stderr exactly `PRFAIL`. Stdout holds `orq: resuming item 002 at pr on item/002-rounds-and-sha`. `gh.calls` starts with the lines `pr`, `view`, `item/002-rounds-and-sha`. `shipcraft.calls` gains a `pr` line. `codex.runs` gains no line.
16. A directory report. `prepare_repair(c, false)`; the fake GREEN 1, as item 038 criterion 13's, commits `crates/demo/src/green.rs` (the hook closes the lock) and then, instead of the file, runs `mkdir orq-wrong-test.json` and writes `orq-wrong-test.json/note.txt`.
    - The first `orq run`: exit 1, stderr exactly W2 with Why `orq-wrong-test.json is not a regular file; orq commits no GREEN that left a report` (item 038 criterion 13's What and Next). `git status --porcelain` is exactly `?? orq-wrong-test.json/`.
    - The second `orq run`: exit 1, stderr exactly R2 (unreadable) with `<root>` the project as item 038 criterion 13 shows it and Why `orq-wrong-test.json is not a regular file; orq opens no PR for a GREEN that left a report`. Stdout has no line that starts `orq: resuming`, `orq: shipcraft pr started` or `orq: green started`. `shipcraft.calls` gains no `pr` line. The journal has as many rows as after the first run. `orq-wrong-test.json/note.txt` is still there.

Which case is which rule's boundary (red.md's "two cases per rule"):
- criteria 1 to 3 carry their own;
- criteria 5 (b) and 6 are criterion 4's other side (an unrecorded entry, a missing or unreadable report, a gone stash, no set-aside, W3's state, a stop with a session, a failed list read, another lock, no RED commit); 4 (c) and (d) are the other two resumable ends; criterion 7 is the restarted repair's stops before and after the session; criterion 8 is the count's run side (criterion 1);
- criterion 9 (c) is the before-`red repaired` side, and (d) the step 8 match's; criterion 11 is criterion 10's other side; locked `run_repair.rs` criterion 19 case 3 is W11's unchanged ending, the other side of 9 (b);
- criterion 12 (c, d) are the step 0 match's;
- criteria 13 to 16 are the binary's side of criteria 4, 4 (signal), 9 and 10, and 12; criterion 14 is criterion 13's.

### Locked cases the change could affect

Two change in place. The RED makes both edits.
- `crates/orq-cli/tests/run_repair_gaps.rs`, `signal_in_repair_names_stash_and_report_and_restart_preserves_both` (item 038 criterion 16): the restart is removed. The edit removes the `let red = c.git(&["rev-parse", "HEAD"]);` line (otherwise unused), and every statement from `let next = format!(` to the end of the function: the `next` text, `let out = invoke(&c);`, its exit-code and stderr assertions, `assert_eq!(journal(&c), rows);` and the last `git stash list` assertion. Every assertion of the first run stays. The function keeps its name (open decision (e)). After the edit it passes, before and after the GREEN.
- `crates/orq-core/tests/run_repair.rs`, `missing_stash_and_conflicting_restore_stop_after_redo_without_new_green` (item 037 criterion 17): in the conflict branch, `&restore_next()` becomes `&restore_next_recorded()`. `restore_next_recorded()` is a new helper added right after `restore_next()` in the same file; it returns `W11DONE`. `restore_next()` stays for criterion 19 case 3. After the edit the function fails until the GREEN, as a RED case does.

None other changes, and none is expected to fail:
- `run_repair.rs` criterion 18 cases 0 to 2: their `RepairFake` has no `kept_report`, so the default `Ok(None)` gives item 037's R1 with one `stash:entries` (case 1: none, it has no repair start row) and no `report:` call. Case 3 (another lock) reads nothing new. Case 4 (closed lock, no `red_commit` on any end row): R1, no read.
- `run_repair.rs` criterion 13 (`repair_cap_counts_across_runs_and_within_one_run`): `repaired_reports_since_red` gives 1 for both of its runs, as `repairs_since_red` did.
- `run_repair.rs` criterion 16 and criterion 17's missing-stash branch: they check the last end row's phase, attempt and result, and W10's Next, which does not change; the new `red_commit` on W10's row does not change them. Criterion 19 resumes with HEAD past `R`, and its case 3 has no `red_commit` recorded: unchanged.
- `wrong_test.rs`: `repairs_since_red` and `pending_repair` keep their results; the new methods are not called there.
- `repair_closed_lock.rs`, `repair_pack_run.rs` and `interrupted_repair.rs`: no pending repair with a recorded redo commit, no path under `orq-wrong-test.json/`, no restart at the RED commit.
- `run_repair_gaps.rs` criteria 13 to 15, 17 and 18: no restart before a redo commit (13 and 14 have no pending repair).
- `orq-cli` `run_repair.rs`: its repair runs end in one `orq run`; none runs a second `orq run` after a repair RED stopped before its redo commit. `run_interrupt*.rs`, `queue_signals.rs` and the resume tests write no repair rows.
- `wrong_test_file.rs`: `read` is unchanged.
- `orq-arch`'s blueprint case: no crate or dependency is added.

## Expected size

16 new test cases (test functions) are planned, plus two locked functions edited in place, so 18 count toward the cap of 24. A case is one `#[test]` function; a criterion's lettered sub-cases run in it, each on fresh fakes or a fresh case folder. Budget per criterion, in functions:
- criteria 1, 2: 1 each (2);
- criterion 3: 1;
- criteria 4 to 8: 1 each (5);
- criteria 9 to 11: 1 each (3);
- criterion 12: 1;
- criteria 13 to 16: 1 each (4);
- the two edited locked functions: 2.

That is 18. The RED may split criterion 4 (packs, crash) or 6 into two functions each, up to 22, within the task's 24. If it cannot cover a criterion within 22, it stops before `shipcraft red` and reports. If this slice must shrink, criteria 14, 4 (b), 7 (b) and 11 (e) go first, in that order; criteria 4 (a), 6, 10, 12, 13 and 15 stay.
