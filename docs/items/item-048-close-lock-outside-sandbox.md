# Item 048: when a GREEN's own commit leaves its lock open, orq runs shipcraft check outside the session and commits the close (0.2 Flow)

Area: run, shipcraft, resume, cli, agent

Fixes release: shipcraft-orchestrator-v0.21.0

Since item 046, a claude GREEN in a worktree commits from inside claude's sandbox, and Shipcraft's commit hook runs there too. Some locked cases fail only inside that sandbox (item 046 fact 7: the `orq-adapter-agent` cases that create `/tmp/orq-c*` folders or signal process groups). The hook then accepts the commit and keeps the lock open. orq refuses `lock … is still open after the green commit`, although the same cases pass outside. On item 047 (2026-12-09) the lock was closed by hand. This item makes orq do that step itself, outside the session (in orq's own environment): when a GREEN session exited 0 within its time, made its own commit, and left a clean tree with only the RED's lock open, orq runs `shipcraft check`. If Shipcraft says the lock closes, orq commits the closed lock it staged as `chore(shipcraft): close lock <id>`, with the hooks, and goes on to the PR. Otherwise today's refusal stays, with what `shipcraft check` printed added to its Why.

Status: draft by Claude for the RED. Victor delegated the delivery of the 0.2 items autonomously. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: orq runs `shipcraft check`, never `shipcraft close`. Measured: `check` with no argument runs the locked cases on the index and, when they pass, stages the lock as closed and prints `lock <path> closes in this commit` (fact 2). `close` closes only a lock the commit hook marked; with no mark it prints nothing and does nothing, and with a mark it makes its own commit (fact 5). So `close` is not a step orq can rely on. This amends item 007 choice 8: orq still never runs `shipcraft close`, but when the hook kept the lock open on the session's own commit, orq commits the closed lock that `shipcraft check` staged. ADR-003 holds ("It never edits locks"): Shipcraft writes the lock, and Shipcraft's hook judges the commit. It also corrects item 046 (Choice 5 and Limits), which assumed the hook refuses inside the sandbox and orq's fallback then commits outside; fact 1 shows the hook accepts the commit and keeps the lock open.
- choice 2: orq commits the staged lock itself, with `VcsWrite::commit("chore(shipcraft): close lock <id>")`, the message Shipcraft's post-commit uses (fact 3). The hooks run on that commit and run the locked cases a second time, outside the sandbox; they refuse a closed lock whose cases fail (fact 4). The hook stays the judge.
- choice 3: for every GREEN agent, not only claude. The core knows no agent (ADR-004). The trigger is a set of facts, not an agent name (Choice 3). A GREEN with no sandbox pays one extra suite run before today's refusal when its cases really fail (fact 9).
- choice 4: only when the session made the commit. When orq made the GREEN commit (the session left its files), the hook already ran outside, so a lock still open is a real failure: today's refusal, with no check.
- choice 5: only after a session that exited 0 within its time, the same rule as orq's own GREEN commit today ("orq commits a GREEN's files only after a session that exited 0 within its time").
- choice 6: opt-in through a builder, `GreenPorts::with_check`, as `FixPorts::with_repairs` did for item 037. Without it every call, line and refusal stays as today, so the core's locked fakes keep their call counts. `orq-cli` turns it on for every `orq run` and `orq queue` item.
- choice 7: no new progress line before `shipcraft check` runs, and none when it does not close the lock. A check that closes the lock adds two lines before `orq: green committed`. So the locked `orq-cli` case that pins the open-lock refusal's stdout keeps it (Choice 7).
- choice 8: no new journal row and no new field. The GREEN's end row is `ok` after the close commit, or `refused`, as today.
- choice 9: resume stays a refusal. A resumed item on a branch with commits after the RED commit and its lock open (rule (f)) is refused as today, but the refusal's Next now names the measured hand steps (`shipcraft check`, then the close commit) instead of `shipcraft close`. This changes one line of the shared fixture `crates/orq-core/tests/fixtures/resume_contract.rs`, and with it three locked cases (Existing tests).
- choice 10: fix and mechanical sessions do not change. Their commits come when no lock is open, and then Shipcraft's hook runs no case (fact 6): a sandbox cannot keep a lock open there.
- choice 11: `shipcraft check` takes no queue slot and has no time limit, as item 026's Limits leave `shipcraft red` and the commit hook unslotted ("spec-05 limits only `shipcraft pr`"). `with_check` gets the plain `ShipcraftCli`, never a slotted wrapper. The cost under `orq queue` is in Limits.
- choice 12: the item fixes v0.21.0's stop, so its header has `Fixes release: shipcraft-orchestrator-v0.21.0` and the RED runs `shipcraft red --fix --fixes-release shipcraft-orchestrator-v0.21.0` (orq builds that command from the line). Item 046, shipped in v0.21.0, promised that "a commit the hook refuses there leaves the files, and orq commits them outside"; fact 1 shows the hook accepts the commit and keeps the lock open, and orq stops. Not an older release: before item 046 no GREEN committed inside a sandbox, and rule (f)'s Next was right for item 013's marked state. Item 047 set the precedent of fixing item 046's defects through `Fixes release:`. No `Reported at:` line: the follow-up notes give the date (2026-12-09), not the time.
- choice 13: the `Area:` line adds `agent`, because the GREEN edits `docs/agents/README.md`, as items 044 to 047 did.

Open decisions for Victor, raised in the PR (the orchestrating session took them as above; each can be reversed by a later item):
- (a) Resume (choice 9). A resumed rule (f) branch could run the same check and close, since the hook judges it either way. Rule (f) also covers a partial GREEN and a RED made of two commits, and resume today never runs the suite. This item keeps the refusal and fixes its hand steps. An orq stopped while `shipcraft check` runs (the suite takes minutes; fact 9) can leave either state, not measured: rule (f) when the check dies with it (Ctrl-C reaches orq's whole process group), or the closed lock staged (rule (b), a dirty tree) when only orq dies and the check, a plain child, finishes (Limits).
- (b) The suite runs twice on a rescued GREEN: once in `shipcraft check`, once in the hook on orq's close commit (Limits). Skipping the check is not possible: orq never writes a lock, and only `check` stages a closed one outside a hook.
- (c) Slots (choice 11). Under `orq queue` the check and the close commit's hook take no slot. A `SlottedCheck` like `SlottedPr` (item 026) is left to a later item.

The file is `docs/items/item-048-close-lock-outside-sandbox.md`, so the branch is `item/048-close-lock-outside-sandbox`.

Sources. AGENTS.md, ADR-003 (orq never edits locks), item 026 (Limits: `shipcraft red` and the commit hook take no slot), item 045 (choice 6 on the `Fixes release:` tag), `.shipcraft/briefs/red.md` ("two cases per rule", passing controls) and `green.md`, ADR-004 (the core knows no agent), item 007 (choice 8, Limits on `shipcraft close`), item 013 (fact 11, rule (f) and its refusal), item 037 (`with_repairs`, the opt-in pattern), item 046 (design A, Choice 5, facts 7, 11 and 12, Limits on `.git` and on hooks inside the sandbox), item 047 (structure), the follow-up notes of item 047's GREEN (the lock closed by hand: `shipcraft check` 847 of 847 passed outside, then `shipcraft close` and a commit `chore(shipcraft): close lock <id>`), and item 020's header (structure). Code read at 9a72ed8 (main, the 0.22.0 release, item 047 merged; the same tree as cf899f3 on the release-please branch): `crates/orq-core/src/lib.rs` (`ShipcraftRead` 353, `VcsWrite::commit` 925, `ShipcraftRed` 936, `RunPorts`, `Rows` 1052, `GreenPorts` 1705, `run_green` 1753, `green_after_red` 1808 to 1932, `GreenFacts` 1952, its `check` 1966 to 2066 with the GREEN commit fallback at 2025 to 2062, `lock_closed` 2090 to 2150), `crates/orq-core/src/resume.rs` (`resume_at`, `Refuse::after_red` 294), `crates/orq-core/src/repair.rs` (`ShipcraftRedo`, `with_repairs`), `crates/orq-core/src/pr/journaled.rs` (`ok`, the end rows), `crates/orq-core/src/slotted.rs`, `crates/orq-adapter-shipcraft/src/lib.rs` (`ShipcraftCli`, `status`, `run_red`, `redo`), `crates/orq-adapter-git/src/lib.rs` (`changed_paths`, `commit`), `crates/orq-cli/src/main.rs` (`run_item` 451 to 517), the tests `crates/orq-core/tests/run_green.rs`, `resume_decision.rs`, `run_resumable.rs`, `resume_merged.rs`, `fixtures/resume_contract.rs`, `crates/orq-adapter-shipcraft/tests/shipcraft_redo.rs`, `crates/orq-cli/tests/run_green.rs` and `fixtures/run_support.rs`, `docs/agents/README.md`, and `architecture/blueprint.toml`.

## Discovery card

- Problem:
  - A GREEN that commits inside a sandbox gets the hook's verdict from inside the sandbox. A locked case that fails only there keeps the lock open on a commit that is good outside. orq refuses `lock <L> is still open after the green commit`, and a person must run `shipcraft check` and commit the close by hand. That stops an autonomous `orq queue` at every GREEN that touches the agent adapter.
  - The refusal on resume (rule (f)) tells a person to run `shipcraft close`. In this situation that command does nothing and prints nothing (fact 5).
- Success signal: with fakes:
  - a GREEN session that exited 0, committed, and left the lock open is followed by `shipcraft check`; when it prints that the lock closes, orq commits `chore(shipcraft): close lock <id>`, the lock is closed at HEAD, and orq goes on to `shipcraft pr`;
  - when `shipcraft check` says the cases still fail, or cannot run, orq refuses as today, with check's words in the Why, and makes no commit;
  - no check runs after orq's own GREEN commit, after a session that did not exit 0 within its time, or when another lock is also open.
- Out of this item: see Limits.
- Process:
  - The RED writes three new test files: `crates/orq-adapter-shipcraft/tests/shipcraft_check.rs` (criteria 1 to 6), `crates/orq-core/tests/green_close.rs` (criteria 7 to 14) and `crates/orq-cli/tests/run_green_close.rs` (criteria 15 and 16). It changes one line of `crates/orq-core/tests/fixtures/resume_contract.rs` (criterion 17). No other test file changes.
  - Stubs (Frozen interface): in `crates/orq-core/src/lib.rs`, the enum `LockCheck`, the trait `ShipcraftCheck` and `GreenPorts::with_check`, stubbed as `pub fn with_check(self, _check: &'a dyn ShipcraftCheck) -> GreenPorts<'a> { self }` (no field yet, so clippy's dead-code lint stays quiet; the GREEN adds the field). In `crates/orq-adapter-shipcraft/src/lib.rs`, `impl orq_core::ShipcraftCheck for ShipcraftCli` whose `check` returns `Err(ToolError::Failed { what: "shipcraft check".into(), detail: "not implemented".into() })`. The RED does not wire `orq-cli` (the GREEN does).
  - At RED: criteria 1 to 6 fail (the stub's error). Criteria 7 and 15 fail (orq refuses `still open`). Criteria 8, 9 and 16 fail on the Why (today's Why has no check part). Criteria 12, 13 and 14 fail (no check, so no guard and no close commit). Criteria 10 and 11 pass as controls, every subcase (the stub's port is never called, and today's refusals are the expected ones). Criterion 17's three locked cases fail on the new Next text. If any other case fails or passes against this list, the RED stops and reports it before `shipcraft red`.
  - The RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`, then `shipcraft red --fix --fixes-release shipcraft-orchestrator-v0.21.0` (choice 12), and commits the tests, the stubs, the fixture line and the lock in one commit, `test: RED for item 048`.
  - The GREEN changes `crates/orq-core/src/lib.rs` (`GreenFacts` and `lock_closed`, the step under Behavior), `crates/orq-core/src/resume.rs` (`Refuse::after_red`'s Next), `crates/orq-adapter-shipcraft/src/lib.rs` (`check`, and `with_session_marker`'s doc comment, which adds `check` and `red --redo` to the commands that do not get the marker), `crates/orq-cli/src/main.rs` (one `with_check` call), and `docs/agents/README.md` (Docs), and makes one commit. `GreenPorts`'s doc comment changes as the Frozen interface says (today it reads "Never grows.").
  - The GREEN of this item is a claude GREEN in a worktree. Its own commit may hit exactly the problem this item fixes; the orq that runs it is the pre-048 one, so a lock left open is closed by hand as on item 047 (`shipcraft check` outside, then `git commit -m 'chore(shipcraft): close lock <id>'`).

## Measured for this item

Checked on 2026-12-09 on macOS 27.2.1 with Shipcraft 2.97.0 (db70f608245d), at 9a72ed8. No codex or claude ran. The Shipcraft facts come from a throwaway repository in the session's scratch folder (deleted afterwards): `shipcraft init --lang other --command 'sh run_tests.sh {junit}' --glob 'tests/**'`, a suite script that writes one JUnit case per `tests/*.sh` file, a RED of two cases (`tests::a`, `tests::b`) on a branch `item/x` from `main`, locked by `shipcraft red` as `.shipcraft/locks/b8ef73fe3ad3.json`, and committed with the hooks. `tests::b` fails when the variable `INSIDE` is set; that stands for a case that fails only inside a sandbox.

1. The incident, reproduced. With the GREEN's file fixed, `INSIDE=1 git commit -m "feat: GREEN"` printed `shipcraft: locked cases still fail; lock .shipcraft/locks/b8ef73fe3ad3.json stays open.` and the commit was made (exit 0). HEAD was `feat: GREEN`, the tree was clean, and `shipcraft status` printed `shipcraft: open locks: .shipcraft/locks/b8ef73fe3ad3.json`.
2. `shipcraft check` (no argument), outside, on that clean tree: standard error `shipcraft: running the suite ()`, standard output `shipcraft: all locked cases pass; lock .shipcraft/locks/b8ef73fe3ad3.json closes in this commit.`, exit 0. Afterwards `git status --short` printed `M  .shipcraft/locks/b8ef73fe3ad3.json`: the lock staged with `"state": "closed"` and a new `seal`, nothing else changed. `shipcraft status` then printed `open locks: none` (it reads the lock file, not HEAD).
   - The suite's own output goes to standard error (measured in review): a staged `run_tests.sh` that echoed `shipcraft: locked cases still fail; lock <L> stays open.` left standard output with only `shipcraft: all locked cases pass; lock <L> closes in this commit.` So the suite cannot forge the verdict line that criterion 3's first-line rule reads.
   - It judges the index, not the working tree: with a broken suite script or a stub `impl.txt` changed but not staged, it still printed "all locked cases pass"; with the stub staged it printed `shipcraft: locked cases still fail; lock .shipcraft/locks/b8ef73fe3ad3.json stays open.` On orq's clean tree, the index is HEAD.
   - With `INSIDE=1` it printed `shipcraft: locked cases still fail; lock .shipcraft/locks/b8ef73fe3ad3.json stays open.` and **exited 0**, staging nothing. It names no failing case on either stream; `.git/shipcraft/output/hook.log` holds only the suite command, and the run record says `"result":"passed"`. So check's exit code does not tell pass from fail; its standard output line does.
   - With no open lock (on `main`, or in a fresh repository with no `.shipcraft.toml`) it printed `shipcraft: no open lock; commit allowed.` and exited 0, without running the suite.
   - With a staged suite script that wrote no report and exited 2, it exited 1 with a three-line refusal on standard error: `shipcraft refused: suite . did not write the JUnit report: …`, `Why: shipcraft judges the suite by its report; without it, locked cases cannot be checked`, `Next: run the suite manually …`. Outside a git repository: exit 1, `shipcraft refused: this directory is not in a git repository` and its Why and Next.
3. The normal close, for the message. A GREEN commit whose cases pass printed `… close(s) right after this commit.` and `shipcraft: lock .shipcraft/locks/b8ef73fe3ad3.json closed in commit 403347c.`; the post-commit hook added the commit `chore(shipcraft): close lock b8ef73fe3ad3` on top, changing only the lock. So `<id>` is the lock file's name without `.json`.
4. Committing what check staged, with the hooks on. `git commit -m "chore(shipcraft): close lock b8ef73fe3ad3"` after fact 2: the hook printed `shipcraft: running the suite ()` and `shipcraft: lock .shipcraft/locks/b8ef73fe3ad3.json closes in this commit.`, the commit was made, no further commit followed, the tree was clean, and `shipcraft status` printed `open locks: none`. With `INSIDE=1` on that commit, the hook refused it (exit 1): `shipcraft refused: lock .shipcraft/locks/b8ef73fe3ad3.json arrives closed, but locked cases do not pass: tests::b`, `Why: the lock only closes in the commit where all locked cases pass`, `Next: restore the open lock and keep implementing until the locked cases pass; to restore it: \`git restore --staged --worktree --source=HEAD -- ':/.shipcraft/locks/b8ef73fe3ad3.json'\``; the staged closed lock stayed. The hook does not check the message: `something else` was accepted the same way.
5. `shipcraft close`. After fact 1 with no check: it printed nothing, exited 0, and changed nothing; the lock stayed open. After fact 2 (lock staged): it printed nothing and made no commit. With the post-commit hook moved aside for the GREEN commit (the commit-msg hook then leaves its mark, `.git/shipcraft/close`, as item 013 fact 11 found): `shipcraft check` staged the closed lock as in fact 2, and `shipcraft close` then made its own commit `chore(shipcraft): close lock b8ef73fe3ad3` and printed `… closed in commit b2f1877; … was edited in the tree and left as is.` In the same marked state, `shipcraft check` followed by `git commit -m "chore(shipcraft): close lock b8ef73fe3ad3"` (no `close`) made one close commit, and the mark was gone afterwards. So check-then-commit works with and without the mark; `close` alone does not.
6. Commits when no lock is open. After the lock closed, `INSIDE=1 git commit -m "fix: after close"` printed only `shipcraft: no open lock; commit allowed.`: the hook ran no case. A fix or mechanical session's commit is in this state.
7. A linked worktree (as `orq run --worktree` and `orq queue` make): from a worktree of `item/x` in the state of fact 1, `shipcraft status`, `shipcraft check` and the close commit printed the same lines as facts 2 and 4, and the lock closed.
8. What follows. `shipcraft ci --base main` on the worktree's branch (RED commit, GREEN commit with the lock open, the close commit) printed `shipcraft: 3 commit(s) checked in 66b84d6..HEAD` and `shipcraft: CI ok.`, exit 0, as on a branch closed by the post-commit hook. So the branch shape orq leaves passes the CI that `shipcraft pr` runs.
9. Time. This repository's suite is `scripts/test-junit.sh` (cargo nextest, the whole workspace): item 047's check ran 847 cases. Each hook run and each `shipcraft check` runs it once; a rescued GREEN runs it three times in all (inside, check, the close commit's hook).
10. The code today. `GreenFacts::check` (step 9) decides who commits: the session (HEAD moved, clean tree) or orq (HEAD not moved, changed paths). `lock_closed` then checks, in order: a clean tree after orq's commit, the lock committed, `shipcraft status` (the lock open: refusal `lock <L> is still open after the green commit`, Why `Shipcraft's commit hook keeps a lock open while one of its locked cases fails`; another lock open: `open locks after the green commit: …`), and HEAD's own commit changed the lock. The session's exit code is read only on orq's own commit.
11. The fakes. The core's `run_green.rs` `Fake` pops fixed queues and its AC 8 counts three `status` calls. In `orq-cli`, `run_green.rs`'s fake `shipcraft` answers `status` and `red` and exits 97 for any other command; its AC 16 (`committed_green_with_open_lock_shows_final_message_and_refuses`) is the only `orq-cli` case that pins the still-open refusal (its first line, three stderr lines, the exact stdout, two commits, the open lock's bytes). Only the core `run_green.rs` AC 8 pins today's Why (`closed_fact` subcases 0 and 1, with no check port). The rule (f) refusal's text lives in `fixtures/resume_contract.rs` (`"after_red"`), read by `resume_decision.rs` AC 2, `run_resumable.rs` AC 12 and `resume_merged.rs` criterion 4.
12. A GREEN commit that skipped the hook (measured in review, Shipcraft 2.97.0). claude's permission denies do not block `git commit --no-verify` or `git -c core.hooksPath=…`.
   - One that edits the locked test `tests/a.sh`, lock open: `shipcraft check` exited 1 with the three-line refusal `shipcraft refused: locked test tests/a.sh changed after RED (in the index)`, `Why: RED is the contract: GREEN changes the code, not the test that judges it`, and a Next; it staged nothing. The post-commit hook, which `--no-verify` does not skip, printed that CI would refuse the commit (test-changed).
   - One that forges the lock as `state: closed`: `check` exited 1 with `lock … was edited outside shipcraft in the pending commit`.
   - A clean one (only the code, lock open): `check` printed `all locked cases pass; … closes in this commit.` and staged the lock, as in fact 2.

## Choices

1. Why `check`, then orq's own commit (choices 1 and 2): facts 2, 4 and 5. `check` is the only command that stages a closed lock outside a hook, and orq never writes a lock itself (item 007's "a GREEN never writes a lock: only Shipcraft's hook closes one" holds: Shipcraft wrote it). The commit with the hooks keeps Shipcraft the judge: the hook reruns the locked cases and refuses a closed lock whose cases fail (fact 4). `close` is left out because its effect depends on a mark orq cannot see: nothing, or a commit of its own (fact 5).
2. Why orq decides on check's line, not its exit code: fact 2. Exit 0 covers "closes", "stays open" and "no open lock". The adapter reads the first line of standard output that has one of the three forms. Shipcraft prints no failing case names, so the refusal's Why can only quote check's line.
3. Why every agent (choice 3): the trigger is facts orq already reads: HEAD moved, a clean tree, exit 0 within time, and exactly the RED's lock open. Any sandboxed agent (a codex GREEN with its own sandbox, a later sandbox for codex) can hit the same gap, and a GREEN with no sandbox loses only time: if its cases fail, `check` says so (one extra suite run, fact 9) and the refusal stays. A session that skipped the hook inside (`--no-verify`, fact 12) cannot use this to close a lock it may not close: `check` refuses an edited locked test or a forged lock, and orq refuses as today with that line in the Why (criterion 9's `Refused` subcase). A clean commit the hook never judged is rescued the same way as a sandboxed one: `check` judges the locked cases and the locked files outside, the close commit's hook judges again, and `shipcraft ci` in `shipcraft pr` re-checks every commit (fact 8).
4. Why not after orq's own commit (choice 4): orq committed outside, so the hook already judged in the place where `check` would run. Nothing about where it ran could change, and this item rescues only a verdict reached somewhere else. A flaky case can also be rescued after a session's own commit (Choice 3); that is accepted because the hook judges the close commit again (fact 4). The orq-commit refusal's Next ("HEAD is orq's commit feat: GREEN …") stays exactly.
5. Why exit 0 within time (choice 5): a session that timed out or failed may have committed part of its work. orq commits on a session's behalf only after a clean end; the close commit is such a commit. Its refusal stays today's.
6. Why exactly one open lock, the RED's: with another lock open, `check` would stage or judge that lock too, and orq refuses that branch anyway (`open locks after the green commit`, or the still-open refusal when both are open). No check runs then.
7. Why no line before the check (choice 7): AC 16 of `orq-cli` `run_green.rs` pins the stdout of the open-lock refusal exactly, and its fake `shipcraft` exits 97 for `check`. With no line before the check, and the refusal's first line unchanged on every failure, that locked case keeps passing. The cost: a person watching sees no line while the suite runs (fact 9: minutes). The two lines after a close tell what happened.
8. Why a guard on the changed paths: after `check` says the lock closes, orq commits the index. If git lists anything but the lock (a suite that writes into the tree, a check that staged nothing), orq does not commit and refuses: it commits nothing it cannot name. On a clean tree before the check, fact 2 leaves exactly the lock.
9. Why the check runs at most once per GREEN: after the close commit, orq checks the lock-closed facts again (committed, `shipcraft status`, HEAD changed the lock), with no second check. A lock still open after a commit the hook accepted is not expected (fact 4), and a loop of suite runs must not happen.
10. Why a builder (choice 6): `GreenPorts`'s doc comment reads today "The ports `run_green` uses: `run_red`'s ports and the history. Never grows." This item changes it to "Never gains a required part" (Frozen interface): the check is optional, so every core fake of a GREEN keeps its call order and counts. `orq-cli`'s `run_item` builds one `GreenPorts` for `run_with_fixes`, the only entry point it uses (`orq run`, `--worktree` and `orq queue`); one `with_check(&shipcraft)` covers all three, and the resumed GREEN and the GREEN after a wrong-test repair go through the same steps.
11. Why no journal change (choice 8): the close is part of the GREEN's facts, before its end row. The row is `ok` once the lock is closed at HEAD, `refused` otherwise, as today. `orq report` and the numbers (item 019, item 041) read the same rows.
12. Why resume stays a refusal (choice 9, open decision (a)): `resume_at` is pure and reads facts; running the suite on resume would be a new kind of resume step for a rare state (an orq killed during the check), and rule (f) also covers partial GREENs. Its Next text was written from item 013 fact 11, where the commit hook had left its mark; in this item's state `shipcraft close` does nothing (fact 5). The new text names `shipcraft check` and the close commit, which work in both states (fact 5).
13. Why fix and mechanical sessions do not change (choice 10): fact 6. A sandbox can only keep a lock open when one is open, and both kinds of session commit with none open (a fix runs after the lock closed; the mechanical lane has no lock).
14. Why not widen claude's sandbox in `orq-adapter-agent` instead: item 046 kept claude's default write set on purpose (design A, its choice 3), and every allowance reopens a cut. Any project's suite can have its own sandbox-only failures, which orq cannot list. The commit facts are agent-neutral (ADR-004), and Shipcraft's hook outside stays the judge. The adapter's cuts do not change.

## Behavior

### The close after the GREEN's own commit (`orq-core`, `GreenFacts`)

After step 9 decided that the session committed (HEAD moved, clean tree) and no wrong-test report was read, step 11 (`lock_closed`) runs as today up to `shipcraft status`. When the status lists the RED's lock as open, orq first checks every condition below; if one fails, the refusal is exactly today's:
- `GreenPorts` has a check port (`with_check`);
- the session committed (not orq);
- the session exited 0 and did not time out;
- the status lists exactly one open lock, the RED's.

Then:
1. orq calls `ShipcraftCheck::check()` once.
2. On `Ok(LockCheck::Closes { lock })` with `lock` equal to the RED's lock: orq reads `VcsRead::changed_paths()`. If the list is not exactly `[<the RED's lock>]`, orq refuses (no commit):
   - `orq refused: shipcraft check did not leave only lock <L> changed on <branch>`
   - `Why: orq commits only the closed lock that shipcraft check staged; git lists <n> changed path(s)` followed by `, the first <p>` when `n > 0`
   - `Next:` today's GREEN recovery (the `after` stage's default Next).
3. orq commits the index with `VcsWrite::commit("chore(shipcraft): close lock <id>")`, where `<id>` is the lock path's file name without its `.json` extension (`.shipcraft/locks/66a3beb6a1da.json` gives `66a3beb6a1da`). No `stage_all`. A `ToolError` from the commit is refused as every port error after the branch: a hook's `Refused` passes through verbatim, a `Failed` gives `orq refused: git commit failed` with today's recovery Next. No progress line is printed before the commit succeeds.
4. On success orq prints, in order: `orq: shipcraft check: lock <L> closes` and `orq: commit: chore(shipcraft): close lock <id>`. (Both are printed after the commit returns `Ok`.)
5. orq checks the lock-closed facts again, without a check and without the clean-tree check: the lock is committed, `shipcraft status` lists no open lock, and HEAD's own commit changed the lock (`changed_by_head`). Each failure is today's refusal for that fact; a lock still open gives today's refusal with today's Why and recovery Next.
6. Then step 12 as today: `orq: green committed: lock <L> closed`, the GREEN's `ok` row, and the PR.

On any other check result, orq refuses with today's first line and Next, and a Why that adds what check said:
- `orq refused: lock <L> is still open after the green commit`
- `Why: Shipcraft's commit hook keeps a lock open while one of its locked cases fails; shipcraft check outside the session: <detail>`
- `Next:` today's (the `after` stage's default recovery).

`<detail>`:
- `Ok(LockCheck::StaysOpen { lock })`: `locked cases still fail; lock <lock> stays open`;
- `Ok(LockCheck::NoOpenLock)`: `no open lock; commit allowed`;
- `Ok(LockCheck::Closes { lock })` with another lock: `all locked cases pass; lock <lock> closes in this commit`;
- `Err(e)`: the port error's detail as `error_detail` writes it (item 037): a `Failed`'s detail, `<program> is not installed or not on PATH` for `Missing`, a refusal's first line for `Refused`.

Every text from Shipcraft or git in these lines has its control characters but tab dropped. The GREEN's final message is printed before every refusal, as today.

### `shipcraft check` (`orq-adapter-shipcraft`, `ShipcraftCli`)

`check` runs `<program> check` in the project, with standard input closed and no session marker (like `redo`). It inherits orq's environment otherwise, as `status` and `red` do. `ShipcraftCheck` is `shipcraft check` the subcommand, not `.shipcraft.toml`'s `check` command. Errors name `what = "shipcraft check"`:
- the project is not a directory: `Failed`, `<project> is not a directory`;
- the program cannot be found: `Missing { program: <program as given> }`; another start error: `Failed`, `cannot run <program>: <error>`;
- exit 0: the first line of standard output that, after the prefix `shipcraft: `, reads
  - `all locked cases pass; lock <path> closes in this commit.` gives `Ok(LockCheck::Closes { lock: <path> })`;
  - `locked cases still fail; lock <path> stays open.` gives `Ok(LockCheck::StaysOpen { lock: <path> })`;
  - `no open lock; commit allowed.` gives `Ok(LockCheck::NoOpenLock)`;
  - no such line: `Failed`, `exited with 0 without a lock line; stdout: <stdout trimmed>`;
  - standard error is ignored on exit 0 (`shipcraft: running the suite ()`);
- exit 1: a refusal on standard error (from its `shipcraft refused:` line to the end) gives `Refused`; none: `Failed`, `exited with 1 without a refusal; stderr: <stderr trimmed>`;
- another exit code: `Failed`, `exited with <code>; stderr: <stderr trimmed at the end>`; a signal: `Failed`, `ended by a signal; stderr: <stderr trimmed at the end>`.

`<path>` is the text between `lock ` and ` closes in this commit.` (or ` stays open.`), as printed.

### `orq-cli`

`run_item` builds `GreenPorts::new(&ports, &git).with_check(&shipcraft)`. No flag, line or exit code changes.

### Resume (`orq-core`, `Refuse::after_red`)

Rule (f)'s refusal keeps its first line and Why. Its Next becomes (with `<id>` as above, from `<L>`):
`Next: if no shipcraft check from an earlier orq run is still running and the locked tests pass at HEAD, run shipcraft check on <branch> and, when it prints that lock <L> closes in this commit, commit it with git commit -m 'chore(shipcraft): close lock <id>' (Shipcraft's hook runs the locked tests again), then run orq run again for the PR; otherwise finish the GREEN by hand on <branch> (the commit where the locked tests pass closes the lock) and run orq run again; or start over with git switch <base> && git branch -D <branch> (this drops every commit on it)`

### Docs (mechanical, in the GREEN commit)

`docs/agents/README.md`:
- the GREEN row's "yes; the hook closes the lock" gains "; when the hook keeps the lock open on the session's own commit, orq runs `shipcraft check` outside and commits the close (item 048)";
- in the "Details" bullet on claude's sandbox, the sentence "A commit the hook refuses there leaves the files, and orq commits them outside, where the hook runs again." is replaced by: "A locked case that fails only inside the sandbox does not make the hook refuse: it accepts the commit and keeps the lock open (item 048). If the session exited 0, orq then runs `shipcraft check` outside and, if Shipcraft says the lock closes, commits `chore(shipcraft): close lock <id>`, where the hook runs the locked cases again. A commit the hook refuses inside leaves the files, and orq commits them outside." The wrong-test sentence after it stays.

No other doc or item record changes.

## Limits and open points for later items (not tested here)

- The suite runs twice outside (check, then the close commit's hook), and once inside before. For this repository that is minutes each (fact 9). orq prints nothing while the check runs (Choice 7).
- `shipcraft check` and the close commit's hook run the code and tests the GREEN wrote, outside the session's sandbox, as orq's fallback commit and `shipcraft pr` already do (item 046 Limits). This item adds one such run.
- `shipcraft check` has no time limit and takes no queue slot (choice 11). A suite that hangs hangs orq, as a hook on orq's commit does today. Under `orq queue`, a rescue runs the suite twice outside any slot, and several items' checks and close-commit hooks may run at once, beyond the `runners` limit that `shipcraft pr` obeys. Overlapping suites can make timing-sensitive locked cases fail (item 046 fact 7); `check` then reports `stays open` and orq refuses as today, and re-running by hand (rule (f)'s Next) recovers. A `SlottedCheck` is left to a later item (open decision (c)).
- A signal while the check runs: orq's interrupt refusal names no session (item 008), and orq does not wait for the check. orq does not stop a running `shipcraft check` on a signal: it is a plain child in orq's process group, not a session. Ctrl-C reaches it; a signal sent to orq alone does not. Not tested.
- An orq stopped during the check: the check is a plain child, not a session, so nothing in orq stops it (item 008's stop is for sessions). If it dies too (Ctrl-C reaches the whole foreground process group), the branch is in rule (f) (lock open, commits after the RED commit, clean tree): resume refuses with the new hand steps (open decision (a)). If only orq dies (SIGTERM or SIGKILL to orq alone), the check may finish and stage the closed lock. That state, an orq killed between the check and its commit, and a close commit the hook refused (fact 4) all leave the closed lock staged (not measured with orq). Then `shipcraft status` says no lock is open, and resume refuses with rule (b), a dirty tree, whose Next says to set the change aside. The shorter way: `git commit -m 'chore(shipcraft): close lock <id>'` if the cases pass, or Shipcraft's own restore command (fact 4) if not. A rule for that state is left to a later item. A crash restart of `orq queue` (item 032) that resumes the item while that check still runs sees rule (f), and the tree turns dirty when the check finishes; rule (f)'s Next therefore starts with "if no shipcraft check from an earlier orq run is still running".
- When the close commit is refused by the hook, orq leaves the staged closed lock; it does not restore the open one. Shipcraft's refusal, passed through, says how.
- `Closes` for another lock than the RED's (not seen: orq checks only with one open lock) is refused, and whatever check staged stays in the index.
- The parser was measured on Shipcraft 2.97.0. This repository allows 2.95 and later (`shipcraft_min`); 2.95's lines were not checked. A Shipcraft whose lines differ gives `Failed … without a lock line`, and orq refuses as today; whatever `check` staged stays in the index, and the recovery Next's `git stash push --include-untracked` sets it aside.
- `check` judges the index (fact 2). orq runs it only on a clean tree, so it judges HEAD. A tree a GREEN left dirty never reaches it.
- The rule "the session exited 0 within its time" (choice 5) is the core's view of `SessionEnd`. A session killed by its timeout after its commit is refused as today, though its commit may be whole.
- A `post-commit` that fails inside the sandbox after it staged the closed lock (item 046 Behavior: "If `post-commit` (`shipcraft close`) fails inside …") leaves HEAD moved and only that lock changed. orq refuses it as a partial GREEN (step 9). This item does not rescue it (not measured). By hand: `shipcraft check` outside, then `git commit -m 'chore(shipcraft): close lock <id>'`. A later item can treat "only the RED's lock changed" like a clean tree.
- A GREEN that committed and also left a wrong-test report goes to the repair as today (step 9a runs before step 11); no check runs. A report caused by a sandbox-only failure (item 046 Limits) is not rescued by this item.
- A GREEN commit made with `--no-verify` inside the session (the hook never ran) reaches the check like a sandboxed one (Choice 3, fact 12). orq does not read `shipcraft status`'s line about commits the hook did not judge.
- Started from a sandboxed shell, orq's own check hits the same sandbox-only failures and refuses. Start orq outside a sandbox (`docs/agents/README.md`).
- Shipcraft's own numbers (`shipcraft report`, read by item 041) may count the `check` run as an extra hook run of the lock, and its time from RED to close includes the check. Not measured.
- A codex GREEN cannot commit inside its sandbox (`docs/agents/README.md`: `git add` fails with `index.lock: Operation not permitted`, in a worktree and in the main checkout), so its files go to orq's own commit, and this path is not reached for codex today.

### Live check

Tiny, no model. Every Shipcraft fact this item relies on was measured on the real Shipcraft 2.97.0 (facts 1 to 8), and the fakes print those exact lines, but the real chain (`ShipcraftCli::check` reading real Shipcraft's output, then `GitCli::changed_paths` and `GitCli::commit` with the real hooks in a linked worktree) is not run together by the tests. After the GREEN: in fact 7's throwaway worktree in the state of fact 1, a scratch binary built in the session's `CARGO_TARGET_DIR` calls `ShipcraftCli::new(<worktree>).check()` (expect `Closes`), then `GitCli::new(<worktree>).changed_paths()` (expect only the lock), then `commit("chore(shipcraft): close lock <id>")`; `shipcraft status` then prints `open locks: none`. The repository and the binary are deleted afterwards. A failure here is fail-closed (a refusal). The first real rescue will be the next claude GREEN that touches `crates/orq-adapter-agent`.

## Frozen interface

New, in `crates/orq-core/src/lib.rs` (exported from `orq_core`):

```rust
/// Item 048: what `shipcraft check` printed about the open lock.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum LockCheck {
    /// `shipcraft: all locked cases pass; lock <lock> closes in this commit.`: Shipcraft
    /// staged `<lock>` closed.
    Closes { lock: String },
    /// `shipcraft: locked cases still fail; lock <lock> stays open.`
    StaysOpen { lock: String },
    /// `shipcraft: no open lock; commit allowed.`
    NoOpenLock,
}

/// Port: `shipcraft check` with no argument (item 048): the subcommand, not
/// `.shipcraft.toml`'s `check` command. Never gains a required method.
pub trait ShipcraftCheck {
    /// Runs `shipcraft check` in the project and reads its verdict line.
    fn check(&self) -> Result<LockCheck, ToolError>;
}

/// The ports `run_green` uses: `run_red`'s ports, the history and, with `with_check`,
/// item 048's check (opt-in). Never gains a required part.
pub struct GreenPorts<'a> { /* private fields */ }

impl<'a> GreenPorts<'a> {
    /// Item 048: when a GREEN session that exited 0 within its time committed and left
    /// only the RED's lock open, orq runs `check` and commits the close it stages.
    /// Without it, nothing changes.
    pub fn with_check(self, check: &'a dyn ShipcraftCheck) -> GreenPorts<'a>;
}
```

New, in `crates/orq-adapter-shipcraft/src/lib.rs`:

```rust
impl orq_core::ShipcraftCheck for ShipcraftCli {
    fn check(&self) -> Result<orq_core::LockCheck, ToolError>;
}
```

Unchanged and called by the tests, verbatim at 9a72ed8: `GreenPorts::new(run: &'a RunPorts<'a>, history: &'a dyn VcsHistory) -> GreenPorts<'a>`, `RunPorts::new`, `run_green(project, item, base, timeout, ports, progress) -> Result<GreenRun, Refusal>`, `GreenRun::lock`, `SessionEnd::new(exit_code: Option<i32>, timed_out: bool)`, `SessionEnd::with_final_message`, `ProjectStatus::new`, `Refusal::text`, `Refusal::verbatim`, `ToolError` (`Missing`, `Refused`, `Failed`), the traits `ShipcraftRead`, `ShipcraftBriefs`, `ShipcraftRed`, `ItemSource`, `VcsRead`, `VcsWrite`, `AgentRunner`, `VcsHistory`, `ShipcraftCli::with_program`, `ShipcraftCli::with_session_marker`, `resume_at`, `BranchFacts`, and the `orq` binary's `run <project> <item>`.

Private, for the GREEN (names may differ; behavior may not): the field `check: Option<&'a dyn ShipcraftCheck>` of `GreenPorts` (`None` in `new`, set by `with_check`), a `fn close_lock(&self, …) -> Result<bool, Refusal>` step in `GreenFacts`, a parameter of `lock_closed` that turns the check off after the close commit, and one helper `fn lock_id(lock: &str) -> &str` next to `is_lock_path`, used by `GreenFacts` and `Refuse::after_red` (the status port gives only paths that pass `is_lock_path`, so the id is never empty).

`orq run`'s flags and exit codes do not change. New progress lines: `orq: shipcraft check: lock <L> closes`, then `orq: commit: chore(shipcraft): close lock <id>`, both only when the close commit was made. The journal's format does not change.

## Acceptance criteria (countable)

Every new file imports only what it uses (clippy runs with `-D warnings`). Shipcraft's lines in fakes are the measured ones (facts 2 and 4). The lock in the core and `orq-cli` cases is `.shipcraft/locks/66a3beb6a1da.json`, so `<id>` is `66a3beb6a1da` and the close message is `chore(shipcraft): close lock 66a3beb6a1da`.

### `shipcraft check` (`crates/orq-adapter-shipcraft/tests/shipcraft_check.rs`)

The file starts like `shipcraft_redo.rs` (`#[allow(dead_code)] #[path = "fixtures/run_support.rs"] mod support;`, `use support::*;`) and has its own `fake(c, out, err, code) -> ShipcraftCli`, written exactly as `shipcraft_redo.rs`'s: the script records its arguments in `args`, its standard input in `stdin`, `${ORQ_SESSION:-none}` in `marker`, then prints `out` on standard output and `err` on standard error and exits with `code`. `L` is `.shipcraft/locks/b8ef73fe3ad3.json`. `RUN` is `shipcraft: running the suite ()\n`.

1. Closes. `fake(&c, "shipcraft: all locked cases pass; lock <L> closes in this commit.\n", RUN, 0).with_session_marker("ORQ_SESSION", "048-marker").check()` is `Ok(LockCheck::Closes { lock: L.into() })`; `args` reads `check\n`; `stdin` is empty; `marker` is not `048-marker`.
2. Stays open (exit 0 too, fact 2). `fake(&c, "shipcraft: locked cases still fail; lock <L> stays open.\n", RUN, 0).check()` is `Ok(LockCheck::StaysOpen { lock: L.into() })`.
3. No open lock. `fake(&c, "shipcraft: no open lock; commit allowed.\n", "", 0).check()` is `Ok(LockCheck::NoOpenLock)`. And the first matching line decides: `fake(&c, "shipcraft: note\nshipcraft: locked cases still fail; lock <L> stays open.\nshipcraft: all locked cases pass; lock <L> closes in this commit.\n", "", 0).check()` is `Ok(LockCheck::StaysOpen { lock: L.into() })`.
4. Exit 0 without a lock line. `fake(&c, "shipcraft: x\n", RUN, 0).check()` is `Err(ToolError::Failed { what: "shipcraft check".into(), detail: "exited with 0 without a lock line; stdout: shipcraft: x".into() })`. And a near miss: `fake(&c, "shipcraft: all locked cases pass; lock <L> closes right after this commit.\n", "", 0).check()` (the hook's wording, fact 3) is `Err(Failed)` with `what` `shipcraft check` and a detail that starts with `exited with 0 without a lock line; stdout: `.
5. Exit 1. With standard error `RUN` followed by the three lines of fact 2's no-report refusal (`shipcraft refused: suite . did not write the JUnit report: \`sh run_tests.sh {junit}\` wrote to stderr: boom`, `Why: shipcraft judges the suite by its report; without it, locked cases cannot be checked`, `Next: run the suite manually (check and test_command in .shipcraft.toml), fix the error and try again`): `Err(ToolError::Refused(r))` with `r.text()` equal to those three lines (from `shipcraft refused:` to the end). With standard error `RUN` only: `Err(Failed { what: "shipcraft check", detail: "exited with 1 without a refusal; stderr: shipcraft: running the suite ()" })`.
6. Other ends. Exit 2 with standard error `boom\n`: `Err(Failed { what: "shipcraft check", detail: "exited with 2; stderr: boom" })`. `ShipcraftCli::with_program(&c.project, &c.root.join("missing")).check()` is `Err(ToolError::Missing { program: <that path as a string> })`. In a second fresh `Case` `d`, after `fake(&d, "", "", 0)`: `ShipcraftCli::with_program(&d.root.join("no-such-dir"), &d.root.join("bin").join("shipcraft")).check()` is `Err(Failed)` with `what` `shipcraft check` and a detail that ends with ` is not a directory`, and `d.root.join("args")` does not exist (the fake never ran).

### The close in the core (`crates/orq-core/tests/green_close.rs`)

The file starts with `#![allow(dead_code)]` (as `repair_closed_lock.rs` does: some copied helpers go unused) and copies `crates/orq-core/tests/run_green.rs` from its first line through the end of `fn expected` (lines 1 to 312 at 9a72ed8: constants, helpers, `Fake` and its trait impls, `recovery`, `first`, `recovered`, `red_only`, `expected`), without its `#[test]` functions, and adds (with `LockCheck` and `ShipcraftCheck` imported from `orq_core`):
- to `Fake`: `checks: RefCell<VecDeque<Result<LockCheck, ToolError>>>` (empty in `new`), and `impl ShipcraftCheck for Fake` that records the call `check` and pops `checks`;
- `fn run_checked(&self) -> (Result<GreenRun, Refusal>, Vec<String>)`: `run` with `GreenPorts::new(&ports, self).with_check(self)`;
- `fn committed_open(f: &mut Fake)`: the session committed and left the lock open: `heads` `[R, H]`; `status` `[main none, BRANCH [LOCK], BRANCH [LOCK], BRANCH none]`; `dirty` `[[], [TEST], [], [], [LOCK]]` (before the branch, after the RED session, after the RED commit, step 9, and the guard's read after the check); `commits` `[Ok, Ok]`; `head_paths` `[LOCK]`; the GREEN session `SessionEnd::new(Some(0), false).with_final_message("done")`;
- `STILL` = `orq refused: lock .shipcraft/locks/66a3beb6a1da.json is still open after the green commit`; `WHY` = `Why: Shipcraft's commit hook keeps a lock open while one of its locked cases fails`;
- `CLOSE` = `commit:chore(shipcraft): close lock 66a3beb6a1da`.

7. The rescue. `committed_open`, `checks` `[Ok(LockCheck::Closes { lock: LOCK.into() })]`. `run_checked()` returns `Ok(run)` with `run.lock() == LOCK`. The progress is `expected(false)` with, right after `orq: green ended: exit 0`, the two lines `orq: shipcraft check: lock .shipcraft/locks/66a3beb6a1da.json closes` and `orq: commit: chore(shipcraft): close lock 66a3beb6a1da`; no `orq: green final message:` line. Calls: `check` once, `CLOSE` once, `stage_all` once (the RED's); `check` comes after the third `status` and before `CLOSE`; `changed_paths` is called 5 times, the fifth between `check` and `CLOSE`; leaving out the progress lines (calls that start with `orq: `), the first three calls after `CLOSE` are, in order, `is_committed:.shipcraft/locks/66a3beb6a1da.json`, `status`, `changed_by_head`; `status` is called 4 times. Second subcase (choice 3, every agent): the same setup with `f.roles = Ok(Some(Roles { red: Some(codex()), green: Some(codex()), review: Some(codex()) }))`; `run_checked()` returns `Ok`, `check` is called once and `CLOSE` once. Its progress is not compared with `expected`, whose green line names claude.
8. Check says the cases still fail. Four subcases, each with `committed_open` and one `checks` entry, none of them `LockCheck::Closes { lock: LOCK }`:
   - `Ok(LockCheck::StaysOpen { lock: LOCK.into() })`: Why `WHY; shipcraft check outside the session: locked cases still fail; lock .shipcraft/locks/66a3beb6a1da.json stays open`;
   - `Ok(LockCheck::NoOpenLock)`: Why `WHY; shipcraft check outside the session: no open lock; commit allowed`;
   - `Ok(LockCheck::Closes { lock: ".shipcraft/locks/b.json".into() })`: Why `WHY; shipcraft check outside the session: all locked cases pass; lock .shipcraft/locks/b.json closes in this commit`;
   - `Ok(LockCheck::StaysOpen { lock: "x\u{1b}[2J\ny".into() })` (control characters but tab are dropped): Why `WHY; shipcraft check outside the session: locked cases still fail; lock x[2Jy stays open`.
   In each (four subcases): the refusal has 3 lines; the first is `STILL`; the third is `recovery()`; no `CLOSE` call; no progress line starts with `orq: shipcraft check` or `orq: green committed`; the last three progress lines are `orq: green ended: exit 0`, `orq: green final message:`, `orq: > done`; `check` is called once and `changed_paths` 4 times (no guard read).
9. Check cannot run. Three subcases with `committed_open`: `checks` `[Err(Failed { what: "shipcraft check", detail: "exited with 2; stderr: boom" })]` gives the Why `WHY; shipcraft check outside the session: exited with 2; stderr: boom`; `[Err(Missing { program: "shipcraft" })]` gives `WHY; shipcraft check outside the session: shipcraft is not installed or not on PATH`; `[Err(Refused(Refusal::verbatim(include_str!("fixtures/refusal.txt")).unwrap()))]` gives `WHY; shipcraft check outside the session: ` followed by the first line of that fixture. In each: first line `STILL`, third line `recovery()`, no `CLOSE` call, no `orq: shipcraft check` line.
10. (control: when no check runs, choices 4 and 5) Four subcases, each with `checks` empty, so a `check` call would panic (`pop` expects an entry):
    - orq committed the GREEN's files: `closed_fact`'s subcase 1 setup (`f.files()`, `status` `[main none, BRANCH [LOCK], BRANCH [LOCK]]`). The refusal is exactly `STILL`, `WHY` and `Next: HEAD is orq's commit feat: GREEN for item 002 with the green session's files; if the session reported a wrong test, undo that commit with git reset --soft HEAD~1 and repair the test as AGENTS.md says, otherwise fix the code on item/002-rounds-and-sha and commit again`;
    - the session committed but exited 1: `committed_open` with the GREEN session `SessionEnd::new(Some(1), false)`; the refusal is `STILL`, `WHY`, `recovery()` exactly;
    - the session committed and timed out: `SessionEnd::new(None, true)`; the same three lines;
    - the session committed, exited 0, and timed out: `SessionEnd::new(Some(0), true)`; the same three lines.
    In each, `run_checked()` makes no `check` call and no `CLOSE` call.
11. (control: another open lock, Choice 6) `committed_open` with `status` `[main none, BRANCH [LOCK], BRANCH [LOCK, ".shipcraft/locks/b.json"]]` and `checks` empty: the refusal is `STILL`, `WHY`, `recovery()`; no `check` call. And with `status` `[main none, BRANCH [LOCK], BRANCH [".shipcraft/locks/b.json"]]`: the refusal's first line is `orq refused: open locks after the green commit: .shipcraft/locks/b.json`; no `check` call.
12. The guard. `committed_open` with `checks` `[Ok(LockCheck::Closes { lock: LOCK.into() })]` and three subcases for the fifth `dirty` entry (the guard's read after the check): `[LOCK, "src/lib.rs"]` gives `orq refused: shipcraft check did not leave only lock .shipcraft/locks/66a3beb6a1da.json changed on item/002-rounds-and-sha`, `Why: orq commits only the closed lock that shipcraft check staged; git lists 2 changed path(s), the first .shipcraft/locks/66a3beb6a1da.json`, `recovery()`; `[]` gives the same first line, `Why: orq commits only the closed lock that shipcraft check staged; git lists 0 changed path(s)`, `recovery()`; `["src/lib.rs"]` (one path, not the lock) gives the same first line, `Why: orq commits only the closed lock that shipcraft check staged; git lists 1 changed path(s), the first src/lib.rs`, `recovery()`. In all three: no `CLOSE` call, no `orq: shipcraft check` line.
13. The close commit fails. `committed_open` with `checks` `[Ok(LockCheck::Closes { lock: LOCK.into() })]` and two subcases for the second `commits` entry: `Err(Refused(e))` with `e = Refusal::verbatim(include_str!("fixtures/refusal.txt")).unwrap()` makes `run_checked()` return `Err(e)` exactly; `Err(Failed { what: "git commit", detail: "exit 1: boom" })` gives `orq refused: git commit failed`, `Why: exit 1: boom`, `recovery()`. In both: `CLOSE` was called once, and no progress line is `orq: commit: chore(shipcraft): close lock 66a3beb6a1da` or starts with `orq: shipcraft check` or `orq: green committed`.
14. (one check only, Choice 9) After the close commit the facts fail. `committed_open` with `checks` `[Ok(LockCheck::Closes { lock: LOCK.into() })]` and two subcases: `status`'s fourth entry `BRANCH [LOCK]` gives `STILL`, Why exactly `WHY`, `recovery()`; `head_paths` `["src/lib.rs"]` gives `orq refused: HEAD on item/002-rounds-and-sha is not the commit that closed lock .shipcraft/locks/66a3beb6a1da.json`. In both: `check` is called once and `CLOSE` once, and the two `orq: shipcraft check …` and `orq: commit: chore(shipcraft) …` lines were printed.

### The binary (`crates/orq-cli/tests/run_green_close.rs`)

The file starts like `crates/orq-cli/tests/run_green.rs` and copies its `record`, `agent_record`, `git_guard`, `codex_result`, `green_file`, `invoke`, `red_lines` and `final_lines` helpers and its `prepare(c, "open")` setup (constants `ITEM`, `BRANCH`, `LOCK` as there), with one change: the fake `shipcraft` gains a branch before `*) exit 97 ;;`:
```
check)
  printf 'shipcraft: running the suite ()\n' >&2
  if [ -f <check.out> ]; then /bin/cat <check.out>; else /bin/cp <lock-closed.json> '<LOCK>' && git add -- '<LOCK>' && printf '%s\n' 'shipcraft: all locked cases pass; lock <LOCK> closes in this commit.'; fi ;;
```
where `<lock-closed.json>` is `quote(&fixture("lock-closed.json"))` and `<check.out>` is `quote(&c.root.join("check.out"))`. `invoke` is `run_green.rs`'s, unchanged. The fake claude commits its GREEN and leaves the lock open (the `"open"` kind). After `prepare`, the file also writes an executable `<root>/hooks/commit-msg` (the hooks folder of `core.hooksPath`) that appends the first line of the message file `$1` and a newline to `<root>/hook.calls` and exits 0; a commit made with the hooks skipped leaves no line there.

15. The rescue, end to end. No `check.out`; `invoke(&c)`. orq exits 1 with exactly the stderr of `run_green.rs` AC 13 (`orq refused: shipcraft pr failed`, `Why: exit 97`, its Next). Stdout is `red_lines()`, then `orq: green started: claude`, `orq: green ended: exit 0`, `orq: shipcraft check: lock .shipcraft/locks/66a3beb6a1da.json closes`, `orq: commit: chore(shipcraft): close lock 66a3beb6a1da`, `orq: green committed: lock .shipcraft/locks/66a3beb6a1da.json closed`, `orq: shipcraft pr started: feat: item 002, CI and review rounds, tied to the commit SHA (0.1 Pilot)`, each with a newline. `git log --format=%s main..HEAD` is `chore(shipcraft): close lock 66a3beb6a1da`, `feat: GREEN by the fake claude`, `test: RED for item 002`. The lock file's bytes are `lock-closed.json`'s; `git show --name-only --format= HEAD` lists only the lock; the tree is clean; `shipcraft.calls` starts with `status\nred\nstatus\nstatus\ncheck\nstatus\npr\n`; `hook.calls` ends with `chore(shipcraft): close lock 66a3beb6a1da\n` (orq's close commit ran the hooks).
16. Check says the cases still fail. `<root>/check.out` holds `shipcraft: locked cases still fail; lock .shipcraft/locks/66a3beb6a1da.json stays open.\n`; `invoke(&c)`. orq exits 1. Stdout is exactly `run_green.rs` AC 16's (`red_lines()`, `orq: green started: claude`, `orq: green ended: exit 0`, `final_lines()`). Stderr has three lines: `orq refused: lock .shipcraft/locks/66a3beb6a1da.json is still open after the green commit`, `Why: Shipcraft's commit hook keeps a lock open while one of its locked cases fails; shipcraft check outside the session: locked cases still fail; lock .shipcraft/locks/66a3beb6a1da.json stays open`, and a line starting with `Next: `. `main..HEAD` has 2 commits; the lock's bytes are `lock-open.json`'s; the tree is clean; `shipcraft.calls` holds `check` once; `hook.calls` has no line that starts with `chore(shipcraft)`.

### Resume (`crates/orq-core/tests/fixtures/resume_contract.rs`)

17. The `"after_red"` entry's Next changes to the Behavior's text with `<L>` = `{lock}`, `<id>` = the part of `lock` after its last `/` with a trailing `.json` removed (computed in the fixture from its `lock` argument; for `L` it is `66a3beb6a1da`), `<branch>` = `{branch}` and `<base>` = `main`. Nothing else in the file changes. The three locked cases that read it (Existing tests) then expect the new text.

### Existing tests

Locked cases that change (only through criterion 17's fixture line; their code does not change):
- `crates/orq-core/tests/resume_decision.rs` `behavior_decision_uses_committed_lock_and_head_in_table_order` (item 013 AC 2);
- `crates/orq-core/tests/run_resumable.rs` `refused_decisions_start_nothing_and_clean_mechanical_resume_runs_session` (AC 12);
- `crates/orq-core/tests/resume_merged.rs` `other_refusals_read_neither_head_nor_pr` (criterion 4).

Locked cases that do not change and must keep passing:
- `crates/orq-core/tests/run_green.rs`, all of it: its `Fake` has no check port (`GreenPorts::new` only), so AC 8's `status` count, Why and Next hold.
- `crates/orq-cli/tests/run_green.rs` AC 16: its fake `shipcraft` exits 97 for `check`, so orq refuses with today's first line, three lines, today's stdout (no line before the check), two commits and the open lock. Its Why gains `; shipcraft check outside the session: exited with 97; stderr: ` (with the fake's empty standard error), which the case does not read. AC 13 and AC 14: the lock closes in the hook, so no check runs and `shipcraft.calls` starts as there.
- Every other `orq-cli` case whose GREEN closes its lock (the fake claude or a hook copies `lock-closed.json`) never reaches the check. A case whose GREEN commits and leaves the lock open gets a check that its fake `shipcraft` does not answer, and keeps today's first line and stdout. All 22 `orq-cli` test files that read `shipcraft.calls` were read (among them `run_green.rs`, `run_interrupt.rs`, `run_mechanical.rs`, `run_journal.rs`, `run_pr.rs`, `run_resume.rs`, `queue_resume.rs` and `run_repair_gaps.rs`): in each, the GREEN closes the lock itself or the session is mechanical, so none is in a case whose session commits and leaves the lock open (AC 16 does not read the calls), so no extra `check` line breaks one.
- The repair, resume, queue and shipped-fix cases: a wrong-test report is read before the lock-closed step, and the resumed GREEN uses the same step.
- `crates/orq-adapter-item-files/tests/item_areas.rs` AC 10 loads every `docs/items/*.md`, this file among them: its `Area:` and `Fixes release:` lines parse. The tag `shipcraft-orchestrator-v0.21.0` exists in this clone (`git tag -l`), so item 040's T1 accepts it when orq runs the RED.

Which case is which rule's boundary (red.md's "two cases per rule"):
- criteria 1 to 3 are the three verdicts, 2 with the exit 0 that a rushed GREEN would read as success, 3 with the first-line rule; 4 is the near miss (the hook's wording); 5 and 6 the error exits, as `redo`'s criterion 8 does.
- criterion 7 is the rule; 8 and 9 are its failures (an answer that is not "closes the RED's lock", and a port error); 10 and 11 are controls that pass at RED and pin when no check runs; 12 is the guard, with too many, too few and the wrong single path; 13 the close commit's failure; 14 the one-check bound.
- criteria 15 and 16 are the real wiring and the real adapter's parse, the close with the hooks on and its refusal.

## Expected size

16 new test cases in three new files and 3 locked cases changed through one fixture line: 19 of the cap of 24. The review added subcases only (criterion 7's codex GREEN, criterion 8's control characters, criterion 10's exit 0 with a timeout, criterion 12's single wrong path, and the hook record of criteria 15 and 16), so the count of cases stays 19. At RED 14 new cases fail and 2 pass as controls (criteria 10 and 11, every subcase), and the 3 changed locked cases fail (Process).

Product lines (non-test code), predicted, per criterion:
- criteria 1 to 6: `check` in the adapter, its line parser and its error texts, about 70 lines (the exits as `run_red` words them);
- criteria 7 to 14: `LockCheck`, `ShipcraftCheck`, the `GreenPorts` field and `with_check` (about 35 lines with doc comments), the close step in `GreenFacts` with its guard, commit, lines and refusals, and the check-off parameter of `lock_closed`, about 80 lines;
- criteria 15 and 16: one `with_check` call in `orq-cli`, 1 line;
- criterion 17: `Refuse::after_red`'s Next and `lock_id`, about 8 lines;
- docs: about 4 lines of `docs/agents/README.md`, and two doc comments (`GreenPorts`, `with_session_marker`).

About 200 lines in all, far under the 1,000-line split rule. If this slice must shrink, criterion 17 (the resume text) moves to its own small behavior item: it changes a refusal text that locked cases read, so it cannot take the mechanical lane.
