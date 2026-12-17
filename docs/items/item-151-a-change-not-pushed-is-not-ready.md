# Item 151: A change that is not on the PR yet is never called ready to merge

Lane: behavior
Area: app, pending, run
Branch: item/151-a-change-not-pushed-is-not-ready

This corrects item 147, which no release holds yet: the last one, 0.50.0, is from before it. So the RED runs `shipcraft red` without `--fix`. If a release with item 147 is out when the RED starts, it runs `shipcraft red --fix --fixes-release <that tag>`.

What changes:
- A person asks for a change on a green PR (item 147). The run commits it, and then stops before it pushed it. The PR is still green, without the change. Today two texts then tell the person to merge it. After this item, both name the change's commit, say not to merge yet, and say to run shipmaster again, which pushes the change.
- After a change round that left nothing, the run prints its waiting line and reads the PR before it looks for the next message, as item 147 says.
- The entry of a merge wait whose worktree cannot be used lists no `change` in `accepts`.

In this file "the change" is a commit that a change round made. A message that no run has read yet is not one (L8).

Order and release: after item 147, and in the same release if possible. It needs nothing else. No mechanical pre-item is needed.

Status: draft by Claude, 2026-12-17. The pre-RED gate ran the same day in a scratch clone of main at 21a3e16, which has item 147 as merged: the RED, then the GREEN, with every case as below. "Run" below means that gate, with real git and fake agents, `gh` and `shipcraft`, on macOS only. "Read" means read in the code, not run. The built program was driven through every row of fact 1 on the mechanical lane, and on the behavior lane through the SIGINT, SIGKILL and failed-read rows and the one of the CI fix. A review the same day ran the gate again in a second clone, drove more stops (facts 13 and 14), and corrected case 8, case 3 and the limits.
- choice 1: the new texts say that the PR **may not** hold the change. Shipmaster cannot know more: a session can push by itself, and `shipcraft pr` can have pushed before the stop (fact 4).
- choice 2: the state ends only when shipmaster read the PR with the change: the next `pr #` line, or the next waiting line. A started or ended `shipcraft pr` does not end it.
- choice 3: the entry is judged from the journal's last row, not from the log alone. The log is only used to say that the change was read on the PR. So a missing, old or cut log gives the careful text.
- choice 4: one text for the entry, whatever stopped the run. It sends the person to the refusal when the refusal names the change, and else to the command. That also settles an open point of item 147 (its L18) for `next`: after the PR was merged or closed without the change, or moved to another head, `next` no longer contradicts `refusal`. The entry that item 138 turns into `close` is the exception (L9).
- choice 5: no JSON key, no new action, and no change of `answers`, `accepts` or `command` for that entry.

Settled with the recommended answer on 2026-12-17, which is what this file does. Victor can still change each one in a later item:
- (a) choice 4: after a merge without the change, the entry still has the command and still takes a `retry`, and both refuse again. Recommended: yes, since `next` now points to the refusal. The other way needs the entry to read the words of a refusal, or a new key.
- (b) the refusal of a failed read after the commit stays as item 147 wrote it. It says to run shipmaster again, and does not say "do not merge yet"; the entry says it. Recommended: yes, since a locked case holds that text and nothing in it is false.
- (c) an item in the old layout (its branch checked out in the project checkout) takes no `change` either. Recommended: yes. `docs/specs/spec-04-cli.md` already says so, and `answer` refuses it today.
- (d) a person sent a `change`, and the run stopped before it read that message (fact 13). The entry and the refusal then still say to merge, as today. Recommended: an item of its own. No commit is lost, the entry's command still makes the change, and a true text needs `pending` to read whether a message was delivered, which is on `status` only (item 149). The other way: add it here, with a third text and its cases.

Sources: items 009, 013, 015, 053, 066, 079, 095, 138, 145, 147 and 149; the review of item 147's PR; `docs/specs/spec-01-item-pipeline.md`, `docs/specs/spec-04-cli.md`.

## Discovery card

- Problem:
  - The PR is green at its old head, so "merge it once its checks pass" is true at once. A person who follows it merges the PR without the change that person asked for. The next run then refuses: the PR `does not hold the change`.
  - Before item 147 the same two texts came only after a CI or a review fix. There the old head is red, so the words "once its checks pass" protected the person.
- Success signal:
  - After a stop by a signal, a kill or a failed read between the commit and the read of the PR, no text about that stop says to merge. Following the printed Next, or the entry's command, puts the change on the same PR.
  - Once the PR was read with the change, and after every CI or review fix, each text is that of before, byte for byte.
- Out of this item:
  - a change that was committed when the run was killed, with no `ok` row yet;
  - a `change` message that the run never read (decision d, L8);
  - the entry that item 138 turns into `close` (L9);
  - the text of a merged or closed PR that says to run `shipcraft pr` again, which can open a second PR;
  - a later run that stops before it reads the PR (L1);
  - a plain `retry` that drops such a message, which message wins when a `retry` with a note and a `change` are both in the file, and a clock that goes back;
  - the smaller notes of item 147's review: two regression tests, one sentence of spec 01 and one of spec 04, the README line on `answer`, and two comments.
- Process:
  - RED stubs: the two names of Frozen interface. `interrupted_change_refusal` gives `Refusal::new("shipmaster", "stub", "stub", "stub")`, and `unread_change` gives `None`. The RED does not touch `interrupt_refusal`.
  - The GREEN makes one commit and stops above 300 added product lines.

## Measured for this item

H is the head the PR was green at, and `<c>` is the change's commit.

1. Run on main, on the mechanical lane. "May merge" means that the text says to merge the PR once its checks pass.

| Where the run stopped | The PR | The run's refusal | The entry's `next` |
|---|---|---|---|
| SIGINT or SIGTERM, at the read after the commit | H | may merge | may merge |
| SIGKILL, at the same place | H | none | may merge |
| that read failed | H | right: run again | may merge |
| SIGINT in `shipcraft pr`, before its push | H, then `<c>` (fact 4) | may merge | may merge |
| SIGTERM or SIGKILL in `shipcraft pr`, after its push | `<c>` | may merge; none after SIGKILL | may merge |
| the next run fails its first read too | H | run `shipcraft pr` again | may merge, with no PR number |
| the PR was merged or closed at H, or moved, and a new run refused | H, or another head | right (item 147) | may merge, with no PR number |
| SIGINT in the wait, after the push | `<c>` | may merge: true | may merge: true |
| SIGINT before the push of a CI fix that follows the change | `<c>`, red | may merge: safe | may merge: safe |

2. Run: in each row where the PR was open at H or at `<c>`, the entry's command put or found the change on the same PR, #13, and waited for the merge. After a merge at H, it refused with `PR #13 is merged at <H> and does not hold the change`.
3. Run: in all these rows the entry is `<project>/<id>/ok_end/fix-<n>`, with the action `pr_stage`, and the item's last journal row is the `ok` end of a fix whose start row has the reason `change`. The `ok` row is written before the line `fix committed`, so a kill can leave the row without the line.
4. Run: after SIGINT, a `shipcraft pr` that was already running goes on, also after the run has ended. So at the time the refusal is printed, nobody can say if the change will be on the PR.
5. Read: `shipmaster: pr #<n> <url> at <head>` is printed by one place, `Judge::found`, and only for a PR that is open at HEAD of the item's branch. A CI or a review round can open only after that line. So when a fix follows a change, the change was on the PR already, and the red head protects the person. That is why a fix ends the state in the journal, and the texts after it stay.
6. Read: the wait can start with no such line. A PR that was merged at `<c>` with no merge commit yet goes from the commit straight to the waiting line. So the waiting line must end the state too.
7. Read: `pending_log_facts` reads only the last run of a log (after the last `queue: starting`), while the log holds all runs. A run that stopped before its `pr #` line says nothing about the PR, though an earlier run may have read the change on it. So the search for the change goes through the whole tail of the log.
8. Read: a log older than the last row, in whole seconds, is not used (item 066). A run by hand writes no queue log. Run: after such a run had pushed the change and was killed, the queue log did not show it, and the new text was still true: no queue log shows that change on the PR.
9. Read: `interrupt_refusal` looks at a kept repair first, then at a fix round, then at the PR. `fix_round` ends at `fix committed`, and no event says later what that fix was. So the run state must keep it.
10. Run with the fakes: after a change round that left nothing, a message for that round's end row opened the next round with no waiting line and no read of the PR between the two sessions. This also happened when the PR had been merged, closed or moved in the meantime. By reading, `shipmaster answer` cannot write such a message: before the waiting line, the log shows no merge wait. Only a line written by hand reaches it.
11. Run: with the worktree of a live merge wait removed, main's entry has `change` in `accepts`. `answer … change --note` refuses it with `answer_note_not_taken` and says to run a command the entry does not have. With no `--note` it asks for a note first.
12. Run in the state of the first rows: `shipmaster status` says `waits for a person: fix ended ok`, and `shipmaster wait` ends with exit 11 and sends the person to `shipmaster pending`. Neither says to merge, so they stay.
13. Run: `answer … change --note` on a live merge wait, then SIGINT or SIGKILL before the run read the message. The answer had said `do not merge until it waits again`. The entry is `<project>/<id>/ok_end/green-1`, its `next` says to merge PR #13, and after SIGINT the refusal says so too. The entry's command, run as printed, opened the change round with that note. A merge first loses the change, and a plain `retry` drops the message (item 147's review).
14. Run: PR #13 was merged while `shipcraft pr` was held, so that a second PR came. The run refused with `shipcraft pr opened PR #14 for the change, not PR #13`, and printed no `pr #` line. Main's entry says to merge PR #13. With this item it has the new text with #13, and sends the person to the refusal, which names the change and PR #14.
15. Run: with the change on the PR and the PR merged there after a SIGKILL, the next run prints `merged` and `done` with no `pr #` line and no waiting line. The item is then `done` and has no entry, so no text is wrong.

## Behavior

### The run state and the interrupt

- The run keeps the commit of a good change round from its `fix committed` line on. A CI or a review fix is not kept.
- It forgets it at the next `pr #` line or the next waiting line. Nothing else ends it: not the start of `shipcraft pr`, and not its end.
- A signal while it is kept gets the new refusal of Frozen interface. A kept repair and a running fix session still come first, with today's refusals. When no PR was read in this run, today's refusal stays.

### The entry

For an `ok_end` entry, the change is **not read** when both are true:
- The item's last journal row is the `ok` end of a fix, with a commit, and the start row of the same attempt has the reason `change`.
- The queue log does not show that commit on the PR. It shows it with a `pr #` line at that commit, in any of its runs, or with a waiting line after the line `fix committed at <c>`. A log that is missing, older than that row, or not readable shows nothing.

Then `next` is the new text of Frozen interface, with the PR's number when the last run of the log names it (as today), and with no number when it does not. All else in the entry stays: the id, `action`, `command`, `pr`, `refusal`, `answers` and `accepts`.

When Shipcraft's record says that the item's lock is merged (item 138), the entry becomes `close`, with today's text, as before, also when its last change is not read (L9).

### The wait

After a change round that left nothing, the order is: the end row, the waiting line and its notice, a read of the PR, and only then the answers. What the read says comes first, as in every read of the wait: merged, closed or another head ends the wait with no new session.

A message that is there when the run first reaches a green PR still opens its round before the waiting line (item 147).

### `accepts`

A `merge` entry of an item in the old layout, or with a branch and no worktree, has an empty `accepts`. `answer … change` on it is refused with `answer_choice_not_taken`, with and without a note.

### Docs (the GREEN's edits)

- `docs/specs/spec-04-cli.md`, the `pending` bullet: the sentence that gives `[]` for the old layout and for a branch with no worktree names the `merge` entry too. A new sentence after it gives the rule of "not read" and what `next` then says.
- The same file, the exit codes bullet: the three-line refusal says not to merge yet when the signal comes between a change's commit and its read on the PR.
- `docs/specs/spec-01-item-pipeline.md`, the criterion on a change asked for during the merge wait: when the run stops between the commit and the read, `shipmaster pending` says not to merge yet.
- No other spec, no ADR and no line of the README says anything that becomes false.

## Frozen interface

```rust
// shipmaster_core
/// The refusal of a signal after the change `change` was committed and before shipmaster
/// read it on PR `pr` (its number and url). Pure.
pub fn interrupted_change_refusal(
    signal: &str,
    branch: &str,
    pr: (u64, &str),
    change: &Sha,
) -> Refusal;
impl RunState {
    /// The commit of a change this run has not read on its PR yet.
    pub fn unread_change(&self) -> Option<Sha>;
}
```

`interrupt_refusal` (`shipmaster_app::run`), `pending_view`, `pending_log_facts`, `PendingLogFacts` and `PendingEntry` keep their signatures and public methods. Nothing public is added to them.

`interrupted_change_refusal`, three lines. `<signal>` is as given, `<n>` and `<url>` are the PR's, `<c>` is the whole commit id, and `<branch>` is as given. None of them goes through `pending_shell_quote`:

```text
shipmaster refused: shipmaster run was interrupted
Why: shipmaster got <signal> after the change <c> was committed and before shipmaster read it on PR #<n>, so that PR may not hold the change
Next: do not merge PR #<n> yet: its checks can pass without the change (<url>); run shipmaster run again: it reads PR #<n> again, and pushes the change <c> only when that PR can still take it; do not run shipcraft pr on <branch> before that: it can open a second PR
```

`next` of an entry whose change is not read, one line. With the PR's number:

```text
the PR stage stopped after the change <c>, and no queue log shows that change on PR #<n>; do not merge PR #<n> yet: its checks can pass without the change; when the refusal below names the change, do what its Next says; else run the command: it reads the PR, pushes the change if it is not there and waits for your merge, or it refuses and says what to do (it can start a paid fix or review)
```

Here too `<c>` is the whole commit id, and nothing goes through `pending_shell_quote`. With no number, `on PR #<n>` becomes `on the item's PR`, and `do not merge PR #<n> yet` becomes `do not merge that PR yet`. The rest is the same.

Refusal of `answer` on a `merge` entry that takes no `change`, exit 1, code `answer_choice_not_taken`. It is item 147's text, unchanged. `<file>` goes through `pending_shell_quote` in the Why, and stands as it is in the Next:

```text
shipmaster refused: <id> takes no answer change
Why: shipmaster pending <file> --json lists in accepts what an entry takes, and this one does not list change now
Next: do what its next line in shipmaster pending <file> says
```

Today's texts that the cases compare:
- `interrupted_pr_refusal`, `interrupted_fix_refusal` and `interrupted_repair_refusal`, by calling them.
- The two `next` texts of a stopped PR stage (`item_action` in `pending.rs`), whole: `the PR stage stopped; merge PR #<n> yourself once its checks pass (shipcraft merge <n>; shipmaster never merges), then run the command, which sees the merge, ends the item and removes its worktree; run it before the merge and it waits for the merge again, starts a paid fix or review, or refuses again`, and the same with `the PR stage stopped and no queue log names its PR; merge the item's PR yourself once its checks pass (shipmaster never merges)` at its start.

Facts that keep the RED right:
- The failed read gives the `what` `gh pr view` from the port, and the refusal adds ` failed`: `shipmaster refused: gh pr view failed`. A fake port gives `gh pr view`, never `gh pr view failed`. With the fake `gh` of case 9 the Why is `exit 1: HTTP 502`.
- A project fixture needs `test_globs` in `.shipcraft.toml`, or the fix round refuses before its session starts, with `shipcraft config failed` and the Why `no test_globs` (run).
- The rule is "show the new text **unless** the log shows the change", and not "show it when the log shows no push". A log line about `shipcraft pr` changes nothing.
- The names `unread_change` and `interrupted_change_refusal` exist only after the RED's stubs. The rule for the log has no public name: the cases reach it through `pending_view`.
- `ChangeRun`, `Session`, `cases`, `add_round` and `message` are in `crates/shipmaster-core/tests/fixtures/change_support.rs`. `Fakes`, `view`, `now`, `t` and `e` are in `fixtures/pending_repaired_support.rs`. The two files cannot be included in one test file, since both define some of the same names. No fixture file changes.
- In case 7 the second message must name the time of the first round's end row. The gate reads that time from a first run with one message, since the fake clock gives the same times again.
- In cases 8 and 9 a `retry` with a note on the entry of an ended run opens the change round at once, with no poll of 30 s. The cases need a journal with a good GREEN, the item's worktree, and a PR that is open at its HEAD.
- The fakes of cases 8 and 9 hold a call with a file that the test removes. After a SIGKILL the held fake has no parent, so the test must remove that file also when it fails. The run's pid is in the item lock; a signal to the queue does not reach the run.
- After a signal, the test waits for the refusal in the log, and only then frees the held fake. Freed earlier, the run could go on before it handles the signal.
- The held `shipcraft pr` goes on after the run has ended (fact 4), and it writes in the case's folder. The folder's `Drop` (`run_support.rs`) panics when it cannot remove the folder, and a panic during the unwinding of a failed assertion aborts the whole test program: the other rows and cases give no result. So in case 8 the row of `shipcraft pr` waits, before its first assertion, until the fake has written its last file. Run on the RED, 24 times with 6 at once: 3 aborts without that wait, none with it.
- A file that a fake writes while the test or another fake reads it is written under another name and then moved.

Unchanged: every line and row of a run, but for the order of B (the wait); the failed read's refusal; the exit codes; every JSON key.

## Acceptance criteria (countable)

H, C and D are heads, in order. Each case runs all its rows before it fails.

In `crates/shipmaster-core/tests/change_not_read.rs` (new):

1. `the_interrupt_refusal_of_a_change_not_read_on_its_pr`: the whole text, for SIGINT, SIGTERM and SIGHUP. Fails at RED: the stub.
2. `the_run_state_holds_a_change_until_it_is_read`: `unread_change` after: nothing; a change session that runs (none); its commit C (C); `shipcraft pr` started, and then a line (C); a `pr #` line (none); a waiting line with no `pr #` line (none); a second change after the read (D); a CI and a review fix after the read (none); a CI fix alone (none); a CI fix after a change round that left nothing (none). Fails at RED.
3. `an_entry_does_not_call_a_change_ready_before_a_log_shows_it`: the new `next`, whole, and the id, action, command, `answers` and `accepts` of today.
   - With PR #13: killed after the commit; killed before the line of the commit; killed after `shipcraft pr` ended; interrupted; a failed read; a push that failed; a second PR (fact 14); merged at H, in the same run.
   - With no number: the next run found the PR closed at H, or at another head; the next run stopped before it read the PR; no log; a log older than the change; a log that cannot be read.
   - A first change that was read and a second that was not: the text names the second.

   Fails at RED: today's text.
4. `an_entry_has_todays_text_once_the_change_was_read`: today's `next`, whole.
   - With PR #13: the change was read; read, and the run waited; a waiting line after the commit with no `pr #` line; read by a later run; a CI fix after the change; a CI fix alone; no fix.
   - With no number: read by the run before, while the last run names no PR; a review fix after the change, with a log that names no PR.

   Control: passes at RED.
5. `a_merge_entry_whose_worktree_cannot_be_used_takes_no_change`: a live merge wait with its worktree: `change` is accepted. With a branch and no worktree, and in the old layout: `accepts` is empty, and `change` is refused with and without a note, code and whole text, with a space in the queue file's path. Fails at RED.

In `crates/shipmaster-core/tests/change_wait.rs` (new):

6. `a_round_that_left_nothing_is_followed_by_the_line_and_a_read`: a second message, for the first round's end row, is in the file when that round ends. After that end row come the waiting line, then the read of the PR, then the answers. The read gives: open at H, and a second session starts; merged, merged with no merge commit yet, closed, and another head: no second session. One waiting line and one notice for each wait. Fails at RED: the second session starts at once.

In `crates/shipmaster-app/tests/change_interrupt.rs` (new):

7. `an_interrupt_names_a_change_only_until_it_is_read`: `interrupt_refusal` for the events of a run. The new refusal: the change committed; `shipcraft pr` started; a second change committed, which it names. Today's fix refusal: the change session runs; a CI fix runs after the read; a second change runs. Today's PR refusal: the change was read; the run waits; a CI fix committed after the read, also once `shipcraft pr` started; no PR was read. Today's repair refusal: a repair is kept. Fails at RED.

In `crates/shipmaster-cli/tests/change_not_pushed.rs` (new), with the built program, real git and fakes, on the mechanical lane:

8. `a_signal_before_the_push_says_not_to_merge_yet`: SIGINT and SIGTERM while the read after the commit is held, and SIGINT while `shipcraft pr` is held before its push. Once the held fake has ended, the last refusal of the log is the whole new one, and the entry has the new `next` and that refusal. Then a plain `retry` and a new queue: no new session, the PR's head is the change, no second PR, and the item ends once the PR is merged. Fails at RED.
9. `a_kill_or_a_failed_read_before_the_push_leaves_an_entry_that_says_so`: a SIGKILL at that read, and a read that fails: the new `next`, with no refusal after the kill; then the same next run as in case 8. One more row: killed, and the PR is merged at H. The next run refuses and pushes nothing, and the entry has the new `next` with no number. Fails at RED.

### Locked cases

None changes. The gate ran the whole workspace at GREEN with no older test file edited: 1,800 tests passed, the 9 new ones included. At RED the whole workspace had 1,792 passes and 8 failures, all of them new cases. Near this item, and as they are: `run_interrupt.rs` of the app (its fix round is a CI one), `pending_evidence.rs` of the command line (its rows have no change), `pending_change.rs` (its merge entry has a worktree), and cases 3, 5 and 10 of `run_change.rs`.

| Boundary | Cases |
|---|---|
| A signal, a kill, a failed read | 1, 3, 8, 9 |
| Before `shipcraft pr`, during it, after it, after the read | 2, 3, 4, 7, 8 |
| The state ends: a `pr #` line, a waiting line | 2, 4, 7 |
| A change, a second change, a CI or a review fix after it or alone | 2, 3, 4, 7 |
| The log: this run, an earlier one, a later one, none, old, unreadable | 3, 4 |
| The PR open, merged, closed, at another head | 3, 6, 9 |
| The worktree: usable, missing, old layout | 5 |

The gate also broke the GREEN in eleven ways, one at a time: a waiting line that does not count, only the last run of the log, any fix taken for a change, and so on. Each time at least one of cases 2 to 7 failed.

## Limits and open points for later items (not tested here)

- L1: a later run that is stopped, or whose first read of the PR fails, before its first `pr #` line has today's refusals. They say to run `shipcraft pr` again and then to merge. That pushes the change first, but it can open a second PR when the first was merged. The entry is right there (case 3). Only the run that made the change knows about it in its run state.
- L2: after SIGINT, a `shipcraft pr` that was already running goes on (fact 4). A run that starts at once can then run a second one at the same time. That is so after every interrupt in `shipcraft pr` today. With the fakes, a new run after the old one had ended found the change on the PR.
- L3: a signal in the moment between the `ok` row and the line `fix committed` has today's refusal of a fix round: it says that the fix is not pushed, and how to drop it. The entry is right, since it reads the row.
- L4: a change that a run by hand pushed has the careful text until a queue run reads the PR (fact 8). The command then finds the change there and waits for the merge.
- L5: after the PR was merged or closed without the change, or moved, and with no `close` entry (L9), `answers` and `accepts` still offer a `retry`, and the command still refuses. Only `next` is settled here (open decision a).
- L6: the search goes through the last 262,144 bytes of the log, as every fact of it. When the line is cut off, the careful text comes.
- L7: a program from before this item still prints the old texts. A run that already waits keeps its old interrupt text until it ends.
- L8: a `change` that the run never read leaves the texts of today, which say to merge (fact 13, decision d). `message` in `shipmaster status --json` says `not_delivered` there (item 149, rule 8). The person runs the entry's command, or sends a `retry` with the note again, before any merge.
- L9: on the behavior lane, a PR that was merged with `shipcraft merge` at H, without the change, has its lock in Shipcraft's record. The entry is then `close` (item 138), as today: its `next` says that the PR is merged and to check the checkout for unmerged work, and does not name the change (run on the view). When no run came after the merge, no `refusal` names it either. The commit stays on the item's branch.

## Expected size

9 new cases, 1 of them a control (4), and none changed in place. The cap is 12. At RED 8 fail.

Product lines, measured against main at 21a3e16, without tests and docs: 114 added and 13 removed, in five files: `pending.rs`, `run_event.rs`, `fix.rs` and `pr.rs` of the core, and `run.rs` of the app. The RED's stubs are 15 of the added lines. The limit for the GREEN is 300 added. Tests: 1,172 added lines in four new files, with the two corrections of the review. Docs: 3 lines changed in 2 files.

Cases 8 and 9 take about 9 s together.

## For the desktop app

> No JSON key changes. Three things are different in `shipmaster-pending`:
>
> - An entry with the `action` `pr_stage` can now say in `next` that a change is not on the PR yet, or may not be. Show `next` as it is. No key tells this entry from another `pr_stage` one, so offer no merge button on any `pr_stage` entry, or at least on none whose `next` holds `do not merge`: the PR can be green without the change the person asked for. The button for the command, or a `retry`, pushes the change.
> - This replaces one point of item 147's note. After the PR was merged or closed without the change, or moved to another head, `next` is no longer wrong: it sends the person to the refusal. An entry with the action `close` is as before (item 138): there, show `refusal` too when it holds `does not hold the change`. Show both `next` and `refusal`. A `retry` is still taken there and still refuses the same way, so keep showing no `retry` button when the first line of `refusal` holds `does not hold the change` or `, not at the change`. The exception stays: for a PR that is closed, a `retry` works once the person has reopened it.
> - An entry that waits for the merge can have an empty `accepts`, when the item's worktree is gone or its branch is in the project checkout. Show no message box then.
