# Item 098: `orq status --json` gives each item its `title` and, while its queue run holds the item lock, the `step` that run is in

Lane: behavior
Area: app, json, journal, queue, run, status
Branch: item/098-status-title-and-step

A new behavior asked for by the desktop app, not a fix of shipped behavior: no `Fixes release:` line, `shipcraft red` without `--fix`. The app's board shows each item of a queue with its title and, for a running item, where its run is. Today it would have to read the item files itself for the title, which the owner ruled out (the app never reads item files), and nothing tells it the step: `orq status` is a separate process from the `orq run` doing the work, and the run keeps its step only in memory (item 079's `RunState`, folded from its events, which item 095 moves into `orq-app`). This item adds two keys to each object of `projects[].items[]` in the `orq-status` v1 document, `title` and `step`, as ADR-012 allows (a v1 document only gains keys), and makes a `--queue` run record its step in one small file of its queue folder, next to its item lock, which `orq status` reads only while that lock is held. The text view of `orq status` does not change. 21 new cases; one locked case changes in place (item 085's `orq-status` golden file gains the two keys).

Status: draft by Claude, written on 2026-12-12 at 54cdbaa (main after item 093 merged), and re-anchored on 2026-12-12 at 67efa0f (main after items 094, 095, 097, 100, 081 and 096 merged, release 0.43.0). Its pre-RED gate ran there (Measured, facts 6 to 9): every re-check of Process was read, the RED and GREEN states were built in a scratch clone, and the GREEN measured 264 added product lines with the docs (261 without), 380.16 at 1.44x, so no split. The gate moved the step file from `items/` to a `steps/` folder of the queue folder, because a locked case of item 027 lists `items/` exactly (choice 7, fact 7); the JSON contract did not change. On 2026-12-11 Victor gave the orchestrating session full autonomy over the architecture items and the desktop app's contract: it decides each open point with the recommended default and lists it. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the lane is behavior. Two keys join a v1 document and a run writes a new file; the new cases fail against stubs (no key, an empty name, a step file never written). Not a fix of a shipped release.
- choice 2: no split. The pre-RED gate's GREEN at 67efa0f measured 264 added product lines with the docs (261 without), 380.16 at 1.44x (fact 8), far under the 1,000-line rule; 21 new cases and one changed in place, 22, under the cap of 24. The GREEN's size gate still stops above 694 raw lines; a split, if it ever asks for one, takes item 115 (099 to 114 are reserved).
- choice 3: the number. Item 094's choice 2 names 099, not 098, as its fallback split ("item 099 (the next number free at 035bb7c: 095, 096 and 098 are taken …)"), and item 094 merged without it; no other file of `docs/items` claims 098 (re-checked at 67efa0f: `ls docs/items` holds only this `item-098-` file). So 098 stays this item's number. An id like `098b` cannot load (`crates/orq-adapter-item-files/tests/item_card.rs`, `repository_items_keep_loading_with_cards`, parses each id as a number).
- choice 4: `title` is exactly `ItemSpec::title()` of the item file `orq status` already loads for the item's areas and card (`ports.items.load(id)` in `read_project`, `crates/orq-core/src/status.rs`), so no second reader exists: the text after `# ` on the file's first line that starts with `# `, trimmed with Rust's `str::trim`, then without a leading `Item <id>: `, the rest kept as it is (`parse`, `crates/orq-adapter-item-files/src/lib.rs`). It is the title `orq run` prints in `orq: item <id>: <title>` and gives its sessions. `null` exactly when that load failed (`item_file_error` not null: no file, two files, a read error, a file that is not UTF-8 since `read_to_string` refuses it, no `# ` line, or a header line the parser refuses such as a bad `Lane:`) and on the bare items of a project orq could not read or that the queue file does not name (no load happens). The file is the one `areas` and `card` come from: the main checkout's `docs/items/item-<id>-*.md`, not the worktree's. The first `# ` line is found without skipping code fences, as `orq run` finds it; an item file holds its title first, so this costs nothing in practice (L3).
- choice 5: the step's values, each with an interval a reader can see: `red` (from the RED's start: `orq: red started: <role>`; and a wrong-test repair's RED, `orq: repair red started: <role>`), `draft` (the RED has ended and the run waits for its draft session alone: `orq: draft: waiting for the draft session`, item 050), `green` (`GreenStarted`), `fix` (`FixStarted`), `pr` (`PrStarted`: `shipcraft pr` runs, and with it Shipcraft's CI and review; then orq reads the PR and its statuses once), `merge_wait` (`orq: waiting for your merge of PR #<n> …`). Left out: `ci`, because orq never waits on CI on its own: `shipcraft pr` runs it, and orq reads `shipcraft/ci` once and treats a pending status as a stop, not a wait (`found`, `crates/orq-core/src/pr.rs`); `merge`, because orq never merges (ADR-009; its auto-merge amendment is not implemented), and after it sees the merge only the cleanup remains, which takes seconds; `repair` as its own value, because a repair's RED is a RED session (`shipcraft red --redo`) and the board shows it as `red`. A reader treats a value it does not know as `null`, so a later version can add one (open decision (b)).
- choice 6: the step comes from typed events, never from progress text. Three of the lines above are `RunEvent::Line` today (and so is the repair RED's), and item 079's rule (its L8, carried to the `app` layer by item 095's criterion 15) forbids reading a progress line back. So the core gains four variants, `RedStarted`, `RepairRedStarted`, `DraftWait` and `MergeWait`, each printing today's line byte for byte, emitted at the four sites that spell those lines today, and `RunState` gains the step, folded by `apply`. Their texts move into `run_event.rs`, as item 079's `only_run_event_spells_the_typed_lines` requires of the typed lines; criterion 11 holds the four.
- choice 7: where the step is kept: one file per item in the queue folder, `<Q>.orq/steps/<project>-<id>.step`, one line `{"v":1,"pid":<pid>,"step":"<name>"}` and a newline, written by the run that holds `items/<project>-<id>.lock` each time its step changes, through `steps/<project>-<id>.step.tmp` renamed over the name, so a reader never sees half a line (item 013's `session.json` does the same). The draft put it beside the lock, in `items/`; the pre-RED gate found that item 027's locked `queue_run_holds_item_through_agent_and_pr_and_keeps_text_on_exit` (`crates/orq-cli/tests/run_item_lock.rs`, its last assertion) requires `items/` to hold exactly `p1-901.lock` after a `--queue` run, so the file moved to its own folder rather than change that locked case (fact 7). Why there, and not elsewhere (open decision (a)):
  - not in the item lock's own line: the run would rewrite a file another process probes, and `ItemLockFiles::take` writes it with `set_len(0)` then the line, so a probe in between reads no holder (`pid`, `since` and `areas` would flicker to `null`, and `held_areas` with them); renaming over the lock file would drop the lock, which lives on the open file;
  - not in `items/` beside the lock: item 027's locked case above lists that folder exactly;
  - not as journal rows: a row kind an older `orq` does not know is a skipped line, and `read_project` turns any skipped line into the project's problem ("the attempt journal … has lines orq cannot read"), so a desktop app bundling an older binary would lose the whole project; the journal also lives forever in `<G>/orq/journal.jsonl`, where a step every few minutes is noise;
  - not in `<D>/orq/session.json`: its reader accepts exactly three keys (`session_line`, `crates/orq-adapter-agent/src/lib.rs`) and the file is emptied after each session, so it is empty during the PR stage and the merge wait;
  - not in a new `<D>/orq/` file: `orq status` does not read a worktree's git dir when the item lock counts (`read_project`, step 11), so it would cost a `git rev-parse` per running item, and it would add a run state to every plain `orq run`, which the board does not show.
  The queue folder is where `orq status` already reads a run's liveness (the item lock, items 027 and 030); `ItemLockFiles::held_items` lists `items/` only; the tests that list `<Q>.orq` itself keep only slot names (`run_queue.rs`, `run_draft_queue.rs`), and item 067's write-set harness already allows `<Q>.orq/**`. `write_step` creates `steps/` private (`create_private_dir`) and refuses it through a link as `take` does `items/` (item 068).
- choice 8: liveness comes from the held lock, never from the record. `orq status` reads the step file only for an item lock it finds held with a holder line, and keeps the step only when the file's `pid` is the holder's `pid`. A run that ended, crashed or was killed released its lock (the kernel drops the open file's lock), so its item reads `step: null`, never the last known step: a stale step on a board would say a run is at a stage it left. A new run of the same item removes the old step file right after it takes the lock and writes its holder line (in `ItemLockFiles::take`), so until its own first step it reads `null` even if a pid is reused (criterion 15).
- choice 9: who writes. ADR-012 puts the run's state in `orq-app`, and from item 095 the run's own sink folds each event into the handle's state before the entry's sink sees it (item 095, choice 6). That sink, in the private `PreparedRun::run` (`crates/orq-app/src/run.rs`), after the fold, writes the step file when `RunState::step()` changed and the run has a queue (the private `QueueRun`), through `ItemLockFiles::write_step`, except once the run is cancelled: since item 096 the sink returns first thing once the cancel is set, neither folding nor forwarding the event, so no write starts after the sink sees the cancel (a cancel set between that check and the write lets that one write through, which is harmless: with `lock_ends_with_run: false` the lock stays held until the process exits, and with `true` it drops only after `run` returns). The project's name is the one item 093's `queue_refusal` already returns (the queue file's project whose path is the run's canonical project path) and `run_checks` takes the item lock under. At 67efa0f `run_checks` drops it after the lock; so `RunChecked` gains a `pub(crate)` field `queue_project: Option<String>` set from that name, `check_and_prepare` keeps it in `QueueRun` beside the spec, and the sink uses it: no helper, no second `QueueFile::read` and no match per write, so the name cannot drift from the one in the lock file. `orq-app` adds no public item for it (a `pub(crate)` field is not one; only `rules.rs` builds a `RunChecked`, and the locked `crates/orq-app/tests/rules.rs` reads its public fields only). A failed write is ignored and prints nothing: the board's record must never stop a run or change a byte `orq run` prints (every locked `run_*` case reads those bytes). No step file is written without `--queue` (L1).
- choice 10: who reads. The core's `ItemLocks` port gains `step(project, id, holder)`, a provided method returning `None`, so the core's existing fakes of the port compile unchanged; `ItemLockFiles` implements it. `read_project` and the bare items of an unread or unlisted project (`probed_bare`) keep it on `ItemStatus` when their item lock is held with a holder, and `orq_app::json`'s item builder prints `ItemStatus::step()` and `ItemStatus::title()`. `orq-app` builds the document, as ADR-012 says.
- choice 11: the text view of `orq status` does not change: no title and no step on its lines (criterion 20). The desktop app reads the JSON; a line would grow by a whole title and every text case of the status and queue tests would change in place.
- choice 12: the golden file. Only item 904 of item 085's fixture is running, and its fixture writes no step file, so `crates/orq-cli/tests/fixtures/json-v1/orq-status.json` gains, in each of its five items, `"step": null` and `"title": "w"` (the fixture's item files are `# Item <id>: w`), and nothing else; `json_snapshots.rs` does not change. The RED edits the golden file by hand, as its README says ("Only the RED of a behavior item edits these files"), so `orq_status_v1_matches_its_golden_file` fails until the GREEN. A non-null step is covered by criteria 16 and 21.
- choice 13: the order. 093, 094, 095, 097, 100, 081 and 096 (all merged at 67efa0f), then this item, then 099, 101, the card phase's items from 102 (102 extends `parse` and keeps choice 4's title rule; both edit `crates/orq-core/src/lib.rs`), and 088 (item 081's choice 15: 081, 096, 098, 099, 101, 088), with Area `app, json, journal, queue, run, status`. It needs item 095's run sink in `orq-app` (choice 9) and item 097's final blueprint (the new `orq-cli` tests reach no adapter, so they need nothing of it, but item 097 moves `orq-cli`'s source guards and its dev-dependencies, which the GREEN must not undo). Items 081 and 096 have Area `*`, so they never run beside it; it goes after them so that its sink is written once against the run's final shape (the cancel, the return).

Open decisions for Victor (the orchestrating session took them as above; each is raised in the PR):
- (a) choice 7: the step file in `<Q>.orq/steps/`, next to the item locks, read only while the item lock is held, so only `--queue` runs have a step; against a file in the item's git dir (`<D>/orq/`), which would give a plain `orq run` a step too, at a `git rev-parse` per running item in every `orq status`.
- (b) choice 5: six values (`red`, `draft`, `green`, `fix`, `pr`, `merge_wait`), against the eight asked for: `ci` and `merge` have no interval orq can see today; a later item adds them, as values a reader that does not know them reads as `null`, if orq ever waits on CI or merges (ADR-009's amendment).
- (c) choice 8: a run that ended or crashed reads `step: null`, against the last known step.
- (d) choice 4: `title` is `null` whenever the item file has an error, even one past the title line (a bad `Lane:` or `Area:` line), so `title` and `item_file_error` never disagree; against a separate title reader that would show a title for a file the run refuses.
- (e) choice 11: the text view stays as it is.

The file is `docs/items/item-098-status-title-and-step.md`, so the branch is `item/098-status-title-and-step`. Run it with plain `orq run`, or a queue entry without `--draft`, from main at 67efa0f or later: items 094, 095, 097, 081 and 096 have merged and the pre-RED gate (Process) passed and amended this file.

Sources:
- AGENTS.md (the Shipcraft block; format and lint), `.shipcraft/briefs/red.md` and `green.md`; `docs/README.md` (the items folder).
- `docs/specs/spec-04-cli.md` (`orq status <file> [--json]`, the v1 rule, "What orq writes"); ADR-012 (`docs/adr/adr-012.md`) and its amendments `adr-012-amendment-json-errors.md`, `adr-012-amendment-json-snapshots.md` (the golden files) and `adr-012-amendment-orq-app.md` (the four parts and the run state in item 095); ADR-009 and its auto-merge amendment (not implemented).
- Items 079 (`RunEvent`, `RunState`, its L8, `run_event_sites.rs`), 080 (`orq_app::json`), 082 (the reader's rule for an unknown code), 085 (the golden files and their README), 093 (`run_checks`, `RunChecked`, `queue_refusal`), 094 (`orq_app::read::status` and `gather_projects`), 095 (`orq_app::run`, `RunOrder`, choice 6, criterion 15), 081 and 096 (the cancel and the return), 097 as items 095 and 080 describe it; 013, 027, 030, 050, 065, 067 and 068 (the session file, the item locks, the draft's join, the merge row, the write set, links).
- Code read at 54cdbaa and re-read at 67efa0f (facts 6 and 7; `run_item_lock.rs` joins the tests read; the line numbers below are those at 67efa0f): `crates/orq-core/src/run_event.rs` (whole), `status.rs` (`StatusPorts`, `ItemStatus`, `probe_lock`, `read_project`, `gather_project`, `probed_bare`, `running_text`), `item_lock.rs` (`ItemHolder`, `ItemLockState`, `ItemLocks`), `queue.rs` (`decide`, step 2: running), `journal.rs`, `lib.rs` (the RED's start, line 1974), `draft.rs` (`join`, line 392), `pr.rs` (`found`, `Wait::wait`, line 1104), `pr/journaled/resumable.rs` (`Resuming`, `phase_name`), `pr/journaled/resumable/repairs.rs` (line 495), `pending.rs` (line 140, which reads the merge-wait line in a queue log); `crates/orq-adapter-journal/src/item_locks.rs` (whole); `crates/orq-adapter-item-files/src/lib.rs` (`parse`, `load`); `crates/orq-adapter-agent/src/lib.rs` (`SessionFile`, `session_line`); `crates/orq-app/src/json.rs` (`item_status_json`, `status_document`), `rules.rs`; `crates/orq-cli/src/main.rs` (`progress_line`); the tests `crates/orq-cli/tests/json_snapshots.rs`, `status.rs` (its schema table permits extra keys), `status_card.rs`, `status_held_locks.rs` (how a test holds an item lock), `run_draft_queue.rs`, `fixtures/run_support.rs`, `fixtures/write_set.rs`; `crates/orq-core/tests/run_events.rs`, `run_event_sites.rs`.

## Discovery card

- Problem:
  - The desktop app's board cannot show an item's title without reading item files itself, which it must not do, nor where a running item's run is, because `orq run` keeps its step only in its own memory and `orq status` runs in another process.
- Success signal:
  - `RunStep` names six steps, the four new events print today's lines byte for byte, and `RunState::step` folds each step from typed events only (criteria 1 to 10), and no core file but `run_event.rs` spells the four lines (criterion 11);
  - `ItemLockFiles` writes the step file whole, reads it back only for the lock's holder, never follows a link there, and drops an earlier run's file when a run takes the lock (criteria 12 to 15);
  - `orq status --json` gives each item `title` and `step`, a step only while the lock is held, `null` once it is released, and a `null` title for an item file it cannot load, while its text view stays as it is (criteria 16 to 20);
  - a real `orq run --queue` records `red`, then `green`, and its item reads `step: null` once it ended (criterion 21);
  - item 085's `orq-status` golden file gains exactly the two keys (criterion 22), and every other locked case passes unchanged.
- Out of this item:
  - a step for `orq run` without `--queue` (L1); the steps `ci` and `merge` (choice 5); a step or title on `orq status`'s text lines (choice 11) or in `orq pending`; typing the other `RunEvent::Line` kinds (item 079's open decision (a)); the desktop app's own code.
- Process:
  - Pre-RED gate (the orchestrating session, on main after item 096 merges, in a scratch clone with its own target folder, deleted afterwards). It re-checks each anchor below by its text, builds the RED state and the GREEN state as Behavior says, and checks: `cargo fmt --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` clean on both; at RED, every criterion but 3, 13 and 20 fails and every locked case but criterion 22's passes; at GREEN, `env -u ORQ_SESSION cargo test --workspace --locked --no-fail-fast` passes (when the one-minute load is below 10). It records the GREEN state's `git diff --no-renames --numstat` without tests. If the product lines times 1.44 exceed 1,000 (above 694 raw lines), or the cases exceed 24, or a re-check fails in a way an amendment of this file cannot absorb, it stops and reports; otherwise it amends this file where an anchor moved, before the RED.
  - Re-checks after item 094: `crates/orq-app/src/json.rs` still builds each `projects[].items[]` object in one function from an `&ItemStatus` (`item_status_json` at 54cdbaa) called by `status_document`; `orq_app::read::status` and `gather_projects` still reach `orq_core::gather_project`, whose `read_project` loads the item file through `ports.items.load(id)` and probes the item lock through `probe_lock`, and `probed_bare` still serves an unread project's items.
  - Re-checks after item 095 (and items 100 and 096, which replaced `RunOrder` and `prepare`): `crates/orq-app/src/run.rs` has no `RunOrder` after item 100; `check_and_prepare(&RunRequest, RunOptions, &Environment)` runs item 093's checks and builds the private `QueueRun { spec }` from the spec they parsed once (`RunChecked::queue`, no second read), kept in the `PreparedRun`; after item 096 the slot files (`SlotFiles`, with the run's cancel) live in the private `Wired` that `PreparedRun::wire` builds (fact 6). `check_and_prepare` is where the run's state is built, so the project name of choice 9 reaches it there, through `RunChecked`'s `pub(crate)` `queue_project`, and is kept in the private `QueueRun` (re-checked at 67efa0f, fact 6); item 100's criterion 7 (`crates/orq-arch/tests/run_checks_in_app.rs`) refuses any second public constructor of `PreparedRun`, so the name goes in through `check_and_prepare` only, and a new public constructor would be a contract change in this item's RED. The run's own sink folds each event into the handle's `RunState` before it calls the entry's sink (item 095, choice 6). If open decision (b) of item 095 went the other way (the entry calls a `record` method after its print), the step write goes in that method and this file is amended. Item 095's criterion 15 (`crates/orq-arch/tests/app_run_state.rs`) scans the `app` layer for statics and for progress lines read back: its exact texts are recorded, and the GREEN's sink must pass it (it compares `RunState::step()` values and spells no `"orq: ` text).
  - Re-checks after item 097: the queue use case lives in `orq-app`; `architecture/blueprint.toml`'s `entry` may depend on `app` and `support` only; where item 097 put the source guards of items 080, 093, 094 and 095 (`orq-cli`'s tests or `orq-arch`) and that none of them reads a text this item adds; `orq-cli`'s dev-dependencies (the new `orq-cli` tests need only `serde_json`, `std` and `fixtures/run_support.rs`).
  - Re-checks after item 081: `PreparedRun::run_until_cancelled(self, &Cancel, notice, progress) -> RunEnd` is the public way to run, and the private `run(self, …, Cancel, notice, progress)` (item 096 adds the `Wired` adapters as its first argument) is where the sink is built; no new `process::exit` is needed; the run's sink is still called inline on the run's own thread (item 081 runs the work on an `orq-run` thread and sends only its result over a channel): no channel or other thread sits between the fold and the step write, or criterion 21 races; the scan of `crates/orq-arch/tests/exits.rs` passes on the GREEN.
  - Re-checks after item 096: a cancelled run returns and releases what it holds. The item lock's guard drops when the run returns only with `RunOptions::lock_ends_with_run: true` (item 096, choice 6); `orq run` passes `false`, so its lock and its text stay until its process exits (item 027), as at 54cdbaa, and a desktop run that sets `true` leaves an item whose lock is free, which reads `step: null` from then on, as choice 8 wants. Item 096's sink returns first thing once the cancel is set: it neither folds an event into the run state nor gives it to the entry's sink (item 096, choice 3 and open decision (a)), and `progress_line` returns without writing; the step write goes after that check and after the fold, so no write starts once the sink has seen the cancel (Behavior, `run.rs`; one write already past the check may still land, harmlessly, choice 9). The gate checks that no case of items 081 and 096 counts a file write the sink makes before the cancel (at item 096's draft none does: its criteria 15 and 16 count sink and notice calls, the journal's rows and the item lock's state, not files under the queue's folder); if one does, it stops and reports.
  - Re-checks after items 095 and 096: no test compares the events a run emits against a `RunEvent::Line` holding one of the four texts of choice 6 (none does at 54cdbaa: only `run_events.rs` names `RunEvent::Line("orq: red started: claude")`, to check its `Display`); if one does, it is a locked case changed in place and this file is amended before the RED.
  - Re-checks of this item's own anchors at the RED's main, by text: the four lines `"orq: red started: {red_role}"` (`crates/orq-core/src/lib.rs`), `"orq: repair red started: {red_role}"` (`pr/journaled/resumable/repairs.rs`), `"orq: draft: waiting for the draft session"` (`draft.rs`) and `"orq: waiting for your merge of PR #{n} (shipcraft merge {n}, or the button on {url}); orq never merges"` (`pr.rs`), each spelled once in `crates/orq-core/src` as a `RunEvent::Line`, and `pending.rs`'s `starts_with("orq: waiting for your merge of PR #")` (the queue-log reader criterion 11 exempts); `RunState::apply`'s arms; `ItemLocks` with `take` and `probe` only; `ItemLockFiles::take` writing the holder line with `set_len(0)` then `write_all_at`; `parse`'s title rule as quoted in choice 4; the golden file's five items as at 54cdbaa (`git diff --stat 54cdbaa HEAD -- crates/orq-cli/tests/fixtures/json-v1` empty); `docs/items` holds no other `item-098-` file.
  - The RED adds the stubs, in their final signatures (Frozen interface): `RunStep` with its six variants, `name` returning `""` and `parse` returning `None`; the four `RunEvent` variants, their `Display` arms writing nothing and their `apply` arms changing nothing; `RunState::step` returning `None`; `ItemLocks::step` with its final default body (`None`); `ItemStatus::title` and `ItemStatus::step` returning `None`; `ItemLockFiles::write_step` returning `Ok(())` and writing nothing. It changes no emission site, no builder and no run sink, so every locked case passes but criterion 22's. It edits the golden file (choice 12) and writes `crates/orq-core/tests/run_step.rs` (criteria 1 to 10), `crates/orq-core/tests/run_step_sites.rs` (criterion 11), `crates/orq-adapter-journal/tests/item_steps.rs` (criteria 12 to 15), `crates/orq-cli/tests/status_title_step.rs` (criteria 16 to 20) and `crates/orq-cli/tests/run_step_file.rs` (criterion 21). It runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`, then `shipcraft red` (no `--fix`), and commits the tests, the stubs, the golden file and the lock in one commit, `test: RED for item 098`.
  - The GREEN fills the stubs (Behavior), switches the four sites, adds the reader and the writer, the two keys and the run sink's write, edits the docs, runs `cargo fmt`, clippy and the affected tests with `--locked`: `cargo test -p orq-core -p orq-adapter-journal -p orq-app -p orq-arch --locked`, and `cargo test -p orq-cli --locked` whole (every `run_*` file reads the bytes the four sites print; the status, queue and snapshot files read the document). Before committing it records `git diff --no-renames --numstat` without tests (for the PR body); if the added product lines times 1.44 exceed 1,000 (above 694 raw lines), it stops with no commit and reports. Otherwise it makes one commit.
  - After the merge, the orchestrating session sends the desktop app's session the contract text of "For the desktop app" below, and records in Hands-off that `orq-status` v1 gained `title` and `step` (item 098).

## Measured for this item

Facts 1 to 5 were read at 54cdbaa (main after item 093 merged) on 2026-12-12, before items 094 to 096 merged; facts 6 to 9 are the pre-RED gate, run on 2026-12-12 at 67efa0f in a scratch clone with its own target folder (deleted afterwards). Where they disagree, facts 6 to 9 hold.

1. `orq status` already loads each item file it lists (`ports.items.load(id)` in `read_project`) and keeps its areas and card; `ItemSpec::title()` is held there and dropped. So `title` costs a field, a getter and one key.
2. A running item is one whose item lock or run lock is held, or that the queue started (`decide`, step 2, `crates/orq-core/src/queue.rs`); in the status view, an item lock counts when held or unreadable (`item_lock_counts`). Item 085's fixture holds item 904's lock in the test process with the line `{"v":1,"pid":4242,…}` and writes no other file under `items/`.
3. The step's sources at 54cdbaa: `GreenStarted`, `FixStarted`, `PrStarted` and `Resuming` are typed (item 079); the RED's start, the repair RED's start, the draft wait and the merge wait are `RunEvent::Line`, one site each (choice 6). Locked tests that name these lines read them as text through the `&str` wrappers or the binary (`run_*.rs` in `orq-cli`, `run_item.rs`, `run_pr.rs`, `draft_join.rs` and others in `orq-core`), which `Display` keeps byte for byte; `run_events.rs` asserts `RunEvent::Line("orq: red started: claude")` prints its text, which stays true, and that folding only `Line`s gives `RunState::default()`, which stays true because a `Line` never sets the step.
4. (Corrected by fact 7: item 027's `run_item_lock.rs:499` lists `<Q>.orq/items/` exactly, which a truncated grep missed at 54cdbaa.) Item 067's write-set harness allows `<Q>.orq/**` (`fixtures/write_set.rs`). The schema tables of `status.rs` and `status_card.rs` permit extra keys; `status_held_locks.rs` checks named keys only. `ItemLockFiles` is the only product implementation of `ItemLocks` (no wrapper would drop the new method), and `docs/specs/spec-05-queue-and-limits.md` names the item lock files but lists no folder of `<Q>.orq` whole, so only spec-04 is edited.
5. Size, estimated at 54cdbaa by the functions each change touches: about 230 product lines and about 15 doc lines (measured in fact 8).
6. The re-checks of Process at 67efa0f. After item 094: `item_status_json(folder, project, &ItemStatus)` (`crates/orq-app/src/json.rs`) is still the one builder of `projects[].items[]`, called by `status_document`; `read_project` loads the item file through `ports.items.load(id)` and probes the item lock through `probe_item_lock` (a one-line wrapper of `probe_lock`); `probed_bare` serves an unread or unlisted project. After items 095, 100, 081 and 096: `crates/orq-app/src/run.rs` has no `RunOrder` or `prepare`; `check_and_prepare(&RunRequest, RunOptions, &Environment)` builds the private `QueueRun { spec }` from `RunChecked::queue` (parsed once); `run_checks` takes the item lock under the name `queue_refusal` returns and then drops the name (choice 9); the sink in the private `PreparedRun::run` returns first once the cancel is set, then folds, then calls the entry's sink, inline on the run's thread (`until_cancelled` sends only the result); `RunOptions::lock_ends_with_run` defaults to `false` for `orq run`; no case of `crates/orq-app/tests/run_cancel.rs` counts files under a queue folder (its `read_dir` at line 76 counts a project folder that a pre-cancelled run leaves empty, and with no event no step is written). After item 097: `orq-cli`'s source guards are `crates/orq-arch/tests/entry_layer.rs`, `run_checks_in_app.rs` and `crates/orq-cli/tests/run_state_source.rs`; none reads a text this item adds, and the new `orq-cli` tests need only `serde_json` and `fixtures/run_support.rs`. The four lines are each spelled once in `crates/orq-core/src`, as `RunEvent::Line`: `lib.rs:1974`, `pr/journaled/resumable/repairs.rs:495`, `draft.rs:392`, `pr.rs:1104`, beside `pending.rs:140`'s `starts_with`; no test compares emitted events with a `Line` of these texts (`grep` of `crates/*/tests`: only `run_events.rs:310` names `Line("orq: red started: claude")`, to check its `Display`; the `run_*` files read the texts through the binary); `phase_name` emits `red`, `green` (also for a mechanical session) and `pr`; `ItemLocks` has `take` and `probe` only and `ItemLockFiles` is its one product implementation (`grep` of `ItemLocks for` in `crates/*/src`); `take` writes the holder line with `set_len(0)` then `write_all_at`; `parse`'s title rule is as choice 4 quotes it, and the five titles and two refusals of criteria 18 and 19 follow from it; the golden file is unchanged since 54cdbaa; `docs/items` holds no other `item-098-` file, and item 094's fallback number is 099 (choice 3).
7. The prototype's first GREEN, with the step file in `items/` as drafted, failed one locked case: item 027's `queue_run_holds_item_through_agent_and_pr_and_keeps_text_on_exit` (`crates/orq-cli/tests/run_item_lock.rs`, line 499) lists `<Q>.orq/items/` after a real `--queue` run and expects exactly `["p1-901.lock"]` (it got `p1-901.step` too). The step file moved to `<Q>.orq/steps/` (choice 7), and the full run below passed. A second grep of every `read_dir` in `crates/*/tests` was read for queue folders: `run_queue.rs` and `run_draft_queue.rs` keep only slot names of `<Q>.orq`; `status.rs:783` lists `items/` after two `orq status` runs, which write nothing; `item_lock_files.rs:217`, `slot_files.rs:258` and `slot_cancelled.rs:95` list folders of the adapter alone, where nothing calls `write_step`; `run_item_lock.rs`'s `no_slots_under` forbids slot names only. With the move, the full GREEN run of fact 8 passed every one of them.
8. The gate. RED state (the stubs of Process, the five new test files, the golden file's 10 added lines): `cargo fmt --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` clean; `env -u ORQ_SESSION cargo test --workspace --locked --no-fail-fast`: 1,340 passed and 19 failed, exactly criteria 1, 2, 4 to 12, 14 to 19, 21 and 22, each on its assertion (criterion 21 read `none` twice; criterion 11 named the four sites of fact 6); criteria 3, 13 and 20 passed. That full run was made before the move of fact 7 and before criterion 20's `<root>` replacement; the stubs do not change with the move, and the new files, synced from the final GREEN, gave the same 19 failures and 3 passes again with fmt and clippy clean, `run_item_lock.rs` and `json_snapshots.rs` among the files rerun. GREEN state: fmt and clippy clean; the full workspace run passed 1,359 and failed 0, with every test file named `run_*`, `queue*` or `status*` across the workspace and `json_snapshots.rs` (113 test binaries, 563 cases, `orq-cli`'s among them), `orq-arch` whole (`app_run_state.rs`, `blueprint.rs`, `entry_layer.rs`, `exits.rs`, `no_parks.rs`, `os_specific.rs`, `run_checks_in_app.rs` and the rest) and the golden file's diff of exactly the 10 lines of criterion 22. `git diff --no-renames --numstat` without tests: 264 added and 44 removed with the docs; 261 added and 41 removed without them (`orq-core` 143: `run_event.rs` 96, `status.rs` 30, `item_lock.rs` 6, the four sites 11; `orq-adapter-journal` 86, with `take`'s link guard of `steps/`; `orq-app` 32: `run.rs` 24, `json.rs` 4, `rules.rs` 4; `docs/specs/spec-04-cli.md` 3, long lines). 264 x 1.44 = 380.16, under 1,000; 22 cases, under 24. Tests: 774 lines (`run_step.rs` 194, `run_step_sites.rs` 55, `item_steps.rs` 134, `status_title_step.rs` 193, `run_step_file.rs` 188, the golden file 10).
9. The binary's document at GREEN, for an item whose lock is held by pid 4242 with the step `green` recorded, and for an item whose file has a bad `Lane:` line: the two objects of "For the desktop app" below, with paths written `<root>`.

## Behavior

### `orq-core`

- `run_event.rs`: `RunStep` (Frozen interface) with `name` and `parse`. `RunEvent` gains `RedStarted { role }`, `RepairRedStarted { role }`, `DraftWait` and `MergeWait { number, url }`, whose `Display` prints exactly `orq: red started: <role>`, `orq: repair red started: <role>`, `orq: draft: waiting for the draft session` and `orq: waiting for your merge of PR #<number> (shipcraft merge <number>, or the button on <url>); orq never merges`. `RunState` gains a private `step: Option<RunStep>`; `apply` sets it to `Red` on `RedStarted` and `RepairRedStarted`, `Draft` on `DraftWait`, `Green` on `GreenStarted`, `Fix` on `FixStarted`, `Pr` on `PrStarted`, `MergeWait` on `MergeWait`, and on `Resuming` to `Red` for the phase `red`, `Green` for `green`, `Pr` for `pr` (the three names `phase_name` emits, `pr/journaled/resumable.rs`), leaving it as it was for any other phase; every other event leaves it as it was (each keeps its effect on the other fields). `step()` returns it.
- The four sites send the typed events in place of their `RunEvent::Line`: `crates/orq-core/src/lib.rs` (the RED's start), `pr/journaled/resumable/repairs.rs` (the repair RED's start), `draft.rs` (`join`'s first line) and `pr.rs` (`Wait::wait`'s first line, with `number` and the `safe` URL it prints today). No other line changes, and the printed bytes do not change.
- `item_lock.rs`: `ItemLocks::step`, a provided method returning `None`.
- `status.rs`: `ItemStatus` gains `title: Option<String>` and `step: Option<RunStep>`, both `None` in `bare`. `read_project` sets `title` to `Some(spec.title().to_owned())` where it reads `spec.areas()` and `spec.card()`. Where an item lock is probed (`probe_lock`, used by `read_project` through the one-line `probe_item_lock` and by `probed_bare`; the GREEN may fold the wrapper into `probe_lock` and have it fill the item in place), a state that is held with a holder gets `step = locks.step(project, id, holder)`; any other state, an error or no lock file leaves `None`. `title()` and `step()` return them. The GREEN updates `gather_unlisted`'s doc comment ("It calls nothing but `locks.probe`") to name `locks.step` too, since its bare items now call it. Nothing else of the view, its text or its facts changes.

### `orq-adapter-journal` (`crates/orq-adapter-journal/src/item_locks.rs`)

- `ItemLockFiles::write_step(project, id, step)`: the checks of `path` (the absolute folder, the project and id names), then `orq_platform::links::real_root` of the folder, `steps/` created with `orq_platform::create_private_dir` (one that exists is fine), and `real_root` of `steps/`, as `take` does for `items/` (item 068); writes the line `{"v":1,"pid":<this process's id>,"step":"<step.name()>"}` and a newline, with those keys in that order (spelled with `format!`: `serde_json`'s `json!` sorts its keys), to `steps/<project>-<id>.step.tmp`, opened with `crate::NO_FOLLOW`, created or truncated, then renames it over `steps/<project>-<id>.step`. A rename replaces a link at that name and never follows it. On an error it removes the temporary file and returns `ToolError::Failed { what: "item step", detail }`.
- `ItemLocks::step` for `ItemLockFiles`: reads at most 4,097 bytes of `steps/<project>-<id>.step` (opened with `NO_FOLLOW`; a link, a folder, a missing or unreadable file is `None`) and returns the step when the text is at most 4,096 bytes, is one line ending in exactly one `\n` with no `\r`, parses as a JSON object of exactly the three keys `v`, `pid` and `step`, `v` is `1`, `pid` is the holder's `pid`, and `step` is a name `RunStep::parse` accepts. Anything else is `None`.
- `take`: right after it writes the holder line of a lock it took, when `orq_platform::links::real_root` of `steps/` passes (a `steps/` that is a link is left as it is, item 068), it removes `steps/<project>-<id>.step` (an error, a missing folder included, is ignored; `remove_file` removes a link and never follows it). Nothing else of `take`, `probe` or `held_items` changes.

### `orq-app`

- `json.rs`: each object of `projects[].items[]` gains `"step": item.step().map(RunStep::name)` and `"title": item.title()`. No other key, value or order changes (the document's keys are sorted when printed).
- `rules.rs`: `RunChecked` gains `pub(crate) queue_project: Option<String>`, the name `queue_refusal` returned, set by `run_checks` (choice 9). No check, refusal or order changes.
- `run.rs` (the sink in the private `PreparedRun::run`, the one closure both the plain and the `--worktree` paths use): `check_and_prepare` keeps `queue_project` in the private `QueueRun` beside the spec. The sink keeps its first statement (it returns once the cancel is set, item 096); then, under the state's lock, it reads `RunState::step()`, folds the event and reads it again, and releases the lock before any write (`RunHandle::interrupted` and `worktree_kept` take the same lock, and item 012 choice 12 bounds the interrupt's journal write so that a hung disk cannot hold the exit: a file write under that lock would hold it with no bound); then, when the run has a queue and the step after the fold is `Some` and differs from the one before, it calls `ItemLockFiles::new(&spec.folder()).write_step(name, item, step)` with `name` the kept `queue_project` and `item` the run's item (the id its item lock was taken under), and ignores the result. Then it calls the entry's sink as before. The sink is called inline on the run's own thread (item 081 sends only the run's result over its channel), so the write lands before the core's next port call (the next session's start). A run without a queue writes nothing.

### `orq-cli`

- No change. `orq status`'s text, every exit code and every stream stay as they are; under `--json` the document gains the two keys through `orq_app::json`.

### Docs (in the GREEN commit)

- `docs/specs/spec-04-cli.md`, `orq status <file> [--json]`'s `--json` bullet: after "… item 064)." add: "Each item also has `title`, the item file's title or `null` when the file cannot be loaded, and `step`, while its `--queue` run holds the item lock, the step that run recorded (`red`, `draft`, `green`, `fix`, `pr` or `merge_wait`), else `null`; a reader treats a step it does not know as `null` (item 098)."
- The same file, "What orq writes", the line "Next to a queue file": after `items/<project>-<id>.lock` (item 027) add ", `steps/<project>-<id>.step` with its `.step.tmp`, the step of the run that holds that item lock, renamed over its name (item 098)"; in the item 068 paragraph, `<Q>.orq`'s folders become "`items/`, `logs/` and `steps/`", the files opened with `O_NOFOLLOW` gain "a step file's `.step.tmp`", and the files renamed over their name gain "a step file (item 098)".
- `crates/orq-cli/tests/fixtures/json-v1/README.md` does not change (it states the rule this item follows).

## Frozen interface

In `orq-core` (library `orq_core`, re-exported from the crate root as today):

```rust
// crates/orq-core/src/run_event.rs
/// Item 098: the step of a running item, as `orq status --json` names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RunStep {
    Red,
    Draft,
    Green,
    Fix,
    Pr,
    MergeWait,
}
impl RunStep {
    /// "red", "draft", "green", "fix", "pr", "merge_wait".
    pub fn name(self) -> &'static str;
    /// The inverse of `name`; any other text is `None` (case counts).
    pub fn parse(name: &str) -> Option<RunStep>;
}

#[non_exhaustive]
pub enum RunEvent {
    // … item 079's variants, unchanged …
    /// `orq: red started: <role>`.
    RedStarted { role: String },
    /// `orq: repair red started: <role>`.
    RepairRedStarted { role: String },
    /// `orq: draft: waiting for the draft session`.
    DraftWait,
    /// `orq: waiting for your merge of PR #<number> (shipcraft merge <number>, or the button
    /// on <url>); orq never merges`.
    MergeWait { number: u64, url: String },
}

impl RunState {
    /// The step the run entered last; `None` before its first.
    pub fn step(&self) -> Option<RunStep>;
}

// crates/orq-core/src/item_lock.rs
pub trait ItemLocks {
    // `take` and `probe` unchanged.
    /// Item 098: the step `holder` recorded beside the lock of `project`'s item `id`;
    /// `None` when none is recorded, it cannot be read, or another pid wrote it.
    fn step(&self, _project: &str, _id: &str, _holder: &ItemHolder) -> Option<RunStep> {
        None
    }
}

// crates/orq-core/src/status.rs
impl ItemStatus {
    /// Item 098: `ItemSpec::title()` of the item file the view loaded; `None` when it was
    /// not loaded.
    pub fn title(&self) -> Option<&str>;
    /// Item 098: the step its held item lock's holder recorded; `None` otherwise.
    pub fn step(&self) -> Option<RunStep>;
}
```

In `orq-adapter-journal` (library `orq_adapter_journal`):

```rust
impl ItemLockFiles {
    /// Item 098: records `step` for the lock of `project`'s item `id` that this process
    /// holds, in `<folder>/steps/<project>-<id>.step`, renamed over its name.
    pub fn write_step(&self, project: &str, id: &str, step: RunStep) -> Result<(), ToolError>;
}
impl ItemLocks for ItemLockFiles {
    // `take` (which now removes an earlier step file after taking) and `probe` unchanged.
    fn step(&self, project: &str, id: &str, holder: &ItemHolder) -> Option<RunStep>;
}
```

The step file, `<Q>.orq/steps/<project>-<id>.step` (orq's own record; no other program reads or writes it): exactly `{"v":1,"pid":<pid>,"step":"<name>"}` followed by `\n`, the keys in that order, `<pid>` the writer's process id, `<name>` one of `RunStep::name`'s six names.

In `orq-app`: no new public item. `orq_app::json::status_document` prints the two keys; the run's sink in the private `PreparedRun::run` writes the step file of a queue run, reached through `check_and_prepare` and `PreparedRun::run_until_cancelled`; no public signature changes.

The JSON contract, `orq-status` v1 (additive; `schema` and `version` stay `"orq-status"` and `1`). Each object of `projects[].items[]` gains two keys, always present:

```text
title: string | null
  The item file's title: the text after "# " on the file's first line that starts
  with "# ", with leading and trailing white space removed (Unicode White_Space), then
  without a leading "Item <id>: " (exact bytes, case counts, <id> the item's id); what
  follows that prefix is kept as it is.
  It is the title orq run prints in "orq: item <id>: <title>". It may be empty, never
  holds "\n", and is not cleaned of other control characters.
  null when the item file was not loaded: item_file_error is not null (no file, two
  files, a read error, not UTF-8, no "# " line, or a header line orq refuses), or the
  item belongs to a project with a problem (not read, or not named by the queue file).
  The file is the main checkout's docs/items/item-<id>-*.md, the one areas and card
  come from.

step: string | null
  Where the item's orq run --queue is, while it holds the item's lock:
    "red"         the RED session runs (also a wrong-test repair's RED)
    "draft"       the RED ended and the run waits for its draft session
    "green"       the GREEN session runs
    "fix"         a CI or review fix session runs
    "pr"          shipcraft pr runs (with Shipcraft's CI and review), or orq reads the PR
    "merge_wait"  orq waits for a person to merge the PR
  null when the item lock is not held (no run, or the run ended, crashed or was
  killed), when the run has not reached its first step, when the run has no --queue,
  or when its record cannot be read. A non-null step comes only with item_lock.held
  true; item_lock and the entry's state stay the facts of liveness.
  So the entries[] entry of the same (project, id), when the queue file names it, is
  "running" whenever step is not null, "pr" and "merge_wait" included: a held item
  lock makes the plan's entry running before any other state (queue.rs decide, step 2;
  status.rs keeps it running for an unread project). An item lock with no queue entry
  has a step and no entry.
  A reader treats a value it does not know as null. Later versions of v1 may add
  values; none is renamed or removed, and a value keeps its meaning.
```

Unchanged: every other key and value of the five v1 documents; `orq status`'s text view, streams and exit codes; every line `orq run` prints; `ItemLockFiles::take`'s holder line, `probe` and `held_items`.

## Acceptance criteria (countable)

Criteria 1 to 10 are `#[test]` functions in `crates/orq-core/tests/run_step.rs` (a new file), with the name given. Helpers: `S` = a 40-hex sha text; `sha()` = `Sha::parse(S).unwrap()`; `U` = `https://github.com/o/r/pull/13`; `fold(events)`: `RunState::default()` with `apply` over each; `red()` = `RedStarted { role: "claude".into() }`; `green()` = `GreenStarted { role: "claude".into() }`; `pr()` = `PrStarted { title: "t".into() }`; `fix()` = `FixStarted { role: "claude".into(), reason: FixReason::Ci, round: 1, cap: 2, head: sha() }`; `resume(phase)` = `Resuming { id: "901".into(), phase: phase.into(), branch: "item/901-w".into() }`.

1. `each_step_has_its_name`: for `(Red, "red")`, `(Draft, "draft")`, `(Green, "green")`, `(Fix, "fix")`, `(Pr, "pr")`, `(MergeWait, "merge_wait")`, `name()` is the text and `parse(text)` is `Some(step)`; `parse` of `"ci"`, `"merge"`, `"repair"`, `"Red"`, `"red "` and `""` is `None`. Fails at RED: `name` is `""`.
2. `the_step_events_print_todays_lines`: `red().to_string()` is `orq: red started: claude`; `RepairRedStarted { role: "claude".into() }` prints `orq: repair red started: claude`; `DraftWait` prints `orq: draft: waiting for the draft session`; `MergeWait { number: 13, url: U.into() }` prints `orq: waiting for your merge of PR #13 (shipcraft merge 13, or the button on https://github.com/o/r/pull/13); orq never merges`. Fails at RED: empty texts.
3. `a_run_has_no_step_before_its_first` (control at RED): `RunState::default().step()` is `None`, and so is `fold([BranchCreated { branch: "item/901-w".into(), base: "main".into() }, Line("orq: red started: claude".into()), Line("orq: waiting for your merge of PR #13".into())]).step()`: a `Line` never sets it.
4. `a_red_start_is_the_red_step`: `fold([red()]).step()` and `fold([green(), RepairRedStarted { role: "claude".into() }]).step()` are `Some(Red)`. Fails at RED.
5. `a_green_start_is_the_green_step`: `fold([red(), green()]).step()` is `Some(Green)`. Fails at RED.
6. `a_fix_start_is_the_fix_step`: `fold([green(), pr(), fix()]).step()` is `Some(Fix)`, and `fold([fix(), FixCommitted { head: sha() }]).step()` is still `Some(Fix)`. Fails at RED.
7. `a_pr_start_is_the_pr_step`: `fold([green(), pr()]).step()` and `fold([fix(), FixCommitted { head: sha() }, pr()]).step()` are `Some(Pr)`. Fails at RED.
8. `a_draft_wait_is_the_draft_step`: `fold([red(), DraftWait]).step()` is `Some(Draft)`, and `fold([red(), DraftWait, green()]).step()` is `Some(Green)`. Fails at RED.
9. `a_merge_wait_is_the_merge_wait_step`: `fold([pr(), PrRead { number: 13, url: U.into(), head: sha() }, MergeWait { number: 13, url: U.into() }]).step()` is `Some(MergeWait)`. Fails at RED.
10. `a_resume_names_its_step_and_other_events_keep_it`: `fold([resume(p)]).step()` is `Some(Red)` for `red`, `Some(Green)` for `green`, `Some(Pr)` for `pr`, and `fold([green(), resume("x")]).step()` is `Some(Green)`; after `green()`, each of `PrRead { … }`, `SetAside { stash: None, report: "r".into() }`, `Restored { stash: sha() }`, `RedRepaired { lock: "l".into(), head: S.into() }`, `WorktreeLeft { worktree: "w".into(), removed: true, line: "l".into() }` and `Line("x".into())` leaves `Some(Green)`. Fails at RED.

Criterion 11 is a `#[test]` function in `crates/orq-core/tests/run_step_sites.rs` (a new file), with item 079's `sources()` helper of `run_event_sites.rs` copied (each `.rs` file under `crates/orq-core/src`, read as text).

11. `only_run_event_spells_the_step_lines`: in every file but `run_event.rs`, after removing the text `starts_with("orq: waiting for your merge of PR #")` (the queue-log reader of `pending.rs`), no line contains `"orq: red started: `, `"orq: repair red started: `, `"orq: draft: waiting for the draft session"` or `"orq: waiting for your merge of PR #` (each with its opening quote). A failure names each file, line and text. Fails at RED: the four sites of fact 3.

Criteria 12 to 15 are `#[test]` functions in `crates/orq-adapter-journal/tests/item_steps.rs` (a new file, `#![cfg(unix)]`). Helpers: `folder(name)`: a folder `orq-098-<name>-<process id>` under `env!("CARGO_TARGET_TMPDIR")` (as `item_lock_files.rs` does), emptied and created, returned canonical with a guard that removes it when dropped; `locks` = `ItemLockFiles::new(&folder)`; `take()`: `locks.take("p1", "901", &Areas::named(&["a"]), t)` with `t = Timestamp::parse("2026-01-05T10:00:00.000Z").unwrap()`, asserted `ItemLockTake::Taken(guard)`, returning the guard; `holder()`: `locks.probe("p1", "901").unwrap().unwrap().holder().unwrap().clone()`; `step_path` = `<folder>/steps/p1-901.step`; `me` = `std::process::id()`.

12. `a_written_step_reads_back_for_its_holder`: with the guard held, for each of the six steps, `locks.write_step("p1", "901", step)` is `Ok(())`, `step_path` holds exactly `{"v":1,"pid":<me>,"step":"<name>"}\n`, `<folder>/steps/p1-901.step.tmp` does not exist, and `locks.step("p1", "901", &holder())` is `Some(step)`. Fails at RED: no file is written.
13. `a_step_orq_did_not_write_for_this_holder_is_not_read` (control at RED): with the guard held and `<folder>/steps` created, `locks.step("p1", "901", &holder())` is `None` when `step_path` is missing, and when it holds each of: `{"v":1,"pid":4242,"step":"red"}\n` (another pid), the same line with `<me>` and no newline, with `\r\n`, followed by a second line, with a fourth key `"x":1`, with `"v":2`, with `"step":"ci"`, with `"step":"Red"`, with `"pid":"<me>"` as a string, empty, and 4,097 bytes of spaces.
14. `writing_a_step_replaces_a_link_and_never_follows_it`: with the guard held and `<folder>/steps` created, `step_path` is a symbolic link to a file `<folder>/outside` holding `keep\n`; after `write_step("p1", "901", Green)` is `Ok(())`, `outside` still holds `keep\n` and `step_path` is a regular file (not a link) holding the line with `"green"`. Fails at RED: the link is still there.
15. `taking_the_lock_drops_an_earlier_step`: with no lock held, `<folder>/steps` created, `step_path` holds `{"v":1,"pid":<me>,"step":"merge_wait"}\n` (as a run with the same pid could have left it); after `take()`, `step_path` does not exist and `locks.step("p1", "901", &holder())` is `None`. Fails at RED: the file stays.

Criteria 16 to 20 are `#[test]` functions in `crates/orq-cli/tests/status_title_step.rs` (a new file, `#![cfg(unix)]`), on a fixture built as `status_held_locks.rs` builds its own with `fixtures/run_support.rs`'s `Case`: a git project `p1` with a commit on `main`, a queue file `queues/q.toml` naming `p1` and listing `now = ["p1 901", "p1 902", "p1 903", "p1 904", "p1 905", "p1 906"]`, and the item files of each criterion. `hold(id, pid)`: opens `queues/q.toml.orq/items/p1-<id>.lock` (folders created), writes `{"v":1,"pid":<pid>,"project":"p1","id":"<id>","areas":"a","since":"2026-01-05T10:00:00.000Z"}\n`, takes `File::try_lock` and returns the file, as `status_held_locks.rs` does; `step(id, text)`: writes `queues/q.toml.orq/steps/p1-<id>.step` (folder created); `json()`: runs `orq status <q> --json` (with `ORQ_SESSION` removed), asserts exit 0 and parses stdout; `item(v, id)`: the object of `v["projects"][0]["items"]` whose `id` is `id`; each key is read with `.get(key)`, so a missing key fails.

16. `a_held_lock_shows_the_step_its_holder_recorded`: item file `docs/items/item-901-w.md` = `# Item 901: w\n\nArea: a\n`; `hold("901", 4242)` kept alive; `step("901", "{\"v\":1,\"pid\":4242,\"step\":\"green\"}\n")`; `item(json(), "901").get("step")` is `Some("green")`, and the entry of `p1 901` has `state` `running`. Fails at RED: no `step` key.
17. `a_released_lock_or_another_pid_shows_no_step`: items 901 and 902 with files as in criterion 16; for 901, `step` written with pid 4242 and the lock file written but not held (the file dropped, as after a crash); for 902, `hold("902", 4242)` kept alive and `step` written with `"pid":4343`; both items' `.get("step")` is `Some(Value::Null)`. Fails at RED: no `step` key.
18. `the_title_is_the_files_first_heading_without_its_prefix`: item files `item-901-w.md` = `intro\n# Item 901: Board  title \t\n# Item 901: second\n\nArea: a\n`, `item-902-w.md` = `# Fix the board\n\nArea: a\n`, `item-903-w.md` = `# Item 903:x\n\nArea: a\n`, `item-904-w.md` = `# Item 9040: y\n\nArea: a\n`, `item-905-w.md` = `## Item 905: not a title\n# \n\nArea: a\n`; their `title`s are `"Board  title"`, `"Fix the board"`, `"Item 903:x"`, `"Item 9040: y"` and `""`. Fails at RED: no `title` key.
19. `an_item_file_that_cannot_be_loaded_has_a_null_title`: no file for 901; `item-902-w.md` holds the bytes `# Item 902: \xff\n\nArea: a\n` (not UTF-8); `item-903-w.md` = `# Item 903: good\n\nLane: sideways\nArea: a\n`; for each, `.get("title")` is `Some(Value::Null)` and `item_file_error` is a string. Fails at RED: no `title` key.
20. `the_text_view_names_no_title_and_no_step` (control at RED): the fixture of criterion 16 (901 held by pid 4242 with the step `green`), and `item-902-w.md` as in criterion 18; `orq status <q>` (no `--json`) exits 0, one line of its stdout is exactly `now p1 901: running (pid 4242); areas a`, and, with the case's root folder replaced by `<root>` in the text (the folder's own path may hold any word: the gate's scratch path held `green`), no line contains `Fix the board` or `green` (criterion 16's 901 file holds no other title word, so `Fix the board`, criterion 18's 902 title, is the title needle).

Criterion 21 is a `#[test]` function in `crates/orq-cli/tests/run_step_file.rs` (a new file, `#![cfg(unix)]`), with `fixtures/run_support.rs` and the fakes of `run_draft_queue.rs` (the behavior item `docs/items/item-002-rounds-and-sha.md` from `fixtures/item-002-rounds-and-sha.md`, the project's `.shipcraft.toml` and briefs, a queue file `queues/q.toml` naming the project `p1` at the case's project path, with `now = ["p1 002"]`; fake `shipcraft`, `gh`, `codex` and `claude` on `PATH`), built as `run_draft_queue.rs`'s `prepare(c, "closed", false)` builds them (copied into the new file: the fixture `.shipcraft.toml` gives the RED to `codex` and the GREEN to `claude`, and `key` false keeps `green_start` unset, so no draft session runs); the fake `codex` (the RED) and the fake `claude` (the GREEN) each also append, at the start of their session (right after the fake's git guard), the contents of `queues/q.toml.orq/steps/p1-002.step` (or `none\n` when it is missing) to `<root>/steps`. Not the mechanical fixture item 901, which has no RED session.

21. `a_queue_run_records_red_then_green_and_reads_null_once_ended`: `orq run <project> 002 --queue=<q>` with the fakes of a RED that commits and locks and a GREEN that commits and closes the lock, `shipcraft pr` refused (so the run ends, exit 1, after the GREEN; its stdout is not checked here); `<root>/steps`' first two lines are `{"v":1,"pid":<P>,"step":"red"}` and `{"v":1,"pid":<P>,"step":"green"}`, where `<P>` is the `pid` of the holder line `queues/q.toml.orq/items/p1-002.lock` holds after the run; then `orq status <q> --json` gives item 002 `"step": null` while `steps/p1-002.step` still exists. Fails at RED: `none`.

### Locked cases changed in place

This item's intent changes it; its name and code stay:

22. `crates/orq-cli/tests/json_snapshots.rs`, `orq_status_v1_matches_its_golden_file` (item 085): `crates/orq-cli/tests/fixtures/json-v1/orq-status.json` gains, in each of the five objects of `projects[0].items`, `"step": null` and `"title": "w"`, at their sorted places (`"step"` after `"run_lock_error"`, `"title"` after it, before `"worktree"`), with the file's indentation; nothing else of the file changes. Fails at RED: `orq` does not print them yet.

At RED, criteria 3, 13 and 20 pass (controls) and the other 19 fail.

### Locked cases the change could affect

None other than criterion 22 is expected to fail. The ones that hold this change:
- every `orq-cli` `run_*.rs` file and `queue_merge_wait.rs`, `pending.rs`, `pending_evidence.rs`, and `orq-core`'s `run_item.rs`, `run_pr.rs`, `run_resumable.rs`, `run_repair.rs`, `draft_join.rs`, `repair_pack_run.rs`, `shipped_fix_red.rs`, `replay_same_head.rs`, `resume_merged.rs`, `green_close.rs`, `run_with_packs.rs`: the four lines print as today (fact 3);
- item 079's `run_events.rs` (a `Line` still prints its text; `Line`s alone fold to the default state) and `run_event_sites.rs` (the new texts live in `run_event.rs`); item 095's interrupt cases (`interrupt_refusal` reads the branch, PR stage, fix round and repair, which `apply` still sets as before);
- `status.rs`, `status_card.rs`, `status_held_locks.rs`, `status_merged.rs`, `status_stale_base.rs`, `crates/orq-core/tests/status_view.rs` and the `queue*.rs` files: extra keys are permitted, the text view does not change, and the core's fakes of `ItemLocks` use the provided `step`;
- the other readers of `gather_projects` (item 094, choice 10): `orq queue`'s facts (`GatheredFacts`), `orq pending` and `orq answer` now read the step file of each held item too; nothing there compares `ItemStatus` values or prints `step` or `title`, so their `queue*.rs`, `pending*.rs` and `answer*.rs` cases hold;
- `crates/orq-adapter-journal/tests` (the item lock cases): `take` writes the same holder line; removing a step file in `steps/` changes no file they read, and `item_lock_files.rs`'s listing of `items/` sees no new name;
- item 027's `run_item_lock.rs`, `queue_run_holds_item_through_agent_and_pr_and_keeps_text_on_exit`: its last assertion lists `items/` exactly (`["p1-901.lock"]`); the step file lives in `steps/`, so it holds (fact 7);
- item 067's `run_write_set.rs` and the write-set harness (`<Q>.orq/**` is allowed), item 068's `run_symlinked_writes.rs` and `queue_symlinked_refs.rs` (no new write through a link);
- `orq-arch` whole: item 074's layers (`orq-app` still depends on `orq-adapter-journal` within its layer), item 084's panic block, item 091's OS-specific scan (no `cfg` or `std::os` in product code; the tests are `#![cfg(unix)]`), item 095's `app_run_state.rs`, item 081's `exits.rs`;
- this file loads: `cargo test -p orq-adapter-item-files --locked` passed at 67efa0f (79 passed, 0 failed) in a scratch clone with only this final file added (`repository_items_keep_loading_with_cards` among them).

Which case covers which boundary: the names and their inverse, 1; the four lines' bytes, 2 and 11; no step before the first and no step from text, 3; each step's event, 4 to 9; resume and the events that keep the step, 10; the file's bytes, its atomic write and its reader's every refusal, 12 and 13; links, 14; a stale record of an earlier run, 15; held, released and another pid through the binary, 16 and 17; the title's rule and its `null`s, 18 and 19; the text view, 20; the run's real writes and the ended run, 21; the v1 document's bytes, 22.

## Limits and open points for later items (not tested here)

- L1: a run without `--queue` has no item lock, so its item reads `step: null` while `orq status` shows it `running` (through its run lock). The desktop app starts items through `orq queue`, whose runs always have `--queue`. A step for plain runs would need a record in `<D>/orq/` and a read of each running worktree's git dir (open decision (a)).
- L2: the record is bound to the holder's pid. A new run of the same item removes the old file when it takes the lock (criterion 15), so a reused pid can show an earlier run's step only if that run's file survives a take, which `take` prevents; a `rename` that fails leaves the previous step until the next one.
- L3: the title is the first `# ` line, found without skipping code fences, as `orq run` finds it; a file that opens with a fenced block holding a `# ` line shows that line. It is the main checkout's file: a worktree that changed the title shows the old one until it merges.
- L4: `draft` is the step only while the run waits for the draft alone; while the RED and the draft run side by side, the step is `red`.
- L5: the step changes when the run enters a step, not when it leaves one: between the GREEN's end and `shipcraft pr`'s start it stays `green`, and after the merge is seen, during the cleanup, it stays `merge_wait`.
- L6: `orq pending` gains no key; a later item may give its entries the title if the app asks.

## Expected size

21 new test cases (criteria 1 to 21) and 1 locked case changed in place (criterion 22): 22, under the caps of 24 and 40. At RED, 19 fail and 3 pass (criteria 3, 13 and 20, the controls).

Product lines, measured by the pre-RED gate's GREEN at 67efa0f (fact 8): 261 added without the docs and 3 doc lines, 264, 380.16 at 1.44x, under the 1,000-line split rule, so no split (choice 2); the GREEN's size gate stops above 694 raw lines. Removed: 44. Tests: 774 lines, for information only.

## For the desktop app

The text the orchestrating session sends the desktop app's session after the merge:

> `orq status <file> --json` (`orq-status` v1) now gives each object of `projects[].items[]` two more keys, always present. `title` is the item file's title as `orq run` prints it (the first `# ` line, trimmed, without `Item <id>: `), or `null` when orq could not load the item file (then `item_file_error` says why) or the project could not be read; render it escaped, it is not cleaned of control characters. `step` is where the item's `orq run --queue` is while it holds the item lock: `red`, `draft`, `green`, `fix`, `pr` (shipcraft pr, with its CI and review) or `merge_wait`; it is `null` when no run holds the lock (none, ended, crashed), before the run's first step, for a run without `--queue`, or when the record cannot be read. Liveness stays `item_lock.held` and the entry's `state`; never infer it from `step`. Treat a `step` value you do not know as `null`: later versions of v1 may add values, never rename or remove one. Do not read item files or anything under `<file>.orq/` yourself: these two keys are the contract, and the files behind them are orq's own. The text view of `orq status` did not change.

Two objects of `projects[].items[]` as the pre-RED gate's GREEN binary printed them (fact 9; paths written `<root>`), the first held by pid 4242 with the step `green` recorded, the second with an item file orq refuses:

```json
{
  "areas": "app",
  "branches": [],
  "card": {
    "complete": false,
    "criteria": 0,
    "gaps": ["section", "criteria"],
    "text": "no ## Discovery card section, no numbered line under ## Acceptance criteria"
  },
  "held_areas": "app",
  "id": "901",
  "item_file_error": null,
  "item_lock": {
    "areas": "app",
    "held": true,
    "path": "<root>/queues/q.toml.orq/items/p1-901.lock",
    "pid": 4242,
    "since": "2026-12-12T10:00:00.000Z"
  },
  "item_lock_error": null,
  "last_row": null,
  "old_layout": false,
  "run_lock": null,
  "run_lock_error": null,
  "step": "green",
  "title": "Show the title and step on the board",
  "worktree": null
}
```

```json
{
  "areas": "*",
  "branches": [],
  "card": {
    "complete": false,
    "criteria": 0,
    "gaps": ["unread"],
    "text": "the item file cannot be read"
  },
  "held_areas": null,
  "id": "902",
  "item_file_error": "docs/items/item-902-w.md: lane `sideways` is neither behavior nor mechanical",
  "item_lock": null,
  "item_lock_error": null,
  "last_row": null,
  "old_layout": false,
  "run_lock": null,
  "run_lock_error": null,
  "step": null,
  "title": null,
  "worktree": null
}
```
