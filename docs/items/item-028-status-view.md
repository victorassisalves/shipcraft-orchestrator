# Item 028: orq status, the read-only queue view (0.2 Flow)

Area: cli, queue

`orq status <file> [--json]` shows each queue entry's state and each limit as used and allowed. It takes no lock a run waits for, writes no file and never fetches.

Status: draft by Claude for the RED, revised after four reviews (contract, testability, interface, failure). Victor delegated the delivery of the 0.2 items autonomously. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the command is `orq status <file> [--json]`, with its own usage line. A queue file that cannot be read or is not valid is refused with item 024's three lines, unchanged, on stderr, with nothing on stdout (also with `--json`). Exit codes: 0 with the view, 1 with a refusal, 2 with the usage line. A project folder that exists but is not a git checkout does not refuse the view: it is shown, and its entries wait.
- choice 2: `RunLockProbe`, a new read-only port in a new `orq-core` module `status.rs`, implemented by `JournalFiles`. It never creates, writes or takes an exclusive lock. It tries a shared lock once, and drops it at once, only when the run lock's text is not empty, because `RunLock::acquire` refuses a run that meets any lock (fact 5). The view does not probe a worktree's run lock when that item's item lock is held or cannot be read: the item already counts as running, and a `--queue` run takes its item lock before its run lock, so the view never tries a run lock that a `--queue` run of that item is about to take after the view saw its item lock held.
- choice 3: one core function, `gather_project`, reads one project's facts through ports only: `VcsRead::root`, `Worktrees::list` and `worktree_git_dir`, `VcsDirs`, a new `ItemBranches` port (one `git for-each-ref`), item 019's `JournalReader`, `RunLockProbe`, item 027's `ItemLocks::probe` and `ItemSource`. It builds exactly one `ItemFacts` per item. Row 6 (the old layout) is the main record of `git worktree list`.
- choice 4: it uses item 027's recorded areas exactly as item 027's open decision (b) proposes: the item lock's areas count when the item lock is held, or when the item lock and the run lock are both free and the item's last start row is at or after the text's `since`; else the item holds the whole project (`held_areas`). If Victor takes item 027's simpler alternative instead ("use the text whenever both locks are free"), criterion 1's `None` bullets for a free lock and criterion 21's third bullet change, and this item is revised before its RED.
- choice 5: a project the view cannot read (not a git checkout, a linked worktree, a journal it cannot read or with lines it skipped, a main run lock it cannot read) sends no `ProjectFacts`. Its entries still get item 027's item-lock probe (item locks live in `<file>.orq/items/`, not in the project), so a held one shows `running`. While any project cannot be read, overall work in progress is unknown, and one pure core function, `plan_queue_failing_closed`, plans with an overall limit of 0: nothing starts fresh, resumes still run (item 022's Limits). `orq status` and item 030 call that same function.
- choice 6: the JSON document is `{"schema": "orq-status", "version": 1, ...}` with at least the keys and types of Behavior's table. As item 019 says, a later item adds keys under version 1 and bumps the version only for a change that breaks a reader. Its check is a test that asserts each table key with its type. No JSON Schema file and no validator dependency.
- choice 7: the view prints a fixed last line, `stale base: not checked; orq status never fetches`, and each JSON project has `"stale_base": "not_checked"`. It never fetches; item 031 adds the check against the last fetched `origin/main`.
- choice 8: it inherits item 027's open decision (a): spec-05 says `orq status` "takes no lock". This view takes shared locks for one read: always on an item lock that exists (item 027's `probe`), and on a run lock or a slot only when its text is not empty.
- choice 9: `SlotProbe`, a new read-only port implemented by `SlotFiles`, with the same rule as choice 2. `probe_slot` and item 025's `judge` share one private helper for the holder line, the own-pid rule, the `/bin/kill` status rule and the session probe. A slot it cannot judge counts as used. `SlotState` is a struct with private fields, constructors and getters, so it can grow.
- choice 10: the text is one line per entry in the file's order, with fixed templates, no time and no value that changes between two reads of the same facts. Texts from outside orq are printed with control characters dropped.
- choice 11: the core holds the ports, `held_areas`, `gather_project`, `plan_queue_failing_closed`, `status_view` and the text (`Display`); the adapters hold the three probes; `orq-cli` holds the arguments, the wiring (`gather_queue`) and the JSON, as item 019 does.
- choice 12: additive only. No locked test changes. No new crate, no new dependency, no `Cargo.toml`, `Cargo.lock` or blueprint change. `orq run`, `orq report` and their usage lines do not change. `StatusPorts::new` never gains an argument and `ProjectGit` never gains a supertrait (Choices 12).
- choice 13: a project folder that does not exist refuses the whole file with item 024's lines, because the view reuses item 024's reader unchanged. This differs from the task's wording ("a project path that is missing ... is shown"): open decision (d).

Open decisions for Victor, raised in the PR:
- (a) choice 8, as item 027's (a). The GREEN edits spec-05's `orq status` line to "`orq status` takes no lock a run waits for: it may hold a shared lock for one read; until item 031 it does not check the stale base and says so", spec-05 criterion 25's "validates against its schema" to "passes the check of its schema table (item 028)", and spec-04's line and criterion (Behavior, "The command line").
- (b) the run lock window (Limits). A run ended by SIGINT, SIGTERM or SIGHUP keeps its run-lock text, as does one ended by SIGKILL (item 012 choice 5: the signal watcher exits without `release`). So every worktree a signal interrupted, the case spec-05 criterion 10 resumes, has a non-empty text on a free lock, and the view tries a shared lock there. A run whose `acquire` falls in that try is refused once, naming the interrupted run's pid. Choice 2 removes the window for a `--queue` run whenever the view sees its item lock held, and narrows it otherwise; a hand run without `--queue`, a run in the project checkout, and a `--queue` run that takes its item lock just after the view's item-lock probe stay exposed. The fix that closes it, item 027's retry on a reader in `RunLock::acquire`, changes item 012's adapter; this item proposes it as its own small item before item 030, which gathers at every plan.
- (c) choice 5's fail-closed rule: while one project of the file cannot be read, nothing fresh starts in any project. A torn journal line (SIGKILL or power loss during an append) stays in the journal for good (`write_row` only adds a newline after it), so that freeze lasts until a person fixes the line. The alternative is to keep a journal problem inside its own project.
- (d) choice 13: one moved project folder hides the view of every other project. Showing that project as "cannot be read" instead needs a reader mode of item 024 that keeps such a project (additive), which item 030 also needs for spec-05 criterion 20.

The file is `docs/items/item-028-status-view.md`, so the branch is `item/028-status-view`.

From spec-05 (the queue, limits and area lock, 0.2 Flow), its sections "`orq queue` and `orq status`", "In progress, done, and waiting for a person" and "Areas", its criteria 4 to 11 and 25 in view form, and the 0.2 slicing row for item 028, which this item follows and which is not in the repository ("`orq status <file> [--json]`: `RunLockProbe` (read-only: never creates, try and drop), item-lock probe, fact gathering (worktrees, row 6, branch, journal last rows under the common dir, frozen areas from item-lock text), planner output as text and versioned JSON. No stale-base check yet. Criteria 4 to 11 and 25 in view form. Depends on 022, 024, 027"). Also from spec-04 (`orq status`, every JSON output has a schema version, exit codes, three-line refusals), ADR-004 (ports and adapters), ADR-007 (process state outside git), item 012 (the run lock and its holder line, its Limits: "`orq status` and `orq report` need to read the journal and the lock without writing"), item 017 (`<main checkout>.orq/item-<id>` and its row 6, the old layout), item 019 (`JournalReader`, the JSON in `orq-cli`, its versioning rule), item 022 (the planner and its Limits for this item), item 023 (`ItemSpec::areas` and its Limits for this item), item 024 (`QueueFile`, `QueueSpec::folder()`, its refusals), item 025 (the slot files and their Limits for this item), item 026 (its Limits for this item) and item 027 (the item lock, its `probe` and its choice 11).

Items 001 to 026, 029 and 034 are merged on main (v0.4.0 holds up to item 024; v0.5.0, which `git tag --contains e12a293` lists, holds item 026). Item 027 merged after this item was drafted (7272f8e, PR 39), with its Frozen interface unchanged; the measured facts below were taken at 9f1046b, the commit before it. This item builds on item 027's Frozen interface exactly as `docs/items/item-027-item-lock.md` writes it (`ItemLocks` with `probe`, `ItemLockState`, `ItemHolder`, `ItemLockFiles`), now real code on main: the RED uses it and stubs none of it.

Today a person who wants to know what the queue would do reads worktrees, branches, journals and lock files by hand. This item adds the read-only view. `orq status <file>` reads the queue file, gathers each project's facts without writing anything, runs the planner, and prints one line per Now, Next and Later entry with its state, and each limit as used and allowed. `--json` prints the same as one versioned JSON document.

## Discovery card

- Problem:
  - spec-05's rules meet in one decision (item 022), but nothing gathers its facts yet. Item 030's queue loop needs the same gathering and the same fail-closed plan, so they must be right and tested once.
  - A person cannot see why an item waits, who holds an area, or which slot is taken. Item 025's Limits ask for a view that shows each slot's holder text and probe result, and item 023's asks it to show areas.
  - Reading must not disturb runs. Item 012's run lock refuses a run that meets any other lock (fact 5), and `git status` can rewrite the index. The view must avoid both.
- Success signal, with the real binary, real git and locks the test holds:
  - with three Now items of `p1` whose areas are `a`, `a` and `b`, `orq status <Q>` prints `now p1 901: can start (fresh); areas a`, `now p1 902: waits: shares area a with item 901; areas a` and `now p1 903: can start (fresh); areas b` (spec-05 criterion 4 in view form);
  - two runs of `orq status <Q>` print the same bytes, every path under the case folder keeps its kind, mode, bytes and modification time, and no git call fetches or writes (spec-05 criterion 25);
  - `orq status <Q> --json` passes the schema check of Behavior's table.
- Out of this item:
  - the stale-base check (item 031). The view says it is not checked;
  - `orq queue`, its children, `started_here`, its notices and its exit rule (item 030). The view passes no `started_here`;
  - a listing of `<file>.orq/items/` (item 027's Limits give it to item 030). Without it, a `--queue` run of an item that is not in the file, before its run lock and its branch exist, is not seen (Limits). `gather_queue` takes extra ids so item 030 can pass them;
  - a live-session fact (item 022's Limits): an item whose session lives on after its run died shows as its worktree says;
  - showing a run that waits on a slot or its notice (item 026's Limits): no file records a wait; slots show only held, orphan, free or not judged. Item 030, which owns the children's logs, shows it;
  - changing `RunLock::acquire` (open decision (b));
  - the discovery card gate, the inbox and the board (later 0.2 specs).
- Process:
  - The RED writes five new test files: `crates/orq-core/tests/status_view.rs`, `crates/orq-adapter-journal/tests/run_lock_probe.rs`, `crates/orq-adapter-journal/tests/slot_probe.rs`, `crates/orq-adapter-git/tests/item_branches.rs` and `crates/orq-cli/tests/status.rs`. `status.rs` in `orq-cli` reaches the shared fixtures as `report.rs` does: `#[path = "fixtures/run_support.rs"] #[allow(dead_code)] mod support;`.
  - A new module `crates/orq-core/src/status.rs` holds the frozen items: the constants, the three ports, `ProjectGit` with its blanket impl, `SlotState`, `StatusPorts` and the getters in full; `held_areas`, `gather_project`, `plan_queue_failing_closed`, `ProjectView::facts`, `ItemStatus::facts`, `StatusView`'s counts, its `Display` and `status_view` as stubs. `crates/orq-core/src/lib.rs` gains `mod status;` and `pub use status::*;` right after item 027's `pub use item_lock::*;`.
  - Stubs in the adapters: `impl RunLockProbe for JournalFiles` in `crates/orq-adapter-journal/src/lib.rs` right after item 027's `pub use item_locks::ItemLockFiles;`, `impl SlotProbe for SlotFiles` at the end of `crates/orq-adapter-journal/src/slots.rs`, `impl ItemBranches for GitCli` at the end of `crates/orq-adapter-git/src/lib.rs`.
  - The RED changes nothing in `orq-cli/src`. Before the GREEN, `orq status` is an unknown command, so it prints `orq run`'s usage line and exits 2, and every binary criterion fails.
  - The RED changes no `Cargo.toml`, `Cargo.lock` or `architecture/blueprint.toml`. orq runs `shipcraft red` and commits `test: RED for item 028`, or the RED commits the tests, the stubs and the lock together.
  - The GREEN edits spec-04's and spec-05's lines (open decision (a)).

## Measured for this item

Checked on 2026-12-07 (UTC) on macOS (Darwin 27.2.0) with git 2.54.0 (Apple Git-157), rustc and cargo 1.99.1, in throwaway repositories, a scratch crate and a scratch copy of the tracked files at 9f1046b (`git archive`), with their own target folder, all deleted afterwards. Nothing ran in the real checkout but reads and fact 12's `cargo test --offline` with a scratch target folder. No agent, `gh` or `shipcraft` ran.

1. git reads write nothing. In a throwaway repository with a linked worktree `p1.orq/item-901`, a branch `item/902-b` and `item/903-c` checked out in the main checkout, these ran after a stamp file: `git worktree list --porcelain -z`, `git show-ref --verify --quiet refs/heads/item/902-b` (exit 0) and `refs/heads/item/904-x` (exit 1), `git rev-parse --path-format=absolute --git-common-dir --git-dir` in both checkouts, `git symbolic-ref --quiet HEAD`, and `git for-each-ref --format=%(refname) refs/heads/item/`. `find -newer <stamp>` listed no file under the repositories. `git status` was not run: it may refresh the index, so this item never calls `VcsRead::changed_paths`.
2. `git worktree list --porcelain -z` printed the main checkout's record first, `worktree <p1>`, `HEAD <sha>`, `branch refs/heads/item/903-c`, then the worktree's `worktree <p1>.orq/item-901`, `branch refs/heads/item/901-readme-word`. The paths were the canonical ones (`/private/tmp/...`). In the worktree, `--git-dir` printed `<p1>/.git/worktrees/item-901` and `--git-common-dir` `<p1>/.git`. So item 017's row 6 (the old layout) is the main record's branch, and no `current_branch` call is needed.
3. In a plain folder under the ceiling, `git rev-parse --show-toplevel` and `git worktree list` both exit 128 with `fatal: not a git repository (or any of the parent directories): .git`. `GitCli::root` turns it into `Failed { what: "git rev-parse", detail: "<path> is not the top folder of a git checkout: fatal: not a git repository (or any of the parent directories): .git" }` (`crates/orq-adapter-git/src/lib.rs` 161 to 195).
4. `git for-each-ref --format=%(refname) refs/heads/item/` printed `refs/heads/item/901-readme-word`, `refs/heads/item/902-b`, `refs/heads/item/903-c`, sorted, exit 0; with no match it printed nothing, exit 0.
5. A reader makes a run refuse. A scratch crate on `orq-adapter-journal` at 9f1046b held `try_lock_shared` on an empty `run.lock` and called `JournalFiles::acquire`: `Ok(Some(RunHolder { pid: None, item: None, since: None, .. }))`, which `locked` turns into "another run holds the lock" (`crates/orq-core/src/pr/journaled.rs` 77 to 80). After the reader dropped its lock, `acquire` gave `Ok(None)` and wrote `{"item":"901","pid":<pid>,"since":"2026-12-06T14:03:07.120Z","v":1}` and a newline. After `release`, the text was empty (`release_file` runs `set_len(0)`). So a held run lock always has a text, except in the instant between `try_lock` and the write. A run that ends normally, or is refused inside `locked`, empties the text. A run ended by SIGINT, SIGTERM or SIGHUP keeps it: `watch_signals` "never releases the run lock: the exit does" (`crates/orq-cli/src/main.rs` 151) and ends in `std::process::exit` (item 012 choice 5); so does one ended by SIGKILL. So every worktree a signal interrupted has a non-empty text on a free lock (open decision (b)). Slots differ only in that their release also empties the text (`slots.rs` 145 to 149).
6. `/bin/kill -s 0 -- <pid>`: exit 1 for a pid that does not exist, exit 0 for the shell's own pid, and exit 1 with `Operation not permitted` for pid 1. So item 025's group probe reads a process of another user as gone. The slot probe inherits that (Limits).
7. Code that writes and is therefore not reused (reads at 9f1046b):
   - `queue_refusal` (`crates/orq-cli/src/main.rs` 552 to 608) creates `<file>.orq`. The view calls `QueueFile::new().read` itself.
   - `JournalFiles::acquire` runs `create_dir_all` and opens with `create(true)`. `SlotFiles::judge` (`slots.rs` 38 to 107) opens with `create(true)` and takes an exclusive lock.
   - `VcsRead::changed_paths` runs `git status`.
   - Safe from writes: `JournalReader::read` (item 019: opens read-only, `Ok(None)` when missing), item 027's `ItemLocks::probe`, `Worktrees::list` and `worktree_git_dir`, `VcsRead::root`, `VcsDirs::git_dir` and `common_dir`. Not safe from waiting: `JournalReader::read` calls `File::open` and `read_to_end` with no kind check (journal `lib.rs` 578 to 593), and item 025's session probe reads `<session dir>/orq/session.json` the same way (`crates/orq-adapter-agent/src/lib.rs` 447 to 456), so a FIFO there blocks and a device file reads without end (Limits).
8. Item 024's reader refuses a project path that is not an existing folder (`queue_file.rs` 314 to 325: `projects.<name>.path ... is not an existing folder`). So a missing project path is a refusal of the whole file (exit 1, item 024's lines), and only a folder that exists but is not a git checkout reaches the view (choice 13). Entries come in the order Now, Next, Later, each in file order (`queue_file.rs` 410 to 452). A list left out is empty. Item 024's bounds are 1 to 2 for a project's `wip` and 1 to 4 for `limits.wip`, so a file never gives 0.
9. The planner (`crates/orq-core/src/queue.rs`): a stopped worktree's held areas block a fresh item of the same project (step 12 filters holders only for a resume); a merge of repeated `ItemFacts` takes rows from the first copy only (`merge_item`), so one `ItemFacts` per item; `QueuePlan::in_progress()` lists the items held before any entry, sorted by project and id; an entry of a project with no `ProjectFacts` is `Waits(NoFacts)`. Step 14 compares `used >= limits.wip`, so an overall limit of 0 gives every fresh entry that reaches it `OverallLimit`, and a resume skips steps 13 and 14 (item 022's Limits: "an overall limit of 0 starts nothing fresh, and resumes still run").
10. The draft's frozen interface (before this revision) compiled in the scratch copy at 9f1046b, with item 027's stubs written from its Frozen interface and this item's stubs; `cargo fmt` and `cargo clippy --workspace --all-targets --offline --locked -- -D warnings` were clean, and `orq-arch`'s 8 cases passed. `&GitCli` coerced to `&dyn ProjectGit`, one `&JournalFiles` served as both `&dyn JournalReader` and `&dyn RunLockProbe`, and `&SlotFiles` coerced to `&dyn SlotProbe`. Not compiled after the revision: `SlotState` as a struct, `plan_queue_failing_closed`, `StatusPorts`' builder rule, `StatusView::folder`, and the getters `run_lock_error` and `item_file_error`. They use only types the compiled version used; the RED's stubs are the check.
11. At 9f1046b the locked cases are 552 (`#[test]` in `crates/*/tests/*.rs`); item 027 adds 20, so 572 once it merges. `grep` finds no locked test that runs `orq status` and no `RunLockProbe`, `SlotProbe`, `ItemBranches`, `ProjectGit`, `StatusView`, `ProjectView`, `ItemStatus`, `StatusEntry`, `SlotState`, `held_areas`, `gather_project`, `plan_queue_failing_closed` or `status_view` under `crates`. `ProjectStatus` exists (`lib.rs` 266), so the view's type is `ProjectView`.
12. This file, saved as `docs/items/item-028-status-view.md`, passed `cargo test -p orq-adapter-item-files --test item_areas real_items` (run again on the final text).
13. The CLI fixtures through the real parsers (a scratch test in the copy): twelve rows written as `run_resume.rs`'s `start_row` and `end_row` build them (`refused`, `failed`, `wrong_test`, two `interrupted` ends with attempt 2, phase `fix`) read through `JournalReader::read` with `skipped()` `[11]` at first: a `fix` start row needs `reason` and `head` (item 015). With `"reason":"review","head":"68d2538787714139583150e290eeaac5d4742506"` added to fix start rows, `skipped()` was empty and 12 rows came back. `# Item 901: w\n\nLane: mechanical\nArea: a\n` loaded through `ItemFiles::load` with areas `a`, and without the `Area:` line, whole. A queue file with `[projects.p1]`, a `path`, and `[queue]` with `now`, `next` and `later` and no `[limits]` read through `QueueFile` with `QueueLimits::new(2, 2, 1)`, its two entries and its canonical path, and made no `q.toml.orq`. `AgentCli::new()` only stores its fields (`crates/orq-adapter-agent/src/lib.rs` 110 to 118).
14. The run lock's holder parse (`holder`, journal `lib.rs` 429 to 455) accepts any non-empty item without control characters, so `"item":"../x"` or `"/dev/zero"` parses. `ItemFiles::load` treats an id with `/` or ending in `.md` as a path and joins it to the project (`crates/orq-adapter-item-files/src/lib.rs` 227 to 235). So step 7 checks the item id before it uses it.
15. `GitCli::worktree_git_dir` builds a `GitCli` on the worktree path, and `run` starts by canonicalizing that path (`crates/orq-adapter-git/src/lib.rs` 47 to 58, 557 to 563): for a prunable worktree, whose folder is gone, the call is `Err`. `GitCli::run` passes its arguments as given, with no `-C` or `-c` before them, so a shim on PATH sees the subcommand as its first argument.
16. `judge` treats a `/bin/kill` ended by a signal (`status.code()` `None`) as not judged (`slots.rs` 88 to 92, item 025 choice 4).

Read in full for this item: spec-04, spec-05, items 019 (first half), 022 (Limits and planner code), 025 (Limits and slot code), 026 (Status and Limits), 027 (all), ADR-004, ADR-007, ADR-009 (heads), the blueprint, and the code named above. Only grepped: the roadmap, the PRD, spec-01 to 03, items 012, 013, 017 (rows) and 020 (structure).

Not measured: Linux's `flock` and git there (CI, ubuntu, is the check); the GREEN's code; a real `orq status` on this repository's queue file, which does not exist yet.

## Choices

1. The command line.
   - `orq status <file> [--json]`. `--json` may come anywhere after `status` and may repeat. Any other argument that starts with `-` is a usage error. Exactly one positional argument.
   - Usage errors print `orq: usage: orq status <file> [--json]` and exit 2, as item 019 does for `orq report`. `USAGE` and `REPORT_USAGE` do not change.
   - The file is read with `QueueFile::new().read`. A `QueueRefused` prints its refusal unchanged on stderr, nothing on stdout (also with `--json`: a script reads the exit code first), and exits 1. So a missing file, a file that is not valid, a limit out of bounds and a missing project path give exactly item 024's lines (fact 8, choice 13).
   - Otherwise the view is printed and the exit is 0, also when a project cannot be read: the view shows why.
   - `ORQ_SESSION` does not matter: the view writes nothing, so a session may run it.
   - No signal handler is installed. No read waits on a lock (Limits name the reads that can wait on a special file).
2. `RunLockProbe`, read-only (open decision (b)).
   - It lives in `orq-core`'s new `status.rs` and is implemented by `JournalFiles`, beside the run lock it reads, which item 012's Limits asked for. It reuses the adapter's private `holder(path, text)` parse and does not copy it.
   - It opens `<git dir>/orq/run.lock` read-only. A missing file or folder is free; it creates nothing.
   - An empty text is free, and no lock is tried. A run that holds the lock wrote its text right after its `try_lock` (fact 5).
   - A non-empty text: one `try_lock_shared`, dropped at once. `WouldBlock` means a run holds it, and its holder is the text as `acquire` reads it. `Ok` means a run that ended without emptying it (a signal, fact 5) left its text.
   - `gather_project` does not call it for a worktree whose item lock is held or cannot be read (choice 2 of the Status). A `--queue` run takes its item lock before its run lock (item 027 choice 2), so a `--queue` resume never meets the view's try once the view has seen its item lock held.
   - Rejected: always trying a shared lock (every view would put each free run lock in a reader's hands for a moment, fact 5); reading only the text and probing its pid with `kill -0` (a pid reused by a process of the same user would look like a run until that process ends, which would block a resume for as long, fact 6); changing `acquire` to retry on a reader (a behavior change of item 012's adapter, open decision (b)).
3. Fact gathering, per project, through ports only (ADR-004), in `gather_project`.
   - git: `root()` must succeed; `Worktrees::list()` must have records; its first record must be the project (`root()`), else the project is a linked worktree and cannot be read (item 024's Limits). `W(<id>)` is the first record's parent joined with `<its file name>.orq/item-<id>`, as item 017 builds it.
   - In progress (spec-05): a record whose path is `W(<id>)` is the item's worktree; the first record's branch `item/<id>-<slug>` is the old layout (item 017's row 6); a run lock held in the project's git dir names its item; a run lock held in `W(<id>)`'s own git dir (`worktree_git_dir`) belongs to `<id>`; item 027's `probe` gives the item lock.
   - The branch fact is any local branch `item/<id>-...` from `ItemBranches` (one `git for-each-ref` per project). It does not need the item file, so an item whose file is gone still shows its branch.
   - Journal rows come from `JournalReader::read(common dir)`, read without the journal's lock (item 019). Missing is no rows.
   - Which items: every entry's item of the project, every `W(<id>)` record, the old layout's item and the item a held run lock names. Each gets exactly one `ItemFacts`, sorted by id (fact 9).
   - Declared areas come from the project checkout's item file. A file that cannot be loaded gives `Areas::whole()` and a note; the facts are kept (item 023's Limits).
   - Recorded areas follow choice 4.
   - The view does not check for `.shipcraft.toml` (item 024 hands "a git checkout with Shipcraft" to this item and the child). The child refuses such a project (item 001), so its entry shows `can start` until that run is refused (Limits).
   - Rejected: `VcsRead::current_branch` for row 6 (one more call, and a detached HEAD is an error there, while the record already names the branch); `branch_exists` with the item file's slug (an item with no readable file would look fresh); reading the main checkout's run lock only (a `--worktree` run locks its worktree's git dir, item 017).
4. The recorded areas rule, item 027's choice 11 and open decision (b), as `held_areas`, pinned by its own cases. Rows of other items are ignored. A text whose lock is free counts only when no run holds the run lock and a start row of the item was written at or after its `since`, so a text left by a run refused before its first start row fails closed.
5. A project the view cannot read.
   - Its problem is printed. It sends no `ProjectFacts`, so the planner gives its entries `Waits(NoFacts)`, shown as "project <name> cannot be read". Its entries' items still get item 027's item-lock probe; an entry whose item lock is held or cannot be read shows `running`. It is not in `in_progress()`, which is the planner's.
   - Its items in progress are not all known, so the overall count is unknown. `plan_queue_failing_closed` then calls `plan_queue` with `QueueLimits::new(0, sessions, runners)`: every fresh entry that reaches the overall limit waits, and resumes still run (fact 9). The view shows that wait as "overall work in progress unknown" and keeps the file's limit in its limits line. Because the rule is inside the plan, a cancelled start holds no area and counts toward no limit for later entries.
   - `orq status` and item 030 call the same `plan_queue_failing_closed`, so the view and the loop never disagree (item 022). Rejected: rewriting the entries after the plan (item 030 would copy the rule, and cancelled starts would still hold areas); a new `ProjectFacts::with_unreadable_journal` flag in the planner (item 022's Limits name it; it changes merged item 022's steps and needs planner cases of its own).
   - A journal with skipped lines is not planned from (item 022's Limits). The problem tells the person what to do.
   - An item lock that cannot be read makes its item held and running, with the whole project (fail closed), and the line names the error. A worktree's run lock that cannot be read does the same for its item only (`run_lock_error`); the main checkout's run lock, whose item is not known, makes the project unread.
6. The JSON.
   - `orq-cli` builds it from the view's getters with `serde_json`, as `report_json` does. The core has no JSON.
   - `schema` and `version` come first in meaning, not in bytes: serde_json sorts keys (item 019 fact 10).
   - Every object has at least the keys of Behavior's table, with those types. As item 019 says, a later item adds keys under version 1 and bumps the version only for a change that breaks a reader (a key removed, or its type or meaning changed). Readers ignore keys they do not know.
   - The check is a test that walks the document and asserts each table key with its type. spec-04's "validates against its schema" becomes "passes the check of its schema table". A JSON Schema file would need a validator crate, which is a new dependency.
   - The stale base is per project (spec-05, item 022's `ProjectFacts::with_stale_base`): each project object has `stale_base`, always `"not_checked"` in this item.
   - The JSON moves to a shared entry-layer library when the MCP server comes (ADR-004); until then only `orq-cli` emits it.
7. The stale base. The view never runs `git fetch` or any git command that writes. It prints `stale base: not checked; orq status never fetches` as its last text line. Item 031 prints this line only while no project was checked (no `origin` remote or no fetched `origin/main`, spec-05) and adds its own wording and other `stale_base` values for checked projects. Every fixture of this item has no fetched `origin/main`, so its pinned texts stay true after item 031.
8. Locks (open decision (a)): item 027's `probe` takes a shared lock for one read on every item lock file that exists. The run lock and slot probes do so only on a non-empty text. None takes an exclusive lock, none blocks, none creates a file.
9. The slots.
   - `SlotProbe` is implemented by `SlotFiles`, which already knows the file names and the holder line. It reads `<F>/<kind>-<index>.lock` for each index from 1 to the limit, and gives each state its path.
   - Missing or empty: free, with no lock tried. Not empty: one `try_lock_shared`. `WouldBlock`: held, with the pid and session dir of its holder line when it is one. `Ok`: the text of a run that ended without emptying it; item 025's group probe and session probe then say whether its group or its session lives (orphan, and which) or not (free).
   - A text that is not a holder line is "cannot be judged" and counts as used (fail closed), with item 025's detail.
   - `probe_slot` and `judge` share one private helper in `slots.rs` that holds `holder_line`, the own-pid rule, the `/bin/kill` status rule (a `kill` ended by a signal is not judged) and the session probe. `judge`'s behavior does not change.
   - A view's shared try on a slot can make a concurrent `try_take` treat that slot as taken for one poll (Limits).
   - `SlotState` has private fields, constructors (`free`, `held`, `orphan_group`, `orphan_session`, `unjudged`) and builders (`with_session_dir`, `with_path`), so later items add getters, never fields that tests build.
10. The text. One line per entry, in the planner's order (the file's: Now, Next, Later). Fixed templates (Behavior). No time, no count that changes between two reads of the same facts, so the same facts give the same bytes (spec-05 criterion 25). Texts from outside orq (paths, branch names, problems, details) are printed with control characters dropped, as `orq report` does; the JSON keeps them.
11. Where the code lives. Core: ports, `held_areas`, `gather_project`, `plan_queue_failing_closed`, `status_view`, the view's `Display`, and the names the JSON uses (`StatusEntry::list`, `SlotState::name`), so the CLI matches no `#[non_exhaustive]` enum but `JournalRow`. Adapters: the three probes. CLI: arguments, the wiring as one private function `gather_queue` that item 030 reuses, and the JSON. ADR-004's "one command interface" holds: a later board or MCP server calls the same `gather_project` and `status_view`.
12. Additive only. Every new public item is new; no existing signature or behavior changes. `ProjectStatus` exists, so the view's type is `ProjectView`. `StatusPorts::new` never gains an argument, and `ProjectGit` never gains a supertrait. A later port (item 031's stale-base read, or a live-session fact) comes in through an optional builder, `StatusPorts::with_<port>(self, &'a dyn <Port>) -> Self`; without it, `gather_project` behaves as in this item (the stale base stays not checked and `facts()` never calls `with_stale_base()`). `ProjectView`, `ItemStatus` and `SlotState` gain getters, never new constructor arguments.
13. A missing project path. Item 024's reader refuses it, and the view reuses that reader unchanged (fact 8). A path removed after the read shows as `cannot be read: git rev-parse failed: ...` (step 2). Open decision (d).

## Behavior

### `held_areas` (`orq-core`, pure)

`held_areas(item_lock, run_lock, rows)`:
- `None` when `item_lock` is `None` or has no holder.
- With holder `h`: `Some(h.areas().clone())` when `item_lock.held()`; else, when `run_lock` is false and the last `JournalRow::Start` of `rows` whose item is `h.id()` has `at() >= h.since()`, `Some(h.areas().clone())`; else `None`.

### `gather_project` (`orq-core`)

`gather_project(project, ids, ports)` returns a `ProjectView` with `name()` = `project.name()`, `wip()` = `project.wip()` and `path()` = `project.path()` (an empty path when `None`). `<x>` below is a text with its control characters kept; the text output drops them. `tool(e)` is: for `Failed { what, detail }`, `<what> failed: <detail>`; for `Missing { program }`, `<program> is not installed or not on PATH`; for `Refused(r)`, `r.what()`; for any later variant, `format!("{e:?}")`. An item id is 1 to 40 of `a` to `z`, `0` to `9` and `_`, first a letter or a digit.

Steps, in order. A step that sets a problem stops: the view has that `problem()`, `facts()` is `None`, and `items()` has one `ItemStatus` per id of `ids` (each once, sorted) with only its item lock: `item_locks.probe(<name>, <id>)` as in step 11's item-lock bullet, `areas()` whole, and every other getter empty, `None` or false. No `load` is made for it.
1. `project.path()` is `None`: problem `the queue file gives no path for project <name>`.
2. `git.root()`: `Err(e)`: problem `tool(e)`. Let `R` be the path.
3. `git.list()`: `Err(e)`: problem `tool(e)`. No record: `git worktree list listed no worktree`. The first record's path `K` is not `R`: `<R> is a linked worktree of <K>; list the main checkout in the queue file` (paths with `display()`).
4. `git.item_branches()`: `Err(e)`: problem `tool(e)`.
5. `git.git_dir()` and `git.common_dir()`: `Err(e)`: problem `tool(e)`.
6. `journal.read(<common dir>)`: `Err(e)`: problem `the attempt journal cannot be read: <detail>` (`<detail>` is the `Failed` detail, else `tool(e)`). `Ok(Some(read))` with `read.skipped()` not empty: problem `the attempt journal <read.path()> has lines orq cannot read: <n>, <m>; once no orq run is going, a person fixes or removes those lines` (the line numbers joined by `, `). `Ok(None)`: no rows.
7. `run_locks.probe_run_lock(<git dir>)`: `Err(e)`: problem `tool(e)`. `Ok(Some(h))` with `h.item()` `Some(i)` and `i` an item id: item `i` has that run lock. With `h.item()` `None`, or not an item id: the old layout's item (step 8) has it; with no old layout, problem `a run holds <h.path()> and its holder line is not one orq can read`.
8. The old layout: the first record's branch, when it starts with `item/` and the part between `item/` and the first `-` after it is an item id. That id is the old layout's item.
9. Worktrees: each record but the first whose path's parent is `K`'s parent joined with `<K's file name>.orq`, and whose file name is `item-<id>` with `<id>` an item id. Each gives its id a worktree fact. Its run lock is read in step 11.
10. The ids: `ids`, the worktrees' ids, the old layout's id and the ids that a run lock names, each once, sorted.
11. For each id, an `ItemStatus`, its bullets in this order:
    - `item_lock()`: `item_locks.probe(<name>, <id>)`'s `Ok(Some(state))`, else `None`. On `Err(e)`: `None`, and `item_lock_error()` is `tool(e)`.
    - The worktree's run lock: when step 9 found a record for the id that is not `prunable`, and `item_lock()` is not held, and `item_lock_error()` is `None`: `git.worktree_git_dir(<path>)`, then `run_locks.probe_run_lock(<that dir>)`. `Ok(Some(h))`: the id has that run lock, whatever `h.item()` says. An `Err(e)` of either: `run_lock_error()` is `tool(e)`. Otherwise neither is called.
    - `areas()`: `items.load(<id>)`'s `areas()`, or `Areas::whole()` when it fails, and then `item_file_error()` is `no item file docs/items/item-<id>-*.md` (`NotFound`), `several item files: <p1>, <p2>` (`Ambiguous`, paths joined by `, `), or `<path>: <detail>` (`Unreadable`). Otherwise `item_file_error()` is `None`.
    - `worktree()`: the record's path when step 9 found one, else `None`. `old_layout()`: id equals step 8's. `branches()`: every name of step 4 that starts with `item/<id>-`, in its order.
    - `run_lock()`: the holder of step 11's run-lock bullet or of step 7, else `None`. When both name the item, the worktree's.
    - `rows()`: the journal rows whose item is `<id>`, in file order.
    - `held_areas()`: `held_areas(item_lock(), run_lock().is_some(), rows())`, but `None` whenever `item_lock_error()` or `run_lock_error()` is `Some`.
12. `ItemStatus::facts()`: `ItemFacts::new(<id>)` with `with_areas(areas())` and `with_rows(rows())`, plus `with_worktree()` when `worktree()` is `Some`, `with_old_layout()` when `old_layout()`, `with_branch()` when `branches()` is not empty, `with_item_lock()` when `item_lock()` is held or `item_lock_error()` is `Some`, `with_run_lock()` when `run_lock()` or `run_lock_error()` is `Some`, and `with_recorded_areas(a)` when `held_areas()` is `Some(a)`.
13. `ProjectView::facts()`: `None` with a problem; else `ProjectFacts::new(<name>)` with each item's `facts()`, in id order. Never `with_stale_base()`.

`gather_project` calls no write method of any port (`Worktrees::add`, `remove`, `delete_branch`, `ItemLocks::take`), and none of `VcsRead::current_branch`, `branch_exists`, `changed_paths`, `changed_since`, `is_committed` or `Worktrees::holds`.

### `plan_queue_failing_closed` (`orq-core`, pure)

`plan_queue_failing_closed(entries, projects, facts, limits, started_here, unread)`: with `unread` false, exactly `plan_queue(entries, projects, facts, limits, started_here)`. With `unread` true, `plan_queue` with `QueueLimits::new(0, limits.sessions(), limits.runners())` instead of `limits`.

### `status_view` (`orq-core`, pure)

`status_view(spec, projects, sessions, runners)`:
- `unread` is true when any project of `projects` has a problem. "The first unread project" is the first such project.
- Calls `plan_queue_failing_closed(spec.entries(), spec.projects(), <the facts of each project with no problem, in the order of projects>, &spec.limits(), &[], unread)`.
- `in_progress()` is the plan's `in_progress()`.
- `wip_used()`: `None` when `unread`; else the length of `in_progress()`. `project_wip_used(n)`: `None` when no project of `projects` is named `n` or it has a problem; else how many `in_progress()` pairs have project `n`.
- `slots(kind)`: `sessions` or `runners` as given (index `k` is element `k - 1`). `slots_used(kind)`: how many have `name()` other than `free`.
- `entries()`: one `StatusEntry` per plan entry, in the plan's order, by this table. "Its `ItemStatus`" is the `ItemStatus` of the entry's item in the project view named by the entry's project, when there is one.

| planner state | `word()` | `start()` | `reason()` | `phase()` | `holder()`, `area()` | `text()` |
|---|---|---|---|---|---|---|
| `Running` | `running` | - | - | - | - | `running`, then ` (pid <p>)` with `<p>` the item lock holder's pid when its lock is held and has a holder, else the run lock holder's pid when known; with neither, `running` alone |
| `Waits(NoFacts)`, the project has a problem, and its `ItemStatus` has its item lock held or `item_lock_error()` set | `running` | - | - | - | - | as `Running` |
| `CanStart(Fresh)` | `can_start` | `fresh` | - | - | - | `can start (fresh)` |
| `CanStart(Resume)` | `can_start` | `resume` | - | - | - | `can start (resume)` |
| `Waits(OverallLimit { .. })` while `unread` | `waits` | - | `overall_unknown` | - | - | `waits: overall work in progress unknown, project <q> cannot be read` (`<q>`: the first unread project) |
| `Waits(UnknownProject)` | `waits` | - | `unknown_project` | - | - | `waits: unknown project` |
| `Waits(NoFacts)`, the project has a problem, otherwise | `waits` | - | `project_unread` | - | - | `waits: project <p> cannot be read` |
| `Waits(NoFacts)`, otherwise | `waits` | - | `no_facts` | - | - | `waits: no facts` |
| `Waits(NotInNow)` | `waits` | - | `not_in_now` | - | - | `waits: not in Now` |
| `Waits(StartedAlready)` | `waits` | - | `started_already` | - | - | `waits: started already` |
| `Waits(StaleBase)` | `waits` | - | `stale_base` | - | - | `waits: stale base` |
| `Waits(AreaHeld { holder, area })`, `area` `*` | `waits` | - | `area_held` | - | `holder`, `*` | `waits: shares the whole project with item <holder>` |
| `Waits(AreaHeld { holder, area })`, otherwise | `waits` | - | `area_held` | - | `holder`, `area` | `waits: shares area <area> with item <holder>` |
| `Waits(ProjectLimit { used, allowed })` | `waits` | - | `project_limit` | - | - | `waits: project limit, <used> of <allowed> in progress` |
| `Waits(OverallLimit { used, allowed })`, otherwise | `waits` | - | `overall_limit` | - | - | `waits: overall limit, <used> of <allowed> in progress` |
| `WaitsForPerson(Refused(p))` | `waits_for_person` | - | `refused` | `p` | - | `waits for a person: <p> ended refused` |
| `WaitsForPerson(Failed(p))` | `waits_for_person` | - | `failed` | `p` | - | `waits for a person: <p> ended failed` |
| `WaitsForPerson(WrongTest(p))` | `waits_for_person` | - | `wrong_test` | `p` | - | `waits for a person: <p> ended wrong_test` |
| `WaitsForPerson(OkEnd(p))` | `waits_for_person` | - | `ok_end` | `p` | - | `waits for a person: <p> ended ok` |
| `WaitsForPerson(TwoInterrupts(p))` | `waits_for_person` | - | `two_interrupts` | `p` | - | `waits for a person: <p> was interrupted twice in a row` |
| `WaitsForPerson(NoRows)` | `waits_for_person` | - | `no_rows` | - | - | `waits for a person: its worktree has no journal row` |
| `WaitsForPerson(BranchExists)` | `waits_for_person` | - | `branch_exists` | - | - | `waits for a person: branch <b> exists and has no worktree` (`<b>`: the item's `branches()` joined by `, `) |
| `WaitsForPerson(OldLayout)` | `waits_for_person` | - | `old_layout` | - | - | `waits for a person: branch <b> is checked out in the project checkout` (`<b>`: the first record's branch) |
| `Done` | `done` | - | - | - | - | `done` |

A dash is `None`. `<p>` is `Phase::name()` (`red`, `green`, `fix`). A later planner variant gives `word()` `waits`, `reason()` `unknown` and `text()` `waits: unknown state` (fail closed, never "can start"). The `StaleBase` row's text is not tested here; item 031 sets its final wording (spec-05 wants it to name `git -C <project> pull --ff-only`).

`StatusView`'s `Display`. Lines joined by `\n`, no newline at the end. `<areas>` of an `Areas` is `*` when whole, else its names joined by `,`. Every path, problem, branch, detail and item text is printed with its control characters dropped except tab.

1. `orq status of <spec.file()>`
2. `limits: work in progress <u> of <wip>, sessions <s> of <S>, runners <r> of <R>`: `<u>` is `wip_used()` or `?`; `<s>`, `<r>` are `slots_used`; `<wip>`, `<S>`, `<R>` are `spec.limits()`'s (the file's, also while `unread`).
3. For each project of `projects`, in order: with a problem, `project <name> <path>: cannot be read: <problem>`; else `project <name> <path>: work in progress <n> of <wip>`, where `<n>` is `project_wip_used` and `<wip>` is the `QueueProject::wip()` of `spec.projects()` with that name; when `<n>` > 0, followed by `: ` and, for each of its `in_progress()` items in order, `<id> (<held>)` joined by `, `. `<held>` is `*` for an old layout or when `held_areas()` is `None`, else `<areas>` of `held_areas()`.
4. For each slot whose `name()` is not `free`, sessions first, each kind by index: `slot <kind>-<k>: ` and `held by pid <pid>` (held with a pid), `held` (held without), `kept by pid <pid>, whose process group still runs` (`alive()` `group`), `kept by pid <pid>, whose session still runs` (`alive()` `session`), or `cannot be judged: <detail>` (unjudged); then `; session dir <session_dir()>` when set; then `; file <path()>` when set. `<kind>` is `SlotKind::name()`.
5. For each entry: `<list> <project> <item>: <text()>`, where `<list>` is `now`, `next` or `later`. When the entry has an `ItemStatus`: `; areas <areas of areas()>` when its project has no problem, then `; last <phase> <attempt> <outcome>` when `rows()` is not empty (the last row; `<outcome>` is `started` for a start row, else `AttemptResult::name()`), then `; item file: <item_file_error()>` when set, then `; item lock: <item_lock_error()>` when set, then `; run lock: <run_lock_error()>` when set.
6. `stale base: not checked; orq status never fetches`

The same arguments give equal values and the same text. The function reads nothing and writes nothing.

### `RunLockProbe for JournalFiles` (`orq-adapter-journal`)

`<L>` is `<git_dir>/orq/run.lock`, shown with `display()`. Errors are `Failed { what: "run lock", detail }`.
1. `symlink_metadata(<L>)`: `NotFound` (also when `<git_dir>` or `orq` is missing): `Ok(None)`. Not a regular file: `cannot read <L>: not a regular file`. Another error: `cannot read <L>: <io error>`.
2. `File::open(<L>)` (read-only). `NotFound`: `Ok(None)`. Another error: `cannot read <L>: <io error>`. The opened file's metadata not a regular file: the same "not a regular file" error.
3. Read at most 4097 bytes. A read error: `cannot read <L>: <io error>`. Empty: `Ok(None)`, and no lock is tried.
4. `try_lock_shared()`: `WouldBlock`: `Ok(Some(holder(<L>, <text>)))`, the adapter's own parse that `acquire` uses (pid, item and since when all three parse, else only the path). `Ok`: unlock, `Ok(None)`. Another error: `cannot read <L>: <io error>`.
5. The file is closed before the return. Nothing is created, written or exclusively locked, and the instance's state is not touched.

### `SlotProbe for SlotFiles` (`orq-adapter-journal`)

`<p>` is `<F>/<kind>-<index>.lock`, shown with `display()`. Every state `probe_slot(kind, index)` returns carries `with_path(<p>)`.
1. `symlink_metadata(<p>)`: `NotFound` (also when `<F>` is missing): free. Not a regular file: unjudged `cannot read <p>: not a regular file`. Another error: unjudged `cannot read <p>: <io error>`.
2. `File::open(<p>)`: `NotFound`: free; another error, or metadata not a regular file: unjudged with those details.
3. Read at most 4097 bytes; a read error: unjudged `cannot read <p>: <io error>`. Empty: free, and no lock is tried.
4. `try_lock_shared()`: `WouldBlock`: `held(pid)`, with `pid` and `with_session_dir(<dir>)` from item 025's holder line when the text is one, else `held(None)`. Another error: unjudged `cannot read <p>: <io error>`. `Ok`: unlock, then step 5.
5. Through the helper `judge` shares: the text is not a holder line: unjudged `cannot read <p>: <why>`, with item 025's `<why>` (`not a slot holder orq wrote; empty it once no orq run holds it`, or `written by a newer orq (v <n>)`). Else, with its pid and session dir: when the pid is not this process's, `/bin/kill -s 0 -- -<pid>`: exit 0: `orphan_group(pid)`; `kill` cannot run: unjudged `cannot run /bin/kill: <error>`; `kill` ended by a signal: unjudged `cannot run /bin/kill: <status>`. Else the session probe's `running(<session dir>)`: `Ok(Some(_))`: `orphan_session(pid)`; `Ok(None)`: free; `Err`: unjudged `cannot probe the session of <p>: <what>: <detail>` for `Failed`, `format!("{e:?}")` after `cannot probe the session of <p>: ` otherwise. An orphan carries `with_session_dir(<dir>)`; free and unjudged carry no session dir.
6. The file is closed. Nothing is created, written or exclusively locked; no signal is sent.

### `ItemBranches for GitCli` (`orq-adapter-git`)

`git for-each-ref --format=%(refname) refs/heads/item/`, through the adapter's `stdout` (its environment and ceiling). Exit 0: each line, without its newline, as `String::from_utf8_lossy` of it, with `refs/heads/` stripped; lines that do not start with `refs/heads/item/` are dropped; in git's order (sorted, fact 4). Another end: `Failed { what: "git for-each-ref", detail: <the adapter's ended text> }`. A git that cannot start: as the adapter's other calls.

### The command line (`orq-cli`)

- `orq status <file> [--json]` (choice 1). Usage errors: stderr `orq: usage: orq status <file> [--json]`, exit 2.
- `QueueFile::new().read(Path::new(<file>))`. `Err(refused)`: `refused.refusal()` on stderr, nothing on stdout, exit 1 (with or without `--json`).
- `gather_queue(&spec, &[])`, a private function that item 030 reuses:
  - `F` = `spec.folder()`. One `ItemLockFiles::new(&F)` and one `JournalFiles::new()` serve every project. For each project of `spec.projects()`, in order, with `P` its path: `gather_project(project, <the items of its entries, in entry order, then the extra ids of that project>, &StatusPorts::new(&GitCli::new(P), &journal, &journal, &item_locks, &ItemFiles::new(P)))`. A project with no path gets a `GitCli` of an empty path; step 1 stops it first.
  - `SlotFiles::new(&F, Arc::new(AgentCli::new()))`; `sessions` = `probe_slot(Session, k)` for `k` from 1 to `limits.sessions()`; `runners` likewise with `limits.runners()`.
- `status_view(&spec, &projects, &sessions, &runners)`. Without `--json`: its text and a newline on stdout. With `--json`: `serde_json::to_string_pretty` of `status_json(&spec, &view)` and a newline. Exit 0. A closed stdout is ignored, as `orq report` does.
- Nothing else is read or run: no `AgentCli` session, no signal handler, no `queue_refusal`, no folder creation, no `git fetch`.
- spec-04's line `orq status [--json]: items, state, phase attempt, what each is waiting for.` becomes `orq status <file> [--json]: each Now, Next and Later entry of the queue file with its state (running, can start, waits with the reason and the holder, waits for a person with the reason, done), its areas and its last attempt, and each limit as used and allowed; it takes no lock a run waits for, writes no file and never fetches (item 028).` Its criterion `orq status --json validates against its schema.` becomes `orq status <file> --json passes the check of its schema table (item 028).` spec-05's lines change as open decision (a) says.

### The JSON document, version 1

Every object has at least these keys, with these types; a reader ignores keys it does not know (choice 6). `str?` is a string or `null`, `int?` an integer or `null`. `<areas>` texts as in the text.

| object | key: type |
|---|---|
| document | `schema`: `"orq-status"`; `version`: `1`; `file`: str; `limits`: limits; `projects`: [project]; `slots`: slots; `entries`: [entry] |
| limits | `wip`: count with `used` int?; `sessions`: count; `runners`: count |
| count | `used`: int (int? for `limits.wip` and `project.wip`); `allowed`: int |
| project | `name`: str; `path`: str; `problem`: str?; `stale_base`: str (`"not_checked"` in this item); `wip`: count; `in_progress`: [str] (its ids, in order); `items`: [item] |
| item | `id`: str; `areas`: str; `held_areas`: str?; `item_file_error`: str?; `worktree`: str?; `old_layout`: bool; `branches`: [str]; `item_lock`: item_lock or null; `item_lock_error`: str?; `run_lock`: run_lock or null; `run_lock_error`: str?; `last_row`: row or null |
| item_lock | `path`: str (`<F>/items/<project>-<id>.lock`); `held`: bool; `pid`: int?; `since`: str?; `areas`: str? (the last three from the holder, `null` without one) |
| run_lock | `path`: str; `pid`: int?; `item`: str?; `since`: str? |
| row | `kind`: `"start"` or `"end"`; `phase`: str; `attempt`: int; `at`: str; `result`: str? (`null` for a start) |
| slots | `sessions`: [slot]; `runners`: [slot] |
| slot | `index`: int; `state`: `"free"`, `"held"`, `"orphan"` or `"unjudged"`; `pid`: int?; `alive`: str? (`"group"` or `"session"`); `session_dir`: str?; `detail`: str?; `path`: str? |
| entry | `list`: `"now"`, `"next"` or `"later"`; `project`: str; `item`: str; `state`: `word()`; `start`: str?; `reason`: str?; `phase`: str?; `holder`: str?; `area`: str?; `text`: `text()` |

Paths are `display()` texts. Times are `Timestamp`'s text. `project.wip.allowed` is `ProjectView::wip()`. `entry.list` is `StatusEntry::list()`; `slot.state`, `pid`, `alive`, `session_dir`, `detail` and `path` are `SlotState`'s getters. A `JournalRow` variant added later gives `last_row` `null`. Item 012's text keeps control characters as recorded (serde_json escapes them).

### Limits and open points for later items (not tested here)

- Live check: one, tiny, by the orchestrating session after the merge: `orq status <a queue file listing this checkout>` on this repository, text and `--json`, with no run going, then while an `orq run --queue` of a real item runs. It reads only. The cases already run the real binary on real git, real files and real locks.
- The run lock window (open decision (b)): a run whose `acquire` meets this view's shared try is refused once, naming the run lock text's pid. It needs a non-empty text on a free lock (any run a signal ended, fact 5) or a holder that releases between the view's read and its try, and a run that is not a `--queue` run whose item lock the view saw held. A person runs `orq run` again; item 030 must treat that exit 1 as "try again later", as item 026's Limits say for its refusals. Item 030 gathers at every plan, so it meets the window more often; item 027's retry in `acquire` should land before item 030.
- That the run lock and slot probes try no lock on an empty text cannot be observed without timing. The PR review checks the order: read, then return for an empty text, then try.
- A view's shared try on a slot whose text a dead run left can make a concurrent `try_take` treat that slot as taken for one poll: it tries the next index, or with limit 1 prints item 026's wait line and waits one poll (spec-05 criterion 15 counts wait lines).
- The view probes slots 1 to the limit only, so after a person lowers a limit, `sessions 1 of 1` can show while slot 2 still runs (item 025's Limits).
- The view is a snapshot of several reads, not one atomic read. A run that starts or ends while the view reads may show in one fact and not in another for that view. A view that reads the journal during an append may see a partial last line, and that project shows as "cannot be read" for that one view. The next view is consistent again.
- A torn journal line (SIGKILL or power loss during an append) stays in the journal. That project cannot be read, and while choice 5 holds, nothing fresh starts in any project of the file until a person fixes the line (open decision (c)).
- Reads that may block: the journal (item 019's reader) and a slot's `session.json` (item 025's session probe) are opened without a kind check (fact 7). A FIFO or a device file there makes `orq status` wait or read without end. Like item 034 did for the queue file, a later item checks their kind before the open. The run lock and slot probes check before they open, but a swap between that check and the open is followed.
- A regular file at `<file>.orq` makes every item lock fail (`ENOTDIR`, item 027's `probe` reads only `NotFound` as absent): every entry shows `running` with an item-lock error, and every slot not judged. It fails closed, but a person reads the error to see why.
- Item 027's stale-pid window: `probe` can show the previous run's pid for a moment (item 027's Limits).
- A `--queue` run of an item that is not in the file, between its item lock and its run lock (or its branch), is not counted. Item 030's listing of `<file>.orq/items/`, passed to `gather_queue` as extra ids, closes that.
- An item whose run died while its session lives on shows as its worktree says (no live-session fact, item 022's Limits). The slot of that session still counts as used.
- A run that waits on a slot or its notice is not shown (item 026's Limits); item 030 shows it from its children's logs.
- Declared areas come from the project checkout's item file. A resume records the worktree's (item 027 choice 5); they differ only after a commit of the `Area:` line on the item's branch.
- A branch `item/<id>-...` in a third checkout, or a linked worktree that is not `W(<id>)`, is not "in progress" (spec-05 lists only `W` and the project checkout). Item 017 refuses to run there.
- A project path that is a linked worktree cannot be read (choice 3). A person lists the main checkout.
- The view does not check for `.shipcraft.toml`. The child refuses such a project (item 001's refusal), so its entry shows `can start` until the run is refused, and item 030 treats that exit 1 as "try again later".
- A project folder that does not exist refuses the whole file (item 024), so the view shows nothing until a person fixes the file (open decision (d)).
- Paths are compared as git prints them. A main checkout reached through a symbolic link that git resolves differently from `root()` would read as a linked worktree. `root()` and the records were the same canonical paths in fact 2.
- `kill -0` reads a slot holder of another user as gone (fact 6), so such a slot may show free. Slot folders are mode `0o700` (item 025).
- Without facts, an entry of an unread project shows no areas and no last row.

## Frozen interface

```rust
// orq-core: new module `status.rs`; `lib.rs` gains `mod status;` and `pub use status::*;`
// right after item 027's `pub use item_lock::*;`.
use crate::{
    Areas, ItemFacts, ItemLockState, ItemLocks, ItemSource, JournalReader, JournalRow, Phase,
    ProjectFacts, QueueEntry, QueueLimits, QueuePlan, QueueProject, QueueSpec, RunHolder,
    SlotKind, StartedHere, ToolError, VcsDirs, VcsRead, Worktrees,
};
use std::fmt;
use std::path::{Path, PathBuf};

/// The JSON document's schema name (item 028).
pub const STATUS_SCHEMA: &str = "orq-status";
/// The JSON document's version (item 028).
pub const STATUS_VERSION: u32 = 1;

/// Port: a run lock read without taking it (item 028). Never gains a required method.
pub trait RunLockProbe {
    /// `<git_dir>/orq/run.lock`: `Ok(Some(holder))` while a run holds it; `Ok(None)` when it is
    /// missing, empty or free. Never creates, writes or takes an exclusive lock.
    fn probe_run_lock(&self, git_dir: &Path) -> Result<Option<RunHolder>, ToolError>;
}

/// Port: the local branches under `refs/heads/item/` (item 028). Never gains a required method.
pub trait ItemBranches {
    /// Their names without `refs/heads/`, sorted.
    fn item_branches(&self) -> Result<Vec<String>, ToolError>;
}

/// The git reads of one project, as one object (item 028). Never gains a supertrait.
pub trait ProjectGit: VcsRead + Worktrees + VcsDirs + ItemBranches {}
impl<T: VcsRead + Worktrees + VcsDirs + ItemBranches> ProjectGit for T {}

/// What a read-only look at one slot saw (item 028).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlotState { /* private: state, pid, alive, session_dir, detail, path */ }
impl SlotState {
    pub fn free() -> Self;
    pub fn held(pid: Option<u32>) -> Self;
    /// Its process group still runs.
    pub fn orphan_group(pid: u32) -> Self;
    /// Its session still runs.
    pub fn orphan_session(pid: u32) -> Self;
    pub fn unjudged(detail: &str) -> Self;
    pub fn with_session_dir(self, dir: &str) -> Self;
    pub fn with_path(self, path: &Path) -> Self;
    /// "free", "held", "orphan" or "unjudged".
    pub fn name(&self) -> &'static str;
    pub fn pid(&self) -> Option<u32>;
    /// "group" or "session" for an orphan, else `None`.
    pub fn alive(&self) -> Option<&'static str>;
    pub fn session_dir(&self) -> Option<&str>;
    pub fn detail(&self) -> Option<&str>;
    pub fn path(&self) -> Option<&Path>;
}

/// Port: slots read without taking them (item 028). Never gains a required method.
pub trait SlotProbe {
    /// Never creates or writes a file; what it cannot judge is unjudged.
    fn probe_slot(&self, kind: SlotKind, index: u32) -> SlotState;
}

/// Item 027 choice 11: the recorded areas that count, or `None` (the whole project).
pub fn held_areas(
    item_lock: Option<&ItemLockState>,
    run_lock: bool,
    rows: &[JournalRow],
) -> Option<Areas>;

/// Item 028 choice 5: `plan_queue`, with an overall limit of 0 while `unread` is true.
/// `orq status` and `orq queue` (item 030) both call it.
pub fn plan_queue_failing_closed(
    entries: &[QueueEntry],
    projects: &[QueueProject],
    facts: &[ProjectFacts],
    limits: &QueueLimits,
    started_here: &[StartedHere],
    unread: bool,
) -> QueuePlan;

/// The ports `gather_project` reads (item 028). `new` never gains an argument; a later port
/// comes as an optional `with_<port>(self, &'a dyn <Port>) -> Self` builder.
pub struct StatusPorts<'a> { /* private: git, journal, run_locks, item_locks, items */ }
impl<'a> StatusPorts<'a> {
    pub fn new(
        git: &'a dyn ProjectGit,
        journal: &'a dyn JournalReader,
        run_locks: &'a dyn RunLockProbe,
        item_locks: &'a dyn ItemLocks,
        items: &'a dyn ItemSource,
    ) -> Self;
}

/// One item of a project as the view sees it (item 028).
#[derive(Debug, Clone, PartialEq)]
pub struct ItemStatus { /* private */ }
impl ItemStatus {
    pub fn id(&self) -> &str;
    pub fn areas(&self) -> &Areas;
    pub fn item_file_error(&self) -> Option<&str>;
    pub fn worktree(&self) -> Option<&Path>;
    pub fn old_layout(&self) -> bool;
    pub fn branches(&self) -> &[String];
    pub fn item_lock(&self) -> Option<&ItemLockState>;
    pub fn item_lock_error(&self) -> Option<&str>;
    pub fn run_lock(&self) -> Option<&RunHolder>;
    pub fn run_lock_error(&self) -> Option<&str>;
    pub fn held_areas(&self) -> Option<&Areas>;
    pub fn rows(&self) -> &[JournalRow];
    pub fn facts(&self) -> ItemFacts;
}

/// One project as the view sees it (item 028).
#[derive(Debug, Clone, PartialEq)]
pub struct ProjectView { /* private */ }
impl ProjectView {
    pub fn name(&self) -> &str;
    pub fn path(&self) -> &Path;
    /// The project's work-in-progress limit, `QueueProject::wip()`.
    pub fn wip(&self) -> u32;
    pub fn problem(&self) -> Option<&str>;
    /// Sorted by id. With a problem: only the ids given, each with its item-lock probe.
    pub fn items(&self) -> &[ItemStatus];
    /// `None` with a problem.
    pub fn facts(&self) -> Option<ProjectFacts>;
}

/// Reads one project's facts without writing (item 028).
pub fn gather_project(project: &QueueProject, ids: &[&str], ports: &StatusPorts<'_>) -> ProjectView;

/// One queue entry as the view shows it (item 028).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusEntry { /* private */ }
impl StatusEntry {
    pub fn entry(&self) -> &QueueEntry;
    /// "now", "next" or "later".
    pub fn list(&self) -> &'static str;
    pub fn word(&self) -> &'static str;
    pub fn start(&self) -> Option<&'static str>;
    pub fn reason(&self) -> Option<&'static str>;
    pub fn phase(&self) -> Option<Phase>;
    pub fn holder(&self) -> Option<&str>;
    pub fn area(&self) -> Option<&str>;
    pub fn text(&self) -> &str;
}

/// `orq status`'s view (item 028).
#[derive(Debug, Clone, PartialEq)]
pub struct StatusView { /* private */ }
impl StatusView {
    pub fn file(&self) -> &Path;
    pub fn folder(&self) -> PathBuf;
    pub fn limits(&self) -> QueueLimits;
    pub fn projects(&self) -> &[ProjectView];
    pub fn entries(&self) -> &[StatusEntry];
    pub fn in_progress(&self) -> &[(String, String)];
    pub fn wip_used(&self) -> Option<u32>;
    pub fn project_wip_used(&self, name: &str) -> Option<u32>;
    pub fn slots(&self, kind: SlotKind) -> &[SlotState];
    pub fn slots_used(&self, kind: SlotKind) -> u32;
}
impl fmt::Display for StatusView { /* Behavior */ }

/// Plans the queue from the gathered projects and builds the view; pure (item 028).
pub fn status_view(
    spec: &QueueSpec,
    projects: &[ProjectView],
    sessions: &[SlotState],
    runners: &[SlotState],
) -> StatusView;

// orq-adapter-journal: in `lib.rs` right after item 027's `pub use item_locks::ItemLockFiles;`,
// and at the end of `slots.rs`.
impl orq_core::RunLockProbe for JournalFiles { /* Behavior */ }
impl orq_core::SlotProbe for SlotFiles { /* Behavior */ }

// orq-adapter-git: at the end of `lib.rs`.
impl orq_core::ItemBranches for GitCli { /* Behavior */ }

// orq-cli (private): a new command `orq status <file> [--json]`;
// fn gather_queue(spec: &QueueSpec, extra: &[(&str, &str)]) -> (Vec<ProjectView>, Vec<SlotState>, Vec<SlotState>);
// fn status_json(spec: &QueueSpec, view: &StatusView) -> serde_json::Value;
```

`StatusView::folder()` is `spec.folder()`. Every other public item keeps its signature and behavior. The PR names ADR-004.

The RED's stubs: the constants, the ports, `ProjectGit` and its blanket impl, `SlotState` with its constructors, builders and getters in full, `StatusPorts::new` and every getter in full over private fields (`StatusEntry::list` from its entry's list, `StatusView::folder` from its file). `held_areas` returns `None` after `let _ = (item_lock, run_lock, rows);`. `plan_queue_failing_closed` returns `plan_queue(entries, projects, &[], limits, started_here)` after `let _ = (facts, unread);`. `ItemStatus::facts` returns `ItemFacts::new(&self.id)`. `ProjectView::facts` returns `None`. `gather_project` returns a view with the project's name and path, the problem `stub` and no items. `wip_used` and `project_wip_used` return `None`, `slots_used` returns 0, `Display` writes `stub`, and `status_view` returns a view with the spec's file and limits, the given projects and slots, and no entries. `probe_run_lock` returns `Err(Failed { what: "run lock", detail: "stub" })`; `probe_slot` returns `SlotState::unjudged("stub")`; `item_branches` returns `Err(Failed { what: "git for-each-ref", detail: "stub" })`. Unused arguments take a leading `_`.

## Acceptance criteria (countable)

### In `orq-core` (`crates/orq-core/tests/status_view.rs`)

Fixtures, with `use orq_core::*;`:
- `T0` = `Timestamp::from_unix_millis(1796565787120)` (`2026-12-06T14:03:07.120Z`), `T1` = `T0` plus 1000 ms, `TM` = `T0` minus 1000 ms. `a(&[..])` = `Areas::named`, `w()` = `Areas::whole()`.
- `s(i, phase, n, at)` and `e(i, phase, n, at, result)` build `JournalRow::Start` and `JournalRow::End` rows as `queue_plan.rs`'s `s` and `e` do, with the given time.
- Paths: `P1` = `/w/p1`, `P2` = `/w/p2`, `M1` = `/w/p1/.git`, `W(i)` = `/w/p1.orq/item-<i>`, `G(i)` = `/w/p1/.git/worktrees/item-<i>`, `RL` = `/w/p1/.git/orq/run.lock`. For `p2` the same with `p2`.
- `FakeGit` implements `VcsRead`, `Worktrees`, `VcsDirs` and `ItemBranches`. Each call pushes a line to a shared log: `root`, `list`, `item-branches`, `git-dir`, `common-dir`, and `worktree-git-dir <x>`. Answers, each settable: `root()` `Ok(P)`; `list()` `Ok([WorktreeEntry::new(P).with_branch("main")])`; `item_branches()` `Ok([])`; `git_dir()` and `common_dir()` `Ok(M)`; `worktree_git_dir(x)` `Ok(<M>/worktrees/<x's file name>)`, or a set answer for a given `x`. Every other method panics with `never expected: <name>`.
- `FakeJournal` implements `JournalReader`: `read(d)` logs `read <d>` and returns `Ok(Some(JournalRead::new("<M>/orq/journal.jsonl", <rows>, <skipped>)))`, rows and skipped settable, default empty; or a set `Ok(None)` or `Err`.
- `FakeRunLocks` implements `RunLockProbe`: a map from git dir to answer, default `Ok(None)`; each call logs `run-lock <dir>`.
- `FakeItemLocks` implements `ItemLocks`: `probe(p, i)` logs `item-lock <p> <i>` and returns the mapped answer, default `Ok(None)`; `take` panics.
- `FakeItems` implements `ItemSource`: `load(i)` logs `load <i>` and returns the mapped answer, default `Err(ItemError::NotFound { item: i })`. `spec(i, areas)` = `Ok(ItemSpec::new(i, "t", Lane::Mechanical, None).with_areas(areas))`.
- `ports(..)` = `StatusPorts::new(&git, &journal, &runs, &locks, &items)`; `gather(name, path, wip, ids)` = `gather_project(&QueueProject::new(name, wip).with_path(path), ids, &ports)`.
- `HL(id, areas, since)` = `ItemHolder::new(4242, "p1", id, areas, since)`. `held(h)` = `ItemLockState::new(true, Some(h))`, `free(h)` = `ItemLockState::new(false, Some(h))`. `RH(dir, pid, item)` = `RunHolder::new("<dir>/orq/run.lock").with_pid(pid).with_item(item).with_since(T0)`.
- `spec(entries, projects, limits)` = `QueueSpec::new(Path::new("/q/q.toml"), entries, projects, limits, &[])`. `SB` = `stale base: not checked; orq status never fetches`.

1. `held_areas`. With `A` = `a(&["a"])`:
   - `held_areas(Some(&held(HL("901", A, T1))), false, &[])` is `Some(A)`; with `run_lock` true, still `Some(A)`;
   - `free(HL("901", A, T0))`, `run_lock` false: rows `[s("901", Green, 1, T0)]` give `Some(A)`; rows `[s("901", Red, 1, TM), s("901", Green, 1, T1), e("901", Green, 1, T1, Ok)]` give `Some(A)`; rows `[s("901", Green, 1, T1), s("902", Green, 1, TM)]` give `Some(A)`;
   - the same `free` holder: rows `[s("901", Green, 1, TM)]` give `None`; rows `[]` give `None`; rows `[s("902", Green, 1, T1)]` give `None`; rows `[s("901", Green, 1, T1)]` with `run_lock` true give `None`;
   - `ItemLockState::new(true, None)` and `None` give `None`.
2. A project's facts. `FakeGit`: `item_branches()` `Ok(["item/901-a", "item/902-b", "item/903-c", "item/904-d"])`; `list()` `Ok([WorktreeEntry::new(P1).with_branch("item/903-c"), WorktreeEntry::new(W("901")).with_branch("item/901-a"), WorktreeEntry::new(W("902")).with_branch("item/902-b"), WorktreeEntry::new(Path::new("/elsewhere/x")).with_branch("item/905-e")])`. `FakeRunLocks`: `G("901")` → `Ok(Some(RH(G("901"), 4343, "901")))`. `FakeItemLocks`: `("p1", "902")` → `Ok(Some(held(HL("902", a(&["b"]), T0))))`. `FakeItems`: `901` `spec(.., a(&["a"]))`, `902` `a(&["b"])`, `903` `w()`, `904` `a(&["d"])`, `906` `a(&["f"])`. Rows: `[s("901", Green, 1, T0), s("906", Red, 1, T0), e("906", Red, 1, T1, Refused)]`. `v = gather("p1", P1, 2, &["906", "901", "904"])`:
   - `v.problem()` is `None`, `v.name()` `p1`, `v.path()` `P1`; the ids of `v.items()` are `901`, `902`, `903`, `904`, `906`;
   - `901`: areas `a`, `worktree()` `W("901")`, not old layout, branches `["item/901-a"]`, `item_lock()` `None`, `run_lock()` `Some(RH(G("901"), 4343, "901"))`, `run_lock_error()` `None`, `held_areas()` `None`, rows `[s("901", ..)]`, `item_file_error()` `None`;
   - `902`: areas `b`, worktree `W("902")`, branches `["item/902-b"]`, `item_lock()` `Some(held(HL("902", b, T0)))`, `run_lock()` `None`, `held_areas()` `Some(a(&["b"]))`, rows empty;
   - `903`: areas whole, `worktree()` `None`, `old_layout()` true, branches `["item/903-c"]`;
   - `904`: areas `d`, no worktree, not old layout, branches `["item/904-d"]`, no locks;
   - `906`: areas `f`, branches empty, rows `[s("906", ..), e("906", ..)]`;
   - `v.facts()` equals `Some(ProjectFacts::new("p1").with_item(ItemFacts::new("901").with_worktree().with_branch().with_run_lock().with_areas(a(&["a"])).with_rows(&R)).with_item(ItemFacts::new("902").with_worktree().with_branch().with_item_lock().with_recorded_areas(a(&["b"])).with_areas(a(&["b"]))).with_item(ItemFacts::new("903").with_old_layout().with_branch()).with_item(ItemFacts::new("904").with_branch().with_areas(a(&["d"]))).with_item(ItemFacts::new("906").with_areas(a(&["f"])).with_rows(&R)))`, `R` the rows;
   - the log holds `read /w/p1/.git` once, `run-lock /w/p1/.git` once, `worktree-git-dir <W("901")>` and `run-lock <G("901")>` once each, no `worktree-git-dir` or `run-lock` line naming `item-902` (its item lock is held, choice 2), and `item-lock p1 <i>` and `load <i>` exactly once for each of the five ids.
3. Items outside the entries, and the project's run lock.
   - `FakeRunLocks`: `M1` → `Ok(Some(RH(M1, 4545, "950")))`. `gather("p1", P1, 2, &["901"])`: ids `901`, `950`; `950` has `run_lock()` `Some(RH(M1, 4545, "950"))`, areas whole, `item_file_error()` `Some("no item file docs/items/item-950-*.md")`, and its `facts()` is `ItemFacts::new("950").with_run_lock()`.
   - `M1` → `Ok(Some(RunHolder::new(RL)))`, `list()` with the first record on `item/903-c`: `903`'s `run_lock()` is `Some(RunHolder::new(RL))`.
   - `M1` → `Ok(Some(RunHolder::new(RL)))`, the first record on `main`: `problem()` is `Some("a run holds /w/p1/.git/orq/run.lock and its holder line is not one orq can read")`, `facts()` `None`, and the ids of `items()` are `["901"]`.
   - `M1` → `Ok(Some(RH(M1, 4545, "../x")))`, the first record on `main`: that same `problem()` (with `RH`'s path), and the log has no `load` line and no `item-lock` line naming `../x`.
   - `list()` `[P1 on main, /w/p1.orq/item-Bad on item/x, /w/p1.orq/notes on item/y, WorktreeEntry::new(W("907")) (no branch), WorktreeEntry::new(W("908")).with_branch("item/908-h").with_prunable()]`, `ids` `[]`: ids `907`, `908`, each with its worktree; the log has `worktree-git-dir <W("907")>` and `run-lock <G("907")>`, and no `worktree-git-dir` or `run-lock` line naming `item-908`.
4. A project that cannot be read. Each bullet changes one answer of the defaults; `gather("p1", P1, 2, &["901"])` then has exactly that `problem()`, `facts()` `None`, `items()` ids `["901"]` with `item_lock()` `None` and `areas()` whole, and the log has `item-lock p1 901` once and no `load` line:
   - `root()` `Err(Failed { what: "git rev-parse", detail: "x is not the top folder" })`: `git rev-parse failed: x is not the top folder`;
   - `root()` `Err(Missing { program: "git" })`: `git is not installed or not on PATH`;
   - `root()` `Err(Refused(Refusal::new("shipcraft", "w", "y", "n")))`: `w`;
   - `list()` `Ok([])`: `git worktree list listed no worktree`;
   - `list()` `Ok([WorktreeEntry::new(Path::new("/w/main")).with_branch("main")])`: `/w/p1 is a linked worktree of /w/main; list the main checkout in the queue file`;
   - `item_branches()` `Err(Failed { what: "git for-each-ref", detail: "boom" })`: `git for-each-ref failed: boom`;
   - `common_dir()` `Err(Failed { what: "git rev-parse", detail: "c" })`: `git rev-parse failed: c`;
   - the journal `Err(Failed { what: "journal", detail: "written by a newer orq" })`: `the attempt journal cannot be read: written by a newer orq`;
   - the journal with skipped `[4, 9]`: `the attempt journal /w/p1/.git/orq/journal.jsonl has lines orq cannot read: 4, 9; once no orq run is going, a person fixes or removes those lines`;
   - `M1` → `Err(Failed { what: "run lock", detail: "cannot read /w/p1/.git/orq/run.lock: not a regular file" })`: `run lock failed: cannot read /w/p1/.git/orq/run.lock: not a regular file`;
   - `gather_project(&QueueProject::new("p1", 2), &["901"], &ports)`: `the queue file gives no path for project p1`, and `path()` is empty.
5. Item files, locks that cannot be read, no journal. The journal is `Ok(None)`. `list()` `[P1 on main, W("905") on item/905-e]`, `worktree_git_dir(W("905"))` `Err(Failed { what: "git rev-parse", detail: "gone" })`. `FakeItems`: `902` `Err(Ambiguous { item: "902", paths: ["docs/items/item-902-a.md", "docs/items/item-902-b.md"] })`, `903` `Err(Unreadable { path: "docs/items/item-903-c.md", detail: "line 4: bad area" })`. `item_branches()` `Ok(["item/901-a"])`. `FakeItemLocks`: `("p1", "904")` → `Err(Failed { what: "item lock", detail: "cannot read L: not a regular file" })`. `v = gather("p1", P1, 2, &["901", "902", "903", "904"])`: no problem; ids `901` to `905`; `901`'s `item_file_error()` is `no item file docs/items/item-901-*.md`, its branches `["item/901-a"]`, its `facts()` `ItemFacts::new("901").with_branch()`; `902`'s is `several item files: docs/items/item-902-a.md, docs/items/item-902-b.md`; `903`'s is `docs/items/item-903-c.md: line 4: bad area`; every areas is whole and every `rows()` empty; `904`'s `item_lock()` is `None`, `item_lock_error()` `item lock failed: cannot read L: not a regular file`, `held_areas()` `None` and `facts()` `ItemFacts::new("904").with_item_lock()`; `905`'s `run_lock()` is `None`, `run_lock_error()` `git rev-parse failed: gone`, `held_areas()` `None` and `facts()` `ItemFacts::new("905").with_worktree().with_run_lock()`.
6. The view, first set (spec-05 criteria 4 and 10 in view form, the limits). Project `p1`: `list()` `[P1 on main, W("901") on item/901-a, W("903") on item/903-c]`; `FakeItemLocks`: `901` → `held(HL("901", a(&["a"]), T0))`, `903` → `free(HL("903", a(&["b"]), T0))`; items `901` `a`, `902` `a`, `903` `b`, `904` `c`, `905` `e`, `906` `w()`; rows `[s("901", Green, 1, T1), s("903", Green, 1, T1), e("903", Green, 1, T1, Interrupted)]`. Project `p2` (its own fakes, `P2`, defaults): items `951` `x`; `952` not found. `S6 = spec([now p1 901, now p1 902, now p1 903, now p1 905, now p1 906, now p2 951, next p1 904, later p2 952], [QueueProject::new("p1", 2).with_path(P1), QueueProject::new("p2", 2).with_path(P2)], QueueLimits::new(2, 2, 1))`, with the gathers' ids the entries' items of each project. `F0` = `SlotState::free()`. `V6 = status_view(&S6, &[v1, v2], &[F0, F0], &[F0])`. `V6.to_string()` is exactly:

   ```text
   orq status of /q/q.toml
   limits: work in progress 2 of 2, sessions 0 of 2, runners 0 of 1
   project p1 /w/p1: work in progress 2 of 2: 901 (a), 903 (b)
   project p2 /w/p2: work in progress 0 of 2
   now p1 901: running (pid 4242); areas a; last green 1 started
   now p1 902: waits: shares area a with item 901; areas a
   now p1 903: can start (resume); areas b; last green 1 interrupted
   now p1 905: waits: project limit, 2 of 2 in progress; areas e
   now p1 906: waits: shares the whole project with item 901; areas *
   now p2 951: waits: overall limit, 2 of 2 in progress; areas x
   next p1 904: waits: not in Now; areas c
   later p2 952: waits: not in Now; areas *; item file: no item file docs/items/item-952-*.md
   <SB>
   ```
   (`<SB>` stands for the line `SB`.) `V6.wip_used()` is `Some(2)`, `project_wip_used("p1")` `Some(2)`, `("p2")` `Some(0)`, `("p9")` `None`; `in_progress()` `[("p1", "901"), ("p1", "903")]`. The `p1` log has no `worktree-git-dir` or `run-lock` line naming `item-901`.
7. The view, second set (spec-05 criteria 6, 8, 9 and 11 in view form). Project `p1`: `item_branches()` `["item/901-a", "item/902-b", "item/904-d", "item/905-e", "item/906-f", "item/907-g"]`; `list()` `[P1 on item/907-g, W("904") on item/904-d, W("905") on item/905-e, W("906") on item/906-f]`; every item `901` to `909` loads with `w()`; rows `902`: `[s(Green, 1, T0), e(Green, 1, T1, Ok)]`; `903`: `[s(Red, 1, T0), e(Red, 1, T1, Refused)]`; `904`: `[s(Green, 1, T0), e(Green, 1, T1, Ok)]`; `905`: `[s(Green, 1, T0), e(Green, 1, T0, Interrupted), s(Green, 2, T1), e(Green, 2, T1, Interrupted)]`; `908`: `[s(Fix, 1, T0), e(Fix, 1, T1, Failed)]`; `909`: `[s(Red, 1, T0), e(Red, 1, T1, WrongTest)]`. Project `p2`: `951` `a(&["x"])`. Entries `now p1 901` to `now p1 909`, then `now p2 951`; limits `QueueLimits::new(5, 2, 1)`; both projects `wip` 2. `V7.to_string()` is exactly:

   ```text
   orq status of /q/q.toml
   limits: work in progress 4 of 5, sessions 0 of 2, runners 0 of 1
   project p1 /w/p1: work in progress 4 of 2: 904 (*), 905 (*), 906 (*), 907 (*)
   project p2 /w/p2: work in progress 0 of 2
   now p1 901: waits for a person: branch item/901-a exists and has no worktree; areas *
   now p1 902: done; areas *; last green 1 ok
   now p1 903: waits for a person: red ended refused; areas *; last red 1 refused
   now p1 904: waits for a person: green ended ok; areas *; last green 1 ok
   now p1 905: waits for a person: green was interrupted twice in a row; areas *; last green 2 interrupted
   now p1 906: waits for a person: its worktree has no journal row; areas *
   now p1 907: waits for a person: branch item/907-g is checked out in the project checkout; areas *
   now p1 908: waits for a person: fix ended failed; areas *; last fix 1 failed
   now p1 909: waits for a person: red ended wrong_test; areas *; last red 1 wrong_test
   now p2 951: can start (fresh); areas x
   <SB>
   ```
8. A project that cannot be read (choice 5). Project `p1`: `list()` `[P1 on main, W("902") on item/902-b]`; `FakeItemLocks`: `902` → `free(HL("902", a(&["b"]), T0))`; items `901` `a`, `902` `b`, `903` `a`; rows `[s("902", Green, 1, T1), e("902", Green, 1, T1, Interrupted)]`. Project `p2`: `root()` `Err(Failed { what: "git rev-parse", detail: "x" })`; its `FakeItemLocks`: `("p2", "951")` → `Ok(Some(held(ItemHolder::new(4243, "p2", "951", w(), T0))))`. `S8` has entries `[now p1 901, now p1 902, now p1 903, now p2 951, now p2 952]`, limits `QueueLimits::new(2, 2, 1)`. `V8.to_string()` is exactly:

   ```text
   orq status of /q/q.toml
   limits: work in progress ? of 2, sessions 0 of 2, runners 0 of 1
   project p1 /w/p1: work in progress 1 of 2: 902 (b)
   project p2 /w/p2: cannot be read: git rev-parse failed: x
   now p1 901: waits: overall work in progress unknown, project p2 cannot be read; areas a
   now p1 902: can start (resume); areas b; last green 1 interrupted
   now p1 903: waits: overall work in progress unknown, project p2 cannot be read; areas a
   now p2 951: running (pid 4243)
   now p2 952: waits: project p2 cannot be read
   <SB>
   ```
   `wip_used()` is `None`, `project_wip_used("p1")` `Some(1)`, `("p2")` `None`; `in_progress()` is `[("p1", "902")]`. `plan_queue_failing_closed(S8.entries(), S8.projects(), &[v1.facts().unwrap()], &S8.limits(), &[], true).starts()` has exactly one start, of `p1` item `902` with kind `StartKind::Resume`; with `unread` false, the result equals `plan_queue(S8.entries(), S8.projects(), &[v1.facts().unwrap()], &S8.limits(), &[])`.
9. Entries' values, slots, and the same text twice.
   - In `V6`, `(word, start, reason, phase, holder, area)` of the entries in order: `(running, -, -, -, -, -)`, `(waits, -, area_held, -, 901, a)`, `(can_start, resume, -, -, -, -)`, `(waits, -, project_limit, -, -, -)`, `(waits, -, area_held, -, 901, *)`, `(waits, -, overall_limit, -, -, -)`, `(waits, -, not_in_now, -, -, -)`, `(waits, -, not_in_now, -, -, -)`; `-` is `None`. In `V7`: `branch_exists`, then `done` (word `done`, no reason), then `refused`/`Red`, `ok_end`/`Green`, `two_interrupts`/`Green`, `no_rows`, `old_layout`, `failed`/`Fix`, `wrong_test`/`Red` (each word `waits_for_person`), then `(can_start, fresh, -, -, -, -)`. In `V8`: `(waits, -, overall_unknown, ..)`, `(can_start, resume, ..)`, `(waits, -, overall_unknown, ..)`, `(running, -, -, ..)`, `(waits, -, project_unread, ..)`. Each entry's `text()` is its line's part after the first `: ` and before the first `; ` (or the end).
   - `V = status_view(&S6, &[v1, v2], &[SlotState::held(Some(4242)).with_session_dir("/d"), SlotState::orphan_group(4141)], &[SlotState::unjudged("cannot read /q/q.toml.orq/runner-1.lock: written by a newer orq (v 2)").with_path(Path::new("/q/q.toml.orq/runner-1.lock"))])`: its second line is `limits: work in progress 2 of 2, sessions 2 of 2, runners 1 of 1`, and right after the two project lines come exactly `slot session-1: held by pid 4242; session dir /d`, `slot session-2: kept by pid 4141, whose process group still runs` and `slot runner-1: cannot be judged: cannot read /q/q.toml.orq/runner-1.lock: written by a newer orq (v 2); file /q/q.toml.orq/runner-1.lock`. `slots_used(Session)` is 2, `(Runner)` 1, `slots(Session)` the two states given. With sessions `[SlotState::held(None), SlotState::orphan_session(4141).with_session_dir("/e")]`: the slot lines are `slot session-1: held` and `slot session-2: kept by pid 4141, whose session still runs; session dir /e`, and `sessions 2 of 2`. With sessions `[SlotState::held(None), F0]`: `sessions 1 of 2`.
   - `V6.entries()`' `list()` values are `now` five times, `now`, `next`, `later`. `V6.projects()[0].wip()` is 2. `V6.folder()` is `/q/q.toml.orq`. `SlotState::free().name()` is `free`; `held(Some(4242))` gives `held` and `pid()` `Some(4242)`; `orphan_group(4141)` gives `orphan`, `Some(4141)` and `alive()` `Some("group")`; `orphan_session(4141)` gives `alive()` `Some("session")`; `unjudged("d")` gives `unjudged`, `pid()` `None` and `detail()` `Some("d")`; `free()` has no pid, alive, session dir, detail or path; `free().with_path(Path::new("/x"))` has `path()` `Some("/x")`.
   - `status_view` called twice with the same arguments gives equal values and equal `to_string()`.

### In `orq-adapter-journal` (`crates/orq-adapter-journal/tests/run_lock_probe.rs`)

Fixtures: `C` is a new folder of the case under `CARGO_TARGET_TMPDIR`, canonicalized and removed at the end. `G` = `C/git`, `L` = `G/orq/run.lock`. `J` = `JournalFiles::new()`. `P` = `std::process::id()`. `T0` as above. `hold(path)` opens `path` for read and write (no create) and calls `try_lock()`, which must be `Ok`; `read_lock(path)` opens it with `File::open` and calls `try_lock_shared()`, which must be `Ok`. Each returns the `File`, which keeps the lock until dropped (item 027's words). `snap()` = every path under `C`, not following symbolic links, with its kind, mode, bytes (a link: its target) and modification time in nanoseconds, for files and folders, sorted. `fail(d)` = `ToolError::Failed { what: "run lock".into(), detail: d.into() }`. `<L>` is `L.display()`.

10. Nothing to read, nothing made. `J.probe_run_lock(&G)` is `Ok(None)` with `G` missing, and `G` does not exist afterwards. With `G` created: `Ok(None)`, and `G/orq` does not exist. With `L` an empty file: `Ok(None)`. With `L` empty and `hold(L)` kept: `Ok(None)`. `snap()` is the same before and after each probe.
11. Held, free and left texts.
    - Another `A = JournalFiles::new()`; `A.acquire(&G, "901", T0)` is `Ok(None)`. `J.probe_run_lock(&G)` is `Ok(Some(RunHolder::new(<L>).with_pid(P).with_item("901").with_since(T0)))`, and `L`'s bytes are unchanged. After `A.release()`, `Ok(None)`.
    - `L` written by the test as `{"v":1,"pid":4242,"item":"901","since":"2026-12-06T14:03:07.120Z"}` and a newline, with no lock: `Ok(None)`; afterwards `hold(L)` succeeds and `L` is unchanged.
    - The same text with `read_lock(L)` kept by the test: `Ok(None)`.
    - `L` = `garbage`, `hold(L)` kept: `Ok(Some(RunHolder::new(<L>)))`.
12. Not a regular file. `G/orq` created by the test. `L` a symbolic link to `C/elsewhere`, which does not exist: `Err(fail("cannot read <L>: not a regular file"))`, and `C/elsewhere` does not exist. `L` a folder: the same `Err`.

### In `orq-adapter-journal` (`crates/orq-adapter-journal/tests/slot_probe.rs`)

Fixtures: `C`, `P`, `hold`, `read_lock` and `snap()` as above. `F` = `C/q.toml.orq`. `FakeSession` implements `SessionProbe` with a settable answer, default `Ok(None)`. `S` = `SlotFiles::new(&F, Arc::new(<a FakeSession>))`. `S1` = `F/session-1.lock`, `R1` = `F/runner-1.lock`. `line(pid, dir)` = `{"v":1,"pid":<pid>,"session_dir":"<dir>"}` and a newline. `D` = `C/gd`, created by the test, and `<D>` its `display()` text. Each expected state below is written without its path: the test compares `S.probe_slot(kind, k)` with that state `.with_path(<the slot's path>)`.

13. Free and held. With `F` missing: `S.probe_slot(Session, 1)` is `free()` and `F` does not exist afterwards. With `F` created: `free()`, and `S1` does not exist. With `S1` empty: `free()`; with `S1` empty and `hold(S1)` kept: `free()`. Another `SlotFiles::new(&F, ..)` takes `try_take(Session, 1, &D)` and keeps the guard: `S.probe_slot(Session, 1)` is `held(Some(P)).with_session_dir(<D>)` and `S1`'s bytes are unchanged; `try_take(Runner, 1, &D)` likewise gives `S.probe_slot(Runner, 1)` `held(Some(P)).with_session_dir(<D>)`. After both guards drop: both `free()`. `snap()` is the same before and after each probe.
14. Texts left by an ended run.
    - The test spawns `sleep 30` with `process_group(0)` and keeps it in a guard whose `Drop` kills it and waits for it; `S1` = `line(<its pid>, D)`, not locked: `orphan_group(<its pid>).with_session_dir(<D>)`. After the guard drops: `free()`. With the `FakeSession` answer `Ok(Some(LiveSession::new(77, "x")))` and the same (dead) pid: `orphan_session(<its pid>).with_session_dir(<D>)`.
    - With the `FakeSession` answer back to `Ok(None)`, the same text and `read_lock(S1)` kept by the test: `free()` (a shared try passes a reader). With the same text and `hold(S1)` kept: `held(Some(<that pid>)).with_session_dir(<D>)`.
    - `S1` = `garbage`: `unjudged("cannot read <S1>: not a slot holder orq wrote; empty it once no orq run holds it")`. `S1` = `{"v":2,"pid":4242,"session_dir":"/x"}` and a newline: `unjudged("cannot read <S1>: written by a newer orq (v 2)")`.
    - `S1` a folder: `unjudged("cannot read <S1>: not a regular file")`.
    After each bullet `S1`'s bytes are unchanged, and, for a file with no lock kept, `hold(S1)` succeeds.

### In `orq-adapter-git` (`crates/orq-adapter-git/tests/item_branches.rs`)

15. In a new repository under `CARGO_TARGET_TMPDIR` with a commit on `main` and the branches `item/901-a`, `item/02-b`, `itemx` and `feature/item/3`: `GitCli::new(<repo>).item_branches()` is `Ok(["item/02-b", "item/901-a"])`, and `snap()` of the repository (as in the adapter fixtures above: kind, mode, bytes and modification time) is the same before and after. In a second repository with only `main`: `Ok([])`. For a plain folder inside the case folder: `Err(Failed { what: "git for-each-ref", detail })` with `detail` starting `exit 128`.

### In `orq-cli` (`crates/orq-cli/tests/status.rs`)

Fixtures: `Case` from `fixtures/run_support.rs`, reached as `#[path = "fixtures/run_support.rs"] #[allow(dead_code)] mod support;`. `R` = the case root (canonical). `P1` = `R/p1`, `P2` = `R/p2`, made with `init_at` and one commit `baseline` holding `README.md`, unless a criterion says otherwise. `Q` = `R/queues/q.toml`, `F` = `R/queues/q.toml.orq`. `queue(projects, now, next, later)` writes `Q` with `[projects.<name>]` and `path = <json string of the path>` for each, then `[queue]` with `now`, `next` and `later` as TOML arrays; no `[limits]` table (defaults 2, 2, 1).
- `item(P, id, area)` writes `P/docs/items/item-<id>-w.md` as `# Item <id>: w\n\nLane: mechanical\n` plus `Area: <area>\n` when `area` is `Some`, and commits it (`git add --all`, `git commit -m item`). `wt(P, id)` runs `git worktree add <P>.orq/item-<id> -b item/<id>-w` in `P`.
- `rows(P, rows)` writes `P/.git/orq/journal.jsonl` (creating `P/.git/orq`) with one JSON line per row, as `run_resume.rs`'s `start_row` and `end_row` build them, with the given item, phase, attempt, time and result. A `fix` start row also carries `"reason":"review"` and `"head":"68d2538787714139583150e290eeaac5d4742506"` (fact 13). A time not given is `T0` for a start and `T1` for an end.
- `item_line(pid, project, id, areas, since)` = `json!({"v":1,"pid":pid,"project":project,"id":id,"areas":areas,"since":since}).to_string()` and `\n`, with `since` as its `to_string()` (item 027's `line`). `hold` and `read_lock` as in the adapter fixtures above. `T0` and `T1` as above, `TM` likewise.
- `R/bin/git` is a shim written with `fs::write` and `set_permissions` (not `Case::script`, whose `pwd` check would make every git call in `P1` exit 97): `#!/bin/sh`, then a line that appends `"$*"` and a newline to `R/git-calls`, then `exec <the real git> "$@"`; mode 0o755.
- `status(args)`: `clean_command(BIN, R/queues)` with `PATH` = `R/bin:R/tools:/usr/bin:/bin`, `TMPDIR` = `R/tmp` (created by the test), `ORQ_SESSION` removed, and `args` after `status`; its `Output`.
- `snap()`: every path under `R` but `R/git-calls`, not following symbolic links, with its kind, mode, bytes (a link: its target) and modification time in nanoseconds, for files and folders, sorted. The test creates `R/git-calls` empty before its first `snap()`.
- `ok(out)`: exit 0, empty stderr; `lines(out)`: stdout split at `\n`, with its one final newline removed. `SB` as above. `<X>` in a text is `X.display()`.

16. Usage. Each of `status` with no argument, `status a b`, `status --bogus <Q>` and `status <Q> -j` exits 2 with empty stdout and stderr exactly `orq: usage: orq status <file> [--json]\n`. With a valid `Q`, `status <Q> --json --json` exits 0. `orq frobnicate` still exits 2 with stderr `orq: usage: orq run <project> <item> [--dry-run] | orq --version\n` (a control).
17. The queue file is refused with item 024's lines. For each `<file>` below, `status <file>` exits 1, stdout is empty, stderr is exactly `format!("{}\n", QueueFile::new().read(Path::new(<file>)).unwrap_err().refusal())`, `F` does not exist, and `snap()` is unchanged:
    - `R/queues/none.toml`, which does not exist;
    - `Q` = `queue([p1], [], [], [])` followed by `\n[limits]\nsessions = 3\n`;
    - `Q` listing `p2` with the path `R/gone`, which does not exist.
    For the first file, `status <file> --json` gives the same exit, stdout and stderr.
18. spec-05 criterion 4. `item(P1, "901", Some("a"))`, `item(P1, "902", Some("a"))`, `item(P1, "903", Some("b"))`; `queue([p1], ["p1 901", "p1 902", "p1 903"], [], [])`; then `b = snap()`. `ok` and `lines` are exactly `orq status of <Q>`, `limits: work in progress 0 of 2, sessions 0 of 2, runners 0 of 1`, `project p1 <P1>: work in progress 0 of 2`, `now p1 901: can start (fresh); areas a`, `now p1 902: waits: shares area a with item 901; areas a`, `now p1 903: can start (fresh); areas b`, `SB`. After that run and after `status <Q> --json` (`ok`), `F` does not exist and `snap()` equals `b`.
19. spec-05 criterion 5. `item(P1, "901", None)`, `item(P1, "902", Some("b"))`; Now `p1 901`, `p1 902`. The entry lines are exactly `now p1 901: can start (fresh); areas *` and `now p1 902: waits: shares the whole project with item 901; areas b`.
20. spec-05 criterion 6. `item(P1, "901", Some("a"))`, `item(P1, "902", Some("b"))`, then `git switch -c item/901-w` in `P1`; Now `p1 901`, `p1 902`. `lines` are exactly `orq status of <Q>`, `limits: work in progress 1 of 2, sessions 0 of 2, runners 0 of 1`, `project p1 <P1>: work in progress 1 of 2: 901 (*)`, `now p1 901: waits for a person: branch item/901-w is checked out in the project checkout; areas a`, `now p1 902: waits: shares the whole project with item 901; areas b`, `SB`.
21. spec-05 criterion 7, and the recorded areas rule. `item(P1, "901", Some("a"))`, `item(P1, "902", Some("a"))`, `item(P1, "903", Some("b"))`, `wt(P1, "901")`; then the line `Area: a` of `P1/docs/items/item-901-w.md` becomes `Area: b`, without a commit. Now `p1 901`, `p1 902`, `p1 903`. The test creates `F` and `F/items` and writes `L` = `F/items/p1-901.lock` = `item_line(4242, "p1", "901", "a", T0)`.
    - With `hold(L)` kept: the project line is `project p1 <P1>: work in progress 1 of 2: 901 (a)`, and the entry lines are exactly `now p1 901: running (pid 4242); areas b`, `now p1 902: waits: shares area a with item 901; areas a`, `now p1 903: can start (fresh); areas b`.
    - The lock dropped, `rows(P1, [start 901 green 1 at T1])`: `project p1 <P1>: work in progress 1 of 2: 901 (a)`, `now p1 901: can start (resume); areas b; last green 1 started`, `now p1 902: waits: shares area a with item 901; areas a`, `now p1 903: waits: shares area b with item 901; areas b` (the resume holds its recorded `a` joined with its declared `b`, item 022's step 15). Afterwards `L`'s bytes equal `item_line(4242, "p1", "901", "a", T0)`, and `hold(L)` succeeds.
    - `rows(P1, [start 901 green 1 at TM])` instead: `project p1 <P1>: work in progress 1 of 2: 901 (*)`, `now p1 901: can start (resume); areas b; last green 1 started`, `now p1 902: waits: shares the whole project with item 901; areas a`, `now p1 903: waits: shares the whole project with item 901; areas b`. Afterwards `L`'s bytes equal `item_line(4242, "p1", "901", "a", T0)`, and `hold(L)` succeeds.
22. spec-05 criterion 8, and done. `item(P1, "901", None)`, `item(P1, "902", None)`, `item(P1, "903", None)`; `git branch item/901-w` and `git branch item/902-w` in `P1`; `rows(P1, [start 902 green 1 at T0, end 902 green 1 at T1 ok])`; Now `p1 901`, `p1 902`, `p1 903`. Entry lines: `now p1 901: waits for a person: branch item/901-w exists and has no worktree; areas *`, `now p1 902: done; areas *; last green 1 ok`, `now p1 903: can start (fresh); areas *`; the project line `project p1 <P1>: work in progress 0 of 2`.
23. spec-05 criterion 9. Items `901`, `902`, `903` with no area; rows `start 901 red 1, end 901 red 1 refused, start 902 green 1, end 902 green 1 failed, start 903 red 1, end 903 red 1 wrong_test`; Now `p1 901`, `p1 902`, `p1 903`. Entry lines: `now p1 901: waits for a person: red ended refused; areas *; last red 1 refused`, `now p1 902: waits for a person: green ended failed; areas *; last green 1 failed`, `now p1 903: waits for a person: red ended wrong_test; areas *; last red 1 wrong_test`.
24. spec-05 criterion 10. Items `901` and `902` with no area; `wt(P1, "901")`, `wt(P1, "902")`; rows `start 901 green 1 T0, end 901 green 1 T1 interrupted, start 902 green 1 T0, end 902 green 1 T0 interrupted, start 902 green 2 T1, end 902 green 2 T1 interrupted`; Now `p1 901`, `p1 902`. `project p1 <P1>: work in progress 2 of 2: 901 (*), 902 (*)`, `now p1 901: can start (resume); areas *; last green 1 interrupted`, `now p1 902: waits for a person: green was interrupted twice in a row; areas *; last green 2 interrupted`.
25. spec-05 criterion 11. Items `901` and `902` with no area; `wt(P1, "901")`, `wt(P1, "902")`; rows `start 901 green 1, end 901 green 1 ok, start 902 fix 1, end 902 fix 1 ok`; Now `p1 901`, `p1 902`. Entry lines: `now p1 901: waits for a person: green ended ok; areas *; last green 1 ok`, `now p1 902: waits for a person: fix ended ok; areas *; last fix 1 ok`.
26. Run locks and slots. `item(P1, "901", None)`, `wt(P1, "901")`; `WG` = the output of `git rev-parse --path-format=absolute --git-dir` in `<P1>.orq/item-901`. The test creates `WG/orq` and writes `WG/orq/run.lock` = `{"v":1,"pid":4343,"item":"901","since":"<T0>"}` and a newline and keeps `hold` on it; creates `P1/.git/orq` and writes `P1/.git/orq/run.lock` = the same with pid `4444` and item `950`, held; creates `F` and writes `F/session-1.lock` = `{"v":1,"pid":<P>,"session_dir":"<R>"}` and a newline, held, and an empty `F/runner-1.lock`. Now `p1 901`. `lines` are exactly `orq status of <Q>`, `limits: work in progress 2 of 2, sessions 1 of 2, runners 0 of 1`, `project p1 <P1>: work in progress 2 of 2: 901 (*), 950 (*)`, `slot session-1: held by pid <P>; session dir <R>; file <F>/session-1.lock`, `now p1 901: running (pid 4343); areas *`, `SB`.
27. A project that is not a git checkout. `item(P1, "901", Some("a"))`; `P2` is a plain folder made with `create_dir`; `queue([p1, p2], ["p1 901", "p2 951"], [], [])`. `ok`. `lines[1]` is `limits: work in progress ? of 2, sessions 0 of 2, runners 0 of 1`; `lines[2]` is `project p1 <P1>: work in progress 0 of 2`; `lines[3]` starts with `project p2 <P2>: cannot be read: git rev-parse failed: <P2> is not the top folder of a git checkout: ` and contains `not a git repository`; the entry lines are exactly `now p1 901: waits: overall work in progress unknown, project p2 cannot be read; areas a` and `now p2 951: waits: project p2 cannot be read`. `P2` holds no file or folder afterwards.
28. spec-05 criterion 25. The setup of criterion 21's first bullet (with `hold(L)` kept), plus `rows(P1, [start 901 green 1 at T0])`, criterion 26's held `F/session-1.lock`, and `P2` as in criterion 27 with the entry `p2 951` in the file. `R/origin.git` is a bare repository (`git init --bare`); `R/up` is made with `init_at`, gets one commit `up`, and runs `git push <R/origin.git> HEAD:refs/heads/main`; in `P1`, `git remote add origin <R/origin.git>`. Then `b = snap()`, then `status <Q>` twice and `status <Q> --json` twice: each `ok`; the two text stdouts are byte-equal, and so are the two JSON stdouts; `snap()` equals `b`; `F/items` holds only `p1-901.lock`; `P1/.git/FETCH_HEAD` does not exist, and `git for-each-ref refs/remotes`, run by the test in `P1`, prints nothing. `R/git-calls` has at least four lines that start with `worktree list` and at least four that start with `for-each-ref`; no line has as its first word `fetch`, `pull`, `push`, `gc`, `status`, `update-ref`, `update-index`, `commit`, `switch`, `checkout`, `branch` or `reset`; and no line starts with `worktree add`, `worktree remove` or `worktree prune`. In each JSON stdout, item `901` of `p1` has `item_lock` `{"path":"<F>/items/p1-901.lock","held":true,"pid":4242,"since":"2026-12-06T14:03:07.120Z","areas":"a"}` and `last_row` `{"kind":"start","phase":"green","attempt":1,"at":"2026-12-06T14:03:07.120Z","result":null}`, compared key by key on these keys. Criterion 29's `check` (the same function, in this file) passes on each JSON stdout and has visited item_lock and row.
29. The JSON and its schema table. The setup of criterion 26, plus criterion 27's `P2` and entry `p2 951`. `v` = `serde_json::from_slice` of `status <Q> --json`'s stdout (exit 0, empty stderr). `check(v)` walks the document and asserts, for every object, that each key of its table row is present with its type (the test writes the table as data; a key not in the table is allowed), and records every object kind it visits. On `v` it has visited document, limits, count, project, item, run_lock, slots, slot and entry. Then: `v["schema"] == "orq-status"`, `v["version"] == 1`, `v["file"] == <Q>`; `v["limits"]` is `{"wip":{"used":null,"allowed":2},"sessions":{"used":1,"allowed":2},"runners":{"used":0,"allowed":1}}`; `v["projects"][0]["stale_base"] == "not_checked"` and `v["projects"][1]["stale_base"] == "not_checked"`; `v["projects"][0]["in_progress"] == ["901","950"]`; the ids of `v["projects"][0]["items"]` are `["901","950"]`; the item `950` of `p1` has `run_lock` `{"path":"<P1>/.git/orq/run.lock","pid":4444,"item":"950","since":"2026-12-06T14:03:07.120Z"}` and `item_file_error` `"no item file docs/items/item-950-*.md"`; `v["projects"][1]["problem"]` is a string and its `wip` `{"used":null,"allowed":2}`; `v["slots"]["sessions"][0]` has `"index":1`, `"state":"held"`, `"pid":<P>`, `"alive":null`, `"session_dir":"<R>"`, `"detail":null` and `"path":"<F>/session-1.lock"`, and `[1]` has `"index":2`, `"state":"free"`, `"pid":null` and `"path":"<F>/session-2.lock"`; `v["entries"][0]` has `"list":"now"`, `"project":"p1"`, `"item":"901"`, `"state":"running"`, `"start":null`, `"reason":null`, `"phase":null`, `"holder":null`, `"area":null` and `"text":"running (pid 4343)"`, and `v["entries"][1]` has `"state":"waits"`, `"reason":"project_unread"` and `"text":"waits: project p2 cannot be read"`.

Every binary run is started with `output()`. No criterion puts a FIFO or device file where `orq status` reads, so no run waits, no wait or deadline is needed, and no test depends on timing. Held locks are the test's own descriptors, kept in named variables. A `hold` or `read_lock` that a sentence says is kept lives only until the end of that sentence (or bullet), and the test drops it before the next sentence. A check written as '`hold(X)` succeeds' takes the lock and drops it at once. Only these keep their locks across the whole case, until the case's last `status` run or probe is done: criterion 13's two `try_take` guards (until 'After both guards drop'), criterion 21's first bullet (until 'The lock dropped'), criterion 26's three held files, and criterion 28's `hold(L)` and held `F/session-1.lock`.

### Locked cases the change could affect

None changes, and none is expected to fail:
- `run_dry_run.rs`, `short_flags.rs`, `run_red.rs`, `run_worktree.rs` and `run_pack.rs`'s usage asserts: no locked case runs `orq status`, and `USAGE` does not change (fact 11);
- `report.rs`: `REPORT_USAGE` and `orq report` do not change;
- `slot_files.rs`, `journal_*.rs`, `journal_reader.rs`, `git_*.rs`: the adapters only gain trait impls and a private helper `judge` now calls; `judge`'s behavior does not change;
- `queue_plan.rs`, `queue_spec.rs`, `slotted.rs` and item 027's `item_lock.rs`, `item_lock_files.rs` and `run_item_lock.rs`: no planner, queue, slot or item-lock behavior changes (`plan_queue_failing_closed` is a new function beside `plan_queue`);
- `orq-arch`'s `every_crate_follows_the_blueprint`: no crate or dependency changes (fact 10);
- `crates/orq-adapter-item-files/tests/item_areas.rs`'s `real_items_load_and_item_023_declares_item_files_while_old_fixtures_hold_whole`: this file loads (`Area: cli, queue`, fact 12).

## Expected size

29 criteria, one test case each: 29 new cases, at most 34 when split, within the 36 this item allows, and no changed case (552 locked cases at 9f1046b, 572 once item 027 merges). No criterion is a control that passes before the GREEN; criterion 16's last check is a control inside a failing case. Budget per criterion:
- criteria 1 to 9 (`orq-core`): 1 each, at most 2 each for criteria 2, 4 and 9 when split (at most 12);
- criteria 10 to 12 (run lock probe): 1 each (3);
- criteria 13 and 14 (slot probe): 1 each, at most 2 for criterion 14 (at most 3);
- criterion 15 (item branches): 1 (1);
- criteria 16 to 29 (`orq-cli`): 1 each, at most 2 for criterion 21 when split (at most 15).

That is at most 34 cases. The binary criteria run `orq status` with real git and no waits, so together they add a few seconds to the suite. If the RED cannot cover a criterion within its budget, it stops before `shipcraft red` and reports.
