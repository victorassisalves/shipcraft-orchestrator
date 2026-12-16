# Item 138: Pending says when a waiting item's PR is already merged

Lane: behavior
Area: app, json, pending
Branch: item/138-pending-says-merged

This is a new behavior, with no line that names a release it fixes. The RED runs `shipcraft red` without `--fix`.

What changes:
- When an item waits for a person and Shipcraft's record on this machine says its last lock was merged, `shipmaster pending` says so, with the pull request's number.
- Its command is then `shipmaster close … --from-report`, and no longer `shipmaster run`, which can start a paid session on merged work. While the item is still checked out, `next` says to check that checkout and remove it first.
- Each entry of `shipmaster pending --json` gains the key `merged`.

Order and release: after items 133 to 135, which are on main. It does not need items 136 and 137. No mechanical pre-item is needed.

Status: draft by Claude, 2026-12-15. The pre-RED gate passed on 2026-12-15, in a scratch clone at 91db7da: at the RED 9 of the 12 cases fail and the controls 3, 7 and 8 pass; at the GREEN the whole workspace suite passes (1,583 cases), and of the existing test files only the golden file of case 12 changed. Every size, time and "Fails at RED" below is measured. Measured again the same day, after a review changed choice 7 and the cases.
- choice 1: the source is `shipcraft report --json`, through the port `ShipcraftReport` that `shipmaster report` and `shipmaster close` use. It needs no network. `pending` must not call `gh`: a locked case pins that.
- choice 2: only a positive answer is shown. "Not merged" and "not known" look the same there, for example after a merge with GitHub's button. So `merged` is an object or `null`, never `false`.
- choice 3: the rule is the one `shipmaster close --from-report` uses: the lock of the item's latest work (item 134). So the command given can do what it says.
- choice 4: only entries with the reason `refused`, `failed` or `ok_end` are looked up. The report runs at most once for each project, and not at all for a project with no such entry that has a lock.
- choice 5: only `shipmaster pending` reads the report. `shipmaster answer` and the queue's notices do not: the queue reads its waits again and again.
- choice 6: a report that fails, or does not answer in 10 s, changes nothing and prints nothing. The entry is today's. The adapter's own limit is 5 minutes, too long for a view. On this repository's records the report took 3.9 s (fact 9), so a much slower or busier machine can pass the 10 s and show `null`.
- choice 7: the command is `close`, never `run`, with a worktree or with none. `run` can start a session on merged work in both (facts 2 and 3); `close` starts none, and refuses while the item is checked out. So the command is right from the start: the person removes the checkout, then runs it. "Run `shipmaster pending` again" would not do: an `ok_end` item whose worktree is gone and whose branch is kept is in no list (run by the gate).
- choice 8: a held entry gains only `merged`. A person set it aside, so it stays held, on one line, whether the `hold` came before the merge or after.

Open decisions for Victor (the recommended answer is what this file does):
- (a) choice 5: the read happens on each `shipmaster pending`, 3.9 s here for each project it applies to (fact 9; item 041 measured about 1 s on fewer records), against a flag that asks for it. `pending` starts no `shipcraft` today.
- (b) choice 6: a failed report, one past the 10 s included, is silent, against a notice or a longer limit.
- (c) choice 7: a new action word, `close`, against keeping `rerun` with another command.
- (d) choice 8: a held entry keeps its action and its one line, against showing the merge and the `close` command there too.
- (e) choice 7: the person removes the worktree by hand, and the journal gets a `closed` row, not a `merged` one, also where `run` would have recorded the merge and removed the worktree itself (a clean worktree at the merged head, after a squash merge). An `ok_end` entry that shows as merged loses its rerun command the same way. The other way is a guard in `run`: look for a merged PR before any session, then send the person to `run`. It changes `run`, so it is an item of its own (L2).

Sources: items 041, 053, 066, 069, 082, 085, 133, 134 and 135; ADR-012; `docs/specs/spec-04-cli.md`.

## Discovery card

- Problem:
  - After a refused fix round, the refusal tells the person to merge by hand. Nothing then tells them to run shipmaster again, so no `merged` row is written and the item stays in `pending`. It happened on items 124, 125 and 134.
  - The desktop app cannot show that such an item has only its record left to write.
- Success signal:
  - After `shipcraft merge` on this machine, the next `shipmaster pending` shows the entry as merged. Its command, run as given, closes the item on that record when it is not checked out (a `closed` row), and the entry leaves the list. While the item is checked out, the same command refuses and changes nothing; it works once the checkout is gone. It never starts an agent session, whatever the merge method and wherever the worktree stands.
  - An entry with nothing known about its merge is today's entry, but for `"merged": null`.
- Out of this item:
  - recording the merge with no command from a person;
  - merges this machine did not see; items with no lock (the mechanical lane);
  - the texts of the refusals that say "merge it yourself" (L3);
  - a guard in `shipmaster run` for a merged item (L2).
- Process:
  - Pre-RED gate in a scratch clone (done): the sizes, each "Fails at RED", one full run of the GREEN state, and the time of `shipmaster pending` (fact 9). The limit, the time before plus one `shipcraft report --json` plus 100 ms, holds narrowly: 4.17 s of 4.24 s.
  - On the real journal, with the `merged` rows of items 124, 125 and 134 taken out, `pending` shows all three as merged, each with its right pull request.
  - The gate also ran the command of the new entries as it is printed (cases 9 and 10), and once with the real `shipcraft`. A review of the first draft, which gave `run` to an entry with a worktree, found the three failures of fact 2; choice 7 is the answer to them. The real `shipcraft report --json` changes no file (fact 10).
  - RED stubs: the types and functions of Frozen interface. `merge_projects` gives an empty list, `with_merges` gives the view back, `merged` gives `None`. The app calls nothing new yet.
  - The GREEN makes one commit and stops above 694 added product lines.

## Measured for this item

Read at 91db7da, and run by the gate where it says so.

1. A `refused` entry has the action `rerun` and a text that never names a merge; only `ok_end` says that the command sees it (`crates/shipmaster-core/src/pending.rs`, `RERUN_NEXT` and `OK_END_RERUN`).
2. A rerun records a merge with no session when the PR was merged at HEAD (`PrStage::resume` and `merged_at`, `crates/shipmaster-core/src/pr.rs`; `Decision::Merged`, `pr/journaled/resumable.rs`). When it was merged at another commit, the rerun refuses, if it gets that far. With a dirty tree it refuses before it reads any PR (`resume_at`, rule (b), and `after_close_lock`, `resume.rs`). After a `refused` fix row the gate ran it on main's code: with a squash merge and a clean worktree at the merged head, the run records the merge. But rules (c) and (e) of `resume_at` start a session before any PR is read, and a PR that GitHub does not find is opened again. The gate ran three cases, with fake tools, where the rerun of a merged item does harm:
   - The PR was merged with a merge commit that local main has. `main...HEAD` is then empty, so the run starts a new RED session, and the next `pending` no longer knows the merge: the latest work has no lock.
   - The worktree is at the RED commit, its lock open there, and the item was finished and merged from another checkout: the run starts a paid GREEN session.
   - GitHub has no PR under the item's branch name, and the worktree is at the commit that closed the lock: the run calls `shipcraft pr` on the merged work.
3. An item whose last row is `refused` or `failed` waits for a person even with no worktree and no branch (`decide`, step 4, `crates/shipmaster-core/src/queue.rs`), and `pending` gives it the `run` command. That run is a fresh start: the gate ran it, with fake agents, on the project of case 10, and it made a new worktree from main and started a RED session.
4. `close_rows` and its private `last_lock` hold the rule of choice 3 (`crates/shipmaster-core/src/close.rs`). `close` refuses an item that is checked out.
5. `pending` and `answer` both call `pending_view` (`crates/shipmaster-app/src/read.rs:55` and `:82`), and the queue's notices come from `pending_waits` (`crates/shipmaster-app/src/queue.rs:131`). So its signature and `PendingEvidence` stay as they are, and the new step comes after it, in `pending` alone.
6. `delivery()` runs nothing in a project with no `.shipcraft.toml` (`crates/shipmaster-adapter-shipcraft/src/lib.rs`). The projects of `pending.rs`, `pending_evidence.rs` and of the pending case of `json_snapshots.rs` have no such file, and none of their rows holds a lock. So those cases need no fake `shipcraft`.
7. `takes` gives the answers for the actions `rerun`, `pr_stage` and `judge_test` only (`pending.rs:861`). Any other action takes none. `PendingEntry::held()` is a `hold` answer on an action that takes one, so an entry turned to `close` would stop being held.
8. `delivery()` runs under the adapter's short deadline, 5 minutes (`SHORT_DEADLINE`, `crates/shipmaster-platform/src/runner.rs`); `with_deadlines` gives one caller another.
9. Times, medians of 11 runs of release builds on a busy machine, in a clone of this repository with its real records (126 locks, 177 pull requests) and three entries to look up in that one project: `shipcraft report --json` 3.90 s, `shipmaster pending` 0.24 s before and 4.17 s after.
10. The real `shipcraft report --json` (2.99.0) ran in a disposable clone with a copy of those records, a changed file, an untracked file and a stale git index. No file there changed, the git folder included (content, mode, size and times), nor in its temporary folder or in an empty home folder. It called `git` only to read, with no fetch, and never `gh`.

## Behavior

### `shipmaster-core`

- An entry is looked up when its reason is `refused`, `failed` or `ok_end` and its item has a lock by the rule of choice 3.
- It is merged when the report has a line for that lock with the state `merged`. The number is that of the first `merged_pr` line that holds the lock, or `null` when there is none.
- A held entry gains only `merged`, with a worktree or with none: its action, answers, `next`, command and `held` stay, its text stays one line, and it counts as held. The rules below are for the others.
- A merged entry has the action `close`, the `close` command and no answer to take.
- Its `next` is the first text below while the item is checked out, by the rule `close` refuses on: the item has a worktree, or its branch is checked out in the project checkout (the old layout) or in another worktree. Otherwise it is the second.
- `id`, `reason`, `why`, the evidence, `pr` and the order of the entries do not change.

### `shipmaster-app`

`read::pending` builds the view as today. For each project of `merge_projects` it calls `delivery()` once, with a deadline of 10 s through `with_deadlines`, and passes an `Ok(Some(read))` to `with_merges`. Any other answer is dropped.

### Docs (the GREEN's edits)

- `docs/specs/spec-04-cli.md`: the `shipmaster pending` bullet (the merge, its source, and that `null` means not known), and the `close` action.

## Frozen interface

```rust
// shipmaster_core
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingMerge { /* private */ }
impl PendingMerge {
    pub fn lock(&self) -> &str;        // "4defac81cc18", as shipcraft report names it
    pub fn pr(&self) -> Option<u64>;
}
impl PendingEntry { pub fn merged(&self) -> Option<&PendingMerge>; }
impl PendingView {
    /// The projects with an entry to look up, each once, in the order of the entries.
    pub fn merge_projects(&self, status: &StatusView) -> Vec<String>;
    /// The view with what `read` says of the entries of `project`. `program`: as in `pending_view`.
    pub fn with_merges(self, status: &StatusView, project: &str, read: &DeliveryRead,
        program: &Path) -> PendingView;
}
```

`shipmaster-pending`, version 1, each entry gains one key:

| Key | Value |
|---|---|
| `merged` | `null`, or `{"lock": "<id>", "pr": <number or null>}` |

The program prints sorted keys, so `"merged"` stands between `"list"` and `"next"` in each entry, and `"lock"` before `"pr"` in the object. `action` has one new value, `close`, with `"answers": []`.

The texts. `<pr>` is `PR #<n>`, or `its PR` when the number is `null`:

- `next`, while the item is checked out: `<pr> is already merged, by Shipcraft's record on this machine; the item is still checked out: check that checkout for unmerged work, remove the worktree yourself, or switch the project checkout back to main, then run the command, which closes the item on that record and refuses until then; do not run the item again, since that can start a new session`
- `next`, otherwise: `<pr> is already merged, by Shipcraft's record on this machine; run the command, which closes the item on that record; do not run the item again, since with no worktree it can start over with a new RED`
- The `close` command's `argv`: `<program>`, `close`, `<file>`, `<project>`, `<item>`, `--from-report`. `<program>` is that of today's `run` command. `<file>` is the queue file's path alone, with no `--queue=`. `<project>` is the project's name in that file, and not its path, which is what the `run` command carries. Example: `shipmaster close /q/queue.toml p1 901 --from-report`.
- The text view gains one line, right after `  run: …` and before `  pr: …`: `  merged: PR #<n>, lock <id>`, or `  merged: lock <id>` with no number. A held entry has no such line.

What the fake `shipcraft` of a test must do, since the existing reader refuses anything else. It answers `report --json` with exit 0 and these lines on stdout, and the project has a `.shipcraft.toml`:

- First, a line with `"kind":"meta"` and a `first_at` that is not `null`.
- For each lock, a line with all of `kind` (`"lock"`), `lock` (the bare id, with no folder and no `.json`), `change_kind`, `state`, `redos`, `reviews` (an object with `passed`, `refused` and `error`), `first_review_approved`, `fixes_release`, `red_to_merge` and `unobserved` (an array). `first_review_approved`, `fixes_release` and `red_to_merge` may be `null`.
- For each pull request, a line with all of `kind` (`"merged_pr"`), `pr`, `locks` (bare ids), `rounds`, `changes_requested`, `first_round_approved` and `red_to_merge`. The last two may be `null`.
- A line with a key missing is skipped. When no lock line, or no `merged_pr` line, of those given can be read, the whole report is an error.
- Case 9 asserts that no agent, no `gh` and no `shipcraft pr` runs, so their fakes record each call. For its worktree at the RED commit the fake also answers `status` with the lock open, so that a wrong `run` command would start the GREEN and fail the case.
- The journal's rows hold the lock as `.shipcraft/locks/<id>.json`: the `end` of a RED, and the `start` of a GREEN or a fix. The other rows hold none, as in the real journal.

Unchanged: `pending_view`, `PendingEvidence`, `pending_waits`, `shipmaster answer`, the notices, every exit code and refusal, and the documents `shipmaster-status`, `shipmaster-answer` and `shipmaster-report`.

## Acceptance criteria (countable)

In `crates/shipmaster-core/tests/pending_merged.rs` (new), with views gathered through fakes as in `status_view.rs`:

1. `a_merged_item_still_checked_out_is_closed_after_its_checkout`: the reasons `refused` (of a fix), `failed` and `ok_end`, each with a worktree: `merged`, the `close` action, its `argv`, no answers and the first text; the fields that never change are those of before. The same with the branch checked out in the project, and in another worktree. A read given for another project changes nothing. Fails at RED.
2. `with_no_checkout_the_command_closes_the_item`: the same three with no worktree: the same action, `argv` and answers, with the second text. Fails at RED.
3. `what_is_not_known_changes_nothing`: the states `open`, `closed` and `merge_not_observed`; no line for the lock; no lock; a merged lock followed by a RED start with no lock; the first of two locks merged but not the last. Each entry equals the one before. Control: passes at RED.
4. `the_pr_is_the_one_that_holds_the_lock`: three pull requests: one that does not hold the lock, then two that do, the first of them with two locks. The number is that of the first of those two. A merged lock with no pull request gives `null` and the text `its PR`. Fails at RED.
5. `only_projects_with_an_entry_to_look_up_are_read`: the order, and each once. A project with only a wrong test, a running merge wait, a stale base, or a `refused` entry with no lock is not there. Fails at RED.

In `crates/shipmaster-cli/tests/pending_merged.rs` (new), with the harness of `pending_evidence.rs` and a fake `shipcraft`:

6. `pending_names_the_merged_pr`: the text view and the JSON, of two projects. The report of the first fails: its entry is today's, with `merged` `null`. The second has two merged items, one of them with a worktree and a queue log that names another PR: its lines come in the order `run:`, `merged:`, `pr:`, and `pr` keeps the log's number. The exact calls: one `report --json` in each project's folder. `gh` is not called, and no file changes. Fails at RED.
7. `shipcraft_does_not_run_when_nothing_needs_it`: no entry to look up (a wrong test with a lock, a `refused` entry with none), and a project with no `.shipcraft.toml`. Control: passes at RED.
8. `a_report_that_fails_is_silent`: exit 1 with a refusal, output that is not the report, no `shipcraft` on the PATH, and a `shipcraft` that does not answer (the view comes within 30 s; at the GREEN this case takes about 12 s): today's text, exit 0, and an empty stderr. `answer` with `retry` does not run `shipcraft`. The case does not check the exact 10 s, so the review of the GREEN must read the constant. Control: passes at RED.
9. `a_merged_item_is_closed_once_its_worktree_is_gone`: three items with a worktree. (i) A `refused` fix, its branch merged into local main with `--no-ff`. (ii) A `failed` GREEN, its worktree at the RED commit with the lock open there. (iii) An `ok` GREEN. The command of each entry, run as printed, refuses with exit 1 and changes no file. Once the worktree is removed and the branch kept, the same command writes one `closed` row, and `pending` no longer lists the item. No agent session, `gh` or `shipcraft pr` ever starts. Fails at RED: the entry does not say it is merged.
10. `with_worktree_and_branch_gone_the_command_closes_the_item`: the `refused` fix with its worktree and branch gone: the second text, and the command writes one `closed` row with the source `shipcraft-report`; `pending` no longer lists it. Fails at RED.
11. `a_held_entry_stays_held_when_it_is_merged`: three `refused` items: one with no worktree and one with a worktree, both answered `hold` with `shipmaster answer` before the merge, and one with no worktree answered after `pending` showed `close`. One text line each, the last line counts them as held, and in the JSON `held` is `true`, the top-level `held` counts them, `merged` is the object, and `action`, `next`, `command` and `answers` are today's. Fails at RED.

### Locked cases changed in place

12. `crates/shipmaster-cli/tests/json_snapshots.rs`, `orq_pending_v1_matches_its_golden_file`: `fixtures/json-v1/shipmaster-pending.json` gains `"merged": null,` in each of its 4 entries, on a line of its own between `"list"` and `"next"`. Only the golden file changes. Fails at RED.

### Locked cases the change could affect

None changes: the gate ran them all.

- `json_gains_pr_refusal_and_decisions_under_version_1` (`pending_evidence.rs`) and the schema case of `pending.rs`: their tables ask for the keys they name, and allow a new one.
- `repeated_reads_are_stable_never_write_fetch_or_call_gh_even_inside_a_session` (`pending.rs`) passes: no `.shipcraft.toml`, no `gh`.
- `crates/shipmaster-app/tests/documents.rs` passes: its pending document has no entry.
- `crates/shipmaster-arch/tests/entry_layer.rs` passes: the new calls are in the app, not in the CLI.

| Boundary | Cases |
|---|---|
| Merged, not merged, not known | 1, 3 |
| Worktree, none, old layout, another checkout | 1, 2, 9, 10 |
| A number, none | 4 |
| When the report runs, and in which project | 5, 6, 7 |
| A report that fails or hangs | 6, 8 |
| Local main holds the branch; worktree at the RED commit | 9 |
| Held, with a worktree and with none | 11 |

## Limits and open points for later items (not tested here)

- L1: a merge with GitHub's button, or on another machine, is not in Shipcraft's record, so `merged` stays `null`.
- L2: `shipmaster answer` does not read the report. A `retry` or a `hold` for an entry that now shows `close`, with `answers` `[]`, is still taken, as today, and after a `retry` the queue could start that item again, with a worktree too: the paid sessions of fact 2. `shipmaster run` typed by hand on a merged item has the failures of facts 2 and 3, as today. A guard in `run`, which looks for the merge before any session, is a later item.
- L3: about a dozen refusals end with "merge it yourself" and do not name the rerun. Their texts stand in many locked files. Two of them also say "shipmaster run does not resume", which is no longer true (`pr.rs:1479` and `:1531`). A mechanical text change of its own can correct those two, with the tests that pin them. The text of a `refused` entry (`RERUN_NEXT`) cannot go with it: it is in the golden file, which only the RED of a behavior item may edit (`fixtures/json-v1/README.md`).
- L4: the text view does not say that a held entry is merged; the JSON does.
- L5: an item with the reason `branch_exists`, `two_interrupts` or `old_layout` is not looked up. A merged `ok` end checked out in the project checkout has the reason `old_layout`.

## Expected size

12 cases: 11 new, 3 of them controls (3, 7 and 8), and 1 changed in place. The cap is 24.

Product lines, measured from main to the gate's GREEN (the RED's stubs included) with `git diff --no-renames --numstat`, without tests and docs: 175 added and 17 removed (core 148 and 11, app 27 and 6); the spec is 1 and 1 more. The limit is 694 added; at 1.44x, 175 is about 252. Tests: 1,078 lines added (core 452, CLI 622, golden file 4).

## For the desktop app

> `shipmaster-pending` (still version 1): each entry gains `merged`.
>
> - `merged` is `null`, or `{"lock": "<id>", "pr": <number or null>}`. An object means that the PR is merged and only the record is missing. `null` means "not known", so never show it as "not merged". Read a missing key as `null`.
> - `action` has a new value, `close`, for each merged entry that is not held. Its `command` is `shipmaster close … --from-report`, and its `answers` is `[]`. Show the command as you show the one of `rerun`. While the item is checked out (`worktree` is not `null`, or `next` says so) the command refuses and changes nothing: show `next` beside it.
> - `pr` keeps its meaning: the PR the item's queue log names. It can be `null` when `merged.pr` has a number.
> - `shipmaster pending` takes longer for each project with such an item, since it runs `shipcraft report` (3.9 s on the Shipmaster repository). When that does not answer, the wait is 10 s for each such project, one after the other, plus up to a few seconds to stop it; the entries then have `merged` `null`.
> - A held entry that is merged keeps `"held": true`, its action and its command, and has the `merged` object.
> - `shipmaster-status` and `shipmaster-answer` do not change.
