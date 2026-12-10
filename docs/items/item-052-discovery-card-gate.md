# Item 052: the discovery card gates a fresh start from Now (0.2 Flow)

Area: card, queue, status, item-files, cli

Roadmap 0.2, idea "Discovery card as the gate to Now": an item enters Now only with a problem, countable acceptance criteria and a success signal, and the RED must cover each criterion. Today orq reads no card. The queue starts any Now item whose areas and limits allow it, and a run starts any item file it can load.

This item adds the gate, for the projects that ask for it. A project whose entry in the queue file sets `card_gate = true` starts a fresh item from Now only when the item file has a complete discovery card: a `## Discovery card` section with a Problem bullet and a Success signal bullet that have text, and at least one numbered line under `## Acceptance criteria`. The card is read the way the item docs of this repository already write it (fact 1). `orq status` and its `--json` say why a gated item waits, and `orq queue` prints one wait line for it. A child `orq run --queue` of a fresh item whose sessions would read a file without a complete card is refused before its item lock, in three lines. The check that the RED covers each criterion is not built: this item states the reason (Choice 9, fact 5) and leaves it to a later item.

Status: draft by Claude for the RED. Victor delegated the delivery of the 0.2 items autonomously (item 049's Status). So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the gate is opt-in per project, with `card_gate = true` in the project's table of the queue file. The default is `false`, so every project, and every locked case, behaves as today. This departs from the roadmap's "only": a later item may turn the default on.
- choice 2: the card's format is the one the item docs already use (fact 1). orq counts parts; it does not judge their text.
- choice 3: the gate applies to both lanes.
- choice 4: only a fresh start is gated. A resume, a running item and an item that waits for a person are not.
- choice 5: a missing card is a wait (`Waits`), not a wait for a person, so `orq queue` prints its line (item 036).
- choice 6: the planner checks the card after "started already" and before the stale base, the area lock and the limits.
- choice 7: under the gate, an item file that cannot be read waits, as a card with the gap `unread`. The child fails closed too.
- choice 8: the planner reads the project checkout's item file, as `orq status` does. The child reads the file its sessions will read, by item 035's rule: with `--worktree` and no branch, the file at `main`. A run without `--queue` is not gated.
- choice 9: the RED coverage check is deferred, with the reason in Limits.
- choice 10: the JSON grows by keys only, at version 1.
- choice 11: the names are `DiscoveryCard`, `DiscoveryGap` and the key `card_gate`, so the roadmap's board ("one card per item") keeps the plain word `card`.
- choice 12: the `Area:` line shares no area with item 051 (`Area: report`, committed at e6b0598) or with item 053's draft (`pending`) (Choice 12).

Open decisions for Victor, raised in the PR (each can be reversed by a later item):
- (a) The default. Turning `card_gate = true` on for this repository is one line in Victor's queue file, outside every project. Making it the default would need every locked fixture to write a card (fact 2).
- (b) The mechanical lane. Items 011 and 014 (mechanical) have no card. A mechanical item in a gated project needs one. The alternative is to exempt the mechanical lane.
- (c) The RED coverage check (Choice 9): a later item, after the marker rule is written down.
- (d) `orq pending`. Item 053, drafted beside this one, lists waits for a person and a few project waits. A card wait is a `waits`, so it is not listed there, although only a person clears it. A later item can add the reason `card`, whose action is to edit and commit the item file.
- (e) Running beside item 051. Item 051 declares only `report`, so the two share no area and `orq queue` may run them side by side. Both edit README's section Queue (051 its comment block, this item the example project table). 051 merges first, and this item's rebase over it is mechanical.

The file is `docs/items/item-052-discovery-card-gate.md`, so the branch is `item/052-discovery-card-gate`.

Sources:
- AGENTS.md (the Shipcraft block, and the format and lint rules) and `.shipcraft/briefs/red.md`.
- The roadmap (Version 0.2 "Flow", idea "Discovery card as the gate to Now", idea "Read-only local board"); the PRD (0.2 Flow); spec-02 (journal); spec-03 ("RED receives the discovery card"); spec-04 (`orq status`, `orq queue`, `orq run --queue`); spec-05 (queue and limits; the card gate is in its Out of scope today; "Its JSON carries a schema version").
- ADR-003 (orq reads Shipcraft's files and never writes them), ADR-004 (ports and adapters; versioned `--json` contracts; the command line is a thin adapter), ADR-010 ("A ready item has a spec and countable acceptance criteria").
- Items 012, 013, 017, 019 and 020 (structure, tone, Limits), 022 (the planner's steps 1 to 15, and its choice 3: "The discovery card gate ... becomes one more step after started already, with its own reason"), 023 (the `Area:` line and its criterion 10), 024 (the queue file), 027 (the item lock), 028 (`orq status`; its choice 6: a later item adds keys under version 1), 030 (`orq queue`), 031 (the stale base), 035 (start areas), 036 (choice 3: which waits print a queue line), 048 to 050 (house style, Status, Process). Item 051 (committed at e6b0598) and the draft of item 053, for their `Area:` lines.
- Code read at 993f66c (main, release 0.25.0, items 001 to 050):
  - `crates/orq-core/src/`: `lib.rs` (`ItemSpec`, `ItemSource`, `ItemError`, `Refusal`, `VcsRead`, `item_branch`), `queue.rs` (`QueueProject`, `ItemFacts`, `merge_item`, `WaitReason`, `plan_queue`, `decide` and its steps 1 to 15), `status.rs` (`StatusPorts`, `ItemStatus`, `ProjectView`, `gather_project`, `wait_reason_text`, `status_entry`, `status_view`, the entry line), `queue_loop.rs` (`plan`, `wait_lines`), `lock_areas.rs` (`BranchFiles`, `ItemTexts`, `start_areas`), `stale_base.rs` (`BASE_BRANCH`);
  - `crates/orq-adapter-item-files/src/lib.rs` (`parse`, `fence_run`, `Fences`, `areas`, `shipped_fix`) and `queue_file.rs` (`top_level`, `projects`, `unknown_key`, `flags`);
  - `crates/orq-cli/src/main.rs` (`run`, `queue_refusal`, `item_lock`, `draft_refusal`, `item_status_json`, `status_json`).
- Tests read at 993f66c: `orq-adapter-item-files`' `item_areas.rs`, `item_files.rs`, `item_texts.rs` and `queue_file.rs` (its unknown-key cases); `orq-core`'s `status_view.rs` and `start_areas.rs`; `orq-cli`'s `queue.rs`, `queue_wait_lines.rs` (its fixture), `status.rs` (its schema table), `status_stale_base.rs`, `run_red_outside.rs`, and the item-file fixtures of the other `orq-cli` queue and status files.

## Discovery card

- Problem:
  - The queue starts any Now item, whether or not its file says what problem it solves, how its success is seen, and which criteria the RED must test. An item without them reaches a paid RED session.
  - Nothing tells a person why such an item should not start: `orq status` shows `can start (fresh)`.
- Success signal, with fakes:
  - With `card_gate = true`, `orq queue --once` on two Now items, the first without a complete card and the second with one, starts only the second, and prints `orq queue: p1 901 waits: discovery card: …` once.
  - `orq status` shows the same reason, and its `--json` has the item's `card` object and the entry's reason `card`.
  - `orq run --queue=<q> <P> 901 --worktree` of that first item is refused in three lines, with no item lock, no worktree and no journal row.
  - Without `card_gate = true`, every line, start and row is as today.
  - Every item file of this repository still loads. Items 011 and 014 have no card; every other item from 001 to 050, and this file, has a complete one.
- Out of this item:
  - the check that the RED covers each criterion (Choice 9);
  - judging the text of a card (a product manager role, roadmap 0.3);
  - gating a run without `--queue`, a `--dry-run`, a resume, or an item already in progress;
  - the inbox (`orq pending`, `orq answer`) and the board.
- Process:
  - The RED writes eight new test files:
    - `crates/orq-core/tests/card_types.rs` (criteria 1 and 2);
    - `crates/orq-adapter-item-files/tests/item_card.rs` (criteria 3 to 7);
    - `crates/orq-adapter-item-files/tests/queue_file_card.rs` (criteria 8 and 9);
    - `crates/orq-core/tests/plan_card.rs` (criteria 10 to 12);
    - `crates/orq-core/tests/status_card.rs` (criteria 13 and 14);
    - `crates/orq-core/tests/card_refusal.rs` (criteria 15 and 16);
    - `crates/orq-cli/tests/status_card.rs` (criterion 17);
    - `crates/orq-cli/tests/queue_card.rs` (criteria 18 and 19).
  - No locked test changes (Existing tests).
  - Each new test is marked with its criterion, `#[test] // <n>`, as most RED commits do (fact 5).
  - Stubs (Frozen interface; an unused argument takes a leading `_`):
    - `orq-core`, a new module `card.rs`, re-exported from the crate root:
      - `DiscoveryGap` with its five variants; `name` and `text` return `""`;
      - `DiscoveryCard` with its two fields; `new` and `unread` return `DiscoveryCard { gaps: Vec::new(), criteria: 0 }`; `gaps` and `criteria` return the fields; `complete` returns `self.gaps.is_empty()`; `text` returns `String::new()`;
      - `start_spec` and `card_refusal`, which return `None`.
    - `orq-core`, `lib.rs`: `ItemSpec` gains the field `card: DiscoveryCard`, set to `DiscoveryCard::new(false, false, false, 0)` in `ItemSpec::new`; `with_card` returns `self` unchanged; `card` returns `&self.card`.
    - `orq-core`, `queue.rs`: `QueueProject::with_card_gate` returns `self`, and `card_gate` returns `false` (no field yet); `ItemFacts::with_card` returns `self`; `WaitReason` gains `Card { gaps: Vec<DiscoveryGap> }`.
    - `orq-core`, `status.rs`: the two exhaustive matches on `WaitReason` (fact 4) each get one arm: `WaitReason::Card { .. } => return None,` in `wait_reason_text`, and `WaitReason::Card { .. } => StatusEntry::waits(entry, "card", String::new()),` in `status_entry`. `ItemStatus` gains the field `card: DiscoveryCard`, set to `DiscoveryCard::unread()` in `ItemStatus::bare` and never changed; `ItemStatus::card` returns `&self.card`. `ProjectView::card_gate` returns `false`.
    - No stub in `orq-adapter-item-files` or `orq-cli`.
  - At RED, criteria 1 to 19 fail. No case is a whole control. If any of them passes, or any other case fails, the RED stops and reports it before `shipcraft red`.
  - The RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`, then `shipcraft red`. It commits the tests, the stubs and the lock in one commit, `test: RED for item 052`.
  - The GREEN changes these files and makes one commit:
    - `crates/orq-core/src/`: `card.rs`, `lib.rs`, `queue.rs`, `status.rs`, `queue_loop.rs`;
    - `crates/orq-adapter-item-files/src/lib.rs` and `queue_file.rs`;
    - `crates/orq-cli/src/main.rs`;
    - the docs (Docs).
  - No new dependency: `Cargo.toml` and `Cargo.lock` do not change.
  - The GREEN changes no file under `docs/items`. Criterion 7 reads those files, and the lock protects only test files. The orchestrating session checks that `git diff --name-only <RED commit> HEAD -- docs/items` prints nothing before `shipcraft pr`, and treats a GREEN that needs such an edit as a wrong-test report.
- Precondition: this file is committed on `main` (a `docs: item 052 …` commit, as 459baf6 did for item 050) before `orq queue` or `orq run` makes the item's worktree. Criterion 7 reads it from the worktree's `docs/items` and pins its `Area:` names: an edit of its `Area:` line before the RED edits criterion 7 too.

## Measured for this item

Measured on 2026-12-09 at 993f66c, on macOS. No codex or claude ran. The scratch copies were made with `git archive` in the session's scratch folder and deleted afterwards.

1. The card as the docs write it. A Python model of the rule under Behavior, with the adapter's fence rule, read every file in `docs/items` (47 files, with item 051's draft). 45 have a complete card. Items 011 and 014, both `Lane: mechanical`, have no `## Discovery card` section and no `## Acceptance criteria` section. The forms seen:
   - `- Problem:` followed by indented sub-bullets (most items), and `- Problem 1 (the main one). …` with text on the line (item 016, which has two Problem bullets);
   - `- Success signal:`, `- Success signal, with fakes:`, `- Success signal, through ItemFiles::load on a temporary project:` and `- Success signal: in a temporary git repository …`, each with text on the line after the first `:` or in indented sub-bullets;
   - the headings are exactly `## Discovery card`, and `## Acceptance criteria (countable)` (46 files each);
   - numbered lines `1. ` at column 0, some with a letter (`9b. ` in item 007), some under `###` subsections. Counts run from 5 (item 045) to 38 (item 019).
   - Numbering restarts in three files: item 019 (15, 6, 4 and 13 per subsection), item 041 (8 and 13), item 049 (29 lines, 22 distinct numbers).
2. Locked fixtures write item files with no card. `crates/orq-cli/tests/queue.rs`, `queue_signals.rs`, `queue_restart.rs`, `queue_resume.rs`, `queue_slots.rs`, `queue_wait_lines.rs`, `queue_stale_base.rs` and `status_stale_base.rs` write `# Item {id}: w\n\nArea: {area}\n`; `status.rs` writes mechanical items with no card; `run_red_outside.rs` writes `# Item 900: External\nLane: behavior\n## Frozen interface\n…`. These cases start such items through Now or `orq run`. A gate on by default would fail them (Choice 1).
3. The queue file's unknown-key cases (`queue_file.rs`): `unknown key projects.orq.area` and `unknown key projects.orq.paht`. A new key `card_gate` in a project's table keeps both. `projects` checks a project's keys first, then `path` (it must exist), then `wip`; its type texts say `must be a string`, `must be an integer` and `must be a table`.
4. A new `WaitReason` variant, added in a scratch copy, then `cargo check --workspace --all-targets --locked`: exactly two exhaustive matches fail, `wait_reason_text` (`status.rs` 923) and `status_entry` (`status.rs` 971). With those two arms the workspace builds. `queue_loop.rs` uses `matches!`, and no other crate matches on `WaitReason` (it is `#[non_exhaustive]`).
5. How past RED commits mark criteria. For the first RED commit of each item from 020 to 050 (29 commits, `git log --all`), the added lines of `*/tests/*.rs` were searched for `#[test] // <n>`, `// AC <n>` and `// Criterion <n>` (any case):
   - 16 commits mark every criterion number of their item doc;
   - 13 do not: items 025, 029, 047 and 048 mark none; 032 marks one; 022, 023 and 024 mark numbers of their own; 036 and 050 cover some criteria by changing locked tests in place (`git show --stat`: 036's RED changes `queue.rs` and `queue_restart.rs`, 050's `queue_file.rs` and `run_draft.rs`; 048's RED, too, changes one line of `fixtures/resume_contract.rs`); and 028, 041 and 042 miss one number each.
   - So a check at the RED commit, by markers, would have refused 13 of 29 REDs that were accepted and merged.
6. The JSON contract. `crates/orq-cli/tests/status.rs` checks `orq status --json` against a schema table whose comment says "extra keys are permitted, every specified key is required", and asserts `"version": 1`. Item 031 added `stale_base`, `stale_base_behind` and `stale_base_detail` at version 1 (`git log -S stale_base_behind` on `crates/orq-cli/src/main.rs` gives its merge commit, 1a530ff).
7. Where each reader finds the item file:
   - `gather_project` (status and queue) loads it through `ItemSource::load` from the project checkout (`status.rs` 521);
   - a `--queue` child's item lock reads the checkout without `--worktree`, the kept worktree when it exists, and else `start_areas` (item 035): the file on the item's branch when it exists, else at `BASE` (`main.rs` 728 to 760).
8. `plan_queue` receives `projects: &[QueueProject]`. `queue_refusal` in `orq-cli` returns the project's name in the queue file and the `QueueSpec`, whose `file()` is canonical (`queue_file.rs` 75); it shows paths with `display` then `escape_debug` (`main.rs` 667). So the gate needs no new argument in `plan_queue` or `queue_refusal`.
9. The queue's exit. `orq queue` exits 0 with its done line when nothing in Now can start and no child runs (`queue_loop.rs` 892 to 900). A child that refuses is still recorded as started for the rest of that queue's life (`queue_loop.rs` 533), so `decide` answers step 10 (`StartedAlready`) for it, which prints no wait line.

## Choices

1. Opt-in per project (choice 1). The key lives in Victor's queue file, which no session can write (spec-05). Not in `.shipcraft.toml`: that is Shipcraft's file (ADR-003), and a session can change a project file. Not an `orq run` flag: the planner needs it before any child exists. It is per project because a project that does not write cards must still run. With the key off, no planner step, status text, queue line or run step changes (fact 2).
2. The card's format is read from what exists (fact 1). A stricter format would refuse items that are good today. The rule counts: a section, two bullets with text, numbered lines. It does not read their meaning.
3. Both lanes (choice 3). The roadmap names no lane, and a mechanical change also has a reason and a way to see it done. Items 011 and 014 are merged and never start again.
4. Fresh starts only (choice 4). A card gates entry into Now. An item already started has passed its gate, or started before the gate was on; stopping it would leave a worktree half done. This is how the stale base is gated (item 031).
5. A wait, not a wait for a person (choice 5). The fix is an edit of the item file, a fact the queue reads at each plan. A live queue plans again at each tick, so the item starts at the next plan after its card is complete in the checkout (and committed: a `--worktree` child reads the file at `main`, Choice 8). A queue that has nothing else to run exits 0 with its done line, as for the stale base (fact 9), and the next `orq queue` starts the item. Item 036 prints a queue line only for waits on a fact.
6. The step's place (choice 6). After steps 1 to 10, so a running, done or person-blocked item keeps its reason. Before the stale base, the area lock and the limits, so the reason names the item's own gap, not a holder. Item 022's choice 3 placed the gate there. It expected the fact as an opt-out builder on `ItemFacts`; here the switch is on `QueueProject` (choice 1), and an ungated project's plans are today's whatever its `ItemFacts` hold.
7. Fail closed (choice 7). Under the gate, an item file that cannot be read waits as `unread`. Without the gate it starts as today, and its child refuses. The child, too, treats a git error on the branch check as a fresh start and an unreadable start file as `unread`: a gate that opens on an error is not a gate.
8. The child's check (choice 8). The queue starts only what the planner allows, so the child's check matters for a race (the card removed between the plan and the child), for a card that is complete in the checkout but not on `main`, and for a person who types `orq run --queue`. It reads the file the run's sessions will read, by the rule the item lock already uses (item 035, fact 7): without `--worktree` the checkout's file, with `--worktree` and no branch the file at `main`. It runs before the item lock, so a refusal leaves nothing. It is split in two pure functions: `start_spec` picks the file, and `card_refusal` writes the refusal. Each takes at most six arguments, under clippy's limit of seven.
9. The RED coverage check is deferred (choice 9). Three reasons, from facts 1 and 5:
   - no marker rule is written anywhere: red.md is Shipcraft's file (ADR-003), and 13 of 29 merged REDs would fail a marker check;
   - three item docs restart their numbering, so "criterion 5" has no single meaning there;
   - a RED may cover a criterion by changing a locked test or fixture in place (items 036, 048, 050), which a scan of added `#[test]` lines does not see.
   This item marks its own tests (`#[test] // <n>`), and the later item can make that a rule first.
10. JSON keys only (choice 10). spec-05 says the JSON carries a schema version, and item 028's choice 6 says a later item adds keys under version 1 and bumps it only for a change that breaks a reader. Item 031 added keys that way (fact 6). The card object carries its text, so an interface shows core's words and does not copy them (ADR-004).
11. Names (choice 11). The roadmap's idea "Read-only local board" has "one card per item with RED and GREEN inside it". The core API is frozen, so the types are `DiscoveryCard` and `DiscoveryGap`, and the queue-file key is `card_gate`, the same word as the JSON's `card_gate` and `QueueProject::card_gate()`. The JSON item key `card`, the entry reason `card` and `WaitReason::Card` stay short: each sits inside an item or a wait, where the board's card cannot be meant.
12. The `Area:` line (choice 12) is `card, queue, status, item-files, cli`: `card` is the new module and reader, `queue` the planner, `queue_loop.rs`, the queue file and README's section Queue, `status` the status view, `item-files` the adapter, and `cli` `main.rs`. Item 051 (committed at e6b0598) declares only `report`, so the two share no area, and under `orq queue` they may run side by side. Both edit README's section Queue (051 the queue example's comment block, this item the example project table), and since 051 merges first, this item's README edit rebases over it mechanically. Item 053's draft declares `pending`, so the two can run side by side; both change `crates/orq-cli/src/main.rs`, spec-04 and the roadmap, and the second to merge rebases them mechanically.

## Behavior

### The card (`orq-core`, pure)

`DiscoveryCard` holds the gaps of one item file's card and its count of numbered criteria. `DiscoveryCard::new(section, problem, signal, criteria)` computes the gaps in this order (the arguments' order):
- `Section` when `section` is false; then `problem` and `signal` are not read;
- else `Problem` when `problem` is false, then `Signal` when `signal` is false;
- `Criteria` when `criteria` is 0.

`DiscoveryCard::unread()` has the one gap `Unread` and 0 criteria. A card is complete when it has no gap. `DiscoveryCard::text()` joins the gaps' texts with `, ` (a comma and a space), and is empty when complete.

| Gap | `name()` | `text()` |
|---|---|---|
| `Unread` | `unread` | `the item file cannot be read` |
| `Section` | `section` | `no ## Discovery card section` |
| `Problem` | `problem` | `no Problem bullet with text under ## Discovery card` |
| `Signal` | `signal` | `no Success signal bullet with text under ## Discovery card` |
| `Criteria` | `criteria` | `no numbered line under ## Acceptance criteria` |

`ItemSpec::new` sets the card `DiscoveryCard::new(false, false, false, 0)`: gaps `Section` and `Criteria`. `with_card` replaces it.

### Reading the card (`orq-adapter-item-files`)

`parse` (behind `load` and `load_text`) adds `.with_card(card)`. Reading the card never refuses a file: every file that loads today still loads, with the same title, lane, interface, areas and shipped fix.

The rule, on the file's lines. A fenced line (by the `Fences` rule that `Lane:` and `Area:` use: a fence's opener, its content and its closer) is never a heading, a bullet or a criterion, and it ends a bullet's text.
- A heading line matches `## Discovery card` when, with trailing spaces and tabs removed, it is exactly `## Discovery card` or starts with `## Discovery card ` (a space after). The same holds for `## Acceptance criteria`. So `## Acceptance criteria (countable)` matches, and `## Acceptance criteriaX` and `## Discovery cards` do not.
- The card section starts after the first line that matches `## Discovery card`. It ends before the next line that starts with `## `, or at the end of the file. A line that starts with `### ` does not end it.
- A Problem bullet is a line of the section that starts with `- Problem` where the next character is not an ASCII letter or digit (so `- Problems:` is not one). A Success signal bullet is the same with `- Success signal`.
- A bullet's text is the rest of its line after the label, from after its first `:` when that rest has a `:`, and else all of it; plus each following line of the section that starts with a space or a tab, up to the first line that does not. A blank line ends it, and so does a fenced line. A bullet has text when its text holds at least one alphanumeric character. Any one bullet with text is enough.
- The criteria section starts after the first line that matches `## Acceptance criteria`, and ends as the card section does.
- A criterion is a line of that section that starts with 1 to 3 ASCII digits, then at most one ASCII lowercase letter, then `. `, then a character that is not a space. The count is the number of such lines; repeated numbers count each time.

The example file `E` that criteria 3 to 6 build on, as this repository writes a card:

```text
# Item 900: t

Area: cli

## Discovery card

- Problem:
  - The queue starts an item without a card.
- Success signal, with fakes:
  - `orq queue --once` starts only the item with a card.

## Acceptance criteria (countable)

### The planner
1. A gated item without a card waits.
9b. A boundary.
```

Its card is complete with 2 criteria. As a Rust string, `E` is `"# Item 900: t\n\nArea: cli\n\n## Discovery card\n\n- Problem:\n  - The queue starts an item without a card.\n- Success signal, with fakes:\n  - `orq queue --once` starts only the item with a card.\n\n## Acceptance criteria (countable)\n\n### The planner\n1. A gated item without a card waits.\n9b. A boundary.\n"`.

### The queue file (`orq-adapter-item-files`, `queue_file.rs`)

A project's table accepts `card_gate`, a TOML boolean, default `false`. `card_gate = true` gives `QueueProject::with_card_gate`. The value is checked after `path` and `wip`. Any other type is refused in the three lines of the file's other invalid values, with the Why `projects.<name>.card_gate must be a boolean`. The known keys of a project become `path`, `wip` and `card_gate`; every other key is still `unknown key projects.<name>.<key>`.

### The planner (`orq-core`, `plan_queue`)

`ItemFacts::with_card(card)` records the item's card. `ItemFacts::new` records none. When a project's facts name one item twice (item 022 choice 12), the merged card is: a recorded card wins over none; among recorded cards, the first incomplete one, else the first one.

A project is gated when any `QueueProject` of `projects` with its name has `card_gate()`. A new step 10a runs after step 10 (started already) and before step 11 (the stale base):
- 10a. When the start would be fresh (no worktree) and the project is gated: a recorded card that is complete passes; a recorded card with gaps gives `Waits(WaitReason::Card { gaps })` with its gaps in order; no recorded card gives `Waits(WaitReason::Card { gaps: vec![DiscoveryGap::Unread] })`.

A resume (a worktree) skips the step. Every other step, and its order, is unchanged. An item that waits on its card holds nothing, so the items after it are planned as if it were not there.

### The status view (`orq-core`, `status.rs`)

- `gather_project` sets each item's card: `spec.card()` when the item file loads, else `DiscoveryCard::unread()`. `ItemStatus::facts()` passes it with `with_card`. `ProjectView::card_gate()` is the project's `card_gate()`.
- `wait_reason_text(&WaitReason::Card { gaps })` is `waits: discovery card: ` followed by the gaps' texts joined with `, `. The entry's reason name is `card`.
- In a gated project that can be read, every entry in state `waits` (for a reason other than its card) or `can_start` whose item's card has gaps gets `; card: <DiscoveryCard::text()>` on its line, after `; last …` and before `; item file: …`. A project that cannot be read prints no `; areas` part today, and prints no `; card` part either. In a project that is not gated, no line changes.

Examples, with `card_gate = true` and a Now item 901 whose card lacks a Success signal, and a Next item 903 with no card:

```text
now p1 901: waits: discovery card: no Success signal bullet with text under ## Discovery card; areas a
next p1 903: waits: not in Now; areas b; card: no ## Discovery card section, no numbered line under ## Acceptance criteria
```

### The JSON (`orq-cli`, `status_json`, version 1)

- Each project gains `"card_gate": <bool>`.
- Each item gains `"card": {"complete": <bool>, "criteria": <int>, "gaps": [<gap names>], "text": <DiscoveryCard::text()>}`, in every project, gated or not.
- An entry that waits on its card has `"state": "waits"`, `"reason": "card"` and the text above. No entry key is added.

### `orq queue` (`orq-core`, `queue_loop.rs`)

`wait_lines` prints a Now entry that waits on its card, as it does for an area, no facts or an unknown project: `orq queue: <project> <id> waits: discovery card: <gaps>`, printed again only when the text changes (item 036). When the card is the only reason left and no child runs, the queue exits 0 as today when nothing can start, with its done line.

### The child's check (`orq-core`, `start_spec` and `card_refusal`; `orq-cli`, `run`)

`start_spec(items, vcs, files, texts, item, base)` gives the item spec a fresh start's sessions read, or `None` when the start is not fresh or the checkout's file cannot be named:
- loads the item through `items`; on an error it returns `None` (the run refuses later, as today);
- names the item's branch as `orq run` makes it (`item_branch`); on an error it returns `None`;
- returns `None` when `vcs.current_branch()` is `Ok(<branch>)` (the checkout is on the item's branch), without asking `branch_exists`;
- returns `None` when `vcs.branch_exists(<branch>)` is `Ok(true)`;
- when `branch_exists` is an error, returns the checkout's spec with the card `DiscoveryCard::unread()` (fail closed);
- when it is `Ok(false)`: with `base` `None` (a run in the checkout), returns the checkout's spec; with `base` `Some(b)` (a `--worktree` run), reads `files.file_at(b, <path>)` and `texts.load_text(<path>, <text>)` and returns that spec; when either fails, returns the checkout's spec with the card `DiscoveryCard::unread()`.

`card_refusal(spec, name, file)` returns `None` when `spec.card()` is complete. Else it returns, with `<id>` the spec's id, `<path>` its path (or `docs/items/item-<id>-*.md` when it has none), `<name>` the `name` argument (the project's name in the queue file) and `<file>` the `file` argument, each shown as `queue_refusal` shows names and paths (`display`, then `escape_debug`):

```text
orq refused: item <id> has no complete discovery card
Why: projects.<name>.card_gate = true in <file>, so a fresh item starts only with a complete card; <path>: <DiscoveryCard::text()>
Next: write the missing parts in <path> and commit them, or set projects.<name>.card_gate = false in <file>, then run again
```

In `orq run`, with `--queue` and not `--dry-run`: after the `--draft` refusal (item 049), the queue file, project and `--notify` checks, and before the item lock, when the matched project has `card_gate()`, orq calls `start_spec` with `ItemFiles` and `GitCli` on the project path and `base` `Some(BASE)` with `--worktree`, `None` without it. When it gives a spec, orq calls `card_refusal(&spec, <the name queue_refusal returned>, spec.file())`, where `spec` is the `QueueSpec`. A refusal prints the three lines on standard error and exits 1. It takes no item lock, makes no worktree and writes no journal row. Without `--queue`, with `--dry-run`, or with `card_gate = false`, the run is as today.

### Docs (mechanical, in the GREEN commit)

- spec-05: a section "The discovery card gate" with the key, the rule, the step, the wait line and the child's refusal; remove the card gate from Out of scope.
- spec-04: the `card_gate` key's effect on `orq status` (the reason, the `; card:` part, the JSON keys), on `orq queue` (its wait line) and on `orq run --queue` (the refusal).
- README, section Queue: `card_gate = true` in the example project table, with a one-line comment.
- The roadmap: under the idea "Discovery card as the gate to Now", `- Open` becomes `- Shipped: the gate, opt-in per project with card_gate = true (item 052, <its release>)` and `- Open: the check that the RED covers each criterion`. Line 56's "Still open: the discovery card gate, the inbox and the board." becomes "Still open: the RED coverage check of the discovery card, the inbox and the board."

## Limits and open points for later items (not tested here)

- The RED coverage check (Choice 9). A later item can first write the marker rule (each new or changed test names its criterion as `#[test] // <n>`, with unique numbers per item file), then check it at the RED commit, on the test files the commit adds or changes. Fact 5 is its baseline.
- The card's text is not judged. A bullet that says `- Problem: x` passes.
- Which file is read. The planner reads the project checkout's file; a `--worktree` child reads the file at `main` (Choice 8). When a card is complete only in the checkout, the queue starts a child that refuses. That `orq queue` then plans the item as started already for the rest of its life, with no wait line (fact 9). The next `orq queue` shows the card wait. The same holds when the card is removed between the plan and the child. The Next line says to commit.
- A run without `--queue` is never gated, nor is a resume, nor is `--dry-run`, which shows the plan of a run the gate would refuse. Removing a card from an item in progress does not stop it.
- A gated project's item without a card waits with a line, and the queue may then exit 0 with nothing started. Exit 0 is not success (spec-04).
- `orq pending` (item 053) does not list a card wait (open decision (d)).
- The `card_gate` key needs the release with item 052. An older orq refuses the whole queue file with `unknown key projects.<name>.card_gate`, and a running older `orq queue` starts nothing until the key is removed or orq is updated.
- Not tested here: that a project that cannot be read prints no `; card` part; that a card wait line is printed again when its text changes (item 036's code); and the order of the `--draft` refusal before the card refusal.
- Turning the gate on for this repository is Victor's edit of his queue file. Items 011 and 014 never start again, so they need no card.

### Live check

None needed. The card reader, the planner step, `start_spec` and `card_refusal` are pure functions over ports, and the queue file, `orq status`, `orq queue` and `orq run --queue` are run by the binary cases with fakes, as items 028, 030 and 036 did. The first real use is Victor's queue file with `card_gate = true`: `orq status <q>` is read-only.

## Frozen interface

In `orq-core`, the new module `card.rs`, re-exported from the crate root:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DiscoveryGap {
    Unread,
    Section,
    Problem,
    Signal,
    Criteria,
}
impl DiscoveryGap {
    /// `unread`, `section`, `problem`, `signal` or `criteria`.
    pub fn name(self) -> &'static str;
    /// The text of Behavior's table.
    pub fn text(self) -> &'static str;
}

/// Item 052: the gaps of an item file's discovery card, and its count of numbered criteria.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveryCard {
    gaps: Vec<DiscoveryGap>,
    criteria: u32,
}
impl DiscoveryCard {
    /// The arguments come in the gaps' order. The gaps: `Section`, else `Problem` then
    /// `Signal`; then `Criteria` when 0.
    pub fn new(section: bool, problem: bool, signal: bool, criteria: u32) -> DiscoveryCard;
    /// The one gap `Unread`, 0 criteria.
    pub fn unread() -> DiscoveryCard;
    pub fn gaps(&self) -> &[DiscoveryGap];
    pub fn criteria(&self) -> u32;
    /// No gap.
    pub fn complete(&self) -> bool;
    /// The gaps' texts joined by `, `; empty when complete.
    pub fn text(&self) -> String;
}

/// Item 052: the item spec a fresh start's sessions read (item 035's rule): the checkout's
/// with `base` `None`, the file at `base` with `Some`. `None` when the item cannot be loaded
/// or its branch named, or the start is not fresh. A branch check that fails, or a start file
/// that cannot be read, gives the checkout's spec with `DiscoveryCard::unread()`.
pub fn start_spec(
    items: &dyn ItemSource,
    vcs: &dyn VcsRead,
    files: &dyn BranchFiles,
    texts: &dyn ItemTexts,
    item: &str,
    base: Option<&str>,
) -> Option<ItemSpec>;

/// Item 052: `orq run --queue`'s refusal for a gated project, before the item lock.
/// `None` when `spec.card()` is complete. `name` is the project's name in the queue file,
/// `file` the queue file's path.
pub fn card_refusal(spec: &ItemSpec, name: &str, file: &std::path::Path) -> Option<Refusal>;
```

In `orq-core`, `lib.rs`:

```rust
impl ItemSpec {
    /// Replaces the card. `ItemSpec::new` sets `DiscoveryCard::new(false, false, false, 0)`.
    pub fn with_card(self, card: DiscoveryCard) -> ItemSpec;
    pub fn card(&self) -> &DiscoveryCard;
}
```

In `orq-core`, `queue.rs`:

```rust
impl QueueProject {
    /// The queue file's `card_gate = true`: a fresh item of this project needs a complete card.
    pub fn with_card_gate(self) -> QueueProject;
    /// `false` unless `with_card_gate` was called.
    pub fn card_gate(&self) -> bool;
}
impl ItemFacts {
    /// The item's card. Without it, a gated fresh start waits as `Unread`.
    pub fn with_card(self, card: DiscoveryCard) -> Self;
}
pub enum WaitReason {
    // … the variants of today, unchanged …
    Card { gaps: Vec<DiscoveryGap> },
}
```

In `orq-core`, `status.rs`:

```rust
impl ItemStatus {
    /// The item file's card; `DiscoveryCard::unread()` when the file cannot be loaded.
    pub fn card(&self) -> &DiscoveryCard;
}
impl ProjectView {
    /// The project's `QueueProject::card_gate()`.
    pub fn card_gate(&self) -> bool;
}
```

No other signature changes. `plan_queue`, `plan_queue_failing_closed`, `gather_project`, `status_view`, `wait_reason_text`, `start_areas`, `ItemSource`, `ItemTexts`, `BranchFiles` and `QueueSource` keep theirs.

## Acceptance criteria (countable)

Each criterion is one `#[test]`, marked `#[test] // <n>`. Fakes as in the files named. `E` is the example file of Behavior; "`E` with `x` → `y`" means `E` with the text `x` replaced by `y` once. The binary cases copy the fixture of `crates/orq-cli/tests/queue_wait_lines.rs` (a project `p1`, a queue file `queues/q.toml`, a fake `shipcraft` that holds while `hold/<name>.hold` exists, writes `hold/<name>.pid`, and then exits 97, and fakes `gh`, `codex` and `claude` that append to `calls` and exit 97), and criterion 17 copies the schema check of `crates/orq-cli/tests/status.rs`. In criteria 17 to 19, the project's item files are committed on `main`: item 901's has a title, `Area: a`, a `## Discovery card` with a Problem bullet with text and no Success signal bullet, and two numbered criteria; item 902's has `Area: b` and a complete card.

### Types (`crates/orq-core/tests/card_types.rs`)

1. `DiscoveryGap`'s five names and texts are those of Behavior's table. `DiscoveryCard::new(true, true, true, 3)` is complete, with no gap, 3 criteria and an empty text. `DiscoveryCard::new(false, true, true, 2)` has the gaps `[Section]` (problem and signal not read). `DiscoveryCard::new(true, false, true, 1).gaps()` is `[Problem]`. `DiscoveryCard::new(true, false, false, 0)` has `[Problem, Signal, Criteria]` and the text `no Problem bullet with text under ## Discovery card, no Success signal bullet with text under ## Discovery card, no numbered line under ## Acceptance criteria`. `DiscoveryCard::unread()` has `[Unread]`, 0 criteria, and is not complete.
2. `ItemSpec::new("900", "t", Lane::Behavior, None).card().gaps()` is `[Section, Criteria]`; `with_card(DiscoveryCard::new(true, true, true, 4))` gives a card with 4 criteria, and keeps the id, title, lane, interface, path and areas. `QueueProject::new("p1", 2).card_gate()` is false; after `with_card_gate()` it is true, and `name`, `wip` and `path` are unchanged.

### The card in an item file (`crates/orq-adapter-item-files/tests/item_card.rs`)

3. A temporary project with `docs/items/item-900-t.md` holding `E`: `ItemFiles::load("900")` gives a complete card with 2 criteria. `E` with `"- Problem:\n  - The queue starts an item without a card.\n"` → `"- Problem 1 (the main one). The queue starts it.\n"`, and the Success signal bullet with its sub-bullet → `"- Success signal: orq starts only it.\n"`, is complete with 2 criteria too.
4. One change of `E` per file, and its gaps: `"## Discovery card\n"` → `""` gives `[Section]`; `"## Discovery card\n"` → `"## Discovery cards\n"` gives `[Section]`; `"- Problem:\n  - The queue starts an item without a card.\n"` → `"- Problem:\n"` gives `[Problem]`; `"- Problem:"` → `"- Problems:"` gives `[Problem]`; `"- Problem:\n"` → `"- Problem:\n\n"` gives `[Problem]`; the Success signal bullet and its sub-bullet removed gives `[Signal]`; `"## Acceptance criteria (countable)\n"` → `""` gives `[Criteria]`; `"## Acceptance criteria (countable)"` → `"## Acceptance criteriaX"` gives `[Criteria]`; `"1. A gated item without a card waits.\n9b. A boundary.\n"` → `"1.no space\n- 1. x\n  2. x\n"` gives `[Criteria]`. `"## Discovery card\n"` → `"## Discovery card   \n"` (trailing spaces) gives a complete card with 2 criteria.
5. Fences and numbering, one change of `E` per file: `"## Discovery card\n"` → `` "```\n## Discovery card\n```\n" `` gives `[Section]`; `"- Success signal, with fakes:"` → `"~~~text\n## Other\n~~~\n- Success signal, with fakes:"` is complete with 2 criteria (a fenced `## ` line does not end the section); `"9b. A boundary.\n"` → `"~~~\n2. b\n~~~\n"` is complete with 1 criterion; `"- Problem:\n  - The queue starts an item without a card.\n"` → `"- Problem:\n  ~~~\n  code\n  ~~~\n  - after the fence\n"` gives `[Problem]`; `"### The planner\n1. A gated item without a card waits.\n"` → `"### A\n1. a\n### B\n1. b\n"` is complete with 3 criteria; `"9b. A boundary."` → `"10ab. x"` is complete with 1 criterion.
6. Reading the card never refuses a file. `# Item 901: w\n\nArea: a\n` loads `Ok`, with areas `["a"]` and the card's gaps `[Section, Criteria]`. A file with `## Discovery card` and nothing else after its title loads `Ok` with `[Problem, Signal, Criteria]`. For each file of criteria 3 to 5, `ItemTexts::load_text(path, text)` gives the same card as `load`.
7. Every file in the checkout's `docs/items` loads with `ItemFiles::new(<repository root>)`. Items 011 and 014 have the gaps `[Section, Criteria]`. Every other file whose id is 001 to 050 has a complete card. This file, `docs/items/item-052-discovery-card-gate.md`, has a complete card with at least 15 criteria and the areas `["card", "cli", "item-files", "queue", "status"]`. At least 48 files are read.

### The queue file (`crates/orq-adapter-item-files/tests/queue_file_card.rs`)

8. A queue file with projects `p1` (`card_gate = true`), `p2` (`card_gate = false`) and `p3` (no key), each with an existing folder as `path`: `QueueFile::read` gives `card_gate()` true, false and false, and each project's name, `wip` and path as without the key.
9. With a valid `path` (an existing folder) and no `wip`, `card_gate = "yes"` and `card_gate = 1` in `[projects.p1]` are each refused with the Why `projects.p1.card_gate must be a boolean`, in the three lines of the file's other invalid values. `[projects.p1]` with `crad_gate = true` is refused with `unknown key projects.p1.crad_gate`.

### The planner (`crates/orq-core/tests/plan_card.rs`)

10. Projects `p1` with `with_card_gate()` and `p2` without, limits 2 overall, 2 per project. Now `p1 901` (areas `a`, card `[Signal]`), `p1 902` (areas `b`, complete card), `p2 951` (areas `a`, card `[Section, Criteria]`). Gated: `starts()` is exactly `[p1 902 Fresh, p2 951 Fresh]`, and `p1 901` is `Waits(WaitReason::Card { gaps: vec![DiscoveryGap::Signal] })`. With `p1` not gated: `starts()` is exactly `[p1 901 Fresh, p1 902 Fresh]`, and `p2 951` is `Waits(WaitReason::OverallLimit { used: 2, allowed: 2 })`.
11. In a gated project: an item with a worktree, a card `[Section]` and a last row `interrupted` of `red` is `CanStart(Resume)`; a fresh Now item with no `with_card` is `Waits(Card { gaps: [Unread] })`; a Next item with card `[Section]` is `Waits(NotInNow)`; an item with a branch and no worktree whose last row is `ok` of `green` is `Done`; an item whose last row is `refused` is `WaitsForPerson(Refused(..))`.
12. The step's place, in a gated project: a fresh Now item with card `[Problem]` in a project with a stale base gives `Card`, not `StaleBase`; one that shares an area with an item in progress gives `Card`, not `AreaHeld`; with the project limit used, `Card`, not `ProjectLimit`. The waiting item holds nothing: a complete item after it, of the same area, starts. When `projects` names `p1` twice, once with `with_card_gate()`, `p1` is gated. When two `ProjectFacts` of `p1` give item 905 a complete card and the card `[Signal]`, in either order, 905 waits with `[Signal]`; when one gives no card and the other a complete card, in either order, 905 starts.

### The status view (`crates/orq-core/tests/status_card.rs`)

13. `gather_project` with the fakes of `status_view.rs`, a gated `QueueProject`, and an item source that gives item 901 the card `DiscoveryCard::new(true, true, false, 3)` and refuses item 902 with `ItemError::NotFound`: `ItemStatus::card()` is that card (3 criteria) for 901 and `DiscoveryCard::unread()` for 902; `ProjectView::card_gate()` is true; `ItemStatus::facts()` makes `plan_queue` give 901 `Card { gaps: [Signal] }`. The same project without `with_card_gate()` gives `card_gate()` false and lets 901 start.
14. `status_view` text, in the gated project: the Now line `now p1 901: waits: discovery card: no Success signal bullet with text under ## Discovery card; areas a`; a Next item 903 with no card gives `next p1 903: waits: not in Now; areas b; card: no ## Discovery card section, no numbered line under ## Acceptance criteria`; a Now item 904 with a worktree, a last row `interrupted` of `red` and no card gives `now p1 904: can start (resume); areas c; last red 1 interrupted; card: no ## Discovery card section, no numbered line under ## Acceptance criteria`. In the project not gated, with 901's card complete: `now p1 901: can start (fresh); areas a`, `next p1 903: waits: not in Now; areas b` and `now p1 904: can start (resume); areas c; last red 1 interrupted`. `wait_reason_text(&WaitReason::Card { gaps: vec![DiscoveryGap::Unread] })` is `Some("waits: discovery card: the item file cannot be read")`, and the entry's reason name is `card`.

### The child's check (`crates/orq-core/tests/card_refusal.rs`)

15. `card_refusal(&spec, "p1", Path::new("/q/queue.toml"))`, with `spec` = `ItemSpec::new("901", "w", Lane::Behavior, None).with_path("docs/items/item-901-w.md").with_card(DiscoveryCard::new(true, false, true, 2))`, is a refusal whose text is exactly the three lines of Behavior, with `<id>` `901`, `<name>` `p1`, `<file>` `/q/queue.toml`, `<path>` `docs/items/item-901-w.md` and the text `no Problem bullet with text under ## Discovery card`. With `DiscoveryCard::new(true, true, true, 2)` it is `None`. With `DiscoveryCard::unread()` and no path, its Why ends with `docs/items/item-901-*.md: the item file cannot be read`.
16. `start_spec` with the fakes of `start_areas.rs`: a checkout `ItemSource` that gives spec `901` with path `docs/items/item-901-w.md` and a complete card, a `VcsRead` on branch `main`, a `BranchFiles` and an `ItemTexts` that give, for `main`, a spec whose card is `[Signal]`. With `branch_exists` `Ok(false)`: `base` `None` gives the checkout's spec (complete card) and asks no `file_at`; `base` `Some("main")` gives the card `[Signal]`, and `file_at` is asked for `("main", "docs/items/item-901-w.md")` once. With `file_at` failing, or `load_text` failing, `Some("main")` gives the card `[Unread]`. `branch_exists` is asked for `item/901-w`; when it is `Ok(true)` the result is `None`; when it is an error the result is a spec with the card `[Unread]`, for both `base` values. When `current_branch` is `item/901-w` the result is `None` and `branch_exists` is not asked. When the checkout's `load` fails the result is `None`.

### The binary (`crates/orq-cli/tests/status_card.rs`, `crates/orq-cli/tests/queue_card.rs`)

17. `orq status <q>` with `card_gate = true` for `p1`, and Now `p1 901` and `p1 902`: exit 0, the line `now p1 901: waits: discovery card: no Success signal bullet with text under ## Discovery card; areas a` and `now p1 902: can start (fresh); areas b`. `orq status <q> --json` passes `status.rs`'s schema check (version 1); `projects[0].card_gate` is true; item 901's `card` is `{"complete": false, "criteria": 2, "gaps": ["signal"], "text": "no Success signal bullet with text under ## Discovery card"}`; the entry of 901 has `"state": "waits"` and `"reason": "card"`. With the key removed from the file: the lines `now p1 901: can start (fresh); areas a` and `now p1 902: can start (fresh); areas b`, `card_gate` false, and item 901's `card` the same object as above.
18. `orq queue <q> --once` with the files of criterion 17: exit 0, and standard output is exactly four lines: the start line of 902, `orq queue: p1 901 waits: discovery card: no Success signal bullet with text under ## Discovery card`, the end line of 902, and `orq queue: done (--once): every child this orq queue started has ended`. 901 gets no child, no folder `<P>.orq/item-901` and no journal row. With the key removed from the file, both items start.
19. `orq run <P> 901 --worktree --queue=<q>` with that file: exit 1, standard error exactly the three lines of Behavior, with `<name>` `p1`, `<path>` `docs/items/item-901-<slug>.md` as committed, and `<file>` `fs::canonicalize(<q>)` (the canonical path `QueueSpec::file()` gives); no file `<q>.orq/items/p1-901.lock`, no folder `<P>.orq/item-901`, no journal row for 901, no file `calls`, and no file under `hold/` whose name ends in `.pid`. With `card_gate = false` in the file and no hold file (so the fake `shipcraft` exits 97), the same command exits 1 and its standard error does not contain `discovery card`.

### Existing tests

No locked case changes. These must keep passing, and the reasons hold by construction:
- `crates/orq-adapter-item-files/tests/item_areas.rs` AC 10, which loads every `docs/items/*.md`: reading the card never refuses a file, and this file's `Area:` line parses.
- `item_files.rs`, `item_texts.rs`, `item_shipped_fix.rs`: they compare loads of the same text, which carry the same card.
- `queue_file.rs`: the unknown-key cases name keys other than `card_gate` (fact 3).
- Every `orq-cli` queue, status and run case: no fixture sets `card_gate`, so no plan, line, row or JSON value they read changes. The JSON gains keys only (fact 6).
- `orq-core`'s `plan_queue`, `status_view` and `start_areas` cases: no `QueueProject` they build calls `with_card_gate()`, and `start_areas` is unchanged.

Which case is which rule's boundary (red.md's "two cases per rule"): criterion 3 is the ordinary card and 4 its near misses; 5 the fence and numbering boundaries; 6 the never-refuse rule; 7 the real docs; 8 the key and 9 its wrong types; 10 the gate and 11 and 12 where it does not apply and where it sits; 13 and 14 the reader and the texts; 15 the refusal and its `None`; 16 which file the child reads and its fail-closed paths; 17 to 19 the real wiring, with the key off as the control inside each.

## Expected size

19 new test cases (one `#[test]` each) in eight new files: 19 of the budget of 22. No locked case changes. At RED all 19 fail.

Product lines (non-test code), predicted, per criterion:
- criteria 1 and 2: `card.rs` (`DiscoveryGap`, `DiscoveryCard`), the `ItemSpec` field and builders, `QueueProject`'s gate, about 95 lines;
- criteria 3 to 7: the card reader in `parse` (headings, section, bullets, criteria, with `Fences`), about 95 lines;
- criteria 8 and 9: the `card_gate` key, about 15 lines;
- criteria 10 to 12: `ItemFacts::with_card`, the merge, `WaitReason::Card` and step 10a, about 30 lines;
- criteria 13 and 14: `ItemStatus`'s card, `ProjectView::card_gate`, the two arms, the `; card:` part, about 45 lines;
- criteria 15 and 16: `card_refusal` and `start_spec`, about 60 lines;
- criteria 17 to 19: `status_json`'s keys, the `run` step, `wait_lines`' arm, about 40 lines;
- docs: about 50 lines (spec-05, spec-04, README, roadmap).

About 380 product lines and 50 doc lines, about 430 in all. At the 1.3x overrun measured on item 049a (1.31x, quoted in item 050's Expected size), about 560, under the 1,000-line split rule. No split.
