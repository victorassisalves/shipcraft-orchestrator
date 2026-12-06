# Item 016: A later orq run counts each judged head once, so it keeps the round cap (0.1 Pilot)

Status: draft by Claude for the RED. It is a follow-up of item 015, from an independent review of item 015's GREEN that two skeptics confirmed. Victor delegated the delivery of the 0.1 items (2026-12-06). So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: when several replayed fix rows of the item judged the same head, only the newest one is replayed. This changes item 015 choice 13's recipe.
- choice 2: case (D) changes, and this departs from spec-01 and item 002. After an interrupted review fix at a head, then a CI failure at that same head, a review failure at the fix commit was the review cap before this item. Now it is round 1 of 2, and one more paid session starts. That is what the run that wrote those rows counted (fact 3, the last column). No test pins case D, on purpose.
- choice 3: `ShipcraftCli::protected` drops leading `./` from the tokens of `test_command` and `check`, and nothing else.

From spec-01 ("Past the round cap, the item becomes waiting for a person"), item 002 (the state machine), item 013 (resume) and item 015 (choices 8, 11 and 13, its Behavior and its Limits). Items 001 to 015 are on main (1121f4e). This item branches from there.

No release shipped this defect. `shipcraft-orchestrator-v0.1.0` (485269d) came before item 015. So the RED runs plain `shipcraft red`, not `--fix`.

## Discovery card

- Problem 1 (the main one). `run_with_fixes` rebuilds the rounds from the journal's `fix` start rows (item 015 choice 13). When two rows judged the same head, the state machine ignores the second one. So a later run can count differently from the run that wrote the rows:
  - it can start a paid fix session past a cap that the earlier run already reached;
  - it can stop at the CI cap one failure too early.
  This breaks choice 13's promise "So a run at the cap repeats the cap refusal and starts no session".
- Problem 2 (a nit). The protected rule (item 015 choice 8) compares each token of `test_command` and `check` with repository paths byte for byte. A runner written `./scripts/test-junit.sh {junit}` does not protect `scripts/test-junit.sh`. So a fix session could edit the runner and make every test report a pass (item 015 fact 9).
- Success signal:
  - In `orq-core`, a resume after a fix commit `F1` replays the rows `(ci, H)` interrupted and `(review, H)` ok. With review failing at `F1`, it stops with the review cap refusal and starts no session.
  - With CI failing at `F1` instead, it starts `ci round 1 of 2`.
  - In `orq-adapter-shipcraft`, `test_command = "./scripts/test-junit.sh {junit}"` protects `scripts/test-junit.sh`.
- Out of this item:
  - the under-count of item 015's Limits line about the head now judged (choice 2);
  - any change to the state machine (`Item`, `Report`, `Caps`, `Rounds`);
  - what a run does when the replay alone reaches a cap (Limits);
  - normalising globs, or anything other than a leading `./` in tokens.
- Process: this item is delivered by `orq run`. The RED session writes the two new test files. It may stop without committing: orq then runs `shipcraft red` and commits `test: RED for item 016` (item 006, orq's RED steps 16 and 17). If the RED does commit, the commit must hold the tests and the lock together, or orq refuses a partial RED. Outside `orq run`, the session the user talks to runs `shipcraft red` and the commit outside the sandbox, as AGENTS.md says.
- No stub is needed: the tests call only the existing interface. The cases of criteria 1, 2, 3, 5 and 7 fail on today's code. Criteria 4 and 6 are controls that pass today and are locked as controls (red.md allows passing controls).

## Measured for this item

Checked on 2026-12-06 on macOS (Darwin 27.2.0) with shipcraft 2.97.0. The work ran in scratch copies of 1121f4e's tracked files, with no git and no remote, deleted afterwards. Nothing ran in the real checkout, and no real agent ran. Facts 3, 4 and 6 were run twice: by the writer of this file, and again by the reviewers of the draft. Facts 9 and 10 were run by the reviewers.

1. Read at 1121f4e: `Fixes::replay` (`crates/orq-core/src/pr/journaled/resumable/fixes.rs`).
   - It takes the item's `fix` start rows after the item's last green start, in file order. It skips the rows whose `head` is the head now judged.
   - For each other row it reports `Report::Head(head)`. Then, for `ci`, it reports `Report::Ci { passed: false }`. For `review`, it reports `Report::Ci { passed: true }` and `Report::Review { approved: false }`.
2. Read at 1121f4e: `Item::report` (`crates/orq-core/src/lib.rs`).
   - `Report::Head` with the head the item already has is ignored.
   - `Ci` reports are ignored outside the state `Ci`, and `Review` reports outside the state `Review`.
   - So after a row moved the item to `Fix`, a second row at the same head changes nothing. The state machine cannot hold two rounds at one head through its reports.
   - `after_failure` gives `Waiting` when the count reaches the cap, and `Item::report` ignores `Report::Head` in `Waiting`.
3. Five cases through `run_with_fixes`, with the fakes of the locked `crates/orq-core/tests/run_with_fixes.rs`, copied as the Frozen interface section says.
   - The base was `after_fix(false)` with `lookup [open PR at F1]` and the fix session's end `Err(Missing { program: "claude" })`.
   - Every case's rows started with the RED and GREEN `ok` rows. "Interrupted" is an end written by `AttemptEnd::interrupted`. "ok → X" is an `ok` end with `fix_commit` `X`.
   - In each case, the run that wrote the rows ("the writer") judged `H` live, made the fix commit `F1`, and judged `F1` live too. The column "the writer at F1" is what the writer counted at `F1` with the same statuses. Choice 13's live rule skipped every row at `H` when the writer judged `H`.

   | Case | Fix rows after the green | At `F1` | Today | With choice 1 | The writer at F1 |
   |---|---|---|---|---|---|
   | A | `(ci, H)` interrupted, `(review, H)` ok → F1 | review fails | review round 1 of 2, session | review cap | review cap |
   | B | as A | CI fails | CI cap (round 2 of 2) | CI round 1 of 2, session | CI round 1 of 2 |
   | C | `(review, N)` ok → H, `(ci, H)` interrupted, `(ci, H)` ok → F1 | review fails | review cap | review cap | review cap |
   | D | `(review, H)` interrupted, `(ci, H)` ok → F1 | review fails | review cap | review round 1 of 2, session | review round 1 of 2 |
   | E | as D | CI fails | CI round 1 of 2, session | CI cap (round 2 of 2) | CI cap |

   - A and E are the defect: today a later run starts a session past the cap the writer reached.
   - B stops one failure early: CI passed at `H` before the review failed there.
   - C is right today. It is a control.
   - D gives the review cap today. Spec-01 asks for that cap there (two Blocking reviews). The writer counted one less (item 015's Limits). See choice 2.
4. With choice 1, in a scratch copy:
   - A gave exactly the review cap refusal at `F1`, with no `review:` call, no `run` call and no row;
   - B gave exactly 5 progress lines, ending `orq: ci failed at F1: … (round 1 of 2)` and `orq: fix started: claude (ci round 1 of 2) at F1`, one `run` call, no `pr` call, and attempt `(002, Fix, 3)` (start, then end `Failed`);
   - E gave exactly the CI cap refusal at `F1`. Its calls after `statuses:F1` were only `journal:release`.
   - Every test of `orq-core` passed, including the locked `run_with_fixes.rs` (12 cases) and `run_resumable.rs` (9 cases).
   - So did every test of `orq-cli`, including `run_fix.rs` (4), `run_pr.rs` (4) and `run_resume.rs` (6), and every test of `orq-adapter-shipcraft`.
5. Two other recipes, in the same scratch copy.
   - "A review row wins": for each head, replay `review` if any row at that head is `review`, else `ci`. It gave A, B, C and D like the writer, and E wrong (a CI session past the cap the writer reached).
   - "Every row counts" needs a second counter beside the state machine (fact 2). It was not built.
6. Read at 1121f4e: `ShipcraftCli::protected` (`crates/orq-adapter-shipcraft/src/lib.rs`). `tokens` splits `test_command` and `check` on whitespace, drops tokens equal to `{junit}`, and compares each token with each path, byte for byte.
   - `.shipcraft.toml` was `test_globs = ["crates/*/tests/**"]`, `test_command = "./scripts/test-junit.sh {junit}"` and `check = "sh ././lint.sh ./.hidden.sh ../up.sh ./"`.
   - The paths were `scripts/test-junit.sh`, `lint.sh`, `.hidden.sh`, `up.sh`, `src/lib.rs`, `sh` and `crates/a/tests/ok.sh`.
   - Today the result was `sh` and `crates/a/tests/ok.sh`.
   - With choice 3, it was `scripts/test-junit.sh`, `lint.sh`, `.hidden.sh`, `sh` and `crates/a/tests/ok.sh`. `protected(&[])` was `Ok(vec![])` both times. Every test of `orq-adapter-shipcraft` passed.
7. Read at 1121f4e:
   - core passes `protected` the paths of `GitCli::changed_paths` (`git status --porcelain=v1 -z`) and `changed_from` (`git diff --name-only -z`). Git prints them relative to the repository, never with a leading `./`, and never an empty path.
   - This checkout's `test_command` is `scripts/test-junit.sh {junit}`, with no `./`.
8. Two more row sets, on the base of fact 3, today and with choice 1:
   - Rows at one head that are not next to each other: `(review, H)` interrupted, `(ci, N)` interrupted, `(review, H)` ok → F1; CI fails at `F1`. Today: the CI cap refusal, with the line `orq: ci failed at F1: … (round 0 of 2)` (the replay itself reached the review cap, so the live report was ignored). A GREEN that collapses only adjacent rows gave the same (measured by a reviewer). With choice 1: `(round 1 of 2)`, a fix session, attempt `(002, Fix, 4)`.
   - An interrupted row at an older head: `(review, N)` interrupted, `(ci, H)` ok → F1; review fails at `F1`. Today and with choice 1: the review cap, `(round 2 of 2)`, no session. A GREEN that skips interrupted rows would count review 1 and start a session.
9. Rows that item 015's code can write (measured by two reviewers, with choice 1): case E's rows plus the session today's code starts at `F1`, that is `(review, H)` interrupted, `(ci, H)` ok → F1, `(ci, F1)` ok → F2, then a run at `F2`.
   - The replay reaches the CI cap (`H` ci 1, `F1` ci 2), so the item is `Waiting` before the live statuses are read.
   - A review failure at `F2` printed `orq: review requested changes at F2: … (round 0 of 2)`, then the review cap refusal. A CI failure gave the CI cap. Green statuses went on to the merge wait.
   - Today's code reaches the same state from other rows (fact 8's first set). So the defect is old; choice 1 moves it to other journals.
10. The draft of this file, loaded through `ItemFiles::load("016")` in a scratch copy, gave id `016`, lane `Behavior` and this file's Frozen interface section.

## Choices

1. When several replayed fix start rows of the item judged the same head, orq replays only the last one in file order, at its place in file order. The other rows at that head are passed over. "The same head" means anywhere in the replayed range, not only in rows next to each other. Which reason the rows have does not matter. Reasons:
   - A later run then counts what the run that wrote the rows counted, in every case of fact 3, for every journal this item's orq writes. That run skipped the older rows at the head it judged live.
   - So a later run repeats the cap refusal of the run that wrote the rows. A run below the cap does not stop early. Case D stays one review short (choice 2).
   - It is the rule choice 13 already uses for the head now judged: the live statuses replace every row at that head. Now the newest row replaces the older rows at an older head.
   - It needs no change to the state machine, and no new public item.
   - It keeps every locked case passing (fact 4).

   Rejected:
   - "A review row wins" (fact 5). It gives E wrong, and E is a session past a cap the writer reached. That is the defect this item fixes.
   - "Every row counts", through a second counter on `Item`. It counts more than the writer did at that head, so a later run and the writer would disagree. A later item can fix the live run and the replay together, by changing the state machine.
   - Keeping D's cap. D and E have the same rows. One replay at one head ends with either review 1 (CI passed) or ci 1, never both, because `Item::report` ignores a second `Head` at the same head (fact 2). So keeping D's cap means E's CI session past the cap.

   This changes item 015 choice 13's recipe. Its line "Each replayed row gives `Report::Head(head)`, then: …" now applies only to the last row of each head. Everything else in choice 13 stays: the rows after the last green start, the skip of the head now judged, once per run, the same-head check and the fix-commit resume. Item 015's file stays as written; this item is the record of the change.
2. Item 015's Limits line "A replayed fix row at the head now judged is not replayed (choice 13) …" stays, unchanged. Choice 1 carries it into later runs (case D):
   - after an interrupted review fix at a head and a CI failure at that same head (a flaky CI), the review count is one short;
   - this happens in the run that judged that head and in every later run;
   - so a review failure at the fix commit starts one more paid session.

   This departs from spec-01 ("Past the round cap, the item becomes waiting for a person") and from item 002 choice 2 ("Review rounds are never reset") in case D. There, two Blocking reviews happened, so a later run now starts one more paid session where today's code stopped. The cost is at most one extra session per item: the next review failure is round 2 of 2. It needs an interrupted session followed by a CI failure at the same head. No test pins case D, so a later item can fix the writer and the replay together without changing a locked test. The PR lists this as the owner's choice.
3. `ShipcraftCli::protected` drops every leading `./` from each token of `test_command` and `check`. Only the exact two characters `./` are dropped, again and again. A token that is then empty is no token. Nothing else changes:
   - not `../`;
   - not a `./` inside a token (`scripts/./x.sh`);
   - not `.//x.sh`, which becomes `/x.sh` and protects nothing;
   - not absolute paths;
   - not the paths given;
   - not the globs.

   A token is dropped as `{junit}` only when it is exactly `{junit}`, before the `./` rule, as today. So `./{junit}` becomes the token `{junit}`, which names no path.

   Reasons:
   - Shipcraft runs `./scripts/x.sh` as the file `scripts/x.sh`.
   - The runner is the file a fix must never change (item 015 fact 9).
   - A leading `./` is the usual way to write a runner, and the change is small.
   - A token of any other shape stays byte for byte, so the rule only ever protects more.

## Behavior

### `run_with_fixes` (`orq-core`)

As item 015, except the replay of choice 13:
- Once per run, right before the PR stage's first judgement, orq takes the item's `fix` start rows after the item's last green start, in file order (unchanged).
- It passes over each row whose `head` is the head now judged (unchanged).
- Of the other rows, it passes over a row when a later `fix` start row of the same item, after the item's last green start, judged the same `head` (new). Which reason the later row has does not matter. Rows of other items and rows that are not `fix` starts do not count. Heads compare as `Sha` does, so letter case is ignored.
- Each remaining row, in file order, gives `Report::Head(head)`. Then, for `ci`, it gives `Report::Ci { sha: head, passed: false }`. For `review`, it gives `Report::Ci { sha: head, passed: true }` and `Report::Review { sha: head, approved: false }` (unchanged).
- A row counts whatever its end: `ok`, `refused`, `failed`, interrupted, or no end (unchanged).

Nothing else changes: lines, refusals, rows, port calls and their order. Item 015's checks after a session (protected paths, a lock, no change, a dirty tree, a rewritten branch), the same-head refusal, and the CI-record and review-comment reads are unchanged. This item changes only which rows the replay counts.

The GREEN updates the doc comment of `Fixes::replay` in `crates/orq-core/src/pr.rs` to: "Once per run, right before the PR stage's first judgement: the item's fix rows since its last green start, the newest row of each head, replayed into `tracked`, except the rows at `head` (item 015 choice 13, item 016 choice 1)."

### `ShipcraftCli::protected` (`orq-adapter-shipcraft`)

As item 015, except the tokens. Each whitespace-separated token of `test_command` and `check` that is not exactly `{junit}` loses its leading `./`, again and again (`././lint.sh` is `lint.sh`). A token that is then empty (`./`) is no token (not observable: git never passes an empty path; untested). A path is protected when it equals a token after that, or when a glob matches it, as before.

### Limits and open points for later items (not tested here)

- Item 015's Limits stay, including the line about the head now judged (choice 2, case D).
- If the replayed rows alone reach a cap, the item is `Waiting` before the live statuses are read (fact 9). Rows written by item 015's code can do this (case E's extra session), and so can a head judged again after `git reset --keep`. Then a CI failure gives the CI cap, a review failure prints `(round 0 of 2)` with the review cap's lines, and green statuses still go on to the merge wait. orq starts no session in any of these. Today's code does the same from other rows (fact 8). A later item adds a journal row for the cap and fixes the line.
- One part of choice 1 has no test: that only this item's rows after its last green start take part. The PR review checks it. (Criterion 5 also pins the place of the kept row: the place of the newest row.)
- A `./` inside a token (`scripts/./x.sh`) is not normalised and has no test.
- A `check` that names a source file with a leading `./` (`ruff check ./src/app.py`) now protects it, as one written without `./` already did. A fix of that file is refused, and a person does it.
- Globs are compared as written. A glob `./tests/**` matches no path orq passes. Whether Shipcraft accepts such a glob was not measured.
- A token naming a folder (`scripts`) protects only the path `scripts`, not the files in it, as before.

## Frozen interface

No public item changes. No trait gains a method. The tests call these existing items, as items 013 and 015 froze them:

```rust
// orq-core
pub fn run_with_fixes(
    project: &str,
    item: &str,
    base: &str,
    timeout: Duration,
    poll: Duration,
    ports: &FixPorts<'_>,
    progress: &mut dyn FnMut(&str),
) -> Result<ItemRun, Refusal>;
impl<'a> FixPorts<'a> {
    pub fn new(
        resume: &'a ResumePorts<'a>,
        shipcraft: &'a dyn ShipcraftFix,
        notes: &'a dyn ReviewNotes,
        range: &'a dyn VcsRange,
    ) -> FixPorts<'a>;
}
pub trait ShipcraftFix {
    fn protected(&self, paths: &[String]) -> Result<Vec<String>, ToolError>;
    // ci_record unchanged
}

// orq-adapter-shipcraft
impl ShipcraftCli {
    pub fn with_program(project: &Path, program: &Path) -> ShipcraftCli;
}
// The existing impl, unchanged; no stub. The tests call
// <ShipcraftCli as orq_core::ShipcraftFix>::protected.
impl orq_core::ShipcraftFix for ShipcraftCli { /* existing; unchanged */ }
```

The refusals and progress lines the tests check are exactly item 015's (its Behavior). No stub is needed. The GREEN changes only:
- `crates/orq-core/src/pr/journaled/resumable/fixes.rs`, and the doc comment in `pr.rs`;
- `crates/orq-adapter-shipcraft/src/lib.rs`.

Tests live in two new files. No locked file changes. No test runs a real codex, claude, Shipcraft or gh.

- `crates/orq-core/tests/replay_same_head.rs`:
  - Copy, unchanged, every line of the locked `crates/orq-core/tests/run_with_fixes.rs` before its first `#[test]`. That is the `#![allow(dead_code)]` line, the fakes, `JournalFake`, `Probe`, the `contract` module line, `FixFake` and its three port fakes, and every helper, `interrupted` included.
  - Then copy its `fn after_fix`, unchanged. It sits between the criterion 15 and criterion 16 tests.
  - If a copied helper needs another one defined later in that file, copy that one too, unchanged. (Measured: the part before the first `#[test]` plus `after_fix` builds alone.)
  - Copy no `#[test]` function.
  - An interrupted end is the locked helper: `interrupted(&fix_start("002", n, 1, reason, head, true), 1)`.
- `crates/orq-adapter-shipcraft/tests/protected_dot_slash.rs`:
  - It uses the locked `fixtures/run_support.rs` through `#[allow(dead_code)] #[path = "fixtures/run_support.rs"] mod support;`.
  - It imports `orq_adapter_shipcraft::ShipcraftCli`, `orq_core::*` and `support::*`, as `shipcraft_fix.rs` does.
  - `cli(c)` is as in the locked `shipcraft_fix.rs`: `ShipcraftCli::with_program(&c.project, &c.root.join("missing-program"))`.

## Acceptance criteria (countable)

In `orq-core` (`crates/orq-core/tests/replay_same_head.rs`). The names come from `run_with_fixes.rs`:
- the constants `H`, `N`, `F1`, `B`, `LOCK`, `CI_DESC`, `REVIEW_DESC` and `U`;
- the helpers `ci()`, `review()`, `cap`, `missing`, `missing_refusal`, `baseline_rows`, `fix_start`, `fix_end`, `interrupted`, `set_rows`, `fixing`, `FixFake::new`, `without_progress` and `JournalFake::released`.

The base of every case:
- `f = after_fix(false)`;
- `f.lookup = queue(vec![Ok(Some(pr(PrState::Open, F1, None)))])` (the fix commit is pushed, so there is no `pr` call);
- `f.sessions = queue(vec![Err(missing())])`;
- the statuses the criterion gives;
- `JournalFake::new(&f)` with `set_rows` of the case's rows, and `FixFake::new(&f)`.

"The CI-then-review rows" are `baseline_rows("002")`, then:
- `fix_start("002", 1, 1, FixReason::Ci, H, true)`;
- `interrupted(&fix_start("002", 1, 1, FixReason::Ci, H, true), 1)`;
- `fix_start("002", 2, 1, FixReason::Review, H, true)`;
- `fix_end("002", 2, 1, AttemptResult::Ok, Some(F1), None)`.

"The review-then-CI rows" are the same with the reasons swapped: attempt 1 is `FixReason::Review` at `H` (interrupted), and attempt 2 is `FixReason::Ci` at `H` (`AttemptResult::Ok`, `F1`).

1. The review cap holds after two rows at one head (case A). The CI-then-review rows, with `f.statuses = queue(vec![Ok(review())])`:
   - the result is exactly `Err(cap(FixReason::Review, F1))`;
   - progress is exactly `orq: item 002: A title`, `orq: resuming item 002 at pr on item/002-rounds-and-sha`, `orq: pr #13 U at F1`, `orq: ci passed at F1: on this machine: CI passed` and `orq: review requested changes at F1: <REVIEW_DESC> (round 2 of 2)`;
   - `f.count("run")` is 0;
   - no call starts with `review:` or `ci_record:`, and no call is `brief:Green`;
   - `j.rows` is empty, and `j.released()` holds.

   Today this fails: progress shows `(round 1 of 2)`, and a fix session starts.
2. A CI pass at a head resets the CI count, even when an older row at that head was `ci` (case B). The CI-then-review rows, with `f.statuses = queue(vec![Ok(ci())])`:
   - the result is exactly `Err(missing_refusal(F1))`;
   - progress is exactly 5 lines: `orq: item 002: A title`, `orq: resuming item 002 at pr on item/002-rounds-and-sha`, `orq: pr #13 U at F1`, `orq: ci failed at F1: <CI_DESC> (round 1 of 2)` and `orq: fix started: claude (ci round 1 of 2) at F1`;
   - `f.count("run")` is 1, and `f.count("pr")` is 0;
   - `without_progress(&f)` holds `ci_record:/work/project/.git/worktrees/wt:/work/project/.git:item/002-rounds-and-sha:F1`;
   - `j.rows` holds two rows. The first is a start with key `(002, Fix, 3)`, `lock()` `Some(LOCK)` and `fix()` `Some((FixReason::Ci, F1))`. The second is an end with result `AttemptResult::Failed`;
   - `j.released()` holds.

   Today this fails: it is the CI cap refusal with `(round 2 of 2)`.
3. The CI cap holds when the newest row at a head is `ci` (case E). The review-then-CI rows, with `f.statuses = queue(vec![Ok(ci())])`:
   - the result is exactly `Err(cap(FixReason::Ci, F1))`;
   - progress is exactly `orq: item 002: A title`, `orq: resuming item 002 at pr on item/002-rounds-and-sha`, `orq: pr #13 U at F1` and `orq: ci failed at F1: <CI_DESC> (round 2 of 2)`;
   - in `without_progress(&f)`, the only call after `statuses:F1` is `journal:release`;
   - `f.count("run")` is 0, `j.rows` is empty, and `j.released()` holds.

   Today this fails: progress shows `(round 1 of 2)`, and a fix session starts. A GREEN that lets a review row win at a head fails it too.
4. Rows at older heads still count (case C; a control that passes today and must keep passing). The rows are `baseline_rows("002")`, then:
   - `fix_start("002", 1, 1, FixReason::Review, N, true)` and `fix_end("002", 1, 1, AttemptResult::Ok, Some(H), None)`;
   - `fix_start("002", 2, 1, FixReason::Ci, H, true)` and `interrupted(&fix_start("002", 2, 1, FixReason::Ci, H, true), 1)`;
   - `fix_start("002", 3, 1, FixReason::Ci, H, true)` and `fix_end("002", 3, 1, AttemptResult::Ok, Some(F1), None)`.

   With `f.statuses = queue(vec![Ok(review())])`:
   - the result is exactly `Err(cap(FixReason::Review, F1))`, with the last progress line `orq: review requested changes at F1: <REVIEW_DESC> (round 2 of 2)`;
   - `f.count("run")` is 0, `j.rows` is empty, and `j.released()` holds.

   A GREEN that replays only the newest row of all, instead of the newest row of each head, fails it.
5. Rows at one head that are not next to each other count once (fact 8). The rows are `baseline_rows("002")`, then:
   - `fix_start("002", 1, 1, FixReason::Review, H, true)` and `interrupted(&fix_start("002", 1, 1, FixReason::Review, H, true), 1)`;
   - `fix_start("002", 2, 1, FixReason::Ci, N, true)` and `interrupted(&fix_start("002", 2, 1, FixReason::Ci, N, true), 1)`;
   - `fix_start("002", 3, 1, FixReason::Review, H, true)` and `fix_end("002", 3, 1, AttemptResult::Ok, Some(F1), None)`.

   With `f.statuses = queue(vec![Ok(ci())])`:
   - the result is exactly `Err(missing_refusal(F1))`;
   - progress holds `orq: ci failed at F1: <CI_DESC> (round 1 of 2)`, then `orq: fix started: claude (ci round 1 of 2) at F1`;
   - `j.rows` holds two rows: a start with key `(002, Fix, 4)` and `fix()` `Some((FixReason::Ci, F1))`, then an end with result `AttemptResult::Failed`.

   Today this fails: it is the CI cap refusal with `(round 0 of 2)`. A GREEN that collapses only adjacent rows fails it too.
6. An interrupted row at an older head still counts (fact 8; a control that passes today and must keep passing). The rows are `baseline_rows("002")`, then:
   - `fix_start("002", 1, 1, FixReason::Review, N, true)` and `interrupted(&fix_start("002", 1, 1, FixReason::Review, N, true), 1)`;
   - `fix_start("002", 2, 1, FixReason::Ci, H, true)` and `fix_end("002", 2, 1, AttemptResult::Ok, Some(F1), None)`.

   With `f.statuses = queue(vec![Ok(review())])`:
   - the result is exactly `Err(cap(FixReason::Review, F1))`, with the last progress line `orq: review requested changes at F1: <REVIEW_DESC> (round 2 of 2)`;
   - `f.count("run")` is 0, `j.rows` is empty, and `j.released()` holds.

   A GREEN that skips interrupted rows fails it.

In `orq-adapter-shipcraft` (`crates/orq-adapter-shipcraft/tests/protected_dot_slash.rs`), in `Case::new("dot-slash")`:

7. Leading `./` in tokens.
   - The test writes `.shipcraft.toml` with three lines: `test_globs = ["crates/*/tests/**"]`, `test_command = "./scripts/test-junit.sh {junit}"` and `check = "sh ././lint.sh ./.hidden.sh ../up.sh ./"`.
   - It gives `protected` the paths `scripts/test-junit.sh`, `lint.sh`, `.hidden.sh`, `up.sh`, `src/lib.rs`, `sh` and `crates/a/tests/ok.sh`. The result is exactly `scripts/test-junit.sh`, `lint.sh`, `.hidden.sh`, `sh` and `crates/a/tests/ok.sh`, in that order.
   - `protected(&[])` is `Ok(vec![])`.

   Today this fails: the result is `sh` and `crates/a/tests/ok.sh` only.

Which case is which rule's boundary (red.md's "two cases per rule"):
- criterion 4 is criterion 1's boundary (the newest row of each head, not of all rows);
- criterion 3 is criterion 2's boundary (the newest row decides, so a review row does not always win);
- criterion 5 is choice 1's "anywhere in the range" boundary, and criterion 6 is the boundary for interrupted rows;
- in criterion 7, `././lint.sh`, `./.hidden.sh`, `../up.sh` and `./` are its boundaries.
No other case is needed.

### Locked cases the change could affect

Facts 4 and 6 ran them all with both changes. Each keeps passing:
- `run_with_fixes.rs` criterion 5 (`no_round_matches_resumable_results_progress_ports_and_rows`): no fix rows, so nothing is replayed.
- `run_with_fixes.rs` criterion 14 (`journal_replay_counts_rounds_since_last_green_and_open_attempt_repeats`).
  - Its sub-cases are `n` 0 to 7 in the loop, (a) to (h) in item 015.
  - Each has at most one `fix` row of item 002 after the last green start: (b) one at `H`, the head now judged; (c), (e) and (f) one at `N`; (d) one before the last green start; (g) one of item 901; (h) one before this run's green start; (a) none.
  - So no head has two rows, and choice 1 changes nothing. (c)'s second run reads the same rows.
- `run_with_fixes.rs` criterion 16 (`resume_after_fix_uses_successful_commit_preserves_dirty_and_open_lock_rules`).
  - The sub-cases with fix attempt 2 at `F1` (`n == 3` and `n == 4` in the loop) hold two rows, at `H` and `F1`. `F1` is the head now judged, so it is passed over as before, and `H` has one row.
  - The other sub-cases have one row.
- `run_with_fixes.rs` criteria 6 to 13 and 15.
  - A fresh run replays nothing: every row it reads comes before this run's green start, and the loop never replays again.
  - Criterion 15's one row is at the head now judged.
- `run_resumable.rs`, and every entry point older than `run_with_fixes`: the fix hook is `None` (`resumable(…, None, …)` in `pr/journaled/resumable.rs`), so `replay` returns at once.
- `crates/orq-cli/tests/run_fix.rs` criterion 24's second run replays one row, `(ci, G1)`, while it judges `Fx`; no head has two rows. Criteria 23, 25 and 26 are fresh runs.
- `crates/orq-adapter-shipcraft/tests/shipcraft_fix.rs` criterion 19 (`protected_globs_tokens_boundaries_and_bad_config`).
  - Its tokens are `scripts/test-junit.sh`, `sh`, `run-tests.sh` and `lint.sh`, none with a leading `./`.
  - Its `{junit}` path still matches nothing, because `{junit}` is dropped before the `./` rule.

## Expected size

7 new test cases, one per criterion, and no changed case. That is well under the limit of 40. The budget per criterion is at most 8 cases:
- criteria 1 to 6: 1 each in `replay_same_head.rs`;
- criterion 7: 1 in `protected_dot_slash.rs`.

Case D has no test on purpose (choice 2), so a later item that counts every row changes no locked test.

The RED may split a criterion's asserts into more cases within that budget. It changes no locked file. If it cannot cover a criterion within that, it stops before `shipcraft red` and reports.
