# Item 141: After a hand repair, shipmaster gives the command to go on

Lane: behavior
Area: app, pending, run
Branch: item/141-resume-after-a-repair

This is a new behavior, with no line that names a release it fixes. The RED runs `shipcraft red` without `--fix`.

What changes:
- An item stopped on a wrong test, and a person had the test repaired. When the last commit of the item's checkout changed the lock, is not the commit the last GREEN started from, and the lock is open, `shipmaster pending` prints the `shipmaster run` command that goes on. Otherwise the entry is today's. This is the rule `run` uses: a repair commit meets it, and so do the few other commits of L9.
- `shipmaster run` without `--worktree`, on an item whose branch is checked out in a worktree, says so and names the command with `--worktree`. Today it names two git commands that git refuses there.

Order and release: after items 053, 069 and 138, which are on main. It does not need item 137. No mechanical pre-item is needed.

Status: draft by Claude, 2026-12-16; the pre-RED gate ran the same day. The facts below were run with main's binary at 865b017, in a scratch clone with real commits of item 138 and fake agents. The gate wrote the 13 cases and then the code in a throwaway clone of 865b017: 9 cases failed at the RED and the 4 controls passed, and at the GREEN all 13 passed, with the whole suite (1,594 tests) and no locked case changed. The sizes are measured.
- choice 1: the rule is the one `shipmaster run` uses: `resume_at` answers `Green`, and the wrong-test guard finds a new commit for the same lock. So the command given does not refuse because of the branch, except in the states of L7. `pending` does not run `shipmaster run` to find out.
- choice 2: the facts come from git and from the key `state` of the lock file, as the last commit holds it. `shipcraft status` is not used: it calls `gh` (fact 5), and `pending` must not. Only the value `open` counts. The file's `format` is not checked.
- choice 3: uncommitted changes do not hide the command. After a second report the GREEN's work is still in the tree (fact 2), so this is the usual state. `run` refuses it with a clear text and starts nothing, and `next` says it first. `next` names the folder in its git commands, so they never set aside work in the checkout the person is in.
- choice 4: the action stays `judge_test` and `answers` stays `["hold"]`. The queue never passes a `retry` over a wrong test (`decide`, step 4), so an action that takes `retry` would promise what does not happen.
- choice 5: no JSON key is added. `command`, which is `null` today for this action, becomes the object that other entries have.
- choice 6: a held entry gets the same `next` and `command`. It stays held, on one line of text.
- choice 7: only `shipmaster pending` reads these facts. `shipmaster answer` and the queue's notices do not.
- choice 8: only the two checkouts where `run --worktree` goes on are read: the item's worktree, and the project checkout on the item's branch (the old layout). Any other place gives today's entry (L1).
- choice 9: the new refusal of `run` does not offer `git branch -D`. Git refuses it there (fact 6).
- choice 10: the new refusal names the item as the person did: by id, or by the file's path when a path was given. `run` with the id does not find a file outside `docs/items` (fact 10). The folder and the path are quoted for the shell, as the `run:` line of `pending` is.

Open decisions for Victor (the recommended answer is what this file does):
- (a) choice 2: read `state` in the lock file, against a command that is sometimes wrong (a closed lock also changes the file in the last commit). The ADR-003 amendment lists the other direct read of a lock file and leaves the question open.
- (b) choice 5: no new key, against a key such as `repaired` with the commit. The app can read `command`.
- (c) the person decides that the test was right: the way stays by hand, and this file only writes it in spec-04 (L2, L3). The other way is a command that starts a new GREEN on the unchanged test. It changes the guard of `run`, so it is an item of its own.
- (d) choice 8: with no checkout and the branch kept, `run --worktree` also goes on, but `pending` gives no command, and case 8 locks that. Recommended: keep it out, since a person repairs the test in a checkout. Reading the branch without one needs other git reads.
- (e) choice 6: a held entry also gets the new `next` and `command` in the JSON. Item 138 left a held entry as it was. Recommended: give them, since the action stays the same and no rule is needed for it.
- (f) `pending` does not say that such an item is merged (L3). Item 138 left the reason `wrong_test` out, and two of its locked cases pin that. Recommended: a small item after this one.
- (g) the refusals that end in "merge it yourself with shipcraft merge N" are a later item (L4).
- (h) no `Fixes release` line, although the second change corrects a wrong text: one lock holds one kind, and the main part is new.

Sources: items 013, 017, 037, 039, 053, 066, 069, 135 and 138; ADR-003 and its amendment; ADR-012; `docs/specs/spec-04-cli.md`.

## Discovery card

- Problem:
  - Shipmaster runs one repair for each RED. On the second report it stops, and a person has the test repaired by hand. `shipmaster pending` then still says "no command is given", although `shipmaster run … --worktree` goes on. It happened on item 138.
  - A person who then tries `shipmaster run` without `--worktree` is told to use `git switch` or `git branch -D`. Git refuses both. Two trial sessions stopped at these texts.
- Success signal:
  - After the repair commit, the next `shipmaster pending` prints a command, except in the state of L11. Run as printed, with a clean tree, it starts one new GREEN from that commit.
  - While the last commit is the one the last GREEN started from, and in each state of cases 2, 8 and 9, the entry is today's, byte for byte. L7 lists the states where the command is given and can still refuse, and L9 the commits that count as a repair and are not one.
  - The refusal of `run` names a command that goes on when the branch is in the item's own worktree (L10: not during a rebase there).
- Out of this item:
  - a command for "the test was right" (L2), and the merge of such an item in `pending` (L3);
  - the "merge it yourself" refusals (L4);
  - a repair made with `shipcraft red --replace` (L5);
  - any change of what `run` accepts.
- Process:
  - Pre-RED gate in a scratch clone (done): the sizes, each "Fails at RED", one full run of the GREEN state, and `run` itself in each state of case 2 that real commits can make and in each of cases 1 and 5 to 13.
  - RED stubs: the types and functions of Frozen interface. `repair_checkouts` gives an empty list and `with_repair` gives the view back. `checkout_of` has its default only. The app calls nothing new yet.
  - The GREEN makes one commit and stops above 694 added product lines.

## Measured for this item

Run with main's binary at 865b017. In each row the last journal row is the GREEN's `wrong_test`, and the command is `shipmaster run <project> <item> --worktree --queue=<file> …`.

1. What `run` does today:

| The item's checkout | Its last commit | `run --worktree` |
|---|---|---|
| its worktree, clean | the repair commit | starts a GREEN |
| the project checkout (old layout), clean | the repair commit | starts a GREEN there |
| none, the branch is kept | the repair commit | makes the worktree, starts a GREEN |
| its worktree, with changes | the repair commit | refuses: the working tree has changes |
| its worktree | the RED commit the GREEN started from | refuses: no redo commit followed |
| its worktree | a commit after the repair commit | refuses: commits after the RED commit |
| its worktree | the commit that closed the lock | refuses: no PR for a GREEN that reported a wrong test |
| its worktree | the repair commit, and the branch has a second open lock | refuses: open locks |
| its worktree | only another lock is open | refuses: a repair keeps its lock |
| its worktree, `red_commit` is `null` in the last GREEN's `start` and in the last `ok` `end` of a RED before it | the repair commit | refuses: no redo commit followed |
| its worktree, `red_commit` is `null` in the last GREEN's `start` only | the repair commit | starts a GREEN |
| its worktree, and the last row is a repair RED that ended `refused` | the repair commit | starts a GREEN; `pending` lists it as `refused`, with today's `rerun` command |
| another worktree | the repair commit | refuses, and names that checkout |
| its worktree, detached | the repair commit | refuses: a worktree of a detached HEAD |
| its worktree, folder deleted | the repair commit | refuses: the worktree is gone |

   The places and the first, fifth, sixth and seventh rows were run on the journal of a second report, written by shipmaster itself (fact 2). The rows with changes and with another lock were run on the journal of one report, and the two rows with a `null` on that of a second report. The two rows with another lock were made by copying and renaming the lock file, not with `shipcraft red --replace`. No row that refuses starts an agent. `pending` lists all these but the `refused` one as `wrong_test` with no command; the detached, deleted, none, other and old layout places were each run. The two rows with a `null`, and facts 10 and 11, were run in a small scratch project with a journal written by hand and no `--queue`.
2. The whole stop was run with fake agents: a report, shipmaster's own repair, a second report. The second GREEN's start row holds the commit of shipmaster's repair as `red_commit`. So that repair alone does not look like a new one: `run` refuses until a later repair commit. After the stop the GREEN's work is in the working tree, not in a stash.
3. The other stop: a first GREEN that committed and then reported. `run` refuses at that commit, and starts a GREEN once a repair commit follows it.
4. With the reason `wrong_test` no repair RED row follows the report, so the guard knows no stash and `run` restores none (`pending_repair`, `crates/shipmaster-core/src/repair.rs`). A stash the person made stays in the list.
5. `shipcraft status` (2.99.0) calls `gh api` for the branch protection. The reads of this item are at most four git calls for each entry, and one for each lock file the branch changed. Five git commands of this kind took 0.05 s together, and `shipmaster pending` takes 0.2 s.
6. With the branch in a worktree, `git switch <branch>` and `git branch -D <branch>` in the project both fail: the branch "is already used by worktree" or "used by worktree". The same holds when the worktree's folder was deleted. So no commit is lost, but the person has no way on.
7. When the test was right, and the GREEN is finished by hand: `run` refuses (fact 1, closed lock). After the merge, with the worktree removed, `shipmaster close <file> <project> <item> --from-report` writes the `closed` row and the entry leaves the list. It refuses while the worktree is there.
8. `GitCli::root` gives the resolved path, with no symbolic link. `run` matches a project of the queue file by the resolved path too: a queue file that names the project through a link accepts it.
9. The kept-line of a run with `--worktree`, and its refusals for another worktree and a deleted folder, already name the right commands (`crates/shipmaster-core/src/worktree.rs`). They quote no path and always name the item by id; this item leaves them.
10. With the item file at `specs/item-901-w.md`: `run <project> specs/item-901-w.md` reaches the branch refusal, `run <project> 901 --worktree` refuses with "item 901 not found", and `run <project> specs/item-901-w.md --worktree` starts the GREEN. This was run with a space in the project's path, quoted.
11. `run` refuses open locks on main before it looks at the branch (`checkout_in`). With a fake `shipcraft` that lists the lock in every folder, `run` in the project stops at "open locks on main". With one that answers for its own folder it reaches the branch refusal.

## Behavior

### `shipmaster-core`

- An entry is looked up when its reason is `wrong_test`, it has an item file, and the item has a worktree or is in the old layout. The folder is the item's worktree when it has one, else the project's path. A held entry is looked up too.
- `with_repair` changes the entry only when all of these hold:
  - the entry is one that `repair_checkouts` lists;
  - the branch read is the one `shipmaster run` makes from the item file's name, `item/<id>-<slug>`;
  - `resume_at`, for the facts read, answers `Green` with a lock;
  - `pending_repair` of the item's rows gives a repair with a `red_commit`, the head read is another commit, and the lock it names, if any, is that lock.
- `<folder>` in the new `next` is the folder that `repair_checkouts` gives for the entry.
- A changed entry has the new `next` and the `run` command of today's `rerun` entries: the same program, project path, `--worktree`, `--queue=` and the flags of the queue file, in the same order. Every other field stays, `action`, `answers`, `held` and `why` included.

### `shipmaster-app`

`read::pending` builds the view as today. For each pair of `repair_checkouts` it reads, in that folder: the branch, the head, and the paths the last commit changed. When that commit changes no lock file, it reads no more. Otherwise it reads the paths changed since the base branch (`BASE_BRANCH`) and the `state` of each lock file among them, from the branch's last commit and not from the working tree. It gives the open ones as open locks to a `BranchFacts` of the behavior lane, and calls `with_repair`. It does not read the uncommitted changes. Any read that fails leaves the entry as it is and prints nothing. It starts no `shipcraft` and no `gh`, and writes nothing.

What a lock path is stays one rule: the GREEN makes the core's private `is_lock_path(path: &str) -> bool` (`crates/shipmaster-core/src/lib.rs`) public, with no other change, and the app calls it. It writes no second copy. No test calls it, so it is not part of Frozen interface.

### `shipmaster run`

Where the refusal "branch … already exists, and … is checked out" is made, `run` first asks `checkout_of`. With a path, the refusal has the new texts. With `None` or an error, it is today's. The item is named by its id when the argument was an id, and by the item file's path, relative to the project, when the argument was a path: the rule `run_in_worktree` has for its inner run. No other refusal before it changes, nor their order.

### Docs (the GREEN's edits)

- `docs/specs/spec-04-cli.md`, the `shipmaster pending` bullet: the command after a repair, what it needs, and the way by hand when the test was right: finish the GREEN on the branch, `shipcraft pr`, `shipcraft merge`, remove the worktree, then `shipmaster close … --from-report`.

## Frozen interface

```rust
// shipmaster_core
/// What `shipmaster pending` read in the checkout of one wrong-test entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepairRead { /* private */ }
impl RepairRead {
    /// `facts`: as `resume_at` takes them, on `Lane::Behavior`, with no dirty path.
    pub fn new(branch: &str, head: Sha, facts: BranchFacts) -> RepairRead;
}
impl PendingView {
    /// The id and the folder of each entry to look up, in the order of the entries.
    pub fn repair_checkouts(&self, status: &StatusView) -> Vec<(String, PathBuf)>;
    /// The view with what `read` says of the entry `id`. `program`: as in `pending_view`.
    pub fn with_repair(self, spec: &QueueSpec, status: &StatusView, id: &str,
        read: &RepairRead, program: &Path) -> PendingView;
}
pub trait VcsRead {
    // every method of today, and:
    /// The checkout git lists for `branch`, if any. The default is `Ok(None)`.
    fn checkout_of(&self, branch: &str) -> Result<Option<PathBuf>, ToolError>;
}
```

`shipmaster-pending` stays at version 1 with the same keys. For the action `judge_test`, `command` is `null` or `{"argv": […], "text": "…"}`.

The texts. `<head>` is the full commit id and `<branch>` the branch. `<folder>`, `<root>` and `<item>` have every control character but tab dropped, as `pending` and the refusals do today, and then go through `pending_shell_quote`:

- `next`, after a repair: `commit <head>, which changed the lock, is at the head of <branch> and its lock is open; first make sure that no session is working in <folder>; if git -C <folder> status shows changes, set them aside with git -C <folder> stash push --include-untracked; then run the command, which starts a new GREEN session from that commit; it refuses while there are changes, and it does not restore work that was set aside`
- The text view gains its usual `  run: …` line right after `  next: …`. A held entry has neither.
- The refusal of `run`. `<path>` is the checkout git lists, with the same characters dropped and not quoted, since it is in no command. `<root>` is the project's top folder as `VcsRead::root` gives it (the resolved path). `<item>` is the id or the path, as Behavior says:

```text
shipmaster refused: branch <branch> already exists, and <base> is checked out
Why: <branch> is checked out in <path>, and git refuses to switch to it or delete it from here
Next: run shipmaster run <root> <item> --worktree, with the other flags of this run; it goes on there when that is shipmaster's own worktree for the item, and otherwise says what to do
```

Unchanged: `pending_view`, `PendingEvidence`, `pending_waits`, `resume_at`, `shipmaster answer`, the notices, every exit code, and the `next` of a wrong-test entry that `with_repair` does not change, in both forms (with and without a test name).

What the tests' repositories and fakes need:

- The journal has, for the stop after one report: `start` and `end` (`ok`) of the RED, the `end` with `lock` and `red_commit`; then `start` of the GREEN with both, and its `end` `wrong_test`. For the stop after shipmaster's repair, four rows more: the repair RED's `start` with `"repair": {"stash": <id or null>}`, its `end` `ok`, and a second GREEN whose `red_commit` is the commit of that repair.
- The lock file is a JSON object with `"state": "open"` or `"closed"`. The repair commit changes it and a test file.
- The item file has a `## Frozen interface` section, and both briefs exist. Without the section `run` refuses before it looks at the branch.
- The fake `shipcraft`'s `status` answers for the folder it runs in: it lists the lock as open when the lock file in that folder has `"state": "open"`, and else says `open locks: none`. So in the project on `main`, which has no lock file, it says none. The fake of `pending_merged.rs` lists the lock in every folder: do not copy that part (fact 11).
- The command in the Next of `run` starts with the bare word `shipmaster`: cases 11 and 12 need the built program on the PATH under that name.
- A case that runs the printed command has that fake, and a fake agent that records its start and changes nothing. The run then ends in the refusal "the green session changed nothing"; the case checks the line `shipmaster: resuming item <id> at green on <branch>` and one agent start.

## Acceptance criteria (countable)

In `crates/shipmaster-core/tests/pending_repaired.rs` (new), with views gathered through fakes as in `pending_merged.rs`:

1. `a_repair_at_the_head_gives_the_run_command`: five entries. Four are each of the two stops (a first GREEN that committed, then reported; a second report after shipmaster's repair) in each of the two places (the item's worktree; the old layout). The two in the old layout need a project each, since a project has one main checkout. The `next`, and the `argv` with two flags of the queue file. A fifth entry is the second report in the worktree again, with `red_commit` `null` in the last GREEN's `start` only: it gets the command too. One of the folders has a space, and its `next` has it in quotes. Every other field is that of before. Fails at RED.
2. `what_run_refuses_keeps_todays_entry` (the last two rows are no refusal of `run`: they are entries that are not looked up): in the item's worktree, after a second report, one row each: the head is the GREEN's `red_commit`; the last commit does not change the open lock; no lock is open and the last commit changed the lock; two locks are open, both among the branch's changes; only another lock is open; the open lock is not among the branch's changes; `red_commit` is `null` both in the `start` of the last GREEN and in the last `ok` `end` of a RED before it (the end of shipmaster's repair); the branch read is `item/<id>-other`; the id is one the view does not have; the id is that of a `refused` entry, whose rows are a report and then a repair RED that ended `refused`. Every fact a row does not name is that of case 1. So in the rows for the GREEN's `red_commit`, for only another lock and for the `null`, the one open lock is among the branch's changes and the last commit changed it: `resume_at` answers `Green`, and only the guard keeps the entry. The view equals the one before. Control: passes at RED.
3. `only_wrong_test_entries_with_a_checkout_are_read`: listed: a wrong test with a worktree, one in the old layout of a second project, and a held one with a worktree, in the order of the entries. Not listed: a wrong test with no checkout; one with a worktree and no item file; a `refused`, a `failed` and an `ok_end` entry, each with a worktree; a project's stale base. Fails at RED.
4. `a_held_entry_gets_the_command_and_stays_held`: a held wrong test in a worktree: the new `next` and `command`; `held` is true, the action is `judge_test` and `hold` is the one answer. Its text is one line and it counts as held. Fails at RED.

In `crates/shipmaster-cli/tests/pending_repaired.rs` (new), with real git:

5. `pending_prints_the_command_that_starts_the_green`: the item's worktree, clean, at the repair commit after a second report. The text has `next:`, which names the worktree's folder in both git commands, and then `run:`; the JSON has the same command, `judge_test` and `["hold"]`. `pending` calls neither `gh` nor `shipcraft` and changes no file. The command, run as printed, starts one GREEN. Fails at RED.
6. `the_command_waits_for_a_clean_tree`: the same with a changed file that is not the lock: the same entry. The command refuses with "the working tree on <branch> has changes" and starts no agent. The project checkout has an untracked file of its own. The `git -C … stash push` command, taken from `next` and run from another folder, cleans the worktree and leaves that file. Then the command starts one GREEN, and the stash is still listed. Fails at RED.
7. `the_old_layout_gives_the_command_too`: the journal and commits of case 5, no worktree, the project checkout on the branch at the repair commit, clean. `next` names the project's folder in both git commands. The command starts one GREEN in the project checkout. Fails at RED.
8. `without_a_repair_at_the_head_nothing_changes`: one row each, all after a second report. In the item's worktree: at shipmaster's own repair commit; an empty commit after the hand repair; the commit that closed the lock; the same commit with the lock file open again in the working tree only, not committed. At the hand repair commit: the branch in another worktree and no item worktree; the item's worktree detached; its folder deleted; no checkout and the branch kept. The last row goes with decision (d). Each entry has today's `next` and no command. `gh` and `shipcraft` are not called. Control: passes at RED.
9. `a_lock_that_cannot_be_read_is_silent`: in the item's worktree at a commit that changed the lock file: not JSON; a JSON array; no `state`; `state` with another word. Today's entry, exit 0 and an empty stderr. Control: passes at RED.
10. `answer_is_as_before_after_a_repair`: in the state of case 5: `retry` is refused with today's text, which names the action `judge_test`; `hold` is taken, and then the JSON still has the command with `held` `true`. Fails at RED: the command is `null`.

In `crates/shipmaster-cli/tests/run_branch_in_worktree.rs` (new), with real git, `main` checked out and clean in the project, and no `--worktree`. The journal and the commits are those of case 5, and no run here has `--queue`. In each, the first run gets past the open-locks check on `main`, because the fake says `open locks: none` there:

11. `run_names_the_worktree_command`: the item's own worktree at the repair commit, clean: the exact refusal, exit 1, no agent. Then the command of its Next, run as printed with no other flag, starts one GREEN. Two rows: the item by its id; and an item file outside `docs/items`, given by its path, which the Next then names. The project's path has a space, so the Next has it in quotes. Fails at RED.
12. `another_checkout_is_named_too`: the branch in another worktree; and the item's worktree with its folder deleted. The exact refusal, with the path git lists. Then the command of its Next refuses with today's texts: "is checked out in" and "is gone". No agent starts. Fails at RED.
13. `when_git_cannot_list_the_worktrees_the_text_is_todays`: a `git` on the PATH that fails for `worktree list` only, and the branch in the item's worktree: today's three lines. Control: passes at RED.

### Locked cases the change could affect

None should change. The gate runs them all.

- `existing_branch_and_dirty_resume_have_exact_refusals_and_close_only_once` (`run_resume.rs`) and `checkout_existing_branch_requires_switch_and_other_branch_keeps_refusal` (`run_resumable.rs`): the branch is checked out nowhere, or the fake has the default `checkout_of`, so the text is today's.
- `wrong_test_requires_judgment_and_tolerates_missing_report_or_metadata` (`pending.rs`): its items have no worktree, so none is looked up.
- `orq_pending_v1_matches_its_golden_file` (`json_snapshots.rs`): item 902 is a held wrong test with a worktree, so it is looked up. No commit of that fixture changes a lock, so the entry stays.
- `shipcraft_does_not_run_when_nothing_needs_it` (`pending_merged.rs`): this item starts no `shipcraft`.
- The fakes of `VcsRead` in the core's tests compile unchanged, since `checkout_of` has a default.

| Boundary | Cases |
|---|---|
| Item's worktree, old layout | 1, 5, 7 |
| Another worktree, detached, folder deleted, none | 3, 8, 12 |
| First report with a commit, second report | 1; the others use the second |
| Repair, RED commit, later commit, closed lock | 1, 2, 8 |
| One lock, two, another, unreadable | 2, 9 |
| The lock's `state` in the last commit, not in the working tree | 8 |
| Clean tree, changes | 5, 6 |
| Held, and the answers | 4, 10 |
| `run` without `--worktree` | 11, 12, 13 |

## Limits and open points for later items (not tested here, but for the rows of case 8)

- L1: with no checkout and the branch kept, `run --worktree` goes on (fact 1), and `pending` still gives no command. The same rule on the branch's last commit would cover it.
- L2: when the test was right there is no command. `run` refuses at the unchanged RED commit, so the GREEN is finished by hand, and the PR is opened by hand. Today's `next` says the first part; spec-04 now says the whole way.
- L3: after the merge of such an item, `pending` does not show `merged` or the `close` command: item 138 looks up only `refused`, `failed` and `ok_end`. The command works when typed (fact 7). Adding `wrong_test` changes item 138's cases `only_projects_with_an_entry_to_look_up_are_read` and `shipcraft_does_not_run_when_nothing_needs_it`, and costs one report for each such project.
- L4: 25 refusal texts in the core say "merge it yourself" (16 in `pr.rs`, 8 in `fixes.rs`, 1 in `fix.rs`), and 82 lines in 21 test files hold the phrase. The places that write them do not know the queue file. Since item 138, `pending` gives the command that records such a merge, so this is a text change and a later item.
- L5: a repair with `shipcraft red --replace` opens another lock. `run` refuses it, so the entry is today's and the item is finished by hand.
- L6: the refusal of a second report says "start over with git switch main && git branch -D …", which also fails while the worktree is there. The line before it, the worktree's kept-line, has the right commands.
- L7: the command can still refuse for a reason outside the branch: a locked worktree, a session of an earlier run that is still alive, or a second open lock that the branch did not change (one that came from `main`). `pending` reads only the locks among the branch's changes, and not whether a worktree is locked. Each has its own text and starts no session.
- L8: a held entry's text stays one line, so it does not show the command. The JSON does.
- L9: any commit that changed the open lock, other than the one the last GREEN started from, counts as the repair, for `pending` as for `run`. Three were run after a second report, and in each `pending` gave the command and the command started one GREEN: the branch reset to the first RED commit, a `git revert` of the hand repair, and shipmaster's own repair amended with only another message. In these the GREEN starts on a test that nobody repaired by hand. `next` names the commit and says only that it changed the lock, so the person can look at it.
- L10: during a rebase in the item's worktree, `git worktree list` shows that worktree as detached. So `run` without `--worktree` gives today's refusal, whose two git commands git refuses there, and `pending` gives today's entry. `run --worktree` refuses too: a worktree of a detached HEAD.
- L11: when the branch deleted another lock file that `main` has, that lock cannot be read from the last commit. So `pending` gives today's entry, although `run --worktree` starts a GREEN (both were run). Shipcraft's rules forbid deleting a lock by hand, so no rule is added for it.

## Expected size

13 cases, all new; 4 of them controls (2, 8, 9 and 13). The cap is 24.

Product lines, measured by the gate: 233 added (core 185, app 41, adapters 7), without tests and docs, the RED's stubs included. Tests: 1,198 added. At 1.44x the product is about 336. The limit is 694 added.

## For the desktop app

> `shipmaster-pending` (still version 1, no new key): an entry with the action `judge_test` can now have a `command`.
>
> - `null`: a person still has to judge the test, as today.
> - An object: a new commit that changed the lock, usually the repair, is at the head, and the command goes on. Show it as you show the one of `rerun`, with `next` beside it: it refuses while the checkout has uncommitted changes.
> - `answers` stays `["hold"]`.
