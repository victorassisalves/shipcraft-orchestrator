# Item 147: The run that waits for the merge makes a change a person asks for

Lane: behavior
Area: app, cli, journal, pending, report, run
Branch: item/147-change-during-the-merge-wait

This is a new behavior, with no line that names a release it fixes. The RED runs `shipcraft red` without `--fix`.

What changes:
- While `shipmaster run` waits for the merge, a person can ask for one more change: `shipmaster answer <file> <id> change --note`, with the change on standard input.
- The run that waits starts a fix session with that note. A good commit goes through `shipcraft pr`, CI and the review again, on the same PR. Then the run waits again.
- A session that leaves nothing gives its reason, and the wait goes on.
- When the run that waited has ended, a `retry` with a note makes the change: the new run opens the round when it reaches the green PR.
- The change may add behavior that the item file asks for and no test covers. It never changes a test, and shipmaster never merges.

Order and release: after items 145, 149, 150 and 146. Not at the same time as 146, which changes the same files. No mechanical pre-item is needed. The release text says to restart each running `shipmaster queue`, and each run that already waits for a merge (L1, L2).

Status: draft by Claude, 2026-12-16. The pre-RED gate ran the same day, in a scratch clone with prototypes of items 145, 149, 150 and 146 over main at 4982a29. After a review of the gate, the same was run again with the Next of a stop, the rule on the item's own file, and the last rows of cases 7 and 12 as they are here. On 2026-12-17 its cases and its GREEN ran again in a scratch clone with the tree of main at b59cd68, which has items 145, 146, 149 and 150 as merged: 17 of the 18 new cases failed at RED, with case 2 the control, and so did 19 and 21, while 20, 22 and 23 passed; at GREEN the whole workspace passed (1,787 tests). "Run" below means the gate of 2026-12-16, the probe before it, or main's binary 0.49.0, with fake agents and tools.

Decided by the owner on 2026-12-16:
- choice 1: a change round may add behavior that the item file asks for and no test covers. The PR's review is the judge, and the commit message says so. Behavior the item file does not ask for needs a new item.

The other choices:
- choice 2: the order in one read of the PR is: merged, closed or a new head; then the message; then the limit of `--merge-wait`. So a message never opens a round on a PR that moved, and the limit never drops a message that was there in time.
- choice 3: what opens a round comes only from the answers file of the run's own `--queue` (item 145). The journal can only say that an answer was used.
- choice 4: a round that left nothing does not end the run: same branch, same head, clean tree, whatever the exit. Anything else it left ends the run with a refusal, since shipmaster cannot tell what belongs to the change.
- choice 5: after the commit, the run writes the `ok` row first, then reads the PR again. It runs `shipcraft pr` only when that PR is still open, at the head the round started from or at the change itself. After `shipcraft pr`, the PR must still be the same number.
- choice 6: a `change` goes only to a change round. No RED, GREEN, CI fix or review fix ever gets it, and it passes no cap.
- choice 7: the message is tied to the item's last journal row, so to one head. The answered text names the PR and that head.
- choice 8: a change row is not a CI or a review failure. It counts in no round count and hides no review failure. But it says that CI passed at its head, as a noted review fix does in item 150.

Open decisions for Victor (the recommended answer is what this file does):
- (a) a new reason, `change`, in the journal. Recommended: yes. The cost was run: a program from before this item cannot read a project with such a row. The whole queue file then starts nothing fresh, `shipmaster close` refuses for that project, and the row stays for good, so there is no way back to an older program. The other way: write `review` with a side key, which makes old reports and old round counts wrong.
- (b) no cap on change rounds. Recommended: yes, since each needs a new message. The other way: 5 for each GREEN.
- (c) when the run that waited has ended, a `retry` with a note makes the change. Recommended: yes. The app needs no other button, and no change starts by itself after the run ended between sessions. Its cost is L6.
- (d) the PR is merged while the session works: the run refuses and pushes nothing, and the person ends the item with `shipmaster close`. Recommended: yes, since a commit is left that only a person can judge. The other way: record the merge at once, end the item, and only name the commit that is left.
- (e) a stop before the session (no GREEN brief, a pack that is too large) ends the run, and the message is kept. Recommended: yes; it is rare, and the entry shows the refusal. The other way: print it and wait on, with a message that nothing will take.
- (f) after a good change, the PR body says that a person asked for it and that the review judges what no test covers. Recommended: yes. The review gets the PR body and not the commit messages (fact 13), so with only the commit message the judge of choice 1 is not told. The other way: only the commit message says it.
- (g) the answered text gives the PR's head only after the message is written, and no key of `pending` has it. Recommended: yes, since the person is told and no document changes. The other way: a new key `head` in the entry, for the app to compare first.
- (h) a change on the behavior lane that edits the item's own file stops the run. Recommended: yes, since that file is the only limit of choice 1, and a session could write its own permission there. The other way: the PR body tells the review to judge against the item file as it was at H.

Sources: items 015, 016, 018, 020, 062, 066, 079, 098, 133, 138, 144, 145, 146, 149 and 150; ADR-009 and ADR-012; `docs/specs/spec-01-item-pipeline.md`, `docs/specs/spec-04-cli.md`.

## Discovery card

- Problem:
  - A PR can be green and still miss a part of its item. Today the person must merge it, or stop the run and change the code by hand, then push and judge it by hand. The entry of a merge wait takes no answer.
- Success signal:
  - From a merge wait, one `shipmaster answer … change --note` gives, with no other command, a new commit on the same PR, judged by CI and the review, and a new wait. Or it gives a reason and the wait it had.
  - No change is pushed to a PR that the run read as merged, closed or at another head.
  - With no message, every call, line and row of a run is that of before, but for the read of the answers file.
- Out of this item:
  - a change that needs a test changed, or behavior the item file does not ask for;
  - a change on a closed PR, or while CI or the review has not passed;
  - a message to a run with no `--queue`;
  - taking a message back, and more than one message at a time;
  - a merge by shipmaster.
- Process:
  - The names of items 145, 146, 149 and 150 in this file are those of main at b59cd68, where the cases ran again (Status).
  - A probe ran before the gate, on main with a stand-in for item 145: facts 1 to 5 and 8 come from it.
  - RED stubs: the types and functions of Frozen interface. `PendingChoice::parse` and `FixReason::parse` do not know `change`, `FixEvidence::change` gives a review evidence with an empty comment, and `pending_change_text` gives an empty text. The refusal code exists.
  - The GREEN makes one commit and stops above 1,000 added product lines, the RED's stubs included (Expected size).

## Measured for this item

1. Run: with one fix start row whose reason is `change`, main's `status` and `pending` say that the project "cannot be read", `queue --once` starts nothing, `close` refuses, and `report` shows the attempt with "no start row".
2. Run: on a merge entry, `retry` and `hold` are refused with `answer_choice_not_taken`, and `change` is the usage.
3. Run: main's `pending` still lists the merge entry while a change round's `fix started` line is the last one in the log, and it keeps an old refusal after a later good round. So the log rule must change.
4. Run: after a refused change and the end of that run, the entry is `<project>/<id>/refused/fix-<n>` with the action `rerun`, not `pr_stage`.
5. Run: an item with an `ok` end last, no worktree and a kept branch named `item/<id>-…` reads as `done` and leaves `pending`, though no merge was recorded. With a kept branch of another name it stays `ok_end`, and `close --pr=<n>` ends it. So the branch this item names for a kept commit does not start with `item/`.
6. Read in Shipcraft 2.99.0: `shipcraft pr` fetches, pushes the branch with `--force-with-lease`, and only then looks for an open PR. When there is none, it opens a new one. So on a branch whose PR was merged it makes a second PR.
7. Read: `ended_at` (the same-head rule), `last_good_fix` (the resume after a good fix) and the numbers of `report` read a fix row with no look at its reason. The arms for "any other reason" are in the replay, in the evidence, the cap and the round count of `Fixes::round`, in `PrStage::round` and `PrStage::replayed`, and in `shown_reason`.
8. Run: after a good CI fix to H and a change from H to F1, a CI failure at F1 is round 1 in the live run and in a later run, with choice 8. When a change row is left out of the replay whole, the later run says round 2 (read).
9. Read: the wait is entered from five places: `pr_steps`, `PrStage::resume`, and three in `pr/rerun.rs`. One of those three, and one way into `resume`, has a PR that is merged with no merge commit yet.
10. Read: the interrupt refusal names a fix round until `fix committed`. A round that left nothing never prints that line, so the next wait would still count as a fix round.
11. Read: a locked case compares the entry's `pr` object whole (`pending_evidence.rs`). So the head is in the answered text, and not in a new key there.
12. Read: the brief and AGENTS.md ask for a new RED for any new behavior, and item 145's block says that a note changes no rule. So the prompt itself must give the exception of choice 1.
13. Read in Shipcraft 2.99.0: the review of a PR gets the title, the PR body, the project's spec, the diff and the test files, and no commit message. `shipcraft pr` writes the body it is given to an open PR too, and the review gets that body. The reviewer's brief says that missing tests are notes, never Blocking.
14. Read: `Item::report` ignores a CI failure at a head after a CI pass at the same head. So a change row that reports its pass would hide a later `ci` row of that head.
15. Read: `run` polls every 30 s, with no override, and `shipmaster close` refuses an item that still has a worktree.
16. Run with the built program and a queue file, during the session of a change: with the run and its agent killed, or the run stopped by SIGINT, a new queue resumed the item by itself, and the session got the same note in `change round 2`; until then `message` was `done` with `interrupted`. With the agent alone killed, the end was `failed`, the run waited again, and the merge entry was back.
17. Read in item 144's code, now on main: `wait` goes by the step of the held item lock. Its section in spec 04 says nothing about a step back.
18. Run with the built program and real git: the session switched to a new branch, with and without a commit, to a person's branch, or to a detached HEAD; it rewrote the item's branch; it left a partial change. After each, the three commands of the Next of a stop, as printed, then a new run: it waits for the merge again, and the person's branch has not moved. With no `git switch`, the reset moved the person's branch to H, and the next run refused the worktree.
19. Run the same way: a session that adds a line to the item's own file was judged good and pushed, and no line of the run said so, until the rule of Behavior was added. With it, the round ends with the refusal below, for a commit and for a change left in the tree.
20. Run: after a change whose PR was merged at H, the entry is `<project>/<id>/ok_end/fix-<n>`, action `pr_stage`, `answers` `["retry","hold"]`, `accepts` `[{"choice":"retry","note":"optional","to":"agent"}]`. Its `next` starts with `the PR stage stopped; merge PR #<n> yourself once its checks pass`, while its `refusal` says that PR is merged and does not hold the change. A `retry` is taken, the new run refuses the same way, and then the entry has no `pr`. The same holds for a PR closed at H, and for one at another head. For a second PR, `next` names the first one, and a `retry` waits for the merge of the second.

## Behavior

H is the head the run waits at. A **message** is the answer that `pending_carried_answer` (item 145) gives for the answers file and the journal's rows as they are now, when it has a note and its choice is `change` or `retry`. Answers dated after the clock are left out.

| The answer | Result |
|---|---|
| `change` with a note, for the last row, read in the wait | a round |
| the same, left by a run that ended; a person runs the item by hand with `--queue` | a round, before the waiting line |
| `retry` with a note that no session of this run took | a round, before the waiting line |
| `retry` with no note; `change` with no note (a line by hand) | no message |
| a later `hold` for the same row (a line by hand, or an answer once the run ended) | no message |
| for another row, item or project; dated after the clock | no message |
| named by an attempt that ended `ok`, `refused`, `failed` or `wrong_test` | used, no message |
| named by an attempt whose run was stopped or killed (it is open, or ended `interrupted`) | the message again, once a run starts (A later run) |

### When the answers are read

- Before the waiting line, when the PR was just read open at H. A message there opens the round with no waiting line and no `merge-wait` notice before it. This holds for each place of fact 9; a merged PR with no merge commit opens no round.
- In the wait, after each read of the PR that gives it open at H, and before the limit. A failed read of the PR, and any other state, reads no answers.
- Answers that cannot be read: item 145's line, at most once for each run, its read at the start included, and the wait goes on and reads them again.

### Before the session

- The checkout must be on the item's branch, at H, with a clean tree. The branch and HEAD are looked at first, then the tree. Otherwise the run prints the `waits` line once for each message, also when the cause changes, and goes on with the wait. The next read looks again. The limit still counts.
- Then come the steps of a fix round: the brief and the config, the `fix started` line, the pack, the start row, item 145's line, the session. There is no same-head check, no cap and no evidence to read. A refusal here ends the run with no row (decision e).
- `<k>` is the number of the item's fix start rows with the reason `change` since its last GREEN start, plus one.
- The start row has the reason `change`, the head H, the lock a fix row has, and the `answer`.

### After the session

| Exit | Branch and HEAD | Tree | Result |
|---|---|---|---|
| any, a timeout, or it could not start | the item's branch, H | clean | nothing left: waits again |
| cancelled with the run | any | any | today's interrupt |
| not 0, or a timeout | any other state, or commits | any | stops |
| 0 | another branch; H no longer under HEAD | any | stops |
| 0 | commits on H | changes | stops (a partial change) |
| 0 | H | changes, one in a protected path | stops |
| 0 | H | changes | shipmaster commits them: good |
| 0 | commits on H that change nothing against it | clean | stops |
| 0 | commits on H, one in a protected path | clean | stops |
| 0 | any other commits on H | clean | good |

- **Nothing left.** The session's final message as today, the refusal's What and Why of today, the Next of Frozen interface, the end row (`refused` after exit 0, else `failed`), then the waiting line, the notice and a fresh limit. The message is used. A new one can follow at the same head. When the end row cannot be written, the run stops with that refusal and the Next of a stop: without the row, the same message would open the round again.
- **Stops.** Today's refusal and end row. Where today's Next is the one for a stopped fix, it is the text of Frozen interface, also for a git read that fails; the one for a protected path stays, for the item's own file too. Nothing is pushed, and the PR stays open.
- **Good.** The `ok` row with the commit `<c>` and the `fix committed` line. Then the PR is read once, by its number, and the table below decides. When it cannot be read: the port's refusal with the Next of Frozen interface, and the next run goes on by the same table.
- **A protected path** is what it is for a fix today. In a change round on the behavior lane, the item's own file is one too, changed, deleted or renamed: it says what behavior the change may add, and the review judges by it. On the mechanical lane, and in a CI or review round, it is not.

### Where the PR is after a good change

A later run uses this table when the last good fix is a change whose commit is HEAD, with a clean tree.

| The PR | The run that made the change | A later run |
|---|---|---|
| open at H | `shipcraft pr`, CI, the review and a new wait, as after a fix | the same (item 015) |
| open at `<c>`: pushed already | the same | today's path: judged at `<c>` |
| merged at `<c>` | the item ends, as today | the same |
| merged at `<c>`, no merge commit yet | waits for it, with no round | the same |
| closed at `<c>` | today's refusal of a closed PR | the same |
| merged or closed at H | refuses: the PR does not hold the change | the same |
| any state at another head | refuses: the PR is at another head | the same |

- The two new refusals run no `shipcraft pr`. They stand in place of today's, whose Next would open a second PR or overwrite that head (fact 6).
- When this table leads to `shipcraft pr`, the PR that is read after it must have the same number; else the run refuses. This holds for the fix rounds that follow in the same run too.

### A later run

- A run that is stopped or killed during the session leaves the message, and the next run gives it again, with a clean tree at H (item 145). A new `shipmaster queue` starts that run by itself only when the queue that started the first one has ended, the first run's agent is dead, and the branch has no commit that shipmaster did not judge.
- With such a commit (made before the kill, so with no `ok` row) the next run has today's refusal, and no session.
- When only the agent's process dies, the run goes on and the end is `failed`: the message is used. With a clean tree at H the wait goes on, and the person can send a new message.
- After the run ended between sessions, the queue starts nothing by itself: `pending_current_answer` skips a `change` as if it were not in the file.

### The counts

- The same-head rule looks at the newest `ci` or `review` row, not at a `change` row.
- In the replay, a change row sets the CI failures in a row back to 0 and leaves the review count. It hides an earlier `ci` row of its head, since CI passed there later, and no `review` row. When a `ci` row comes after it at the same head, that row counts and the change reports nothing (fact 14). At the head the run reads now, a change row is skipped, as every row is today.
- After a good change, the run takes its counts from the journal again, as item 150 does after a note's fix. So the statuses at the new head are always read, and a cap refuses only at a new failure that reaches it.
- `ci_fix_rounds` and `review_fix_rounds` of `shipmaster report` do not count it; `rounds` lists it.

### `pending`, `answer` and the interrupt

- The entry of a merge wait accepts `change`, with a note that is required. Its `answers` stays `[]`.
- A `fix started` line with ` (change round ` ends the log's merge wait before it, and drops an earlier refusal. Other `fix started` lines change nothing.
- `shipmaster answer` follows item 145's order. A `change` with no `--note` is refused once the entry takes the choice. Changes in the worktree refuse it, as for a `retry` with a note.
- A `merge_wait` event ends the fix round of the run state, so an interrupt in that wait has the refusal of a PR that waits.

### Docs (the GREEN's edits)

- `docs/specs/spec-01-item-pipeline.md`: the fix session rule and its acceptance criterion gain the change round, its exception (choice 1), and that a round that left nothing does not stop the item.
- `docs/specs/spec-04-cli.md`: `change` in the `answer` bullet, `accepts` of a merge entry, and the order of choice 2 in the `--merge-wait` bullet. Three sentences of the `answer` bullet gain it too: "`<choice>` is `retry`, `hold`, `test_wrong` or `test_right`", "Only a `retry`, a `test_wrong` or a `test_right` takes a note" and "changes in the item's worktree refuse a `retry` with a note". Item 144's section does not say that a run never goes back from its merge wait, so it stays; L14 says what `wait` does not know.
- `docs/adr/adr-009.md`: a short note that a person can ask for a change before the merge, and that the run never merges.

## Frozen interface

```rust
// shipmaster_core
// PendingChoice gains Change ("change"); `parse` and `name` know it.
// `answer_choices()`, `pending_current_answer` and `held` never give it.
// FixReason gains Change ("change"); `parse` and `name` know it.
impl FixEvidence {
    /// A change a person asked for on PR `number`, which passed CI and the review at `head`.
    pub fn change(head: Sha, number: u64) -> FixEvidence;
}
/// The answered text of a `change` given to `entry`, whose log names the PR and its head.
pub fn pending_change_text(entry: &PendingEntry, answer: &PendingAnswer) -> String;
// RefusalCode and refusal_code gain, right after AnswerCheckoutDirty:
//   AnswerNoteMissing   "answer_note_missing"
```

- `accepts()` of the action `merge` is one element: `change`, `PendingNoteRule::Required`. In JSON: `[{"choice":"change","note":"required","to":"agent"}]`.
- `FixPrompt::new`, `Pack::with_fix` and `RunEvent::FixStarted` keep their shape. For a change their `cap` is 0 and is never shown. A round over 255 shows 255.
- `pending_answer` and `pending_answer_with_note` (item 145) keep their signatures. For a `change` that the entry takes, the first gives the refusal `answer_note_missing` below, and the second the answer with its note.
- No JSON key is added. `change` is a new value of `choice` and of a fix row's `reason`, in the journal, `shipmaster-status`, `shipmaster-answer` and `shipmaster-report`.

The prompt of the round is the fix prompt with three differences. `<n>` is the PR.

- The first line: `You are the FIX session, with the GREEN role. Make the change a person asks for on the checked-out branch, at <H>: change round <k>.` A pack has the same line without its first sentence, where it has the fix line today.
- The evidence: `PR #<n> passed CI and the review at <H> and waits for the merge. A note from the person who runs this item is at the end of this prompt; make the change it asks for. If it asks for nothing that is still to do, change nothing, commit nothing, and say so.`
- On the behavior lane, in place of the second of the six rules: `` Change behavior only to bring the code to what the item file asks, as the note asks for it. In this round that needs no new RED, whatever AGENTS.md or the brief says, and a missing test is no reason to stop: when no test covers a behavior you add, write the line `No test covers: <the behavior>` in the commit message. Never edit the item file: shipmaster checks that too, and stops if you do. If the note asks for behavior the item file does not ask for, change nothing, commit nothing, and say why: that needs a new item. ``

The other five rules stay, "a fix changes product code, dependencies or config only" and "if the fix needs a new or changed test … change nothing" included. The mechanical lane keeps all six.

The commit by shipmaster has the subject `fix: change round <k> for item <id>`. On the behavior lane an empty line and this body follow; the `commit:` line of the run shows the subject only:

`A person asked for this change before the merge of PR #<n>. It may add behavior that the item file asks for and no test covers; the review of that PR judges it.`

After a good change on the behavior lane, the body that `shipcraft pr` gets is today's, which ends with a newline, then an empty line and the sentence below, with a newline. Every `shipcraft pr` of the item has it while the journal has an `ok` change row since the last GREEN start, so a fix round after the change and a later run send the same body:

`A person asked for a change after this PR was green. It may add behavior that the item file asks for and no test covers; this review judges that behavior against the item file.`

Lines of the run. `<folder>` is the root of the checkout. `<folder>` and `<detail>` have every control character but tab dropped, and neither goes through `pending_shell_quote`:

- `shipmaster: fix started: <role> (change round <k>) at <H>`
- `shipmaster: the change asked for waits: <folder> has changes`, or `… waits: <folder> is not on <branch> at <H>`, or `… waits: <folder> cannot be read: <detail>`
- Item 145's line, with the choice, right before the session: `shipmaster: the answer <change|retry> goes to this fix session, with a note of <n> bytes`
- When the round left nothing, the refusal as lines of the run: today's `shipmaster refused: …` and `Why: …`, then `Next: shipmaster waits for your merge of PR #<n> again; ask again in other words, or merge it; a changed test needs a new RED, and behavior the item file does not ask for needs a new item`

The answered text: `shipmaster: answered <id> with change, for PR #<n> at <H>; the shipmaster run that waits for the merge starts a fix session with it; do not merge until it waits again`, then item 145's text about the note.

Refusal of `answer`, exit 1, nothing written, code `answer_note_missing`, args `id` and `choice`:

```text
shipmaster refused: the answer change needs a note
Why: the note is the change you ask for
Next: give it on standard input with --note, then run shipmaster answer again
```

`answer_choice_not_taken` for a `change` has the text item 146 gives to a verdict: Why `shipmaster pending <file> --json lists in accepts what an entry takes, and this one does not list change now`. There `<file>` goes through `pending_shell_quote` in the Why, and stands as it is in the Next. `answer_checkout_dirty` is item 145's, where the folder goes through `pending_shell_quote`.

Refusals of `run`, exit 1:

- The PR cannot be read after the commit. What and Why are the port's (`gh pr view failed` / its detail) / Next: `run shipmaster run again: it reads PR #<n> again, and pushes the change <c> only when that PR can still take it; do not run shipcraft pr on <branch> before that: it can open a second PR`. A tool's own refusal passes as it is.
- The Next of a stop: `check git status and git diff --name-only <H> HEAD on <branch> (shipmaster pushed nothing after PR #<n>'s head); to drop the change: git stash push --include-untracked, then git switch <branch>, then git reset --keep <H>; with <branch> checked out and a clean tree at <H>, run shipmaster run again: it waits for your merge of PR #<n>, and takes another change`. The switch comes before the reset: without it the reset moves the branch that the session left checked out (fact 18).
- The item's own file was changed. Today's refusal of a protected path, with that file in its list. Its Why, which ends with `so shipmaster checks it (<place>)`, goes on with `; and a change never edits the item's own file, which says what behavior it may add`. `<place>` is today's: `left in the tree` or `committed after <H>`.
- The PR does not hold the change. `<c>` is the change's commit, and `<keep>` is `git branch kept/<id>-<the first 12 digits of c> <c>`. What: `PR #<n> is <merged|closed> at <H> and does not hold the change` / Why: `the change is commit <c> on <branch>; this run read the PR before any push, and pushed nothing` / Next:
  - merged: `if you want the change in a new item, keep it with <keep>; then remove the item's worktree and end the item with shipmaster close <queue file> <project> <id> --pr=<n>; never run shipcraft pr on <branch> now: it would open a second PR`. Here `<queue file>` and `<project>` are printed as they stand.
  - closed: `reopen PR #<n> and run shipmaster run again, which pushes the change; or keep it with <keep>`
- The PR is at another head `<x>`. What: `PR #<n> is <open|merged|closed> at <x>, not at the change` / Why: `the change is commit <c> on <branch>; this run pushed nothing, and cannot tell whether <x> holds the change` / Next: `look at what is on PR #<n>; if the change is not there, keep it with <keep> and put the two together by hand; once PR #<n> is merged, remove the item's worktree and end the item with shipmaster close <queue file> <project> <id> --pr=<n>; do not run shipcraft pr on <branch> now: it can overwrite <x> or open a second PR`
- A second PR. What: `shipcraft pr opened PR #<m> for the change, not PR #<n>` / Why: `PR #<n> was no longer open when shipcraft pr ran; the change is commit <c> on <branch>` / Next: `check PR #<m> on <its url>: merge it yourself if you want the change, or close it; then remove the item's worktree and end the item with shipmaster close <queue file> <project> <id> --pr=<the PR that was merged>`. `<c>` is HEAD, also after a later fix round.

Today's texts that the cases compare, where a name is not enough:

- Case 5, What / Why: `the fix session changed nothing (claude, exit 0)` / `no commit on <branch> after <H> and no change in the working tree`; `the fix session did not end cleanly (claude, exit 1)`, or `(claude, timed out after 3 s)`, / `shipmaster judges a fix only after a session that exited 0 within its time`; `claude is not installed or not on PATH` / `shipmaster run starts claude and could not find it`. The final message is `shipmaster: fix final message:`, then `shipmaster: > <line>` for each line. Order: `fix ended` (not for a missing agent), the final message, the refusal, the end row, the waiting line.
- Case 7: each What and Why is the literal of `FixFacts::check` (`resumable/fixes.rs`) for that state, with the agent `claude`; the two stops before the session are `no GREEN brief for the fix session` and `the context pack for fix is too large to pass as an argument`, with their own Next. Case 2 and the limit of cases 3 and 8 compare the literals of `Wait::wait` (`pr.rs`).
- Case 13, with a commit on H: on the behavior lane the refusal `after_close` of `fixtures/resume_contract.rs`; on the mechanical one `PR #13 head <H> is not HEAD <c> of <branch>` / `shipmaster reads CI and review only for the commit whose lock closed`.
- Cases 9 and 10, closed at F1: `PR #13 for <branch> is closed, not open` / `shipmaster waits for the merge only on an open PR whose CI and review it read`.
- Case 18, the queue that starts nothing: `shipmaster queue: done (--once): every child this shipmaster queue started has ended`, and no other line.

The tests may call anything that the base exports. What the gate's cases call, and it is there today:

- `run_with_fixes(project, item, base, timeout, poll, &ports, &mut progress)`, with `FixPorts::new(&resume, shipcraft, notes, range)` and its `with_answers(store, project)`, `with_caps`, `with_merge_wait(minutes)`, `with_notifier`, `with_packs(files, store)`, `with_github_ci(config, checks)`, `with_actions_runs` and `with_actions_rerun`;
- `PendingAnswer::new(id, at_row, choice, at)`, `with_note` and `note`; `PendingNote::new`, `text` and `block`; `AnswerRef::new(at, choice, note)`, where `note` is a `bool`; `AttemptStart::with_fix(reason, head)`, `with_lock`, `with_answer`, `fix` and `answer`; `AttemptEnd::with_fix_commit`; `SessionRequest::input`;
- `PendingEntry::accepts`, with `PendingAccept::choice` and `note`; `pending_current_answer(answers, project, item, last_row, lock_since)`; `pending_log_facts(text)`, with `pr`, `refusal` and `merge_wait`; `RunState::apply`, `fix_round` and `step`;
- `FixPrompt::new(item, path, &evidence, round, cap)` and `with_brief`; `Pack::new(kind, item, path)` and `with_fix(&evidence, round, cap)`; `Numbers::of(&read, None)`;
- `JournalFiles` and `AnswerFiles::new(folder)` of the journal adapter. The cases of the command line run the built program.

What the tests' fakes need:

- A fake answers store whose answers appear only after a given read. It is read at the run's start, before the waiting line and at each read of the PR that gives it open at H, so no fake or assertion may hold it to one read (case 23).
- A PR that is read by its number in the wait and after a commit, and by its branch after `shipcraft pr`.
- The run reads the branch and HEAD before a session, then the tree, and all three again after a session that gave no good commit, besides the reads of a fix round. The queues of `fixtures/repair_gaps_support.rs` panic on a read they do not have, so a case with such a fake gives these reads too (case 21).
- The statuses fail only at the heads the row names, and the Actions run fails only before its rerun. One answer for every head or every attempt would start a fix at H, or judge the rerun as lost again.
- A helper that says "no session" or "no new row" does not fit a run that enters the wait with a note it can give: that run starts a change round (cases 20 and 21).
- The journal keeps the first row of each kind and key. Each change attempt in the rows has its own number, after every earlier fix of the item, of any reason.
- The item's own file is compared by its exact path in the project, which is the same on macOS and on Linux. No case changes only the letters' case of its name, which the two file systems do not treat alike.
- A file that a fake program writes while the test polls it is written under another name and then moved. A plain `>` empties the file first, and case 17 once read that empty head of the PR.
- Item 145's line for answers that cannot be read is `shipmaster: the answers cannot be read: <detail>; this run goes on without them`. Its `<detail>` loses every control character, the tab included, while the `waits` line keeps a tab (cases 4 and 8).
- The fake programs of case 17 are `/bin/sh` scripts. They use only options that macOS and Linux share, and the fake `shipcraft pr` gets `--title <title> --body <file>`.
- Case 17 waits for two real polls of 30 s (fact 15): about 60 s in all, in the commit hook too. Give each step that waits for a poll a deadline of 60 s. A queue that gets a signal leaves its run alive, so case 17 also ends the run, by the pid in the item lock, when it fails half way.

Unchanged: the prompts, lines, commits and rows of a CI or review round, the caps, the waiting line, the notices, the usage, `shipmaster close`, every exit code, and a run with no `--queue`.

## Acceptance criteria (countable)

In `crates/shipmaster-core/tests/run_change.rs` (new), with the helpers of `fixtures/repair_resume_support.rs` and one fake that keeps the state (HEAD, the tree, what was pushed, the PR's number) and logs calls and lines in order. H, F1 and F2 are heads, in order. Unless a case says otherwise, the item is on the behavior lane, the PR is green at H, the message is a `change` for the last row, first read in the wait, and the tree is clean:

1. `a_change_goes_from_the_wait_to_the_wait`: the calls and lines in order: the waiting line, the read of the PR, the session, the `ok` row, the second read of the PR, `shipcraft pr`, the PR, CI, the review, the waiting line; then merged at F1. Two rows: the session commits; it leaves its change, and shipmaster commits with the subject and the body. On the mechanical lane the second has the subject alone. The start row has the reason, H, the lock and the answer. The body given to `shipcraft pr` has the new sentence on the behavior lane, and is today's on the mechanical one. Fails at RED.
2. `what_the_pr_says_comes_before_the_message`: the message is there at the read that gives: merged at H; merged with no merge commit, then merged; closed; another head; a failed read, then merged. No session in any; today's ends. Control: passes at RED.
3. `the_message_comes_before_the_limit`: the limit has passed at the read that finds the message: the round runs. It leaves nothing: the new wait starts its limit afresh, and ends by it when no other message comes. With no message, today's refusal at the limit. Fails at RED.
4. `only_a_message_for_the_last_row_opens_a_round`: no round for: another row, item and project; an answer dated after the clock; a later `hold`; a plain `retry`; a `change` with no note; an answer that an `ok`, a `refused` and a `failed` attempt names. In the same test, answers that cannot be read at the run's start, before the waiting line and at two reads give the line once, and a message at the third read opens the round. Fails at RED.
5. `a_round_that_left_nothing_waits_again`: exit 0, exit 1, a timeout, and an agent that is not installed, each with and without a final message where there can be one: the lines, the end row before the second waiting line, its result, no `shipcraft pr`, then merged at H. One more row, where no end row can be written: the run stops with that refusal and the Next of a stop, after the line `shipmaster: journal: the end row of fix attempt 1 of item 002 was not written: <detail>`. Fails at RED.
6. `a_used_message_does_not_close_the_head`: after case 5 with exit 0: a second message opens change round 2 at H. And a later run on the rows of one refused change, where CI now fails at H, and one where the review does: a normal fix, `round 1 of 2`, with no answer in its row. Fails at RED.
7. `what_a_round_must_not_leave_ends_the_run`: one row for each "stops" of the table: exit 1 with a commit, and with changes; another branch; a rewritten branch; a partial change; a protected path left in the tree, and one committed; the item's own file, the same two; commits that change nothing; a commit, and then git cannot be read. The refusal and its Next, the end row, no `shipcraft pr`, no second wait. Two more rows stop before the session: no GREEN brief, and a pack that is too large: today's refusal and no row. And two where the item's own file is committed and the run ends merged at F1: a change on the mechanical lane, and a CI fix. Fails at RED.
8. `a_checkout_that_is_not_ready_holds_the_message`: changes in the tree; another branch; another HEAD; another branch with changes (the branch's line); a failed git read: the line once over two reads, and no row. Once it is ready, at the third read, the round starts. With a limit that passes first, today's refusal at the limit. Changes at one read and another branch at the next: only the first line. Fails at RED.
9. `a_pr_that_moved_gets_no_change`: the read after the commit gives: merged at H, with and without a merge commit, closed at H, and another head, open, merged and closed: the refusal of each, no `shipcraft pr`, the `ok` row with the commit. Open at F1, since the session pushed: `shipcraft pr`, judged. Merged at F1, also with no merge commit yet: the item ends with no `shipcraft pr`; closed at F1: today's refusal. `shipcraft pr` gives another PR number: the refusal of a second PR, also when that PR appears after a CI fix that followed the change. Fails at RED.
10. `a_change_not_pushed_goes_on_in_the_next_run`: the read after the commit fails: the port's refusal with its Next; a tool's own refusal there passes as it is. Then a run on those rows, HEAD at F1, with no session in any row:
    - open at H: pushed with the body of case 1, judged, merged at F1; the same with another number after `shipcraft pr`: refused;
    - merged at H, closed at H, and another head, open and merged: the refusals of case 9, no `shipcraft pr`;
    - open at F1: judged with no `shipcraft pr`;
    - merged at F1: the item ends; merged at F1 with no merge commit, then with one: the wait, then the end; closed at F1: today's refusal. No `shipcraft pr` in any.

    Fails at RED.
11. `a_message_the_run_already_has_opens_the_round_first`: a `retry` with a note, and a `change` left by an ended run. Each enters the wait from a resumed green PR, after `shipcraft pr`, and after the rerun of a lost job: the round comes before any waiting line and any notice. A resumed PR that is merged with no merge commit: no round. When CI fails at H instead: the `retry` goes to that fix; the `change` does not, its fix has no note, and no round follows. Fails at RED.
12. `the_counts_after_a_change`: caps 5 and 5. For each row of the table, the run with the change from H to F1 prints the number at F1's failure, and a later run with no answer, on the rows up to F1, prints the same. With caps 2 and 2, after a good CI fix to H: a CI failure at F1 starts a fix, `round 1 of 2`. Fails at RED.

   | Before the change at H | CI fails at F1 | The review fails at F1 |
   |---|---|---|
   | nothing | 1 | 1 |
   | a good ci fix to H | 1 | 1 |
   | a good review fix to H | 1 | 2 |
   | a refused ci fix at H | 1 | 1 |
   | a refused review fix at H | 1 | 2 |
   | a refused change at H | 1 | 1 |
   | a good change to H | 1 | 1 |

   With caps 1 and 2: after a refused ci fix at H and a good change from H to F1, a later run with F1 green starts no session and ends merged at F1, since the change hides that `ci` row.

   Then a `ci` row after the change: a refused change at H; a later run where CI fails at H and a good fix goes to F1; CI fails at F1. That run prints 1 at H and 2 at F1, and one more run, on the rows up to F1, prints 2. With a good ci fix to H before the change: 2, 3 and 3.

13. `a_killed_round_gets_its_message_again`: the rows that a run killed or stopped during the session leaves, a change start row with no end and one with an `interrupted` end (an agent that dies alone gives `failed`, which is case 4): at H with a clean tree, the round again, with the same answer in its row and `change round 2`, before the waiting line. With HEAD at a commit on H and no `ok` row: today's refusal, on both lanes. With the PR merged at H: the item ends with no session. Fails at RED.
14. `the_prompt_and_the_pack_of_a_change`: both whole, on the behavior lane and on the mechanical one: the first line, the evidence, the rules. The note is in the request's input, and not in the prompt, the pack or its version. A ci and a review round still have today's six rules, in the prompt and in the pack, and the pack today's line; the locked cases of `fix_prompt.rs` and `pack.rs` compare the whole texts. Fails at RED.

In `crates/shipmaster-core/tests/pending_change.rs` (new):

15. `the_log_and_the_run_state_follow_a_change`: the log's merge wait and refusal after: a wait; a change round started; its refusal and a second wait; a second change round started; a good end and a wait; a wait and a `ci round` line. Then the run state: a change started, with `fix_round` set and the step `fix`; a `merge_wait` event, with no `fix_round` and the step `merge_wait`. Then `pending_current_answer`: a `change` alone gives none, and an earlier `hold` on the same row still holds. Fails at RED.

In `crates/shipmaster-adapter-journal/tests/change_rows.rs` (new):

16. `a_change_row_is_written_and_read`: a fix start row with the reason `change`, its head, lock and answer, byte for byte, read back with no skipped line; a version 2 answer line with the choice `change`, the same; the reason `later` is still a skipped line. In the report's numbers of those rows: `rounds` has the change with its attempts, its last result and commit, two refused changes at one head are one round of 2 attempts, and the two counts do not change. Fails at RED.

In `crates/shipmaster-cli/tests/change_request.rs` (new), with real git, a fake agent, a fake `gh` and a fake `shipcraft`:

17. `a_change_from_answer_to_a_new_wait`: `shipmaster queue --once` on an item that reaches its wait. `pending --json` has `accepts` with `change` and `answers` `[]`. `answer … change --note` gives the exact text with the PR and H, and the document with the same text. The session gets the note by standard input, and commits; the PR gets the commit; the entry is gone during the round and is back after it, with the same id and no refusal. A second message to that same id is taken, and its text names F1. Its session changes nothing, and the fake `gh` says merged from then on, so the new wait's first read ends the item. `status --json` at each step: `message` is `queued`, `working`, `done` with `ok`, and at the end `done` with `refused`. Fails at RED.
18. `a_change_is_refused_where_it_cannot_be_made`: in text and in JSON, nothing written: no `--note` (`answer_note_missing`); an empty note (`answer_note_invalid`); an untracked file in the worktree (`answer_checkout_dirty`); an `ok_end`, a `refused` and a wrong-test entry, each with a note and without (`answer_choice_not_taken`); inside a session, for both variables (`answer_in_agent_session`). A `change` written and the run killed before it read it: `pending` lists `ok_end`, `message` is `not_delivered`, and `queue --once` starts nothing. Fails at RED.

### Locked cases changed in place

The names are those of main, and the lines below are what the run on main at b59cd68 changed, all in `crates/shipmaster-core/tests/`. Nothing else changes in these cases.

19. `an_entry_says_which_notes_it_takes` (case 4 of item 145, `answer_note.rs`): in its helper `entry_boundaries()`, the mode `merge` leaves the branch that expects an empty `accepts`, and its `accepts` is compared with `[(Change, Required)]`. The other modes and every `answer_choices` stay. Fails at RED.
20. `a_run_that_starts_no_session_keeps_the_answer` (case 9 of item 145, `run_note.rs`): the loop `for closed in [false, true]` becomes the closed PR alone, and its result is compared with `is_err()`. The open PR, green with a note, goes away, since case 11 says the opposite. Control: passes at RED.
21. `a_note_passes_a_cap_the_journal_alone_reached` (case 5 of item 150, `run_note_rounds.rs`): in the two points where F1 is green (`status` is `None`), the row with `Delivery::Note` gives one session, `change round 1` at F1 with the note, and 2 new rows, where it gave none; the plain rows stay. Two helpers of the file change with it: `Seen::session()` looks for `change round <k>` with no cap, and for no line of a failure, when the reason is `change`; and `Plan::run()` gives 4 more reads of HEAD at the last head. Fails at RED.
22. `every_kind_has_its_frozen_name` (`refusal_kinds.rs`): the new code after `ANSWER_CHECKOUT_DIRTY`, and 22 in the count. It passes at RED, since the stubs have the code.
23. `the_first_session_takes_the_answer` (case 5 of item 145, `run_note.rs`): it said `assert_eq!(answers.reads.get(), 1)`; it says `assert!(answers.reads.get() > 0)`, since the wait reads the answers again. Control: passes at RED.

### Locked cases the change could affect

- Run on main at b59cd68: the only older cases that fail at GREEN are 19 to 23, each as it was before the change that this file gives; 22 fails on its list and count, at RED already.
- `answers_that_cannot_be_read_do_not_stop_a_run` (case 8 of item 145, `run_note.rs`) stays as it is: it counts no reads, and it locks that the unread line comes once.
- `the_merge_wait_tells_a_note_from_a_plain_retry` (item 149, `pending_message.rs`) stays: a run no longer reaches the waiting line with a note it can give, and the rule still says what it says.

| Boundary | Cases |
|---|---|
| Open, merged, closed, moved, unread: before, during and after the session; at H, at the change, at another head | 2, 9, 10, 13 |
| Every row of the session table but the cancelled one (a fix round has it in `run_fix.rs` of the command line; run for a change in fact 16); a stop before it | 1, 5, 7 |
| Every row of the message table | 4, 6, 11, 13 |
| The message against the limit | 3, 8 |
| The checkout: ready or not | 8, 18 |
| The places that enter the wait | 1, 11 |
| This run and a later one, the same counts | 6, 12 |
| Both lanes; session commits or not; pack or not | 1, 13, 14 |
| Pending, status, report, log, interrupt | 15, 16, 17 |

## Limits and open points for later items (not tested here)

- L1: a program from before this item cannot read a project with a `change` row (fact 1). Once one is written there is no way back.
- L2: a run from before this item that already waits never reads a message, though the new `answer` takes it. The message then stays `queued`. End that run, and answer its new entry with a `retry` and a note.
- L3: between the last read of the PR and the push, `shipcraft pr` fetches and starts. A merge in those seconds gives a second PR, which the run refuses to wait on. A head that a person pushes in those seconds can be overwritten, since the fetch comes first and the lease then holds. The second one is true of each `shipcraft pr` today.
- L4: shipmaster does not read a session's commit message, so `No test covers:` is asked for and not checked. The commit that shipmaster itself makes always has the body.
- L5: the review can let untested behavior pass with only a note, since its brief never makes a missing test Blocking (fact 13). It can block what it reproduces as wrong against the spec or the stated intent. Then a normal review round starts, whose rules do not have the exception. The owner chose the review as the judge.
- L6: a `retry` with a note that was written about a failure also opens a round when the PR turns out green. The prompt says to change nothing when nothing is left to do. It can cost one session.
- L7: a PR that is wrong because its locked test is wrong still needs a new RED.
- L8: a round writes its start row before it waits for a session slot, so the PR can be merged while it waits there. The session then runs for nothing, and case 9 holds.
- L9: in `shipmaster report`, a change that ended `refused` or `failed` is a stop, so the time until the merge counts as waited, which is true, and another change after it counts as a rerun, though the run never ended (read).
- L10: a session that can write the git common dir could add a `change` row, which sets the CI count back to 0. It could already delete rows today. It starts no round.
- L11: a message that waits for a checkout to be ready reads `queued`, and the reason is in the queue log only. For a `retry` with a note, `status` can read `not_delivered` until the round starts.
- L12: the note goes to the model's provider and to the agent's own transcript, as in item 145.
- L13: an `answer` can be taken for a PR that was merged a moment before. The run then ends the item, and the message is `not_delivered`.
- L14: `shipmaster wait` (item 144) does not know a message. Until the run reads it, up to 30 s or longer when the checkout is not ready, `wait` still says that the PR is ready to merge, exit 10. With `--after-merge` it follows the item through the round and does not tell that the new head is ready: it ends at the merge, at a stop or at its time limit. So after `answer … change`, look at `message` in `status` first, and run `wait` without the flag once it is no longer `queued`. Teaching `wait` about a message is an item of its own.
- L15: the id of a merge entry has no head in it, so it stays the same after a round. A person who looked at H can send a message that goes to F1, and learns of F1 only from the answered text, after the write (decision g).
- L16: no row holds the PR's number. After the refusal of a second PR, a run that a person starts by hand finds the branch's PR; when that is the second one, open at the change, it is judged and waited for as today.
- L17: a later run still meets a cap that the failures before the change had reached. Run: with a good CI fix to H, a good change to F1 and `--ci-cap=1`, a run with no note is refused and reads no status, as it would be at H; the same with a review fix and `--review-cap=1`. With a note it goes on, as in item 150. This is a failure at a head before H. One at H itself does not count after a good change from H (case 12).
- L18: after a change whose PR was merged or closed at H, or is at another head, the entry's `next`, `answers` and `accepts` are those of any stopped PR stage, and they contradict its `refusal` (fact 20). Only the text of `refusal` tells this entry apart. A key for it, and a `next` that agrees, are for a later item.
- L19: the refusal of an interrupt, and the Next of a stopped CI or review fix, still say `git reset --keep` with no `git switch` before it (read). When such a session, or a change that was interrupted, left another branch checked out, go back to the item's branch first. Those are today's texts, with locked cases of their own.
- L20: a CI or review fix that follows the change can still edit the item's file, as today, and the PR body then points the review at the edited file. The PR's diff shows the edit.

## Expected size

23 cases: 18 new, 1 of them a control (2), and 5 changed in place, 3 of which pass at RED (20, 22 and 23). The cap is 24.

Measured on main at b59cd68, without tests and docs: 698 product lines added and 170 removed (core 689, app 9), of which the RED's stubs are part. The largest file is `fixes.rs` of the resumed run, with 230; the PR table and its refusals are a new file of 143. The tests are about 2,640 added lines, of which `run_change.rs` has 1,923. The limit for the GREEN is 1,000 added, the size above which an item is split. The GREENs of items 145, 146, 149 and 150 were at most 1.33 times their measure, which gives 928 here.

If the GREEN passes 1,000, it stops, and the item is split and starts again with a new RED, the reader first: the reason `change` in the journal, the report, the log rule, the run state, the prompt and the pack, with nothing that writes such a row (cases 14, 15 and 16). The run, `accepts` and `answer` come second. That order also means that programs of the first release can already read the rows of the second.

## For the desktop app

> No new key. `shipmaster-pending`, `shipmaster-answer` and `shipmaster-status` stay at version 1.
>
> - An entry that waits for the merge (`action` `merge`) has `accepts` `[{"choice":"change","note":"required","to":"agent"}]`. Show a message box, and no send button while it is empty. `answers` stays `[]`.
> - Send it as item 145 says: `shipmaster answer <file> <id> change --note --json`, with the text on standard input. `text` in the answer names the PR and the head it is for: show it. No key has the head before that, and the entry's `id` is the same after a round. To warn before sending, read the PR's head from GitHub when the window opens and again at the send.
> - The run reads it at its next read of the PR, within about 30 s. Until then `shipmaster wait` still says that the PR is ready to merge. Ask the person not to merge until the entry is back. Until then a second message replaces the first.
> - Follow `message` in `shipmaster-status`. When it is still `queued` after a minute, and the item's step is still `merge_wait`, then either the item's folder has changes, or that run is from before the upgrade (the queue log says which).
> - During the round the item has no merge entry. If nothing was changed, the entry comes back with `refusal` filled, and `message` is `done` with `refused` or `failed`. If it worked, `message` is `done` with `ok` at once, and the entry comes back after CI and the review, for the new head.
> - The entry can come back with another action. `rerun` or `pr_stage` means that the run ended: show `refusal`. A `retry` with a note then asks for the change again, once the folder is clean, on the item's branch and at the PR's head; the entries of the next point are the exception.
> - When the PR was merged during the round, `refusal` says that the PR does not hold the change, or that it is at another head. The change is a commit that this run did not push. That entry's `next`, `answers` and `accepts` are wrong here: `next` says to merge the PR, and a `retry` is taken and refuses the same way. So show `refusal` only, with no button for `retry`. Tell the entry by the first line of `refusal`, the only sign there is: it holds `does not hold the change` or `, not at the change`. One exception: when it says `is closed at` and `does not hold the change`, a `retry` works once the person has reopened the PR.
> - `answer_note_missing` is new: keep the draft and show `next`.
> - `reason` in `shipmaster-report` can be `change`.
> - After the upgrade, restart each running `shipmaster queue` and each run that waits for a merge. Do not go back to an older version once a change was made.
