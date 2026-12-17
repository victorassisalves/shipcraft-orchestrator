# Item 146: A person judges a reported test from the queue

Lane: behavior
Area: app, pending, queue, report, run
Branch: item/146-judge-a-reported-test-2

This is a new behavior, with no line that names a release it fixes. The RED runs `shipcraft red` without `--fix`.

What changes:
- When a GREEN reported a wrong test and shipmaster stopped, a person can answer the entry: `shipmaster answer <file> <id> test_wrong` or `test_right`, each with an optional note.
- `test_wrong`: the queue starts the item. Shipmaster sets the GREEN's work aside, a new RED session repairs the test, the work comes back, and a new GREEN goes on.
- `test_right`: the queue starts the item. A new GREEN goes on with the same locked test, on top of the last GREEN's work, and is told that a person decided the test is right.
- The repair RED gets the item, the test, the report and the person's note. Shipmaster gives it no log and no GREEN code.

Order and release: after items 141, 145, 149 and 150. It needs nothing of item 150, but the gate ran on top of it: a verdict is used at the item's first session, so the fix rounds of item 150 never see one. Not at the same time as item 147, which changes the same files. No mechanical pre-item is needed.

Status: draft by Claude, 2026-12-16. The pre-RED gate ran on 0.49.0 with prototypes of items 145, 149 and 150 under it. On 2026-12-17 its cases and its GREEN ran again in a scratch clone of main at 290a0b8, which has these items as merged: 20 cases failed at RED and the controls 2, 15 and 22 passed; at GREEN the whole workspace passed (1,768 tests), and no older case changed at either commit. "Measured" below means run with 0.48.0 in scratch projects with real git and fake agents, but for facts 14 and 15, run with the prototype.
- choice 1: the permission comes only from the answers file of the run's own `--queue` (item 145). No journal row and no file of the project lets a run judge a test. The line of a verdict also says which report it is for: a SHA-256 of the report's test and reason, its attempt and `R`. A run whose kept report is another one refuses, since any session of the project can write that file and the journal. In a run, a journal row can only stop something: an answer already used, or a test already judged right.
- choice 2: a verdict is offered only where a run can use it: the item's own worktree, at the commit the reporting GREEN started from, with the report kept. Where a GREEN committed before it reported, the repair stays by hand.
- choice 3: a repair RED that stopped with a session gives the same choice again. It may have stopped because it found the test right.
- choice 4: with `test_right` the last GREEN's work stays in the tree. There is no stash, so no crash can lose it. It is also the state after a repair today.
- choice 5: a verdict touches only a stash whose entry in `git stash list` has exactly shipmaster's own subject, also when the journal names the stash: a session can write the journal, and the id in it could be a person's own stash. When the facts do not say which changes are whose, the run refuses and changes nothing.
- choice 6: the repair shipmaster starts by itself stays at one for each RED. A person can answer `test_wrong` again for each new report.
- choice 7: after a `test_right`, shipmaster starts no repair by itself until the item has a new RED, whatever test the next report names.
- choice 8: `action`, `answers`, `command` and `held` of the entry do not change. The app reads `accepts` (item 145).
- choice 9: an offered entry whose reason is `refused` or `failed` also gets `wrong_test` and the report's path. Today both are `null` there (fact 3), and the person is asked to read that report.
- choice 10: `shipmaster report` counts the time a reported test waited for a person's `test_wrong`. Today it hides every wait that ends at a repair RED, because that RED always started in the same run (item 054).

Open decisions for Victor (the recommended answer is what this file does):
- (a) choice 4: the last GREEN's work stays in the tree for the new GREEN, against a stash and a clean start. Recommended: keep it. A clean start loses paid work, and a person can still ask for one in the note.
- (b) choice 7: `test_right` turns off the automatic repair until a new RED, for any test. Recommended: yes, so shipmaster never changes by itself a test a person just judged right. The other way, only for the same test, depends on two reports writing its name in the same way.
- (c) choice 6: no cap on a person's `test_wrong`, and the note also goes to the RED. Recommended: yes, with a warning in the app not to paste the GREEN's code.
- (d) choice 2: no verdict when the GREEN committed before it reported. Recommended: yes. The RED would see that code, and shipmaster never rewrites a branch.
- (e) choice 5: a stop with changes after a repair RED is refused, and a person cleans the tree. Recommended: yes. The changes may be a half-made test or code, and shipmaster cannot tell.
- (f) the report staged by the last GREEN: one new method of the stash port takes it out of the index before the new GREEN. Recommended: yes, since the GREEN could otherwise commit the report. The other way is a line in the prompt, which a session can miss.
- (g) choice 9: fill two keys that are `null` today, against `next` alone. Recommended: fill them. No key is added.

Sources: items 013, 037, 038, 039, 043, 053, 054, 069, 082, 138, 141, 145 and 149; ADR-001, ADR-012 and ADR-014; `docs/specs/spec-04-cli.md` and `docs/specs/spec-05-queue-and-limits.md`.

## Discovery card

- Problem:
  - Shipmaster repairs one wrong test for each RED. At the next report it stops, and the entry takes only `hold`. Items 137 and 138 needed two repairs by hand.
  - When the reported test is right there is no way on but to finish the GREEN by hand.
- Success signal:
  - From a stop after a second report, one `shipmaster answer` and a running `shipmaster queue` take the item to a new GREEN, with no git command from the person.
  - No prompt of a repair RED holds the GREEN's code or a path to its log.
  - With no verdict, every run, entry and exit code is that of before, but for `next`, `accepts` and the two keys of choice 9 on an offered entry.
- Out of this item:
  - a verdict on a GREEN that committed, in the old layout, or with no worktree;
  - a repair that renames or drops a case (`shipcraft red --replace`);
  - a change of a test after the lock closed;
  - the read-only product manager (item 148). `accepts[].to` is `agent` here.
- Process:
  - The names of items 145, 149 and 150 in this file are those of main at 290a0b8, where the new cases ran again (Status).
  - RED stubs: the types and functions of Frozen interface. `PendingChoice::parse` does not know the two words yet, `with_verdict` gives the facts back, `judged_report` gives an empty text (`with_judged` and `judged` are complete), `judge_checkouts` gives an empty list, `with_judge` gives the view back, `judged_right` gives `false`, and `pending_answered_text` gives an empty text for a verdict.
  - The GREEN makes one commit and stops above 1,000 added product lines (Expected size).

## Measured for this item

`R` is the commit the reporting GREEN started from. All the stops below are in the item's own worktree.

1. What each stop leaves, and what main does with it:

| The stop | Last row | HEAD | Tree | Stash | The entry today | `run` today |
|---|---|---|---|---|---|---|
| a second report, after shipmaster's repair | GREEN `wrong_test` | `R` | the GREEN's work | none | `judge_test`, `["hold"]` | refuses: the tree has changes |
| a first report, and `git stash push` failed | GREEN `wrong_test` | `R` | the GREEN's work | none | the same | the same |
| a first report, killed after the push and before the row | GREEN `wrong_test` | `R` | clean | one | the same | refuses: no redo commit followed |
| the repair RED changed nothing, exit 0 | repair RED `refused` | `R` | clean | one, in the row | `rerun`, `["retry", "hold"]` | refuses: no redo commit followed |
| the same, exit 3 | repair RED `failed` | `R` | clean | one, in the row | the same | not run; the same rule |
| `shipcraft red --redo` refused the repair | repair RED `refused` | `R` | the RED's changes | one, in the row | the same | refuses: the tree has changes |
| something was left after the push, so no session started | repair RED `failed` | `R` | changes | one, in the row | the same | item 039 resumes it once the tree is clean |
| the repair was committed and the restore failed | repair RED `refused` | after `R` | a conflict | one, in the row | the same | not run; it goes by item 039 |
| the GREEN committed, then reported | GREEN `wrong_test` | after `R` | clean | none | `judge_test`, `["hold"]` | item 141, fact 3 |

2. After a refused repair RED, a plain `retry` is taken, the queue starts the item, and the run refuses. No session starts and no row is written.
3. In those `refused` and `failed` entries `wrong_test` and `evidence.wrong_test_report` are `null`. The report is kept, and only the text of the last refusal names it.
4. A run stopped or killed during a repair RED, with changes in the tree: each new `shipmaster queue` starts the item again and the run refuses again. The state is "can start", so `shipmaster pending` does not list the item. With a clean tree, the next run repeats the repair (item 039).
5. A run stopped or killed during a GREEN, with work in the tree: the next run refuses, because the tree has changes. After three of them in a row the entry is `two_interrupts`.
6. A GREEN can stage its report before shipmaster moves it. After a second report the index then holds `AD orq-wrong-test.json`. `stash_push_unstaging` unstages that name by itself (read in the code, item 042), so no path has to be given to it. With that entry left in the index, a session's `git add <one file>` and `git commit` put the report in the commit and leave the tree with ` D orq-wrong-test.json`. After `git reset -q -- ':(top,icase,literal)orq-wrong-test.json'` the same commit holds only the work.
7. A dropped stash comes back with `git stash store -m '<subject>' <id>`, with the same id and the same subject, also when run in the worktree.
8. A line by hand in the answers file: a `retry` for a wrong-test entry is shown and starts nothing. A line with `test_wrong`, version 1 or 2, is skipped by main, and the item waits as if it had no answer.
9. For a wrong-test entry, `pending` and `answer` call neither `gh` nor `shipcraft`. For a refused repair RED, `pending` makes the one `shipcraft report --json` of item 138, and `answer` makes no call. `pending` takes 0.19 s; the three git reads this item adds for an entry take 0.03 s.
10. The stash list belongs to the repository, so each worktree sees the entries of every item. The subject names the item and the GREEN's attempt.
11. Read in the code: `pending_repair` gives nothing once a later GREEN started. It gives the test's name only when the `wrong_test` row holds one.
12. `shipmaster report`, on two journals with a second `wrong_test` end and the next session ten hours later: with a GREEN next, the wait is listed and `reruns` is 1; with a repair RED next, the ten hours are missing and `reruns` is 0.
13. With the open lock committed at `R`, and its file closed or deleted only in the working tree, `shipcraft status` (2.99.0) says `open locks: none`. With the changes left out, `resume_at` then answers `Pr` and not `Green` (read in the code). `git restore --source=HEAD --staged --worktree -- <lock>` puts the file back in both cases, also when the deletion is staged.
14. When only the agent's process dies, its run goes on, the end is `failed` and the answer with its note is used (item 145). Run for both verdicts:
   - the GREEN of a `test_right`, dead with work in the tree: a `failed` GREEN entry, which takes `retry` and no verdict. With that work in the tree, `retry --note` is refused (`answer_checkout_dirty`) and the run of a plain `retry` refuses too. Once a person set the work aside, `retry` starts a GREEN without that work and without the decision, which the person has to say again in the note;
   - the repair RED of a `test_wrong`, ended by a signal: its end row has no exit code, so it reads as a RED with no session (item 039). The entry takes `retry` and no verdict, and `retry --note` goes on with that repair from its stash, with the new note.
15. Run with the prototype before choice 1 named the report: after a second report and an answer, `green-2.json` was rewritten to name another test. Both verdicts ran with that other test, also when the journal's row was rewritten with it. With the rule of choice 1 the four runs refuse and start no session. In the same way, a person's stash whose id was put in the repair RED's row was restored for the GREEN and dropped; with choice 5 it stays.

## Behavior

Words used below:
- The report is the last GREEN end row `wrong_test` of the item, as `pending_repair` finds it. `<k>` is that GREEN's attempt, and `R` is the `red_commit` that `pending_repair` gives.
- "Kept" means: `WrongTestStore::kept_report` finds the report of attempt `<k>` in the project's git common dir, and `WrongTestFiles::read_kept` reads it. The path in the journal row does not count.
- A verdict is an answer `test_wrong` or `test_right`.
- "The report that was judged" is the one `shipmaster answer` read when it took the verdict. The verdict keeps `judged_report` of it, and the kept report is still that one when `judged_report` gives the same text for the `<k>`, `R` and report that the run reads.
- "Killed", of an attempt, a session, a GREEN or a RED, means here that its run was stopped or killed during the session: the attempt has no end row, or an `interrupted` one. An attempt whose agent alone died ended `failed`, and is not "killed" (fact 14).
- `<subject>` is `On <branch>: shipmaster: item <id> green <k> set aside for a wrong-test repair`, today's.

### When a verdict is offered

All of these hold:
- the entry's item has its own worktree, an item file, and no `merged` object (item 138);
- the last row of the item is the report, or the end row, `refused` or `failed`, of a repair RED that came after it, with a session (`PendingRepair::repair_had_session`) and no `red_commit`;
- `pending_repair` gives `R`;
- the branch read in the worktree is the one `shipmaster run` makes from the item file's name, and its HEAD is `R`;
- the report is kept, and when the report's row names a test, the kept report names the same one, so that a person never judges another test than the one shown.

Uncommitted changes do not matter here. A held entry is offered too, and stays held on one line of text.

An offered entry:
- `accepts` is `test_wrong` then `test_right`, each with an optional note, and nothing else;
- `next` is the text of Frozen interface;
- when its reason is `refused` or `failed`, `wrong_test` is the name `pending_repair` gives, or `null`, and the report's path is the kept one. The text view shows both on its usual lines;
- every other field is that of before.

`shipmaster pending` makes the read for each entry of `judge_checkouts`, after those of items 138 and 141. `shipmaster answer` makes it only for the entry it answers, whatever the choice. The read is the branch, the head and the kept report: git and files only. One that fails leaves the entry as it is and prints nothing. The queue's notices do not make it.

### `shipmaster answer`

The order is item 145's. A verdict is taken when `accepts` lists it. `retry` and `hold` are taken as today, also on an offered entry. But `retry --note` on an offered entry is refused, since that retry starts no session (fact 2). A verdict is taken with changes in the worktree, with a note or without: item 145's check of the worktree, and the second read of the entry after it, are only for `retry --note`. The verdict is for the report that this read found (choice 1). `retry` and `hold` name no report.

### The queue

- A verdict lets the queue start the item once, as a `retry` does, and also when the last row is a `wrong_test` end. A `retry` still does not pass a `wrong_test` end.
- An item lock taken at or after a verdict spends it, as for a `retry` (`pending_current_answer`).
- The lists, the areas, the limits, the old layout and a branch with no worktree hold it as before.

### `shipmaster run`

The verdict is the answer the run carries (item 145). It is looked at after the facts of the branch are read and before `resume_at`, the resume guard and item 038's report checks.

1. Item 145 finds the answer after it leaves out the killed attempts that already carried it. `pending_repair` is asked on those same rows: it must give `R`, HEAD must be `R`, and the report must be kept. Otherwise no session of this run gets the answer or its note, and today's rules decide. The run then prints the "not used" line, but not when a session that names this answer already started and HEAD is not `R`: the verdict was used, and its commit is on the branch. An item whose branch is gone starts over with a RED: the verdict is not used there either, and the line is printed before that RED.
   When these hold and the kept report is not the report that was judged, or the answer names none, the run refuses with the text of Frozen interface: no session starts, no row is written but today's `interrupted` ones, and no stash is read. It does not go on without the answer, because today's resume of a killed repair RED (item 039) would then give the changed report to a RED. This holds also after a killed session that carried the answer.
2. `resume_at` is asked with the tree's changes left out. Only `Green` with the report's lock goes on. A refusal is printed as it is. `Green` with another lock is the guard's refusal of today. Any other answer is refusal (5): the changes in the tree closed or deleted the lock file (fact 13). None of these starts a session or writes a row but today's `interrupted` ones.
3. If a killed GREEN already carried this same `test_right`, the tree stays as it is, no stash is read, and the run goes to step 5. A report that it left at the top of the checkout meets today's refusal (`orq-wrong-test.json is already at the top of …`), after the `green started` line and before any start row.
4. The table below decides about the GREEN's work. A "refuse" starts no session and writes no row but today's `interrupted` ones.
5. `test_wrong`: item 037's steps 3 to 10 from the kept report (the start row with the stash, the RED, the redo, the commit, the restore), then a new GREEN. `test_right`: a new GREEN at `R`.

The "not used" line and the refusals of steps 1, 2 and 4 come before the item's title line (`item <id>: <title>`). A push, a restore or an `unstage_report` that fails comes after the `resuming` line.

"The row" is the last start row of a repair RED after the report, in the whole journal: a killed attempt counts here. "Entries" are those of `git stash list` whose subject is exactly `<subject>`.

| The row | Tree | Stash | `test_wrong` | `test_right` |
|---|---|---|---|---|
| names a stash | clean | that stash is listed, with `<subject>` | use it | restore it |
| names a stash | clean | it is listed, only with another subject | refuse (6) | refuse (6) |
| names a stash | clean | it is not listed | refuse (3) | refuse (3) |
| names a stash, or `null` | changes | any | refuse (4) | refuse (4) |
| none, or names `null` | clean | no entry | nothing saved | go on |
| none, or names `null` | clean | one entry | use it | restore it |
| none, or names `null` | clean | two or more entries | refuse (2) | refuse (2) |
| none | changes | no entry | push, then use it | keep the tree |
| none | changes | one or more entries | refuse (1) | refuse (1) |

- The push is `stash_push_unstaging` with today's message and no path (fact 6). When it fails, the refusal is today's.
- Before each GREEN of a `test_right`, whatever the table said and in step 3 too, `unstage_report` takes the report out of the index, so that the new GREEN cannot commit it (fact 6). When it fails, the run refuses as for any git command that failed before a session. Nothing else in the index changes.
- After a restore that fails for `test_right`, the run refuses with the text of Frozen interface, and starts no session.
- The stop rules of the repair (item 037) and of the GREEN hold as they are. So the repair RED starts only on a clean tree, and its commit holds only tests and the lock.
- The run names its phase as today: `resuming item <id> at repair on <branch>` for `test_wrong`, `at green` for `test_right`. For `test_wrong` the push comes next, if the table asks for one, and then the `set aside:` line, with the stash or with `nothing to stash`. For `test_right` the restore comes next, if any, and its `restored:` line.
- The line of the answer (Frozen interface) stands where item 145 puts its own: right before the session, after its `started` line and its pack line. So it comes after `set aside:` for the repair RED, and after `restored:` for the GREEN. The GREEN that follows a repair prints none.

### After the verdict

- A GREEN that reports again keeps its report and writes its `wrong_test` row first, as today. Then the first rule that fits decides:
  1. it also committed: today's refusal;
  2. `judged_right` is true: the new refusal, and no repair starts;
  3. a repair already ran since the RED: today's refusal;
  4. otherwise today's automatic repair.
- So after a `test_right` and then a `test_wrong`, or the two in the other order, a new report meets rule 2. After a `test_wrong` alone it meets rule 3. A new RED that is no repair starts both counts again.
- Each such stop gives a new entry with a new id, which takes a verdict when the rules above hold.

### `shipmaster report`

A `wrong_test` end followed by a repair RED whose start row names an answer (`AttemptStart::answer`) is a wait like any other stop. It ends at that start, as a rerun. With no answer in that row the wait stays hidden, as today. When the repair RED was killed and started again, the first of the two starts counts. `hand repairs` and `repairs` are counted as today.

### Docs (the GREEN's edits)

- `docs/specs/spec-04-cli.md`: the `shipmaster pending` and `shipmaster answer` bullets: the two answers, when they are offered, what the RED gets, and that a verdict holds only for the report it names. For a right test, the sentence of item 141 ("no command is given") becomes: answer `test_right`, and where it is not offered, the way by hand. Two sentences of item 145 gain the two answers: "`<choice>` is `retry` or `hold`" and "Only a `retry` takes a note".
- `docs/specs/spec-04-cli.md`, the `shipmaster report` bullet: the wait for a person's `test_wrong` counts, and shipmaster's own repair starts none.
- `docs/specs/spec-05-queue-and-limits.md`: "never after a `wrong test` end" gains "only a verdict (item 146) does that", and criterion 9 gains "with no answer that passes it".

## Frozen interface

```rust
// shipmaster_core
// PendingChoice gains: TestWrong ("test_wrong"), TestRight ("test_right").
// `parse` and `name` know both. `answer_choices()` never gives them.
impl ItemFacts {
    /// As `with_retry`, and a `wrong_test` end does not hold the item.
    pub fn with_verdict(self, at: Timestamp) -> Self;
}
/// What was read in the worktree of one entry that may take a verdict.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JudgeRead { /* private */ }
impl JudgeRead {
    /// `kept`: the report of the reporting GREEN and where it is kept, when it can be read.
    pub fn new(branch: &str, head: Sha, kept: Option<(&Path, &WrongTestReport)>) -> JudgeRead;
}
/// What a verdict judges: the SHA-256, as 64 lowercase hex digits, of the UTF-8 text
/// `<green>\n<red>\n<test>\n<reason>`, with the 40 digits of `red`, and the test and the reason
/// as `WrongTestReport` gives them.
pub fn judged_report(green: u32, red: Sha, report: &WrongTestReport) -> String;
impl PendingAnswer {
    /// The same answer, for the report `judged_report` gave `judged` for.
    pub fn with_judged(self, judged: Option<&str>) -> PendingAnswer;
    /// `None` for `retry` and `hold`.
    pub fn judged(&self) -> Option<&str>;
}
impl PendingView {
    /// The id, the item's worktree and the reporting GREEN's attempt, for each entry whose rows
    /// allow a verdict, in the order of the entries.
    pub fn judge_checkouts(&self, status: &StatusView) -> Vec<(String, PathBuf, u32)>;
    /// The entry accepts both verdicts when every rule of "When a verdict is offered" holds;
    /// else the view is unchanged.
    pub fn with_judge(self, status: &StatusView, id: &str, read: &JudgeRead) -> PendingView;
}
pub trait VcsStash {
    // every method of today, and:
    /// The index entry of a report that was moved away, in any ASCII case, goes back to HEAD's.
    /// No file changes. The default does nothing.
    fn unstage_report(&self) -> Result<(), ToolError> { Ok(()) }
}
/// A GREEN that carried `test_right` started after the item's last RED start that is no repair
/// (after the first row, when there is none).
pub fn judged_right(rows: &[JournalRow], item: &str) -> bool;
```

`ItemStatus::facts` calls `with_verdict` with the time of a verdict that holds. The wiring of the run needs no new port, only the method above: `FixPorts::with_answers` (item 145) and `with_repairs` give all it reads.

`pending_carried_answer` (item 145) keeps its signature and its steps. In step 2 a verdict is the carried answer, as a `retry` is; only a `hold` gives none. Step 3 holds for a killed attempt that names a verdict. Read back from a start row, the two choices are known.

The two words are new values of the places that name an answer: `answer.choice` in `shipmaster-pending` and `shipmaster-answer`, `answer` in `shipmaster-status`, and `; answered <choice>` in the text views.

JSON: no key is added. In an offered entry of `shipmaster-pending`, `accepts` is:

`[{"choice":"test_wrong","note":"optional","to":"agent"},{"choice":"test_right","note":"optional","to":"agent"}]`

The `answer` key of a start row, the note block and the way a session gets them are item 145's. The answers line too, with one new key for a verdict: `"judged"`, the text of `judged_report`. A verdict always writes a version 2 line, with `"note":null` when it has no note. A `retry` or a `hold` writes the line of item 145, without `judged`. A verdict's line whose `judged` is missing or no string is read as a verdict that names no report, so a run refuses it. The digest covers the test and the reason as a session can get them, not the bytes of the file: a change of other keys, of white space around the two, or of the part of a reason past 32,768 bytes reaches no session.

`<green>` is decimal, and no line end follows the reason. For attempt 1, forty `a` as `red`, the test `demo::says_four` and the reason `The item says 4.`, `judged_report` is `ef0a02d292132c107bf5dd96b8417e57a412aea4130406dcaf784e864bf88b02`.

`pending_answer` and `pending_answer_with_note` (item 145) keep their signatures and give the verdict with its `judged`.

The tests may call anything that main exports. Of item 145, that is:

- `pending_answer(view, id, choice, at)` and `pending_answer_with_note(view, id, choice, at, &note)`, both `Result<PendingAnswer, Refusal>`; `pending_answered_text(&answer)`; `pending_carried_answer(answers, project, item, rows)`;
- `PendingNote::new`, `text` and `block`; `PendingAnswer::with_note` and `note`; `PendingEntry::accepts`, with `PendingAccept::choice` and `note`, and `PendingNoteRule::name`;
- `AnswerRef::new(at, choice, note)`, where `note` is a `bool`; `AttemptStart::with_answer` and `answer`; `SessionRequest::input`;
- `FixPorts::with_answers(store, project)`, with a fake `PendingAnswerStore`, and `FixPorts::with_repairs(files, store, stash, redo)`, for `run_with_fixes`; `StatusPorts::with_answers(answers)`, for `gather_project`.

In `shipmaster_app::read`, `answer` and `answer_with_note` keep their signatures. The cases of the command line run the built program.

The texts. `<test>` in `next` and in the refusal is cleaned as today, and in the decision block it is the kept report's. `<file>`, `<id>` and `<folder>` go through `pending_shell_quote`; `<folder>` is the item's worktree, cleaned as item 141 does. `<s>` is a full stash id. `<n>` is a count, and `<path>` is where the report is kept.

- `next`: `decide whether test <test> is wrong; the report says why the GREEN thinks so; then run shipmaster answer <file> <id> test_wrong, and a new RED session repairs the test, or shipmaster answer <file> <id> test_right, and a new GREEN session keeps it; both take a note with --note; the repair by hand that AGENTS.md describes also works`. With no name in the row, `the reported test` stands in place of `test <test>`.
- The decision block, in the input of the GREEN that carries `test_right`, before the note block if there is one:

```text
----- a decision from the person who runs shipmaster -----
The person read the report of green attempt <k> and decided that this locked test is right:
> <test>
Make it pass as it is, from the item file. The working tree may hold that session's work: check it before you build on it. Do not report this test again for the same reason.
----- end of the decision -----
```

- The decision block ends with a newline, as the note block does. With a note, the input is the decision block, one empty line (one more `\n`), and the note block. Without one, it is the decision block alone.
- The line of the run, for both verdicts. `<n>` is the size of the note's text in bytes:
  - with a note: `shipmaster: the answer <choice> goes to this <red|green> session, with a note of <n> bytes`
  - without one: `shipmaster: the answer <choice> goes to this <red|green> session`. A plain `retry` still prints nothing.

- `test_wrong` adds no block of its own. The RED gets today's repair prompt, or today's repair pack with `--pack`, and the note block if there is a note.
- Answered: `shipmaster: answered <id> with test_wrong; shipmaster queue starts the item once: a new RED session repairs the test, then a new GREEN session goes on`
- Answered: `shipmaster: answered <id> with test_right; shipmaster queue starts the item once: a new GREEN session goes on with the test as it is`. After both, item 145's text about the note.
- The "not used" line: `shipmaster: the answer <choice> is not used: <branch> is not at <R>, or its report is not kept; this run goes on without it`. When `pending_repair` gives no `R`, `the commit of its report` stands in place of `<R>`.

Refusals of `answer`, exit 1, nothing written:

- `answer_choice_not_taken` for a verdict, with the args of today: `<id> takes no answer <choice>` / Why: `shipmaster pending <file> --json lists in accepts what an entry takes, and this one does not list <choice> now` / Next: today's. `<file>` and `<id>` stand here as in today's refusal. For `retry` and `hold` the text is today's.
- `answer_note_not_taken` for `retry --note` on an offered entry, args `id`, `choice`: `<id> takes no note with the answer retry` / Why: `the item stopped in a wrong-test repair, and a retry does not go on with it, so no session would read the note` / Next: `give the note with the answer test_wrong or test_right`

Refusals of `run`, exit 1:

- The kept report is not the one that was judged (step 1). What: `the answer <choice> is not for the report now in <path>` / Why: `the report is not as shipmaster answer read it, so no session gets it or the answer` / Next: `read <path> and find out what changed it; then answer again if shipmaster pending lists the item, or finish the item by hand on <branch> as AGENTS.md says`
- The "refuse" rows. What: `the GREEN's work of item <id> cannot be set aside`, for `test_right` too. Why, by the number in the table:
  - (1) `<folder> has changes and git stash list already has "<subject>"`
  - (2) `git stash list has <n> entries "<subject>"`
  - (3) `stash <s> is no longer in git stash list`
  - (4) `<folder> has changes after a repair RED, and they may be the RED's`
  - (6) `the journal names stash <s>, and git stash list has it with another subject than "<subject>"`
- Refusal (5), of step 2, has its own What: `lock <lock> is not open in <folder>` / Why: `the last commit of <branch> holds it open, and changes in the working tree closed or deleted it; shipmaster goes on with a reported test only while its lock is open` / Next: `put the file back as that commit has it, with git -C <folder> restore --source=HEAD --staged --worktree -- <lock>; then run shipmaster run again with the same flags, which uses the same answer, or answer again if shipmaster pending lists the item`. `<lock>` is the lock file that `Pr` names, or else the one of the report's rows; in the command it goes through `pending_shell_quote`.
- Next, for (1), (2) and (4): `look at git -C <folder> status and git stash list, keep what is yours, and leave a clean tree and at most one such entry; then run shipmaster run again with the same flags, which uses the same answer, or answer again if shipmaster pending lists the item`
- Next, for (3): `while git still has that commit, git -C <folder> stash store -m '<subject>' <s> puts the entry back; then run shipmaster run again with the same flags, which uses the same answer; otherwise finish the item by hand on <branch> as AGENTS.md says`
- Next, for (6): `shipmaster did not make that entry, so leave it as it is; finish the item by hand on <branch> as AGENTS.md says`
- A restore that fails for `test_right`. What and Why: today's (`shipmaster could not restore stash <s>`). Next: `what the apply restored, if anything, is in <folder>; look at git -C <folder> status and git stash list, where git keeps "<subject>" after a failed apply; leave a clean tree, then run shipmaster run again with the same flags, which uses the same answer`
- A report after `test_right`. What: `the green session reported a wrong test after a person judged it right: <test>` / Why: `a person answered test_right since the last RED, so shipmaster starts no repair by itself` / Next: `read the report in <path>, then answer the item's new entry in shipmaster pending, or repair the test by hand as AGENTS.md says`. The GREEN's final message comes before it, as for today's refusal.

Unchanged: `resume_at`, `pending_repair`, `RepairPrompt`, the packs, `pending_view`, `pending_waits`, `with_repair`, the JSON keys, every exit code, any run that carries no verdict, but for rule 2 above, and `shipmaster report` on a journal with no verdict.

What the tests' repositories and fakes need:

- A stop after one report has these rows: `start` and `end` (`ok`) of the RED, `start` of the GREEN with `lock` and `red_commit`, and its `end` `wrong_test` with the test and the report. A stop after shipmaster's repair has four rows more: the repair RED's `start` with `"repair": {"stash": <id or null>}`, its `end` `ok`, and a second GREEN whose `red_commit` is the repair commit.
- The kept report is `orq/items/<id>/wrong-test/green-<k>.json` in the git common dir: one JSON object with `test` and `reason`. The fixture of item 141 writes none, so its entries are not offered.
- The fake `shipcraft` says in `status` that the lock is open when the lock file in its folder is. For `red --redo` it rewrites that file and prints the `RED redone at <lock>: …` line. A commit that closes the lock is made by a hook of the test's repository, or the case ends at today's refusal for a lock still open.
- A GREEN's report is the file that `orq-wrong-test.json` opens (items 037 and 043). Where the file system tells case apart, as on Linux, a file named `ORQ-WRONG-TEST.JSON` is no report, so a case uses another spelling only after it has seen that both names open the same file.
- The fake agents record their argv, their standard input and `git status --porcelain` at their start.

## Acceptance criteria (countable)

In `crates/shipmaster-core/tests/pending_judge.rs` (new), with views gathered through fakes as in `pending_merged.rs`:

1. `a_reported_test_takes_a_verdict`: five entries, each in its own worktree at `R`, with the report kept: a second report, at the commit of shipmaster's repair; a first report with no repair RED row; the first one held; a repair RED that ended `refused`; one that ended `failed` with an exit code. `judge_checkouts` gives them in order, each with the worktree and the reporting GREEN's attempt, which is not the repair RED's; beside them in the same view, a `refused` GREEN, a wrong test with no worktree and a merged `refused` repair RED are not listed. Then `accepts`, `next` with a quoted file, and, for the last two, the test and the report's path. Every other field is that of before; the held one stays held, on one line. One more row with no test name in the report's row: the other `next`. In each offered entry, `pending_answer` gives both verdicts with the `judged_report` of that attempt, its commit and the report, and `hold` with none. `judged_report` of one report is the text that Frozen interface gives, and another attempt, commit, test or reason gives another one. Fails at RED.
2. `what_a_run_cannot_use_is_not_offered`, one row each, all else as in case 1, and `with_judge` called with the id of the row: the old layout; no worktree; no item file; no `red_commit` in the GREEN's `start` and in the RED's `end`; a repair RED that ended `interrupted` twice (`two_interrupts`), that `failed` with no session, or that ended `refused` with a `red_commit`; a merged `refused` entry; a `refused` GREEN; another branch; another head (a GREEN that committed, a hand repair); a report not kept; a kept report on another test than the row's; an id the view does not have. The view equals the one before. Control: passes at RED.
3. `a_verdict_passes_a_wrong_test_end`: with views gathered with answers, and `plan_queue`. Either verdict starts, once, an item in Now with a worktree whose last row is a `wrong_test` end, a `refused` repair RED or a `failed` one, also when this process started it before the answer. Controls in the same table: no answer; a `retry` on the `wrong_test` end; a `hold` after the verdict; a verdict for an older row; a verdict with an item lock taken at its time or later; the old layout; an item in Next; an area that another running item holds. Fails at RED.

In `crates/shipmaster-core/tests/run_judge.rs` (new), with the fakes of `repair_resume.rs` and the answers of item 145. Unless it says otherwise, a case starts after a second report:

4. `test_wrong_sets_the_work_aside_first`: changes in the tree, no row, no entry. The calls in order: the kept report, the list, the push, the list, the start row with the new stash and the answer, the RED, the redo, the commit, the restore, the GREEN. The lines in order, with the answer's line right before the RED: with a note, and without. The GREEN's start row names no answer, and it has no such line. A push that fails: today's refusal (`git stash push failed during the wrong-test repair`), no session and no row. Fails at RED.
5. `test_wrong_with_nothing_saved`: a clean tree and no entry: no push, the start row with a `null` stash, `nothing to stash`, no restore. Fails at RED.
6. `test_wrong_finds_the_entry_a_crash_left`: after a first report, a clean tree and one entry with the subject, under a person's newer entry with another subject: no push; the start row names that entry, and it is the one restored. Fails at RED.
7. `test_wrong_after_a_repair_red_that_stopped`: after a `refused` one and after a `failed` one with a session: the stash of the row is used. With `null` in the row and no entry: nothing saved. With `null` and one entry: that entry. Fails at RED.
8. `the_repair_red_gets_no_green_code`: the RED's whole input, without a pack and with one, each with a note and without: it is the repair prompt, or the repair pack, of the kept report and, with a note, the note block. It holds no stash id, no log path, and no word of the GREEN's files or final message, which the fake makes unlike any other. Fails at RED.
9. `test_right_keeps_the_tree`: changes in the tree: no push, no restore, `unstage_report` before the GREEN's start row, one GREEN at `R`, the start row with the answer and the same lock and `red_commit`. Its input is the decision block alone, its prompt is the GREEN prompt, and the answer's line has no note. With a clean tree and no entry: the same. An `unstage_report` that fails: the refusal names `git reset`, no session and no row. Fails at RED.
10. `test_right_with_a_note`: the input, byte for byte: the decision block, one empty line, the note block; the answer's line with the note's bytes; with a pack and without. Fails at RED.
11. `test_right_restores_what_was_set_aside`: after a repair RED that ended `refused`, clean tree: the restore of the row's stash, then the GREEN. The same with one entry and no row, and with one entry and a row with `null`. A row with `null` and no entry: no restore, the GREEN. A restore that fails: the refusal, no session and no row. Fails at RED.
12. `a_state_shipmaster_cannot_tell_is_refused`, for both verdicts, one row each: no repair RED row, changes and one entry (1); a clean tree and two entries, with no row and with a `null` row (2); a row whose stash is not listed, clean tree (3); a row whose stash is listed, and changes (4); a row whose stash is not listed, and changes (4); a row with `null`, and changes (4); no row and no entry, with the lock file closed in the tree only, and with it deleted there (5); a row whose stash is listed only with a person's subject, alone and beside one entry with shipmaster's subject, clean tree (6). The exact refusal; no push, no restore, no session and no row. And an open lock that is not the one of the rows: the same refusal as the same run with no verdict. Fails at RED.
13. `after_test_right_no_repair_starts_by_itself`: the GREEN that carried `test_right` reports again: after a first report with no earlier repair, and after one repair. The new refusal, the report kept, the work in the tree, no push and no RED. Also when it names another test. Then `test_wrong`, its repair, and one more report: the new refusal again. A GREEN that carried `test_right`, reported and committed: today's refusal for that. Fails at RED.
14. `after_test_wrong_a_new_report_stops_as_today`: today's one-repair refusal, and the rows left give `pending_repair` the new GREEN and the repair commit, so that a second `test_wrong` runs a second repair. Fails at RED.
15. `a_new_red_gives_the_automatic_repair_back`: rows with a GREEN that carried `test_right`, then the start and the `ok` end of a RED that is no repair; the next GREEN reports: one automatic repair. A run with no verdict after a first report is also as before. Control: passes at RED.
16. `a_verdict_the_branch_no_longer_fits_is_not_used`: HEAD at a hand repair, after a stopped repair RED and with none; the kept report gone; the branch gone, which starts a RED with no note; rows with no report, where the line says `the commit of its report`; each for both verdicts with a note. The line; then, for the first, today's restore or GREEN, with no decision block, no note and no answer in its start row; for the second, the refusal of the same run with no verdict, with changes in the tree and with none. The line is printed once in each, since no session had the answer. Then the kept report changed after the answer, for both verdicts, after a first report, a second one and a stopped repair RED with its stash: another test, with the report's row as it was and changed too; another reason; and, with the report as it was, an answer that names no report, or the report of another commit. The exact refusal, no "not used" line, no session, no row, and the stash list as it was. Fails at RED.
17. `a_killed_session_gets_the_verdict_again`, in each of them the run was killed during the session: (i) a `test_right` GREEN with no end row and its work in the tree: the next run starts a GREEN with the same blocks and reads no stash; the same when a stopped repair RED with a stash, now restored and no longer listed, came before it. (ii) The repair RED of a `test_wrong` with no end row and a clean tree: the repair again, with the note and the stash of the killed row. (iii) The same with changes in the tree: the refusal (4). (iv) As (i), with `orq-wrong-test.json` at the top of the checkout: today's refusal for that file, no session and no start row; once it is moved away, a GREEN with the same blocks. (v) The repair RED of a `test_wrong` with no end row and its redo commit at HEAD: no "not used" line; today's restore, then a GREEN with no answer. (vi) A `test_right` GREEN with no end row whose commit closed the lock: no "not used" line, and the PR as today. (vii) For both verdicts, the kept report changed after the kill: the refusal of case 16; with the report as it was again, the session again, with the answer. Fails at RED.
18. `a_repair_that_fails_stops_as_today`: a `test_wrong` whose RED changes nothing: today's refusal, a clean tree; then `test_right` restores the work and starts a GREEN, and `test_wrong` starts a new RED. A `test_wrong` whose redo is refused: today's refusal, the RED's change in the tree; then either verdict is the refusal (4). Fails at RED.

In `crates/shipmaster-cli/tests/judge_test.rs` (new), with real git, fake agents and the stop made by the program itself (a report, shipmaster's repair, a second report). No repository here has the hook that closes the lock, and the fake `shipcraft check` says that the lock stays open. So in cases 19 and 20 a run whose last GREEN committed ends at today's refusal, `lock <lock> is still open after the green commit`:

19. `test_wrong_from_answer_to_green`: the second GREEN stages its report and its files. `pending --json` offers both. `answer … test_wrong --note` is taken with exit 0, the changes in the worktree notwithstanding. `shipmaster queue --once` makes one RED, on a clean tree, and one GREEN, with the work back in the tree and no stash left. The repair commit holds only the test and the lock. No argv holds the note. The answers line has `judged`, 64 lowercase hex digits. Fails at RED.
20. `test_right_from_answer_to_green`: the stop of case 19, so the report is staged; `test_right` with no note; `queue --once` starts one GREEN and no RED, at the same commit, with the work in the tree and no `orq-wrong-test.json` in `git status`. That GREEN stages one more file and commits: the commit holds the work and no report. The lock file and the test, as the fake agent records them when that GREEN starts, have the bytes they had at the stop, before the answer. Then a repair RED that changed nothing, in another project: its entry has `refused`, the test and the report's path; `test_right` restores the stash and starts one GREEN. Fails at RED.
21. `a_verdict_is_refused_where_it_is_not_offered`: for both choices, in text and in JSON: a GREEN that committed; the old layout; an `ok_end` entry. `retry --note` on an offered `refused` entry. In a session (both variables): the refusal of today. Nothing is written. On an offered wrong-test entry neither `pending` nor `answer` calls `gh` or `shipcraft`; on an offered `refused` one `answer` calls neither and `pending` makes only item 138's one report. Then, with a verdict taken, the kept report is rewritten with another test (wrong-test entry) or another reason (`refused` entry): `queue --once` logs the refusal, with no session and no row, and the first entry is no longer offered. Last, the id of a person's own stash stands in the repair RED's row of the `refused` project: the entry is offered, `test_right` is taken, and `queue --once` logs refusal (6), with the stash list as it was. Fails at RED: the two words are a usage error.
22. `a_live_session_stops_the_verdict_first`: the answers file holds a `test_wrong` line, the work is in the tree, and a session of an earlier run still lives: today's refusal that names its process group; no stash, no row. Control: passes at RED.

In `crates/shipmaster-core/tests/judge_waits.rs` (new), with the numbers of a journal and a measured Shipcraft read, as in `outside_waits.rs`:

23. `the_wait_for_a_verdict_counts`: a `wrong_test` end, then ten hours later a repair RED whose start row names `test_wrong`: the wait, its line, ten hours and one rerun. The rows: after a second report; after a first report with no repair RED before; the repair RED killed and started again, where the wait ends at the first start. Controls in the same table: a GREEN that names `test_right`, listed as today; shipmaster's own repair RED, with no answer, hidden as today. `hand repairs` and `repairs` are today's in each. Fails at RED.

### Locked cases the change could affect

None changed: the run on main at 290a0b8 had them all.

- `without_a_repair_at_the_head_nothing_changes` (item 141, `pending_repaired.rs`), the row at shipmaster's own repair commit: the entry is listed by `judge_checkouts`, but the fixture keeps no report, so it is not offered.
- `an_entry_says_which_notes_it_takes` (item 145, case 4, `answer_note.rs`): its `judge_test` row keeps empty `accepts`, since that view makes no read of item 146.
- `orq_pending_v1_matches_its_golden_file`: item 902 is a held wrong test with a worktree, and its rows have no `red_commit`. Not offered.
- `pending_entries_list_the_answers_orq_answer_takes` (`answer_json.rs`) and the refusals of `answer.rs`: `retry` on a wrong test keeps today's text, and `answers` stays `["hold"]`.
- `retry_never_passes_a_wrong_test_a_kept_branch_or_the_later_waits` (`queue_plan_answers.rs`): `with_retry` does not change.
- `restart_keeps_r1_when_report_stash_session_or_red_facts_do_not_prove_resume` (`repair_resume.rs`) and the cases of `run_repair.rs`: no answer is carried there.
- `waits_union_actions_and_sessions` (`outside_waits.rs`): its repair RED names no answer, so that wait stays hidden.
- `choices_answers_and_the_answer_that_holds` (`pending_answer_parts.rs`): it names neither new word. No case of item 145 uses `test_wrong` or `test_right` as its example of an unknown choice.

| Boundary | Cases |
|---|---|
| First report, second report, stopped repair RED | 1, 4, 6, 7, 20 |
| Offered, not offered, merged, held | 1, 2, 21 |
| Every row of the table, both verdicts | 4, 5, 6, 7, 9, 11, 12 |
| A stash in the row, `null`, no row | 6, 7, 11, 12 |
| With a note, without; with a pack, without | 8, 9, 10, 19 |
| What comes after: report, commit, failure, new RED | 13, 14, 15, 18 |
| Killed, moved, live session | 16, 17, 22 |
| The lock file changed in the tree only | 12 |
| The kept report or the row's stash changed by a session | 1, 2, 12, 16, 17, 21 |
| The planner and a spent answer | 3 |
| The report's waits | 23 |

## Limits and open points for later items (not tested here)

- L1: after a redo that was refused, or a killed repair RED with changes, both verdicts are refused until a person cleans the tree. In the second case `pending` does not list the item (fact 4), so the refusal in the log says to run the item again: that run still carries the answer. A kill in the moment between the restore of a `test_right` and its GREEN's start row also meets refusal (4) when a repair RED ran before, although the changes are then the GREEN's. A killed `test_right` GREEN that left `orq-wrong-test.json` at the top is refused by each run until a person moves the file away, and `pending` does not list the item. Shipmaster never takes that file as a new report; the next GREEN can report again.
- L2: changes a person made in the worktree after the stop count as the GREEN's work. `test_wrong` sets them aside and restores them over the repaired test, which can conflict. Then the stop is today's, and no verdict is offered, since the repair is committed.
- L3: work a person set aside by hand has another subject, so shipmaster does not see it. The new GREEN starts without it, and the stash stays in the list.
- L4: after three kills the entry is `two_interrupts` and takes a `retry`, not a verdict. Its `shipmaster run` command, with no new answer, still carries the verdict. After a `retry` there, the verdict is gone, and changes in the tree are refused as today.
- L5: a repair RED that stopped before its session, or whose agent was ended by a signal (fact 14), is not offered a verdict. Once the tree is clean, a `retry` goes on with that repair (item 039), and takes a note.
- L6: a plain `retry` on an offered `refused` entry is still taken and still starts no session, as today (fact 2).
- L7: a person can paste GREEN code in the note to the RED. Shipmaster cannot tell.
- L8 (from item 145's choice 11, not run): a program that has item 145 but not this one reads a start row that names a verdict as a row with no answer. So it does not know that a test was judged right, and after a new report it can start the automatic repair. It also skips the verdict's line in the answers file. Restart each running `shipmaster queue` after the upgrade.
- L9: a repair that renames or drops a case stays by hand (`shipcraft red --replace`). The RED says so in its final message, and `test_wrong` would meet the same stop again.
- L10: the answer does not read merges (item 138, L2), so `answer` can take a verdict for an item whose PR was merged elsewhere.
- L11: the refusal after a `test_right` says "judged it right" also when the new report names another test, or when a repair came in between.
- L12: ADR-014 asks whether a mission may include an item that a wrong-test report holds. This item does not answer that: only a person's command writes a verdict.
- L13: a verdict is for the report as `shipmaster answer` read it. A reason that changed between the moment a person read it and the answer is judged as it is then; another test is not offered.
- L14: without a verdict nothing changes: the repair that shipmaster starts or resumes by itself (items 037 and 039) still reads the kept report as it is, and item 039 still takes the stash the journal names by its id alone (read in the code). So after a killed `test_wrong` whose item then gets a `retry`, or a run without `--queue`, item 039's rules hold. Another item can close this.

## Expected size

23 cases, all new; 3 of them controls (2, 15 and 22). The cap is 24.

Measured on main at 290a0b8, without tests and docs: 702 product lines added and 103 removed (core 636, app 42, git adapter 6, journal adapter 18), of which the RED's stubs are part. The largest file is `repairs.rs` of the resumed run, with 301. The tests are 2,981 lines. The limit for the GREEN is 1,000 added, the size above which an item is split. The GREENs of items 145, 149 and 150 were at most 1.33 times their measure, which gives 934 here. If the GREEN passes 1,000, it stops: the offer and the planner (cases 1 to 3 and 21) stay together with `test_right`, and `test_wrong` becomes an item of its own.

## For the desktop app

> `shipmaster-pending` (still version 1, no new key): an entry with a reported test can now take a decision.
>
> - `accepts` then lists `test_wrong` and `test_right`, each with `"note": "optional"` and `"to": "agent"`. Show both, and make the person pick one. Go by `accepts`, not by `action`: the action is `judge_test`, or `rerun` after a repair session that stopped.
> - `wrong_test` and `evidence.wrong_test_report` are filled in both cases. `wrong_test` can be `null` in an old journal.
> - `judge_test` with `accepts` `[]`: no decision can be given here. Show `next`, and `command` when there is one.
> - `answer.choice` (and `answer` in `shipmaster-status`) can be `test_wrong` or `test_right`.
> - `answers` still lists `hold`, and for a `rerun` also `retry`. On an entry that takes a decision do not offer `retry`: it starts no session, and with a note it is refused with `answer_note_not_taken`.
> - For `test_wrong`, warn the person not to paste the GREEN's code in the note: the new RED must not see it.
> - A decision needs a running `shipmaster queue`. Follow it in `message` of `shipmaster-status` (item 149). With `test_wrong`, `done` speaks of the repair RED; the GREEN after it shows in the item's own state.
> - When only the agent's process dies, `message` is `done` with `failed`, and the decision is used: it is not given again. The new entry then takes `retry` and no decision, and a person may first have to set changes aside in the worktree. After `test_right`, say the decision again in the note.
> - When a run could not use the decision, `message` is `not_delivered` and the entry's `refusal` says what to clean. It is `not_delivered` too when the report changed after the decision: show the report again before the person decides again.
> - A new report gives a new entry with a new `id`, and the person can decide again.
> - `shipmaster-report`, with no new key: `outside_waits` now counts the time a reported test waited for `test_wrong`.
