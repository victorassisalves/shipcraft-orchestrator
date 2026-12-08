# Item 038: `orq run` closes the wrong-test repair's gaps: no PR after a report, signals and `--pack` (0.2 Flow)

Area: run, cli, resume, shipcraft, git, journal

The second slice of AGENTS.md's wrong-test repair (item 037). orq never opens a PR for a GREEN that left a report, readable or not: not when the report is still at the top of the checkout (tracked, untracked or ignored), and not when orq kept it but its journal row is missing. A test locks the merged fix that keeps a staged report out of the stash. A signal during the repair names the stash and the report. The repair runs under `--pack`, with a repair RED's pack.

Status: draft by Claude for the RED. Victor delegated the delivery of the 0.2 items autonomously. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: this slice takes the task's points 1 to 4: no PR after a report, a locked test for fac3229, a signal during the repair, and `--pack` (18 new cases, one locked case edited). Point 5 (a restart that starts a new repair RED, item 037's list) and point 6 (recording the redo commit, item 037's Limits) move to item 039, with the rule for point 5 decided here. Point 7 (a fix session's report, `--replace`) moves to item 039 too.
- choice 2: orq reads the report itself before it opens a PR. On a restart with repairs on, the behavior lane and no repair under way:
  - a report among the dirty paths is read before item 013's rule (b) (step 0);
  - on the pr path, `<root>/orq-wrong-test.json` is read, then the kept report of the item's last GREEN attempt is looked up.
  - A report there, readable or not, is a new refusal, R2. No row changes. W2's row stays `refused` (item 037 criterion 12 (b) pins it).
- choice 3: `WrongTestStore` gains one default-bodied method, `kept_report`, so orq can see a report it kept but never recorded (a stop or a crash between `keep_report` and the `wrong_test` row).
- choice 4: the review fix fac3229 (`GitCli::stash_push` resets the report's index entry) gets two control cases: one in the adapter, one end to end in the binary. They pass at RED.
- choice 5: a signal during the repair gets a new pure refusal, `interrupted_repair_refusal`. It names the stash, the report and, once printed, the repair commit. The watcher learns them from the set-aside line and the `orq: red repaired` line. The journal already names the stash in the repair RED's start row (item 037 step 3). No key is added.
- choice 6: the repair runs under `--pack`. W14 is gone. The repair RED's prompt is a RED pack with the GREEN's report and the repair lines (`Pack::with_repair`). Every GREEN pack gains the report lines (`Pack::with_wrong_test_report`) when repairs are on.
- choice 7: under `--pack`, the repair RED's start row is still written right after the set-aside (item 037 step 3, so the stash id is durable before anything can stop), and the pack is built after item 037's clean-tree check and brief read. So red 2's start row records pack `none` and no guides; the pack's version is in its `orq: pack <v> for red:` line and its kept file. A pack failure is a repair stop (W0, or item 018's size or NUL What and Why) whose Next names the stash. It is not item 018's "run again without --pack".
- choice 8: one locked case changes in place, under its own name: sub-case 4 (W14) of item 037's criterion 12 is removed. Items 007 (choice 14), 032 (choice 9) and 036 (criteria 14 and 15) changed locked cases in place; the hook allows an in-place change of a test whose lock is closed (item 007 fact 1), and Shipcraft's CI accepts it (item 007 fact 8). No case is renamed. The edited function counts toward this item's cases.
- choice 9: the interface is additive: two `Pack` builders and one pure function in `orq-core`, and one default-bodied port method. No journal key, no flag.
- choice 10: the Area line lists every area this item changes (`cli` for the watcher, `resume` for the guard, `git` for the adapter test, `journal` for `kept_report`), as item 037 did. The task gave `run, shipcraft`; item 023's area lock matches names exactly.

Open decisions for Victor, raised in the PR:
- (a) R2 is a new text, not item 037's R1. R1 names a GREEN attempt and a test from a `wrong_test` row; after W2 or a crash there is no such row. R2 has two forms: the report at the top of the checkout, and the kept report with no row.
- (b) under `--pack`, red 2's start row records pack `none` (choice 7). The alternative, the pack before the row, keeps item 018's per-row version but leaves no row that names the stash on a pack failure, and builds the pack before the clean-tree check.
- (c) `kept_report`'s default body is `Ok(None)`: a `WrongTestStore` that does not implement it never refuses there. Only `JournalFiles` is used by `orq run`, and it implements it.
- (d) the move of points 5, 6 and 7 to item 039, with the rule for point 5 fixed now: a repair RED that a restart starts for the same `wrong_test` row counts as the same repair, so `repairs_since_red` counts distinct reporting GREENs, not repair RED starts.
- (e) one locked case changes in place (choice 8), with the precedents above.

The file is `docs/items/item-038-wrong-test-repair-gaps.md`, so the branch is `item/038-wrong-test-repair-gaps`.

Sources. AGENTS.md (the repair and its stop paths), `.shipcraft/briefs/red.md` ("two cases per rule", passing controls), item 037's file (its Limits list this slice) and its merged code and tests, item 020's file (the structure), and the code of items 008 (signals, `interrupted_refusal`, the watcher), 013 (`resume_at`, rules (b), (d) and (d2)), 015 (the good-fix bypass) and 018 (packs, `PACK_NEXT`, `with_green_report`), read at 48513d9. spec-05 says an item whose last row is a `wrong test` end waits for a person. Items 001 to 037 are on main at 48513d9 (v0.12.0).

## Discovery card

- Problem:
  - A GREEN that leaves an unreadable report and commits gets W2. Its end row is `refused`, so no repair is pending. The same holds after a crash between the GREEN's exit and step 9a: the GREEN's row ends `interrupted`. If its commit closed the lock:
    - with the report untracked (the usual case), a restart meets item 013's rule (b), whose Next says `git stash push --include-untracked`. Following it hides the report, and the next restart opens the PR;
    - with the report ignored or committed, a restart resumes at pr and opens the PR at once (fact 3).
  - `keep_report` moves a readable report out of the checkout before the `wrong_test` row is written. A failed append (W0) or a crash between the two leaves no row and no file at the top. With the lock closed, a restart opens the PR.
  - Item 015's good-fix bypass reaches pr the same way.
  - fac3229 (merged in PR 54 after the GREEN) has no locked test. A GREEN that stages the report (`git add -A`) would bring it back with the restore, and the next GREEN would stop at W13.
  - A signal during the repair writes item 008's refusal. Its Next says to `git branch -D` and does not name orq's stash.
  - `orq run --pack` refuses every report (W14), and the GREEN's pack does not say how to report.
- Success signal, in a temporary git repository with fake `shipcraft` and `codex`:
  - A codex GREEN commits, the hook closes the lock, and the GREEN leaves `[]` in an untracked `orq-wrong-test.json`. `orq run` refuses W2. A second `orq run` refuses R2 (not item 013's dirty-tree refusal), never calls `shipcraft pr`, and writes no row. The same with the report git-ignored.
  - A GREEN that runs `git add -A` after it writes the report gets the repair end to end. No commit holds the report.
  - SIGINT during the repair RED exits 130 with a refusal that names `<S>` and the kept report. The journal holds the repair RED's start row with `<S>`, then its `interrupted` end. A second `orq run` refuses item 037's R1 with `<S>`.
  - In the core, a run with packs repairs the test, and the repair RED's prompt is its pack's text.
- Out of this item (item 039 and later): see Limits.
- Process:
  - The RED session writes the new test files and the stubs in `orq-core`: `Pack::with_wrong_test_report` and `Pack::with_repair` return `self` unchanged; `interrupted_repair_refusal` is `unimplemented!()`; `WrongTestStore::kept_report` has its default body (`Ok(None)`), and `JournalFiles` does not implement it yet. No new crate; `architecture/blueprint.toml` and `Cargo.toml` files do not change.
  - The RED also edits one locked test: it removes sub-case 4 from `committed_unreadable_stale_and_pack_reports_never_stage_the_reporting_green` in `crates/orq-core/tests/run_repair.rs` (choice 8, "Locked cases").
  - It may stop without committing. orq then runs `shipcraft red` and commits `test: RED for item 038` (item 006). If the RED commits, the tests, the stubs, the edited test and the lock go in one commit.
  - The RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings` before `shipcraft red` (AGENTS.md).

## Measured for this item

Checked on 2026-12-08 (UTC) on macOS 27.2 with git 2.54.0 (Apple Git-157). Facts 1 and 2 ran in a throwaway repository under the session's scratch folder, deleted afterwards; two reviewers replayed fact 1 independently with the same output. Nothing ran in the real checkout but reads. No agent, no `shipcraft` and no `gh` ran. Item 037's facts 1 to 6 still hold; they are not repeated.

1. A staged report, moved away, and the stash.
   - After `git add -A` with `f` changed, `g.txt` and `u.txt` new and `orq-wrong-test.json` written, `git status --porcelain` printed `M  f`, `A  g.txt`, `A  orq-wrong-test.json`, `A  u.txt`. After the report was moved out of the checkout (as `keep_report` does): `AD orq-wrong-test.json`.
   - Without a reset (before fac3229): `git stash push --include-untracked` took it. `git stash show --include-untracked --name-status` listed `A orq-wrong-test.json`, and `git stash apply` brought it back as `A  orq-wrong-test.json`.
   - With `git reset -q -- ':(top,literal)orq-wrong-test.json'` first (fac3229): exit 0, and `git status --porcelain` printed `M  f`, `A  g.txt`, `A  u.txt`. The push left a clean tree. The stash listed `f`, `g.txt`, `u.txt`. In a second run with only `f` and `g.txt` staged beside the report, `git diff --name-only 'stash@{0}^1' 'stash@{0}^2'` (the index the push saved) printed `f` and `g.txt`: staged work stays staged in the stash. `git stash apply` gave ` M f`, `A  g.txt`, `A  u.txt`, and no report.
   - The same reset with no index entry for the report: exit 0, nothing printed.
   - A staged `docs/orq-wrong-test.json` is not matched by the `:(top,literal)` pathspec: it went into the stash and came back as `A  docs/orq-wrong-test.json`.
2. A git-ignored report. With `orq-wrong-test.json` in `.gitignore` and `[]` in the file, `git status --porcelain=v1 -z --untracked-files=all --no-renames` (`changed_paths`) printed nothing, and `git stash push --include-untracked` printed `No local changes to save` and left the file.
3. The code (read at 48513d9):
   - `GreenFacts::check` (`crates/orq-core/src/lib.rs`, step 9a) refuses W2 on an unreadable report before it looks at commits, so W2 also follows a GREEN that committed. Its Why is `error_detail(&e)` then `; orq commits no GREEN that left a report`, for every `ToolError` kind. The open GREEN attempt then ends `refused` (`rows.close`).
   - `resume` (`resumable.rs`) reads `changed_paths`, `changed_since`, `shipcraft status` and, on the behavior lane, the lock facts, before item 015's bypass and before `resume_at`. A rule (b) refusal returns before item 037's guard. Rule (b)'s Next is `look at git status on <branch>; set the changes aside with git stash push --include-untracked (git stash list keeps them), then run orq run again`.
   - `pending_repair` (`repair.rs`) needs a green end row `WrongTest`. `repairs::guard` returns `Guard::None` at once when it is `None`, also for `ResumeAt::Pr`. So nothing reads the report on the pr path.
   - `resume_at` gives `ResumeAt::Pr { lock: Some(L) }` on the behavior lane only when HEAD's commit changed `L` (rule (d)); a commit after that is rule (d2), a refusal. The mechanical lane gives `Pr { lock: None }`.
   - Item 015's bypass (`last_good_fix` in `resumable.rs`) needs a clean tree and no open lock, and gives `ResumeAt::Pr` without `resume_at`; the guard's pr branch already sees it. A fix start row's lock is optional (`fix_start(..., false)` in the locked tests).
   - Item 037's repair (`repairs.rs`): the `orq: green reported a wrong test` line, then `keep_report` (moves the file), then `end_wrong_test` (the row). A failed append is W0 with no row; the file is already in the item folder.
   - Item 037's locked criterion 18 (e) is a `Pr` decision with a pending repair and asserts no `report:` call at all. No locked resume case has `orq-wrong-test.json` in its first dirty read (`run_repair.rs` criterion 13's resume read is `[]`), and no `orq-cli` resume case writes the file.
   - The watcher (`orq-cli` `main.rs`): `agents.stop_session()` gives `(Phase, &'static str)`, the agent's name (`codex`). Then the refusal is item 015's, item 009's or item 008's `interrupted_refusal`, from what `follow()` kept of the progress lines (`BRANCH`, `PR_STAGE`, `FIX_ROUND`). No line of the repair is followed today. `BRANCH` is set in `--worktree` runs too.
   - The set-aside line is `orq: set aside: stash <S>; report kept at <P>` or `orq: set aside: nothing to stash; report kept at <P>` (pinned by item 037 criteria 9 and 20). `<P>` is always the kept path: a failed `keep_report` stops (W0) before the line. "Nothing to stash" also covers a push whose entry orq did not find (`Kept::Unrecorded`).
   - After `orq: red repaired: lock <L> at <H>`, step 10 runs `git stash apply <S>`, a list read and a drop, then prints `orq: restored: stash <S>`.
   - The repair RED's start row (step 3) carries `"repair": {"stash": <S> | null}`. The watcher's `end_open_attempt_bounded` ends it `interrupted`.
   - Packs: `Pack::with_green_report(&str)` exists for `Red` (item 018), cut at 32,768 bytes, pinned by `pack.rs` case 9. `make_pack` refuses with `PACK_NEXT` ("run the same orq run command again without --pack … orq goes on with the item"). It leaves the pack's version and guides pending; `begin_row` takes them. On item 018's main RED the order is the `started` line, the pack and its line, the start row, the session.
   - W14 is in `repairs.rs`. Only `crates/orq-core/tests/run_repair.rs` criterion 12 sub-case 4 asserts it.
   - In `orq-cli`, only `run_pack.rs` passes `--pack`, for a mechanical item. No locked case builds a GREEN pack with repairs on. `run_with_packs.rs` never calls `with_repairs`.
   - `JournalFiles::keep_report` writes `<common_dir>/orq/items/<item>/wrong-test/green-<attempt>.json` and refuses an unsafe item id with `Failed { what: "orq-wrong-test.json", detail: "item id <id> cannot name a folder" }`.

## Choices

1. Scope (Status choice 1). Points 1 to 4 need 18 cases. Point 5 (a new repair RED on restart) needs a port that reads the kept report's text, the counting rule of open decision (d), and new texts for three locked sub-cases of item 037's criterion 18. Point 6 (record the redo commit) changes W11's pinned Next ("orq run refuses an item whose GREEN reported a wrong test once its lock closed", criteria 17 (b) and 19 (d)). Both change the resume guard, so they belong in one later item.
2. The report file is the fact, as it is after a GREEN (item 037 choice 4). Reading it covers W2, a crash before step 9a, and the good-fix bypass in one place. A new W2 row was rejected: item 037 criterion 12 (b) pins `refused`, and a crash writes no row at all.
   - It is read only when no repair is pending. With a pending repair, item 037's guard (R1) stands, and its locked case reads nothing.
   - It is read only on the behavior lane. The mechanical lane has no lock, no GREEN prompt lines, and no report. On the pr path the gate is the lane, not the decision's lock: a fix start row's lock is optional, so the bypass may carry `None`. R2 names no lock path for the same reason.
   - Step 0 reads a report among the dirty paths before rule (b). Rule (b)'s locked Next tells a person to stash the tree, which would hide the report. Step 0 runs only with no open lock and a lock among the branch's changes, so it never meets a GREEN that is still running its lock (rule (b) keeps those). "Among" and not "exactly": a report beside other changes would otherwise go to rule (b) too. It also reads a report among the committed paths: rule (d2) refuses before the pr decision, and its Next ("drop them") would drop a committed report unseen.
3. The kept report (Status choice 3). The window between `keep_report` and the row is short, but a failed journal append reaches it without a crash. The lookup is a fact read like the others: the item's highest green attempt `k`, when its end row is not `wrong_test`. A later GREEN's start makes `k` a later attempt, so a finished repair never trips it. A read error is the resume's tool refusal, as every other fact read.
4. R2's Next follows rule (d2). It never tells a person to stash the file, and it does not send a committed report to `shipcraft pr`: no fact shows that `shipcraft pr` accepts a head the hook did not judge.
5. The staged-report fix needs no code. Its cases are controls (red.md: passing controls are locked as controls). The adapter case pins the moved-then-staged state `AD` (fact 1), since `keep_report` moves the file before the push. It asserts what the stash and the restored tree hold, and never that a restored file "stays staged" beyond what fact 1 measured.
6. The signal.
   - The watcher keeps `<S>` (or none) and `<P>` from the set-aside line, and `<H>` from `orq: red repaired: lock <L> at <H>` while it holds them. It forgets all three at `orq: restored: stash ` or `orq: green started: `. Those are the only two ways out of the repair that keep running. A stop ends the process.
   - The repair state is checked first in the watcher. `PR_STAGE` and `FIX_ROUND` are never set while it is kept.
   - While it has them, a signal writes `interrupted_repair_refusal`. Its Next never promises what a restart will say: item 013's rules (b) and (f) come before item 037's guard. It says what holds the GREEN's work and when `orq run` restores it.
   - After `orq: red repaired`, the restore may have run: the Next says not to stash the tree.
   - "Nothing to stash" is worded as item 037's K2: orq recorded no stash, and an entry with orq's message, if listed, is it.
   - The journal needs nothing new: the start row already names `<S>`, and `pending_repair` reads it.
7. The pack (Status choices 6 and 7).
   - `with_repair` builds on `with_green_report`: the pack's report block stays item 018's, and the repair lines are item 037's `RepairPrompt` lines. The prefix does not change, so a repair RED's pack shares its stable bytes with the RED's. Item 037's Limits announced `with_repair(test, lock)`; here the test reaches the pack through `with_green_report`'s `Test:` line, and `with_repair` takes the lock and the RED commit.
   - Its first line says `This RED session is repairing a locked test …`. The CLI fakes route on `repairing a locked test` (item 037 criterion 20), and a person reading a kept pack sees what it was.
   - The GREEN's pack gains the three report lines only through `with_wrong_test_report`, given when repairs are on. `run_with_packs.rs` stays byte-for-byte.
   - Item 037's order stays: the start row (step 3), the clean tree and the brief (step 4), then `orq: repair red started:`. The pack comes after that line and before the session, as item 018's packs come after their `started` line. So the pack never reads a tree the stash left dirty (W5 stops first), and the stash id is in a row before any pack read.
   - The repair's extras reach `make_pack` as one value (or the pack is built beside it), so clippy's `too_many_arguments` stays quiet. The repair pack leaves nothing pending for a later row: GREEN 2's row records GREEN 2's pack.
8. Locked cases. Only item 037 criterion 12's sub-case 4 is removed. Its rule (W14) no longer exists, and criterion 9 here covers `--pack`. The function keeps its name, which still says "pack"; the mismatch is accepted, as item 007 accepted its own.

## Behavior

### The restart (`orq-core`, `run_with_fixes` with `with_repairs`)

In `resume` (item 013), with `with_repairs` given, the item's lane `Behavior`, and `pending_repair(rows, id)` `None`:

0. Right after step 1's facts and before item 015's bypass and `resume_at`: when `shipcraft status` lists no open lock, a lock path (`is_lock_path`) is among the committed paths, and `orq-wrong-test.json` is among the dirty paths or among the committed paths: `files.read(<root>)`, once.
   - `Ok(Some(report))`: refusal R2 (report).
   - `Err(e)`: refusal R2 (unreadable).
   - `Ok(None)` (for example a tracked report deleted in the tree): as today (rule (b)).
   - With an open lock, or no lock among the committed paths: no read, as today.
   - On rule (d2)'s facts (a clean tree, the lock closed before HEAD), a report that a later commit holds is read here, before `resume_at`, so rule (d2)'s Next ("or drop them") can never drop a report unread. A report among the committed paths that the tree deleted reads `Ok(None)` and goes on as today.
1. After the decision, when it is `ResumeAt::Pr`, from `resume_at` or from item 015's bypass: `files.read(<root>)`, once, before the item's lines.
   - `Ok(Some(report))`: refusal R2 (report).
   - `Err(e)`: refusal R2 (unreadable).
   - `Ok(None)`: the kept report. `k` is the item's highest `green` attempt number in the rows (start or end). When there is one and no end row of green `k` is `WrongTest`: `store.kept_report(<common dir>, <id>, k)`, once.
     - `Ok(Some(path))`: refusal R2 (kept).
     - `Err(e)`: the resume's tool refusal (item 013's `after.tool(e)`, as a failed `changed_paths` read).
     - `Ok(None)`: today's resume, unchanged.
2. Nothing starts and no row is written in any refusal. Open attempts were already ended `interrupted` (item 013 step 7), as today.
3. `pending_repair` is `Some`: item 037's guard (R1), unchanged. No read.
4. Any other decision, the mechanical lane, `Decision::Merged`, or no `with_repairs`: unchanged. No read.

R2. `<root>` is the checkout's top folder as W13 shows it, `<id>` and `<branch>` as today. Control characters are dropped from `<root>`, `<test>`, `<detail>` and `<path>`.
- R2 (report) and R2 (unreadable):
  - What: `item <id> has orq-wrong-test.json at the top of <root>, and its lock closed on <branch>`
  - Why, report: `the file reports <test> as a wrong test; orq opens no PR for a GREEN that reported a wrong test`
  - Why, unreadable: `<detail>; orq opens no PR for a GREEN that left a report`, where `<detail>` is `error_detail(&e)`, as W2's Why words it.
  - Next: `read <root>/orq-wrong-test.json; as AGENTS.md says after a GREEN commit, repair the test by hand on <branch>, or open the new RED on a new branch; orq never rewrites <branch>; never set the file aside with git stash: orq would no longer see it and would open the PR; if the locked tests are right after all and no commit holds the file, move it out of the checkout and run orq run again`
- R2 (kept), `<path>` the kept report's path and `<k>` the attempt:
  - What: `item <id> has a kept wrong-test report of green attempt <k>, and its lock closed on <branch>`
  - Why: `orq kept it in <path>, and the journal has no wrong_test row for it (a stop or a crash came in between); orq opens no PR for a GREEN that reported a wrong test`
  - Next: `read <path>; as AGENTS.md says after a GREEN commit, repair the test by hand on <branch>, or open the new RED on a new branch; orq never rewrites <branch>; if the locked tests are right after all, delete <path> and run orq run again`

### The signal during a repair

`interrupted_repair_refusal(signal, session, branch, stash, repaired, report)` (pure, in `crates/orq-core/src/repair.rs`, exported through `pub use repair::*`). Control characters are dropped from the agent's name, `branch` and `report`.
- What: `orq run was interrupted`
- Why:
  - `session` `Some((phase, agent))`: `orq got <signal> during the <phase name> session (<agent>) of the wrong-test repair and stopped that session's process group`;
  - `None`: `orq got <signal> during the wrong-test repair, while no agent session ran`.
- Next, by `(stash, repaired)`:
  - `(Some(<S>), None)`: `the GREEN's work is in stash <S> and its report in <report>; the repair RED's changes, if any, are in the working tree; finish the repair by hand on <branch> as AGENTS.md says (fix the test from the report, run shipcraft red --redo and commit the test with the lock), then run orq run again: once a redo commit of the lock is at HEAD and the tree is clean, it restores <S> and starts a new GREEN; in any other state it refuses, and <S> keeps the GREEN's work until you git stash apply <S> yourself`
  - `(None, None)`: `orq recorded no stash of the GREEN's work (if git stash list shows an entry on <branch> whose message ends "set aside for a wrong-test repair", that entry is it), and its report is in <report>; the repair RED's changes, if any, are in the working tree; finish the repair by hand on <branch> as AGENTS.md says (fix the test from the report, run shipcraft red --redo and commit the test with the lock), then run orq run again: once a redo commit of the lock is at HEAD and the tree is clean, it starts a new GREEN; in any other state it refuses`
  - `(Some(<S>), Some(<H>))`: `the repair commit <H> is on <branch>, and orq was restoring stash <S>; the GREEN's report is in <report>; if git stash list still shows <S> and git status is clean, run orq run again: it restores <S> and starts a new GREEN; otherwise the restore ran: do not stash the working tree; check git status, drop the entry once its changes are in the tree (git stash drop stash@{<n>} with the n git stash list shows for it), finish the GREEN by hand (its commit closes the lock) and open the PR with shipcraft pr`
  - `(None, Some(<H>))`: `the repair commit <H> is on <branch>, and the GREEN's report is in <report>; run orq run again: it starts a new GREEN from the repair commit`

The watcher (`orq-cli`):
- `follow()` checks the repair lines first:
  - `orq: set aside: stash <S>; report kept at <P>`: the text between `orq: set aside: stash ` and the first `; report kept at ` must parse as a `Sha`, else nothing is kept; `<P>` is the rest of the line. Kept: `(Some(<S>), <P>)`, and no `<H>`.
  - `orq: set aside: nothing to stash; report kept at <P>`: kept `(None, <P>)`, and no `<H>`.
  - `orq: red repaired: lock <L> at <H>`, while a repair state is kept: `<H>` is the text after the last ` at `, kept when it parses as a `Sha`.
  - A line that starts with `orq: restored: stash ` or `orq: green started: ` forgets the repair state.
- On a signal, with a repair state and a branch kept, the refusal is `interrupted_repair_refusal(<name>, <stop_session's result>, <branch>, <S>, <H>, <P>)`. Otherwise it is as today. Item 017's worktree line still comes first.
- The exit code (128 + n), the stop of the session, the `interrupted` end row and the run lock are as today (item 008).

### The repair under `--pack` (`orq-core`)

`Pack` (pure):
- `with_wrong_test_report()`: on a `Green` pack, the attempt part gains item 037's three GREEN lines (`PhasePrompt::with_wrong_test_report`'s), then an empty line, right before the `Environment variables (names only):` line. That is after the `Start from the RED commit …` line and its empty line when `with_red` was given. Other kinds: no change.
- `with_repair(lock, red_commit)`: on a `Red` pack, the attempt part is, in order, joined by `\n`:
  - `This RED session is repairing a locked test that a GREEN session reported wrong.`, an empty line;
  - with `with_green_report`: its block exactly as today (header, the report, `(cut at 32768 bytes)` when cut, the end line, an empty line);
  - item 037's four `RepairPrompt` lines, from `Lock <lock> is open, and the RED commit <red_commit> holds its tests. …` (`the RED commit at HEAD` when `red_commit` is `None`) to `If the repair needs a renamed or dropped case, … that needs a person.`, then an empty line;
  - the names line and `Do this phase only, and start no other session.`, as today.
  - Other kinds: no change.
- Neither builder changes `prefix()` or `guides()`. The order of builder calls does not matter.

The run, with `with_repairs` and `with_packs`:
- Each GREEN's pack is built with `.with_wrong_test_report()` added (item 018's `with_red` stays).
- W14 is removed: a report runs the repair as without `--pack`.
- Steps 1 to 4 are item 037's, unchanged: the set-aside and its line, the repair RED's start row (with pack version `none` and no guides), the clean-tree check (W5), then `briefs.brief(Phase::Red)` and its refusal (W4). The brief's text is not used, as on item 018's main RED.
- Step 5, after `orq: repair red started: <role>`: the repair RED's pack, as item 018 builds a RED pack (AGENTS.md, the blueprint, `.shipcraft/briefs/red.md`, the env names), with `.with_green_report("Test: <test>\n<reason>")` and `.with_repair(<L>, <R>)`. The reason is the report's, without a cut line: the pack cuts and marks the whole text. Then item 018's size and NUL checks, the keep, and the line `orq: pack <version> for red: <path>`. The session's prompt is the pack's text instead of `RepairPrompt`.
- A failure in that pack step stops the repair before the session. Red 2's attempt ends `failed` with no session, as W4 and W5 end it. The refusal:
  - a port error: W0 (`<what> failed during the wrong-test repair`, …) with `NEXT(kept)` (K1 when `<S>` was saved, K2 when not);
  - a size or NUL refusal: item 018's What and Why, with `NEXT(kept)` as its Next.
  - The GREEN's final message comes before it, as for every stop before step 5's session.
- Without `with_packs`, every step is item 037's.

## Limits and open points for later items (not tested here)

- Item 039, the resumed repair:
  - A restart before the redo commit still refuses R1. Item 039 starts a new repair RED from the kept report and the recorded stash. It needs a port that reads `green-<k>.json`, and the rule of open decision (d): a restarted repair RED for the same `wrong_test` row is the same repair.
  - Record the redo commit (for example on the repair RED's `refused` end row), so that a lock closed after a finished repair (W10, W11, or a GREEN finished by hand) opens the PR. Today R1 refuses and the Next says to open it by hand.
  - A fix session's report: the fix prompt has no report lines. R2 refuses a restart whose fix commit holds the file, but a fix in the same run does not read it.
  - `shipcraft red --replace` stays a refusal's Next.
  - A repair in the mechanical lane (no lock).
- A signal between `orq: green reported a wrong test` and the set-aside line gets item 008's refusal. After the `wrong_test` row, a restart names the stash (R1, K1 or K2) or meets item 013's dirty-tree refusal. Before that row, with the lock still open, the next GREEN meets W13 or rule (b); with the lock closed, R2 (kept) refuses.
- A signal after `orq: restored: stash <S>` and before the next `orq: green started:` gets item 008's refusal. The work is in the tree then, which that refusal describes.
- A signal while a restart restores `<S>` (item 037's `restore_on_resume`) gets item 008's refusal, which does not name `<S>`: that run prints no set-aside line. A partial apply leaves the tree dirty, and the next restart meets rule (b).
- A signal while `shipcraft red --redo` or the repair commit runs says `while no agent session ran`. The tree may be dirty; item 013's rule (b) or rule (f) then comes first on restart, as item 037's Limits say.
- The watcher's `<H>` variant (a signal after `orq: red repaired`) is tested only as a pure text: the restore runs real git with no point where a test can hold it.
- A person who deletes the report on purpose, or removes a kept worktree that held an untracked or ignored report (`git worktree remove --force` in `--worktree` or queue mode), lets the next run open the PR. orq cannot tell that from "the locked tests are right after all".
- After a crash, the GREEN's last row is `interrupted` and R2 writes no row, so `orq status` and the queue planner show the item as resumable. Each start refuses R2, as with item 037's R1; item 030 choice 7 keeps one `orq queue` from retrying it.
- A report that a commit holds, or that git ignores, while the lock is still open is W13 on restart. Its Next calls it "the report of an earlier session" and says to move it away, which drops the reporting GREEN's real report after a crash. Left as is.
- Under `--pack`, red 2's start row records pack `none` (choice 7). `orq report` shows no pack for the repair RED; its pack's line and kept file show it.
- Under `--pack`, item 018's cut covers the `Test:` line plus the reason, so a reason of nearly 32,768 bytes loses its last bytes there, and not without `--pack`. A report near that size can also make the repair pack too large when the GREEN's was not; that is the size stop above.
- The repair RED's pack keeps the report's text in `<common dir>/orq/items/<id>/packs/`, a second copy beside `wrong-test/green-<k>.json`.
- The repair under `--pack` is not run end to end in `orq-cli`: criteria 9 and 10 run it in the core. The CLI fake codex routes on `repairing a locked test`, which the pack's first line holds.
- The live check, a tiny one, by hand after the GREEN, recorded in the PR: criterion 13's flow in a throwaway clone with Shipcraft's real hooks and a fake `codex` (no real agent): the GREEN commits, the lock closes, the report stays untracked; the first `orq run` refuses W2, the second R2, and `git stash list` and the journal are unchanged.

## Frozen interface

```rust
// crates/orq-core (new public items; existing signatures do not change)

impl Pack {
    /// Item 038: a `Green` pack also says how to report a wrong test (item 037's three lines);
    /// no effect on another kind.
    pub fn with_wrong_test_report(self) -> Pack;
    /// Item 038: a `Red` pack for a repair RED: its first line, the report block of
    /// `with_green_report`, and item 037's repair lines for `lock` and `red_commit`
    /// (`None`: HEAD); no effect on another kind.
    pub fn with_repair(self, lock: &str, red_commit: Option<Sha>) -> Pack;
}

/// Item 038 (in `repair.rs`, exported through `pub use repair::*`): the refusal `orq run`
/// writes when SIGINT, SIGTERM or SIGHUP interrupts a wrong-test repair, after the set-aside
/// line. `session`: the session the watcher stopped, as `AgentCli::stop_session` returns it.
/// `stash`: orq's entry, `None` when nothing was recorded. `repaired`: the repair commit, once
/// `orq: red repaired` was printed. `report`: the kept report's path. Pure.
pub fn interrupted_repair_refusal(
    signal: &str,
    session: Option<(Phase, &str)>,
    branch: &str,
    stash: Option<Sha>,
    repaired: Option<Sha>,
    report: &str,
) -> Refusal;

pub trait WrongTestStore {
    // fn keep_report(..) as item 037 froze it.

    /// Item 038: `<common_dir>/orq/items/<item>/wrong-test/green-<attempt>.json` when it
    /// exists; `Ok(None)` when it does not. An unsafe item id is `keep_report`'s `Failed`.
    /// Default: `Ok(None)`.
    fn kept_report(
        &self,
        common_dir: &Path,
        item: &str,
        attempt: u32,
    ) -> Result<Option<PathBuf>, ToolError> {
        let _ = (common_dir, item, attempt);
        Ok(None)
    }
}

// crates/orq-adapter-journal: `impl WrongTestStore for JournalFiles` gains `kept_report`:
// `symlink_metadata` of that path: found is `Some(path)`; `NotFound` is `None`; another
// error is `Failed { what: "orq-wrong-test.json", detail: "cannot read <path>: <error>" }`.
```

No other signature changes. `run_with_fixes`, `FixPorts::with_repairs`, `FixPorts::with_packs` and the other ports keep their signatures; R2, the pack step and the removal of W14 are behavior behind them. The doc comment of `FixPorts::with_repairs` ("with `with_packs`, it refuses instead") becomes false, and the GREEN updates it; item 037's Behavior 3 sentence about `--pack` is history. The journal's JSON does not change. `orq run`'s flags, usage line and exit codes do not change.

## Acceptance criteria (countable)

Shared names. `B` = `item/002-rounds-and-sha`. `LOCK` = `.shipcraft/locks/66a3beb6a1da.json`. `R` = forty `a`s; `F1` = forty `f`s; `S` = forty `5`s; `H` = forty `b`s. `KEPT` = `/work/project/.git/orq/items/002/wrong-test/green-1.json`. `SUB` = `On item/002-rounds-and-sha: orq: item 002 green 1 set aside for a wrong-test repair`. `rep()` = `WrongTestReport::new("t::b", "The item says 4.").unwrap()`. `REPAIR_LINES` = item 037's four `RepairPrompt` lines from `Lock …` to `… that needs a person.`, for the lock and commit named. `GREEN_LINES` = item 037's three GREEN lines (`If a locked test looks wrong, …`, `If the frozen interface itself looks wrong, …`, `orq then sets your work aside, …`). `R2NEXT` = R2's Next with `<root>` `/work/project` and `B`. `RULE_B` = item 013's rule (b) refusal for `B` with `1 changed path(s), the first orq-wrong-test.json` (What `the working tree on item/002-rounds-and-sha has changes`, its Why and its Next, as `resume.rs` words them).

### In `orq-core`, pure (`crates/orq-core/tests/repair_pack.rs`)

`red()`, `green()`, `item()` and the constants (`P`, `RULES`, `BP`, `RB`, `GB`, `L`, `R`) are those of the locked `pack.rs`, copied. `green()` already has `.with_red(L, Sha::parse(R))`.

1. `with_wrong_test_report`.
   - `green().with_wrong_test_report().text()` is `green().text()` with `GREEN_LINES` and one empty line inserted right before its `Environment variables (names only): none` line. Its `prefix()` and `guides()` equal `green()`'s.
   - With no `with_red` (`Pack::new(PackKind::Green, &item(), P).with_rules(RULES).with_blueprint(BP).with_brief(GB)`) and with `with_red(L, None)` on that pack: the same insertion before the names line. With `.with_env_names(&["B", "A"])` before or after the builder, the text is the same, and the names line reads `A, B`.
   - (boundary) On `red()`, and on `Pack::new(PackKind::Mechanical, …)` and `Pack::new(PackKind::Fix, …)` as `pack.rs` builds them, `.with_wrong_test_report()` gives the text without it, exactly.
2. `with_repair`.
   - `red().with_green_report("Test: t::b\nThe item says 4.").with_repair(L, Sha::parse(R))`: `prefix()` equals `red().prefix()`, `guides()` equal `red().guides()`, and the text after the prefix is exactly: `This RED session is repairing a locked test that a GREEN session reported wrong.`, an empty line, `----- the GREEN's report: a locked test looks wrong; repair it from the item file and this report, never from GREEN code -----`, `Test: t::b`, `The item says 4.`, `----- end of the GREEN's report -----`, an empty line, `REPAIR_LINES` for `L` and `the RED commit <R>`, an empty line, `Environment variables (names only): none`, `Do this phase only, and start no other session.`, joined by `\n`, no newline at the end.
   - The builders in the other order (`with_repair` then `with_green_report`) give the same text.
   - (boundary) With `red_commit` `None`: the lock line reads `the RED commit at HEAD`; every other line is the same. Without `with_green_report` (the run always passes the report; this boundary is the builder's alone): no report block and no empty line after it; the first line, its empty line, then `REPAIR_LINES` directly.
   - (boundary) With a report of `Test: t::b\n` then 40,000 `x`s: the block ends `(cut at 32768 bytes)` then the end line, as item 018 cuts it.
   - (boundary) On `green()`, Mechanical and Fix packs, `.with_repair(L, None)` gives the text without it, exactly.

### In `orq-core`, pure (`crates/orq-core/tests/interrupted_repair.rs`)

3. `interrupted_repair_refusal`.
   - `("SIGINT", Some((Phase::Red, "codex")), B, Some(sha(S)), None, KEPT).to_string()` is exactly `orq refused: orq run was interrupted`, `Why: orq got SIGINT during the red session (codex) of the wrong-test repair and stopped that session's process group`, `Next: ` and the `(Some, None)` Next of Behavior with `<S>`, `KEPT` and `B`.
   - (boundary) `("SIGHUP", None, B, None, None, KEPT)`: Why `orq got SIGHUP during the wrong-test repair, while no agent session ran`, and the `(None, None)` Next.
   - (boundary) `("SIGTERM", None, B, Some(sha(S)), Some(sha(H)), KEPT)`: the `(Some, Some)` Next with `<H>`; and `(…, None, Some(sha(H)), KEPT)`: the `(None, Some)` Next.
   - (boundary) An agent `co\u{1b}dex`, a branch `item/002\u{1b}x` and a report `/k\u{7}ept.json` are written `codex`, `item/002x` and `/kept.json`.
   - The text differs from `interrupted_refusal("SIGINT", Some((Phase::Red, "codex")), Some(B), "main")`.

### In `orq-core`, the restart (`crates/orq-core/tests/repair_closed_lock.rs`)

The fakes and helpers are those of the locked `crates/orq-core/tests/run_repair.rs`, copied (`Fake`, `JournalFake`, `FixFake`, `RepairFake`, `Probe`, `repairing`, `fixing`, `behavior`, `resumed_pr`, `s`, `e`, `red_end`, `green_start`, `set_rows`, `fix_start`, `fix_end`, `session`, `refusal`, `at`, `paths`, `queue`, the constants). The copied `RepairFake` also implements `kept_report`: it logs `report:kept:<common>:<item>:<attempt>` and pops a queue `kepts` (`Ok(None)` when empty). `W2ROWS` = `s("002", Phase::Red, 1, &codex(), 2)`, `red_end(&session(), true)`, `green_start()`, `e("002", Phase::Green, 1, 5, AttemptResult::Refused, Some(&session()))`. `OPEN_ROWS` = the first three rows of `W2ROWS` (green 1 left open). "The twin" is `fixing` (no `with_repairs`) on a second, identical setup.

4. R2 on the pr path. `repairing` on `resumed_pr(false)` (facts under which today's run resumes at pr with lock `LOCK`):
   - (a) Rows `W2ROWS`; `report:read` gives `Some(rep())`. The result is exactly R2 (report): `orq refused: item 002 has orq-wrong-test.json at the top of /work/project, and its lock closed on item/002-rounds-and-sha`, Why `the file reports t::b as a wrong test; orq opens no PR for a GREEN that reported a wrong test`, Next `R2NEXT`.
   - (b) The same with `Err(Failed { what: "orq-wrong-test.json", detail: "orq-wrong-test.json is not a JSON object with the strings test and reason" })`: Why `orq-wrong-test.json is not a JSON object with the strings test and reason; orq opens no PR for a GREEN that left a report`.
   - (c) A crash before step 9a: rows `OPEN_ROWS`; `Some(rep())`. The journal step writes green 1 `interrupted` and its notice line, then R2 (report) as (a).
   - In each: exactly one `report:read:/work/project` call and no `report:kept` call; no `orq: item 002: A title` or `orq: resuming` line; no `pr`, `pull_request`, `run` or `stash:` call; no row written but (c)'s `interrupted` row.
5. Step 0, a report among the dirty paths. `repairing` on `resumed_pr(false)` with `f.dirty = queue(vec![paths(&[WRONG_TEST_FILE])])`, rows `W2ROWS`:
   - (a) `report:read` gives `Err(Failed { … })` as 4 (b). The result is exactly 4 (b)'s R2 (unreadable), not `RULE_B`.
   - (b) The dirty paths `[GREEN_PATH, WRONG_TEST_FILE]` and `Some(rep())`: exactly 4 (a)'s R2.
   - (c) (boundary) The dirty paths `[WRONG_TEST_FILE]` and `Ok(None)`: the result is exactly `RULE_B`, after exactly one `report:read` call.
   - (d) (boundary) The dirty paths `[WRONG_TEST_FILE]` with `shipcraft status` listing `LOCK` open (both status reads): the result is exactly `RULE_B`, and there is no `report:` call.
   - (e) (boundary) Rule (d2)'s facts: a clean tree, no open lock, `LOCK` among the committed paths and in HEAD, `head_changed` without `LOCK`, and `orq-wrong-test.json` among the committed paths. Rows `W2ROWS`, and `report:read` gives `Err(Failed { … })` as 4 (b). The result is exactly 4 (b)'s R2 (unreadable), not rule (d2)'s refusal (`item/002-rounds-and-sha has commits after lock … closed`). Exactly one `report:read` call, no `pr`, `pull_request` or `run` call, and no row written.
   - In (a) to (c): no `orq: item 002: A title` line, no `pr`, `run` or `stash:` call, and no row written.
6. Pass-through, the other side of criteria 4 and 5.
   - (a) Rows `W2ROWS`, `report:read` gives `Ok(None)` and `report:kept` gives `Ok(None)`. The result, the progress and the rows equal the twin's. The call log equals the twin's with `report:read:/work/project` and then `report:kept:/work/project/.git:002:1` inserted right before the `orq: item 002: A title` progress entry, and no other `report:` call.
   - (b) (boundary) The mechanical lane: `resumed_pr(true)` (item `901`) with rows `baseline_rows("901")` (a green `ok`, so today's run resumes at pr), and `Some(rep())` queued. No `report:` call; the result, progress, rows and calls equal the twin's.
7. The good-fix bypass. `repairing` on `resumed_pr(false)` with `heads` giving `F1` at every read, rows `W2ROWS` then `fix_start("002", 1, 6, FixReason::Ci, H, true)` and `fix_end("002", 1, 7, AttemptResult::Ok, Some(F1), Some(&session()))` (item 015 choice 13 resumes at pr). These rows are synthetic: they exercise only the bypass's gate.
   - (a) `Some(rep())`: the result is exactly criterion 4 (a)'s R2. No `pr` call and no row.
   - (b) (boundary) `Ok(None)` twice: the result, progress and rows equal the twin's, and the calls equal the twin's with `report:read:/work/project` and `report:kept:/work/project/.git:002:1` right before the `orq: item 002: A title` entry.
   - (c) The same as (a) with `fix_start("002", 1, 6, FixReason::Ci, H, false)` (a fix row with no lock): exactly criterion 4 (a)'s R2, no `pr` call and no row.
8. R2 (kept). `repairing` on `resumed_pr(false)`, `report:read` giving `Ok(None)`:
   - (a) Rows `OPEN_ROWS`; `report:kept` gives `Ok(Some(KEPT))`. The journal step writes green 1 `interrupted` and its notice line. The result is exactly `orq refused: item 002 has a kept wrong-test report of green attempt 1, and its lock closed on item/002-rounds-and-sha`, Why `orq kept it in KEPT, and the journal has no wrong_test row for it (a stop or a crash came in between); orq opens no PR for a GREEN that reported a wrong test`, Next `read KEPT; as AGENTS.md says after a GREEN commit, repair the test by hand on item/002-rounds-and-sha, or open the new RED on a new branch; orq never rewrites item/002-rounds-and-sha; if the locked tests are right after all, delete KEPT and run orq run again` (`KEPT` written out). Exactly one `report:kept:/work/project/.git:002:1` call; no `orq: item 002: A title` line, no `pr` call, no row but the `interrupted` one.
   - (b) Rows as (a); `report:kept` gives `Err(Failed { what: "orq-wrong-test.json", detail: "cannot read y: z" })`: the result is exactly `orq refused: orq-wrong-test.json failed`, Why `cannot read y: z`, Next `set aside the session's files (git stash push --include-untracked), then git switch main && git branch -D item/002-rounds-and-sha to start over (this drops any commit on item/002-rounds-and-sha), or finish the item by hand on item/002-rounds-and-sha` (item 013's tool refusal). No `pr` call.
   - (c) (boundary) Rows `W2ROWS` then `s("002", Phase::Green, 2, &claude(), 6)` and `e("002", Phase::Green, 2, 7, AttemptResult::Ok, Some(&session()))`; `report:kept` gives `Ok(None)`. The only `report:kept` call is `report:kept:/work/project/.git:002:2`, and the result, progress and rows equal the twin's.

### In `orq-core`, the repair under `--pack` (`crates/orq-core/tests/repair_pack_run.rs`)

The fakes and helpers of criterion 4, plus `reporting()`, `Packs`, `repairing_packs`, `rn` and `last_end` of the locked `run_repair.rs`, copied. `P(kind, …)` is the expected pack: `Pack::new(kind, &f.spec, "docs/items/item-002-rounds-and-sha.md").with_rules("# rules\nbe plain\n").with_blueprint("version = 1\n").with_brief(<BRIEF for Red, GREEN_BRIEF for Green>)` with the builders named, then `.with_env_names(&[])`. `PATH(v)` = `/work/project/.git/orq/items/002/packs/<v>.txt`.

9. The repair runs with packs. `repairing_packs(…, true)` on `reporting()`:
   - The result is `Ok`, with the twin-of-`behavior(0)`'s item, branch, lock, PR and merge commit.
   - The progress equals item 037 criterion 9's, with `orq: pack <v> for red: PATH(v)` right after RED 1's `started` line, `orq: pack <v> for green: PATH(v)` right after each `orq: green started: claude`, and `orq: pack <v> for red: PATH(v)` right after `orq: repair red started: codex (gpt-6.1-sol, effort medium)`, each `<v>` the version of the pack below.
   - Four requests. Prompts: RED 1 `P(Red).text()`; GREEN 1 `P(Green).with_red(LOCK, Some(sha(R))).with_wrong_test_report().text()`; the repair RED `P(Red).with_green_report("Test: t::b\nThe item says 4.").with_repair(LOCK, Some(sha(R))).text()`; GREEN 2 `P(Green).with_red(LOCK, Some(sha(F1))).with_wrong_test_report().text()`.
   - The rows are item 037 criterion 9's, but RED 1's, GREEN 1's and GREEN 2's start rows carry their packs' version and guides (`version().as_str()`, `guides()`). Red 2's start row carries pack version `none`, no guides, and `.with_repair(Some(sha(S)))`.
   - In the call log (progress lines are logged in it), the only entry between `orq: repair red started: codex (gpt-6.1-sol, effort medium)` and the repair RED's `run` is the repair pack's line (the `Packs` fake logs no call).
10. A pack failure in the repair. `reporting()` with a `PackStore` fake that keeps like `Packs` but returns `Err(Failed { what: "pack store", detail: "disk full" })` for a pack whose text contains `This RED session is repairing a locked test`:
    - (a) The result is exactly `orq refused: pack store failed during the wrong-test repair`, Why `disk full`, Next `rn(1, KEPT)` (K1). The progress ends with `orq: repair red started: codex (gpt-6.1-sol, effort medium)` (GREEN 1 leaves no final message). Red 2's start row has `.with_repair(Some(sha(S)))` and pack version `none`, and its end row is `Failed` with no session, the last row (`last_end`). `run` is called twice. After the second `stash:entries` there is no `stash:` call, and no `redo`, `stage_all` or `commit:` call after GREEN 1's `run`.
    - (b) (boundary) Nothing saved: the stash entries are `[mine()]`, `[mine()]`. The set-aside line is `orq: set aside: nothing to stash; report kept at <KEPT>`, red 2's start row has `.with_repair(None)`, and the Next is `rn(2, KEPT)` (K2).

### In `orq-adapter-git` (`crates/orq-adapter-git/tests/git_stash_staged.rs`)

11. (control, passes at RED) A staged report never rides the stash. `Case::new("038-staged")`, `baseline()`, and the adapter of the locked `git_stash.rs` (same environment). `MSG` as there.
    - Write `a.txt` `changed\n`, `new.txt`, `docs/orq-wrong-test.json` `{}` and `orq-wrong-test.json` `{"test":"t::b","reason":"r"}`. `git add -A`. Rename `orq-wrong-test.json` to a file outside the project. `git status --porcelain` holds the line `AD orq-wrong-test.json`.
    - `stash_push(MSG)` is `Ok`. `git status --porcelain` prints nothing. `git stash show --include-untracked --name-only stash@{0}` is exactly `a.txt`, `docs/orq-wrong-test.json`, `new.txt`. `git diff --name-only stash@{0}^1 stash@{0}^2` holds `new.txt` and `docs/orq-wrong-test.json` and not `orq-wrong-test.json`.
    - `stash_restore(<its id>)` is `Ok`. `orq-wrong-test.json` does not exist in the project. `git status --porcelain` is exactly ` M a.txt`, `A  docs/orq-wrong-test.json`, `A  new.txt`. `git stash list` prints nothing.
    - (boundary) The same push with no report at all (a fresh case: `a.txt` changed only) is `Ok`, and the restore gives ` M a.txt`.

### In `orq-adapter-journal` (`crates/orq-adapter-journal/tests/journal_kept_report.rs`)

12. `kept_report`. The `Case` of the locked `journal_repair.rs`, copied; `j = JournalFiles::new()`; `common = c.dir("common")`.
    - With no file: `j.kept_report(&common, "002", 1)` is `Ok(None)`, and `common` stays empty.
    - After `<common>/orq/items/002/wrong-test/green-1.json` is written (any bytes): `Ok(Some(<that path>))` for attempt 1, and `Ok(None)` for attempt 2. The file's bytes are unchanged.
    - After `keep_report` moved a report for attempt 3: `kept_report(&common, "002", 3)` is `Ok(Some(<the path keep_report returned>))`.
    - (boundary) For each id of `["../x", "", ".", "..", "a/b", "a\\b", "a\nb"]`: `Err(Failed { what: "orq-wrong-test.json", detail: "item id <id, control characters dropped> cannot name a folder" })`, as `keep_report` gives it.

### In `orq-cli` (`crates/orq-cli/tests/run_repair_gaps.rs`)

The setup is the locked `crates/orq-cli/tests/run_repair.rs`'s `prepare_repair(c, false)`, copied with its helpers (`invoke`, `red_lines`, `report_path`, `journal`, `stash_id`, `redo_output`), with the changes each criterion names. `<project>` is the project's path as `orq run` shows it in W13; `<red>` is `git rev-parse HEAD` after the RED commit. `R2W` = R2 (unreadable) with `<root>` `<project>`, Why `orq-wrong-test.json is not a JSON object with the strings test and reason; orq opens no PR for a GREEN that left a report`, and R2's Next.

13. W2, then a restart that opens no PR, the report untracked. The fake `codex` GREEN (the `You are the GREEN session.` branch, first run) writes `crates/demo/src/green.rs`, runs `git add crates/demo/src/green.rs` and `git commit -q -m 'feat: GREEN for item 002'` (the post-commit hook closes the lock), writes `[]` to `orq-wrong-test.json`, and prints `codex_result()`.
    - The first `orq run <project> 002`: exit 1, stderr exactly W2 (`orq refused: the green session left orq-wrong-test.json, and orq cannot read it (codex, exit 0)`, Why `orq-wrong-test.json is not a JSON object with the strings test and reason; orq commits no GREEN that left a report`, Next `read the file and the session's final message above; repair the test as AGENTS.md says, or remove the file and start the GREEN again by hand on item/002-rounds-and-sha`). The journal's last row is `green 1 end refused`. `git status --porcelain` is exactly `?? orq-wrong-test.json`.
    - The second `orq run <project> 002`: exit 1, stderr exactly `R2W` (not item 013's dirty-tree refusal). Stdout has no line that starts `orq: resuming`, `orq: shipcraft pr started` or `orq: green started`. `shipcraft.calls` gains no `pr` line. The journal has as many rows as after the first run. `codex.runs` is two `run` lines. The file is still there.
14. The same, the report git-ignored. Before `orq run`, the test appends `orq-wrong-test.json` to `.gitignore` and commits it on `main`. The rest is criterion 13, except that `git status --porcelain` prints nothing after the first run. The second run's stderr is exactly `R2W`, with the same checks.
15. (control, passes at RED) A staged report, end to end. `prepare_repair(c, false)` with no person's stash entry; the fake GREEN 1 also runs `git add -A` after it writes `orq-wrong-test.json`.
    - Exit 1. Stderr is exactly item 037 criterion 20's `orq refused: shipcraft pr failed` refusal text (item 007's).
    - Stdout holds, in order, `orq: green reported a wrong test: demo::red_case`, `orq: set aside: stash <S>; report kept at <kept>`, `orq: restored: stash <S>`, `orq: green started: codex (gpt-6.1-sol, effort medium)`, `orq: commit: feat: GREEN for item 002`, `orq: green committed: lock <LOCK> closed`.
    - No commit of `main..HEAD` holds `orq-wrong-test.json`. `git stash list` prints nothing. `git status --porcelain` prints nothing. `codex.runs` is four `run` lines. The kept report holds the GREEN's bytes.
16. A signal during the repair RED, then a restart. The fake repair RED (the `repairing a locked test` branch) writes its pid to `<case root>/codex.ready` (only that branch writes it) and runs `exec /bin/sleep 300`, before it changes anything. `orq run` starts as the locked `run_interrupt.rs`'s `Guard` starts it (copied: own process group, stdout and stderr to files). Once `guard.ready("codex")` gives a pid, the test sends SIGINT to the `orq run` process alone.
    - Exit code 130. Stdout is exactly `red_lines()`, then `orq: green started: codex (gpt-6.1-sol, effort medium)`, `orq: green ended: exit 0`, `orq: green reported a wrong test: demo::red_case`, `orq: set aside: stash <S>; report kept at <kept>`, `orq: repair red started: codex (gpt-6.1-sol, effort medium)`.
    - Stderr is exactly `orq refused: orq run was interrupted`, `Why: orq got SIGINT during the red session (codex) of the wrong-test repair and stopped that session's process group`, `Next: ` and the `(Some, None)` Next of Behavior with `<S>`, `<kept>` and `item/002-rounds-and-sha`.
    - The repair RED's pid is gone within the copied guard's deadline. The journal's last two rows are `red 2 start` with `"repair":{"stash":"<S>"}` and `red 2 end interrupted`. `git stash list --format=%H%x09%gs` is exactly `<S>`, a tab, `On item/002-rounds-and-sha: orq: item 002 green 1 set aside for a wrong-test repair`. `git status --porcelain` prints nothing.
    - A second `orq run <project> 002` (no signal): exit 1, and stderr is exactly item 037's R1: `orq refused: item 002 stopped in a wrong-test repair on item/002-rounds-and-sha`, `Why: green attempt 1 reported demo::red_case as a wrong test, and no redo commit followed <red>; orq does not resume a repair before its redo commit`, `Next: ` and item 037's `NEXT(K1)` with `<S>`, `<kept>` and the branch (the `next` string of item 037 criterion 21). The journal gains no row, and `git stash list` is unchanged.
17. (boundary of 16) The watcher forgets the repair at the restore. The repair RED runs as in item 037 criterion 20. The fake GREEN 2 (the GREEN branch once `green1` exists) writes its pid to `<case root>/codex.ready` and runs `exec /bin/sleep 300`. Once `guard.ready("codex")` gives a pid, SIGINT goes to `orq run` alone.
    - Exit 130. Stdout ends with `orq: restored: stash <S>`, `orq: green started: codex (gpt-6.1-sol, effort medium)`.
    - Stderr is exactly item 008's refusal, as the locked `run_interrupt.rs`'s `refusal("SIGINT", Some(("green", "codex")), true)` writes it. It names no stash.
18. (boundary of 16) Nothing to stash. The fake GREEN 1 writes only `orq-wrong-test.json` (no `crates/demo/src/green.rs`). The repair RED sleeps as in criterion 16.
    - Exit 130. Stdout holds `orq: set aside: nothing to stash; report kept at <kept>`, then `orq: repair red started: codex (gpt-6.1-sol, effort medium)`.
    - Stderr is exactly `orq refused: orq run was interrupted`, the Why of criterion 16, and `Next: ` with the `(None, None)` Next of Behavior, `<kept>` and `item/002-rounds-and-sha`. `git stash list` prints nothing.

Which case is which rule's boundary (red.md's "two cases per rule"):
- criteria 1 to 3 carry their own boundaries;
- criteria 5 (c, d) and 6 are criterion 4's and 5's other side (no report, an open lock, the mechanical lane); criterion 7 has both sides of the bypass; criterion 8 (c) is criterion 8's (a later GREEN);
- criterion 10 is criterion 9's (a stop in the new step, with and without a stash);
- criterion 12 carries its own (unsafe ids);
- criteria 13 and 14 are the binary's side of criteria 5 and 4; criterion 15 is criterion 11's; criteria 17 and 18 are criterion 16's (the forget rule; nothing stashed); criterion 16 is criterion 3's.

### Locked cases the change could affect

One changes in place:
- `crates/orq-core/tests/run_repair.rs`, `committed_unreadable_stale_and_pack_reports_never_stage_the_reporting_green` (item 037 criterion 12): sub-case 4 (W14) is removed. Today the loop is `for case in 0..5`, with a `4 =>` arm, `repairing_packs(..., case == 4)` and `assert_eq!(keeps, usize::from(case == 0 || case == 4))`. After the edit the loop runs `0..4`, the `4 =>` arm is gone, the call is `repairing_packs(..., false)` (or `repairing(...)`), and the count is `usize::from(case == 0)`. Sub-cases 0 to 3 keep every assertion. The function keeps its name. The RED makes this edit; after it the function passes, before and after the GREEN.

None other changes, and none is expected to fail:
- `run_repair.rs` criterion 18 (e): a pending repair refuses before any read (Behavior step 3). Criterion 18 (c): R1 under packs comes before any pack. Criterion 13: its resume's first dirty read is `[]`. Criteria 9 to 17 and 19: no `with_packs`, no pr decision with no pending repair, or no report among a resume's dirty paths. The locked `RepairFake` does not implement `kept_report`, so its default gives `Ok(None)` and logs nothing.
- `run_with_fixes.rs`, `run_with_limits.rs`, `run_with_packs.rs`, `replay_same_head.rs`, `resume_merged*.rs`, `run_resumable.rs`: no `with_repairs`, so no read and no new pack lines.
- `pack.rs`: no builder it calls changes; `with_green_report` alone keeps its text.
- `interrupted_refusal.rs`, `fix_types.rs` and the `orq-cli` `run_interrupt*.rs` and `queue_signals.rs`: their runs print no set-aside line, so the watcher writes today's refusals.
- `orq-cli` `run_resume*.rs`, `queue_resume.rs`, `queue_restart.rs`, `run_fix.rs` and every other test that resumes at pr: `orq run` now reads `<root>/orq-wrong-test.json` and looks up the kept report there; none writes either file, so both find nothing and nothing they compare changes.
- `orq-cli` `run_pack.rs`: a mechanical item; no GREEN pack.
- `git_stash.rs`, `journal_repair.rs`, `wrong_test.rs`, `wrong_test_file.rs`, `shipcraft_redo.rs`, `orq-cli` `run_repair.rs`: no behavior they assert changes.
- `orq-arch`'s blueprint case: no crate or dependency is added.
- No locked resume fake has `orq-wrong-test.json` among its committed paths (checked by grep), so the wider step 0 reads nothing there.

## Expected size

18 new test cases (test functions) are planned, plus one locked function edited in place (a sub-case removed), so 19 count toward the cap of 24. A case is one `#[test]` function; a criterion's lettered sub-cases run in it, each on fresh fakes or a fresh case folder. Budget per criterion, in functions:
- criteria 1, 2, 3: 1 each (3);
- criteria 4, 5, 6, 7, 8: 1 each (5);
- criteria 9, 10: 1 each (2);
- criterion 11: 1;
- criterion 12: 1;
- criteria 13 to 18: 1 each (6);
- the edited locked function: 1.

That is 19. The RED may split criterion 4, 5 or 16 (its restart) into two functions, up to 22, within the task's 24. If it cannot cover a criterion within 22, it stops before `shipcraft red` and reports. If this slice must shrink, criteria 18, 17, 10 (b), 7 (b) and 6 (b) go first, in that order; criteria 4, 5, 8, 11 and 13 to 15 stay (the two MUST points).
