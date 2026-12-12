# Item 069: item 053b, `orq answer` lets a person retry or hold a wait (0.2 Flow)

Area: pending, queue, status, journal, cli

A new behavior, not a fix of shipped behavior. `orq pending` (items 053 and 066) lists what waits for a person, with an id per wait, but a person can act on a wait only through its facts: a rerun by hand, a merge, a pull, a fix. This item adds `orq answer <file> <id> retry|hold`. `retry` lets `orq queue` start the item once more, within its limits and areas, where today it holds the item for a person. `hold` keeps the wait, and `orq pending` shows it on one line as held, until a new journal row gives the wait a new id. Each answer is one line appended to `<file>.orq/answers.jsonl`, under an exclusive lock, through item 068's guard against symlinks. `orq status` and `orq pending` name the answer that holds. An agent session never answers: `orq answer` is refused when `ORQ_SESSION` is set.

This is item 053's second slice, called 053b in item 053's file (its section "The second slice, 053b", `docs/items/item-053-pending-inbox.md:233-242`), re-measured at 514339c, after items 053, 065 (the merge row) and 066 (the evidence texts) changed `orq pending`. The seed's notifications are split out to item 070 (choice 2). The criteria are numbered from 1.

Status: draft by Claude for the RED. Victor delegated the delivery of the 0.2 items autonomously (item 049's Status), and on 2026-12-11 said to go on autonomously with everything ("segue autonomo com tudo"). So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the item is numbered 069, not 053b. Item ids are digits only for the locked case `repository_items_keep_loading_with_cards`, which reads each item file's id with `id.parse::<u32>()` (`crates/orq-adapter-item-files/tests/item_card.rs:224`); item 053c became item 066 the same way (item 066 choice 1).
- choice 2: the seed's slice is split before the RED. This item is `orq answer`: the answers file, what the planner does with a `retry`, and what `orq status` and `orq pending` show. The notifications are item 070 (Limits, L1): they need pending ids inside `queue_loop`, which plans from `QueueFactsRead` and has no `StatusView` (`crates/orq-core/src/queue_loop.rs:425-490`), a queue-level `--notify` check where today's is per run (`crates/orq-cli/src/main.rs:628`), and a new `Notice` constructor without a PR (item 020's Limits, `docs/items/item-020-notify-timer.md:258`). Together the two pass the 1,000-line rule at 1.44x (Expected size).
- choice 3: the seed's answers to open decisions (`<project>/<item>/decision/<label>`, `keep` or `reverse`) are left out, for a later item (Limits, L2; open decision (a)). Item 066 counted 118 such decisions in 25 item files (item 066 fact 6), and the list would hide the few waits that need an answer now.
- choice 4: what can be answered, as the seed says: an entry whose action is `rerun` or `pr_stage` takes `retry` or `hold`; a `judge_test` entry takes `hold` only. Every other entry takes no answer: `clean_branch`, `switch_back`, `pull`, `fix_base` and `fix_project` end when their facts change, `read_status` names a reason this item does not know, and `merge` (item 066's live merge wait, new since the seed) waits for a merge only a person makes.
- choice 5: an answer is keyed to its item and to the `at` of the item's last journal row when it was given (`at_row`; `null` for a `no_rows` entry, which has no row). It holds only while that row is still the item's last: a new row ends it, as it gives the wait a new id (item 053 choice 4). The last line of the file that names the item and that row wins, so a later answer to a listed entry replaces the earlier one. A `retry` that holds takes the entry off `orq pending`, so it cannot be replaced or withdrawn through `orq answer` (Limits, L13).
- choice 6: a `retry` is one start. A `retry` is spent once a run takes the item's item lock at or after the answer's `at`: the lock's kept holder text names that run's start (fact 6). Inside one `orq queue` process, the planner's "started already" rule (step 10) still holds an item this process started at or after the answer's `at`, and no longer holds it for a start older than the answer (fact 5). So a live queue resumes an item it already ran when the person answers `retry`, and starts it once per answer.
- choice 7: the answers file is `<file>.orq/answers.jsonl`, one JSON line per answer (`v`, `id`, `at_row`, `choice`, `at`), append-only. `orq answer` writes it under an exclusive OS lock on the file itself, taken with `try_lock`: a second writer is refused, never kept waiting. Readers (`orq status`, `orq pending`, `orq queue`, `orq answer`) take no lock, open only a regular file, and skip a line they cannot read, a torn last line included. An answers file that cannot be read gives no answer: every wait stays a wait.
- choice 8: the write goes through item 068's guard (choice 11): `<file>.orq` is refused when it is a symlink, and `answers.jsonl` is opened with `O_NOFOLLOW`. The adapter is `orq-adapter-journal`'s, beside the queue lock (`crates/orq-adapter-journal/src/queue_lock.rs`), where item 068 puts the guard.
- choice 9: refused when `ORQ_SESSION` is set, before the queue file is read, as `orq queue` is (`crates/orq-cli/src/main.rs:1593-1596`): an agent session never answers for a person (ADR-004, ADR-009).
- choice 10: additive only. `orq status` and `orq pending` change only when an answer holds: their text gains `; answered <choice>`, `orq pending` prints a held entry on one line and counts it on its last line, and each JSON gains keys under version 1. No locked case changes (fact 10). Every new top-level name in `orq_core` starts with `Pending`, `pending_` or `PENDING_` (item 053 choice 14).
- choice 11: the item is queued after item 068 merges, and its RED starts from main at or after that merge (Process). Item 068 freezes the guard's behavior and texts, not its names (`docs/items/item-068-symlinked-writes.md:124` and 508): the guard is a private `links.rs` in `orq-adapter-journal`. This item cites the frozen behavior; the GREEN calls the guard by the names item 068 merged with.
- choice 12: the Area line is `pending, queue, status, journal, cli`, every area the code changes (Behavior). It shares `queue`, `journal` and `cli` with item 068, which merges first.
- choice 13: not a fix of shipped behavior, so there is no `Fixes release:` line.

Open decisions for Victor, raised in the PR (each can be reversed by a later item):
- (a) choice 3: answers to an item file's open decisions (`keep` or `reverse`) wait for a later item. Until then the decisions show on a waiting entry (item 066) and are answered in the PR, as today.
- (b) choice 6: a `retry` whose run is refused before it takes the item lock (a refused `--draft`, a queue file or project it cannot read, a refused `--notify`, the card gate: `crates/orq-cli/src/main.rs:895-925`, spec-04:19 and :66) is not spent, so each new `orq queue` process starts it once more. Such a run refuses before any session and costs nothing; the alternative is a second line kind, `used`, written by `orq queue` at each start, which adds a writer to the file.
- (c) choice 4: `retry` on a `judge_test` entry is refused. orq runs one repair per RED and refuses a rerun at the RED commit until a hand repair (item 053 choice 10); a `retry` there would start a run that refuses.
- (d) choice 7: a second `orq answer` while one writes is refused, not kept waiting. The write takes microseconds; the alternative is a blocking lock, which a hung writer would hold.
- (e) choice 5: a `retry` that holds cannot be withdrawn (Limits, L13): the entry leaves `orq pending`, and `orq answer` answers only listed ids. A `retry` on the wrong id starts a paid session at the next plan. The alternative is to accept `hold` on the id of an item's current unspent `retry`, which needs `pending_answer` to see the item's answers beyond the listed entries (`PendingView` holds only the file and its entries, `crates/orq-core/src/pending.rs:330-333`), an interface change.

The file is `docs/items/item-069-answers.md`, so the branch is `item/069-answers`. Run it with plain `orq run` or a queue entry without `--draft`, after item 068 merges.

Sources:
- AGENTS.md (the Shipcraft block; about 40 new cases; locked tests; format and lint), the cap of 24 the items use beside it (items 038 to 040, 065 to 068), `.shipcraft/briefs/red.md` (two cases per rule; controls are fine) and `green.md`.
- Item 053 (`docs/items/item-053-pending-inbox.md`: choice 4, the ids; choice 10; its section "The second slice, 053b", lines 233-242), item 066 (`docs/items/item-066-pending-evidence.md`: the `merge` action, fact 6), item 068 (`docs/items/item-068-symlinked-writes.md`: the guard, lines 120-176, its Limits L4, its Frozen interface, lines 473-508), item 020 (the notices, its Limits), items 022 and 030 (the planner and the loop), 027 (the item lock), 028 and 064 (`orq status`), 065 (the merge row), 052 (the card gate), 063 (no print macro in the binary).
- spec-04 (`orq answer`, line 23; the write list, lines 69-84), spec-05 (its last open question, line 142), ADR-004, ADR-009.
- Code read at 514339c:
  - `crates/orq-core/src/queue.rs`: `ItemFacts` 155-235, `StartedHere` 297-311, `PersonReason` 340-349, `merge_item` 394-415, `ended_reason` 470-482, `resume_refusal` 501-531, `plan_queue` 538-643, `decide` 645-793 (steps 4 at 678-681, 7 at 694-697, 8 at 698-702, 10 at 707-713);
  - `crates/orq-core/src/queue_loop.rs`: `queue_session_refusal` 179-191, `QueuePorts` 243-296 (`wall` 250), `Started` 323-329, `plan` 425-567 (the started list 469-474, the starts 491-560, the spawn 505-528, `self.started.push` 533 and 543);
  - `crates/orq-core/src/status.rs`: `StatusPorts` 137-166, `ItemStatus` 170-285 (`item_lock` 232, `rows` 247, `facts` 254-285), `gather_project` 607-645, `StatusEntry` 697-771, `tool` 365-371, `status_entry` 1078-1204, `build_view` 1250-1306, `Display for StatusView` (the entry line, 967-975);
  - `crates/orq-core/src/item_lock.rs`: `ItemHolder::since` 38, `ItemLockState::holder` 85;
  - `crates/orq-core/src/pending.rs`: `PendingEntry` 208-326, `PendingView` 328-341, `item_action` 373-422, `pending_view` 432-611 (the `waits_for_person` and `running` filter 449-453, `last` 455, the id 471-476), `Display for PendingView` 649-709 (the last line 703-707);
  - `crates/orq-cli/src/main.rs`: `USAGE` 49, `SystemClock::now` 73, `notify_refusal` 628, `item_lock` 758-797 (`since` 786), the run's checks before it 903-925, the `--queue` item lock 926-936, `main` 1342-1359, `queue_view` 1406-1421, `gather_projects` 1465-1514, `GatheredFacts` 1516-1527, `queue`'s session check 1593-1596, `status_json`'s entries 1798-1814, `say` 1834;
  - `crates/orq-cli/src/pending.rs`: `PENDING_USAGE` 18, `pending` 85-122, `entry_json` 133-168, `view_json` 170-177;
  - `crates/orq-adapter-journal/src/queue_lock.rs` (the folder make 98-104, the open 116-123, `try_lock` 129-140), `item_locks.rs` 1-3 (the text is kept after a release), `lib.rs` 870-871 (the module lines);
  - `crates/orq-adapter-agent/src/lib.rs:19` (`SESSION_MARKER` is `ORQ_SESSION`).
- Tests read at 514339c: `orq-cli`'s `pending.rs` (its fixtures 1-300, `check_schema` 720-787), `status.rs` (`check` 707-713), `status_held_locks.rs` (`lock_file`, `hold`), `closed_streams.rs` 309-320 (the print macros), `fixtures/write_set.rs` 252-259; `orq-core`'s `queue_plan.rs` and `queue_loop.rs` (its fixture 14-250); `orq-adapter-journal`'s `queue_lock.rs`.

## Discovery card

- Problem:
  - A refused, failed or interrupted item, or one whose PR stage stopped, waits for a person in `orq queue` until a person runs its rerun command by hand (item 053's `run:` line). The person cannot tell the queue "start it again", so a queue run that stopped for something the person fixed elsewhere (a flaky check, a credential, a merge) needs a hand run.
  - A person who has seen a wait and decided to leave it for later cannot say so: `orq pending` lists it in full every time, beside the waits that still need a look.
  - spec-04:23 names `orq answer <pending> <choice>` and nothing implements it: `orq answer` prints the top usage line and exits 2 (fact 3).
- Success signal, with real git and the real binary:
  - `orq answer <q> p1/901/refused/red-1 retry` on a queue whose item 901 was refused prints one line and exits 0; `orq status <q>` then shows `now p1 901: can start (resume); answered retry; …`, and `orq pending <q>` no longer lists it.
  - `orq answer <q> p1/902/wrong_test/green-1 hold` makes `orq pending <q>` print `p1/902/wrong_test/green-1: waits for a person: green ended wrong_test; answered hold` and `pending: 0 waiting for a person, 1 held by an answer; …`; a new journal row of 902 ends the hold.
  - `orq answer` is refused with `ORQ_SESSION` set, on an id `orq pending` does not list, with a choice the entry does not take, and while another writer holds the file; each refusal writes nothing.
  - A live `orq queue` starts a retried item once per answer.
- Out of this item:
  - the notifications (item 070, Limits L1);
  - answers to an item file's open decisions (Limits L2, open decision (a));
  - answers to a project entry, a `merge` entry or a fact-cleared entry (choice 4);
  - an answer read by `orq report`;
  - the board and the MCP server (ADR-004: thin adapters over this JSON later).
- Process:
  - Item 068 merges first: this item writes through its guard (choice 11). The orchestrating session queues this item only after item 068's merge, and its RED starts from main at or after that merge commit. Before the RED, the RED reads `crates/orq-adapter-journal/src/links.rs` (or the file item 068 merged in its place) and names in its report the guard functions the GREEN calls; the tests do not call them. Item 068's GREEN changes `queue_lock.rs`, `item_locks.rs` and `main.rs`, so the RED also re-reads on that main every code range this file cites and names in its report each one that moved; a criterion's expected result does not depend on a line number.
  - The RED writes five new test files, named under Acceptance criteria. It changes no existing test file.
  - Stubs (Frozen interface; an unused argument takes a leading `_`):
    - in `crates/orq-core/src/pending.rs`: `PENDING_ANSWERS_FILE`, `PendingChoice` (`parse` returns `None`, `name` returns `""`), `PendingAnswer` with its fields, `new` and the getters as written but `project` and `item`, which return `""`; `pending_current_answer` returns `None`; the trait `PendingAnswerStore`; `pending_answer` returns `Err` of any refusal; `pending_answer_session_refusal` and `pending_answer_store_refusal` return any refusal; `pending_answered_text` returns `String::new()`; `PendingEntry::answer` returns `None`, `held` `false` and `at_row` `None`;
    - in `crates/orq-core/src/queue.rs`: `ItemFacts::with_retry` and `StartedHere::with_at` return `self` unchanged;
    - in `crates/orq-core/src/status.rs`: `StatusPorts::with_answers` returns `self` unchanged; `ItemStatus::answer` and `StatusEntry::answer` return `None`;
    - in `crates/orq-adapter-journal/src/answers.rs` (new, `mod answers; pub use answers::AnswerFiles;` right after `pub use queue_lock::QueueLockFile;` in `lib.rs`): `AnswerFiles::new`, and `PendingAnswerStore for AnswerFiles` with `answers` returning `Ok(Vec::new())` and `append` returning `Err(ToolError::Failed { what: "answers".into(), detail: String::new() })`.
    - No stub in `orq-cli`: `orq answer` prints today's top usage line and exits 2 until the GREEN.
  - At RED, criterion 4 is a control (it passes at the base: the planner already holds these waits without an answer); every other criterion fails, criterion 3 included (with the stub `with_retry`, its items 902, 904 and 905 still stop at step 4 as `refused`). If a control fails, or another criterion passes, or a locked case fails, the RED stops and reports it before `shipcraft red`.
  - The RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`, then `shipcraft red`, and commits the tests, the stubs and the lock in one commit, `test: RED for item 069`.
  - The GREEN implements the stubs, adds `crates/orq-cli/src/answer.rs` (`mod answer;` and a `Some("answer") => answer::answer(&args[1..])` arm in `main`), changes `gather_projects` and `status_json` in `main.rs` and `entry_json` and `view_json` in `crates/orq-cli/src/pending.rs`, edits the docs (Behavior, "Docs"), runs `cargo fmt` and clippy, and makes one commit. The orchestrating session names `docs/specs/spec-04-cli.md`, `docs/specs/spec-05-queue-and-limits.md` and `docs/roadmap.md` in the GREEN's prompt.

## Measured for this item

Checked on 2026-12-11 on macOS (Darwin 27.2.0) with git 2.54.0 and the pinned toolchain (rustc 1.99.1), in a `git archive` copy of main 514339c in the session's scratch folder, with its own target folder, deleted afterwards. Nothing ran in the real checkout. No agent, `shipcraft` or `gh` ran.

1. The repository. `main` is at 514339c, after release 0.37.0 and item 067's L6 PR (2447167). Items 053, 065, 066 and 067 are merged. Item 068 is drafted (its docs commit is 514339c); when this file was reviewed, its branch `item/068-symlinked-writes` held its RED, GREEN and lock-close commits and was not merged. The owner's queue folder holds a queue lock, item locks, slot files and logs, and no `answers.jsonl`.
2. The id. `repository_items_keep_loading_with_cards` reads each item file's id as a number (`crates/orq-adapter-item-files/tests/item_card.rs:224`), so the item is 069 (choice 1).
3. Today's binary. `main` sends every first argument it does not know to `usage()` (`crates/orq-cli/src/main.rs:1342-1359`), so `orq answer a b c` prints `orq: usage: orq run <project> <item> [--dry-run] | orq --version` (line 49) and exits 2. A grep of `crates/*/tests` and `crates/*/src` finds no `orq answer`, no `"answer"` key and no `answers.jsonl`.
4. The planner. An ended `refused`, `failed` or `wrong_test` row holds the item at step 4 (`crates/orq-core/src/queue.rs:678-681`, through `ended_reason` 470-482), an `ok` end after the RED at step 7 (694-697), and an interrupted twice or rowless worktree at step 8 (698-702, through `resume_refusal` 501-531). A branch with no checkout (step 5, 682-689) and the old layout (step 6, 690-693) come before step 7. So a `retry` passes steps 4 (`refused` and `failed` only), 7 and 8, and the waits of steps 5 and 6, a `wrong_test` end, and every later step (Now, the card, the stale base, the areas and the limits) still apply.
5. "Started already". Step 10 (`queue.rs:707-713`) holds any item this queue process started, alive or not, for the life of the process. `Started` carries no time (`queue_loop.rs:323-329`), and `StartedHere` carries a start and whether it is alive (`queue.rs:297-311`). So without a start time, a live `orq queue` that ran an item never starts it again, `retry` or not (choice 6). The loop already holds a wall clock port (`queue_loop.rs:250`).
6. The item lock. `orq run --queue` takes the item lock right after the queue file, project, `--notify` and card checks and before anything else of the run (`main.rs:903-936`; spec-04:19 and :66), with `since` = the wall clock then (`main.rs:786`). Its text is kept after a release (`crates/orq-adapter-journal/src/item_locks.rs:1-3`), and `orq status` reads it into `ItemStatus::item_lock` (`status.rs:232`) with the holder's `since` (`item_lock.rs:38`, 85), held or not, as `held_areas` already does (`status.rs:97-115`). A queue child and the hand rerun that `orq pending` prints (`--queue=<file>`, item 053) both take it.
7. One gathering. `orq status` and `orq pending` read through `queue_view` (`main.rs:1406-1421`), and `orq queue` through `GatheredFacts` (1516-1527); both call `gather_projects` (1465-1514), which builds each project's `StatusPorts`. So answers read there reach the three commands; `StatusPorts` gains ports only through optional `with_<port>` builders (`status.rs:135-136`).
8. The JSON checks. `orq status`'s and `orq pending`'s schema cases list the keys each object must have and allow others (`crates/orq-cli/tests/status.rs:707-713`, `crates/orq-cli/tests/pending.rs:720-787`), so new keys under version 1 break none.
9. The guard. Item 068 adds no public name: its guard is a private `links.rs` in `orq-adapter-journal` and `orq-adapter-agent`, whose names "are free" (`docs/items/item-068-symlinked-writes.md:124`, 475 and 508). Its frozen parts are the behavior (a symlinked `<Q>.orq` refused before any write, `real_root`; a leaf opened with `O_NOFOLLOW`, `open`) and the details (`<Q>.orq is a symlink`; `cannot open <path>: <leaf> is a symlink`), which this item reuses.
10. The stubs, compiled. In the scratch copy at 514339c, the stubs of Process with this file's names, plus a name test in `orq-core` and in `orq-adapter-journal` that uses every new name with `use orq_core::*` and `use orq_adapter_journal::*`: `cargo fmt --all -- --check` printed nothing, and `cargo clippy --workspace --all-targets --locked -- -D warnings` exited 0. `cargo test --workspace --locked --no-fail-fast` ran 1,086 cases: 1,086 passed, 0 failed (the 1,084 locked cases and the two name tests). With this file in the copy's `docs/items`, `cargo test -p orq-adapter-item-files --locked` passed (`item_card.rs` and `item_areas.rs` load it). The scratch binary's `orq answer a b c` printed the top usage line and exited 2 (fact 3). So no locked case changes, and no glob import meets an ambiguous name.
11. Sizes of the analogues, at 514339c: `crates/orq-adapter-journal/src/queue_lock.rs` 162 lines (a folder make, a checked open, a `try_lock`, a JSON line); `crates/orq-cli/src/pending.rs` 178 lines (a command's arguments, a view and its JSON).
12. The write set. Item 067's snapshot fixture allows `<queue>.orq/**` only for a run with `--queue` (`crates/orq-cli/tests/fixtures/write_set.rs:252-259`, the lane read at 182). This item's binary cases do not use it; they check the files they name (Limits, L7). spec-04:79 lists `<Q>.orq/` and its files, and the GREEN adds `answers.jsonl` there.

## Choices

1. Why split (choice 2). The answers and the notifications share nothing but the ids. The notifications need a process that is alive when a wait starts, which is `orq queue`, and the queue plans from facts, not from the view that makes ids (fact 7). Both together are about 795 product lines, about 1,145 at 1.44x (Expected size).
2. Why key an answer to the last row (choice 5). A new row is a new attempt, and the person has not seen it. The id holds the phase and attempt of that row (item 053 choice 4), but the planner sees rows, not ids, so the row's `at` is the key both can read. A rerun that refuses before it writes a row keeps the row, so the answer still holds; choice 6 limits it to one start.
3. Why the item lock spends a `retry` (choice 6). The lock's kept text is the only fact a run leaves before its first row (fact 6), it is already read by every command that reads answers, and reading it writes nothing. A `used` line written by `orq queue` would add a second writer to the answers file and a write to the queue's plan (open decision (b)).
4. Why a start time for step 10 (choice 6). Without it, a live queue never starts an item twice (fact 5), so a `retry` would wait for the next `orq queue` process. With it, a start older than the answer no longer holds the item, and a start at or after it still does, which keeps one start per answer even when the run refuses before the item lock.
5. Why `try_lock` and a refusal (choice 7, open decision (d)). It makes the case deterministic (criterion 8) and never leaves a person's shell waiting.
6. Why readers skip and do not refuse (choice 7). `orq status`, `orq pending` and `orq queue` must keep working with a damaged answers file; with no answer, every wait stays a wait, which is today's behavior. Only `orq answer` refuses on a file it cannot read, before it writes.
7. Why held entries stay in the JSON (choice 10). A reader that does not know `held` still sees every wait. The text, read by a person, folds a held wait to its first line.

## Behavior

### The pure parts (`crates/orq-core/src/pending.rs`)

- `PendingChoice::parse(text)`: `retry` is `Retry` and `hold` is `Hold`; any other text, case included, is `None`. `name()` is `retry` or `hold`.
- `PendingAnswer::new(id, at_row, choice, at)` keeps its arguments. `project()` is the text of `id` before its first `/`; `item()` is the text between its first and second `/` (empty when `id` has fewer than two `/`).
- `pending_current_answer(answers, project, item, last_row, lock_since)`:
  1. The candidate is the last answer in `answers`' order whose `project()` equals `project`, whose `item()` equals `item`, and whose `at_row()` equals `last_row` (`None` equals `None`).
  2. No candidate: `None`.
  3. A `Retry` candidate with `lock_since` `Some(s)` and `s >= at()` (milliseconds) is spent: `None`. An earlier answer is not used then.
  4. Else the candidate.

### The planner (`crates/orq-core/src/queue.rs`)

- `ItemFacts::with_retry(at)`: the item has a current, unspent `retry` given at `at`. `merge_item` takes it together with the rows (where it takes `rows` and `merged`).
- `StartedHere::with_at(at)`: this process started it at `at`. Without it, the start has no time.
- In `decide`, with `retry` = the item's `with_retry` time:
  - step 4: an ended `refused` or `failed` row does not hold the item when `retry` is set; a `wrong_test` row holds it as today;
  - step 7 and step 8 do not hold the item when `retry` is set;
  - step 10: the item waits `StartedAlready` when some `StartedHere` of it has no time, or a time not older than `retry`, or when `retry` is not set. So with `retry` set, only starts older than the answer are passed.
  - Steps 1 to 3, 5, 6, 9 and 10a to 15 do not change.
- `queue_loop` gives each start its time: right before each spawn in `plan` it reads `ports.wall.now()`, keeps it in `Started`, and passes `StartedHere::new(…).with_at(time)` to the planner.

### `orq status` (`crates/orq-core/src/status.rs`)

- `StatusPorts::with_answers(answers)`: the queue file's answers, in file order. Answers are data, not a port, so the GREEN changes the comment above `StatusPorts` (`crates/orq-core/src/status.rs:135-136`, "a later port comes as an optional `with_<port>(self, &'a dyn <Port>) -> Self` builder") to also allow a data builder such as `with_answers`.
- `gather_project` sets each item's answer, when `with_answers` was given and the project could be read: `pending_current_answer(answers, <project name>, <item id>, <the at of the item's last row of ItemStatus::rows()>, <the item lock holder's since, held or not>)`. `ItemStatus::answer()` returns it.
- `ItemStatus::facts()` adds `with_retry(answer.at())` when that answer is `Retry`.
- Every `StatusEntry` whose item has an answer gets `answer()` = its choice, in every state. `StatusEntry::text()` does not change. The status line (`Display for StatusView`, the entry line, `crates/orq-core/src/status.rs:967-975`) prints `; answered retry` or `; answered hold` right after the text and before `; areas`. So the status line reads, for example, `now p1 901: can start (resume); answered retry; areas *; last red 1 refused`. The status JSON's `text` does not change either; its entry gains `answer` instead (below). Keeping the suffix out of `text()` keeps it off `orq pending`'s `<project>/stale_base` entry, whose `why` is the text of an item entry that waits for the stale base (`PendingEntry::of_project(name, "stale_base", stale.text().into(), …)`, `crates/orq-core/src/pending.rs:567-611`); a fresh item with a `retry` can be that entry.

### `orq pending` (`crates/orq-core/src/pending.rs`, `crates/orq-cli/src/pending.rs`)

- `PendingEntry::answer()`: for an item entry, its item's `ItemStatus::answer()`; `None` for a project entry. `at_row()`: the `at` of the item's last row (item 053's `last`), `None` with no row and for a project entry. `held()`: `answer()` is a `Hold` and the entry's action is `rerun`, `pr_stage` or `judge_test`.
- An item entry's `why` is the status entry's text followed by `; answered <choice>` when its item has an answer. A project entry's `why` never carries it, the `stale_base` entry included.
- The text: a held entry prints only its first line, `<id>: <why>`. With `h` held entries and `n` other entries, the last line is item 053's, `pending: <n> waiting for a person; orq status <Q> shows the rest`, when `h` is 0, and `pending: <n> waiting for a person, <h> held by an answer; orq status <Q> shows the rest` otherwise.
- The JSON, version 1: every entry gains `answer` (an answer object or `null`) and `held` (bool); the document gains `held` (int, the number of held entries). `count` stays the number of entries, held ones included. An answer object has `id` (str), `choice` (str), `at_row` (str or null) and `at` (str), times as `Timestamp`'s text.

### `orq answer` (`crates/orq-cli/src/answer.rs`)

`orq answer <file> <id> <choice>`, in this order:
1. Arguments: exactly three, none starting with `-`, and a choice `PendingChoice::parse` reads. Else stderr `orq: usage: orq answer <file> <id> retry|hold`, empty stdout, exit 2.
2. `ORQ_SESSION` set: `pending_answer_session_refusal("ORQ_SESSION")` on stderr, exit 1. Nothing is read.
3. `QueueFile::new().read(<file>)`; `Err(refused)`: `refused.refusal()` on stderr, exit 1.
4. `AnswerFiles::new(&spec.folder()).answers()`; `Err(e)`: `pending_answer_store_refusal(spec.file(), &e)`, exit 1.
5. `at` = `SystemClock` now, read first; then `queue_view(&spec)` (which reads the answers again through `gather_projects`) and `pending_view` as `orq pending` runs them; then `pending_answer(&view, id, choice, at)`; `Err(refusal)`: it, exit 1. The clock is read before the view: a run that takes the item lock before the view makes the item `running`, so the id is not listed and the answer is refused; a run that takes it after the view records a `since` (`take_item_lock_now`, `crates/orq-core/src/item_lock.rs`) not older than `at`, so it spends the `retry`. (This holds from item 071, which reads the item lock's `since` at the try that takes it; before item 071, a run that waited for the lock recorded the time it began to wait. A gap of one try's file checks stays: item 071's Limits, L1.) Read after the view, a lock taken in between would leave the `retry` unspent while that run goes.
6. `append` of that answer; `Err(e)`: `pending_answer_store_refusal(spec.file(), &e)`, exit 1.
7. `pending_answered_text(&answer)` and a newline on stdout, exit 0.

Every refusal goes to stderr through `say`, the line through `show` (item 063: no print macro, `crates/orq-cli/tests/closed_streams.rs:309-320`). `main` gains `Some("answer") => answer::answer(&args[1..])`; the top usage line does not change.

`pending_answer(view, id, choice, at)`: the entry of `view.entries()` (held ones included) whose `id()` equals `id`; none: the unknown-id refusal. Its action must take `choice` (choice 4: `retry` with `rerun` or `pr_stage`; `hold` with `rerun`, `pr_stage` or `judge_test`); else the no-answer refusal. Then `PendingAnswer::new(id, entry.at_row(), choice, at)`.

### The texts (frozen; `<Q>` = `spec.file()`'s `display()`, `<F>` = `<Q>.orq`)

- Session refusal, `pending_answer_session_refusal(marker)`: `orq refused: orq answer does not run inside an agent session that orq started` / `Why: <marker> is set, and orq sets it in every agent session it starts; a session never answers for a person` / `Next: answer from your own shell, outside every agent session; if this shell is not one, run unset <marker>, then run orq answer again`.
- Unknown id: `orq refused: <id> is not a wait orq pending lists for <Q>` / `Why: orq pending <Q> lists no entry with this id now; an entry leaves the list when its wait ends, and a new journal row gives it a new id` / `Next: run orq pending <Q> and answer an id it lists`.
- No answer: `orq refused: <id> takes no answer <choice>` / `Why: its action is <action>; retry answers only a rerun or pr_stage entry, and hold only a rerun, pr_stage or judge_test entry` / `Next: do what its next line in orq pending <Q> says`.
- Store, `pending_answer_store_refusal(file, error)`: `orq refused: orq answer cannot use the answers of <Q>` / `Why: <error as orq status shows a tool error: <what> failed: <detail>>` / `Next: fix what the Why line says (orq keeps the answers of <Q> in <F>/answers.jsonl), then run orq answer again`.
- `pending_answered_text`: `orq: answered <id> with retry; orq queue starts it once, within its limits and areas, and orq status names the answer`, or `orq: answered <id> with hold; orq pending lists it as held until a new journal row gives it a new id`.

Each refusal is built with `Refusal::new("orq", …)`, so each of its lines is one line.

### The answers file (`crates/orq-adapter-journal/src/answers.rs`)

`AnswerFiles::new(folder)`, `folder` = `QueueSpec::folder()` (`<F>`), touches nothing. `P` = `<F>/answers.jsonl`. Every error is `ToolError::Failed { what: "answers", detail }`.

- The line: one JSON object and `\n`, with exactly the keys `v` (1), `id` (str), `at_row` (`Timestamp` text or `null`), `choice` (`retry` or `hold`) and `at` (`Timestamp` text). Key order is not fixed.
- `answers()`:
  - `P` missing (or `<F>` missing): `Ok` of no answer; nothing is made.
  - `P` is opened read-only with `O_NONBLOCK` (links followed, as item 068's L4 keeps readers; `libc` is `orq-adapter-journal`'s dependency from item 068 on), and the open file's own metadata is read. Not a regular file: `Err`, detail `<P> is not a regular file`, and nothing is read. So a FIFO, even one swapped in after a check, cannot make a reader wait.
  - An open or read error: detail `cannot read <P>: <error>`.
  - Else every line ended by `\n`, in order; a last part with no `\n` is not read. A line is skipped when it is not a JSON object, its `v` is not 1, its `id` is not a string with at least two `/`, its `choice` is not `retry` or `hold`, its `at` is not a `Timestamp` text, or its `at_row` is neither `null` nor a `Timestamp` text.
  - It takes no lock.
- `append(answer)`:
  1. `<F>` is made when missing, with `DirBuilder` mode 0o700, as the queue lock makes it (`queue_lock.rs:98-104`); then item 068's root check: a symlinked `<F>` gives detail `<F> is a symlink`.
  2. `symlink_metadata(P)`: a symlink gives detail `cannot open <P>: answers.jsonl is a symlink` (item 068's leaf text); another kind but a regular file gives `cannot open <P>: not a regular file`; a missing file goes on.
  3. `P` is opened through item 068's leaf open: read, append, create, mode 0o600, `O_NOFOLLOW` (`ELOOP` gives the symlink detail of step 2). Another error: `cannot open <P>: <error>`.
  4. `try_lock` on that file: held elsewhere gives detail `<P> is locked by another orq answer`; another error `cannot lock <P>: <error>`.
  5. Under the lock, the file's length and, when it is above 0, its last byte (`read_at`; the file is open for reading) are read. When that byte is not `\n`, read the tail after the last `\n`, or the whole file if there is none. Parse it as `answers()` parses a line. If it is an answer, cut the file back to the length before that tail with `set_len`, then write the new line alone. Otherwise the bytes written are `\n` and then the line, as for a torn line. When the file already ends in `\n` or is empty, write the line alone. An answer becomes readable only when its own newline is written. The bytes go in one `write_all`, then `sync_data`; an error gives `cannot write <P>: <error>`; after such an error the file is cut back to its length before this append (any cut above included), so a failed write leaves no part of its line (review fix 42e2446; no case injects a write failure, and a process killed by a signal never reaches it, which is why the cut of an unterminated answer exists). So a torn last line stays one unreadable line, and the new answer is a line of its own. The lock is released when the file closes.

### `orq queue`, `orq status` and `orq pending` read the answers (`crates/orq-cli/src/main.rs`)

`gather_projects` reads `AnswerFiles::new(&spec.folder()).answers()` once per call (an `Err` gives no answer), drops every answer whose `at` is after `SystemClock` now read in that call (a clock stepped back, or a line written by hand: such a `retry` could never be spent, and a live queue would start the item at each plan; L10), and passes the rest to every project's `StatusPorts` through `with_answers`. `status_json`'s entry gains `answer`: `retry`, `hold` or `null`. Nothing else in `orq status` and `orq queue` changes.

### Docs (mechanical, in the GREEN commit)

- spec-04:23, ``- `orq answer <pending> <choice>`: resolves a pending decision.``, becomes ``- `orq answer <file> <id> retry|hold`: answers one entry that `orq pending <file>` lists. `retry` (a rerun or pr_stage entry) lets `orq queue` start the item once more, within its limits and areas; `hold` (a rerun, pr_stage or judge_test entry) keeps it waiting, and `orq pending` folds it to one line, until a new journal row gives it a new id. Each answer is one line appended to `<file>.orq/answers.jsonl` under a lock; `orq status` and `orq pending` name the answer that holds. Refused when `ORQ_SESSION` is set (item 069).``
- spec-04's write list, the queue folder's line (spec-04:79): `` `items/<project>-<id>.lock` (item 027) and the slot files (item 025).`` becomes `` `items/<project>-<id>.lock` (item 027), the slot files (item 025) and `answers.jsonl` (item 069).`` In the symlink line item 068 writes in place of spec-04:84, `the queue lock, item locks, slot files and logs)` becomes `the queue lock, item locks, slot files, logs and `answers.jsonl`)`; if item 068 merged other words there, the GREEN adds `answers.jsonl` to that list of files opened with `O_NOFOLLOW` in the same form.
- spec-04:21, `orq queue`'s line: ``never starts one item twice,`` becomes ``never starts one item twice, except once more per `retry` answer (item 069),``.
- spec-05:36, ``An item waits for a person when its last journal row is a `refused`, `failed` or `wrong test` end.`` gains after it: `` A `retry` answer that holds (item 069) lets the queue start it once more after a `refused` or `failed` end, never after a `wrong test` end.``
- spec-05:40, `Any other last row waits for a person, because a rerun after the PR stage can start a paid fix or review (item 020).` gains after it: `` A `retry` answer that holds (item 069) lets the queue resume such an item once.``
- spec-05:58, `The queue does not start the same item twice in one process.` becomes ``The queue does not start the same item twice in one process, except once more per `retry` answer given after its last start (item 069).``
- spec-05:142: `waits for 053b's answers` becomes `waits for 053b's answers (item 069)`, and the line gains at its end: ` Item 069: orq answer <file> <id> retry lets orq queue resume such an item once.`
- The roadmap's inbox idea: ``- Open: `orq answer` and the notifications (053b)`` (roadmap:94) becomes ``- Shipped: `orq answer <file> <id> retry|hold` (item 069)`` and ``- Open: the notifications (item 070); answers to an item file's open decisions``.

## Limits and open points for later items (not tested here)

- L1: the notifications are item 070: `orq queue` runs the queue file's `--notify=<program>` with the event `pending` once per new pending id it sees after a plan (in memory, per queue process), through a new `Notice` constructor without a PR (item 020's Limits), and a notify program that cannot start or exits non-zero gives one queue line, `orq queue: notify of <id> failed: <why>`, and no retry of that id in that process. No new channel: the `--notify` program is the channel. It needs the pending ids in `queue_loop` (choice 2). About 180 product lines, about 260 at 1.44x. Item 070 also decides: whether an entry held by an answer is notified (this item would say no); that the dedup is in memory only, so each new `orq queue` process notifies every current id again; and that the notify program runs synchronously, up to 10 s a notice (`docs/items/item-020-notify-timer.md:251`), so several new ids delay the loop's tick and its stop checks.
- L2: answers to an item file's open decisions (`<project>/<item>/decision/<label>`, `keep` or `reverse`) are a later item (choice 3, open decision (a)).
- L3: a `retry` whose run is refused before the item lock (a refused `--draft`, the queue file, project, `--notify` and card checks, `crates/orq-cli/src/main.rs:895-925`) is not spent: each new `orq queue` process starts it once (open decision (b)). Inside one process, step 10 starts it once per answer.
- L4: a `retry` given while the item's run is alive (the item is `running`) cannot be given: `orq pending` lists no `rerun` or `pr_stage` entry for it. A `retry` given just before a run of the item takes the lock is spent by that run.
- L5: answers belong to one queue file. Another queue file that lists the same project has its own `answers.jsonl` and does not see them. A hand run without `--queue` takes no item lock, so it spends no `retry`; it writes rows, which end the answer.
- L6: the answers file only grows; each line is about 150 bytes, and every reader reads it whole. A later item can compact it (keep the last line per item and row) under the same lock.
- L7: no case runs `orq answer` under item 067's write-set snapshot (fact 12). Its one write is `<F>/answers.jsonl` (and `<F>` when missing), which spec-04's list names after the GREEN; criteria 9 and 15 check that a refusal writes nothing.
- L8: an answers file that `orq status`, `orq pending` or `orq queue` cannot read gives no answer and no line; only `orq answer` says why (criterion 15). A view line for it is a later item.
- L9: a hold on an entry whose action later stops taking it (for example `refused` turned `branch_exists` after a worktree was removed, with no new row) is named in `orq status` (`; answered hold`) but does not fold the entry in `orq pending`.
- L10: the `at` of an answer is the wall clock of the machine that ran `orq answer`; the item lock's `since` is the wall clock of the run. Both are this machine's (spec-05: one machine). An answer whose `at` is after the reader's clock (a clock stepped back after the answer, or a line written by hand) is dropped by `gather_projects` until the clock passes it (criterion 18).
- L11: a link put on `<F>` or on `answers.jsonl` between item 068's check and the open is item 068's L1; a hard link at `answers.jsonl` is item 068's L12 (the file is append-only, so such a link only gains a line).
- L12: live check: one, tiny, by the orchestrating session after the merge, on a throwaway queue file: `orq answer` with `hold` on one entry, then `orq pending` and `orq status`. It writes only that queue file's `answers.jsonl`.
- L13: a `retry` that holds cannot be replaced or withdrawn through `orq answer`: the item plans `can_start`, so `orq pending` drops the entry (`crates/orq-core/src/pending.rs:445-450` keeps only `waits_for_person` and `running`), and `pending_answer` finds only listed ids. It ends when a run takes the item lock or a new row is written. orq offers no way to undo a mistyped `retry` (an `orq answer` cannot add a `hold` for it), so the queue starts that item's paid session; open decision (e).
- L14: a `no_rows` answer has `at_row` `null`, so it holds as long as the item has no row, a later worktree of the same id with no row included: a `hold`, or a `retry` that a hand run without `--queue` did not spend (L5), still applies to it. Any row ends it.
- L15: `ORQ_SESSION` is a convention, not a boundary, as for `orq queue` (`queue_session_refusal`, `crates/orq-core/src/queue_loop.rs:179-191`, tells a shell to unset it). A session that unsets it, or appends to `answers.jsonl` itself, can answer. Closing that is not this item's.
- L16: a `retry` on a `refused` or `failed` entry whose worktree is removed afterwards, with its branch kept and no new row, is not spent and does not start: the item stops at step 5, `BranchExists` (`crates/orq-core/src/queue.rs:682-689`; criterion 3's 902), its entry becomes `clean_branch`, and `orq status` names `; answered retry` on it. The hand rerun `orq pending` printed still works, as a worktree is rebuilt from the branch (`crates/orq-cli/src/main.rs:778-783`). Same family as L9.
- L17: PR 114 review round 2, Blocking 1: a write killed before its newline (for example by SIGXFSZ) can leave a complete answer without running rollback. Step 5 discards that tail so a later append cannot make an interrupted `retry` live.

## Frozen interface

New in `crates/orq-core/src/pending.rs`, re-exported from `orq_core` as today (`pub use pending::*;`). Bodies are the GREEN's; the stubs are in Process.

```rust
/// Item 069: the answers file under `<file>.orq`.
pub const PENDING_ANSWERS_FILE: &str = "answers.jsonl";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PendingChoice {
    Retry,
    Hold,
}
impl PendingChoice {
    pub fn parse(text: &str) -> Option<PendingChoice>;
    pub fn name(self) -> &'static str;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingAnswer {
    id: String,
    at_row: Option<Timestamp>,
    choice: PendingChoice,
    at: Timestamp,
}
impl PendingAnswer {
    pub fn new(id: &str, at_row: Option<Timestamp>, choice: PendingChoice, at: Timestamp) -> PendingAnswer;
    pub fn id(&self) -> &str;
    pub fn project(&self) -> &str;
    pub fn item(&self) -> &str;
    pub fn at_row(&self) -> Option<Timestamp>;
    pub fn choice(&self) -> PendingChoice;
    pub fn at(&self) -> Timestamp;
}

pub fn pending_current_answer<'a>(
    answers: &'a [PendingAnswer],
    project: &str,
    item: &str,
    last_row: Option<Timestamp>,
    lock_since: Option<Timestamp>,
) -> Option<&'a PendingAnswer>;

/// Port: the answers file of one queue file (item 069).
pub trait PendingAnswerStore {
    fn answers(&self) -> Result<Vec<PendingAnswer>, ToolError>;
    fn append(&self, answer: &PendingAnswer) -> Result<(), ToolError>;
}

pub fn pending_answer(
    view: &PendingView,
    id: &str,
    choice: PendingChoice,
    at: Timestamp,
) -> Result<PendingAnswer, Refusal>;
pub fn pending_answer_session_refusal(marker: &str) -> Refusal;
pub fn pending_answer_store_refusal(file: &Path, error: &ToolError) -> Refusal;
pub fn pending_answered_text(answer: &PendingAnswer) -> String;

impl PendingEntry {
    // items 053 and 066's getters, unchanged, and:
    pub fn answer(&self) -> Option<&PendingAnswer>;
    pub fn held(&self) -> bool;
    pub fn at_row(&self) -> Option<Timestamp>;
}
```

New methods on today's types:

```rust
impl ItemFacts { pub fn with_retry(self, at: Timestamp) -> Self; }                 // queue.rs
impl StartedHere { pub fn with_at(self, at: Timestamp) -> Self; }                  // queue.rs
impl<'a> StatusPorts<'a> { pub fn with_answers(self, answers: &'a [PendingAnswer]) -> Self; } // status.rs
impl ItemStatus { pub fn answer(&self) -> Option<&PendingAnswer>; }                // status.rs
impl StatusEntry { pub fn answer(&self) -> Option<PendingChoice>; }                // status.rs
```

New in `orq-adapter-journal` (`crates/orq-adapter-journal/src/answers.rs`, `pub use answers::AnswerFiles;`):

```rust
pub struct AnswerFiles { /* private */ }
impl AnswerFiles { pub fn new(folder: &Path) -> AnswerFiles; }
impl PendingAnswerStore for AnswerFiles { /* The answers file */ }
```

The `orq` binary: `orq answer <file> <id> retry|hold`, usage line `orq: usage: orq answer <file> <id> retry|hold`, exit codes 0, 1 and 2, the texts under Behavior, "The texts", and the line format and details under "The answers file". `orq status` and `orq pending` as under Behavior.

Not frozen: item 068's guard names (choice 11), and the texts of errors under "The answers file" that hold an OS error.

Unchanged and called by the tests, as at 514339c: `Timestamp` (`parse`, `from_unix_millis`, `unix_millis`, its `Display`), `ToolError`, `Phase`, `JournalRow`, `AttemptStart`, `AttemptEnd`, `AttemptKey`, `AttemptResult`, `ItemFacts` (`new`, `with_rows`, `with_worktree`, `with_branch`, `with_old_layout`, `with_areas`, `with_item_lock`, `with_recorded_areas`), `ProjectFacts`, `QueueEntry`, `QueueList`, `QueueProject`, `QueueLimits`, `QueueStart`, `StartKind`, `StartedHere::new`, `EntryState`, `PersonReason`, `WaitReason`, `Areas`, `plan_queue`, `queue_loop` and `QueuePorts` with the fixture of `crates/orq-core/tests/queue_loop.rs`; `QueueFile::new`, `QueueFile::read`; the `orq` binary's `status`, `pending` and `queue`; `fixtures/run_support.rs`'s `Case`; `std::fs::File::try_lock`.

## Acceptance criteria (countable)

Each criterion is one `#[test]` function with the name given, unless it says otherwise. "Fails at the base" holds for every criterion but the control (4). Times: `T0` = `2026-01-05T10:00:00.000Z`, `T1` = `2026-01-05T10:05:00.000Z`, `T2` = `2026-01-05T10:10:00.000Z`, `A` = `2026-01-05T11:00:00.000Z`, `A1` = `2026-01-05T11:01:00.000Z`, `A2` = `2026-01-05T11:02:00.000Z`, each through `Timestamp::parse`; `ms(t, d)` is `Timestamp::from_unix_millis(t.unix_millis() + d)` (or minus).

### The pure parts (`crates/orq-core/tests/pending_answer_parts.rs`)

1. `choices_answers_and_the_answer_that_holds`.
   - `PendingChoice::parse`: `"retry"` is `Retry`, `"hold"` is `Hold`; `"Retry"`, `"HOLD"`, `""`, `"keep"` and `" retry"` are `None`. `Retry.name()` is `retry`, `Hold.name()` is `hold`.
   - `PendingAnswer::new("p1/901/refused/red-1", Some(T1), Retry, A)`: `id()` as given, `project()` `p1`, `item()` `901`, `at_row()` `Some(T1)`, `choice()` `Retry`, `at()` `A`. `"p1/905/no_rows"` gives `item()` `905`; `"p1/stale_base"` gives `project()` `p1` and `item()` `""`.
   - With `L` = `[h1 = (p1/901/refused/red-1, T1, Hold, A), r1 = (p1/901/refused/red-1, T1, Retry, A1), o = (p1/902/failed/green-1, T1, Hold, A), r0 = (p1/901/refused/red-1, T0, Retry, A2), n = (p1/905/no_rows, None, Retry, A)]`: `pending_current_answer(&L, "p1", "901", Some(T1), None)` is `r1` (the last for that row; `r0` names another row); with `Some(T0)` it is `r0`; with `None` it is `None`; `("p1", "90", Some(T1))` and `("p2", "901", Some(T1))` are `None`; `("p1", "905", None)` is `n`, and `("p1", "905", Some(T1))` is `None`.
2. `a_retry_is_spent_by_an_item_lock_taken_at_or_after_it`. With `r` = `(p1/901/refused/red-1, T1, Retry, A)` alone: `lock_since` `None` gives `r`; `Some(ms(A, -1))` gives `r`; `Some(A)` gives `None`; `Some(ms(A, 1))` gives `None`. With `h` = the same with `Hold` alone: `Some(A1)` gives `h` (a hold is never spent). With `[h, r1]` (`r1` a `Retry` at `A1`) and `Some(A2)`: `None` (the spent `r1` is the last, and `h` is not used).

### The planner (`crates/orq-core/tests/queue_plan_answers.rs`)

Helpers as in `crates/orq-core/tests/queue_plan.rs`. Each item has its own area: `with_areas(Areas::named(&["a<id>"]))`, and, when it has a worktree, also `with_recorded_areas(Areas::named(&["a<id>"]))`, since a worktree item with no recorded areas holds the whole project (`queue.rs:562-567`). `QueueProject::new("p1", 9)`, `QueueLimits::new(9, 2, 1)`, every entry in Now unless a criterion says otherwise, and no `StartedHere` unless it says so. Rows are built with `JournalRow`'s start and end types for the phase, attempt and result named.

3. `retry_never_passes_a_wrong_test_a_kept_branch_or_the_later_waits`. One `plan_queue` call per bullet, with only that bullet's items in the file; each item with `with_retry(A)` but 906:
   - 901 with a worktree and rows `start green 1`, `end green 1 wrong_test`: `WaitsForPerson(WrongTest(Green))`;
   - 902 with a branch, no worktree, rows `start red 1`, `end red 1 refused`: `WaitsForPerson(BranchExists)`;
   - 903 with the old layout and rows `start green 1`, `end green 1 ok`: `WaitsForPerson(OldLayout)`;
   - 904 in Next, with a worktree and rows `start red 1`, `end red 1 refused`: `Waits(NotInNow)`;
   - 905 with a worktree, rows `start red 1`, `end red 1 refused`, areas and recorded areas `["shared"]`, beside 906 (Now, after 905) with an item lock, a worktree and recorded areas `["shared"]`: 905 `Waits(AreaHeld { holder: "906", area: "shared" })`, 906 `Running`.
4. `without_an_answer_the_person_waits_stay` (a control). The items of criterion 5, in one plan as there, without `with_retry`: 901 `WaitsForPerson(Refused(Red))`, 902 `Failed(Green)`, 903 `OkEnd(Green)`, 904 `TwoInterrupts(Green)`, 905 `NoRows`, 906 `Refused(Red)`; `starts()` is empty.
5. `retry_starts_an_item_a_person_would_otherwise_have_to_rerun`. Each with `with_retry(A)`: 901 with a worktree and rows `start red 1`, `end red 1 refused`: `CanStart(Resume)`; 902 with a worktree, `start green 1`, `end green 1 failed`: `CanStart(Resume)`; 903 with a worktree, `start red 1`, `end red 1 ok`, `start green 1`, `end green 1 ok`: `CanStart(Resume)`; 904 with a worktree, `start green 1`, `end green 1 interrupted`, `start green 2`, `end green 2 interrupted`: `CanStart(Resume)`; 905 with a worktree and no row: `CanStart(Resume)`; 906 with no worktree and no branch, `start red 1`, `end red 1 refused`: `CanStart(Fresh)`. All six in one `plan_queue` call; `starts()` names 901 to 906 in that order.
6. `a_start_older_than_the_retry_no_longer_holds_the_item`. 901 as in criterion 5, with `with_retry(A)`, and one `StartedHere::new(QueueStart::new("p1", "901", Resume, <its areas>), false)`:
   - with no time: `Waits(StartedAlready)`;
   - `.with_at(ms(A, -1))`: `CanStart(Resume)`;
   - `.with_at(A)`: `Waits(StartedAlready)`;
   - `.with_at(ms(A, -1))` and a second record `.with_at(A1)`: `Waits(StartedAlready)`;
   - no `with_retry`, `.with_at(T0)`: `WaitsForPerson(Refused(Red))` (step 4 comes first).

### The loop (`crates/orq-core/tests/queue_loop_answers.rs`)

7. `a_live_queue_starts_a_retried_item_once_per_answer`. The fixture of `crates/orq-core/tests/queue_loop.rs` (its `Shared`, `Time`, `Facts`, `Held`, `Children` and `Fixture`), copied, with one change: the copy's `WallClock::now` returns `ms(A1, <the simulated time in ms>)`, where the original returns the constant `t()` (`crates/orq-core/tests/queue_loop.rs:104-108`; simulated time moves only in `Clock::sleep`, :96-103). So a start the loop makes at simulated time `n` is recorded at `ms(A1, n)`. All times below are fixed; none is computed from a clock read inside the case.
   - Spec: Now `p1 901`. `f.ends(&[("901", 1000, 0)])`: `ends` holds one end per item and `try_wait` ends a child once the time is past it (:179-193), so the first child of 901 ends at 1,000 ms and every later child of 901 ends at its first wait.
   - Facts at simulated time `n`: 901 with a worktree, its areas and recorded areas `a901`, and rows `start red 1`, `end red 1 refused`; plus `with_retry(A)` while `n` < 60000, `with_retry(ms(A1, 60000))` while 60000 <= `n` < 300000, and no `with_retry` from 300000 on.
   - `Held` at `n`: `[("p1", "999")]` (an item the file does not list, and which the facts leave out: the copied facts closure takes only the time, :132) while `n` < 300000, then empty. A held lock keeps the loop from ending (`idle`, `crates/orq-core/src/queue_loop.rs:896-911`), as in that file's case 8, `idle_waits_for_a_working_lock_listing_and_passes_held_ids_to_gather`; the loop plans again at each child's end and every 30 s (`QUEUE_TICK`, :12, and the loop, :1052-1075). If the copied fixture cannot keep the loop alive this way, the RED stops and reports.
   - `queue_loop` without `--once` returns `Ok(QueueEnd::Idle)`, and `f.times("spawn")` has exactly two values: 0 and one `n2` with 60000 <= `n2` < 300000. That is:
     - the first plan, at 0, starts `p1 901` (resume), recorded at `A1`, which is not older than `A`: no other spawn while `n` < 60000;
     - the first plan at or after 60000 starts it once more (the start at `A1` is older than `ms(A1, 60000)`), recorded at `ms(A1, n2)`, which is not older than that retry: no third spawn while that retry stays;
     - from 300000 the retry is gone and `Held` is empty: 901 waits for a person (step 4), and the loop ends with no other spawn.

### The answers file (`crates/orq-adapter-journal/tests/answer_files.rs`)

A new file with its own case folder under `CARGO_TARGET_TMPDIR`, canonical, removed on drop. `F` = `<case>/q.toml.orq`, `P` = `F/answers.jsonl`. `a1` = `PendingAnswer::new("p1/901/refused/red-1", Some(T1), Retry, A)`, `a2` = `PendingAnswer::new("p1/905/no_rows", None, Hold, A1)`. `fail(detail)` = `ToolError::Failed { what: "answers".into(), detail }`.

8. `answers_append_one_line_each_and_reads_skip_what_they_cannot_read`.
   - `AnswerFiles::new(&F).answers()` is `Ok(vec![])`, and `F` does not exist afterwards.
   - `append(&a1)`, then `append(&a2)`: both `Ok`. `F` is a folder with mode 0o700, `P` a regular file with mode 0o600. `P` has exactly two lines, each ending with `\n`; line 1, read with `serde_json`, is an object with exactly the keys `v`, `id`, `at_row`, `choice` and `at`, equal to `1`, `"p1/901/refused/red-1"`, `"2026-01-05T10:05:00.000Z"`, `"retry"` and `"2026-01-05T11:00:00.000Z"`; line 2 has `at_row` `null` and `choice` `"hold"`. `answers()` is `Ok(vec![a1, a2])`.
   - The test appends these lines to `P` by hand: `not json\n`; the line of `a1` with `v` 2; with `id` `"p1-901"`; with `choice` `"keep"`; with `at` `"yesterday"`; with `at_row` `5`; then the line of `a1` with `choice` `"hold"` (`a3`); then the cut-off line `{"v":1,"id":"p1/9` with no `\n`. `answers()` is `Ok(vec![a1, a2, a3])`.
   - `append(&a4)`, `a4` = `PendingAnswer::new("p1/902/failed/green-1", Some(T1), Hold, A2)`: `Ok`. `P` ends with the bytes `{"v":1,"id":"p1/9`, `\n`, the line of `a4` and `\n`, and `answers()` is `Ok(vec![a1, a2, a3, a4])`: the cut-off line stays one unread line, and `a4` is not glued to it.
9. `append_refuses_while_another_holds_the_lock`. After `append(&a1)`, the test opens `P` read and write and takes `File::try_lock`. `append(&a2)` is `Err(fail("<P> is locked by another orq answer"))`, and `P`'s bytes are unchanged; `answers()` is `Ok(vec![a1])` while the lock is held. The test drops its file; `append(&a2)` is `Ok`, and `answers()` is `Ok(vec![a1, a2])`.
10. `append_refuses_symlinks_and_reads_only_a_regular_file`. Each part in its own case folder.
    - (a) `F` -> an empty folder `elsewhere` (`std::os::unix::fs::symlink`): `append(&a1)` is `Err(fail("<F> is a symlink"))`; `elsewhere` stays empty.
    - (b) `F` a folder, `outside.jsonl` in the case folder holding `keep\n`, `P` -> `../outside.jsonl`: `append(&a1)` is `Err(fail("cannot open <P>: answers.jsonl is a symlink"))`; `outside.jsonl` still holds `keep\n`.
    - (c) `F` a folder and `/usr/bin/mkfifo P` run by the test: `answers()` is `Err(fail("<P> is not a regular file"))` and `append(&a1)` is `Err(fail("cannot open <P>: not a regular file"))`, each returning within 10 s (each runs on a thread that the test joins with a 10 s limit, and fails past it).

### The binary (`crates/orq-cli/tests/answer.rs`)

Fixtures: adapted from `crates/orq-cli/tests/pending.rs` and copied into this file: `Case` from `fixtures/run_support.rs` (`#[path = "fixtures/run_support.rs"] #[allow(dead_code)] mod support;`); its `Fixture` (`R` = its `c.root`, and `P1` and `Q` = `R/queues/q.toml` its fields `p1` and `q`; `queue(…)`; `item(p, i)`, two arguments, as at :177; `wt(p, i)`; `rows`; `command(args)`; `json`; `last(n)`, :245, written `LAST(n)` here); its free functions `start`, `end`, `ok`, `lines`, `block` and `snap(root)` (:75; `snap()` here is `snap(R)`); and its `git` and `gh` shims. `F` = `R/queues/q.toml.orq`. The RED may rename these helpers; what they write and read is as there.
- `orq(args)`: as `command(args)` there (:211-229) without the `pending` it puts first, so `args` are given whole (the subcommand first); `ORQ_SESSION` removed unless a criterion sets it.
- `ans(lines)` writes `F/answers.jsonl` (creating `F`) with one JSON line per `(id, at_row, choice, at)`, keys `v` 1, `id`, `at_row` (a time text or `null`), `choice`, `at`, each line ended by `\n`.
- `lock_since(id, since)` writes `F/items/p1-<id>.lock` (creating `F/items`) with `{"v":1,"pid":4242,"project":"p1","id":"<id>","areas":"*","since":"<since>"}` and a newline, not locked, as `status_held_locks.rs` writes a kept holder.
- `USAGE` = `orq: usage: orq answer <file> <id> retry|hold`. `REF(what, why, next)` = the three lines `orq refused: <what>`, `Why: <why>`, `Next: <next>`.
- `REFUSED_901` = `item(P1, "901")`, `wt(P1, "901")`, `rows(P1, [start 901 red 1 at T0, end 901 red 1 at T1 refused])`.

11. `usage_errors_read_and_write_nothing`. `queue([p1], ["p1 901"], [], [], [])` and `REFUSED_901`. Each of `answer`, `answer <Q>`, `answer <Q> p1/901/refused/red-1`, `answer <Q> p1/901/refused/red-1 retry extra`, `answer <Q> -x retry`, `answer <Q> p1/901/refused/red-1 --json`, `answer <Q> p1/901/refused/red-1 maybe` and `answer <Q> p1/901/refused/red-1 Retry` exits 2 with empty stdout and stderr exactly `USAGE` and a newline; `F` does not exist afterwards. `orq` with no argument still prints today's top usage line (`main.rs:49`) and exits 2.
12. `inside_a_session_nothing_is_read_or_written`. As criterion 11's setup, with `ORQ_SESSION` = `053`. `answer <Q> p1/901/refused/red-1 retry` exits 1 with empty stdout and stderr exactly `REF("orq answer does not run inside an agent session that orq started", "ORQ_SESSION is set, and orq sets it in every agent session it starts; a session never answers for a person", "answer from your own shell, outside every agent session; if this shell is not one, run unset ORQ_SESSION, then run orq answer again")` and a newline; `F` does not exist. `answer <R/queues/none.toml> p1/901/refused/red-1 retry` (no such file) gives the same three lines: the session check comes before the queue file is read.
13. `retry_lets_the_queue_resume_the_item_and_status_names_it`. `REFUSED_901`; `queue([p1], ["p1 901"], [], [], [])`.
    - `pending <Q>`'s JSON has one entry, id `p1/901/refused/red-1`, `answer` `null`, `held` `false`; the document's `held` is `0`.
    - `answer <Q> p1/901/refused/red-1 retry`: exit 0, empty stderr, stdout exactly `orq: answered p1/901/refused/red-1 with retry; orq queue starts it once, within its limits and areas, and orq status names the answer` and a newline. `F/answers.jsonl` has exactly one line: an object with exactly the keys `v` (1), `id` (`p1/901/refused/red-1`), `at_row` (`2026-01-05T10:05:00.000Z`), `choice` (`retry`) and `at`, a `Timestamp` text within the wall clock the test read before and after the run (in milliseconds; before rounded down to the second).
    - `status <Q>`: a line that starts with `now p1 901: can start (resume); answered retry; `; in its JSON, the entry of 901 has `state` `can_start`, `start` `resume` and `answer` `retry`, and its `text` holds no `answered` (the suffix is the line's, not `StatusEntry::text()`'s).
    - `pending <Q>`: `lines` exactly `orq pending of <Q>` and `LAST(0)`.
    - Then 905: `item(P1, "905")` and `wt(P1, "905")` with no row and `queue([p1], ["p1 905"], [], [], [])` (901 left out: as a resumed item it would hold the whole project, and 905 would wait for its area). `answer <Q> p1/905/no_rows retry`: exit 0; the file's second line has `id` `p1/905/no_rows` and `at_row` `null`; `status <Q>` has a line that starts with `now p1 905: can start (resume); answered retry`.
14. `hold_folds_the_wait_until_a_new_row`. `item(P1, "901")`, `item(P1, "902")`; `wt(P1, "901")`, `wt(P1, "902")`; rows `start 901 red 1, end 901 red 1 ok, start 901 green 1 at T0, end 901 green 1 at T1 ok, start 902 green 1 at T0, end 902 green 1 at T1 wrong_test` (no `wrong_test` key); `queue([p1], ["p1 901", "p1 902"], [], [], [])`.
    - `answer <Q> p1/901/ok_end/green-1 hold` and `answer <Q> p1/902/wrong_test/green-1 hold`: each exit 0, stdout exactly `orq: answered <id> with hold; orq pending lists it as held until a new journal row gives it a new id` and a newline.
    - `pending <Q>`: `lines` exactly `orq pending of <Q>`, `p1/901/ok_end/green-1: waits for a person: green ended ok; answered hold`, `p1/902/wrong_test/green-1: waits for a person: green ended wrong_test; answered hold`, `pending: 0 waiting for a person, 2 held by an answer; orq status <Q> shows the rest`. In its JSON: `count` 2, `held` 2; each entry has `held` `true` and `answer` an object with `choice` `hold` and `at_row` `2026-01-05T10:05:00.000Z`. `status <Q>` has a line that starts with `now p1 901: waits for a person: green ended ok; answered hold; `.
    - `answer <Q> p1/901/ok_end/green-1 retry` (a held entry takes a new answer): exit 0. `status <Q>` has a line that starts with `now p1 901: can start (resume); answered retry; `. `pending <Q>`: `lines` exactly `orq pending of <Q>`, the 902 line above, `pending: 0 waiting for a person, 1 held by an answer; orq status <Q> shows the rest`.
    - Then rows gain `start 902 green 2 at T2, end 902 green 2 at T2 refused`. `pending <Q>`: no line contains `answered`; the block of `p1/902/refused/green-2` has its full lines, its first `p1/902/refused/green-2: waits for a person: green ended refused` and its `  run: ` line; the last line is `LAST(1)`. `answer <Q> p1/902/wrong_test/green-1 retry` now gives the unknown-id refusal of criterion 15.
15. `answers_that_do_not_fit_are_refused_and_write_nothing`. `REFUSED_901`; `item(P1, "902")`, `wt(P1, "902")`, rows of 902 `start green 1 at T0, end green 1 at T1 wrong_test`; `item(P1, "903")` and `git branch item/903-w` in `P1` (no rows); `item(P1, "904")` (fresh); `queue([p1], ["p1 901", "p1 902", "p1 903", "p1 904"], [], [], [])`. Each run below exits 1, with empty stdout and stderr exactly the three lines and a newline; `F/answers.jsonl` does not exist after all of them:
    - `answer <Q> p1/902/wrong_test/green-1 retry`: `REF("p1/902/wrong_test/green-1 takes no answer retry", "its action is judge_test; retry answers only a rerun or pr_stage entry, and hold only a rerun, pr_stage or judge_test entry", "do what its next line in orq pending <Q> says")`;
    - `answer <Q> p1/903/branch_exists hold`: the same with `p1/903/branch_exists`, `hold` and `clean_branch`;
    - `answer <Q> p1/904/no_rows retry`, `answer <Q> p1/901/refused/red-2 retry` and `answer <Q> p1/901/refused retry`: each `REF("<id> is not a wait orq pending lists for <Q>", "orq pending <Q> lists no entry with this id now; an entry leaves the list when its wait ends, and a new journal row gives it a new id", "run orq pending <Q> and answer an id it lists")`;
    - `answer <R/queues/none.toml> p1/901/refused/red-1 retry`: exactly `QueueFile::new().read(<that path>).unwrap_err().refusal()` and a newline.
16. `the_answers_file_is_locked_linked_or_unreadable`. `REFUSED_901`; `queue([p1], ["p1 901"], [], [], [])`. `NEXT` = `fix what the Why line says (orq keeps the answers of <Q> in <F>/answers.jsonl), then run orq answer again`. Each refusal exits 1 with empty stdout:
    - (a) `F` made and `F/answers.jsonl` created empty; the test opens it and takes `File::try_lock`. `answer <Q> p1/901/refused/red-1 retry`: stderr exactly `REF("orq answer cannot use the answers of <Q>", "answers failed: <F>/answers.jsonl is locked by another orq answer", NEXT)`; the file is still empty.
    - (b) the lock dropped and `F` removed; `F` -> an empty folder `R/elsewhere`: the same with Why `answers failed: <F> is a symlink`; `R/elsewhere` stays empty.
    - (c) the link removed; `F` a folder with `F/answers.jsonl` a folder: Why `answers failed: <F>/answers.jsonl is not a regular file`. Then `status <Q>` and `pending <Q>` are each `ok`: `status`'s line of 901 starts with `now p1 901: waits for a person: red ended refused; ` and holds no `answered`, and `pending` lists `p1/901/refused/red-1` with its full block.
17. `a_retry_is_spent_once_a_run_takes_the_item_lock`. `REFUSED_901`; `queue([p1], ["p1 901"], [], [], [])`; `ans([("p1/901/refused/red-1", T1, "retry", A)])`.
    - `status <Q>`: the line of 901 starts with `now p1 901: can start (resume); answered retry; `.
    - `lock_since("901", "2026-01-05T11:00:00.000Z")` (equal to `A`): the line of 901 starts with `now p1 901: waits for a person: red ended refused; ` and holds no `answered`; `pending <Q>` lists `p1/901/refused/red-1` with its full block, and its JSON entry has `answer` `null` and `held` `false`.
    - `lock_since("901", "2026-01-05T10:59:59.999Z")`: the line of 901 starts with `now p1 901: can start (resume); answered retry; ` again.
18. `readers_skip_bad_lines_and_write_nothing`. `REFUSED_901`; `queue([p1], ["p1 901"], [], [], [])`.
    - With no `F`: `status <Q>`, `status <Q> --json`, `pending <Q>` and `pending <Q> --json` are each `ok`, and `F` does not exist afterwards.
    - `F/answers.jsonl` written by hand with the lines `garbage`, `{"v":2,"id":"p1/901/refused/red-1","at_row":"2026-01-05T10:05:00.000Z","choice":"retry","at":"2026-01-05T11:00:00.000Z"}`, then `ans`'s line for `("p1/901/refused/red-1", T1, "hold", A)`, each with `\n`, then `ans`'s line for `("p1/901/refused/red-1", T1, "retry", A1)` with no `\n`. `b` = `snap()`. `pending <Q>`: `lines` exactly `orq pending of <Q>`, `p1/901/refused/red-1: waits for a person: red ended refused; answered hold`, `pending: 0 waiting for a person, 1 held by an answer; orq status <Q> shows the rest`. `status <Q>`, `status <Q> --json` and `pending <Q> --json` are `ok`. `snap()` equals `b`.
    - `F/answers.jsonl` replaced by `ans([("p1/901/refused/red-1", T1, "retry", 2999-01-01T00:00:00.000Z)])`, an answer after every clock: `status <Q>` is `ok`, its line of 901 starts with `now p1 901: waits for a person: red ended refused; ` and holds no `answered`, and `pending <Q>` lists `p1/901/refused/red-1` with its full block (`gather_projects` drops it).
    - `F/answers.jsonl` replaced by a FIFO (`/usr/bin/mkfifo`): `status <Q>` and `pending <Q>`, each started with `spawn` and polled with `try_wait` every 50 ms, exit 0 within 10 s (the test kills a child alive at 10 s and fails); `pending`'s text lists `p1/901/refused/red-1` with its full block.

Every binary run but criterion 18's last two is started with `output()`. No other criterion puts a FIFO where `orq` reads. Every answer time a case writes is fixed, and criterion 13 bounds the one `orq answer` writes by the test's own clock.

### Docs (no test; the orchestrating session checks them)

19. On the PR's head, each of these commands prints the number after it:

    ```sh
    grep -c 'orq answer <file> <id> retry|hold' docs/specs/spec-04-cli.md         # 1
    grep -c '`answers.jsonl` (item 069)' docs/specs/spec-04-cli.md                 # 1
    grep -c 'except once more per `retry` answer (item 069)' docs/specs/spec-04-cli.md  # 1
    grep -c 'Item 069:' docs/specs/spec-05-queue-and-limits.md                     # 1
    grep -c 'answer that holds (item 069)' docs/specs/spec-05-queue-and-limits.md  # 2
    grep -c 'except once more per `retry` answer given after its last start (item 069)' docs/specs/spec-05-queue-and-limits.md  # 1
    grep -c '053b' docs/roadmap.md                                                 # 0
    ```

    A missing docs line is added on main after the merge as a docs-only commit, and the PR notes it.

### Locked cases the change could affect

None changes, and none is expected to fail (fact 10):
- `pending.rs`, `pending_evidence.rs`, `status*.rs` and `queue*.rs` in `orq-cli`: with no answers file, no text changes, and the JSON gains keys their schema checks allow (fact 8);
- `queue_plan.rs`, `plan_card.rs`, `queue_loop.rs` and the other planner and loop cases in `orq-core`: with no `with_retry`, steps 4, 7, 8 and 10 decide as today; `StartedHere::new` is unchanged, and a start with no time holds its item as today;
- `closed_streams.rs`: `answer.rs` holds no print macro, and the crate's `forbid` block in `main.rs` covers it; `argv_utf8.rs` and `short_flags.rs`: the top usage line does not change;
- `run_queue.rs`, `run_item_lock.rs` and `status_held_locks.rs`: the item lock and its text do not change;
- `item_card.rs`, `item_areas.rs` and `item_shipped_fix.rs`: this file loads, its `Area:` is valid, its card is complete, and it has no `Fixes release:` line;
- `orq-arch`'s blueprint case: no crate and no dependency is added (`serde_json` is already `orq-adapter-journal`'s);
- item 068's cases: the guard does not change; `AnswerFiles` only calls it.

Which case covers which rule's boundary (red.md's "two cases per rule"):
- the answer that holds: 1 (the last line for the row, another row, another item, `no_rows`), 13 and 14 (written by the binary, replaced, ended by a new row), 18 (bad and torn lines, an answer dated after the clock);
- spending: 2 (the lock's `since` at the answer's millisecond), 17 (through the binary, both sides);
- the planner: 5 (each answerable wait), 3 (what a `retry` never passes), 4 (the control: no answer), 6 (step 10 at the answer's millisecond), 7 (a live queue, once per answer);
- what can be answered: 13 and 14 (allowed), 15 (refused: action, unknown, old and short ids);
- the file: 8 (format, mode, skipped lines, an append after a torn line), 9 (the lock), 10 and 16(b) (item 068's guard, a FIFO), 16 (refusals), 18 (readers write nothing and never wait);
- the session: 12 (before the queue file);
- the arguments: 11.

## Expected size

18 new test cases (criteria 1 to 18) and no locked case changed: 18, under the caps of 24 and 40. At RED, 17 fail and 1 passes (the control, criterion 4). Each criterion is one case; none may split. If the RED cannot cover a criterion within that, it stops before `shipcraft red` and reports.

Product lines (non-test code), predicted against the analogues of fact 11:
- `crates/orq-core/src/pending.rs`, about 235: `PendingChoice` 15, `PendingAnswer` and its getters 45, `pending_current_answer` 25, the port 8, `pending_answer` 40, the four texts 45, the entry's three getters and their fill in `pending_view` 35, the held line and the last line 20;
- `crates/orq-core/src/queue.rs`, about 40 (the retry fact, `merge_item`, steps 4, 7, 8 and 10, `StartedHere`'s time); `queue_loop.rs`, about 8;
- `crates/orq-core/src/status.rs`, about 55 (the ports' answers, `ItemStatus`'s answer and `facts`, `StatusEntry`'s answer, and the status line's suffix);
- `crates/orq-adapter-journal/src/answers.rs`, about 150 (`queue_lock.rs`, 162 lines, holds the same folder make, checked open and `try_lock`; plus the reader's `O_NONBLOCK` open and the append's torn-line check), and 2 in `lib.rs`;
- `crates/orq-cli`: `answer.rs` about 85; `main.rs` about 14 (`mod`, the arm, `gather_projects` with its drop of future answers, `status_json`); `pending.rs` about 15 (the JSON's `answer`, `held` and the document's `held`);
- docs: about 10 lines (spec-04, spec-05, the roadmap).

About 615 product lines, about 885 at 1.44x (item 049a's measured overrun in `orq-core`), under the 1,000-line split rule. The notifications (item 070) would add about 180, about 1,145 at 1.44x together, which is why they are split out (choice 2). Tests: about 1,100 lines, for information only.
