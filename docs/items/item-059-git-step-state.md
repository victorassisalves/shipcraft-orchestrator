# Item 059: a git step that fails after it changed the repository says so (0.2 Flow)

Area: run, branch

Fixes release: shipcraft-orchestrator-v0.1.0

A fix of shipped behavior, and escape E5. `git switch -c` can create and check out the item's branch and still exit non-zero: git runs the `post-checkout` hook after the switch and exits with the hook's status. orq then refuses with the Next line for before the branch, so the person is told to "fix and run again" while the item's branch is checked out. `git worktree add -b` (with `--worktree`) has the same gap: the branch and the worktree exist, and the Next line only says to move or delete the folder. Spec-06 point 2 decides the rule: after a write step fails, orq reads the state before it refuses, and the refusal is the one for the state it leaves. orq does not roll back. This item enforces point 2 for both git steps and freezes the `git worktree add` Next lines that spec-06 leaves to it. It also adds the escape's record under `docs/escapes/`.

Status: draft by Claude for the RED. Victor accepted every recommended default of the environment contract on 2026-12-09 (spec-06), and delegated the delivery of the 0.2 items autonomously (item 049's Status). So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- Status choice 1: option B of the contract's point 2, as spec-06 says: report the truth, no rollback. After `create_branch` fails with `Failed`, orq reads `current_branch()` once. When it is the item's branch, the refusal keeps `orq refused: git switch failed` and git's detail as its Why, and takes item 006 choice 17's after-the-branch Next line. Otherwise (another branch, a detached HEAD, or a read that fails), the before-the-branch refusal stands, as today.
- Status choice 2: the same for both lanes. The behavior lane (`red_steps`, item 006 step 11) and the mechanical lane (`item_lane`, item 010 step 3) call one private helper.
- Status choice 3: `git worktree add` (`--worktree`, item 017 step 5): after `add` fails with `Failed`, orq reads `trees.list()` once. A record whose branch is `<B>`, not locked and not prunable, gives (H). With no record for `<B>`, and only when the add was to make the branch, orq reads `vcs.branch_exists(<B>)` once, and `true` gives (M). Both Next lines name what git made and how to undo it, in the form of item 017's kept line, and are frozen under Behavior. When nothing was made, a record for `<B>` is locked or prunable, or a read fails, today's Next line stands.
- Status choice 4: only `Failed` is read after. `Missing` (git did not start) and `Refused` keep today's refusal with no read.
- Status choice 5: the `Fixes release:` line names `shipcraft-orchestrator-v0.1.0`. `git blame -w` on main (`crates/orq-core/src/lib.rs` 1595 to 1596, `crates/orq-core/src/pr/item.rs` 184 to 185) names 8af99b7 (#11) and e71a090 (#15); plain `git blame` names 9a1cb58 (#20), a re-indent. At the tag, `lib.rs` 1190 to 1191 and `pr/item.rs` 134 to 135 hold the same mapping. `git tag --contains <sha> --sort=v:refname` lists `shipcraft-orchestrator-v0.1.0` first for both. The worktree variant came later, with 6bd71b6 (#24, first in `shipcraft-orchestrator-v0.2.0` by the same command); one item has one line, so it names the first release that shipped the defect. No `Reported at:` line: the notes give the recheck date (2026-12-09), not a time of first report.
- Status choice 6: the area is `run, branch`, distinct from every other escape item (055 `signal`, 056 `shipcraft`, 057 `argv, cli`, 058 `agent`, 060 `worktree`, 061 `base`, 062 `replay`). The files it shares with them are listed under Limits.
- Status choice 7: one locked case changes in place, under its own name: item 017's criterion 13 (f), `early_errors_stop_at_the_failed_port_without_progress_or_run` in `crates/orq-core/tests/run_in_worktree.rs`. Its log gains the two reads of Status choice 3, and its fake answers them with "nothing made"; its refusal text does not change. Items 032 (choice 9), 036 and 038 (choice 8) are the precedent: the hook allows an in-place change of a test whose lock is closed (item 007 fact 1). It counts toward this item's cases.
- Status choice 8: the record `docs/escapes/pr11-c269bad37561-F1.md` is written by the GREEN in its one commit, from the exact text under Behavior. The GREEN's brief covers product code, dependencies and config only, and item 056's GREEN left its record out (dfec887 added it after the merge). The GREEN's prompt carries the brief, the item path and the whole Frozen interface section (`PhasePrompt`), so the instruction to write the record is the first line of that section's code block. The row of `docs/escapes/README.md` is added by the orchestrating session on main after the merge, as a docs-only commit, as item 058 does for its rows, so escape items that run side by side never edit that table in their branches. Before the merge, the orchestrating session runs criterion 13; a record that is missing or differs is fixed on main after the merge, as a docs-only commit, and the PR notes it.

The file is `docs/items/item-059-git-step-state.md`, so the branch is `item/059-git-step-state`. Run it with plain `orq run` or a queue entry, not with `--draft`: the draft would see criterion 12's in-place change, and item 049's join leaves out lock keys and then keeps the draft worktree. Item 056 is merged (36c5534), and `docs/escapes/README.md` is on main (dfec887).

Sources. AGENTS.md (the `--fix` rule; format and lint), `.shipcraft/briefs/red.md` (two cases per rule; controls are fine) and `green.md` (what the GREEN changes), spec-06 (environment contract) point 2 and its criterion 3, which this item enforces, and its Open questions (point 2's worktree Next line, frozen here); spec-04 (refusals are three lines; exit codes); spec-05 (the queue's planner rows). Item 006 (step 11, choice 17), item 010 (the mechanical lane), item 013 (resume), item 017 (choices 3 and 10, fact 5, Behavior steps 4 and 5, criterion 13 (f)), item 023 (the `Area:` line), item 040 (the `Fixes release:` line), items 032, 036 and 038 (in-place changes), items 056 and 058 (the shape of an escape item and `docs/escapes/`), items 020 and 042 (structure; amendments recorded in the item file). The escape record `pr11-c269bad37561-F1`, the escapes README and the contract draft's point 2, all in the notes repository. Code read on main dfec887; from 7e3ea91 to dfec887 only `orq-adapter-shipcraft` and two new tests changed, and from a39c229 the sites below differ only in line numbers in `crates/orq-core/src/lib.rs`: `crates/orq-adapter-git/src/lib.rs` (`create_branch` 374 to 377, `Worktrees::add` 586 to 609, `add_detached` 995 to 1005), `crates/orq-core/src/lib.rs` (`PhasePrompt`'s Display 690 to 730, `VcsRead` 944, `VcsWrite` 967, `Stage` 1050 to 1083, `red_steps` step 11 at 1589 to 1603; 1578 to 1592 at a39c229), `crates/orq-core/src/pr/item.rs` (`item_lane` step 3, 180 to 192), `crates/orq-core/src/worktree.rs` (`Worktrees` 57 to 73, `run_in_worktree` 143, `Tree::row` 263 to 338, `Tree::add` 343 to 418, its error arm 387 to 400, `on_branch` 421 to 423), `crates/orq-core/src/queue.rs` (the planner's rows 5 and 8, `resume_refusal` 490), `crates/orq-core/src/queue_loop.rs` (a child's arguments, 64 to 75), and the locked tests named under "Locked cases the change could affect".

## Discovery card

- Problem:
  - With a `post-checkout` hook that exits 1, `orq run <project> <item>` refuses with `orq refused: git switch failed`, `Why: exit 1: <hook's stderr>` and `Next: fix what git switch reported, then run again`, while the item's branch is created and checked out. Spec-06 point 2: a refusal describes the state it leaves.
  - The same on the mechanical lane.
  - With `--worktree`, `git worktree add -b` with the same hook leaves the branch and the worktree record, and the Next line says only `move or delete <W> if nothing in it is yours`. Deleting the folder as told leaves the branch and a stale worktree record.
  - The defect passed RED, GREEN and review of PR #11 and was found later by a probe.
- Success signal, with real git, a `post-checkout` hook that exits 1, and fake `shipcraft`, `codex` and `claude`:
  - `orq run <project> 002` exits 1 with `orq refused: git switch failed`, `Why: exit 1: post-checkout: lfs smudge failed`, and the after-the-branch Next line of item 006 choice 17 for `main` and the item's branch; no session starts.
  - The same for the mechanical item 901. When `git switch -c` made nothing, the mechanical item keeps the before-the-branch line.
  - `orq run <project> 002 --worktree` exits 1 with a Next line that names `<W>` and the branch, and `git worktree remove <W> && git branch -D <B>`.
  - A failure that made nothing keeps today's refusal.
  - `docs/escapes/pr11-c269bad37561-F1.md` exists with the reproduction and the pre-fix sha, and no local path.
- Out of this item:
  - rollback (option A of point 2; spec-06's Out of scope);
  - treating a hook failure as a warning (option C);
  - other write steps (`git commit`, `git add`, `shipcraft red`, the push, the draft's `git worktree add --detach`) and their state after a failure;
  - what a rerun does on a checkout the hook left incomplete (Limits);
  - the other escapes (E1 to E4, E6 to E8) and their records.
- Process:
  - This item is delivered by `orq run`. orq reads the `Fixes release:` line and runs `shipcraft red --fix --fixes-release shipcraft-orchestrator-v0.1.0` (item 040). If the RED session locks the RED itself, it runs that exact command.
  - No stub is needed: the interface exists and does not change. The RED commit holds the four new test files, the in-place change of criterion 12, and the lock, `test: RED for item 059`. The RED uses exactly the file names and function names under Acceptance criteria; if it cannot, it stops and reports. Before `shipcraft red`, the RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`. The RED writes no test that reads `docs/`.
  - The GREEN changes the two `create_branch` call sites and `Tree::add` as Behavior says, writes the record (the first line of the Frozen interface code block says so), runs `cargo fmt` and clippy, and makes one commit.
  - Before the merge, the orchestrating session runs criterion 13's commands. After the merge, it adds the README row (Status choice 8).

## Measured for this item

Checked on 2026-12-09 on macOS (Darwin 27.2.0) with git 2.54.0 and the pinned toolchain 1.99.1, in throwaway folders under the session's scratch folder, deleted afterwards. orq was built from `git archive` copies of a39c229, of main (dfec887), and of main with the sketch of Behavior (after `cargo fmt`), into separate target folders. Fakes named `shipcraft`, `codex` and `claude` were first on `PATH`; real git ran in temporary repositories with `core.hooksPath` set to a folder holding the hook. Nothing ran in the real checkout. No real agent and no real `gh` ran. The real `shipcraft` ran once, read-only: a dry run in a scratch copy that was not a git repository reached `shipcraft status`, which refused; the check was redone with the fake (fact 12).

1. Git, with a `post-checkout` hook that prints `post-checkout: lfs smudge failed` and exits 1:
   - `git switch -c item/x` prints `Switched to a new branch 'item/x'`, then the hook's line, and exits 1. `item/x` is checked out.
   - `git worktree add -b item/y <P>.orq/item-y refs/heads/main` exits 1. `git worktree list --porcelain` lists `<P>.orq/item-y` with `branch refs/heads/item/y`.
   - `git worktree add <P>.orq/item-z item/z` (the branch existed) exits 1 and lists the record with `item/z`.
   This matches item 017's fact 5 (a hook that exits 3 left the branch and the record).
2. At a39c229 the record's reproduction (under Behavior) prints exactly its "Observed at the pre-fix sha" block. The main build prints the same. From a39c229 to main, `worktree.rs`, `pr/item.rs` and the git adapter's `lib.rs` are unchanged; `crates/orq-core/src/lib.rs` gains only item 052's card and item 053's module lines.
3. The mechanical item (`Lane: mechanical`) with the same hook: `orq refused: git switch failed`, the same Why, the before-the-branch Next, exit 1, and its branch checked out. With `--worktree`: the worktree refusal of fact 2, and its branch and record exist.
4. `--worktree` with the branch existing and no record (row 8, `git worktree add <W> <B>`): the same refusal and Next line; the record of `<W>` with `<B>` exists afterwards.
5. A branch made with no worktree: with `<P>.orq` a folder of mode 555, `orq run <P> 002 --worktree` refuses with `Why: exit 128: fatal: could not create leading directories of '<P>.orq/item-002/.git': Permission denied` and today's Next line, and `item/002-x` exists with no record (item 017 fact 5's case).
6. Control: `<P>.orq/item-002` holding a file gives `Why: <W> already exists`, today's Next, and no branch: the adapter refuses before git runs (item 017 fact 5). With the fix, the same text.
7. Choice 17's Next line run as written while the hook still fails: `git switch main` switches, the hook prints its line, and git exits 1, so `&& git branch -D <B>` does not run. With the hook fixed, both commands succeed. `git worktree remove <W> && git branch -D <B>` succeeds with the hook still failing: neither command checks out.
8. A rerun by hand after the refusal, with the hook still failing: `orq run <P> 002` resumes (`orq: resuming item 002 at red on item/002-x`) and starts the RED session. With `--worktree`, `orq: worktree <W> reused for <B>`, then the resume line. This is item 013's and item 017's behavior and does not change.
9. The sketch: one private helper in `crates/orq-core/src/lib.rs` used at both call sites, and the private method `Tree::made` at the end of `impl Tree`, which matches a record by its branch and skips a locked or prunable one. After `cargo fmt`: 47 added and 6 removed product lines (`lib.rs` 11 and 1, `pr/item.rs` 1 and 1, `worktree.rs` 35 and 4). The reproduction prints the "Expected" block under Behavior. `cargo clippy -p orq-core --all-targets -- -D warnings` passes.
10. With the sketch, every test of `orq-core` and `orq-adapter-git` passes except item 017's criterion 13 (f): its fake answers the new `list` with the record of `<W>` for `<B>` (its queued third list), so the Next line changes and its log gains a `list`. With criterion 12's two lines, `run_in_worktree.rs` passes (14 cases) on the sketch; at main that case fails by its log. `run_red.rs`'s AC 8 subcase 0 (`create_and_agent_start_errors_stop_without_end_or_handover`) passes: its fake's second `current_branch` answer is the item's branch, so the refusal becomes the after-branch one, but that subcase asserts only the first line, three lines, no progress and no session. An earlier sketch (the same, without the locked and prunable skip) passed the `orq-cli` files `run_worktree`, `run_worktree_paths`, `run_red`, `run_mechanical`, `run_resume` and `run_merge_wait_worktree`. The other `orq-cli` files were not run; none of them has a `post-checkout` hook (their hooks are `post-commit`), so none fails a `git switch` or a `git worktree add`.
11. `git tag --contains <sha> --sort=v:refname | head -1` prints `shipcraft-orchestrator-v0.1.0` for 8af99b7 and e71a090 and `shipcraft-orchestrator-v0.2.0` for 6bd71b6. Plain `git tag --contains` sorts by name and lists `shipcraft-orchestrator-v0.10.0` first for 6bd71b6. `run` and `branch` are valid area names under item 023's rules.
12. This file, copied into a scratch copy of main as `docs/items/item-059-git-step-state.md`: `item_areas.rs` passes, and `orq run <tmp project> 059 --dry-run` with the fake `shipcraft` prints `orq: lane behavior` and `orq: fixes a shipped release: shipcraft red --fix --fixes-release shipcraft-orchestrator-v0.1.0`. Its discovery card has no gap under item 052's reader (the section, a Problem and a Success signal bullet with text, numbered criteria).
13. After every refusal of facts 2, 3 and 14, the project's `.git/orq/journal.jsonl` is absent or empty: no row.
14. The three CLI scenarios of criteria 10 and 11, run with exactly their setup (the fixtures `shipcraft.toml`, `item-002-rounds-and-sha.md`, `item-901-readme-word.md`, `brief-red.md`, `brief-green.md`, a project folder named `project with spaces`, `PATH` holding only `<root>/bin` and `<root>/tools`, fakes written with shell builtins only), with a fake `status` of two lines and again with the fixture `status.txt` (branch `main`): both give the same output. On main and on the sketch: exit 1, stdout empty, stderr three lines, no session, no journal row. On main, item 002 and item 901 give the before-the-branch Next with their branch checked out, and `--worktree` gives today's Next with the branch and the record present. On the sketch they give the texts of criteria 10 and 11. With a branch named `item` in the project, item 901 gives, on both builds, `orq refused: git switch failed`, `Why: exit 128: fatal: cannot lock ref 'refs/heads/item/901-readme-word': 'refs/heads/item' exists; cannot create 'refs/heads/item/901-readme-word'`, `Next: fix what git switch reported, then run again`, and `main` stays checked out: `branch_exists` gives false (show-ref finds no `refs/heads/item/901-readme-word`), and the switch fails before any checkout, so no hook runs.
15. The record's `sh` block, as written under Behavior (it clears every `GIT_*` variable and sets `GIT_CONFIG_NOSYSTEM=1`), was run with `GIT_DIR` and `GIT_CONFIG_COUNT` set in the caller's environment: at a39c229 and at main it prints the "Observed" block, and on the sketch the "Expected" block, with the temporary folder written `<tmp>`.

## Choices

1. Report the truth, do not roll back (spec-06 point 2, option B).
   - Spec-06 decides it, and its Out of scope keeps rollback for later.
   - Rollback of the switch would need a new `VcsWrite` method; the worktree path has `Worktrees::delete_branch`, but a rollback that checks out fails on the same hook (fact 7: the switch back exits 1).
   - A rerun already resumes from the branch (fact 8), so the person is not stuck.
2. The switch read is `current_branch()`, compared with the item's branch.
   - The fact that matters for the Next line is "the item's branch is checked out": choice 17's line starts with `git stash` and `git switch <base>`, which assume it.
   - `branch_exists` alone would miss the case where git made the branch and did not check it out; then choice 17's line is still right to delete it, but `git stash` would stash the person's work on the base. So a made but not checked out branch keeps the before line. Git's `switch -c` does not leave that state on a hook failure (fact 1).
   - Any other branch, a detached HEAD, or a read error keeps the before line, as spec-06 says.
3. One helper for both lanes, private to `orq-core`. No port, no public type and no text changes, apart from which existing Next line is chosen.
4. The worktree reads: `list`, then `branch_exists` only when it can change the answer.
   - A record that holds `<B>` means git made the worktree: `run_in_worktree` reaches the add only in rows 8 and 9, where no record holds `<B>` (item 017 step 4).
   - The check matches the branch name, not the path. `<W>` is built from the main record's path as git lists it, so git lists `<W>` the same way, except when `<P>.orq` is a link (item 060's case). There a path match would find no record, read `branch_exists` as true, and give (M), "and no worktree", which is false. Lines print `<W>` as orq built it (spec-06 point 5). Item 060 changes how `Tree::row` and `on_branch` compare paths; this check does not use them.
   - A record for `<B>` that is locked or prunable keeps today's line: a rerun gets `Tree::row`'s own refusal for it, which names the exact commands, and the (H) line ("go on in `<W>`", `git worktree remove <W>`) would describe a state orq then refuses.
   - With no record for `<B>`, `branch_exists(<B>)` matters only when the add was to make `<B>` (row 9). In row 8 `<B>` existed before, and orq says nothing new about it.
   - A read that fails keeps today's line: orq does not guess.
5. The two new Next lines (Behavior) follow item 017's kept line `K`: they name what exists, how to go on, and how to undo it with the loss stated. They drop K's "once no orq run or session uses it": no session ran, and orq has not taken `<W>`'s run lock yet. "Undo" names only what this add made: in row 8 the branch stays.
6. The Why stays git's detail and the first line stays `<what> failed`. Only the Next line changes. That is the smallest truthful change, and it keeps every locked first line.
7. No progress line is printed on any of these refusals. The progress lines `orq: branch <B> created from <base>` and `orq: worktree <W> created for <B>` mean the step succeeded; the Next line now says what exists.
8. The amendments to items 006, 010 and 017 are recorded in this file (Amendments), as items 042 and 043 did; the old item files do not change.
9. The record follows item 056: one file under the escape's id, a repro that uses `mktemp -d` and fake tools only, the pre-fix sha a39c229a5727f1f4ba4aa7b54c2a1cbb35761d08, and `<tmp>` for every temporary path. The repository is public: no local path, user name or session folder.
10. `Tree::made` goes at the end of `impl Tree` (after `kept`), not between `add` and `on_branch`. The only other hunk in `worktree.rs` is `add`'s error arm (387 to 400). Item 060 changes `row`, `on_branch` and the `Tree` fields, so the two items' hunks stay apart.

## Behavior

### The switch (`orq-core`, both lanes)

At item 006 step 11 (`red_steps`) and item 010 step 3 (`item_lane`), when `vcs_write.create_branch(<B>)` returns `Err(e)`:
- `e` is `ToolError::Failed { .. }`: call `vcs.current_branch()` once. When it returns `Ok(<B>)`, refuse with `Stage::AfterBranch { base, branch: <B> }.tool(e)`: `orq refused: <what> failed`, `Why: <detail>`, and choice 17's line, `Next: set aside the session's files (git stash push --include-untracked), then git switch <base> && git branch -D <B> to start over (this drops any commit on <B>), or finish the item by hand on <B>`. Otherwise (another branch, or `Err`), refuse with `Stage::BeforeBranch.tool(e)`, as today.
- any other `e` (`Missing`, `Refused`): no read; `Stage::BeforeBranch.tool(e)`, as today (a `Refused` passes through verbatim).
- In every case: no progress line, no `Started` fact, no session, no further port call.

### The worktree add (`orq-core`, `Tree::add`)

Item 017 step 5, when `trees.add(<W>, <B>, from)` returns `Err(e)`:
- `e` is `Failed { what, detail }`: call `trees.list()` once.
  - `Ok(records)` and the first record whose branch is `<B>` is neither locked nor prunable: the Next line is (H) below, with `from` `Some` or `None`. No further call. The record's path is not compared with `<W>`.
  - `Ok(records)` and the first record whose branch is `<B>` is locked or prunable: today's Next line. No further call.
  - `Ok(records)` with no record for `<B>`, and `from` is `Some(base)`: call `vcs.branch_exists(<B>)` once. `Ok(true)`: the Next line is (M). `Ok(false)` or `Err`: today's Next line.
  - `Ok(records)` with no record for `<B>`, and `from` is `None`: today's Next line. No further call.
  - `Err`: today's Next line. No further call.
  - The first two lines stay as today: `orq refused: <what> failed` and `Why: <detail>` (both through `clean`).
- any other `e`: no read; as today.
- In every case: no progress line, no run, no lock.

The new Next lines. `<what>` is `clean(what)`, as in today's line; `<W>`, `<B>`, `<project>` and `<id>` are written as today's worktree lines write them (`clean`; `<project>` as given):
- (H), `from` `Some` (git made the branch and the worktree):
  `Next: git made the worktree <W> for <B> before it failed; fix what <what> reported, then run orq run <project> <id> --worktree again to go on in <W>, or, to undo it: git worktree remove <W> && git branch -D <B> (this drops every commit on <B>)`
- (H), `from` `None` (the branch existed; git made the worktree):
  `Next: git made the worktree <W> for <B> before it failed; fix what <what> reported, then run orq run <project> <id> --worktree again to go on in <W>, or, to undo it: git worktree remove <W> (<B> and its commits stay)`
- (M), `from` `Some`, no record (git made only the branch):
  `Next: git made the branch <B> before it failed, and no worktree; fix what <what> reported (move or delete <W> if nothing in it is yours), then run orq run <project> <id> --worktree again, which adds <W> for <B>, or, to undo it: git branch -D <B> (this drops every commit on <B>)`
- Today's line, unchanged: `Next: fix what <what> reported (move or delete <W> if nothing in it is yours), then run orq run <project> <id> --worktree again`.

### Outcomes (the contract)

| Step that failed with `Failed` | State read after | Next line |
|---|---|---|
| `git switch -c <B>` | `current_branch` is `<B>` | choice 17's after-the-branch line |
| `git switch -c <B>` | another branch, a detached HEAD, or the read fails | before the branch (unchanged) |
| `git worktree add -b <B>` | a record holds `<B>`, not locked, not prunable | (H), with `git branch -D <B>` |
| `git worktree add <W> <B>` (`<B>` existed) | a record holds `<B>`, not locked, not prunable | (H), `<B>` stays |
| `git worktree add -b <B>` | no record holds `<B>`; `<B>` exists | (M) |
| either add | a record for `<B>` is locked or prunable | today's line (unchanged) |
| either add | nothing made, or a read fails | today's line (unchanged) |
| any of them, with `Missing` or `Refused` | not read | unchanged |

### Amendments (recorded here; the old item files do not change)

- Item 006, Behavior step 11, now reads: "`vcs_write.create_branch(branch)`; its error is refused as in choice 17. For `Failed`, orq first reads `vcs.current_branch()`: when it is the item's branch, the refusal has the Next line for after the branch; otherwise, or when the read fails, the Next line for before the branch (item 059). `Missing` keeps the Next line for before the branch and `Refused` passes through verbatim; neither is read after. Then progress `orq: item <id>: <title>` and `orq: branch <branch> created from <base>`; apply `Started` and `SpecReady`."
- Item 010, step 3 (the mechanical lane's branch): the same rule as item 006 step 11.
- Item 017, Behavior step 5, the add's refusal, now reads: "A `Failed` error is refused as `orq refused: <what> failed` / `Why: <detail>` / a Next line chosen by item 059 from `trees.list()` and, for a new branch with no record, `vcs.branch_exists(B)`: (H) or (M) when git made something, else `Next: fix what <what> reported (move or delete <W> if nothing in it is yours), then run orq run <project> <id> --worktree again`; `Missing` and `Refused` as item 006's." Item 017's criterion 13 (f) changes as this item's criterion 12 says.

### Docs

The GREEN writes `docs/escapes/pr11-c269bad37561-F1.md` in its one commit, with the text below, between the outer four-backtick fences, without the fences. It changes nothing else under `docs/`: not `docs/escapes/README.md`, and not the old item files.

After the merge, the orchestrating session appends this row as the last line of the table in `docs/escapes/README.md`, on main, as a docs-only commit (AGENTS.md's mechanical lane):

```text
| [pr11-c269bad37561-F1](pr11-c269bad37561-F1.md): a failing post-checkout hook leaves the item branch behind a before-the-branch refusal | a39c229a5727 | c269bad37561 | 99b5ed6de3f2 | wrong_result | shipcraft-orchestrator-v0.1.0 | item 059 |
```

`docs/escapes/pr11-c269bad37561-F1.md`:

````markdown
# pr11-c269bad37561-F1: a failing post-checkout hook leaves the item branch behind a before-the-branch refusal

- Found by: a probe of PR #11 (`orq run` creates the item branch and starts the RED), at its head c269bad37561, finding F1. It still reproduced at the PR's final head 99b5ed6de3f2.
- Pre-fix sha: a39c229a5727f1f4ba4aa7b54c2a1cbb35761d08 (main, rechecked on 2026-12-09).
- Shipped in: shipcraft-orchestrator-v0.1.0 (PR #11, squashed as 8af99b7; the mechanical lane's call site came with PR #15, e71a090, in the same release). The `--worktree` variant shipped in shipcraft-orchestrator-v0.2.0 (PR #24, 6bd71b6).
- Fixed by: item 059 (`docs/items/item-059-git-step-state.md`).
- Severity: wrong_result. The exit code is 1 and no session starts, but the refusal describes a state that does not exist.
- Class: partial write. The trigger is a `post-checkout` hook that exits non-zero: git runs it after it has made the change, and exits with the hook's status.

## Rule

Spec-06, point 2: "A refusal describes the state it leaves." After a write step fails, orq reads the state before it refuses. When the change happened anyway, the refusal is the one for the state it leaves, not the one for before the write.

## Reproduction

Build `orq` at the pre-fix sha in a separate folder, so your own checkout stays as it is and no hook of yours runs: `mkdir <tmp>/pre && git archive a39c229a5727f1f4ba4aa7b54c2a1cbb35761d08 | tar -x -C <tmp>/pre`, then in `<tmp>/pre` run `CARGO_TARGET_DIR=<tmp>/target cargo build --locked -p orq-cli`. The toolchain is the one `rust-toolchain.toml` pins (1.99.1). The first build needs crates.io; with the registry already cached, add `--offline`.

Then run this script with the binary's path (`<tmp>/target/debug/orq`), absolute or relative to the folder you run it from. It uses real git and fake `shipcraft`, `codex` and `claude` only. Its hook is a stand-in: it prints a line and exits 1, as a failing hook does.

```sh
#!/bin/sh
# Usage: repro.sh <path to a built orq binary, absolute or relative to the current folder>
ORQ=${1:?usage: repro.sh <orq binary>}
case $ORQ in /*) ;; *) ORQ=$(pwd)/$ORQ ;; esac
[ -x "$ORQ" ] || { echo "repro: $ORQ is not an executable orq binary" >&2; exit 2; }
for v in $(env | sed -n 's/^\(GIT_[A-Za-z0-9_]*\)=.*/\1/p') ORQ_SESSION; do unset "$v"; done
export GIT_CONFIG_NOSYSTEM=1
GITBIN=$(command -v git) || exit 2
T=$(mktemp -d); T=$(cd "$T" && pwd -P); cd "$T" || exit 1
mkdir -p bin hooks home
export HOME="$T/home" XDG_CONFIG_HOME="$T/home" GIT_CEILING_DIRECTORIES="$T"
# Fakes: shipcraft prints a status with no open lock; codex and claude record that they ran.
printf '#!/bin/sh\n[ "$1" = status ] && printf "shipcraft: branch main\\nshipcraft: open locks: none\\n"\nexit 0\n' > bin/shipcraft
printf '#!/bin/sh\necho AGENT_RAN >&2\nexit 97\n' > bin/codex; cp bin/codex bin/claude
# A stand-in post-checkout hook that fails after git has switched.
printf '#!/bin/sh\necho "post-checkout: lfs smudge failed" >&2\nexit 1\n' > hooks/post-checkout
chmod 755 bin/* hooks/post-checkout
PATH="$T/bin:$(dirname "$GITBIN"):/usr/bin:/bin"
project() {
  mkdir -p "$1/docs/items" "$1/.shipcraft/briefs" && cd "$1" || exit 1
  git init -q -b main && git config user.name t && git config user.email t@example.invalid
  git config commit.gpgsign false
  printf '[roles]\nred = "codex"\ngreen = "claude"\n' > .shipcraft.toml
  printf '# Item 002: x\n\n## Frozen interface\n\n```rust\nfn x();\n```\n' > docs/items/item-002-x.md
  echo brief > .shipcraft/briefs/red.md; echo brief > .shipcraft/briefs/green.md
  git add -A && git commit -q -m init && git config core.hooksPath "$T/hooks"
  cd "$T" || exit 1
}
echo '--- orq run: the hook fails after git switch -c'
project p1
"$ORQ" run p1 002 2>&1; echo "exit $?"
echo "checked out: $(git -C p1 branch --show-current)"
echo '--- orq run --worktree: the hook fails after git worktree add -b'
project p2
"$ORQ" run p2 002 --worktree 2>&1; echo "exit $?"
echo "checked out in p2: $(git -C p2 branch --show-current)"
git -C p2 worktree list --porcelain | sed -n 's/^branch //p'
cd / && rm -rf "$T"
```

## Observed at the pre-fix sha

The script's temporary folder is written `<tmp>` here.

```text
--- orq run: the hook fails after git switch -c
orq refused: git switch failed
Why: exit 1: post-checkout: lfs smudge failed
Next: fix what git switch reported, then run again
exit 1
checked out: item/002-x
--- orq run --worktree: the hook fails after git worktree add -b
orq refused: git worktree add failed
Why: exit 1: post-checkout: lfs smudge failed
Next: fix what git worktree add reported (move or delete <tmp>/p2.orq/item-002 if nothing in it is yours), then run orq run p2 002 --worktree again
exit 1
checked out in p2: main
refs/heads/main
refs/heads/item/002-x
```

`AGENT_RAN` never appears. In the first run the refusal uses the before-the-branch Next line, but `item/002-x` is checked out. In the second, the branch exists and `git worktree list` holds `<tmp>/p2.orq/item-002` for it; deleting the folder as the Next line says leaves both. A mechanical item (`Lane: mechanical`) gives the same first refusal.

## Expected

```text
--- orq run: the hook fails after git switch -c
orq refused: git switch failed
Why: exit 1: post-checkout: lfs smudge failed
Next: set aside the session's files (git stash push --include-untracked), then git switch main && git branch -D item/002-x to start over (this drops any commit on item/002-x), or finish the item by hand on item/002-x
exit 1
checked out: item/002-x
--- orq run --worktree: the hook fails after git worktree add -b
orq refused: git worktree add failed
Why: exit 1: post-checkout: lfs smudge failed
Next: git made the worktree <tmp>/p2.orq/item-002 for item/002-x before it failed; fix what git worktree add reported, then run orq run p2 002 --worktree again to go on in <tmp>/p2.orq/item-002, or, to undo it: git worktree remove <tmp>/p2.orq/item-002 && git branch -D item/002-x (this drops every commit on item/002-x)
exit 1
checked out in p2: main
refs/heads/main
refs/heads/item/002-x
```

## Root cause

At the pre-fix sha:
- `crates/orq-adapter-git/src/lib.rs` lines 374 to 377, `GitCli::create_branch`, runs `git switch -c <branch>` and maps any non-zero exit to `ToolError::Failed`. Git runs `post-checkout` after the switch and exits with the hook's status, so the branch exists and is checked out.
- `crates/orq-core/src/lib.rs` lines 1582 to 1585 (`red_steps`, item 006 step 11) and `crates/orq-core/src/pr/item.rs` lines 183 to 185 (the mechanical lane) refuse that error with `Stage::BeforeBranch`, the Next line for before the branch, without reading the state. Item 006 step 11 said so too.
- `crates/orq-core/src/worktree.rs` lines 387 to 400 (`Tree::add`, item 017 step 5) refuse a failed `git worktree add` with a Next line that only says to move or delete the folder, without reading whether git made the branch and the worktree record.

## Fix

After a `Failed` from `create_branch`, orq reads `current_branch()`; when it is the item's branch, the refusal takes the after-the-branch Next line (item 006 choice 17). After a `Failed` from `git worktree add`, orq reads `git worktree list` and, for a new branch with no record, whether the branch exists, and names what git made and how to undo it; a locked or prunable record for the branch keeps the old line. orq does not roll back.

The tests are `crates/orq-core/tests/switch_after_change.rs`, `crates/orq-core/tests/worktree_add_after_change.rs`, `crates/orq-adapter-git/tests/hook_after_change.rs` and `crates/orq-cli/tests/run_post_checkout_hook.rs`, and item 017's criterion 13 (f) in `crates/orq-core/tests/run_in_worktree.rs`.

## Reverting for a benchmark

On a copy of the repository, map the `create_branch` error back to `Stage::BeforeBranch.tool(e)` at both call sites and the `git worktree add` error back to the Next line `fix what <what> reported (move or delete <W> if nothing in it is yours), then run orq run <project> <id> --worktree again`, with no read after the failure; or build the pre-fix sha directly. Then these tests fail: `switch_failure_on_the_branch_is_refused_after_the_branch` and `switch_failure_off_the_branch_keeps_the_before_line` in the first file; `fresh_add_that_made_the_worktree_names_both`, `existing_branch_add_that_made_the_worktree_keeps_the_branch`, `fresh_add_that_made_only_the_branch_names_the_branch` and `add_that_made_nothing_or_cannot_be_read_keeps_todays_line` in the second; `failing_hook_after_switch_gives_the_after_branch_next_on_both_lanes` and `failing_hook_after_worktree_add_names_what_git_made` in the fourth; and `early_errors_stop_at_the_failed_port_without_progress_or_run`. `add_with_git_missing_or_refused_reads_nothing` and the two tests of the third file are controls and still pass. The reproduction prints the observed text again.
````

## Limits and open points for later items (not tested here)

- Files shared with other escape items, which may run side by side under `orq queue` (Status choice 6):
  - `crates/orq-core/src/worktree.rs` with item 060 (E6, area `worktree`). Item 060's hunks are in `row`, `on_branch`, the `Tree` fields and a new provided `Worktrees::resolve`; this item's are `add`'s error arm and `Tree::made` at the end of `impl Tree` (Choices 10). A textual conflict is unlikely; whichever item merges second rebases. Item 060's fact 6 and its Limits describe today's Next line for a dangling `.orq`; once this item merges, that case gives (M). No locked case of item 060 pins that text.
  - `crates/orq-core/src/lib.rs` with any escape item that touches the core's run (item 055, E1, may). This item adds one private function and changes one line in `red_steps`.
  - `docs/escapes/`: this item adds only its own record in its branch. The README row comes after the merge (Status choice 8), so no two escape items edit the table in their branches.
- Choice 17's Next line, as frozen by spec-06, starts over with `git switch <base> && git branch -D <B>`. While the hook still fails, `git switch <base>` switches and exits 1, so the `&&` stops before the delete (fact 7). The Why names the hook's failure, and "fix what git reported" is not in choice 17's line. A later item can add it if the owner wants; spec-06 freezes the line as it is.
- A rerun by hand after the refusal resumes on the branch (fact 8) and starts a session even if the hook's work is still missing. orq does not check the checkout's content; that is item 013's resume rule and stays.
- Under `orq queue`, children always run with `--worktree` (`queue_loop.rs` 64 to 75), so only the add path occurs there, and the refused run leaves no journal row (fact 13). After (H), the planner waits for a person: its worktree has no journal row (row 8, `PersonReason::NoRows`). After (M): branch `<B>` exists and has no worktree (row 5, `BranchExists`). The queue restarts neither by itself; the person runs the Next line. This item does not change that.
- `git switch -c` that made the branch and did not check it out keeps the before-the-branch line (Choices 2). Git does not leave that state on a hook failure (fact 1); no case tests it.
- The worktree check matches the branch name, not `<W>` (Choices 4). If another process made a worktree for `<B>` elsewhere between orq's list and its add, the (H) line names `<W>` though the record is elsewhere. The same race can make (M) name a branch git did not make, and its undo would delete that branch. Both need a second process creating the same new item branch, which item 027's item lock prevents under `orq queue`; item 017's Limits already note the race for the add.
- Like item 017's kept line, the (H) and (M) lines print `<W>` and `<project>` unquoted (spec-06 point 5: lines print the path as built). With a space in the path, as in criterion 11, the person must quote them before pasting. Quoting every path in Next lines is a later item.
- A signal that ends `git switch -c` after it made the branch gets the watcher's interrupted refusal (`watch_signals` in `crates/orq-cli/src/main.rs`), which knows the branch only from the progress line `orq: branch <B> created from`. That line is not printed on a failure, so the person still gets the before-the-branch story. It is the same point-2 gap, left to a later item (item 055 owns the signal path).
- Other write steps keep their refusals: `git add`, `git commit`, `shipcraft red`, the push, `git worktree remove` after a merge, and item 049's `git worktree add --detach` for the draft tree (`DraftTree`, `GitCli::add_detached`, `crates/orq-adapter-git/src/lib.rs` 995 to 1005), which runs `post-checkout` too and maps any non-zero exit to `Failed`. Spec-06 point 2's rule applies to them too; a later item reads their state where a failure can leave a change.
- The record's row in the notes repository's tables, and the merge sha, are added by the orchestrating session after the merge, outside this repository.
- Live check: none needed. The change is a read of local git state after a local git step, with no outside system. The CLI cases run the real binary against real git with a real failing hook.

## Frozen interface

Nothing is added or changed in any public signature. The new code is private: one function in `crates/orq-core/src/lib.rs` used by both lanes, and one method of the private `Tree`, at the end of `impl Tree` in `worktree.rs`. The tests call these existing items, whose signatures stay exactly as on main at the RED's base:

```rust
// The GREEN also writes docs/escapes/pr11-c269bad37561-F1.md, exactly as the item file's "Docs" section under Behavior gives it, in its one commit; it does not edit docs/escapes/README.md.

// orq-core (crates/orq-core/src/lib.rs), unchanged
pub trait VcsRead {
    fn root(&self) -> Result<PathBuf, ToolError>;
    /// The branch checked out. `Failed` on a detached HEAD.
    fn current_branch(&self) -> Result<String, ToolError>;
    fn branch_exists(&self, name: &str) -> Result<bool, ToolError>;
    fn changed_paths(&self) -> Result<Vec<String>, ToolError>;
    fn changed_since(&self, base: &str) -> Result<Vec<String>, ToolError>;
    fn is_committed(&self, path: &str) -> Result<bool, ToolError>;
    // tag_exists has a default body
}
pub trait VcsWrite {
    /// Creates `name` at HEAD and checks it out.
    fn create_branch(&self, name: &str) -> Result<(), ToolError>;
    fn stage_all(&self) -> Result<(), ToolError>;
    fn commit(&self, message: &str) -> Result<(), ToolError>;
}
impl<'a> RunPorts<'a> {
    pub fn new(
        shipcraft: &'a dyn ShipcraftRead,
        briefs: &'a dyn ShipcraftBriefs,
        red: &'a dyn ShipcraftRed,
        items: &'a dyn ItemSource,
        vcs: &'a dyn VcsRead,
        vcs_write: &'a dyn VcsWrite,
        agents: &'a dyn AgentRunner,
    ) -> RunPorts<'a>;
}
pub fn run_red(
    project: &str,
    item: &str,
    base: &str,
    timeout: Duration,
    ports: &RunPorts<'_>,
    progress: &mut dyn FnMut(&str),
) -> Result<RedRun, Refusal>;

// orq-core (crates/orq-core/src/worktree.rs), as on main at the RED's base; a provided
// method added by item 060 needs no fake override
pub trait Worktrees {
    fn list(&self) -> Result<Vec<WorktreeEntry>, ToolError>;
    fn add(&self, path: &Path, branch: &str, from: Option<&str>) -> Result<(), ToolError>;
    fn remove(&self, path: &Path) -> Result<(), ToolError>;
    fn worktree_git_dir(&self, path: &Path) -> Result<PathBuf, ToolError>;
    fn delete_branch(&self, branch: &str, at: &Sha) -> Result<(), ToolError>;
    fn holds(&self, branch: &str, path: &str) -> Result<bool, ToolError>;
}
impl WorktreeEntry {
    pub fn with_locked(self, reason: &str) -> Self; // unchanged
}
impl<'a> WorktreePorts<'a> {
    pub fn new(
        items: &'a dyn ItemSource,
        vcs: &'a dyn VcsRead,
        trees: &'a dyn Worktrees,
        lock: &'a dyn RunLock,
        wall: &'a dyn WallClock,
        checkout: &'a dyn ItemCheckout,
    ) -> Self;
}
pub fn run_in_worktree(
    project: &str,
    item: &str,
    base: &str,
    ports: &WorktreePorts<'_>,
    progress: &mut dyn FnMut(&str),
) -> Result<ItemRun, Refusal>;

// orq-adapter-git (crates/orq-adapter-git/src/lib.rs), unchanged
impl GitCli {
    pub fn new(project: &Path) -> GitCli;
    pub fn with_environment(self, vars: &[(&str, &str)]) -> GitCli;
}
impl VcsRead for GitCli {}
impl VcsWrite for GitCli {}  // create_branch: `Failed { what: "git switch", .. }` on any non-zero exit
impl Worktrees for GitCli {} // add: `Failed { what: "git worktree add", .. }` on any non-zero exit
```

The binary: `orq run <project> <item> [--worktree]`, unchanged. Each refusal is three lines on stderr, exit 1. The texts are under Behavior; the after-the-branch Next line is item 006 choice 17's, unchanged.

## Acceptance criteria (countable)

Criteria 1 to 12 are each one `#[test]` function, with the name given; criterion 12 is a locked case changed in place. Sub-cases stay in one `#[test]` function each, as listed; the RED does not split them into separate functions. Criterion 13 has no test: the RED writes no test that reads `docs/`; the orchestrating session runs its commands. "Fails at the base" marks a case that must fail before the GREEN (main at dfec887, where these sites are as at a39c229); "control" marks a case that passes before and after.

Constants used below: `B` = `item/002-rounds-and-sha`, `PATH` = `docs/items/item-002-rounds-and-sha.md`, `P` = `/work/project`, `W` = `/work/project.orq/item-002`, `C` = 40 `c`s, `HOOK` = `exit 1: post-checkout: lfs smudge failed`. `recovery()` is the line `Next: set aside the session's files (git stash push --include-untracked), then git switch main && git branch -D item/002-rounds-and-sha to start over (this drops any commit on item/002-rounds-and-sha), or finish the item by hand on item/002-rounds-and-sha`.

### In `orq-core`, the switch (`crates/orq-core/tests/switch_after_change.rs`)

A new file. One `Fake` implements `ShipcraftRead`, `ShipcraftBriefs`, `ShipcraftRed`, `ItemSource`, `VcsRead`, `VcsWrite` and `AgentRunner`, and records each call's name in order, as `run_red.rs` does: `roles` gives `codex` red and `claude` green (the roles of `run_red.rs`); `status` gives `ProjectStatus::new("main", &[])`; `load("002")` gives `ItemSpec::new("002", "A title", Lane::Behavior, Some("fn run();")).with_path(PATH)`; `root` gives `/work/project`; `changed_paths` gives `[]`; `is_committed(PATH)` gives true (recorded as `is_committed:<path>`); `branch_exists(B)` gives false; `brief(Phase::Red)` gives `Some` of `fixtures/brief-red.md`; `create_branch(B)` gives the case's error; `current_branch` pops the case's queue of `Result<String, ToolError>` and panics when it is empty. `red`, `stage_all`, `commit`, `changed_since` and `AgentRunner::run` panic. `run_red("project", "002", "main", Duration::from_secs(3), &ports, ..)`, collecting progress. `before_calls()` is `roles, status, load, root, current_branch, changed_paths, is_committed:<PATH>, branch_exists, brief, create_branch`.

1. `switch_failure_on_the_branch_is_refused_after_the_branch`. `create_branch` gives `Failed { what: "git switch", detail: HOOK }`; `current_branch` gives `Ok("main")`, then `Ok(B)`. The result is `Err` whose text is exactly `orq refused: git switch failed`, `Why: exit 1: post-checkout: lfs smudge failed` and `recovery()`, three lines. Progress is empty. The calls are `before_calls()` then `current_branch`. Fails at the base.
2. `switch_failure_off_the_branch_keeps_the_before_line` (boundary of 1, five sub-cases). With the same `Failed`: (a) the second `current_branch` gives `Ok("main")`; (b) it gives `Err(ToolError::Failed { what: "git symbolic-ref", detail: "exit 128: fatal: ref HEAD is not a symbolic ref" })`; (d) it gives `Ok("item/003-other")`. Each gives exactly `orq refused: git switch failed`, `Why: exit 1: post-checkout: lfs smudge failed`, `Next: fix what git switch reported, then run again`; calls `before_calls()` then `current_branch`. (c) `create_branch` gives `Missing { program: "git" }` and `current_branch` gives only `Ok("main")`: exactly `orq refused: git is not installed or not on PATH`, `Why: orq run starts git and could not find it`, `Next: install git or put it on PATH, then run again`; calls exactly `before_calls()` (no read after). (e) `create_branch` gives `Err(ToolError::Refused(r))` with `r = Refusal::new("orq", "x", "y", "z")`, and `current_branch` gives only `Ok("main")`: the result is `Err(r)`, and the calls are exactly `before_calls()`. Progress is empty in each. Fails at the base ((a), (b) and (d) by their calls; (c) and (e) pass there).

### In `orq-core`, the worktree add (`crates/orq-core/tests/worktree_add_after_change.rs`)

A new file. Its `Fake` is `run_in_worktree.rs`'s, keeping only what the add path uses: `load` (gives `ItemSpec::new("002", "Rounds and SHA", Lane::Behavior, Some("interface")).with_path(PATH)`), `root` (gives `P`), `branch_exists` (pops a queue of `Result<bool, ToolError>`; logged `branch_exists:<b>`), `changed_paths` (gives `[]`; logged `changed`), `list` (pops a queue), `add` (pops a queue; logged `add:<path>:<b>:<from or ->`), `holds` (gives true; logged `holds:<b>:<p>`). `current_branch`, `changed_since`, `is_committed`, `remove`, `worktree_git_dir`, `delete_branch`, `RunLock`, `WallClock` and `ItemCheckout::run` panic. Every call is logged, progress as `say:<line>`. `run_in_worktree(P, "002", "main", ..)`. `entry(p, b, h)` and `main_tree()` (`entry(P, "main", C)`) are `run_in_worktree.rs`'s. `hook()` is `Err(ToolError::Failed { what: "git worktree add".into(), detail: HOOK.into() })`. `prefix(existing)` is the log `load:002, root, list, branch_exists:<B>, changed, holds:<main or B>:<PATH>, add:<W>:<B>:<main or ->`. In every case but criteria 5 and 7, the result is `Err(Refusal::new("orq", "git worktree add failed", HOOK, <next>))`, and in every case the log has no `say:` line and no `run:` line.

3. `fresh_add_that_made_the_worktree_names_both` (two sub-cases). `branch_exists` gives `Ok(false)`; `add` gives `hook()`. (a) `list` gives `[main_tree()]`, then `[main_tree(), entry(W, B, C)]`. (b) `list` gives `[main_tree()]`, then `[main_tree(), entry("/private/work/project.orq/item-002", B, C)]`: the record's path differs from `W`, and its branch is `B`. In both, `<next>` is (H) with `from` `Some`: `git made the worktree /work/project.orq/item-002 for item/002-rounds-and-sha before it failed; fix what git worktree add reported, then run orq run /work/project 002 --worktree again to go on in /work/project.orq/item-002, or, to undo it: git worktree remove /work/project.orq/item-002 && git branch -D item/002-rounds-and-sha (this drops every commit on item/002-rounds-and-sha)`, and the log is `prefix(false)` then `list` (no `branch_exists` after). Fails at the base.
4. `existing_branch_add_that_made_the_worktree_keeps_the_branch` (boundary of 3). `branch_exists` gives `Ok(true)`; the lists as in 3 (a); `add` gives `hook()`. `<next>` is (H) with `from` `None`: `git made the worktree /work/project.orq/item-002 for item/002-rounds-and-sha before it failed; fix what git worktree add reported, then run orq run /work/project 002 --worktree again to go on in /work/project.orq/item-002, or, to undo it: git worktree remove /work/project.orq/item-002 (item/002-rounds-and-sha and its commits stay)`. The log is `prefix(true)` (`holds:<B>:<PATH>`, `add:<W>:<B>:-`) then `list`. Fails at the base.
5. `fresh_add_that_made_only_the_branch_names_the_branch`. `branch_exists` gives `Ok(false)`, then `Ok(true)`; `list` gives `[main_tree()]` twice; `add` gives `Err(ToolError::Failed { what: "git worktree add".into(), detail: "exit 128: fatal: could not create leading directories".into() })`. The refusal's Why is that detail. `<next>` is (M): `git made the branch item/002-rounds-and-sha before it failed, and no worktree; fix what git worktree add reported (move or delete /work/project.orq/item-002 if nothing in it is yours), then run orq run /work/project 002 --worktree again, which adds /work/project.orq/item-002 for item/002-rounds-and-sha, or, to undo it: git branch -D item/002-rounds-and-sha (this drops every commit on item/002-rounds-and-sha)`. The log is `prefix(false)`, `list`, `branch_exists:<B>`. Fails at the base.
6. `add_that_made_nothing_or_cannot_be_read_keeps_todays_line` (boundary of 3 to 5, five sub-cases). `<next>` is today's: `fix what git worktree add reported (move or delete /work/project.orq/item-002 if nothing in it is yours), then run orq run /work/project 002 --worktree again`. `add` gives `hook()`.
   - (a) fresh; `branch_exists` `Ok(false)` twice; `list` `[main_tree()]` twice. Log: `prefix(false)`, `list`, `branch_exists:<B>`.
   - (b) fresh; `branch_exists` `Ok(false)`, then `Err(ToolError::Failed { what: "git show-ref".into(), detail: "d".into() })`; `list` `[main_tree()]` twice. Log: as (a).
   - (c) fresh; `branch_exists` `Ok(false)` once; `list` `[main_tree()]`, then `Err(ToolError::Failed { what: "git worktree list".into(), detail: "d".into() })`. Log: `prefix(false)`, `list`.
   - (d) existing branch; `branch_exists` `Ok(true)` once; `list` `[main_tree()]` twice. Log: `prefix(true)`, `list` (no `branch_exists` after).
   - (e) fresh; `branch_exists` `Ok(false)` once; `list` `[main_tree()]`, then `[main_tree(), entry(W, B, C).with_locked("initializing")]`. Log: `prefix(false)`, `list` (no `branch_exists` after).
   Fails at the base (by the logs).
7. `add_with_git_missing_or_refused_reads_nothing` (control, two sub-cases). Fresh; `branch_exists` `Ok(false)` once; `list` `[main_tree()]` once. (a) `add` gives `Err(ToolError::Missing { program: "git".into() })`: the result is exactly `orq refused: git is not installed or not on PATH`, `Why: orq run starts git and could not find it`, `Next: install git or put it on PATH, then run again`. (b) `add` gives `Err(ToolError::Refused(r))` with `r = Refusal::new("orq", "x", "y", "z")`: the result is `Err(r)`. In both, the log is exactly `prefix(false)`.

### In `orq-adapter-git` (`crates/orq-adapter-git/tests/hook_after_change.rs`)

A new file. It uses `fixtures/run_support.rs` as `git_cli.rs` does (`Case`, `baseline`, `git`) and `git_cli.rs`'s `adapter(c, project)` and `failed` helpers, copied. After `c.baseline()`, each case writes `<root>/hooks/post-checkout`, mode 755: `#!/bin/sh`, `echo "post-checkout: lfs smudge failed" >&2`, `exit 1` (`Case::init` sets `core.hooksPath` to `<root>/hooks`). Both are controls: they document the git behavior the core relies on (fact 1).

8. `post_checkout_failure_after_switch_leaves_the_branch_checked_out` (control). `create_branch("item/002-x")` is `Failed` with `what` `git switch` and a `detail` that contains `post-checkout: lfs smudge failed`; then `current_branch()` is `Ok("item/002-x")`.
9. `post_checkout_failure_after_worktree_add_leaves_branch_and_record` (control). `Worktrees::add(<root>/wt, "item/002-x", Some("main"))` is `Failed` with `what` `git worktree add` and a `detail` that contains `post-checkout: lfs smudge failed`; then `branch_exists("item/002-x")` is `Ok(true)`, and `list()` has a record whose `branch()` is `Some("item/002-x")` and whose path, canonicalized, is `<root>/wt` canonicalized.

### In `orq-cli` (`crates/orq-cli/tests/run_post_checkout_hook.rs`)

A new file. It uses `fixtures/run_support.rs` (`Case`, `init`, `write`, `git`, `fixture`, `quote`, `text`, `clean_command`). `prepare(c)`: `c.init()`; writes `.shipcraft.toml` from the fixture `shipcraft.toml`, `docs/items/item-002-rounds-and-sha.md` and `docs/items/item-901-readme-word.md` from the fixtures, `.shipcraft/briefs/red.md` and `green.md` from `brief-red.md` and `brief-green.md`, and `README.md` with `teh word\n`; `git add --all` and `git commit -m init`. Then it writes, mode 755, with shell builtins only (the `PATH` below holds no `/usr/bin`): `<root>/bin/shipcraft` (`#!/bin/sh`; when `$1` is `status`, `echo "shipcraft: branch main"` and `echo "shipcraft: open locks: none"`; then `exit 0`); `<root>/bin/codex` (`#!/bin/sh`, `echo codex >> <root>/ran`, `exit 97`) and `<root>/bin/claude` (the same with `claude`); and `<root>/hooks/post-checkout` as in criteria 8 and 9. `invoke(c, args)` runs `env!("CARGO_BIN_EXE_orq")` through `c.clean_command(.., &c.project)` with `PATH` `<root>/bin:<root>/tools` and `TMPDIR` `<root>/tmp` (created), `ORQ_SESSION` removed, with `args`. `<project>` is `c.project` as a string. In every case: exit 1, stdout empty, stderr exactly three lines, `<root>/ran` does not exist, and `<project>/.git/orq/journal.jsonl` does not exist or is empty.

10. `failing_hook_after_switch_gives_the_after_branch_next_on_both_lanes` (three sub-cases, one `Case` each). (a) `invoke(c, ["run", <project>, "002"])`: stderr is `orq refused: git switch failed`, `Why: exit 1: post-checkout: lfs smudge failed`, and `recovery()`; `git branch --show-current` in the project prints `item/002-rounds-and-sha`. (b) the mechanical item, `["run", <project>, "901"]`: the same first two lines, and `Next: set aside the session's files (git stash push --include-untracked), then git switch main && git branch -D item/901-readme-word to start over (this drops any commit on item/901-readme-word), or finish the item by hand on item/901-readme-word`; `item/901-readme-word` is checked out. (c) the mechanical item when `git switch -c` makes nothing: after `prepare(c)`, `c.git(&["branch", "item"])`; then `["run", <project>, "901"]`: line 1 is `orq refused: git switch failed`, line 2 starts with `Why: exit 128: `, line 3 is `Next: fix what git switch reported, then run again`; `git branch --show-current` prints `main` (fact 14). Fails at the base ((a) and (b); (c) passes there).
11. `failing_hook_after_worktree_add_names_what_git_made`. `invoke(c, ["run", <project>, "002", "--worktree"])`, where `<w>` is `<root>/project with spaces.orq/item-002` (`c.root` is canonical). stderr is `orq refused: git worktree add failed`, `Why: exit 1: post-checkout: lfs smudge failed`, and `Next: git made the worktree <w> for item/002-rounds-and-sha before it failed; fix what git worktree add reported, then run orq run <project> 002 --worktree again to go on in <w>, or, to undo it: git worktree remove <w> && git branch -D item/002-rounds-and-sha (this drops every commit on item/002-rounds-and-sha)`. In the project, `git branch --show-current` prints `main`, and `git worktree list --porcelain` has the line `branch refs/heads/item/002-rounds-and-sha`. Fails at the base.

### Changed in place (`crates/orq-core/tests/run_in_worktree.rs`)

12. Item 017's criterion 13 (f), sub-case 5 (the `_` arm) of `early_errors_stop_at_the_failed_port_without_progress_or_run`, keeps its name, its `adds` and its expected refusal. Two lines are added. After `f.adds = …;` it sets `f.lists = q(vec![Ok(vec![main_tree()]), Ok(vec![main_tree()])]);`. After `log = made(false)[..7].to_vec();` it adds `log.extend(["list".into(), format!("branch_exists:{B}")]);`. Nothing else in the file changes. Fails at the base (its log). This is the one locked case this item changes; it counts toward this item's cases.

### Docs (no test; the orchestrating session checks it)

13. Before the merge, on the PR's head, each of these holds:
    - `docs/escapes/pr11-c269bad37561-F1.md` equals, byte for byte (`diff`), its block under Behavior: the lines inside the four-backtick fence that follows the file's name, without the fences.
    - `grep -rnE '/Users/|/home/|/private/|/var/folders/|/tmp/|~/' docs/escapes/pr11-c269bad37561-F1.md` prints nothing.
    - `git diff --name-only <base>...HEAD -- docs/items docs/escapes/README.md` prints nothing (the old item files do not change; the amendments are recorded here; the README row comes after the merge).

    After the merge, on main, once the orchestrating session's docs-only commit is in: `grep -c '^| \[pr11-c269bad37561-F1\]' docs/escapes/README.md` prints 1, and that line equals the row under Behavior.

    A mismatch does not reopen the GREEN (it makes one commit). The orchestrating session fixes it on main after the merge as a docs-only commit and the PR notes it.

### Locked cases the change could affect

One changes in place (criterion 12). None else is expected to fail (fact 10):
- `crates/orq-core/tests/run_red.rs`, item 006 AC 8, `create_and_agent_start_errors_stop_without_end_or_handover`, subcase 0: `create_branch` gives `Failed`, and the fake's second `current_branch` answer is the item's branch, so the refusal becomes the after-branch one. The subcase asserts the first line, three lines, no progress and no session, so it still passes. Criterion 2 (a) is the boundary with the branch still `main`.
- `crates/orq-core/tests/run_in_worktree.rs`: every other case. Only 13 (f) has an add that fails.
- `crates/orq-core/tests/run_in_worktree_nested.rs` and `run_in_worktree_paths.rs`: no add fails (their `adds` stay `Ok`). `draft_join.rs` and `draft_session_dir.rs` fail `DraftTree::add_detached`, which this item does not touch.
- `crates/orq-adapter-git/tests/git_cli.rs` AC 21 (`create_branch_checks_out_at_head_and_duplicate_is_a_switch_failure`) and `git_worktrees.rs` (item 017 criterion 15): the adapter does not change.
- The `orq-cli` tests of `--worktree`, the RED, the mechanical lane and resume (fact 10).
- `crates/orq-adapter-item-files/tests/item_areas.rs` (item 023 criterion 10) loads every `docs/items/*.md`, this file among them: its `Area:` line names two valid areas and its `Fixes release:` line a well-formed tag. Whether the tag exists is checked when `orq run` starts the RED (item 040).
- `orq-arch`'s blueprint case: no crate and no dependency is added.

Which case is which rule's boundary (red.md's "two cases per rule"):
- "a switch that left the branch checked out is refused after the branch": criteria 1 and 10 (a) and (b) are ordinary cases; 2 (a), (b) and (d) are its boundaries (another branch, a failed read); 10 (c) is the boundary on the mechanical lane (the switch made nothing); 2 (c) and (e) show `Missing` and `Refused` are not read; 8 is the git fact it relies on.
- "a worktree add names what git made": criteria 3 and 11 are ordinary, and 3 (b) shows the record is matched by branch, not path; 4 and 5 are its boundaries (the branch existed; only the branch was made); 6 and 12 are "nothing made, a locked record, or unreadable"; 7 shows `Missing` and `Refused` are not read; 9 is the git fact.

## Expected size

11 new test functions (criteria 1 to 11, one function each) and 1 locked case changed in place (criterion 12): 12 in all, the budget. They hold 24 sub-cases: 1, 5, 2, 1, 1, 5, 2, 1, 1, 3, 1 and 1 for criteria 1 to 12. Nine functions fail at the base (criteria 1 to 6, 10, 11 and 12); three are controls (7, 8 and 9). If the RED cannot cover a criterion within these 12 functions, it stops before `shipcraft red` and reports.

Budget per criterion: 1 function each for criteria 1 to 12; criteria 2, 3, 6, 7 and 10 hold their sub-cases in one function each.

Lines, predicted:
- product code: about 53 changed lines (fact 9: 47 added, 6 removed), in `crates/orq-core/src/lib.rs` (the helper and one call), `crates/orq-core/src/pr/item.rs` (one call) and `crates/orq-core/src/worktree.rs` (the error arm and `Tree::made`), for criteria 1 to 7, 10, 11 and 12; at 1.44x, about 76. Far under the 1,000-line split rule.
- tests: about 190 lines in `switch_after_change.rs` (criteria 1 and 2), about 230 in `worktree_add_after_change.rs` (3 to 7), about 60 in `hook_after_change.rs` (8 and 9), about 150 in `run_post_checkout_hook.rs` (10 and 11), and 2 in `run_in_worktree.rs` (12).
- docs: about 120 lines in the record (criterion 13), and 1 README row added after the merge.

The split rule counts product lines only (test and docs lines are not counted): about 53, or about 76 at 1.44x, far under 1,000, so no split. For reference, all lines together are about 760. If the item had to be split, the worktree half (criteria 3 to 7, 9, 11 and 12, `Tree::add`, and the item 017 amendment) would move to a follow-up item, and this item would keep the switch on both lanes.
