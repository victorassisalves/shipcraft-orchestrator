# Item 049: `orq run --draft` starts a draft GREEN beside the RED in its own worktree and lays its changes over the RED commit (0.2 Flow)

Area: run, resume, journal, agent, git, shipcraft, cli

Today `orq run` runs the RED session, waits for the RED commit, and only then starts the GREEN. POC-054 (stage 3, a replay of 12 orq items) found that a GREEN that never saw the locked tests passed every locked suite (12 of 12). The validated Blocking at the first review stayed within noise (5 with the RED first, 4 without). This item adds an opt-in flag, `--draft`. With it, orq starts a second session with the GREEN role, the draft, right after the item's branch exists and before the RED session. The draft works in its own linked worktree at the commit the RED starts from. It sees the item file and no test. It writes its readings in a file and never commits. The RED runs as today, in the item's checkout. After the RED commit, orq waits for the draft and lays its changes over the RED commit as the AGENTS.md block says: `git add -A` in the draft, a staged `git diff --binary --no-renames` from the start commit that excludes every path the lock lists (and the item file and orq's own files), applied in the item's checkout with `git apply --3way`. At every path the lock lists the RED's file stays, and a conflict elsewhere is left marked. A new GREEN session starts from the RED commit, as today, with the draft's changes uncommitted in its tree and a note in its prompt (the draft's readings and the RED's report). orq removes the draft's worktree once the GREEN commit is on the branch and the join left out nothing the draft wrote; otherwise it keeps it and says so. Everything after that is today's flow: the facts, item 048's check, the wrong-test repair, the PR. Without `--draft`, nothing changes.

This is the first of two slices (the size rule, Expected size). The second slice, 049b, adds the draft's session slot under `--queue`, the queue file's `--draft`, the journal rows of the draft and the join, and the trial's numbers in `orq report` (outlined at the end, not specified here). The trial starts only after 049b merges and this repository's `.shipcraft.toml` sets Shipcraft's option `[roles] green_start = "beside-red"` and `shipcraft init` rewrites the block and the GREEN brief (open decision (a), decided).

Precondition (Victor, 2026-12-09, in the Shipcraft coordinator session): the conflict with the AGENTS.md Shipcraft block is resolved in Shipcraft, not by an orq-only trial. Shipcraft item 163 (released in Shipcraft 2.98.0, PR shipcraft#209, merge f6e8ec2; its spec is `docs/spec/item-163.md` there) adds a per-project config key, off by default: `green_start` in the `[roles]` table of `.shipcraft.toml`, a string, `"after-red"` (the default, today's bytes) or `"beside-red"`. A project sets `green_start = "beside-red"` under `[roles]` by hand and commits it, then runs `shipcraft init`, which rewrites AGENTS.md's line 18 and the GREEN brief's `- Start from the RED commit.` line to their beside-red form, and commits them. That block line lets the GREEN start beside the RED in a detached worktree at the commit the RED starts from, and has the session the user talks to (here orq) lay the GREEN's work over the RED commit, excluding every path the lock lists, so the RED's file wins there; the lock, the hook and CI do not change. Shipcraft reads any other value as `"after-red"` with a notice, and never refuses it. The two placeholders this file had until that release are filled in (Process): the key is `[roles] green_start = "beside-red"`, and the first release with it is 2.98.0. orq follows the block once the project sets the key; orq never departs from the block, and `orq run --draft` refuses a project where the key does not read `"beside-red"`.

Status: draft by Claude for the RED. Victor approved the POC-054 brief on 2026-12-09 ("Sim, depois do 048") and delegated the delivery of the 0.2 items autonomously. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the draft is a new session with the GREEN role. After the join, orq starts a new GREEN session, given the change, the interface, the draft's readings and the RED's report, as the block says for a tool that cannot continue the GREEN's own session. It never resumes the draft (Choice 9).
- choice 2: the switch is a flag, `--draft`, off by default. This departs from the brief, whose off switch is "an orq config key, default on for the window". The trial needs 049b's numbers and the Shipcraft key set (open decision (a)) first. 049b makes the queue file accept `--draft` and writes the revert rules next to it. Until then no queue file lists `--draft`, and today's queue reader refuses it.
- choice 3: the join is the block's: `git add -A` in the draft, then `git diff --cached --binary --no-renames <start> -- .` with one `:(exclude,literal)` per path left out, applied in the item's checkout with `git apply --3way`. Left out: every key of the lock's `files` (the block's excludes), and, as the block's "unstaging what is not part of the change", the item file, `.shipcraft/`, `orq-readings.md` and `orq-wrong-test.json` and any case spelling of those or of a lock key. A conflict is left marked for the GREEN (facts 4 and 5). Until Shipcraft 2.98.0's block this item copied whole files; that is gone.
- choice 4: a draft that cannot start, or a draft whose end or files orq cannot use, never stops the item. orq prints one line and goes on with today's sequence, the GREEN starting from the RED commit, as the block says. Only a failed `git diff` or `git apply` of the join is a refusal, because the apply may have left part of the draft in the item's checkout (the block: "stops the join and is told to the user, with both checkouts kept").
- choice 5: any refusal after the draft started and before the join's wait stops the draft and keeps its worktree, with a line, before the refusal is returned. orq removes the draft's worktree only once the GREEN's commit is on the branch and the join left out nothing the draft wrote but its readings; every other way keeps it and says so (the block's last rule on the worktree). A worktree whose draft never started (its `head_at` or `start` failed) is removed: nothing ran in it.
- choice 6: a resumed GREEN never joins. A draft folder that is already there (an earlier run's) is never touched: the new run starts no draft, says so, and goes on.
- choice 7: in 049a, `--draft` with `--queue` is refused. The draft's session slot is 049b's (Choice 11).
- choice 8: the draft's readings and the RED session's report (its final message) go into the GREEN's prompt in 049a, as the block gives the GREEN "its report" and "the RED's report too". Keeping them in the journal is 049b's.
- choice 9: AGENTS.md is not edited by orq. The block's lines this flow touches are line 12 ("only then implement"), line 16 ("both in the same checkout", for the draft) and line 18. With Shipcraft's key `[roles] green_start = "beside-red"` and `shipcraft init`, line 18 reads "The GREEN session starts beside the RED, not after it" and names itself the exception to lines 12 and 16 (Choice 12); orq does not depart from the block, and refuses `--draft` where the key does not read `"beside-red"` (choice 11, Choice 12).
- choice 10: after a join, a GREEN session that exits 0 and changes nothing more is not "changed nothing" (row (c)). It takes row (b): orq commits the joined tree, and the hook judges it (Choice 15).
- choice 11: orq checks the key. `orq run --draft` reads `<project>/.shipcraft.toml` (as `roles` reads it) and refuses, before anything runs, unless `green_start` in its `[roles]` table is the string `"beside-red"`. A docs-only rule would let `--draft` run on a project whose block forbids it.

Open decisions for Victor, raised in the PR (each can be reversed by a later item):
- (a) The AGENTS.md block (Choice 12). Decided by Victor on 2026-12-09: a Shipcraft-side opt-in (Shipcraft item 163, the key `[roles] green_start = "beside-red"`, released in 2.98.0), not an orq trial that departs from the block. Without the key, line 12 says "only then implement" and line 16 says "both in the same checkout", and the draft breaks both: it writes product code before the RED commit exists, in another checkout, and its code becomes the GREEN's. With the key set and `shipcraft init` run, line 18's beside-red form allows the GREEN to start beside the RED and names itself the exception to both lines. The shipped block was read against this item on 2026-12-09 (Process): it covers both lines, and this item's join, worktree and prompts were aligned to it (choices 3 to 5 and 8, Choices 5, 9 and 12). The trial starts when 049b has merged and this repository sets the key and runs `shipcraft init`.
- (b) Restart (choice 6). A killed orq can leave a draft session running in its worktree. orq never probes or stops it. The next run starts no draft and prints a line. The draft's own session file and its probe are left to 049b.
- (c) The join is the block's 3-way apply (choice 3). It keeps what only the RED wrote in a file the draft also changed (fact 5), and leaves a conflict marked where both changed the same lines (fact 4); the GREEN's note lists those files. A conflict left in the index blocks item 037's `git stash push` until the GREEN resolves it (Limits).
- (e) The kept worktree (choice 5). The block removes the draft's worktree only when nothing left there is needed, work dropped at a locked path included, so orq keeps it whenever the join left out a path the draft wrote. POC-054's drafts wrote at locked paths on 12 of 12 items (Choice 6), so the draft's folder will be kept on nearly every item, and each rerun of such an item starts no draft until a person removes it. The alternative is to read "still needed" as "not yet in the GREEN commit" and remove the folder after the GREEN commit anyway; that needs Victor's word, because it reads the block more loosely.
- (f) Conflicts (choice 3). Fact 4 measured a whole-file conflict on a small stub file both sides changed, and stubs are usually such files (fact 5: the GREEN changed 9 of 13 REDs' stub files again). So many joined GREENs will start with conflicts to resolve, and Choice 15's best case (the draft's code passes as it is) is rarer than POC-054's 12 of 12 suggests. 049b counts the conflicts per item (the `orq: join:` line).
- (d) Row (c) after a join (choice 10). Code that no session ran against the lock can reach the branch, judged only by the hook. Once that GREEN commit exists, AGENTS.md's `shipcraft red --replace` refuses, so a wrong test reported only in a final message loses that cheaper repair. The alternative is a guard in 049b: hash the joined files at the join, and refuse a GREEN whose tree still equals the join.

The file is `docs/items/item-049-green-beside-red.md`, so the branch is `item/049-green-beside-red`.

Sources:
- AGENTS.md: the Shipcraft block, lines 12, 16 and 18 (as of Shipcraft 2.97.0), and line 18's beside-red form in Shipcraft 2.98.0 (`nucleo/src/green_start.rs`, `BLOCK_LINE`, at f6e8ec2).
- Victor's decision of 2026-12-09 in the Shipcraft coordinator session: Shipcraft item 163's per-project key (Precondition), released as Shipcraft 2.98.0 (PR shipcraft#209, merge f6e8ec2), and its spec `docs/spec/item-163.md` there.
- `.shipcraft/briefs/red.md` and `green.md`, and the GREEN brief's beside-red line in Shipcraft 2.98.0 (`BRIEF_LINE`, same file).
- POC-054's card, `poc/054-red-shift-left/FICHA.md`, stage 4a, on `origin/poc/054-red-shift-left` in `~/projects/shipcraft-v2`.
- The ADRs:
  - ADR-001: code owns concurrency, and an agent's account is never a fact.
  - ADR-003: orq talks to Shipcraft through its command line and never edits locks.
  - ADR-004: ports and adapters, and the core knows no agent.
- The roadmap, and the headings of spec-04 and spec-05.
- Items:
  - item 020's header (choice 1: settings are flags, not files a session can change);
  - item 024 (the queue file's `[run] flags`);
  - item 043's header (file identity, and item 042's name rule);
  - item 046's facts 6 and 11 (claude's sandbox and a linked worktree);
  - item 048 (`with_check`, structure, tone);
  - items 007, 013, 017, 018, 026 and 037, through their code.
- Code read at 71fe9a1 (main after item 048's code, release 0.23.0), or at bf50f3c for files that did not change between the two:
  - `crates/orq-core/src/lib.rs`: `PhasePrompt` and its `Display`, `AgentRunner`, `VcsRead`, `RunPorts`, `Rows` and `NoRows`, `session_request`, `RedDone`, `is_lock_path`, `red_steps`, `GreenPorts`, `run_green`, `green_steps`, `green_after_red`, `GreenFacts::check`;
  - other `orq-core` sources: `worktree.rs` (`Worktrees`, `run_in_worktree`, `Tree::row`), `fix.rs` (`ShipcraftFix::protected`), `pack.rs` (`PACK_MAX_BYTES`), `queue_loop.rs`, `slotted.rs`, `slots.rs`, `repair.rs` (`WRONG_TEST_FILE`) and `pr/item.rs` (`RedDone` for a resumed GREEN);
  - the adapters: `crates/orq-adapter-agent/src/lib.rs` (`AgentCli`, `stop_session`, `process_group`, `CLAUDE_SETTINGS`, the codex cuts, `flag_rejected`), `crates/orq-adapter-git/src/lib.rs`, `crates/orq-adapter-shipcraft/src/lib.rs` (`protected`, `ci_record`, `serde_json`);
  - `crates/orq-cli/src/main.rs`: `run`, `watch_signals`, `Settings`, `run_item`, `usage`.
- Tests read at 71fe9a1, or at bf50f3c where unchanged:
  - in `orq-core`: `run_green.rs`, `run_with_packs.rs`, `green_close.rs`, `slotted.rs`;
  - in `orq-cli`: `run_green.rs`, `run_interrupt.rs`, `run_worktree.rs`, `fixtures/run_support.rs`, `fixtures/lock-open.json`;
  - in `orq-adapter-agent`: `stop_session.rs` and its fixtures;
  - in `orq-adapter-item-files`: `queue_file.rs` and `item_areas.rs`.
- Other files: the journal `.git/orq/journal.jsonl`, and `architecture/blueprint.toml`.

## Discovery card

- Problem:
  - The RED is on the critical path: the GREEN waits for the RED commit. On this repository the RED takes 7.3 min (median) and the GREEN 3.9 min (fact 6). POC-054 measured that a GREEN without the tests writes code that passes the locked suites.
  - Running both at once needs two checkouts. It also needs a join that keeps the RED's tests, and a GREEN that still starts from the RED commit and is judged by the hook.
- Success signal, with fakes:
  - With `with_draft`, `run_green`:
    - starts the draft after the branch line and before `orq: red started`;
    - waits for it after `orq: red committed`;
    - lays the draft's staged changes over the item's checkout with the block's diff and `git apply --3way`, minus the locked paths, the item file and orq's own files;
    - starts the GREEN with today's prompt plus the join note (the draft's readings and the RED's report);
    - removes the draft's worktree after the GREEN commit when the join left out nothing the draft wrote but its readings, and keeps it with a line otherwise.
  - Every draft problem gives one line and today's GREEN prompt plus a line that the GREEN starts from the RED commit. Any refusal before the join stops the draft and keeps its worktree. A failed join apply is a three-line refusal.
  - Through the journaled entry with packs, the draft has no row, no pack and no session dir.
  - On a project whose `.shipcraft.toml` does not set `[roles] green_start = "beside-red"`, `orq run --draft` refuses before anything runs.
  - `orq run <P> 002 --draft`, with the key set and fake `codex`, `claude` and `shipcraft`, ends with a GREEN commit that holds the draft's file and the RED's test, and keeps the draft folder with a line, because the join left out a locked path the draft wrote. A signal stops the draft's process group too.
- Out of this item: see Limits, and the 049b outline.
- Process:
  - Before the RED, once Shipcraft releases item 163, the orchestrating session (not the RED) does these steps and changes this file (a docs change, before the item's spec commit):
    - done on 2026-12-09, from Shipcraft 2.98.0 (PR shipcraft#209, merge f6e8ec2): the placeholders are filled in everywhere in this file (the key `[roles] green_start = "beside-red"`, the release 2.98.0), and criteria 18 to 20 put the line `green_start = "beside-red"` into the copied config right after its `[roles]` header (criterion 22 keeps the fixture unchanged, and criterion 21 writes its own variants);
    - done: the key's "on" value is the string `"beside-red"`, not the boolean `true`, so the reader's interface was fixed before any RED (Behavior and Frozen interface, `draft_allowed`; criterion 21);
    - done: the shipped block was re-read (fact 16). Its line numbers stay 12, 16 and 18 by item 163's own rules (with the key absent 2.98.0 writes 2.97.0's bytes, and 2.97.0 reports this repository's block `current`; the beside-red block replaces one line and adds none); no 2.98.0 binary was run to confirm it. Line 18's beside-red form allows what this item does at all three, and names how: this item's join, worktree removal and GREEN prompt were aligned to it (choices 3 to 5 and 8, Choices 5, 9 and 12, Behavior);
    - done: the beside-red `.shipcraft/briefs/green.md` line was re-read against `DRAFT_LINES` and fact 15, and `DRAFT_LINES` and `RED_START_LINE` were fixed to it;
    - not done yet, and needed before the RED: upgrade Shipcraft to 2.98.0 or later, run `shipcraft status`, and check that it exits 0 and shows `AGENTS.md block: current` (the key stays unset in this repository until the trial, so the block stays today's).
  - The RED writes eight new test files:
    - `crates/orq-core/tests/draft_types.rs` (criteria 1 to 3);
    - `crates/orq-core/tests/draft_join.rs` (criteria 4 to 9);
    - `crates/orq-core/tests/draft_journaled.rs` (criterion 10);
    - `crates/orq-adapter-git/tests/draft_tree.rs` (criteria 11 to 14);
    - `crates/orq-adapter-shipcraft/tests/lock_files.rs` (criteria 15 and 21);
    - `crates/orq-adapter-agent/tests/draft_runner.rs` (criteria 16 and 17);
    - `crates/orq-cli/tests/run_draft.rs` (criteria 18, 19 and 22);
    - `crates/orq-cli/tests/run_draft_interrupt.rs` (criterion 20).
    No existing test file changes.
  - Stubs (Frozen interface; an unused argument takes a leading `_`):
    - In `orq-core`, in a new `crates/orq-core/src/draft.rs` re-exported from `lib.rs`:
      - the traits `DraftRunner`, `DraftTree` and `LockFiles`, `DRAFT_LINES`, `RED_START_LINE` and `READINGS_FILE`;
      - `join_paths`, which returns two empty lists;
      - `JoinNote`, with no field, whose `Display` writes nothing;
      - `PhasePrompt::with_draft`, which returns `self`;
      - `GreenPorts::with_draft`, which returns `self`. It has no field yet, so clippy's dead-code lint stays quiet.
    - In `orq-adapter-git`, `impl DraftTree for GitCli`. Its methods return `Err(Failed { what: "draft", detail: "not implemented" })`.
    - In `orq-adapter-shipcraft`, `impl LockFiles for ShipcraftCli`, which returns the same, and `ShipcraftCli::draft_allowed`, which returns `Err(Failed { what: ".shipcraft.toml", detail: "not implemented" })`.
    - In `orq-adapter-agent`, `DraftCli` with `new` and `impl DraftRunner`. `start` and `wait` return the same error, and `stop` does nothing.
    - The RED does not touch `orq-cli`.
  - At RED, criteria 1 to 22 fail. No control. If any of them passes, or any other case fails, the RED stops and reports it before `shipcraft red`.
  - The RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`, then `shipcraft red`. It commits the tests, the stubs and the lock in one commit, `test: RED for item 049`.
  - The GREEN changes these files and makes one commit:
    - `crates/orq-core/src/lib.rs` and `crates/orq-core/src/draft.rs`;
    - `crates/orq-core/src/pr/item.rs` (the `RedDone` a resumed GREEN builds gets "no draft");
    - `crates/orq-adapter-git/src/lib.rs`, `crates/orq-adapter-shipcraft/src/lib.rs` and `crates/orq-adapter-agent/src/lib.rs`;
    - `crates/orq-cli/src/main.rs`;
    - the docs (Behavior, Docs).
  - This item runs without `--draft`, because the flag does not exist before the GREEN.
  - Setting the key in this repository's `.shipcraft.toml` is not in 049a's GREEN: the lock lists `.shipcraft.toml`. It is its own mechanical commit on `main`, after 049b merges, and a precondition of the trial: `green_start = "beside-red"` under `[roles]`, then `shipcraft init` (2.98.0 or later), and AGENTS.md and `.shipcraft/briefs/green.md` as it rewrites them, committed with it while no lock is open.

## Measured for this item

Checked on 2026-12-09 on macOS 27.2.1 (`sw_vers`) with Shipcraft 2.97.0 (db70f608245d). The repository facts are at 71fe9a1. No codex or claude ran.

The Shipcraft facts come from a throwaway repository in the session's scratch folder, deleted afterwards:
- `shipcraft init --lang other --command 'sh run_tests.sh {junit}' --glob 'tests/**'`;
- a suite script that writes one JUnit case per `tests/*.sh`;
- a spec commit `docs: item x` on `main`, and a branch `item/x`;
- a RED of `tests/a.sh`, which fails until `impl.txt` reads `v1`, and a stub line in `src/lib.rs`, locked by `shipcraft red` and committed with the hooks.

1. What a lock lists. The lock's `files` is an object. Its keys are every file under the test globs at RED time, plus `.shipcraft.toml`; not only the files the RED changed. Here they were `.shipcraft.toml`, `tests/a.sh` and `tests/base.sh`, each with a `sha256:` value. This repository has 56 locks: 49 are format 5 and 7 are format 6, and all have `files` as an object. The `orq-cli` test fixture `lock-open.json` is format 5, with 62 keys, the first `.shipcraft.toml`.
2. The draft's worktree. `git worktree add -q --detach <draft> <spec commit>` took 15 ms, run while `item/x` was checked out in the main checkout. Its git dir is `<main>/.git/worktrees/draft`. After the draft's edits, `git status --porcelain=v1 -z --untracked-files=all --no-renames` in it listed:
   - ` M impl.txt`;
   - ` M run_tests.sh` (a mode change only);
   - ` M src/lib.rs`;
   - `?? orq-readings.md`, `?? tests/a.sh` and `?? tests/extra.sh`.
3. The join, then Shipcraft:
   - `cp -p` copied `impl.txt`, `run_tests.sh`, `src/lib.rs` and `tests/extra.sh` onto the RED commit. The draft's `tests/a.sh` (a locked path) and `orq-readings.md` were left out.
   - Then `git add -A && git commit -m "feat: GREEN"` ran with the hooks. The commit kept the mode change (`100644 => 100755`) and the new `tests/extra.sh`, and the post-commit hook added `chore(shipcraft): close lock 98260a63c956`.
   - `shipcraft ci --base main` printed `3 commit(s) checked` and `CI ok.`
   - So a new test file at a path the lock does not list passes the hook and CI, and the branch looks to Shipcraft like any RED then GREEN.
4. A 3-way join. A RED added a stub method and a `pub use` line to a small `lib.rs`, and a draft wrote the real method and a field. `git apply --3way` of the draft's diff onto the RED commit exited 1 and left one conflict block (the whole file) marked `U`. `git merge-file -p --theirs` gave exactly the draft's file. Without `--theirs` it reported a conflict.
5. A whole-file join drops what only the RED wrote in a shared file: the RED's `pub use` line was in neither the draft's file nor the `--theirs` merge. Items 036 to 048 had 13 REDs, and 9 of them changed product files (stubs). On those 9, the GREEN changed every stub file again except four: `Cargo.lock`, `crates/orq-adapter-item-files/Cargo.toml` and `crates/orq-core/src/journal.rs` (item 037), and `crates/orq-core/src/lib.rs` (item 041).
6. Times, from this repository's journal (`.git/orq/journal.jsonl`, 142 rows, 2026-12-06 to 12-09):
   - RED sessions that ended `ok` took 7.3 min (median of 32, range 2.4 to 14.5);
   - GREEN sessions that ended `ok` took 3.9 min (median of 25);
   - POC-054 measured a GREEN without tests at 6.8 min (median), against 4.2 with them, and a saving of 1.9 to 3.8 min per item before the join.
7. A cold build. `cargo test --workspace --no-run --locked` in an empty target folder took 8.1 s wall (72 s CPU) on this machine. A draft in a fresh worktree pays about that once, while the RED runs.
8. One session per runner. `AgentCli` keeps one running session (`state.running`). `stop_session` stops that one and makes every later `run` block forever. Each session starts in a process group of its own (`process_group(0)`), and its timeout is enforced by a thread of orq, so a session outlives an orq that exits without stopping it. The session file is `<git dir>/orq/session.json`, per git dir; a request without a session dir writes none.
9. Item 017's worktree rows match a record by the item's branch, or by the path `<main>.orq/item-<id>`. A detached record at `<main>.orq/draft-<id>` matches neither, so `orq run --worktree` and `orq status` are not affected by it. Queue children always run with `--worktree` (`queue_loop.rs`), so there the item's checkout is not the main checkout.
10. Where the draft's prompt is enforced:
    - A codex session runs with `sandbox_workspace_write.writable_roots=[]`.
    - A claude session runs in its sandbox with `CLAUDE_SETTINGS`, which deny `Bash(shipcraft red:*)` but not `git commit`.
    - Item 046 fact 11 (read in claude's strings, not run): claude's sandbox adds a linked worktree's common git folder to its write roots, so a claude draft can most likely commit, and can write refs, `refs/stash`, the main index and `.git/orq`.
    - Neither cut stops a session from reading other folders.
11. The queue file. `run.flags` accepts only `--pack`, `--ci-cap=`, `--review-cap=` and `--notify=` (item 024). Two locked cases of `queue_file.rs` pin that refusal text. This item does not change the reader, so `--draft` in a queue file is refused, as any unknown flag.
12. `orq run`'s flags. `--pack` and `--worktree` may be given twice. `--dry-run` with `--pack` prints the plan and ignores `--pack`. A flag `orq run` does not know prints the usage and exits 2 (`usage`).
13. Prompt size. `PACK_MAX_BYTES` is 120,000 (item 018), chosen under Linux's per-argument limit of 131,072 bytes (item 018 fact 2). A session's prompt is its last argument.
14. The Frozen interface compiled before the join was aligned to the block (2026-12-09); the stubs with `parents_at`, `stage_at`, `lay_over`, `RED_START_LINE` and the five-argument `JoinNote::new` have not been compiled yet, and the RED's own `cargo clippy` run is their first check. In a scratch clone at 71fe9a1, an earlier version of these stubs passed `cargo fmt --all`, `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo test --workspace --no-run --locked` with no warning. That version had one more type, `SlottedDraft`, now moved to 049b. No locked test that does `use orq_core::*` met an ambiguous method. The clone and its target folder were deleted. With this file in `docs/items`, `item_areas.rs` passed (fact checked again for this file name).
15. The GREEN brief (`.shipcraft/briefs/green.md`) says to start from the RED commit, run the locked tests, report a wrong test, and commit. With the key set, Shipcraft 2.98.0's `init` replaces its first rule by `- Start beside the RED (this project sets [roles] green_start = "beside-red"): in your own worktree at the commit the RED starts from, ...; read no test the RED writes, write down each reading you had to choose, and commit nothing. Once your work is laid over the RED commit, continue there with the lines below. If your prompt says you start from the RED commit, start there.` (quoted in part). A draft can run no locked test, report no wrong test and commit nothing, so the draft rules name them (`DRAFT_LINES`). orq's GREEN prompt never says where to start today (`PhasePrompt`'s `Display` at 71fe9a1), so in a `--draft` run every GREEN after the draft's is told it starts from the RED commit (`RED_START_LINE`, or the join note's first line).
16. The shipped block (Shipcraft 2.98.0, `BLOCK_LINE` in `nucleo/src/green_start.rs` at f6e8ec2, read on 2026-12-09; Shipcraft was not installed here). With the key set, `init` replaces line 18's start, `- The GREEN session starts from that commit`, by one line, and keeps the rest of the line from `A test it finds wrong is reported back with the reason.` on; every other line stays, so lines 12, 16 and 18 keep their numbers (by the spec; with the key absent 2.98.0 writes 2.97.0's bytes, and `shipcraft status` 2.97.0 says this repository's block is `current`). The new line (paraphrased; its terms are quoted):
    - it is "the exception to `only then implement` and to the same checkout above";
    - the session the user talks to records the commit the RED starts from, and starts the GREEN in a new worktree outside this checkout (`git worktree add --detach <path> <commit>`), "given the change and the interface alone, never the RED's tests"; the GREEN may build there, never links it to this checkout, changes no submodule, commits nothing, and ends with a report of each reading it chose;
    - the join waits until the GREEN session has ended, the RED commit is on the branch with the recorded commit as its parent, and the checkout has no other change; otherwise it stops, is told to the user, and the GREEN starts from the RED commit;
    - the join: in the GREEN's worktree `git add -A`, unstage what is not part of the change (environments, build output, notes), then `git diff --cached --binary --no-renames <recorded commit> -- . ':(exclude,literal)<path>'` with one exclude per key of the lock's `files`, applied in the checkout with `git apply --3way` when not empty; a conflict at a path the lock does not list is left marked for the GREEN; a lock that cannot be read, a submodule change, or any other failure stops the join, is told to the user, and keeps both checkouts;
    - then the GREEN (the same session where the tool can continue it, "otherwise a new GREEN session given the change, the interface and its report"), given the RED's report too, works in the checkout, where the locked tests decide between its readings and the RED's, and commits;
    - the worktree is removed (`git worktree remove --force <path>`) once the GREEN's commit is on the branch and nothing left in it is still needed, "work the join dropped at a locked path included"; otherwise it is kept and the user is told;
    - a GREEN that cannot be started beside the RED starts from the RED commit, as without the setting.
17. The block's join, measured on 2026-12-09 with git 2.54.0 (Apple Git-157) in a throwaway repository, deleted afterwards (criterion 13's setup): `src/lib.rs` with lines `a` to `g`, a RED commit changing line 1, and a detached draft at the start commit changing line 7, writing a locked `tests/a.rs`, adding `new/n.txt`, making `bin/run.sh` 0755 and writing `orq-readings.md`.
    - After `git add -A` in the draft, `git diff --cached --binary --no-renames <start> -- . ':(exclude,literal)tests/a.rs' ':(exclude,literal)orq-readings.md'` applied in the main checkout with `git apply --3way` exited 0: `src/lib.rs` held both changes, `tests/a.rs` stayed the RED's, `new/n.txt` and the mode change arrived, no `orq-readings.md`, and the applied paths were staged (`M`, `A`). For the new file git printed `repository lacks the necessary blob to perform 3-way merge` and fell back to a direct apply.
    - The draft changing line 1 too: `git apply --3way` exited 1, printed `Applied patch to 'src/lib.rs' with conflicts.`, left `U src/lib.rs`, and the file held one `<<<<<<<` block.
    - A nested repository with one commit, then `git add -A`: `git diff --cached --raw` listed `:000000 160000 … A	sub`.
    - `git apply --3way` in a folder that is no repository exited 128 (`'--3way' outside a repository`).
    Against facts 16 and 17, the item before this fill copied whole files, removed the worktree right after the join and on every skipped join, did not check the RED commit's parent or the checkout, did not pass the RED's report, and did not tell the later GREENs where to start. Each is aligned here (choices 3 to 5 and 8, Behavior).

## Choices

1. Why a draft beside the RED, and why off by default.
   - POC-054's stage 3 (12 of 12 locked suites passed, Blocking within noise) and Victor's ok.
   - Off by default for three reasons: the trial needs 049b's numbers (its first revert rule reads the first 3 items); every `orq-cli` case that reaches the RED pins exact lines and calls; and the block allows the draft only on a project that sets Shipcraft's `[roles] green_start = "beside-red"` (open decision (a)).
2. Why the draft starts after the branch exists and before the RED session. The branch line comes first, so the start commit is the one the RED starts from: HEAD of the item's checkout, read by `git worktree add … HEAD`. Starting earlier, before the branch, would add a second start commit to reason about.
3. Why a new trait `DraftRunner` with `start`, `wait` and `stop`, and a second runner.
   - `AgentRunner::run` blocks, and the core runs one step at a time.
   - The thread lives in the adapter (`DraftCli`), so the core stays sequential and its fakes stay plain (`RefCell`).
   - `AgentCli` holds one session (fact 8), so the draft gets its own `AgentCli`.
4. Why the draft request carries no session dir.
   - The item's git dir holds the RED's session file (item 013 choice 8). A draft that wrote there would replace the RED's session file, then empty it when it ends, and blind the resume probe.
   - The draft's own git dir (`<main>/.git/worktrees/draft-<id>`) would work, but nothing in 049a reads it. The resume probe reads the item's git dir, and the slot judge that needs it comes with 049b's slots. So 049b adds it, with its reader (Limits).
5. Why the block's 3-way join (choice 3).
   - The block names it: `git add -A` in the GREEN's worktree, a staged `git diff --cached --binary --no-renames <recorded commit>` with one `:(exclude,literal)` per lock key, and `git apply --3way` in the checkout (fact 16). orq does not depart from the block, so the whole-file copy this item first had is gone.
   - Where the RED and the draft changed different parts of a shared file, it keeps both (fact 17); where their hunks touch, it leaves a conflict marked (fact 4: on a small stub file that was the whole file, so what only the RED wrote sits inside the conflict, not merged). Stubs are often small files both change, so conflicts are likely common (open decision (f)). The note lists those files, and the GREEN resolves them with the lock and the tests.
   - `--binary` and the shared object store let `--3way` find the draft's blobs: `git add -A` in the draft writes them into the repository's one store.
   - orq's extra excludes (the item file, `.shipcraft/`, its two files, case spellings) are the block's "unstaging what is not part of the change", done by leaving them out of the diff, which gives the same patch.
6. Why the lock's `files`.
   - The draft may write any test file the item names (POC-054: on 12 of 12 items it wrote files at locked paths). The lock lists every test file at RED time (fact 1), changed or not.
   - A new test file at a path the lock does not list is kept. The hook and CI accept it (fact 3), and AGENTS.md lets the GREEN change anything the lock does not protect.
   - Formats 5 and 6 are read. Any other format, or a lock orq cannot read, skips the join (fail closed to today's flow).
   - This reads a Shipcraft file directly, not through Shipcraft's command line. ADR-003's rule is about talking to Shipcraft and never writing its files; orq already reads its files (`ci_record` reads `runs.jsonl`, `protected` and the roles read `.shipcraft.toml`). No Shipcraft command prints a lock's files.
   - `ShipcraftFix::protected` (item 015) is not reused. It matches `.shipcraft.toml`'s globs and names case-sensitively, and leaves out `.shipcraft.toml` itself. The lock's keys are the exact set the RED locked, and item 042's case fold applies to them directly.
7. Why `.shipcraft/`, the item file and orq's two files are left out.
   - A draft never writes a lock (ADR-003).
   - The item file is the contract every phase is told never to change, and the locked `item_areas.rs` reads every `docs/items/*.md`.
   - `orq-readings.md` is the readings, read separately.
   - `orq-wrong-test.json` is a GREEN's report (item 037), and a draft has no tests to report.
   - The comparison folds ASCII case (item 042's rule; item 043). Git lists a new file by the name the draft gave it, and on a case-insensitive disk a different spelling is the same file in the item's checkout.
   - A spelling the fold misses (item 043's ligatures) that is a report reaches the checkout's top. The GREEN steps' check before the session (item 037's W13) then refuses, so it fails closed.
8. Why a draft problem never stops the item (choice 4). The draft only saves time, and the block says a join that cannot run leaves the GREEN to start from the RED commit. Every failure before the apply leaves the item where today's flow is: the RED commit and a clean tree. Only a `git apply --3way` that failed may leave changes or conflict entries orq cannot name, so it refuses with a recovery Next and keeps both checkouts, as the block says.
9. Why a new GREEN session, and not the draft resumed (choice 1).
   - AGENTS.md line 16 forbids `resume` for codex phases ("a new `codex exec` session per phase (never `resume`)"), and orq's runners start sessions only.
   - Line 18's beside-red form allows it: "the same session where your tool can continue it, otherwise a new GREEN session given the change, the interface and its report", given the RED's report too. orq's new GREEN gets today's prompt (or pack) and the join note, which holds the draft's readings and the RED session's final message.
   - The new session starts from the RED commit in the item's checkout, so item 048's check and item 037's repair apply unchanged.
   - The cost: the new GREEN reads the context again (tokens, measured by 049b).
10. Why the join runs after step 4 of the GREEN steps. The RED's row then ends at the RED commit, as today, and the wait for the draft is the join's time, not the RED's.
11. The slots and the WIP limit (settled here, built in 049b).
    - The WIP limit counts items. The draft is not an item, so the limit does not change.
    - A session slot: the RED takes its slot inside `AgentRunner::run` and waits for one (item 026). A draft that took the last free slot would make its own RED wait, which is slower than today. So 049b's draft takes one slot only when a second one is free at that moment; with `sessions = 1` there is no draft.
    - The draft's slot holder must be the draft's own git dir with its session file (Choice 4), so that the stale-slot judge sees a live draft after a killed orq.
    - Until 049b, `--draft` with `--queue` is refused (choice 7). A draft without a slot would let the queue run more sessions than `limits.sessions`.
12. Why AGENTS.md is not edited by orq, and how the draft fits the block (choices 9 and 11, open decision (a)).
    - The block is Shipcraft's: `shipcraft status` checks `AGENTS.md block: current`. Shipcraft item 163 (2.98.0) changes it: with `[roles] green_start = "beside-red"` set and `shipcraft init` run, line 18 and the GREEN brief's first rule take their beside-red form (facts 15 and 16), and `status` prints `green start: beside the RED`. Below, the three lines, as they read today (2.97.0, the key unset) and with the key.
    - Line 18. Today: "The GREEN session starts from that commit". With the key: "The GREEN session starts beside the RED, not after it", in a detached worktree at the commit the RED starts from, joined by the session the user talks to, then continued in the checkout by the same GREEN or a new GREEN session. orq's draft is that GREEN, orq is that session, and its new GREEN session is the block's "new GREEN session given the change, the interface and its report". The rest of the line (the wrong-test repair) is unchanged.
    - Line 16, "both in the same checkout". Unchanged text. Without the key, the draft breaks it: it is a GREEN in another checkout. With the key, line 18 names itself "the exception to `only then implement` and to the same checkout above".
    - Line 12, "only then implement". Unchanged text. Without the key, the draft breaks it: a GREEN-role session writes product code from the spec commit before the RED commit exists. With the key, line 18 is the exception.
      - The code reaches the branch only in the GREEN commit, after the lock.
      - The RED's tree never holds it, so the RED's suite must still fail there (`shipcraft red` judges the RED's tree).
      - Shipcraft's hook and `shipcraft ci` see a RED commit then a GREEN commit (fact 3), so they need no change.
      - Today's block text does not allow this. POC-054's card named two ways out (a Shipcraft opt-in in the block, or an orq trial that departs from it) and called the choice Victor's. Victor chose the Shipcraft opt-in (open decision (a)), released in 2.98.0.
    - "No tests visible" ("never the RED's tests") is by the prompt and the separate worktree only. The draft can read the item's checkout and the shared object store (fact 10, Limits). Shipcraft's own known limits say the same: it does not check that the GREEN saw no test.
    - The repair (line 18's second half). The joined files are the GREEN's uncommitted work. orq's repair sets them aside with `git stash push --include-untracked`, the repair RED never sees them, and `git stash pop` restores them (item 037). The join does not change that.
    - So orq follows the block: `--draft` runs only where the project's `.shipcraft.toml` sets `[roles] green_start = "beside-red"` (choice 11), and the flag stays off by default. orq does not check that `shipcraft init` rewrote the block after the key was set (Limits).
    - The block's rule that the RED's file stays at every lock path is the join's rule here (Choice 6). Its join conditions (the draft ended, the RED commit's parent is the start commit, no other change in the checkout), its failure rule (stop, tell, keep both checkouts) and its worktree rule (removed only after the GREEN commit, when nothing left there is needed) are Behavior's.
13. Why the switch is a flag (choice 2).
    - Item 020 choice 1: a session cannot change a flag.
    - The queue file lives outside every project (item 024). So 049b turns the trial on there with `[run] flags = [..., "--draft"]`, and writes the revert rules as a comment next to it, in Victor's queue file and in README's example.
    - Reverting is dropping the flag; no code changes.
14. The trial's measures and revert rules, from POC-054. They are written here and in the docs, and 049b records them.
    - Which items count. The next 10 items run with `--draft` whose draft started (a line `orq: draft started:`), whether the join then ran or was skipped. Join minutes run from `orq: draft: waiting for the draft session` to the `orq: join:` line (the join's or its skip's), skipped joins included. Items with `orq: draft: not started` are counted apart, and 049b reports them.
    - The measures:
      - join minutes;
      - critical-path minutes removed: RED start to first ready head, against the sequential journal's median;
      - locked cases failing at the join;
      - wrong-test redos per lock;
      - escapes (fix items for a merged item);
      - tokens per item, the draft included;
      - RED refusals and RED minutes on drafted items, against undrafted ones (the draft shares the machine, Limits).
    - Revert when any of these holds:
      - in any of the first 3 items, the join costs more than the RED time it removed from the critical path;
      - more than 3 of 10 items have a locked case failing at the join that the GREEN then needs more than one fix for. In orq the GREEN makes one commit, so "more than one fix commit" is read as more than one GREEN session for the lock: a wrong-test repair GREEN, or a hand restart after `lock … is still open after the green commit`. 049b defines the count from the journal;
      - more than 2 wrong-test redos in 10;
      - an escape traces back to a draft reading that the lock forced the GREEN to keep.
    - One variable per window: P's field trial in orq (POC-054) waits until this window closes.
15. Why row (c) is not kept after a join (choice 10, open decision (d)).
    - After a join that laid at least one path over the RED commit, a GREEN that changes nothing leaves `(moved=false, dirty≠∅)`, item 007's row (b), where orq commits the session's files. orq commits the tree as `feat: GREEN for item <id>` when the session exited 0 within its time, and the hook runs the locked suite on it.
    - That is the trial's best case: POC-054 found the draft's code passes the locked suite on 12 of 12 items. A codex GREEN cannot commit in its sandbox (item 007, from item 004), so orq commits its files; refusing an unchanged tree would refuse a codex GREEN that found the draft's code right.
    - The cost: a wrong test reported only in the final message, not in `orq-wrong-test.json`, meets a GREEN commit, and `shipcraft red --replace` then refuses. A report in the file still takes item 037's repair before any commit.
16. Why `DraftTree` is a new port, and not the `Worktrees` port extended (item 017).
    - The draft needs a detached add and a forced remove. `Worktrees::add` makes a branch, and `Worktrees::remove` never forces.
    - It also needs reads in another checkout (`head_at`, `parents_at`, `changed_at`), the readings, and the block's join (`stage_at`, then `lay_over`'s diff and apply).
    - One port keeps the draft's fakes to one impl, and keeps `Worktrees`, which `run_in_worktree` and its fakes use, unchanged.
    - `main_checkout` repeats `Worktrees::list().first()`, at one line of the adapter.
17. Why orq refuses `--draft` without the key, in `orq-cli` (choice 11).
    - orq does not depart from the block (open decision (a)). A rule left to the docs would let `orq run --draft` break the block on a project without the key, and nothing would stop it.
    - Only the string `"beside-red"` allows it. `"after-red"`, a missing key and a missing `[roles]` are Shipcraft's default; any other value is refused with its own detail. Shipcraft reads such a value as `"after-red"` with a notice and never refuses it; orq refuses, because the person asked for `--draft` and the block in force is the after-red one.
    - A refusal, not "no draft": the person asked for `--draft`, and a run that silently drops it would be counted as a trial item that never drafted.
    - The check is in `main`'s `run()`, next to the `--queue` refusal, before anything runs; `--dry-run` skips it, as it ignores `--draft`. The core is not involved: the draft ports exist only once `main` decided to build them.
    - It reads `.shipcraft.toml` with the adapter's TOML reading, as `roles` and `protected` do (ADR-003: orq reads Shipcraft's files and never writes them). It reads the project's working tree at the run's start: the key is set by a commit on the base branch, and the lock lists `.shipcraft.toml`, so it cannot change during the item.
    - Under `--worktree`, `<project>` is the main checkout, so the same file is read.

## Behavior

### The draft's start (`orq-core`, inside the GREEN steps' RED step)

This runs only when `GreenPorts` has the draft ports (`with_draft`), on every entry point that runs the GREEN steps: `run_green`, `run_journaled`, `run_with_fixes`, and a resumed RED. `run_red` (item 006) has no `GreenPorts` and never starts a draft. A mechanical item runs no RED, so `--draft` starts nothing there and prints nothing.

Right after step 11 (the branch created, or the resumed branch), and before step 12's `orq: red started`. The branch's HEAD is the commit the RED starts from, which the block's GREEN starts from too ("once the change's setup is committed"):
1. `M` = `DraftTree::main_checkout()`. On `Err`, no draft (step 6).
2. `F` = `M` with `.orq` appended to its last component, joined with `draft-<id>`. For `/work/main` and item `002`, that is `/work/main.orq/draft-002`. `F` never depends on the item's checkout: under `--worktree` the item's checkout is `<main>.orq/item-<id>` (fact 9).
3. `DraftTree::add_detached(F)`. On `Err`, no draft (step 6).
4. `start` = `DraftTree::head_at(F)`. On `Err`, the removal (below), then no draft.
5. The request is `SessionRequest::new(<the GREEN role>, Phase::Green, F, <prompt>, timeout)`, with no session dir (it is never passed through `session_request`). `<prompt>` is `PhasePrompt::new(Phase::Green, <GREEN brief>, <item>, <item path>).with_draft().to_string()`. There is no pack, even with `--pack`. There is no journal row: `Rows::start`, `Rows::session` and `Rows::pack` are not called for the draft.
6. `DraftRunner::start(&request)`. On `Ok`, orq prints `orq: draft started: <GREEN role> in <F>`. On `Err`, the removal, then no draft.
7. No draft: orq prints `orq: draft: not started: <detail>; the GREEN starts after the RED, as without --draft`. `<detail>` is the error's detail as `error_detail` writes it (item 037). The run goes on exactly as without `with_draft`, except that its GREEN prompts end with `RED_START_LINE` (The join).

The removal of `F` is `DraftTree::remove_forced(F)`:
- On `Ok`, orq prints `orq: draft: removed <F>`.
- On `Err`, orq prints `orq: draft: could not remove <F>: <detail>; once no process works in it (lsof -t +d <F> prints nothing), remove it with git worktree remove --force <F>`, and the run goes on.

### A refusal before the join

This applies to any refusal returned after the draft's start succeeded (its step 6) and before the join's `wait`. That covers every refusal from the RED steps' step 12 on, including the journal's and the pack's, and the GREEN steps' step 4 (a failed read of the RED commit, or a failed end of the RED's row). orq then:
1. calls `DraftRunner::stop()`;
2. prints `orq: draft: stopped`;
3. keeps `F`: it prints the kept line (below) with the reason `the run stopped before the join`;
4. returns the same refusal it returns without a draft.

There is no `wait` and no removal: the block removes the worktree only after the GREEN's commit. How the code makes every such path stop the draft (a guard or explicit calls) is the GREEN's choice.

The kept line is `orq: draft: kept <F>: <reason>; remove it with git worktree remove --force <F> once no process works in it and you no longer need its work`.

### The join (`orq-core`, in the GREEN steps)

This runs only on the first GREEN of a run whose RED step started a draft. It comes after step 4 (the RED commit read, and the RED's row ended) and before step 5's `orq: green started`. `<root>` is the item's checkout, `start` the draft's start commit (its step 4), and `<L>` the RED's lock.
1. orq prints `orq: draft: waiting for the draft session`.
2. `end` = `DraftRunner::wait()`. On `Ok`, orq prints `orq: draft ended: <how>`, written as `orq: red ended:` writes it, with the same timeout.
3. The join is skipped at the first of these, in this order (the block's conditions, then its reads):
   - `wait` returned `Err(e)`: reason `the draft session could not be waited for: <error_detail(e)>`;
   - the session timed out, or did not exit 0: reason `the draft session ended: <how>`;
   - `head_at(F)` fails: reason `orq cannot read the draft: <detail>`;
   - `head_at(F)` is not `start`: reason `the draft session committed: HEAD of <F> is <head>, not <start>`;
   - `parents_at(<root>)` fails: reason `orq cannot read the RED commit: <detail>`;
   - `parents_at(<root>)` is not exactly `[start]`: reason `the RED commit's parents are <parents>, not <start> alone` (`<parents>` joined by `, `, or `none`);
   - `changed_at(<root>)` fails: reason `orq cannot read <root>: <detail>`;
   - `changed_at(<root>)` is not empty: reason `<root> has <n> changed path(s) beside the RED commit`;
   - `readings(F)` fails: reason `orq cannot read the draft: <detail>`;
   - `LockFiles::lock_files(<L>)` fails: reason `orq cannot read lock <L>: <detail>`;
   - `stage_at(F, start)` fails (a submodule change included): reason `orq cannot read the draft: <detail>`.
   A skipped join prints `orq: join: skipped: <reason>; the GREEN starts from the RED commit alone`, then the kept line with the reason `the join was skipped`. The GREEN starts with today's prompt followed by a blank line and `RED_START_LINE`.
4. `(kept, left)` = `join_paths(<staged>, <protected>)`, where `<staged>` is `stage_at`'s list and `<protected>` is `lock_files`' list followed by the item's path.
5. `conflicts` = `DraftTree::lay_over(F, start, <root>, <excludes>)`, where `<excludes>` is `<protected>` followed by the paths of `left` not in it, in order. On `Err(e)`, orq refuses, and `F` stays:
   - `orq refused: orq could not lay the draft's changes over the RED commit on <branch>`
   - `Why: <error_detail(e)>; git apply --3way may have left changes or conflict entries in <root>`
   - `Next: check git status on <branch> and set aside or drop what the join left there, then run orq run again, which resumes at the GREEN; the draft stays at <F>: remove it with git worktree remove --force <F> when you no longer need it`
6. orq prints `orq: join: <kept.len()> path(s) laid over the RED commit, <conflicts.len()> left marked as a conflict, <left.len()> left out`.
7. The GREEN's prompt is built as today (the PhasePrompt text, or the pack's text with `--pack`). It is followed by a blank line and `JoinNote::new(&kept, &conflicts, &left, <readings>, <red report>)`:
   - `<readings>` is `readings(F)`'s text;
   - `<red report>` is the RED session's `final_message()` (the RED step's `SessionEnd`), `None` when it has none.
   The kept pack (item 018) does not hold the note.
8. When that GREEN's steps end, right after their last progress line and before their result is returned:
   - they end with a GREEN commit on the branch (item 007's row (a) or (b), after item 048's check), and every path of `left` is `orq-readings.md` with ASCII case folded: the removal of `F`;
   - they end with a GREEN commit, and `left` holds another path: the kept line with the reason `the join left out <list>`, where `<list>` is those other paths, written as the note writes a list;
   - any other end (a refusal, or a wrong-test report): the kept line with the reason `no GREEN commit after the join`.

In a run whose `GreenPorts` has the draft ports, every GREEN prompt but the joined one (a draft not started, a skipped join, the GREEN after a wrong-test repair, a resumed GREEN) is today's prompt followed by a blank line and `RED_START_LINE`, so that the brief's beside-red line sends it to the RED commit (fact 15). A later GREEN of the same run, after a wrong-test repair, gets no note and no join. A resumed GREEN (item 013, `pr/item.rs`) never joins.

After a join that laid at least one path over the RED commit, the GREEN's facts (item 007's table) start from a dirty tree, and the GREEN steps do not change:
- A GREEN that commits every change: rows as today.
- A GREEN that commits and leaves a joined change uncommitted: "left a partial GREEN", as today. The note tells it to commit or drop every joined change.
- A GREEN that changes nothing more: row (b), not row (c) (Choice 15). When it exited 0 within its time, orq commits the tree as `feat: GREEN for item <id>`, and the hook judges it (item 007's own commit, then item 048's rules). Otherwise orq refuses `the green session left changes and no commit`, as today. A conflict left marked and never resolved then reaches the hook, which judges it like any other code.

### Stops and resume around the join

- orq stopped by a signal while the draft and the RED run: the watcher stops the draft, then the RED session, as item 008 does. `F` stays. The next `orq run` resumes by item 013's rules. A resumed RED tries a new draft and prints `orq: draft: not started: <F> already exists; …`.
- orq stopped after the RED commit, while it waits for the draft: the branch is at the RED commit with a clean tree. So resume takes rule (e) and starts a GREEN with no draft and no join. `F` stays, with the draft's work in it, until a person removes it (Docs' hand step).
- orq stopped, or the run refused (a pack, journal or stale-report refusal, or an agent that cannot start), after the apply and before the GREEN commit: the joined changes are uncommitted on the RED commit, like a stopped GREEN's work today. Resume refuses with rule (b) (`the working tree on <branch> has changes`), whose Next says to set them aside with `git stash push --include-untracked`. The next run then resumes at the GREEN (rule (e)), without the join. `F` stays (step 8's kept line, when the GREEN steps ran).
- A wrong-test repair after a joined GREEN: the joined changes are the GREEN's work. Item 037's repair sets them aside, the repair RED never sees them, and the restore brings them back. A conflict entry still in the index makes `git stash push` fail; item 037's repair then stops and tells the user, as on any failed step.

### `join_paths`

`join_paths(changed, protected)` takes each path of `changed`, in order. With ASCII letters folded to lower case on both sides, a path goes to `left` when it:
- equals a path of `protected`;
- is `.shipcraft`, or starts with `.shipcraft/`;
- is `orq-readings.md` or `orq-wrong-test.json` (at the top only).

Otherwise it goes to `kept`. The fold is item 042's: on this Mac's case-insensitive disk, a draft's `Crates/X/tests/A.rs` is the RED's `crates/x/tests/a.rs`, and laying it over the RED commit would change a locked file; the block's literal excludes alone would let it through.

The names in progress lines (`F`, paths) have every control character dropped.

### The prompts (`orq-core`, pure)

`PhasePrompt::with_draft()` on a GREEN prompt changes two things in its text and nothing else:
- Its first line becomes `You are a draft GREEN session. Follow the GREEN brief below, for the item after it, and the draft rules after the item, which come first where they differ.`
- The five `DRAFT_LINES`, each followed by a newline, then a blank line, come right after the interface part's blank line, where a GREEN prompt's wrong-test lines go. The wrong-test lines are never printed.

On a RED or fix prompt, `with_draft` changes nothing.

`RED_START_LINE` is the Frozen interface's one line, with no newline.

`JoinNote`'s text has no newline after its last line:
```
----- join of the draft (item 049) -----
You start from the RED commit. A draft GREEN session wrote code from the item file beside the RED session, without seeing the tests; orq laid its changes over the RED commit with git apply --3way, as the AGENTS.md block says. They are not committed: git status lists them, and git diff HEAD shows them.
The locked tests decide. Where the draft's code, one of its readings or one of the RED's differs from a locked test, change the code; if a locked test is wrong, report it as your brief says.
Every joined change is now yours: resolve each conflict left marked, commit what you keep and drop the rest. orq refuses a GREEN that commits and leaves changes beside its commit.
Laid over the RED commit: <joined>
Left marked as a conflict: <conflicts>
Left out (locked by the RED, the item file or orq's own): <left out>
The draft's readings (orq-readings.md):
<readings>
The RED session's report:
<red report>
----- end of the join -----
```

The lists:
- Each path has every control character dropped.
- A list is its paths joined by `, `. When it holds more than 50 paths, the first 50 are shown, followed by `, and <n> more`. When it is empty, it is `none`.

The readings and the RED's report are each written by these steps:
1. Every control character but tab and newline is dropped (so `\r` goes).
2. Trailing newlines and spaces are trimmed.
3. When the text is then longer than 8,192 bytes, it is cut to its longest prefix of at most 8,192 bytes that ends at a char boundary.
4. Each of its lines is written as `| ` followed by the line, or `|` when the line is empty. So no such line can look like the note's own lines.
5. A cut text is followed by the line `(cut at 8192 bytes)`.
6. When the text is `None`, or empty after steps 1 and 2, it is the single line `none written`.

### The git adapter (`orq-adapter-git`, `impl DraftTree for GitCli`)

Every command runs as the adapter's other commands do, in the checkout `GitCli::new` was given, unless a path is named. Errors are `Failed`, with `what` one of `git worktree list`, `git worktree add`, `git worktree remove`, `git rev-parse`, `git rev-list`, `git status`, `git add`, `git diff`, `git apply`, `orq-readings.md` or `draft`.
- `main_checkout`: the path of the first record of `git worktree list --porcelain`. Run from a linked worktree, it is still the main checkout.
- `add_detached(path)`:
  - When anything is at `path` (a link counts): `Failed { what: "git worktree add", detail: "<path> already exists" }`, and git does not run.
  - Else `git worktree add --detach -- <path> HEAD`, where HEAD is the HEAD of the checkout `GitCli::new` was given.
- `head_at(path)`: `git rev-parse HEAD` in `path`, as the full id.
- `parents_at(path)`: the parents of HEAD in `path`, full ids, in order: `git rev-list --parents -n 1 HEAD` without its first id. A root commit gives `Ok([])`.
- `changed_at(path)`: `VcsRead::changed_paths` of `GitCli::new(path)`.
- `readings(path)` reads `<path>/orq-readings.md`:
  - missing: `Ok(None)`;
  - not a regular file (a link counts as not): `Failed`, `<file> is not a regular file`;
  - more than 65,536 bytes: `Failed`, `<file> is larger than 65536 bytes`;
  - not UTF-8: `Failed`, `<file> is not UTF-8`;
  - else `Ok(Some(text))`.
- `stage_at(path, start)`: in `path`, `git add -A`, then `git diff --cached --raw -z --no-renames <start>`. `Ok` holds the paths it lists, sorted. When a listed path has mode `160000` on either side: `Failed { what: "draft", detail: "the draft changed the submodule <path>" }`.
- `lay_over(from, start, to, excludes)`: the block's join.
  - In `from`: `git diff --cached --binary --no-renames <start> -- . ':(exclude,literal)<p>'`, with one exclude for each path of `excludes`, in order.
  - An empty diff: `Ok([])`, and `git apply` does not run.
  - Else in `to`: `git apply --3way`, the diff on its standard input. Then the paths with conflict entries in `to`'s index (`git diff --name-only --diff-filter=U -z`), sorted.
  - `git apply` exits 0: `Ok` with those paths (a failed listing is `Failed` with `what` `git diff`).
  - `git apply` exits non-zero, and the listing names at least one path: `Ok` with those paths.
  - `git apply` exits non-zero, and the listing fails or names none: `Failed { what: "git apply", detail }`, `detail` its stderr, trimmed (`exit <code>` when empty).
- `remove_forced(path)`: `git worktree remove --force -- <path>`, then the parent folder when it is empty (as `remove` does).

### The lock reader (`orq-adapter-shipcraft`, `impl LockFiles for ShipcraftCli`)

`lock_files(lock)` reads `<project>/<lock>` without running the program. Its `what` is `shipcraft lock`.
- `lock` is not of the form `.shipcraft/locks/<name>.json`, with a non-empty `<name>` and no `/` in it: `Failed`, `<lock> is not a lock path`.
- The file cannot be read: `Failed`, `cannot read <lock>: <error>`.
- It is not a JSON object: `Failed`, `<lock> is not a JSON object`.
- `format` is missing, or is not 5 or 6: `Failed`, `<lock> has format <value as JSON>; orq reads formats 5 and 6` (`null` when missing).
- `files` is not an object: `Failed`, `<lock> has no files object`.
- Else `Ok`, with the keys of `files`, sorted.

`draft_allowed()` reads `<project>/.shipcraft.toml` without running the program, with the TOML reading `roles` uses. Its errors are `Failed` with `what` `.shipcraft.toml`:
- no file: `Ok(false)`;
- the file cannot be read: `Failed`, `cannot read .shipcraft.toml: <error>`;
- not TOML: `Failed`, the parser's message, trimmed, as `roles` gives it;
- no `roles` key, or `[roles]` with no `green_start`: `Ok(false)`;
- `roles` is not a table: `Failed`, `[roles] must be a table`, as `roles` gives it;
- `green_start` is the string `"beside-red"`: `Ok(true)`;
- `green_start` is the string `"after-red"`: `Ok(false)`;
- any other value (another string, or a boolean, number, array or table): `Failed`, `[roles] green_start is not "after-red" or "beside-red"`.

### The draft runner (`orq-adapter-agent`, `DraftCli`)

`DraftCli::new(agents)` takes its own `AgentCli`. `DraftCli` is `Send + Sync`, because the signal watcher holds it.
- `start(request)` runs `agents.run(request)` on a thread of its own, and returns once the thread is started. It never waits for the session. It returns `Failed { what: "draft session", detail }` when:
  - one was started and not waited for: `a draft session is already started`;
  - `stop` ran: `stopped`;
  - no thread starts: `cannot start a thread: <error>`.
- `wait()` joins that thread and returns `agents.run`'s result unchanged, `Err` included: a missing program, a rejected flag (item 044), a refused sandbox (item 046). It returns `Failed` with `no draft session was started`, `stopped`, or `the draft session's thread panicked`.
- `stop()` marks the runner stopped and calls `agents.stop_session()`. It never joins the thread, because that `run` never returns (fact 8).

### `orq-cli`

- `orq run` accepts `--draft`. It may be given twice, as `--pack` may, and `--dry-run` ignores it. The usage line does not change.
- With `--draft` and `--queue=<file>`, and without `--dry-run`, orq refuses before item 026's queue checks, runs nothing, and exits 1:
  - `orq refused: --draft does not run with --queue yet`
  - `Why: a draft session needs a queue session slot of its own, which item 049b adds`
  - `Next: run orq run again without --draft, or without --queue`
- With `--draft`, without `--queue` and without `--dry-run`, orq then calls `ShipcraftCli::new(<project>).draft_allowed()`, before item 020's notify check and before anything else of the run. Unless it is `Ok(true)`, orq refuses, runs nothing, and exits 1:
  - `orq refused: --draft needs Shipcraft's [roles] green_start = "beside-red" in <project>`
  - `Why: <why>`, where `<why>` is `<project>/.shipcraft.toml does not set [roles] green_start = "beside-red", so the AGENTS.md block does not let a GREEN start beside the RED` on `Ok(false)`, and the `Failed` error's `detail` on `Err` (`draft_allowed` returns no other error)
  - `Next: set [roles] green_start = "beside-red" in .shipcraft.toml on the base branch, run shipcraft init (Shipcraft 2.98.0 or later) and commit what it rewrites, or run orq run again without --draft`
  `<project>` is the argument as given, with every control character dropped.
- With `--draft`, `main` builds `Arc<DraftCli>` next to `agents`: `DraftCli::new(AgentCli::new().with_item(&session_item))`, so the draft has the same environment and `ORQ_SESSION` (item 029).
  - It passes a clone to `watch_signals`, which calls the draft's `stop()` before `agents.stop_session()`.
  - It passes the draft to `run_item` through `Settings` (and so through `Checkout` with `--worktree`).
  - `run_item` calls `GreenPorts::new(&ports, &git).with_check(&shipcraft).with_draft(<draft>, &git, &shipcraft)`, where `git` is the `GitCli` of the checkout it runs in.
- On SIGINT, SIGTERM or SIGHUP, the interrupt refusal does not change: it names the phase session (item 008). `F` is left in place.

### Docs (mechanical, in the GREEN commit)

- `README.md`, the `orq run` section: one paragraph on `--draft`. It says that the flag is a trial, off by default, refused unless the project's `.shipcraft.toml` sets Shipcraft's `[roles] green_start = "beside-red"` (Shipcraft 2.98.0 or later, then `shipcraft init` and a commit of what it rewrites), and refused with `--queue` until item 049b.
- `docs/agents/README.md`: a section "Draft beside the RED (trial, item 049)", with:
  - what runs where, and the join as the block's beside-red line names it (`git add -A`, the staged diff without the lock's paths, `git apply --3way`, conflicts left marked);
  - Choice 12's reading of the AGENTS.md block: without Shipcraft's key, the draft breaks line 12 and, for the draft, line 16; with `[roles] green_start = "beside-red"` set and `shipcraft init` run (Shipcraft 2.98.0 or later), line 18's beside-red form is the exception to both; `--draft` needs the key, and orq refuses it otherwise;
  - that "no tests visible" is by prompt and worktree only;
  - when orq keeps the draft folder (every way but a GREEN commit after a join that left out nothing but the readings), and the hand step for a kept draft folder: check that no process works in it with `lsof -t +d <F>` (the processes whose working folder or open files are directly in `F`); then `git worktree remove --force <F>`; if `F` is already gone, `git worktree prune`;
  - the measures and revert rules of Choice 14.
- `docs/specs/spec-04-cli.md`: one line for `orq run <project> <item> --draft`.

## Limits and open points for later items (not tested here)

The draft's lifecycle:
- No journal row for the draft or the join, no readings kept after the join, and no numbers in `orq report` (049b). Until 049b, the draft's tokens and cost are not recorded anywhere.
- No session file for the draft (Choice 4). A killed orq (SIGKILL) leaves the draft session running in `F`. The next run of the item prints `orq: draft: not started: <F> already exists; …` and goes on without a draft. orq neither probes nor stops the draft (open decision (b)).
- orq keeps `F` far more often than it removes it (choice 5): after any refusal, a skipped join, a join that left out a path the draft wrote, or no GREEN commit. A rerun of the item then starts no draft until a person removes `F` (the kept line and Docs' hand step). 049b's numbers count those runs as `not started`.
- The wait for the draft is bounded only by the draft's own session timeout (60 minutes in 0.2). A slow draft holds a finished RED. 049b's numbers show it, and the first revert rule counts it, because a skipped join is a counted item (Choice 14).
- `--queue` with `--draft` is refused until 049b, so the queue's session limit is never passed by a draft.
- The draft's builds and tests share the CPU with the RED's suite, `shipcraft red` and the RED commit's hook (fact 7). Timing-bound cases may fail there, and a RED refusal stops the draft. `DRAFT_LINES` asks the draft to run only the tests of what it changes. 049b measures RED refusals and RED minutes on drafted items.

What the draft can see and write:
- "No tests visible" is by prompt only. The draft can read the item's checkout, where the RED writes the tests, and the shared object store.
- In claude's sandbox, the draft can most likely also write the common git folder: refs (the item's branch among them), `refs/stash`, the main index and `.git/orq` (fact 10). orq checks that `F`'s HEAD did not move, that the RED commit's only parent is the start commit, and that the item's checkout has no change beside the RED commit. A draft that moved the item's branch is caught by the GREEN's facts (step 8, the RED commit still on the branch) only when it rewrote it.
- The block says the GREEN never links its worktree to the checkout and changes no submodule. `DRAFT_LINES` say so; orq checks only the submodule (`stage_at`).
- A fresh worktree has only tracked files: no `.env`, no initialized submodules, no LFS objects, no `node_modules`. The block lets the GREEN prepare it as the project does (install, build), and `DRAFT_LINES` say so, but a draft that does not may still exit 0, and its untested changes are joined. `git worktree add` runs the project's post-checkout hooks in orq's own environment, as item 017's worktree add already does.
- The draft builds in its own `target/` (fact 7: about 8 s cold here). A project with a slow cold build pays it once per item.

The join:
- The join is the block's diff and `git apply --3way` (open decision (c)). It is not a transaction: an apply that fails may leave changes or conflict entries in the item's checkout, and orq refuses with both checkouts kept. A conflict entry left for the GREEN blocks `git stash push` (item 037's repair) until it is resolved.
- What the draft wrote at a path the lock lists, or at the item file, is dropped by the join (a file renamed onto such a path included: `--no-renames` deletes the old path and keeps the new one out). It stays in `F`, which orq then keeps.
- A test file the RED deleted is not in the lock, so a draft that changed it brings it back, or conflicts, in the GREEN's tree. The hook and CI accept it (fact 3).
- A draft that wrote nothing joins nothing, and the GREEN gets a note with `Laid over the RED commit: none`.
- The note goes only to the first GREEN of the run. After a wrong-test repair, the next GREEN has the joined changes back (the repair's `git stash pop`) and today's prompt with `RED_START_LINE`. No case pins this.
- With `--pack`, the kept pack (item 018) does not hold the note; the session's prompt does. The note is bounded (about 43 KB at most: three lists of 50 paths, and 8 KB each of readings and of the RED's report), but a full pack plus a long note can pass Linux's 131,072-byte per-argument limit (fact 13). The GREEN then fails to start, as an agent error. macOS has no per-argument limit.
- After a join, row (c) becomes row (b) (Choice 15, open decision (d)).
- On a project with the key set, a GREEN orq starts without `--draft` gets the brief's beside-red first rule and today's prompt, which never says it starts from the RED commit (fact 15). The brief's own fallback ("A GREEN that cannot be started beside the RED ... starts from the RED commit") is all it has. Adding `RED_START_LINE` to every GREEN prompt there changes prompts locked cases pin, so it is left to a later item; the trial runs every item with `--draft`.
- orq checks the key, not that `shipcraft init` rewrote the block after it was set. A project that set the key without running `init` has the after-red block (`shipcraft status`: `AGENTS.md block: written for the other [roles] green_start`), and `--draft` still runs there.

Tests and checks:
- `Phase::Green` names the draft's request, so the agent runner's own messages call it a green session.
- The readings file is the draft's word, not a fact (ADR-001). orq passes it on, prefixed, and never judges it.
- No binary case runs `--draft` with `--worktree`. `run_green.rs`'s fakes check that git's top folder is `<P>`, so they cannot run in `<P>.orq/item-002`. The root differs from the main checkout in the core cases (criteria 4 to 10), and criterion 11 starts a draft from a linked worktree at its own HEAD.
- `--dry-run` with `--draft` is not tested; it prints the plan and ignores the flag.
- No live check with a model. The real chain is not run together by the tests: `DraftCli` with real claude, then `GitCli`'s join, then Shipcraft's hook on the joined commit. Facts 2 to 4 measured the git and Shipcraft side by hand; criterion 13 runs the join's git commands on a real repository.
- Preconditions of the trial, after 049b merges, before the first trial item: this repository's `.shipcraft.toml` sets `green_start = "beside-red"` under `[roles]`, and `shipcraft init` (2.98.0 or later) rewrites AGENTS.md and `.shipcraft/briefs/green.md`, all in one mechanical commit on `main` while no lock is open; `shipcraft status` then prints `green start: beside the RED` and `AGENTS.md block: current`. And, checked once by hand: one real claude draft in a scratch clone, with orq's `CLAUDE_SETTINGS`, writes a file and builds in `<main>.orq/draft-<id>`. Record whether a `git commit` there succeeds.

## Frozen interface

New, in `crates/orq-core` (exported from `orq_core`):

```rust
/// Item 049: the draft's readings file, at the top of its checkout.
pub const READINGS_FILE: &str = "orq-readings.md";

/// Item 049: the draft rules of a draft GREEN prompt, in order.
pub const DRAFT_LINES: [&str; 5] = [
    "Draft rules (item 049): you are the GREEN that starts beside the RED. The RED session writes this item's tests at the same time, in another checkout, and no RED commit exists yet.",
    "- Work in this checkout, a worktree at the commit the RED starts from. No lock and no locked test exist yet, and you read none: write the product code the item file and the interface ask for. You may prepare this checkout as the project does (install, build), never linking it to another checkout, and write tests to check your code; run only the tests of what you change, not the whole suite. The join drops every change at a path the RED's lock lists.",
    "- Do not commit, do not run shipcraft, do not change the item file or any submodule, and do not read or change any other checkout of this repository. The brief's steps that need a RED commit or a lock (start from the RED commit, run the locked tests, report a wrong test, commit) are for the GREEN session that continues after the join, not for you.",
    "- Write each reading of the item file you had to choose in orq-readings.md at the top of this checkout, one per line, each starting with \"- \", and end with them as your report.",
    "- Leave every change uncommitted in this checkout. Once you have ended and the RED commit exists, orq lays your changes over it, and a new GREEN session continues there with your readings and the RED's report.",
];

/// Item 049: the line after every GREEN prompt of a `--draft` run that has no join note.
pub const RED_START_LINE: &str = "You start from the RED commit: this checkout is at it (item 049).";

impl PhasePrompt {
    /// Item 049: a draft GREEN's prompt (Behavior). Changes nothing on a RED or fix prompt.
    pub fn with_draft(self) -> PhasePrompt;
}

/// Item 049: which of the draft's staged paths the join lays over the RED commit (`kept`)
/// and which it leaves out (`left`), each in the order of `changed`.
pub fn join_paths(changed: &[String], protected: &[String]) -> (Vec<String>, Vec<String>);

/// Item 049: the note after the first joined GREEN's prompt. `Display` writes Behavior's text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JoinNote { /* private fields */ }
impl JoinNote {
    pub fn new(
        joined: &[String],
        conflicts: &[String],
        left_out: &[String],
        readings: Option<&str>,
        red_report: Option<&str>,
    ) -> JoinNote;
}
impl fmt::Display for JoinNote { /* Behavior */ }

/// Port: the draft session, beside the RED (item 049). Never gains a required method.
pub trait DraftRunner {
    /// Hands the session to a runner and returns without waiting for it; `Err` when it cannot.
    /// A session that then fails to start ends `wait` with that `Err`.
    fn start(&self, request: &SessionRequest) -> Result<(), ToolError>;
    /// Waits for the started session's end.
    fn wait(&self) -> Result<SessionEnd, ToolError>;
    /// Stops the started session, if any; `start` and `wait` then return `Err`.
    fn stop(&self);
}

/// Port: the draft's own checkout and the block's join (item 049). Never gains a required
/// method. Paths are as `VcsRead::changed_paths` lists them.
pub trait DraftTree {
    fn main_checkout(&self) -> Result<PathBuf, ToolError>;
    fn add_detached(&self, path: &Path) -> Result<(), ToolError>;
    fn head_at(&self, path: &Path) -> Result<String, ToolError>;
    /// HEAD's parents in `path`, full ids, in order.
    fn parents_at(&self, path: &Path) -> Result<Vec<String>, ToolError>;
    fn changed_at(&self, path: &Path) -> Result<Vec<String>, ToolError>;
    fn readings(&self, path: &Path) -> Result<Option<String>, ToolError>;
    /// `git add -A` in `path`; the staged paths against `start`, sorted. `Err` on a submodule.
    fn stage_at(&self, path: &Path, start: &str) -> Result<Vec<String>, ToolError>;
    /// `from`'s staged diff against `start`, without `excludes`, applied in `to` with
    /// `git apply --3way`; the paths left with conflict entries, sorted.
    fn lay_over(&self, from: &Path, start: &str, to: &Path, excludes: &[String]) -> Result<Vec<String>, ToolError>;
    fn remove_forced(&self, path: &Path) -> Result<(), ToolError>;
}

/// Port: the paths a lock lists (item 049). Never gains a required method.
pub trait LockFiles {
    /// `files`' keys of the lock at `lock` (relative to the project), sorted.
    fn lock_files(&self, lock: &str) -> Result<Vec<String>, ToolError>;
}

impl<'a> GreenPorts<'a> {
    /// Item 049: the draft beside the RED and the join (opt-in). Without it, nothing changes.
    pub fn with_draft(
        self,
        runner: &'a dyn DraftRunner,
        tree: &'a dyn DraftTree,
        locks: &'a dyn LockFiles,
    ) -> GreenPorts<'a>;
}
```

New, in the adapters:

```rust
// crates/orq-adapter-git/src/lib.rs
impl orq_core::DraftTree for GitCli { /* Behavior */ }

// crates/orq-adapter-shipcraft/src/lib.rs
impl orq_core::LockFiles for ShipcraftCli { /* Behavior */ }
impl ShipcraftCli {
    /// Item 049: whether `.shipcraft.toml` sets `[roles] green_start = "beside-red"`
    /// (Shipcraft 2.98.0): `Ok(true)` for that string; `Ok(false)` with no file, no
    /// `[roles]`, no `green_start`, or `"after-red"`; `Failed` (`what` `.shipcraft.toml`)
    /// for any other value or type. Never runs the program.
    pub fn draft_allowed(&self) -> Result<bool, ToolError>;
}

// crates/orq-adapter-agent/src/lib.rs
/// `Send + Sync`.
pub struct DraftCli { /* private fields */ }
impl DraftCli {
    pub fn new(agents: AgentCli) -> DraftCli;
}
impl orq_core::DraftRunner for DraftCli { /* Behavior */ }
```

These are unchanged and called by the tests, verbatim at 71fe9a1 (main after item 048):
- in `orq-core`:
  - `GreenPorts::new`, `GreenPorts::with_check`, `RunPorts::new`, `PrPorts::new`, `JournalPorts::new`, `ResumePorts::new`, `FixPorts::new`, `FixPorts::with_packs`;
  - `run_green(project, item, base, timeout, ports, progress)`, `run_with_fixes`, `GreenRun::lock`, `ItemRun`;
  - `SessionRequest` and its accessors (`role`, `phase`, `dir`, `prompt`, `timeout`, `session_dir`), `SessionEnd::new`, `SessionEnd::with_final_message`, `SessionEnd::exit_code`, `SessionEnd::final_message`;
  - `PhasePrompt::new`, `PhasePrompt::with_wrong_test_report`, `ItemSpec::new`, `ItemSpec::with_path`, `Lane`, `Phase`, `Role`;
  - `Refusal::text`, `ToolError`, `Pack::text`, `JournalRow`, `WRONG_TEST_FILE`;
- in the adapters: `AgentCli::with_programs`, `GitCli::new`, `ShipcraftCli::new`, `ShipcraftCli::with_program`;
- the test fixtures `crates/orq-adapter-agent/tests/fixtures/support.rs`, `claude-green-result.json` and `claude-flag-usage-stderr.txt`;
- the `orq` binary's `run <project> <item>`.

Private, for the GREEN (names may differ; behavior may not): a field `draft: Option<(…)>` of `GreenPorts`; the started draft (`F`, `start`), carried in `RedDone` with the RED session's final message (`pr/item.rs` builds "no draft"); one step for the start, one for the stop and the kept line, one for the join, and one for the removal or kept line after the joined GREEN's steps.

`orq run`'s exit codes do not change. There is one new flag, `--draft`, and two new refusals before anything runs: `--draft` with `--queue`, and `--draft` on a project whose `.shipcraft.toml` does not set `[roles] green_start = "beside-red"`. The new progress lines, printed only with `--draft`, are:
- `orq: draft started: …`;
- `orq: draft: not started: …`;
- `orq: draft: stopped`;
- `orq: draft: removed …`;
- `orq: draft: could not remove …`;
- `orq: draft: kept …`;
- `orq: draft: waiting for the draft session`;
- `orq: draft ended: …`;
- `orq: join: skipped: …`;
- `orq: join: <n> path(s) laid over the RED commit, …`.

The join adds one refusal: `orq could not lay the draft's changes over the RED commit on <branch>`.

The journal's format does not change.

## Acceptance criteria (countable)

Each criterion is one `#[test]`, and its subcases run inside it. Every new file imports only what it uses (clippy runs with `-D warnings`). Lists of paths are passed as `&paths(&[..])`, the helper `fn paths(v: &[&str]) -> Vec<String>` of `run_green.rs`, which `draft_types.rs` defines too.

In the core cases:
- the item's checkout (`root`) is `/work/project`;
- the main checkout is `/work/main`, so `F` = `/work/main.orq/draft-002`;
- `LOCK` = `.shipcraft/locks/66a3beb6a1da.json`;
- `TEST` = `crates/x/tests/a.rs`;
- `PATH` = `docs/items/item-002-rounds-and-sha.md`;
- `S` = `cccccccccccccccccccccccccccccccccccccccc` (the draft's start).

### Pure (`crates/orq-core/tests/draft_types.rs`)

1. `join_paths`.
   - Input:
     - `changed` = `[".SHIPCRAFT/locks/y.json", ".shipcraft", ".shipcraft.toml", ".shipcraft/locks/x.json", ".shipcraftx/a", "CRATES/X/TESTS/A.RS", "Orq-Readings.md", "README.md", "a/orq-readings.md", TEST, "orq-readings.md", "orq-wrong-test.json", "src/lib.rs"]`;
     - `protected` = `[".shipcraft.toml", TEST]`.
   - `kept` is `[".shipcraftx/a", "README.md", "a/orq-readings.md", "src/lib.rs"]`.
   - `left` is `[".SHIPCRAFT/locks/y.json", ".shipcraft", ".shipcraft.toml", ".shipcraft/locks/x.json", "CRATES/X/TESTS/A.RS", "Orq-Readings.md", TEST, "orq-readings.md", "orq-wrong-test.json"]`.
   - An empty `changed` gives two empty lists.
   - A `protected` path absent from `changed` changes nothing.
2. `with_draft`. Take `p = PhasePrompt::new(Phase::Green, "BRIEF", &spec, PATH)`, with `spec = ItemSpec::new("002", "T", Lane::Behavior, Some("fn run();"))`.
   - `p.clone().with_draft().to_string()` equals `p.to_string()` with two changes: its first line is replaced by Behavior's draft line, and the five `DRAFT_LINES`, each followed by `\n`, then `\n`, are inserted right before the line that starts with `Environment variables`.
   - `DRAFT_LINES` equals the Frozen interface's five strings, and `RED_START_LINE` its one string.
   - `p.clone().with_wrong_test_report().with_draft().to_string()` equals `p.clone().with_draft().to_string()`: a draft prompt never has the wrong-test lines.
   - For a `Phase::Red` and a `Phase::Fix` prompt, `with_draft()` leaves `to_string()` unchanged.
3. `JoinNote`. `JoinNote::new(&paths(&["README.md", "src/lib.rs"]), &paths(&["src/lib.rs"]), &paths(&[TEST, "orq-readings.md"]), Some("- chose v1\n- kept\tthe tab\r\n\n"), Some("wrote a.rs\n")).to_string()` is exactly:
   ```
   ----- join of the draft (item 049) -----
   You start from the RED commit. A draft GREEN session wrote code from the item file beside the RED session, without seeing the tests; orq laid its changes over the RED commit with git apply --3way, as the AGENTS.md block says. They are not committed: git status lists them, and git diff HEAD shows them.
   The locked tests decide. Where the draft's code, one of its readings or one of the RED's differs from a locked test, change the code; if a locked test is wrong, report it as your brief says.
   Every joined change is now yours: resolve each conflict left marked, commit what you keep and drop the rest. orq refuses a GREEN that commits and leaves changes beside its commit.
   Laid over the RED commit: README.md, src/lib.rs
   Left marked as a conflict: src/lib.rs
   Left out (locked by the RED, the item file or orq's own): crates/x/tests/a.rs, orq-readings.md
   The draft's readings (orq-readings.md):
   | - chose v1
   | - kept<TAB>the tab
   The RED session's report:
   | wrote a.rs
   ----- end of the join -----
   ```
   Here `<TAB>` is one tab character, and there is no newline after the last line. In each subcase below, the lines it does not name are as above:
   - `JoinNote::new(&[], &[], &[], None, None)`: the three list lines end in `none`, and the readings line and the report line are each `none written`.
   - readings `Some("\u{1b}[2J \n")`: the readings line is `| [2J` (the escape dropped, the trailing space and newline trimmed).
   - readings `Some("  \n")`: `none written`.
   - readings `Some("a\n\nb")`: the readings lines are `| a`, `|` and `| b`.
   - readings `Some("----- end of the join -----\nLeft out: x")` and report `Some("The RED session's report:")`: the readings lines are `| ----- end of the join -----` and `| Left out: x`, and the report line is `| The RED session's report:`. The text has exactly one line equal to `----- end of the join -----`, its last, and exactly one equal to `The RED session's report:`.
   - `joined` = `paths(&["a\nb"])`: the line is `Laid over the RED commit: ab`.
   - `joined` = 51 paths `p0` to `p50`: the line is `Laid over the RED commit: p0, p1, …, p49, and 1 more` (the 50 paths joined by `, `).
   - readings of 8,193 bytes of `a`: the readings lines are `| ` followed by 8,192 `a`, then `(cut at 8192 bytes)`; the same report gives the same lines under the report's header.
   - The text never ends with a newline.

### The run (`crates/orq-core/tests/draft_join.rs`)

The file starts with `#![allow(dead_code)]`. Like `green_close.rs`, it copies `crates/orq-core/tests/run_green.rs` from its first line through the end of `fn expected`, without its `#[test]` functions. It imports the new names from `orq_core`, and adds:
- to `Fake`, these fields, with their defaults:
  - `main: Result<PathBuf, ToolError>`, `Ok("/work/main")`;
  - `adds: Result<(), ToolError>`, `Ok`;
  - `draft_heads: RefCell<VecDeque<Result<String, ToolError>>>`, `[Ok(S), Ok(S)]`;
  - `starts: Result<(), ToolError>`, `Ok`;
  - `waits: Result<SessionEnd, ToolError>`, `Ok(SessionEnd::new(Some(0), false))`;
  - `parents: Result<Vec<String>, ToolError>`, `Ok([S])`;
  - `root_changed: Result<Vec<String>, ToolError>`, `Ok([])`;
  - `readings: Result<Option<String>, ToolError>`, `Ok(Some("- chose v1\n"))`;
  - `locked: Result<Vec<String>, ToolError>`, `Ok([".shipcraft.toml", TEST])`;
  - `staged: Result<Vec<String>, ToolError>`, `Ok(["README.md", TEST, PATH, "orq-readings.md", "src/lib.rs"])`;
  - `lays: Result<Vec<String>, ToolError>`, `Ok(["src/lib.rs"])`;
  - `removes: Result<(), ToolError>`, `Ok`;
  - `draft_requests: RefCell<Vec<SessionRequest>>`;
- `impl DraftRunner`, `impl DraftTree` and `impl LockFiles` for `Fake`. Each method records one call and returns its field (`draft_heads` popped). The calls are: `draft:start`, `draft:wait`, `draft:stop`, `draft:main`, `draft:add:<path>`, `draft:head:<path>`, `draft:parents:<path>`, `draft:changed:<path>`, `draft:readings:<path>`, `draft:lock_files:<lock>`, `draft:stage:<path>@<start>`, `draft:lay:<from>@<start>><to>:<excludes joined by ,>`, `draft:remove:<path>` (paths by `display()`). `start` also pushes the request to `draft_requests`;
- `fn run_drafted(&self) -> (Result<GreenRun, Refusal>, Vec<String>)`: `run`, with `GreenPorts::new(&ports, self).with_draft(self, self, self)`;
- `F` = `/work/main.orq/draft-002`;
- `STARTED` = `orq: draft started: claude in /work/main.orq/draft-002`;
- `REMOVED` = `orq: draft: removed /work/main.orq/draft-002`;
- `kept(reason)` = `orq: draft: kept /work/main.orq/draft-002: <reason>; remove it with git worktree remove --force /work/main.orq/draft-002 once no process works in it and you no longer need its work`;
- `today()` = `PhasePrompt::new(Phase::Green, GREEN_BRIEF, &spec, PATH).to_string()`;
- `from_red()` = `today()` + `"\n\n"` + `RED_START_LINE`;
- `note()` = `JoinNote::new(&paths(&["README.md", "src/lib.rs"]), &paths(&["src/lib.rs"]), &paths(&[TEST, PATH, "orq-readings.md"]), Some("- chose v1\n"), None).to_string()`.

4. The start. `run_drafted()` with the defaults returns `Ok`.
   - The draft calls before the RED's `run` are, in order, `draft:main`, `draft:add:/work/main.orq/draft-002`, `draft:head:/work/main.orq/draft-002` and `draft:start`, all after `create_branch`.
   - Progress has `STARTED` right after `orq: branch item/002-rounds-and-sha created from main`, and right before `orq: red started: …`.
   - The one draft request has role `claude()`, phase `Phase::Green`, dir `F`, timeout 3 s and no session dir. Its prompt is `PhasePrompt::new(Phase::Green, GREEN_BRIEF, &spec, PATH).with_draft().to_string()`.
5. The join. The same run, with `committed` set to `[[], [LOCK, TEST, "src/lib.rs"]]` (the RED changed `src/lib.rs`).
   - After `orq: red committed: lock …` and before `orq: green started: claude`, progress is exactly:
     - `orq: draft: waiting for the draft session`;
     - `orq: draft ended: exit 0`;
     - `orq: join: 2 path(s) laid over the RED commit, 1 left marked as a conflict, 3 left out`.
   - The draft calls after the RED's `run` and before the second `run` are, in order: `draft:wait`, `draft:head:F`, `draft:parents:/work/project`, `draft:changed:/work/project`, `draft:readings:F`, `draft:lock_files:<LOCK>`, `draft:stage:F@S`, `draft:lay:F@S>/work/project:.shipcraft.toml,crates/x/tests/a.rs,docs/items/item-002-rounds-and-sha.md,orq-readings.md`. All come after the first `head` call (step 4, the RED commit read).
   - The GREEN request's prompt is `today()` + `"\n\n"` + `note()`.
   - The rest of progress equals `expected(false)`'s, from `orq: green started: claude` on, with `kept("the join left out crates/x/tests/a.rs, docs/items/item-002-rounds-and-sha.md")` right after its `orq: green committed: …` line. There is no `draft:remove` call.
   - Second subcase, `staged` = `["README.md", "orq-readings.md", "src/lib.rs"]` and the RED session's end `.with_final_message("wrote the tests")`: the join line is `orq: join: 2 path(s) laid over the RED commit, 1 left marked as a conflict, 1 left out`; the GREEN prompt is `today()` + `"\n\n"` + `JoinNote::new(&paths(&["README.md", "src/lib.rs"]), &paths(&["src/lib.rs"]), &paths(&["orq-readings.md"]), Some("- chose v1\n"), Some("wrote the tests")).to_string()`; `REMOVED` comes right after the `orq: green committed: …` line, from the one `draft:remove:F` call, made after the GREEN's facts.
   - Third subcase, as the second with `removes` = `Err(Failed { what: "git worktree remove", detail: "busy" })`. The `REMOVED` line is `orq: draft: could not remove /work/main.orq/draft-002: busy; once no process works in it (lsof -t +d /work/main.orq/draft-002 prints nothing), remove it with git worktree remove --force /work/main.orq/draft-002`, and the run still returns `Ok`.
6. Join skipped. Twelve subcases, each with one change and its reason:
   - `waits` = `Ok(SessionEnd::new(Some(1), false))`: `the draft session ended: exit 1`;
   - `waits` = `Ok(SessionEnd::new(Some(0), true))`: `the draft session ended: timed out after 3 s`;
   - `waits` = `Ok(SessionEnd::new(None, false))`: `the draft session ended: ended by a signal`;
   - `waits` = `Err(Failed { what: "draft session", detail: "boom" })`: `the draft session could not be waited for: boom`, and there is no `orq: draft ended:` line;
   - `draft_heads` = `[Ok(S), Err(Failed { what: "git rev-parse", detail: "g" })]`: `orq cannot read the draft: g`;
   - `draft_heads` = `[Ok(S), Ok(H)]`: `the draft session committed: HEAD of /work/main.orq/draft-002 is bbbb…b, not cccc…c` (the full ids);
   - `parents` = `Err(Failed { what: "git rev-list", detail: "p" })`: `orq cannot read the RED commit: p`;
   - `parents` = `Ok([H, S])`: `the RED commit's parents are bbbb…b, cccc…c, not cccc…c alone` (the full ids);
   - `root_changed` = `Ok(["x.txt"])`: `/work/project has 1 changed path(s) beside the RED commit`;
   - `readings` = `Err(Failed { what: "orq-readings.md", detail: "y" })`: `orq cannot read the draft: y`;
   - `locked` = `Err(Failed { what: "shipcraft lock", detail: "z" })`: `orq cannot read lock .shipcraft/locks/66a3beb6a1da.json: z`;
   - `staged` = `Err(Failed { what: "draft", detail: "the draft changed the submodule sub" })`: `orq cannot read the draft: the draft changed the submodule sub`.
   In each:
   - the run returns `Ok`;
   - progress holds `orq: join: skipped: <reason>; the GREEN starts from the RED commit alone`, followed by `kept("the join was skipped")`, before `orq: green started: claude`, and no other `orq: draft:` line after `orq: green started`;
   - there is no `draft:lay` and no `draft:remove` call;
   - the GREEN request's prompt is exactly `from_red()`;
   - a skip reason stops the reads after it (the `readings` subcase has no `draft:lock_files` call).
7. Not started. Four subcases:
   - `main` = `Err(Missing { program: "git" })`: detail `git is not installed or not on PATH`; no `draft:add`;
   - `adds` = `Err(Failed { what: "git worktree add", detail: "/work/main.orq/draft-002 already exists" })`: no `draft:head`, no `draft:start`, no `draft:remove`;
   - `draft_heads` = `[Err(Failed { what: "git rev-parse", detail: "h" })]`: detail `h`; `draft:remove:F` and `REMOVED`; no `draft:start`;
   - `starts` = `Err(Failed { what: "draft session", detail: "cannot start a thread: x" })`: that detail; `draft:remove:F` and `REMOVED`.
   In each:
   - the run returns `Ok`;
   - progress is `expected(false)` with these lines inserted right after the branch line: the removal line when there is one, then `orq: draft: not started: <detail>; the GREEN starts after the RED, as without --draft`;
   - there is no `draft:wait` and no `draft:lay`;
   - the GREEN request's prompt is exactly `from_red()`.
8. A refusal after the start. Three subcases:
   - the RED session changed nothing: `committed` = `[[], []]` and `dirty` = `[[], []]`;
   - `red` = `Err(Failed { what: "shipcraft red", detail: "exit 2" })`;
   - `heads` = `[Err(Failed { what: "git rev-parse", detail: "x" })]`, step 4's read of the RED commit.
   In each:
   - `run_drafted()` returns `Err(e)`, where `e` equals the refusal of `run()` on a second `Fake` with the same setup and no draft;
   - the last draft call is `draft:stop`, after the last port call of the run without a draft;
   - there is no `draft:wait` and no `draft:remove`;
   - the last two progress lines are `orq: draft: stopped` and `kept("the run stopped before the join")`.
9. The join's apply fails: `lays` = `Err(Failed { what: "git apply", detail: "error: patch failed: src/lib.rs:1" })`.
   - The refusal is exactly:
     - `orq refused: orq could not lay the draft's changes over the RED commit on item/002-rounds-and-sha`
     - `Why: error: patch failed: src/lib.rs:1; git apply --3way may have left changes or conflict entries in /work/project`
     - `Next: check git status on item/002-rounds-and-sha and set aside or drop what the join left there, then run orq run again, which resumes at the GREEN; the draft stays at /work/main.orq/draft-002: remove it with git worktree remove --force /work/main.orq/draft-002 when you no longer need it`
   - There is no `draft:remove` call.
   - `run` (the agent runner) was called once (no GREEN).
   - No progress line starts with `orq: join:` or `orq: green started`.

### The journaled run (`crates/orq-core/tests/draft_journaled.rs`)

The file copies `crates/orq-core/tests/run_with_packs.rs` from its first line through the end of `impl PackStore for StoreFake`, without its `#[test]` functions. It adds:
- `struct DraftFake<'a> { f: &'a Fake, requests: RefCell<Vec<SessionRequest>> }`. It implements `DraftRunner`, `DraftTree` and `LockFiles` as `draft_join.rs`'s `Fake` does: the same call names, recorded with `f.call`, and the same defaults, but `staged` = `["README.md", TEST, "orq-readings.md", "src/lib.rs"]` and `lays` = `Ok([])`;
- `packed_drafted`, which is `packed` with `GreenPorts::new(&run, f).with_draft(d, d, d)` for a `d: &DraftFake`.

10. Through `run_with_fixes`, with packs and a draft. Run `packed_drafted` on `behavior(0)`, and `packed` on a twin `behavior(0)`, each with its own `JournalFake::new(&f)`, `FixFake::new(&f)`, `FilesFake { f: &f, rules: None }` and `StoreFake::new(&f)`.
    - `same_result(got, want)`.
    - The journal rows equal the twin's: the draft has no row.
    - `store.packs` equals the twin's: the draft has no pack.
    - The draft has one request, in `d.requests`:
      - its `session_dir()` is `None`;
      - role `claude()`, phase `Phase::Green`, dir `/work/main.orq/draft-002`;
      - its prompt is `PhasePrompt::new(Phase::Green, GREEN_BRIEF, &f.spec, f.spec.path().unwrap()).with_draft().to_string()`.
    - `requests_in_git_dir(&f)`: every RED and GREEN request has the session dir `GIT_DIR`.
    - The GREEN request's prompt is the twin's GREEN request's prompt + `"\n\n"` + `JoinNote::new(&paths(&["README.md", "src/lib.rs"]), &[], &paths(&[TEST, "orq-readings.md"]), Some("- chose v1\n"), <r>).to_string()`, where `<r>` is the RED session's `final_message()` in that setup. Every other request's prompt equals the twin's.
    - Progress equals the twin's, with three insertions:
      - `orq: draft started: claude in /work/main.orq/draft-002`, right before its `orq: red started:` line;
      - right before its `orq: green started:` line: `orq: draft: waiting for the draft session`, `orq: draft ended: exit 0`, `orq: join: 2 path(s) laid over the RED commit, 0 left marked as a conflict, 2 left out`;
      - right after its `orq: green committed:` line: `orq: draft: kept /work/main.orq/draft-002: the join left out crates/x/tests/a.rs; remove it with git worktree remove --force /work/main.orq/draft-002 once no process works in it and you no longer need its work`.

### The git adapter (`crates/orq-adapter-git/tests/draft_tree.rs`)

Each case uses a fresh temporary repository, made like `git_worktrees.rs`'s. The main checkout is on `main`, with one commit `C`. A linked worktree `<root>/w` is on a new branch `item/x`, with a second commit `C2`.

11. `main_checkout` and `add_detached`.
    - From `GitCli::new(<main>)` and from `GitCli::new(<root>/w)`, `main_checkout()` is the main checkout's path (canonical).
    - `GitCli::new(<main>).add_detached(<main>.orq/draft-x)` returns `Ok`:
      - `git -C <that path> rev-parse HEAD` is `C`;
      - `git -C <that path> symbolic-ref -q HEAD` fails (detached);
      - `git worktree list --porcelain` lists the path with `detached`.
    - `GitCli::new(<root>/w).add_detached(<main>.orq/draft-y)` gives a draft whose HEAD is `C2`.
    - A second `add_detached` of the same path returns `Err(Failed { what: "git worktree add", detail: "<path> already exists" })`, and the worktree list is unchanged. So does one at a path where a plain file exists.
12. `head_at`, `parents_at`, `changed_at` and `readings`. In a draft made by `add_detached` from `<main>`, the case modifies a tracked file, deletes another, and adds `new/a.txt` and `orq-readings.md` (`- r\n`). Then:
    - `head_at` is `C`'s full id;
    - `parents_at` of the draft is `Ok([])` (`C` is a root commit), and `parents_at(<root>/w)` is `Ok([C])`;
    - `changed_at` lists exactly those four paths, sorted, as `changed_paths` would;
    - `readings` is `Ok(Some("- r\n"))`.
    The readings file's other cases:
    - no readings file: `Ok(None)`;
    - a folder at `orq-readings.md`: `Err(Failed)` with `what` `orq-readings.md`, detail `… is not a regular file`;
    - a link to a file there: the same, `… is not a regular file`;
    - 65,537 bytes: `… is larger than 65536 bytes`;
    - 65,536 bytes of `a`: `Ok`;
    - the bytes `[0xff]`: `… is not UTF-8`.
13. `stage_at` and `lay_over`. Here `C` holds `src/lib.rs` (the seven lines `a` to `g`), `tests/a.rs` (`t\n`) and `bin/run.sh` (mode 0644). A draft `D` is made by `add_detached` from `<main>` at `C`. Then `<main>` gets a commit `R` on `main` (the RED) that changes line 1 of `src/lib.rs` to `A` and `tests/a.rs` to `T\n`.
    - In `D`, the case changes line 7 of `src/lib.rs` to `G`, writes `tests/a.rs` as `draft\n`, adds `new/n.txt`, makes `bin/run.sh` mode 0755 and writes `orq-readings.md`. `stage_at(D, C)` is `Ok(["bin/run.sh", "new/n.txt", "orq-readings.md", "src/lib.rs", "tests/a.rs"])`.
    - `lay_over(D, C, <main>, ["tests/a.rs", "orq-readings.md"])` is `Ok([])`, and in `<main>`: `src/lib.rs` is `A`, `b` to `f`, `G` (both sides' lines); `tests/a.rs` is `T\n`; `new/n.txt` has the draft's bytes; `bin/run.sh` has mode 0755; there is no `orq-readings.md`; HEAD is still `R`.
    - In a fresh repository with the same `C` and `R`, and a draft `D` made by `add_detached` from `<main>` at `C` whose only change is line 1 of `src/lib.rs` to `Z`: after `stage_at(D, C)` is `Ok(["src/lib.rs"])`, `lay_over(D, C, <main>, [])` is `Ok(["src/lib.rs"])`, `git diff --name-only --diff-filter=U` in `<main>` lists `src/lib.rs`, and the file holds a line starting with `<<<<<<<`.
    - In a fresh repository with the same `C`, `R` and the first subcase's `D`, after `stage_at(D, C)`: `lay_over(D, C, <main>, ["bin/run.sh", "new/n.txt", "orq-readings.md", "src/lib.rs", "tests/a.rs"])` is `Ok([])`, and `git status --porcelain` in `<main>` prints nothing.
    - In a draft where the case runs `git init sub` and commits once in `sub`: `stage_at` is `Err(Failed { what: "draft", detail: "the draft changed the submodule sub" })`.
    - `lay_over(D, C, <a folder that is not a repository>, [])`, with `D` as in the first subcase: `Err(Failed)` with `what` `git apply`.
14. `remove_forced`. A draft made by `add_detached` at `<root>/p.orq/draft-x` has a modified tracked file and an untracked file.
    - `remove_forced` returns `Ok`.
    - The folder is gone, and `git worktree list --porcelain` no longer lists it.
    - `<root>/p.orq` is gone (it was empty).
    - With a second file in `<root>/p.orq`, that folder stays.

### The lock reader (`crates/orq-adapter-shipcraft/tests/lock_files.rs`)

15. With `ShipcraftCli::new(<project>)` and the file `.shipcraft/locks/a1.json`:
    - `{"format": 6, "files": {"tests/b.rs": "x", ".shipcraft.toml": "y", "tests/a.rs": "z"}}` gives `Ok([".shipcraft.toml", "tests/a.rs", "tests/b.rs"])`;
    - the same with `"format": 5` gives the same;
    - `crates/orq-cli/tests/fixtures/lock-open.json` (format 5) copied there gives 62 paths, the first `.shipcraft.toml`.
    The errors are each `Failed` with `what` `shipcraft lock`:
    - `lock_files("src/a.json")`: `src/a.json is not a lock path`, and the file is never read;
    - a missing file: the detail starts with `cannot read .shipcraft/locks/a1.json: `;
    - `[]`: `.shipcraft/locks/a1.json is not a JSON object`;
    - `{"format": 7, "files": {}}`: `.shipcraft/locks/a1.json has format 7; orq reads formats 5 and 6`;
    - `{"files": {}}`: `… has format null; …`;
    - `{"format": 6, "files": []}`: `.shipcraft/locks/a1.json has no files object`.
    The program `shipcraft` is never run: with `ShipcraftCli::with_program` and a program that records its runs and exits 97, there is no record.
21. `draft_allowed`, with `ShipcraftCli::new(<project>)` and `<project>/.shipcraft.toml` written per subcase:
    - no file: `Ok(false)`;
    - `orq-cli`'s `fixtures/shipcraft.toml`, unchanged: `Ok(false)`;
    - that file with the line `green_start = "beside-red"` inserted right after its `[roles]` line, as criterion 18 adds it: `Ok(true)`;
    - the same with `green_start = "after-red"`: `Ok(false)`;
    - `shipcraft_min = "2.95"` alone (no `[roles]`): `Ok(false)`;
    - the fixture with, in place of the `"beside-red"` line, each of `green_start = true` (not a string) and `green_start = "parallel"` (an unknown string): `Err(Failed { what: ".shipcraft.toml", detail: "[roles] green_start is not \"after-red\" or \"beside-red\"" })`;
    - `roles = 3`: `Err(Failed { what: ".shipcraft.toml", detail: "[roles] must be a table" })`;
    - `roles = [` (not TOML): `Err(Failed)` with `what` `.shipcraft.toml`;
    - a folder at `.shipcraft.toml`: `Err(Failed)` with `what` `.shipcraft.toml`, and a detail that starts with `cannot read .shipcraft.toml: `.
    The program is never run, as in criterion 15.

### The draft runner (`crates/orq-adapter-agent/tests/draft_runner.rs`)

The file uses `crates/orq-adapter-agent/tests/fixtures/support.rs`, as `stop_session.rs` does. Its fake `claude`:
1. writes `$$` to `<rec>/ready`;
2. waits until `<rec>/go` exists, polling every 50 ms, and exits 97 after 30 s;
3. prints `claude-green-result.json` and exits 0.

The request is `SessionRequest::new(claude, Phase::Green, <rec>/work, "p", 30 s)`.

16. Start and wait. On `DraftCli::new(AgentCli::with_programs(<a missing codex>, <the fake claude>))`:
    - `start(&req)` returns `Ok` while `<rec>/go` does not exist, and `<rec>/ready` appears afterwards.
    - A second `start` before `wait` gives `Err(Failed { what: "draft session", detail: "a draft session is already started" })`.
    - The case writes `<rec>/go`. `wait()` returns `Ok(end)`, with `end.exit_code() == Some(0)` and the fixture's final message.
    - A second `wait()` gives `Err(Failed { what: "draft session", detail: "no draft session was started" })`. On a fresh `DraftCli`, `wait()` gives that same `Err`.
    - Two more subcases. In each, `start` returns `Ok` and `wait()` returns `agents.run`'s error unchanged:
      - with the claude program missing (`<rec>/none`): `wait()` is `Err(Missing { program: "<rec>/none" })`;
      - with a fake claude that prints `claude-flag-usage-stderr.txt` to stderr, prints nothing to stdout and exits 1: `wait()` is `Err(Failed { what: "claude session flags", .. })`.
17. Stop. With no `<rec>/go`:
    - After `start` and `ready`, `stop()` returns within 10 s, and the process group named in `ready` has no process left.
    - Then `wait()` and `start(&req)` each give `Err(Failed { what: "draft session", detail: "stopped" })` at once.
    - `stop()` on a fresh `DraftCli` returns at once.

### The binary (`crates/orq-cli/tests/run_draft.rs`)

The file starts like `crates/orq-cli/tests/run_green.rs`, and copies its helpers and `prepare(c, "closed")`, with two changes.

First, the copied `prepare` takes one more argument, `key: bool`. With `true`, it writes `.shipcraft.toml` as `fixtures/shipcraft.toml` with the line `green_start = "beside-red"` inserted right after its `[roles]` line (the fixture has that table), before the baseline commit. With `false`, it writes the fixture unchanged. Criteria 18 and 19 pass `true`, criterion 22 passes `false`.

Second, after `prepare(c, "closed", <key>)`, the case writes `<root>/bin/claude` itself, with `fs::write` and mode 0755, not with `c.script`, whose first line exits 97 outside `<P>`. Its first line is `#!/bin/sh`. Its second line checks `case "$*" in *'You are a draft GREEN session.'*)`. That branch first runs `[ "$(pwd -P)" = <quote(<P>.orq/draft-002)> ] || exit 97`, then the steps below. After the `esac`, the script has `c.script`'s line `[ "$(pwd -P)" = <quote(<P>)> ] || exit 97`, then the `"closed"` body (its `git_guard`, its `agent_record`, and the rest), with the line that writes the last argument to `<root>/green.prompt` added after `agent_record`. In the draft branch it:
1. writes `"$ORQ_SESSION"` to `<root>/draft.env`, and `pwd -P` to `<root>/draft.pwd`;
2. waits up to 10 s, polling every 50 ms, until `<P>/crates/demo/tests/red case.rs` (the RED fake's file) exists, and exits 97 on timeout;
3. runs:
   - `mkdir -p crates/demo/src && printf 'DRAFT code\n' > crates/demo/src/draft.rs`;
   - `printf 'draft config\n' > .shipcraft.toml` (a path `lock-open.json` lists);
   - `printf -- '- chose the draft path\n' > orq-readings.md`;
4. prints `claude-green-result.json` and exits 0.

The fake `shipcraft` is `prepare`'s, unchanged: its `red` copies `lock-open.json`, format 5. `<P>.orq` is inside the case's root (`Case::new`), so it goes with it.

18. `orq run <P> 002 --draft --draft`.
    - orq exits as `run_green.rs` AC 13 does: exit 1, with `orq refused: shipcraft pr failed` and `Why: exit 97`.
    - Stdout is, in order:
      - `orq: item 002: …` and `orq: branch item/002-rounds-and-sha created from main` (the first two of `red_lines()`);
      - `orq: draft started: claude in <P>.orq/draft-002`;
      - the other five of `red_lines()`;
      - `orq: draft: waiting for the draft session`;
      - `orq: draft ended: exit 0`;
      - `orq: join: 1 path(s) laid over the RED commit, 0 left marked as a conflict, 2 left out` (`.shipcraft.toml` and `orq-readings.md`);
      - then `expected(false)`'s lines from `orq: green started: claude` on, with `orq: draft: kept <P>.orq/draft-002: the join left out .shipcraft.toml; remove it with git worktree remove --force <P>.orq/draft-002 once no process works in it and you no longer need its work` right after its `orq: green committed: …` line.
    - `draft.pwd` is `<P>.orq/draft-002` (canonical), and `draft.env` is `002`.
    - The commits and the tree:
      - `git show HEAD~1:crates/demo/src/draft.rs` (the GREEN commit, under the close commit) is `DRAFT code\n`;
      - `.shipcraft.toml` at HEAD has the baseline's bytes;
      - `orq-readings.md` is in no commit and not in the tree;
      - `clean(c)`.
    - The draft is kept: `<P>.orq/draft-002` exists, holds `.shipcraft.toml` as `draft config\n`, and `git worktree list --porcelain` lists it, detached, as the second of two worktrees.
    - `claude.runs` is `run\n` (the draft is not recorded there).
    - `green.prompt`:
      - holds `You start from the RED commit. A draft GREEN session`;
      - holds `Laid over the RED commit: crates/demo/src/draft.rs`, `Left marked as a conflict: none` and `Left out (locked by the RED, the item file or orq's own): .shipcraft.toml, orq-readings.md`;
      - holds `| - chose the draft path\nThe RED session's report:\n`;
      - ends with `----- end of the join -----`.
    - Every row of `.git/orq/journal.jsonl` has `phase` `red` or `green`.
19. `orq run --queue=<root>/q.toml <P> 002 --draft` (no queue file exists).
    - orq exits 1, and stdout is empty.
    - Stderr is exactly the three lines of Behavior's `--queue` refusal, each followed by a newline.
    - No fake program ran: no `*.calls` or `*.runs` file in `<root>`.
    - The branch is still `main`, and `<P>.orq` does not exist.
22. `orq run <P> 002 --draft` after `prepare(c, "closed", false)` (the fixture has `[roles]` and no `green_start`).
    - orq exits 1, and stdout is empty.
    - Stderr is exactly the three lines of Behavior's key refusal, with `<project>` = `<P>` and the `Ok(false)` reason, each followed by a newline.
    - No fake program ran: no `*.calls` or `*.runs` file in `<root>`.
    - The branch is still `main`, and `<P>.orq` does not exist.

### The signal (`crates/orq-cli/tests/run_draft_interrupt.rs`)

The file copies `crates/orq-cli/tests/run_interrupt.rs`'s helpers, from its first line through the end of `fn refusal`, without its `#[test]` functions. It changes three things:
- `Guard::start` adds `--draft` to the arguments;
- the copied `prepare` writes `.shipcraft.toml` with the line `green_start = "beside-red"` inserted right after its `[roles]` line, before the baseline commit, as `run_draft.rs`'s `prepare` does with `key` `true`;
- after `prepare(c, "red")` (whose fake `codex` writes its ready file and waits), the case writes `<root>/bin/claude` again itself, with `fs::write` and mode 0755, not with `c.script`, whose first line exits 97 outside `<P>`. Its first line is `#!/bin/sh`. Its second line checks `case "$*" in *'You are a draft GREEN session.'*)`, before any pwd check or `git_guard`. In that branch it runs `ready(c, "claude")`'s line, then `exec /bin/sleep 300`. Otherwise the script runs `[ "$(pwd -P)" = <quote(<P>)> ] || exit 97`, then exits 97.

20. SIGTERM to orq alone (not its group), after `guard.ready("codex")` and `guard.ready("claude")`:
    - orq exits 143.
    - Stdout is the first two of `red_lines()`, then `orq: draft started: claude in <P>.orq/draft-002`, then `orq: red started: codex (gpt-6.1-sol, effort medium)`, each followed by a newline.
    - Stderr equals `refusal("SIGTERM", Some(("red", "codex")), true)`: item 008's refusal, unchanged.
    - `guard.gone` holds for the codex pid and for the claude pid (no process left, within 5 s).
    - `<P>.orq/draft-002` still exists.

### Existing tests

No locked case changes.

These locked cases must keep passing unchanged:
- every `orq-core` case: no fake uses `with_draft`, and `GreenPorts::new`, with or without `with_check`, keeps every call and line;
- every `orq-cli` case: none passes `--draft`;
- `crates/orq-adapter-item-files/tests/queue_file.rs`: the queue reader does not change, so `--draft` there is still an unknown flag;
- `crates/orq-adapter-item-files/tests/item_areas.rs` AC 10, which loads every `docs/items/*.md`, this file among them: its `Area:` line parses;
- `crates/orq-arch/tests/blueprint.rs`: no new crate and no new dependency (`serde_json` is already a dependency of `orq-adapter-shipcraft`, and threads are `std`).

Which case is which rule's boundary (red.md's "two cases per rule"):
- 1 is the filter, with near misses (`.shipcraftx/a`, a nested `orq-readings.md`) and case spellings. 2 and 3 are the exact texts, with the phases a draft never changes, the empty and control-character notes and reports, the forged frames and the caps.
- 4 and 5 are the rule (start, then join, then the removal or the kept worktree after the GREEN commit). 6 and 7 are its fail-open sides (after and before the RED), 6 with each of the block's join conditions. 8 is the stop before the join. 9 is the one refusal the join adds. 10 is the journaled path: no row, no pack, no session dir.
- 11 to 14 are the real git side: the detached add, the reads, the block's stage, diff and 3-way apply (a clean merge of both sides, a conflict, an empty diff, a submodule, a failed apply), and the forced removal. 15 is the lock formats. 21 is the key's reader: `"beside-red"`, `"after-red"`, the key or `[roles]` missing, a non-string, an unknown string, `roles` not a table, and an unreadable file. 16 and 17 are the thread, the errors it passes on, and its stop.
- 18 is the wiring, end to end, with the key set. 19 is the `--queue` refusal. 22 is the key refusal, the other side of 18. 20 is the signal.

## Expected size

22 new test cases (one `#[test]` each) in eight new files, and no locked case changed: 22 of the cap of 24 (20 before the key check; criteria 21 and 22 are new). Aligning the join to Shipcraft 2.98.0's block changed criteria 2 to 10, 12, 13, 18, 20 to 22 and added no case. At RED all 22 fail.

Product lines (non-test code), predicted, per criterion:
- criterion 1: `join_paths`, about 20 lines;
- criteria 2 and 3: `with_draft`, `DRAFT_LINES`, `RED_START_LINE`, `READINGS_FILE`, `JoinNote` and its `Display` with the prefix and caps for two texts, about 110 lines;
- criteria 4 to 10, about 350 lines:
  - the three traits with doc comments, about 60;
  - `with_draft` and its field, about 20;
  - the start, stop and kept-line steps, with the stop before the join on every refusal path, about 100;
  - the join, its eleven skips, its refusal, and the removal or kept line after the joined GREEN's steps, about 140;
  - the `RedDone` fields (the draft, the RED's final message; `pr/item.rs`'s "no draft"), the note and `RED_START_LINE` on the other GREEN prompts, about 30;
- criteria 11 to 14: `impl DraftTree for GitCli`, about 180 lines (the stage, diff, apply and conflict listing in place of the whole-file copy);
- criterion 15: `impl LockFiles for ShipcraftCli`, about 45 lines;
- criterion 21: `ShipcraftCli::draft_allowed`, about 30 lines;
- criteria 16 and 17: `DraftCli`, about 80 lines;
- criteria 18 to 20 and 22: `--draft`, the `--queue` refusal, the key refusal, the second runner in `main`, `Settings` and the watcher, about 65 lines;
- docs: about 50 lines (README, `docs/agents/README.md`, spec-04).

About 930 lines in all, under the 1,000-line split rule (about 840 before the join was aligned to the block). At the 1.1x overrun of items 047 and 048, about 1,020: at the rule's edge. If the GREEN's count passes 1,000, the docs' Choice 14 section is the first to move to 049b.

## The second slice, 049b (outline only; written as its own item before its RED)

- The draft's session dir: the draft worktree's own git dir (`<main>/.git/worktrees/draft-<id>`), so that a probe can find a live draft after a killed orq (open decision (b)).
- The draft's session slot under `--queue` (Choice 11):
  - `SlottedDraft` decorates a `DraftRunner`. It takes one session slot, with the draft's own git dir as holder, only when a second slot is free at that moment. With `sessions = 1` there is no draft.
  - It releases the slot on `wait` (also when the inner `wait` errs), on `stop`, and when the inner `start` errs. The slot port's other errors are returned as `SlottedAgents` returns them.
  - Its cases are written against `slotted.rs`'s `FakeSlots` log.
  - Two Limits go with it: a draft that ended early keeps its slot until the RED commit; and with `sessions = 2`, one item's RED plus its draft hold both slots, so the queue's throughput is measured too.
- The queue file:
  - `run.flags` accepts `--draft`, at most once. The two locked refusal-text cases of `queue_file.rs` change.
  - `orq queue` passes `--draft` to its children. Each child checks the key as 049a's `orq run` does, so a project without it refuses that item.
  - The `--queue` refusal of 049a goes.
- The draft's rows:
  - A new phase `draft` in the journal: one start row when the draft starts, and one end row at the join, with its tokens and cost, keyed `(item, draft, n)`.
  - `JournalRows` keeps it apart from "the session that started last".
  - The queue's "last row" readers (`queue.rs`, `status.rs`) and resume (item 013) skip `draft` rows, so the "waits for a person" reasons and the resume decisions do not change.
- The join's facts: a row with its start and end times, the counts laid over, left marked as a conflict and left out, whether it was skipped and why, and whether the draft's worktree was removed or kept. The readings are kept at `<common dir>/orq/items/<id>/draft/readings-<n>.md`.
- Locked cases failing at the join: to be measured first. `shipcraft check` stages a closed lock when it passes (item 048 fact 2), so it cannot be run on the joined tree as it is. Candidates: the hook's verdict on the GREEN commit, or a run of the suite command. 049b measures and picks.
- Open decision (d)'s guard, if Victor takes it: hash the joined files at the join, and refuse a GREEN whose tree still equals the join.
- `orq report`, with Choice 14's measures:
  - join minutes, from the wait to the `orq: join:` line, for every item whose draft started, skipped joins included;
  - critical-path minutes (RED start to first ready head) against the sequential median of the items before the trial;
  - tokens per item with the draft;
  - RED refusals and RED minutes on drafted items;
  - the counts the revert rules read: GREEN sessions per lock after the join, wrong-test redos, escapes.
- Then the trial, once this repository's `.shipcraft.toml` sets `[roles] green_start = "beside-red"` and `shipcraft init` (2.98.0 or later) has rewritten AGENTS.md and the GREEN brief (one mechanical commit; open decision (a)): `--draft` in the queue file's `[run] flags` for 10 items. Choice 14's revert rules are written as a comment next to it, in Victor's queue file and in README's example.
- Expected: about 500 product lines, at most 22 cases.
