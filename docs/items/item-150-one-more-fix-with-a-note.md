# Item 150: A noted retry opens one more fix session

Lane: behavior
Area: run
Branch: item/150-one-more-fix-with-a-note

This is a new behavior, with no line that names a release it fixes. The RED runs `shipcraft red` without `--fix`.

What changes, for a run whose next session carries a person's note (`shipmaster answer … retry --note`, item 145):
- It starts a fix session also at a head where a fix already ended `refused` or `failed`.
- It starts a fix session also past the CI or the review cap.
- The failure that session answers is not counted, in this run and in later ones. So a PR the note's fix made green is not refused at the cap by the next run with the same caps (a lowered cap is L5).

One note passes one stop, for one session. A `retry` with no note keeps today's refusals.

Order and release: after item 145, which brings the note. It does not need item 149: the gate also ran the new cases without it. No mechanical pre-item is needed.

Status: draft by Claude, 2026-12-16. The pre-RED gate ran the same day, on prototypes of items 145 and 149 over main at 4982a29, since neither was on main: the RED, then the GREEN, with every case as below. "Run" means that gate or the probe before it, with fake agents and tools.
- choice 1: only a note opens the extra session. The caps and the same-head rule limit what shipmaster starts by itself; a note is a person's request for one session, with something new to say.
- choice 2: the journal is the only count. After the note's fix, the run counts again from the journal's rows, so the live run and every later run print the same number (case 9).
- choice 3: a note hides no earlier round. When a fix with no note was refused at a head and a note's fix then worked there, the first one still counts.
- choice 4: a review failure means that CI passed at that head. A note's review fix therefore still ends a series of CI failures "in a row", though its review is not counted. Only when a later fix with no note judged the same head does that newer row speak for the head, as today (row 14 of case 9).
- choice 5: the note's failure is not counted under the cap either. One rule holds for every noted fix.
- choice 6: no new line, text, flag or refusal. A round past the cap prints the number it has, so a line can read `round 2 of 1`. The cap's refusal then names the same number.
- choice 7: a noted fix that was stopped or killed opens nothing for a run with no note. At a head where an earlier fix stopped, a plain `retry` is refused as before that note (fact 11).

Open decisions for Victor (the recommended answer is what this file does):
- (a) choice 1: a note opens one fix session past the cap, and one at a head where a fix already stopped. The other way: the cap also holds for a note, and the person runs the item again with a higher `--ci-cap` or `--review-cap`. No flag passes the same-head rule.
- (b) choice 5: under the cap, a noted fix is free too, so an item can get one automatic round more than today. The other way: only a fix past a stop is free, which needs a second mark in the journal.
- (c) choice 6: the number past the cap is the true one (`round 2 of 1`), against one held at the cap (`round 1 of 1`).

Sources: items 015, 016, 020, 062, 069, 118 and 145; ADR-009; `docs/specs/spec-01-item-pipeline.md`, `docs/specs/spec-04-cli.md` and `docs/specs/spec-06-environment-contract.md` (point 8).

## Discovery card

- Problem:
  - After a fix that stopped, or at the cap, a `retry` can only refuse again. The person who knows what is wrong has no way to say it to a session, and must finish the fix by hand.
  - With item 145 alone, a note sent there reaches no session.
- Success signal:
  - At each of the two stops, one `retry` with a note starts one fix session that gets it. When the fix works, the run goes on to CI, the review and the merge wait.
  - After that run ends, a plain run of the same item goes to the merge wait on the green PR, when every run of the item had the same caps.
  - Without a note, on a journal with no noted fix row, every call, line and row of a run is the same as before.
- Out of this item:
  - the note itself: its file, its way to the agent, its line and its journal key (item 145);
  - the state of the message (item 149);
  - a change asked for on a green PR (item 147);
  - a note for a closed PR, an unreadable CI, a check with no runner, or a checkout with changes: as after item 145;
  - the caps' values and flags, and the numbers of `shipmaster report`.
- Process:
  - RED stubs: none. There is no new public name; the cases compile against item 145.
  - The GREEN makes one commit and stops above 694 added product lines.

## Measured for this item

Read at cf5dd34 and at the gate's base, and run where it says so.

1. `ended_at` finds the newest fix attempt of the item. When it judged this head and ended `refused` or `failed`, `Fixes::round` refuses before any evidence is read (`crates/shipmaster-core/src/pr/journaled/resumable/fixes.rs`). An `interrupted` one does not refuse.
2. `PrStage::round` prints the round's line, then refuses with the cap when the tracked item is in `State::Waiting` (`crates/shipmaster-core/src/pr.rs`). The cap check comes before the same-head check. So at the cap, the refusal is the cap's, also when a fix already stopped at that head (run).
3. `Item::report` ignores every report in `Waiting` (`crates/shipmaster-core/src/lib.rs`). `Judge::found` refuses with `Stop::Replayed`, before it reads a status, whenever the tracked item is in `Waiting` after the head's report. So a fix allowed past the cap is not enough: if the item stays in `Waiting`, the run refuses at the new head without reading it.
4. `replay` runs once for each run, before the first judgement. It skips the rows at the live head, and of each other head it takes the newest row only (item 016). `peaks`, the count in the replay's refusal, comes from the same rows with no cap (item 062).
5. With the same caps in each run, the rows alone never reach a cap, since a failure at the cap starts no session and leaves no row. The replay alone reaches it when a run has lower caps than the one before.
6. The failure at the live head is counted live, and the rows at that head are skipped. So if a noted failure were only left out of the live count, a refused fix with no note at the same head would be lost in this run and counted in the next: 1 against 2. Choice 2 removes that difference (run: rows 3 and 4 of case 9).
7. Leaving a noted review row out of the replay whole is wrong. CI passed at that head, and today that sets the CI failures in a row back to 0. Run with such rows left out whole: only case 9 fails.
8. The evidence, the brief, the protected paths and the pack all come before the start row. A run that refuses there has written no row, so by item 145's rule its answer is not used (run: case 14).
9. A CI failure opens a round from three facts: `shipcraft/ci` at `failure`, `shipcraft/ci` at `error` with the record of a red suite, and a failed GitHub check (item 118). All three go through `PrStage::round`, on both lanes (run: case 3).
10. After a fix that stopped, the checkout is often not clean at the PR's head. With changes, item 145 refuses the answer. With a commit on top, a behavior item has today's refusal before the PR stage (rule (d2) of `resume_at`, `crates/shipmaster-core/src/resume.rs`), with no session (run), and a mechanical one is refused at the PR (fact 12). The note is kept. So this item helps where the fix changed nothing, could not start or ended badly with nothing left, or where a person set its work aside.
11. Run, with the same-head rule as today: after a noted fix was stopped or killed at a head where a fix had been refused, a plain `retry` started a session there, since the newest attempt was `interrupted`.
12. Run with the built program, a review failure and a queue file, at a refused fix, at the cap 2 and at a lowered cap 1: a plain `retry` was refused, and then a `retry --note` started one fix session with the note at the end of its standard input and in no argument, and the run ended merged. At the cap 2 again: after the run was killed or stopped during that session, a new queue started one more session with the same note. With the agent alone killed, the end was `failed`, a new queue started nothing, and a second note started a session. With a commit made before the kill, a new queue started the run, which refused with no session (`PR #<n> head … is not HEAD …`), and `pending` did not list the item. The item of these runs was on the mechanical lane.

## Behavior

"The run has a note" means: the answer this run carries has a note, and no session of this run has started with it (item 145's rule). Once a start row names the answer, the run has no note any more.

A run that is stopped or killed during the noted session leaves the note, and the next run that carries it has a note again (item 145). A new `shipmaster queue` gives it by itself only when the queue that started the killed run has ended, the killed run's agent is dead, the worktree is clean, and the branch has no commit that shipmaster did not judge. Else no session gets it yet. When the agent alone dies, its run goes on and writes the end `failed`: the note is used, and the person can send a new one (case 10).

### The fix stops (`shipmaster-core`)

With a note, when CI or the review failed at the PR's head:
- The same-head rule does not refuse.
- The cap does not refuse: not when this failure reached it, and not when the journal's rows alone did. In the second case the statuses are read first, as under the cap. Green statuses go to the merge wait with no session.
- The `ci-cap` or `review-cap` notice is not sent when the cap does not refuse.
- Every other check stays: the PR open at HEAD, the evidence, the brief, the config, and the facts after the session.

The session that starts takes the note, so the next stop of the same run is today's.

With no note, the same-head rule skips a noted attempt that ended `interrupted`, and looks at the one before it (fact 11). So a plain `retry` there is refused as before the note.

### The counts

The counts of a run come from the item's fix rows since its last GREEN start, as today, with these rules for a fix row with the reason `ci` or `review` whose `answer` has `note: true`:
- Its failure is not counted.
- It does not hide an earlier row of its head, but for the next rule. Among the rows with no note, the newest of each head counts, as today.
- With the reason `review`, and when no later fix row with no note has the same head, it says that CI passed at its head. The CI failures counted before it go back to 0, and an earlier CI row of its own head is not counted at all. When there is such a later row, the newest row with no note counts for that head, as today, and the noted row changes nothing. The review count stays in both. A cap that the rows reached before it stands, as today.
- The same holds for item 062's peaks, so for the number in the replay's refusal.

After the note's session ends well, the run takes its counts from the journal again by these rules, its own rows included, and goes on at the new head. A cap then refuses only at a new failure that reaches it.

`<r>` in `round <r> of <cap>` is the count with this failure in it, as a run with higher caps would print it. The fix prompt, the pack and the commit message get the same number, as today: one value feeds them all. The cap's refusal has it too, as `<k>`: today the two are equal there, and only past a lowered cap is `<k>` above the cap (case 6). The commit message has no cap in it: `fix: <ci|review> round <r> for item <id>`.

### A note for the GREEN, not frozen

Fact 3: the tracked item must leave `Waiting` before the new head is judged. The gate did it in two places. With a note, `replay` gives the tracked item the state and the counts of its twin with no cap. After the note's round, the tracked item starts again in `State::Pr` with counts at 0, and the replay runs again for the new head. The run has no note any more then, but this second replay must also give the state and the counts of the twin: with the real caps, the first point of case 5 would refuse at F2 without reading it. Only the replay of a later run uses the real caps (L5).

For fact 7, set the CI count itself to 0, and not in `Waiting`. Do not report a CI pass for the noted row: `Item` ignores a CI failure after a CI pass at the same head, and a CI row with no note can follow there (row 13 of case 9). When one does follow, the noted row must not set the count to 0 either: the live run has counted the CI failures before that head, and a plain `retry` would pass the cap that run refused at (row 14; run).

### Docs (the GREEN's edits)

- `docs/specs/spec-01-item-pipeline.md`, the rule on the round cap: past the cap the item waits for a person, whose `retry` with a note starts one more fix session that is not counted.
- `docs/specs/spec-04-cli.md`, the bullet on `--ci-cap` and `--review-cap`: the same, and that it also passes a head where a fix already stopped.
- `docs/specs/spec-06-environment-contract.md`, point 8: `<k>` does not count the failure of a fix row whose answer has a note, and a noted review row ends the CI failures in a row before it, unless a later fix row with no note has the same head. The refusal still fires at the first cap hit, but not in a run that has a note: that run reads the statuses.

## Frozen interface

No new public name, flag, text, JSON key or journal key. The tests use item 145's: `FixPorts::with_answers`, `PendingAnswerStore`, `PendingAnswer::with_note`, `PendingNote::new` and `block`, `AttemptStart::with_answer` and `answer`, `AnswerRef`, and `SessionRequest::input`. They reach the behavior through `run_with_fixes`.

The lines of a noted round past the cap are today's lines of a round under it. Item 145's own line on the answer comes after `fix started`. With the caps 2 and 2 and one CI fix before:

```text
shipmaster: ci failed at <F1>: <description> (round 2 of 2)
shipmaster: fix started: <role> (ci round 2 of 2) at <F1>
shipmaster: fix ended: exit 0
shipmaster: fix committed at <F2>
```

The refusals the cases name are today's, unchanged:
- "same head": `fix attempt <k> of item <id> already ended <refused|failed> at <head>`
- "CI cap": `item <id> reached its CI round cap on PR #<n> (<k> failure(s) in a row)`, with a Why that names the status at the head
- "review cap": `item <id> reached its review round cap on PR #<n> (<k> review(s) with Blocking findings)`, with the same kind of Why
- "replay": the What of a cap, with the Why `the journal's fix rows already count <k> for …, so shipmaster read no status at <head> …`

Unchanged: every run with no note on a journal with no noted fix row, the exit codes, the notices, the resume rules, the wrong-test repair, `shipmaster answer`, `pending`, `status` and `report`.

## Acceptance criteria (countable)

All in `crates/shipmaster-core/tests/run_note_rounds.rs` (new), with the fakes of `fixtures/repair_resume_support.rs`, as item 145's `run_note.rs`, and fakes of the answers store, the notifier and the GitHub checks. H, F1, F2 are heads, in order. "Caps 2/2" is CI 2 and review 2. "Noted" is a `retry` with a note that the run carries; "plain" is one without. "Both reasons" is CI and the review. A case that says "merged" ends with the item merged at the last head. For every fix session, the cases check its number in the line and in the prompt, its input and its start row's answer. Each case runs all its rows before it fails.

1. `a_note_starts_a_fix_where_one_already_stopped`: a fix at H with no note ended `refused`, and one ended `failed`, each for both reasons. Noted, H still fails: one fix, `round 1 of 2`, the note in its input, its start row naming the answer, then F1 is read, merged. Fails at RED: the "same head" refusal.
2. `a_plain_retry_there_is_refused`: the four rows of case 1, with a plain retry and with no answers port: the "same head" refusal, no row. Control: passes at RED.
3. `a_note_passes_the_ci_cap_once`: caps 2/2, a good CI fix from H to F1, and F1 fails. Noted: one fix with the lines of Frozen interface, the note in its input, F2 is read, merged. The only notice is `merge-wait`. Four ways CI fails at F1: the status `failure`; the status `error` with a red suite's record; a failed GitHub check in recheck mode; and `failure` on the mechanical lane. Each leaves the rows that case 8 starts from. Fails at RED: the "CI cap" refusal.
4. `a_note_passes_the_review_cap_once`: the same for the review, `review round 2 of 2`, on the behavior lane. The prompt also says `review round 2 of 2`. Two rows: the session commits its fix; and it leaves its change uncommitted, where shipmaster's commit message is `fix: review round 2 for item <id>`, with no cap. Each with and without packs, where the prompt is the pack. Fails at RED: the "review cap" refusal.
5. `a_note_passes_a_cap_the_journal_alone_reached`: one good fix from H to F1, for CI with caps 1/2 and for the review with caps 2/1. Noted:
   - F1 fails for the same reason: one fix, `round 2 of 1`, merged. F1 fails for the other reason: one fix, `round 1 of 2`, merged.
   - F1 is green, for both: no session, no row, merged. No start row names the answer, so it stays unused (item 147 gives that case another end, and changes this point in place).
   - Three good fixes, CI, CI and review at three heads, with caps 2/3, and CI fails at the live head: `ci round 1 of 2`, since the review said that CI had passed.
   - The three points above with a plain retry, and the first two also with no answers port: the "replay" refusal.
   - A later run with no note, the same low cap and a green F2, on the rows the first point leaves, for both reasons: the "replay" refusal with 1 (L5). At RED it says 2.
   - A plain run with caps 1/2 and a green F1, after a noted review fix from H to F1. With a refused CI fix at H before it: merged. With a good CI fix to H before it: the "replay" refusal with 1.

   Fails at RED: the "replay" refusal also with a note.
6. `the_failure_after_the_notes_fix_is_judged_as_today`: for CI and for the review, caps 2/2, noted.
   - A good fix from H to F1, the note's fix from F1 to F2, and F2 fails: the cap's refusal with 2, no second session.
   - The same with the cap of that reason at 1: the line says `round 2 of 1`, and the cap's refusal says 2.
   - No fix before, the note's fix from H to F1, and F1 fails: a normal fix, `round 1 of 2`, whose row names no answer, then merged.
   - A refused fix at H with no note, the note's fix from H to F1, and F1 fails: the cap's refusal with 2, no second session.

   Fails at RED.
7. `a_note_passes_one_stop_only`: caps 2/2, a good review fix, then a good CI fix to F1. CI fails at F1, the note's fix makes F2, CI passes there and the review fails: the "review cap" refusal with 2 and its notice. One session. Fails at RED: the "CI cap" refusal.
8. `a_later_run_does_not_count_the_notes_round`: the rows case 3 leaves, on both lanes, and those of case 4, at F2, caps 2/2, with a plain retry and with no answers port. F2 is green: merged, no session. F2 fails for the same reason: the cap's refusal with 2, whose Why names the status, not the "replay" one. Fails at RED: the "replay" refusal, also on the green head.
9. `both_runs_count_the_same`: caps 5/5. For each row of the table: the run with the note, whose fix goes from H to F1, where the next failure prints the number; then a run with no answer, from the rows up to F1, prints the same number there. Fails at RED; rows 10, 11, 13 and 14 pass.

   | | Before the note | The note's reason at H | Fails at F1 | Number |
   |---|---|---|---|---|
   | 1 | nothing | ci | ci | 1 |
   | 2 | nothing | review | review | 1 |
   | 3 | a refused ci fix at H | ci | ci | 2 |
   | 4 | a refused review fix at H | review | review | 2 |
   | 5 | a refused ci fix at H | review | ci | 1 |
   | 6 | a refused ci fix at H | review | review | 1 |
   | 7 | a refused review fix at H | ci | review | 2 |
   | 8 | a refused review fix at H | ci | ci | 1 |
   | 9 | a good ci fix to H | ci | ci | 2 |
   | 10 | a good ci fix to H | review | ci | 1 |
   | 11 | a good review fix to H | ci | review | 2 |
   | 12 | a good review fix to H | review | review | 2 |
   | 13 | a noted review fix at H, killed | ci, with a plain retry and no note | ci | 2 |
   | 14 | a good ci fix to H, then a noted review fix at H, killed | ci, with a plain retry and no note | ci | 3 |

10. `each_note_gives_one_session`: caps 2/2, each point for both reasons.
    - At the cap, a noted fix at F1 ended `refused`, and one ended `failed`. A second note starts one fix, merged. A plain retry has the cap's refusal.
    - At the cap, a noted fix went well from F1 to F2, and F2 fails for the same reason. A second note starts one fix, `round 2 of 2`, merged.
    - Under the cap, a noted fix at H ended `refused`, and one ended `failed`. A plain retry has the "same head" refusal. A second note starts one fix, merged.

    Fails at RED.
11. `without_a_note_the_cap_holds`: the state of cases 3 (the status `failure`) and 4, with a plain retry and with no answers port: the cap's refusal, no row. Control: passes at RED.
12. `a_killed_session_past_the_cap_gets_its_note_again`: for both reasons, a run that was killed (its noted fix start has no end) and one that was stopped (its end is `interrupted`).
    - The state of cases 3 (the status `failure`) and 4, at F1. The next run, which carries the same answer, writes the `interrupted` end where there is none and starts one fix, merged.
    - Under the cap, at H, where a fix with no note had ended `refused` before it: a plain retry and no answers port have the "same head" refusal of that fix (fact 11).

    Fails at RED: the cap's refusal, and a session in the second point.
13. `another_session_took_the_note`: the run resumes at its GREEN, which takes the note. Caps 1/2, and CI then fails: the "CI cap" refusal with 1, no fix session. Control: passes at RED.
14. `a_stop_before_the_session_keeps_the_note`: the state of case 4, with no GREEN brief: today's refusal `no GREEN brief for the fix session`, no row and no notice. The same answers with the brief there: one fix, merged. Fails at RED: the "review cap" refusal.

### Locked cases

None changes. The gate ran the whole workspace with the GREEN, with no test file edited. Two cases of item 145 (`run_note.rs`) are near this item and stay as they are: `a_fix_under_its_cap_gets_the_note` checks no round number, and `a_run_that_starts_no_session_keeps_the_answer` has no row at a fix stop. The RED adds one test file and nothing else, so no other case can fail there.

| Boundary | Cases |
|---|---|
| Same head: refused, failed, interrupted | 1, 2, 10, 12 |
| A cap reached by this head, by the rows alone | 3, 4, 5 |
| CI, review, and one after the other | 1, 3, 4, 5, 7, 9 |
| After the note: under the cap, at the cap, past it, the other cap | 6, 7 |
| This run and a later one | 8, 9 |
| A note, no note, no answers port, a note already taken | 2, 5, 11, 13 |
| A note not delivered | 5 (green), 14 |
| Both lanes; status, error and GitHub check | 3 |
| The session commits, or leaves its change | 4 |

## Limits and open points for later items (not tested here)

- L1: a session that can write the git common dir could mark its own fix rows as noted, and the replay would then not count them. It could already delete rows today. A start past a stop always needs an answer that a person wrote, in the queue's own folder. But the journal says whether that answer was used: a session that removes the end row of a noted attempt, or makes it `interrupted`, could get one more session with the same text (item 145's L1, where its gate ran it).
- L2: a run without `--queue` reads no answer, so it has today's stops.
- L3: there is no limit on the number of notes. Each one needs a new answer from a person.
- L4: today's refusals still say `shipmaster run starts no second fix session at <head>` and `shipmaster starts no fix session past the cap`. That is true of a run with no note. They do not name the note; `accepts` in `shipmaster pending --json` does. Their texts stand in many locked files.
- L5: a cap that was lowered between two runs still refuses from the rows with no note, as today. So after a note passed such a cap, a later plain run with that low cap refuses again without a status, also when the note's fix made the PR green (case 5). When the PR was green from the start, the note reaches no session; the next run with the `--queue` carries it again, and goes to the merge wait again. The caps of the earlier runs, or a higher one, end that.
- L6: in the third point of case 5, the failure after the note's fix opens one normal round (run), since the failures in a row are under the cap. Without a note, the same rows refuse. It takes a cap that was lowered between two runs.
- L7: a fix changes no test. A note that asks for one gets the fix session's refusal. The repair of a test is item 146.

## Expected size

14 new cases, 3 of them controls (2, 11 and 13), and none changed in place. The cap is 24. At RED 11 fail.

Product lines, measured: 123 added and 29 removed, all in `shipmaster-core` (`lib.rs`, `pr.rs`, `journaled.rs`, `resumable.rs` and `fixes.rs`), by `git diff --no-renames --numstat`, without tests and docs. The limit is 694 added. Tests: 961 lines, since the helpers are included and not copied. Docs: 4 lines in 3 files.

## For the desktop app

> No JSON changes. A `retry` with a note now starts a session in two more cases: after a fix that stopped, and at a round cap.
>
> - Offer the message as `accepts` says, as before. There is no need to tell these stops apart.
> - A `retry` with no note there still ends in the same refusal. When the entry's `refusal` speaks of a round cap or of a fix that already ended, suggest writing a note.
> - One note starts one session. If that session does not solve it, the entry comes back, and a new note starts one more. A run that is stopped or killed in that session keeps the note; when only the agent dies, the entry comes back as `failed` and the note is used.
> - The log can read `round 2 of 1`: a round past the cap, asked for by a person.
