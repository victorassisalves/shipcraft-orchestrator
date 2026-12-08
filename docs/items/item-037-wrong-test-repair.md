# Item 037: `orq run` runs AGENTS.md's wrong-test repair (0.2 Flow)

Area: run, cli, resume, shipcraft, git, journal, item-files

A GREEN that finds a locked test wrong writes a report file. orq never commits that GREEN. It keeps the report in the item folder and sets the GREEN's work aside in a stash. It starts a new RED session with the report, runs `shipcraft red --redo`, and commits the repair. Then it restores the GREEN's work and starts a new GREEN. Every stop path of AGENTS.md's repair is a refusal that keeps the stash and names it.

Status: draft by Claude for the RED. Victor delegated the delivery of the 0.2 items autonomously. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: split. This item is the first slice. It covers the signal, the GREEN that is never committed, the set-aside, the repair RED, the redo and its commit, the restore, the new GREEN, one repair per RED, every stop path, the journal rows, and a restart that refuses or finishes the restore. The second slice is item 038 (Limits): a signal during the repair, the repair under `--pack`, a restart before the redo commit that starts a new repair RED, a fix session's report, and `--replace`.
- choice 2: the signal is a file the GREEN writes, `orq-wrong-test.json` at the top of its checkout. It holds one JSON object with the strings `test` and `reason`. It is not a file under `.git`, because codex's sandbox denies every write there (fact 5). It is not the final message, because orq never parses free text.
- choice 3: `orq run` always turns repairs on, through a new builder `FixPorts::with_repairs(files, store, stash, redo)`. Without the builder, no call, line, prompt or row changes, so no locked core case changes.
- choice 4: orq commits no GREEN that left the report, readable or not, whatever the session's exit, with or without `--pack`.
- choice 5: the set-aside is AGENTS.md's `git stash push --include-untracked`, with `-m 'orq: item <id> green <k> set aside for a wrong-test repair'` added. orq finds its own entry by that message and records the entry's commit id. It restores by that id (`git stash apply <S>`, then a drop of exactly that entry), wherever the entry sits in `git stash list`. This is a declared deviation from AGENTS.md's literal `git stash pop` and "refs/stash still names it". Those read a ref that every worktree shares (fact 3), so under `orq queue` they can record or restore another item's stash. The intent stays: orq never restores work it did not set aside.
- choice 6: before the set-aside, orq moves the report into the item folder, `<common dir>/orq/items/<id>/wrong-test/green-<k>.json`, and records that path in the journal. The stash never holds the report.
- choice 7: the repair RED is a new session with the `[roles] red` role and a new prompt, `RepairPrompt`. orq builds it after the set-aside from the RED brief, the item, the report and the lock. It never holds the GREEN's code. orq runs `shipcraft red --redo` and commits `test: repair the RED for item <id>` itself when the session left the files, as item 006 does for `shipcraft red`.
- choice 8: one repair per RED. A report after orq ran a repair stops with a refusal. The count is the journal's repair RED starts since the item's last RED that is not a repair.
- choice 9: `--replace` is never run, and the repair RED is told never to run it. A refusal's Next line names `shipcraft red --replace --reason` as AGENTS.md's way for a renamed or dropped case or a changed stub.
- choice 10: the reporting GREEN's end row is `wrong_test`, from the fact of the report file. Its additive key holds the test and the kept report's path, never the reason. This differs from item 012 choice 9, which expected the fact of `shipcraft red --redo`. The repair RED's start row records the stash id in an additive key.
- choice 11: a restart with a repair under way refuses when the redo commit is not on the branch. Otherwise it restores the stash and starts the new GREEN. This deviates from spec-02's "an attempt left open is marked interrupted and a new attempt starts" until item 038 starts a new repair RED.
- choice 12: W0 and W8 wrap a port's or Shipcraft's refusal, so that the Next line can name the stash. This is a declared change from item 007 choice 11's pass-through, for the repair only.
- choice 13: `orq-adapter-item-files` gains `serde_json = "1"` to read the report. The workspace already has it (five crates), so `Cargo.lock` gains no package.
- choice 14: no locked case changes. The interface is additive only.

Open decisions for Victor, raised in the PR:
- (a) choice 8, one repair per RED. Two would let a GREEN that finds a second wrong test go on. One was taken because two reports in a row usually mean the item file or the interface is wrong, which a person must fix.
- (b) choice 5, restore by id instead of AGENTS.md's literal `git stash pop`. It keeps parallel items apart. AGENTS.md could say "restore that stash entry" in a later Shipcraft release.
- (c) choice 2, the file name. A project that tracks a file named `orq-wrong-test.json` at its top cannot run a GREEN (W13).
- (d) the Area line. The task gave `run, shipcraft`. The area lock matches names exactly (item 023), and this item also changes what earlier items claimed as `cli`, `resume`, `git`, `journal` and `item-files`. So all are listed.
- (e) the repair RED can still read the stash (`git stash show -p`). orq cannot hide it in the same checkout. The prompt tells it not to look (Limits).

The file is `docs/items/item-037-wrong-test-repair.md`, so the branch is `item/037-wrong-test-repair`.

Sources. AGENTS.md (the repair, its stop paths, a wrong interface, and `--replace`), `.shipcraft/briefs/green.md` ("If a test looks wrong, stop and report the test with the reason", then "Commit.") and `red.md`, spec-01 ("A wrong test reported by GREEN follows Shipcraft's repair"), spec-02 (results; resume), spec-03 ("The RED pack of an item in repair contains the GREEN report and none of the GREEN code"), spec-04 (exit codes, three-line refusals), spec-05 (an item whose last row is a `wrong test` end waits for a person), ADR-004 (ports and adapters) and ADR-009 (external calls are typed actions). Also items 006 (`shipcraft red` and orq's RED commit), 007 (row (b) and its Limits: "A codex GREEN that reports a wrong test but exits 0 and leaves files is still committed by orq"), 012 (choice 9, `wrong_test` reserved; fact 4, appends measured up to 4,096 bytes), 013 (resume), 015 (fix sessions), 016 (the replay), 017 (worktrees), 018 (choice 9, `PackStore`), 019 (report), 020 (builders on `FixPorts`), 022 (the planner), 023 (areas), 029 (`ORQ_SESSION`) and 030 (the queue runs items in parallel worktrees). Items 001 to 036 are on main at 5913609 (v0.11.0).

## Discovery card

- Problem:
  - A GREEN that reports a wrong test and exits 0 with changed files is committed by orq (item 007 row (b)). The hook may then close the lock on a wrong contract.
  - orq cannot run the repair. Item 026's repair was done by hand: stash, a new RED by hand, `shipcraft red --redo`, commit, pop.
  - orq has no machine-readable way to know that a GREEN reported a wrong test.
- Success signal, in a temporary git repository with fake `shipcraft` and `codex`, and a person's own stash entry already in `git stash list`:
  - A codex GREEN writes `orq-wrong-test.json` and code, and exits 0. orq commits nothing. It moves the report to the item folder and stashes the code. It starts a repair RED that sees neither, runs `shipcraft red --redo`, and commits `test: repair the RED for item 002`. It restores the stash and starts a new GREEN. That GREEN's files are committed, and the lock closes. The person's entry is untouched.
  - The journal holds `green 1 wrong_test` with the test and the report's path, `red 2` with the stash id, then `red 2 ok` and `green 2 ok`.
  - When `shipcraft red --redo` refuses, orq exits 1 with three lines that name the stash id and its message, and `git stash list` still holds it.
  - Without a report, every line, row and exit is as today. Only the GREEN prompt and the report reads are new.
- Out of this item (item 038 and later):
  - a signal during the repair: the watcher's refusal does not name the stash yet;
  - the repair under `--pack` (`Pack::with_repair`, the repair RED's pack); this slice refuses instead (W14);
  - a restart before the redo commit that starts a new repair RED;
  - a wrong test reported by a fix session (the fix prompt is unchanged);
  - running `shipcraft red --replace`, and correcting a wrong interface;
  - a repair in the mechanical lane (it has no lock).
- Process:
  - The RED session writes the new test files and the stubs: the new types, traits and functions of the Frozen interface in `orq-core` with their full signatures, and the adapters' new methods. It adds `serde_json = "1"` to `crates/orq-adapter-item-files/Cargo.toml` (choice 13). No new crate; `architecture/blueprint.toml` does not change.
  - Stubs: `FixPorts::with_repairs` returns `self` unchanged. `AttemptStart::with_repair`, `is_repair`, `stash`, and `AttemptEnd::with_wrong_test`, `wrong_test`, `wrong_test_report` are complete (they store and return). `WRONG_TEST_FILE` is complete. Every other new function is `unimplemented!()`.
  - It may stop without committing. orq then runs `shipcraft red` and commits `test: RED for item 037` (item 006). If the RED commits, the tests, stubs, `Cargo.toml`, `Cargo.lock` and the lock go in one commit.
  - The RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings` before `shipcraft red` (AGENTS.md).

## Measured for this item

Checked on 2026-12-08 (UTC) on macOS 27.2 with git 2.54.0 (Apple Git-157) and shipcraft 2.97.0 (db70f608245d). Facts 1 to 3 ran in throwaway repositories with no remote under the session's scratch folder, deleted afterwards. Fact 1's was made with `shipcraft init --lang other --command 'sh run.sh {junit}' --glob 'tests/**'`, where `run.sh` writes one JUnit case per line `<name> <expected>` of `tests/*.case`, passing when `src/value` holds `<expected>`. Nothing ran in the real checkout but reads. No agent and no `gh` ran.

1. `shipcraft red --redo`. The RED commit held `tests/v.case` with `a 3` and `b 2` and lock `.shipcraft/locks/50748085dc2e.json` (2 cases, 2 failing).
   - After `printf 'a 3\nb 3\n' > tests/v.case`: exit 0. Stdout, in order: `shipcraft: red compared with main (origin/HEAD is missing)`, `shipcraft: red ran every suite: case without file`, `shipcraft: controls: 0 passing case(s) of the changed test files; the hook runs them too`, `shipcraft: RED redone at .shipcraft/locks/50748085dc2e.json: 2 file(s), 2 case(s), 2 failing: t::a, t::b`, `shipcraft: cases added: none`, `shipcraft: cases no longer failing at RED: none`, `shipcraft: cases newly failing at RED: none`, `shipcraft: commit the lock with the repaired tests, and nothing else; the hook checks the redo commit.`, `shipcraft: next: the GREEN, in a new session ([roles] green not set)`. Stderr: two `shipcraft: running the suite ()` lines.
   - The lock is rewritten in place, at the same path. Only its `files` hash of the test and its `seal` change; `state` stays `open`. `git status --porcelain` showed ` M .shipcraft/locks/50748085dc2e.json` and ` M tests/v.case`.
   - `git add -A && git commit -m 'test: repair the RED for item 900'` was accepted: `shipcraft: RED commit checked: lock .shipcraft/locks/50748085dc2e.json is committed open.` `shipcraft status` still listed the lock open. The commit changed exactly the lock and the test.
   - With nothing changed: exit 0, stdout ends `shipcraft: RED unchanged: lock .shipcraft/locks/50748085dc2e.json already reads the same; nothing written.`, and there is no `RED redone at` line.
   - Refusals: exit 1, stdout without a `RED redone at` line, and three lines on stderr:
     - every case passing: `shipcraft refused: the suite passed (2 case(s)): there is no RED`, `Why: a test that already passes without the implementation specifies nothing new`, `Next: write a test that fails on the missing behavior and run \`shipcraft red --redo\` again`;
     - a case renamed (`b` to `c`) or dropped: `shipcraft refused: the suite no longer has case(s) of lock .shipcraft/locks/50748085dc2e.json: t::b`, `Why: a redo repairs the RED's tests and keeps its contract: every case it locked stays locked`, `Next: keep every locked case in the suite and run \`shipcraft red --redo\` again; a repair that drops or renames a case means rewriting the branch's history`.
   - A new case was accepted (`cases added: t::z`).
   - A redo with `src/value` also changed exited 0. The hook refused the commit of both, exit 1: `shipcraft refused: the redo of lock .shipcraft/locks/50748085dc2e.json in the pending commit also changes: src/value`, `Why: a redo commit repairs only the RED's tests: product code, the config or a hook integration file in it would change the contract unjudged`, `Next: commit only the repaired tests and the lock \`shipcraft red --redo\` wrote; make the other changes in a commit of their own`.
   - After a GREEN commit on top of the RED commit (`src/value` 4, the lock still open), `shipcraft red --redo` was NOT refused. It ran with the GREEN's code in place and printed `cases no longer failing at RED: t::b`. So "the GREEN already committed code after the RED commit" is orq's own check.
   - Measured by a review of the draft, same versions: after `shipcraft red --replace --reason`, `git add -A && git commit` was accepted by the hook ("RED commit checked: lock <new> is committed open") with no `Replaces lock` body line. The tree had the old lock modified and a new lock untracked. So orq must look at lock paths before it stages (step 7).
   - After the redo commit, a restore of the GREEN's work and a commit that made the suite pass, the hook closed the lock: `shipcraft: lock .shipcraft/locks/50748085dc2e.json closed in commit 1f61eba.`
2. `git stash`.
   - `git stash push --include-untracked` with `src/value` changed and `src/new.txt` untracked: exit 0, `Saved working directory and index state WIP on item/900-x: fba6250 test: RED for item 900`. Then `git status --porcelain` printed nothing. On a clean tree: exit 0, `No local changes to save`, and the list unchanged.
   - `git stash list --format=%H%x09%gs` prints one line per entry, newest first: the entry's 40-digit commit id, a tab, and `On <branch>: <message>` (with `-m`). An empty list prints nothing, exit 0.
   - `git stash apply <id>` with an entry's commit id restores its tracked and untracked files while a newer entry sits above it, exit 0, and keeps the entry.
   - `git stash apply <id>` that conflicts (the stash changed `f`, which a commit after it changed too): exit 1, empty stderr, stdout `Auto-merging f`, `CONFLICT (content): Merge conflict in f`, then `git status`'s text, ending `no changes added to commit (use "git add" and/or "git commit -a")`. `git status --porcelain` printed `UU f` and `?? u.txt`. The entry stayed.
   - `git stash apply` (and `pop`) when an untracked file of the stash already exists: exit 1, stderr `u.txt already exists, no checkout` and `error: could not restore untracked files from stash`. The entry stayed.
   - `git stash drop 'stash@{1}'`: `Dropped stash@{1} (<id>)`, exit 0; the other entry stayed.
   - `git stash apply <id>` after that entry was dropped still exited 0 and applied it: the commit object outlives the entry. So orq checks the list before it applies.
3. `refs/stash` and `git stash list` are shared across worktrees. A stash pushed in a linked worktree was `refs/stash` in the main checkout, and `stash@{0}` there. A review measured the race: item A read the top, item B pushed in its worktree, A pushed on a clean tree (`No local changes to save`), and A's next read showed B's entry. A `git stash pop` in A then restored B's code into A's tree. B's entry's subject named B's branch and item.
4. The code (read at 5913609):
   - `GreenFacts::check` (`crates/orq-core/src/lib.rs` 1776 to 1880): row (b), "not moved, dirty", gets orq's commit `feat: GREEN for item <id>` after a session that exited 0. Nothing reads a report. A refusal from it is preceded by `orq: green final message:` and the message's lines (lib.rs 1742 to 1749).
   - `Stage::tool` (lib.rs 978 to 992) passes `ToolError::Refused` through verbatim. `AgentCli` returns `Refused` for an unknown agent or a bad prompt, and `ShipcraftCli::status` returns it for a refusal.
   - `AttemptResult::WrongTest` (`journal.rs`) exists and is never written (item 012 choice 9). The planner's `resume_refusal` (`queue.rs` 452 to 481) treats a last end row `wrong_test`, `refused` or `failed` as "waits for a person", and resumes after a last start row, a last `red ok`, or one `interrupted` end.
   - The journal reader (`orq-adapter-journal` `parse_row`) ignores keys it does not know. Worktrees share `journal.jsonl` with no lock; item 012 fact 4 measured whole-line appends only up to 4,096 bytes.
   - `PackStore::keep` on `JournalFiles` (`orq-adapter-journal` lib.rs 569 to 615) refuses an item id that is empty, `.`, `..`, or holds `/`, `\` or a control character, and writes through a part file.
   - `red_steps` (lib.rs 1343 to 1550) is item 006's table: commits on the branch or files in the tree, `shipcraft red` only when no lock path is dirty, then the commit, then one open lock committed on the branch.
   - `resume` (`pr/journaled/resumable.rs` 136 to 300): the facts, then item 015's `last_good_fix` bypass, then `resume_at`, then the item's lines and the phase. A dirty tree is rule (b), whose Next says to `git stash push --include-untracked`. A redo commit at HEAD with the lock open and a clean tree is `ResumeAt::Green` (rule (e): HEAD's commit changes the lock, fact 1).
   - `run_item` (`crates/orq-cli/src/main.rs` 432 to 435) adds `with_packs(&items, journal)` only with `--pack`. No locked case passes both `with_packs` and a repair.
5. Agents: codex `-s workspace-write` denies every write under `.git`, in a worktree too (`docs/agents/README.md`, item 004). It writes files at the top of the checkout.
6. Locked prompts (read, not run): `phase_prompt.rs` pins the GREEN prompt exactly; `crates/orq-core/tests/run_green.rs` line 390 compares a GREEN request's prompt with `PhasePrompt::new(…)`; `run_with_packs.rs` and the run twins compare whole call logs. In `orq-cli`, the fake agents route by `*'You are the GREEN session.'*` anywhere in their arguments, and no case compares a GREEN prompt or a whole `codex.calls` exactly (`run_pack.rs` packs only mechanical items). So the prompt lines that only `orq run` adds change no locked case.

## Choices

1. Split (Status choice 1). The whole repair with signals, packs, a resumed repair RED and `--replace` needs about 35 cases. This slice needs 21, at most 24. The set-aside ships with its resume guard (Resume), because without it a restart after the set-aside would start a GREEN on the unrepaired test.
2. The signal is a file at the top of the checkout. The GREEN brief already says "report the test with the reason". A file is a fact orq reads, not words. Codex cannot write under `.git` (fact 5). The top of the checkout is the session's working folder in both agents. The file holds JSON, `{"test": "<case>", "reason": "<text>"}`, which both agents write reliably. orq reads it after every GREEN, not only when `git status` lists it, so a project that ignores `*.json` still gets the report. orq also reads it before every GREEN: a file already there is an earlier report, never this GREEN's (W13).
3. Builders keep the defaults. `FixPorts::with_repairs` takes the four new ports. `run_with_fixes` without it is unchanged, so `run_with_fixes.rs`, `run_with_limits.rs`, `run_with_packs.rs` and `replay_same_head.rs` keep their call logs. `orq run` always adds it. With `with_packs` too, the GREEN prompt gains no lines (the pack is pinned), and a report stops the run (W14) instead of starting the repair. The resume guard applies either way.
4. A GREEN that left the report is never committed. Item 007 row (b) no longer applies to it. An unreadable report stops the run too, because orq cannot tell what the GREEN meant. The exit does not matter: the file is the fact.
5. The set-aside and the restore (Status choice 5):
   - orq reads `git stash list`, pushes with its message, and reads the list again. `<S>` is the entry whose subject is exactly `On <branch>: <message>` and whose id was not in the first list. Something was saved only when there is such an entry. Then the tree must be clean.
   - The message names the item and the GREEN attempt, so another item's push or a person's own entry is never taken for orq's.
   - The restore checks that `<S>` is still listed, applies it by id, and drops exactly that entry. A newer entry above it does not matter.
   - `<S>` is recorded in the repair RED's start row and named in every line and refusal.
6. The report moves out of the tree before the stash, into `<common dir>/orq/items/<id>/wrong-test/green-<k>.json`. It moves before any check, so every `wrong_test` row names a kept file. The move is `WrongTestStore::keep_report` on `JournalFiles`, beside item 018's `PackStore` (a method named `keep` would make the locked `journal_packs.rs` ambiguous, E0034), with its item-id check. A GREEN that left only the report saves nothing, and nothing is restored (AGENTS.md).
7. The repair RED.
   - A new session, never resumed (ADR-002), with `[roles] red`. Its prompt is `RepairPrompt`, built after the set-aside from the RED brief, the item, the report, the lock and the RED commit. It holds none of the GREEN's files: they are in the stash.
   - Item 018's four obligations for "the item that runs the repair":
     - (1) No GREEN code in the report: the GREEN prompt says "quote no code". orq cannot check it, and a report that quotes code carries that code (Limits).
     - (2) How the report passes: inside the prompt, so it is in the agent's argument and on disk in the item folder. The journal holds only the test and the path.
     - (3) The prompt is built only after the set-aside.
     - (4) The pack builder (`Pack::with_repair`) is item 038's.
   - The facts table is item 006's (`red_steps` step 15), with the redo in place of `shipcraft red`. The session committed (orq only reads), or left files (orq runs `shipcraft red --redo` unless the lock is among them, then commits), or changed nothing, or left a partial state. Lock paths other than `<L>`, and the report file, are refused before anything is staged (fact 1's `--replace` commit). Then the redo fact: a clean tree, exactly the lock open, and HEAD's commit changes it.
   - The commit message is `test: repair the RED for item <id>`; the hook accepted it (fact 1).
   - The prompt says never to run `shipcraft red`, `shipcraft red --replace` or `git stash`. A repair that needs `--replace`, or a wrong interface, is said in the final message with nothing changed, and ends at W7.
8. One repair per RED, counted from the journal's repair RED starts. A restart cannot reset the count. A fresh RED (a new branch) starts the count again. A report that orq did not repair (W1, W14) does not count.
9. `--replace` stays a refusal. orq cannot tell a wrong rename from a needed one, and `--replace` writes a second lock with a reason a person must give.
10. The journal.
    - The reporting GREEN's end row: result `wrong_test`, the session's exit and tokens as for any end, and `"wrong_test": {"test": "<test>", "report": "<path>"}`. The reason stays out: a row must stay a whole-line append under 4,096 bytes (fact 4). The test is at most 1,024 bytes, so at most 2,048 escaped.
    - The repair RED's start row: phase `red`, the next RED attempt, `lock` and `red_commit` (the commit the repair starts from), and `"repair": {"stash": "<id>" | null}`.
    - Its end row: `ok` with `lock` and `red_commit` the redo commit, written after the restore, right before the new GREEN's start row. A stop before that ends it `refused` or `failed` by today's rule (item 012 choice 9).
11. A restart (item 013's resume path) with a repair under way is decided from the rows after `resume_at` gives `Green`, or gives `Pr` (a closed lock after a GREEN that reported a wrong test: R1, Resume step 4). A dirty tree or other facts keep today's decisions and texts.
    - The redo commit is not on the branch, or the open lock is no longer the reported one: R1, with the stash and the report named.
    - Otherwise the recorded stash, when still listed, is restored by id, and the new GREEN starts. When it is no longer listed, a line says so and the GREEN starts without it. A refusal there would repeat at every restart, since the entry cannot come back.
12. Every stop path of AGENTS.md is a three-line refusal (Next lines in Behavior). A stop after the report is kept names the report's path. A stop after the set-aside names the stash id and its message, or says where the work is.
13. Additive only. New `pub` items in `orq-core`; new methods on `ItemFiles`, `JournalFiles`, `GitCli` and `ShipcraftCli`; two additive journal keys. No locked case changes.

## Behavior

### Types and prompts (`orq-core`, pure)

- `WRONG_TEST_FILE` is `orq-wrong-test.json`.
- `WrongTestReport::new(test, reason)`:
  - `test`: every control character dropped (`\n` and `\t` too), then whitespace trimmed at both ends. Empty, or over 1,024 bytes after that: `None`.
  - `reason`: every control character but `\n` and `\t` dropped, then whitespace trimmed at both ends. Empty: `None`. Past 32,768 bytes it is cut at the last character boundary at or before that byte, and `cut()` is true.
- `PhasePrompt::with_wrong_test_report()`: on a GREEN prompt, these three lines and an empty line come right before the `Environment variables (names only):` line. On any other phase, the text does not change.
  - `If a locked test looks wrong, do not work around it: write the file orq-wrong-test.json at the top of the checkout, holding one JSON object {"test": "<the case as the open lock lists it>", "reason": "<why the item file says it is wrong>"}, quote no code in it, commit nothing even though the brief says Commit, and stop.`
  - `If the frozen interface itself looks wrong, report it the same way, with a test that shows it.`
  - `orq then sets your work aside, has a new RED session repair the test with shipcraft red --redo, restores your work and starts a new GREEN session.`
- `RepairPrompt::new(brief, item, item_path, lock, red_commit, report)` displays these lines, joined by `\n`, with no newline at the end:
  - `You are the RED session, repairing a locked test that a GREEN session reported wrong. Follow the phase brief below, for the item after it.`
  - an empty line, `----- .shipcraft/briefs/red.md -----`, the brief with trailing `\n` and `\r` removed, `----- end of .shipcraft/briefs/red.md -----`, an empty line;
  - `Item <id>: <title>`, `Item file: <item_path>`, an empty line;
  - the frozen interface block exactly as `PhasePrompt` writes it, or `No frozen interface in the item file.`; then an empty line;
  - `----- the GREEN's report: a locked test looks wrong; repair it from the item file and this report, never from GREEN code -----`, `Test: <test>`, the reason, `(cut at 32768 bytes)` only when `cut()`, `----- end of the GREEN's report -----`, an empty line;
  - `Lock <lock> is open, and the RED commit <red_commit> holds its tests. Repair the test the report names, from the item file. The GREEN's work is set aside: never look for it.` With `red_commit` `None`, `the RED commit at HEAD` replaces `the RED commit <red_commit>`.
  - `Keep every case the lock lists, under its name, and change only test files: shipcraft red --redo refuses a repair that drops or renames a case, and its commit takes no stub, product code or config.`
  - `Never run shipcraft red, shipcraft red --replace or git stash. If you leave the repaired tests uncommitted, orq runs shipcraft red --redo and commits them with the lock.`
  - `If the repair needs a renamed or dropped case, a changed stub, or a different interface, change nothing and say so in your final message: that needs a person.`
  - an empty line, `Environment variables (names only): none`, `Do this phase only, and start no other session.`
  - It never contains `You are the GREEN session.` (the locked CLI fakes route on it).
- `pending_repair(rows, item)` reads rows in file order, and only this item's rows count:
  - It takes the last `End` row of phase `green` with result `WrongTest`. It is `None` when there is none, or when a `Start` row of phase `green`, or a `Start` row of phase `red` without `is_repair()`, comes after it.
  - Otherwise `Some`:
    - `green_attempt()` is that row's attempt;
    - `lock()` is the `lock` of the `green` start row of the same attempt;
    - `red_commit()` is that start row's `red_commit`, else the `red_commit` of the item's last `red` end row with result `Ok` before it, else `None`;
    - `test()` and `report()` are that end row's `wrong_test()` and `wrong_test_report()`;
    - `stash()` is the `stash()` of the last `red` start row with `is_repair()` after it (`None` when none).
- `repairs_since_red(rows, item)`: the number of this item's `red` start rows with `is_repair()` after the item's last `red` start row that is not a repair (all of them when there is no such row).

### The GREEN with repairs on (`run_with_fixes` with `with_repairs`)

Item 007's steps 4 to 12 are unchanged, but for these:
- Step 4a, new: after the `orq: green started:` line and the pack (with `with_packs`), immediately before the start row's `journal:now`: `files.read(<root>)`. `Ok(None)` goes on. `Ok(Some(_))` or `Err(_)` is refusal W13; no row is written.
- Step 5: without `with_packs`, the GREEN's prompt is `PhasePrompt::new(Phase::Green, …).with_wrong_test_report()`. With `with_packs`, the pack is as today.
- Steps 7 and 8 (branch, RED commit on the branch) and step 9's `changed_paths` are unchanged and come first.
- Step 9a, new, right after step 9's `changed_paths`: `files.read(<root>)`.
  - `Ok(None)`: today's table, unchanged.
  - `Err(e)`: refusal W2. The GREEN's attempt ends as today (`refused` after exit 0 within time, else `failed`). Nothing is staged.
  - `Ok(Some(report))`: the progress line `orq: green reported a wrong test: <test>`. Then `store.keep_report(<root>, <common>, <id>, <k>)` gives `<P>`; on an error, `<P>` is `<root>/orq-wrong-test.json`. Then the GREEN's end row `wrong_test` with the session and `with_wrong_test(<test>, <P>)`. Then, in order:
    - `keep_report` failed: refusal W0;
    - `with_packs`: refusal W14;
    - HEAD moved (commits after the RED commit): refusal W1;
    - `repairs_since_red` is 1 or more: refusal W3;
    - else the repair below. Today's table is not reached: nothing is staged or committed.
- A refusal from the GREEN's facts prints the GREEN's final message first, as item 007's do (`orq: green final message:`).

### The repair

`<k>`: the reporting GREEN's attempt. `<R>`: the commit it started from (step 4's head). `<L>`: the open lock. `<root>`, `<common>`: the checkout and the common dir. `<M>`: `orq: item <id> green <k> set aside for a wrong-test repair`. `<sub>`: `On <branch>: <M>`. A port error is refusal W0 unless a step names another.
1. `stash.stash_entries()` gives `before`. `stash.stash_push(<M>)`. `stash.stash_entries()` gives `after`. `<S>` is the first entry of `after` whose subject is `<sub>` and whose id is not in `before`; saved when there is one. When the push fails, orq still reads `after` and names `<S>` in W0 if found.
2. The line `orq: set aside: stash <S>; report kept at <P>`, or `orq: set aside: nothing to stash; report kept at <P>`.
3. The repair RED's start row, right away, so the stash id is durable before anything else can stop the run: phase `red`, attempt one above the item's highest `red`, the `[roles] red` role, `lock` `<L>`, `red_commit` `<R>`, `with_repair(<S> or None)`.
4. `changed_paths` must be empty; else refusal W5. The RED brief (`briefs.brief(Phase::Red)`); a missing one is refusal W4.
5. The line `orq: repair red started: <red role>`. The session: `SessionRequest::new(<red role>, Phase::Red, <root>, <RepairPrompt text>, timeout)` with the session dir. The line `orq: repair red ended: <how>` (item 006's `<how>`).
6. `current_branch` must be the item's branch; else refusal W6 (left). `head` gives `<h>`. Moved when `<h>` differs from `<R>`. When moved, `contains(<R>)` must be true; else refusal W6 (rewrote).
7. When saved, `stash_entries` must still list `<S>`; else refusal W12.
8. `changed_paths` gives `<d>`:
   - not moved, `<d>` empty: refusal W7 (nothing).
   - moved, `<d>` not empty: refusal W7 (partial).
   - moved, `<d>` empty: the session committed; orq runs nothing.
   - not moved, `<d>` not empty:
     - A path of `<d>` under `.shipcraft/locks/` other than `<L>`, or `orq-wrong-test.json`: refusal W9 (left), before anything else.
     - When `<L>` is not in `<d>`: `redo.redo()`. `Ok(None)` (RED unchanged) is refusal W7 (unchanged). `Ok(Some(p))` with `p` other than `<L>` is refusal W9. Then the line `orq: shipcraft red --redo: redone <L>`.
     - Then `stage_all`, `commit("test: repair the RED for item <id>")`, the line `orq: commit: test: repair the RED for item <id>`, and `changed_paths` must be empty (else W9).
     - A `Refused` from `redo` or `commit` is refusal W8.
9. The redo fact: `shipcraft.status()`'s open locks must be exactly `[<L>]` (else W9). `head` gives `<F>`. `changed_by_head` must hold `<L>` (else W9). The line `orq: red repaired: lock <L> at <F>`.
10. The restore, only when saved: `stash_entries` must list `<S>` (else W10). `stash_restore(<S>)` (an error is W11). The line `orq: restored: stash <S>`.
11. Item 007's step 4 again, from `<F>`: its `rows.ok` ends the repair RED's row `ok` with `<L>` and `<F>`. Then the new GREEN (attempt `<k> + 1`) and its steps 4a to 12, with step 9a again.

The repair RED's attempt is open from step 3 to step 11. A stop in that span ends it by today's rule: `refused` after a session that exited 0 within time, else `failed`. W4 and W5 stop before the session and end it `failed`. A stop before step 3 leaves the GREEN's `wrong_test` row last. A stop after step 5 prints the repair RED's final message, as `orq: repair red final message:` then each line as `orq: > <line>`. A stop before step 5 prints the GREEN's, as `orq: green final message:`. The order is always: the quoted Shipcraft or port lines, then the final message, then the refusal.

### Refusals

Each is `orq refused: <what>`, `Why: <why>`, `Next: <next>`. `<agent>` and `<how>` are as in item 007, and `<base>`, `<branch>` and `<id>` as today. Shipcraft's or a port's lines are quoted first as progress lines, each as `orq: > <line>` (item 007's `shown_line`).

The shared Next, `NEXT(kept)`, is `<kept>; <hand>; <then>`:
- `<kept>`, one of:
  - K1, a listed stash: `the GREEN's work is in stash <S> ("<sub>" in git stash list), and its report in <P>`;
  - K2, no stash recorded: `orq recorded no stash of the GREEN's work (if git stash list shows "<sub>", that entry is it), and its report is in <P>`;
  - K3, before the set-aside: `the GREEN's work is still in the working tree, and its report is in <P>; set the work aside with git stash push --include-untracked before you repair`;
  - K3s, W5: `the GREEN's work is in stash <S> ("<sub>" in git stash list), <n> path(s) the stash did not take are still in the working tree, and its report is in <P>; set those aside with git stash push --include-untracked before you repair`;
  - K4, a stash no longer listed: `stash <S> is no longer in git stash list (git fsck --unreachable may still find it), and the GREEN's report is in <P>`.
- `<hand>`: `finish the repair by hand on <branch> as AGENTS.md says: fix the test from the report, never from the GREEN's code, run shipcraft red --redo and commit the test with the lock (a repair that renames or drops a case, or changes a stub, takes shipcraft red --replace --reason '<why>' instead: git add both lock paths it prints with the tests and stubs, and put the line it prints in the commit body; a report that the interface is wrong needs the item file's interface fixed first, and the corrected interface in the new RED's and GREEN's prompts)`.
- `<then>`:
  - with K1: `then either git stash apply <S> (it works wherever the entry is in git stash list), git stash drop that entry and finish the GREEN by hand (its commit closes the lock) and open the PR with shipcraft pr, or run orq run again: it restores <S> and starts a new GREEN from the repair commit`;
  - with K2 and K4: `then, if git stash list shows "<sub>", git stash apply that entry, drop it and finish the GREEN by hand (its commit closes the lock) and open the PR with shipcraft pr; otherwise run orq run again for a new GREEN from the repair commit`;
  - with K3: `then git stash apply the stash you made, drop it and finish the GREEN by hand (its commit closes the lock) and open the PR with shipcraft pr`.
  - K3s uses the first one, with `and the stash you made` after `git stash apply <S>`, and `drop both` in place of `git stash drop that entry`.
- `NEXTC(kept)`, the Next of a stop after the `orq: red repaired` line, is `the repair commit <F> is on <branch>; <kept>; <then>`, with no `<hand>`: the repair is done.

A stop that comes after a commit past `<R>` is on the branch (orq's repair commit or the session's) and before the `orq: red repaired` line starts its Next with `a commit after <R> is on <branch>, and orq never rewrites it; `. That covers W0 and W9 there.

The stops:
- W0, a port error from step 9a's `keep_report` to step 11:
  - `Failed { what, detail }`: `<what> failed during the wrong-test repair`, Why `<detail>` (control characters dropped), Next `NEXT`.
  - `Missing { program }`: `<program> is not installed or not on PATH`, Why `orq run starts <program> for the wrong-test repair`, Next `NEXT`.
  - `Refused(r)`: first the progress line `orq: the wrong-test repair stopped on this refusal:` and r's lines; then `a step of the wrong-test repair refused`, Why `its refusal is in the lines above`, Next `NEXT`.
  - `<kept>` is K3 before step 1's push succeeds (K1 when step 1 found `<S>` after a failed push), K2 or K1 after it.
  - After the `orq: red repaired` line (step 10, and Resume step 3), the Next is `NEXTC` instead of `NEXT`.
- W1: `the green session reported a wrong test and committed after the RED commit (<agent>, <how>)`; Why `a repair starts from the RED commit <R>, and the GREEN's commits cannot be set aside without rewriting <branch>, which orq never does`; Next `read the report in <P>; as AGENTS.md says after a GREEN commit, repair the test with shipcraft red --redo on <branch> by hand, or open the new RED on a new branch; orq never rewrites <branch>`.
- W2: `the green session left orq-wrong-test.json, and orq cannot read it (<agent>, <how>)`; Why `<detail>; orq commits no GREEN that left a report`; Next `read the file and the session's final message above; repair the test as AGENTS.md says, or remove the file and start the GREEN again by hand on <branch>`. `<detail>` is the port's `Failed` detail.
- W3: `the green session reported a wrong test after orq's repair: <test>`; Why `orq ran <n> repair(s) since the RED of lock <L>, and it runs one per RED; this one needs a person`; Next `read the report in <P> and the item file; repair the test by hand as AGENTS.md says, or fix the item file on <base> and start over with git switch <base> && git branch -D <branch>`.
- W4: `no RED brief (.shipcraft/briefs/red.md)`; Why `the repair RED's prompt starts with Shipcraft's RED brief`; Next `NEXT`.
- W5: `the working tree on <branch> is not clean after git stash push --include-untracked`; Why `<n> changed path(s) remain, the first <p>; the repair RED must not see the GREEN's work`; Next `NEXT(K3s)`, or `NEXT(K3)` when nothing was saved.
- W6, left: `the repair red session left <branch>: <current> is checked out`, Why `orq commits a repair only on the item's branch`. Rewrote: `the repair red session rewrote <branch>: <R> is no longer on it`, Why `a repair adds commits after <R> and never rewrites it`. Next `NEXT`.
- W7:
  - nothing: `the repair red session changed nothing (<agent>, <how>)`, Why `no commit after <R> and no change in the working tree; its final message above may say why`;
  - partial: `the repair red session left a partial repair (<agent>, <how>)`, Why `it committed after <R> and left <n> changed path(s) uncommitted`;
  - unchanged: `the repair red session changed no locked test (<agent>, <how>)`, Why `shipcraft red --redo found lock <L> unchanged`.
  - Next `NEXT`.
- W8: `Shipcraft refused the repair of lock <L>`; Why `<step> refused it, in the lines above; a redo keeps every locked case under its name, leaves at least one failing, and its commit holds only the tests and the lock`, where `<step>` is `shipcraft red --redo` or `the commit hook`; Next `NEXT`. Shipcraft's lines come first, after the progress line `orq: shipcraft refused the repair:`.
- W9: `the repair left no redo commit of lock <L> on <branch>`. Why, one of:
  - `the repair left <p>; a repair rewrites only <L> and the tests`;
  - `shipcraft red --redo redone <path>, not <L>`;
  - `<n> changed path(s) after the repair commit, the first <p>`;
  - `shipcraft status lists open locks <list or none>; a repair keeps exactly <L> open`;
  - `HEAD's commit <F> does not change <L>`.
  - Next `NEXT`.
- W10: `stash <S> is no longer in git stash list`; Why `orq restores only its own entry, by id, after it checks the list`; Next `NEXTC(K4)`.
- W11: `orq could not restore stash <S>`; Why `<what>: <detail>`; Next `the repair commit <F> is on <branch>; what the apply restored, if anything, is in the working tree, and git keeps "<sub>" in git stash list after a failed apply; resolve it (git status), drop that entry once its changes are in the tree (git stash drop stash@{<n>} with the n git stash list shows for it), finish the GREEN by hand (its commit closes the lock), then open the PR by hand with shipcraft pr (orq run refuses an item whose GREEN reported a wrong test once its lock closed)`. There is no "run orq run again": before the GREEN is finished a restart would apply the same entry into the same conflict, and after it Resume step 4 refuses.
- W12: `the repair red session changed git's stash: stash <S> is no longer in git stash list`; Why `the GREEN's work may now be in the working tree, and orq commits only the repaired tests`; Next `NEXT(K4)`.
- W13: `orq-wrong-test.json is already at the top of <root> before the green session starts`; Why `orq reads that file only as the report of the GREEN that runs next` (with `; <detail>` when the read failed); Next `move it away (the report of an earlier session), then run orq run again`.
- W14: `the green session reported a wrong test, and orq run --pack does not run the repair yet: <test>`; Why `the repair RED's pack is item 038's; orq commits no GREEN that left a report`; Next `read the report in <P>; repair the test by hand as AGENTS.md says, and finish the GREEN by hand (its commit closes the lock)`. A restart refuses R1 until a redo commit is on the branch, and refuses R1 with the closed-lock Why when the lock closed (Resume step 4), so it never opens the PR.
- R1 (restart): `item <id> stopped in a wrong-test repair on <branch>`. Why, one of:
  - `green attempt <k> reported <test> as a wrong test, and no redo commit followed <from>; orq does not resume a repair before its redo commit` (`<from>` written `the RED commit` when `red_commit()` is `None`; `reported a wrong test` when `test()` is `None`, in both Whys);
  - `green attempt <k> reported <test> as a wrong test against lock <L>, and the open lock is now <L2>; a repair keeps <L>`;
  - `green attempt <k> reported <test> as a wrong test, and lock <L> closed after it; orq opens no PR for a GREEN that reported a wrong test` (Resume step 4, when the decision is `ResumeAt::Pr`), whose Next is Resume step 4's instead of the one below.
  - Next `NEXT` with `<P>` = `report()` (or `<root>/orq-wrong-test.json` when `None`), and K1 when `stash()` is `Some` and listed, K4 when `Some` and not listed, else K2.

### Resume

In `resume` (item 013), after `resume_at` gives `Green { lock }` and before the item's lines, when `with_repairs` is given (with or without `with_packs`) and `pending_repair(rows, id)` is `Some(p)`, steps 1 to 3 run (step 4 covers `ResumeAt::Pr`):
1. `head` gives `<H>`.
2. `<H>` equals `p.red_commit()`, or `p.red_commit()` is `None`, or `p.lock()` is `Some` and differs from `lock`: refusal R1 (it reads `stash_entries` when `p.stash()` is `Some`). Nothing starts and no row is written.
3. Else the item's lines as today (`orq: resuming item <id> at green on <branch>`). Then, when `p.stash()` is `Some(<S>)`: `stash_entries`. When it lists `<S>`: `stash_restore(<S>)` (an error is W11, with `<F>` = `<H>`) and the line `orq: restored: stash <S>`. When it does not: the line `orq: stash <S> is no longer in git stash list; orq did not restore it`. A `stash_entries` error is W0 with `NEXTC(K1)` and `<F>` = `<H>`. Then the GREEN as today, with step 4a.
4. When `with_repairs` is given, `pending_repair(rows, id)` is `Some(p)`, and the decision is `ResumeAt::Pr` (from `resume_at`, or from item 015's `last_good_fix` bypass): refusal R1 with the Why `green attempt <k> reported <test> as a wrong test, and lock <L> closed after it; orq opens no PR for a GREEN that reported a wrong test`. Its Next is `read the report in <P>; if a redo commit of <L> on <branch> came before the GREEN that closed it, the repair is done: open the PR by hand with shipcraft pr; otherwise, as AGENTS.md says after a GREEN commit, repair the test by hand on <branch>, or open the new RED on a new branch; orq never rewrites <branch>`. Nothing starts and no row is written.
5. `pending_repair` is `None`, or the decision is anything else: today's resume, unchanged.

### Adapters

- `ItemFiles` (`orq-adapter-item-files`) implements `WrongTestFiles`:
  - `read(root)`: `<root>/orq-wrong-test.json` (`orq_core::WRONG_TEST_FILE`) by `symlink_metadata`. Missing: `Ok(None)`. Otherwise `Err(Failed { what: "orq-wrong-test.json", detail })` when:
    - it is not a regular file: `orq-wrong-test.json is not a regular file`;
    - it is over 65,536 bytes: `orq-wrong-test.json is over 65536 bytes`;
    - it is not UTF-8 JSON whose top is an object with a string `test` and a string `reason` (other keys are ignored): `orq-wrong-test.json is not a JSON object with the strings test and reason`;
    - `WrongTestReport::new` gives `None`: `orq-wrong-test.json has an empty test or reason, or a test over 1024 bytes`.
- `JournalFiles` (`orq-adapter-journal`) implements `WrongTestStore`:
  - `keep_report(root, common_dir, item, attempt)`: the item id is checked as `PackStore::keep` checks it (fact 4). A bad id is `Failed { what: "orq-wrong-test.json", detail: "item id <shown> cannot name a folder" }`.
  - It makes `<common_dir>/orq/items/<item>/wrong-test/`, moves `<root>/orq-wrong-test.json` to `green-<attempt>.json` there (rename; when rename fails, copy then remove), replacing a file there, and returns that path.
  - A failure: `Failed { what: "orq-wrong-test.json", detail: "cannot move it to <path>: <error>" }`.
- `GitCli` implements `VcsStash`, with its own `run` (the `GIT_*` strip and the ceiling):
  - `stash_entries`: `git stash list --format=%H%x09%gs`. Exit 0: each line's id and subject, in order. Anything else: `Failed { what: "git stash list", detail }`.
  - `stash_push(message)`: `git stash push --include-untracked -m <message>`. Exit 0: `Ok(())`. Else `Failed { what: "git stash push", detail: <ended> }`.
  - `stash_restore(stash)`:
    - `git stash apply <stash>`. Not exit 0: `Failed { what: "git stash apply", detail: <ended> }`, where `<ended>` names the exit and the last non-blank line of stderr, else of stdout (fact 2).
    - Then `git stash list --format=%H` gives the index `n` of `<stash>`, and `git rev-parse stash@{<n>}` must print `<stash>` right before `git stash drop stash@{<n>}`. When it is not listed or moved: `Failed { what: "git stash drop", detail: "stash <stash> moved in git stash list; it is kept" }`.
- `ShipcraftCli` implements `ShipcraftRedo`: `shipcraft red --redo` in the project, stdin closed, no session marker.
  - Exit 0 with a stdout line holding `RED redone at <path>: `: `Ok(Some(<path>))`.
  - Exit 0 with a line holding `RED unchanged: `: `Ok(None)`.
  - Exit 0 with neither: `Failed { what: "shipcraft red --redo", detail: "exited with 0 without a RED redone or RED unchanged line; stdout: <stdout trimmed>" }`.
  - Exit 1 with a three-line refusal on stderr: `Refused(<it>)`. Exit 1 without: `Failed { …, detail: "exited with 1 without a refusal; stderr: <stderr trimmed>" }`.
  - Other codes and signals are worded as `red()` words them. A missing program: `Missing`.

### The command line

`run_item` always adds `.with_repairs(&items, journal, &git, &shipcraft)`. No flag, usage line or exit code changes.

### Limits and open points for later items (not tested here)

- Item 038, the second slice:
  - A signal during the repair: the watcher's refusal (item 008, `interrupted_refusal`) still says to set the files aside and `git branch -D`; it does not name the stash. The stash stays in `git stash list` under orq's message, and a restart names it (R1) or restores it. Item 038 adds a progress line `follow()` can read and an additive pure refusal.
  - The repair under `--pack`: `Pack::with_repair(test, lock)` after `with_green_report`, and the GREEN pack's report lines. This slice refuses W14.
  - A restart before the redo commit refuses (R1). Item 038 starts a new repair RED from the kept report and the recorded stash. Until then, R1 deviates from spec-02's "a new attempt starts".
  - A fix session that finds a locked test wrong: the fix prompt has no report lines, and a fix session's report file would be a protected-path question.
  - `shipcraft red --replace`: a refusal names it.
- orq never corrects the frozen interface. A report that the interface is wrong ends at W7 (the prompt says to change nothing) or W8. Their Next says to fix the item file's interface and give the corrected interface to the new RED and GREEN (AGENTS.md).
- A report with commits after the RED commit is W1. A closed lock implies such commits, so it is W1 too, and a restart refuses R1 (criterion 18 (e)) instead of opening the PR. This holds after a finished repair too (W10, W11, or a repair and GREEN finished by hand): orq cannot tell a redo commit from the lock's other commits once it closed, so the PR is opened by hand with shipcraft pr, as those Next lines say. Item 038 may record the redo commit to lift this. If the GREEN committed the report file, `keep_report` leaves its deletion in the tree.
- A report from a session that timed out or exited non-zero is honored. A repair RED that timed out or exited non-zero still gets the redo and the commit, as item 006 does; the hook's checks are the only guard.
- The GREEN brief ends with `Commit.`. A GREEN that follows it after a report gets W1. The prompt line says to commit nothing, but orq cannot enforce it.
- The repair RED can read the stash (`git stash show -p`). The prompt tells it not to look. Only a separate checkout would hide it. Git-ignored build output (for example `target/`) is not stashed, so the repair RED can see compiled GREEN artifacts.
- A report that quotes code carries that code into the repair RED's prompt and the item folder. orq cannot tell code from prose.
- The report goes in the agent's argument, so `ps` shows it while the session runs, as every prompt does.
- A project that tracks a file named `orq-wrong-test.json` at its top cannot run a GREEN: W13 refuses before each one. Not supported.
- Dirty restarts. A stop that leaves files in the tree (W5, W7 partial, W8, W9 with paths, W11, W12, or a crash after a restore) meets item 013's dirty-tree refusal first, with its locked text. That text does not name orq's stash. Following it pushes a person's entry above `<S>`, which no longer matters: orq restores by id. A W9 stop after a repair commit that does not change `<L>` meets item 013's rule (f) refusal on restart instead, whose text does not name orq's stash either.
- A crash between `keep_report` and the push leaves a dirty tree (item 013's refusal). A crash between the push and the start row leaves a clean tree and no recorded stash. R1 then says K2, which names orq's message.
- After an interrupted repair RED, `orq status` and the queue planner show the item as resumable (its last row is `red interrupted`). Each start refuses R1 and writes no row. Item 030 choice 7 keeps one `orq queue` from retrying it.
- Parallel items. orq finds its entry by a message that names the item and the attempt, and restores by id. One window is left: in `stash_restore`, between `git rev-parse stash@{<n>}` and `git stash drop`, another push can shift the index (milliseconds). A wrongly dropped entry's id is still in its own item's journal row, and `git stash apply <id>` restores it until git's gc.
- A journal row stays under 4,096 bytes while the common dir's path is under about 900 bytes. Past that, an append may not be whole under parallel writers (item 012 fact 4).
- `git stash` needs a committer identity, as orq's commits already do.
- An orq at 0.11 or earlier ignores the `repair` and `wrong_test` keys and would resume a mid-repair branch at green.
- `orq report` counts the repair RED as a RED attempt and the reporting GREEN as `wrong_test` (item 019 shows both already).
- The live check, by hand, after the GREEN, recorded in the PR: a throwaway clone with Shipcraft's hooks, a behavior item whose RED locks a wrong expectation, and fake `codex` scripts (no real agent) that write the report, the repair and the GREEN's code. Run `orq run <clone> <item>`, then `--worktree`. Check that `git stash list` is as before and the lock closed.

## Frozen interface

```rust
// crates/orq-core (new public items; nothing existing changes)

/// Item 037: the file a GREEN writes at the top of its checkout to report a wrong test.
pub const WRONG_TEST_FILE: &str = "orq-wrong-test.json";

/// A GREEN's wrong-test report, filtered as Behavior says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrongTestReport { /* private */ }
impl WrongTestReport {
    pub fn new(test: &str, reason: &str) -> Option<WrongTestReport>;
    pub fn test(&self) -> &str;
    pub fn reason(&self) -> &str;
    /// True when the reason was cut at 32,768 bytes.
    pub fn cut(&self) -> bool;
}

impl PhasePrompt {
    /// A GREEN prompt also says how to report a wrong test; no effect on another phase.
    pub fn with_wrong_test_report(self) -> PhasePrompt;
}

/// The prompt of a repair RED session (item 037).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepairPrompt { /* private */ }
impl RepairPrompt {
    pub fn new(
        brief: &str,
        item: &ItemSpec,
        item_path: &str,
        lock: &str,
        red_commit: Option<Sha>,
        report: &WrongTestReport,
    ) -> RepairPrompt;
}
impl std::fmt::Display for RepairPrompt { /* Behavior */ }

/// Port: the wrong-test report a GREEN leaves in its checkout. Never gains a required method.
pub trait WrongTestFiles {
    /// `<root>/orq-wrong-test.json`: `Ok(None)` when it does not exist.
    fn read(&self, root: &Path) -> Result<Option<WrongTestReport>, ToolError>;
}

/// Port: the item folder that keeps a report. Never gains a required method.
pub trait WrongTestStore {
    /// Moves `<root>/orq-wrong-test.json` to
    /// `<common_dir>/orq/items/<item>/wrong-test/green-<attempt>.json`; that path.
    /// Not named keep: JournalFiles also implements PackStore::keep, and the locked journal_packs.rs (use orq_core::*) would no longer compile (E0034).
    fn keep_report(
        &self,
        root: &Path,
        common_dir: &Path,
        item: &str,
        attempt: u32,
    ) -> Result<PathBuf, ToolError>;
}

/// Port: git's stash for the repair. Never gains a required method.
pub trait VcsStash {
    /// `git stash list`, newest first: each entry's commit id and subject.
    fn stash_entries(&self) -> Result<Vec<(Sha, String)>, ToolError>;
    /// `git stash push --include-untracked -m <message>`.
    fn stash_push(&self, message: &str) -> Result<(), ToolError>;
    /// `git stash apply <stash>`, then the drop of exactly that entry.
    fn stash_restore(&self, stash: &Sha) -> Result<(), ToolError>;
}

/// Port: `shipcraft red --redo`. Never gains a required method.
pub trait ShipcraftRedo {
    /// The lock path of its `RED redone at <path>: …` line; `None` for `RED unchanged`.
    fn redo(&self) -> Result<Option<String>, ToolError>;
}

impl<'a> FixPorts<'a> {
    /// Item 037: a GREEN may report a wrong test, and orq runs the repair (with
    /// `with_packs`, it refuses instead). Also turns on the resume guard.
    pub fn with_repairs(
        self,
        files: &'a dyn WrongTestFiles,
        store: &'a dyn WrongTestStore,
        stash: &'a dyn VcsStash,
        redo: &'a dyn ShipcraftRedo,
    ) -> Self;
}

impl AttemptStart {
    /// A repair RED's start row, with the stash the GREEN's work went to.
    pub fn with_repair(self, stash: Option<Sha>) -> AttemptStart;
    pub fn is_repair(&self) -> bool;
    /// `None` when not a repair or nothing was stashed.
    pub fn stash(&self) -> Option<Sha>;
}
impl AttemptEnd {
    /// The reported test and the kept report's path.
    pub fn with_wrong_test(self, test: &str, report: &str) -> AttemptEnd;
    pub fn wrong_test(&self) -> Option<&str>;
    pub fn wrong_test_report(&self) -> Option<&str>;
}

/// A repair under way, from the journal (Behavior).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingRepair { /* private */ }
impl PendingRepair {
    pub fn green_attempt(&self) -> u32;
    pub fn lock(&self) -> Option<&str>;
    pub fn red_commit(&self) -> Option<Sha>;
    pub fn test(&self) -> Option<&str>;
    pub fn report(&self) -> Option<&str>;
    pub fn stash(&self) -> Option<Sha>;
}
pub fn pending_repair(rows: &[JournalRow], item: &str) -> Option<PendingRepair>;
pub fn repairs_since_red(rows: &[JournalRow], item: &str) -> u32;

// crates/orq-adapter-item-files
impl orq_core::WrongTestFiles for ItemFiles { /* Behavior */ }
// crates/orq-adapter-journal
impl orq_core::WrongTestStore for JournalFiles { /* Behavior */ }
// crates/orq-adapter-git
impl orq_core::VcsStash for GitCli { /* Behavior */ }
// crates/orq-adapter-shipcraft
impl orq_core::ShipcraftRedo for ShipcraftCli { /* Behavior */ }
```

The journal's JSON gains two optional keys (Choice 10):
- a start row's `"repair": {"stash": "<40 or 64 hex>" | null}`;
- an end row's `"wrong_test": {"test": "<text>", "report": "<path>"}`. `test` is non-empty, at most 1,024 bytes, with no control character; `report` is non-empty.

Rows without them read as today. A present key with another shape makes the line one this orq does not read (skipped, as a bad `guides` is).

## Acceptance criteria (countable)

### In `orq-core`, pure (`crates/orq-core/tests/wrong_test.rs`)

`GREEN` and `RED` are the fixture briefs `phase_prompt.rs` includes. `item(i)` = `ItemSpec::new("002", "A title", Lane::Behavior, i)`. `LOCK` = `.shipcraft/locks/66a3beb6a1da.json`. `R` = forty `a`s. `S` = forty `5`s. `KEPT` = `/work/project/.git/orq/items/002/wrong-test/green-1.json`. `rep()` = `WrongTestReport::new("t::b", "The item says 4.").unwrap()`.

1. The report and the GREEN lines.
   - `WRONG_TEST_FILE == "orq-wrong-test.json"`.
   - `WrongTestReport::new("  t::\u{1b}b\n", "The item says 4.\u{1b}[0m\n\n")` has `test()` `t::b` and `reason()` `The item says 4.[0m`. `new("a\tb", " x\n\ty ")` has `test()` `ab` and `reason()` `x\n\ty`. Both have `cut()` false.
   - `None` for `new("", "r")`, `new(" \n\t", "r")`, `new("t", "")`, `new("t", " \n\t\u{7}")`, and a test of 1,025 `a`s. A test of 1,024 `a`s is `Some`.
   - A reason of `a` then 16,384 `é` (32,769 bytes) is kept as `a` then 16,383 `é` (32,767 bytes), with `cut()` true.
   - `PhasePrompt::new(Phase::Green, GREEN, &item(Some("fn run();")), "p.md").with_wrong_test_report().to_string()` equals the same prompt without the builder, with the three lines of Behavior and an empty line inserted right before its `Environment variables (names only): none` line. With `.with_env_names(&["B", "A"])` before or after the builder, the text is the same, and that line reads `A, B`.
   - (boundary) `PhasePrompt::new(Phase::Red, RED, …).with_wrong_test_report()` and `Phase::Fix` give the text without the builder, exactly.
2. The repair prompt. `RepairPrompt::new(RED, &item(Some("fn run();")), "docs/items/item-002-a.md", LOCK, Some(sha(R)), &rep()).to_string()` is exactly the lines of Behavior, joined by `\n`, with no newline at the end. That means the RED brief trimmed of trailing `\n` and `\r`, the interface block, `Test: t::b`, `The item says 4.`, no `(cut at 32768 bytes)` line, `Lock .shipcraft/locks/66a3beb6a1da.json is open, and the RED commit <R> holds its tests. …`, and the three rule lines. It does not contain `You are the GREEN session.`
   - (boundary) With `item(None)` and `red_commit` `None`: the interface block is the one line `No frozen interface in the item file.`, and the lock line reads `… is open, and the RED commit at HEAD holds its tests. …`; every other line is the same.
   - (boundary) With criterion 1's cut report: the line after the reason is `(cut at 32768 bytes)`.
3. The journal functions. Rows are built with item 012's types for item `002` (`s`/`e` as in `run_with_fixes.rs`):
   - `g1s` = green 1 start with lock `LOCK` and `red_commit` `R`;
   - `wt` = green 1 end `WrongTest` `.with_wrong_test("t::b", KEPT)`;
   - `r2` = red 2 start `.with_repair(Some(sha(S)))`.
   - Cases:
     - `pending_repair(&[], "002")` and `pending_repair(&[red 1 start, red 1 end ok, g1s, green 1 end ok], "002")` are `None`.
     - `[red 1 s, red 1 e ok, g1s, wt]`: `Some` with `green_attempt()` 1, `lock()` `Some(LOCK)`, `red_commit()` `Some(R)`, `test()` `Some("t::b")`, `report()` `Some(KEPT)`, `stash()` `None`.
     - The same with a green 1 start that has no `red_commit`, and red 1's end `ok` with `red_commit` `R`: `red_commit()` `Some(R)`. With neither: `None`.
     - Adding `r2`, then a red 2 end `Refused`: `stash()` `Some(S)`. Adding another repair start, red 3 `.with_repair(None)`: `stash()` `None`.
     - Adding a green 2 start after `wt`: `None`. Adding a red 3 start without `with_repair` after `wt` (a fresh RED after a start-over): `None`; the same with `r2` between `wt` and red 3: `None`. Rows of item `003` with the same shapes do not count for `002`.
     - `repairs_since_red`: 0 for `[]`; 0 for `[red 1 s, g1s, wt]`; 1 for that plus `r2`, a green 2 start and a green 2 end `WrongTest`; 0 for those rows plus a red 3 start without `with_repair` (a fresh RED).
     - `AttemptStart::new(…).with_repair(Some(sha(S)))` has `is_repair()` true and `stash()` `Some(S)`; `with_repair(None)`: true and `None`; a start without it: false and `None`. `AttemptEnd::new(…).with_wrong_test("t::b", KEPT)` has `wrong_test()` `Some("t::b")` and `wrong_test_report()` `Some(KEPT)`; without it, both `None`.

### In `orq-adapter-journal` (`crates/orq-adapter-journal/tests/journal_repair.rs`)

4. The keys. Through `JournalFiles` on a new common dir (as `journal_files.rs` does):
   - appending `r2` writes one line whose object has `"repair": {"stash": "<S>"}`; `.with_repair(None)` writes `"repair": {"stash": null}`; a start without it has no `repair` key;
   - appending `wt` writes `"result": "wrong_test"` and `"wrong_test": {"test": "t::b", "report": "<KEPT>"}`, and no `reason`; an end without it has no `wrong_test` key;
   - reading back gives rows equal to those appended;
   - (boundary) a hand-written line with `"repair": {"stash": "xyz"}`, one with `"repair": 1`, one with `"wrong_test": {"test": "", "report": "p"}` and one with `"wrong_test": {"test": "t"}` are skipped (their line numbers in `skipped()`). A line without the keys reads as today.
5. The keep. `JournalFiles::new()` with `D` a new canonical folder holding `orq-wrong-test.json` and `C` another:
   - `keep_report(D, C, "002", 3)` returns `C/orq/items/002/wrong-test/green-3.json`, which holds the file's bytes. `D/orq-wrong-test.json` no longer exists. A second file kept with the same arguments replaces it.
   - (boundary) `keep_report(D, C, "../x", 1)` and `keep_report(D, C, "", 1)`: `Err(Failed { what: "orq-wrong-test.json", detail })` with `detail` `item id ../x cannot name a folder` and `item id  cannot name a folder`. The file stays in `D`, and nothing is created under `C`.
   - With no file in `D`: `Err(Failed { what: "orq-wrong-test.json", .. })` whose detail starts `cannot move it to `.

### In `orq-adapter-item-files` (`crates/orq-adapter-item-files/tests/wrong_test_file.rs`)

6. `ItemFiles::new(<D>)` with `D` a new canonical folder.
   - No file: `read(D)` is `Ok(None)`.
   - `{"test":"t::b","reason":"The item says 4.","extra":1}`: `Some(rep())`.
   - Each of these is `Err(Failed { what: "orq-wrong-test.json", detail })` with the detail of Behavior: a folder of that name; a symbolic link to a valid file; 65,537 bytes of spaces; `[]`; `{"test":"t::b"}`; `{"test":1,"reason":"r"}`; bytes `0xff 0xfe`; `{"test":" ","reason":"r"}`.
   - (boundary) 65,536 bytes (a valid object padded with spaces): `Some`.

### In `orq-adapter-git` (`crates/orq-adapter-git/tests/git_stash.rs`)

7. Real temporary repositories, built as `git_cli.rs` builds them (one commit, a committer identity). The adapter is `GitCli::new(<repo>).with_environment(&[("LC_ALL", "C"), ("PATH", <PATH>), ("HOME", <HOME>)])`, as `remote_base.rs` does. `M` = `orq: item 002 green 1 set aside for a wrong-test repair`.
   - `stash_entries()` is `Ok(vec![])`.
   - A person's entry first: an untracked `mine.txt`, `git stash push -u -m mine`. Then a tracked file changed and an untracked file added. `stash_push(M)` is `Ok`. `stash_entries()` is two entries: first `(git rev-parse stash@{0}, "On <branch>: " + M)`, then `(git rev-parse stash@{1}, "On <branch>: mine")`. `git status --porcelain` prints nothing.
   - (boundary) On a clean tree, `stash_push(M)` is `Ok` and `stash_entries()` is unchanged.
   - `git stash push -u -m later` of a new untracked file buries orq's entry. `stash_restore(<orq's id>)` restores the tracked and the untracked file. `git stash list` is then exactly the `later` and `mine` entries.
   - A conflicting restore (the stash changed a file that a commit after it changed too, fact 2): `Err(Failed { what: "git stash apply", detail })` with `detail` starting `exit 1`, and `git stash list` still has orq's entry.

### In `orq-adapter-shipcraft` (`crates/orq-adapter-shipcraft/tests/shipcraft_redo.rs`)

8. `ShipcraftCli::with_program(<project>, <fake>)`, the fake a script as `shipcraft_cli.rs` writes them, recording its arguments:
   - It prints fact 1's success stdout (nine lines) and the two stderr lines, exit 0: `redo()` is `Ok(Some(".shipcraft/locks/50748085dc2e.json"))`, and the fake got exactly `red`, `--redo`, with stdin empty. With `with_session_marker("ORQ_SESSION", "037-marker")` called first, the fake's `${ORQ_SESSION:-none}` is not `037-marker`. (The case does not assume the variable is unset, since local CI may set it.)
   - The `RED unchanged` stdout, exit 0: `Ok(None)`.
   - Fact 1's renamed-case refusal on stderr, exit 1: `Err(Refused(r))` with `r.text()` those three lines.
   - (boundary) Exit 0 printing only `shipcraft: x`: `Err(Failed { what: "shipcraft red --redo", detail })`, `detail` starting `exited with 0 without a RED redone or RED unchanged line; stdout: `. Exit 1 with only `shipcraft: running the suite ()` on stderr: `detail` `exited with 1 without a refusal; stderr: shipcraft: running the suite ()`. A missing program: `Err(Missing { … })`.

### In `orq-core`, the run (`crates/orq-core/tests/run_repair.rs`)

The fakes and helpers are those of the locked `run_with_fixes.rs`, copied: `Fake`, `JournalFake`, `Probe`, `FixFake`, `behavior`, `fixing`, `resumed_green`, `s`, `e`, `t`, `sha`, `pr`, `good`, the constants (`R`, `H`, `LOCK`, `TEST`, `COMMON`, `B`, `F1`, `N`, …, unchanged) and what they call. These are added:
- `S` = forty `5`s; `KEPT` = `/work/project/.git/orq/items/002/wrong-test/green-1.json`; `MSG` = `orq: item 002 green 1 set aside for a wrong-test repair`; `SUB` = `On item/002-rounds-and-sha: ` + `MSG`; `MINE` = `(sha(N), "On main: mine")`.
- `RepairFake` implements `WrongTestFiles`, `WrongTestStore`, `VcsStash` and `ShipcraftRedo`. Each call logs in `Fake`'s call log: `report:read:<root>`, `report:keep:<root>:<common>:<item>:<attempt>`, `stash:entries`, `stash:push:<message>`, `stash:restore:<id>`, `redo`. Each returns the next queued result. When none is queued, `report:read` returns `Ok(None)` and `report:keep` returns `<common>/orq/items/<item>/wrong-test/green-<attempt>.json`.
- `repairing(j, x, r)` is `fixing` with `FixPorts::new(…).with_repairs(r, r, r, r)`. "The twin" is `fixing` on a second, identical setup.
- `reporting()` is `behavior(0)` with these facts:
  - GREEN 1's session exits 0 and leaves `HEAD` at `R` with `changed_paths` `[crates/demo/src/green.rs, orq-wrong-test.json]`;
  - `report:read` gives `Ok(None)` (step 4a), then `Some(rep())` (step 9a), then `Ok(None)` after;
  - the stash entries are `[]`, then `[(S, SUB)]` three times;
  - the repair RED (codex) exits 0 and leaves `[crates/x/tests/a.rs]`; `redo` gives `Some(LOCK)`; the commit succeeds; the tree is then clean; `status` lists `[LOCK]`; `head` then gives `F1` with `changed_by_head` `[LOCK, crates/x/tests/a.rs]`; the restore succeeds;
  - GREEN 2 (claude) exits 0, commits, and the lock closes; then the PR is approved and merged as in `behavior(0)`.
- `RN(kept)` is `NEXT(kept)` of Behavior for item `002`, green attempt 1, branch `item/002-rounds-and-sha`, `<P>` `KEPT` (unless a case says another).

9. The repair, end to end in the core. `repairing` on `reporting()`:
   - The result is `Ok`, with the twin-of-`behavior(0)`'s item, branch, lock, PR and merge commit.
   - The progress is `behavior(0)`'s through `orq: green ended: exit 0`, then exactly:
     - `orq: green reported a wrong test: t::b`, `orq: set aside: stash <S>; report kept at <KEPT>`;
     - `orq: repair red started: codex`, `orq: repair red ended: exit 0`, `orq: shipcraft red --redo: redone <LOCK>`, `orq: commit: test: repair the RED for item 002`, `orq: red repaired: lock <LOCK> at <F1>`, `orq: restored: stash <S>`;
     - `orq: green started: claude`, `orq: green ended: exit 0`, then `behavior(0)`'s lines from `orq: green committed: lock <LOCK> closed` on.
   - The call log, kept only for `run`, `brief:Red`, `redo`, `stage_all` and the calls that start with `report:`, `stash:` or `commit:`, is exactly: `report:read:/work/project`, `run`, `report:read:/work/project`, `report:keep:/work/project:/work/project/.git:002:1`, `stash:entries`, `stash:push:<MSG>`, `stash:entries`, `brief:Red`, `run`, `stash:entries`, `redo`, `stage_all`, `commit:test: repair the RED for item 002`, `stash:entries`, `stash:restore:<S>`, `report:read:/work/project`, `run`, `report:read:/work/project`, counted from RED 1's last call. After it come exactly `behavior(0)`'s calls of these kinds that follow its GREEN's `run`. Also:
     - one `changed_paths` comes between the second `stash:entries` and `brief:Red`;
     - `current_branch` and `head` come, in that order, between the second `run` and the third `stash:entries`, and `changed_paths` between that `stash:entries` and `redo`;
     - `changed_paths`, `status`, `head` and `changed_by_head` come, in that order, between the repair `commit:` and the fourth `stash:entries`.
   - There are four requests: RED 1, GREEN 1, the repair RED, GREEN 2. The third (index 2) is the repair RED: role `codex()`, phase `Red`, dir `/work/project`, timeout 3 s, session dir `GIT_DIR`, prompt `RepairPrompt::new(BRIEF, &f.spec, f.spec.path().unwrap(), LOCK, Some(sha(R)), &rep()).to_string()`. The second and fourth (the GREENs) have the prompt `PhasePrompt::new(Phase::Green, GREEN_BRIEF, &f.spec, f.spec.path().unwrap()).with_wrong_test_report().to_string()`.
   - The rows, in order, with `at` as the fake clock gave it:
     - red 1 start and end `ok` (lock, `R`);
     - green 1 start (lock, `R`); green 1 end `WrongTest` `.with_session(exit 0)` `.with_wrong_test("t::b", KEPT)`;
     - red 2 start (codex, lock `LOCK`, `red_commit` `R`, `.with_repair(Some(S))`); red 2 end `Ok` `.with_session(exit 0)`, lock `LOCK`, `red_commit` `F1`;
     - green 2 start (claude, lock `LOCK`, `red_commit` `F1`); green 2 end `Ok`.
10. Boundaries of criterion 9. Each sub-case is `reporting()` with the changes named; the rest is criterion 9's.
    - (a) Nothing to stash, beside a person's entry: the entries are `[MINE]`, `[MINE]`. The set-aside line is `orq: set aside: nothing to stash; report kept at <KEPT>`. Red 2's start row has `.with_repair(None)`. There is no `orq: restored:` line, and after the second `stash:entries` there is no `stash:` call at all. The result is `Ok`.
    - (b) Saved beside a person's entry: the entries are `[MINE]`, then `[(S, SUB), MINE]` three times. The run is criterion 9's, with `stash:restore:<S>`.
    - (c) A newer entry not orq's: the entries are `[MINE]`, then `[(sha(H), "On item/002-rounds-and-sha: mine 2"), MINE]`. Nothing is taken as orq's: criterion (a)'s lines, row and calls.
    - (d) The repair session committed: the repair RED leaves `head` `F1` and a clean tree (`contains:<R>` true). There is no `redo`, no `stage_all` and no `commit:test: repair …` call, and no redone or commit line.
    - (e) The repair session ran the redo itself: it leaves `[crates/x/tests/a.rs, LOCK]`. There is no `redo` call and no redone line; orq stages and commits.
    - (f) A report from a session that exited 1: GREEN 1's session is `SessionEnd::new(Some(1), false)`. The repair runs; green 1's end row is `WrongTest` with exit 1.
    - (g) A report git does not list: GREEN 1 leaves `changed_paths` `[crates/demo/src/green.rs]`. The repair runs, and there is no `the green session changed nothing` refusal.
11. No report. `repairing` on `behavior(0)`, no report queued: the result, progress and rows equal the twin's. The call log equals the twin's with one `report:read:/work/project` immediately before each GREEN start row's `journal:now` and one right after each GREEN's step 9 `changed_paths`, and no other `report:`, `stash:` or `redo` call. Each GREEN request's prompt is the twin's with the builder's lines (criterion 1).
12. A report orq does not repair. Each sub-case ends with no `stage_all`, no `commit:` after GREEN 1's `run`, and no `stash:` call. In (c), where GREEN 1 never runs, that means none after the RED's own `commit:test: RED for item 002`, which orq makes after the RED's `run` as today.
    - (a) W1: GREEN 1 leaves `head` `H` (`contains:<R>` true), `changed_paths` `[orq-wrong-test.json]`, and the final message `x`. The progress ends `orq: green reported a wrong test: t::b`, `orq: green final message:`, `orq: > x`. The result is exactly W1 (`orq refused: the green session reported a wrong test and committed after the RED commit (claude, exit 0)`, Why with `<R>` and the branch, Next with `KEPT`). There is one `report:keep`. Green 1's end row is `WrongTest` with `KEPT`, and the last row.
    - (b) W2: step 9a's `report:read` gives `Err(Failed { what: "orq-wrong-test.json", detail: "orq-wrong-test.json is not a JSON object with the strings test and reason" })`. The result is exactly W2 with that detail. There is no `orq: green reported` line and no `report:keep`; green 1's end row is `Refused` (exit 0), the last row.
    - (c) W13: step 4a's `report:read` gives `Some(rep())`. The result is exactly W13 with `<root>` `/work/project`. The progress ends with `orq: green started: claude`. There is no GREEN `run` and no green 1 row; red 1's end `ok` is the last row. With `Err(Failed { what: "orq-wrong-test.json", detail: "d" })` instead, the Why ends `; d`.
    - (d) W14: `repairing` with `.with_packs(…)` (the files and store fakes of `run_with_packs.rs`, copied) on `reporting()`'s GREEN 1 facts. The result is exactly W14 with `t::b` and `KEPT`. There is one `report:keep`, and green 1's end row is `WrongTest`, the last row.
13. One repair per RED.
    - (a) Across runs: `resumed_green()`'s facts with `head` `F1` and `changed_by_head` `[LOCK, crates/x/tests/a.rs]` (a redo commit at HEAD, the lock open, a clean tree). The rows read at the start are red 1 start and end `ok`, green 1 start, `wt`, `r2`, red 2 end `ok` (lock `LOCK`, `red_commit` `F1`), green 2 start, green 2 end `Interrupted`. So `pending_repair` is `None`, and the item resumes at green as today. Its step 4a `report:read` gives `Ok(None)`, and the resumed GREEN (attempt 3) leaves the report (step 9a gives `Some(rep())`). The result is exactly W3 with `<n>` 1, `<test>` `t::b`, `<LOCK>` and `<P>` `/work/project/.git/orq/items/002/wrong-test/green-3.json`. Green 3's end row is `WrongTest` and the last row. There is one `report:keep` and no `stash:` call.
    - (b) In one run: `reporting()` where GREEN 2 also leaves the report (step 9a gives `Some(rep())` twice). The result is exactly W3 with `<n>` 1. The progress ends `orq: green reported a wrong test: t::b`. Green 2's end row is `WrongTest` and the last row. There is one `stash:push` in all, and no `stage_all` or `commit:` after the third `run`.
14. The set-aside stops.
    - (a) W5: the `changed_paths` after the push gives `[crates/demo/src/green.rs]`. The result is exactly `orq refused: the working tree on item/002-rounds-and-sha is not clean after git stash push --include-untracked`, Why `1 changed path(s) remain, the first crates/demo/src/green.rs; the repair RED must not see the GREEN's work`, Next `RN(K3s)` with `<n>` 1. The progress ends with the set-aside line. There is no `run` after GREEN 1. Red 2's start row has `.with_repair(Some(S))`, and its end row is `Failed` with no session, the last row.
    - (b) W0, a failed push that saved nothing: `stash:push` gives `Err(Failed { what: "git stash push", detail: "exit 1: x" })`, and the entries are `[]`, `[]`. The result is exactly `orq refused: git stash push failed during the wrong-test repair`, Why `exit 1: x`, Next `RN(K3)`. There is no red 2 row; green 1's `wrong_test` end is the last row.
    - (c) W0, a failed push that saved: the same, with the entries `[]`, `[(S, SUB)]`: Next `RN(K1)`.
    - (d) W0 from `keep_report`: `report:keep` gives `Err(Failed { what: "orq-wrong-test.json", detail: "cannot move it to y: z" })`. The result is exactly `orq refused: orq-wrong-test.json failed during the wrong-test repair`, Why `cannot move it to y: z`, Next `RN(K3)` with `<P>` `/work/project/orq-wrong-test.json`. Green 1's end row has `.with_wrong_test("t::b", "/work/project/orq-wrong-test.json")`. There is no `stash:` call.
    - (e) W0, missing: the first `stash:entries` gives `Err(Missing { program: "git" })`: `orq refused: git is not installed or not on PATH`, Why `orq run starts git for the wrong-test repair`, Next `RN(K3)`.
15. The repair session's facts. Each stop ends red 2 `Refused` (exit 0) as the last row, unless a sub-case says otherwise, and has no `redo`, `stage_all`, `commit:` or `stash:restore` call.
    - (a) W7 nothing: the repair RED leaves `head` `R` and a clean tree. The result is exactly `orq refused: the repair red session changed nothing (codex, exit 0)`, its Why, and Next `RN(K1)`.
    - (b) W7 partial: `head` `F1` (`contains:<R>` true) and `[crates/x/tests/a.rs]`: `the repair red session left a partial repair (codex, exit 0)`, Why `it committed after <R> and left 1 changed path(s) uncommitted`.
    - (c) W6 left: `current_branch` gives `main` after the repair RED: `the repair red session left item/002-rounds-and-sha: main is checked out`.
    - (d) W6 rewrote: `head` `F1` and `contains:<R>` false: `the repair red session rewrote item/002-rounds-and-sha: <R> is no longer on it`.
    - (e) W4: `brief:Red` gives `None`. The result is exactly W4 with Next `RN(K1)`. There is no second `run`, and red 2 ends `Failed` with no session.
    - (f) W12: the third `stash:entries` gives `[]`. The result is exactly W12 with Next `RN(K4)`.
    - (g) W9 left: the repair RED leaves `[crates/x/tests/a.rs, .shipcraft/locks/other.json]`. The Why is `the repair left .shipcraft/locks/other.json; a repair rewrites only <LOCK> and the tests`.
    - (h) The repair RED exits 2 and leaves files: orq still runs `redo` and commits, and the run goes on as criterion 9. Red 2's end row (written before GREEN 2) is `Ok` with exit 2.
16. Shipcraft refuses, or the redo fact fails. Red 2 ends `Refused`, the last row, and there is no `stash:restore`.
    - (a) W8 redo: `redo` gives `Err(Refused(<fact 1's renamed-case refusal>))`. The progress ends `orq: shipcraft refused the repair:` and its three lines as `orq: > …`. The result is exactly `orq refused: Shipcraft refused the repair of lock <LOCK>`, Why `shipcraft red --redo refused it, in the lines above; …`, Next `RN(K1)`. There is no `stage_all`.
    - (b) W8 hook: `commit:test: repair …` gives `Err(Refused(<fact 1's redo-commit refusal>))`: the same, with `<step>` `the commit hook`.
    - (c) W7 unchanged: `redo` gives `Ok(None)`: `the repair red session changed no locked test (codex, exit 0)`, Why `shipcraft red --redo found lock <LOCK> unchanged`. There is no `stage_all`.
    - (d) W9: `redo` gives `Ok(Some(".shipcraft/locks/other.json"))`: Why `shipcraft red --redo redone .shipcraft/locks/other.json, not <LOCK>`. There is no `stage_all`.
    - (e) W9: the `changed_paths` after the repair commit gives `[x]`: Why `1 changed path(s) after the repair commit, the first x`, and Next `a commit after <R> is on item/002-rounds-and-sha, and orq never rewrites it; ` then `RN(K1)`.
    - (f) W9: `status` after the commit lists `[]`: Why `shipcraft status lists open locks none; a repair keeps exactly <LOCK> open`.
    - (g) W9: `changed_by_head` gives `[crates/x/tests/a.rs]`: Why `HEAD's commit <F1> does not change <LOCK>`.
    - (h) W0 refused: `status` after the commit gives `Err(Refused(r))` with `r` three lines `orq refused: a`, `Why: b`, `Next: c`. The progress ends `orq: the wrong-test repair stopped on this refusal:` and those lines as `orq: > …`. The result is exactly `orq refused: a step of the wrong-test repair refused`, Why `its refusal is in the lines above`, Next `a commit after <R> is on item/002-rounds-and-sha, and orq never rewrites it; ` then `RN(K1)`.
17. The restore stops. There is no green 2 row.
    - (a) W10: the fourth `stash:entries` gives `[MINE]`. The result is exactly W10, with Next `NEXTC(K4)` for `<F1>`. There is no `stash:restore`. Red 2 ends `Refused` (exit 0), the last row.
    - (b) W11: `stash:restore` gives `Err(Failed { what: "git stash apply", detail: "exit 1: no changes added to commit" })`. The result is exactly W11 with Why `git stash apply: exit 1: no changes added to commit` and `<F1>`. Red 2 ends `Refused`, the last row.
18. Resume refuses (R1). `repairing` on `resumed_green()` with the rows red 1 s/e `ok` (lock, `R`), `g1s`, `wt`, `r2`, and `head` `R`. The journal step records red 2 interrupted (its notice line). The entries are `[(S, SUB)]`.
    - (a) The result is exactly R1 (`orq refused: item 002 stopped in a wrong-test repair on item/002-rounds-and-sha`, Why `green attempt 1 reported t::b as a wrong test, and no redo commit followed <R>; orq does not resume a repair before its redo commit`, Next `RN(K1)`). There is no `orq: resuming` line, no `run`, no `report:` call, and no `stash:` call but one `stash:entries`.
    - (b) The same rows without `r2`: Next `RN(K2)`, and no `stash:` call.
    - (c) The same with `.with_packs(…)` added: R1 exactly as (a).
    - (d) `head` `F1`, but `resume_at` gives `Green` with lock `.shipcraft/locks/other.json` (the status fake lists it): Why `green attempt 1 reported t::b as a wrong test against lock <LOCK>, and the open lock is now .shipcraft/locks/other.json; a repair keeps <LOCK>`.
    - (e) Rows red 1 s/e `ok`, `g1s`, `wt` (no `r2`). The facts are a closed lock: no open lock, the lock committed and in HEAD, and `changed_by_head` `[LOCK]`, so `resume_at` gives `Pr`. The result is exactly R1 with the closed-lock Why. There is no `orq: resuming` line, no `shipcraft pr` call and no row.
19. Resume finishes the restore (Resume step 3). The rows of criterion 18 with red 2 end `Failed`, and `head` `F1` (a redo commit; `resume_at` gives `Green`).
    - (a) The entries give `[MINE, (S, SUB)]`. The progress is `orq: item 002: A title`, `orq: resuming item 002 at green on item/002-rounds-and-sha`, `orq: restored: stash <S>`, `orq: green started: claude`, and so on. The calls between the resuming line and `orq: green started: claude` are `stash:entries`, `stash:restore:<S>`, the line `orq: restored: stash <S>`, then today's calls of a resume at green up to that line. After that line, one `report:read:/work/project` comes immediately before green 2's start row's `journal:now`. Green 2's start row has `red_commit` `F1`.
    - (b) The entries give `[MINE]`: the line after the resuming line is `orq: stash <S> is no longer in git stash list; orq did not restore it`. There is no `stash:restore`, and the GREEN starts.
    - (c) Red 2's start is `.with_repair(None)`: no `stash:` call and no restore line. The progress equals `resumed_green()`'s for a resume at green.
    - (d) `stash:restore` gives `Err(Failed { what: "git stash apply", detail: "exit 1: x" })`: the result is exactly W11 with `<F1>`, and there is no green 2 row.

### In `orq-cli` (`crates/orq-cli/tests/run_repair.rs`)

The setup is `run_green.rs`'s `prepare(c, "codex")`, copied, with these changes. `<project>` is the project's path.
- The fake `codex` routes by its last argument: `*'repairing a locked test'*` first, then `*'You are the GREEN session.'*`, else the RED as today.
  - GREEN 1 (no `<case root>/green1` file): writes `crates/demo/src/green.rs` (`green body 9431`), writes `orq-wrong-test.json` as `{"test":"demo::red_case","reason":"The item says 4."}`, touches `<case root>/green1`, prints `codex_result()`.
  - Repair RED: exits 97 when `crates/demo/src/green.rs` or `orq-wrong-test.json` exists. It copies its last argument to `<case root>/repair.prompt`, writes `RED test repaired\n` to `crates/demo/tests/red case.rs`, and prints `codex_result()`.
  - GREEN 2: exits 97 unless `crates/demo/src/green.rs` exists and `orq-wrong-test.json` does not; changes nothing; prints `codex_result()`.
- The fake `shipcraft`:
  - `status` prints the open status when `<LOCK>` exists and differs from `lock-closed.json`, else `status.txt`;
  - `red` without `--redo` as today;
  - `red --redo` copies a new fixture `lock-redone.json` (`lock-open.json` with its test hash changed) to `<LOCK>` and prints fact 1's nine stdout lines with `.shipcraft/locks/50748085dc2e.json` written `<LOCK>`;
  - in mode `refuse`, `red --redo` prints fact 1's renamed-case refusal (lock written `<LOCK>`) on stderr and exits 1.
- The `post-commit` hook closes the lock when HEAD's subject is `feat: GREEN for item 002` and `<LOCK>` differs from `lock-closed.json`.
- Before `orq run`, the test pushes a person's entry on `main`: an untracked `mine.txt`, then `git stash push -u -m mine`.

20. The repair, end to end. `orq run <project> 002`:
    - exit 1 with item 007's `shipcraft pr failed` refusal (the fake `shipcraft pr` exits 97), as `run_green.rs`'s `closed` asserts it;
    - stdout is `red_lines()`, then `orq: green started: codex (gpt-6.1-sol, effort medium)`, `orq: green ended: exit 0`, `orq: green reported a wrong test: demo::red_case`, `orq: set aside: stash <S>; report kept at <project>/.git/orq/items/002/wrong-test/green-1.json` (`<S>` 40 hex digits, not the `mine` entry's id), `orq: repair red started: codex (gpt-6.1-sol, effort medium)`, `orq: repair red ended: exit 0`, `orq: shipcraft red --redo: redone <LOCK>`, `orq: commit: test: repair the RED for item 002`, `orq: red repaired: lock <LOCK> at <F>` (`<F>` = HEAD~2 at the end), `orq: restored: stash <S>`, `orq: green started: codex (…)`, `orq: green ended: exit 0`, `orq: commit: feat: GREEN for item 002`, `orq: green committed: lock <LOCK> closed`, and the `shipcraft pr started` line;
    - `git log --format=%s main..HEAD` is `chore(shipcraft): close lock 66a3beb6a1da`, `feat: GREEN for item 002`, `test: repair the RED for item 002`, `test: RED for item 002`. HEAD~1's tree holds `crates/demo/src/green.rs`, and no commit holds `orq-wrong-test.json` or `mine.txt`;
    - `git stash list` is exactly `stash@{0}: On main: mine`. The kept report holds the GREEN's bytes. `repair.prompt` holds `Test: demo::red_case` and not `green body 9431` (the fake GREEN's file content; the report's header line says `never from GREEN code`, so the check names the content, not that phrase);
    - the journal's rows, by `(phase, attempt, kind, result)`: `red 1 start`, `red 1 end ok`, `green 1 start`, `green 1 end wrong_test` (with `"wrong_test":{"test":"demo::red_case","report":"<kept path>"}`), `red 2 start` (with `"repair":{"stash":"<S>"}`, where `<S>` is the set-aside line's), `red 2 end ok` (`red_commit` `<F>`), `green 2 start`, `green 2 end ok`;
    - `codex.runs` is four `run` lines.
21. A stop that keeps the stash. Mode `refuse`, with no person's entry. `orq run <project> 002`:
    - exit 1. Stdout holds, in this order, `orq: repair red ended: exit 0`, `orq: shipcraft refused the repair:`, and the three refusal lines as `orq: > …`;
    - stderr is exactly W8 with `<step>` `shipcraft red --redo`, `<S>` the stash id and `<P>` the kept report's path;
    - `git stash list --format=%H%x09%gs` is exactly one line, `<S>`, a tab, `On item/002-rounds-and-sha: orq: item 002 green 1 set aside for a wrong-test repair`;
    - `git status --porcelain` is ` M "crates/demo/tests/red case.rs"`; `git log -1 --format=%s` is `test: RED for item 002`;
    - the journal's last row is `red 2 end refused`.

Which case is which rule's boundary (red.md's "two cases per rule"):
- criteria 1 to 8 carry their own boundaries;
- criterion 10 is criterion 9's (nothing saved, the person's entries, the session's own commit and redo, a failed exit, an ignored file); criterion 11 is the no-report side; criterion 12 is criterion 9's no-repair side (commits after the RED, an unreadable report, a stale report, `--pack`);
- criterion 13 is the cap's (across runs, and in one run);
- criteria 14 to 17 are the stop paths, each with a sibling; criterion 19 is criterion 18's (after the redo commit);
- criterion 21 is criterion 20's (a stop in the binary).

### Locked cases the change could affect

None changes, and none is expected to fail:
- `crates/orq-core/tests/phase_prompt.rs` and `run_green.rs` (line 390): `PhasePrompt::new` without the builder is unchanged.
- `run_with_fixes.rs`, `run_with_limits.rs`, `run_with_packs.rs`, `replay_same_head.rs`, `resume_merged*.rs`, `run_resumable.rs`, `run_journaled.rs`, `run_item.rs`: they never call `with_repairs`, so no call, line, prompt or row changes.
- `pack.rs`: no pack text changes.
- `journal_types.rs`, `journal_files.rs`, `journal_reader.rs`: rows without the new keys write and read as today.
- `queue*.rs` and `status*.rs`: the planner and the view read `wrong_test` as today; no rule changes.
- `crates/orq-cli/tests/run_*.rs` and `queue*.rs`: their GREEN prompts gain three lines, which no case compares exactly (fact 6). Their fake GREENs write no `orq-wrong-test.json`, so both reads find nothing. `run_pack.rs` packs only mechanical items, with no GREEN. The usage line does not change.
- `crates/orq-adapter-*`: existing methods keep their behavior.
- `journal_packs.rs`: it calls `keep` on `JournalFiles` with `orq_core::*` in scope, so the new method is `keep_report`.
- `orq-arch`'s blueprint case: no crate is added; `orq-adapter-item-files` gains `serde_json`, which the adapters layer allows.

## Expected size

21 new test cases (test functions) are planned, at most 24, and no changed case. A case is one `#[test]` function. A criterion's lettered sub-cases run in that one function, each on its own fresh fakes. Counted as setups, criteria 9 to 21 hold 52 run scenarios (9: 1; 10: 7; 11: 1; 12: 5; 13: 2; 14: 5; 15: 8; 16: 8; 17: 2; 18: 5; 19: 4; 20: 1; 21: 1), and criteria 1 to 8 about 45 pure or adapter checks. Budget per criterion, in functions:
- criteria 1, 2 and 3: 1 each (3);
- criteria 4 to 8: 1 each (5);
- criteria 9 to 19: 1 each (11), at most 14 when criteria 10, 15 and 16 are each split in two;
- criteria 20 and 21: 1 each (2).

That is 21, at most 24, the task's limit. The RED may split a criterion's sub-cases into more functions only within 24, and only criteria 10, 15 and 16. If it cannot cover a criterion within that, it stops before `shipcraft red` and reports. If this slice must shrink, these move to item 038, in this order: criteria 15 (g) and (h), 16 (d) to (g), 10 (d) to (g), 17 (b). The resume guard (criteria 18 and 19) stays in this slice.
