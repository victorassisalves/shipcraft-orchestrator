# Item 050: item 049b, the draft's session file and queue slot, `--draft` in the queue file, and the draft's rows in the journal (0.2 Flow)

Area: run, resume, journal, slots, queue, item-files, agent, git, cli

Item 049a (PR 78, release 0.24.0) added `orq run --draft`. A draft GREEN starts beside the RED in a detached worktree `F` = `<main checkout>.orq/draft-<id>`. After the RED commit, orq lays the draft's changes over it with `git apply --3way` and starts a new GREEN. 049a left five things out (its outline "The second slice, 049b"): the draft's own session file, a session slot under `--queue`, `--draft` in the queue file, rows in the journal, and the trial's numbers in `orq report`. This item adds the first four. It is item 049's second slice, called 049b in item 049's file. The trial's numbers in `orq report` are item 051, written after this item merges: this item was split before its RED (Expected size).

With it:
- the draft's session file is in its worktree's git dir, so the slot judge and a later run can see a draft that a killed orq left running;
- under `--queue`, the draft holds a session slot of its own, taken only when a second one is free for the RED;
- the queue file accepts `--draft`, and `orq queue` passes it to each child;
- the journal records each draft as a `draft` attempt, with the join's facts on its end row, and keeps the draft's readings;
- the queue, `orq status` and resume read no `draft` row.

The trial itself is not in this item. It waits until item 051 merges, because its revert rules read item 051's numbers. After items 050 and 051 merge, one mechanical commit on `main` sets `green_start = "beside-red"` under `[roles]` in this repository's `.shipcraft.toml`, runs `shipcraft init` (2.98.0 or later) and commits what it rewrites, while no lock is open. Then Victor sets `[limits] sessions = 2` in his queue file and adds `--draft` to its `[run] flags`, and keeps it there until `orq report` prints `draft trial: items with a started draft 10` (item 051); items whose draft did not start do not count (Limits, The trial). His queue file lives outside every project (item 024), so no commit of this repository changes it.

Status: draft by Claude for the RED. Victor delegated the delivery of the 0.2 items autonomously (item 049's Status). So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the draft's session dir is its worktree's own git dir, read with `git rev-parse --absolute-git-dir` in `F` through a new default-bodied `DraftTree::git_dir_at`. The draft's request carries it, so `AgentCli` writes the session file there. `git worktree remove --force` deletes it with the worktree (fact 6).
- choice 2: the probe. When `F` cannot be added, orq probes the session file of `F`'s git dir through a new default-bodied `DraftRunner::live_at`, and names a live process group in the `not started` line. orq never stops that session (open decision (b) stays as 049a left it on that point).
- choice 3: `SlottedDraft` decorates a `DraftRunner`. It takes one session slot, then tries a second. It keeps the first only when the second was free, and releases the second at once. It never waits. With `sessions = 1` there is no draft. It releases its slot on `wait` (also when the inner `wait` fails), on `stop`, and when the inner `start` fails.
- choice 4: the queue file accepts `--draft` at most once. 049a's `--draft` with `--queue` refusal goes. `orq queue` needs no change: it already passes the file's flags to each child, and each child checks Shipcraft's key as 049a's `orq run` does.
- choice 5: a new phase `draft` in the journal. One start row before the draft's first step, and one end row once the draft is over in this run: at the join, at its skip, at the stop before the join, at a failed apply, or right after `not started`. The end row carries the session's tokens and cost and a new `join` object. The rows are opt-in with a new builder `FixPorts::with_draft_rows`, so every locked core case keeps its rows. The draft's attempt is kept apart from "the session that started last".
- choice 6: the queue's facts (`ItemFacts::with_rows`) and `orq status`'s item rows drop `draft` rows. Resume's step 7 still records an open `draft` start row as `interrupted`, with its usual line: a write and a line, where item 049's outline says resume "skips" draft rows. No resume decision reads a `draft` row. Resume does not probe the draft's session file (Limits).
- choice 7: the draft's readings are kept at `<common dir>/orq/items/<id>/draft/readings-<n>.md` through a new port `ReadingsStore`, implemented by `JournalFiles`. The end row names that path.
- choice 8: whether the draft's worktree was removed or kept is not in the row. The end row is written at the join, so its tokens are the draft's; its attempt time runs from the draft's start to the join. After a join that laid paths, the worktree's fate is decided only after the GREEN. The progress line and `git worktree list` say it.
- choice 9: "locked cases failing at the join" is read through the hook's verdict on the GREEN commits after the join: the number of GREEN sessions for the lock after the join, which is what the second revert rule reads. orq runs no suite at the join (facts 3 to 5, Choice 9).
- choice 10: moved to item 051 (the trial's numbers in `orq report`).
- choice 11: four locked cases change in place, keeping their names: `queue_file.rs` AC 11b and AC 16 (the flags text), and `run_draft.rs` criteria 18 (the journal rows) and 19 (the `--queue` refusal goes). Every other locked case stays as it is (fact 2).
- choice 12: open decision (d)'s guard (refuse a GREEN whose tree still equals the join) is not built. It stays Victor's (Choice 12).
- choice 13: two departures from item 049's 049b outline. The row does not say whether the draft's worktree was removed or kept (choice 8), and the queue's throughput with drafts is not measured (open decision (g)). Victor may reverse either.
- choice 14: the queue file's `--draft` applies to every project the file lists. A project without the key refuses each of its items in its child, as the outline says (open decision (h)).

Open decisions for Victor, raised in the PR (each can be reversed by a later item):
- (b) The probe names a live draft, and orq never stops it. The next run starts no draft while `F` exists. The alternative is to stop the group named in the session file before the new draft; that would let orq signal a group from a file a session could have rewritten.
- (d) Unchanged from item 049: no guard against a GREEN that commits the joined tree as it is. The trial's numbers (item 051) show how often that happens: a GREEN that changes nothing after the join gives one GREEN session for the lock.
- (e) Unchanged from item 049: orq keeps `F` whenever the join left out a path the draft wrote. Reruns of such an item start no draft. This item does not count keeps (choice 13); a rerun's `not_started` draft whose reason ends `already exists` is the visible trace.
- (f) Item 049's conflicts are now counted: the end row's `conflicts`, and from item 051 the report's `draft:` line.
- (g) New. With `sessions = 2`, a drafted item's RED and its draft hold both session slots, so a second item's sessions wait while they run. The trial's critical-path numbers are per item; the queue's throughput is not measured by this item (Limits).
- (h) New. `[run] flags` apply to every project of the queue file. While the file has `--draft`, every item of a project without the key refuses in its child, once per queue run. The trial therefore runs from a queue file whose projects all set the key, or one that lists only this repository. The alternative, a project without the key running with no draft under `--queue`, departs from the outline and is left to Victor.

The file is `docs/items/item-050-draft-slot-and-metrics.md`, so the branch is `item/050-draft-slot-and-metrics`.

Sources:
- AGENTS.md (the Shipcraft block, and the format and lint rules) and `.shipcraft/briefs/red.md`.
- Item 049's file (`docs/items/item-049-green-beside-red.md`): its section "The second slice, 049b", its Choices 4, 11, 14 and 15, its open decisions (b), (d), (e) and (f), and its Limits.
- The roadmap; spec-02 (journal and resume), spec-04 (the command line), spec-05 (queue and limits).
- ADR-001 (code owns concurrency; an agent's account is never a fact), ADR-003 (orq reads Shipcraft's files and never writes them), ADR-004 (ports and adapters).
- `architecture/blueprint.toml`.
- Items 012 (the journal), 013 (resume and the session file), 017 (worktrees), 019 (`orq report`), 020 (structure and tone), 024 (the queue file), 025 and 026 (slots), 028 (`orq status`), 030 (`orq queue`), 037 (the repair), 041 (the report's Shipcraft part), 044 to 046 (locked cases changed in place), 048 (the lock close).
- Code read at baabf5f (main after item 049a and release 0.24.0):
  - `crates/orq-core/src/`: `journal.rs`, `numbers.rs`, `draft.rs`, `slotted.rs`, `slots.rs`, `queue.rs` (`ItemFacts`, `ended_reason`, `is_ok_end_after_red`, `two_interrupts`, `resume_refusal`, `plan_queue`), `status.rs` (`gather_project`, `held_areas`, the `last` text), `resume.rs` (`open_attempts`, `last_attempt_ok`, `SessionProbe`), `queue_loop.rs` (`ChildRequest::args`), `fix.rs` (`FixPorts`), `pack.rs` (`PackStore`), `repair.rs` (`WrongTestStore`), `lib.rs` (`Phase`, `Rows`, `SessionRequest`, the RED steps' draft start), `pr/journaled.rs` (`JournalRows`, `FixCtx`), `pr/journaled/resumable.rs` (steps 4 to 7);
  - the adapters: `orq-adapter-journal/src/lib.rs` (`row_json`, `parse_row`, `keep_report`) and `slots.rs` (the holder line, `left`), `orq-adapter-agent/src/lib.rs` (`SessionFile`, `impl SessionProbe for AgentCli`, `DraftCli`), `orq-adapter-git/src/lib.rs`, `orq-adapter-item-files/src/queue_file.rs` (`flags`, `FLAGS_WHY`);
  - `crates/orq-cli/src/main.rs`: `run`, `draft_refusal`, `run_item`, `Settings`, `report`.
- Tests read at baabf5f: `orq-core`'s `draft_join.rs`, `draft_journaled.rs`, `slotted.rs`, `status_view.rs`, `numbers.rs`, `journal_types.rs`, `fix_types.rs`; `orq-cli`'s `run_draft.rs`, `run_draft_interrupt.rs`, `run_queue.rs`, `report.rs`; `orq-adapter-item-files`' `queue_file.rs`; `orq-adapter-agent`'s `draft_runner.rs`; `orq-adapter-git`'s `draft_tree.rs`.

## Discovery card

- Problem:
  - A killed orq leaves a draft session running in `F` with no session file. Nothing can tell it is alive. Under `--queue`, nothing counts it against `limits.sessions`, which is why 049a refuses `--draft` with `--queue`.
  - The trial runs from the queue file (item 049 Choice 13), which refuses `--draft` today.
  - The journal has no row for the draft or the join. Item 049's Choice 14 names seven measures and four revert rules, and today none of them can be read from orq's records. This item writes the rows; item 051 reads them in `orq report`.
- Success signal, with fakes:
  - `SlottedDraft` with `FakeSlots`: two takes and one release before the inner start, the kept slot released on `wait`, `stop` or a failed inner `start`, and no inner start without a second free slot.
  - Through `run_with_fixes` with `with_draft_rows`: a `draft` start row before the RED's start row, a `draft` end row between the RED's end row and the GREEN's start row with `{"outcome": "laid", …}`, and the readings kept; no progress line changes.
  - `plan_queue` and `orq status` decide the same with and without `draft` rows.
  - The queue file accepts `["--draft"]`.
  - `orq run --queue=<q> <P> 002 --draft` with `sessions = 2`: while the draft runs, `session-1.lock` names the draft's git dir and the draft's session file names its process group. With `sessions = 1`: `orq: draft: not started: a draft takes a session slot only when a second one is free …`.
- Out of this item:
  - the trial (the key, `shipcraft init`, the queue file's flag): a mechanical commit and a hand edit after the merge;
  - open decision (d)'s guard;
  - stopping a live draft found by the probe;
  - a suite run at the join (Choice 9);
  - linking a fix item to the item it fixes (escapes stay "not measured");
  - the trial's numbers in `orq report` (item 051), and the report's JSON for them;
  - the queue's throughput with drafts (open decision (g)).
- Process:
  - This item runs without `--draft`, as item 049a did: this repository does not set the key yet.
  - The RED writes ten new test files:
    - `crates/orq-core/tests/draft_rows_types.rs` (criterion 1);
    - `crates/orq-core/tests/draft_rows_readers.rs` (criterion 2);
    - `crates/orq-core/tests/slotted_draft.rs` (criteria 3 to 5);
    - `crates/orq-core/tests/draft_session_dir.rs` (criteria 6 and 7);
    - `crates/orq-core/tests/draft_rows.rs` (criteria 8 to 10);
    - `crates/orq-adapter-git/tests/draft_git_dir.rs` (criterion 11);
    - `crates/orq-adapter-agent/tests/draft_session_file.rs` (criterion 12);
    - `crates/orq-adapter-journal/tests/journal_draft_rows.rs` (criterion 13);
    - `crates/orq-adapter-item-files/tests/queue_file_draft.rs` (criterion 14);
    - `crates/orq-cli/tests/run_draft_queue.rs` (criterion 15).
  - The RED changes four locked cases in place, keeping their names (Existing tests): `queue_file.rs` AC 11b and AC 16 (criteria 16 and 17), `run_draft.rs` criteria 18 and 19 (this item's criteria 18 and 19). Item 007 fact 1: a new RED may edit a closed lock's test file in place.
  - Stubs (Frozen interface; an unused argument takes a leading `_`):
    - `orq-core`:
      - `Phase::Draft`, whose `name` is `"draft"`; `Phase::parse` keeps its list (`red`, `green`, `fix`);
      - in `queue.rs`, the two matches on `(result, phase)` (`is_ok_end_after_red` at 408, `resume_refusal` at 466) each get one arm `(_, Phase::Draft) => None` (fact 2: no other match on `Phase` needs one);
      - `JoinOutcome`, whose `name` returns `"laid"` and `parse` returns `None`;
      - `DraftJoin` with its one field `outcome`; its builders return `self`, its counts return 0, `reason` and `readings` return `None`;
      - `AttemptEnd::with_join`, which returns `self`, and `AttemptEnd::join`, which returns `None`;
      - the trait `ReadingsStore`;
      - `FixPorts::with_draft_rows`, which returns `self`;
      - the default-bodied `DraftRunner::live_at` and `DraftTree::git_dir_at`, which return `Ok(None)`;
      - `SlottedDraft`, whose three methods call the inner runner's and hold no slot (its `ports` field is named `_ports`).
    - `orq-adapter-journal`: `impl ReadingsStore for JournalFiles`, which returns `Err(Failed { what: "orq-readings.md", detail: "not implemented" })`.
    - No stub in `orq-adapter-git`, `orq-adapter-agent`, `orq-adapter-item-files` or `orq-cli`: the default bodies stand for `GitCli` and `DraftCli` until the GREEN.
  - At RED, criteria 1 to 19 fail. No control case. If any of them passes, or any other case fails, the RED stops and reports it before `shipcraft red`.
  - The RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`, then `shipcraft red`. It commits the tests, the stubs and the lock in one commit, `test: RED for item 050`.
  - The GREEN changes these files and makes one commit:
    - `crates/orq-core/src/`: `lib.rs`, `journal.rs`, `draft.rs`, `slotted.rs`, `queue.rs`, `status.rs`, `fix.rs`, `pr/journaled.rs`;
    - `crates/orq-adapter-journal/src/lib.rs`, `crates/orq-adapter-git/src/lib.rs`, `crates/orq-adapter-agent/src/lib.rs`, `crates/orq-adapter-item-files/src/queue_file.rs`;
    - `crates/orq-cli/src/main.rs`;
    - the docs (Docs).

## Measured for this item

Checked on 2026-12-09 on macOS 27.2.1 (`sw_vers`) with git 2.54.0 (Apple Git-157) and Shipcraft 2.98.0 (f6e8ec24b548), at baabf5f. No codex or claude ran. Every scratch folder and target folder below was in the session's scratch folder and was deleted afterwards.

1. The repository. `main` is at baabf5f: item 049a's code (2f44205) and release 0.24.0. `.shipcraft.toml` has no `green_start`, so `orq run --draft` refuses here.
2. The stubs, compiled. In a scratch clone at baabf5f, the stubs of Process (with the two `queue.rs` arms) built with `cargo build --workspace --tests --locked`. After `cargo fmt --all`, `cargo clippy --workspace --all-targets --locked -- -D warnings` printed no warning. `cargo nextest run --workspace --profile shipcraft` ran 885 cases: 885 passed, 0 failed. So:
   - only two matches on `Phase` are exhaustive inside `orq-core` (`queue.rs` 408 and 466); `Phase` is `#[non_exhaustive]`, so no other crate breaks;
   - no locked case meets an ambiguous method (E0034) with `use orq_core::*`: `live_at`, `git_dir_at`, `keep_readings` and `with_draft_rows` are new names;
   - no locked case breaks on `Phase::Draft` alone: `journal_types.rs` and `fix_types.rs` refuse `Red`, `blue`, `""`, `Fix` and `fixes`, never `draft`;
   - this run kept `Phase::parse` refusing `draft`. The GREEN's `parse("draft")` also opens the agent's session-line check and the journal's line filter to `draft`. A grep of `crates/*/tests` (2026-12-09) finds no locked case that feeds the phase `draft` (its only hits are folder names and an error text in `draft_tree.rs` and `draft_join.rs`), and no session writes `"phase":"draft"`.
3. The hook and `shipcraft check` with a locked case failing (Shipcraft 2.98.0). A throwaway repository made with `shipcraft init --lang other --command 'sh run_tests.sh {junit}' --glob 'tests/**'`, a suite that writes one JUnit case per `tests/*.sh`, and a RED of two cases:
   - `shipcraft red` printed `shipcraft: RED locked at .shipcraft/locks/874e7234f5db.json: 4 file(s), 3 case(s), 2 failing: tests::a, tests::b`. The lock (format 5) lists `cases` (`tests::a`, `tests::b`, `tests::base`) and `failing_at_red`.
   - A GREEN commit that fixed one of the two: the hook printed `shipcraft: locked cases still fail; lock .shipcraft/locks/874e7234f5db.json stays open.`, and the commit was made. `shipcraft check` then printed the same line and exited 0. Neither named a case or a count. `.git/shipcraft/runs.jsonl` recorded each hook run as `"result":"passed"`.
   - So the hook and `check` give one bit (the lock closes or not), and they judge a commit or the index, not the joined tree before the GREEN.
4. The suite run directly on a joined tree. In the same repository, with one change staged and one unstaged, `sh run_tests.sh <file>` exited 0 and wrote its JUnit report. The lock file, `.git/index` and `.git/shipcraft/runs.jsonl` were byte for byte the same before and after. So orq could count failing locked cases at the join by running the project's `test_command` and reading its JUnit, without touching a lock. A conflict left marked in a Rust file would fail that crate's build, so none of its cases would be counted (not measured; it follows from the build).
5. What a suite run costs here.
   - This repository's suite (`cargo nextest run --workspace --profile shipcraft`, what `scripts/test-junit.sh` runs) in the scratch target, after an 8 s build: 885 cases in 39.5 s.
   - `.git/shipcraft/runs.jsonl` (717 rows, 2026-12-05 to 12-09): hook runs with an open lock, 130, median 22.0 s, 75th percentile 26.8 s; `shipcraft red`, 62 passed, median 62.6 s.
   - Item 049 fact 6: POC-054 saved 1.9 to 3.8 min per item before the join. A suite run at the join would spend about 22 to 40 s of that on every item, inside join minutes.
   - orq has no JUnit reader. The workspace has no XML dependency.
6. The draft's git dir. In a throwaway repository, `git worktree add --detach -- <main>.orq/draft-002 HEAD`:
   - `git rev-parse --absolute-git-dir` in the draft printed `<main>/.git/worktrees/draft-002` (as `--git-dir` did).
   - A file written at `<main>/.git/worktrees/draft-002/orq/session.json` did not change `git worktree list`. `git worktree remove --force` exited 0 and removed `<main>/.git/worktrees` entirely, that file included.
   - A draft folder deleted by hand stays registered (`git worktree list --porcelain` prints `prunable gitdir file points to non-existent location`). A second `git worktree add` of that path exited 128: `fatal: '<path>' is a missing but already registered worktree; use 'add -f' to override, or 'prune' or 'remove' to clear`. 049a's `add_detached` refuses first, since `git worktree add` runs only when nothing is at the path; here nothing is, so git's own refusal is the detail.
7. A draft that renames a file the RED changed. A RED changed line 1 of `lib.rs`. A draft at the start commit ran `git mv lib.rs core.rs` and changed `other.rs`. Its staged `git diff --cached --binary --no-renames <start>` deleted `lib.rs`, added `core.rs` and changed `other.rs`. `git apply --3way` of it in the main checkout printed `Falling back to direct application...` twice, `error: patch failed: lib.rs:1`, `error: lib.rs: patch does not apply` and `Applied patch to 'other.rs' cleanly.`, and exited 1. `git status --porcelain` printed nothing, and `other.rs` was unchanged: the apply failed whole. With no conflict entry, 049a's `lay_over` returns `Failed { what: "git apply" }`, and the join refuses (049a's one refusal, "stops the join and is told to the user").
8. The journal and its readers (read):
   - `JournalRows` (`pr/journaled.rs`) holds one `open` attempt, "the session that started last". `Rows::session` and `Rows::ok` act on it, and `close` ends it on a refusal. `Rows` is a crate-private trait whose later methods are default-bodied.
   - `JournalRows::begin_row` takes the pending pack version (`self.pending`) for its row. The RED's pack is made after `orq: red started`, and the draft starts before that line.
   - `FixCtx` holds `common_dir`, and only `run_with_fixes` sets it.
   - The queue: `ItemFacts::with_rows` keeps the item's rows, and `plan_queue` reads `item.rows.last()` (`ended_reason`, `is_ok_end_after_red`), `resume_refusal` reads `rows.last()`, and `two_interrupts` reads the last end rows of one phase.
   - `orq status`: `gather_project` sets `ItemStatus.rows` (`status.rs` 537), and the view prints `; last <phase> <n> <outcome>` from its last row (865).
   - Resume step 7: `open_attempts` closes every open start row of the item as `interrupted` and prints `orq: journal: <phase> attempt <n> of item <id> was left open; recorded as interrupted`. `last_attempt_ok` filters by phase. `resume_at` reads no row.
   - The journal adapter's `parse_row` skips a line whose `phase` `Phase::parse` cannot read. `orq status` and `orq queue` refuse a project whose journal has skipped lines (`status.rs` 425).
   - The other readers of the journal's rows filter by phase: `pending_repair` and `repaired_reports_since_red` (`repair.rs`), the fix replay and `ended_at` (`resumable/fixes.rs`). None reads a last row whatever its phase.
   - Through item 049's `draft_journaled.rs` setup (`packed_drafted` on `behavior(0)`), a scratch test printed the journal's rows: `start red 1`, `end ok red 1`, `start green 1`, `end ok green 1`, appended at indexes 0 to 3. So with this item's rows the draft's start row is append 0 and its end row append 3.
   - In `status_view.rs`'s `Fakes::new("p1")` with only the journal's answer set, `gather(&["906"])` gave item `906` its two rows (a scratch test).
   - The journal adapter's `serde_json` has no `preserve_order` feature, so a row's keys are written sorted (a holder line too: `{"pid":…,"session_dir":…,"v":1}`).
   - `Numbers` lists phases `[Red, Green, Fix]`. `NOT_MEASURED` is public and pinned by `numbers.rs`. `orq report --json` writes each attempt and each phase generically, by `Phase::name`.
9. Slots (read):
   - A holder line is `{"v":1,"pid":<pid>,"session_dir":"<dir>"}`. A slot whose lock no process holds stays taken while `AgentCli::running(<session_dir>)` finds a live group in `<session_dir>/orq/session.json` (item 028's `left`).
   - `SlotFiles::try_take` tries `<kind>-1.lock` to `<kind>-<limit>.lock` and takes the first free one. Measured in the scratch clone with the real `SlotFiles` and limit 2, in one process: the first take got slot 1 and the second slot 2; a third take got none. Dropping the second guard emptied `session-2.lock` and left `session-1.lock` holding `{"pid":<pid>,"session_dir":"/x/draft","v":1}` and its lock: a new take got slot 2 again.
   - `limits.sessions` is 1 or 2 (item 024).
   - `SlottedAgents` takes the slot with the item's git dir (`SlotPorts::session_dir`), reads `Failed` from `try_take` as "busy, with a notice", and returns other errors through `slot_error` (a `Refused` becomes `Failed { what: "slot", detail: <its first line> }`).
10. The queue file (read). `run.flags` accepts `--pack` and `--ci-cap=`, `--review-cap=`, `--notify=` with a value, each name once. `FLAGS_WHY` is pinned by `queue_file.rs` AC 11b and AC 16, and by no `orq-cli` case. `ChildRequest::args` (`queue_loop.rs`) gives every child `run <P> <item> --worktree --queue=<file>` and then the file's flags, so a child gets `--draft` with no new code, and always with `--worktree`.
11. The locked cases that pin 049a's behavior this item changes (read): `run_draft.rs` criterion 18 asserts that every journal row's `phase` is `red` or `green`; its criterion 19 asserts 049a's `--queue` refusal. `draft_join.rs` criterion 4 and `draft_journaled.rs` criterion 10 assert that the draft's request has no session dir, and criterion 10 that the journal rows equal the twin's. The default-bodied `git_dir_at` and the opt-in `with_draft_rows` keep criteria 4 and 10 passing: their fakes implement neither.

## Choices

1. Why the draft's own git dir as its session dir (choice 1).
   - The item's git dir holds the RED's session file (item 013 choice 8). The draft runs beside the RED, so it needs its own file (item 049 Choice 4).
   - The worktree's git dir is the draft's alone, exists while `F` exists, and goes with `git worktree remove --force` (fact 6). So a removed draft leaves no stale session file.
   - The name is read from git, not built: git adds a number to the admin folder's name when another worktree already uses it.
   - `DraftTree::git_dir_at` is default-bodied (`Ok(None)`: no session dir), so 049a's fakes, which pin "no session dir", keep passing (fact 11). `GitCli` overrides it.
   - A failed read removes `F` and starts no draft, like a failed `head_at`. A draft with no session file would be invisible to the slot judge.
2. Why the probe names a live draft and never stops it (choice 2, open decision (b)).
   - The probe runs only when `add_detached` fails, which is when an earlier run's `F` is still there. Then it reads that `F`'s session file through the draft runner's agent adapter (`DraftRunner::live_at`, default `Ok(None)`), as `SessionProbe` reads the item's.
   - A draft never stops the item (item 049 choice 4), so the result is a line, not a refusal. The line names the group and the `pgrep` that shows it.
   - Stopping it would send a signal to a group named by a file under `.git`, which claude's sandbox can most likely write (item 049 fact 10). Victor decides that.
   - The slot judge is the probe that matters under `--queue`: with the session file in the draft's git dir, a slot a killed orq's draft held stays taken until that draft's group is gone (fact 9).
   - `live_at` is a default-bodied method of `DraftRunner` rather than a `SessionProbe` argument, because `GreenPorts::with_draft` is frozen by item 049. It duplicates `SessionProbe::running` on purpose.
3. Why `SlottedDraft` takes a slot only when a second is free, and never waits (choice 3, item 049 Choice 11).
   - A draft that took the last free slot would make its own RED wait. The draft only saves time.
   - "A second is free" is tested by taking it: the second take proves it, then it is released at once. Taking one with a lower limit would not prove it, since `try_take` returns the first free index.
   - Between that release and the RED's own take, another item can take the freed slot; the RED then waits as today (Limits).
   - A busy slot, or one that cannot be judged, gives "no draft" with a detail, never a wait: the draft is optional, and a wait would delay the RED.
   - Other slot errors are returned as `SlottedAgents` returns them, and become the `not started` line's detail.
   - The holder is the request's session dir, the draft's git dir. A request with none is refused: a slot whose holder names no draft session could not be judged after a killed orq.
   - It releases on `wait` because the session is over then, on `stop`, and on a failed inner `start`. A draft that ended early keeps its slot until the RED commit, when orq waits for it (Limits).
4. Why `--draft` in the queue file needs no `orq queue` change (choice 4).
   - Item 049 Choice 13: a session cannot change a flag, and the queue file lives outside every project. So the trial is turned on there.
   - `ChildRequest::args` already passes the file's flags (fact 10). Each child runs 049a's key check, so a project without the key refuses each of its items before anything runs. The flags apply to every project the file lists (open decision (h)).
   - The `--queue` refusal goes because its reason, no slot, is gone.
5. Why a `draft` phase with its own start and end rows, opt-in (choice 5).
   - Item 049 Choice 14 counts by the draft: which items started one, the join's time, tokens with the draft. Rows are the facts orq already reads for every other session (ADR-001).
   - A phase keeps the key `(item, draft, n)` apart from the RED and GREEN keys, so `last_attempt_ok`, the repair's `pending_repair` and the attempt numbers of the other phases are untouched.
   - The start row comes before the draft's first step, so a draft that never starts (`F` exists, no slot) still has a row. Item 051's report counts those items apart, as Choice 14 asks.
   - The end row comes once the draft is over in this run. At the join it carries the session's tokens and the join's facts. One end row per start row keeps item 012's shape: `Numbers`, `open_attempts` and the adapter need no new row kind.
   - The draft's attempt is kept in its own field of `JournalRows`. `Rows::session`, `ok` and `close` keep acting on "the session that started last", and the draft's start row never takes the RED's pending pack.
   - Opt-in with `FixPorts::with_draft_rows`, which also brings the readings store. Without it the journaled run writes today's rows, which keeps `draft_journaled.rs` criterion 10 as it is. `main` always sets it.
   - A failed draft row never stops the item (item 049 choice 4): a failed start row means no draft, and a failed end row or readings file prints one line.
6. Why the readers drop `draft` rows (choice 6).
   - The draft's end row lands between the RED's end and the GREEN's start. Without the filter, a killed orq there would leave a `draft` row last, and `plan_queue`, `orq status` and the resume rule would read a draft's result as the item's.
   - The filter sits where each reader gets the item's rows: `ItemFacts::with_rows` (the queue and `orq status`'s plan) and `gather_project` (`orq status`'s rows and `last` text). The two exhaustive matches then never see a `draft` row; their `Phase::Draft` arm is `None`.
   - Resume's step 7 still closes an open `draft` start row as `interrupted`: that is a fact, and it frees the key. Its line is the generic one. No resume decision reads `draft` rows: `resume_at` reads no row, and `last_attempt_ok` and the repair's readers filter by phase.
7. Why the readings are kept in the common dir (choice 7).
   - `F` is removed after a clean join, and a kept `F` is removed by hand. The readings are the draft's account of its choices, which the revert rule on escapes reads by hand.
   - The path follows items 018 and 037: `<common dir>/orq/items/<id>/…`, written by `JournalFiles`.
   - They are the draft's word, kept as written, never judged (ADR-001).
8. Why the worktree's fate is not in the row (choice 8). After a join that laid paths, orq removes or keeps `F` after the GREEN's steps (item 049 step 8). Writing the end row then would add the GREEN's minutes to the draft's attempt time, and a kill during the GREEN would lose the draft's tokens. No measure of Choice 14 reads the fate. The progress line names it, and `git worktree list` lists every kept `F`. This departs from item 049's outline, which listed the fate among the join's facts (choice 13). The end row is written at the join, after the RED commit: its tokens are the draft's, and its attempt time runs from the draft's start to the join, so a draft that ended before the RED commit is counted until the join (Limits).
9. Why locked cases at the join are read from the GREEN sessions per lock (choice 9). The candidates, measured:
   - The hook's verdict, or `shipcraft check`: one bit, no case named, and it judges a commit or the index, not the tree before the GREEN (fact 3). `check` also stages a closed lock when it passes (item 048 fact 2), which orq must not leave behind.
   - The suite command at the join: it would count the failing locked cases without touching a lock (fact 4). But it costs about 22 to 40 s per item on the critical path (fact 5), against a saving of 1.9 to 3.8 min, and needs a JUnit reader orq does not have.
   - The revert rule reads "a locked case failing at the join that the GREEN then needs more than one fix for", which item 049 Choice 14 already reads as more than one GREEN session for the lock. If no locked case fails at the join, the first GREEN's commit closes the lock and there is one session. So the GREEN sessions per lock after the join are what the rule needs, with one more case: a first GREEN whose commit leaves the lock open ends `refused`, resume then refuses by rule (f), and a person finishes by hand with no row. So item 051's report counts an item when it had more than one GREEN session for the lock after the join, or when the first GREEN after the join did not end `ok`. Item 051's report names the exact count of failing cases as not measured.
   - The count is an upper bound of the second revert rule's condition. It also counts wrong-test repairs and failed GREENs that the join did not cause (wrong-test repairs are counted again by the third rule), so the rule can only revert earlier, never later.
10. The report's measures (choice 10) moved to item 051.
11. Why four locked cases change (choice 11).
    - `queue_file.rs` AC 11b and AC 16 pin `FLAGS_WHY`, which must name `--draft` once the reader accepts it.
    - `run_draft.rs` criterion 18 asserts that no row has another phase; this item's intent is a `draft` row. Its criterion 19 asserts the `--queue` refusal this item removes.
    - Each keeps its name. Every other locked case stays as it is (fact 2).
12. Why open decision (d)'s guard is not built (choice 12). A GREEN that commits the joined tree as it is is judged by the hook and by CI like any GREEN; the lock decides. The guard would refuse a codex GREEN that found the draft's code right (item 049 Choice 15). Nothing this item measured shows it is needed for safety, so it stays Victor's.

## Behavior

### The draft's start (`orq-core`, item 049's start steps, changed)

Item 049's start steps run as before, with these changes. `rows` is the run's `Rows`. Its draft methods do nothing unless the run is `run_with_fixes` with `with_draft_rows`.

0. New, first: the start row. `rows` appends a start row with key `(item, Phase::Draft, n)`, where `n` is one more than the highest `draft` attempt of the item read or written; role the GREEN role; `at` now; pack `none`; no lock, no RED commit, no guides, no repair. It does not take the pending pack version, and it does not change "the session that started last". On `Err(e)`: `orq: draft: not started: <error_detail(e)>; the GREEN starts after the RED, as without --draft`, and no other draft step runs. There is then no end row.
1. `main_checkout`, as before.
2. `F`, as before.
3. `add_detached(F)`. On `Err(e)`, before the `not started` line, the probe:
   - `git_dir_at(F)`. On `Ok(Some(d))`: `live_at(d)`. On `Ok(Some(live))`, the detail is `<error_detail(e)>; a draft session of an earlier orq run may still run in it (process group <pgid>): check it with pgrep -l -g <pgid>`.
   - `live_at(d)` gives `Err(x)`: the detail is `<error_detail(e)>; its session file cannot be read: <error_detail(x)>`.
   - Any other answer (`Ok(None)` from either, or `Err` from `git_dir_at`): the detail is `error_detail(e)`.
   - `F` is not removed, as before.
4. `head_at(F)`, as before.
5. New: `git_dir_at(F)`.
   - `Ok(Some(d))`: the draft's request is built with `.with_session_dir(&d)`.
   - `Ok(None)`: no session dir, as in 049a.
   - `Err(e)`: the removal of `F`, then `not started` with `error_detail(e)`.
6. `start(&request)`, as before.

Every `not started` after step 0 is followed by the end row (below), with the outcome `not_started` and the `not started` line's detail as reason. The calls are, in order, `main_checkout`, `add_detached`, `head_at`, `git_dir_at`, `start`; on a failed `add_detached`, `git_dir_at` and then `live_at` when it gave a dir.

### The draft's end row

The end row has key `(item, Phase::Draft, n)` of the start row, `at` now, no lock, no RED commit, and a join (`DraftJoin`). It is appended once, at the first of these, and never again in the run:

| When | Right after | Result | Session | Join outcome | Counts | Reason |
| --- | --- | --- | --- | --- | --- | --- |
| a `not started` after step 0 | the `not started` line (and the removal line, when there is one) | `failed` | none | `not_started` | 0, 0, 0 | the line's detail |
| a refusal before the join | the kept line `the run stopped before the join` | `interrupted` | none | `stopped` | 0, 0, 0 | `the run stopped before the join` |
| a skipped join | the skip's kept line | (*) | (*) | `skipped` | 0, 0, 0 | the skip's reason, as the `orq: join: skipped:` line writes it |
| a failed apply | right before the refusal is returned | (*) | (*) | `apply_failed` | 0, 0, 0 | `error_detail` of the apply's error |
| a join that laid | the `orq: join:` line | (*) | (*) | `laid` | the join line's three numbers | none |
| a handled signal (SIGINT, SIGTERM) | the watcher (item 012 choice 12) | `interrupted` | none | none (no `join`) | — | — |

(*) After a successful `wait`: `ok` when the session exited 0 within its time, else `failed`; the session's exit code, timeout flag, session id, tokens and cost are copied (`AttemptEnd::with_session`). After a failed `wait`: `failed`, no session.

The watcher's row is not new code. `JournalFiles::end_open_attempt` ends the latest start row this instance appended that has no end row, then appends nothing more. So a signal while orq waits for the draft (the RED's row is ended), or before the RED's start row, records the draft's row `interrupted` with no join. A signal while the RED runs ends the RED's row, and the draft's start row stays open until a later run's step 7 records it `interrupted`.

So the rows of a laid join are, in file order: the draft's start row, the RED's start row, the RED's end row, the draft's end row, the GREEN's start row. On a refusal before the join, the draft's end row comes before the refused RED's end row, because the draft's stop prints its lines before the refusal is returned.

The readings. When the join read `readings(F)` as `Some(text)` (a laid join, a failed apply, or a skip at `lock_files` or `stage_at`), the store keeps it before the end row is appended: `keep_readings(<common dir>, <item>, n, text)`.
- `Ok(path)`: the join gets `.with_readings(<path, as text>)`.
- `Err(e)`: orq prints `orq: draft: readings not kept: <error_detail(e)>`, and the join has no readings.

A failed append of the end row prints `orq: draft: no end row: <error_detail(e)>`, and the run goes on.

No other progress line changes. A run without `with_draft_rows` writes no `draft` row and calls no store.

### Readers skip `draft` rows

- `ItemFacts::with_rows` keeps the item's rows whose phase is not `Phase::Draft`.
- `gather_project` sets `ItemStatus::rows()` to the item's rows whose phase is not `Phase::Draft`. So `orq status`'s `; last …` text, `held_areas` and `ItemStatus::facts()` never read a `draft` row. `held_areas` itself is unchanged and reads the filtered rows: a run killed after the draft's start row and before the RED's start row counts the whole project, as a run killed before any start row does today.
- `is_ok_end_after_red` and `resume_refusal` get the arm `(_, Phase::Draft) => None`, which the filter makes unreachable.
- `open_attempts` is unchanged: resume's step 7 closes an open `draft` start row as `interrupted`, with the line `orq: journal: draft attempt <n> of item <id> was left open; recorded as interrupted`.
- `JournalRows` counts `draft` attempts in its highest-attempt map like any phase.

### `SlottedDraft` (`orq-core`, `slotted.rs`)

`SlottedDraft::new(inner, ports)` holds both and touches nothing. `<q>` is `ports`' queue file with control characters dropped, and `<n>` is `limits.sessions()`. The busy detail `B` is `a draft takes a session slot only when a second one is free for the RED, and <q> (limit <n>) has fewer free`.

`start(request)`:
1. When the request has no session dir: `Err(Failed { what: "slot", detail: "a draft needs its session dir to hold a slot" })`. No take.
2. When `<n>` is below 2: `Err(Failed { what: "slot", detail: B })`. No take.
3. The first take: `try_take(Session, <n>, <session dir>)`.
   - `Ok(Some(g1))`: go on.
   - `Ok(None)`: `Err(Failed { what: "slot", detail: B })`.
   - `Err(Failed { detail: x, .. })`: `Err(Failed { what: "slot", detail: B + "; slot notice: " + x })` (`x` with control characters dropped).
   - Any other `Err(e)`: `Err(slot_error(e))`, as `SlottedAgents` returns it (a `Missing { program: "slot" }` stays as it is, and the `not started` line then reads `slot is not installed or not on PATH`, the text `SlottedAgents` gives).
4. The second take, the same call.
   - `Ok(Some(g2))`: `g2` is dropped (released) at once.
   - Any other answer: `g1` is dropped, then the same `Err` as step 3 gives for that answer.
5. `inner.start(request)`. On `Ok`, `g1` is kept until `wait` or `stop`. On `Err(e)`, `g1` is dropped, and `Err(e)` is returned unchanged.

`wait()`: `inner.wait()`, then the kept guard is dropped, whatever the result; the result is returned unchanged.

`stop()`: `inner.stop()`, then the kept guard is dropped.

`live_at(dir)`: `inner.live_at(dir)`, unchanged.

It never sleeps and never prints. Its detail reaches the `not started` line through item 049's start step 6, which removes `F` first.

### The queue file (`orq-adapter-item-files`)

- `run.flags` accepts `--draft`, exactly that text. A second `--draft` is refused as `run.flags has --draft twice`.
- `FLAGS_WHY` becomes `the only flags are --pack and --draft, and --ci-cap=, --review-cap= or --notify= with a value`.
- Everything else of the reader is unchanged.

### The adapters and `orq-cli`

- 049a's `--draft` with `--queue` refusal goes. `--draft` with `--queue`, without `--dry-run`, runs the key check (049a's second refusal) first, then item 026's queue checks.
- `run_item`:
  - with `--queue` and `--draft`, the draft runner given to `GreenPorts::with_draft` is `SlottedDraft::new(<the draft>, <the slot ports>)`; without `--queue`, the draft itself;
  - `FixPorts` gets `.with_draft_rows(journal)` on every run.
- `impl DraftTree for GitCli`: `git_dir_at(path)` runs `git rev-parse --absolute-git-dir` in `path`, and returns `Ok(Some(<its output, trimmed>))`. A failure is `Failed { what: "git rev-parse", detail }`, as the adapter's other commands give it.
- `impl DraftRunner for DraftCli`: `live_at(dir)` is `SessionProbe::running(&agents, dir)` of its own `AgentCli`.
- `impl ReadingsStore for JournalFiles`: `keep_readings(common_dir, item, attempt, text)`:
  - an item id `bad_item_id` refuses: `Failed { what: "orq-readings.md", detail: <its detail> }`;
  - else it creates `<common_dir>/orq/items/<item>/draft`, writes `text` to a part file `.readings-<attempt>.md.<pid>.part` there, opened with `create_new` (a part file left by an earlier signal is removed first, never followed), and renames it over `readings-<attempt>.md`; it returns that path. This is the pack store's pattern (item 018). A rename replaces a symlink at the target path and never writes through it;
  - a failure: `Failed { what: "orq-readings.md", detail: "cannot write <path>: <error>" }`.
- The journal adapter:
  - writes an end row's join as the key `join`: `{"outcome": <name>, "laid": <n>, "conflicts": <n>, "left_out": <n>, "reason": <text or null>, "readings": <text or null>}`; a row with no join has no `join` key;
  - reads a `join` key only when it is an object in which the six keys are present and well typed: `outcome` a name `JoinOutcome::parse` reads, the three counts integers from 0 to 4,294,967,295, and `reason` and `readings` each a string or `null`. Other keys in `join` are ignored, as `parse_row` ignores unknown keys elsewhere. Any other `join` makes the line one this orq does not read (skipped). A `join` is read on any end row; orq writes one only on a `draft` end row, and a start row's `join` key is ignored like any unknown key;
  - reads `phase` `draft` through `Phase::parse`.
- `Phase::parse` reads `"draft"` too.
- The signal watcher still stops the draft's `DraftCli` (049a). A slot `SlottedDraft` held is released when orq exits, as every slot is (item 025).

### Docs (mechanical, in the GREEN commit)

- `README.md`:
  - the queue example's `[run]` comment names `--draft`, and a comment block below it says how to run the trial and how to revert it (item 051 adds the revert rules, which read its numbers):
    - `--draft` applies to every project of the queue file. Before adding it, check that each listed project sets `[roles] green_start = "beside-red"` and that its `shipcraft status` prints `green start: beside the RED`; otherwise run the trial from a queue file that lists only that project;
    - the queue file sets `[limits] sessions = 2` (with 1, every draft ends `not_started`). A draft starts only when no other item of the queue holds a session at that moment. Keep `"--draft"` in `flags` until `orq report` prints `draft trial: items with a started draft 10` (that line comes with item 051); items whose draft did not start do not count;
    - reverting is two steps: drop `"--draft"` from `flags`, then one mechanical commit that removes `green_start` from `[roles]`, runs `shipcraft init` and commits what it rewrites, while no lock is open (`shipcraft status`: `AGENTS.md block: current`, and no `green start: beside the RED`). While the key is set, every `orq run` of the project carries `--draft`, hand reruns and resumes included (item 049's Limits: a GREEN started without it gets the beside-red brief and no `RED_START_LINE`);
  - the `--draft` paragraph drops "Until item 049b, orq also refuses `--draft` with `--queue`", and says that under `--queue` the draft holds a session slot only when a second one is free.
- `docs/agents/README.md`, the draft section: the draft's session file is in its worktree's git dir; the draft has a journal row and its readings are kept at `<common dir>/orq/items/<id>/draft/readings-<n>.md`; the slot rule; the probe line; and the killed-orq paragraph: "After a SIGKILL of orq, the draft runs with no timeout and keeps a session slot (`orq status`: `kept by pid …, whose session still runs; session dir <main>/.git/worktrees/draft-<id>`). Stop it by hand with `kill -TERM -- -<pgid>`, the group in that folder's `orq/session.json`, then remove `F`. Removing or pruning `F` first frees the slot while the draft still runs."
- `docs/specs/spec-02-journal-resume.md`: one line for the `draft` phase and the `join` object.
- `docs/specs/spec-04-cli.md`: the `--draft` line drops the `--queue` refusal.
- `docs/specs/spec-05-queue-and-limits.md`: one line for the draft's slot and the queue file's `--draft`.

## Limits and open points for later items (not tested here)

The trial:
- This item does not start the trial. It waits until item 051 merges, because the revert rules read item 051's numbers. After items 050 and 051 merge: one mechanical commit on `main` sets `green_start = "beside-red"` under `[roles]` in `.shipcraft.toml`, runs `shipcraft init` (2.98.0 or later) and commits what it rewrites, while no lock is open; `shipcraft status` then prints `green start: beside the RED` and `AGENTS.md block: current`. Then Victor adds `--draft` to his queue file's `[run] flags` and the revert rules as a comment next to it (README's example has them from item 051).
- The queue file sets `[limits] sessions = 2` (with 1, every draft ends `not_started`). A draft starts only when no other item of the queue holds a session at that moment. Keep `"--draft"` in `flags` until `orq report` prints `draft trial: items with a started draft 10` (that line comes with item 051); items whose draft did not start do not count.
- The trial's own command line has no binary case. `orq queue` gives every child `run <P> <id> --worktree --queue=<f>` and the file's flags (fact 10), so every trial item runs `--worktree --queue --draft`: the RED in `<P>.orq/item-<id>`, the RED's slot holder `<P>/.git/worktrees/item-<id>`, the draft's `<P>/.git/worktrees/draft-<id>`, and the readings in the main common dir. Criterion 15 runs `--queue` without `--worktree`, because the `run_draft.rs` fakes pin git's top folder to `<P>`.
- So one hand check is a precondition of the trial, and it also covers item 049's precondition: in a scratch clone that sets the key, one `orq queue <scratch queue file> --once` with `[run] flags = ["--draft"]` and `sessions = 2`, with real codex and claude and orq's `CLAUDE_SETTINGS`. Record the `orq: draft started` and `orq: join:` lines, the two slot holders while both sessions run, the journal's two `draft` rows, the readings file, that the `session-*.lock` files are empty afterwards, and whether a `git commit` in the draft's folder succeeds.
- Then, before the second trial item, read the first item's `draft` rows, `<common dir>/orq/items/<id>/draft/` and its `draft:` line in `orq report` (item 051).
- Reverting is two steps (README): drop `--draft` from the queue file, then a mechanical commit that removes the key and runs `shipcraft init`. Dropping the flag alone leaves every GREEN of the project with the beside-red brief and no `RED_START_LINE` (item 049's Limits).

The slot:
- Between `SlottedDraft`'s release of the second slot and the RED's take, another item can take it. The RED then waits as today, and the draft has made that item slower. With one queue per machine and `sessions = 2`, that needs a second item starting in that moment.
- A draft that ended early keeps its slot until the RED commit, when orq waits for it.
- With `sessions = 2`, a drafted item's RED and draft hold both slots (open decision (g)). The queue's throughput with drafts is not measured.
- A queue file with `--draft` and a project without the key: each of that project's items refuses in its child before anything runs. Item 030's rule starts it once per queue run (open decision (h)).
- With `sessions = 1`, every drafted item adds `F`, then removes it before the RED, with two progress lines and two rows: `SlottedDraft` refuses after `F` is added (item 049's start step 6).
- A draft that cannot log in, cannot be found, or meets a rejected flag still starts. It is seen only at the join, as `skipped` with the session's end as its reason, and it holds its session slot until the RED commit and counts in `S`.

The probe:
- orq never stops a live draft it finds (open decision (b)). The next run of that item starts no draft until a person removes `F`, as in 049a.
- The probe runs only when `add_detached` fails. A draft folder deleted by hand while its session runs is not probed: git refuses the add (fact 6), and the line has git's detail only.
- Resume does not probe the draft's session file. After a SIGKILL, a resumed GREEN runs while the earlier draft may still run in `F`; only a run that starts a new draft probes it (`add_detached` fails).
- After a SIGKILL of orq, the draft runs with no timeout (item 049 fact 8: orq's thread enforces it) and keeps its session slot, so with `sessions = 2` the queue runs on one slot until a person stops it (`docs/agents/README.md` says how). `git worktree remove` or `prune` of `F` deletes its session file, and the slot is then judged free while the draft still runs.

The rows:
- The worktree's fate after a laid join is in the progress line only (Choice 8).
- An orq before this item reads a `draft` row as a line it cannot read. Its `orq status` and `orq queue` then refuse the project, and their text says a person fixes or removes those lines (fact 8). The fix is an orq at this item's release or later, on every machine and in every PATH that runs `orq status` or `orq queue` for the project. Never remove `draft` lines: they are the trial's data. Dropping `--draft` does not remove rows.
- A SIGINT or SIGTERM while orq waits for the draft, or before the RED's start row, records the draft's row `interrupted` through the watcher. A signal while the RED runs, or a SIGKILL, leaves it open, and the next run's step 7 records it `interrupted`. Either way there are no join facts.
- A draft's attempt time overlaps the RED's (choice 8), and the item's `total:` line adds both.
- A draft stopped before the join, or left open by a killed orq, has no tokens in the journal. Its item's total line counts only its other sessions.
- The readings file is not removed with `F` or with the item. Items 018 and 037 keep their files the same way.
- Until item 051, `orq report` lists a draft attempt as an ordinary attempt line (`draft <n>: …`) and counts it in the item's `total:` line, with no `phase draft:` line and no `draft trial:` lines (`numbers.rs` lists phases `[Red, Green, Fix]`, fact 8). The JSON lists it as any attempt, with phase `draft`, and has no `join` key. No case checks either.

The join (from item 049, measured here):
- A draft that renames or deletes a file the RED changed makes `git apply --3way` fail whole (fact 7). orq then refuses with item 049's join refusal and keeps both checkouts, as the Shipcraft block says. The checkout is left clean, so the next run resumes at the GREEN without the join.

Tests and checks:
- No live check with a model: the agent side is the same `AgentCli` session file as every session's, tested with a fake `claude` (criteria 12 and 15).
- No case runs `--draft` with `--worktree` (item 049's Limits); criterion 15 runs `--queue` without `--worktree`. That is the trial's only path, covered by the hand check above.
- No case kills orq while a draft holds a slot. The slot's release on exit is the OS lock's (item 025), and its stale judge reads the draft's session file (fact 9); neither is new code.
- `orq queue` is not run with `--draft`: criterion 14 checks that `ChildRequest::args` passes it.

## Frozen interface

Changed or new, in `crates/orq-core` (exported from `orq_core`):

```rust
#[non_exhaustive]
pub enum Phase {
    Red,
    Green,
    Fix,
    /// Item 050: the draft GREEN beside the RED. Only the journal uses it; the draft's
    /// session request keeps `Phase::Green`.
    Draft,
}
// The doc comments of `PhasePrompt::new` and `SessionRequest::new` gain one line:
// "never `Phase::Draft` (item 050: a journal-only phase)". Their signatures do not change.
// `Phase::Draft.name()` is "draft", and `Phase::parse("draft")` is `Some(Phase::Draft)`.

/// Item 050: what became of a draft in one run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum JoinOutcome {
    Laid,
    Skipped,
    NotStarted,
    Stopped,
    ApplyFailed,
}
impl JoinOutcome {
    /// "laid", "skipped", "not_started", "stopped", "apply_failed".
    pub fn name(self) -> &'static str;
    /// The inverse of `name`; any other text is `None` (case counts).
    pub fn parse(name: &str) -> Option<JoinOutcome>;
}

/// Item 050: the join's facts on a draft's end row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftJoin { /* private fields */ }
impl DraftJoin {
    /// Counts 0, no reason, no readings.
    pub fn new(outcome: JoinOutcome) -> DraftJoin;
    pub fn with_counts(self, laid: u32, conflicts: u32, left_out: u32) -> DraftJoin;
    pub fn with_reason(self, reason: &str) -> DraftJoin;
    /// The path of the kept readings.
    pub fn with_readings(self, path: &str) -> DraftJoin;
    pub fn outcome(&self) -> JoinOutcome;
    pub fn laid(&self) -> u32;
    pub fn conflicts(&self) -> u32;
    pub fn left_out(&self) -> u32;
    pub fn reason(&self) -> Option<&str>;
    pub fn readings(&self) -> Option<&str>;
}

impl AttemptEnd {
    /// Item 050: a draft's end row. `new` leaves it `None`.
    pub fn with_join(self, join: DraftJoin) -> AttemptEnd;
    pub fn join(&self) -> Option<&DraftJoin>;
}

/// Port: keeps a draft's readings (item 050). Never gains a required method.
pub trait ReadingsStore {
    /// Writes `text` to `<common_dir>/orq/items/<item>/draft/readings-<attempt>.md`; that path.
    fn keep_readings(
        &self,
        common_dir: &Path,
        item: &str,
        attempt: u32,
        text: &str,
    ) -> Result<PathBuf, ToolError>;
}

impl<'a> FixPorts<'a> {
    /// Item 050: the draft's rows in the journal, and its readings kept by `store`.
    /// Without it, nothing changes.
    pub fn with_draft_rows(self, store: &'a dyn ReadingsStore) -> FixPorts<'a>;
}

pub trait DraftRunner {
    // … item 049's three methods, unchanged …
    /// Item 050: whether a session whose session file is in `session_dir` still runs.
    fn live_at(&self, session_dir: &Path) -> Result<Option<LiveSession>, ToolError> {
        let _ = session_dir;
        Ok(None)
    }
}

pub trait DraftTree {
    // … item 049's nine methods, unchanged …
    /// Item 050: the git dir of the worktree at `path`; `Ok(None)`: none to give.
    fn git_dir_at(&self, path: &Path) -> Result<Option<PathBuf>, ToolError> {
        let _ = path;
        Ok(None)
    }
}

/// Item 050: a `DraftRunner` that holds a session slot for the draft (Behavior).
pub struct SlottedDraft<'a> { /* private fields */ }
impl<'a> SlottedDraft<'a> {
    pub fn new(inner: &'a dyn DraftRunner, ports: &'a SlotPorts<'a>) -> SlottedDraft<'a>;
}
impl DraftRunner for SlottedDraft<'_> { /* Behavior, live_at included */ }
```

New, in the adapters:

```rust
// crates/orq-adapter-git/src/lib.rs, in item 049's `impl orq_core::DraftTree for GitCli`
fn git_dir_at(&self, path: &Path) -> Result<Option<PathBuf>, ToolError>;

// crates/orq-adapter-agent/src/lib.rs, in item 049's `impl orq_core::DraftRunner for DraftCli`
fn live_at(&self, session_dir: &Path) -> Result<Option<LiveSession>, ToolError>;

// crates/orq-adapter-journal/src/lib.rs
impl orq_core::ReadingsStore for JournalFiles { /* Behavior */ }
```

The queue file's flags and `FLAGS_WHY` change (Behavior). These are unchanged and called by the tests, verbatim at baabf5f: everything item 049's Frozen interface lists; `SlotPorts::new`, `SlotGuard::new`, `Slots`, `SlotKind`, `QueueLimits::new`, `QueueFile::new`, `QueueFile::read`, `QueueSpec::flags`, `ChildRequest::new`, `ChildRequest::args`, `plan_queue`, `ItemFacts`, `ProjectFacts`, `gather_project`, `ItemStatus::rows`, `open_attempts`, `JournalRead::new`, `AttemptStart` and `AttemptEnd` with their builders, `LiveSession::new`, `JournalFiles::new` (as `journal_files.rs` builds it), `Journal::open` and `Journal::append`, `DraftCli::new`, `AgentCli::with_programs`, `GitCli::new`; the `orq` binary's `run <project> <item>`.

Private, for the GREEN (names may differ; behavior may not): a `draft_rows: Option<&dyn ReadingsStore>` field of `FixPorts`; two default-bodied methods of the crate-private `Rows` (the start row; the end row with its readings), implemented by `JournalRows` with a field for the draft's key apart from `open`; the guard field of `SlottedDraft` (a `RefCell<Option<SlotGuard>>`).

`orq run`'s exit codes do not change. The `--queue` refusal of item 049a goes. The new progress lines, printed only with `--draft`, are `orq: draft: readings not kept: …` and `orq: draft: no end row: …`; the `not started` line gains the probe's detail and `SlottedDraft`'s.

## Acceptance criteria (countable)

Each criterion is one `#[test]`, and its subcases run inside it. Every new file imports only what it uses (clippy runs with `-D warnings`). A copied helper keeps its name and body; `#![allow(dead_code)]` heads every file that copies helpers.

### Types (`crates/orq-core/tests/draft_rows_types.rs`)

1. Names and builders.
   - `Phase::Draft.name()` is `"draft"`. `Phase::parse("draft")` is `Some(Phase::Draft)`, and `Phase::parse` of `"Draft"` and `"drafts"` is `None`. `Phase::parse` of `"red"`, `"green"` and `"fix"` is unchanged.
   - `JoinOutcome`'s five names, in the Frozen interface's order, are `laid`, `skipped`, `not_started`, `stopped`, `apply_failed`. `parse` gives each back, and `parse` of `"Laid"`, `"not-started"` and `""` is `None`.
   - `DraftJoin::new(JoinOutcome::Laid)` has counts 0, 0, 0, `reason()` `None` and `readings()` `None`. `.with_counts(2, 1, 3).with_reason("r").with_readings("/c/readings-1.md")` gives 2, 1, 3, `Some("r")` and `Some("/c/readings-1.md")`, and the same outcome.
   - `AttemptEnd::new(AttemptKey::new("002", Phase::Draft, 1), t, AttemptResult::Ok)` has `join()` `None`; with `.with_join(j)`, `join()` is `Some(&j)`; `with_session` keeps it.

### Readers (`crates/orq-core/tests/draft_rows_readers.rs`)

The file copies `crates/orq-core/tests/status_view.rs` from its first line through the end of `fn view`, without its `#[test]` functions. Its first line is `#![allow(dead_code, unused_imports)]`, and `Draft` is added to the copied `use Phase::{…}` line. It uses its helpers `s`, `e`, `now`, `it` and `Fakes` (`Phase::` names are shortened below; `Ok` and `Failed` below are `AttemptResult::Ok`, imported as `EndOk` there, and `AttemptResult::Failed`):

2. `draft` rows are not read.
   - The rows `R` of item `906`: `s("906", Red, 1, 0)`, `e("906", Red, 1, 1, Ok)`; and `D` = `R` followed by `s("906", Draft, 1, 2)`.
   - For each of three tails, `T1` = `[e("906", Draft, 1, 3, Ok)]`, `T2` = `[e("906", Draft, 1, 3, Failed)]` and `T3` = `[]` (the draft's start row last): `plan_queue(&[now("p1", "906")], &[QueueProject::new("p1", 2)], &[ProjectFacts::new("p1").with_item(ItemFacts::new("906").with_worktree().with_rows(&rows))], &QueueLimits::new(2, 2, 1), &[])` with `rows` = `D` + tail equals the same call with `rows` = `R`. (Without the filter, `T2` would make the item wait for a person, `Failed(Draft)`.)
   - `Fakes::new("p1")` whose journal answers `Ok(Some(JournalRead::new("/w/p1/.git/orq/journal.jsonl", D + T2, vec![])))`: `it(&f.gather(&["906"]), "906").rows()` equals `R`.
   - `open_attempts(&D, "906")` is the draft's start row alone.

### `SlottedDraft` (`crates/orq-core/tests/slotted_draft.rs`)

The file copies `crates/orq-core/tests/slotted.rs` from its first line through the end of `impl Fixture`, without its constants and `#[test]` functions. It adds a `FakeDraft { log: Log, start: Result<(), ToolError>, wait: Result<SessionEnd, ToolError> }` implementing `DraftRunner`: `start` pushes `draft start <session dir or none>`, `wait` pushes `draft wait`, `stop` pushes `draft stop`, `live_at(d)` pushes `draft live <d>` and returns `Ok(Some(LiveSession::new(7, "x")))`. The request is `request().with_session_dir(Path::new("/p/.git/worktrees/draft-002"))`; `TD` = `take session 2 /p/.git/worktrees/draft-002`; `B` = `a draft takes a session slot only when a second one is free for the RED, and /q.toml (limit 2) has fewer free`.

3. Two free slots.
   - With answers `[Free(1), Free(2)]`, `start` returns `Ok`, and the log is `[TD, TD, "release session 2", "draft start /p/.git/worktrees/draft-002"]`.
   - Then `wait()` returns the fake's `Ok(SessionEnd::new(Some(0), false))`, and the log adds `draft wait`, `release session 1`.
   - The same with the fake's `wait` = `Err(Failed { what: "draft session", detail: "w" })`: `wait()` returns that `Err`, and the log adds `draft wait`, `release session 1`.
   - The same with the fake's `start` = `Err(Failed { what: "draft session", detail: "s" })`: `start` returns that `Err`, and the log is `[TD, TD, "release session 2", "draft start /p/.git/worktrees/draft-002", "release session 1"]`.
   - `live_at(Path::new("/d"))` returns `Ok(Some(LiveSession::new(7, "x")))` and logs `draft live /d`.
4. No draft. In each subcase `start` returns the `Err` named, the log is exactly as named, no answer is left over, and no `draft start` is logged:
   - limits `QueueLimits::new(2, 1, 1)`, no answer: `Failed { what: "slot", detail: B with "(limit 1)" }`; log `[]`;
   - `[Busy]`: `Failed { what: "slot", detail: B }`; log `[TD]`;
   - `[Free(1), Busy]`: the same `Err`; log `[TD, TD, "release session 1"]`;
   - `[Bad("x")]`: `Failed { what: "slot", detail: B + "; slot notice: x" }`; log `[TD]`;
   - `[Free(1), Bad("y")]`: `B + "; slot notice: y"`; log `[TD, TD, "release session 1"]`;
   - `[Other]`: `Missing { program: "slot" }`; log `[TD]`;
   - `[Free(1), Refuse]`: `Failed { what: "slot", detail: "slot refused: x" }`; log `[TD, TD, "release session 1"]`;
   - `request()` (no session dir), no answer: `Failed { what: "slot", detail: "a draft needs its session dir to hold a slot" }`; log `[]`.
   No subcase logs `sleep` or `notice`.
5. Stop.
   - With `[Free(1), Free(2)]`, after `start`, `stop()` logs `draft stop` then `release session 1`. A `wait()` after it logs `draft wait` and no release.
   - `stop()` on a fresh `SlottedDraft` logs `draft stop` alone.
   - `SlottedDraft::new` alone logs nothing.

### The start (`crates/orq-core/tests/draft_session_dir.rs`)

The file copies `crates/orq-core/tests/draft_join.rs` from its first line through the end of `fn draft_calls`, without its `#[test]` functions (so `impl DraftRunner for Fake`, `impl DraftTree for Fake`, the constants `F`, `STARTED` and `REMOVED`, and `expected`, `fail`, `from_red` and `draft_calls` come with it). It adds to `Fake` two fields, `git_dirs: RefCell<VecDeque<Result<Option<PathBuf>, ToolError>>>` (default `[Ok(Some("/work/main/.git/worktrees/draft-002"))]`) and `live: Result<Option<LiveSession>, ToolError>` (default `Ok(None)`), and to its draft impls `git_dir_at` (records `draft:git_dir:<path>`, pops `git_dirs`) and `live_at` (records `draft:live:<dir>`, returns `live`).

6. The session dir.
   - With the defaults, `run_drafted()` returns `Ok`. The draft calls before the RED's `run` are, in order, `draft:main`, `draft:add:/work/main.orq/draft-002`, `draft:head:/work/main.orq/draft-002`, `draft:git_dir:/work/main.orq/draft-002`, `draft:start`. The draft request's `session_dir()` is `Some("/work/main/.git/worktrees/draft-002")`; its role, phase, dir, prompt and timeout are criterion 4 of item 049's.
   - `git_dirs` = `[Ok(None)]`: the same calls; `session_dir()` is `None`.
   - `git_dirs` = `[Err(Failed { what: "git rev-parse", detail: "g" })]`: no `draft:start`; `draft:remove:/work/main.orq/draft-002`; progress has, right after the branch line, `orq: draft: removed /work/main.orq/draft-002` then `orq: draft: not started: g; the GREEN starts after the RED, as without --draft`; the GREEN request's prompt is `from_red(&f)`; the run returns `Ok`.
7. The probe. `adds` = `Err(Failed { what: "git worktree add", detail: "/work/main.orq/draft-002 already exists" })`. In each subcase the run returns `Ok`, there is no `draft:head`, `draft:start` or `draft:remove`, and the `not started` line comes right after the branch line:
   - `live` = `Ok(Some(LiveSession::new(4242, "/work/main/.git/worktrees/draft-002/orq/session.json")))`: calls `draft:git_dir:/work/main.orq/draft-002` then `draft:live:/work/main/.git/worktrees/draft-002`; the line is `orq: draft: not started: /work/main.orq/draft-002 already exists; a draft session of an earlier orq run may still run in it (process group 4242): check it with pgrep -l -g 4242; the GREEN starts after the RED, as without --draft`;
   - `live` = `Ok(None)`: the same calls; the line is item 049's, `orq: draft: not started: /work/main.orq/draft-002 already exists; the GREEN starts after the RED, as without --draft`;
   - `live` = `Err(Failed { what: "session file", detail: "bad" })`: the same calls; the line is `orq: draft: not started: /work/main.orq/draft-002 already exists; its session file cannot be read: bad; the GREEN starts after the RED, as without --draft`;
   - `git_dirs` = `[Err(Failed { what: "git rev-parse", detail: "g" })]`: `draft:git_dir:…` and no `draft:live`; item 049's line.

### The rows (`crates/orq-core/tests/draft_rows.rs`)

The file copies `crates/orq-core/tests/draft_journaled.rs` from its first line through the end of `impl LockFiles for DraftFake`, without its `#[test]` functions. It changes the copied `DraftFake` to read four fields of its own, with these defaults: `main: Result<PathBuf, ToolError>` (`Ok("/work/main")`), `waits: Result<SessionEnd, ToolError>` (`Ok(SessionEnd::new(Some(0), false).with_tokens(Tokens::new(10, 0, 0, 5, 0)))`), `lays: Result<Vec<String>, ToolError>` (`Ok([])`) and `locks: Result<Vec<String>, ToolError>` (`Ok([".shipcraft.toml", TEST])`, which its `lock_files` returns). It adds:
- `struct ReadingsFake<'a> { f: &'a Fake, result: Result<PathBuf, ToolError> }`, default `Ok("/work/project/.git/orq/items/002/draft/readings-1.md")`, implementing `ReadingsStore`: it records `draft:keep:<common>|<item>|<attempt>|<text>` with `f.call` and returns `result`;
- `rowed(d, j, x, files, store, readings)`: `packed_drafted` with `.with_draft_rows(readings)` after `.with_packs(files, store)`;
- `K(n)` = `AttemptKey::new("002", Phase::Draft, n)`, and `RP` = `/work/project/.git/orq/items/002/draft/readings-1.md`.
The twin is `packed_drafted` on a twin setup (item 049's criterion 10 run). "Kinds" of rows means each row's kind (start or end), key and, for an end row, result.

8. A join that laid. `rowed` on `behavior(0)`.
   - The result equals the twin's (`same_result`), and progress equals the twin's progress exactly.
   - The rows' kinds equal the twin's with two rows added: `start K(1)` right before the first `start (002, red, 1)`, and `end K(1) ok` right after the first `end (002, red, 1) ok`, before the first `start (002, green, 1)`. Every other row equals the twin's row in every field but `at`.
   - The draft's start row: role `claude()`, pack `none`, no lock, no RED commit, no guides, not a repair.
   - The draft's end row: result `ok`, exit code `Some(0)`, not timed out, tokens `Tokens::new(10, 0, 0, 5, 0)`, no lock, no RED commit, and `join()` = `DraftJoin::new(JoinOutcome::Laid).with_counts(2, 0, 2).with_readings(RP)`. Its `at` is after the RED's end row's and before the GREEN's start row's.
   - The one `draft:keep` call is `draft:keep:/work/project/.git|002|1|- chose v1` followed by a newline (the readings' own), after `draft:readings:…` and before the GREEN's `run`.
   - The GREEN's end row has the twin's GREEN end row's session fields (`with_session` of the GREEN's end, not the draft's).
9. Every other end. In each subcase the draft has exactly one start row and one end row `K(1)`, with the result, the join and the position named:
   - `main` = `Err(Missing { program: "git" })`: end `failed`, no session fields, `DraftJoin::new(NotStarted).with_reason("git is not installed or not on PATH")`, right after the start row (both before the RED's start row); no `draft:keep`.
   - `f.red` = `Err(Failed { what: "shipcraft red", detail: "exit 2" })`: the run returns the twin's refusal; end `interrupted`, `DraftJoin::new(Stopped).with_reason("the run stopped before the join")`, right before the RED's `refused` end row.
   - `waits` = `Ok(SessionEnd::new(Some(1), false))`: the run returns `Ok`; end `failed`, exit `Some(1)`, `DraftJoin::new(Skipped).with_reason("the draft session ended: exit 1")`, right after the RED's `ok` end row; no `draft:keep`.
   - `waits` = `Err(Failed { what: "draft session", detail: "w" })`: the run returns `Ok`; end `failed`, exit `None`, tokens `Tokens::new(0, 0, 0, 0, 0)`, `DraftJoin::new(Skipped).with_reason("the draft session could not be waited for: w")`, right after the RED's `ok` end row; no `draft:keep`.
   - `locks` = `Err(Failed { what: "lock", detail: "l" })`: the run returns `Ok`; end `ok`, `DraftJoin::new(Skipped).with_reason("orq cannot read lock .shipcraft/locks/66a3beb6a1da.json: l").with_readings(RP)`, right after the RED's `ok` end row; one `draft:keep`.
   - `lays` = `Err(Failed { what: "git apply", detail: "error: patch failed: src/lib.rs:1" })`: the run returns the join's refusal (item 049 criterion 9's three lines, for this branch); end `ok`, `DraftJoin::new(ApplyFailed).with_reason("error: patch failed: src/lib.rs:1").with_readings(RP)`, right after the RED's `ok` end row; one `draft:keep`.
10. Failed draft rows. `JournalFake::append_error` picks the failing append by index; the first append of the run is the draft's start row.
    - `append_error` = `Some(0)`: progress has, right after the branch line, `orq: draft: not started: cannot write X: No space left on device (os error 28); the GREEN starts after the RED, as without --draft`; there is no `draft:main` call; `j.rows` holds the draft's start row (the fake keeps the failed append) and no draft end row; the run returns `Ok`.
    - `append_error` = `Some(3)` (the draft's end row): the run returns `Ok`; progress has `orq: draft: no end row: cannot write X: No space left on device (os error 28)` right after the `orq: join:` line; every other line equals the twin's.
    - The readings store's `result` = `Err(Failed { what: "orq-readings.md", detail: "disk" })`: progress has `orq: draft: readings not kept: disk` right after the `orq: join:` line; the end row's join has no readings; the run returns `Ok`.
    - `j.read` = `Ok(JournalRead::new(JOURNAL, rows, vec![]))`, where `rows` are `start K(1)` (role `claude()`, at `t(0)`, pack `none`) and its `AttemptEnd::interrupted` end at `t(0)`: the new draft rows are `start K(2)` and `end K(2) ok`, the `draft:keep` call has attempt `2`, and the RED's and GREEN's keys stay at attempt 1.

### The git adapter (`crates/orq-adapter-git/tests/draft_git_dir.rs`)

A fresh temporary repository made like `draft_tree.rs`'s: the main checkout `<main>` on `main` with one commit.

11. `git_dir_at`.
    - After `GitCli::new(<main>).add_detached(<main>.orq/draft-x)`, `git_dir_at(<main>.orq/draft-x)` is `Ok(Some(d))`, and `d` canonicalized is `<main>/.git/worktrees/draft-x` canonicalized.
    - `git_dir_at(<main>)` is `<main>/.git`, canonicalized the same way.
    - A new empty folder beside `<main>` (same parent, which is `GitCli`'s `GIT_CEILING_DIRECTORIES`): `Err(Failed)` with `what` `git rev-parse`.
    - After a file is written at `d/orq/session.json`, `remove_forced(<main>.orq/draft-x)` returns `Ok`, and `d` no longer exists.

### The draft runner (`crates/orq-adapter-agent/tests/draft_session_file.rs`)

The file uses `fixtures/support.rs` and the fake `claude` of item 049's `draft_runner.rs` (it writes `$$` to `<rec>/ready`, waits for `<rec>/go`, prints `claude-green-result.json` and exits 0), with one line before its first: it waits until `<rec>/gd/orq/session.json` is not empty (`[ -s … ]`, at most 200 × 0.05 s, else exit 97), as item 013's `session_file.rs` AC 13 does, because `AgentCli::run` writes that file after the spawn. The request is item 049's, `.with_session_dir(<rec>/gd)`.

12. The session file and `live_at`.
    - After `start` and `ready`: `<rec>/gd/orq/session.json` is exactly `{"v":1,"pgid":<the pid in ready>,"phase":"green"}` followed by a newline, and `live_at(<rec>/gd)` is `Ok(Some(l))` with `l.pgid()` that pid.
    - After `<rec>/go` and `wait()` returning `Ok`: the file is empty, and `live_at(<rec>/gd)` is `Ok(None)`.
    - `live_at(<rec>/none)` (no file) is `Ok(None)`. A file holding `x` there: `Err(Failed)` with `what` `session file`.

### The journal adapter (`crates/orq-adapter-journal/tests/journal_draft_rows.rs`)

Built like `journal_files.rs`'s cases, in a fresh common dir `<c>`.

13. Rows and readings.
    - `append` of a `draft` start row, then of its end row with `DraftJoin::new(Laid).with_counts(2, 1, 3).with_readings("/r/1.md")`, then of a second end row of `(002, draft, 2)` with `DraftJoin::new(Skipped).with_reason("why")`: `open` returns the three rows equal to what was appended, and no skipped line.
    - The second line of `journal.jsonl`, parsed as a `serde_json::Value`: `"phase"` is `"draft"`, and `"join"` equals, as a `Value`, `serde_json::json!({"outcome":"laid","laid":2,"conflicts":1,"left_out":3,"reason":null,"readings":"/r/1.md"})` (the adapter writes keys sorted). A RED end row's line has no `join` key.
    - Four more lines, each the second line with its `attempt` set to 3, 4, 5 and 6 in turn (so no key repeats) and one change: `"outcome":"x"`; `"laid":-1`; the `reason` key removed; `"laid":"2"`. `open` skips each (its line number is in `skipped()`), and still returns the three rows.
    - One more line: the second line with `"more":1` added to its `join`, attempt unchanged. Its line number is not in `skipped()` (other keys in `join` are ignored), and `open` still returns the three rows (a repeated key is dropped, item 012).
    - `keep_readings(<c>, "002", 1, "- r\n")` returns `<c>/orq/items/002/draft/readings-1.md`, which holds `- r\n`. A second call with `"- s\n"` replaces it. `keep_readings(<c>, "../x", 1, "t")` is `Err(Failed)` with `what` `orq-readings.md`, and writes nothing. With a folder at the target path, it is `Err(Failed)` with `what` `orq-readings.md` and a detail that starts with `cannot write `. With a symlink at `<c>/orq/items/002/draft/readings-2.md` to a file `<c>/target` holding `t`, `keep_readings(<c>, "002", 2, "- u\n")` returns `Ok`, `readings-2.md` is then a regular file holding `- u\n`, and `<c>/target` still holds `t`.

### The queue file (`crates/orq-adapter-item-files/tests/queue_file_draft.rs`)

The file copies `queue_file.rs`'s `Temp` and its methods.

14. `--draft`.
    - `[run]\nflags = ["--pack", "--draft", "--ci-cap=3"]\n` reads, and `flags()` is `["--pack", "--draft", "--ci-cap=3"]`.
    - `ChildRequest::new("p", "002", <P>, <file>, &flags, <log>).args()` (`orq_core`) ends with `--worktree`, `--queue=<file>`, `--pack`, `--draft`, `--ci-cap=3`.

### The binary with a queue (`crates/orq-cli/tests/run_draft_queue.rs`)

The file starts like `run_draft.rs` and copies its helpers, `prepare(c, "closed", key)` and the way criterion 18 writes `<root>/bin/claude` (`claude_with_draft`), with these changes:
- in this file's `prepare`, the codex fake's RED branch, before it writes `crates/demo/tests/red case.rs` (so while it holds its slot), runs `if [ -f <root>/queues/q.toml.orq/session-2.lock ]; then /bin/cp <root>/queues/q.toml.orq/session-2.lock <root>/slot-2; fi`;
- the draft branch of the claude fake, after its `pwd` check and after it waits for the RED fake's file:
  - writes `$$` to `<root>/draft.pid`;
  - copies `<root>/queues/q.toml.orq/session-1.lock` to `<root>/slot-1`;
  - waits until `<P>/.git/worktrees/draft-002/orq/session.json` is not empty (`[ -s … ]`, at most 200 × 0.05 s, else exit 97), then copies it to `<root>/draft.session`.
The queue file `<root>/queues/q.toml` is `[limits]\nsessions = <s>\n\n[projects.p]\npath = "<P>"\n`. The command is `orq run --queue=<root>/queues/q.toml <P> 002 --draft`, after `prepare(c, "closed", true)`.

15. The draft's slot.
    - `<s>` = 2:
      - orq exits 1, stderr starts with `orq refused: shipcraft pr failed`, and stdout has, in this order, `orq: draft started: claude in <P>.orq/draft-002` and `orq: join: 1 path(s) laid over the RED commit, 0 left marked as a conflict, 2 left out`;
      - `slot-1` parsed as JSON has a numeric `pid`, and `fs::canonicalize` of its `session_dir` equals `fs::canonicalize` of `<P>/.git/worktrees/draft-002`; `fs::canonicalize` of `slot-2`'s `session_dir` equals `fs::canonicalize` of `<P>/.git`;
      - `draft.session` is `{"v":1,"pgid":<draft.pid>,"phase":"green"}` and a newline;
      - after the run, every file in `<root>/queues/q.toml.orq` that starts with `session-` is empty.
    - `<s>` = 1, in a fresh case:
      - stdout has, right after `orq: branch item/002-rounds-and-sha created from main`, `orq: draft: removed <P>.orq/draft-002` then `orq: draft: not started: a draft takes a session slot only when a second one is free for the RED, and <q> (limit 1) has fewer free; the GREEN starts after the RED, as without --draft`, where `<q>` is the queue file's canonical path;
      - there is no `draft.pid`, and `<P>.orq/draft-002` does not exist;
      - the journal's `draft` rows are one start row and one end row with result `failed` and `join` outcome `not_started`, whose reason is that detail;
      - orq exits 1 as above.

### Existing tests

Read from `crates/orq-adapter-item-files/tests/queue_file.rs` and `crates/orq-cli/tests/run_draft.rs`. This item's intent changes them; their names stay (item 007 fact 1):

16. `queue_file.rs` AC 11b, `flags_refuse_unknown_missing_values_controls_and_duplicate_names`:
    - each expected refusal text reads `… the only flags are --pack and --draft, and --ci-cap=, --review-cap= or --notify= with a value`;
    - the refused list gains `"--draft=1"` and `"--Draft"`;
    - one more check: `[run]\nflags = ["--draft", "--pack", "--draft"]\n` gives `run.flags has --draft twice`.
17. `queue_file.rs` AC 16, `first_fault_follows_schema_projects_location_limits_flags_then_entries`: its last expected text reads `run.flags has \`--x\`; the only flags are --pack and --draft, and --ci-cap=, --review-cap= or --notify= with a value`. Nothing else changes.
18. `run_draft.rs` criterion 18, `draft_run_joins_code_keeps_locked_config_and_reports_join_to_fresh_green`. Its last loop changes; everything before it stays:
    - every row's `phase` is `red`, `green` or `draft`;
    - the rows whose `phase` is `draft` are exactly two, attempt 1: a `start` row, before the first `red` row, with `agent` `claude` and `pack` `none`; and an `end` row, after the first `red` `end` row and before the first `green` row, with `result` `ok`, `exit` 0 and `join` = `{"outcome":"laid","laid":1,"conflicts":0,"left_out":2,"reason":null,"readings":<R>}`, where `fs::canonicalize` of `<R>` equals `fs::canonicalize` of `<P>/.git/orq/items/002/draft/readings-1.md`;
    - that file holds `- chose the draft path\n`;
    - `<P>/.git/worktrees/draft-002/orq/session.json` exists and is empty.
19. `run_draft.rs` criterion 19, `draft_with_queue_refuses_before_reading_missing_queue_or_running_any_program`. Its name stays (item 007 fact 1); a comment above it says the name is 049a's and that it now refuses on the missing queue file, not on `--draft`.
    - Its expected stderr becomes the stderr of `orq run --queue=<root>/q.toml <P> 002` (the same command without `--draft`, run first in the same case, where it runs no program and changes nothing), which is item 026's queue file refusal for a missing file. Exit 1, empty stdout and `no_programs` stay.
    - One more check in the same test, on a fresh case `c2` with `prepare(&c2, "closed", false)`: `orq run --queue=<root>/q.toml <P> 002 --draft` (the queue file missing) exits 1 with empty stdout, its stderr is exactly `run_draft.rs` criterion 22's key refusal for `c2`'s project, and `no_programs(&c2)` holds. So the key check runs before the queue checks.

These locked cases must keep passing unchanged:
- every other `orq-core` case: `Phase::Draft` is new, `git_dir_at` and `live_at` are default-bodied, and `with_draft_rows` is opt-in (fact 2, fact 11). Item 049's `draft_join.rs` criterion 4 and `draft_journaled.rs` criterion 10 keep "no session dir" and "no draft row";
- every other `orq-cli` case: `run_draft.rs` criterion 22 (the key refusal) and `run_draft_interrupt.rs` criterion 20 (the draft's session file is now written, which no line of it reads);
- `numbers.rs` and `report.rs`: no journal there has a `draft` row, so no line or key changes;
- `crates/orq-adapter-item-files/tests/item_areas.rs` AC 10, which loads every `docs/items/*.md`, this file among them;
- `crates/orq-arch/tests/blueprint.rs`: no new crate and no new dependency.

Which case is which rule's boundary (red.md's "two cases per rule"):
- 1 is the names and the new row field. 2 is the readers' filter: a `draft` row last, in each of its three shapes, against the same rows without it, and resume's open draft.
- 3 to 5 are `SlottedDraft`: the two-take rule and its releases (3), every way to no draft, including the limit of 1 and the slot errors (4), and the stop (5).
- 6 and 7 are the start: the session dir and its failure (6), the probe's live, dead, unreadable and unknown answers (7).
- 8 to 10 are the rows: the laid join (8), every other end with its result and position (9), and the failed rows (10).
- 11 to 14 are the adapters: the real git dir and its removal (11), the real session file and its probe (12), the row encoding with its refusals and the readings file (13), the queue file and the child's arguments (14).
- 15 is the wiring end to end with slots: two slots, one slot. 16 to 19 are the locked cases this item's intent changes.

## Expected size

15 new test cases (one `#[test]` each) in ten new files, plus 4 locked cases changed in place: 19 of the budget of 22. At RED all 19 fail.

Product lines (non-test code), predicted, per criterion:
- criterion 1: `Phase::Draft`, `JoinOutcome`, `DraftJoin`, `AttemptEnd::with_join`, about 100 lines;
- criterion 2: the two filters and the two `queue.rs` arms, about 15 lines;
- criteria 3 to 5: `SlottedDraft`, about 80 lines;
- criteria 6 and 7: `git_dir_at` and `live_at` in the core, the session dir step and the probe details, about 50 lines;
- criteria 8 to 10: `ReadingsStore`, `FixPorts::with_draft_rows` and its plumbing, the `Rows` methods, `JournalRows`' draft key, the start row and the five end rows with their joins, the three failure lines, about 190 lines;
- criterion 11: `GitCli::git_dir_at`, about 12 lines;
- criterion 12: `DraftCli::live_at`, about 6 lines;
- criterion 13: the `join` encode and parse, and `keep_readings` with its part file, about 95 lines;
- criteria 14, 16 and 17: the queue file's `--draft`, about 5 lines;
- criteria 15, 18 and 19: `main.rs` (the `--queue` refusal removed, `SlottedDraft`, `with_draft_rows`), about 20 lines;
- the doc lines on `PhasePrompt::new` and `SessionRequest::new`, 2 lines;
- docs: about 45 lines (README with the queue example, the trial's preconditions and the two-step revert, `docs/agents/README.md` with the killed-orq paragraph, specs 02, 04 and 05).

Before the split, about 865 lines in all. Item 049a, in the same code, predicted 930 and shipped about 1,200 product lines (`git diff --numstat 5ba2a13 2f44205`: 1.31x overall, 1.44x in `orq-core`). At that overrun this item would have been about 1,130, over the 1,000-line split rule. So it is split before the RED. The report's two criteria, `numbers.rs` and the README's revert-rule comment that reads the `draft trial:` lines move to item 051 (about 220 product lines and 30 doc lines). This item keeps the other 19 cases: about 575 product lines and 45 doc lines, about 620 in all, and about 800 at 1.3x. After the RED nothing moves. The trial's mechanical commit waits until item 051 merges, because revert rule 1 reads its numbers.
