# Item 149: Status says what became of a message

Lane: behavior
Area: app, json, status
Branch: item/149-state-of-a-message

This is a new behavior, with no line that names a release it fixes. The RED runs `shipcraft red` without `--fix`.

What changes:
- Each entry of `shipmaster status --json` gains the key `message`: the last message a person sent to that item with `shipmaster answer`, and what became of it.
- A message is `queued`, `working`, `done` or `not_delivered`. With `working`, and with `done` after an attempt, it names that attempt.
- Nothing else changes: not the text view, not what a run does, and no file is written.

Order and release: after item 145, which must be on main. 145 adds the note, the version 2 line of `answers.jsonl` and the `answer` key of a journal start row. This item does not need items 146, 147 and 150, and they do not need to edit it. No mechanical pre-item is needed.

Status: draft by Claude, 2026-12-16. The pre-RED gate ran on 2026-12-16 in a scratch clone of 0.49.0 (4982a29) with the gate's item 145 on top, on macOS. Every case below was written from this file and run on the stubs and on a throwaway GREEN: each behaves as its line says. 12 cases fail at RED, case 12 passes there, and no other case of the workspace fails. The GREEN's full suite passes (1,671 cases, 1,659 of them old). With item 142 (14595ee) below both items, the code has no conflict; the core, app, arch and cli cases pass there, but for the one usage line that item 145 changes (its case 18). On main at af3602d, which has items 142 and 143, only README.md and the CLI spec conflict (both from item 145), and the full suite gives that same one failure (1,703 of 1,704 pass). Real runs with a fake agent are in fact 12. The sizes are measured. The gate and its review corrected what this file said of a killed session and of an older queue (L1, L4, L14 and the app's text), and made cases 1, 2, 4, 5, 7, 8 and 12 exact. In every world of cases 4 to 9 the state was compared with item 145's `pending_carried_answer`: what is `queued` is carried, and what is `not_delivered` though carried is an item the queue never starts by itself, or a run at its merge wait (L15 has the one gap). "Measured" below means run with the binary of 0.48.0 on scratch queue files, or read in the code at cf5dd34, where the fact says so. Fact 11 is from 2803542.
- choice 1: the state is on `shipmaster-status` only. Status lists every item, also one that runs or is done. Pending drops an item as soon as a run takes it.
- choice 2: the state is computed at each read, from the answers, the journal and the item lock. No state is stored, so a crash leaves none behind that is wrong.
- choice 3: the message of an item is its last answer that is not a `hold`. A `hold` sends nothing to an agent. A `retry` with no note counts: a person also wants to know what became of it.
- choice 4: "a run holds the item" means its item lock. A run with no `--queue` takes no item lock and reads no answer, so it neither carries a message nor makes one `working`.
- choice 5: a run that holds the item is not enough for `queued`. The answer must still be in time (rule 3). Else a message that no session will get would read `queued` for as long as the run lives.
- choice 6: for an item that is done, `queued` is never shown. Today's `answer` key still says `retry` there (fact 2), but nothing will start the item.
- choice 7: the note is shown through `mask` of items 116 and 139, with no list of secret values. The answers file keeps the note as it was given.
- choice 8: the answers are read once for each `status`. The view and the messages use the same list, so they cannot disagree.

Open decisions for Victor (the recommended answer is what this file does):
- (a) choice 1: the state on status only, against a copy on each pending entry. Recommended: status only; the app joins the two by project and item.
- (b) a message that waits while the queue cannot start its item (not in Now, or a branch with no worktree) is `queued`, against a fifth state such as `blocked`. Recommended: `queued`, with the entry's own `state` and `reason` beside it, which already say why.
- (c) a plain `retry` whose run reached the merge wait with no session is `done`, against `not_delivered`. Recommended: `done`; there was no text to lose, and the run did what was asked.
- (d) a message from before item 145 can read `not_delivered` although a session ran (L1). Recommended: accept it. The other way is `null` for each version 1 line, which hides every plain `retry` for good, since 145 keeps writing those lines.
- (e) choice 7: the values of secret variables in the environment are not masked, only what looks like a secret. Recommended: accept it; else the same file would print differently in two shells.
- (f) after a closing (`shipmaster close`), a plain `retry` with no session reads `not_delivered`, while after a merge it reads `done`. Recommended: yes; a run that got a `retry` sees a merge, but a closing is written by a person, and says nothing of the `retry`.

Sources: items 028, 064, 069, 080, 085, 098, 116, 133, 135, 139 and 145; ADR-012; `docs/specs/spec-04-cli.md`.

## Discovery card

- Problem:
  - After `shipmaster answer`, the entry leaves `shipmaster pending`, and nothing says whether a session got the message. Status says `answer: "retry"` until a run takes the item, then `null`, whatever happened next (fact 1).
  - The desktop app must show a sent message as waiting, in work, finished or not delivered. Today it would have to guess.
- Success signal:
  - From `shipmaster status --json` alone, a reader tells for each item whether its last message waits, is carried by an attempt, ended with which result, or was given to none.
  - A message does not stay `queued` once its run started a session without it, reached the merge wait, or ended.
- Out of this item:
  - sending a message, and giving it to a session (145);
  - the fix past a stop (150), the verdicts (146) and the change before the merge (147);
  - any text in `shipmaster status` without `--json`, in `pending` or in `watch`;
  - a history of messages: only the last one is shown;
  - withdrawing a message.
- Process:
  - RED stubs: the types and functions of Frozen interface. `StatusView::message` and `StatusEntry::message` give `None`, and `with_messages` gives the view back. The app calls nothing new yet, and the JSON has no new key. The stubs are 72 of the product lines.
  - The GREEN makes one commit and stops above 694 added product lines.

## Measured for this item

Facts 1 to 7 were run with the 0.48.0 binary, with journals, answers and locks written by hand. Facts 8 to 11 were read in the code. Fact 12 is the gate's GREEN.

1. An item with a last row `failed`, then `retry`: status says `can_start` with `answer` `"retry"`. Once a run takes the item lock, it says `running` with `answer` `null`. After that run ends with no new row, the entry waits for a person again, with `answer` `null`. A second `retry` on the same row is taken, and `answer` is `"retry"` again.
2. The answer still holds, so `answer` is `"retry"`, in each of these states. The queue starts the item only where the table says so:

| After the `retry` | State of the entry | The queue starts it |
|---|---|---|
| the worktree is there, a merged row or not | `can_start` | yes |
| the worktree has no journal row (`at_row` is `null`) | `can_start` | yes |
| the item is in `next` | `waits`, `not_in_now` | no |
| the item was taken off the queue file | `waits`, `not_listed` | no |
| refused end; the worktree was removed, the branch kept | `waits_for_person`, `branch_exists` | no |
| ok end; the worktree was removed, the branch kept, no merged row | `done` | no |
| a `merged` row, no worktree | `done` | no |
| a `closed` row, no worktree | `done` | no |

3. `two_interrupts` can stand on an attempt that is still open, so the answer's `at_row` is the `at` of a start row. The run that comes next first writes an `interrupted` end for each open attempt of the item (`resumable.rs`, step 7), and only then starts a session. Then the last row is no longer the one answered, though the run read the answer before.
4. A `hold` after a `retry` is refused while the `retry` is unspent, since the entry has left pending. Once a run spent it and left no row, the `hold` is taken on the same row, and the entry is held.
5. A held item lock whose text cannot be read, and an item lock path that cannot be opened, both give the state `running`, with no step. A run with only the run lock gives `running` too, and there `answer` stays `"retry"`.
6. An answers file that cannot be read (a folder in its place): exit 0, nothing on stderr, and `answer` `null`. A project whose journal has a line shipmaster cannot read: exit 0, reason `project_unread`, or `running` when its item lock is held; its items have no rows.
7. `shipmaster status` runs inside an agent session (exit 0). The folder of the answers has mode 0700 and the file 0600.
8. `status_document(&spec, &view)` is called by a locked case with these two arguments (`documents.rs`). So the view must carry the messages. `gather_projects` reads the answers, drops those dated after the clock, and does not keep them; an answers file that cannot be read is an empty list there.
9. The step `merge_wait` is recorded when the run prints its "waiting for your merge" line, and read only while the item lock is held with a holder that can be read.
10. `gather_project` reads the journal before it probes the item locks (`read_project`, steps 6 and 11).
11. `mask` is public in `shipmaster-adapter-agent`, and `shipmaster-app` may call it. Since item 139 it calls the one in `shipmaster-core` (`mask.rs`), with new rules. That file, as item 140's merge left it (2803542), was compiled alone and run, with no list of values: `author: x rest` gives `author: [masked] rest`; `x_token=abc rest` gives `x_token=[masked] rest`; a run that starts with `ghp_` and has 16 characters or more gives `[masked]`; a private key goes from its `-----BEGIN` line to its `-----END` line, and the text after it stays; with no `-----END` line, everything after `-----BEGIN` goes. A note of 8,192 bytes made of `key:x ` gave 17,747 bytes, so a masked note can be longer than 8,192.
12. Run by the gate, with `shipmaster answer`, `shipmaster queue --once` and a fake agent that waits:
   - With a note and with none: `queued`, then `working` during the session, then `done` with the result.
   - The run killed by SIGKILL (its agent too) and by SIGTERM: `done` with `interrupted`, the entry `can_start` and not in pending. With a clean worktree, a new queue gave the message to the next attempt: `working`, then its result. With a changed worktree (SIGKILL only), the new queue's run refused, and the message stayed `done` with `interrupted`. After a third kill in a row the entry is `two_interrupts`, in pending, and the queue starts nothing by itself; a second message was then taken and given.
   - A message that stayed `done` with `interrupted`, its entry `can_start` and not in pending, though the worktree had no changes (SIGKILL in each):
     - The agent of a mechanical item had committed: each new queue's run, and a run by hand, refused with "has commits that shipmaster did not judge".
     - The agent of a behavior item had committed a closed lock: the new run went on at the pull request, with no session.
     - Only the run was killed, and its agent was still alive: a new queue's run refused with "a session of an earlier shipmaster run may still run". Once the agent had ended, a new queue gave the message.
     - The queue that had started the killed run went on with another item: it did not start the killed one again, and `shipmaster start` (item 143) answered that a queue already runs. Once that queue had ended, a new one gave the message.
   - The run killed, the worktree and the branch removed, then `shipmaster close`: the entry is `done`, and the message stays `done` with `interrupted`.
   - The queue of 0.49.0 on a file with an answer from this version: with a note it started nothing, and the message stayed `queued` with the entry `can_start`; a queue of this version then gave it. With a plain `retry` it started a session, and the message read `not_delivered` during that session and after it.
   - Only the agent killed, its run alive: `done` with `failed`, the entry back in pending, and a new queue started nothing.
   - The worktree changed after the answer: the run refused, and the message was `not_delivered`. Once it was clean, a new queue started nothing, and `shipmaster run … --queue=<file>` by hand gave the message: `working`.

## Behavior

### `shipmaster-core`

Words:
- **The message** of an item is its last answer, in file order, whose choice is not `hold`.
- **Its attempt** is the item's last start row whose `answer` names the `at` of the message. The end of that attempt is the end row with the same phase and number after it.
- **A run holds the item** when its item lock is held, or cannot be read: the rule that gives `running` today. The run lock alone does not count.
- The message is **in time** when both hold:
  - no `hold` for the same item comes after it in the file with the same `at_row`, or with the `at` of an `interrupted` end that follows the row it answered;
  - the row it answered is the item's last row, or only `interrupted` ends follow it. The row it answered is the last one with the `at` of `at_row`. When `at_row` is `null`, it is in time while the item has no row. When no row has that `at`, it is not in time.

There is no message (`None`) when the view has no such item, when its project has a problem, or when the item has no answer but `hold`.

The state is that of the first rule that fits:

| # | When | State | `attempt` | `result` |
|---|---|---|---|---|
| 1 | its attempt has an end | `done` | that attempt | its result |
| 2 | its attempt has no end | `working` while a run holds the item, else `done` | that attempt | none while `working`, else `interrupted` |
| 3 | a run holds the item, and the message is not in time | `not_delivered` | none | none |
| 4 | the holder took the item lock at or after the message, and its step is `merge_wait` | `not_delivered` with a note, `done` with none | none | none |
| 5 | a run holds the item | `queued` | none | none |
| 6 | the message is what `pending_current_answer` gives for the item's last row and its lock's `since`, and the item's entry is not `done` | `queued` | none | none |
| 7 | `ItemStatus::merged()` is true, and the message has no note | `done` | none | none |
| 8 | otherwise | `not_delivered` | none | none |

- An item with no entry counts as not `done` in rule 6.
- Rule 4 needs a holder that can be read. With none, rule 5 decides.
- Draft rows are not among the item's rows, as today.
- A closing (a `closed` row) is not a merge here. `ItemStatus::merged()` is false for it, so rule 8 decides.

### `shipmaster-app`

`read::status` reads the answers file once and drops the answers dated after the clock, as today. It gives that list to the view, then calls `with_messages` with the same list. An answers file that cannot be read is an empty list, so each `message` is `null`, with no notice, as today for `answer`. `pending`, `answer` and the queue do not call `with_messages`.

`status_document` writes the key from `StatusEntry::message()`. It passes the note through `shipmaster_adapter_agent::events::mask(text, &[])`.

### Docs (the GREEN's edits)

- `docs/specs/spec-04-cli.md`, the `--json` bullet of `shipmaster status`: the key `message`, its four states, that the note is masked, and that `null` also stands for answers or a project that cannot be read.

## Frozen interface

```rust
// shipmaster_core
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingMessageState { Queued, Working, Done, NotDelivered }
impl PendingMessageState {
    /// "queued", "working", "done", "not_delivered".
    pub fn name(self) -> &'static str;
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingMessage { /* private */ }
impl PendingMessage {
    pub fn answer(&self) -> &PendingAnswer;
    pub fn state(&self) -> PendingMessageState;
    pub fn attempt(&self) -> Option<(Phase, u32)>;
    pub fn result(&self) -> Option<AttemptResult>;
}
impl StatusView {
    /// The message of one item. `answers`: in file order, without those dated after the clock.
    pub fn message(&self, project: &str, item: &str, answers: &[PendingAnswer]) -> Option<PendingMessage>;
    /// The view with each entry's `message`, from the same list.
    pub fn with_messages(self, answers: &[PendingAnswer]) -> StatusView;
}
impl StatusEntry {
    /// `None` until `with_messages`.
    pub fn message(&self) -> Option<&PendingMessage>;
}
```

`shipmaster-status`, version 1, each entry gains one key, `message`: `null`, or an object with these keys, all always there:

| Key | Value |
|---|---|
| `at` | the answer's `at` |
| `attempt` | a number, or `null` |
| `choice` | the answer's choice, for example `"retry"` |
| `id` | the pending id that was answered |
| `note` | the masked text, or `null` with no note |
| `phase` | `"red"`, `"green"`, `"fix"`, or `null` |
| `result` | `"ok"`, `"refused"`, `"failed"`, `"interrupted"`, `"wrong_test"`, or `null` |
| `state` | `"queued"`, `"working"`, `"done"` or `"not_delivered"` |
| `to` | `"agent"` |

`attempt` and `phase` are both set or both `null`. The program prints sorted keys, so `"message"` stands between `"listed"` and `"phase"` in an entry. Example:

```json
{"at":"2026-12-16T12:00:00.000Z","attempt":2,"choice":"retry","id":"p1/901/refused/fix-1","note":"read the CI log first","phase":"fix","result":null,"state":"working","to":"agent"}
```

Used from item 145, and not changed: `PendingAnswer::note()`, `PendingNote::text()`, `AttemptStart::with_answer` and `answer()`, `AnswerRef`, the version 2 line, and the journal's `answer` key.

Unchanged: `status_document`'s two arguments, `status_view`, `gather_project`, `pending_current_answer`, the entry key `answer`, the text of `shipmaster status`, every exit code and refusal, and the documents `shipmaster-pending`, `shipmaster-answer`, `shipmaster-report`, `shipmaster-error` and `shipmaster-watch`.

## Acceptance criteria (countable)

In `crates/shipmaster-core/tests/message_state.rs` (new), with views gathered through fakes as in `status_view.rs`. "Held" is a held item lock with a holder, whose step is `green` unless the case says another. Each row of a table also checks `attempt()` and `result()`:

1. `an_ended_session_is_done_with_its_result`: the five results, each for a RED, a GREEN and a fix, with a free lock and held. Each again, free and held, with one more fact: a later attempt with no `answer`, open and ended; a `merged` row, with the worktree and without it; a later `hold`. Rule 1 decides in all. Fails at RED.
2. `an_open_session_is_working_while_a_run_holds_the_item`: no end and held; no end and a lock that cannot be read: `working`. No end and a free lock; no end and only the run lock held: `done`, `interrupted`, with the attempt. The same with the end of another attempt after the start row: it does not count. Fails at RED.
3. `a_message_given_again_follows_the_later_session`: two attempts name the same answer, the first ended `interrupted`. The second is open and held: `working` with its number. The second ended `ok`: `done`, `ok`. Before the second start row: `done`, `interrupted`, held or free. Fails at RED.
4. `a_message_no_run_has_taken_is_queued`: a free lock, and no lock file: a worktree with a last row `failed`; no row at all and `at_row` `None`; an item in `next`; an item the file does not name; a refused end with the branch kept and no worktree; a `merged` row, and a `closed` row, with the worktree still there. With a note and with none. Each also with a lock file released before the answer and, where there is a worktree, with the run lock held alone. Fails at RED.
5. `a_message_a_run_can_still_give_is_queued`: held, and no start row since: the lock taken after the answer; the lock taken before it, also with the step `merge_wait`; a run that wrote the `interrupted` end of the open attempt answered, the third in a row (fact 3), and one that first wrote the end of an older open attempt too; a held lock with no holder; a lock that cannot be read. With a note and with none. Fails at RED.
6. `the_merge_wait_tells_a_note_from_a_plain_retry`: held, the lock taken at the same millisecond as the answer and after it, with the step `merge_wait`: with a note `not_delivered`; with none `done`, with no attempt and no result. With the step `pr`: `queued` for both. Fails at RED.
7. `a_finished_item_never_shows_queued`: with a free lock. A `merged` row and no worktree: with none `done`, with a note `not_delivered`, each with the `retry` spent and unspent. A `merged` row, the worktree there and the `retry` spent: the same two. A `closed` row and no worktree, and an `ok` end with the branch kept and no worktree: `not_delivered`, with a note and with none, spent or not. Fails at RED.
8. `a_message_no_session_can_get_is_not_delivered`: two only with a free lock, since held they are `queued` (case 5): spent by a run that ended with no row; a run that closed the open attempt it was answered on, or two open attempts, then ended. The others free and held: a later start row that names no answer, an attempt that names another answer and ended `refused`, and a later `ok` end; an item answered with no row, then a start row that names no answer; a `hold` on the same row; a message on the open start row of case 5, then its `interrupted` end, then a `hold` on that end; an `at_row` that no row has. Each with a note and with none. Fails at RED.
9. `the_last_message_of_the_item_counts`: two messages on one row, and on two rows: the last in the file. The first was delivered and the second was not: the second. A `hold` after a message leaves the message. `None` for: a `hold` alone; no answer; an answer with the same item id in another project; an item the view does not have; a project with a problem, its lock held and free. `with_messages` gives each entry what `message` gives, and changes no other field and no line of the view's text. Fails at RED: the rows with a message get `None`.

In `crates/shipmaster-cli/tests/message_state.rs` (new), with `Case` of `fixtures/run_support.rs` and real git. The answers are written with `shipmaster answer`, with the note on standard input, but for the one dated after the clock in case 12. The test writes the journal rows and the locks:

10. `status_shows_each_state_of_a_message`: one item goes through `queued` (it has left pending), `working`, `done` with `refused` (it is pending again, with a new id), and, after a second message and a lock taken and released with no row, `not_delivered` (pending, with the id that was answered). At each step the whole `message` object. An item with a plain `retry` has `note` `null`. An item with no answer has the key with `null`. Fails at RED.
11. `the_note_is_masked_in_status_only`: (i) a run that starts with `ghp_`, a value after `x_token=`, and `author: x`: each shown as `[masked]`, the words around them kept. (ii) A private key with its `-----END` line: one `[masked]`, and the line after the key is kept. A key with no `-----END` line: everything from `-----BEGIN` on is `[masked]`. (iii) Quotes, a backslash, a tab, two lines and an escape character, which item 145 drops. (iv) 8,192 bytes of `key:x ` cut at the limit. Each note is on an item of its own, since a note that waits cannot be replaced. Stdout is one valid JSON document, and the answers file holds the note as item 145 keeps it, with no mask. Fails at RED.
12. `what_cannot_be_read_gives_null`: a folder in the place of the answers file; a project with a journal line shipmaster cannot read, its item lock free and held; an answer dated after the clock, a line written by the test: `message` is `null`, exit 0, an empty stderr. The text view of case 10's steps holds no word of the note, and its line for the item is today's. `status` writes no file. It reads `message` by index and never asserts that the key is there (cases 10 and 13 do). Control: passes at RED, where a missing key reads as `null`.

### Locked cases changed in place

13. `crates/shipmaster-cli/tests/json_snapshots.rs`, `orq_status_v1_matches_its_golden_file`: `fixtures/json-v1/shipmaster-status.json` gains `"message": null,` in each of its 5 entries, on a line of its own between `"listed"` and `"phase"`. Its one answer is a `hold`. Only the golden file changes. Fails at RED.

### Locked cases the change could affect

None changes. Run on top of item 145, the whole workspace: the golden case of criterion 13 is the only one whose file had to change. The ones nearest to the change:

- `an_empty_queue_is_an_orq_status_document` (`crates/shipmaster-app/tests/documents.rs`): it has no entry, and `status_document` keeps its two arguments.
- The schema tables of `crates/shipmaster-cli/tests/status.rs`: they ask for the keys they name, and allow a new one.
- `status_closed.rs` and `unlisted_support.rs`: they read the entry keys by name.
- `repeated_text_and_json_keep_every_path_unchanged_and_never_fetch` (`status.rs`): the new step writes nothing.
- `crates/shipmaster-arch/tests/app_surface.rs`: no public item of the app names an adapter type. The call of `mask` is inside a function.

| Boundary | Cases |
|---|---|
| Rules 1 and 2 | 1, 2, 3 |
| Rules 3, 4 and 5 | 8, 6, 5 |
| Rules 6, 7 and 8 | 4, 7, 8 |
| Item lock held, free, spent, unreadable; run lock only | 2, 4, 5, 7, 8 |
| Lock taken before, at and after the message | 5, 6 |
| Rows after the one answered: none, `interrupted` ends, others | 4, 5, 8 |
| Done by a merge, a closing, a branch | 7 |
| With a note, with none | 4, 6, 7, 8, 10 |
| What cannot be read | 2, 5, 9, 12 |
| The note in JSON | 11 |

## Limits and open points for later items (not tested here)

- L1: a session started by a program from before item 145 leaves no trace of its answer. Such an old `retry` reads `not_delivered`, or `done` once the item is merged. A `retry` with a note is different: a `shipmaster queue` from before item 145 skips its version 2 line and does not start the item. So it reads `queued`, with the entry `can_start`, for as long as that queue runs (fact 12). For both, restart a running `shipmaster queue` after the upgrade.
- L2: `queued` does not promise a start. The queue may be stopped, the item may not be in Now, or a branch with no worktree may hold it (fact 2). A run refused before it takes the item lock does not spend the answer, and that queue process does not try again. The entry's `state` and `reason` say what status knows.
- L3: the journal is read before the lock (fact 10). When a session ends between the two reads, one read can say `done` with `interrupted`. The next read is right.
- L4: after a run was stopped or killed during its session, `done` with `interrupted` can go back to `working`, since item 145 gives the message again. It does so by itself only when a new `shipmaster queue` can start a session for the item; the queue that started the killed run does not start the item again. Until then the message stays `done` with `interrupted`, and the entry says `can_start` and is not in pending. The new queue's run refuses in three cases, and its log says which: changes in the worktree (item 145, L12), commits that shipmaster did not judge, and an agent of the killed run that is still alive. When the work left needs no session, as when the killed session had closed its lock, the run goes on at the pull request. The message then stays `interrupted`, unless that run starts a fix session, which gets it (item 145). Once the entry is `done`, as after `shipmaster close`, the message stays `interrupted` and the queue gives it to no session. After three such sessions in a row the entry is `two_interrupts`, in pending, and waits for a person (fact 12). Once the new run holds the item and until it closes the old attempt, the old one reads `working`. When only the agent's process dies, the end is `failed` and the message is used (L14).
- L5: a plain `retry` is `done` in the merge wait. When that run then ends with no merge, it becomes `not_delivered`.
- L6: a run that goes on without the message, for example because it could not read the answers file, reads `queued` until it starts a session.
- L7: the `answer` key of a start row is in the project folder, so a session that can write there can make a message look `done`. It only changes what is shown. No run acts on this state.
- L8: a session may run `shipmaster status` (fact 7), and then sees the masked note of any item in that file. No session is given the path of the queue file.
- L9: rule 6 follows `pending_current_answer`. An item that adds a choice (146, 147) says there when that choice is spent; until it does, such a message would read `queued` after a run that left no row.
- L10: `not_delivered` is not final. A `shipmaster run` typed by hand with `--queue` still carries a message that is in time (item 145), so it can go to `queued` and then `working`.
- L11: a run can close the open attempt that was answered, refuse before its own session, and leave the `interrupted` end as the last row. Case 8 pins `not_delivered` there, since the entry is `two_interrupts` again and the queue gives the message to no session by itself (run by the gate, with a changed worktree). A run by hand with `--queue` still carries it (item 145, step 1 of its rule and case 17); while that run holds the item, the state is `queued` again.
- L12: `mask` hides ordinary words too, such as the one after `author:`, and it misses a secret that looks like plain text.
- L13: `working` starts with the attempt's start row, which is written before the session waits for a session slot. So the agent may not run yet. The document's `limits.sessions` shows when every slot is in use.
- L14: `done` with `failed` also covers an attempt whose agent never started: it could not start, or a repair RED stopped before its session. The message was then used up and no agent read it (item 145, decision f). It covers an agent that died alone too, by a crash or a signal, while its run went on: the message is used, and the entry is back in pending.
- L15: when a run read the answers just before a second message for the same row was written, its session names the first one. The second then reads `not_delivered`, though item 145 gives it to the next session if that run is stopped or killed during its session. Then it goes to `working`.

## Expected size

13 cases: 12 new, 1 of them a control (12), and 1 changed in place. The cap is 24.

Product lines, measured: 250 added (core 200, app 50), 72 of them the stubs. The spec is 1 more. The limit is 694 added. Tests: 910 lines, and 5 in the golden file.

## For the desktop app

> `shipmaster-status` (still version 1): each entry gains `message`.
>
> - `message` is `null`, or `{"at","attempt","choice","id","note","phase","result","state","to"}`: the last message of that item, whether or not it is still pending. Read a missing key as `null`. Join it with `shipmaster-pending` by `project` and `item`, not by `id`: the entry gets a new `id` after a session.
> - `at` is the `answer.at` that `shipmaster answer --json` gave. Use it to know that this is the message you sent.
> - `queued`: no session has it yet. Show the entry's own `state` and `reason` beside it, and say so when the queue is not running: it does not promise a start. A queue started by a version without notes (before item 145) never gives a message with a note: if one stays `queued` with the entry `can_start` while a queue runs, say to restart that queue.
> - `working`: the attempt of `phase` and `attempt` carries it. It may still wait for a session slot.
> - `done`: that attempt ended, with `result`. `ok` speaks of that attempt only, not of the item. After `failed`, the agent may have died or never have started: show the pending entry's `refusal`, and offer to send the message again while the entry is pending. `interrupted` means that the run was stopped or killed during the session; the next bullet says what to show.
> - `done` with `interrupted`, by the item's entry:
>   - It is in pending (for example `two_interrupts`): offer to send the message again.
>   - Its `state` is `done`: show the message as ended. The queue gives it to no session.
>   - Its `state` is `can_start`: the message is kept, so do not offer to send it again. Say to start a new `shipmaster queue`; when the item still needs a session, that session gets the message, and it goes back to `working`. When the work was already committed and only the pull request is left, it can stay `interrupted`. The queue that started the killed run does not start the item again: it must end or be stopped first, and until then `shipmaster start` only says that a queue already runs. If the new queue does not bring the message back to `working`, say to read the refusal at the end of the item's log (`<file>.orq/logs/<project>-<item>.log`) and follow its `Next:` line. The usual causes are changes in the item's folder, commits that shipmaster did not judge, and an agent of the killed run that is still alive.
>   - Any other `state`: show it with its `reason`, and offer nothing.
> - In a `done` message, `result`, `phase` and `attempt` are `null` when a plain `retry` needed no session.
> - `not_delivered`: no session got it, and the queue gives it to none by itself. A `shipmaster run` typed by hand can still deliver it. Offer to send it again when the entry is still in pending, and show that entry's `refusal`.
> - A message stays until the next one. Show it as open only while it is `queued` or `working`.
> - `note` is masked: a part that looks like a secret reads `[masked]`, and the session got the whole text. It can be longer than 8,192 bytes.
> - Right after the upgrade, an old `retry` can read `not_delivered`. Do not alert on a message whose `at` is older than the upgrade.
> - `choice`, `to` and `state` can gain values: ignore a message with one you do not know.
> - The key `answer` of the entry does not change.
