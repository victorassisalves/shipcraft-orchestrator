# Item 042: small fixes: a report named in another letter case stops the restart, and a slot take unlocks the files it does not keep (0.2 Flow)

Area: resume, run, git, journal, slots

Fixes release: shipcraft-orchestrator-v0.5.0

One small-fixes item from the follow-up list (AGENTS.md: "Small fixes from one request go in one PR"). Two defects are fixed. First, orq matches `orq-wrong-test.json` only in lower case in the paths git lists, while the report read finds the file in any case on macOS. Second, a slot take that does not keep a slot file closes it without unlocking it, so a child process that another thread starts at that moment keeps the lock alive for a while. One flaky locked test is also repaired in place.

Status: draft by Claude for the RED. Victor delegated the delivery of the 0.2 items autonomously. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: this item takes the task's points 2 and 3. Point 1 (the FIFO) is already fixed on main by item 034 (738d1e6), so it gets no criterion; a narrow race stays (Limits). Points 4 and 5 are already fixed by item 035 (640af57). Points 6, 7 and 8 are listed for later items, each with its reason (Choices 9 to 11).
- choice 2: one rule for the report's name. A path names the report when its first component equals `orq-wrong-test.json` ignoring ASCII case, with `ſ` (U+017F) read as `s` (APFS folds it). Step 0 of item 038 and the repair's stray check call it. `GitCli::stash_push` follows the same rule with git's pathspec magic: its pathspec matches the top-level name in any ASCII case, and a directory of that name, as core's first-component rule does.
- choice 3: the fix of point 3 has two parts. The locked `slot_probe.rs` gets an in-place edit of its two lock helpers. `SlotFiles::try_take` unlocks every file it does not keep before it closes it. The second part also ends the flakes of the locked `slot_files.rs` (fact 7).
- choice 4: the RED runs `shipcraft red --fix --fixes-release shipcraft-orchestrator-v0.5.0`, which orq builds from this file's `Fixes release:` line (item 040). Every defect here shipped. The oldest is the slot take (item 025, v0.5.0). One lock records one release, so the PR body names the others: v0.12.0 for `stash_push` and the repair's stray check (item 037), v0.13.0 for step 0 (item 038), and v0.14.0, where item 039 moved the stray check to `is_report_path` and added the directory form.
- choice 5: additive only. No public signature changes. No new crate, no new dependency, no `Cargo.toml`, `Cargo.lock` or blueprint change. Two locked functions change in place, under their own names (criterion 6). Items 007, 032, 036, 038 and 039 did the same.

Open decisions for Victor, raised in the PR:
- (a) choice 2 on a case-sensitive file system (Linux, CI). A file like `Orq-Wrong-Test.json` there is a different file from the report. Step 0 now reads the report for it. The read finds nothing (`Ok(None)`), and item 013's rule (b) follows, as today (criterion 2 (a)). The repair's stray check now refuses it (W9). `stash_push` now unstages it before the push, and the stash still takes it as untracked. All three fail closed or keep the work. On such a file system, W9's Next does not say the file is safe to move: the user moves `Orq-Wrong-Test.json` out of the checkout and runs `orq run` again. This item changes no Next text (pinned).
- (b) criterion 5 is a timing test. Before the GREEN, sub-cases (a), (b) and (d) fail with high probability (each 3 runs of 3 on this Mac, with hundreds of `WouldBlock` each). After the GREEN they cannot fail, on macOS or Linux: every lock `judge` takes is unlocked before its file closes. GitHub's test job (nextest, ubuntu-latest) runs them on Linux in the PR; that run is the Linux check. Before the GREEN they are measured on this Mac only, where `shipcraft red` and `shipcraft ci` run. Each runs about 2 s.
- (c) the other locks, by reading the code at eb166b2: the queue lock (`queue_lock.rs`), the run lock (`orq-adapter-journal/src/lib.rs`) and the item-lock take (`item_locks.rs`) call `unlock()` on every path that holds a lock. One place releases a lock by close only: `ItemLockFiles::probe` (`item_locks.rs`, after `try_lock_shared` returns `Ok`). A lingering copy there can only delay an item-lock take (`ItemLockTake::Read`, retried, at worst the "is busy" refusal), which fails closed. It is left for a later item with criterion 5's method.

The file is `docs/items/item-042-small-fixes.md`, so the branch is `item/042-small-fixes`.

Sources. The follow-up list (`shipcraft-orchestrator-notes/followups.md`, read in full), AGENTS.md, `.shipcraft/briefs/red.md` ("two cases per rule"), item 020 (structure), items 025 (slot files), 028 (`probe_slot` and the locked `slot_probe.rs`), 034 (the FIFO), 035 (start areas and the take's text rule), 036 (the orphan item-lock rule), 037 to 039 (the wrong-test repair, step 0 and the stray check) and 040 (`Fixes release:`, T1r). Code read at eb166b2: `crates/orq-core/src/pr/journaled/resumable/repairs.rs`, `crates/orq-core/src/repair.rs`, `crates/orq-core/src/lib.rs` (step 9a), `crates/orq-adapter-git/src/lib.rs` (`stash_push`), `crates/orq-adapter-item-files/src/lib.rs` (`read_report`), `crates/orq-adapter-item-files/src/queue_file.rs`, `crates/orq-adapter-journal/src/slots.rs`, `crates/orq-adapter-journal/src/item_locks.rs`, `crates/orq-adapter-journal/src/queue_lock.rs`, and `crates/orq-cli/src/main.rs` (`item_lock`, `GatheredFacts::gather`). Items 001 to 041 are on main at eb166b2 (v0.16.0).

## Discovery card

- Problem:
  - On macOS (case-insensitive APFS), a GREEN that leaves `Orq-Wrong-Test.json` is read as the report by step 9a: `ItemFiles::read` opens `<root>/orq-wrong-test.json`, and the file system finds the file. But git lists the path as `Orq-Wrong-Test.json` (fact 1). On a restart, item 038's step 0 compares names exactly and misses it. Item 013's rule (b) then refuses, and its Next says to stash the tree. The stash hides the report, and the next restart opens the PR. A committed `Orq-Wrong-Test.json` meets rule (d2) instead of R2 (fact 4).
  - The repair's stray check (items 037 and 039) has the same exact match. A repair RED that leaves `Orq-Wrong-Test.json` gets it into the redo commit.
  - `GitCli::stash_push` unstages the report with the pathspec `:(top,literal)orq-wrong-test.json`. It does not match a staged `Orq-Wrong-Test.json`. The stash then holds the report, and the restore puts it back at the top (fact 2).
  - `SlotFiles::try_take` locks each slot file it judges. When the slot is not free, or cannot be judged, it closes the file without `unlock()`. A child process that another thread of the same process starts at that moment holds a copy of the open file until its exec. The lock lives on in that copy. A take right after sees the slot taken (fact 6). The locked `slot_files.rs` fails 17 runs in 200 for this reason (fact 7).
  - The locked `slot_probe.rs` has the same pattern in its own helpers: `hold` and `read_lock` drop their lock by close. Its test 14 spawns processes while test 13 drops a held lock. `missing_empty_and_live_slots_are_read_without_changes` then fails at line 139, 24 runs in 400 (fact 5).
- Success signal:
  - With fakes, a restart that sees `Orq-Wrong-Test.json` or `ORQ-WRONG-TEST.JSON/x` among the dirty paths, or `Orq-Wrong-Test.json` among the committed paths, refuses R2 and reads the report once.
  - A repair RED that leaves `Orq-Wrong-Test.json` is refused W9, with no redo and no commit.
  - In a real repository, a staged and moved `Orq-Wrong-Test.json` is not in the stash `stash_push` makes.
  - While another thread starts a child process in a loop, a fresh open of a slot file can always lock it right after a take that did not keep it.
  - `slot_probe.rs` and `slot_files.rs` pass 400 runs in a row (fact 8).
- Out of this item: see Choices 8 to 11 and Limits.
- Process:
  - The RED writes three new test files: `crates/orq-core/tests/repair_report_case.rs`, `crates/orq-adapter-git/tests/git_stash_report_case.rs` and `crates/orq-adapter-journal/tests/slot_take_unlock.rs`. It needs no stub: no public item changes.
  - The RED also edits two helpers of one locked test file (criterion 6, "Locked cases").
  - Before `shipcraft red`, the RED runs `cargo test -p orq-adapter-journal --test slot_take_unlock` and sees criterion 5 (a), (b) and (d) fail with a non-zero `WouldBlock` count. If one passes, the RED runs it twice more. If it never fails, the RED stops and reports it; it does not lock it as a control. Criterion 5 (c) is a control and passes.
  - Before the GREEN, `slot_files.rs` (`probe_error_preserves_holder_but_does_not_hide_later_free_slot`, `dead_orphan_is_held_by_live_session_and_reclaimed_when_session_ends`) and the unedited `slot_probe.rs` can fail by facts 5 and 7. A failure there in the RED's runs is that flake: run again once. Any other failure is real.
  - The RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`, then `shipcraft red --fix --fixes-release shipcraft-orchestrator-v0.5.0` (choice 4). orq builds that command from the `Fixes release:` line when it runs the RED. The tests, the edited test and the lock go in one commit, `test: RED for item 042`.
  - The GREEN changes the private `is_report_path` and `judge`, and the body of `GitCli::stash_push`, and makes one commit.

## Measured for this item

Checked on 2026-12-08 (UTC) on macOS 27.2 (APFS) with rustc 1.99.1, cargo 1.99.1 and git 2.54.0 (Apple Git-157). Facts 1 and 2 ran in a throwaway repository. Facts 3 to 9 and 11 ran in scratch copies of the tracked files at eb166b2 (`git archive`), with their own target folders. All were deleted afterwards. Nothing ran in the real checkout but reads. No agent, no `shipcraft` and no `gh` ran.

1. Case on APFS. `git init` set `core.ignorecase` to `true`. With `Orq-Wrong-Test.json` untracked, `git status --porcelain=v1 -z --untracked-files=all --no-renames` (`changed_paths`) printed `?? Orq-Wrong-Test.json`. Reading `orq-wrong-test.json` read that file. With a directory `ORQ-WRONG-TEST.JSON/x`, `changed_paths` printed `?? ORQ-WRONG-TEST.JSON/x`, and `orq-wrong-test.json` was a directory to the file system. A file created as `orq-wrong-te\u{17F}t.json` (U+017F, LONG S) was also found as `orq-wrong-test.json`: APFS folds some non-ASCII letters to ASCII ones.
2. The stash pathspec.
   - `Orq-Wrong-Test.json`, `a`, `new.txt` and `docs/Orq-Wrong-Test.json` staged, then `orq-wrong-test.json` moved out of the checkout (as the journal adapter moves the report). `git status --porcelain` showed `AD Orq-Wrong-Test.json`.
   - With `git reset -q -- ':(top,literal)orq-wrong-test.json'` (today's `stash_push`), then `git stash push --include-untracked`: `git stash show --include-untracked --name-only stash@{0}` printed `Orq-Wrong-Test.json`, `a`, `docs/Orq-Wrong-Test.json`, `new.txt`. `git stash apply` of that entry gave `A  Orq-Wrong-Test.json` and the report's text back at the top.
   - With `':(top,icase,literal)orq-wrong-test.json'` instead, git accepted the pathspec, and the stash held `a`, `docs/Orq-Wrong-Test.json`, `new.txt`. The same held with `core.ignorecase` set to `false`.
   - Git on CI (`ubuntu-latest`) is first run by GitHub's test job in the PR (criterion 4).
3. The code at eb166b2.
   - `is_report_path` (`repairs.rs` line 114) is `path == WRONG_TEST_FILE` or `orq-wrong-test.json/` followed by anything. `report_before_rules` (step 0) and the repair's step 8 stray check (line 578) call it. Step 0 then calls `top_report`, which reads `<root>/orq-wrong-test.json` through `WrongTestFiles::read`.
   - `GitCli::stash_push` (`orq-adapter-git/src/lib.rs` line 881) resets `:(top,literal)orq-wrong-test.json`, then runs `git stash push --include-untracked -m <message>`. `GitCli` runs git with the project root as its folder.
   - `SlotFiles::judge` (`slots.rs` lines 41 to 87) opens the slot file read-write, takes `try_lock`, reads the text and judges it. After `try_lock` succeeds, it returns without `unlock()` in four ways: the `?` on `read_to_end`, the `Err` for a text with no final `\n`, the `?` on `self.left(..)` (a holder line orq did not write, or a failed session probe), and the `Left::Group | Left::Session` arm. The comment there says so. `release_file`, used by a slot guard, calls `unlock()`. `probe_path` calls `unlock()` after its shared lock.
4. Step 0 with fakes. A scratch core case on `resumed_pr(false)` with rows `w2rows(false)` (as the locked `repair_report_dir.rs`) and the report read giving `NOTREG`:
   - today, the dirty paths `[Orq-Wrong-Test.json]` and `[ORQ-WRONG-TEST.JSON/x]` each gave `rule_b(<path>)` with no read. The committed paths `[LOCK, TEST, Orq-Wrong-Test.json]` with `head_paths` `[GREEN_PATH]` gave `item/002-rounds-and-sha has commits after lock .shipcraft/locks/66a3beb6a1da.json closed` (rule (d2)), with no read;
   - with the first component compared ignoring ASCII case, those three gave R2 with exactly one `report:read:/work/project` call. With the read giving `Ok(None)` and the dirty paths `[Orq-Wrong-Test.json]`: `rule_b("Orq-Wrong-Test.json")` after one read. `[Orq-Wrong-Test.jsonx/y]` and `[docs/ORQ-WRONG-TEST.JSON]` gave `rule_b(<path>)` with no read, before and after.
   - The repair with fakes (`reporting()`, `RepairFake::reporting`, the sixth dirty read `[TEST, <path>]`): with the change, `Orq-Wrong-Test.json` and `ORQ-WRONG-TEST.JSON/x` each gave W9 with Why `the repair left <path>; a repair rewrites only <LOCK> and the tests` and Next `rn(1, KEPT)`, with no `redo` and no commit. `docs/Orq-Wrong-Test.json` went on to `redo` and `commit:test: repair the RED for item 002`.
5. The `slot_probe.rs` flake. 400 runs of the test binary (both tests in parallel): 24 failed, every time `missing_empty_and_live_slots_are_read_without_changes` at line 139 (`other.try_take(Session, 1, &d).unwrap().unwrap()` found `None`). That take comes right after `_held` (from `hold`) is dropped. 400 runs of that test alone: 0 failed. With `hold` returning a guard that calls `unlock()` on drop: 0 failed in 800 runs of both tests. With only the product change of fact 6 and the helper unchanged: 27 failed in 400.
6. A take that does not keep the file. A scratch test wrote `garbage` (no final newline) into `session-1.lock` and, in a 2 s loop, called `try_take(Session, 1, <root>)`, then opened the file read-write and tried `try_lock`. A second thread started `/usr/bin/true` in a loop (stdin, stdout and stderr null).
   - Today: about 50,000 takes, about 2,300 children, and 282 `WouldBlock` (136 to 146 in three earlier runs, plus 268 to 290 takes that returned `Ok(None)`, the slot seen taken).
   - The same with a holder line of a live process group (a `/bin/sleep 30` the test started with `process_group(0)`): about 2,150 takes, 144 `WouldBlock`.
   - The same two with no second thread: 0 `WouldBlock`.
   - With `judge` calling `unlock()` before it drops a file it does not return: 0 `WouldBlock` in both, with the second thread.
7. The `slot_files.rs` flake. 200 runs today: 17 failed, in `probe_error_preserves_holder_but_does_not_hide_later_free_slot` (line 79, the probe's calls) and `dead_orphan_is_held_by_live_session_and_reclaimed_when_session_ends` (line 92, "a slot is free"). Both follow a take that judged slot 1 not free. With fact 6's change: 0 failed in 400.
8. With fact 6's change and fact 5's helper edit: `slot_files.rs`, `slot_probe.rs` and `slot_take_text.rs` each passed 400 runs in a row.
9. With all three changes of Behavior in the scratch copy, every case of `orq-core`, `orq-adapter-git` and `orq-adapter-journal` passed (475 cases, plus two scratch cases), and every case of `orq-cli`, `orq-adapter-item-files` and `orq-arch` passed (240 cases), in one run each.
10. The follow-up list, checked against main at eb166b2:
    - the FIFO at the queue path: closed by item 034 (738d1e6). `read_bytes` checks `fs::metadata(..).is_file()` before the open; `queue_file_fifo.rs` locks it. A swap of the path for a FIFO between `metadata` and `open` still blocks (Limits).
    - a merged PR after the lock closed, `orq run` refusing "commits after lock closed": closed by item 034 (738d1e6).
    - item 022's note on repeated `ItemFacts`: closed by item 028 (b11222c), whose `gather_project` builds one `ItemFacts` per item.
    - `shipcraft red --fix` in orq's RED step: closed by item 040 (f99f066).
    - a GREEN that reports a wrong test but exits 0 with files, and the repair orq could not run: closed by item 037 (6cd86bd), step 9a.
    - GitHub Actions' `startup_failure` on PR 37: not code; PR 37 merged as 738d1e6.
    - spec-04's `--queue` bullet between `--notify` and its example: closed by item 033 (936b829); the bullet now follows the example.
    - item 026's relative `--queue` path: closed by item 030 (254745e), its choice 12 and fact 7, and the spec-04 line.
    - item 027's areas read from the main checkout's working tree: closed by item 035 (640af57), fix 1 (`start_areas`, called from `item_lock` in `main.rs`). Item 035's open decision (d), the planner's areas for a fresh item, stays open.
    - item 028's open decisions (a) to (d): (b) closed by item 035 (fix 2); (a), (c) and (d) are Victor's, not code fixes.
    - item 028's `holder_line` widening: closed by item 035 (640af57), choice 7. `judge` checks the final `\n` before `holder_line`, so `try_take` keeps item 025's text; `probe_slot` keeps item 028's text on purpose.
    - item 030's `children.rs` temp root without a counter: closed in item 030's PR (254745e); `Case::new` has a static `AtomicUsize`.
    - item 030's orphan item-lock rule: open (point 6, Choice 9).
    - item 037's two shoulds: closed by item 038 (6dd2be0): `report_before_pr`, and `git_stash_staged.rs` criterion 11.
    - item 038's scope list: closed by items 038 and 039 (a475289).
    - item 038's skeptic note on the `(None, Some(H))` Next: open (point 8, Choice 11).
    - item 038's directory named `orq-wrong-test.json`: closed by item 039 (a475289), its choice 9.
    - item 039's case mismatch: this item.
    - item 040's nits (line K and T1r overlap; T1r's "run again" without `--worktree`): open (point 7, Choice 10).
    - the `slot_probe` flake: this item.
    - item 041's doc line 572: closed by f52a920.
11. The `left()?` return. A scratch test as fact 6 with `garbage` and a newline (`garbage\n`) in `session-1.lock`: today, 3 runs of 3 had 250 to 353 `WouldBlock` in about 55,000 takes and 2,700 children, and 130 to 165 takes returned `Ok(None)` instead of the error. With every non-free return of `judge` unlocking first: 0 `WouldBlock` and every take an error, in 2 runs of 2. The error's detail is `cannot read <p>: not a slot holder orq wrote; empty it once no orq run holds it`.

## Choices

1. Scope (Status choice 1). Points 2 and 3 fit in 8 new cases and 2 edited ones. Point 1 needs no new code here: item 034 made the fix the list asked for, and its locked `queue_file_fifo.rs` covers it. The check-then-open race left by it is a Limit.
2. The name rule (Status choice 2).
   - A path names the report when the text before its first `/` (the whole path when it has none) equals `orq-wrong-test.json` once each `ſ` (U+017F) in it is read as `s` and ASCII case is ignored (char by char: same length in chars, each pair equal under `eq_ignore_ascii_case`, or the path's char is `'\u{17F}'` and the name's is `'s'`). So `orq-wrong-test.json`, `Orq-Wrong-Test.json`, `ORQ-WRONG-TEST.JSON/x` and `orq-wrong-test.json/x` match. `Orq-Wrong-Test.jsonx/y`, `docs/Orq-Wrong-Test.json` and `docs/orq-wrong-test.json/x` do not.
   - Why ASCII case and U+017F: a case-folding file system also folds U+017F to `s` (fact 1). U+212A folds to `k`, and the name has no `k`. No other folding or canonical decomposition lands on a letter of this name. So the rule matches every name APFS finds as the report, with no table.
   - Why not "read whenever a path matches by any rule": step 0 and the stray check take only paths git lists; the rule names the paths the report read finds on an ASCII case-folding file system.
   - The two callers keep their order and texts. Step 0 still reads only when no lock is open and a lock is among the committed paths. R2's texts name `orq-wrong-test.json`, whatever the path's case, as `read` does. W9's Why names the path as git listed it, as today.
3. `stash_push` takes the same rule with git's `icase` pathspec magic: `:(top,icase,literal)orq-wrong-test.json`. `top` keeps it to the top folder, `literal` keeps `*` and `?` as text, `icase` folds ASCII case. Like core's first-component rule, it also matches a directory of that name (`ORQ-WRONG-TEST.JSON/x`). A staged `docs/Orq-Wrong-Test.json` stays in the stash (fact 2). The rule exists twice, in core's private `is_report_path` and in this pathspec (Limits).
4. The take (Status choice 3). On every return of `judge` after `try_lock` succeeds but the free one, including the `?` returns from the read and from `left`, `judge` calls `unlock()` on the file before it drops it. The free one keeps the file and its lock, which the slot guard releases (with `unlock()`) as today. No text, no result and no order of calls changes. A take that keeps a slot is unchanged, so criterion 5 (c) checks that the lock of a kept slot still holds.
5. The probe (`probe_path`) already unlocks after its shared lock. It is unchanged.
6. The flaky locked test (Status choice 3). It is a test bug in a locked file. AGENTS.md protects the tests of the open lock. `slot_probe.rs`'s locks are all closed, the hook allows an in-place change of a test whose lock is closed (item 007 fact 1), and Shipcraft's CI accepts it (item 007 fact 8). Items 007, 032, 036 and 038 did the same. No case is renamed. The edit changes only the helpers `hold` and `read_lock`: each returns a guard whose `Drop` calls `unlock()`. The two test functions keep their names and every assertion. The edit cannot fail before the GREEN: it is a control. The product fix does not cure this flake (fact 5), so the edit is needed.
7. Criterion 5 is a timing test (open decision (b)). No deterministic test is possible without `unsafe` (a `pre_exec` hook), which the workspace forbids. The test counts its takes and its children, so a run that measured nothing fails. Each sub-case is its own test function with its own case folder and spawner, so the RED and nextest can run them alone.
8. Points 4 and 5 are closed by item 035 (fact 10). Item 035's open decision (d), the planner's areas for a fresh item, is a different change (it changes item 028's ports and view) and is not taken here.
9. Point 6 (item 030's orphan item-lock rule) is left for a later item. Item 036's fact 1 kept the rule on purpose: since item 032, after a stop, a rename of a project in the queue file and a restart, it is what keeps a new item from starting in an area that a still-running child of the old name holds. Skipping a lock that matches a live `StartedHere` changes behavior v0.7.0 shipped and needs its own design and doc.
10. Point 7 (item 040's T1r and line K) is left for a later item. T1r's Next is pinned exactly in `crates/orq-cli/tests/run_shipped_fix_resumed.rs` line 81, which lock `.shipcraft/locks/63ef616544dc.json` lists, though item 040's doc calls the file unlocked. The task allows a nit only without a locked break.
11. Point 8 (`interrupted_repair_refusal`'s `(None, Some(H))` Next) is left for a later item. Its exact text is pinned in `crates/orq-core/tests/fixtures/repair_signal_next.rs`, `crates/orq-cli/tests/run_repair_gaps.rs` (line 515) and `crates/orq-cli/tests/fixtures/repair_resume_support.rs` (line 508).

## Behavior

### The report's name (`orq-core`, `repairs.rs`)

`is_report_path(path)` is true when the text before its first `/` (the whole path when it has none) equals `orq-wrong-test.json` once each `ſ` (U+017F) in it is read as `s` and ASCII case is ignored (char by char: same length in chars, each pair equal under `eq_ignore_ascii_case`, or the path's char is `'\u{17F}'` and the name's is `'s'`). Nothing else changes in its two callers:
- Item 038's step 0 (`report_before_rules`): with no open lock and a lock among the committed paths, a dirty or committed path that names the report makes orq read `<root>/orq-wrong-test.json` through `WrongTestFiles::read`, as today. `Ok(Some(report))` is R2 (report). `Err(e)` is R2 (unreadable). `Ok(None)` goes on to item 013's rules (b), (d) and (d2), as today.
- Item 039's stray check in the repair's step 8: a dirty path that names the report, or a lock path other than the reported lock, is W9, as today.

### `GitCli::stash_push` (`orq-adapter-git`)

Before the push, it runs `git reset -q -- :(top,icase,literal)orq-wrong-test.json` (one argument for the pathspec), then `git stash push --include-untracked -m <message>`, as today. A staged `orq-wrong-test.json` at the top, in any ASCII case, goes back to HEAD's index entry; the other staged work stays staged.

### `SlotFiles::try_take` (`orq-adapter-journal`, `slots.rs`)

`judge` takes the lock as today. When its answer is "taken" (`Ok(None)`) or "cannot be judged" (`Err(detail)`), it calls `unlock()` on the file before the file is dropped, whatever `unlock()` returns. This holds for every return after `try_lock` succeeds, including the `?` returns from the read and from `left` (for example, an inner function whose non-free result is followed by `unlock()`, or a drop guard). When its answer is "free", it returns the file with its lock, as today. The results, the texts and the session probe calls do not change.

### Docs

None. This file records the amendments to item 038's step 0, item 039's choice 9 and item 037's choice 6.

## Limits and open points for later items (not tested here)

- Points 6, 7 and 8 (Choices 9 to 11) and item 035's open decision (d).
- `ItemLockFiles::probe` releases its shared lock by close only (open decision (c)). The queue lock, the run lock and the item-lock take unlock explicitly. Other locked tests may flake the same way; only `slot_probe.rs`, `slot_files.rs` and `slot_take_text.rs` were run 200 times or more.
- The queue file's check-then-open race (item 034) stays: a FIFO swapped in between `metadata` and `open` still blocks `orq run --queue`. Closing it needs a non-blocking open (`O_NONBLOCK`), for which the workspace has no `libc` dependency.
- `judge` still holds the lock while it runs `/bin/kill` and the session probe; a take in another process meanwhile sees the slot taken and tries the next one, as today.
- Step 9a reads `<root>/orq-wrong-test.json` through the file system. On a case-sensitive file system, `Orq-Wrong-Test.json` is not a report there, and step 0 now reads and finds nothing (open decision (a)).
- `stash_push`'s pathspec does not match a `ſ` spelling. Such a staged file can ride the stash, and then step 0 (R2) or the pre-GREEN check refuses. This fails closed.
- A report under another name (`orq-wrong-test.JSON~`, a link) is not matched, as today.
- The rule exists twice, in core's private `is_report_path` and in the adapter's pathspec. No case covers a staged directory report in another case.
- `top` in the pathspec is not testable: `GitCli` runs git at the root, where a `literal` pathspec without `top` already names only the top folder. It stays in the code as a guard.
- Criterion 4's `icase` and criterion 5 are first run on Linux by GitHub's test job in the PR.
- Live check: none needed. Step 0 is pure logic over the paths git lists and is covered with item 037's fakes. The pathspec and the slot fix run on the real git and the real file system in criteria 4 and 5. Optional, by hand after the GREEN on this Mac: in a throwaway repository, `git status --porcelain` lists `Orq-Wrong-Test.json` while `ItemFiles::read` finds it (fact 1, again).

## Frozen interface

```rust
// No public item is added, removed or changed. The items this item's behavior and its
// tests go through keep these signatures:

// crates/orq-core (repair.rs)
pub const WRONG_TEST_FILE: &str = "orq-wrong-test.json";

pub trait WrongTestFiles {
    fn read(&self, root: &Path) -> Result<Option<WrongTestReport>, ToolError>;
    // read_kept: default method, unchanged
}

pub trait VcsStash {
    fn stash_entries(&self) -> Result<Vec<(Sha, String)>, ToolError>;
    fn stash_push(&self, message: &str) -> Result<(), ToolError>;
    fn stash_restore(&self, stash: &Sha) -> Result<(), ToolError>;
}

// crates/orq-core (resume.rs)
pub trait SessionProbe {
    fn running(&self, git_dir: &Path) -> Result<Option<LiveSession>, ToolError>;
}

// crates/orq-core (slots.rs)
pub trait Slots {
    fn try_take(
        &self,
        kind: SlotKind,
        limit: u32,
        session_dir: &Path,
    ) -> Result<Option<SlotGuard>, ToolError>;
}
impl SlotGuard {
    pub fn kind(&self) -> SlotKind;
    pub fn index(&self) -> u32;
    pub fn path(&self) -> &Path;
}

// crates/orq-adapter-git
impl GitCli {
    pub fn new(project: &Path) -> GitCli;
    pub fn with_environment(self, vars: &[(&str, &str)]) -> GitCli;
}
// `impl orq_core::VcsStash for GitCli`: body of `stash_push` only.

// crates/orq-adapter-journal: `impl Slots for SlotFiles` (private `judge` only);
impl SlotFiles {
    pub fn new(folder: &Path, probe: Arc<dyn SessionProbe + Send + Sync>) -> SlotFiles;
}
```

`orq run`'s flags, lines, refusal texts and exit codes do not change. The journal does not change.

## Acceptance criteria (countable)

Shared names, as in items 038 and 039. `B` = `item/002-rounds-and-sha`. `LOCK` = `.shipcraft/locks/66a3beb6a1da.json`. `TEST` = `crates/x/tests/a.rs`. `GREEN_PATH` = `crates/demo/src/green.rs`. `KEPT` = `/work/project/.git/orq/items/002/wrong-test/green-1.json`. `NOTREG` = `Err(fail("orq-wrong-test.json", "orq-wrong-test.json is not a regular file"))`. `R2U` = the refusal What `item 002 has orq-wrong-test.json at the top of /work/project, and its lock closed on <B>`, Why `orq-wrong-test.json is not a regular file; orq opens no PR for a GREEN that left a report`, Next `r2next()`. `R2R` = the same What and Next, Why `the file reports t::b as a wrong test; orq opens no PR for a GREEN that reported a wrong test`.

### In `orq-core`, step 0 (`crates/orq-core/tests/repair_report_case.rs`)

The file starts with `#![allow(dead_code)]` and `include!("fixtures/repair_resume_support.rs");`, as the locked `repair_report_dir.rs`, and copies its `w2rows`. Each sub-case runs on fresh fakes: `repairing(&j, &x, &r)` on `resumed_pr(false)`, rows `w2rows(false)` (`set_rows`), `FixFake::new(&f)`, `RepairFake::empty(&f)` with `r.reads` set as the sub-case says.

1. A report path in another case is read before item 013's rules.
   - (a) The dirty paths `[Orq-Wrong-Test.json]`; the read gives `NOTREG`. The result is exactly `R2U`.
   - (b) The dirty paths `[ORQ-WRONG-TEST.JSON/x]`; the read gives `NOTREG`. Exactly `R2U`.
   - (c) Rule (d2)'s facts: dirty `[]`, committed `[LOCK, TEST, Orq-Wrong-Test.json]`, `head_paths` `[GREEN_PATH]`; the read gives `Ok(Some(rep()))`. Exactly `R2R`.
   - (d) The dirty paths `[orq-wrong-te\u{17F}t.json]`; the read gives `NOTREG`. Exactly `R2U`.
   - In each: exactly one `report:read:/work/project` call; no `pr`, `run` or `stash:` call; no `orq: item 002: A title` line; no row written.
2. (boundary of 1) Which paths do not lead to a report.
   - (a) The dirty paths `[Orq-Wrong-Test.json]`; the read gives `Ok(None)` (a case-sensitive file system). Exactly `rule_b("Orq-Wrong-Test.json")`, after exactly one `report:read:/work/project` call.
   - (b) The dirty paths `[Orq-Wrong-Test.jsonx/y]`; the read gives `NOTREG` (as in the locked `repair_report_dir.rs` cases 2 and 3), so a wrong read would give `R2U`. Exactly `rule_b("Orq-Wrong-Test.jsonx/y")`, and no `report:` call.
   - (c) The dirty paths `[docs/ORQ-WRONG-TEST.JSON]`; the read gives `NOTREG`. Exactly `rule_b("docs/ORQ-WRONG-TEST.JSON")`, and no `report:` call.
   - In each: no `pr`, `run` or `stash:` call, and no row written.

### In `orq-core`, the repair's stray check (`crates/orq-core/tests/repair_report_case.rs`)

3. A repair RED that leaves a report path in another case. Each sub-case as the locked `repair_redo_commit.rs` criterion 9 case 3: `f = reporting()`, `f.dirty.borrow_mut()[5] = paths(&[TEST, <path>])`, `JournalFake::new(&f)`, `FixFake::new(&f)`, `RepairFake::reporting(&f)`, `repairing(&j, &x, &r)`.
   - (a) `<path>` = `Orq-Wrong-Test.json`: `refusal(result, "the repair left no redo commit of lock <LOCK> on <B>", "the repair left Orq-Wrong-Test.json; a repair rewrites only <LOCK> and the tests", &rn(1, KEPT))`. `no_after(&f, 2, &["redo", "stage_all", "commit:test: repair the RED for item 002"])`. `last_end(&j, Phase::Red, 2, AttemptResult::Refused)`.
   - (b) `<path>` = `ORQ-WRONG-TEST.JSON/x`: the same, with `ORQ-WRONG-TEST.JSON/x` in the Why.
   - (c) (boundary) `<path>` = `docs/Orq-Wrong-Test.json`. The calls hold `redo` and `commit:test: repair the RED for item 002`. The result equals the result of the same run with `<path>` = `docs/other.json`, computed in the same test on fresh fakes.

### In `orq-adapter-git` (`crates/orq-adapter-git/tests/git_stash_report_case.rs`)

The file uses the locked `fixtures/run_support.rs` (`#[allow(dead_code)] #[path = "fixtures/run_support.rs"] mod support;`) and builds `GitCli` as the locked `git_stash_staged.rs` does (`GitCli::new(&c.project).with_environment(..)` with `LC_ALL=C`, the test's `PATH`, `HOME` = `c.home`). `MSG` = `orq: item 002 green 1 set aside for a wrong-test repair`.

4. A staged report in another case never rides the stash. One case folder per sub-case, `Case::new("042-stash-case")`, `c.baseline()`, then `c.write("a.txt", "changed\n")`, `c.write("docs/Orq-Wrong-Test.json", "{}")`, `c.write(<name>, r#"{"test":"t::b","reason":"r"}"#)`, `git add -A`, and `fs::rename(c.project.join(<name>), c.root.join("kept.json"))`. The test writes and moves the file under `<name>` only, never under `orq-wrong-test.json`, so the case runs alike on a case-sensitive file system.
   - (a) `<name>` = `Orq-Wrong-Test.json`. `git status --porcelain` holds the line `AD Orq-Wrong-Test.json`. `git.stash_push(MSG)` gives `Ok(())`. `git status --porcelain` prints nothing. `git stash show --include-untracked --name-only stash@{0}` prints exactly `a.txt`, `docs/Orq-Wrong-Test.json`. Then `git.stash_restore(<id of stash@{0}>)` gives `Ok(())`; `Orq-Wrong-Test.json` does not exist in the project; `git status --porcelain` is exactly ` M a.txt` and `A  docs/Orq-Wrong-Test.json`; `git stash list` prints nothing.
   - (b) `<name>` = `ORQ-WRONG-TEST.JSON`: the same as (a), with `AD ORQ-WRONG-TEST.JSON`.
   - `docs/Orq-Wrong-Test.json` in the stash is the boundary: only the top folder's name is reset.

### In `orq-adapter-journal` (`crates/orq-adapter-journal/tests/slot_take_unlock.rs`)

`NoSession` is a `SessionProbe` that returns `Ok(None)`. Each sub-case is its own `#[test]` function with its own case folder under `env!("CARGO_TARGET_TMPDIR")`, named with the test's pid and a static `AtomicUsize` counter. `<f>` = `<case>/q.toml.orq` (created), `<p>` = `<f>/session-1.lock`, `s = SlotFiles::new(&<f>, Arc::new(NoSession))`. The spawner is a thread that runs `Command::new("/usr/bin/true")` with stdin, stdout and stderr null and waits for it, in a loop, until a stop flag is set, and counts the children. Panic-safe cleanup: the case folder is held in a guard whose `Drop` removes it; the spawner in a guard whose `Drop` sets the stop flag and joins the thread; the `/bin/sleep 30` of (b) in a guard whose `Drop` kills and waits for it (as `Group` in `slot_probe.rs`). So a failing assertion leaves no process and no folder. The child count is read after the join. The probe loop runs for 2 s by `Instant`: each turn calls `s.try_take(SlotKind::Session, 1, &<case>)`, then opens `<p>` read-write (no create) and calls `try_lock()`; `Ok` is followed by `unlock()`, `WouldBlock` is counted, any other error fails the test.

5. A take that does not keep a slot file leaves no lock, even while children start.
   - (a) `<p>` holds `garbage` (no final newline). The spawner runs. Every `try_take` returns `Err(ToolError::Failed { what: "slot", detail: "cannot read <p>: not a slot holder orq wrote; empty it once no orq run holds it" })`. The count of `WouldBlock` is 0.
   - (b) `<p>` holds the holder line `{"v":1,"pid":<g>,"session_dir":"/x"}` and a newline, where `<g>` is the pid of a `/bin/sleep 30` the test started with `process_group(0)` and stdin, stdout and stderr null. The spawner runs. Every `try_take` returns `Ok(None)`. The count of `WouldBlock` is 0.
   - (d) `<p>` holds `garbage` and a newline (`garbage\n`; the error comes from `left`, not from the newline check). The spawner runs. Every `try_take` returns `Err(ToolError::Failed { what: "slot", detail: "cannot read <p>: not a slot holder orq wrote; empty it once no orq run holds it" })`. The count of `WouldBlock` is 0.
   - In (a), (b) and (d): the loop ran at least 100 turns, and the spawner started at least 100 children.
   - (c) (boundary: a kept slot keeps its lock) The spawner runs first. `<p>` is created empty (`fs::write(<p>, "")`). `s.try_take(SlotKind::Session, 1, &<case>)` gives `Ok(Some(guard))` with `guard.index() == 1`. For 200 turns, a fresh read-write open of `<p>` gives `WouldBlock` on `try_lock()`. After `drop(guard)`, a fresh open gives `Ok` on `try_lock()`, then `unlock()`. Then the spawner is stopped and joined, and it started at least 1 child.

### Locked cases the change could affect

Two change in place (criterion 6). The RED makes the edit.

6. `crates/orq-adapter-journal/tests/slot_probe.rs` (item 028, criteria 13 and 14): the helpers `hold` and `read_lock` return a guard instead of a `File`. The guard is a new struct in the same file that holds the `File` and whose `Drop` calls `unlock()` on it, ignoring its result. `hold` still opens the file read-write and calls `try_lock().unwrap()`; `read_lock` still opens it read-only and calls `try_lock_shared().unwrap()`. `missing_empty_and_live_slots_are_read_without_changes` and `ended_run_texts_distinguish_groups_sessions_readers_and_unknowns` keep their names, their bodies and every assertion; their `let _held = hold(&p);`, `let _shared = read_lock(&p);` and `drop(hold(&p));` lines compile unchanged. After the edit both pass, before and after the GREEN (a control).

None other changes, and none is expected to fail (fact 9):
- `repair_report_dir.rs` (item 039 criterion 12): its paths are lower case; `orq-wrong-test.jsonx/y` and `docs/orq-wrong-test.json/x` still give rule (b) with no read.
- `repair_redo_commit.rs` (item 039 criterion 9, case 3): `orq-wrong-test.json/x` is still W9.
- `repair_closed_lock.rs`, `run_repair.rs`, `repair_pack*.rs`, `repair_resume*.rs`, `interrupted_repair.rs` (core) and `run_repair*.rs` (CLI): every report path in them is lower case.
- `git_stash_staged.rs` (item 038 criterion 11): `icase` also resets `orq-wrong-test.json`, and `docs/orq-wrong-test.json` stays in the stash. `git_stash.rs`: unchanged.
- `slot_files.rs` (item 025) and `slot_take_text.rs` (item 035): texts, results and probe calls are unchanged; `slot_files.rs` stops flaking (fact 7).
- `queue_file_fifo.rs`, `queue*.rs` and the slot users in `orq-cli`: unchanged behavior.
- `orq-arch`'s blueprint case: no crate or dependency is added.
- `item_areas.rs` (item 023 criterion 10) loads this file: its `Area:` line names five areas and its `Fixes release:` line a valid tag.

Which case is which rule's boundary (red.md's "two cases per rule"):
- criterion 2 is criterion 1's other side: a matching name whose read finds nothing, a longer first component, and a match below the top folder;
- criterion 3 (c) is criterion 3's;
- criterion 4's `docs/Orq-Wrong-Test.json` is criterion 4's;
- criterion 5 (c) is criterion 5's (the free path keeps its lock); (d) covers the `?` return a rushed GREEN would miss;
- criterion 6 is a control.

## Expected size

8 new test cases (test functions) are planned: criteria 1, 2, 3 and 4, one function each, and criterion 5 as four functions, (a), (b), (c) and (d), each self-contained. Criterion 6 edits two locked functions' shared helpers; both functions count. So 10 count toward the cap of 24. A case is one `#[test]` function; a criterion's lettered sub-cases in criteria 1 to 4 run in it, each on fresh fakes or a fresh case folder.

Product lines (non-test code), predicted, per criterion:
- criteria 1 to 3: `is_report_path`, about 5 lines;
- criterion 4: the pathspec and its comment, about 3 lines;
- criterion 5: `judge`'s non-free returns, the `?` ones included, unlock first, about 20 lines;
- criterion 6: none.

About 30 product lines in all, far under the 1,000-line split rule. If this slice must shrink, criterion 5 goes first (it carries open decision (b)); criteria 1 to 4 and 6 stay.
