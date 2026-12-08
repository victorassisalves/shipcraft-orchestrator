# Item 041: `orq report` shows Shipcraft's delivery numbers per item, joined by lock (0.1 Pilot)

Area: report, shipcraft, cli

A Phase 1 gap. ADR-003 says delivery metrics come from `shipcraft report`, and the orchestrator displays them and adds only tokens, cost and human minutes. Item 019 did the second half: `orq report` reads orq's journal only (its choice 2), and it says a later item shows `shipcraft report`'s numbers beside it. This is that item. `orq report` now runs `shipcraft report --json` once, read only, joins its lock and pull request lines to each item through the locks orq's journal recorded, and prints per item its locks' redos, review counts, first-review approval, red-to-merge time and fix release, and its pull request's review rounds. When Shipcraft's numbers cannot be read, each item says "not measured" with the reason, and the rest of the report is unchanged.

Status: draft by Claude for the RED, revised after four reviews (contract, testability, interface, failure). Victor delegated the delivery autonomously. So the orchestrating session takes the choices below as the owner's, except the open decisions listed after them, and the PR lists them:
- choice 1: the join key is the lock id: orq's recorded `.shipcraft/locks/<id>.json` gives `<id>`, which is the `lock` of Shipcraft's lock line and an entry of a `merged_pr` line's `locks`. A pull request found through any recorded lock brings its other locks in, marked "not recorded for this item" (fact 4: item 017 recorded 1 of its PR's 3 locks).
- choice 2: the numbers shown per lock are its change kind and fix release, state, redos, reviews passed, refused and error, first-review approval, red-to-merge time and the steps Shipcraft did not observe; per pull request, its review rounds, changes requested, first-round approval, red-to-merge time and locks.
- choice 3: a project with no `.shipcraft.toml` does not run `shipcraft report` at all and its text is byte for byte item 019's; only the JSON says why, in a new top-level key. This keeps every locked case of item 019 unchanged (fact 9). Every other failure (missing program, a refusal, a failing exit, a first line that is not a meta line, a version orq does not read, a meta line that records no run, lock or `merged_pr` lines none of which orq reads) prints one "not measured" line per item, and the report still exits 0.
- choice 7: the JSON stays `"version": 1` and gains one top-level key, `"shipcraft"`. No item object gains a key: a locked case compares item 902's object exactly (fact 9).
- choice 9: orq passes no flag but `--json`. Not `--since` (it changes only the `dora` line, fact 6), not `--github` (it reaches GitHub), not `--findings` (it runs `gh`, fact 7).
- choice 10: the Area line adds `cli` to the `report, shipcraft` the task gave, for the binary's new test file, as items 037 to 040 do.
- choices 4, 6 and 8 follow from these.

Open decisions for Victor, raised in the PR (the item takes the side written here until he says otherwise):
- (a) choice 3 is silent in the text for a project with no `.shipcraft.toml`. The JSON says why. A text line would change two locked cases of item 019 (its criteria 9 and 10), and a per-item JSON key a third (its criterion 11).
- (b) `shipcraft report --json` has no version key today (fact 2). orq reads it with no version or with `"version": 1`, and treats any other version as not measured. If Shipcraft ships version 1 with another shape, the shape checks (Behavior) skip the lines orq cannot read, and a read where none of the lock lines is read is not measured as a whole.
- (c) `reported_at` is not shown: it is `null` in every real line, so its type is not measured (Limits).
- (d) choice 5: the JSON is decoded in the adapter, not in the core. The task asked for "pure parsing/joining in core", but the core has `external = []` in the blueprint and no JSON decoder, and every JSON format orq reads is decoded in its adapter. The adapter owns the format rules; the core owns the join, the reasons, the text and the JSON values.
- (e) no timeout on `shipcraft report` (Limits). A hung `shipcraft` hangs `orq report`, which departs from "never fail the whole report". A deadline that also reaps a child holding the pipes needs the agent adapter's process code; a later item can add it.
- (f) a Shipcraft refusal (choice 3): its first line is each item's reason and the JSON's `"reason"`; its full text goes to stderr, verbatim, through the notices. ADR-003's "A Shipcraft refusal is shown verbatim and stops the phase" is met on stderr; no phase stops, because `orq report` runs none.
- (g) the milestone is 0.1 Pilot (choice 11), not 0.2 Flow.
- (h) a project whose only config is `.sc2.toml` gets no Shipcraft numbers (Limits), as `roles()` reads none from it.

The file is `docs/items/item-041-report-shipcraft-numbers.md`, so the branch is `item/041-report-shipcraft-numbers`.

Sources. ADR-003 ("Delivery metrics come from `shipcraft report`. The orchestrator displays them and adds only what Shipcraft cannot see"; "A Shipcraft refusal is shown verbatim and stops the phase"), ADR-004 (ports and adapters; the blueprint's `external = []` for the core), docs/roadmap.md (0.1 "Numbers per item": "Rounds of RED, CI and review per item, with the reason of each return"; 0.2 Flow), docs/prd.md (G1, G2, G5), spec-04 (`orq report <project> [<item>] [--json]`, "Every JSON output has a schema version", exit codes), item 019 (choice 2, choice 11 (a missing journal is the only refusal), fact 14 (a subfolder is refused by `git rev-parse`), the text, the JSON version rule "A later version adds keys under `"version": 1`", its Limits: "A later item may join `shipcraft report --json` by lock … the join strips the folder and `.json`"), item 040 (fixes of a shipped release record `fixes_release` in the lock), item 020 (structure). Code read at b8d43ed (v0.15.0): `crates/orq-core/src/numbers.rs`, `crates/orq-core/src/journal.rs`, `crates/orq-core/src/lib.rs` (`Refusal`, `ToolError`, `ShipcraftRead`), `crates/orq-adapter-shipcraft/src/lib.rs`, `crates/orq-cli/src/main.rs` (`report`, `report_json`), `architecture/blueprint.toml`, and the locked tests `crates/orq-core/tests/numbers.rs`, `crates/orq-adapter-journal/tests/journal_reader.rs` and `crates/orq-cli/tests/report.rs`.

## Discovery card

- Problem:
  - G2 needs review rounds and redos per item. orq's journal sees only the sessions orq started. `orq report` says "shipcraft report counts review rounds per PR and redos per lock", and a person then joins the two by hand.
  - The join has traps. An item's PR can hold locks the journal never saw (a RED run by hand). A clone with no Shipcraft run log still prints lock lines, with `redos 0` and nulls that read as measured (fact 5); its meta line's `first_at` is null, and orq takes that read as not measured. A missing or failing `shipcraft` must not take the journal's numbers down with it.
- Success signal:
  - With this repository's journal and Shipcraft log, `orq report <this checkout> 017` prints item 019's block and then: lock `2f681901527c` (`feature; merged; redos 0; reviews passed 1, refused 2, error 0; first review approved no; red to merge 45m 37s`), the PR's two other locks marked `(not recorded for this item)`, and `shipcraft pr 24: review rounds 3, changes requested 2, first round approved no`.
  - With `shipcraft` not on PATH in a Shipcraft project, each item says `shipcraft: not measured: shipcraft is not installed or not on PATH`, and the exit is 0.
  - With no `.shipcraft.toml`, stdout and stderr are byte for byte item 019's, and no `shipcraft` runs.
- Out of this item: see Limits.
- Process:
  - The RED session writes three new test files, one fixture in two copies (one per crate), and the stubs: the core types with their fields, every builder and accessor in full; `Numbers::with_delivery` returns `self` unchanged; `Numbers::delivery` returns the field (`None` from `Numbers::of`); `report_numbers` returns `Err(Refusal::new("orq", "stub", "stub", "stub"))`; the trait `ShipcraftReport` in full. In the adapter, `ShipcraftCli::delivery` returns `Err(ToolError::Failed { what: "stub".into(), detail: "stub".into() })`. `orq-cli` stays as it is until the GREEN. No new crate, no `Cargo.toml`, `Cargo.lock` or blueprint change.
  - It may stop without committing. orq then runs `shipcraft red` and commits `test: RED for item 041` (item 006). If the RED commits, the tests, the fixture, the stubs and the lock go in one commit. This item is a feature, not a fix: a plain `shipcraft red` is right.
  - The RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings` before `shipcraft red` (AGENTS.md).
- Precondition: no line of this file's header (before the first `## ` heading) starts with `Fixes release:` or `Reported at:` (item 040's reader). The GREEN does not edit this file.

## Measured for this item

Checked on 2026-12-08 on macOS (Darwin 27.2.0) with shipcraft 2.97.0 (db70f608245d). In this checkout only reads ran: `shipcraft report --json` (the hashes of every file under `.git/shipcraft` were the same before and after, and `git status` stayed clean) and `python3` reads of the journal. Facts 3, 5, 6 and 8 ran in a throwaway clone and a throwaway repository under the session's scratch folder, deleted afterwards. No agent ran.

1. `shipcraft report --json` printed 126 JSON lines in 1.03 s, exit 0, nothing on stderr. Line 1 is `{"kind":"meta",…}`. The kinds first appear in this order: `meta`, `lock`, `day`, `size`, `reds`, `reds_week`, `review`, `merged_pr`, `week`, `size_bucket`, `limit`, `dora`. There are 49 `lock` lines and 56 `merged_pr` lines. The parse below does not depend on the order of the lines after line 1, so the fixture `FX` puts its `merged_pr` lines before a `review` line.
2. Keys and types, over every line of fact 1:
   - `meta`: `ci`, `first_at`, `hook`, `kind`, `last_at`. There is no `version` or `schema` key.
   - `lock`: `change_kind` (string: `feature` 47 times, `fix` 2), `ci` (object), `close_at` (integer), `close_to_merge`, `merge_at`, `red_at`, `red_to_close`, `red_to_merge`, `waiting` (integer seconds or null), `errors` and `redos` (integer), `first_review_approved` (bool or null), `fixes_release` (string or null), `hook` and `refusals` (object), `kind`, `lock` (12 hex digits), `reported_at` (null in every line), `reviews` (object with integers `error`, `passed`, `refused`), `state` (string: `merged` 47, `merge_not_observed` 1, `closed` 1), `unobserved` (list of strings).
   - `merged_pr`: `changes_requested` and `rounds` (integer), `first_round_approved` (bool or null), `kind`, `locks` (list of lock ids; `[]` in 22 of the 56 lines), `markers` (object or null), `merge_at` (integer), `pr` (integer), `product_lines` and `red_to_merge` (integer or null), `week` (string).
3. Where it runs and what it needs. In a linked worktree of a clone (with the real run log copied into the clone's `.git/shipcraft`), the `lock` and `merged_pr` lines were the same as in the main checkout: Shipcraft reads the repository's one run log. With `PATH` holding only a link to git, the output was the same: no `gh` call. In a git repository with no `.shipcraft.toml`, and in a folder that is not a git repository (with or without a `.shipcraft.toml` holding `x`), it printed a `meta` line and a `dora` line, exit 0.
4. The join on this repository. The journal's 104 lines hold 23 items. Item 014 recorded no lock. Each of the other 22 recorded one `lock` value of the form `.shipcraft/locks/<id>.json`, and each `<id>` has a `lock` line and exactly one `merged_pr` line whose `locks` holds it. Item 017's lock `2f681901527c` is in PR 24 with `607770c8f440` and `dd9d9491528a`, which no journal row names (item 019 fact 2: rounds run by hand). Item 031's lock `acf9929eea0f` is the second of PR 46's three locks. Redos: `1` for items 026, 037 and 039, `0` for the others.
5. A fresh clone with no run log (`.git/shipcraft` absent): exit 0, 48 `lock` lines, no `merged_pr` line. Lock `2f681901527c` there: `state` `merge_not_observed`, `redos` 0, reviews all 0, `first_review_approved` null, `red_to_merge` null, `unobserved` `["red","close"]`. Nothing was written: `.git/shipcraft` still did not exist afterwards. Its meta line, re-run during the revision, was exactly `{"ci":{"count":0,"p50":null,"p90":null,"refusals":{}},"first_at":null,"hook":{"count":0,"p50":null,"p90":null,"refusals":{}},"kind":"meta","last_at":null}`; this checkout's has `"first_at":1796501371` (`FX` line 1).
6. `--since shipcraft-orchestrator-v0.14.0` changed only line 126, the `dora` line; every `lock` and `merged_pr` line was the same. `--since nope` and `--since` with no value printed `shipcraft: error: invalid arguments: report --json --since nope; usage: …` on stderr over several lines, exit 2. Its first line is `shipcraft: error: invalid arguments: report --json --since nope; usage: shipcraft --version | shipcraft init [--lang python|node|go] [--github]`. A failing `shipcraft report --json` was not found any other way: it exits 0 without a repository and without a config (fact 3).
7. `shipcraft report --findings --json` ran once in the clone and printed `{"kind":"findings_not_read","reason":"gh failed"}`, exit 0: it calls `gh`. `--github` was not run. orq passes neither.
8. A Python model of the Behavior below (parse, join, text and JSON), run on the fixture `FX` as written in this file with the locked fixtures `journal-real.jsonl` (item `017`) and `journal-numbers.jsonl`, printed exactly the four lines of `INS_REAL`, the lines of `INS_E901` and `INS_E902`, the JSON objects `SC_REAL` and `SC_E`, and `DFX` with skipped `[7, 8, 9]`. It also gave criterion 7's results, each listed replacement occurring once in its line. On this repository's journal and fact 1's output it printed `shipcraft: not measured: orq recorded no lock for this item` for item 014 and, for the items it printed through 025, one measured lock line and one `shipcraft pr` line each (item 017 with two extra locks); fact 4's join covers the rest. The same model, given `J` and `D` as dictionaries, printed exactly the blocks `INS_017` to `INS_060`. Criterion 4's lines and criterion 3's reasons were written by hand from the rules, as item 019 fact 12 did for some of its values. The revision after the four reviews changed some texts and inputs, and derived these by hand from the rules, not through the model: the label ` (not recorded for this item)`, the no-line and no-PR reasons, the exit details of criteria 3, 8 and 11, criterion 7's new inputs and its skipped list, and criterion 10's `FXV` and `FXN` values.
9. The locked cases of item 019 that pin output (`crates/orq-cli/tests/report.rs`): criterion 9 compares stdout with `TEXT_E` and stderr with the skipped-line notices exactly; criterion 10 compares stdout with `TEXT_REAL_017` exactly and stderr with empty; criterion 11 compares `items[1]` with an exact object and `items` of the filtered run with `[items[0]]`, and checks the top-level keys `schema`, `version`, `journal`, `skipped_lines` and `not_measured` one by one (no whole-document compare). Every one of them runs `orq` with `PATH` = the case's `tools` folder, which holds only git, in a project whose commit holds `a.txt`, `b c.txt`, `old.txt` and `.gitignore`: no `.shipcraft.toml`. The core's locked `numbers.rs` compares `Numbers::of(..).to_string()` exactly and `journal_numbers(..)` with `Ok(Numbers::of(..))`, with fakes of `VcsDirs` and `JournalReader` only.
10. Names. `grep -w` over `crates/*/src` and `crates/*/tests` at b8d43ed finds none of `LockDelivery`, `PrDelivery`, `DeliveryRead`, `ShipcraftReport`, `LockJoin`, `ItemDelivery`, `DeliveryNumbers`, `report_numbers` and `parse_report`, and `orq-core` has no `delivery` module. `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` (scratch target folder) passed at b8d43ed.
11. Dependencies. `orq-core` has no dependency, and the blueprint gives its layer `external = []`. `orq-adapter-shipcraft` already depends on `serde_json = "1"` and `toml`. `orq-cli` depends on both crates and on `serde_json`.

## Choices

1. The join, by lock id.
   - A recorded lock is each value of the item's `locks()` (item 019: the `lock` of its start and end rows, each once, in file order). Its id is the text between `.shipcraft/locks/` and `.json` when the value is exactly `.shipcraft/locks/<id>.json` and `<id>` is not empty and holds no `/`. Any other value is "not a lock path" and is not joined.
   - A recorded id with a `lock` line is measured; without one it is "not measured: shipcraft report has no line orq reads for this lock" (a lock of another clone, a lock Shipcraft left out, or a line of it that orq skipped; the skipped-line notice names that line).
   - The item's pull requests are the `merged_pr` lines whose `locks` hold one of its recorded ids, in Shipcraft's order, each once. Their other locks follow the recorded ones, in each PR's order, each once, marked "not recorded for this item" (it may be recorded for another item: orq does not look). So a lock Shipcraft knows and orq does not is shown when it shares a merged PR with the item, and is otherwise left out (it belongs to another item, or to work done without orq).
   - An item with no recorded lock says so. An item with recorded locks and no merged PR says "no merged pull request with these locks" (open, closed but not merged, or merged where this machine's run log did not see it).
   - Reasons: Shipcraft keys its lines by lock and PR, never by item. orq's journal is the only place that ties a lock to an item (item 019 Limits). The PR is the unit of review rounds (fact 2), and it is the only place the locks run by hand show up (fact 4).
2. What is shown.
   - Per lock: change kind (a `fix` shows its release, or "an unknown release" for a bare `--fix`), state, redos, reviews passed, refused and error, first-review approval (`yes`, `no`, `unknown`), red to merge (as item 019's `duration_text`, or `unknown`), and `unobserved` when not empty.
   - Per PR: review rounds, changes requested, first-round approval, red to merge and its locks.
   - Null is printed `unknown`, never `0`. A read whose meta line records no run (fact 5) is not measured as a whole (choice 4), so a clone's zeros never read as measured; `unobserved` is still printed per lock.
   - Not shown: `ci`, `hook`, `errors`, `refusals`, `waiting`, `red_to_close`, `close_to_merge`, `product_lines`, `markers` and the other kinds. A later item can add them under `"version": 1`.
3. When Shipcraft's numbers cannot be read.
   - No `.shipcraft.toml` in the project: orq runs nothing. The text and stderr are item 019's, byte for byte. The JSON's `"shipcraft"` says `"used": false` with the reason. ADR-003 leaves projects without Shipcraft out of scope, and the adapter's `roles()` treats the file the same way.
   - `shipcraft` not on PATH, a refusal, a failing exit, a first line that is not a `meta` line, a meta `version` orq does not read, a meta `first_at` that is null, or `lock` (or `merged_pr`) lines none of which orq reads: the whole read is not measured. Each item prints `  shipcraft: not measured: <reason>`. The exit stays 0, and the journal's numbers are printed as before.
   - A refusal's first line is the reason. Its full text goes to stderr, verbatim, through the notices (open decision (f)).
   - The first line must be the meta line, with no blank or banner line before it. This is strict on purpose: a changed output is then not measured rather than misread.
   - When no `lock` line is read although some exist, every lock would say "no line orq reads" for the wrong reason, with one notice per line. So that read is not measured as a whole, with the first such line's number. The same holds for `merged_pr` lines.
   - A line that is not JSON, is not an object, has no string `kind`, or is a `lock` or `merged_pr` line without one of the keys orq reads with its type, is skipped and listed by number, like the journal's skipped lines. A second `lock` line with an id already read, or a second `merged_pr` with a number already read, is skipped too: the first wins. Other kinds and other keys are ignored, so Shipcraft can add them.
   - Reasons: item 019 (choice 11) refuses only when the journal is missing, because the command has nothing to read. Shipcraft's numbers are beside it, so their failure is a line, never a refusal.
4. Version and run log. The real `meta` line has no `version` (fact 2). orq reads a meta line with no `version` key or with `"version": 1`. Any other value is not measured, with the value in the reason. orq does not run `shipcraft --version`: a second process for a number that only names the build, not the format. Then `first_at`: `null` means Shipcraft recorded no run on this machine (fact 5), so its redos and review counts are zeros nobody observed, and the read is not measured. Any other value, or no `first_at` key, is read. The version is checked first.
5. Where the code lives (ADR-004).
   - `orq-core`: the plain types (`LockDelivery`, `PrDelivery`, `DeliveryRead`), the port `ShipcraftReport`, the join (`Numbers::with_delivery`), the joined types, the text and the notices, and `report_numbers`. No new dependency.
   - `orq-adapter-shipcraft`: `ShipcraftCli`'s `delivery`, which checks for `.shipcraft.toml`, runs the program and decodes the lines with `serde_json` (already its dependency) in a private `parse_report`. The adapter owns the format rules: the meta line, the version, `first_at`, the keys and types read, first-wins and the none-read rule. The core owns the join, the reasons, the text and the JSON values.
   - This departs from the task's "pure parsing in core" (open decision (d)): the core has `external = []` and no JSON decoder, and every JSON format orq reads is decoded in its adapter (the journal, `gh`, the agents, `ShipcraftFix::ci_record`). `parse_report` stays private, like every parser of the adapters (`parse_status`, `parse_roles`); its tests reach it through `delivery()` with a fake that prints a file.
   - `orq-cli`: calls `report_numbers` with `ShipcraftCli::new(<project>)`, and writes the `"shipcraft"` key from the core's getters.
   - `journal_numbers` keeps its exact calls (a locked case pins them), so the new call is in a new function. `ShipcraftRead` and `JournalReader` never gain a required method, so the port is a new trait.
6. One call. `report_numbers` runs `shipcraft report --json` at most once, after the journal was read and the item found. A refusal of the journal runs nothing. With an item filter, Shipcraft still prints every line, and orq joins only the items shown.
7. The JSON. One top-level key `"shipcraft"`, always present when the CLI runs, with one entry per item of `"items"`, in the same order. The version stays 1 (item 019's rule: keys are added under version 1). Shipcraft's values are kept as read; the text drops control characters, as item 019's text does. `red_to_merge` keeps Shipcraft's name and unit (seconds), unlike item 019's `wall_ms`.
8. The text. The Shipcraft lines of an item come right after its `  human minutes: not measured` line, so item 019's block is unchanged above them. The skipped-line notices of Shipcraft's output go to stderr after the journal's, in both modes.
9. Flags. orq runs `shipcraft report --json` and nothing more. `--since` changes only the `dora` line (fact 6), and orq filters by its own items. `--github` reaches GitHub. `--findings` runs `gh` (fact 7). None of them adds a number this item shows.
10. The Area line is `report, shipcraft, cli`. The task gave `report, shipcraft`; `cli` is added for `orq-cli`'s change and its new test file, as items 037 to 040 do.
11. The milestone is 0.1 Pilot. The roadmap's idea "Numbers per item" ("Rounds of RED, CI and review per item") is under 0.1, and item 019, which this item completes, is 0.1. Its number comes after the 0.2 items only because it was planned later (open decision (g)).

## Behavior

### Types (`orq-core`, pure)

- `LockDelivery::new(lock, change_kind, state)` has `fixes_release()` `None`, `redos()` 0, `reviews()` `(0, 0, 0)` (passed, refused, error), `first_review_approved()` `None`, `red_to_merge()` `None` (seconds) and `unobserved()` empty. Each `with_…` sets its value.
- `PrDelivery::new(pr, locks, rounds, changes_requested)` has `first_round_approved()` `None` and `red_to_merge()` `None`. Each `with_…` sets its value.
- `DeliveryRead::new(locks, prs, skipped)` keeps them as given.

### `Numbers::with_delivery(read)` (`orq-core`, pure)

The journal's part of the `Numbers` does not change. `delivery()` is `None` from `Numbers::of`, and `Some(<DeliveryNumbers>)` after `with_delivery`. A later call replaces an earlier one:

- `Ok(None)`: `used()` false, `measured()` false, `reason()` `Some("the project has no .shipcraft.toml, so orq did not run shipcraft report")`, `skipped()` empty, `items()` empty.
- `Err(e)`: `used()` true, `measured()` false, `reason()` `Some(<R>)`, `skipped()` empty, and `items()` one `ItemDelivery` per item of the `Numbers`, in order, each with `not_measured()` `Some(<R>)`, no lock and no PR. `<R>` is:
  - `Missing { program }`: `<program> is not installed or not on PATH`;
  - `Refused(r)`: the first line of `r.text()` (`<by> refused: <what>`); its full text goes to the notices (below);
  - `Failed { what, detail }`: `<what> failed: <detail>`;
  - then each line break becomes one space as `Refusal::new` does (lines trimmed, blank ones dropped), and every other control character but tab is dropped.
- `Ok(Some(read))`: `used()` true, `measured()` true, `reason()` `None`, `skipped()` = `read.skipped()`, and `items()` one `ItemDelivery` per item, in order:
  - The id of a lock is taken from `read.locks()` by the first entry with that `lock()`; a later entry with the same id is never used. The same holds for `read.prs()` by `pr()`.
  - No recorded lock: `not_measured()` `Some("orq recorded no lock for this item")`, no lock, no PR.
  - Else `not_measured()` `None`, and `locks()`:
    - first one `LockJoin` per recorded lock, in `locks()` order: an id with a line gives `lock()` = the id, `recorded()` true, `row()` `Some`, `not_measured()` `None`; an id with no line gives `row()` `None` and `not_measured()` `Some("shipcraft report has no line orq reads for this lock")`; a value that is not a lock path gives `lock()` = the value as recorded, `row()` `None` and `not_measured()` `Some("not a lock path of the form .shipcraft/locks/<id>.json")`;
    - then, for each of the item's PRs in order, each of its `locks()` not listed yet, in order, with `recorded()` false and `row()` and `not_measured()` as above.
  - `prs()`: the PRs (first entry per number) whose `locks()` hold one of the recorded ids, in `read.prs()` order.

`Numbers::notices()` is item 019's list, then, when the read was `Err(Refused(r))`, each line of `r.text()` in order, as given, with its control characters but tab dropped; then, when `delivery()` is `Some`, one `orq: shipcraft report: skipped line <n>: not a line orq reads` per entry of its `skipped()`, in order.

### The text (`impl Display for Numbers`)

With `delivery()` `None`, or with `used()` false, the text is item 019's, byte for byte. Otherwise each item's block is followed, right after its `  human minutes: not measured` line, by its Shipcraft lines:

- `not_measured()` `Some(r)`: one line `  shipcraft: not measured: <r>`.
- Else one line per `LockJoin`: `  shipcraft lock <lock>` then ` (not recorded for this item)` when `recorded()` is false, then `: `, then:
  - with no row: `not measured: <not_measured>`;
  - with a row: `<kind>; <state>; redos <n>; reviews passed <p>, refused <r>, error <e>; first review approved <yn>; red to merge <d>`, then `; unobserved <steps joined by ", ">` when `unobserved()` is not empty. `<kind>` is `fix of <fixes_release>` when `change_kind()` is exactly `fix` and the release is `Some`, `fix of an unknown release` when it is `fix` and `None`, else `change_kind()`. `<yn>` is `yes`, `no` or `unknown` (`None`). `<d>` is `duration_text(<secs> × 1000)` (saturating), or `unknown`.
- Then one line per PR: `  shipcraft pr <n>: review rounds <rounds>, changes requested <c>, first round approved <yn>; red to merge <d>; locks <locks joined by ", ">`.
- When `prs()` is empty: `  shipcraft pr: not measured: shipcraft report lists no merged pull request with these locks (not merged, or merged where this machine's run log did not see it)`.

Every text taken from Shipcraft or the journal (lock, kind, release, state, steps, locks, reason) has its control characters but tab dropped, as item 019's text does. Nothing else of the text changes: the header lines and the eight `not measured:` lines are item 019's.

### `report_numbers` (`orq-core`)

`report_numbers(project, item, dirs, reader, shipcraft)`: `journal_numbers(project, item, dirs, reader)`; on `Err`, that refusal, and `shipcraft` is not called. On `Ok(numbers)`: `shipcraft.delivery()` is called once, and the result is `Ok(numbers.with_delivery(<what it returned>))`.

### `parse_report` (`orq-adapter-shipcraft`, private, pure)

`parse_report(stdout)` is a private function of the adapter. Its tests reach it through `delivery()` (criteria 6 and 7).

- Lines split at `\n`, numbered from 1. Line 1 must be a JSON object whose `kind` is `"meta"`; else `Failed { what: "shipcraft report", detail: "its first line is not a meta line" }` (also for an empty stdout, and for a blank first line).
- The meta line's `version`: absent, or the integer 1, is read. Any other value is `Failed { what: "shipcraft report", detail: "its meta line has version <v>; this orq reads lines with no version or version 1" }`, where `<v>` is the value as `serde_json` writes it compactly (`2`, `"1"`).
- Then the meta line's `first_at`: `null` is `Failed { what: "shipcraft report", detail: "its meta line's first_at is null: shipcraft recorded no run on this machine, so its redos and review counts were not observed" }`. Any other value, or no `first_at` key, is read.
- Each later line: an empty line is ignored. A line that is not JSON, not an object, or has no string `kind` is skipped. `kind` `lock` and `merged_pr` are read as below; any other kind (a second `meta` too) is ignored.
- A `lock` line is read when it has: `lock` a non-empty string; `change_kind` and `state` strings; `redos` an integer from 0 to `u32::MAX`; `reviews` an object whose `passed`, `refused` and `error` are integers from 0 to `u32::MAX`; `first_review_approved` a bool or null; `fixes_release` a string or null; `red_to_merge` an integer from 0 to `u64::MAX` or null; `unobserved` a list of strings. Each of these keys must be present. Other keys are ignored. A line that fails any of this is skipped, and so is a `lock` line whose id was already read. A skipped line registers no id.
- A `merged_pr` line is read when it has: `pr` an integer from 0 to `u64::MAX`; `locks` a list of strings; `rounds` and `changes_requested` integers from 0 to `u32::MAX`; `first_round_approved` a bool or null; `red_to_merge` an integer from 0 to `u64::MAX` or null. The same rules hold, and a repeated `pr` is skipped.
- A float (`2737.5`) or a negative number is not an integer here.
- None read. When at least one line has `kind` `lock` and none of them is read: `Failed { what: "shipcraft report", detail: "orq reads none of its lock lines; the first is line <n>" }`, `<n>` the first such line. Else the same for `merged_pr`: `"orq reads none of its merged_pr lines; the first is line <n>"`.
- Result: `DeliveryRead::new(<lock lines read, in order>, <merged_pr lines read, in order>, <skipped line numbers, ascending>)`.

### `ShipcraftCli` as `ShipcraftReport` (`orq-adapter-shipcraft`)

`delivery()`:

1. `<project>/.shipcraft.toml` (the path as `Path::join` gives it), through `std::fs::metadata`, which follows links: not found (a dangling link too) is `Ok(None)`, and nothing runs. A path that is not a file is `Failed { what: ".shipcraft.toml", detail: "<path> is not a file" }`, as `roles()` would fail on it. Any other error is `Failed { what: ".shipcraft.toml", detail: "cannot read <path>: <the io error>" }`. Nothing runs in either case.
2. It runs `<program> report --json`, two arguments, in `<project>`, with stdin null and stdout and stderr captured. Nothing else: no `--since`, `--github` or `--findings` (choice 9), and no session marker (item 036's marker is for `shipcraft pr` only).
3. The program not found: `Missing { program: <the program as given> }`. Any other spawn error: `Failed { what: "shipcraft report", detail: "cannot run <program>: <the io error>" }`.
4. Exit 0: `parse_report(<stdout, lossy UTF-8>)`. stderr is ignored.
5. Exit 1 with a refusal on stderr (from its `shipcraft refused:` line, as `status()` reads it): `Refused(<that refusal>)`. Exit 1 without one: `Failed { what: "shipcraft report", detail: "exited with 1 without a refusal; stderr: <stderr, trim_end>" }`.
6. Any other exit: `"exited with <code>; stderr: <stderr, trim_end>"`. A signal: `"ended by a signal; stderr: <stderr, trim_end>"`. These are `status()`'s words, with the whole stderr; the core folds its line breaks (above).

### The command line

- `orq report …` parses its arguments as item 019 says; the usage line is unchanged.
- It calls `report_numbers(<project>, <item>, &GitCli::new(<project>), &JournalFiles::new(), &ShipcraftCli::new(<project>))`. A refusal is item 019's: stderr, exit 1, nothing on stdout.
- With the `Numbers`: each line of `notices()` goes to stderr. Then the text, or the JSON, on stdout, as item 019 says. Exit 0.
- The JSON document is item 019's version 1 document with one more top-level key:

```text
"shipcraft": {
  "used": <bool>,
  "measured": <bool>,
  "reason": <text> | null,
  "skipped_lines": [<n>, …],
  "items": [<delivery item>, …]          (one per entry of "items", in the same order; [] when "used" is false)
}
<delivery item> = {"item": <id>, "not_measured": <text> | null, "locks": [<lock>, …], "prs": [<pr>, …]}
<lock> = {
  "lock": <text>, "recorded": <bool>, "not_measured": <text> | null,
  "change_kind": <text> | null, "fixes_release": <text> | null, "state": <text> | null,
  "redos": <n> | null, "reviews": {"passed": <n>, "refused": <n>, "error": <n>} | null,
  "first_review_approved": <bool> | null, "red_to_merge": <n> | null, "unobserved": [<text>, …] | null
}
<pr> = {"pr": <n>, "locks": [<text>, …], "rounds": <n>, "changes_requested": <n>, "first_round_approved": <bool> | null, "red_to_merge": <n> | null}
```

A `<lock>` with no row has every key from `"change_kind"` on null. `"red_to_merge"` is in seconds, as Shipcraft writes it. A refusal's `"reason"` is its first line; its full text is on stderr. Texts are as read (serde_json escapes control characters). No object under `"items"` changes.

## Limits and open points for later items (not tested here)

- No timeout on `shipcraft report`: it took 1.03 s here (fact 1). A hung `shipcraft` hangs `orq report`, as a hung `shipcraft status` hangs `orq run` today (open decision (e)). `orq report` now always costs that one run in a Shipcraft project, even with an item filter.
- Shipcraft's numbers come from this machine's run log (Shipcraft says "runs recorded on this machine only"). A clone with no run log has a meta `first_at` of null (fact 5), so the whole read is not measured. A machine whose run log holds some runs but not a lock's shows that lock with `unobserved` steps; its zeros are Shipcraft's, and the `unobserved` suffix is the only cue.
- The join needs a lock in both places. 22 of the 56 `merged_pr` lines of fact 1 list no lock (a PR with no `shipcraft red`, for example a mechanical change), so an item delivered that way shows `orq recorded no lock` or `no merged pull request with these locks`, never its PR's rounds. A join by PR number or branch is a later item.
- Two items whose locks share a PR both show that PR. Do not sum PR rounds across items.
- A recorded lock is joined only in its exact relative form `.shipcraft/locks/<id>.json` (all 22 real values are). An absolute path is "not a lock path".
- A warning Shipcraft prints on stderr with exit 0 is not shown.
- A lock Shipcraft knows and orq does not is shown only through a merged PR it shares with an item. Locks of an open PR run by hand are not shown. Items delivered without `orq run` are not listed (item 019's third "not measured" line).
- A project whose config is named otherwise than `.shipcraft.toml` (for example `.sc2.toml`) gets no Shipcraft numbers, as `roles()` reads no roles from it (open decision (h)). A subfolder of a checkout never gets this far: `git rev-parse` refuses it first (item 019 fact 14).
- Item 019's fourth and eighth `not measured:` lines stay as they are, though the Shipcraft lines now show review rounds, redos and red to merge. Locked text and the JSON `not_measured` array pin both; a later version may reword them, which changes locked text.
- `reported_at` is not shown: every real line has `null` (fact 2), so its type is not measured. `ci`, `hook`, `waiting`, `refusals`, `product_lines` and the per-week kinds are not shown either (choice 2).
- The review numbers are Shipcraft's: `reviews` per lock counts review runs while the lock was the PR's (PR 24: 2, 1 and 0 refusals over its three locks), and `rounds` per PR counts review runs of the PR. They differ, and orq prints both as given. orq's own "fix rounds" (item 019) stay a third, different count.
- Human minutes stay not measured (item 019 choice 8). `first_at`, `merge_at` and `waiting` have no person on either end.
- `--since`, `--github` and `--findings` are not used (choice 9).
- spec-04's Behavior line for `orq report` changes in this item's PR to add "and, beside each item, Shipcraft's lock and pull request numbers from `shipcraft report --json`, joined by lock (item 041)"; its JSON criterion adds "and the top-level `shipcraft` key (item 041)". The roadmap bullet "Rounds of RED, CI and review per item" is then covered for review rounds and redos; CI rounds stay open, because `ci` is not shown.
- The live check, by hand, after the GREEN, recorded in this item's PR: `orq report <this checkout> 017` and `--json` (compare with fact 4 and `INS_REAL`), with `shasum` of `.git/orq/journal.jsonl` and of every file under `.git/shipcraft` before and after (unchanged); the same with `PATH` lacking `shipcraft` (each item `not measured`, exit 0). No other live check is needed: every other rule is pure or runs a fake.

## Frozen interface

```rust
// orq-core: the six types, the port and `report_numbers` in a new module `delivery`, re-exported
// by the crate root. The field `delivery: Option<DeliveryNumbers>`, `with_delivery`, `delivery()`,
// and the `Display` and `notices` changes go in `numbers.rs`; its private `shown` becomes `pub(crate)`.

/// One `"kind":"lock"` line of `shipcraft report --json` (item 041).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockDelivery { /* private */ }
impl LockDelivery {
    /// No release, redos 0, reviews (0, 0, 0), approval and red to merge unknown, nothing unobserved.
    pub fn new(lock: &str, change_kind: &str, state: &str) -> LockDelivery;
    pub fn with_fixes_release(self, release: &str) -> LockDelivery;
    pub fn with_redos(self, redos: u32) -> LockDelivery;
    pub fn with_reviews(self, passed: u32, refused: u32, error: u32) -> LockDelivery;
    pub fn with_first_review_approved(self, approved: bool) -> LockDelivery;
    /// Seconds.
    pub fn with_red_to_merge(self, secs: u64) -> LockDelivery;
    pub fn with_unobserved(self, steps: &[&str]) -> LockDelivery;
    pub fn lock(&self) -> &str;
    pub fn change_kind(&self) -> &str;
    pub fn fixes_release(&self) -> Option<&str>;
    pub fn state(&self) -> &str;
    pub fn redos(&self) -> u32;
    /// (passed, refused, error)
    pub fn reviews(&self) -> (u32, u32, u32);
    pub fn first_review_approved(&self) -> Option<bool>;
    pub fn red_to_merge(&self) -> Option<u64>;
    pub fn unobserved(&self) -> &[String];
}

/// One `"kind":"merged_pr"` line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrDelivery { /* private */ }
impl PrDelivery {
    /// First-round approval and red to merge unknown.
    pub fn new(pr: u64, locks: &[&str], rounds: u32, changes_requested: u32) -> PrDelivery;
    pub fn with_first_round_approved(self, approved: bool) -> PrDelivery;
    /// Seconds.
    pub fn with_red_to_merge(self, secs: u64) -> PrDelivery;
    pub fn pr(&self) -> u64;
    pub fn locks(&self) -> &[String];
    pub fn rounds(&self) -> u32;
    pub fn changes_requested(&self) -> u32;
    pub fn first_round_approved(&self) -> Option<bool>;
    pub fn red_to_merge(&self) -> Option<u64>;
}

/// What the adapter read from `shipcraft report --json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeliveryRead { /* private */ }
impl DeliveryRead {
    pub fn new(locks: Vec<LockDelivery>, prs: Vec<PrDelivery>, skipped: Vec<u64>) -> DeliveryRead;
    pub fn locks(&self) -> &[LockDelivery];
    pub fn prs(&self) -> &[PrDelivery];
    pub fn skipped(&self) -> &[u64];
}

/// Port: Shipcraft's delivery numbers, read only (item 041). Never gains a required method.
pub trait ShipcraftReport {
    /// `shipcraft report --json` in the project. `Ok(None)` when the project has no
    /// `.shipcraft.toml`: nothing runs.
    fn delivery(&self) -> Result<Option<DeliveryRead>, ToolError>;
}

/// One lock of an item: recorded by orq, or brought in by a joined pull request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockJoin { /* private */ }
impl LockJoin {
    /// The lock id, or the recorded value when it is not a lock path.
    pub fn lock(&self) -> &str;
    /// This item's journal rows recorded it; false when a joined pull request brought it in.
    pub fn recorded(&self) -> bool;
    pub fn row(&self) -> Option<&LockDelivery>;
    /// `None` exactly when `row()` is `Some`.
    pub fn not_measured(&self) -> Option<&str>;
}

/// One item's Shipcraft numbers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemDelivery { /* private */ }
impl ItemDelivery {
    pub fn item(&self) -> &str;
    /// Why nothing is joined: the read failed, or orq recorded no lock.
    pub fn not_measured(&self) -> Option<&str>;
    pub fn locks(&self) -> &[LockJoin];
    pub fn prs(&self) -> &[PrDelivery];
}

/// The report's Shipcraft part (Behavior).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeliveryNumbers { /* private */ }
impl DeliveryNumbers {
    /// False when the project has no `.shipcraft.toml`; nothing ran.
    pub fn used(&self) -> bool;
    pub fn measured(&self) -> bool;
    /// `None` exactly when `measured()` is true.
    pub fn reason(&self) -> Option<&str>;
    pub fn skipped(&self) -> &[u64];
    /// One per item of the `Numbers`, in its order; empty when `used()` is false.
    pub fn items(&self) -> &[ItemDelivery];
}

impl Numbers {
    /// Pure. Joins Shipcraft's read to the items (Behavior). The journal's part is unchanged.
    /// A later call replaces an earlier one.
    pub fn with_delivery(self, read: Result<Option<DeliveryRead>, ToolError>) -> Numbers;
    /// `None` until `with_delivery`.
    pub fn delivery(&self) -> Option<&DeliveryNumbers>;
}
// `Numbers::notices` and `impl Display for Numbers` gain the Shipcraft lines (Behavior);
// with `delivery()` `None` they are item 019's, byte for byte.

/// `orq report`'s reads: the journal, then Shipcraft once (Behavior).
pub fn report_numbers(
    project: &str,
    item: Option<&str>,
    dirs: &dyn VcsDirs,
    reader: &dyn JournalReader,
    shipcraft: &dyn ShipcraftReport,
) -> Result<Numbers, Refusal>;

// orq-adapter-shipcraft (`parse_report` is private, not part of the interface)
impl orq_core::ShipcraftReport for ShipcraftCli { /* Behavior */ }

// orq-cli: `orq report` calls `report_numbers` with `ShipcraftCli::new(<project>)`; the JSON
// document gains the top-level key "shipcraft" and stays "version": 1. Usage lines unchanged.
```

The texts, the notices, the reasons and the JSON are exactly those under Behavior. Every other public item keeps its signature and behavior.

The RED's stubs: the six structs hold their fields, with every builder and accessor written in full (plain data); `ShipcraftReport` in full; `Numbers` gains a private field `delivery: Option<DeliveryNumbers>`, `None` from `Numbers::of`; `delivery()` returns it; `with_delivery` returns `self` unchanged; `Display` and `notices` unchanged; `report_numbers` returns `Err(Refusal::new("orq", "stub", "stub", "stub"))`; `ShipcraftCli::delivery` returns `Err(ToolError::Failed { what: "stub".into(), detail: "stub".into() })`; `orq-cli` unchanged.

Test files, all new. No locked file changes:
- `crates/orq-core/tests/delivery.rs` (criteria 1 to 5);
- `crates/orq-adapter-shipcraft/tests/shipcraft_report.rs` (criteria 6 to 8);
- `crates/orq-cli/tests/report_shipcraft.rs` (criteria 9 to 13), with the locked `fixtures/run_support.rs` only, the locked fixtures `journal-real.jsonl`, `journal-numbers.jsonl` and `shipcraft.toml`, and the new fixture `crates/orq-cli/tests/fixtures/shipcraft-report.jsonl` (`FX`, below);
- the same bytes in `crates/orq-adapter-shipcraft/tests/fixtures/shipcraft-report.jsonl`, read with `include_str!("fixtures/shipcraft-report.jsonl")`. Each crate reads its own copy, as the other shared fixtures are copied.

Test safety (items 006 to 040's rules): every folder is under the case's folder in `CARGO_TARGET_TMPDIR`; setup git commands go through `c.git_at`; `orq` runs through `clean_command` with `PATH` = the case's `tools` folder only (git, and the fake `shipcraft` when a case puts it there), `TMPDIR` the case's `tmp`, and the `GH_*` and `GITHUB_*` variables removed; the real `shipcraft`, `gh`, codex and claude never run; a fake is a `#!/bin/sh` script that uses only shell builtins and absolute `/bin/cat`; the real journal and run log of this checkout are never read by a test.

## Acceptance criteria (countable)

### Names

Defined in `delivery.rs` (no helper is imported from another test file):
- `T(x)` = `Timestamp::parse(&format!("2026-12-06T{x}Z")).unwrap()`.
- `CODEX` = `Role { agent: "codex".into(), model: Some("gpt-6.1-sol".into()), effort: Some("medium".into()) }`; `CLAUDE` = `Role { agent: "claude".into(), model: None, effort: None }`.
- `S(item, phase, n, role, at)` = `AttemptStart::new(AttemptKey::new(item, phase, n), &role, at, "none")`.
- `EN(item, phase, n, at, result)` = `AttemptEnd::new(AttemptKey::new(item, phase, n), at, result)`. The result `Passed` is `AttemptResult::Ok`, imported as `Passed`, never as `Ok` (that would hide `Result::Ok`).
- `RD(path, rows, skipped)` = `JournalRead::new(path, rows, skipped)`, each row written `JournalRow::Start(S(..))` or `JournalRow::End(EN(..))`.
- `LP(id)` = `format!(".shipcraft/locks/{id}.json")`; `.with_lock(LP(x))` below stands for `.with_lock(&LP(x))`.

The lock and PR values. `D` is built from real values of fact 1, but leaves out the real lines of `ea925b199643`, `aa6acb09db07` and `ff68a7b4abca` to test the no-line case; `KNO`, `KDUP`, `P99` and `P24B` are made up.
- `K66` = `LockDelivery::new("66a3beb6a1da", "feature", "closed")`.
- `K2F` = `LockDelivery::new("2f681901527c", "feature", "merged").with_reviews(1, 2, 0).with_first_review_approved(false).with_red_to_merge(2737)`.
- `K60` = `LockDelivery::new("607770c8f440", "feature", "merged").with_reviews(1, 1, 0).with_first_review_approved(false).with_red_to_merge(1052)`.
- `KDD` = `LockDelivery::new("dd9d9491528a", "feature", "merged").with_reviews(1, 0, 0).with_first_review_approved(true).with_red_to_merge(407)`.
- `K0F` = `LockDelivery::new("0f3aa6f2593d", "fix", "merged").with_fixes_release("shipcraft-orchestrator-v0.2.0").with_reviews(1, 1, 0).with_first_review_approved(false).with_red_to_merge(5095)`.
- `KAC` = `LockDelivery::new("acf9929eea0f", "feature", "merged").with_reviews(1, 2, 1).with_first_review_approved(false).with_red_to_merge(2365)`.
- `KNO` = `LockDelivery::new("0123456789ab", "fix", "merge_not_observed").with_redos(2).with_unobserved(&["red", "close"])`.
- `KDUP` = `K2F` with `.with_redos(9)` (a repeat of `2f681901527c`).
- `P24` = `PrDelivery::new(24, &["2f681901527c", "607770c8f440", "dd9d9491528a"], 3, 2).with_first_round_approved(false).with_red_to_merge(2737)`.
- `P37` = `PrDelivery::new(37, &["0f3aa6f2593d", "ea925b199643"], 2, 1).with_first_round_approved(false).with_red_to_merge(5095)`.
- `P46` = `PrDelivery::new(46, &["aa6acb09db07", "acf9929eea0f", "ff68a7b4abca"], 3, 2).with_first_round_approved(false).with_red_to_merge(2365)`.
- `P99` = `PrDelivery::new(99, &["999999999999"], 1, 0)`.
- `P24B` = `PrDelivery::new(24, &["0123456789ab"], 9, 9)` (a repeat of PR 24).

`D` = `DeliveryRead::new(vec![K2F, K60, KDD, K0F, KAC, KNO, KDUP], vec![P24, P37, P46, P99, P24B], vec![7, 8, 9])`.

`J` = `RD("/j/orq/journal.jsonl", <rows>, vec![])` with the rows, in order:
1. `S("017", Red, 1, CODEX, T("10:00:00.000"))`
2. `EN("017", Red, 1, T("10:01:00.000"), Passed).with_lock(LP("2f681901527c"))`
3. `S("014", Green, 1, CLAUDE, T("10:02:00.000"))`
4. `S("034", Red, 1, CODEX, T("10:03:00.000")).with_lock(LP("0f3aa6f2593d"))`
5. `S("031", Green, 1, CLAUDE, T("10:04:00.000")).with_lock(LP("acf9929eea0f"))`
6. `S("050", Red, 1, CODEX, T("10:05:00.000")).with_lock(LP("123456789abc"))`
7. `EN("050", Red, 1, T("10:06:00.000"), Passed).with_lock("locks/x.json")`
8. `S("060", Green, 1, CLAUDE, T("10:07:00.000")).with_lock(LP("0123456789ab"))`

`B` = `Numbers::of(&J, None)` (item 019's numbers of `J`; its text has six `  human minutes: not measured` lines, one per item, in the order 017, 014, 034, 031, 050, 060). `INS(text, blocks)` splits `text` at `\n`, inserts the n-th block's lines right after the n-th line that equals `  human minutes: not measured`, and joins the lines with `\n` again (no newline is added at the end).

The blocks of `J` with `D`:
- `INS_017`:

```text
  shipcraft lock 2f681901527c: feature; merged; redos 0; reviews passed 1, refused 2, error 0; first review approved no; red to merge 45m 37s
  shipcraft lock 607770c8f440 (not recorded for this item): feature; merged; redos 0; reviews passed 1, refused 1, error 0; first review approved no; red to merge 17m 32s
  shipcraft lock dd9d9491528a (not recorded for this item): feature; merged; redos 0; reviews passed 1, refused 0, error 0; first review approved yes; red to merge 6m 47s
  shipcraft pr 24: review rounds 3, changes requested 2, first round approved no; red to merge 45m 37s; locks 2f681901527c, 607770c8f440, dd9d9491528a
```

- `INS_014`: `  shipcraft: not measured: orq recorded no lock for this item`
- `INS_034`:

```text
  shipcraft lock 0f3aa6f2593d: fix of shipcraft-orchestrator-v0.2.0; merged; redos 0; reviews passed 1, refused 1, error 0; first review approved no; red to merge 1h 24m 55s
  shipcraft lock ea925b199643 (not recorded for this item): not measured: shipcraft report has no line orq reads for this lock
  shipcraft pr 37: review rounds 2, changes requested 1, first round approved no; red to merge 1h 24m 55s; locks 0f3aa6f2593d, ea925b199643
```

- `INS_031`:

```text
  shipcraft lock acf9929eea0f: feature; merged; redos 0; reviews passed 1, refused 2, error 1; first review approved no; red to merge 39m 25s
  shipcraft lock aa6acb09db07 (not recorded for this item): not measured: shipcraft report has no line orq reads for this lock
  shipcraft lock ff68a7b4abca (not recorded for this item): not measured: shipcraft report has no line orq reads for this lock
  shipcraft pr 46: review rounds 3, changes requested 2, first round approved no; red to merge 39m 25s; locks aa6acb09db07, acf9929eea0f, ff68a7b4abca
```

- `INS_050`:

```text
  shipcraft lock 123456789abc: not measured: shipcraft report has no line orq reads for this lock
  shipcraft lock locks/x.json: not measured: not a lock path of the form .shipcraft/locks/<id>.json
  shipcraft pr: not measured: shipcraft report lists no merged pull request with these locks (not merged, or merged where this machine's run log did not see it)
```

- `INS_060`:

```text
  shipcraft lock 0123456789ab: fix of an unknown release; merge_not_observed; redos 2; reviews passed 0, refused 0, error 0; first review approved unknown; red to merge unknown; unobserved red, close
  shipcraft pr: not measured: shipcraft report lists no merged pull request with these locks (not merged, or merged where this machine's run log did not see it)
```


(Each line of these blocks starts with exactly two spaces.)

`FX` is the fixture `shipcraft-report.jsonl`: these 12 lines, each ending in `\n`. Lines 1 to 6 and 10 to 12 are real lines of fact 1, unchanged; line 8 is line 3 with `"redos":0` written `"redos":9`.

```text
{"ci":{"count":82,"p50":36.6305,"p90":114.646,"refusals":{"suite-red":2}},"first_at":1796501371,"hook":{"count":185,"p50":9.413,"p90":26.118,"refusals":{}},"kind":"meta","last_at":1796759956}
{"change_kind":"feature","ci":{"count":0,"p50":null,"p90":null,"refusals":{}},"close_at":1796507909,"close_to_merge":null,"errors":0,"first_review_approved":null,"fixes_release":null,"hook":{"count":2,"p50":0.55,"p90":0.732,"refusals":{}},"kind":"lock","lock":"66a3beb6a1da","merge_at":null,"red_at":1796507885,"red_to_close":24,"red_to_merge":null,"redos":0,"refusals":{},"reported_at":null,"reviews":{"error":0,"passed":0,"refused":0},"state":"closed","unobserved":[],"waiting":null}
{"change_kind":"feature","ci":{"count":3,"p50":37.293,"p90":46.856,"refusals":{}},"close_at":1796598021,"close_to_merge":2178,"errors":0,"first_review_approved":false,"fixes_release":null,"hook":{"count":2,"p50":19.429499999999997,"p90":19.43,"refusals":{}},"kind":"lock","lock":"2f681901527c","merge_at":1796600199,"red_at":1796597462,"red_to_close":559,"red_to_merge":2737,"redos":0,"refusals":{"changes-requested":2,"review-changes-requested":2},"reported_at":null,"reviews":{"error":0,"passed":1,"refused":2},"state":"merged","unobserved":[],"waiting":213}
{"change_kind":"feature","ci":{"count":2,"p50":42.0745,"p90":46.856,"refusals":{}},"close_at":1796599273,"close_to_merge":926,"errors":0,"first_review_approved":false,"fixes_release":null,"hook":{"count":2,"p50":27.6025,"p90":35.827,"refusals":{}},"kind":"lock","lock":"607770c8f440","merge_at":1796600199,"red_at":1796599147,"red_to_close":126,"red_to_merge":1052,"redos":0,"refusals":{"changes-requested":1,"review-changes-requested":1},"reported_at":null,"reviews":{"error":0,"passed":1,"refused":1},"state":"merged","unobserved":[],"waiting":213}
{"change_kind":"feature","ci":{"count":1,"p50":46.856,"p90":46.856,"refusals":{}},"close_at":1796599919,"close_to_merge":280,"errors":0,"first_review_approved":true,"fixes_release":null,"hook":{"count":2,"p50":28.163999999999998,"p90":37.16,"refusals":{}},"kind":"lock","lock":"dd9d9491528a","merge_at":1796600199,"red_at":1796599792,"red_to_close":127,"red_to_merge":407,"redos":0,"refusals":{},"reported_at":null,"reviews":{"error":0,"passed":1,"refused":0},"state":"merged","unobserved":[],"waiting":213}
{"change_kind":"fix","ci":{"count":2,"p50":41.598,"p90":45.371,"refusals":{}},"close_at":1796670898,"close_to_merge":4852,"errors":0,"first_review_approved":false,"fixes_release":"shipcraft-orchestrator-v0.2.0","hook":{"count":2,"p50":20.625500000000002,"p90":22.994,"refusals":{}},"kind":"lock","lock":"0f3aa6f2593d","merge_at":1796675750,"red_at":1796670655,"red_to_close":243,"red_to_merge":5095,"redos":0,"refusals":{"changes-requested":1,"review-changes-requested":1},"reported_at":null,"reviews":{"error":0,"passed":1,"refused":1},"state":"merged","unobserved":[],"waiting":4222}
not json
{"change_kind":"feature","ci":{"count":3,"p50":37.293,"p90":46.856,"refusals":{}},"close_at":1796598021,"close_to_merge":2178,"errors":0,"first_review_approved":false,"fixes_release":null,"hook":{"count":2,"p50":19.429499999999997,"p90":19.43,"refusals":{}},"kind":"lock","lock":"2f681901527c","merge_at":1796600199,"red_at":1796597462,"red_to_close":559,"red_to_merge":2737,"redos":9,"refusals":{"changes-requested":2,"review-changes-requested":2},"reported_at":null,"reviews":{"error":0,"passed":1,"refused":2},"state":"merged","unobserved":[],"waiting":213}
{"kind":"lock","lock":"aaaaaaaaaaaa","state":"merged"}
{"changes_requested":2,"first_round_approved":false,"kind":"merged_pr","locks":["2f681901527c","607770c8f440","dd9d9491528a"],"markers":null,"merge_at":1796600199,"pr":24,"product_lines":1552,"red_to_merge":2737,"rounds":3,"week":"2026-W49"}
{"changes_requested":1,"first_round_approved":false,"kind":"merged_pr","locks":["0f3aa6f2593d","ea925b199643"],"markers":{},"merge_at":1796675750,"pr":37,"product_lines":574,"red_to_merge":5095,"rounds":2,"week":"2026-W50"}
{"changes_requested":18,"kind":"review","most":[{"pr":1,"rounds":3},{"pr":8,"rounds":3},{"pr":11,"rounds":3},{"pr":13,"rounds":3},{"pr":24,"rounds":3}],"prs":58,"rounds":80,"second_round":14,"second_round_share":0.2413793103448276}
```

`DFX` = `DeliveryRead::new(vec![K66, K2F, K60, KDD, K0F], vec![P24, P37], vec![7, 8, 9])`.

The fake `shipcraft` of the adapter and CLI tests is a `#!/bin/sh` script, mode 755, that appends `"$(pwd -P)"` and then `"$*"` as two lines to a log file in the case's folder (`printf '%s\n%s\n' … >> <log>`), then does what the case says (`exec /bin/cat <file>`, or `printf` to stderr and `exit <n>`). `USAGE2` is the real first stderr line of fact 6 with `report --json` in place of `report --json --since nope`: `shipcraft: error: invalid arguments: report --json; usage: shipcraft --version | shipcraft init [--lang python|node|go] [--github]`. `USAGE2B` is the real second line, `     | shipcraft init --lang other --command <cmd> --glob <glob>... [--github]` (five leading spaces). A failing fake prints `USAGE2`, `\n`, `USAGE2B`, `\n` to stderr and exits 2.

### In `orq-core` (`crates/orq-core/tests/delivery.rs`)

1. The join on `J` and `D` (`N` = `B.clone().with_delivery(Ok(Some(D.clone())))`; `DN` = `N.delivery().unwrap()`):
   - `B.delivery()` is `None`. `DN.used()` and `DN.measured()` are true, `DN.reason()` is `None`, `DN.skipped()` is `[7, 8, 9]`, and `DN.items()` has six entries with `item()` `017`, `014`, `034`, `031`, `050`, `060`, in that order.
   - 017: `not_measured()` `None`; `locks()` is, in order, (`2f681901527c`, recorded true, row `Some(K2F)`, not measured `None`), (`607770c8f440`, false, `Some(K60)`, `None`), (`dd9d9491528a`, false, `Some(KDD)`, `None`); `prs()` is `[P24]` (never `P24B`; the row is `K2F`, never `KDUP`).
   - 014: `not_measured()` `Some("orq recorded no lock for this item")`, no lock, no PR.
   - 034: `locks()` (`0f3aa6f2593d`, true, `Some(K0F)`, `None`), (`ea925b199643`, false, `None`, `Some("shipcraft report has no line orq reads for this lock")`); `prs()` `[P37]`.
   - 031: `locks()` (`acf9929eea0f`, true, `Some(KAC)`, `None`), (`aa6acb09db07`, false, `None`, `Some("shipcraft report has no line orq reads for this lock")`), (`ff68a7b4abca`, false, `None`, `Some("shipcraft report has no line orq reads for this lock")`), in that order; `prs()` `[P46]`.
   - 050: `locks()` (`123456789abc`, true, `None`, `Some("shipcraft report has no line orq reads for this lock")`), (`locks/x.json`, true, `None`, `Some("not a lock path of the form .shipcraft/locks/<id>.json")`); `prs()` empty; `not_measured()` `None`.
   - 060: `locks()` (`0123456789ab`, true, `Some(KNO)`, `None`); `prs()` empty. No item's `prs()` holds `P99`.
   - `N.items()`, `N.path()` and `N.skipped()` equal `B`'s.
2. The text and notices of criterion 1's `N`.
   - `N.to_string()` is exactly `INS(B.to_string(), [INS_017, INS_014, INS_034, INS_031, INS_050, INS_060])`.
   - `N.notices()` is exactly `["orq: shipcraft report: skipped line 7: not a line orq reads", "orq: shipcraft report: skipped line 8: not a line orq reads", "orq: shipcraft report: skipped line 9: not a line orq reads"]` (`J` has no skipped journal line).
   - `JS` = `RD("/j/orq/journal.jsonl", vec![S("902", Green, 1, CLAUDE, T("10:01:00.000"))], vec![4])` with `DeliveryRead::new(vec![K66], vec![], vec![7])`: `notices()` is exactly `["orq: journal: skipped line 4 of /j/orq/journal.jsonl: not a row orq reads", "orq: shipcraft report: skipped line 7: not a line orq reads"]` (the journal's first), and the text is `INS(Numbers::of(&JS, None).to_string(), [INS_014])`.
3. Not measured (each `with_delivery` on a clone of `B`):
   - `Ok(None)`: `used()` false, `measured()` false, `reason()` `Some("the project has no .shipcraft.toml, so orq did not run shipcraft report")`, `skipped()` and `items()` empty; `to_string()` equals `B.to_string()` and `notices()` equals `B.notices()`.
   - `Err(Missing { program: "shipcraft" })`: `used()` true, `measured()` false, `reason()` `Some("shipcraft is not installed or not on PATH")`; six items, each with that `not_measured()`, no lock and no PR; the text is `INS(B.to_string(), <six copies of "  shipcraft: not measured: shipcraft is not installed or not on PATH">)`; `notices()` is empty.
   - `Err(Failed { what: "shipcraft report", detail: "exited with 2; stderr: " + USAGE2 + "\n" + USAGE2B })`: `reason()` `Some("shipcraft report failed: exited with 2; stderr: " + USAGE2 + " " + USAGE2B.trim())`; `notices()` is empty.
   - `Err(Refused(Refusal::new("shipcraft", "there is no .shipcraft.toml at the project root", "w", "n")))`: `reason()` `Some("shipcraft refused: there is no .shipcraft.toml at the project root")`; `notices()` is exactly `["shipcraft refused: there is no .shipcraft.toml at the project root", "Why: w", "Next: n"]`; each item's text line is `  shipcraft: not measured: shipcraft refused: there is no .shipcraft.toml at the project root`.
   - `Err(Failed { what: "shipcraft report", detail: "its meta line has version 2; this orq reads lines with no version or version 1" })`: `reason()` `Some("shipcraft report failed: its meta line has version 2; this orq reads lines with no version or version 1")`.
4. Cleaning (the boundary of criteria 2 and 3). `JX` = `RD("/j/orq/journal.jsonl", vec![S("0\u{1b}70", Red, 1, CODEX, T("10:00:00.000")).with_lock(".shipcraft/locks/a\u{1b}b.json")], vec![])`, `DX` = `DeliveryRead::new(vec![LockDelivery::new("a\u{1b}b", "feat\u{7}ure", "mer\u{1b}ged").with_unobserved(&["re\u{1b}d"])], vec![PrDelivery::new(5, &["a\u{1b}b"], 1, 0)], vec![])`.
   - `Numbers::of(&JX, None).with_delivery(Ok(Some(DX)))`: its text's last two lines before the eight `not measured:` lines are exactly `  shipcraft lock ab: feature; merged; redos 0; reviews passed 0, refused 0, error 0; first review approved unknown; red to merge unknown; unobserved red` and `  shipcraft pr 5: review rounds 1, changes requested 0, first round approved unknown; red to merge unknown; locks ab`; its `delivery()`'s item keeps the values as read (`lock()` `a\u{1b}b`, the row's `change_kind()` `feat\u{7}ure`); no character of the text is a control character other than `\n`.
   - With `Err(Failed { what: "shipcraft\u{1b} report", detail: "a\n  \u{7}b\n\nc" })`: `reason()` is `Some("shipcraft report failed: a b c")`.
5. `report_numbers`, with one shared call log and three fakes: `VcsDirs` (`common_dir` logs `common_dir` and returns `/w/.git`), `JournalReader` (logs `read(<dir>)`, returns what the test sets) and `ShipcraftReport` (logs `delivery`, returns what the test sets).
   - (a) The reader returns `Ok(Some(J))` and the port `Ok(Some(D))`: `report_numbers("/w", None, …)` is `Ok(Numbers::of(&J, None).with_delivery(Ok(Some(D))))`, and the log is exactly `common_dir`, `read(/w/.git)`, `delivery`. With `Some("017")`: `Ok(Numbers::of(&J, Some("017")).with_delivery(Ok(Some(D))))`. With the port `Err(Missing { program: "shipcraft" })`: `Ok(Numbers::of(&J, None).with_delivery(Err(Missing { program: "shipcraft" })))`.
   - (b) The reader returns `Ok(None)`: the result equals `journal_numbers("/w", None, <the same dirs and reader>)`'s `Err`, and the log has no `delivery`. With `Ok(Some(J))` and `Some("17")`: item 019's unknown-item refusal, and no `delivery`.

### In `orq-adapter-shipcraft` (`crates/orq-adapter-shipcraft/tests/shipcraft_report.rs`)

`run(text)`: in a new folder of the case, write `.shipcraft.toml` (any text), a file `out.jsonl` holding `text`, and a fake `shipcraft` that logs and `exec /bin/cat`s `out.jsonl`; the result is `ShipcraftCli::with_program(<folder>, <fake>).delivery()`.

6. `run(FX)` is `Ok(Some(DFX))`: the five lock lines and the two `merged_pr` lines in order, line 8 (a repeated `2f681901527c`) and line 9 (missing keys) skipped with line 7 (`not json`), line 12 (`review`) ignored.
7. The boundaries of criterion 6. `M` = `FX`'s line 1; `L3` = `FX`'s line 3; `L9` = `FX`'s line 9; `P10` = `FX`'s line 10; `REST` = `FX`'s lines 2 to 12. Each input below is passed to `run`; each line ends `\n`.
   - Each of these is exactly `Err(Failed { what: "shipcraft report", detail: "its first line is not a meta line" })`: `""`; `REST`; `"\n" + FX`.
   - `M` with `,"version":2` inserted before its closing `}`, then `REST`: `Err(Failed { what: "shipcraft report", detail: "its meta line has version 2; this orq reads lines with no version or version 1" })`. With `,"version":"1"`: the same with `version "1"`. With `,"version":1`: `Ok(Some(DFX))`.
   - `MN` = `M` with `"first_at":1796501371` written `"first_at":null`. `MN`, then `REST`: `Err(Failed { what: "shipcraft report", detail: "its meta line's first_at is null: shipcraft recorded no run on this machine, so its redos and review counts were not observed" })`. `MN` with `,"version":2` inserted before its closing `}`, then `REST`: the version error above (the version is checked first). `M` without `"first_at":1796501371,`, then `REST`: `Ok(Some(DFX))`.
   - `M`, then `L9`: `Err(Failed { what: "shipcraft report", detail: "orq reads none of its lock lines; the first is line 2" })`. `M`, then `L3`, then `{"kind":"merged_pr","pr":1}`: `Err(Failed { what: "shipcraft report", detail: "orq reads none of its merged_pr lines; the first is line 3" })`.
   - These 15 lines: 1 `M`; 2 `L3` with `"redos":0` written `"redos":-1`; 3 `L3` with `"red_to_merge":2737` written `"red_to_merge":2737.5`; 4 `L3` with `"reviews":{"error":0,"passed":1,"refused":2}` written `"reviews":{"passed":1,"refused":2}`; 5 `L3` without `"first_review_approved":false,`; 6 `{"kind":"merged_pr","pr":24,"locks":["2f681901527c",1],"rounds":3,"changes_requested":2,"first_round_approved":false,"red_to_merge":2737}`; 7 `P10`; 8 `P10`; 9 `[]`; 10 `{"kind":7}`; 11 `P10` with `"pr":24` written `"pr":25` and without `"first_round_approved":false,`; 12 an empty line; 13 `M`; 14 `L3`; 15 `{"kind":"lock","lock":"dd9d9491528a","change_kind":"feature","state":"merged","redos":4294967296,"reviews":{"passed":0,"refused":0,"error":0},"first_review_approved":null,"fixes_release":null,"red_to_merge":null,"unobserved":[]}`. The result is exactly `Ok(Some(DeliveryRead::new(vec![K2F], vec![P24], vec![2, 3, 4, 5, 6, 8, 9, 10, 11, 15])))`.
8. `ShipcraftCli::with_program(<project>, <fake>).delivery()`, in a new project folder of the case:
   - No `.shipcraft.toml`: `Ok(None)`, and the fake's log does not exist. `.shipcraft.toml` as a folder: `Err(Failed { what: ".shipcraft.toml", detail: "<project>/.shipcraft.toml is not a file" })` (the path as `Path::join` and `display` give it), and the log does not exist.
   - With `.shipcraft.toml` (any text) and a fake that prints `warn\n` to stderr and then `exec /bin/cat`s a file holding `FX`: `Ok(Some(DFX))`, and the log is exactly `<project, canonical>\nreport --json\n`.
   - With `.shipcraft.toml` and the program `<case>/no-such-shipcraft`: `Err(Missing { program: <that path as given> })`.
   - A fake that prints the two usage lines to stderr and exits 2: `Err(Failed { what: "shipcraft report", detail: "exited with 2; stderr: " + USAGE2 + "\n" + USAGE2B })`.
   - A fake that prints `shipcraft refused: x\nWhy: y\nNext: z\n` to stderr and exits 1: `Err(Refused(Refusal::verbatim("shipcraft refused: x\nWhy: y\nNext: z").unwrap()))`. One that prints `boom\n` and exits 1: `Err(Failed { what: "shipcraft report", detail: "exited with 1 without a refusal; stderr: boom" })`.
   - A fake whose body ends `kill -KILL $$` and prints nothing: `Err(Failed { what: "shipcraft report", detail: "ended by a signal; stderr: " })`.

### In `orq-cli` (`crates/orq-cli/tests/report_shipcraft.rs`)

The setup is item 019's criterion 9: `c` = `Case::new(<name>)`, `c.baseline()`, `<C>` the common dir, `<J>` = `<C>/orq/journal.jsonl` written from a locked fixture, and `report(c, args)` runs `orq report <args>` with `PATH` = `<root>/tools` only, `TMPDIR` = `<root>/tmp`, and `GH_*` and `GITHUB_*` removed. "Config" means the locked fixture `shipcraft.toml` written as `<P>/.shipcraft.toml` and committed (`c.git(["add", ".shipcraft.toml"])`, `c.git(["commit", "-m", "config"])`). "The fake" means a script at `<root>/tools/shipcraft` that logs to `<root>/shipcraft.log` and `exec /bin/cat`s a file `<root>/fx.jsonl` holding `FX`. `TEXT_REAL_017(<J>)` and `TEXT_E(<J>)` are item 019's (copied as literals). `NOTICES_E(<J>)` is item 019's two journal notices. `SN` = `orq: shipcraft report: skipped line 7: not a line orq reads\norq: shipcraft report: skipped line 8: not a line orq reads\norq: shipcraft report: skipped line 9: not a line orq reads\n`.

9. The text, measured. Config, the fake, `<J>` holding `journal-real.jsonl`: `report(c, [<P>, "017"])` exits 0, stdout exactly `INS(TEXT_REAL_017(<J>), [INS_REAL])` and `\n`, stderr exactly `SN`; right after that run the log is exactly `<P, canonical>\nreport --json\n`. `INS_REAL` is `INS_017`'s four lines. Then, with a linked worktree `<W>` (`git worktree add -b item/017-x <root>/project with spaces.orq/item-017` through `c.git_at`): `report(c, [<W>, "017"])` gives the same stdout and stderr, and the log is then exactly `<P, canonical>\nreport --json\n<W, canonical>\nreport --json\n`.
10. The JSON, measured. Config, the fake, `<J>` holding `journal-numbers.jsonl`: `report(c, [<P>, "--json"])` exits 0, stderr exactly `NOTICES_E(<J>)` then `SN`, and stdout parses as one JSON value `V`:
    - `V["version"]` is 1, `V["items"]` has two objects whose keys are exactly item 019's (no new key), and `V["items"][1]` equals the exact object of item 019's criterion 11.
    - `V["shipcraft"]` equals exactly `SC_E` = `{"used":true,"measured":true,"reason":null,"skipped_lines":[7,8,9],"items":[{"item":"901","not_measured":null,"locks":[{"lock":"66a3beb6a1da","recorded":true,"not_measured":null,"change_kind":"feature","fixes_release":null,"state":"closed","redos":0,"reviews":{"passed":0,"refused":0,"error":0},"first_review_approved":null,"red_to_merge":null,"unobserved":[]}],"prs":[]},{"item":"902","not_measured":"orq recorded no lock for this item","locks":[],"prs":[]}]}`.
    - `report(c, [<P>])` (text): exit 0, stderr exactly `NOTICES_E(<J>)` then `SN`, stdout exactly `INS(TEXT_E(<J>), [INS_E901, INS_E902])` and `\n`, where `INS_E901` is `  shipcraft lock 66a3beb6a1da: feature; closed; redos 0; reviews passed 0, refused 0, error 0; first review approved unknown; red to merge unknown` and `  shipcraft pr: not measured: shipcraft report lists no merged pull request with these locks (not merged, or merged where this machine's run log did not see it)`, and `INS_E902` is `INS_014`.
    - With `journal-real.jsonl` and `[<P>, "017", "--json"]`: `V["shipcraft"]` equals exactly `SC_REAL` = `{"used":true,"measured":true,"reason":null,"skipped_lines":[7,8,9],"items":[{"item":"017","not_measured":null,"locks":[{"lock":"2f681901527c","recorded":true,"not_measured":null,"change_kind":"feature","fixes_release":null,"state":"merged","redos":0,"reviews":{"passed":1,"refused":2,"error":0},"first_review_approved":false,"red_to_merge":2737,"unobserved":[]},{"lock":"607770c8f440","recorded":false,"not_measured":null,"change_kind":"feature","fixes_release":null,"state":"merged","redos":0,"reviews":{"passed":1,"refused":1,"error":0},"first_review_approved":false,"red_to_merge":1052,"unobserved":[]},{"lock":"dd9d9491528a","recorded":false,"not_measured":null,"change_kind":"feature","fixes_release":null,"state":"merged","redos":0,"reviews":{"passed":1,"refused":0,"error":0},"first_review_approved":true,"red_to_merge":407,"unobserved":[]}],"prs":[{"pr":24,"locks":["2f681901527c","607770c8f440","dd9d9491528a"],"rounds":3,"changes_requested":2,"first_round_approved":false,"red_to_merge":2737}]}]}`.
    - The values that are not defaults. Config, and the fake's file `<root>/fx.jsonl` holds `FXV` = `FX` with its line 2 changed: `"change_kind":"feature"` written `"change_kind":"fix"`, `"fixes_release":null` written `"fixes_release":"shipcraft-orchestrator-v0.9.0"`, `"redos":0` written `"redos":2`, `"reviews":{"error":0,"passed":0,"refused":0}` written `"reviews":{"error":1,"passed":0,"refused":0}`, and `"unobserved":[]` written `"unobserved":["red","close"]`. With `journal-numbers.jsonl`, `report(c, [<P>, "901"])` exits 0, stderr exactly `NOTICES_E(<J>)` then `SN`, and its stdout's lines right after its `  human minutes: not measured` line are exactly `  shipcraft lock 66a3beb6a1da: fix of shipcraft-orchestrator-v0.9.0; closed; redos 2; reviews passed 0, refused 0, error 1; first review approved unknown; red to merge unknown; unobserved red, close` and `  shipcraft pr: not measured: shipcraft report lists no merged pull request with these locks (not merged, or merged where this machine's run log did not see it)`, then the eight `not measured:` lines as in `TEXT_E(<J>)`. With `[<P>, "901", "--json"]`: `V["shipcraft"]["items"][0]["locks"][0]` equals exactly `{"lock":"66a3beb6a1da","recorded":true,"not_measured":null,"change_kind":"fix","fixes_release":"shipcraft-orchestrator-v0.9.0","state":"closed","redos":2,"reviews":{"passed":0,"refused":0,"error":1},"first_review_approved":null,"red_to_merge":null,"unobserved":["red","close"]}`. Then `<root>/fx.jsonl` holds `FXN` = `FX` without its line 2: with `[<P>, "901", "--json"]`, `V["shipcraft"]["skipped_lines"]` is `[6,7,8]` and that lock equals exactly `{"lock":"66a3beb6a1da","recorded":true,"not_measured":"shipcraft report has no line orq reads for this lock","change_kind":null,"fixes_release":null,"state":null,"redos":null,"reviews":null,"first_review_approved":null,"red_to_merge":null,"unobserved":null}`.
11. Not measured, never a failure. Config, `<J>` holding `journal-real.jsonl`:
    - No fake (`tools` holds only git): `report(c, [<P>, "017"])` exits 0, stdout exactly `INS(TEXT_REAL_017(<J>), ["  shipcraft: not measured: shipcraft is not installed or not on PATH"])` and `\n`, stderr empty. With `--json` added: `V["shipcraft"]` equals exactly `{"used":true,"measured":false,"reason":"shipcraft is not installed or not on PATH","skipped_lines":[],"items":[{"item":"017","not_measured":"shipcraft is not installed or not on PATH","locks":[],"prs":[]}]}`.
    - A fake that prints the two usage lines to stderr and exits 2: exit 0, stdout `INS(TEXT_REAL_017(<J>), ["  shipcraft: not measured: shipcraft report failed: exited with 2; stderr: " + USAGE2 + " " + USAGE2B.trim()])` and `\n`, stderr empty.
12. No config (the control of choice 3). The fake, no `.shipcraft.toml`, `<J>` holding `journal-real.jsonl`: `report(c, [<P>, "017"])` exits 0 with stdout exactly `TEXT_REAL_017(<J>)` and `\n`, empty stderr, and `<root>/shipcraft.log` does not exist. With `--json` added: `V["shipcraft"]` equals exactly `{"used":false,"measured":false,"reason":"the project has no .shipcraft.toml, so orq did not run shipcraft report","skipped_lines":[],"items":[]}`, and the log still does not exist.
13. Refusals run nothing (control). Config and the fake: with no `<C>/orq`, `report(c, [<P>])` gives item 019's no-journal refusal exactly (exit 1, empty stdout); with `<J>` holding `journal-numbers.jsonl`, `report(c, [<P>, "17"])` gives item 019's unknown-item refusal exactly. After both, `<root>/shipcraft.log` does not exist.

Which case is which rule's boundary (red.md's "two cases per rule"):
- criterion 1: 017 is the ordinary join; 014 (no lock), 034 (an extra lock with no row), 031 (the recorded lock second in its PR), 050 (no row, not a lock path, no PR), 060 (no PR, a bare fix) are its boundaries; `KDUP`, `P24B` and `P99` are the first-wins and no-join boundaries;
- criterion 2's `JS` case is the boundary of the notices (the journal's, then Shipcraft's) and of placement (one item);
- criterion 3 is the boundary of the whole read (none, missing, failed, refused with its notices, version);
- criterion 4 is the cleaning boundary;
- criterion 5 (b) is (a)'s boundary;
- criterion 7 is criterion 6's (the first line, the version, `first_at` and the order of the two checks, the none-read rule for each kind, each shape rule, a repeat, ignored kinds);
- criterion 8's no-config and folder cases are the boundaries of its fixture case; its exits and the signal are the process boundaries;
- criterion 10's `FXV` and `FXN` runs are the boundaries of its default values (a fix, redos, an error, `unobserved`, a lock with no line);
- criteria 11, 12 and 13 are the boundaries of 9 and 10. 12 and 13 pass at the RED as controls, except 12's `--json` part.

### Locked cases the change could affect

None changes, and none is expected to fail:
- `crates/orq-cli/tests/report.rs` (item 019): every case runs in a project with no `.shipcraft.toml` and with no `shipcraft` on `PATH` (fact 9). `ShipcraftCli::delivery` returns `Ok(None)` before running anything, so stdout and stderr are byte for byte as before, and no item object gains a key. Criterion 11 there checks top-level keys one by one, so the new `"shipcraft"` key does not change it. The usage lines are unchanged. The refusals come from `journal_numbers` before the port is called.
- `crates/orq-core/tests/numbers.rs` (item 019): its fakes implement `VcsDirs` and `JournalReader` only and call `journal_numbers`, which is unchanged; they never reach the new port. `Numbers::of` leaves `delivery` `None`, so its text, notices and `PartialEq` against `journal_numbers`' result are unchanged.
- The adapter's locked tests (`shipcraft_cli.rs`, `shipcraft_red_fix.rs` and the others) call `status`, `roles`, `red`, `pr` and the fix methods, which do not change.
- `orq-arch`'s blueprint test: no new crate and no new dependency (fact 11).
- The new names clash with no glob import (fact 10).

## Expected size

At most 22 new test cases are planned (budget below), under 24, and no changed case. Budget per criterion:
- criterion 1: 1 case;
- criterion 2: at most 2 (the measured text and notices; `JS`);
- criterion 3: at most 2 (no config and missing; failed, refused and version);
- criterion 4: 1;
- criterion 5: at most 2 ((a), (b));
- criterion 6: 1;
- criterion 7: at most 2 (the first line, version, `first_at` and none-read; the shape rules);
- criterion 8: at most 3 (no config, folder and fixture; missing, exits and signal; spare for a split);
- criterion 9: 1;
- criterion 10: at most 3 (`E`; `REAL`; `FXV` and `FXN`);
- criterion 11: at most 2;
- criterion 12: 1;
- criterion 13: 1.

That is at most 22, under 24. The RED may split a criterion's sub-cases within 24. If it cannot cover a criterion within that, it stops before `shipcraft red` and reports.

Product lines of the change (non-test code, the RED's stubs included), predicted: about 900, under the 1,000-line split rule, so the item is not split.
- `orq-core`, new `delivery.rs`: the six types' fields, builders and about 45 accessors (written by the RED's stubs, about 300 lines, kept), plus about 265 lines of GREEN code: `with_delivery` and the join (about 90), the reasons (about 20), the Display lines and notices with the refusal's lines (about 95), `report_numbers` (about 10), and the changes to `numbers.rs` (about 50).
- `orq-adapter-shipcraft`: `parse_report` with its field checks, `first_at` and the none-read rule (about 175) and `delivery` with the config check (about 60).
- `orq-cli`: the `report_numbers` call and the `"shipcraft"` JSON (about 100).
The split rule applies before the RED. At about 900 predicted lines, this item is not split. Once the lock is open, criteria 1, 2, 9 and 10 pin the PR join, so the GREEN implements every locked case in its one commit and moves no slice out. If its product count goes past 1,000, the GREEN says so in its report, and the PR notes it (Shipcraft's warn_lines hint) for the next item's estimate.
