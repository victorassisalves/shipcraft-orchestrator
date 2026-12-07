# Item 022: A pure planner decides which Now items start and why the others wait (0.2 Flow)

Status: draft by Claude for the RED. Victor delegated the delivery of the 0.2 items autonomously. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the planner is one pure function in `orq-core`, `plan_queue`, in a new module `queue.rs`. It reads nothing and writes nothing. It gets facts that other items gather as plain values. No port, no adapter, no file format and no command in this item.
- choice 2: the planner gets the journal rows themselves, not a digest. The resume rule lives in one tested place, so items 028 and 030 never write it again.
- choice 3: for each entry, the first matching rule decides, in this order: unknown project, running, no facts, waits for a person (an ended row), done or branch exists, old layout, waits for a person (the resume rule), not in Now, started already, stale base, area, project limit, overall limit, can start. This differs from the notes' choice 14 order (done, waits for a person, in progress): a live process is the strongest fact, and a `refused`, `failed` or `wrong test` row must reach a person even when only the branch is left.
- choice 4: the reasons are closed enums: `EntryState`, `WaitReason` (with the holder and the shared area) and `PersonReason` (with the phase where there is one).
- choice 5: the resume rule is spec-05's, reading its two-interrupts condition as applying to both an open start and an `interrupted` end. The notes' choice 5 lists an open start with no condition; this item takes the stricter reading. A kept worktree resumes only when its last row is an `ok` end of `red`, or an open start or `interrupted` end of a phase whose two most recent ends are not both `interrupted`. Only end rows that exist count, so a phase killed with SIGKILL (which leaves an open start) gets three attempts where a signalled one gets two (Limits).
- choice 6: fail closed. A kept worktree with no row of the item waits for a person. An `ok` end of `green` or `fix` waits for a person with or without a checkout. With no checkout and no branch, only an `ok` end of `red`, an `interrupted` end, an open start or no row starts fresh.
- choice 7: the old layout holds the whole project and counts as work in progress, but the queue never starts it. With its locks free, it waits for a person (`OldLayout`). Spec-05 resumes only a kept worktree.
- choice 8: an area is a name compared exactly (item 023 lowercases it). An empty name is dropped, and a name `*` is the whole project. No `Area:` line, or no recorded areas for an item in progress, holds the whole project, shown as `*`. The holder named is the smallest item id, and the area named is the smallest shared name.
- choice 9: the limits and the stale base gate fresh starts only. A fresh start is gated by the areas of every item in progress. A resume is gated only by the areas of items that run (a held lock, a live child of this process, or a start earlier in this plan) and by every item in the old layout, which holds the whole project (spec-05 criterion 6). So two stopped worktrees never block each other. This is a reading of spec-05's area rule, not its words (Choices, 9).
- choice 10: a start in this plan counts, for every later entry of the same plan, as a live child of this process: it holds its areas, a fresh start adds one to work in progress, and a second entry of the same item is running.
- choice 11: Next and Later entries get a state but never start. Now entries are planned first, in their order, then the other entries, in theirs. The output keeps the input order.
- choice 12: the planner is deterministic and total. An entry of a project the queue file does not name waits (`UnknownProject`). A project the file names with no facts at all waits (`NoFacts`). Repeated facts are merged so that every fact counts (fail closed). Repeated project names in the file: the smallest limit counts.
- choice 13: the session and runner limits are not the planner's: slots enforce them in every run (items 025 and 026). `QueueLimits` carries them for item 024. Limits outside their bounds are used as given; item 024 refuses them.
- choice 14: additive only. No new dependency, no changed type, no locked test changes.
- choice 15: a branch with no worktree and not in the old layout is `Done` only when its last row is an `ok` end of `green` or `fix`. Any other branch with no worktree waits for a person with `BranchExists`, which covers a failed `git worktree add` (fact 1) and the slicing row's "branch exists".

The file is `docs/items/item-022-queue-planner.md`, so the branch is `item/022-queue-planner`.

From spec-05 (the queue, limits and area lock, 0.2 Flow), its notes (choices 2 to 9 and 14, and the slicing row 022), the roadmap's 0.2 ideas "Queue with Now, Next and Later", "Limits per project and overall" and "Area lock", ADR-001 (state comes from durable facts), ADR-004 (the core holds the scheduler; adapters gather facts), item 012 (journal rows and results), item 013 (resume closes open attempts), item 017 (worktrees, the old layout, a merged item keeps its branch, a refusal keeps an existing branch) and item 020 (a plain rerun after the PR stage can start a paid fix). Items 001 to 020 are on main and released as v0.2.0, and spec-05 is committed (eb6ab98). This item branches from there.

Today `orq run` runs one item, started by hand. 0.2 adds `orq queue`, which starts items as children within limits. Before any file, lock or child exists, the decision itself must be right: which Now item can start, and why each other entry waits. This item adds that decision as a pure function. Later items fill its inputs (023 the `Area:` line, 024 the queue file, 027 the item lock's areas, 028 the facts and the status view, 030 the loop, 031 the stale base).

## Discovery card

- Problem:
  - Spec-05 has many rules that meet in one decision: limits per project and overall, the area lock, the stale base, the old layout, a branch with no worktree, the resume rule, and the items this process already started. If each caller writes its own copy, `orq status` and `orq queue` drift apart.
  - A wrong decision costs money (a paid session after the PR stage, item 020) or breaks the "one or two teams" rule (BDR-001 BR-1).
- Success signal:
  - `plan_queue` with three Now items of one project, distinct areas and project limit 2 returns exactly two fresh starts, and the third entry waits with `ProjectLimit { used: 2, allowed: 2 }`.
  - Two Now items that share area `x`: the second waits with `AreaHeld { holder: "<first>", area: "x" }`, and a third item with another area starts.
  - A kept worktree whose last row is an `ok` end of `green` waits for a person; one whose last row is an `ok` end of `red` resumes.
  - A branch with no worktree is `Done` after an `ok` end of `green` or `fix`, and waits for a person otherwise.
  - The same input gives the same output, twice and with its facts in another order.
- Out of this item:
  - reading the queue file, its bounds and its location (item 024);
  - parsing `Area:` (item 023);
  - slots, the item lock and its text (items 025 to 027);
  - gathering facts from git, locks and the journal, and printing them (item 028);
  - the loop, children, signals and the fetch (items 030 to 032);
  - the discovery card gate, the inbox and the board (later 0.2 specs).
- Process: the RED session writes `crates/orq-core/tests/queue_plan.rs` and the stub `crates/orq-core/src/queue.rs` (the types in full, `Areas::shared_with` and `plan_queue` as stubs), plus `mod queue; pub use queue::*;` in `lib.rs`. No `Cargo.toml`, `Cargo.lock` or `architecture/blueprint.toml` change. orq runs `shipcraft red` and commits `test: RED for item 022`, or the RED commits the tests, the stubs and the lock together.

## Measured for this item

Checked on 2026-12-07 (UTC) on macOS 27.2 with git 2.54.0. Facts 1 and 2 ran in a throwaway repository with no remote under the session's scratch folder. Facts 6 to 8 ran in a scratch copy of the tracked files at eb6ab98 (`git archive`), with its own target folder. Both were deleted afterwards. Nothing ran in the real checkout. No agent, `gh` or `shipcraft` ran.

1. A failed add leaves a branch. With `<P>.orq/item-001` already holding a file, `git worktree add -b item/001-a <P>.orq/item-001 main` printed `Preparing worktree (new branch 'item/001-a')`, then `fatal: '../p.orq/item-001' already exists`, and exited 128. `git branch --list 'item/*'` then listed `item/001-a`. So a branch with no worktree is not always a merged item (item 017 choice 7). It can be a failed add, which leaves no row because the checkout comes before the first row (item 013 steps 6 and 7), or a refusal, after which item 017 removes `W` and keeps a branch that already existed (its criterion 11 (b)). Only a merged item has an `ok` end of `green` or `fix` as its last row (choice 15).
2. The old layout and a removed worktree in `git worktree list --porcelain`. With `item/003-c` checked out in the project and a worktree `<P>.orq/item-002` on `item/002-b`, the first record was the project with `branch refs/heads/item/003-c`, and the second the worktree with `branch refs/heads/item/002-b`. After `git worktree remove`, only the project's record was left, and both branches stayed. So the gatherer (item 028) can tell the old layout (the project's own record names the item's branch) from a worktree and from a branch with none.
3. A resume closes open attempts as `interrupted` (read, `crates/orq-core/src/pr/journaled/resumable.rs` lines 72 to 86, item 013 step 7): for each start row `open_attempts` returns, it appends `AttemptEnd::interrupted(<start>, now)` before the new attempt. So an open start is the `interrupted` end the next resume writes (choice 5).
4. The journal key's item is the item's id. `run_resumable` keys rows by `plan.item().id()` (`resumable.rs` line 73), and `ItemFiles` takes the id from the file name (`id_of`). A run given a path still writes rows under the id, so the planner matches an entry's item id against `AttemptKey::item`.
5. Types and helpers that already exist in `orq-core` (read): `Phase` (`Red`, `Green`, `Fix`; `Copy`, `Eq`, `Hash`, `#[non_exhaustive]`), `AttemptResult` (`Ok`, `WrongTest`, `Refused`, `Failed`, `Interrupted`; `Copy`, `Eq`, not `Hash`, `#[non_exhaustive]`), `AttemptKey`, `AttemptStart`, `AttemptEnd` and `JournalRow` (`PartialEq` only, since `AttemptEnd` holds an `f64` cost; `#[non_exhaustive]`). Rows are written for `red`, `green` and `fix` attempts only; `shipcraft pr` writes none. `open_attempts` (`resume.rs` line 38) defines an open start as a start whose key has no end row; orq writes an end only after its start, so a start that is the item's last row is open. There is no item id type: items are `&str`. The names `State`, `Fact`, `Item`, `Outcome`, `Plan` and `Report` are taken, so this item uses `Queue…`, `EntryState`, `WaitReason` and `PersonReason`. A `grep -rnw` of every new name over `crates` found none.
6. The frozen interface compiles. In the scratch copy, `crates/orq-core/src/queue.rs` held the interface below (first with the stub bodies, then with a scratch implementation), `lib.rs` gained `mod queue; pub use queue::*;`, and a scratch integration test built every type from outside the crate, including `WaitReason::AreaHeld { .. }` and `const F: EntryState = EntryState::CanStart(StartKind::Fresh)` (`#[non_exhaustive]` on the enums only). `cargo test -p orq-core` and `cargo check --workspace --all-targets` passed: every existing case of `orq-core` still passed.
7. The criteria are consistent and fail on the stubs. A scratch implementation of the Behavior below passed a scratch test that asserts every bullet of criteria 1 to 23, as written here (23 test functions, one per criterion). With the stub bodies of the Frozen interface instead, only criterion 1 passed.
8. This file loads as an item (a scratch test in `orq-adapter-item-files`, run in the scratch copy). Saved as `docs/items/item-022-queue-planner.md` in the scratch copy and loaded through `ItemFiles::load("022")`, it gave id `022`, lane `Behavior`, this file's title, and a frozen interface that starts with this file's Frozen interface code block and ends with the sentence on the stubs that follows it.
9. `orq-core`'s layer has `external = []` (`architecture/blueprint.toml`). The planner needs only `std`.

## Choices

1. A pure function, not a port. The decision has no I/O. Its inputs are facts that adapters gather (ADR-004: the core holds the scheduler). Reasons:
   - every rule is testable with values only, so this item needs no fake;
   - `orq status` (item 028) and `orq queue` (item 030) call the same function, so the view and the loop never disagree.
2. Raw facts in. Per item: the worktree, the old layout, the branch, the item lock, the run lock, the recorded areas, the declared areas and the journal rows. Per project: the stale base. The gatherer does not decide anything, such as "resumable" or "in progress". Rejected: a digest such as "last row class". Two callers would each compute it, untested.
3. The order of the rules. For each entry, the first rule that matches decides (Behavior, steps 1 to 15):
   - unknown project, running, no facts, waits for a person (an ended row), done or branch exists, old layout, waits for a person (the resume rule), not in Now, started already, stale base, area, project limit, overall limit, can start.
   - Running comes first after the project check. A held item lock, a held run lock or a live child is a process at work, whatever the journal's last row says.
   - An ended `refused`, `failed` or `wrong test` row comes before done. Item 017 keeps an existing branch after a refusal, so with done first such an item would read "done" and never reach a person. Neither order starts anything.
   - Waits for a person comes before "not in Now", so the status view shows the reason that needs a person in every list.
   - The area comes before the limits, because the area names a holder and tells the person more. The project limit comes before the overall limit, for the same reason.
   - The discovery card gate (a later 0.2 spec) becomes one more step after started already, with its own reason. Its fact will be an opt-out builder on `ItemFacts`, so `ItemFacts::new` keeps today's plans.
4. The reasons. `EntryState` is one of `Running`, `CanStart(Fresh | Resume)`, `Waits(WaitReason)`, `WaitsForPerson(PersonReason)` and `Done`. These are spec-05's status words. `WaitReason::AreaHeld` names the holder's item id and the shared area. The limits carry `used` and `allowed`, as the status view prints them. `PersonReason` names the phase of the last row where one decides. The enums are `#[non_exhaustive]`, so later reasons are additive. `PersonReason` is not `Copy`, so a later reason may carry text.
5. The resume rule, spec-05's, with its two-interrupts condition read as applying to an open start too (Status, choice 5). A kept worktree whose locks are free resumes only when its last row is:
   - an `ok` end of `red`; or
   - an open start, or an `interrupted` end, and the two most recent end rows of that row's phase are not both `interrupted`.
   - Any other last row waits for a person. The rule is written as this allow-list. In `queue.rs`, which is inside `orq-core`, the match on `JournalRow`, `AttemptResult` and `Phase` has no wildcard arm, so a new row kind, result or phase does not compile until someone decides its rule.
   - Only end rows that exist count. An open start is not an end, though the resume will close it as `interrupted` (fact 3). So after two `interrupted` ends of a phase, an open start of that phase waits too; after one, it resumes.
   - Rejected: counting an open start as one more `interrupted` end. It bounds a SIGKILLed phase at two attempts like a signalled one, but it is not what spec-05 says, and spec-05 criterion 10 counts `interrupted` rows. The PR raises it as an open question for Victor.
6. Edges the spec leaves open, decided to fail closed:
   - A kept worktree with no row of the item waits for a person (`NoRows`). Spec-05's resume list does not name it. The rows may be missing because a journal read lost them, and then a resume past the PR stage would pay for `shipcraft pr` (item 013 picks the phase from facts). A person resumes it by hand.
   - An `ok` end of `green` or `fix` waits for a person (`OkEnd`) with or without a checkout. With no checkout and no branch the item most likely merged and its branch was deleted (for example `gh pr merge --delete-branch`). `checkout_in` reads no journal row, so a fresh run would pay for a RED session on `main`.
   - No checkout and no branch, with an `ok` end of `red`, an `interrupted` end, an open start or no row: a fresh start. A person removed the branch and the worktree, and a fresh start is what they asked for.
7. The old layout holds the whole project and counts as work in progress (spec-05 criterion 6). Its recorded areas are ignored. The queue never starts it: spec-05 resumes only a kept worktree, and item 017 row 6 would run the session in the person's own checkout. With its locks free it waits for a person (`OldLayout`), who runs it by hand or moves it to a worktree.
8. The areas.
   - `Areas` is either the whole project or a set of names. Names are kept as given, sorted and without duplicates. Empty names are dropped. A name `*` makes the whole project. An empty list, or one with no name left, is the whole project. Item 023 trims and lowercases the names.
   - Two holdings share an area when either is the whole project (the area is then `*`) or they have a name in common (the smallest common name in byte order).
   - The holder named is the one with the smallest item id in byte order, so the reason does not depend on the order of the facts.
   - What an item in progress holds: the whole project in the old layout; else the areas its item lock recorded, or the whole project when none were recorded (spec-05); joined with the areas of its live child of this process or its start in this plan. Joining never holds less, so it fails closed.
9. Limits, the stale base and resumes.
   - Spec-05 counts every item in progress as work in progress, including one with a kept worktree that waits. A resume does not add one, so the limits do not gate it, and a lowered limit cannot strand a half-done item.
   - The stale base gates fresh starts only (spec-05: "resumes still run").
   - A fresh start is gated by the areas of every item in progress of its project. A resume is gated only by the items that run (a held item lock or run lock, a live child of this process, or a start earlier in this plan) and by every item in the old layout. The queue never starts an old-layout item, so a worktree that waits for it does not deadlock: a person resolves the old layout. Its declared areas may have changed while it was stopped, so a running holder still blocks it. A stopped worktree does not, so two stopped worktrees that share an area cannot block each other forever. The first in Now order resumes, and its start then blocks the second.
   - This is a reading of spec-05, not its words. Spec-05 says the queue does not start an item that shares an area with an item in progress, and a resume starts a child. Read literally, two stopped worktrees that share an area (for example two hand runs, which hold `*`) would never resume, against spec-05 criterion 10 ("exactly 1 child resumes it"). This item reads the area rule as "never two running items in one area". The PR raises it as an open question for Victor.
10. A start counts at once. The plan is the queue's whole decision for one tick. A child spawned from it takes its item lock a few milliseconds later. So inside the plan, a start is a live child of this process. It holds its areas, a fresh start adds one to work in progress, and a second entry of the same item (item 024 refuses duplicates, but the planner must not start twice) is running.
11. Next and Later never start. Their entries still get a state, because `orq status` prints one per entry. Their items still count, through their facts, as work in progress and as holders of areas. Planning Now first makes a Next entry's state independent of where it sits in the slice.
12. Determinism and totality.
    - The output depends on the values only: the entries' order (the Now order) decides the starts. Facts of distinct projects and items may come in any order; `in_progress` is sorted; the holder is the smallest id.
    - Every input has an answer, with no panic. An entry whose project the queue file does not name waits with `UnknownProject` (item 024 refuses such a file, but the planner must not guess a limit). A project the file names with no `ProjectFacts` waits with `NoFacts`: the planner cannot tell "nothing exists" from "the gatherer failed", and a healthy gatherer always sends one per project because the stale base needs it. An item with no `ItemFacts` inside a project that has facts is fresh and holds the whole project.
    - Repeated facts are merged, so that every fact counts. A project's stale base is set when any copy sets it. An item's worktree, old layout, branch, item lock and run lock are set when any copy sets them. Its recorded areas are the join of the copies that recorded some, and its declared areas the join of every copy's. Its rows are those of the first copy that has rows. Rejected: "the first copy counts", which drops a held lock, a stale base or a held area when the gatherer repeats itself.
    - Repeated project names in `projects`: the smallest `wip()` counts.
13. What the planner leaves out:
    - the session and runner limits (slots, items 025 and 026);
    - the queue file's bounds (item 024): limits are used as given, and a limit of 0 here means nothing fresh starts. Rejected: clamping in the planner, which would hide a reader bug and change the `allowed` the status view prints;
    - whether an item file exists or has a discovery card (the child refuses, and a later spec adds the gate).
14. Additive only. A new module, new names, no changed signature, no new dependency (fact 9). `orq-cli` does not call the planner yet.
15. `Done` and `BranchExists`. A branch with no worktree and not in the old layout is never started (spec-05). Spec-05 criterion 8 asks the status view to name the reason, and the journal tells the cases apart without `gh`: a merged item's last row is an `ok` end of `green` or `fix` (a mechanical item runs `green`), while a failed add leaves no row (fact 1) and a refusal leaves its `refused` end. So `Done` needs that `ok` end, and any other branch with no worktree waits for a person with `BranchExists`. Rejected: `Done` for every branch with no worktree, which shows a stuck item as finished.

## Behavior

### Types (`orq-core`, pure, new module `queue.rs`)

The types of the Frozen interface. Constructors and accessors keep what they are given, with these exceptions:
- `Areas::named(names)` drops empty names, keeps each distinct name once, sorted in byte order, and gives `Areas::whole()` when a name is `*` or no name is left. `names()` is empty for the whole project. `is_whole()` is true only for the whole project.
- `ItemFacts::with_rows(rows)` keeps only the rows whose `key().item()` equals the item's id, in the given order. A second call replaces the first.
- `ItemFacts::new(id)` has no worktree, no old layout, no branch, no item lock, no run lock, no recorded areas, `Areas::whole()` as its declared areas, and no rows. `with_areas` sets the declared areas (the item file's `Area:` line), and `with_recorded_areas` the areas the item lock recorded.
- `ProjectFacts::new(project)` has no stale base and no items. `with_item` appends one.
- `QueueLimits::default()` is `QueueLimits::new(2, 2, 1)`: spec-05's defaults for work in progress overall, sessions and runners.

`Areas::shared_with(other)`: `Some("*")` when either is the whole project; else `Some` of the smallest name in byte order that both hold; else `None`. The join of two holdings is the whole project when either is; else the union of names.

### `plan_queue`

Words used below:
- The project's facts: the merge (choice 12) of every `ProjectFacts` whose `project()` is the entry's project. The item's facts: the merge of every `ItemFacts` of the project's facts whose `id()` is the entry's item. When there is none, `ItemFacts::new(<item>)`.
- Worktree: the item's facts have a worktree. Old layout: they have the old layout. No checkout: neither.
- In progress from facts: a worktree, the old layout, a held item lock or a held run lock.
- Runs from facts: a held item lock or a held run lock.
- Live: a `StartedHere` of the entry's project and item with `alive()` true, or a start earlier in this plan of that project and item.
- The last row: the last of the item's rows. A start that is the last row is an open start (fact 5).
- An `ok` end after red: an end row whose result is `Ok` and whose phase is `Green` or `Fix`.

First, before any entry, the planner gathers what is held:
1. Each item in progress from facts, over the merged facts of every project: it is in progress in its project. It holds `Areas::whole()` in the old layout, else its recorded areas, else `Areas::whole()`. It runs when it runs from facts.
2. Each `StartedHere` with `alive()` true: its project and item are in progress, and it runs. It holds its start's areas, joined with what step 1 gave it.
3. `in_progress()` is the set of (project, item) pairs from steps 1 and 2, sorted by project then item, in byte order. It never changes during the plan.
4. Work in progress, for the limits: the pairs of step 3, plus each fresh start of this plan. Per project, the pairs of that project; overall, all pairs, whatever their project.

Then the planner decides each entry. It takes the Now entries in their order, then the other entries in their order. For each, the first matching step gives its state:
1. The entry's project is not the `name()` of any `QueueProject`: `Waits(UnknownProject)`.
2. The item runs from facts, or the entry's item is live: `Running`.
3. No `ProjectFacts` names the entry's project: `Waits(NoFacts)`.
4. The last row is an end whose result is `Refused`, `Failed` or `WrongTest`: `WaitsForPerson(Refused(p))`, `WaitsForPerson(Failed(p))` or `WaitsForPerson(WrongTest(p))`, with `p` that row's phase. This holds with or without a checkout or a branch.
5. A branch, no worktree and not the old layout: `Done` when the last row is an `ok` end after red; else `WaitsForPerson(BranchExists)`.
6. The old layout: `WaitsForPerson(OldLayout)`.
7. The last row is an `ok` end after red: `WaitsForPerson(OkEnd(p))`, with or without a worktree.
8. A worktree, and the resume rule says no:
   - no row: `WaitsForPerson(NoRows)`;
   - the last row is an open start or an `Interrupted` end of phase `p`, and the last two of `p`'s end rows, in row order, both have the result `Interrupted`: `WaitsForPerson(TwoInterrupts(p))`. A start row is never counted as an end.
   - What is left resumes: an `Ok` end of `Red`, or an open start or `Interrupted` end that passes the count. The match has no wildcard arm (choice 5).
9. The entry is not in `QueueList::Now`: `Waits(NotInNow)`.
10. Some `StartedHere` names the entry's project and item (its child ended, since step 2 caught a live one): `Waits(StartedAlready)`.
11. No checkout, and the project's facts have the stale base: `Waits(StaleBase)`.
12. The areas the entry would start with share an area with what another item of the same project holds: what steps 1 and 2 gave it, joined with its starts earlier in this plan. For a fresh start (no checkout), every such item counts. For a resume (a worktree), only those that run count: they run from facts, are live in `started_here`, or started earlier in this plan. An item in the old layout always counts, running or not (spec-05 criterion 6). Then `Waits(AreaHeld { holder, area })`, where `holder` is the smallest such item id in byte order and `area` is `shared_with` of the entry's areas and that holder's joined areas. The entry's own item never holds against itself.
13. No checkout, and the project's work in progress is at least the smallest `wip()` of the `QueueProject`s with the entry's project as `name()`: `Waits(ProjectLimit { used, allowed })`, with `used` that count and `allowed` that `wip()`.
14. No checkout, and the overall work in progress is at least `limits.wip()`: `Waits(OverallLimit { used, allowed })`.
15. Otherwise `CanStart(Resume)` with a worktree, else `CanStart(Fresh)`. The planner appends `QueueStart::new(<project>, <item>, <kind>, <areas>)` to `starts()`. From here on, the start is live and runs for later entries, holds its areas, and, when fresh, adds one to work in progress.

The areas an entry would start with: the item's declared areas (`with_areas`, `Areas::whole()` by default). The old layout never reaches step 12 (step 6).

`entries()` holds one `PlannedEntry` per input entry, in the input order, each with its entry and its state. `starts()` is in the order the steps above made them. `limits.sessions()` and `limits.runners()` are not read.

The function never panics and never reads the clock, the environment or a file. The same arguments give an equal `QueuePlan`.

### Limits and open points for later items (not tested here)

- Live check: none. The function is pure, and every rule is covered by a unit case. The first live use is item 028's `orq status` on a real queue file.
- The planner trusts its facts, and its fail-closed rules cover only what it can see. Item 028 must:
  - send a `ProjectFacts` for every project of the file, and report every fact of spec-05's "in progress" list, including the old layout (fact 2);
  - send an `ItemFacts` with the item's journal rows for the item of every queue entry, also when the item has no worktree, branch or lock. Otherwise a fresh item whose run was refused starts again in every new queue process (spec-05 criterion 9). Rows on `ProjectFacts`, read once per repository, are a possible additive change if this proves easy to get wrong;
  - not plan a project from a journal it could not read or that skipped a line. An unreadable journal flag (`ProjectFacts::with_unreadable_journal`, with a person reason) is a possible additive change;
  - pass recorded areas only when the item lock's text belongs to the current run (newer than the item's last start row); a later hand run without `--queue` writes no text, and old areas would apply instead of `*`.
- After a child is SIGKILLed while its session lives on, its locks are free and the planner plans a resume. Item 013 refuses it while the session lives, and that uses up the item's start in this process (`StartedAlready`). A live-session fact (`ItemFacts::with_live_session`, from the existing `SessionProbe` port) giving `Running` is a possible additive change.
- `shipcraft pr` writes no row. A resume whose last row is one `interrupted` green or fix end can reach the PR stage once per queue process, not once per interrupt. The inbox spec's "stopped because" record is the fix. The PR raises this.
- An item merged after a resume that went to the PR stage keeps an `interrupted` last row, so a branch with no worktree then waits for a person (`BranchExists`) instead of `Done`. A person removes it from the queue.
- An item whose branch was deleted after an `ok` end of `green` or `fix` waits for a person (`OkEnd`) until the person removes it from the queue (choice 6).
- The holder named is the smallest item id, not the item that started first. Two holders of one area show one of them.
- An area name is compared exactly. `Journal` and `journal` are two areas unless item 023 lowercases them (it does, as spec-05 says).
- A phase killed with SIGKILL leaves an open start, which is not an end. So a SIGKILLed phase gets three attempts before it waits for a person, where a signalled one gets two (choice 5).
- A resume holds a stopped worktree's area against nothing: a resumed item may run next to a stopped worktree that shares an area (choice 9). A free old-layout item still blocks every resume of its project (spec-05 criterion 6). The stopped one then waits while the resumed one runs.
- Item 024 fills `QueueProject` from the file: the name, and the per-project limit with its default 2 when the file gives none. The project's path is not the planner's; item 024 adds it to `QueueProject` as an additive builder and accessor, not as a parallel type. The phase and attempt the status view prints come from the rows item 028 already read, not from the plan.
- Without a checkout and a branch, an `ok` end of `red`, an `interrupted` end or an open start starts fresh (choice 6). A person who removes a worktree and its branch after two interrupts gets a fresh, paid start.
- `started_here` is the caller's memory. A queue restarted after a crash has none, so an item whose child ended may start again in the new process (spec-05's risks: the journal rule is the durable guard).
- A plan with a project limit of 0 or an overall limit of 0 starts nothing fresh, and resumes still run. Item 024 refuses such a file.
- An in-progress item of a project the queue file does not name counts toward the overall limit, if its facts are given. Item 028 gathers facts only for the file's projects. A live child of a project the file no longer names shows as `UnknownProject`, not `Running` (step 1); item 024 refuses such a file.
- A second entry of an item the plan starts shows as `Running` though, in `orq status`, nothing runs yet. Item 024 refuses duplicate entries across every list.
- `QueuePlan` has no constructor but `Default`. A later caller that needs one adds it.
- Status words, text and JSON are item 028's. This item fixes only the values.

## Frozen interface

```rust
// orq-core: new items only, in the new module `queue.rs`, re-exported from the crate root.

/// Which list of the queue file an entry is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum QueueList {
    Now,
    Next,
    Later,
}

/// One entry of the queue file: `<project> <item id>` in a list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueEntry { /* private */ }
impl QueueEntry {
    pub fn new(project: &str, item: &str, list: QueueList) -> QueueEntry;
    pub fn project(&self) -> &str;
    pub fn item(&self) -> &str;
    pub fn list(&self) -> QueueList;
}

/// A project the queue file names, with its work-in-progress limit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueProject { /* private */ }
impl QueueProject {
    pub fn new(name: &str, wip: u32) -> QueueProject;
    pub fn name(&self) -> &str;
    pub fn wip(&self) -> u32;
}

/// The queue file's overall limits. The planner reads `wip` only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueueLimits { /* private */ }
impl QueueLimits {
    pub fn new(wip: u32, sessions: u32, runners: u32) -> QueueLimits;
    pub fn wip(&self) -> u32;
    pub fn sessions(&self) -> u32;
    pub fn runners(&self) -> u32;
}
/// `QueueLimits::new(2, 2, 1)`.
impl Default for QueueLimits {}

/// What an item holds of its project: the whole project, or named areas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Areas { /* private */ }
impl Areas {
    pub fn whole() -> Areas;
    /// Drops empty names; each distinct name once, sorted in byte order. A name `*`, or no
    /// name left, gives `whole()`.
    pub fn named(names: &[&str]) -> Areas;
    pub fn is_whole(&self) -> bool;
    /// Empty for the whole project.
    pub fn names(&self) -> &[String];
    /// `Some("*")` when either is whole; else the smallest common name; else `None`.
    pub fn shared_with(&self, other: &Areas) -> Option<String>;
}

/// What the gatherer found for one item of a project.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemFacts { /* private */ }
impl ItemFacts {
    pub fn new(id: &str) -> ItemFacts;
    pub fn id(&self) -> &str;
    /// `<main checkout>.orq/item-<id>` is in `git worktree list`.
    pub fn with_worktree(self) -> ItemFacts;
    /// The item's branch is checked out in the project checkout itself.
    pub fn with_old_layout(self) -> ItemFacts;
    /// The item's branch exists.
    pub fn with_branch(self) -> ItemFacts;
    /// The item lock under `<file>.orq/items/` is held.
    pub fn with_item_lock(self) -> ItemFacts;
    /// The run lock of the item's checkout is held.
    pub fn with_run_lock(self) -> ItemFacts;
    /// The areas the item lock's text recorded when the run started or resumed.
    pub fn with_recorded_areas(self, areas: Areas) -> ItemFacts;
    /// The areas the item file's `Area:` line declares now.
    pub fn with_areas(self, areas: Areas) -> ItemFacts;
    /// Keeps the rows whose key's item is this id, in order; replaces earlier rows.
    pub fn with_rows(self, rows: &[JournalRow]) -> ItemFacts;
}

/// What the gatherer found for one project.
#[derive(Debug, Clone, PartialEq)]
pub struct ProjectFacts { /* private */ }
impl ProjectFacts {
    pub fn new(project: &str) -> ProjectFacts;
    pub fn project(&self) -> &str;
    /// The local `main` is behind `origin/main`.
    pub fn with_stale_base(self) -> ProjectFacts;
    pub fn with_item(self, item: ItemFacts) -> ProjectFacts;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum StartKind {
    /// No checkout yet: the child makes the worktree.
    Fresh,
    /// A kept worktree.
    Resume,
}

/// A child the plan starts, with the areas it holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueStart { /* private */ }
impl QueueStart {
    pub fn new(project: &str, item: &str, kind: StartKind, areas: Areas) -> QueueStart;
    pub fn project(&self) -> &str;
    pub fn item(&self) -> &str;
    pub fn kind(&self) -> StartKind;
    pub fn areas(&self) -> &Areas;
}

/// A start this queue process made, and whether its child still runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartedHere { /* private */ }
impl StartedHere {
    pub fn new(start: QueueStart, alive: bool) -> StartedHere;
    pub fn start(&self) -> &QueueStart;
    pub fn alive(&self) -> bool;
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum WaitReason {
    UnknownProject,
    /// The queue file names the project, and the gatherer sent no facts for it.
    NoFacts,
    NotInNow,
    StartedAlready,
    StaleBase,
    AreaHeld { holder: String, area: String },
    ProjectLimit { used: u32, allowed: u32 },
    OverallLimit { used: u32, allowed: u32 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum PersonReason {
    Refused(Phase),
    Failed(Phase),
    WrongTest(Phase),
    /// An `ok` end of green or fix: the PR stage may have run.
    OkEnd(Phase),
    TwoInterrupts(Phase),
    /// A kept worktree with no journal row of the item.
    NoRows,
    /// A branch with no worktree whose last row is not an `ok` end of green or fix: a failed
    /// `git worktree add`, a refusal that kept the branch, or a removed worktree.
    BranchExists,
    /// The item's branch is checked out in the project checkout; the queue never starts it.
    OldLayout,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum EntryState {
    Running,
    CanStart(StartKind),
    Waits(WaitReason),
    WaitsForPerson(PersonReason),
    /// The item's branch exists with no worktree and not in the old layout, and its last row
    /// is an `ok` end of green or fix: merged. The queue never starts it.
    Done,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedEntry { /* private */ }
impl PlannedEntry {
    pub fn new(entry: QueueEntry, state: EntryState) -> PlannedEntry;
    pub fn entry(&self) -> &QueueEntry;
    pub fn state(&self) -> &EntryState;
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct QueuePlan { /* private */ }
impl QueuePlan {
    pub fn starts(&self) -> &[QueueStart];
    /// One per input entry, in the input order.
    pub fn entries(&self) -> &[PlannedEntry];
    /// (project, item) pairs in progress before this plan's starts, sorted.
    pub fn in_progress(&self) -> &[(String, String)];
}

/// Pure: reads nothing and writes nothing (item 022's Behavior).
pub fn plan_queue(
    entries: &[QueueEntry],
    projects: &[QueueProject],
    facts: &[ProjectFacts],
    limits: &QueueLimits,
    started_here: &[StartedHere],
) -> QueuePlan;
```

The stubs hold every type, constructor and accessor in full, `Areas::named` included. `Areas::shared_with` returns `None`, and `plan_queue` returns `QueuePlan::default()`.

## Acceptance criteria (countable)

All in `crates/orq-core/tests/queue_plan.rs`, with `use orq_core::*;`. Helpers, defined in the test file:
- `role()` = `Role { agent: "codex".into(), model: None, effort: None }`; `t(n)` = `Timestamp::from_unix_millis(1_800_000_000_000 + u64::from(n) * 1000)`, with `n: u32`.
- `s(item, phase, n)` = `JournalRow::Start(AttemptStart::new(AttemptKey::new(item, phase, n), &role(), t(n), "none"))`.
- `e(item, phase, n, result)` = `JournalRow::End(AttemptEnd::new(AttemptKey::new(item, phase, n), t(n + 1), result))`.
- `now(p, i)`, `next(p, i)`, `later(p, i)` = `QueueEntry::new(p, i, QueueList::Now / Next / Later)`. In the lists below, `now 001` is short for `now("p", "001")`, and likewise for `next` and `later`.
- Names: `Red`, `Green` and `Fix` are `Phase` variants. Inside `e(...)`, `Ok`, `Refused`, `Failed`, `WrongTest` and `Interrupted` are `AttemptResult` variants. Inside `person(...)`, `Refused(..)`, `Failed(..)`, `WrongTest(..)`, `OkEnd(..)`, `TwoInterrupts(..)`, `NoRows`, `BranchExists` and `OldLayout` are `PersonReason` variants. Inside `waits(...)`, the names are `WaitReason` variants. `EntryState::Running` and `EntryState::Done` are written `Running` and `Done`. The test writes `AttemptResult` and `PersonReason` variants with their enum path (or a short alias such as `use AttemptResult as AR;`) and never glob-imports either enum, because both have `Refused`, `Failed` and `WrongTest`, and `Ok` would clash with `Result::Ok`.
- `a(names)` = `Areas::named(names)`; `W` is `Areas::whole()`, written as a function `w()` in the test (it is not a `const fn`).
- `item(id, names)` = `ItemFacts::new(id).with_areas(a(names))`; `item(id, &[])` declares the whole project.
- `kept(id, names, rows)` = `item(id, names).with_worktree().with_branch().with_rows(rows)`: a kept worktree with free locks.
- `facts(p, items)` = `ProjectFacts::new(p)` with each of `items` added by `with_item`, in order. `facts("p", [])` is a project with facts and no item.
- `pr(name, wip)` = `QueueProject::new(name, wip)`; `lim(x)` = `QueueLimits::new(x, 2, 1)`.
- `plan(entries, projects, facts, x, here)` = `plan_queue(entries, projects, facts, &lim(x), here)`.
- `states(&plan)` = the `state()` of each of `plan.entries()`, cloned, in order.
- `fresh(p, i, areas)` and `resume(p, i, areas)` = `QueueStart::new(p, i, StartKind::Fresh / Resume, areas)`; `here(start, alive)` = `StartedHere::new(start, alive)`.
- `F` = `EntryState::CanStart(StartKind::Fresh)`; `R` = `EntryState::CanStart(StartKind::Resume)`; `held(h, x)` = `EntryState::Waits(WaitReason::AreaHeld { holder: h.into(), area: x.into() })`; `waits(r)` = `EntryState::Waits(r)`; `person(r)` = `EntryState::WaitsForPerson(r)`.
- `red_ok(i)` = `vec![s(i, Red, 1), e(i, Red, 1, Ok)]`.
- Comparisons: `Some("b")` means `Some("b".to_string())`, and `in_progress()` is compared with a `Vec<(String, String)>` built from the pairs given.

Unless a criterion says otherwise, there is one project `p` with `pr("p", 2)`, the overall limit is 2 (`lim(2)`), and `started_here` is empty. "Starts" means `plan.starts()`, compared with `assert_eq!` to the exact slice given. Each criterion lists its cases; a case asserts every bullet under it.

### Types and areas

1. The types (a control: it passes before the GREEN, since the stubs hold the types in full).
   - `a(&["b", "a", "b"]).names()` is `["a", "b"]`; `a(&["A", "a"]).names()` is `["A", "a"]`; `a(&[])` equals `W`, and `W.is_whole()` is true with empty `names()`; `a(&["a"]).is_whole()` is false. `a(&["*", "a"])` and `a(&[""])` equal `W`; `a(&["", "b"]).names()` is `["b"]`.
   - `QueueLimits::default()` equals `QueueLimits::new(2, 2, 1)`, whose `wip()`, `sessions()` and `runners()` are 2, 2 and 1.
   - `QueueEntry::new("p", "001", QueueList::Later)` has `project()` `p`, `item()` `001` and `list()` `Later`. `pr("p", 1)` has `name()` `p` and `wip()` 1. `fresh("p", "001", a(&["x"]))` has `project()`, `item()`, `kind()` `Fresh` and `areas()` as given. `here(fresh(...), false)` has that `start()` and `alive()` false. `ItemFacts::new("001").id()` is `001`; `ProjectFacts::new("p").project()` is `p`. `PlannedEntry::new(now("p", "001"), F)` has that `entry()` and `state()`. `QueuePlan::default()` has empty `starts()`, `entries()` and `in_progress()`.
2. `shared_with` (1 case): `a(&["a", "b"])` with `a(&["c", "b"])` is `Some("b")`, and the reverse too; `a(&["x", "b", "a"])` with `a(&["b", "a"])` is `Some("a")`; `a(&["a"])` with `a(&["c"])` is `None`; `W` with `a(&["c"])`, `a(&["c"])` with `W`, and `W` with `W` are `Some("*")`.

### Starts, limits and areas

3. Nothing to start, or no facts (1 case).
   - `plan(&[], &[pr("p", 2)], &[], 2, &[])` equals `QueuePlan::default()`.
   - `[next("p", "001"), later("p", "002")]` with `facts("p", [item("001", &["a"]), item("002", &["b"])])`: no starts; states `[waits(NotInNow), waits(NotInNow)]`; `in_progress()` empty.
   - `plan(&[now 001], &[pr("p", 2)], &[], 2, &[])` (no `ProjectFacts` at all): states `[waits(NoFacts)]`; no starts. The same with entries `[next 001]`: states `[waits(NoFacts)]`. The same with entries `[now 001]` and `started_here` `[here(fresh("p", "001", a(&["a"])), false)]`: states `[waits(NoFacts)]`.
4. The project limit (spec-05 criterion 1) (1 case).
   - `[now 001, now 002, now 003]` of `p`, with `facts("p", [item("001", &["a"]), item("002", &["b"]), item("003", &["c"])])`, overall 4: states `[F, F, waits(ProjectLimit { used: 2, allowed: 2 })]`; starts `[fresh("p", "001", a(&["a"])), fresh("p", "002", a(&["b"]))]`.
   - The same with `pr("p", 1)`: states `[F, waits(ProjectLimit { used: 1, allowed: 1 }), waits(ProjectLimit { used: 1, allowed: 1 })]`.
   - The same entries with `facts("p", [])` and `pr("p", 2)`: each item declares the whole project, so states `[F, held("001", "*"), held("001", "*")]` and starts `[fresh("p", "001", W)]`.
5. The overall limit (spec-05 criterion 3) (2 cases).
   - (a) Projects `pr("p", 2)` and `pr("q", 2)`; entries `[now("p", "001"), now("q", "001"), now("p", "002"), now("q", "002")]`; facts `facts("p", [item("001", &["a"]), item("002", &["b"])])` and `facts("q", [item("001", &["a"]), item("002", &["b"])])`; overall 2: states `[F, F, waits(OverallLimit { used: 2, allowed: 2 }), waits(OverallLimit { used: 2, allowed: 2 })]`; starts `[fresh("p", "001", a(&["a"])), fresh("q", "001", a(&["a"]))]`.
   - (b) An item of another project, in no list, counts, and the project limit is named before the overall one. Projects `pr("p", 1)` and `pr("q", 2)`; facts `facts("p", [item("001", &["a"]), item("002", &["b"])])` and `facts("q", [ItemFacts::new("007").with_worktree().with_branch().with_run_lock()])`; entries `[now("p", "001"), now("p", "002")]`; overall 2: states `[F, waits(ProjectLimit { used: 1, allowed: 1 })]`. The same with `pr("p", 2)`: states `[F, waits(OverallLimit { used: 2, allowed: 2 })]`. In both, `in_progress()` is `[("q", "007")]`.
6. The area lock (spec-05 criterion 4) (2 cases).
   - (a) `facts("p", [item("001", &["a", "x"]), item("002", &["x"]), item("003", &["c"])])`, entries `[now 001, now 002, now 003]`, overall 2: states `[F, held("001", "x"), F]`; starts `[fresh("p", "001", a(&["a", "x"])), fresh("p", "003", a(&["c"]))]`.
   - (b) The same area name in two projects does not conflict, and the area is named before a limit. Projects `pr("p", 1)` and `pr("q", 2)`; facts `facts("p", [item("001", &["x"]), item("002", &["x"])])` and `facts("q", [item("001", &["x"])])`; entries `[now("p", "001"), now("q", "001"), now("p", "002")]`; overall 4: states `[F, F, held("001", "x")]`.
7. No `Area:` holds the whole project (spec-05 criterion 5) (1 case).
   - `facts("p", [item("001", &[]), item("002", &["b"])])`, entries `[now 001, now 002]`, overall 2: states `[F, held("001", "*")]`; starts `[fresh("p", "001", W)]`.
   - The same facts with entries `[now 002, now 001]`: states `[F, held("002", "*")]`; starts `[fresh("p", "002", a(&["b"]))]`.

### Items in progress

8. Recorded areas, or the whole project (2 cases).
   - (a) A hand run with no recorded areas holds the whole project. Projects `pr("p", 2)` and `pr("q", 2)`; facts `facts("p", [item("005", &["b"]).with_worktree().with_branch().with_run_lock(), item("001", &["a"])])` and `facts("q", [item("001", &["a"])])`; entries `[now("p", "001"), now("q", "001")]`; overall 4: states `[held("005", "*"), F]` (005 declares `b`, but a hand run records no areas, so it holds `*`).
   - (b) Areas are frozen at start (spec-05 criterion 7). `facts("p", [item("005", &["b"]).with_worktree().with_branch().with_item_lock().with_recorded_areas(a(&["a"])), item("001", &["a"]), item("002", &["b"])])`; entries `[now 001, now 002]`; `pr("p", 3)`, overall 4: states `[held("005", "a"), F]`.
9. The old layout (spec-05 criterion 6) (2 cases).
   - (a) `facts("p", [ItemFacts::new("009").with_old_layout().with_branch().with_item_lock().with_recorded_areas(a(&["z"])), item("002", &["b"])])`; entries `[now 002]`; overall 2: states `[held("009", "*")]`; no starts; `in_progress()` is `[("p", "009")]`.
   - (b) A free old layout is never started and still holds the whole project. `facts("p", [item("009", &["z"]).with_old_layout().with_branch().with_rows(&red_ok("009")), item("002", &["y"])])`; entries `[now 009, now 002]`; overall 2: states `[person(OldLayout), held("009", "*")]`; no starts.
     - The same facts with `kept("003", &["c"], &red_ok("003"))` added, entries `[now 003]`: states `[held("009", "*")]`; no starts.
10. The holder named (1 case). `facts("p", [item("007", &[]).with_worktree().with_branch().with_item_lock().with_recorded_areas(a(&["m", "n"])), item("004", &[]).with_worktree().with_branch().with_item_lock().with_recorded_areas(a(&["n"])), item("006", &["n", "m"]), item("003", &["m"]), item("010", &["q"]), item("002", &["q"])])`; entries `[now 006, now 003, now 010, now 002]`; `pr("p", 9)`, overall 9: states `[held("004", "n"), held("007", "m"), F, held("010", "q")]`; starts `[fresh("p", "010", a(&["q"]))]`.
11. Done, or a branch that waits (spec-05 criterion 8) (1 case).
    - `facts("p", [item("004", &[]).with_branch().with_rows(&[s("004", Green, 1), e("004", Green, 1, Ok)]), item("001", &["a"])])`; entries `[now 004, later 004, now 001]`; `pr("p", 1)`, overall 1: states `[Done, Done, F]`; starts `[fresh("p", "001", a(&["a"]))]`; `in_progress()` empty.
    - `facts("p", [item("005", &["e"]).with_branch(), item("006", &["f"]).with_branch().with_rows(&red_ok("006")), item("008", &["h"]).with_branch().with_rows(&[s("008", Fix, 1), e("008", Fix, 1, Ok)])])` (005 has no rows); entries `[now 005, now 006, now 008]`: states `[person(BranchExists), person(BranchExists), Done]`; no starts.

### Waits for a person and the resume rule

12. An ended row waits for a person (spec-05 criterion 9) (1 case).
    - For each `(result, reason)` of `(Refused, Refused(Red))`, `(Failed, Failed(Red))` and `(WrongTest, WrongTest(Red))`: entries `[now 001]`, `facts("p", [item("001", &["a"]).with_rows(&[s("001", Red, 1), e("001", Red, 1, result)])])` (no branch, no worktree): states `[person(reason)]`; no starts.
    - `facts("p", [kept("001", &["a"], &[s("001", Red, 1), e("001", Red, 1, Ok), s("001", Green, 1), e("001", Green, 1, Failed)])])`, entries `[next 001]`: states `[person(Failed(Green))]`.
    - Only the last row counts: `kept("001", &["a"], &[s("001", Red, 1), e("001", Red, 1, Refused), s("001", Red, 2), e("001", Red, 2, Ok)])`, entries `[now 001]`: states `[R]`; starts `[resume("p", "001", a(&["a"]))]`.
    - A refusal that kept the branch is not done: `facts("p", [item("001", &["a"]).with_branch().with_rows(&[s("001", Red, 1), e("001", Red, 1, Refused)])])`, entries `[now 001]`: states `[person(Refused(Red))]`; no starts.
13. A kept worktree resumes (spec-05 criterion 10, first half) (2 cases). Entries `[now 001]`, facts `facts("p", [kept("001", &["a"], rows)])`.
    - (a) For each `rows`, the states are `[R]` and the starts `[resume("p", "001", a(&["a"]))]`: `red_ok("001")`; `[s("001", Red, 1)]` (an open start, no end before it); `[s("001", Red, 1), e("001", Red, 1, Ok), s("001", Green, 1), e("001", Green, 1, Interrupted)]` (one interrupt); `[s("001", Green, 1), e("001", Green, 1, Interrupted), s("001", Green, 2)]` (an open start after one interrupt of its phase).
    - (b) Rows of other items do not count, and no row waits. `[s("001", Red, 1), e("001", Red, 1, Ok), s("002", Green, 1), e("002", Green, 1, Failed)]`: states `[R]` and starts `[resume("p", "001", a(&["a"]))]`. `[]` (no row) and `[s("002", Green, 1), e("002", Green, 1, Failed)]` (rows of another item only): states `[person(NoRows)]`; no starts. All are given to `with_rows`.
14. Two interrupts (spec-05 criterion 10, second half) (2 cases). Entries `[now 001]`, facts `facts("p", [kept("001", &["a"], rows)])`.
    - (a) `rows` = `[s("001", Green, 1), e("001", Green, 1, Interrupted), s("001", Green, 2), e("001", Green, 2, Interrupted)]`: states `[person(TwoInterrupts(Green))]`, no starts. `rows` = those four rows and then `s("001", Green, 3)` (an open start after two interrupts of its phase): the same.
    - (b) Other phases and older ends do not count. Each of these gives states `[R]`: `[s("001", Green, 1), e("001", Green, 1, Interrupted), s("001", Fix, 1), e("001", Fix, 1, Interrupted)]`; `[s("001", Fix, 1), e("001", Fix, 1, Ok), s("001", Fix, 2), e("001", Fix, 2, Interrupted)]`; `[s("001", Green, 1), e("001", Green, 1, Interrupted), s("001", Fix, 1)]`; `[s("001", Fix, 1), e("001", Fix, 1, Interrupted), s("001", Fix, 2), e("001", Fix, 2, Ok), s("001", Fix, 3), e("001", Fix, 3, Interrupted)]` (the two most recent fix ends are `ok` and `interrupted`).
15. An `ok` end after red, and history with no checkout (spec-05 criterion 11) (1 case).
    - `kept("001", &["a"], &[s("001", Green, 1), e("001", Green, 1, Ok)])`: states `[person(OkEnd(Green))]`. `kept("001", &["a"], &[s("001", Fix, 1), e("001", Fix, 1, Ok)])`: states `[person(OkEnd(Fix))]`. No starts in either.
    - With no worktree and no branch, `item("001", &["a"]).with_rows(rows)`, entries `[now 001]`: for `rows` = `[s("001", Green, 1), e("001", Green, 1, Ok)]`, states `[person(OkEnd(Green))]` and no starts. For each `rows` of the four rows of criterion 14 (a), `[s("001", Red, 1)]` and `red_ok("001")`: states `[F]` and starts `[fresh("p", "001", a(&["a"]))]`.

### This process, the stale base and the other lists

16. Running (2 cases).
    - (a) `facts("p", [item("001", &[]).with_item_lock().with_recorded_areas(a(&["a"])), item("002", &["b"]), item("003", &["c"]), kept("004", &["d"], &red_ok("004")).with_run_lock().with_recorded_areas(a(&["d"]))])`; entries `[now 001, now 002, now 003, now 004]`; `pr("p", 3)`, overall 4: states `[Running, F, waits(ProjectLimit { used: 3, allowed: 3 }), Running]`; starts `[fresh("p", "002", a(&["b"]))]`.
    - (b) Running wins over a person and over done. `facts("p", [item("001", &["a"]).with_branch().with_item_lock().with_rows(&[s("001", Red, 1), e("001", Red, 1, Refused)])])`, entries `[now 001]`: states `[Running]`. And entries `[later 002]`, facts `&[]` (none at all), `started_here` `[here(fresh("p", "002", a(&["b"])), true)]`: states `[Running]`.
17. A child spawned before its worktree exists (spec-05 criterion 12) (2 cases).
    - (a) `facts("p", [item("002", &["b"]), item("003", &["c"])])` (no facts for 001), `started_here` `[here(fresh("p", "001", a(&["a"])), true)]`, entries `[now 001, now 002, now 003]`, overall 2: states `[Running, F, waits(ProjectLimit { used: 2, allowed: 2 })]`; starts `[fresh("p", "002", a(&["b"]))]`; `in_progress()` is `[("p", "001")]`. The same with `item("001", &["a"]).with_item_lock().with_recorded_areas(a(&["a"]))` added first to the facts: the same states, the same starts, and `in_progress()` `[("p", "001")]` (one pair, counted once).
    - (b) It holds the areas it started with. `facts("p", [item("002", &["a"]), item("003", &["b"])])`, the same `started_here`, entries `[now 002, now 003]`, `pr("p", 3)`, overall 3: states `[held("001", "a"), F]`. Then with `item("001", &["a"]).with_item_lock()` added first to the facts (the lock is held, no areas recorded yet): states `[held("001", "*"), held("001", "*")]`.
18. Started already (1 case). `started_here` is `[here(fresh("p", "001", a(&["a"])), false)]` in every bullet.
    - `facts("p", [])`, entries `[now 001]`: states `[waits(StartedAlready)]`; no starts.
    - `facts("p", [kept("001", &["a"], &red_ok("001"))])`: states `[waits(StartedAlready)]`.
    - `facts("p", [kept("001", &["a"], &[s("001", Red, 1), e("001", Red, 1, Refused)])])`: states `[person(Refused(Red))]`. `facts("p", [])` with entries `[next 001]`: states `[waits(NotInNow)]`.
19. The stale base (spec-05 criterion 21) (2 cases).
    - (a) Projects `pr("p", 2)` and `pr("q", 2)`; facts `facts("p", [item("001", &["a"]), kept("002", &["b"], &red_ok("002"))]).with_stale_base()` and `facts("q", [item("001", &["a"])])`; entries `[now("p", "001"), now("p", "002"), now("q", "001")]`; overall 4: states `[waits(StaleBase), R, F]`; starts `[resume("p", "002", a(&["b"])), fresh("q", "001", a(&["a"]))]`.
    - (b) The stale base is named before the area and the limits. `facts("p", [item("005", &[]).with_worktree().with_branch().with_item_lock(), item("001", &["a"])]).with_stale_base()`, entries `[now 001]`, `pr("p", 1)`, overall 1: states `[waits(StaleBase)]`.
20. Resumes, limits and areas (2 cases).
    - (a) A resume is not limited, not counted twice, and still starts after a limit wait. `facts("p", [kept("002", &["b"], &red_ok("002")).with_recorded_areas(a(&["b"])), item("003", &["c"])])`, entries `[now 002, now 003]`, `pr("p", 1)`, overall 1: states `[R, waits(ProjectLimit { used: 1, allowed: 1 })]`. With `pr("p", 2)`: states `[R, waits(OverallLimit { used: 1, allowed: 1 })]`. With `pr("p", 2)` and overall 2: states `[R, F]`. The same facts with entries `[now 003, now 002]`, `pr("p", 1)`, overall 1: states `[waits(ProjectLimit { used: 1, allowed: 1 }), R]`; starts `[resume("p", "002", a(&["b"]))]`.
    - (b) A resume checks the areas of running items, not its own, and then holds both its recorded and its declared areas. `facts("p", [kept("002", &["b"], &red_ok("002")).with_recorded_areas(a(&["a"])), item("003", &["a"]), item("004", &["b"])])`, entries `[now 002, now 003, now 004]`, `pr("p", 4)`, overall 4: states `[R, held("002", "a"), held("002", "b")]`; starts `[resume("p", "002", a(&["b"]))]`. Then with `item("007", &[]).with_worktree().with_branch().with_item_lock().with_recorded_areas(a(&["b"]))` added to those facts: states `[held("007", "b"), held("002", "a"), held("007", "b")]`; no starts (002 still holds its recorded `a` while it waits).
      - In the same case, the area named comes from the holder's joined areas. `facts("p", [kept("002", &["a"], &red_ok("002")).with_recorded_areas(a(&["b"])), item("003", &["a", "b"])])`, entries `[now 002, now 003]`, `pr("p", 4)`, overall 4: states `[R, held("002", "a")]` (002 holds `b` recorded and `a` declared, and `a` is the smaller shared name).
      - In the same case, two stopped worktrees never block each other. With `rows` = `red_ok("001")` followed by `red_ok("002")`, `facts("p", [kept("001", &["a"], &rows), kept("002", &["b"], &rows)])` (no recorded areas, so both hold `*`), entries `[now 001, now 002]`: states `[R, held("001", "*")]`; starts `[resume("p", "001", a(&["a"]))]`.
21. Next, Later, order and odd entries (spec-05 criteria 2 and 22) (2 cases).
    - (a) Other lists never start, but their items count. `facts("p", [kept("008", &["a"], &red_ok("008")).with_recorded_areas(a(&["a"])), item("001", &["a"]), item("003", &["c"])])`; entries `[later 008, now 001, next 003]`; overall 4: states `[waits(NotInNow), held("008", "a"), waits(NotInNow)]`; no starts; `in_progress()` is `[("p", "008")]`.
    - (b) Now is planned first, and odd entries do not panic. `facts("p", [item("001", &["a"]), item("002", &["b"]), item("003", &["c"]), item("004", &["d"])])`; entries `[next("p", "004"), next("p", "003"), now("p", "001"), now("z", "001"), later("p", "002"), now("p", "004"), now("p", "001")]` (project `z` is not in `projects`); `pr("p", 2)`, overall 4: states `[Running, waits(NotInNow), F, waits(UnknownProject), waits(NotInNow), F, Running]`; starts `[fresh("p", "001", a(&["a"])), fresh("p", "004", a(&["d"]))]`.
22. `in_progress()` (1 case). Projects `pr("p", 9)` and `pr("q", 9)`; facts `facts("p", [item("003", &[]).with_worktree().with_branch(), item("001", &[]).with_item_lock(), item("004", &[]).with_branch(), item("002", &[]), item("007", &["g"])])` and `facts("q", [item("001", &[]).with_old_layout().with_branch()])`; `started_here` `[here(fresh("p", "005", a(&["e"])), true), here(fresh("p", "006", a(&["f"])), false)]`; entries `[now("p", "007")]`; overall 9: `in_progress()` is exactly `[("p", "001"), ("p", "003"), ("p", "005"), ("q", "001")]`; states `[held("001", "*")]`.
23. Determinism and repeated facts (1 case). Each plan below has the states and starts its source criterion gives, unless a bullet says otherwise:
    - criterion 21 (b)'s input, planned twice, gives two equal `QueuePlan`s;
    - criterion 10's input with its facts' items added in reverse order gives a plan equal to criterion 10's;
    - criterion 5 (a)'s input with `projects` and `facts` each in reverse order gives a plan equal to criterion 5 (a)'s;
    - criterion 6 (a)'s facts with a second `item("001", &[])` appended in the same `ProjectFacts`: the declared areas join, so 001 declares the whole project; states `[F, held("001", "*"), held("001", "*")]`, starts `[fresh("p", "001", W)]`;
    - criterion 6 (a)'s facts followed by a second `ProjectFacts` of `p`, `facts("p", [item("001", &[]).with_worktree().with_branch().with_item_lock()]).with_stale_base()`: the facts merge, so states `[Running, waits(StaleBase), waits(StaleBase)]`, no starts, `in_progress()` `[("p", "001")]`;
    - criterion 4's first input with projects `[pr("p", 2), pr("p", 1)]`: the smallest limit counts, so states `[F, waits(ProjectLimit { used: 1, allowed: 1 }), waits(ProjectLimit { used: 1, allowed: 1 })]`.

### Locked cases the change could affect

None changes, and none is expected to fail (fact 6):
- every case of `crates/orq-core/tests`: the change adds a module and re-exports new names only. No existing type, function or text changes;
- `orq-arch`'s `every_crate_follows_the_blueprint`: no crate and no dependency is added;
- the binary's cases in `crates/orq-cli/tests`: `orq-cli` does not call the new function in this item.

## Expected size

34 new test cases are planned, at most 36, and no changed case. Budget per criterion:
- criteria 1, 2, 3, 4, 7, 10, 11, 12, 15, 18, 22 and 23: 1 case each (12);
- criteria 5, 6, 8, 9, 13, 14, 16, 17, 19, 20 and 21: 2 cases each (22).

That is 34. The RED may split a criterion's bullets into more cases within 36. If it cannot cover a criterion within that, it stops before `shipcraft red` and reports. If the item must be split, criteria 16 to 22 (this process, the stale base and the other lists) move to a follow-up item, and this item keeps the types, the limits, the areas and the resume rule.
