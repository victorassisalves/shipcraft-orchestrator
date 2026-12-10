# Item 051: `orq report` prints each drafted item's `draft:` line and the draft trial's numbers (0.2 Flow)

Area: report

Item 050 (PR 80, release 0.25.0) writes a `draft` attempt to the journal for each draft GREEN that `orq run --draft` starts. The draft's end row carries a `join` object: the outcome, the counts laid, left marked and left out, a reason, and the path of the kept readings. Today `orq report` lists that attempt as an ordinary attempt line (`draft <n>: …`) and counts it in the item's `total:` line. It prints no `phase draft:` line, and nothing reads the `join` object. This item is the second part of item 049b. It was split out of item 050 before item 050's RED (item 050's Expected size). Its text comes from `~/projects/shipcraft-orchestrator-notes/item-051-seed.md`, measured again against `main` at 993f66c.

With it:
- `orq report` prints a `phase draft:` line for each item with a draft attempt;
- each item with a draft attempt gets a `draft:` line: the join's outcome and counts, the join time, what the GREEN needed after the join, and the critical path;
- the report ends its items with nine `draft trial:` lines, the numbers the trial's revert rules read;
- a journal with no draft attempt prints today's text byte for byte;
- `README.md` and `docs/agents/README.md` say how each revert rule reads the report, which items count, and when a dead draft stops the trial.

The trial itself is not in this item. After this item merges, one mechanical commit on `main` sets `green_start = "beside-red"` under `[roles]` in this repository's `.shipcraft.toml`, runs `shipcraft init` (2.98.0 or later) and commits what it rewrites, while no lock is open. Before that commit, `shipcraft --version` is 2.98.0 or later; after `shipcraft init`, `shipcraft status` prints `green start: beside the RED` and `AGENTS.md block: current`. If it does not, the commit is not made and the queue file is not edited (orq reads `green_start` only, never Shipcraft's version: item 049). Then Victor sets `[limits] sessions = 2` in his queue file and adds `--draft` to its `[run] flags` by hand. His queue file lives outside every project (item 024), so no commit of this repository changes it. Neither step is a behavior change, and neither is part of this item's PR.

Status: draft by Claude for the RED. Victor delegated the delivery of the 0.2 items autonomously (item 049's Status). So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the new lines appear only when the journal (as filtered by the item argument) has a draft attempt. A journal without one prints today's text byte for byte. `NOT_MEASURED` does not change. The JSON keeps today's keys: a draft attempt is listed as any attempt, with phase `draft`, and the item's `phases` array gains a `draft` entry, as it already would for any phase `Numbers` lists. Under `"version": 1`, `phases[].phase` may now be `"draft"` (item 019's contract named only `red`, `green`, `fix`); spec-04 says so. The join's outcome and counts are in the text and the journal only.
- choice 2: an item's draft is its first draft attempt, in the item's attempt order, whose join outcome is not `not_started`. An attempt with no end row, or an end row with no join, counts as started. An item whose draft attempts all ended `not_started` is an item whose draft did not start.
- choice 3: the critical path runs from the item's first RED start row to its first GREEN `ok` end row. A GREEN `ok` end row means the lock closed (item 048). A GREEN closed by hand has no such row, and that item's critical path is unknown.
- choice 4: "needed more after the join" is more than one GREEN session for the lock after the join, or a first GREEN after the join whose end row is not `ok` (item 050 Choice 9).
- choice 5: a median of an even count is the two middle values' sum halved, then written with `duration_text`, which floors to whole seconds (61.5 s prints `1m 01s`, not `1m 02s`).
- choice 6: two measures stay not measured, with the reason in a `draft trial:` line: locked cases failing at the join, and escapes.
- choice 7: the revert rules move into `README.md`'s queue-file comment, each saying which report line it reads. Rule 1 reads the first 3 items, in the report's order, whose `draft:` line says `laid`, `skipped` or `apply_failed` with a known critical path, against the second time on the `draft trial: critical path median` line (the median over the items with no draft). Which items count is the report's `draft trial: items with a started draft`, in `README.md` and `docs/agents/README.md` alike. A new stop rule (not a revert) ends the trial when a draft's setup failed.
- choice 8: the seed's `ms(x)` helper is kept and used by criterion 10, the boundary of choice 5 (fact 4).
- choice 9: the `Area:` line is `report`: every code change is the report's. The doc edits are mechanical and touch no code another item locks, so they take no area of their own.

The file is `docs/items/item-051-draft-trial-numbers.md`, so the branch is `item/051-draft-trial-numbers`.

Sources:
- AGENTS.md (the Shipcraft block, and the format and lint rules) and `.shipcraft/briefs/red.md`.
- The seed, `~/projects/shipcraft-orchestrator-notes/item-051-seed.md`: item 050's moved Choice 10, Behavior, criteria, README comment and Limits, verbatim, and its "To apply" list.
- Item 049's file: Choice 14 (the trial's measures and revert rules). Item 050's file: Choice 9 (the GREEN sessions per lock), its Limits (the trial), and its Expected size (the split).
- Item 019 (`orq report`: its Definitions and The text, read); item 041 (its structure, Locked cases and Expected size, read); item 020 (its headings, for the structure); items 012, 037 and 048, cited through items 049 and 050.
- spec-04 (its `orq report` line, read); spec-02, spec-05 and the roadmap (grepped for `draft` and `report`); `architecture/blueprint.toml` (its layers, read). ADR-001 is cited through item 050.
- Code read at 993f66c: `crates/orq-core/src/numbers.rs` (all of it), `journal.rs` (`Phase::parse`, `AttemptStart`, `AttemptEnd`, `JoinOutcome`, `DraftJoin`, `AttemptEnd::with_join`), `lib.rs` (`Phase`, `Role`, the GREEN's start row at 2105), `draft.rs` (`DraftEnd`, the join's skip), `pr/journaled.rs` (`begin_row`, the draft's end row), `pr/item.rs` (the mechanical GREEN's start row); `crates/orq-cli/src/main.rs` (`item_json`, `attempt_json`); `crates/orq-adapter-item-files/src/lib.rs` (the `Area:` parser).
- Tests at 993f66c: `crates/orq-core/tests/numbers.rs` (its builders and texts, read) and `crates/orq-adapter-item-files/tests/item_areas.rs` (AC 10, read); every `crates/*/tests` file grepped for `draft` rows, `Phase::Draft`, `"phase":"draft"` and `README`.

## Discovery card

- Problem:
  - Item 049's trial has four revert rules and seven measures. Item 050 writes the rows they need. Nothing reads them: a person would have to compute join times, critical paths and GREEN sessions per lock by hand from `journal.jsonl`.
  - The README says to keep `--draft` until `orq report` prints `draft trial: items with a started draft 10`. No orq prints that line yet.
- Success signal, with no fake but a crafted journal:
  - `Numbers::of` on a crafted journal prints exact `draft:` lines, exact `phase draft:` lines and the nine exact `draft trial:` lines, in place.
  - The same journal without its `draft` rows prints no new line.
- Out of this item:
  - the trial (the key, `shipcraft init`, the queue file's flag): a mechanical commit and a hand edit after the merge;
  - a draft summary or a `join` key in the JSON;
  - counting locked cases failing at the join (item 050 Choice 9);
  - linking a fix item to the item it fixes (escapes stay not measured);
  - any change to the journal, its rows or `orq run`.
- Process:
  - The RED writes one new test file: `crates/orq-core/tests/numbers_draft.rs` (criteria 1 to 10).
  - No stub: every name the tests call exists on `main` (fact 2). The tests compile against today's code.
  - At RED, every case that asserts a new line fails. A subcase that holds today (an absent line, today's header) stays in the same `#[test]` as a subcase that fails, as written below. If the RED splits a criterion and a split-out case passes, it is a control case, locked as such (red.md), and the RED notes it. If any other case passes, or any existing case fails, the RED stops and reports it before `shipcraft red`.
  - The RED changes no locked case.
  - The RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`, then `shipcraft red`. It commits the test file and the lock in one commit, `test: RED for item 051`.
  - The GREEN changes these files and makes one commit:
    - `crates/orq-core/src/numbers.rs`, and, if it chooses, a new private module of `orq-core` for the trial's lines and its `mod` line in `crates/orq-core/src/lib.rs` (as item 041 added `delivery.rs`);
    - `README.md`, `docs/agents/README.md` and `docs/specs/spec-04-cli.md` (Docs).
  - No case pins the three doc edits. The orchestrating session checks them in the GREEN commit's diff before `shipcraft pr`.

## Measured for this item

Checked on 2026-12-09 on macOS 27.2.1 (`sw_vers`) with git 2.54.0 (Apple Git-157), at 993f66c. No codex or claude ran. Every scratch clone and target folder below was in the session's scratch folder and was deleted afterwards.

1. The repository. `main` is at 993f66c: item 050's code (cf1a4bb, PR 80) and release 0.25.0. `.shipcraft.toml` has a `[roles]` table and no `green_start`, so `orq run --draft` still refuses here.
2. The names the tests call, on `main` (read):
   - `Phase::Draft`, whose `name` is `"draft"`; `Phase::parse` accepts `"draft"`;
   - `JoinOutcome::{Laid, Skipped, NotStarted, Stopped, ApplyFailed}`, named `laid`, `skipped`, `not_started`, `stopped`, `apply_failed`;
   - `DraftJoin::new(outcome)`, `.with_counts(laid, conflicts, left_out)`, `.with_reason(&str)`; `AttemptEnd::with_join(DraftJoin)` and `AttemptEnd::join()`;
   - `AttemptKey::new(item, phase, attempt)`; `Role { agent, model, effort }`, all fields `pub`;
   - `AttemptStart::new(key, &role, at, pack)`, `.with_lock(&str)`, `.with_repair(Option<Sha>)` and `.is_repair()` (true for `with_repair(None)`); `AttemptEnd::new(key, at, result)`;
   - `Timestamp::from_unix_millis`, `JournalRead::new(path, rows, skipped)`, `Numbers::of(&JournalRead, Option<&str>)`, `Numbers::items()`, `ItemNumbers::phases()`.
   - The readings path is on the join (`DraftJoin::readings`); the report does not read it.
3. Today's text for the journal `J` of the criteria. A scratch test in a clone at 993f66c built `J` exactly as the criteria say and printed `Numbers::of(&J, None)`:
   - the header's second line was `orq report: items 5, attempts 16, skipped lines none`;
   - item `a`'s block had `  draft 1: claude; ok; attempt time 10m 00s; cost unknown; tokens input 0, …` as its first attempt line, then `phase red:` and `phase green:` lines and no `phase draft:` line;
   - item `c`'s draft attempt printed `  draft 1: claude; failed; attempt time 0s; …`;
   - the item header line counts red, green and fix attempts only (`item a: red attempts 1, green attempts 1, fix attempts 0; …`), and it stays so;
   - no line started with `  draft:` or `draft trial:`.
   So each criterion below fails at RED on a missing line (criterion 3's first two bullets, absent lines, hold today; they share a case with its third), and the tests compile with no stub.
4. The preamble. With the seed's `ms(x)` helper unused, `cargo clippy -p orq-core --tests --locked -- -D warnings` failed: `error: function \`ms\` is never used`. So a case must use it (choice 8). A second scratch test at 993f66c held the preamble below, `ms` included, and one `#[test]` building rows of criteria 9 and 10 (a repair RED ending `failed`, GREENs under two locks, `ms` rows built with `AttemptStart::new` and `AttemptEnd::new`) and every `JoinOutcome`: it compiled, ran, and the clippy run above printed nothing. `rustfmt --edition 2024 --check` passed on the preamble; it only wrapped one long `ms` row, which the RED's `cargo fmt` does.
5. How the draft's end rows look in a real run (read, `draft.rs` and `pr/journaled.rs`):
   - a draft that did not start: result `failed`, join `not_started` with the `not started` line's detail;
   - a draft stopped before the join: result `interrupted`, join `stopped` with the reason `the run stopped before the join`;
   - a skipped join: join `skipped` with the reason, the result from the session; a laid join: join `laid` with the counts; a failed apply: join `apply_failed`;
   - an open `draft` start row left by a killed orq is closed by the next run's resume as `interrupted`, with no join.
   The criteria's journals use these shapes.
6. Locks on GREEN start rows (read). A behavior GREEN's start row carries the lock (`lib.rs` 2105, `rows.start(Phase::Green, green_role, Some((&lock, red_commit)))`). A mechanical GREEN's has none (`pr/item.rs` 213); a mechanical item never has a draft.
7. The text's order (read, `impl Display for Numbers`): the header's two lines, then each item's block followed by its Shipcraft lines when `with_delivery` joined some (item 041), then the `not measured:` lines. `NOT_MEASURED` is pinned by `numbers.rs` case 1. The JSON (`item_json` in `orq-cli`) writes `phases` from `ItemNumbers::phases()` by `Phase::name`, so a `draft` phase appears there with no CLI change.
8. The locked cases (grep of `crates/*/tests`, 2026-12-09): no file that calls `Numbers::of`, `journal_numbers` or `orq report` mentions `draft`; `Phase::Draft` appears only in item 050's `draft_rows*.rs` and `journal_draft_rows.rs`, which never call `Numbers`; `"phase":"draft"` appears in no fixture. No case pins `README.md` or `docs/agents/README.md` text. `item_areas.rs` AC 10 loads every `docs/items/*.md`: this file's `Area:` line must parse (each name 1 to 40 of `a`-`z`, `0`-`9`, `-`, `_`); with this file copied into a scratch clone at 993f66c, `cargo test -p orq-adapter-item-files --test item_areas` passed (11 passed).
9. The overrun. Item 050 predicted about 575 product lines after its split. `git diff --numstat 459baf6 cf1a4bb`, without tests, docs and the lock file, added 582: 1.01x. Item 049a was 1.31x (1.44x in `orq-core`).

## Choices

1. Why the lines appear only with a draft attempt (choice 1).
   - Item 041's rule: lines that a journal cannot fill are not printed, so every locked report case keeps its text (fact 8).
   - The trial's lines read the whole journal, so they go after the last item's block and its Shipcraft lines, and before the first `not measured:` line. `NOT_MEASURED` stays as it is: it is pinned, and the trial's own limits are a `draft trial:` line.
   - The JSON keeps today's keys. A reader computes times, results and tokens of the `draft` attempts from it. The `phases` array gains a `draft` entry because `Numbers` now lists that phase; no key is added. Under `"version": 1`, `phases[].phase` may now be `"draft"`. This adds no key and breaks no reader: attempts' `"phase"` already carries `"draft"` since item 050, and item 019 bumps the version only for a breaking change.
   - The promise "byte for byte" rests on item 019's locked texts in `numbers.rs` (tests) and on criterion 3: no new line, and `phases()` has no `Draft`, for a journal with no draft attempt.
2. Why the item's draft is its first started one (choice 2).
   - A rerun of an item whose `F` was kept writes a `not_started` attempt (item 050's open decision (e)). A later run can start a draft. The item is in the trial if any of its drafts started.
   - A draft that cannot log in, cannot be found, or meets a rejected flag still starts. It is seen only at the join, as `skipped` (`the draft session ended: exit <n>`, or `the draft session could not be waited for: …` when its program is missing: `start` only spawns a thread and the spawn error comes out of `wait`). Counting outcomes keeps ten dead drafts from reading as a trial that ran, and the docs' stop rule (choice 7) acts on them.
   - An open attempt, or an end row with no join (an interrupted draft closed by resume), started: only `not_started` proves it did not.
3. The report's measures (from item 050's moved Choice 10), each from rows that exist:
   - Join time: from the RED's last `ok` end row before the draft's end row to the draft's end row. The wait starts right after the RED's row ends (item 049 Choice 10), and the draft's end row is written right after the `orq: join:` line. Only `laid`, `skipped` and `apply_failed` joins have a join time: `stopped` and `not_started` never joined.
   - Critical path (choice 3): the comparison is with the median of the items with no draft attempt, the sequential journal.
   - Tokens per item: each item's existing `total:` line counts its draft attempts. Tokens are never summed across agents (item 019).
   - RED refusals and RED time: RED attempts' results and attempt times, for items with a started draft against items with none.
   - GREEN sessions for the lock after the join, the first GREEN's result after the join, and repair REDs after the join (item 037's repair start rows): the second and third revert rules. Shipcraft's own redo count per lock stays in item 041's lines.
   - Escapes: no row links a fix item (item 040's `Fixes release:`) to the item it fixes, so the report names them as not measured, with the hand count.
   - Started drafts by join outcome: the trial's own health line.
4. Why "needed more after the join" has two parts (choice 4, item 050 Choice 9). If no locked case fails at the join, the first GREEN's commit closes the lock: one session, ending `ok`. A second GREEN session for the same lock means a repair or a restart. A first GREEN that ends other than `ok` (a commit that left the lock open, `refused`) is finished by hand with no row. The count is an upper bound of the rule's condition: it also counts GREENs the join did not cause, so the rule can only revert earlier.
5. Why medians round down (choice 5). `duration_text` already writes whole seconds rounded down. Flooring the halved sum keeps one rule for every time in the report. A median computed in seconds and rounded to the nearest one would print `1m 02s` for 61 s and 62 s; criterion 10 pins `1m 01s`.
6. Why two measures stay not measured (choice 6). orq runs no suite at the join (item 050 Choice 9), and no row links a fix item to the item it fixes. A `draft trial:` line says both, with what stands in for the first and how to count the second by hand.
7. Why the revert rules say which line they read (choice 7, the seed's "To apply").
   - Rule 1 was "the join costs more than the RED time it removed". An item's critical path already includes its join time. So rule 1 reads: revert when, for any of the first 3 items, in the report's order, whose `draft:` line says `laid`, `skipped` or `apply_failed` and has a known `critical path`, that critical path is longer than the no-draft median on the `draft trial: critical path median` line: the time written right before `over <k> items with no draft`, its second time (in `draft trial: critical path median 16m 00s over 2 items with a started draft, 11m 30s over 2 items with no draft` it is `11m 30s`, not `16m 00s`); when that time is `unknown`, rule 1 cannot be read from the report. That is the join costing more than the time it removed. The report's order is each item's first journal row (item 019): it is what the reader sees. An item whose critical path is unknown, or whose draft never joined, is passed over and the next one takes its place.
   - Rule 2 reads `items with a started draft that needed more after the join` (more than 3 of 10). Rule 3 reads the repair REDs after the join (more than 2 in 10). Rule 4 (escapes) is counted by hand.
   - Rule 3's count is a lower bound: a `shipcraft red --redo` run by hand writes no row (`NOT_MEASURED`). The person also reads Shipcraft's redos per lock on the drafted items' Shipcraft lines (item 041) and takes the larger count.
   - Which items count: the items the report counts in `draft trial: items with a started draft` (every outcome but `not_started`). `docs/agents/README.md` said "joined or skipped"; it now names the report's set, so the docs and the report agree. The README's "keep `--draft` until `orq report` prints `draft trial: items with a started draft 10`" drops its parenthesis "(that line comes with item 051)": this item prints it. It reads "10 or more", since the report may already say 11 when the person looks.
   - The stop rule. A draft whose setup failed (a login or an env var, a codex or claude missing or too old for a flag orq passes, an MCP it needs) still counts as started, and it adds no wait, so no revert rule fires. Ten such items would end the trial with nothing measured. So the docs say: stop the trial (drop `--draft`, keep `green_start`) when a started draft's `draft:` line is `skipped (the draft session could not be waited for: …)`, or `skipped (the draft session ended: exit …)` and the kept draft folder shows a setup failure; also check any `laid` line with `laid 0, conflicts 0` (the draft laid no path; `left out` counts its readings file). After the fix, `--draft` goes back and the 10 are counted by hand from the next started draft. The reason prefixes are `draft.rs`'s (`session_how` writes `exit <n>`, `timed out after <s> s` or `ended by a signal`; a timeout is not a setup failure).
8. Why `ms(x)` is kept (choice 8). Fact 4: an unused helper fails clippy. Criterion 10 uses it for choice 5's boundary, the only time in the criteria that is not whole minutes.

## Behavior

### `orq report` (`orq-core`, `Numbers::of` and its text)

A draft attempt is an attempt with phase `draft`. It is listed and summed like any attempt (`draft <n>: <role>; <result>; …`), as today. The phases now go in the order red, green, fix, draft, each only when the item has one, so an item with a draft attempt gets a `phase draft:` line after its other phase lines. `ItemNumbers::phases()` lists `(Phase::Draft, sums)` in that place. The item's header line is unchanged: it counts red, green and fix attempts. The report header's attempt count counts draft attempts, as today.

Definitions, for one item. They read each attempt's kept start and end rows (`AttemptNumbers::start` and `end`: the first of each kind per key, item 019), never a duplicate row. "Attempt time" is item 019's `wall_ms`. `at` is a row's time; "before" and "after" compare times, and a tie is neither.
- Its draft: the first draft attempt, in the item's attempt order (the order `Numbers::of` already keeps), whose end row's join outcome is not `not_started`. An attempt with no end row, or an end row with no join, counts. An item with draft attempts and no such attempt is an item whose draft did not start; its draft for the line below is its first draft attempt.
- The draft's end: its draft's end row, when it has one.
- Join time: when the draft's end row has the outcome `laid`, `skipped` or `apply_failed`: the end row's `at` minus the `at` of the latest RED end row with result `ok` whose `at` is not after it. Otherwise, or with no such RED row, unknown.
- Critical path: from the earliest `at` of the item's RED start rows to the earliest `at` of its GREEN end rows with result `ok` that is not before it. Unknown when either is missing.
- GREEN sessions for the lock after the join: the GREEN attempts whose start row's `at` is not before the draft's end's `at`, and whose start row's lock equals the lock of the earliest of them (no lock equals no lock). 0 with no draft end.
- First GREEN after the join: the earliest GREEN attempt (by its start row's `at`, then attempt order) whose start row's `at` is not before the draft's end's `at`.
- Repair REDs after the join: the RED attempts whose start row is a repair (`is_repair`) and whose `at` is not before the draft's end's `at`. 0 with no draft end.
- Needed more after the join: the GREEN sessions for the lock after the join are more than one, or the first GREEN after the join has an end row whose result is not `ok`. An open first GREEN, or none, does not count.

The item's draft line is the last line of its block, right after `  human minutes: not measured` (and before its Shipcraft lines, when there are any), only for an item with a draft attempt:
- an item whose draft did not start: `  draft: not_started (<reason>)`, with ` (<reason>)` left out when the row has none;
- else: `  draft: <outcome>[ (<reason>)]; join time <t>; laid <l>, conflicts <c>, left out <o>; GREEN sessions for the lock after the join <g>; first GREEN after the join <f>; repair REDs after the join <r>; critical path <p>`, where:
  - `<outcome>` is the join outcome's name, `open` with no end row, or `no join facts` with an end row and no join;
  - ` (<reason>)` is there only when the join has a reason;
  - `<t>` and `<p>` are `duration_text` of the time, or `unknown`;
  - `<l>`, `<c>`, `<o>` are the join's counts, or 0 with no join;
  - `<f>` is the result name of the first GREEN after the join's end row; `open` when it has no end row; `none` when there is no such attempt or no draft end.

Every control character but tab is dropped from reasons (`shown`), as the report drops them elsewhere.

The trial lines come only when the journal, as filtered by the item argument, has at least one draft attempt. They come after the last item's block (and its Shipcraft lines), right before the first `not measured:` line. Let `S` be the items with a started draft, `N` the items whose draft did not start, and `U` the items with no draft attempt. A median of a list of times, sorted, is its middle one, or for an even count the two middle ones' sum halved; it is written with `duration_text` (whole seconds, rounded down), or `unknown` for an empty list.
```
draft trial: items with a started draft <|S|>, whose draft did not start <|N|>, with no draft <|U|>
draft trial: started drafts by join outcome: laid <a>, skipped <b>, apply_failed <c>, stopped <d>, open or no join facts <e>
draft trial: join time median <m> over <k> items
draft trial: critical path median <m> over <k> items with a started draft, <m> over <k> items with no draft
draft trial: RED attempt time median <m> over <k> attempts of items with a started draft, <m> over <k> attempts of items with no draft
draft trial: RED attempts refused or failed <a> of <k> of items with a started draft, <a> of <k> of items with no draft
draft trial: items with a started draft that needed more after the join <n>; repair REDs after the join <r>
draft trial: tokens per item are each item's total line, which counts its draft attempts
draft trial: not measured: locked cases failing at the join (orq runs no suite there; the GREEN sessions for the lock after the join stand for it), and escapes (no row links a fix item to the item it fixes; count by hand the fix items whose Fixes release: shipped a drafted item)
```
- Started drafts by join outcome: the items of `S` by their draft line's `<outcome>`; `open` and `no join facts` are counted together.
- Join time: over the items of `S` with a known join time.
- Critical path: over the items of `S`, then of `U`, with a known critical path.
- RED attempt time: over the RED attempts with an attempt time (item 019: an `interrupted` or open attempt has none) of the items of `S`, then of `U`.
- RED refused or failed: the RED attempts with an end row whose result is `refused` or `failed`, out of the RED attempts with an end row (any result), of `S`, then of `U`.
- `<n>`: the items of `S` that needed more after the join; `<r>`: the sum of repair REDs after the join over `S`.

### Docs (mechanical, in the GREEN commit)

- `README.md`, the queue example's comment block (lines 49 to 63 at 993f66c):
  - the sessions bullet drops "(that line comes with item 051)" and reads "10 or more", so it reads: `# - Set [limits] sessions = 2 (with 1, every draft ends not_started). A draft starts only when` / `#   no other item of the queue holds a session at that moment. Keep "--draft" in flags until` / `#   \`orq report\` prints \`draft trial: items with a started draft\` 10 or more; items whose` / `#   draft did not start do not count.`
  - a new bullet before the "Reverting is two steps" bullet, wrapped at the block's width:
    - `# - Revert (the two steps below) when any of these holds; each reads \`orq report\`:`
    - `#   - rule 1: for any of the first 3 items, in the report's order, whose \`draft:\` line says \`laid\`, \`skipped\` or \`apply_failed\` and has a known \`critical path\`, that critical path is longer than the no-draft median on the \`draft trial: critical path median\` line, the second time there (the one right before \`over <k> items with no draft\`; when it is \`unknown\`, rule 1 cannot be read from the report) (it already includes the join time, so this is the join costing more than the time it removed);`
    - `#   - rule 2: more than 3 of 10 items needed more after the join (\`draft trial: items with a started draft that needed more after the join\`);`
    - `#   - rule 3: more than 2 wrong-test redos in 10 (\`repair REDs after the join\` on that line counts orq's; a redo run by hand shows only in the item's Shipcraft lines);`
    - `#   - rule 4: an escape traces back to a draft reading the lock forced the GREEN to keep (counted by hand).`
  - a new bullet after it, wrapped the same way:
    - `# - Stop the trial (drop "--draft"; keep green_start) when a started draft's \`draft:\` line is`
    - `#   \`skipped (the draft session could not be waited for: …)\`, or \`skipped (the draft session ended: exit …)\``
    - `#   and the kept draft folder shows a setup failure (a login or an env var, codex or claude missing or too old for a flag orq passes, an MCP it needs). Also check any \`laid\` line with \`laid 0, conflicts 0\`: the draft laid no path. Fix it, add "--draft" again and count the 10 by hand from the next started draft.`
- `docs/agents/README.md`, the trial's measures and revert rules (lines 63 to 70 at 993f66c):
  - "Which items count" becomes: "the items `orq report` counts in `draft trial: items with a started draft` (every join outcome but `not_started`); `draft trial: started drafts by join outcome` shows how many joined. Items whose draft did not start are counted apart." The sentence on join minutes stays.
  - "Measures" ends with: "`orq report` prints all but locked cases failing at the join and escapes (its `draft trial: not measured:` line): each drafted item's `draft:` line and the `draft trial:` lines (item 051)."
  - revert rule 1 becomes: "for any of the first 3 items, in the report's order, whose `draft:` line says `laid`, `skipped` or `apply_failed` and has a known `critical path`, that critical path is longer than the no-draft median on the `draft trial: critical path median` line: the time written right before `over <k> items with no draft`, its second time (in `draft trial: critical path median 16m 00s over 2 items with a started draft, 11m 30s over 2 items with no draft` it is `11m 30s`, not `16m 00s`); when that time is `unknown`, rule 1 cannot be read from the report. The item's critical path already includes its join time, so this is the join costing more than the time it removed."
  - revert rule 2 adds: "(`orq report`'s `draft trial:` count of items that needed more after the join)".
  - revert rule 3 adds: "(`repair REDs after the join` on `orq report`'s `draft trial:` line; a redo run by hand writes no row, so also read the drafted items' Shipcraft redos and take the larger count)".
  - a new bullet after the revert rules: the stop rule, as in `README.md`.
- `docs/specs/spec-04-cli.md`, the `orq report` line: adds "and, for a journal with a draft attempt, each drafted item's `draft:` line and the `draft trial:` lines (item 051)"; the `orq report --json` line adds "; an item's `phases` may hold a `draft` entry (item 051)".

### Limits and open points for later items (not tested here)

The report:
- With no join facts (a draft open after a killed orq, or one closed by resume as `interrupted`), the line says `open` or `no join facts`, and the join time is unknown. The draft's start row is written before its worktree and session exist (`pr/journaled.rs`), so an open draft may have stopped before its session started; it still counts as started.
- A draft end row whose `join` this orq cannot read (an unknown outcome, from a newer orq) is a skipped line (`orq-adapter-journal`'s `parse_join`), so that draft reads `open`; only the header's `skipped lines` shows it.
- The trial lines count every draft attempt in the journal. After a stop or a revert and a restart, count the 10 and the first 3 by hand from the restart. "The first 3" are in the report's order, each item's first journal row: an item first run before the trial and drafted on a rerun comes early.
- Locked cases failing at the join are not counted (item 050 Choice 9). Escapes are not counted.
- The JSON has no draft summary and no `join` key. From it a reader computes times, results and tokens of the attempts with phase `draft`; the join's outcome and counts are in the text and the journal only. No case checks the JSON of a draft attempt.
- The critical path ends at the first GREEN `ok` end row. A GREEN closed by hand, or a lock closed in a fix, has no such row; that item's critical path is unknown.
- The critical path starts at the item's earliest RED start row, also when that RED ran in an earlier run than the item's draft.
- The sequential median reads every item in the journal with no draft attempt, including items from before 0.2's pilot.
- A draft's attempt time overlaps the RED's (item 050 choice 8), and the item's `total:` line adds both.
- No case joins Shipcraft lines (`with_delivery`) with a draft journal. The draft line is in the item's block, so it comes before that item's Shipcraft lines; the trial lines come after the last item's.

The trial:
- After this item merges: one mechanical commit sets `green_start = "beside-red"`, runs `shipcraft init` and commits what it rewrites, while no lock is open. Before it, `shipcraft --version` is 2.98.0 or later; after `shipcraft init`, `shipcraft status` prints `green start: beside the RED` and `AGENTS.md block: current`, or the commit is not made. orq's `draft_refusal` reads only `green_start`, never Shipcraft's version (item 049, not this item). Then Victor edits his queue file by hand (`sessions = 2`, `--draft`). Item 050's Limits list the hand check before the first trial item, and reading the first item's `draft` rows and its `draft:` line before the second.
- No live check is needed: the change is a pure function of the journal's rows, tested on crafted journals. Item 050's hand check covers the rows a real run writes.

## Frozen interface

No new public name, and no changed signature. The tests call these, as they are on `main`:

```rust
impl Numbers {
    pub fn of(read: &JournalRead, item: Option<&str>) -> Numbers;
    pub fn items(&self) -> &[ItemNumbers];
}
impl fmt::Display for Numbers { /* the text under Behavior, no newline at the end */ }
impl ItemNumbers {
    pub fn item(&self) -> &str;
    /// In the order red, green, fix, draft; each only when the item has one.
    pub fn phases(&self) -> &[(Phase, Sums)];
}
// Builders the tests use (items 012, 037, 050):
pub struct Role { pub agent: String, pub model: Option<String>, pub effort: Option<String> }
AttemptKey::new(item: &str, phase: Phase, attempt: u32) -> AttemptKey;
AttemptStart::new(key: AttemptKey, role: &Role, at: Timestamp, pack: &str) -> AttemptStart;
AttemptStart::with_lock(self, lock: &str) -> AttemptStart;
AttemptStart::with_repair(self, stash: Option<Sha>) -> AttemptStart;
AttemptEnd::new(key: AttemptKey, at: Timestamp, result: AttemptResult) -> AttemptEnd;
AttemptEnd::with_join(self, join: DraftJoin) -> AttemptEnd;
DraftJoin::new(outcome: JoinOutcome) -> DraftJoin;
DraftJoin::with_counts(self, laid: u32, conflicts: u32, left_out: u32) -> DraftJoin;
DraftJoin::with_reason(self, reason: &str) -> DraftJoin;
JournalRead::new(path: &str, rows: Vec<JournalRow>, skipped: Vec<u64>) -> JournalRead;
Timestamp::from_unix_millis(millis: u64) -> Timestamp;
```

The GREEN adds only private or `pub(crate)` items.

## Acceptance criteria (countable)

### The report (`crates/orq-core/tests/numbers_draft.rs`)

The preamble, exactly (one `#[test]` per criterion):
```rust
use AttemptResult::{Failed, Interrupted, Ok as EndOk, Refused, WrongTest};
use JoinOutcome::*;
use JournalRow::{End as E, Start as S};
use Phase::*;
use orq_core::*;

fn m(x: u64) -> Timestamp {
    Timestamp::from_unix_millis(1_796_000_000_000 + x * 60_000)
}
fn ms(x: u64) -> Timestamp {
    Timestamp::from_unix_millis(1_796_000_000_000 + x * 1000)
}
fn role(phase: Phase) -> Role {
    Role {
        agent: if phase == Red { "codex" } else { "claude" }.into(),
        model: None,
        effort: None,
    }
}
fn s(item: &str, phase: Phase, n: u32, x: u64) -> AttemptStart {
    AttemptStart::new(AttemptKey::new(item, phase, n), &role(phase), m(x), "none")
}
fn e(item: &str, phase: Phase, n: u32, x: u64, result: AttemptResult) -> AttemptEnd {
    AttemptEnd::new(AttemptKey::new(item, phase, n), m(x), result)
}
fn lines(text: &str, prefix: &str) -> Vec<String> {
    text.lines()
        .filter(|l| l.starts_with(prefix))
        .map(str::to_owned)
        .collect()
}
```
Rows are `S(s(…))` and `E(e(…))`, whose `x` is in minutes; results are written by name below (`ok` is `EndOk`). A time written `ms(x)` (criterion 10 only) is in seconds: its rows are `S(AttemptStart::new(AttemptKey::new(item, phase, n), &role(phase), ms(x), "none"))` and `E(AttemptEnd::new(AttemptKey::new(item, phase, n), ms(x), result))`. The RED may drop a `use` name no case needs, since an unused import fails clippy. Rows are read with `JournalRead::new("/j", rows, vec![])`. "`text(rows, f)`" below is `Numbers::of(&JournalRead::new("/j", rows, vec![]), f).to_string()`. The journal `J` holds, in this file order:
- item `a` (laid): `draft 1` start `m(0)`; `red 1` start `m(1)`; `red 1` end `ok` `m(9)`; `draft 1` end `ok` `m(10)` `.with_join(DraftJoin::new(Laid).with_counts(2, 1, 3))`; `green 1` start `m(10)` `.with_lock("L1")`; `green 1` end `ok` `m(14)`;
- item `b` (skipped, one repair): `draft 1` start `m(0)`; `red 1` start `m(1)`; `red 1` end `ok` `m(6)`; `draft 1` end `failed` `m(9)` `.with_join(DraftJoin::new(Skipped).with_reason("the draft session ended: exit 1"))`; `green 1` start `m(9)` `.with_lock("L2")`; `green 1` end `wrong_test` `m(12)`; `red 2` start `m(12)` `.with_repair(None)`; `red 2` end `ok` `m(15)`; `green 2` start `m(15)` `.with_lock("L2")`; `green 2` end `ok` `m(20)`;
- item `c` (not started): `draft 1` start `m(0)`; `draft 1` end `failed` `m(0)` `.with_join(DraftJoin::new(NotStarted).with_reason("x already exists"))`; `red 1` start `m(1)`, end `ok` `m(6)`; `green 1` start `m(6)`, end `ok` `m(10)`;
- item `d` (no draft): `red 1` start `m(0)`, end `ok` `m(7)`; `green 1` start `m(7)`, end `ok` `m(11)`;
- item `e` (no draft): `red 1` start `m(0)`, end `refused` `m(2)`; `red 2` start `m(3)`, end `ok` `m(9)`; `green 1` start `m(9)`, end `ok` `m(12)`.

The nine trial lines of `J` (`T1` to `T9`), used by criterion 2:
- `T1` `draft trial: items with a started draft 2, whose draft did not start 1, with no draft 2`
- `T2` `draft trial: started drafts by join outcome: laid 1, skipped 1, apply_failed 0, stopped 0, open or no join facts 0`
- `T3` `draft trial: join time median 2m 00s over 2 items`
- `T4` `draft trial: critical path median 16m 00s over 2 items with a started draft, 11m 30s over 2 items with no draft`
- `T5` `draft trial: RED attempt time median 5m 00s over 3 attempts of items with a started draft, 6m 00s over 3 attempts of items with no draft`
- `T6` `draft trial: RED attempts refused or failed 0 of 3 of items with a started draft, 1 of 3 of items with no draft`
- `T7` `draft trial: items with a started draft that needed more after the join 1; repair REDs after the join 1`
- `T8` `draft trial: tokens per item are each item's total line, which counts its draft attempts`
- `T9` `draft trial: not measured: locked cases failing at the join (orq runs no suite there; the GREEN sessions for the lock after the join stand for it), and escapes (no row links a fix item to the item it fixes; count by hand the fix items whose Fixes release: shipped a drafted item)`

1. The draft lines. `text(J, None)`:
   - `lines(_, "  draft:")` is exactly, in this order:
     - `  draft: laid; join time 1m 00s; laid 2, conflicts 1, left out 3; GREEN sessions for the lock after the join 1; first GREEN after the join ok; repair REDs after the join 0; critical path 13m 00s`
     - `  draft: skipped (the draft session ended: exit 1); join time 3m 00s; laid 0, conflicts 0, left out 0; GREEN sessions for the lock after the join 2; first GREEN after the join wrong_test; repair REDs after the join 1; critical path 19m 00s`
     - `  draft: not_started (x already exists)`
   - Each is the line right after its item's `  human minutes: not measured` line, and the line after it starts with `item ` or `draft trial:`. Items `d` and `e` have none: the line after their `  human minutes: not measured` line starts with `item ` or `draft trial:`.
   - `lines(_, "  phase draft: attempts 1 (")` has 3 lines; `lines(_, "  phase draft:")` has 3 lines. Item `a`'s block has a line that starts with `  draft 1: claude; ok; attempt time 10m 00s;`.
   - In `Numbers::of(&J, None).items()`, item `a`'s `phases()` phases are `[Red, Green, Draft]`, item `d`'s `[Red, Green]`.
   - The header's second line is `orq report: items 5, attempts 16, skipped lines none`.
2. The trial lines. `text(J, None)`:
   - `lines(_, "draft trial:")` is exactly `T1` to `T9`, in this order.
   - They are consecutive, `T9` is followed by the first line that starts with `not measured:`, and `T1` comes right after the last item's (`e`'s) `  human minutes: not measured` line.
   - The text has exactly 8 lines that start with `not measured:`, as without drafts.
3. No draft, and the filter.
   - `J` without its rows of phase `draft`: no line starts with `  draft:`, `  phase draft:` or `draft trial:`, and in its `Numbers::of(_, None).items()`, item `a`'s `phases()` phases are `[Red, Green]`.
   - `text(J, Some("d"))`: no line starts with `  draft:`, `  phase draft:` or `draft trial:`.
   - `text(J, Some("c"))`: `lines(_, "  draft:")` is `["  draft: not_started (x already exists)"]`; `lines(_, "draft trial:")` has 9 lines, and among them are exactly:
     - `draft trial: items with a started draft 0, whose draft did not start 1, with no draft 0`
     - `draft trial: started drafts by join outcome: laid 0, skipped 0, apply_failed 0, stopped 0, open or no join facts 0`
     - `draft trial: join time median unknown over 0 items`
     - `draft trial: critical path median unknown over 0 items with a started draft, unknown over 0 items with no draft`
     - `draft trial: RED attempt time median unknown over 0 attempts of items with a started draft, unknown over 0 attempts of items with no draft`
     - `draft trial: RED attempts refused or failed 0 of 0 of items with a started draft, 0 of 0 of items with no draft`
     - `draft trial: items with a started draft that needed more after the join 0; repair REDs after the join 0`
4. A GREEN that left the lock open. `J` with an item `g` appended: `draft 1` start `m(0)`; `red 1` start `m(1)`; `red 1` end `ok` `m(5)`; `draft 1` end `ok` `m(6)` `.with_join(DraftJoin::new(Laid).with_counts(1, 0, 1))`; `green 1` start `m(6)` `.with_lock("L3")`; `green 1` end `refused` `m(9)`. In its text:
   - item `g`'s line is `  draft: laid; join time 1m 00s; laid 1, conflicts 0, left out 1; GREEN sessions for the lock after the join 1; first GREEN after the join refused; repair REDs after the join 0; critical path unknown`;
   - the trial lines include `draft trial: items with a started draft 3, whose draft did not start 1, with no draft 2`, `draft trial: started drafts by join outcome: laid 2, skipped 1, apply_failed 0, stopped 0, open or no join facts 0`, `draft trial: join time median 1m 00s over 3 items`, `draft trial: critical path median 16m 00s over 2 items with a started draft, 11m 30s over 2 items with no draft` and `draft trial: items with a started draft that needed more after the join 2; repair REDs after the join 1`.
5. Open and no join facts. Each subcase is its own journal, alone:
   - item `f`, only `draft 1` start `m(0)`, `red 1` start `m(1)` and `red 1` end `ok` `m(4)` (a killed orq): its line is `  draft: open; join time unknown; laid 0, conflicts 0, left out 0; GREEN sessions for the lock after the join 0; first GREEN after the join none; repair REDs after the join 0; critical path unknown`, and the trial says `draft trial: items with a started draft 1, whose draft did not start 0, with no draft 0` and `draft trial: started drafts by join outcome: laid 0, skipped 0, apply_failed 0, stopped 0, open or no join facts 1`;
   - the same with `draft 1` end `interrupted` `m(5)` appended, with no join (resume's close): its line is `  draft: no join facts; join time unknown; laid 0, conflicts 0, left out 0; GREEN sessions for the lock after the join 0; first GREEN after the join none; repair REDs after the join 0; critical path unknown`, and the trial's outcome line is the same as above;
   - item `f` with a skipped join while its RED is still open, and an open GREEN: `draft 1` start `m(0)`; `red 1` start `m(1)`; `draft 1` end `failed` `m(3)` `.with_join(DraftJoin::new(Skipped).with_reason("the draft session ended: exit 1"))`; `green 1` start `m(3)` `.with_lock("L7")`. Its line is `  draft: skipped (the draft session ended: exit 1); join time unknown; laid 0, conflicts 0, left out 0; GREEN sessions for the lock after the join 1; first GREEN after the join open; repair REDs after the join 0; critical path unknown`, and the trial says `draft trial: join time median unknown over 0 items` and `draft trial: items with a started draft that needed more after the join 0; repair REDs after the join 0`.
6. A failed apply and a stop. `J` with two items appended:
   - item `i`: `draft 1` start `m(0)`; `red 1` start `m(1)`; `red 1` end `ok` `m(5)`; `draft 1` end `failed` `m(7)` `.with_join(DraftJoin::new(ApplyFailed).with_reason("git apply failed"))`;
   - item `k`: `draft 1` start `m(0)`; `red 1` start `m(1)`; `red 1` end `ok` `m(4)`; `draft 1` end `interrupted` `m(5)` `.with_join(DraftJoin::new(Stopped).with_reason("the run stopped before the join"))`.
   In its text:
   - item `i`'s line is `  draft: apply_failed (git apply failed); join time 2m 00s; laid 0, conflicts 0, left out 0; GREEN sessions for the lock after the join 0; first GREEN after the join none; repair REDs after the join 0; critical path unknown`;
   - item `k`'s line is `  draft: stopped (the run stopped before the join); join time unknown; laid 0, conflicts 0, left out 0; GREEN sessions for the lock after the join 0; first GREEN after the join none; repair REDs after the join 0; critical path unknown`;
   - the trial lines include `draft trial: items with a started draft 4, whose draft did not start 1, with no draft 2`, `draft trial: started drafts by join outcome: laid 1, skipped 1, apply_failed 1, stopped 1, open or no join facts 0`, `draft trial: join time median 2m 00s over 3 items`, `draft trial: critical path median 16m 00s over 2 items with a started draft, 11m 30s over 2 items with no draft`, `draft trial: RED attempt time median 4m 00s over 5 attempts of items with a started draft, 6m 00s over 3 attempts of items with no draft` and `draft trial: items with a started draft that needed more after the join 1; repair REDs after the join 1`.
7. A rerun: the item's draft is its first started one. One journal, item `h` alone, in this order: `draft 1` start `m(0)`; `draft 1` end `failed` `m(0)` `.with_join(DraftJoin::new(NotStarted).with_reason("/w/main.orq/draft-h already exists"))`; `red 1` start `m(1)`; `red 1` end `interrupted` `m(3)`; `draft 2` start `m(10)`; `red 2` start `m(11)`; `red 2` end `ok` `m(15)`; `draft 2` end `ok` `m(16)` `.with_join(DraftJoin::new(Laid).with_counts(1, 0, 0))`; `green 1` start `m(16)` `.with_lock("L4")`; `green 1` end `ok` `m(20)`; `draft 3` start `m(21)`; `draft 3` end `interrupted` `m(22)` `.with_join(DraftJoin::new(Stopped).with_reason("the run stopped before the join"))`. Draft 2 is the first started draft; draft 3 is the last draft attempt and the last started one. In its text:
   - `lines(_, "  draft:")` is exactly `["  draft: laid; join time 1m 00s; laid 1, conflicts 0, left out 0; GREEN sessions for the lock after the join 1; first GREEN after the join ok; repair REDs after the join 0; critical path 19m 00s"]`;
   - a line starts with `  phase draft: attempts 3 (ok 1, failed 1, interrupted 1); attempt time 6m 00s for 2 of 3 attempts;` (an `interrupted` attempt has no attempt time, item 019);
   - the trial lines include `draft trial: items with a started draft 1, whose draft did not start 0, with no draft 0`, `draft trial: started drafts by join outcome: laid 1, skipped 0, apply_failed 0, stopped 0, open or no join facts 0`, `draft trial: RED attempt time median 4m 00s over 1 attempts of items with a started draft, unknown over 0 attempts of items with no draft` and `draft trial: RED attempts refused or failed 0 of 2 of items with a started draft, 0 of 0 of items with no draft`.
8. Control characters. Strings here are Rust literals. `J` with item `c`'s `NotStarted` reason replaced by `"a\u{1b}[2Jb"`, and item `b`'s `Skipped` reason replaced by `"x\ty\u{7}z"`: item `c`'s line is `"  draft: not_started (a[2Jb)"`, and item `b`'s line starts with `"  draft: skipped (x\tyz); join time 3m 00s;"` (the tab kept, the bell dropped).
9. Before the join, and another lock. One journal, item `n` alone, in this order: `green 1` start `m(0)` `.with_lock("L5")`; `green 1` end `interrupted` `m(1)`; `red 1` start `m(1)` `.with_repair(None)`; `red 1` end `failed` `m(2)`; `draft 1` start `m(3)`; `red 2` start `m(3)`; `red 2` end `ok` `m(6)`; `draft 1` end `ok` `m(7)` `.with_join(DraftJoin::new(Laid).with_counts(1, 0, 0))`; `green 2` start `m(7)` `.with_lock("L5")`; `green 2` end `ok` `m(9)`; `green 3` start `m(9)` `.with_lock("L6")`; `green 3` end `ok` `m(10)`. In its text:
   - `lines(_, "  draft:")` is exactly `["  draft: laid; join time 1m 00s; laid 1, conflicts 0, left out 0; GREEN sessions for the lock after the join 1; first GREEN after the join ok; repair REDs after the join 0; critical path 8m 00s"]`;
   - the trial lines include `draft trial: RED attempt time median 2m 00s over 2 attempts of items with a started draft, unknown over 0 attempts of items with no draft`, `draft trial: RED attempts refused or failed 1 of 2 of items with a started draft, 0 of 0 of items with no draft` and `draft trial: items with a started draft that needed more after the join 0; repair REDs after the join 0`.
10. The even median floors. One journal, in this order, with `ms` times: item `f`: `draft 1` start `ms(0)` only; item `u`: `red 1` start `ms(0)`, end `ok` `ms(30)`; `green 1` start `ms(30)`, end `ok` `ms(61)`; item `v`: the same as `u` with `green 1` end `ok` `ms(62)`. The trial lines include `draft trial: critical path median unknown over 0 items with a started draft, 1m 01s over 2 items with no draft` (61.5 s rounds down, not up) and `draft trial: RED attempt time median unknown over 0 attempts of items with a started draft, 30s over 2 attempts of items with no draft`.

### Which case is which rule's boundary

- 1 and 2 are the measures on one crafted journal: every line, its place, the odd and even medians, a repair, a second GREEN for one lock, a refused RED of an undrafted item.
- 3: today's text with no draft attempt, the item filter both ways, and every empty median (`unknown over 0`).
- 4: the second part of "needed more" (a first GREEN not `ok`), and a critical path with no GREEN `ok` end.
- 5: an open draft and one closed with no join; a joined draft with no RED `ok` end has no join time; an open first GREEN after the join prints `open` and does not count as needing more.
- 6: which outcomes have a join time (`apply_failed` yes, `stopped` no), and a started draft with no GREEN after the join, which does not count as needing more.
- 7: the first started draft wins over an earlier `not_started` one and over a later started one (the last attempt, `stopped`); an `interrupted` RED has no attempt time but counts among the RED attempts with an end row.
- 8: reasons go through `shown`.
- 9: GREENs and a repair RED before the join are not counted; a GREEN after the join under another lock is not counted; a `failed` RED counts as refused or failed; a second even median.
- 10: an even median of seconds floors (choice 5).
- Not pinned: the attempt-order tie-break between two GREENs that start at the same time.

### Locked cases the change could affect

None changes, and none is expected to fail (fact 8):
- `crates/orq-core/tests/numbers.rs` (item 019): no `draft` row, so its texts, its `phases()` and `NOT_MEASURED` stay as they are.
- `crates/orq-core/tests/delivery.rs` and `crates/orq-cli/tests/report_shipcraft.rs` (item 041): no `draft` row; the Shipcraft lines keep their place after each item's block.
- `crates/orq-cli/tests/report.rs` (item 019): no `draft` row, so the text and the JSON keys are unchanged.
- `crates/orq-core/tests/draft_rows*.rs` and `crates/orq-adapter-journal/tests/journal_draft_rows.rs` (item 050): they never call `Numbers`.
- `crates/orq-adapter-item-files/tests/item_areas.rs` AC 10 loads this file; its `Area:` line parses.
- `orq-arch`'s blueprint test: no new crate and no new dependency.

## Expected size

10 new test cases (one `#[test]` each) in one new file, no changed case: 10 of the budget of 12. Budget per criterion: criteria 1 to 10, one case each; 2 spare for a split. At RED all 10 fail (a split-out control from criterion 3 may pass, Process). The RED may split a criterion's subcases into more cases within 12, keeping each subcase that holds today with one that fails; if it cannot cover a criterion within that, it stops before `shipcraft red` and reports.

Product lines (non-test code), predicted, per criterion:
- criteria 1 and 8: the phase order with `Draft`, the item's draft, its end, join time, critical path, the GREENs and repair REDs after the join, and the draft line, about 140 lines;
- criteria 2 and 3: the sets `S`, `N` and `U`, the median, and the nine trial lines in place, about 90 lines;
- criteria 4 to 7, 9 and 10: no new code past the definitions above; about 10 lines of edges (open, no join facts, no GREEN, an open GREEN, the first started draft, the lock and time filters, the floored median);
- docs: about 45 lines (`README.md`'s comment block with the revert and stop rules, `docs/agents/README.md`'s trial section, spec-04's two `orq report` lines).

About 240 product lines and 45 doc lines, about 285 in all. Item 050 shipped 1.01x its estimate and item 049a 1.31x (1.44x in `orq-core`, fact 9). At 1.44x this item is about 390 lines, well under the 1,000-line split rule, so it is not split. After the RED nothing moves.
