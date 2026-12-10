# Item 053: `orq pending`, the read-only inbox of what waits for a person (0.2 Flow)

Area: pending

`orq pending <file> [--json]` lists what in a queue file waits for a person, and only that. Each entry says why it waits, what the person is expected to do, the command to run when there is one, and the evidence a decision needs: the wrong-test report, and the journal, log, worktree and item file paths. It reads the same facts as `orq status`, through the same gathering, and like it writes no file and never fetches. `--json` prints the same as one versioned document (ADR-004).

This is the first slice of the roadmap's idea "Inbox of what needs Victor". `orq answer` and the notifications are its second slice, called 053b here (section "The second slice, 053b"). They write; this item only reads. The evidence texts (the queue log's last refusal and PR, and the item file's open decisions) are a third slice, item 053c (section "The third slice, 053c"), also read-only.

Status: draft by Claude for the RED, revised after four reviews (contract, testability, interface, failure modes), then after three verifiers: the `ok_end` text and the live merge wait (the second), and a size split to item 053c (the third). Victor delegated the delivery of the 0.2 items autonomously (item 049's Status). So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the item is split before its RED. This item is `orq pending`, read-only. `orq answer` and the notifications are 053b. The reasons: answers that change what the queue starts touch the planner, which item 052 (drafted in parallel) changes; a notification needs a process that is alive when an item starts to wait, which is `orq queue` or `orq run`, both outside this item's area; and both together pass the size rule (Expected size). The evidence texts (the queue log's last refusal and PR, and the item file's open decisions) are item 053c, also read-only. 053c adds `pr`, `refusal` and `decisions` to the JSON under version 1.
- choice 2: `orq pending` is built on `orq status`'s view, unchanged: `gather_queue`, then `status_view`, then a new core function `pending_view` that reads only through a port. It lists every queue entry whose state is `waits_for_person`, in any list, and two project-level waits that only a person clears: a project that cannot be read, and a stale base that holds a fresh item. Nothing in `status.rs`, `queue.rs` or the planner changes.
- choice 3: the entry's reason is `StatusEntry::reason()`'s text, read as a string, never matched on `PersonReason`. A reason this item does not know (one a later item may add) still lists, with the action `read_status` and the command `orq status <file>`.
- choice 4: every entry has an id: `<project>/<item>/<reason>`, plus `/<phase>-<attempt>` when the reason comes from a journal row, and `<project>/<reason>` for a project. 053b's `orq answer` takes these ids. A new journal row gives a new id. A rerun that refuses before it writes a row keeps the id.
- choice 5: each entry has one action word and one `next` text from a fixed table, and a command only where one command is the expected step (Behavior, "Actions").
- choice 6: evidence paths are listed only when they exist as regular files (links followed); the worktree only when `git worktree list` lists it.
- choice 7: moved to item 053c (the queue log's PR and last refusal).
- choice 8: moved to item 053c (the item file's open decisions).
- choice 9: for `ok_end` the command is the rerun, not `shipcraft merge`. The `next` text says to merge the item's PR first (`shipcraft merge <n>`) and then run the command, because a merge by hand ends the item only when a rerun sees it. orq never merges (ADR-009).
- choice 10: a `wrong_test` entry has no command. A rerun does not repair the test again: orq runs one repair per RED, and at the RED commit its restart refuses item 037's R1 until a redo commit is on the branch (fact 9). The `next` text says to judge the report and repair by hand, as AGENTS.md says.
- choice 11: the rerun command starts with the `orq` program's own canonical path, as `orq queue` starts its children (`current_exe`, canonicalized), and with `orq` only when that fails. No `orq` is on PATH on this machine (fact 10).
- choice 12: the text and JSON forms follow item 028's rules: fixed templates, no time, control characters dropped from every outside text in the text form and kept in the JSON, exit 0 with the view, 1 with item 024's refusal, 2 with the usage line.
- choice 13: the Area line is `pending` alone, so this item can run beside items 051 (`report`) and 052 (`card, queue, status, item-files, cli`) under `orq queue`. This departs from item 037's (d) and item 039's choice 10 ("list every area the item changes"): `main.rs` gets two lines, `lib.rs` two. The new code is two new files (`crates/orq-core/src/pending.rs`, `crates/orq-cli/src/pending.rs`).
- choice 14: additive only. No locked case changes. No new crate, no new dependency, no `Cargo.toml`, `Cargo.lock` or blueprint change. `orq status`, `orq queue`, `orq run` and `orq report` do not change. Every new public name starts with `Pending`, `pending_` or `PENDING_`, so no glob re-export of `orq_core` meets it (`ambiguous_glob_reexports` would fail clippy's `-D warnings`).

Open decisions for Victor, raised in the PR (each can be reversed by a later item):
- (a) choice 1: `orq answer` and the notifications wait for 053b. Until then a person clears an entry by acting on the facts (a rerun, a merge, a pull, a fix), and gets no notification from `orq pending`.
- (b), (c) and (g) moved to item 053c with the evidence texts.
- (d) choice 9: the `ok_end` command is the rerun, which after a merge ends the item and removes its worktree, and before one waits for the merge again or can start a paid fix or review (spec-05). The alternative is `shipcraft merge <n>` as the command; it needs the PR's number, which item 053c reads from the queue log, and it would still need the rerun after it.
- (e) choice 13: the Area line leaves out `cli` and `core` although `main.rs` and `lib.rs` each get two lines. Item 052 holds `cli`. If 051 or 052 adds lines at the same place, the second to merge rebases over a two-line conflict.
- (f) choice 10: a `wrong_test` entry offers no command. The alternative is the rerun, which today refuses R1 until a hand repair.
- (h) Limits: the evidence adapter (its `is_file` and `item_file`) stays in `crates/orq-cli/src/pending.rs`, to keep the Area line `pending` alone. The alternative is `orq_adapter_journal::EvidenceFiles`, guarded as `SlotFiles::probe_path` is, which adds the area `journal`. Item 053c's bounded reads meet the same choice.
- (i) Limits: a merge that a live orq run waits for is not listed; Victor learns of it from the --notify MergeWait notice or orq status. The alternative is a merge_wait entry read from the running item's queue log, about 40 lines and one criterion.

The file is `docs/items/item-053-pending-inbox.md`, so the branch is `item/053-pending-inbox`.

Sources:
- AGENTS.md (the Shipcraft block, and the format and lint rules) and `.shipcraft/briefs/red.md`.
- The roadmap (Version 0.2 "Flow", the idea "Inbox of what needs Victor"); spec-04 (the command line, `orq pending [--json]` and `orq answer`), spec-05 (queue and limits, "In progress, done, and waiting for a person", "Running by hand", its last open question), spec-02 (the journal).
- ADR-004 (one command interface, versioned JSON, the board and MCP as thin adapters), ADR-009 (orq never merges).
- Items 019 (the report's JSON rules), 020 (the notify program and its Limits: "A notice with no PR (0.2's inbox, a stuck RED) needs a new constructor"), 024 (the queue file), 028 (`orq status`, its JSON table and its criteria, which this item mirrors), 030 and 036 (the queue's logs and lines), 031 (the stale base), 037 to 039 (the wrong-test report, its row, W1 to W14 and R1), 049 and 050 (the house style, the draft join), 051 and 052 (drafted in parallel).
- Code read at 993f66c (main after item 050 and release 0.25.0):
  - `crates/orq-core/src/status.rs` (`StatusPorts`, `ItemStatus`, `ProjectView`, `base_stale`, `stale_base_text`, `StatusEntry`, `status_entry`, `status_view`, `shown`), `queue.rs` (`PersonReason`, `WaitReason`, `EntryState`, `ended_reason`, `resume_refusal`, the planner's steps 1 to 10), `queue_source.rs` (`QueueSpec::file`, `folder`, `flags`), `queue_loop.rs` (the log path, `ChildRequest::args`, the base gate), `journal.rs` (`Timestamp`, `AttemptEnd::wrong_test`, `wrong_test_report`, `JournalRow`), `repair.rs` (`WrongTestStore::keep_report`), `pr.rs` (the merge wait's lines), `pr/journaled/resumable/repairs.rs` (`guard`), `stale_base.rs` (`BaseState`, `commits`), `lib.rs` (`Notice`, `NoticeKind`, `Notifier`, `Refusal`, `Refusal::verbatim`, `ItemSpec::path`);
  - `crates/orq-cli/src/main.rs` (`main`, `status`, `gather_queue`, `gather_projects`, `status_json`, `read_pr`, `finish`, the queue's `current_exe`);
  - `crates/orq-adapter-journal/src/lib.rs` (`row_json`), `crates/orq-adapter-shipcraft/src/lib.rs` (`refusal`), `crates/orq-adapter-git/src/lib.rs` (`VcsDirs for GitCli`, its verbatim refusal), `crates/orq-adapter-notify/src/lib.rs` (`CommandNotifier`), `crates/orq-adapter-item-files/src/queue_file.rs` (project names).
- Tests read at 993f66c: `orq-cli`'s `status.rs` (its `Fixture`, its fix start row), `status_stale_base.rs` (its bare origin, `clone_at`, `fetch`, `LC_ALL`), `queue.rs`, `run_queue.rs`, `run_dry_run.rs` and `fixtures/refusal.txt`, `run_merge_wait.rs` (the top usage line); `orq-adapter-notify`'s `notify_command.rs`; `orq-adapter-item-files`' `item_areas.rs`.

## Discovery card

- Problem:
  - When the queue stops for a person, `orq status` says which entry waits and the reason word (`refused`, `wrong_test`, `ok_end`, …). It does not say what the person should do, and it shows none of the evidence: the refusal is in a log, the wrong-test report in the item folder, the PR in a log line, the open decisions in the item file. A person reads five places to decide one thing.
  - A stale base or a project that cannot be read also needs a person, and shows only as a `waits:` line among many.
  - spec-05's last open question: after a reboot during the merge wait, the item waits for a person with nothing that says it is a merge that waits.
- Success signal, with real git and the real binary, as item 028's criteria run:
  - `orq pending <q>` on a queue with a refused item prints one entry with the id `p1/901/refused/red-1`, the rerun command, and the item file, journal and log paths; and `pending: 1 waiting for a person; orq status <q> shows the rest`.
  - A stale base that holds a fresh item shows one `p1/stale_base` entry with `git -C <p1> pull --ff-only origin main`.
  - Two runs give byte-equal output, and nothing under the case root changes.
- Out of this item:
  - `orq answer`, the answers' store, and what the queue does with an answer (053b);
  - notifications (053b);
  - the evidence texts: the queue log's last refusal and PR, and the item file's open decisions (053c);
  - open decisions of items that do not wait, and decisions listed only in a PR body;
  - a child refused before its first journal row (053c, its open decision (g));
  - a merge that a live orq run waits for (the item is running in orq status; item 020's --notify already sends its MergeWait notice); open decision (i);
  - a journal row for a cap stop (item 020's Limits; the refusal in the queue log shows the cap);
  - the board and the MCP server (ADR-004: thin adapters over this JSON later).
- Process:
  - This item runs under `orq queue` in POC-054's draft trial, with `Area: pending`.
  - The RED writes two new test files:
    - `crates/orq-core/tests/pending_parts.rs` (criterion 1);
    - `crates/orq-cli/tests/pending.rs` (criteria 2 to 14).
  - Stubs (Frozen interface; an unused argument takes a leading `_`), in a new module `crates/orq-core/src/pending.rs`, with `mod pending;` and `pub use pending::*;` right after `pub use lock_areas::*;` in `lib.rs`:
    - the constants, the trait `PendingEvidence`, and the structs with their getters as written;
    - `pending_shell_quote` returns its argument unchanged; `PendingCommand::text` returns an empty string;
    - `impl Display for PendingView` writes nothing; `pending_view` returns a view of `spec.file()` with no entry.
    - No stub in `orq-cli`: `orq pending` prints today's top usage line and exits 2 until the GREEN.
  - At RED, criteria 1 to 14 fail. No criterion is a control. When the RED splits a criterion into two cases (Expected size names which may split), each case keeps at least one assert that fails against the stubs, so no split case passes at RED. If any criterion passes, or any other case fails, the RED stops and reports it before `shipcraft red`.
  - The RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`, then `shipcraft red`. It commits the tests, the stubs and the lock in one commit, `test: RED for item 053`.
  - The GREEN changes `crates/orq-core/src/pending.rs`, adds `crates/orq-cli/src/pending.rs`, adds two lines to `crates/orq-cli/src/main.rs` (`mod pending;` and the `Some("pending")` arm), and edits the docs (Behavior, "Docs"). One commit.
  - Under `--draft`, the joined GREEN starts with `crates/orq-core/src/pending.rs` in an add/add conflict: the RED's stub against the draft's code (fact 11). It resolves that conflict first, keeping every Frozen-interface signature of the stub, before any other step. A wrong-test report needs the conflict resolved first (item 049, Limits). The two `lib.rs` lines are the same on both sides and apply cleanly only if the draft puts them exactly after `pub use lock_areas::*;`.

## Measured for this item

Checked on 2026-12-09 on macOS 27.2.1 with git 2.54.0 (Apple Git-157), rustc 1.99.1 and Shipcraft 2.98.0, at 993f66c. No codex or claude ran. Every scratch folder and the target folder were in the session's scratch folder and were deleted afterwards.

1. The repository. `main` is at 993f66c: item 050 (cf1a4bb) and release 0.25.0. Item 051 (the draft trial's numbers, `Area: report`) and item 052 (the discovery card gate, `Area: card, queue, status, item-files, cli`) are drafted in parallel. Item 051 may add a `mod` line to `crates/orq-core/src/lib.rs`, edits `item_json` and `attempt_json` in `main.rs`, and edits spec-04's two `orq report` lines, next to the `orq pending` line.
2. `orq status` on a throwaway project `p1` with five items: rows `refused` (red, 901), `failed` (red, 902), `wrong_test` (green, 903, with a worktree and a kept report), `ok` red then `ok` green (904, with a worktree), and a branch `item/905-w` with no worktree and no row; Now 901 to 903, Next 904, Later 905; one queue log for 901. It ran in 0.37 s and printed, besides the header and the last line:
   - `now p1 901: waits for a person: red ended refused; areas a901; last red 1 refused`
   - `now p1 903: waits for a person: green ended wrong_test; areas a903; last green 1 wrong_test`
   - `next p1 904: waits for a person: green ended ok; areas a904; last green 1 ok`
   - `later p1 905: waits for a person: branch item/905-w exists and has no worktree; areas a905`
   With a second project `p2` that is a plain folder, Now `p1 902`, Next `p1 901` and Later `p2 951`, the view still printed `now p1 902: waits for a person: …` and `next p1 901: waits for a person: …`, and `later p2 951: waits: project p2 cannot be read`: the person reasons come before the fail-closed limit. A queue file with `[run] flags = ["--notify=/tmp/it's", "--pack", "--ci-cap=3"]` was accepted.
   So entries in Next and Later wait for a person too (the planner's steps 4 to 8 come before step 9, "not in Now"). Its JSON gave each entry `state` `waits_for_person`, `reason` (`refused`, `failed`, `wrong_test`, `ok_end`, `branch_exists`) and `phase` (`null` for `branch_exists`). The JSON's `last_row` has no wrong-test key, the PR, the log or the journal path. The view showed nothing of the queue log.
3. The stale base, measured the same way: a bare `origin.git`, `p1` pushed to it, a clone that pushed one more commit, then a fetch in `p1`, and Now `p1 901` (a fresh item). `orq status` printed `project p1 <p1>: work in progress 0 of 2; stale base: main is 1 commit behind the last fetched origin/main` and `now p1 901: waits: stale base, main is 1 commit behind the last fetched origin/main; run git -C <p1> pull --ff-only; areas *`. With `p1 901` in Later instead, its JSON entry was `state` `waits`, `reason` `not_in_now`, `text` `waits: not in Now`: a Later item never waits for the base. The failure-mode review ran this setup with `HOME` and `XDG_CONFIG_HOME` empty: git 2.54 made the bare HEAD `main` and found an identity by itself, which an older git on CI may not do; `status_stale_base.rs` sets both by hand (criterion 10 copies it). In that setup `git -C p1 pull --ff-only` printed "There is no tracking information for the current branch": `main` has no upstream after a push without `-u`.
   `stale_base_text` (status.rs) gives the reason `stale_base` also when the base cannot be read, with the text `waits: stale base, it cannot be read: <error>` (`ProjectView::base_stale` is true for `base_error` too). A pull does not clear that.
4. Today's binary: `orq pending x` and `orq answer a b` each print `orq: usage: orq run <project> <item> [--dry-run] | orq --version` and exit 2. A grep of `crates/*/tests` finds no locked case that runs `orq pending` or `orq answer` (the hits for `pending` are a GitHub fixture's file name and a CI status word in `run_pr.rs`).
5. The item files. 21 of the 50 files in `docs/items` have a line that starts with `Open decisions for Victor` (items 027 to 050). Under it, 107 lines start with `- (` and a one-letter label, `(a)` to `(i)`; labels are not always in order (item 049: `(a) (b) (c) (e) (f) (d)`; item 050 starts at `(b)`). Item 032 has six continuation lines that start with three spaces and `- `. Every section ends at an empty line. The longest decision line has 952 characters. The largest item file is item 049's, 122,927 bytes.
6. A real `orq run` log (item 050's run, kept in the session's scratch folder) holds `orq: pr #80 https://github.com/<owner>/<repo>/pull/80 at <sha>`, then `orq: waiting for your merge of PR #80 (shipcraft merge 80, or the button on <url>); orq never merges`, and ends with the refusal's three lines (`orq refused: gh pr view failed 5 times in a row while orq waited`, `Why: …`, `Next: PR #80 stays open at <url>; merge it yourself with shipcraft merge 80 once you checked it; …`) and `orq exit 1`. `read_pr` in `main.rs` parses that `orq: pr #` line: the number is `u64::from_str` of the text up to the first space, the URL the text up to the last ` at `. A journal row has no PR key (`row_json`). No `*.toml.orq` folder exists under the home folder (depth 4), so no real queue log was read; the log form is spec-04's.
7. The refusals in a log. `orq run` passes a tool's refusal through unchanged: the Shipcraft adapter builds it from the `shipcraft refused: ` line with `Refusal::verbatim` (orq-adapter-shipcraft `refusal`), the Git adapter does the same, and `main` prints it with `eprintln!("{refusal}")`. `Refusal::verbatim` takes a first line `<by> refused: <what>` whose `<by>` is not empty and holds no white space, a later `Why: ` line and a `Next: ` line after that, and keeps every line between. `run_dry_run.rs` pins that orq run's stderr equals `fixtures/refusal.txt`, three lines that start with `shipcraft refused: the build failed`. So the most common RED stop reaches the queue log as `shipcraft refused: …`, not `orq refused: …`.
8. The code (read):
   - `StatusEntry` has public `entry`, `list`, `word`, `reason`, `phase` and `text`. `ProjectView` has public `name`, `path`, `problem`, `items`, `base_state`, `base_error`. `ItemStatus` has public `id`, `worktree`, `branches`, `rows`, `item_file_error`. `ProjectView`'s main branch has no getter. `shown` (control characters but tab dropped) is private to `status.rs` and calls `crate::resume::clean`. `status_entry` already matches `PersonReason` with every variant.
   - The queue's log of an item is `<file>.orq/logs/<project>-<id>.log` (`queue_loop.rs`), and each run in it starts with `orq queue: starting ` (spec-04).
   - A wrong-test end row carries `wrong_test: {test, report}` (item 037), read back as `AttemptEnd::wrong_test` and `wrong_test_report`. The kept report is `<common_dir>/orq/items/<item>/wrong-test/green-<attempt>.json` (`WrongTestStore::keep_report`). Only a GREEN reports a wrong test.
   - `QueueSpec` has public `file`, `folder` and `flags`. Project names are 1 to 40 of `a-z`, `0-9` and `-`; item ids of `a-z`, `0-9` and `_`. So `/` cannot occur in either, and choice 4's ids cannot collide.
   - `Notice` needs a PR number, URL and head (item 020's Limits), so a notice for a wait with no PR needs a new constructor (053b).
   - `GitCli`'s `common_dir` runs `git rev-parse --path-format=absolute --git-common-dir`, through PATH and with no `-C`.
   - `ItemSpec::path()` is public and gives the item file's path relative to the project; `ItemFiles::load` sets it (`with_path`).
   - A refused queue file is `QueueRefused`, whose `refusal()` gives the three lines.
   - `JournalRow`'s start and end both have `at()`, a `Timestamp` with `unix_millis()`.
   - The queue's base gate (`queue_loop.rs`) holds every fresh item of a project whose `git fetch` fails while origin/main was never fetched, and says so only on the queue's own output; `orq status` shows those items as `can start (fresh)`.
9. A wrong test at the last row. orq's own repair writes a repair RED start right after a GREEN's `wrong_test` row, so a `wrong_test` row is the last row only after item 037's W1, W2, W3 or W14, whose Next lines say to repair by hand. A restart does not run the repair again: with HEAD at the RED commit, or with the lock closed, it refuses R1 (`repairs.rs` `guard`; item 039 choice 2 resumes only when a repair RED start follows the row). After W1 (the GREEN committed) the guard lets the restart go on without a repair.
10. `which -a orq` finds nothing on this machine. `orq queue` starts its children through `std::env::current_exe()` canonicalized (`main.rs`), which is why its log reads `orq queue: starting /…/orq run …`. `main.rs` already prints a bare `orq run <project> <item> --worktree` in one progress line.
11. The draft join (measured by the contract review in a scratch repository): a RED commit that adds `src/pending.rs` and two `lib.rs` lines, and a detached draft that adds its own `src/pending.rs` and the same two lines, give `git apply --3way` exit 1 with `AA src/pending.rs`, while `lib.rs` applies cleanly. `lay_over` returns that as a conflict.
12. The stubs, compiled. In a scratch clone at 993f66c, the stubs of Process, with this file's names, built. After `cargo fmt --all` (no change), `cargo clippy --workspace --all-targets --locked -- -D warnings` printed no warning. `cargo nextest run --workspace --profile shipcraft --locked` ran 900 cases: 900 passed, 0 failed. So no locked case meets an ambiguous name with `use orq_core::*`. After the split to item 053c, the stubs of this file's Frozen interface were built again in a scratch clone at 2613fec (main after item 051 and release 0.26.0; `pub use lock_areas::*;` is still in `lib.rs`), with a name-check test that uses every new name with `use orq_core::*`: `cargo fmt --all -- --check` printed nothing, `cargo clippy --workspace --all-targets --locked -- -D warnings` exited 0, and `cargo test -p orq-adapter-item-files --test item_areas` with this file in `docs/items` passed 11 of 11.

## Choices

1. Why split (choice 1).
   - Answers that matter change what the queue starts: `retry` after a refusal lets the planner start an item it holds today. That is `queue.rs`'s steps 4 to 8, which item 052 changes too, and the locked plan cases pin them.
   - The process alive when an item starts to wait is the child `orq run` (it prints the refusal) or `orq queue` (it plans after the child ends). Both are outside a read-only command, and `orq pending --notify` would need a store of what was notified: a write in a read-only command.
   - Size: this item is about 680 product lines, about 950 with the overruns item 049a showed in this code (1.44x in `orq-core`, 1.3x elsewhere); answers and notifications add about 600 more (Expected size). Before the third verifier this item also held the evidence texts and was predicted at 745 lines; the verifier measured `orq status`'s analogues in `status.rs` and counted about 940, so about 1,220 at 1.3x, and the evidence texts moved to item 053c.
2. Why build on `status_view` (choice 2).
   - The task asks for the same facts `orq status` uses. Gathering them again would let the two views disagree.
   - `orq status` already reads without writing, takes no lock a run waits for, and never fetches (item 028). `orq pending` adds only file checks through one port.
3. Why the reason as a string (choice 3). `status_entry` already matches `PersonReason` with every variant, so a new variant changes `status.rs` anyway. Read as `orq status`'s string, a reason this item does not list falls back to `read_status`, and `pending.rs` needs no change when `status.rs` gains one.
4. Why ids (choice 4). 053b's `orq answer` needs to name one wait. Phase and attempt make the id change when the item writes a new row. A rerun that refuses before writing a row (item 013's resume refusals, the repair guard, a merge wait that refuses again) keeps the id, so 053b keys an answer to the id and to the last row's `at`.
5. Why one command at most (choice 5). The person should get the one step that clears the wait. Where the step is a judgment (delete a branch only once it is merged, finish work in the project checkout, judge a test), the entry gives the facts and no command.
6. Why only regular files (choice 6). A path is listed only when the person can open it as a file. Links are followed because `orq status` reads the journal and item file through them too. `is_file` reads metadata only and opens nothing.
7. (choice 7) Moved to item 053c.
8. (choice 8) Moved to item 053c.
9. Why the rerun for `ok_end` (choice 9). `ok_end` also covers a cap stop and the merge-wait limit (item 020: the cap writes no row). `shipcraft merge` on a PR whose CI failed is wrong; the rerun refuses again with the reason. The `next` text gives the merge command for the case it fits, and the rerun after it. A merge by hand does not end the item: its worktree stays, so the item stays ok_end and in progress until a rerun sees the merge and removes the worktree (run_resume_merged.rs).
10. Why no command for `wrong_test` (choice 10). A rerun never runs the repair again, and at the RED commit it refuses R1 until a redo commit is on the branch (fact 9). The step is a judgment and a hand repair, not a command.
11. Why the program's own path (choice 11). A pasted `orq run …` fails with "command not found" here, and an older `orq` on PATH (v0.4.0 holds only items up to 024) would reject `--worktree`, `--queue=` or `--draft` (fact 10).

## Behavior

### Ports and pure parts (`orq-core`, `pending.rs`)

- `PendingEvidence` is a read-only port. Its implementation never creates, writes or locks a file; `is_file` reads metadata only.
- `pending_shell_quote(arg)`: an argument that is not empty and has only the bytes `A-Z`, `a-z`, `0-9` and `_ - . / = : , + @ %` is returned as it is. Any other is wrapped in `'`, each `'` in it written `'\''`. The empty argument is `''`.
- `PendingCommand::text()`: each argument through `pending_shell_quote`, joined by single spaces.

### `pending_view` (`orq-core`)

`pending_view(spec, view, evidence, program)`. `Q` = `spec.file()`, `F` = `spec.folder()`. Reads go only through `evidence`.

1. Item entries. For each `StatusEntry` `e` of `view.entries()`, in order, whose `word()` is `waits_for_person`:
   - `project` = `e.entry().project()`, `item` = `e.entry().item()`, `list` = `e.list()`, `reason` = `e.reason()` (or `unknown` when `None`), `phase` = `e.phase()`. `PV` = the `ProjectView` of that name, `P` = `PV.path()`, `IS` = the `ItemStatus` of `item` in `PV.items()`, `last` = `IS.rows()`'s last row (a start or an end), if any.
   - `attempt`: `last`'s attempt when `reason` is `refused`, `failed`, `wrong_test`, `ok_end` or `two_interrupts`; else `None`.
   - `id` = `<project>/<item>/<reason>`, plus `/<phase name>-<attempt>` when both are known.
   - `why` = `e.text()`.
   - `journal` = `<evidence.common_dir(P)>/orq/journal.jsonl` when `common_dir` is `Ok` and that path `is_file`.
   - `log` = `F/logs/<project>-<item>.log` when it `is_file`.
   - `item_file` = `evidence.item_file(P, item)` when it `is_file`.
   - `worktree` = `IS.worktree()`; `branches` = `IS.branches()`.
   - When `reason` is `wrong_test` and `last` is an end with `wrong_test()`: `wrong_test` = that test, and `wrong_test_report` = its report path when it `is_file`.
   - `action`, `next` and `command` from the table below.
2. Project entries, after every item entry, for each `ProjectView` of `view.projects()`, in order:
   - When `problem()` is `Some(p)`: id `<project>/project_unread`, reason `project_unread`, why `cannot be read: <p>`, action `fix_project`.
   - Else, when some entry of `view.entries()` of that project has the reason `stale_base`: id `<project>/stale_base`, reason `stale_base`, why = the first such entry's `text()`. Action `pull` when `PV.base_state()` is `Some(BaseState::Behind(_))`, else `fix_base` (the base cannot be read).
   - A project entry has no item, list, phase, attempt, evidence path, branch or test.

### Actions

`<cmd>` = `[program, "run", P, item, "--worktree", "--queue=" + Q] + spec.flags()`, as arguments, with `program` as `program.display()`. `<t>` and `<b>` are the test and the item's branches joined by `, `; the `ok_end` text prints `<n>` as it is. `REPAIR` = `if it is, repair it by hand as AGENTS.md says (a new RED session runs shipcraft red --redo on the item's branch); if not, finish the GREEN by hand, or fix the item file and start over on a new branch; orq run does not run this repair again, so no command is given`.

| reason | action | command | next |
|---|---|---|---|
| `refused`, `failed`, `two_interrupts`, `no_rows` | `rerun` | `<cmd>` | `read the evidence below; once the cause is fixed, run the command, which resumes the item or refuses again` |
| `wrong_test`, with a test | `judge_test` | none | `decide whether test <t> is wrong; the report says why the GREEN thinks so; ` + `REPAIR` |
| `wrong_test`, no test | `judge_test` | none | `decide whether the reported test is wrong; the log says why the GREEN thinks so; ` + `REPAIR` |
| `ok_end` | `pr_stage` | `<cmd>` | `the PR stage stopped; merge the item's PR yourself once its checks pass (shipcraft merge <n>, where <n> is the PR's number; orq never merges), then run the command, which sees the merge, ends the item and removes its worktree; run it before the merge and it waits for the merge again, starts a paid fix or review, or refuses again` |
| `branch_exists` | `clean_branch` | none | `delete branch <b> once its work is merged, or start the item by hand; orq queue never starts an item whose branch has no worktree` |
| `old_layout` | `switch_back` | none | `finish the work of branch <b> in the project checkout, then switch it back to main; the item holds the whole project until then` |
| `stale_base` (project), behind | `pull` | `["git", "-C", P, "pull", "--ff-only", "origin", "main"]` | `fresh items of <project> wait for this pull; run the command` |
| `stale_base` (project), unread base | `fix_base` | none | `fix what the line above says; fresh items of <project> wait until its base can be read` |
| `project_unread` (project) | `fix_project` | none | `fix what the line above says; while a project of the file cannot be read, nothing fresh starts in any project of the file` |
| any other | `read_status` | `[program, "status", Q]` | `orq pending does not know this reason; orq status shows it` |

### The text

`Display for PendingView`, one line each, every outside text (paths, ids, why, test, branches, command text) with control characters but tab dropped, as `orq status` does:

```
orq pending of <Q>
<id>: <why>
  next: <next>
  run: <command text>                      only with a command
  test: <t>                                only with a test
  branches: <b>                            only with a branch
  item file: <path>                        each path only when listed
  journal: <path>
  log: <path>
  worktree: <path>
  wrong-test report: <path>
pending: <count> waiting for a person; orq status <Q> shows the rest
```

The block repeats per entry, in the view's order. With no entry, the first and last lines only. When an argument of the command holds a control character, the `run:` line is `  run: left out, an argument holds a control character; see command.argv in --json`, so a dropped character never prints a different command. The JSON keeps `argv` and `text` as they are.

### The command line (`orq-cli`)

- `orq pending <file> [--json]`, parsed as `orq status` parses its arguments: `--json` may repeat; any other argument that starts with `-`, no file, or two files is a usage error: stderr `orq: usage: orq pending <file> [--json]`, empty stdout, exit 2.
- `QueueFile::new().read(Path::new(<file>))`. `Err(refused)`: `refused.refusal()` on stderr, nothing on stdout, exit 1, with or without `--json`.
- `gather_queue(&spec, &[])` and `status_view(&spec, &projects, &sessions, &runners)`, as `orq status` runs them; then `pending_view(&spec, &view, &<the evidence adapter>, &<program>)`, where `<program>` is `std::env::current_exe()` canonicalized, or `orq` when that fails.
- The evidence adapter, a private struct in `crates/orq-cli/src/pending.rs`: `common_dir` is `VcsDirs::common_dir` of `GitCli::new(project)`; `item_file` is `ItemFiles::new(project).load(item)`'s `path()` joined to `project`, `None` on any error; `is_file` is `std::fs::metadata(path)` (links followed) is a regular file.
- Without `--json`: the view's text and a newline on stdout. With `--json`: `serde_json::to_string_pretty` of the document below and a newline. Exit 0. A closed stdout is ignored.
- Nothing else is read or run: no session, no signal handler, no `gh`, no `git fetch`, no folder creation. `orq pending` runs with `ORQ_SESSION` set too; it only reads.
- `main` gains `Some("pending") => pending::pending(&args[1..])`. The top usage line does not change.

### The JSON document, version 1

Every object has at least these keys, with these types; a reader ignores keys it does not know. A later item adds keys under version 1 and bumps the version only for a change that breaks a reader (item 019). `str?` is a string or `null`, `int?` an integer or `null`.

| object | key: type |
|---|---|
| document | `schema`: `"orq-pending"`; `version`: `1`; `file`: str; `count`: int; `entries`: [entry] |
| entry | `id`: str; `project`: str; `item`: str?; `list`: str?; `reason`: str; `phase`: str?; `attempt`: int?; `why`: str; `action`: str; `next`: str; `command`: command or null; `wrong_test`: str?; `branches`: [str]; `evidence`: evidence |
| command | `argv`: [str]; `text`: str |
| evidence | `item_file`: str?; `journal`: str?; `log`: str?; `worktree`: str?; `wrong_test_report`: str? |

- 053c adds `pr`, `refusal` and `decisions` under version 1.
- `action` is one of `rerun`, `judge_test`, `pr_stage`, `clean_branch`, `switch_back`, `pull`, `fix_base`, `fix_project`, `read_status`. A later version 1 may add one; a reader treats an action it does not know as `read_status`.
- `reason` is `orq status`'s person reason, or `stale_base` or `project_unread`.
- `id` is `<project>/<item>/<reason>[/<phase>-<attempt>]` or `<project>/<reason>`. A later version 1 never changes the form of an existing id.
- Paths are `display()` texts. `count` is the number of entries. Outside texts keep their control characters (serde_json escapes them).

### Docs (mechanical, in the GREEN commit)

- spec-04: ``- `orq pending [--json]`: what needs a person, with the evidence.`` becomes ``- `orq pending <file> [--json]`: every entry of the queue file that waits for a person, and each project whose stale base or unread state holds the queue, with an id, the reason, the expected action and command, and the evidence (the wrong-test report, the journal, log, worktree and item file paths); read-only, as `orq status` (item 053).`` The `orq answer` line stays.
- The roadmap's inbox idea: ``- Open: `orq pending` and `orq answer` `` becomes ``- Shipped: `orq pending <file> [--json]` (item 053)`` and ``- Open: `orq answer` and the notifications (053b); the queue log's refusal and PR and the item file's open decisions in `orq pending` (053c)``.
- spec-05's last open question gains: `Item 053: orq pending lists such an item as pr_stage; a resume of the merge wait without a person waits for 053b's answers.`

### The second slice, 053b (not in this item)

Written down so the split loses nothing. 053b is drafted after this item and item 052 merge.
- `orq answer <file> <id> <choice>`. The task's `orq answer <id> <choice>` gains `<file>`, because the ids do not name the queue file and every queue command takes it first.
- What can be answered: an entry whose action is `rerun` or `pr_stage`, with `retry` (the queue may start the item once more) or `hold` (`orq pending` shows it under a held count until a new row changes its id), and a `judge_test` entry with `hold`. Entries cleared by facts (`clean_branch`, `switch_back`, `pull`, `fix_base`, `fix_project`) take no answer. Open decisions become entries of their own, `<project>/<item>/decision/<label>`, with `keep` or `reverse`; an answered decision leaves the list, and `reverse` shows `write the item that reverses it`.
- An answer is keyed to the id and to the last row's `at`: a rerun that refuses before it writes a row keeps the id (choice 4), and an answer must not apply to that later stop.
- Where: one append-only line per answer in `<file>.orq/answers.jsonl` (`v`, `id`, `at_row`, `choice`, `at`), under an exclusive lock. Refused when `ORQ_SESSION` is set: a session never answers for Victor (ADR-004, ADR-009).
- What orq does: the planner treats a `retry` answer newer than the item's last journal row as one start, under the usual limits and areas; `orq status` names it.
- Notifications: `orq queue` runs the queue file's `--notify=<program>` with the event `pending` once per new pending id it sees after a plan (in memory, per queue process). 053b defines a new notice form with the event and the id only, through a new `Notice` constructor without a PR (item 020's Limits), not placeholder values in item 020's PR positions. A notify program that cannot start or exits non-zero gives one queue line, `orq queue: notify of <id> failed: <why>`; the queue goes on and does not retry that id in this process.
- About 600 product lines, so about 780 with the overrun, and about 16 cases.

### The third slice, 053c (not in this item)

Outline only; its text, moved word for word from this file before the split, is kept in `~/projects/shipcraft-orchestrator-notes/item-053c-seed.md`. 053c is written fully as its own item after this item merges. It only reads, so it needs neither item 052 nor 053b.
- The queue log's last run: its PR (`orq: pr #` lines, parsed as `read_pr` parses them) and its last refusal (`Refusal::verbatim`'s form), shown only when the log is not older than the item's last journal row, read from the log's end under a byte limit (old choice 7, open decisions (c) and (g)).
- The item file's open decisions, from the first `Open decisions for Victor` line, on waiting entries only, read from its start under a byte limit (old choice 8, open decision (b)).
- The `ok_end` entry with a PR the log names: `pr: #<n> <url>` and a `next` text that names `shipcraft merge <n>`.
- Nothing that is not a regular file is opened, so a FIFO cannot make `orq pending` wait (old choice 6's second half).
- The port gains `modified`, `head_text` and `tail_text`; the core gains `pending_open_decisions` and `pending_log_facts`; the text gains `pr:`, `refused:` and `decisions:` lines; the JSON gains `pr`, `refusal` and `decisions` under version 1.
- About 250 product lines, 5 criteria (this file's old criteria 1, 2, 14, 18 and 19, with the `pr:`, `refused:` and `decisions:` parts of old criteria 7, 10, 16 and 17).

## Limits and open points for later items (not tested here)

- Live check: one, tiny, read-only, by the orchestrating session after the merge: `orq pending <a queue file listing this checkout>` and `--json`, with no run going and after a queue run that left an item waiting. It reads only. The cases already run the real binary on real git and real files.
- An `orq answer` and a notification do not exist yet (053b). A person clears an entry by acting on the facts.
- A child refused before its first journal row is not listed: `orq status` shows it as `can start (fresh)`, and only its queue log says why (053c, its open decision (g)).
- A live merge wait is not listed: its item is running (item lock held), not waiting for a person. Its queue log's last run names it (orq: waiting for your merge of PR #<n>, with no orq queue: pid … ended line after it), and item 020's --notify sends a MergeWait notice when it starts. Listing it as an entry (reason merge_wait, action merge, no command, next naming shipcraft merge <n>) is a later item of about 40 lines and one criterion; it did not fit this item under the size rule.
- The evidence texts (the queue log's last refusal and PR, the item file's open decisions) are not shown until item 053c; the entry lists the `log:` and `item file:` paths, and the person reads them.
- A queue whose `git fetch` of a project's base fails (missing credentials, no network) while origin/main was never fetched holds that project's fresh items in `orq queue` only (fact 8). `orq status` shows them as `can start (fresh)` and the base as not checked, so `orq pending` does not list them. The queue's own line says why. Listing it needs the queue to record the failure in a file; a later item.
- Waits that need a person but are not `waits_for_person`, such as item 052's card gate (`waits`, reason `card`), are not listed.
- An item in progress that is not in the queue file has no entry, as in `orq status`.
- A run started by hand has no queue log, so its entry has no `log:` path.
- The item file path is the project checkout's copy, as `orq status` reads it. An item file that `ItemFiles` cannot load (a bad `Area:` line) gives no item file path; `orq status` shows its error.
- `ok_end` cannot tell a cap stop, the merge-wait limit and a reboot apart from the journal. The queue log's refusal lines tell them apart for a queue run; the person reads them at the `log:` path until 053c shows them. A journal row for a cap stop stays open (item 020's Limits).
- An unknown reason (choice 3) cannot be tested before item 052 or another item adds one; the PR review checks the fallback.
- `fix_base` (a base that cannot be read) is not tested: no case cheaply makes the base read fail. The PR review checks it.
- The `why` of a `stale_base` entry repeats `orq status`'s text, which names `pull --ff-only`; the `run:` line names the remote and branch, so it works without an upstream. It needs the network and credentials, as any pull does.
- The `run:` line left out for a control character is not tested: the queue file refuses control characters in flags, and a project path with one is not built by any case.
- The view is a snapshot of several reads, as `orq status`'s is. A run that ends while `orq pending` reads may show in one fact and not in another.
- Under `--draft`, the joined GREEN starts with `crates/orq-core/src/pending.rs` in an add/add conflict (fact 11, Process). Until it is resolved, a wrong-test report cannot be set aside (item 049, Limits).
- The file checks live in the entry crate's evidence adapter, behind the core port, although the blueprint calls the entry layer thin translations. Moving them to an adapter crate is mechanical and changes no case (open decision (h)).
- Shared files: `crates/orq-core/src/lib.rs` (items 051 and 052 may add `mod` lines), `crates/orq-cli/src/main.rs` (item 051 edits `item_json` and `attempt_json`), spec-04 (item 051 edits its two `orq report` lines, next to the `orq pending` line), spec-05 and the roadmap (choice 13, open decision (e)). If item 051 merged before this item's worktree is made (it did, 5747a92), the worktree starts from that `main` and its spec-04 edit is checked there. A two-line conflict with item 052 is expected and mechanical.

## Frozen interface

New in `crates/orq-core/src/pending.rs`, re-exported from `orq_core` (`mod pending; pub use pending::*;` right after `pub use lock_areas::*;`). Bodies are the GREEN's; the stubs are in Process.

```rust
pub const PENDING_SCHEMA: &str = "orq-pending";
pub const PENDING_VERSION: u32 = 1;

/// Port: the read-only file facts `orq pending` lists as evidence (item 053).
pub trait PendingEvidence {
    /// The absolute common dir of the project checkout at `project`.
    fn common_dir(&self, project: &Path) -> Result<PathBuf, ToolError>;
    /// The absolute path of the item's one item file, `None` when it cannot be loaded.
    fn item_file(&self, project: &Path, item: &str) -> Option<PathBuf>;
    /// Whether `path` is a regular file, symbolic links followed.
    fn is_file(&self, path: &Path) -> bool;
}

pub fn pending_shell_quote(arg: &str) -> String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingCommand { /* private */ }
impl PendingCommand {
    pub fn new(argv: &[&str]) -> PendingCommand;
    pub fn argv(&self) -> &[String];
    pub fn text(&self) -> String;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingEntry { /* private */ }
impl PendingEntry {
    pub fn id(&self) -> &str;
    pub fn project(&self) -> &str;
    pub fn item(&self) -> Option<&str>;
    pub fn list(&self) -> Option<&'static str>;
    pub fn reason(&self) -> &str;
    pub fn phase(&self) -> Option<Phase>;
    pub fn attempt(&self) -> Option<u32>;
    pub fn why(&self) -> &str;
    pub fn action(&self) -> &'static str;
    pub fn next(&self) -> &str;
    pub fn command(&self) -> Option<&PendingCommand>;
    pub fn wrong_test(&self) -> Option<&str>;
    pub fn branches(&self) -> &[String];
    pub fn item_file(&self) -> Option<&Path>;
    pub fn journal(&self) -> Option<&Path>;
    pub fn log(&self) -> Option<&Path>;
    pub fn worktree(&self) -> Option<&Path>;
    pub fn wrong_test_report(&self) -> Option<&Path>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingView { /* private */ }
impl PendingView {
    pub fn file(&self) -> &Path;
    pub fn entries(&self) -> &[PendingEntry];
}
impl std::fmt::Display for PendingView { /* The text */ }

pub fn pending_view(
    spec: &QueueSpec,
    view: &StatusView,
    evidence: &dyn PendingEvidence,
    program: &Path,
) -> PendingView;
```

`ToolError`, `Phase`, `QueueSpec` and `StatusView` are today's `orq_core` types.

The `orq` binary: `orq pending <file> [--json]`, usage line `orq: usage: orq pending <file> [--json]`, exit codes 0, 1 and 2 as in Behavior.

Unchanged and called by the tests, verbatim at 993f66c: `QueueFile::new`, `QueueFile::read`, `QueueRefused::refusal`, `QueueSpec::file`, `QueueSpec::folder`, `Phase`; the `orq` binary's `status <file> [--json]`; `fixtures/run_support.rs`'s `Case` (`new`, `root`, `project`, `init_at`, `write_at`, `git_ok`, `clean_command`, `child_path`, `git_program`).

## Acceptance criteria (countable)

### Pure parts (`crates/orq-core/tests/pending_parts.rs`)

1. `pending_shell_quote` and `PendingCommand::text`. `pending_shell_quote` gives: `"AZaz09_-./=:,+@%"` unchanged; `""` → `"''"`; `"a b"` → `"'a b'"`; `"it's"` → `"'it'\\''s'"`; `"a$b"` → `"'a$b'"`; `"é"` → `"'é'"`. `PendingCommand::new(&["orq", "run", "/r/p 1", "901", "--queue=/q.toml"]).text()` is `"orq run '/r/p 1' 901 --queue=/q.toml"`, and its `argv()` is those five strings.

### The binary (`crates/orq-cli/tests/pending.rs`)

Fixtures: `Case` from `fixtures/run_support.rs`, reached as `#[path = "fixtures/run_support.rs"] #[allow(dead_code)] mod support;`. `R` = the case root (canonical). `P1` = `R/p1`, `P2` = `R/p2`, made with `init_at` and one commit `baseline` holding `README.md`, unless a criterion says otherwise. `Q` = `R/queues/q.toml`, `F` = `R/queues/q.toml.orq`; the test creates `R/queues` and `R/tmp`. `BINC` = `fs::canonicalize(BIN)`.
- `queue(projects, now, next, later, flags)` writes `Q` with `[projects.<name>]` and `path = <json string of the path>` for each, `[run]` with `flags = <TOML array>` when `flags` is not empty, then `[queue]` with `now`, `next` and `later` as TOML arrays; no `[limits]` table.
- `item(P, id, extra)` writes `P/docs/items/item-<id>-w.md` as `# Item <id>: w\n\nLane: mechanical\n` followed by `extra`, and commits it (`git add --all`, `git commit -m item`). `wt(P, id)` runs `git worktree add <P>.orq/item-<id> -b item/<id>-w` in `P`.
- `rows(P, rows)` writes `P/.git/orq/journal.jsonl` (creating `P/.git/orq`), one JSON line per row. `start(i, p, n, at)` = `{"v":1,"kind":"start","item":i,"phase":p,"attempt":n,"agent":"codex","model":null,"effort":null,"at":at,"pack":"none","red_commit":null,"lock":null}`, plus `"reason":"review","head":S` when `p` is `fix` (as `status.rs`'s helper writes it); `end(i, p, n, at, result)` = `{"v":1,"kind":"end","item":i,"phase":p,"attempt":n,"at":at,"result":result,"exit":null,"timed_out":false,"session":null,"tokens":{"input":0,"cache_read":0,"cache_write":0,"output":0,"reasoning":0},"cost_usd":null,"red_commit":null,"lock":null}`. `S` = `68d2538787714139583150e290eeaac5d4742506`. `T0` = `2026-01-05T10:00:00.000Z`, `T1` = `2026-01-05T10:05:00.000Z`. A start is at `T0` and an end at `T1` unless a criterion says otherwise.
- `log(project, id, text)` writes `F/logs/<project>-<id>.log` (creating `F/logs`). `LOG1` = these lines, each with `\n`: `orq queue: starting /bin/orq run <P1> 901 --worktree --queue=<Q>`, `orq: red started: codex`, `orq: a progress line`, `orq queue: pid 12 ended with exit 1`. This item lists only its path.
- `R/bin/git` is a shim written with `fs::write` and `set_permissions`, as `status_stale_base.rs` writes it: `#!/bin/sh`, then a line that appends `"$*"` and a newline to `R/git-calls`, then `exec <the real git> "$@"`; mode 0o755. `R/bin/gh` is a shim that appends `"$*"` and a newline to `R/gh-calls` and exits 1. The test creates `R/git-calls` and `R/gh-calls` empty.
- `pending(args)`: `clean_command(BIN, R/queues)` with `PATH` = `R/bin:` followed by `child_path()`, `TMPDIR` = `R/tmp`, `LC_ALL` = `C`, `ORQ_SESSION` removed, and `args` after `pending`; its `Output`. `ok(out)`: exit 0 and empty stderr. `lines(out)`: stdout split at `\n`, its one final newline removed. `json(out)`: `serde_json::from_slice` of stdout.
- `snap()`: every path under `R` but `R/git-calls` and `R/gh-calls`, not following symbolic links, with its kind, mode, bytes (a link: its target) and modification time in nanoseconds, sorted.
- `q(x)` = `orq_core::pending_shell_quote(x)`. `RUN(P, id)` = `format!("  run: {} run {} {id} --worktree {}", q(<BINC>), q(P), q("--queue=<Q>"))`. `LAST(n)` = `pending: <n> waiting for a person; orq status <Q> shows the rest`. `OK_END` = `  next: the PR stage stopped; merge the item's PR yourself once its checks pass (shipcraft merge <n>, where <n> is the PR's number; orq never merges), then run the command, which sees the merge, ends the item and removes its worktree; run it before the merge and it waits for the merge again, starts a paid fix or review, or refuses again` (`<n>` printed as it is). `<X>` in a text is `X.display()`.

2. Usage. Each of `pending` with no argument, `pending a b`, `pending --bogus <Q>` and `pending <Q> -j` exits 2 with empty stdout and stderr exactly `orq: usage: orq pending <file> [--json]\n`. With a valid `Q` (`queue([p1], [], [], [], [])`), `pending <Q> --json --json` is `ok`.
3. The queue file is refused. For `R/queues/none.toml`, which does not exist, and for `Q` = `queue([p1], [], [], [], [])` followed by `\n[limits]\nsessions = 3\n`: `pending <file>` and `pending <file> --json` each exit 1 with empty stdout and stderr exactly `format!("{}\n", QueueFile::new().read(Path::new(<file>)).unwrap_err().refusal())`; `F` does not exist and `snap()` is unchanged.
4. Nothing waits. `item(P1, "901", "")`, `item(P1, "902", "")`; `git branch item/902-w` in `P1`; `rows(P1, [start 902 green 1, end 902 green 1 ok])`; `queue([p1], ["p1 901", "p1 902"], [], [], [])`. `pending <Q>`: `ok`, `lines` exactly `orq pending of <Q>` and `LAST(0)`. `pending <Q> --json`: `ok`, `"count": 0`, `"entries": []`.
5. A refusal with its queue log. `item(P1, "901", "")`; `rows(P1, [start 901 red 1, end 901 red 1 refused])`; `log("p1", "901", LOG1)`; `queue([p1], ["p1 901"], [], [], [])`. `ok`, and `lines` are exactly: `orq pending of <Q>`; `p1/901/refused/red-1: waits for a person: red ended refused`; `  next: read the evidence below; once the cause is fixed, run the command, which resumes the item or refuses again`; `RUN(P1, "901")`; `  item file: <P1>/docs/items/item-901-w.md`; `  journal: <P1>/.git/orq/journal.jsonl`; `  log: <F>/logs/p1-901.log`; `LAST(1)`.
6. Reruns with the file's flags. `item(P1, "901", "")`, `item(P1, "902", "")`; `wt(P1, "902")`, `wt(P1, "903")` (no item file for 903); rows `start 901 green 1, end 901 green 1 failed, start 902 green 1 at T0, end 902 green 1 at T0 interrupted, start 902 green 2 at T1, end 902 green 2 at T1 interrupted`; `queue([p1], ["p1 901", "p1 902", "p1 903"], [], [], ["--pack", "--ci-cap=3"])`. In `pending <Q> --json` (`ok`): the entries' `id`s are exactly `["p1/901/failed/green-1", "p1/902/two_interrupts/green-2", "p1/903/no_rows"]`; each `action` is `"rerun"`; entry 0's `command.argv` is `["<BINC>", "run", "<P1>", "901", "--worktree", "--queue=<Q>", "--pack", "--ci-cap=3"]`; entry 1's `attempt` is `2` and `phase` `"green"`; entry 2's `phase` and `attempt` are `null`; entries 1 and 2 have `evidence.worktree` `<P1>.orq/item-902` and `<P1>.orq/item-903`, entry 0 `null`; entry 2's `evidence.item_file` is `null`; every `evidence.log` is `null`; every `evidence.journal` is `<P1>/.git/orq/journal.jsonl`. In the text, the `run:` line of 901 is `RUN(P1, "901")` followed by ` --pack --ci-cap=3`.
7. Wrong test. `item(P1, "901", "")`, `item(P1, "902", "")`, `item(P1, "903", "")`; `K` = `P1/.git/orq/items/901/wrong-test/green-1.json`, written with `{}\n`; rows `start 901 green 1`, `end 901 green 1 wrong_test` with the key `"wrong_test":{"test":"tests::a","report":"<K>"}`, `start 902 green 1`, `end 902 green 1 wrong_test` with `"wrong_test":{"test":"tests::b","report":"<P1>/.git/orq/items/902/wrong-test/green-1.json"}` (no such file), `start 903 green 1`, `end 903 green 1 wrong_test` with no `wrong_test` key; Now `p1 901`, `p1 902`, `p1 903`. `RP` = `if it is, repair it by hand as AGENTS.md says (a new RED session runs shipcraft red --redo on the item's branch); if not, finish the GREEN by hand, or fix the item file and start over on a new branch; orq run does not run this repair again, so no command is given`. In the text (`ok`):
   - the block of `p1/901/wrong_test/green-1` has `  next: decide whether test tests::a is wrong; the report says why the GREEN thinks so; ` followed by `RP`, `  test: tests::a` and `  wrong-test report: <K>`;
   - the block of `p1/902/wrong_test/green-1` has `  test: tests::b` and no `  wrong-test report: ` line;
   - the block of `p1/903/wrong_test/green-1` has `  next: decide whether the reported test is wrong; the log says why the GREEN thinks so; ` followed by `RP`, and no `  test: ` line;
   - the text has no `  run: ` line.
   In the JSON, the three `action`s are `"judge_test"` and the three `command`s `null`, entry 0's `wrong_test` is `"tests::a"` and `evidence.wrong_test_report` `<K>`, entry 1's `evidence.wrong_test_report` is `null`, and entry 2's `wrong_test` is `null`.
8. The PR stage. `item(P1, "901", "")`, `item(P1, "902", "")`; `wt(P1, "901")`, `wt(P1, "902")`; rows `start 901 red 1, end 901 red 1 ok, start 901 green 1, end 901 green 1 ok, start 902 fix 1, end 902 fix 1 ok`; Now `p1 901`, Next `p1 902`. `ok`. The block of `p1/901/ok_end/green-1` is exactly: `p1/901/ok_end/green-1: waits for a person: green ended ok`, `OK_END`, `RUN(P1, "901")`, `  branches: item/901-w`, `  item file: <P1>/docs/items/item-901-w.md`, `  journal: <P1>/.git/orq/journal.jsonl`, `  worktree: <P1>.orq/item-901`. The block of `p1/902/ok_end/fix-1` has `OK_END` as its second line. In the JSON, entry 0's `list` is `"now"` and `action` `"pr_stage"`; entry 1's `list` is `"next"` and `action` `"pr_stage"`.
9. Branch facts. `P2` gets `item(P2, "951", "")` and then `git switch -c item/951-w`; `item(P1, "901", "")` and `git branch item/901-w` in `P1`, no rows; `queue([p1, p2], ["p1 901", "p2 951"], [], [], [])`. `ok`. The text's lines are exactly: `orq pending of <Q>`; `p1/901/branch_exists: waits for a person: branch item/901-w exists and has no worktree`, `  next: delete branch item/901-w once its work is merged, or start the item by hand; orq queue never starts an item whose branch has no worktree`, `  branches: item/901-w`, `  item file: <P1>/docs/items/item-901-w.md`; `p2/951/old_layout: waits for a person: branch item/951-w is checked out in the project checkout`, `  next: finish the work of branch item/951-w in the project checkout, then switch it back to main; the item holds the whole project until then`, `  branches: item/951-w`, `  item file: <P2>/docs/items/item-951-w.md`; `LAST(2)`. In the JSON, both entries have `"command": null`, `action`s `"clean_branch"` and `"switch_back"`, and every `evidence` key but `item_file` `null`.
10. Stale base. `R/origin.git` is made with `git init --bare -b main`. `item(P1, "901", "")` is made, then in `P1` `git push <R/origin.git> main` and `git remote add origin <R/origin.git>`. `R/up` is made as `status_stale_base.rs`'s `clone_at` makes a clone: `git clone <R/origin.git> .` in a new `R/up`, then `user.name`, `user.email`, `commit.gpgsign=false` and `core.hooksPath=<R/hooks>` set in it; it gets `git commit --allow-empty -m up` and `git push origin main`. Then, in `P1`, `git fetch --no-write-fetch-head --no-auto-maintenance origin +refs/heads/main:refs/remotes/origin/main`.
    - `queue([p1], ["p1 901"], [], [], [])`: `ok`, and `lines` are exactly `orq pending of <Q>`, `p1/stale_base: waits: stale base, main is 1 commit behind the last fetched origin/main; run git -C <P1> pull --ff-only`, `  next: fresh items of p1 wait for this pull; run the command`, `` format!("  run: git -C {} pull --ff-only origin main", q(P1)) ``, `LAST(1)`. The JSON entry has `item`, `list`, `phase` and `attempt` `null`, `reason` `"stale_base"`, `action` `"pull"`, `command.argv` `["git", "-C", "<P1>", "pull", "--ff-only", "origin", "main"]`, every `evidence` key `null`, `branches` `[]`.
    - `queue([p1], [], [], ["p1 901"], [])`: `lines` are exactly `orq pending of <Q>` and `LAST(0)`.
11. An unread project, and the order. `item(P1, "901", "")`, `item(P1, "902", "")`; rows `start 902 red 1, end 902 red 1 refused, start 901 green 1, end 901 green 1 failed`; `P2` is a plain folder made with `create_dir`; `queue([p1, p2], ["p1 902"], ["p1 901"], ["p2 951"], [])`. `ok`. In the JSON, the `id`s are exactly `["p1/902/refused/red-1", "p1/901/failed/green-1", "p2/project_unread"]` and the `list`s `["now", "next", null]`; entry 2's `why` starts with `cannot be read: git rev-parse failed: <P2> is not the top folder of a git checkout: `, its `action` is `"fix_project"` and its `command` `null`. In the text, the line after `p2/project_unread: …` is `  next: fix what the line above says; while a project of the file cannot be read, nothing fresh starts in any project of the file`, followed by `LAST(3)`. `P2` holds no file or folder afterwards.
12. Read-only and stable. Criterion 10's setup with `item(P1, "901", "")` and `item(P1, "902", "")` both made before the push from `P1`; then criterion 5's rows and `LOG1` for `901`, and `queue([p1], ["p1 901", "p1 902"], [], [], [])` (901 refused, 902 fresh and held by the stale base). The entries' `id`s are `["p1/901/refused/red-1", "p1/stale_base"]`. Then `b = snap()`, and `pending <Q>` twice and `pending <Q> --json` twice: each `ok`; the two text stdouts are byte-equal, and so are the two JSON stdouts. One more `pending <Q>` with `ORQ_SESSION` = `053` (an item id, as item 029 sets it) is `ok`, and its stdout is byte-equal to the first. After these five runs `snap()` equals `b`, and:
    - `R/git-calls` has no line whose first word is `fetch`, `pull`, `push`, `gc`, `update-ref`, `update-index`, `commit`, `switch`, `checkout`, `branch` or `reset`, and no line that starts with `worktree add`, `worktree remove` or `worktree prune`;
    - `R/git-calls` has at least 5 lines that start with `rev-parse --path-format=absolute --git-common-dir` (at least one per run);
    - `R/gh-calls` is empty.
13. The JSON and its schema table. The setups of criteria 5 and 8 for items `901` (refused, `LOG1`) and `902` (with `wt`, `ok` red and green), `queue([p1], ["p1 901", "p1 902"], [], [], [])`. `v` = `json` of `pending <Q> --json` (`ok`). `check(v)` walks the document and asserts, for every object, that each key of its table row is present with its type (the test writes the table as data; a key not in the table is allowed), and records every object kind it visits. On `v` it has visited document, entry, command and evidence. Then `v["schema"] == "orq-pending"`, `v["version"] == 1`, `v["file"] == "<Q>"`, `v["count"] == 2`; entry 0 has `"id":"p1/901/refused/red-1"`, `"project":"p1"`, `"item":"901"`, `"list":"now"`, `"reason":"refused"`, `"phase":"red"`, `"attempt":1`, `"why":"waits for a person: red ended refused"`, `"action":"rerun"`, `"wrong_test":null`, `"branches":[]`, and `command.text` equal to `RUN(P1, "901")` without its leading `  run: `.
14. Quoting. `P` = `Case::project` (`R/project with spaces`), made with `init_at` and one commit; `item(P, "901", "")`; rows in `P` `start 901 red 1, end 901 red 1 refused`; `queue([p with path P], ["p 901"], [], [], ["--notify=/tmp/it's"])`. `ok`. The text's `run:` line is `` format!("  run: {} run {} 901 --worktree {} '--notify=/tmp/it'\\''s'", q(<BINC>), q(P), q("--queue=<Q>")) ``, where `q(P)` starts and ends with `'` because `P` has spaces. In the JSON, `command.argv[2]` is `<P>` and `argv[6]` is `--notify=/tmp/it's`.

Every binary run is started with `output()`. No criterion puts a FIFO or a device where `orq pending` or `orq status` reads, so no run waits.

### Locked cases the change could affect

None changes, and none is expected to fail (fact 12: 900 of 900 pass with the stubs):
- `run_dry_run.rs`, `short_flags.rs`, `run_queue.rs`, `run_merge_wait.rs` and the other top-usage asserts: the top usage line does not change, and no locked case runs `orq pending` (fact 4);
- `status.rs`, `status_view.rs`, `status_stale_base.rs`, `queue*.rs`: `orq status`, the planner and the queue do not change;
- `notify_command.rs`: `Notice` and `CommandNotifier` do not change;
- `orq-arch`'s `every_crate_follows_the_blueprint`: no crate or dependency changes;
- `item_areas.rs`'s `real_items_load_and_item_023_declares_item_files_while_old_fixtures_hold_whole`: this file loads (`Area: pending`).

## Expected size

14 criteria. Cases: criterion 1 (shell quote) 1; criteria 2 to 14 (the binary) 1 each, criterion 10 (stale base) at most 2 when split: 14 cases, at most 15, within the budget of 22. No changed locked case; 900 locked cases at 993f66c.

Product lines (non-test code), predicted, per criterion:
- criterion 1: `pending_shell_quote`, `PendingCommand` and its `text`, about 50 lines;
- criteria 2 and 3: in `orq-cli`, the arguments, the usage line, the refused queue file and the call of `gather_queue` and `status_view`, about 35 lines; plus `mod pending;` and `pub use pending::*;` in `lib.rs` and `mod pending;` and the `Some("pending")` arm in `main.rs`, 4 lines;
- criteria 4 to 11 (the entries and the text), about 500 lines:
  - the constants and the port, about 25;
  - `PendingEntry` (18 fields and getters) and `PendingView`, about 140 (`status.rs`'s `ItemStatus`, 14 fields, takes 100 lines, and `StatusEntry`, 6 fields, 77);
  - `pending_view`'s item loop and project loop, about 120;
  - the action table with its `next` texts and the two commands, about 80 (`status_entry`, the reason-to-text table, takes 121);
  - `Display for PendingView`, with the control-character rule and the left-out `run:` line, about 85 (`Display for StatusView` takes 136);
  - in `orq-cli`, the evidence adapter (`common_dir`, `item_file`, `is_file`) and the program path, about 50;
- criteria 12 to 14 (read-only, the JSON, quoting): in `orq-cli`, the JSON of the four object kinds and the stdout handling, about 85 lines;
- docs: about 6 lines (spec-04, spec-05, the roadmap).

About 674 product lines in all: about 500 in `orq-core` and 174 in `orq-cli` and `lib.rs`. The third verifier counted about 690 at this granularity. Item 049a, in this code, shipped 1.44x its prediction in `orq-core` and 1.31x overall (`git diff --numstat 5ba2a13 2f44205`, item 050's Expected size). At 1.44x in `orq-core` and 1.3x elsewhere this item is about 720 + 226, about 950; at 1.44x on every line, about 970. Both are under the split rule's 1,000. The evidence texts moved to item 053c before the RED for this reason (Choices 1); after the RED nothing moves. If the RED cannot cover a criterion within its budget, it stops before `shipcraft red` and reports.
