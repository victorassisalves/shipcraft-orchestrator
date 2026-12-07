# Item 019: `orq report` prints each item's attempts, fix rounds, attempt time, tokens and cost from the journal (0.1 Pilot)

Status: draft by Claude for the RED. Victor delegated the delivery of the 0.1 items (2026-12-06). So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the command is `orq report <project> [<item>] [--json]`. spec-04 says `orq report [--json]`; this item adds the project, as every other orq command takes it, and an optional item. The PR changes spec-04's Behavior line and its acceptance criterion (choice 1).
- choice 2: the report reads orq's attempt journal only, through a new read-only port. It never creates, locks or writes a file. It does not read Shipcraft's `runs.jsonl` and does not call `shipcraft report`. It prints the locks orq recorded, and its "not measured" lines point to `shipcraft report` for what orq does not see. ADR-003 says the orchestrator "displays" Shipcraft's delivery metrics and adds tokens, cost and human minutes; this item does only the second half, and a later item shows `shipcraft report`'s numbers beside it.
- choice 5: a fix round is one distinct (reason, judged head) among the item's `fix` start rows, over the item's whole history. This is not orq's cap count (item 016), and the item says how they differ. Extra RED or GREEN attempts are counted as attempts, never called redos.
- choice 7: cost is claude's `cost_usd` as recorded, which is claude's own estimate. A null cost is "unknown". orq keeps no price table and never estimates a price. A sum says how many attempts it covers, and a sum with nothing known is "unknown", never `$0.00`.
- choice 8: human minutes are not measured. The report says so, with the reason. This departs from the roadmap's bullet "Human minutes per item", from spec-04's criterion and from G1's "measured from the first pilot item": no recorded fact has a person on either end (facts 3 and 4). The PR tells Victor that G1 has no measure until 0.2's inbox, so the pilot items delivered before it will never have human minutes, and the roadmap idea "Numbers per item" stays open. ADR-001's and ADR-010's revisit conditions use human minutes, so they stay unmeasured too.
- choice 9: the report lists eight things it does not measure, in its own output, among them every session with no journal row (the review sessions `shipcraft pr` starts, rounds run by hand).
- choice 10: `serde_json` becomes a normal dependency of `orq-cli` (it is already a dev-dependency). `Cargo.lock` and `architecture/blueprint.toml` do not change (fact 10).
- choice 12: the usage line of `orq run` stays exactly as it is. `orq report` with wrong arguments prints its own usage line.
The file is `docs/items/item-019-report.md`, so the branch is `item/019-report`.

From the roadmap's idea "Numbers per item" (Goal G1, G2, G5: "Human minutes, rounds per phase, tokens and estimated cost per item, from the first pilot item"), the PRD's goals G1, G2 and G5, spec-02 (the attempt row), spec-04 ("`orq report [--json]`", "Every JSON output has a schema version", the exit codes and the three-line refusals), ADR-003 ("Delivery metrics come from `shipcraft report`. The orchestrator displays them and adds only what Shipcraft cannot see: tokens, cost and human minutes"), ADR-004 (layers), ADR-007 (attempts in a local journal), item 012 (the journal and its Limits: "`orq status` and `orq report` need to read the journal and the lock without writing: they add their own read-only ports"), item 015 (fix rows with `reason`, `head` and `fix_commit`, and its Limits), item 016 (one cap round per judged head) and item 018 (`pack` and `guides`). Items 001 to 018 are on main (4764947). This item branches from there.

Today the journal holds every session orq started: its phase, agent, model, times, result, tokens and cost. Nothing reads it back except the resume. To know what an item cost, a person reads JSON lines by hand. This item adds a read-only command. `orq report` reads the journal, groups the rows by item, and prints for each item its attempts, its phases, the fix rounds orq started and their reasons, the locks orq recorded, its attempt time, its tokens per agent and its known cost. It ends with the list of what it does not measure. With `--json` it prints the same numbers as one JSON document with a schema version.

## Discovery card

- Problem:
  - G1, G2 and G5 need numbers per item, from the first pilot item. The journal has the facts, but no command reads them.
  - The facts have traps: an interrupted attempt has zero tokens and a closing time from a later run, codex rows have no cost, codex's input counts its cache reads, and sessions orq did not start leave no row. A person who sums the rows by hand gets wrong numbers.
- Success signal:
  - `orq report <this checkout> 017` prints `TEXT_REAL_017` (fact 12): 3 attempts of orq's sessions, one review fix round orq started at `a199a10cdcee` whose fix session ended `refused`, 21m 36s of attempt time, `cost $8.39 for 2 of 3 attempts`, and tokens per agent. These are orq's sessions only: Shipcraft's review sessions and the rounds run by hand are listed as not measured.
  - `--json` gives the same numbers with `"schema": "orq-report"` and `"version": 1`.
  - The journal's bytes, its folder and the run lock are untouched, also while an `orq run` holds the lock.
- Out of this item:
  - human minutes (choice 8);
  - reading Shipcraft's `runs.jsonl` or calling `shipcraft report` (choice 2);
  - a price table or any cost estimate for codex (choice 7);
  - new journal rows (for the PR, CI, review, merge, the cap, or a person's action) and any change to `orq run`;
  - `orq status`, `orq pending` and `orq doctor` (spec-04);
  - a date filter, a summary across items, or a table layout.
- Process:
  - This item is delivered by `orq run <this checkout> 019 --worktree --pack`, the first dogfood run with a pack. As item 018's Limits ask, its PR records the real RED and GREEN packs' sizes and versions, the guide versions in the start rows, and each end row's `cache_read` beside item 017's (a note, not a gate). The RED session writes the three new test files, the two fixtures and the stubs. It may stop without committing: orq then runs `shipcraft red` and commits `test: RED for item 019` (item 006, steps 16 and 17). If the RED does commit, the commit holds the tests, the fixtures, the stubs and the lock together.
  - No new crate. `Cargo.lock` and `architecture/blueprint.toml` do not change.

## Measured for this item

Checked on 2026-12-06 on macOS (Darwin 27.2.0) with shipcraft 2.97.0 and rustc 1.99.1. The journal and Shipcraft's run log of this checkout were read, never written: the journal through a copy, the run log with `python3` and `shipcraft report`. Builds ran in scratch copies of 4764947's tracked files, with their own target folder, deleted afterwards. No real agent and no real `gh` ran. Times in the journal are UTC.

1. The real journal (`.git/orq/journal.jsonl`, 16 lines), parsed by `JournalFiles::open` at 4764947 from a copy: 16 rows, no skipped line. Items 014, 016, 017 and 018, 8 attempts, all closed:

   | item | attempts | results | attempt time | known cost | attempts with no cost | Shipcraft review sessions (not in the report) |
   |---|---|---|---|---|---|---|
   | 014 | green 1 (claude) | ok | 57s | $0.70 | 0 | 1: 52 s, 44,237 tokens |
   | 016 | red 1 (codex), green 1 (claude) | ok, ok | 5m 07s | $0.88 | 1 | 1: 124 s, 61,519 tokens |
   | 017 | red 1, green 1, fix 1 (review) | ok, ok, refused | 21m 36s | $8.39 | 1 | 3: 651 + 235 + 191 s (17m 57s), 317,947 tokens |
   | 018 | red 1, green 1 | ok, ok | 18m 47s | $5.82 | 1 | 1: 212 s, 116,297 tokens |

   The known cost of all four items is $15.79 (the f64 sum `15.7864708`), from the 5 claude attempts. The 3 codex attempts (model `gpt-6.1-sol`, effort `medium`) have `"cost_usd":null`. Every start row has `"pack":"none"`: item 018 itself ran before `--pack` existed. The review sessions (Shipcraft's run log, `layer` `review`, codex `gpt-6.1-sol`, seconds and tokens as recorded, rounded) are started by `shipcraft pr`, which orq runs, but no journal row has them. Items delivered without `orq run`, such as item 015 (PR #22), have no journal row at all.
2. Rounds the journal does not see. For item 017 the journal holds one fix attempt: review at `a199a10cdcee`, `refused`, 28 s, $0.63. `shipcraft report` shows PR #24 with "3 review round(s), 2 requested changes": it counts review runs, the final approval included. orq ran a fix session for the first change request only. The locks are `2f681901527c`, `607770c8f440` and `dd9d9491528a`, and `shipcraft report` prints `redos 0` for each. Shipcraft's run log has `red` rows on `item/017-worktree-per-item` at 23:19:07 and 23:29:52 that match no journal row. So the review rounds after orq's refused fix were run by hand, and only Shipcraft saw them.
3. No row after the last session. Item 018's last journal row is the GREEN's end at 00:54:06 (2026-12-07). Shipcraft's log then has `ci` passed at 00:54:42, `review` passed at 00:58:16, `pr` passed at 00:58:19 and `merge` at 00:59:35 (PR #25). Item 017: `pr` passed at 23:36:25 and `merge` at 23:36:39, 14 s later. orq writes no row for the PR stage (item 012 choice 8).
4. Who merges, and how long things waited. Shipcraft's `merge` rows have the keys `at`, `base`, `branch`, `code`, `commit`, `default_branch`, `layer`, `lock`, `locks`, `method`, `pr`, `reason`, `result` and `secs`: no actor. `gh pr view 24 --json mergedBy,mergedAt` names the owner's GitHub account (`is_bot` false) at 23:36:38Z, but an agent session that runs `shipcraft merge` uses that same account, and in this repository the orchestrating session runs the merges. So no recorded fact tells a person's merge from an agent's, and the time from "ready" to "merged" is not known to be a person's time. `shipcraft report`'s `waiting` per lock is the time from the last passed `ci` to `merge`: "waiting 3 min 33 s" for item 017's three locks (23:33:06 to 23:36:39) and "waiting 4 min 53 s" for item 018's `43aa84a642eb`. It includes the review session (191 s and 212 s), so it is not a person's time either.
5. `JournalFiles::open` on a common dir with no `orq` folder created `orq/journal.jsonl` (an empty file) and returned no row. It opens the file for append. So a read-only command cannot use it (item 012's Limits say the same).
6. Tokens are recorded as each agent reports them (`orq-adapter-agent`'s doc: "codex's input includes its cached input; claude's input excludes cache reads and writes"). Item 017's codex RED: `input` 1,732,101 and `cache_read` 1,653,376. Its claude GREEN: `input` 76 and `cache_read` 6,375,154. A sum of `input` across agents means nothing.
7. Interrupted attempts. `AttemptEnd::interrupted` keeps zero tokens and a null cost. The watcher writes it at the signal, but a resume writes it with its own clock, at the next run's start (`crates/orq-core/src/pr/journaled/resumable.rs` line 77, item 013 choice 3). So its end time minus its start time can include hours between two runs.
8. Cost. Claude's `cost_usd` is its result's `total_cost_usd` (`orq-adapter-agent`, line 806). Codex reports no cost, and no price exists anywhere in the repository. Claude computes its figure itself: its sample result (`docs/agents/samples/claude-green-result.json`) says `"costBasis":"list"`, so it is an estimate at list price, not a bill.
9. The usage asserts at 4764947:
   - exact line `orq: usage: orq run <project> <item> [--dry-run] | orq --version`: `crates/orq-cli/tests/run_red.rs` 227 (`run <P>`), `run_worktree.rs` 730 (`--worktrees`) and `run_pack.rs` 598 (`--packs`);
   - prefix `orq: usage:` with exit 2: `run_dry_run.rs` 226 (no argument, `run`, `run <P>`, `frobnicate`, `run <P> 002 --bogus`) and `short_flags.rs` 99 (`run <P> -h --dry-run`, `run <P> 002 -x --dry-run`, `run <P> - --dry-run`).
   - No test runs `orq report`, and no locked file names `report` as a subcommand.
10. Dependencies and JSON. `orq-cli` has `serde_json = "1"` under `[dev-dependencies]` only. With it added under `[dependencies]` (scratch copy), `cargo build -p orq-cli --offline` passed and `Cargo.lock` did not change: its `orq-cli` entry already lists `serde_json`. The blueprint's `entry` layer has no `external` list (`crates/orq-arch/tests/blueprint.rs` checks only listed layers and ignores dev-dependencies). serde_json's objects come out with sorted keys (the journal's rows show it), and an f64 prints in its shortest form: the real sum prints `15.7864708`, `0.1 + 0.2` prints `0.30000000000000004`, and `format!("{:.2}", …)` prints `15.79`.
11. The edge fixture of the criteria (`E`, below), written as 17 lines and parsed by `JournalFiles::open` at 4764947 from a copy: 14 rows, skipped `[4, 9]`, line 17 (red 2's end again, with other values: `failed`, 10:07, tokens 9, cost 9.0) dropped without a notice, so red 2's end stays line 7's (`ok`, 10:06:00.000), the `guides` of line 8 read, and the file's bytes unchanged.
12. A Python model of the Behavior below, run on the 8 rows of items 014 and 017 (`REAL`, session ids replaced by zeros) with the item `017`, printed exactly `TEXT_REAL_017` (under Acceptance criteria). Over the whole real journal it printed `items 4, attempts 8` and the totals of fact 1. The same model printed `TEXT_E`, `BLOCKS_B`, the lines criterion 5 expects of `X`, and the `<sums>` objects criterion 11 expects (item 902's, item 901's three phases and its total); it also gave the orders, locks and rounds criteria 2 and 3 expect of `O` and `RR`. The other JSON values of criterion 11 were written by hand from the fixture.
13. Names. `orq-core` at 4764947 exports `Report` (the state machine's enum), `Rounds`, `Item::report` and `Item::rounds`, so the new names avoid `Report` and `Rounds`. `grep -w` over `crates/*/src` and `crates/*/tests` at 4764947 finds none of `Numbers`, `ItemNumbers`, `AttemptNumbers`, `Sums`, `FixRound`, `JournalReader`, `NOT_MEASURED`, `duration_text` and `journal_numbers`. So no glob import of `orq_core` clashes with them.
14. Git dirs. `GitCli::common_dir` runs `git rev-parse --path-format=absolute --git-common-dir` with the ceiling at the project's parent. In a linked worktree it gives the main checkout's `.git` (item 017 fact 2). A subfolder of a checkout is refused by the ceiling (item 012's Limits). A failure is `Failed { what: "git rev-parse", detail: "<project> is not the top folder of a git checkout: <git's stderr>" }` (`crates/orq-adapter-git/src/lib.rs` 403-416). So `orq report <worktree>` reads the repository's one journal.
15. This file, saved as `docs/items/item-019-report.md` in a scratch copy of 4764947 and loaded through `ItemFiles::load("019")`, gave id `019`, lane `Behavior`, the path `docs/items/item-019-report.md`, and a frozen interface of 129 lines that starts with the Frozen interface section's ```` ```rust ```` fence. So the branch is `item/019-report`.
16. Round counts. orq's cap count (`crates/orq-core/src/pr/journaled/resumable/fixes.rs`, `replay`) keeps only the item's `fix` start rows after its last `green` start row, and counts only the newest row of each judged head, whatever its reason (item 016 choice 1). orq's progress prints a role through `Role`'s `Display`, `codex (gpt-6.1-sol, effort medium)` (`crates/orq-core/src/lib.rs` 241-251), and its skipped-line notice drops control characters but tab from the path (`crates/orq-core/src/pr/journaled.rs` 162-166). `orq run` refuses a journal it cannot open with `orq refused: the attempt journal cannot be opened`.

## Choices

1. The command: `orq report <project> [<item>] [--json]`.
   - `<project>` is a checkout of the repository, as for `orq run`. The journal is one per repository (item 012), so the main checkout and any worktree give the same report (fact 14).
   - `<item>` is matched against the journal's `item` text exactly (`017`, not `17`). No item file is read: an item whose file is gone still reports.
   - `--json` may come anywhere after `report`, as `--dry-run` after `run`. It may be given twice. Any other argument that starts with `-` is a usage error. One or two positional arguments; any other count is a usage error.
   - Reasons: every orq command takes the project; 0.1 has no list of projects. spec-04's `orq report [--json]` predates that. The PR changes spec-04's Behavior line to `orq report <project> [<item>] [--json]: attempts, the fix rounds orq started, attempt time, tokens and known cost per item, from the journal (item 019); Shipcraft's delivery numbers beside them come in a later item`. It changes spec-04's criterion to "`orq report --json` gives the fix rounds orq started per item, and `human_minutes: null` with the reason (item 019); human minutes stay open (roadmap)".
2. Read only, and orq's journal only.
   - A new port `JournalReader` with one method, implemented by `JournalFiles`. It opens the file for reading only. A missing file (or a missing `orq` folder) is `Ok(None)`. It parses exactly as `Journal::open` does: the same rows, the same skipped lines, duplicates dropped, the same newer-orq error. It takes no lock and writes nothing (fact 5).
   - It works while an `orq run` holds the run lock and appends. A torn last line is a skipped line, as for `open`.
   - It takes no run-lock probe either. Even a brief `try_lock` would make an `orq run` that starts at that instant refuse as if another run held the lock. So an open attempt is not told apart as running or crashed.
   - Shipcraft's `runs.jsonl` is not read. It is Shipcraft's local log, keyed by branch, lock and PR, not by item, and its format is not an interface; `shipcraft report --json` is. Joining the two needs the item's PR, which the journal does not hold. The report prints the locks orq recorded, so a person finds the item in `shipcraft report`. A later item may join them.
3. What an item is: every row with that `item` text, across runs, resumes, worktrees and start-overs. A start-over is not split out: its rows simply follow. Items come in the order of their first row in the file, never sorted.
4. Each number's definition (Behavior, "Definitions"). The rules that matter:
   - An attempt is one key (item, phase, attempt number). Its start row and end row are matched by key. Attempts come in the order of their first row in the file, never by time or by key (item 012's Limits).
   - A row whose kind and key were already seen is ignored, whatever its values, as the adapter does (item 012 choice 16). The first row wins.
   - Open: no end row. It may be a run in progress, or a crash no resume closed yet. It has no time, tokens or cost, and it is counted apart.
   - Attempt time: the end row's time minus the start row's, only when both exist, the end is not before the start (the wall clock can step back), and the result is not `interrupted` (fact 7). Otherwise the time is unknown. It is not the session's span alone: the RED's end row is written after `shipcraft red` and the RED commit with its hook (`crates/orq-core/src/lib.rs`, GREEN step 4), and the GREEN's after orq's fact checks.
   - An `interrupted` attempt's tokens are "not reported" (fact 7): orq wrote zeros it never read.
   - An end row with no start row (a torn start row, item 013's Limits) is an attempt with no role. Its tokens are summed under no agent (`null` in the JSON, `unknown` in the text).
   - Skipped lines are listed by number, as `orq run` does.
5. Fix rounds. A fix round is a distinct (reason, judged head) among the item's `fix` start rows, in the order of its first attempt, over the item's whole history. For each round: its fix attempts, its last attempt's result (or open) and that attempt's fix commit.
   - This is not orq's cap count (fact 16: one round per judged head with the newest row's reason, and only the rows after the item's last GREEN start). So a CI and a review return at one head are two fix rounds here and one for the cap, and fix rounds before a start-over are kept. The report counts the returns orq acted on, with "the reason of each return" (roadmap): the reason (`ci` or `review`) and the judged head.
   - These are not G2's review rounds, which come from `shipcraft report` (fact 2). So the labels say "fix round" and "orq fix rounds", and the JSON keys are `ci_fix_rounds` and `review_fix_rounds`.
   - Why orq refused or failed an attempt is not in the journal. `refused` on a fix attempt means the session exited 0 within its time and orq then refused what it left (item 015). The failure's description, the review's text and the Next line orq printed are not recorded.
   - RED and GREEN attempts are counted per phase. They are not "redos": a `shipcraft red --redo` writes no row, and `wrong_test` is never written (item 012 choice 9). `shipcraft report` counts redos per lock.
6. Tokens are summed per agent, never across agents (fact 6). The agents come in the order of their first attempt that has tokens. Zero cannot be told from "not reported" (item 012's Limits), except for `interrupted`.
7. Cost.
   - An attempt's cost is its end row's `cost_usd`, or unknown when it is null.
   - A sum is the f64 sum of the known costs, in attempt order, and it always says how many closed attempts it covers: `cost $8.39 for 2 of 3 attempts`. With no known cost the sum is unknown: `cost unknown for 0 of 2 attempts` in the text and `null` in the JSON, never a zero that reads as measured. The same holds for attempt time.
   - No price table. Prices change, the codex model's name (`gpt-6.1-sol`) has no public list price in the repository, and a codex run on a subscription has no per-token price at all. A hard-coded table would go stale with no test to catch it. A later item may add prices from a file the person keeps, labelled as such. Claude's `cost_usd` is claude's own estimate at list price (fact 8), and a "not measured" line says so.
8. Human minutes: not measured, with the reason in the output.
   - The journal records sessions only. No row has a person on either end: not the merge, not a round run by hand, not the time between two runs (facts 2 and 3).
   - Shipcraft's log has the merge time, but here the merge is run by an agent session (fact 4). The time from `pr` passed to `merge` (14 s for item 017, 76 s for item 018) and Shipcraft's `waiting` are not a person's time.
   - The time between a refusal and the next run mixes a person's work, an agent's work and idle time. Calling it human minutes would be a guess.
   - So each item says `human minutes: not measured`, the JSON has `"human_minutes": null`, and the first "not measured" line gives the reason. The first fact with a person on one end is 0.2's inbox (`orq answer`). The item that adds it can fill this number under JSON version 1.
9. What the report does not measure is part of the report. Eight fixed lines (`NOT_MEASURED`), printed after the items in the text and as `not_measured` in the JSON. They name every session with no journal row, so a total never reads as the item's whole time, tokens or cost. A reader never has to guess why a number is missing.
10. Where the code lives (ADR-004).
    - `orq-core` gets the pure aggregation over `JournalRead` (`Numbers`), its text (`Display`) and its skipped-line notices, the port and `journal_numbers`, which reads the dirs and the journal and refuses. No JSON in the core, and no new dependency.
    - `orq-adapter-journal` implements `JournalReader`, sharing `open`'s parser.
    - `orq-cli` parses the arguments and writes the JSON from the core's getters with `serde_json`, in one function `fn report_json(numbers: &Numbers) -> serde_json::Value`. `orq-cli` already uses `serde_json` in its tests; the entry layer may use external crates (fact 10). The adapter crates serialize the same way.
11. Exit codes and refusals follow spec-04: 0 with the report, 1 with three lines, 2 with the usage line. An empty journal with no `<item>` is not a refusal: it prints `items 0`. A missing journal is a refusal, because the command has nothing to read and the Next line says how to get one.
12. The usage line.
    - `USAGE` (`orq: usage: orq run <project> <item> [--dry-run] | orq --version`) stays as it is. It is printed, as today, for no argument, an unknown command and every `orq run` usage error. The exact asserts of fact 9 keep passing, and so do the prefix asserts (their arguments never reach `report`).
    - `orq report` with wrong arguments prints `orq: usage: orq report <project> [<item>] [--json]` and exits 2. It starts with `orq: usage:`, as spec-04 and the prefix asserts expect of any usage error.
    - Rejected: adding `orq report` to `USAGE`. Three locked cases compare the whole line (fact 9). The item that rewrites the usage line for `--worktree`, `--pack` and `report` does it with its own tests.
13. The skipped-line notices are built by the core (`Numbers::notices`) with `orq run`'s text and its cleaned path. `orq report` writes them to stderr in both modes; `orq run` sends the same line to stdout through progress. So `orq report`'s stdout is only the report, and `--json` stdout parses as one JSON value.
14. `pack` and `guides` (item 018) are in the JSON per attempt, as recorded, with the locks of the attempt's rows. The text leaves them out: they are versions, not numbers.
15. The text prints a role with `Role`'s `Display`, as `orq run` does (fact 16), so a role with only an effort never reads as a model.

## Behavior

### Definitions (`Numbers::of`, `orq-core`, pure)

`Numbers::of(read, item)` takes the rows of `read` in order. With `item` `Some(id)`, it keeps only the rows whose item is `id`. It ignores a row whose kind (start or end) and key it already took, whatever its values.

- Items: one `ItemNumbers` per item text, in the order of its first row.
- Attempts: one `AttemptNumbers` per key, in the order of the key's first row. For an attempt:
  - `start()` and `end()` are its start and end rows (`None` without one; `end()` `None` means open);
  - `wall_ms()` is `Some(end − start)` in milliseconds when both rows exist, the end is not before the start, and the end's result is not `Interrupted`; else `None`. Equal times give `Some(0)`;
  - `tokens()` is the end row's tokens when an end row exists and its result is not `Interrupted`; else `None`.
- `Sums` over a list of attempts:
  - `attempts()`: how many; `open()`: how many have no end row; `closed()`: `attempts() − open()`;
  - `count(r)`: how many ended with result `r`;
  - `timed()`: how many have `wall_ms()` `Some`; `wall_ms()`: the sum of those, `None` when `timed()` is 0;
  - `cost_known()`: how many have an end row with `cost_usd()` `Some`; `cost_usd()`: the f64 sum of those, from `0.0`, in attempt order, `None` when `cost_known()` is 0;
  - `tokens()`: one `(agent, Tokens)` per agent, for the attempts whose `tokens()` is `Some`. The agent is `Some(<the start row's agent>)`, or `None` without a start row. Agents come in the order of their first such attempt. Each of the five counts is summed (saturating).
- `phases()`: `(Phase::Red, sums)`, `(Phase::Green, sums)`, `(Phase::Fix, sums)`, in that order whatever the order of the attempts, each only when the item has an attempt of that phase.
- `rounds()`: the item's attempts whose start row has `fix()` `Some`, grouped by (reason, head), in the order of each group's first attempt. `attempts()` is the group's size, `last()` the result of its last attempt (in attempt order; `None` when open), `fix_commit()` that last attempt's fix commit. `ci_fix_rounds()` and `review_fix_rounds()` count the rounds of each reason.
- `locks()`: every `lock` value (`Some`) of the item's start and end rows, each once, in file order.
- `total()`: the `Sums` of all the item's attempts.
- `path()` and `skipped()` are `read`'s, whatever `item` is. `notices()` is one line per skipped line, in order: `orq: journal: skipped line <n> of <path>: not a row orq reads`, with control characters but tab dropped from the path.

`duration_text(ms)`: `s` = `ms / 1000` (rounded down). Under 60: `<s>s`. Under 3600: `<m>m <ss>s`. Else `<h>h <mm>m <ss>s`. `<ss>` and `<mm>` have two digits; `<s>`, `<m>` and `<h>` have no leading zero. So `0` is `0s`, `59999` is `59s`, `60000` is `1m 00s`, `3599999` is `59m 59s`, `3600000` is `1h 00m 00s`, `90061000` is `25h 01m 01s`. A sum adds milliseconds and rounds down once, so it may exceed the sum of the shown attempt times by up to one second per attempt (item 017: 9m 22s + 11m 45s + 28s on the lines, 21m 36s in the total).

### The text (`impl Display for Numbers`)

Lines joined by `\n`, with no newline at the end. Templates use `<…>` for values; everything else is literal. Every text taken from the journal (the path, the item, the role, the locks) is printed with its control characters dropped, except tab, as orq's other lines do; so one row cannot break the layout or send terminal codes. The JSON keeps them as recorded (serde_json escapes them).

```text
orq report: journal <path>
orq report: items <number of items>, attempts <number of attempts of those items>, skipped lines <skipped>
<the block of each item>
not measured: <NOT_MEASURED[0]>
…
not measured: <NOT_MEASURED[7]>
```

`<skipped>` is the line numbers joined by `, `, or `none`.

An item's block:

```text
item <id>: red attempts <r>, green attempts <g>, fix attempts <f>; orq fix rounds: ci <c>, review <v>
<one line per attempt, in attempt order>
<one phase line per entry of phases()>
<one line per fix round>
  locks orq recorded: <locks joined by ", ", or none>
  total: <sums of total()>
  human minutes: not measured
```

An attempt's line starts with two spaces, `<phase> <n>`, then ` (<reason> at <the head's first 12 characters>)` when the start row has `fix()`, then `: `, then:
- open: `<role>; open since <the start row's time>`;
- closed: `<role>; <result>; <time>; <cost>; <tokens>`, where
  - `<role>` is the start row's `Role` as its `Display` writes it (`codex (gpt-6.1-sol, effort medium)`, `claude`); with no start row it is `no start row`;
  - `<result>` is `AttemptResult::name`;
  - `<time>` is `attempt time <duration_text(wall_ms)>`, or `attempt time unknown`;
  - `<cost>` is `cost $<cost_usd with 2 decimals>`, or `cost unknown`;
  - `<tokens>` is `tokens input <i>, cache_read <cr>, cache_write <cw>, output <o>, reasoning <rs>`, or `tokens not reported`.

A phase line is `  phase <phase>: <sums>`. A fix round's line is `  <reason> fix round at <the head's first 12 characters>: fix attempts <n>, last fix <result, or open>`, then `, fix commit <its first 12 characters>` when there is one.

`<sums>` is:

```text
attempts <attempts> (<counts>); <time sum> for <timed> of <closed> attempts; <cost sum> for <cost_known> of <closed> attempts; tokens <tokens>
```

- `<counts>`: `<name> <n>` for each result with a count above 0, in the order `ok`, `wrong_test`, `refused`, `failed`, `interrupted`, then `open <n>` when `open()` is above 0; joined by `, `.
- `<time sum>`: `attempt time <duration_text(wall_ms)>`, or `attempt time unknown` when `timed()` is 0.
- `<cost sum>`: `cost $<cost_usd with 2 decimals>`, or `cost unknown` when `cost_known()` is 0.
- `<tokens>`: for each agent, `<agent, or unknown> input <i>, cache_read <cr>, cache_write <cw>, output <o>, reasoning <rs>`, joined by `; `; or `none reported`.
- Plurals do not change: `1 of 1 attempts`.
- Two decimals is Rust's `{:.2}`.

`NOT_MEASURED`, in this order:

1. `human minutes: the journal records no person's action; the merge, a round run by hand and the time between runs have no row`
2. `sessions with no row: the review sessions shipcraft pr starts (orq runs shipcraft pr but writes no row for it), CI, and a RED, GREEN or fix run by hand, so their time, tokens and cost are in none of these sums`
3. `items delivered without orq run: they have no row and are not listed`
4. `rounds outside orq: a CI or review return handled by hand, and a shipcraft red run by hand (a new lock or --redo), write no row; shipcraft report counts review rounds per PR and redos per lock`
5. `a round that reached its cap: orq starts no session for it and writes no row`
6. `cost of attempts with no cost_usd: codex reports none, and orq keeps no price table; claude's cost_usd is claude's own estimate at list price, not a bill`
7. `tokens across agents, and tokens orq could not read: codex's input includes its cache reads and claude's does not, so the report sums tokens per agent only; a session that timed out, failed before its result or never started is recorded with 0 tokens, so a 0 may mean not reported`
8. `lead time and finished items: the journal has no row for the PR, CI, review, the waits for them or the merge`

### `journal_numbers` (`orq-core`)

`journal_numbers(project, item, dirs, reader)`:

1. `dirs.common_dir()`. `git_dir` is never called. On error:
   - `Failed { what, detail }`: `orq refused: <what> failed`, `Why: <detail>`, `Next: give orq report the top folder of a git checkout, then run it again`;
   - `Missing { program }`: `orq refused: <program> is not installed or not on PATH`, `Why: orq report finds the journal through git`, `Next: install git or put it on PATH, then run orq report again`;
   - `Refused(r)`: `r`.
2. `reader.read(<that dir>)`.
   - `Ok(None)`: `orq refused: no attempt journal at <dir>/orq/journal.jsonl` (the path as `Path::join` and `display` give it), `Why: orq run writes the journal when it starts an item in this repository, and no orq run has started one here`, `Next: start an item with orq run, then run orq report <project> again`.
   - `Err(Failed { detail, .. })`: `orq refused: the attempt journal cannot be read`, `Why: <detail>`, `Next: run the orq that wrote it, or fix what the Why line names, then run orq report again`. `Missing` and `Refused` as in step 1.
3. `Numbers::of(<the read>, item)`. When `item` is `Some(id)` and it has no item: `orq refused: no attempt of item <id> in <the read's path>`, `Why: the journal holds attempts of items <every item of the read, in order of first row, joined by ", ">` (or `Why: the journal holds no attempt` when it has none), `Next: give an item id as the journal writes it, or start that item with orq run`. `<id>`, the path and the item ids have their control characters but tab dropped.
4. Otherwise `Ok(<the Numbers>)`.

The refusals are `Refusal::new("orq", …)`, so line breaks inside a part become spaces.

### `JournalFiles` as `JournalReader` (`orq-adapter-journal`)

`read(common_dir)`:
- The path is `<common_dir>/orq/journal.jsonl`, shown with `display()`.
- It opens the file for reading only. Not found (the file or the `orq` folder) is `Ok(None)`. Any other open or read error is `Failed { what: "journal", detail: "cannot read <path>: <the io error>" }`.
- It parses the bytes with the code `open` uses: lines split at `\n`, an empty line ignored, a row it reads kept once per kind and key (the first one), any other line skipped and its number (from 1) returned, and a line whose `"v"` is an integer above 1 is `Failed { what: "journal", detail: "line <n> of <path> was written by a newer orq (v <v>)" }`.
- It returns `JournalRead::new(<path>, <rows>, <skipped>)`.
- It creates no folder or file, takes no lock, writes nothing, and changes none of the instance's state (a later `open` or `append` on the same instance works as before).

### The command line

- `orq report …` (the first argument is `report`): the arguments after it are parsed as in choice 1. A usage error writes `orq: usage: orq report <project> [<item>] [--json]` and a newline to stderr, nothing to stdout, and exits 2.
- Otherwise it calls `journal_numbers(<project>, <item>, &GitCli::new(<project>), &JournalFiles::new())`. A refusal is written to stderr with a newline; exit 1; nothing on stdout. With `--json` too: a refusal or a usage error is the same text on stderr, and stdout stays empty.
- With the `Numbers`: each line of `notices()` goes to stderr with a newline. Then:
  - without `--json`, stdout gets the text and a newline;
  - with `--json`, stdout gets `serde_json::to_string_pretty` of `report_json(&numbers)` and a newline.
- stdout is written with `writeln!` on a locked handle, and a write error is ignored, as `orq run`'s progress does: `orq report | head` never panics. Exit 0.
- No signal handler is installed: `orq report` starts no session.
- Every other first argument works as today.

The JSON document, version 1:

```text
{
  "schema": "orq-report",
  "version": 1,
  "journal": <path>,
  "skipped_lines": [<n>, …],
  "items": [<item>, …],
  "not_measured": [<the eight NOT_MEASURED strings, in order>]
}
<item> = {
  "item": <id>,
  "human_minutes": <number> | null,   (minutes; always null in this item)
  "attempts": [<attempt>, …],
  "phases": [<sums> with one more key "phase": "red" | "green" | "fix", …],
  "rounds": [{"reason": "ci" | "review", "head": <commit>, "attempts": <n>, "last": <result name> | null, "fix_commit": <commit> | null}, …],
  "ci_fix_rounds": <n>,
  "review_fix_rounds": <n>,
  "locks": [<lock>, …],
  "total": <sums>
}
<attempt> = {
  "phase": <name>, "attempt": <n>,
  "agent": <text> | null, "model": <text> | null, "effort": <text> | null,
  "pack": <text> | null, "guides": {<path>: <version>, …} | null,
  "reason": "ci" | "review" | null, "head": <commit> | null,
  "locks": [<lock>, …],
  "started": <timestamp> | null, "ended": <timestamp> | null,
  "result": <result name> | null,
  "wall_ms": <n> | null,
  "tokens": {"input": <n>, "cache_read": <n>, "cache_write": <n>, "output": <n>, "reasoning": <n>} | null,
  "cost_usd": <number> | null,
  "fix_commit": <commit> | null
}
<sums> = {
  "attempts": <n>, "open": <n>, "closed": <n>,
  "results": {"ok": <n>, "wrong_test": <n>, "refused": <n>, "failed": <n>, "interrupted": <n>},
  "timed": <n>, "wall_ms": <n> | null,
  "cost_known": <n>, "cost_usd": <number> | null,
  "tokens": [{"agent": <text> | null, "input": <n>, "cache_read": <n>, "cache_write": <n>, "output": <n>, "reasoning": <n>}, …]
}
```

`<commit>` is the full commit id as recorded (40 or 64 lowercase hex digits, `Sha`). Timestamps are `Timestamp`'s written form. An attempt's `"locks"` are the `lock` values of its start row, then its end row, each once. `"agent"`, `"model"` and `"effort"` are null when there is no start row; `"model"` and `"effort"` are also null when the role has none. `"wall_ms"` and `"cost_usd"` of a `<sums>` are null when `"timed"` or `"cost_known"` is 0. `"results"` always has its five keys. Key order inside an object is serde_json's and is not part of the contract. A later version adds keys under `"version": 1` (for example the start and end rows' `red_commit`, `session` and `timed_out`) and bumps the version only for a change that breaks a reader.

### Limits and open points for later items (not tested here)

- Human minutes are not measured (choice 8). spec-04's criterion changes with this item (choice 1); the roadmap's bullet and G1 stay open until 0.2's inbox.
- Every session with no journal row is outside the sums: the review sessions `shipcraft pr` starts (17m 57s and 317,947 tokens for item 017, fact 1), CI, and a RED, GREEN or fix run by hand. Items delivered without `orq run` are not listed. The "not measured" lines say so.
- "Finished" is not known: the journal has no row for the PR, CI, review or merge (item 012 choice 8). An item whose last attempt ended `ok` may still wait for review.
- Item 017 shows 1 review fix round here. `shipcraft report` shows 2 reviews that requested changes, out of 3 review runs; orq ran a fix session for the first one only. A `ci fix round` here is a CI failure orq answered with a fix session, not a CI run (Shipcraft's `ci 3`). A later item may join `shipcraft report --json` by lock, or record a row for the rounds run by hand. Shipcraft names a lock by its 12-hex id; orq records `.shipcraft/locks/<id>.json`, so the join strips the folder and `.json`.
- Fix rounds differ from orq's cap count (choice 5): a CI and a review return at one head are two here and one for the cap, and the rounds before a start-over are kept here.
- A round that reached its cap starts no session and writes no row (item 015's Limits), so it is not counted.
- A fix start row skipped for a bad `reason` or `head` (item 015's Limits) is a skipped line, and its end row becomes an attempt with no start row. When the next attempt reuses that number (item 013's and item 015's Limits), the report pairs its start row with the earlier end row (that end's result, tokens and cost; time unknown when the end is before the start), and the new attempt's own end row is missing from the journal (`write_row` drops a seen identity, item 012 choice 16).
- Why an attempt ended `refused` or `failed` is not recorded (choice 5).
- Cost is claude's own estimate, and codex's is unknown (choice 7). An interrupted claude session's cost is unknown too, though it was spent. A later price estimate reads the per-attempt model and tokens in the JSON, not the per-agent sums, which drop the model.
- Tokens of 0 may mean "not reported" (item 012's Limits): a timed-out claude session, a codex session killed or failed before turn.completed, and a failed attempt with no session all record zeros (orq-adapter-agent read_claude and read_codex, journaled.rs close). Only interrupted is shown as not reported; the seventh "not measured" line says so.
- Attempt time runs from orq's start row to its end row: the session plus orq's own steps after it (for a RED, `shipcraft red` and the commit with its hook). It is not CPU time or the agent's active time, and a paused machine counts.
- The journal is local to one machine (item 012's Limits). A report on another clone shows that clone's attempts.
- The report reads the whole file into memory. About 1 KiB per attempt (item 012), so a thousand items stay small.
- A read during an append may see a torn last line. It is a skipped line in that report only.
- An open attempt may be running or crashed: the report takes no run-lock probe (choice 2).
- The JSON v1 document is built in `orq-cli` (`report_json`). The item that adds the board or the MCP server moves it to a place both reach (a pure writer in `orq-core`, which needs no dependency to write JSON, or a shared crate) without changing a byte.
- The text has no width limit and no table layout. Long agent or model names make long lines.
- The live check, by hand, after the GREEN, recorded in this item's PR:
  - `orq report <this checkout>`, `orq report <this checkout> 017` and `orq report <this checkout> --json`, with `shasum` of `.git/orq/journal.jsonl` before and after (unchanged), and `ls -la .git/orq` before and after (no new file);
  - the 017 block compared with `TEXT_REAL_017`, and the totals with fact 1 (plus the rows item 019's own run added by then; its last attempt may still be open);
  - `orq report <this checkout> | head -3`: exit 0, no panic;
  - `orq report <a throwaway clone with no journal>`: the no-journal refusal, and no `.git/orq` folder afterwards;
  - `orq report <a throwaway repository>` after one `orq run <it> <item>` with fake `codex` and `claude` (item 017's live check setup), in the main checkout and in the item's worktree, with the same output;
  - `orq report <this checkout> 17`: the unknown-item refusal listing `014, 016, 017, 018, 019`.

## Frozen interface

```rust
// orq-core: new items only, in a new module `numbers` re-exported by the crate root.

/// Port: reads the attempt journal without writing (item 019). Never gains a required method.
pub trait JournalReader {
    /// `<common_dir>/orq/journal.jsonl`, parsed as `Journal::open` parses it, never created,
    /// locked or written. `Ok(None)` when the file does not exist.
    fn read(&self, common_dir: &Path) -> Result<Option<JournalRead>, ToolError>;
}

/// What the report does not measure, in order (Behavior).
pub const NOT_MEASURED: &[&str];

/// `<s>s`, `<m>m <ss>s` or `<h>h <mm>m <ss>s`; whole seconds, rounded down.
pub fn duration_text(ms: u64) -> String;

/// One attempt: its key's start and end rows (Behavior, Definitions).
#[derive(Debug, Clone, PartialEq)]
pub struct AttemptNumbers { /* private */ }
impl AttemptNumbers {
    pub fn key(&self) -> &AttemptKey;
    /// The key's first start row; `None` without one.
    pub fn start(&self) -> Option<&AttemptStart>;
    /// The key's first end row; `None` when open.
    pub fn end(&self) -> Option<&AttemptEnd>;
    /// End minus start, when both exist, end >= start and the result is not `Interrupted`.
    pub fn wall_ms(&self) -> Option<u64>;
    /// The end row's tokens, unless open or `Interrupted`.
    pub fn tokens(&self) -> Option<Tokens>;
}

/// Sums over attempts (Behavior, Definitions).
#[derive(Debug, Clone, PartialEq)]
pub struct Sums { /* private */ }
impl Sums {
    pub fn attempts(&self) -> u32;
    pub fn open(&self) -> u32;
    pub fn closed(&self) -> u32;
    pub fn count(&self, result: AttemptResult) -> u32;
    pub fn timed(&self) -> u32;
    /// `None` when `timed()` is 0.
    pub fn wall_ms(&self) -> Option<u64>;
    pub fn cost_known(&self) -> u32;
    /// `None` when `cost_known()` is 0.
    pub fn cost_usd(&self) -> Option<f64>;
    /// (agent, sums); `None` for attempts with no start row.
    pub fn tokens(&self) -> &[(Option<String>, Tokens)];
}

/// One fix round: a distinct (reason, head) among the item's fix start rows.
#[derive(Debug, Clone, PartialEq)]
pub struct FixRound { /* private */ }
impl FixRound {
    pub fn reason(&self) -> FixReason;
    pub fn head(&self) -> Sha;
    pub fn attempts(&self) -> u32;
    /// The last attempt's result; `None` when it is open.
    pub fn last(&self) -> Option<AttemptResult>;
    /// The last attempt's fix commit.
    pub fn fix_commit(&self) -> Option<Sha>;
}

/// One item's numbers.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemNumbers { /* private */ }
impl ItemNumbers {
    pub fn item(&self) -> &str;
    pub fn attempts(&self) -> &[AttemptNumbers];
    /// Red, green, fix, each only when the item has an attempt of it.
    pub fn phases(&self) -> &[(Phase, Sums)];
    pub fn rounds(&self) -> &[FixRound];
    pub fn ci_fix_rounds(&self) -> u32;
    pub fn review_fix_rounds(&self) -> u32;
    pub fn locks(&self) -> &[String];
    pub fn total(&self) -> &Sums;
}

/// The report: the journal's items (Behavior).
#[derive(Debug, Clone, PartialEq)]
pub struct Numbers { /* private */ }
impl Numbers {
    /// Pure. `item`: only that item's rows.
    pub fn of(read: &JournalRead, item: Option<&str>) -> Numbers;
    pub fn path(&self) -> &str;
    pub fn skipped(&self) -> &[u64];
    pub fn items(&self) -> &[ItemNumbers];
    /// One `orq: journal: skipped line <n> of <path>: not a row orq reads` per skipped line.
    pub fn notices(&self) -> Vec<String>;
}
/// The text under Behavior, with no newline at the end.
impl std::fmt::Display for Numbers;

/// `orq report`'s reads and refusals (Behavior).
pub fn journal_numbers(
    project: &str,
    item: Option<&str>,
    dirs: &dyn VcsDirs,
    reader: &dyn JournalReader,
) -> Result<Numbers, Refusal>;

// orq-adapter-journal
impl orq_core::JournalReader for JournalFiles { /* Behavior */ }

// orq-cli: `orq report <project> [<item>] [--json]`; its usage line is
// `orq: usage: orq report <project> [<item>] [--json]`. `orq run`'s usage line is unchanged.
// Cargo.toml: `serde_json = "1"` under [dependencies].
```

The text, the notices, the JSON, the refusals and the usage lines are exactly those under Behavior. Every other public item keeps its signature and behavior.

The RED's stubs:
- `NOT_MEASURED` is written in full (its eight strings);
- `JournalReader` is written in full; `JournalFiles::read` returns `Err(ToolError::Failed { what: "stub".into(), detail: "stub".into() })`;
- the five structs (`AttemptNumbers`, `Sums`, `FixRound`, `ItemNumbers`, `Numbers`) hold their fields, and every accessor is written in full (plain data);
- `Numbers::of` returns a `Numbers` with `read`'s path, no skipped line and no item; `notices` returns an empty list; `Display` writes nothing; `duration_text` returns `String::new()`;
- `journal_numbers` returns `Err(Refusal::new("orq", "stub", "stub", "stub"))`;
- `orq-cli` keeps `report` an unknown command (`orq run`'s usage line, exit 2) until the GREEN. `serde_json` stays a dev-dependency until the GREEN.

Test files, all new. No locked file changes:
- `crates/orq-core/tests/numbers.rs` (criteria 1 to 6);
- `crates/orq-adapter-journal/tests/journal_reader.rs` (criteria 7 and 8);
- `crates/orq-cli/tests/report.rs` (criteria 9 to 13), with the locked `fixtures/run_support.rs` only, and two new fixtures: `crates/orq-cli/tests/fixtures/journal-numbers.jsonl` (the 17 lines of `E`) and `crates/orq-cli/tests/fixtures/journal-real.jsonl` (the 8 lines of `REAL`).

Test safety (items 006 to 018's rules):
- Every folder is under the case's folder in `CARGO_TARGET_TMPDIR` (run_support's `Case`, or a folder per test that the adapter tests make there and remove). The core and adapter tests run no program. An unreadable place is a folder where a file is expected, never `chmod`.
- Every setup git command goes through `c.git_at` (`GIT_*` removed, `GIT_CEILING_DIRECTORIES`, `HOME` and `XDG_CONFIG_HOME` set).
- orq runs through run_support's `clean_command` with `PATH` = the case's `tools` folder only, which holds only the link to git that `Case::new` makes, `TMPDIR` the case's `tmp`, and the `GH_*` and `GITHUB_*` variables removed (as `run_worktree.rs`'s `mechanical::command` does, without its `bin`). No `shipcraft`, `gh`, codex or claude is on that `PATH`, so none can run.
- A variable for orq's environment is set on its `Command` only, never with `env::set_var`.
- The journal is written by the test with `fs::write` or `fs::copy` from the fixture. The real journal of this checkout is never read by a test.

## Acceptance criteria (countable)

### Names

`R` = forty `a`s, `H` = forty `b`s, `F` = forty `c`s (each a `Sha`). `L` = `.shipcraft/locks/66a3beb6a1da.json`, `L2` = `.shipcraft/locks/607770c8f440.json`. `CODEX` = `Role { agent: "codex", model: Some("gpt-6.1-sol"), effort: Some("medium") }`; `CLAUDE` = `Role { agent: "claude", model: None, effort: None }`. `T(x)` = `Timestamp::parse("2026-12-06T<x>Z").unwrap()`. `TK(a, b, c, d, e)` = `Tokens::new(a, b, c, d, e)`. `S(item, phase, n, role, at)` = `AttemptStart::new(AttemptKey::new(item, phase, n), &role, at, "none")`. `EN(item, phase, n, at, result)` = `AttemptEnd::new(AttemptKey::new(item, phase, n), at, result)`; `.s(tokens, cost)` stands for `.with_session(&SE)`, where `SE` is `SessionEnd::new(Some(0), false).with_tokens(tokens)`, followed by `.with_cost_usd(cost)` on `SE` when `cost` is given (`none`: no call). The cost is set on the `SessionEnd`. `AttemptEnd` has no `with_cost_usd`, and the RED adds none. `RD(path, rows, skipped)` = `JournalRead::new(path, rows, skipped)`, rows wrapped in `JournalRow::Start` or `JournalRow::End`.

`E` is the journal read below: `RD("/j/orq/journal.jsonl", <rows 1 to 15>, vec![4, 9])`. The rows, in order (the number in brackets is the line in the fixture file):

1. [1] `S("901", Red, 1, CODEX, T("10:00:00.000"))`
2. [2] `EN("901", Red, 1, T("10:00:59.999"), Interrupted)` (`AttemptEnd::interrupted` gives the same row)
3. [3] `S("902", Green, 1, CLAUDE, T("10:01:00.000"))`
4. [5] `S("901", Red, 2, CODEX, T("10:05:00.000"))`
5. [6] `EN("902", Green, 1, T("10:03:20.000"), Ok).s(TK(4, 400, 40, 40, 4), 0.5)`
6. [7] `EN("901", Red, 2, T("10:06:00.000"), Ok).s(TK(100, 40, 0, 10, 2), none).with_red_commit(R).with_lock(L)`
7. [8] `AttemptStart::new(AttemptKey::new("901", Green, 1), &CLAUDE, T("10:06:00.010"), "c760600c8920").with_red_commit(R).with_lock(L).with_guides(&[("AGENTS.md", "b063d404f141")])`
8. [10] `EN("901", Green, 1, T("10:05:00.000"), Ok).s(TK(5, 1000, 200, 50, 7), 0.25)` (the clock stepped back)
9. [11] `S("901", Fix, 1, CLAUDE, T("10:10:00.000")).with_lock(L).with_fix(Ci, H)`
10. [12] `EN("901", Fix, 1, T("10:12:30.500"), Failed).s(TK(3, 300, 30, 20, 4), 0.2)` (the session's exit is 1 in the file; the report does not use it)
11. [13] `S("901", Fix, 2, CLAUDE, T("10:20:00.000")).with_lock(L).with_fix(Ci, H)`
12. [14] `EN("901", Fix, 2, T("10:21:00.000"), Ok).s(TK(2, 200, 20, 10, 1), 0.1).with_fix_commit(F)`
13. [15] `S("901", Fix, 3, CLAUDE, T("10:30:00.000")).with_lock(L).with_fix(Review, F)` (open)
14. [16] `EN("901", Green, 2, T("10:40:00.000"), Ok).s(TK(1, 10, 1, 1, 0), none)` (no start row)
15. [17] `EN("901", Red, 2, T("10:07:00.000"), Failed).s(TK(9, 9, 9, 9, 9), 9.0)` (red 2's end again, with other values; the adapter drops it, `Numbers::of` must too, and red 2 keeps row 6's values)

The fixture `journal-numbers.jsonl` is these 17 lines, each ending in `\n`. Lines 4 and 9 are `not json` and `{}`. Every other line is a row the adapter reads (keys in any order; the adapter writes them sorted, which does not matter to the parser), with session `00000000-0000-0000-0000-000000000000` on the end rows that have a session, and `null` and `"exit":null` on line 2:

```text
{"v":1,"kind":"start","item":"901","phase":"red","attempt":1,"agent":"codex","model":"gpt-6.1-sol","effort":"medium","at":"2026-12-06T10:00:00.000Z","pack":"none","red_commit":null,"lock":null}
{"v":1,"kind":"end","item":"901","phase":"red","attempt":1,"at":"2026-12-06T10:00:59.999Z","result":"interrupted","exit":null,"timed_out":false,"session":null,"tokens":{"input":0,"cache_read":0,"cache_write":0,"output":0,"reasoning":0},"cost_usd":null,"red_commit":null,"lock":null}
{"v":1,"kind":"start","item":"902","phase":"green","attempt":1,"agent":"claude","model":null,"effort":null,"at":"2026-12-06T10:01:00.000Z","pack":"none","red_commit":null,"lock":null}
not json
{"v":1,"kind":"start","item":"901","phase":"red","attempt":2,"agent":"codex","model":"gpt-6.1-sol","effort":"medium","at":"2026-12-06T10:05:00.000Z","pack":"none","red_commit":null,"lock":null}
{"v":1,"kind":"end","item":"902","phase":"green","attempt":1,"at":"2026-12-06T10:03:20.000Z","result":"ok","exit":0,"timed_out":false,"session":"00000000-0000-0000-0000-000000000000","tokens":{"input":4,"cache_read":400,"cache_write":40,"output":40,"reasoning":4},"cost_usd":0.5,"red_commit":null,"lock":null}
{"v":1,"kind":"end","item":"901","phase":"red","attempt":2,"at":"2026-12-06T10:06:00.000Z","result":"ok","exit":0,"timed_out":false,"session":"00000000-0000-0000-0000-000000000000","tokens":{"input":100,"cache_read":40,"cache_write":0,"output":10,"reasoning":2},"cost_usd":null,"red_commit":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","lock":".shipcraft/locks/66a3beb6a1da.json"}
{"v":1,"kind":"start","item":"901","phase":"green","attempt":1,"agent":"claude","model":null,"effort":null,"at":"2026-12-06T10:06:00.010Z","pack":"c760600c8920","red_commit":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","lock":".shipcraft/locks/66a3beb6a1da.json","guides":{"AGENTS.md":"b063d404f141"}}
{}
{"v":1,"kind":"end","item":"901","phase":"green","attempt":1,"at":"2026-12-06T10:05:00.000Z","result":"ok","exit":0,"timed_out":false,"session":"00000000-0000-0000-0000-000000000000","tokens":{"input":5,"cache_read":1000,"cache_write":200,"output":50,"reasoning":7},"cost_usd":0.25,"red_commit":null,"lock":null}
{"v":1,"kind":"start","item":"901","phase":"fix","attempt":1,"agent":"claude","model":null,"effort":null,"at":"2026-12-06T10:10:00.000Z","pack":"none","red_commit":null,"lock":".shipcraft/locks/66a3beb6a1da.json","reason":"ci","head":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"}
{"v":1,"kind":"end","item":"901","phase":"fix","attempt":1,"at":"2026-12-06T10:12:30.500Z","result":"failed","exit":1,"timed_out":false,"session":"00000000-0000-0000-0000-000000000000","tokens":{"input":3,"cache_read":300,"cache_write":30,"output":20,"reasoning":4},"cost_usd":0.2,"red_commit":null,"lock":null}
{"v":1,"kind":"start","item":"901","phase":"fix","attempt":2,"agent":"claude","model":null,"effort":null,"at":"2026-12-06T10:20:00.000Z","pack":"none","red_commit":null,"lock":".shipcraft/locks/66a3beb6a1da.json","reason":"ci","head":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"}
{"v":1,"kind":"end","item":"901","phase":"fix","attempt":2,"at":"2026-12-06T10:21:00.000Z","result":"ok","exit":0,"timed_out":false,"session":"00000000-0000-0000-0000-000000000000","tokens":{"input":2,"cache_read":200,"cache_write":20,"output":10,"reasoning":1},"cost_usd":0.1,"red_commit":null,"lock":null,"fix_commit":"cccccccccccccccccccccccccccccccccccccccc"}
{"v":1,"kind":"start","item":"901","phase":"fix","attempt":3,"agent":"claude","model":null,"effort":null,"at":"2026-12-06T10:30:00.000Z","pack":"none","red_commit":null,"lock":".shipcraft/locks/66a3beb6a1da.json","reason":"review","head":"cccccccccccccccccccccccccccccccccccccccc"}
{"v":1,"kind":"end","item":"901","phase":"green","attempt":2,"at":"2026-12-06T10:40:00.000Z","result":"ok","exit":0,"timed_out":false,"session":"00000000-0000-0000-0000-000000000000","tokens":{"input":1,"cache_read":10,"cache_write":1,"output":1,"reasoning":0},"cost_usd":null,"red_commit":null,"lock":null}
{"v":1,"kind":"end","item":"901","phase":"red","attempt":2,"at":"2026-12-06T10:07:00.000Z","result":"failed","exit":1,"timed_out":false,"session":"00000000-0000-0000-0000-000000000000","tokens":{"input":9,"cache_read":9,"cache_write":9,"output":9,"reasoning":9},"cost_usd":9.0,"red_commit":null,"lock":null}
```

The core rows above need not match the lines' `exit`, `session` and `red_commit` values: the report reads none of them. Criterion 7 compares the reader with `open` on the same bytes, never with the core rows.

`TEXT_E(<path>)` is exactly these lines, joined by `\n`, with no newline at the end:

```text
orq report: journal <path>
orq report: items 2, attempts 8, skipped lines 4, 9
item 901: red attempts 2, green attempts 2, fix attempts 3; orq fix rounds: ci 1, review 1
  red 1: codex (gpt-6.1-sol, effort medium); interrupted; attempt time unknown; cost unknown; tokens not reported
  red 2: codex (gpt-6.1-sol, effort medium); ok; attempt time 1m 00s; cost unknown; tokens input 100, cache_read 40, cache_write 0, output 10, reasoning 2
  green 1: claude; ok; attempt time unknown; cost $0.25; tokens input 5, cache_read 1000, cache_write 200, output 50, reasoning 7
  fix 1 (ci at bbbbbbbbbbbb): claude; failed; attempt time 2m 30s; cost $0.20; tokens input 3, cache_read 300, cache_write 30, output 20, reasoning 4
  fix 2 (ci at bbbbbbbbbbbb): claude; ok; attempt time 1m 00s; cost $0.10; tokens input 2, cache_read 200, cache_write 20, output 10, reasoning 1
  fix 3 (review at cccccccccccc): claude; open since 2026-12-06T10:30:00.000Z
  green 2: no start row; ok; attempt time unknown; cost unknown; tokens input 1, cache_read 10, cache_write 1, output 1, reasoning 0
  phase red: attempts 2 (ok 1, interrupted 1); attempt time 1m 00s for 1 of 2 attempts; cost unknown for 0 of 2 attempts; tokens codex input 100, cache_read 40, cache_write 0, output 10, reasoning 2
  phase green: attempts 2 (ok 2); attempt time unknown for 0 of 2 attempts; cost $0.25 for 1 of 2 attempts; tokens claude input 5, cache_read 1000, cache_write 200, output 50, reasoning 7; unknown input 1, cache_read 10, cache_write 1, output 1, reasoning 0
  phase fix: attempts 3 (ok 1, failed 1, open 1); attempt time 3m 30s for 2 of 2 attempts; cost $0.30 for 2 of 2 attempts; tokens claude input 5, cache_read 500, cache_write 50, output 30, reasoning 5
  ci fix round at bbbbbbbbbbbb: fix attempts 2, last fix ok, fix commit cccccccccccc
  review fix round at cccccccccccc: fix attempts 1, last fix open
  locks orq recorded: .shipcraft/locks/66a3beb6a1da.json
  total: attempts 7 (ok 4, failed 1, interrupted 1, open 1); attempt time 4m 30s for 3 of 6 attempts; cost $0.55 for 3 of 6 attempts; tokens codex input 100, cache_read 40, cache_write 0, output 10, reasoning 2; claude input 10, cache_read 1500, cache_write 250, output 80, reasoning 12; unknown input 1, cache_read 10, cache_write 1, output 1, reasoning 0
  human minutes: not measured
item 902: red attempts 0, green attempts 1, fix attempts 0; orq fix rounds: ci 0, review 0
  green 1: claude; ok; attempt time 2m 20s; cost $0.50; tokens input 4, cache_read 400, cache_write 40, output 40, reasoning 4
  phase green: attempts 1 (ok 1); attempt time 2m 20s for 1 of 1 attempts; cost $0.50 for 1 of 1 attempts; tokens claude input 4, cache_read 400, cache_write 40, output 40, reasoning 4
  locks orq recorded: none
  total: attempts 1 (ok 1); attempt time 2m 20s for 1 of 1 attempts; cost $0.50 for 1 of 1 attempts; tokens claude input 4, cache_read 400, cache_write 40, output 40, reasoning 4
  human minutes: not measured
not measured: human minutes: the journal records no person's action; the merge, a round run by hand and the time between runs have no row
not measured: sessions with no row: the review sessions shipcraft pr starts (orq runs shipcraft pr but writes no row for it), CI, and a RED, GREEN or fix run by hand, so their time, tokens and cost are in none of these sums
not measured: items delivered without orq run: they have no row and are not listed
not measured: rounds outside orq: a CI or review return handled by hand, and a shipcraft red run by hand (a new lock or --redo), write no row; shipcraft report counts review rounds per PR and redos per lock
not measured: a round that reached its cap: orq starts no session for it and writes no row
not measured: cost of attempts with no cost_usd: codex reports none, and orq keeps no price table; claude's cost_usd is claude's own estimate at list price, not a bill
not measured: tokens across agents, and tokens orq could not read: codex's input includes its cache reads and claude's does not, so the report sums tokens per agent only; a session that timed out, failed before its result or never started is recorded with 0 tokens, so a 0 may mean not reported
not measured: lead time and finished items: the journal has no row for the PR, CI, review, the waits for them or the merge
```

`REAL` is the 8 rows of items 014 and 017 of this checkout's journal, in file order, with each non-null `session` replaced by `00000000-0000-0000-0000-000000000000`. The fixture `journal-real.jsonl` is these lines:

```text
{"agent":"claude","at":"2026-12-06T18:15:54.100Z","attempt":1,"effort":null,"item":"014","kind":"start","lock":null,"model":null,"pack":"none","phase":"green","red_commit":null,"v":1}
{"at":"2026-12-06T18:16:51.436Z","attempt":1,"cost_usd":0.6991328000000001,"exit":0,"item":"014","kind":"end","lock":null,"phase":"green","red_commit":null,"result":"ok","session":"00000000-0000-0000-0000-000000000000","timed_out":false,"tokens":{"cache_read":699124,"cache_write":62486,"input":20,"output":2967,"reasoning":208},"v":1}
{"agent":"codex","at":"2026-12-06T22:42:00.108Z","attempt":1,"effort":"medium","item":"017","kind":"start","lock":null,"model":"gpt-6.1-sol","pack":"none","phase":"red","red_commit":null,"v":1}
{"at":"2026-12-06T22:51:23.044Z","attempt":1,"cost_usd":null,"exit":0,"item":"017","kind":"end","lock":".shipcraft/locks/2f681901527c.json","phase":"red","red_commit":"ce03de7b3bffef10564d91215d95390cd5c7e5e7","result":"ok","session":"00000000-0000-0000-0000-000000000000","timed_out":false,"tokens":{"cache_read":1653376,"cache_write":0,"input":1732101,"output":19709,"reasoning":2726},"v":1}
{"agent":"claude","at":"2026-12-06T22:51:23.057Z","attempt":1,"effort":null,"item":"017","kind":"start","lock":".shipcraft/locks/2f681901527c.json","model":null,"pack":"none","phase":"green","red_commit":"ce03de7b3bffef10564d91215d95390cd5c7e5e7","v":1}
{"at":"2026-12-06T23:03:08.703Z","attempt":1,"cost_usd":7.761747800000001,"exit":0,"item":"017","kind":"end","lock":null,"phase":"green","red_commit":null,"result":"ok","session":"00000000-0000-0000-0000-000000000000","timed_out":false,"tokens":{"cache_read":6375154,"cache_write":198380,"input":76,"output":30394,"reasoning":9902},"v":1}
{"agent":"claude","at":"2026-12-06T23:14:40.843Z","attempt":1,"effort":null,"head":"a199a10cdcee5352026da164c6f101b884e60d5f","item":"017","kind":"start","lock":".shipcraft/locks/2f681901527c.json","model":null,"pack":"none","phase":"fix","reason":"review","red_commit":null,"v":1}
{"at":"2026-12-06T23:15:09.231Z","attempt":1,"cost_usd":0.6272409999999999,"exit":0,"item":"017","kind":"end","lock":null,"phase":"fix","red_commit":null,"result":"refused","session":"00000000-0000-0000-0000-000000000000","timed_out":false,"tokens":{"cache_read":327145,"cache_write":65204,"input":10,"output":2007,"reasoning":683},"v":1}
```

`TEXT_REAL_017(<path>)` is exactly these lines, joined by `\n`, with no newline at the end:

```text
orq report: journal <path>
orq report: items 1, attempts 3, skipped lines none
item 017: red attempts 1, green attempts 1, fix attempts 1; orq fix rounds: ci 0, review 1
  red 1: codex (gpt-6.1-sol, effort medium); ok; attempt time 9m 22s; cost unknown; tokens input 1732101, cache_read 1653376, cache_write 0, output 19709, reasoning 2726
  green 1: claude; ok; attempt time 11m 45s; cost $7.76; tokens input 76, cache_read 6375154, cache_write 198380, output 30394, reasoning 9902
  fix 1 (review at a199a10cdcee): claude; refused; attempt time 28s; cost $0.63; tokens input 10, cache_read 327145, cache_write 65204, output 2007, reasoning 683
  phase red: attempts 1 (ok 1); attempt time 9m 22s for 1 of 1 attempts; cost unknown for 0 of 1 attempts; tokens codex input 1732101, cache_read 1653376, cache_write 0, output 19709, reasoning 2726
  phase green: attempts 1 (ok 1); attempt time 11m 45s for 1 of 1 attempts; cost $7.76 for 1 of 1 attempts; tokens claude input 76, cache_read 6375154, cache_write 198380, output 30394, reasoning 9902
  phase fix: attempts 1 (refused 1); attempt time 28s for 1 of 1 attempts; cost $0.63 for 1 of 1 attempts; tokens claude input 10, cache_read 327145, cache_write 65204, output 2007, reasoning 683
  review fix round at a199a10cdcee: fix attempts 1, last fix refused
  locks orq recorded: .shipcraft/locks/2f681901527c.json
  total: attempts 3 (ok 2, refused 1); attempt time 21m 36s for 3 of 3 attempts; cost $8.39 for 2 of 3 attempts; tokens codex input 1732101, cache_read 1653376, cache_write 0, output 19709, reasoning 2726; claude input 86, cache_read 6702299, cache_write 263584, output 32401, reasoning 10585
  human minutes: not measured
not measured: human minutes: the journal records no person's action; the merge, a round run by hand and the time between runs have no row
not measured: sessions with no row: the review sessions shipcraft pr starts (orq runs shipcraft pr but writes no row for it), CI, and a RED, GREEN or fix run by hand, so their time, tokens and cost are in none of these sums
not measured: items delivered without orq run: they have no row and are not listed
not measured: rounds outside orq: a CI or review return handled by hand, and a shipcraft red run by hand (a new lock or --redo), write no row; shipcraft report counts review rounds per PR and redos per lock
not measured: a round that reached its cap: orq starts no session for it and writes no row
not measured: cost of attempts with no cost_usd: codex reports none, and orq keeps no price table; claude's cost_usd is claude's own estimate at list price, not a bill
not measured: tokens across agents, and tokens orq could not read: codex's input includes its cache reads and claude's does not, so the report sums tokens per agent only; a session that timed out, failed before its result or never started is recorded with 0 tokens, so a 0 may mean not reported
not measured: lead time and finished items: the journal has no row for the PR, CI, review, the waits for them or the merge
```

`B` = `RD("/j/orq/journal.jsonl", <3 rows>, vec![])` with the rows `S("903", Red, 1, CODEX, T("11:00:00.000"))`, `EN("903", Red, 1, T("11:00:30.000"), Interrupted)`, `S("904", Red, 1, CODEX, T("11:00:00.000"))`. `BLOCKS_B` is exactly these lines:

```text
item 903: red attempts 1, green attempts 0, fix attempts 0; orq fix rounds: ci 0, review 0
  red 1: codex (gpt-6.1-sol, effort medium); interrupted; attempt time unknown; cost unknown; tokens not reported
  phase red: attempts 1 (interrupted 1); attempt time unknown for 0 of 1 attempts; cost unknown for 0 of 1 attempts; tokens none reported
  locks orq recorded: none
  total: attempts 1 (interrupted 1); attempt time unknown for 0 of 1 attempts; cost unknown for 0 of 1 attempts; tokens none reported
  human minutes: not measured
item 904: red attempts 1, green attempts 0, fix attempts 0; orq fix rounds: ci 0, review 0
  red 1: codex (gpt-6.1-sol, effort medium); open since 2026-12-06T11:00:00.000Z
  phase red: attempts 1 (open 1); attempt time unknown for 0 of 0 attempts; cost unknown for 0 of 0 attempts; tokens none reported
  locks orq recorded: none
  total: attempts 1 (open 1); attempt time unknown for 0 of 0 attempts; cost unknown for 0 of 0 attempts; tokens none reported
  human minutes: not measured
```

`O` = `RD("/o/orq/journal.jsonl", <6 rows>, vec![])` with the rows, in order:
1. `S("911", Red, 2, CODEX, T("10:30:00.000"))`
2. `EN("911", Red, 2, T("10:30:00.000"), Ok).s(TK(1, 1, 1, 1, 1), none).with_lock(L2)` (end equal to start)
3. `S("910", Green, 1, CLAUDE, T("09:00:00.000"))`
4. `S("911", Fix, 1, CLAUDE, T("10:50:00.000")).with_fix(Ci, H)`
5. `S("911", Red, 1, CODEX, T("10:00:00.000")).with_lock(L)`
6. `S("911", Green, 1, CLAUDE, T("10:45:00.000")).with_lock(L)`

`RR` = `RD("/r/orq/journal.jsonl", <7 rows>, vec![])`, all `CLAUDE`, item `905`, in order:
1. `S("905", Fix, 1, CLAUDE, T("11:00:00.000")).with_fix(Ci, H)`, then `EN("905", Fix, 1, T("11:01:00.000"), Failed).s(TK(1, 1, 1, 1, 1), 0.1)`
2. `S("905", Fix, 2, CLAUDE, T("11:10:00.000")).with_fix(Review, H)`, then `EN("905", Fix, 2, T("11:11:00.000"), Refused).s(TK(1, 1, 1, 1, 1), 0.1)`
3. `S("905", Fix, 3, CLAUDE, T("11:20:00.000")).with_fix(Ci, H)`, then `EN("905", Fix, 3, T("11:21:00.000"), Ok).s(TK(1, 1, 1, 1, 1), 0.1).with_fix_commit(F)`
4. `S("905", Fix, 4, CLAUDE, T("11:30:00.000")).with_fix(Ci, F)` (open)

`X` = `RD("/j/o\u{7}rq/journal.jsonl", <2 rows>, vec![3])` with the rows `AttemptStart::new(AttemptKey::new("9\u{1b}[0m01", Green, 1), &Role { agent: "cl\u{7}aude".into(), model: Some("m\nx".into()), effort: Some("e\u{1b}f".into()) }, T("10:00:00.000"), "none").with_lock(".shipcraft/locks/a\u{1b}b.json")` and `EN("9\u{1b}[0m01", Green, 1, T("10:01:00.000"), Ok).s(TK(1, 1, 1, 1, 1), 0.1)`.

### In `orq-core` (`crates/orq-core/tests/numbers.rs`)

1. `duration_text`: `0` → `0s`, `999` → `0s`, `59999` → `59s`, `60000` → `1m 00s`, `61000` → `1m 01s`, `3599999` → `59m 59s`, `3600000` → `1h 00m 00s`, `90061000` → `25h 01m 01s`. `NOT_MEASURED` equals the eight strings under Behavior, in order.
2. The definitions and the order.
   - On `E` (`N` = `Numbers::of(&E, None)`):
     - `N.path()` is `/j/orq/journal.jsonl`, `N.skipped()` is `[4, 9]`, `N.notices()` is exactly `["orq: journal: skipped line 4 of /j/orq/journal.jsonl: not a row orq reads", "orq: journal: skipped line 9 of /j/orq/journal.jsonl: not a row orq reads"]`, and `N.items()` has the items `901` and `902`, in that order.
     - Item 901's attempts are, in order, the keys red 1, red 2, green 1, fix 1, fix 2, fix 3, green 2 (7 attempts: row 15 adds none).
     - red 1: `end()`'s result `Interrupted`, `wall_ms()` `None`, `tokens()` `None`, `end()`'s `cost_usd()` `None`, `start()`'s role `CODEX`.
     - red 2: `end()` is row 6 exactly (result `Ok`, time 10:06:00.000), `wall_ms()` `Some(60000)`, `tokens()` `Some(TK(100, 40, 0, 10, 2))`, `end()`'s `cost_usd()` `None`.
     - green 1: `start()`'s `pack()` `"c760600c8920"` and `guides()` `Some([("AGENTS.md", "b063d404f141")])`, `wall_ms()` `None` (end before start), `end()`'s `cost_usd()` `Some(0.25)`.
     - fix 1: `start()`'s `fix()` `Some((Ci, H))`, `end()`'s result `Failed`, `wall_ms()` `Some(150500)`.
     - fix 2: `end()`'s `fix_commit()` `Some(F)`, `wall_ms()` `Some(60000)`.
     - fix 3: `end()` `None`, `start()`'s `at()` `T("10:30:00.000")`, `wall_ms()` `None`, `tokens()` `None`.
     - green 2: `start()` `None`, `end()`'s result `Ok`, `wall_ms()` `None`, `tokens()` `Some(TK(1, 10, 1, 1, 0))`.
   - On `O` (the order is the file's, never sorted): `items()` are `911` then `910`. Item 911's attempts are, in order, red 2, fix 1, red 1, green 1. Its `phases()` are `Red`, `Green`, `Fix`, in that order. Its `locks()` is `[L2, L]`. Red 2's `wall_ms()` is `Some(0)`. Item 910 has one attempt, green 1, with `end()` `None`.
3. The sums and rounds.
   - On `E`, item 901's `phases()` are `Red`, `Green`, `Fix`, in that order. Red: attempts 2, open 0, closed 2, `count(Ok)` 1, `count(Interrupted)` 1, timed 1, `wall_ms` `Some(60000)`, `cost_known` 0, `cost_usd` `None`, tokens `[(Some("codex"), TK(100, 40, 0, 10, 2))]`. Green: timed 0, `wall_ms` `None`, `cost_known` 1, `cost_usd` `Some(0.25)`, tokens `[(Some("claude"), TK(5, 1000, 200, 50, 7)), (None, TK(1, 10, 1, 1, 0))]`. Fix: attempts 3, open 1, closed 2, `count(Ok)` 1, `count(Failed)` 1, timed 2, `wall_ms` `Some(210500)`, `cost_known` 2, `cost_usd` within 1e-9 of 0.3, tokens `[(Some("claude"), TK(5, 500, 50, 30, 5))]`.
   - On `E`, item 901's `total()`: attempts 7, open 1, closed 6, timed 3, `wall_ms` `Some(270500)`, `cost_known` 3, `cost_usd` within 1e-9 of 0.55, tokens in the order `Some("codex")`, `Some("claude")`, `None`, with claude `TK(10, 1500, 250, 80, 12)`.
   - On `E`, item 901's `rounds()`: two. First: `reason()` `Ci`, `head()` `H`, `attempts()` 2, `last()` `Some(Ok)`, `fix_commit()` `Some(F)`. Second: `Review`, `F`, 1, `None`, `None`. `ci_fix_rounds()` 1, `review_fix_rounds()` 1. `locks()` is `[L]`.
   - On `E`, item 902: one phase (`Green`), no round, `locks()` empty, `total().cost_usd()` `Some(0.5)`.
   - On `RR` (one reason and one head are not enough to group): item 905's `rounds()` are exactly three, in order: (`Ci`, `H`, attempts 2, last `Some(Ok)`, fix commit `Some(F)`), (`Review`, `H`, 1, `Some(Refused)`, `None`), (`Ci`, `F`, 1, `None`, `None`). `ci_fix_rounds()` 2, `review_fix_rounds()` 1.
   - On `B`: items 903 and 904 each have `total().tokens()` empty, `total().wall_ms()` `None` and `total().cost_usd()` `None`. Item 903's `total().closed()` is 1, item 904's is 0.
4. The text. `Numbers::of(&E, None).to_string()` is exactly `TEXT_E("/j/orq/journal.jsonl")`.
5. The boundaries of criterion 4.
   - `Numbers::of(&E, Some("902")).to_string()` is exactly: `orq report: journal /j/orq/journal.jsonl`, `orq report: items 1, attempts 1, skipped lines 4, 9`, item 902's block of `TEXT_E`, and the eight `not measured:` lines.
   - `Numbers::of(&E, Some("90"))` has no item, and its `skipped()` is `[4, 9]`.
   - `Numbers::of(&RD("/j/orq/journal.jsonl", vec![], vec![]), None).to_string()` is exactly `orq report: journal /j/orq/journal.jsonl`, `orq report: items 0, attempts 0, skipped lines none` and the eight `not measured:` lines.
   - `Numbers::of(&B, None).to_string()` is exactly `orq report: journal /j/orq/journal.jsonl`, `orq report: items 2, attempts 2, skipped lines none`, the lines of `BLOCKS_B`, and the eight `not measured:` lines.
   - The journal of the `REAL` rows (built with the core's builders from the fixture lines' values, and `RD("/r/orq/journal.jsonl", <the 8 rows>, vec![])`), with `Some("017")`: the text is exactly `TEXT_REAL_017("/r/orq/journal.jsonl")`.
   - Control characters, on `X` (`NX` = `Numbers::of(&X, None)`): the text's first line is `orq report: journal /j/orq/journal.jsonl`; its item line starts `item 9[0m01: `; its attempt line starts `  green 1: claude (mx, effort ef); ok; `; its locks line is `  locks orq recorded: .shipcraft/locks/ab.json`; no character of the text is a control character other than `\n`. `NX.notices()` is exactly `["orq: journal: skipped line 3 of /j/orq/journal.jsonl: not a row orq reads"]`.
6. `journal_numbers`, with a `VcsDirs` fake (a log of calls; `common_dir` returns `/w/.git` unless a test sets an error; `git_dir` logs and returns `/w/.git`) and a `JournalReader` fake (logs the dir it gets; returns what the test sets):
   - (a) The reader returns `Ok(Some(E))`: `journal_numbers("/w", None, …)` is `Ok(Numbers::of(&E, None))`. The calls are exactly `common_dir`, then `read(/w/.git)`. With `Some("901")`: `Ok(Numbers::of(&E, Some("901")))`.
   - (b) The refusals, each exactly (three lines):
     - `common_dir` → `Failed { what: "git rev-parse", detail: "/w is not the top folder of a git checkout: fatal: not a git repository (or any of the parent directories): .git" }`: `orq refused: git rev-parse failed`, `Why: /w is not the top folder of a git checkout: fatal: not a git repository (or any of the parent directories): .git`, `Next: give orq report the top folder of a git checkout, then run it again`; the reader is not called.
     - `common_dir` → `Missing { program: "git" }`: `orq refused: git is not installed or not on PATH`, `Why: orq report finds the journal through git`, `Next: install git or put it on PATH, then run orq report again`.
     - the reader → `Ok(None)`: `orq refused: no attempt journal at /w/.git/orq/journal.jsonl`, `Why: orq run writes the journal when it starts an item in this repository, and no orq run has started one here`, `Next: start an item with orq run, then run orq report /w again`.
     - the reader → `Err(Failed { what: "journal", detail: "line 1 of /w/.git/orq/journal.jsonl was written by a newer orq (v 2)" })`: `orq refused: the attempt journal cannot be read`, `Why: line 1 of /w/.git/orq/journal.jsonl was written by a newer orq (v 2)`, `Next: run the orq that wrote it, or fix what the Why line names, then run orq report again`.
   - (c) Unknown items: with `Ok(Some(E))` and `Some("17")`: `orq refused: no attempt of item 17 in /j/orq/journal.jsonl`, `Why: the journal holds attempts of items 901, 902`, `Next: give an item id as the journal writes it, or start that item with orq run`. With `Ok(Some(E))` and `Some("1\u{1b}7")`: the same three lines (the ESC dropped). With an empty read (no row) and `Some("901")`: the first and third lines with `901`, and `Why: the journal holds no attempt`. With an empty read and `None`: `Ok`, with no item.

### In `orq-adapter-journal` (`crates/orq-adapter-journal/tests/journal_reader.rs`)

`D` is a new folder of the case; `P` = `D/orq/journal.jsonl`.

7. Reading.
   - With no `D/orq`: `JournalFiles::new().read(D)` is `Ok(None)`, and `D/orq` still does not exist. With `D/orq` an empty folder: `Ok(None)`, and the folder stays empty.
   - With `P` holding the 17 lines of `E`'s fixture (the bytes of `crates/orq-cli/tests/fixtures/journal-numbers.jsonl`, read with `include_str!`): `read(D)` returns a `JournalRead` whose `path()` is `P` as `display()` shows it, whose `rows()` equal those that `JournalFiles::new().open` returns for a copy of the same bytes in another new folder (14 rows; red 2's end row has result `Ok`), and whose `skipped()` is `[4, 9]`. `P`'s bytes are unchanged, and `D/orq` holds only `journal.jsonl`.
   - The same `read(D)` while another `JournalFiles` instance holds the run lock on `D` (`acquire(D, "901", T("10:00:00.000"))` returned `Ok(None)`): the same `JournalRead`, `P`'s bytes unchanged, and `D/orq` holds only `journal.jsonl` and `run.lock`. After that `read`, `open(D)` and `append` of a new start row of item 903 on the reading instance work, and `P` then ends with exactly one more line.
8. Errors and torn lines (boundaries of criterion 7).
   - With `P` a folder: `Failed` with `what` `journal` and a `detail` that starts with `cannot read ` followed by `P`.
   - With `P` holding `E`'s line 1, then a line equal to it with `"v":2`: `Failed { what: "journal", detail: "line 2 of <P> was written by a newer orq (v 2)" }`.
   - With `P` holding `E`'s line 1 and then `{"v":1,"kind":"en` with no newline: `Ok`, one row, `skipped()` `[2]`, and `P`'s bytes are unchanged (no newline added).

### In `orq-cli` (`crates/orq-cli/tests/report.rs`)

The file uses only the locked `fixtures/run_support.rs` (`mod support;`, as the other binary tests do: `Case`, `git_at`, `git_ok`, `baseline`, `clean_command`, `text`). It copies no helper from another test file. `c` = `Case::new(<name>)`. Its project `<P>` is `c.project` (`<root>/project with spaces`), made a repository with one commit by `c.baseline()` (it commits `a.txt`, `b c.txt`, `old.txt` and `.gitignore`). `<C>` is what `git rev-parse --path-format=absolute --git-common-dir` prints in `<P>`, through `c.git_ok` (trailing newline removed). `<J>` = `<C>/orq/journal.jsonl`; the test makes `<C>/orq` and writes `<J>` with `fs::write` of the fixture's bytes (`include_str!`). `report(c, args)` runs `c.clean_command(<the orq binary>, &c.project)` with the arguments `report` and `args`, `PATH` = `<root>/tools` only (`Case::new` links git there), `TMPDIR` = `<root>/tmp` (made by the test), and every `GH_*` and `GITHUB_*` variable removed. `notices` = `orq: journal: skipped line 4 of <J>: not a row orq reads\norq: journal: skipped line 9 of <J>: not a row orq reads\n`.

9. The text.
   - With `<J>` holding `journal-numbers.jsonl`, and while the test holds `File::try_lock` on `<C>/orq/run.lock` (a file it created): `report(c, [<P>])` exits 0, its stdout is exactly `TEXT_E(<J>)` and a newline, and its stderr is exactly `notices`.
   - Afterwards `<J>`'s bytes equal the fixture's, `<C>/orq` holds only `journal.jsonl` and `run.lock`, and `run.lock` is still empty.
10. The real rows. With `<J>` holding `journal-real.jsonl`: `report(c, [<P>, "017"])` exits 0 with stdout exactly `TEXT_REAL_017(<J>)` and a newline, and empty stderr. With a linked worktree `<W>` = `c.root.join("project with spaces.orq/item-017")` made by `git worktree add -b item/017-x <W>` through `c.git_at`: `report(c, [<W>, "017"])` gives the same stdout.
11. The JSON. With `<J>` holding `journal-numbers.jsonl`: `report(c, [<P>, "--json"])` and `report(c, ["--json", <P>, "901", "--json"])` (the flag anywhere after `report`, twice). Each exits 0, its stderr is `notices`, and its stdout ends with `\n` and parses as one JSON value `V`. In `V` from `[<P>, "--json"]`:
    - `schema` is `"orq-report"`, `version` is `1`, `journal` is `<J>`, `skipped_lines` is `[4, 9]`, `not_measured` is the eight strings in order, and `items` has two objects with `item` `"901"` and `"902"`.
    - `items[1]` equals exactly: `{"item":"902","human_minutes":null,"attempts":[{"phase":"green","attempt":1,"agent":"claude","model":null,"effort":null,"pack":"none","guides":null,"reason":null,"head":null,"locks":[],"started":"2026-12-06T10:01:00.000Z","ended":"2026-12-06T10:03:20.000Z","result":"ok","wall_ms":140000,"tokens":{"input":4,"cache_read":400,"cache_write":40,"output":40,"reasoning":4},"cost_usd":0.5,"fix_commit":null}],"phases":[<S902> with "phase":"green"],"rounds":[],"ci_fix_rounds":0,"review_fix_rounds":0,"locks":[],"total":<S902>}`, where `<S902>` = `{"attempts":1,"open":0,"closed":1,"results":{"ok":1,"wrong_test":0,"refused":0,"failed":0,"interrupted":0},"timed":1,"wall_ms":140000,"cost_known":1,"cost_usd":0.5,"tokens":[{"agent":"claude","input":4,"cache_read":400,"cache_write":40,"output":40,"reasoning":4}]}`.
    - In `items[0]` (901): `human_minutes` is null; `attempts` has 7 objects; `attempts[0]` is red 1 with `result` `"interrupted"`, `wall_ms` null, `tokens` null, `cost_usd` null and `agent` `"codex"`; `attempts[1]` (red 2) has `result` `"ok"` and `locks` `[L]`; `attempts[2]` (green 1) has `pack` `"c760600c8920"`, `guides` `{"AGENTS.md":"b063d404f141"}`, `locks` `[L]`, `wall_ms` null and `cost_usd` 0.25; `attempts[5]` (fix 3) has `reason` `"review"`, `head` `F`, `result` null, `ended` null and `tokens` null; `attempts[6]` (green 2) has `agent`, `model`, `effort`, `pack`, `guides` and `started` null, `locks` `[]`, and `result` `"ok"`.
    - `items[0].rounds` equals exactly `[{"reason":"ci","head":H,"attempts":2,"last":"ok","fix_commit":F},{"reason":"review","head":F,"attempts":1,"last":null,"fix_commit":null}]`, `ci_fix_rounds` is 1, `review_fix_rounds` is 1, and `locks` is `[L]`.
    - `items[0].phases` has three objects whose `phase` are `"red"`, `"green"` and `"fix"`. `phases[0]` has `cost_known` 0 and `cost_usd` null. `phases[1]` has `timed` 0, `wall_ms` null and `tokens` `[{"agent":"claude","input":5,"cache_read":1000,"cache_write":200,"output":50,"reasoning":7},{"agent":null,"input":1,"cache_read":10,"cache_write":1,"output":1,"reasoning":0}]`. `phases[2]`, with `cost_usd` removed, equals exactly `{"phase":"fix","attempts":3,"open":1,"closed":2,"results":{"ok":1,"wrong_test":0,"refused":0,"failed":1,"interrupted":0},"timed":2,"wall_ms":210500,"cost_known":2,"tokens":[{"agent":"claude","input":5,"cache_read":500,"cache_write":50,"output":30,"reasoning":5}]}`, and its `cost_usd` is within 1e-9 of 0.3.
    - `items[0].total`, with `cost_usd` removed, equals exactly `{"attempts":7,"open":1,"closed":6,"results":{"ok":4,"wrong_test":0,"refused":0,"failed":1,"interrupted":1},"timed":3,"wall_ms":270500,"cost_known":3,"tokens":[{"agent":"codex","input":100,"cache_read":40,"cache_write":0,"output":10,"reasoning":2},{"agent":"claude","input":10,"cache_read":1500,"cache_write":250,"output":80,"reasoning":12},{"agent":null,"input":1,"cache_read":10,"cache_write":1,"output":1,"reasoning":0}]}`, and its `cost_usd` is within 1e-9 of 0.55.
    - From `["--json", <P>, "901", "--json"]`: `items` has one object, equal to `items[0]` above, and `skipped_lines` is `[4, 9]`.
12. Refusals. Each exits 1 with empty stdout and stderr exactly the three lines and a newline:
    - `<P>` with no `<C>/orq`: `report(c, [<P>])` gives `orq refused: no attempt journal at <J>`, `Why: orq run writes the journal when it starts an item in this repository, and no orq run has started one here`, `Next: start an item with orq run, then run orq report <P> again`. Afterwards `<C>/orq` does not exist. `report(c, [<P>, "--json"])` gives the same.
    - With `<J>` holding `journal-numbers.jsonl`: `report(c, [<P>, "17"])` gives `orq refused: no attempt of item 17 in <J>`, `Why: the journal holds attempts of items 901, 902`, `Next: give an item id as the journal writes it, or start that item with orq run` (and stderr has no skipped-line notice before it).
    - `<Q>` = `c.root.join("not a repo")`, a plain folder: `report(c, [<Q>])` gives first line `orq refused: git rev-parse failed`, a `Why: ` line, and `Next: give orq report the top folder of a git checkout, then run it again`. `<Q>` holds nothing afterwards.
13. Usage. Each exits 2 with empty stdout:
    - stderr exactly `orq: usage: orq report <project> [<item>] [--json]\n` for `orq report`, `orq report <P> 901 extra`, `orq report <P> --bogus`, `orq report <P> -j` and `orq report <P> -`, and nothing is created under `<C>`;
    - (control, passes today) stderr exactly `orq: usage: orq run <project> <item> [--dry-run] | orq --version\n` for `orq`, `orq frobnicate` and `orq reports <P>`.

Which case is which rule's boundary (red.md's "two cases per rule"):
- criterion 1's `999`, `59999`, `3599999` and `90061000` are the duration's boundaries;
- in `E`: the interrupted row (time and tokens), the end before its start (time), the end with no start row (role and agent `None`), the open fix (sums and rounds), the two fix attempts at one (reason, head) (one round), the duplicate end row with other values (the first row wins), and items 901 and 902 interleaved;
- `O` is the order's boundary: an item whose first row comes first but whose times are later, attempts whose file order is neither their time order nor their key order, a fix row before a green row (phases stay red, green, fix), a lock on an end row only before a lock on a later start row, and an end equal to its start (`Some(0)`);
- `RR` is the rounds' boundary: one head with two reasons, one reason with two heads, and a non-adjacent repeat. Grouping by reason only or by head only gives 2 rounds, and collapsing only adjacent rows gives 4;
- `B` is the sums' boundary: a phase with only an interrupted attempt and one with only an open attempt (`unknown` and `none reported`, never zero);
- `X` is the cleaning's boundary (item, agent, model, effort, lock, path, notices);
- criterion 5 is criterion 4's boundary (the filter, a prefix of an id, the empty journal, `B`, the real rows, `X`);
- criterion 6 (b) and (c) are (a)'s;
- criterion 8 is criterion 7's (a folder, a newer row, a torn tail);
- criterion 10 is criterion 9's (real numbers, a worktree), criterion 12 and 13 are the command's.

### Locked cases the change could affect

None changes, and none is expected to fail:
- The usage asserts of fact 9 never run `report`: `frobnicate`, `run …` and no argument still print `USAGE`. Criterion 13's control repeats three of them.
- No locked file calls `read` on a `JournalFiles`, and `JournalFiles::open`, `append`, `end_open_attempt`, `acquire`, `release` and `keep` are unchanged (the parser is shared, not changed: `journal_files.rs`, `journal_fix.rs` and `journal_packs.rs` pin it).
- The new names clash with no glob import (fact 13).
- `orq-arch`'s blueprint test: no new crate; `serde_json` in `orq-cli`'s `[dependencies]` is allowed for the entry layer, and `Cargo.lock` does not change (fact 10).

## Expected size

16 new test cases are planned, at most 26, and no changed case. Budget per criterion:
- criterion 1: 1 case;
- criterion 2: at most 2 (`E`, `O`);
- criterion 3: at most 2 (`E`; `RR` and `B`);
- criterion 4: 1;
- criterion 5: at most 4 (the filter and the empty journal; `B`; the real rows; `X`);
- criterion 6: at most 3 ((a), (b), (c));
- criteria 7 and 8: at most 2 each (4);
- criteria 9 and 10: 1 each (2);
- criterion 11: at most 2;
- criterion 12: at most 3;
- criterion 13: at most 2.

That is at most 26, under the item's limit of 36. The RED may split a criterion's sub-cases into more cases within 36. If it cannot cover a criterion within that, it stops before `shipcraft red` and reports. If the item must be split, the JSON (criterion 11 and choice 10) moves to a follow-up item, and this item keeps the core, the reader and the text.
