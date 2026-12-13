# Item 119: Each project gets a short key shown before its item numbers

Lane: behavior
Area: app, item-files, json, queue, status
Branch: item/119-project-display-key

A new behavior asked for by the desktop app, not a fix of shipped behavior: no `Fixes release:` line, `shipcraft red` without `--fix`. The board shows items of several projects side by side, and a bare number such as `099` does not say which project it belongs to. This item lets a project's table in the queue file set a short `key` (for example `[projects.orq]` with `key = "SM"`), and makes `orq status --json` give each object of `projects[]` its `key` (the configured one, else the project's name in upper case) and each object of `projects[].items[]` its `display_id`, `<key>-<id>` (for example `SM-099`), as ADR-012 allows (a v1 document only gains keys; `schema` and `version` stay `"orq-status"` and `1`). The key is a label for people only: the item's identity stays its project and its id, so queue entries, the journal, the locks, the branches and the logs do not change. A configured key of another form, or two projects with one key, make the queue file invalid, refused in three lines with exit 1 as every other queue file refusal. The text view of `orq status` does not change. 10 new cases; one locked case changes in place (item 085's `orq-status` golden file gains the new keys).

Status: draft by Claude, written on 2026-12-12 at 3bd9fc5 (main after item 098 merged as 35e11d8). Its pre-RED gate ran there (Measured, facts 5 to 7): the RED and GREEN states were built in a scratch clone, and the GREEN measured 90 added product lines with the docs (88 without), 129.6 at 1.44x, so no split. The owner approved the item and its design (the optional `key` in the queue file's project table, `key` on each project and `display_id` on each item of `orq-status` v1, the number staying the identity); on 2026-12-11 the owner gave the orchestrating session full autonomy over the architecture items and the desktop app's contract, so it decides each open point with the recommended default and lists it. The orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the lane is behavior. The queue file accepts a key it refuses today (`unknown key projects.<name>.key`), refuses new values, and a v1 document gains keys; the new cases fail against stubs. Not a fix of a shipped release.
- choice 2: no split. The pre-RED gate's GREEN at 3bd9fc5 measured 90 added product lines with the docs (88 without), 129.6 at 1.44x (fact 6), far under the 1,000-line rule; 10 new cases and one changed in place, 11, under the cap of 24.
- choice 3: the key's form. A configured key is a TOML string of 1 to 8 characters, each `A` to `Z` or `0` to `9`, the first a letter (ASCII only, case counts: `sm` is refused, not upper-cased). Short enough to sit before a number on a card, and it can never be confused with an id, whose letters are lower case (an id is 1 to 40 of `a` to `z`, `0` to `9` and `_`, spec-05).
- choice 4: the default key. A project with no `key` has its whole name in upper case: `a` to `z` become `A` to `Z`, digits and `-` stay, nothing is dropped or cut. So a default key may start with a digit (`9lives` gives `9LIVES`), may hold `-` (`my-site` gives `MY-SITE`) and may be up to 40 characters long: it need not have the configured form. Why not a shorter or cleaned default: a project name is 1 to 40 of `a` to `z`, `0` to `9` and `-` (spec-05, `is_name`), so upper-casing it is never empty and gives two names two keys; dropping `-` or cutting at 8 would give `a-b` and `ab`, or two long names, one key, and a queue file with no `key` anywhere would then need a refusal it never had. A project the queue file does not name (item 064's unlisted project, gathered from a held item lock) has the same default, from the name in its lock file's name (which `ItemLockFiles::held_items` accepts only as `a` to `z`, `0` to `9` and `-`).
- choice 5: the refusals. Each is item 024's invalid queue file, so the text is three lines, `orq refused: queue file <file> is not valid`, `Why: <why>`, `Next: fix the queue file and run again`, on stderr with an empty stdout and exit 1, and under `--json` an `orq-error` document with code `queue_file_invalid` (item 082). Every reader of the queue file refuses it alike, since they share the one reader (`QueueFile::read`): `orq status`, `orq pending`, `orq queue` and `orq run --queue` are run by criterion 8, and `orq answer` follows from the shared reader, and a running `orq queue` that meets it prints its one notice per content and starts nothing new, as for any invalid file (spec-05). The three `Why:` texts are in Frozen interface. The key's value is shown through the reader's `show` (Rust's `escape_debug`), as every other value it quotes.
- choice 6: two projects with one key are refused, the configured keys and the defaults together, because a `display_id` that two projects share would point the board at the wrong item. Defaults never collide with each other (choice 4), so a queue file with no `key` is never refused by this rule. The refusal names the two projects in name order (the TOML table is read sorted, as the `name one folder` refusal does) and the key. It is checked right after that refusal, before the queue file's place, the limits, the flags and the entries. A project the queue file does not name is not checked (L2).
- choice 7: `display_id` is `<key>-<id>`, the key, one `-`, and the id exactly as the queue file and the item lock write it: no padding, no upper case (`SM-099`, `SM-abc_1`, `P2-7`). It is on each object of `projects[].items[]` only, beside `title` and `step` (item 098), and not on `entries[]`: an entry carries `project` and `item`, the app joins it to the project's item as it does for `title` and `step`, and one place for the label keeps the document consistent (open decision (a)). `orq pending`'s entries gain nothing (L3).
- choice 8: the key reaches the document through the core's values, not a second read. `QueueProject` keeps the key (`with_key`, `key`), set by the queue file reader; `ProjectView` copies it in `gather_project`, and `gather_unlisted` gives an unlisted project its default; `orq_app::json`'s builder prints `ProjectView::key()` and passes it to the item builder for `display_id`. `orq-app` builds the document, as ADR-012 says; no adapter is reached from it for the key.
- choice 9: the text view of `orq status` does not change: no key and no display id on its lines (criterion 10). A line names the project already (`now p1 901: …`), and every text case of the status and queue tests would change in place.
- choice 10: the golden file. Item 085's fixture names `p1` with no key, so `crates/orq-cli/tests/fixtures/json-v1/orq-status.json` gains `"key": "P1"` on its one project and `"display_id": "P1-<id>"` on each of its five items, and nothing else; `json_snapshots.rs` does not change. The RED edits the golden file by hand, as its README says ("Only the RED of a behavior item edits these files"), so `orq_status_v1_matches_its_golden_file` fails until the GREEN. A configured key in the document is covered by criteria 6 and 7.
- choice 11: the number. `docs/items` held no `item-119-` file at 3bd9fc5, and items 099 to 118 are taken or reserved there (item 115 is item 098's fallback split). Item 118, committed on main after 3bd9fc5 as a docs-only commit, names 119 only as its fallback number if it is ever split; it passed its pre-RED gate unsplit (19 cases, about 814 lines at 1.44x), so 119 stays free, and that item's fallback can move to a free number such as 120 in its own workflow.
- choice 12: the order. It needs item 098's `projects[].items[]` builder (merged as 35e11d8) and touches `crates/orq-adapter-item-files/src/queue_file.rs`, `crates/orq-core/src/queue.rs`, `crates/orq-core/src/status.rs` and `crates/orq-app/src/json.rs`, with Area `app, item-files, json, queue, status`: `json` as the golden files' README asks of an item that changes a v1 document, `app` for `orq-app`'s builder (item 098), `item-files` for the queue file reader (item 052), `queue` and `status` for the core's queue values and status view. Items with Area `*` never run beside it.

Open decisions for Victor (the orchestrating session took them as above; each is raised in the PR):
- (a) choice 7: `display_id` on `projects[].items[]` only, against also on `entries[]` (one more key per entry, the same text).
- (b) choice 4: the default key is the whole name in upper case, `-` and a leading digit kept, up to 40 characters, against a default cut to the configured form (8 characters, no `-`), which would make some queue files with no `key` refused for a collision.
- (c) choice 6: two projects with one key are refused, against allowed (two items could then show one `display_id`).
- (d) choice 9: the text view stays as it is.

The file is `docs/items/item-119-project-display-key.md`, so the branch is `item/119-project-display-key`. Run it with plain `orq run`, or a queue entry without `--draft`, from main at 3bd9fc5 or later.

Sources:
- AGENTS.md (the Shipcraft block; format and lint), `.shipcraft/briefs/red.md` and `green.md`; `docs/README.md` (the items folder).
- `docs/specs/spec-05-queue-and-limits.md` ("The queue file", the card gate's `card_gate` key and its refusal, item 052); `docs/specs/spec-04-cli.md` (`orq status <file> [--json]`, the v1 rule, the `orq-error` document and the exit codes); ADR-012 (`docs/adr/adr-012.md`) and its amendment `adr-012-amendment-json-snapshots.md` (the golden files).
- Items 024 and 034 (the queue file reader and its refusals), 052 (a per-project key of the queue file, `card_gate`), 064 (unlisted projects, `gather_unlisted`), 082 (`queue_file_invalid`), 085 (the golden files and their README), 098 (the closest precedent: two keys added to `projects[].items[]`, its golden file change and its house format).
- Code read at 3bd9fc5: `crates/orq-adapter-item-files/src/queue_file.rs` (whole: `check`, `projects`, `is_name`, `invalid`, `show`, the `name one folder` check); `crates/orq-core/src/queue.rs` (`QueueProject`); `crates/orq-core/src/status.rs` (`ProjectView`, `gather_project`, `gather_unlisted`); `crates/orq-adapter-journal/src/item_locks.rs` (`held_items`, the names it accepts); `crates/orq-app/src/json.rs` (`item_status_json`, `status_document`); the tests `crates/orq-adapter-item-files/tests/queue_file.rs` and `queue_file_card.rs` (how a refusal is compared), `crates/orq-cli/tests/json_snapshots.rs` and its fixtures, `status.rs` (its schema table permits extra keys on every object), `status_title_step.rs` (item 098's fixture), `queue_merge_wait.rs` (a refusal on stderr for `orq queue` and `orq run --queue`), `json_errors.rs` (`queue_file_invalid`).

## Discovery card

- Problem:
  - The desktop app's board shows items of several projects together, and a bare item number does not say which project it is in; the app must not invent a label from the project's path or read the queue file itself.
- Success signal:
  - the queue file reader keeps a configured key, gives a project without one its name in upper case, and refuses a key of another type or form and two projects with one key, in three lines (criteria 1 to 5);
  - `orq status --json` gives each project its `key` and each item its `display_id`, for a listed project with and without a key and for an unlisted one, while the entries keep `project` and `item` (criteria 6 and 7);
  - every reader of the queue file refuses a bad key alike, with no write, and `--json` gives `queue_file_invalid` (criteria 8 and 9); the text view does not change (criterion 10);
  - item 085's `orq-status` golden file gains exactly the new keys (criterion 11), and every other locked case passes unchanged.
- Out of this item:
  - a key or display id in `orq status`'s text, in `orq pending` (L3), in `orq queue`'s lines, in a run's progress lines, in branch names or in the journal; renumbering or renaming items; the desktop app's own code.
- Process:
  - Pre-RED gate (the orchestrating session, on main at 3bd9fc5, in a scratch clone with its own target folder, deleted afterwards). It builds the RED state and the GREEN state as Behavior says, and checks: `cargo fmt --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` clean on both; at RED, `env -u ORQ_SESSION cargo test --workspace --locked --no-fail-fast` fails exactly criteria 1 to 11 (no control) and every other case passes; at GREEN the same run passes (when the one-minute load is below 10). It records the GREEN state's `git diff --no-renames --numstat` without tests. If the product lines times 1.44 exceed 1,000 (above 694 raw lines), or the cases exceed 24, it stops and reports.
  - Re-checks of this item's anchors at the RED's main, by text: `projects` in `queue_file.rs` accepts exactly `["path", "wip", "card_gate"]` and refuses another key as `unknown key projects.<name>.<key>`; the `name one folder` check follows `projects(…)` in `check`, and `QueueProject` values are built once, at the end of `check`; `QueueProject` has `new`, `with_card_gate`, `card_gate`, `with_path`, `path`, `name` and `wip`; `ProjectView` is built only in `gather_project` and `gather_unlisted`; `item_status_json(folder, project, &ItemStatus)` is the one builder of `projects[].items[]`, called by `status_document`; the golden file is as at 3bd9fc5 (`git diff --stat 3bd9fc5 HEAD -- crates/orq-cli/tests/fixtures/json-v1` empty); `docs/items` holds no other `item-119-` file. If one moved, this file is amended before the RED.
  - The RED adds the stubs, in their final signatures (Frozen interface): `QueueProject::with_key` returning `self` unchanged, `QueueProject::key` and `ProjectView::key` returning `""`. It changes no reader, no builder and no other product code, so every locked case passes but criterion 11's. It edits the golden file (choice 10) and writes `crates/orq-adapter-item-files/tests/queue_file_key.rs` (criteria 1 to 5) and `crates/orq-cli/tests/status_project_key.rs` (criteria 6 to 10). It runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`, then `shipcraft red` (no `--fix`), and commits the tests, the stubs, the golden file and the lock in one commit, `test: RED for item 119`.
  - The GREEN fills the stubs and the reader and the builder (Behavior), edits the docs, runs `cargo fmt`, clippy and the affected tests with `--locked`: `cargo test -p orq-core -p orq-adapter-item-files -p orq-app -p orq-arch --locked`, and `cargo test -p orq-cli --locked` whole (the status, queue, pending, run and snapshot files read the queue file or the document; `orq-arch`'s tests scan every crate's `src`, so its panic block and OS-specific scan read the new code). Before committing it records `git diff --no-renames --numstat` without tests (for the PR body); if the added product lines times 1.44 exceed 1,000 (above 694 raw lines), it stops with no commit and reports. Otherwise it makes one commit.
  - After the merge, the orchestrating session sends the desktop app's session the contract text of "For the desktop app" below, and records in Hands-off that `orq-status` v1 gained `projects[].key` and `projects[].items[].display_id` (item 119).

## Measured for this item

Facts 1 to 4 were read at 3bd9fc5 (main after item 098 merged) on 2026-12-12; facts 5 to 7 are the pre-RED gate, run on 2026-12-12 at 3bd9fc5 in a scratch clone with its own target folder (deleted afterwards).

1. The queue file reader refuses any key of a project's table but `path`, `wip` and `card_gate` (`unknown_key`, `crates/orq-adapter-item-files/src/queue_file.rs`), so `key` is refused today with `unknown key projects.<name>.key`; no locked case uses `key` as its unknown-key example (`queue_file.rs` uses `area` and `paht`, `queue_file_card.rs` uses `crad_gate`). The `toml` crate is built without `preserve_order` (`Cargo.lock`: no `indexmap` under `toml`), so the projects table is read in name order.
2. A project name is 1 to 40 of `a` to `z`, `0` to `9` and `-`, starting with a letter or digit (`is_name(name, b'-')`); an item id is 1 to 40 of `a` to `z`, `0` to `9` and `_` (`is_name(item, b'_')`); `held_items` lists a lock file `<project>-<id>.lock` only when the project is `a` to `z`, `0` to `9` and `-` and the id `a` to `z`, `0` to `9` and `_`. So the default key is total and two project names never give one default key.
3. Every invalid queue file is refused through `invalid(f, why)`: three lines on stderr, exit 1, and under `--json` an `orq-error` document with code `queue_file_invalid` (`queue_merge_wait.rs`, `run_queue.rs`, `json_errors.rs`).
4. The schema table of `crates/orq-cli/tests/status.rs` permits extra keys on every object ("extra keys are permitted, every specified key is required"), and `status_card.rs`, `status_held_locks.rs` and `status_title_step.rs` read named keys only; item 085's fixture names one project, `p1`, with no key, and five items, 901 to 905.
5. The gate's RED state (the stubs of Process, the two new test files, the golden file's 6 added lines): `cargo fmt --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` clean; `env -u ORQ_SESSION cargo test --workspace --locked --no-fail-fast`: 1,358 passed and 11 failed, exactly criteria 1 to 11, each on its assertion (criteria 1, 3 to 5, 8 and 9 on the reader's `unknown key projects.<name>.key`, criterion 2 on the stub's `""`, criteria 6, 7 and 10 on `orq status`'s exit 1 for that refusal, criterion 11 on the golden file).
6. The gate's GREEN state: fmt and clippy clean; `env -u ORQ_SESSION cargo test --workspace --locked --no-fail-fast` (one-minute load about 6) passed 1,369 and failed 0, over 339 test binaries, with `orq-arch` whole, `json_snapshots.rs`, every `status*`, `queue*`, `pending*`, `answer*` and `run_*` file and the adapter's `queue_file.rs` and `queue_file_card.rs` among them; with this file added to the clone's `docs/items`, `cargo test -p orq-adapter-item-files --locked` passed 84 and failed 0 (`repository_items_keep_loading_with_cards` among them). `git diff --no-renames --numstat` without tests: 90 added and 15 removed with the docs; 88 added and 14 removed without them (`orq-adapter-item-files` `queue_file.rs` 57 added and 12 removed, of which 12 lines move the `QueueProject` construction ahead of the new check; `orq-core` 27: `queue.rs` 18, `status.rs` 9; `orq-app` `json.rs` 4 added and 2 removed; `docs/specs/spec-04-cli.md` 1 changed line and `docs/specs/spec-05-queue-and-limits.md` 1 added line, both long). 90 x 1.44 = 129.6, under 1,000; 11 cases, under 24. Tests: 401 lines (`queue_file_key.rs` 180, `status_project_key.rs` 215, the golden file 6).
7. The golden file's diff at GREEN is exactly the 6 lines of criterion 11 (the GREEN binary's `orq-status.seen.json`, compared with the file at 3bd9fc5).

## Behavior

### `orq-core`

- `queue.rs`: `QueueProject` gains a private `key: String`, set by `new` to the name in upper case (`str::to_ascii_uppercase`, through one `pub(crate)` function the status view uses too) and replaced by `with_key`. `key()` returns it. Nothing else of `QueueProject` changes; two values still compare equal exactly when every field does.
- `status.rs`: `ProjectView` gains a private `key: String`: `gather_project` sets it to `project.key()`, and `gather_unlisted` to the name in upper case, through the same function. `key()` returns it. Nothing else of the view, its text or its facts changes.

### `orq-adapter-item-files` (`crates/orq-adapter-item-files/src/queue_file.rs`)

- `projects`: a project's table accepts `key` too (`["path", "wip", "card_gate", "key"]`). After `card_gate`, a missing `key` is none; a string of the form of choice 3 is kept; a string of another form is refused as `` projects.<name>.key `<shown>` is not 1 to 8 of A to Z and 0 to 9, starting with a letter ``, `<shown>` the value through `show`; any other TOML type is refused as `projects.<name>.key must be a string`.
- `check`: the `QueueProject` values are built right after the `name one folder` check (no longer at the end), with `with_key` when the table set a key; then, for the first two projects in name order with one `key()`, it refuses `` projects.<a> and projects.<b> have one key, `<key>`; each project needs its own, and a project with no key has its name in upper case ``. Then the checks go on as before (the queue file's place, the limits, the flags, the entries), and the spec is built from the same values.

### `orq-app` (`crates/orq-app/src/json.rs`)

- `status_document`: each object of `projects[]` gains `"key": project.key()`, and the project's key is passed to `item_status_json`, whose object gains `"display_id": format!("{key}-{}", item.id())`. No other key, value or order changes (the document's keys are sorted when printed).

### `orq-cli`

- No change. `orq status`'s text, every exit code and every stream stay as they are; under `--json` the document gains the two keys through `orq_app::json`, and a refused file prints the `orq-error` document of every queue file refusal.

### Docs (in the GREEN commit)

- `docs/specs/spec-05-queue-and-limits.md`, "The queue file", after the bullet "orq keeps its locks and logs for the file in a folder next to it, `<file>.orq/`." add: "- Item 119: a project's table may set `key`, the short name shown before its item ids, for example `key = "SM"` gives item 099 the label `SM-099`. It is 1 to 8 of A to Z and 0 to 9, starting with a letter; a project with no `key` has its name in upper case. Any other value is refused in three lines (`projects.<name>.key must be a string`, or that it `is not 1 to 8 of A to Z and 0 to 9, starting with a letter`), and so are two projects with one key. The key is a label only: queue entries, the journal, locks, branches and logs still name the project and the id."
- `docs/specs/spec-04-cli.md`, `orq status <file> [--json]`'s `--json` bullet, after "… (item 098)." add: "Each project has `key`, the queue file's `key` of the project, else its name in upper case, and each of its items `display_id`, `<key>-<id>`, a label for people: the item's identity stays its project and id (item 119)."
- `crates/orq-cli/tests/fixtures/json-v1/README.md` does not change (it states the rule this item follows).

## Frozen interface

The queue file (spec-05), in a project's table:

```toml
[projects.orq]
path = "../orq"
key = "SM"   # optional; a TOML string of 1 to 8 of A to Z and 0 to 9, starting with a letter
```

The refusals, each as item 024's invalid queue file: stderr `orq refused: queue file <file> is not valid`, `Why: <why>`, `Next: fix the queue file and run again`, stdout empty, exit 1; under `--json` (`orq status`, `orq pending` and `orq answer`; criterion 8 runs `orq status --json`) an `orq-error` document with `"code": "queue_file_invalid"` and `why` as below. `<name>`, `<a>` and `<b>` are project names (`<a>` before `<b>` in name order), `<shown>` the value through Rust's `escape_debug`:

```text
projects.<name>.key must be a string
projects.<name>.key `<shown>` is not 1 to 8 of A to Z and 0 to 9, starting with a letter
projects.<a> and projects.<b> have one key, `<key>`; each project needs its own, and a project with no key has its name in upper case
```

In `orq-core` (library `orq_core`, re-exported from the crate root as today):

```rust
// crates/orq-core/src/queue.rs
impl QueueProject {
    /// Item 119: the queue file's `key`; the reader checks its form. A second call
    /// replaces it.
    pub fn with_key(self, key: &str) -> QueueProject;
    /// Item 119: the key shown before the project's item ids: the queue file's `key`,
    /// else the project's name in upper case.
    pub fn key(&self) -> &str;
}

// crates/orq-core/src/status.rs
impl ProjectView {
    /// Item 119: the project's `QueueProject::key()`; for a project the queue file does
    /// not name, its name in upper case.
    pub fn key(&self) -> &str;
}
```

In `orq-adapter-item-files` and `orq-app`: no new public item; `QueueFile::read` keeps its signature, and `orq_app::json::status_document` prints the two keys.

The JSON contract, `orq-status` v1 (additive; `schema` and `version` stay `"orq-status"` and `1`):

```text
projects[].key: string
  The project's key: the queue file's key of that project, else its name in upper
  case (a to z become A to Z; 0 to 9 and - stay). A configured key is 1 to 8 of A to
  Z and 0 to 9, starting with a letter; a default one is 1 to 40 of A to Z, 0 to 9
  and -, and may start with a digit. A project the queue file does not name has the
  default. Within the projects the queue file names, no two have one key.

projects[].items[].display_id: string
  "<key>-<id>": the project's key, one "-", and the item's id exactly as id holds it
  (no padding, no change of case), for example "SM-099". A label for people only: the
  item is still named by its project and id everywhere (entries[], the journal, the
  locks, the branches, the logs).
```

Unchanged: every other key and value of the five v1 documents (`entries[]` gains no key); `orq status`'s text view, streams and exit codes; every line `orq queue` and `orq run` print; the item lock files, the journal and the branch names.

## Acceptance criteria (countable)

Criteria 1 to 5 are `#[test]` functions in `crates/orq-adapter-item-files/tests/queue_file_key.rs` (a new file), with the name given. Helpers, as `queue_file_card.rs`'s: `Temp::new(name)`, a folder `item119-<name>-<process id>-<stamp>-<n>` under `env!("CARGO_TARGET_TMPDIR")` with the folders `orq`, `site` and `queues`, removed when dropped; `t.read(text)` writes `queues/queue.toml` and reads it with `QueueFile::new().read`; `refused(t, text)` is the refusal's `text()`; `invalid(t, why)` is `orq refused: queue file <t>/queues/queue.toml is not valid\nWhy: <why>\nNext: fix the queue file and run again`; `keys(spec)` is each project's `(name(), key())`, in the spec's order; `LONG` = `abcdefghij-abcdefghij-abcdefghij-abcdefg` (40 characters).

1. `a_configured_key_is_read_as_written`: projects `a`, `b`, `orq`, `sm` and `x`, each with its own folder under `dirs/`, with the keys `A`, `ABCDEFG8`, `SM`, `SM2` and `Q9`; `keys` is exactly those five pairs. Fails at RED: the reader refuses `key` as an unknown key.
2. `a_project_without_a_key_has_its_whole_name_in_upper_case`: projects `9lives`, `a-b`, `ab`, `p1` and `LONG`, none with a key; `keys` gives `9LIVES`, `A-B`, `AB`, `LONG` in upper case and `P1` (in name order). Fails at RED: `key()` is `""`.
3. `a_key_of_another_form_is_refused`: `[projects.orq]` with `path = "../orq"` and each of the keys `""`, `"sm"`, `"Sm"`, `"S-M"`, `"S_M"`, `"9SM"`, `"ABCDEFGHI"`, `"S M"`, `"SÉ"` and `"S\n"` (a TOML escape) is refused as `` invalid(t, "projects.orq.key `<shown>` is not 1 to 8 of A to Z and 0 to 9, starting with a letter") ``, `<shown>` the value with the newline written `\n`. Fails at RED: the unknown key refusal.
4. `a_key_that_is_not_a_string_is_refused`: the same table with `key = 1`, `key = true`, `key = ["SM"]` and `key = { v = "SM" }` is refused as `invalid(t, "projects.orq.key must be a string")`. Fails at RED: the unknown key refusal.
5. `two_projects_with_one_key_are_refused`: projects `orq` and `site` with the keys `SM` and `SM`, with `SITE` and none, and with none and `ORQ`, are each refused as `` invalid(t, "projects.orq and projects.site have one key, `<key>`; each project needs its own, and a project with no key has its name in upper case") ``, `<key>` being `SM`, `SITE` and `ORQ`. Fails at RED: the unknown key refusal.

Criteria 6 to 10 are `#[test]` functions in `crates/orq-cli/tests/status_project_key.rs` (a new file, `#![cfg(unix)]`), on a fixture built with `fixtures/run_support.rs`'s `Case`, as `status_title_step.rs` builds its own: a git project `p1` (the case's project) with a commit holding `docs/items/item-099-w.md` and `docs/items/item-abc_1-w.md` (`# Item <id>: w\n\nArea: a\n`), a plain folder `<root>/plain` as `p2`, and `queue(p1_key)` writing `queues/q.toml` as `[projects.p1]` with its path, then the text `p1_key`, `[projects.p2]` with its path, `now = ["p1 099", "p2 7"]` and `next = ["p1 abc_1"]`. `hold(project, id)` writes and locks `queues/q.toml.orq/items/<project>-<id>.lock` with a holder line of pid 4242, as `status_held_locks.rs` does; `orq(args)` runs the binary in the project with `ORQ_SESSION` removed; `json()` runs `orq status <q> --json`, asserts exit 0 and parses stdout; `project(v, name)` is the object of `projects[]` whose `name` is `name`; `display_ids(p)` is each item's `(id, display_id)`, a missing key read as `null`; `invalid(why)` is the three lines with a final newline.

6. `status_json_gives_each_project_its_key_and_each_item_its_display_id`: with `queue("key = \"SM\"\n")`, `p1`'s `key` is `"SM"` and `p2`'s is `"P2"` (`p2` has a `problem`, being no git checkout); `display_ids(p1)` is `[("099", "SM-099"), ("abc_1", "SM-abc_1")]` and `display_ids(p2)` is `[("7", "P2-7")]`; the entries' `(project, item)` are exactly `("p1", "099")`, `("p2", "7")` and `("p1", "abc_1")`. Fails at RED: `orq status` exits 1 on the unknown key.
7. `an_unlisted_project_has_its_name_in_upper_case_as_its_key`: with `queue("key = \"SM\"\n")` and `hold("other-1", "905")` kept alive, the project `other-1` has a `problem`, `key` `"OTHER-1"` and `display_ids` `[("905", "OTHER-1-905")]`. Fails at RED: exit 1.
8. `a_bad_key_refuses_every_reader_of_the_queue_file`: with `queue("key = \"sm\"\n")`, each of `orq status <q>`, `orq pending <q>`, `orq queue <q> --once` and `orq run <project> 099 --queue=<q>` exits 1 with an empty stdout and stderr exactly `` invalid("projects.p1.key `sm` is not 1 to 8 of A to Z and 0 to 9, starting with a letter") ``, and `queues/q.toml.orq` does not exist afterwards; `orq status <q> --json` exits 1 and prints an `orq-error` document with `code` `queue_file_invalid` and that `why`. Fails at RED: the `why` is the unknown key's.
9. `two_projects_with_one_key_refuse_orq_status`: with `queue("key = \"P2\"\n")`, `orq status <q>` exits 1 with an empty stdout and stderr exactly `` invalid("projects.p1 and projects.p2 have one key, `P2`; each project needs its own, and a project with no key has its name in upper case") ``. Fails at RED: the unknown key's `why`.
10. `a_key_changes_no_byte_of_the_text_view`: `orq status <q>` with `queue("")` and then with `queue("key = \"SM\"\n")` both exit 0 with the same stdout, which holds no `SM-`. Fails at RED: the keyed file exits 1.

### Locked cases changed in place

This item's intent changes it; its name and code stay:

11. `crates/orq-cli/tests/json_snapshots.rs`, `orq_status_v1_matches_its_golden_file` (item 085): `crates/orq-cli/tests/fixtures/json-v1/orq-status.json` gains `"key": "P1"` in its one object of `projects` (after `"items"`, before `"name"`) and `"display_id": "P1-<id>"` in each of the five objects of `projects[0].items` (after `"card"`, before `"held_areas"`), with the file's indentation; nothing else of the file changes. The diff, as the gate's GREEN binary printed it (fact 7):

```diff
@@ -108,2 +108,3 @@
           },
+          "display_id": "P1-901",
           "held_areas": null,
@@ -141,2 +142,3 @@
           },
+          "display_id": "P1-902",
           "held_areas": null,
@@ -174,2 +176,3 @@
           },
+          "display_id": "P1-903",
           "held_areas": null,
@@ -199,2 +202,3 @@
           },
+          "display_id": "P1-904",
           "held_areas": "docs",
@@ -237,2 +241,3 @@
           },
+          "display_id": "P1-905",
           "held_areas": null,
@@ -257,2 +262,3 @@
       ],
+      "key": "P1",
       "name": "p1",
```

Fails at RED: `orq` does not print them yet.

At RED, all 11 fail (no control: criterion 10's text view and the readers' unchanged behavior without a key are held by the locked cases below).

### Locked cases the change could affect

None other than criterion 11 is expected to fail. The ones that hold this change:
- `crates/orq-adapter-item-files/tests/queue_file.rs` and `queue_file_card.rs`: their unknown keys (`area`, `paht`, `crad_gate`) stay unknown; their refusals keep their order, since the new checks come after the `name one folder` check and no file of theirs sets `key` or gives two projects one default key (fact 2);
- every `orq-cli` case that reads a queue file (`status*.rs`, `queue*.rs`, `pending*.rs`, `answer*.rs`, `run_queue.rs`, `run_draft_queue.rs`, `run_item_lock.rs`, `json_errors.rs` and the rest): no queue file sets `key`, and defaults never collide, so each reads as before;
- `crates/orq-cli/tests/status.rs`'s schema table and `status_card.rs`, `status_held_locks.rs`, `status_title_step.rs`: extra keys are permitted, and the text view does not change;
- `crates/orq-core/tests` that build `QueueProject` or compare `QueueSpec` values (`queue_*.rs`, `status_view.rs`): `new` sets the default key on both sides of every comparison;
- `json_snapshots.rs`'s four other golden files (`orq-pending`, `orq-report`, `orq-error`, `orq-answer`): unchanged;
- `orq-arch` whole: item 074's layers (no new dependency), item 084's panic block (`is_key` indexes the first byte only after the length check), item 091's OS-specific scan (the new `orq-cli` test file is `#![cfg(unix)]`; the adapter's is plain);
- this file loads: `cargo test -p orq-adapter-item-files --locked` passed in the gate's clone with this file added (`repository_items_keep_loading_with_cards` among them).

Which case covers which boundary: a configured key and the form's edges (1 and 8 characters, a digit after the first letter), 1; the default, with a leading digit, `-`, 40 characters and two names that a cleaned default would merge, 2; each refused form, 3; each refused type, 4; a collision of two configured keys, of a configured key and a default, both ways, 5; the document for a keyed, a key-less and an unread project, the id kept verbatim, the entries unchanged, 6; an unlisted project, 7; every reader's refusal, no write, and the `orq-error` code, 8; a collision through the binary, 9; the text view, 10; the v1 document's bytes, 11.

## Limits and open points for later items (not tested here)

- L1: the key is read whenever the queue file is read, so a changed key shows at the next `orq status`; nothing records it, and an item's `display_id` changes with it. The board must not store `display_id` as an identity.
- L2: a project the queue file does not name (item 064) has its default key and is not checked against the others: a listed project with `key = "OTHER"` and an unlisted project `other` can show one key until the queue file names the second. `orq status` already marks the unlisted project with its `problem`.
- L3: `orq pending`'s entries and `orq queue`'s lines gain no key; a later item may add `display_id` there if the app asks.
- L4: a key is ASCII upper case and digits only; a team that wants `Sm` or a longer key cannot have one.

## Expected size

10 new test cases (criteria 1 to 10) and 1 locked case changed in place (criterion 11): 11, under the caps of 24 and 40. At RED, all 11 fail.

Product lines, measured by the pre-RED gate's GREEN at 3bd9fc5 (fact 6): 88 added without the docs and 2 doc lines, 90, 129.6 at 1.44x, under the 1,000-line split rule, so no split (choice 2); the GREEN's size gate stops above 694 raw lines. Removed: 15. Tests: 401 lines, for information only.

## For the desktop app

The text the orchestrating session sends the desktop app's session after the merge:

> `orq status <file> --json` (`orq-status` v1) now gives each object of `projects[]` a `key` and each object of `projects[].items[]` a `display_id`, always present. `key` is the project's short label: the queue file's `key = "<KEY>"` in the project's table (1 to 8 of A to Z and 0 to 9, starting with a letter), else the project's name in upper case (which may hold `-`, start with a digit and run to 40 characters). `display_id` is `<key>-<id>`, for example `SM-099`, with the id exactly as `id` holds it. Show `display_id` on cards; keep using `project` and `id` (and `entries[].project` and `entries[].item`) to name, join and act on an item: the key can change whenever a person edits the queue file, and a project the queue file does not name has its default key, which is not checked against the others. A queue file with a bad key, or two projects with one key, is refused like any invalid queue file (`orq-error`, code `queue_file_invalid`). `entries[]`, `orq pending` and the text view did not change.
