# Item 035: the item lock reads the worktree's start commit, the run lock waits out readers, and a slot take keeps item 025's text rule (0.2 Flow)

Area: cli, slots, journal

Status: draft by Claude for the RED, revised after four reviews (contract, testability, interface, failure modes). Victor delegated the delivery of the 0.2 items autonomously. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: three small fixes found by the independent reviews of items 027 and 028 go in one item and one PR (AGENTS.md: "Small fixes from one request go in one PR"). All three are in unreleased code: v0.5.0 holds neither item 027 nor item 028, and the run lock's reader problem shows only once item 028's probe exists. So the RED runs a plain `shipcraft red`, not `red --fix`.
- choice 2 (fix 1): a `--worktree --queue` run whose `<canonical P>.orq/item-<id>` is not a folder records the areas of the item file at the commit item 017 will start the worktree from: the item's branch when it exists, else `main`. A worktree folder that exists keeps item 027's rule (its own file). A run without `--worktree` keeps item 027's rule (the project's file). This amends item 027's choice 5, its Behavior "The command line" (the `dir` and `areas` bullets) and its Limits bullet on a `<P>` that is not the main checkout's top folder. Item 027's file is not edited; this item is the note, and the GREEN adds one sentence to spec-05's "Areas" section (Behavior, "Docs").
- choice 3 (fix 1): when the item's branch is the project's current branch (item 017's row 6), the run goes on there without a worktree, and the sessions read the project's working tree. Then the areas come from the project's file, as today. Item 017 refuses such a run when the working tree has any change (fact 13), so whenever a session runs, that file is the branch's commit.
- choice 4 (fix 1): the rule is a pure core function, `start_areas`, behind two new read-only ports: `BranchFiles` (a file at the tip of a local branch, implemented by `GitCli` with `git cat-file blob`) and `ItemTexts` (an item file's text read by `ItemFiles::load`'s rules, implemented by `ItemFiles`). Every failure records `*` (fail closed), as item 027 does.
- choice 5 (fix 2): `JournalFiles::acquire` tells a reader from a run as item 027's `take` does. On `WouldBlock` it tries a shared lock on the same file: `WouldBlock` again means a run holds it (item 012's held refusal, unchanged); `Ok` means only readers hold it, and it tries again `ITEM_LOCK_POLL` (50 ms) later, at most `ITEM_LOCK_TRIES` (20) tries. Readers at all 20 tries give a `Failed` error, which item 012's "the run lock cannot be taken" refusal shows. No refusal text changes; only a new Why detail appears.
- choice 6 (fix 2): the sleeps go through the core's `Clock`. `JournalFiles::new()` sleeps the thread; a new builder `with_clock` replaces that clock for tests. So `orq-cli/src/main.rs` does not change for fix 2. This closes item 028's open decision (b) and item 030's open decision (f). A run now waits up to 1 s for a reader, so the GREEN rewords one sentence in spec-05 and one in spec-04 (Behavior, "Docs").
- choice 7 (fix 3): `SlotFiles::try_take` (through `judge`) gives item 025's detail `not a slot holder orq wrote; empty it once no orq run holds it` again for any text whose last byte is not `\n`, whatever it parses to. `probe_slot` keeps what item 028's locked `slot_probe.rs` pins; this item pins nothing more about the probe. A text that ends in `\n` follows item 025's rule for both.
- choice 8: additive only. No locked test changes. No new crate, no new dependency, no `Cargo.toml`, `Cargo.lock` or blueprint change. In `orq-cli/src/main.rs` only the private function `item_lock` changes (fix 1).

Open decisions for Victor, raised in the PR:
- (a) the header's `Area:` names `cli, slots, journal`, as the task fixed it, though fix 1 also adds a module to `orq-core` and impls to `orq-adapter-git` and `orq-adapter-item-files` (as item 030's open decision (g)).
- (b) choice 5: a run that meets readers at all 20 tries gets item 012's "the run lock cannot be taken" refusal, whose Next line says "fix what the Why line says". A new three-line refusal (like item 027's "is busy") needs the core's `locked` to tell this `Failed` from the others, which it matches all alike today, by a new `what` value. That is a new contract in item 012's step 3 for a case that needs a reader stuck for 1 s.
- (c) choice 6: the adapter's default clock sleeps the thread, as `AgentCli` and the notify adapter already sleep the thread themselves. No item forbids that; the core's `Clock` port (item 009 choice 15) is used here only so tests can count the sleeps. The alternative, `with_clock(SystemClock)` at each `JournalFiles::new()` in `main.rs`, touches `run`, which item 030 also changes.
- (d) item 028's `gather_project` still plans a fresh item with the main checkout's working-tree `Area:` line. With fix 1, in the cases of facts 1 and 2, item 030's planner can start a fresh item next to a running item whose areas overlap the ones its child then records: spec-05's area exclusion fails open for that one plan, until the next gather reads the child's lock. Before this item the lock was wrong in the same cases, silently. The fix, `gather_project` calling `start_areas` for each fresh item, changes item 028's ports and view, which this item cannot do additively; it is left for a later item (for example the one that closes spec-05's criterion 13) unless Victor wants it here.

The file is `docs/items/item-035-lock-and-probe-fixes.md`, so the branch is `item/035-lock-and-probe-fixes`.

From the reviews of item 027 (the item lock, its choice 5 and Behavior "The command line") and item 028 (the status view, its open decision (b), "the run lock window", and its choice 9 on the shared slot helper). Also from spec-05 (the "Areas" section: areas are frozen when a run starts; the "`orq queue` and `orq status`" section: `orq status` "takes no lock a run waits for"), spec-04 (the `orq status` line, which says the same), ADR-004 (ports and adapters), item 012 (the run lock, its choice 3 and its refusal texts), item 017 (`--worktree`: `W` is made from the item's branch when it exists, else from `main`; row 6), item 023 (the `Area:` line), item 025 (the slot holder line rule), item 027 (`ITEM_LOCK_POLL`, `ITEM_LOCK_TRIES`, the reader rule of `take`) and item 030 (the queue loop, whose children are `orq run --worktree --queue` runs). Items 001 to 029 and 034 are on main at 63da25a, with item 030's file. Item 030's code is being written now and is not merged; this item builds on item 030's Frozen interface exactly as `docs/items/item-030-queue-loop.md` writes it, and its RED runs after item 030 merges.

Today three things are wrong. A fresh `orq run --worktree --queue` records the areas of the main checkout's working tree, while its sessions read the worktree that item 017 makes from another commit. A run that starts while `orq status` reads its run lock is refused, naming whatever pid the lock's old text holds. And a slot take reads a newer orq's text without a final newline as "written by a newer orq", where item 025 said it is "not a slot holder orq wrote".

## Discovery card

- Problem:
  - Item 030's children are fresh `orq run --worktree --queue` runs. Each records its areas from the main checkout's working-tree item file (item 027 choice 5), but item 017 makes `W` from `main` or from the item's existing branch, and the sessions read `W`'s file. When the main checkout is on another branch, or the item's branch already exists, the lock records areas the run never holds (fact 1, fact 2).
  - `orq status` (item 028) takes a shared lock on a non-empty run lock for one read. A run whose `acquire` falls in that read is refused at once with item 012's held refusal, naming the pid of the run that left the text (fact 4). Item 030's loop gathers at every plan, so the window opens often.
  - Item 028's GREEN widened the private `holder_line` that `judge` and `probe_slot` share. A slot text with no final newline whose JSON has `v` above 1 now reads "written by a newer orq" on `try_take` too (fact 6).
- Success signal, with the real binary and fakes:
  - with `main` at `Area: b, cli` and the main checkout on a branch `other` whose commit says `Area: c`, `orq run <P1> 901 --worktree --queue=<Q>` records `"areas":"b,cli"`, the areas of `W`'s file;
  - with the branch `item/901-readme-word` at a commit that says `Area: d` and `main` at `Area: b, cli`, the same run records `"areas":"d"`;
  - with the item file committed on `other` only, the same run records `"areas":"*"` and is refused by item 017;
  - while a test holds a shared lock on `<P1>/.git/orq/run.lock`, `orq run <P1> 901` waits about 1 s and is refused with "the run lock cannot be taken" and a Why line that names the readers, not pid 4242;
  - `SlotFiles::try_take` on `{"v":2,"pid":4242,"session_dir":"/x"}` with no newline says "not a slot holder orq wrote", and `probe_slot` on it still says "written by a newer orq (v 2)".
- Out of this item:
  - `orq queue` itself (item 030);
  - the planner's areas for a fresh item (open decision (d));
  - the slot probe's shared lock meeting a slot take (Limits);
  - restoring an item lock text a refused run rewrote (item 027's open decision (c));
  - item 027's open decisions (a) and (b) and item 028's other open decisions.
- Process:
  - The RED writes seven new test files: `crates/orq-core/tests/start_areas.rs`, `crates/orq-adapter-git/tests/branch_files.rs`, `crates/orq-adapter-item-files/tests/item_texts.rs`, `crates/orq-adapter-journal/tests/run_lock_readers.rs`, `crates/orq-adapter-journal/tests/slot_take_text.rs`, `crates/orq-cli/tests/run_start_areas.rs` and `crates/orq-cli/tests/run_lock_reader.rs`.
  - Stubs: a new module `crates/orq-core/src/lock_areas.rs` with `BranchFiles` and `ItemTexts` in full and `start_areas` as a stub; `crates/orq-core/src/lib.rs` gains `mod lock_areas;` and `pub use lock_areas::*;` right after item 030's `pub use queue_loop::*;`. At the end of `crates/orq-adapter-git/src/lib.rs`, `impl orq_core::BranchFiles for GitCli` as a stub. At the end of `crates/orq-adapter-item-files/src/lib.rs`, `impl orq_core::ItemTexts for ItemFiles` as a stub. At the end of `crates/orq-adapter-journal/src/lib.rs`, an `impl JournalFiles` block with `with_clock` as a stub that returns `self`.
  - The RED changes nothing in `orq-cli/src`, `slots.rs` or `acquire`. Before the GREEN, criterion 12 (a control) passes and every other criterion fails.
  - The RED changes no `Cargo.toml`, `Cargo.lock` or `architecture/blueprint.toml`. It runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings` before `shipcraft red` (AGENTS.md), then commits the tests, the stubs and the lock together as `test: RED for item 035`.
  - The GREEN makes the three spec edits under Behavior, "Docs", and makes one commit.

## Measured for this item

Checked on 2026-12-07 and 2026-12-08 (UTC; facts 12 to 14 on 2026-12-08) on macOS 27.2 with rustc 1.99.1, cargo 1.99.1 and git 2.54.0 (Apple Git-157), in throwaway repositories and in scratch copies of the tracked files at 63da25a (`git archive`) with their own target folders, all deleted afterwards. Nothing ran in the real checkout but reads. No agent, `gh` or `shipcraft` ran; the binary runs used `run_item_lock.rs`'s fakes, copied into a scratch test.

1. The reviewer's case, reproduced. `QueueCase` with `Area: b, cli` committed on `main` after `Lane: mechanical`, then `git switch -c other` in `P1`, the line changed to `Area: c` and committed (a clean main checkout on `other`). `orq run <P1> 901 --worktree --queue=<Q>` with `hold-item-901`: at `start item-901`, `L`'s `areas` was `c`, and `W`'s item file said `Area: b, cli`. After the hold was removed, the run exited 0 with empty stderr; its first stdout line was `orq: worktree <W> created for item/901-readme-word from main` and its last `orq: worktree <W> removed; item/901-readme-word stays`. `P1` was still on `other`. Criterion 7 uses it.
2. An existing item branch, no `W`. `Area: d` committed on `main`, then `git branch item/901-readme-word`, then `Area: b, cli` committed on `main` (the branch is behind `main`, with no commit of its own). The same run: at `start item-901`, `L`'s `areas` was `b,cli` and `W`'s file said `Area: d`. It exited 0 with empty stderr; its first stdout line was `orq: worktree <W> created for item/901-readme-word` (no `from`), and its last the `removed` line. Criterion 8 uses it. A variant whose branch had a commit of its own was refused after the take (`orq refused: item/901-readme-word has commits that orq did not judge`), exit 1, with `areas` `b,cli` and `W` removed; it is not used.
3. Row 6. With the main checkout on `item/901-readme-word` (`Area: b, cli` committed), the same run printed `orq: item/901-readme-word is checked out in <P1>; orq run goes on there, without a worktree` (the canonical `P1`), its session ran in `P1`, `L`'s `areas` was `b,cli`, and it exited 0 with `orq: done: item 901` last.
4. A reader makes a run refuse. `P1/.git/orq/run.lock` written as `{"v":1,"pid":4242,"item":"901","since":"2026-12-06T14:03:07.120Z"}` and a newline, the test holding `try_lock_shared` on a read-only open of it: `orq run <P1> 901` (no `--queue`) exited 1 about 0.5 s after its start, with empty stdout and stderr exactly item 012's held refusal: `orq refused: another orq run holds this checkout (pid 4242, item 901, since 2026-12-06T14:03:07.120Z)`, the `Why` line with the lock's path, and the `Next` line with `kill -INT 4242`. `R/calls-p1/shipcraft.calls` was `status\n` (the dry run ran once, before the lock), and `P1/.git/orq/journal.jsonl` did not exist. The path in the refusal was the canonical `<P1>/.git/orq/run.lock`.
5. The same in the adapter. With the same text and a shared lock held by the test, `JournalFiles::new().acquire(G, "901", T)` gave `Ok(Some(RunHolder { pid: Some(4242), item: Some("901"), since: Some(..) }))`. After the reader dropped, it gave `Ok(None)` and wrote `{"item":"901","pid":<pid>,"since":"2026-12-06T14:03:07.120Z","v":1}` and a newline. On one read-and-write open while another open held a shared lock: `try_lock` gave `WouldBlock`, `try_lock_shared` gave `Ok`, `unlock` gave `Ok`; after the reader dropped, `try_lock` on that same open gave `Ok`. So one open file is enough for every try.
6. Slot texts at 63da25a, written whole into an unheld `F/session-1.lock` (`try_take(Session, 1, "/d")` / `probe_slot(Session, 1)`):
   - `{"v":2,"pid":4242,"session_dir":"/x"}` with no newline: newer / newer;
   - the same with a newline: newer / newer;
   - `serde_json::to_string_pretty` of it, no final newline: newer / newer;
   - the pretty text and a newline: NOT / NOT;
   - the v1 line with no newline: NOT / NOT;
   - a space, then the compact v2 text, no newline: newer / newer.
   "newer" is `cannot read <p>: written by a newer orq (v 2)`, "NOT" is `cannot read <p>: not a slot holder orq wrote; empty it once no orq run holds it`. Item 025 (its choice on the holder line and criterion 11) says a text whose last byte is not `\n` is NOT for `try_take`. So the first, third and last rows are the defect on `try_take`. Item 028's locked `slot_probe.rs` pins only the first row's probe.
7. `git cat-file blob <ref>:<path>` in a throwaway repository (`main` with `A\n`, `item/901-x` with `B\n`, the checkout on `other` with an uncommitted `C\n`): `refs/heads/main:<p>` printed `A\n`, exit 0; `refs/heads/item/901-x:<p>` printed `B\n`, exit 0; a missing path, a missing branch and a folder each exited 128 with a `fatal:` line (`path '<p>' does not exist in 'refs/heads/main'`, `invalid object name 'refs/heads/nope'.`, `git cat-file refs/heads/main:docs/items: bad file`); `docs/../<p>` exited 128 too. `find -newer <stamp>` listed no file of the repository after those calls. The `fatal:` texts vary with git's version, so the criteria pin `exit 128` only.
8. Reads at 63da25a:
   - `main.rs`'s `item_lock` picks `dir`: `<canonical P>.orq/item-<item>` when `--worktree` and `kept.is_dir()`, else the project as given, then `ItemFiles::new(&dir).load(item)`'s areas, else `*`. It is the only place fix 1 changes.
   - `run_in_worktree` (`worktree.rs`) loads the item from the project's `ItemFiles`, gets `item/<id>-<slug>` from item 006's `item_branch`, and in its add (rows 8 and 9) starts `W` from the branch when `branch_exists` (`refs/heads/<name>`), else from `base` (`main`, the CLI's `BASE`). Before the add it refuses an item file with changes in the project, then one that `holds(start, path)` does not find at the start commit. Row 5 reuses `W`; row 6 (the branch's worktree record at the project's top folder) runs in the project.
   - `RunLock::acquire` has two callers: the core's `locked` (`pr/journaled.rs`, step 3, which maps every `Failed` to "the run lock cannot be taken") and `Tree::lock` in `worktree.rs`, which `after_merge` calls before it removes `W` (its `Err` prints `orq: worktree <W> kept: <reason>`). `Tree::lock` uses a `JournalFiles` of its own. The fix sits in the adapter, so both get it.
   - `JournalFiles` derives `Default` and holds a `Mutex<State>`. `acquire` holds that mutex for its whole call today. The watcher's `end_open_attempt` takes the same mutex, from a thread that the CLI waits for at most 1 s (`WRITE_BOUND`).
   - `slots.rs`: `judge` and `probe_slot`'s free path both call the private `left`, which calls `holder_line`; `holder_line` calls `newer` for a text whose last byte is not `\n`. `probe_slot`'s held path calls `holder_line` too and maps any `Err` to `held(None)`.
   - No locked test takes a shared lock and then calls `acquire` (`grep` of `run_lock_probe.rs`, `journal_files.rs`, `journal_reader.rs` and `orq-cli/tests/status.rs`). `JournalFiles::default()` is not called anywhere.
   - `probe_run_lock` returns before its shared try when the text is empty. So readers stay on a run lock only while it holds a text: a run's, or the text a signal left (item 012's choice 3).
9. The frozen interface below, as the RED's stubs, compiled in the scratch copy at 63da25a, with `pub use lock_areas::*;` right after `pub use item_lock::*;` (item 030's module is not there yet; both places compile, and the RED uses the one the Frozen interface names). `cargo fmt --check` found nothing in them, and `cargo clippy --workspace --all-targets --offline --locked -- -D warnings` gave no warning. A scratch test in `orq-cli` called `start_areas(&items, &git, &git, &items, "901", "main")` with `GitCli` and `ItemFiles`, built `JournalFiles::new().with_clock(Arc::new(<a Clock>))`, and checked that `JournalFiles` is `Send + Sync`.
10. At 63da25a the locked cases are 601 (`#[test]` in `crates/*/tests/*.rs`); item 030 adds at most 29. `grep -rn` finds no `BranchFiles`, `ItemTexts`, `start_areas`, `with_clock` or module `lock_areas` under `crates`.
11. This file, saved as `docs/items/item-035-lock-and-probe-fixes.md` in a scratch copy, passed `cargo test --offline -p orq-adapter-item-files --test item_areas real_items`.
12. Two refusals of a fresh `--worktree --queue` run, in a scratch test with `run_item_lock.rs`'s fakes (each `finish(Some(1), 30)`, empty stdout, no `W`, no `R/events`):
    - fact 1's setup, then the main checkout's `Area: c` changed to `Area: e` and not committed: stderr's first line was `orq refused: item file docs/items/item-901-readme-word.md has changes in <P1>` (the canonical `P1`), and `L`'s `areas` was `e`. Then the test freed `L`, put `Area: c` back (`git status --porcelain` printed nothing) and ran fact 1's run in the same case: the same results as fact 1 (`areas` `c` at `start item-901`, `W`'s `Area: b, cli`, the `from main` line, exit 0, `P1` on `other`).
    - in `P1`, `git switch -c other`, `Area: c` added and committed, `git switch main`, the item file removed with `git rm` and committed, `git switch other`: stderr's first line was `orq refused: item file docs/items/item-901-readme-word.md is not committed on main`, and `L`'s `areas` was `c`.
    With this item the two `areas` become `b,cli` and `*`. Criteria 7 and 9 use them.
13. Row 6 with a change. With `Area: c` committed, the main checkout on `item/901-readme-word` and `Area: e` not committed, the same run printed the row 6 line, then was refused with `orq refused: the working tree on item/901-readme-word has changes`, exit 1, with `L`'s `areas` `e` and no `R/events`. So in row 6 a session runs only on a clean working tree, whose item file is the branch's commit.
14. `git cat-file blob refs/heads/main:./items/item-901-x.md` run in the repository's `docs` folder printed the file `docs/items/item-901-x.md`: a `./` path is read from git's working folder, not from the top folder. `docs/./items/item-901-x.md` exited 128.

Not measured: Linux's `flock` and git's messages on ubuntu (CI is the check), item 030's merged code and tests (judged from its file only; item 030 merged as 254745e, PR 42, before this item's RED, so the RED re-checks its tests against this item's criteria), and the GREEN's code.

Read in full for this item: item 027, `orq-cli/src/main.rs`'s `item_lock`, `queue_refusal`, `end_open_attempt_bounded` and `run`, `run_item_lock.rs`, `slots.rs`, the journal adapter's `acquire`, `holder`, `release_file` and `probe_run_lock`, `worktree.rs` up to `Tree::lock`, `pr/journaled.rs`'s step 3, the item-files adapter's `load` and `areas`, and the blueprint. Read in part: item 028 (Status, open decisions, choices 2 and 9, Behavior step 5, criterion 14), item 030 (Status, open decisions, Limits, its binary fixtures, Expected size), item 012 (choice 3, step 3's refusals, Limits, criteria 13 and 14), item 017 (choice 4's rows 5 and 6, choice 13's start commit), item 025 (its holder-line rule and criteria 11 and 12), item 034 (Status), item 020 (its head and its heading layout), `slot_files.rs`, `slot_probe.rs` and `run_lock_probe.rs` (the cases named above), `status.rs`'s `read_project` (the item file it loads), and spec-05 and spec-04 (the lines named above). Not opened: the PRD, spec-01 to 03, the ADRs other than by name, and items 013 and 019; `grep` of the roadmap found no line on items 034 or 035.

## Choices

1. One item, a plain RED.
   - The three fixes are small, each in one adapter or one CLI function, and come from one request.
   - Item 027 and item 028 shipped in no release. `acquire` shipped in item 012, but nothing held a shared lock on a run lock before item 028's probe. So no released behavior is fixed: `shipcraft red`, not `--fix`.
2. Fix 1: the areas of the commit the worktree starts from.
   - Item 027's choice 5 wanted "the item file the run's sessions will read". For a fresh `--worktree` run that file is `W`'s, which item 017 makes from the item's branch when it exists, else from `main` (fact 8). The main checkout's working tree is a third file. Item 017 refuses a run whose main checkout has changes in the item file, but a clean checkout on another branch, or a branch that differs from `main`, passes that check (facts 1 and 2).
   - So the run reads the file at the same commit: `refs/heads/<item branch>` when it exists, else `refs/heads/main`, through `git cat-file blob`, which writes nothing (fact 7). The branch name and the file's path come from the project's item file, as item 017 gets them.
   - "Fresh" means `<canonical P>.orq/item-<id>` is not a folder (`!is_dir()`: missing, a file, or a broken link), as `item_lock` tests it today. Item 017 then refuses a path that exists but is not a folder; the lock still fails closed.
   - A `W` that exists keeps item 027's rule. A run without `--worktree` keeps it too: it runs in the project, and its sessions read the project's file.
   - Rejected: reading the main checkout's file when its branch is `main` (a second rule for the same case), and moving the item lock after item 017's add (item 027's choice 2 puts the lock before any step of the run; criterion 7's refused run pins that order).
3. Row 6. When the project's current branch is the item's branch, item 017 runs in the project (fact 3), and the sessions read the project's working tree. `start_areas` asks `VcsRead::current_branch` first and then returns the project file's areas, which it already loaded. A detached HEAD (an `Err`) is not row 6.
   - Item 017 refuses a row 6 run whose working tree has a change (fact 13). So when a session runs, the project's file is the branch's commit, and the two possible rules record the same areas. Only a refused run's text differs.
   - `current_branch` agrees with item 017's list-based row 6 (a worktree record of the branch at the project's top folder) whenever item 017 reaches that row. Where they differ (the branch checked out in a third checkout, a prunable or locked record), item 017 refuses the run, so only a refused run's text is affected. Rejected: passing `Worktrees` to `start_areas` (one more port for no case that runs).
4. Where the code lives (ADR-004).
   - `start_areas` is a pure core function, so its rule is pinned with fakes: which port it calls, in which order, and what each failure gives.
   - `BranchFiles` is implemented by `GitCli`; `ItemTexts` by `ItemFiles`, which keeps the Markdown rules in their adapter (item 023). No adapter depends on another (the blueprint).
   - `BranchFiles` sits beside item 017's `Worktrees::holds`, which reads the same `refs/heads/<branch>` tree for the same path. It is a new trait because ports gain methods only as new traits (item 009 choice 15).
   - The CLI's `item_lock` passes the project's `ItemFiles` twice (as `ItemSource` and `ItemTexts`) and the project's `GitCli` twice (as `VcsRead` and `BranchFiles`), with `BASE`.
   - Every failure gives `Areas::whole()`. The run then goes on, and item 017 refuses it when the item cannot be loaded or its file is not at the start commit, as today (item 027's choice 5; criterion 9).
5. Fix 2: a reader is not a run.
   - Item 027 measured that a run can tell a reader from a run with a shared try (its fact 1), and item 027's `take` retries on readers. `acquire` gets the same rule, with the same numbers (`ITEM_LOCK_POLL`, `ITEM_LOCK_TRIES`; no new constant).
   - A run that holds the lock is refused at its first read, as item 012 says. No "read twice" rule here: item 012's locked criterion 14 pins an immediate `Ok(Some(..))`, and item 012 accepted the kept-text window (its Limits); a second read is a later item's choice (Limits).
   - Readers at all 20 tries: `Err(Failed { what: "run lock", detail })`. The kept text names a run that ended, so a held refusal would name a dead pid with a `kill` hint. Item 012's "cannot be taken" refusal shows the detail unchanged (open decision (b)).
   - The retry lives in the adapter, not in the core as item 027's `take_item_lock` does. The core's `locked` and `Tree::lock` reach the lock only through `&dyn RunLock`. `RunLock` cannot gain a method (item 009 choice 15), and `JournalPorts` and `WorktreePorts` never grow. So the core cannot tell a reader from a run without a change that is not additive. The adapter keeps item 027's numbers and sleeps on a `Clock`, so the tests still count the sleeps without waiting.
   - `acquire` never holds the instance's mutex while it tries or sleeps (Behavior). The watcher's `end_open_attempt` takes that mutex and the CLI waits for it at most 1 s; 19 sleeps of 50 ms leave too thin a margin.
6. Fix 2: the clock. The adapter has no clock today. `with_clock` takes `Arc<dyn Clock + Send + Sync>`, so `JournalFiles` stays `Send + Sync` and the tests count the sleeps without waiting. `new()` and `Default` (now written by hand) use a private clock that sleeps the thread, so every `JournalFiles` the CLI builds (the run's, the worktree removal's) gets the retry without a change in `main.rs` (open decision (c)). Spec-05 and spec-04 both say today that `orq status` takes no lock a run waits for; both sentences change (Behavior, "Docs").
7. Fix 3: one rule per caller.
   - `try_take` is item 025's contract, and its Limits wanted every text that is not exactly one line orq wrote to read NOT, with "newer" only for a whole line whose `v` is above 1.
   - `probe_slot` is item 028's. Item 028's criterion 14 and Behavior step 5 describe the v2 text with a newline and item 025's `<why>`; its locked `slot_probe.rs` writes the compact v2 text without one and expects "newer". The locked test wins. This item is the note that amends item 028's step 5 for the probe on that one text: `{"v":2,...}` with no final `\n` reads "newer" on `probe_slot`. The probe's result for other texts without a final newline is not pinned here (today "newer" for some, fact 6); a later item may bring them back to item 025's rule.
   - So the shared helper learns who calls it. How is the GREEN's choice; the texts are pinned below.
8. Additive only. One public function, two ports, three impls and one builder are added. Every other public item keeps its signature and behavior.

## Behavior

### `start_areas` (`orq-core`)

`start_areas(items, vcs, files, texts, item, base)`, in this order; "whole" means: return `Areas::whole()` at once.
1. `items.load(item)`: `Err` → whole. Else `spec`.
2. Item 006's step 3 on `spec` (the private `item_branch`: a path, inside the project, named `item-<id>-<slug>.md`): a refusal → whole. Else `path` and `branch` (`item/<id>-<slug>`).
3. `vcs.current_branch()`: `Ok(b)` with `b == branch` → return `spec.areas().clone()` (row 6). `Ok` of another name, or `Err`: go on.
4. `vcs.branch_exists(&branch)`: `Ok(true)` → `start = branch`; `Ok(false)` → `start = base`; `Err` → whole.
5. `files.file_at(start, path)`: `Err` → whole. Else `text`.
6. `texts.load_text(path, &text)`: `Ok(s)` → return `s.areas().clone()`; `Err` → whole.

No other port method is called. Nothing is printed or written.

### `BranchFiles for GitCli` (`orq-adapter-git`)

`file_at(branch, path)`:
1. `path` empty, starting with `/`, or with a `.` or `..` part (split on `/`): `Failed { what: "git cat-file", detail: "path \"<p>\" is not inside the project" }`, `<p>` = `path.escape_debug()`. Git does not run (fact 14: a `./` path would be read from git's working folder).
2. `git cat-file blob refs/heads/<branch>:<path>`, through the adapter's `stdout` (its environment and ceiling). Exit 0: the stdout as UTF-8; bytes that are not UTF-8: `Failed { what: "git cat-file", detail: "refs/heads/<branch>:<path> is not UTF-8" }`. Another end: `Failed { what: "git cat-file", detail: <the adapter's ended text> }` (fact 7: `exit 128: fatal: ...`). A git that cannot start: as the adapter's other calls.

It writes nothing.

### `ItemTexts for ItemFiles` (`orq-adapter-item-files`)

`load_text(path, text)`: exactly what `load` gives for a file at `path` (relative to the project) whose content is `text`: the same parse, id from the file name (`id_of`), `with_path(path)`; a parse error is `ItemError::Unreadable { path, detail }` with `load`'s detail. It uses no file of the folder given to `ItemFiles::new` and creates nothing there.

### `JournalFiles::acquire` (`orq-adapter-journal`)

`acquire` holds the instance's mutex only twice: first to release a lock it already held (as today), and last to keep the file it took. It never holds the mutex while it tries or sleeps. Then as item 012 says up to the open of `<git dir>/orq/run.lock`. `<K>` is the lock's path with `Path::display`. Then, for try `n` from 1 to `ITEM_LOCK_TRIES`, on that one open file:
- `try_lock()` `Ok`: as today (write the holder line, keep the file, `Ok(None)`).
- `try_lock()` `WouldBlock`: `try_lock_shared()` on the same file:
  - `WouldBlock`: read the text and return `Ok(Some(holder))`, as today;
  - `Ok`: unlock (its error ignored). When `n == ITEM_LOCK_TRIES`: `Err(Failed { what: "run lock", detail: BUSY })`. Else the clock's `sleep(ITEM_LOCK_POLL)` and the next try;
  - another error: `Failed { what: "run lock", detail: "cannot take <K>: <io error>" }`.
- `try_lock()` another error: as today.

`BUSY` is built as item 027's core text is, from the constant: `format!("cannot take {K}: other processes read it at each of orq's {ITEM_LOCK_TRIES} tries (lsof lists the processes that have it open; a stopped orq status is one)")`. With today's constant it reads `cannot take <K>: other processes read it at each of orq's 20 tries (lsof lists the processes that have it open; a stopped orq status is one)`, which the criteria pin.

A try that does not take writes nothing. So readers cost at most 19 sleeps of 50 ms. `JournalFiles::new()` and `JournalFiles::default()` sleep with `std::thread::sleep`; `with_clock(c)` makes `acquire` sleep with `c`. Nothing else of `JournalFiles` uses the clock. `release`, the journal and `probe_run_lock` do not change.

What a person sees, through item 012's step 3: `orq refused: the run lock cannot be taken`, `Why: <BUSY>`, `Next: fix what the Why line says (orq keeps its run lock in the checkout's git dir), then run orq run again`. After the merge, `Tree::lock`'s `Err` prints `orq: worktree <W> kept: <reason>` as today.

### `SlotFiles` (`orq-adapter-journal`)

- `try_take` (each slot it judges): a non-empty text on a free lock whose last byte is not `\n` is not judged, with the detail `cannot read <p>: not a slot holder orq wrote; empty it once no orq run holds it`, whatever its bytes parse to. A text whose last byte is `\n` is judged exactly as `holder_line` judged it at 63da25a (item 025's holder-line rule): a holder line item 025 accepts is judged as today; "newer" (`cannot read <p>: written by a newer orq (v <v>)`) only when the text is at most 4096 bytes, `{` ... `}` right before the single final `\n`, with no other `\n` or `\r`, and `v` an integer above 1; any other text is NOT.
- `probe_slot`: item 028's locked cases hold; this item pins only that the compact `{"v":2,...}` text with no final `\n` and the same text with a `\n` still read "newer" on it.

### The command line (`orq-cli`)

- `item_lock` (private, `main.rs`), with `--queue` and without `--dry-run`, at the same point as item 027 says:
  - `--worktree` and `<canonical P>.orq/item-<item>` is a folder (`is_dir()`): `ItemFiles::new(<that folder>).load(item)`'s areas, else `*` (item 027, unchanged);
  - `--worktree` and that path is not a folder (missing, a file, or a broken link): `start_areas(&ItemFiles::new(<project>), &GitCli::new(<project>), &GitCli::new(<project>), &ItemFiles::new(<project>), item, BASE)`, with `<project>` the project path as given; `item_lock` calls `start_areas` and nothing else for that case;
  - without `--worktree`: `ItemFiles::new(<project>).load(item)`'s areas, else `*` (item 027, unchanged).
- Nothing else of `run` changes. The texts, the exit codes and the order of steps are item 027's.

### Docs

- spec-05, section "Areas", the bullet that starts "An item's areas are frozen when its run starts": after "and each resume records them again from the item file." add: "A `--worktree` run whose worktree does not exist yet reads that file at the commit item 017 starts the worktree from: the item's branch when it exists, else `main`. When the item's branch is checked out in the project itself, the run reads the project's file (item 035)."
- spec-05, section "`orq queue` and `orq status`": the sentence "`orq status` takes no lock a run waits for: it may hold a shared lock for one read;" becomes "`orq status` holds a shared lock only for one read; a run that meets it tries again every 50 ms for at most 1 s, and is refused only when readers hold it at every try (a stopped `orq status`, item 035);". The rest of that bullet stays.
- spec-04, the `orq status <file> [--json]` line: "it takes no lock a run waits for" becomes "it holds a lock only as a shared lock for one read, which a run waits out for at most 1 s (item 035)". The rest of the line stays.
- Item 012's, item 027's and item 028's files are not edited; this item's choices 2, 5 and 7 amend item 027's choice 5, Behavior and Limits bullet, item 012's `acquire`, and item 028's Behavior step 5 and the head line that says the same as spec-04.

### Limits and open points for later items (not tested here)

- Live check: none. Every criterion runs real files, real locks, real git and the real binary with fakes; nothing here talks to an agent, `gh` or the network.
- Between the take and item 017's add, a person may commit on the item's branch or on `main`, or create the branch. The text then names the areas of the commit read a moment before `W` was made. The window is the time between two git calls.
- A fresh `--worktree --queue` child now runs up to three git commands (`symbolic-ref`, `show-ref`, `cat-file`) before it takes its item lock. That widens item 030's spawn-to-take window, which spec-05's criterion 13 and a later item close, by those calls. The take's order and texts do not change.
- Row 6 records the project's working tree, which item 017 then requires clean (fact 13). The CLI's row 6 path is covered by criterion 3's fakes and facts 3 and 13, not by a binary case: with a clean tree both possible rules record the same areas.
- `start_areas` reads the item's path relative to the top folder of `P`'s checkout. When `<P>` is not that top folder, the path may name another file there; item 017 refuses such a run (`root()`), and the lock is free afterwards. When `<P>` is not the main checkout's top folder, item 017's `W` lies beside the main checkout while `item_lock` looks for `<P>.orq/item-<id>` (item 027's Limits); then `start_areas` runs, and its answer is the commit `W` starts from, unless that `W` exists: then it is `W`'s branch tip, which `W`'s committed file matches unless `W` has uncommitted edits.
- A run refused after the take still rewrites the text (item 027's open decision (c)); with this item its areas are those of the commit the next fresh run would read (criteria 7 and 9).
- Item 028's slot probe takes a shared lock on a non-empty slot text for one read. A `try_take` that meets it sees `WouldBlock` and counts that slot as taken for that one call. The run then waits for a slot (item 026) and tries again; no refusal. Not changed here.
- `probe_run_lock` and item 027's `probe` still hold a shared lock for one read. A run now waits for such a read, 50 ms per try and at most 1 s; spec-05 and spec-04 change to say so (Behavior, "Docs").
- Item 028's `gather_project` still takes a fresh item's areas from the main checkout's working-tree item file (open decision (d)). Once the child's item lock is held, the planner uses the recorded ones (item 027's choice 11). Not changed here.
- `acquire` keeps item 012's single read of a held lock. A run that takes the lock and has not written yet gives "whose holder is not written yet" after a normal end. When a signal left the previous run's text, it names that ended run's pid. Readers stay only on such kept texts (fact 8), so two runs that waited out one reader can meet this window. Item 027's second read is not added here.
- Two runs of one checkout that start while a reader holds the lock may each see the other's one-call shared try as a reader. If that repeats at all 20 tries, both are refused as busy after 1 s (as item 027's Limits say for the item lock). It fails closed; it is not tested.
- That `acquire` does not hold the instance's mutex while it sleeps is not tested; a signal during the retry finds the mutex free, and no start row exists yet.
- Item 030's children (`orq run --worktree --queue`) are fresh runs whenever their worktree does not exist, so fix 1 is what their locks record. Item 030's binary tests, as its file describes them (its `project(items)` fixture), commit their item files on `main` in a checkout that stays on `main`, so a fresh child reads the same `Area:` line from `main` as from the working tree, and their recorded areas do not change; the RED re-checks this once item 030 has merged.

## Frozen interface

```rust
// orq-core: new module `lock_areas.rs`; `lib.rs` gains `mod lock_areas;` and
// `pub use lock_areas::*;` right after item 030's `pub use queue_loop::*;`.
use crate::{Areas, ItemError, ItemSource, ItemSpec, ToolError, VcsRead};

/// Port: a file as committed at the tip of a local branch (item 035). Never gains a required
/// method.
pub trait BranchFiles {
    /// The blob `path` (relative to the top folder, which is the project: item 017 refuses a
    /// project that is not) at `refs/heads/<branch>`, as UTF-8 text.
    fn file_at(&self, branch: &str, path: &str) -> Result<String, ToolError>;
}

/// Port: an item file's text read by the rules `ItemSource::load` reads a file with (item 035).
/// Never gains a required method.
pub trait ItemTexts {
    /// `path` is the file's path relative to the project; the item's id comes from its name.
    fn load_text(&self, path: &str, text: &str) -> Result<ItemSpec, ItemError>;
}

/// Item 035: the areas of the item file at the commit item 017's add starts the worktree
/// from: the item's branch when it exists, else `base`. The whole project when a step fails.
pub fn start_areas(
    items: &dyn ItemSource,
    vcs: &dyn VcsRead,
    files: &dyn BranchFiles,
    texts: &dyn ItemTexts,
    item: &str,
    base: &str,
) -> Areas;

// orq-adapter-git, at the end of `lib.rs`:
impl orq_core::BranchFiles for GitCli { /* Behavior */ }

// orq-adapter-item-files, at the end of `lib.rs`:
impl orq_core::ItemTexts for ItemFiles { /* Behavior */ }

// orq-adapter-journal, at the end of `lib.rs`:
impl JournalFiles {
    /// Item 035: the clock `acquire` sleeps on between its tries; `new` sleeps the thread.
    pub fn with_clock(
        self,
        clock: std::sync::Arc<dyn orq_core::Clock + Send + Sync>,
    ) -> JournalFiles;
}
// `JournalFiles` keeps `new()`, `Default` (the same as `new()`), `Send` and `Sync`.

// orq-cli: no new flag, no new public item; the private `item_lock` changes (Behavior).
```

Error values are exactly those under Behavior. Every other public item keeps its signature and behavior. The PR names ADR-004.

The RED's stubs (they compiled, fact 9): `BranchFiles` and `ItemTexts` in full; `start_areas` names its six arguments in one `let _ = (...)` and returns `Areas::whole()`; `file_at` returns `Err(ToolError::Failed { what: "git cat-file".into(), detail: "stub".into() })`; `load_text` returns `Err(ItemError::Unreadable { path: "stub".into(), detail: "stub".into() })`; `with_clock` takes `_clock` and returns `self`. Each stub's unused argument takes a leading `_`.

## Acceptance criteria (countable)

### In `orq-core` (`crates/orq-core/tests/start_areas.rs`)

Fixtures, with `use orq_core::*;`:
- `log`: one shared `Arc<Mutex<Vec<String>>>`.
- `FakeItems` implements `ItemSource`: `load(i)` pushes `load <i>` and returns its one scripted `Result<ItemSpec, ItemError>` (cloned).
- `FakeVcs` implements `VcsRead`: `current_branch()` pushes `current` and returns its scripted `Result<String, ToolError>`; `branch_exists(n)` pushes `exists <n>` and returns its scripted `Result<bool, ToolError>`; every other method panics.
- `FakeFiles` implements `BranchFiles`: `file_at(b, p)` pushes `file <b> <p>` and returns its scripted `Result<String, ToolError>`.
- `FakeTexts` implements `ItemTexts`: `load_text(p, t)` pushes `text <p> <t>` and returns its scripted `Result<ItemSpec, ItemError>`.
- A fake whose answer the criterion does not give panics when called.
- `PATH` = `docs/items/item-901-readme-word.md`, `BR` = `item/901-readme-word`. `spec_at(path, areas)` = `ItemSpec::new("901", "Fix a word in the README (0.1 Pilot)", Lane::Mechanical, None).with_path(path).with_areas(areas)`; `spec(areas)` = `spec_at(PATH, areas)`. `WT` = `spec(Areas::named(&["c"]))` (the main checkout's file).
- `call(base)` = `start_areas(&items, &vcs, &files, &texts, "901", base)`.

1. No item branch: the base's commit. `load` gives `Ok(WT)`, `current` `Ok("other")`, `exists` `Ok(false)`, `file` `Ok("TEXT")`, `text` `Ok(spec(Areas::named(&["b", "cli"])))`. `call("main")` is `Areas::named(&["b", "cli"])`, and `log` is exactly `[load 901, current, exists item/901-readme-word, file main docs/items/item-901-readme-word.md, text docs/items/item-901-readme-word.md TEXT]`. In a second run with fresh fakes, the same answers and `call("trunk")`: the fourth line is `file trunk docs/items/item-901-readme-word.md`. In a third, `current` gives `Err(ToolError::Failed { what: "git symbolic-ref".into(), detail: "HEAD is not on a branch".into() })` and the rest as in the first: the same result and the same five lines.
2. The item branch exists: its commit. `load` `Ok(WT)`, `current` `Ok("main")`, `exists` `Ok(true)`, `file` `Ok("TEXT2")`, `text` `Ok(spec(Areas::named(&["d"])))`. `call("main")` is `Areas::named(&["d"])`, and `log` is exactly `[load 901, current, exists item/901-readme-word, file item/901-readme-word docs/items/item-901-readme-word.md, text docs/items/item-901-readme-word.md TEXT2]`. With `text` `Ok(spec(Areas::whole()))` instead (a branch whose file has no `Area:` line): `Areas::whole()`, the same five lines.
3. Row 6: the project's file. `load` `Ok(WT)`, `current` `Ok("item/901-readme-word")`. `call("main")` is `Areas::named(&["c"])`, and `log` is exactly `[load 901, current]`.
4. Every failure records the whole project. Each bullet uses fresh fakes; the result is `Areas::whole()` and `log` is exactly the lines given:
   - `load` `Err(ItemError::NotFound { item: "901".into() })`: `[load 901]`;
   - `load` `Ok(ItemSpec::new("901", "t", Lane::Mechanical, None))` (no path): `[load 901]`;
   - `load` `Ok(spec_at("docs/items/notes.md", Areas::named(&["c"])))`: `[load 901]`;
   - `load` `Ok(spec_at("/elsewhere/item-901-readme-word.md", Areas::named(&["c"])))`: `[load 901]`;
   - `load` `Ok(WT)`, `current` `Ok("main")`, `exists` `Err(ToolError::Failed { what: "git show-ref".into(), detail: "exit 128".into() })`: `[load 901, current, exists item/901-readme-word]`;
   - the same with `exists` `Ok(false)` and `file` `Err(ToolError::Failed { what: "git cat-file".into(), detail: "exit 128: fatal: x".into() })`: `[load 901, current, exists item/901-readme-word, file main docs/items/item-901-readme-word.md]`;
   - the same with `file` `Ok("TEXT")` and `text` `Err(ItemError::Unreadable { path: PATH.into(), detail: "line 4: bad".into() })`: the five lines of criterion 1.

### In `orq-adapter-git` (`crates/orq-adapter-git/tests/branch_files.rs`)

Fixtures: `support::Case` through `#[path = "fixtures/run_support.rs"] #[allow(dead_code)] mod support;`, and `item_branches.rs`'s `snap` and `Stamp`, copied. `I` = `docs/items/item-901-x.md`. `fail_prefix(r, what, start)`: `r` is `Err(ToolError::Failed { what, detail })` with `detail` starting `start`.

5. A file at a branch tip, with no write. `c = Case::new("035-branch-files")`, `c.init()`. The test writes `I` as `A\n` and commits on `main`; `git switch -c item/901-x`, writes `B\n`, commits; writes `docs/items/item-902-y.md` with `fs::write` as the 2 bytes `[0xff, 0xfe]`, commits on `item/901-x`; `git switch -c other main`; writes `I` as `C\n` and does not commit. Then `before = snap(&c.project)` and `g = GitCli::new(&c.project)`:
   - `g.file_at("main", I)` is `Ok("A\n")`; `g.file_at("item/901-x", I)` is `Ok("B\n")`;
   - `g.file_at("main", "docs/items/missing.md")`, `g.file_at("nope", I)` and `g.file_at("main", "docs/items")` each satisfy `fail_prefix(.., "git cat-file", "exit 128")`;
   - `g.file_at("item/901-x", "docs/items/item-902-y.md")` is exactly `Err(Failed { what: "git cat-file", detail: "refs/heads/item/901-x:docs/items/item-902-y.md is not UTF-8" })`;
   - `g.file_at("main", p)` is exactly `Err(Failed { what: "git cat-file", detail: format!("path \"{}\" is not inside the project", p.escape_debug()) })` for each `p` of `""`, `/etc/hosts`, `../x.md`, `docs/../docs/items/item-901-x.md` and `./docs/items/item-901-x.md`;
   - afterwards `snap(&c.project) == before`.

### In `orq-adapter-item-files` (`crates/orq-adapter-item-files/tests/item_texts.rs`)

Fixtures: `item_areas.rs`'s `Temp`, copied. `N` = `ItemFiles::new(Path::new("/nonexistent-035"))`. `P` = `docs/items/item-901-readme-word.md`. `head(extra)` = `# Item 901: Fix a word in the README (0.1 Pilot)\n\nLane: mechanical\n` + `extra` + `\n## Change\n\nx\n`.

6. A text reads as `load` reads the same file. For each `extra` of `Area: Slots, cli\n`, the empty string, `Area: *\n` and `Area: Bad Name!\n`: a fresh `Temp` `t` writes `P` with `head(extra)`; `ItemFiles::new(&t.root).load("901")` equals `N.load_text(P, &head(extra))` (both `Ok` with the same `ItemSpec`, or both the same `Err`). For the first, the result is `Ok(s)` with `s.id() == "901"`, `s.path() == Some(P)` and `s.areas() == &Areas::named(&["cli", "slots"])`; for the last, `Err(ItemError::Unreadable { path, .. })` with `path == P`. `N.load_text("docs/items/item-77-other.md", &head(""))` is `Ok(s)` with `s.id() == "77"` and `s.path() == Some("docs/items/item-77-other.md")`. `/nonexistent-035` does not exist afterwards.

### In `orq-cli` (`crates/orq-cli/tests/run_start_areas.rs`)

Fixtures: `run_item_lock.rs`'s fixtures and helpers above its first test (`QueueCase`, `Run`, `read`, `kill`, `lock_path`, `lock_text`, `check_holder`, `area`, `commit`, `free`, and the rest), copied whole; they are not shared. The file starts with `#![allow(dead_code)] // run_item_lock.rs's helpers copied whole for process isolation.` after its doc comment, as `run_caps.rs` does, since not every copied helper is used. `R` = the case root (`q.c.root`, canonical); `P1` = `q.p1`; `L` = `lock_path(&q)` (`R/queues/q.toml.orq/items/p1-901.lock`); `<Q flag>` = `q.flag()`; `<X's pid>` = `X.child.id()`. `W` = `R/p1.orq/item-901`. `ITEM` = `P1/docs/items/item-901-readme-word.md`. `swap(a, b)` replaces the text `a` by `b` in `ITEM` (it must be there). `area_line(path)` = the line of `path` that starts with `Area:`. `BRANCH` = `item/901-readme-word`.

7. A main checkout on another branch: the areas of `main`, also for a refused run. `q = QueueCase::new(.., 1, 1)`; `area(&q, "Area: b, cli")`, `commit(&q)`; in `P1`, `git switch -q -c other`; `swap("Area: b, cli", "Area: c")`; `commit(&q)`.
   - First (fact 12), `swap("Area: c", "Area: e")`, not committed. `E = Run::start(&q, &q.p1, &["--worktree", <Q flag>], "item-901-e")`, `E.finish(Some(1), 30)`. E's stdout is empty; its stderr's first line is `orq refused: item file docs/items/item-901-readme-word.md has changes in <P1>` (`P1.display()`); `check_holder(L, <E's pid>, "b,cli")`; `W` does not exist; `R/events` does not exist. Then `free(L)` and `swap("Area: e", "Area: c")` (the tree is clean again).
   - Then (fact 1) `q.hold("item-901")`. `A = Run::start(&q, &q.p1, &["--worktree", <Q flag>], "item-901")`; once `R/events` holds `start item-901`: `check_holder(L, <A's pid>, "b,cli")`, and `area_line(W/docs/items/item-901-readme-word.md)` is `Area: b, cli`. The test removes `hold-item-901`; `A.finish_raw(Some(0), 60)`; A's first stdout line is `orq: worktree <W> created for item/901-readme-word from main` and its last `orq: worktree <W> removed; item/901-readme-word stays`; `git branch --show-current` in `P1` prints `other`.
8. An existing item branch and no worktree: the areas of the branch (fact 2). `q = QueueCase::new(.., 1, 1)`; `area(&q, "Area: d")`, `commit(&q)`; in `P1`, `git branch item/901-readme-word`; `swap("Area: d", "Area: b, cli")`; `commit(&q)`. `q.hold("item-901")`. `A = Run::start(&q, &q.p1, &["--worktree", <Q flag>], "item-901")`; once `R/events` holds `start item-901`: `check_holder(L, <A's pid>, "d")`, and `area_line(W/docs/items/item-901-readme-word.md)` is `Area: d`. The test removes `hold-item-901`; `A.finish_raw(Some(0), 60)`; A's first stdout line is `orq: worktree <W> created for item/901-readme-word` and its last `orq: worktree <W> removed; item/901-readme-word stays`.
9. No item file at the start commit: the whole project, then item 017's refusal (fact 12). `q = QueueCase::new(.., 1, 1)`; in `P1`: `git switch -q -c other`; `area(&q, "Area: c")`, `commit(&q)`; `git switch -q main`; `git rm -q docs/items/item-901-readme-word.md`; `git commit -q -m rm`; `git switch -q other`. `A = Run::start(&q, &q.p1, &["--worktree", <Q flag>], "item-901")`, `A.finish(Some(1), 30)`. A's stdout is empty; its stderr's first line is `orq refused: item file docs/items/item-901-readme-word.md is not committed on main`; `check_holder(L, <A's pid>, "*")`; `W` does not exist; `R/events` does not exist.

### In `orq-adapter-journal` (`crates/orq-adapter-journal/tests/run_lock_readers.rs`)

Fixtures:
- `C` is a new folder of the case under `CARGO_TARGET_TMPDIR`, canonicalized and removed at the end. `G` = `C/git`; `K` = `G/orq/run.lock`. The test creates `G/orq` and writes `K` as `DEAD` = `{"v":1,"pid":4242,"item":"901","since":"2026-12-06T14:03:07.120Z"}` and a newline, unless a criterion says otherwise.
- `T1` = `Timestamp::from_unix_millis(1796565800000)`; `P` = `std::process::id()`.
- `FakeClock` implements `Clock + Send + Sync`: it holds `log: Mutex<Vec<u128>>`, `reader: Mutex<Option<File>>` and `drop_at: Option<usize>`. `sleep(d)` pushes `d.as_millis()`; when `log`'s length is then `drop_at`, it takes the reader out and drops it. The test keeps an `Arc<FakeClock>` and passes a clone to `JournalFiles::new().with_clock(..)`.
- `read_lock(path)` opens `path` with `File::open` and calls `try_lock_shared()`, which must be `Ok`; `hold(path)` opens it for read and write and calls `try_lock()`, which must be `Ok`.
- "`K` is `line(pid, item, since)`" means: its bytes end in exactly one `\n` and parse to exactly `{"v":1,"pid":pid,"item":item,"since":since.to_string()}`.
- `BUSY` = `cannot take <K>: other processes read it at each of orq's 20 tries (lsof lists the processes that have it open; a stopped orq status is one)`, with `<K>` = `K.display()`.

10. Readers that leave: the run takes the lock. `r = read_lock(K)` goes into a `FakeClock` with `drop_at` `Some(3)`; `j = JournalFiles::new().with_clock(clock)`. `j.acquire(&G, "902", T1)` is `Ok(None)`; the clock's `log` is exactly `[50, 50, 50]`; `K` is `line(P, "902", T1)`; the test's own `hold`-style open of `K` gets `Err(TryLockError::WouldBlock)` from `try_lock()`. After `j.release()`, `K` is empty. In a second case folder, the same with `drop_at` `Some(19)`: `Ok(None)` and a `log` of exactly nineteen `50`s.
11. Readers at every try: the run lock cannot be taken. With `r = read_lock(K)` kept by the test and a `FakeClock` with no reader and `drop_at` `None`: `j.acquire(&G, "902", T1)` is exactly `Err(ToolError::Failed { what: "run lock".into(), detail: BUSY })`; `log` is exactly nineteen `50`s; `K`'s bytes are still `DEAD`. After `drop(r)`, a test open of `K` for read and write gets `Ok` from `try_lock()` (so `j` holds nothing) and is dropped; then `j.acquire(&G, "902", T1)` is `Ok(None)`, `K` is `line(P, "902", T1)`, and `log` still has exactly nineteen entries.
12. A run, a free lock and a missing file (a control: it passes before the GREEN). A `FakeClock` with no reader and `drop_at` `None`, `j` built with it:
    - another `a = JournalFiles::new()` gives `Ok(None)` for `a.acquire(&G, "901", T1)`; then `j.acquire(&G, "902", T1)` is `Ok(Some(RunHolder::new(K.to_str().unwrap()).with_pid(P).with_item("901").with_since(T1)))` and `K` is `line(P, "901", T1)`; `a.release()`;
    - `K` written as `garbage` and held by `hold(K)`: `j.acquire(&G, "902", T1)` is `Ok(Some(RunHolder::new(K.to_str().unwrap())))`, `K` unchanged; the hold is dropped;
    - `K` written as `DEAD` and not locked: `j.acquire(&G, "902", T1)` is `Ok(None)`; `j.release()`;
    - in a second case folder with no `G`: `j.acquire(&G2, "903", T1)` is `Ok(None)`;
    - the clock's `log` is empty at the end.

### In `orq-adapter-journal` (`crates/orq-adapter-journal/tests/slot_take_text.rs`)

Fixtures: `slot_files.rs`'s `Case`, `FakeProbe`, `fail`, `take` and `error`, copied; `NOT` as there. `R` is the case's `r`, `D` its `d`. `p1` = `F/session-1.lock`. `V(n)` = `json!({"v":n,"pid":4242,"session_dir":R})`. `NEWER2` = `SlotState::unjudged(&format!("cannot read {}: written by a newer orq (v 2)", p1.display())).with_path(&p1)`.

13. A take reads only whole lines; the probe keeps what item 028 pins. `F` is created; `(s, probe) = c.empty()`. For each of these texts, written whole into `p1` with `fs::write` (none locked):
    - `V(2).to_string()` (no newline);
    - `serde_json::to_string_pretty(&V(2))` (no final newline);
    - a space, then `V(2).to_string()` (no newline);
    - `V(3).to_string()` (no newline);

    `s.try_take(Session, 1, &D)` is exactly `Err(fail(format!("cannot read {}: {NOT}", p1.display())))`; `p1`'s bytes are unchanged; `take(&s, Session, 2, &D, 2)` gives slot 2, and `p1`'s bytes are unchanged after its drop. For the first text only, `s.probe_slot(Session, 1)` is exactly `NEWER2`. Then for `V(2).to_string()` and a newline: `try_take(Session, 1, &D)` is exactly `Err(fail(format!("cannot read {}: written by a newer orq (v 2)", p1.display())))`, and `probe_slot(Session, 1)` is exactly `NEWER2`. `probe.calls(&[])` at the end.

### In `orq-cli` (`crates/orq-cli/tests/run_lock_reader.rs`)

Fixtures: as criteria 7 to 9, with `R` and `P1` defined the same way (copied again, with the same `#![allow(dead_code)]` line; not shared). `K` = `P1/.git/orq/run.lock`. `DEAD` as in criterion 10's fixtures. `read_lock` as in `run_item_lock.rs`.

14. A reader for the whole run: refused as busy, not as held (fact 4). `q = QueueCase::new(.., 1, 1)`. The test creates `P1/.git/orq`, writes `K` as `DEAD`, and holds `r = read_lock(K)`. `t` = now. `A = Run::start(&q, &q.p1, &[], "rl")`, `A.finish(Some(1), 30)`. A's stdout is empty and its stderr is exactly `orq refused: the run lock cannot be taken\nWhy: cannot take <K>: other processes read it at each of orq's 20 tries (lsof lists the processes that have it open; a stopped orq status is one)\nNext: fix what the Why line says (orq keeps its run lock in the checkout's git dir), then run orq run again\n`, with `<K>` = `K.display()`. At least 900 ms and less than 10 s passed between `t` and A's exit (a loose bound: 19 sleeps of 50 ms is 0.95 s; the test asserts no tighter one). `K`'s bytes are still `DEAD`; `R/calls-p1/shipcraft.calls` is exactly `status\n`; `P1/.git/orq/journal.jsonl` does not exist; `R/events` does not exist. Then (a control) `drop(r)`; `B = Run::start(&q, &q.p1, &[], "rl-b")`, `B.finish(Some(0), 60)`.

### Locked cases the change could affect

None changes, and none is expected to fail:
- `crates/orq-cli/tests/run_item_lock.rs` (item 027). Criterion 17's first run is a fresh `--worktree` run with no branch: `start_areas` reads `main`'s committed `Area: b, cli`, the same `b,cli` (the main checkout is on `main`, and its edit to `Area: c` comes later, while `W` exists). Its second run finds `W`: item 027's rule. Criterion 19 (e) runs without `--worktree`, and an unreadable item gives `*` under both rules. The other criteria run without `--worktree`.
- `crates/orq-cli/tests/run_queue.rs` (item 026): criterion 22's `--worktree` run is fresh with no branch on a checkout on `main`; nothing there reads the item lock's text.
- `crates/orq-adapter-journal/tests/journal_files.rs` (item 012), criteria 13 and 14: a held lock still gives `Ok(Some(..))` at the first read (shared `WouldBlock`); a regular file as the git dir is still `cannot take ...: Not a directory`; a free lock with a dead text still gives `Ok(None)`. `journal_reader.rs`, `journal_fix.rs`, `journal_packs.rs`: no reader.
- `crates/orq-cli/tests/run_journal.rs` (item 012), criterion 20: a second run is still refused at once, naming the holder.
- `crates/orq-adapter-journal/tests/run_lock_probe.rs` and `crates/orq-cli/tests/status.rs` (item 028): `probe_run_lock` does not change, and no CLI test holds a shared lock on a run lock while a run starts.
- `crates/orq-adapter-journal/tests/slot_files.rs` (item 025): criterion 11's v1 line without a newline is still NOT; criterion 12's v2 line with a newline is still "newer"; every other text there ends in `\n` or is not a v>1 object.
- `crates/orq-adapter-journal/tests/slot_probe.rs` (item 028): `probe_slot` keeps "newer" for its compact v2 text without a newline.
- every `run_*.rs` case with a run lock and no reader, and `run_worktree*.rs`' removal lines: `acquire` takes at the first try as before.
- `crates/orq-adapter-git/tests/*`, `crates/orq-adapter-item-files/tests/*`: only an impl is added.
- `orq-arch`'s `every_crate_follows_the_blueprint`: no crate or dependency changes.
- `crates/orq-adapter-item-files/tests/item_areas.rs`'s `real_items_load_and_item_023_declares_item_files_while_old_fixtures_hold_whole`: this file loads (fact 11).
- item 030's tests, once merged: judged from its file only (Limits); the RED re-checks them.

## Expected size

14 criteria, one test case each: 14 new cases, within the 20 this item allows, and no changed case (601 locked cases at 63da25a, plus item 030's). Criterion 12 is a control that passes before the GREEN; criterion 14's last part is a control inside a failing case. Budget per criterion:
- criteria 1 to 4 (`orq-core`, `start_areas`): 1 each (4);
- criterion 5 (`orq-adapter-git`): 1 (1);
- criterion 6 (`orq-adapter-item-files`): 1 (1);
- criteria 7 to 9 (`orq-cli`, fix 1): 1 each (3);
- criteria 10 to 12 (`orq-adapter-journal`, fix 2): 1 each (3);
- criterion 13 (`orq-adapter-journal`, fix 3): 1 (1);
- criterion 14 (`orq-cli`, fix 2): 1 (1).

That is 14 cases. If the RED splits criteria 1, 4, 10 and 12 into two cases each, at most 18, still within 20. The core criteria run on fakes; criteria 10 to 12 on a fake clock; criteria 7, 8, 9 and 14 run the real binary with fakes, a few seconds each (criterion 14 waits about 1 s for orq's 20 tries). If the RED cannot cover a criterion within its budget, it stops before `shipcraft red` and reports.
