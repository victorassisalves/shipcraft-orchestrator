# Item 064: orq status and orq pending count the held item locks that orq queue counts (0.2 Flow)

Area: status, pending, cli

Fixes release: shipcraft-orchestrator-v0.6.0

A fix of shipped behavior, and an escape found by POC-057. `orq status` plans from the queue file's entries only. `orq queue` also lists the held item locks of the file's folder and gathers them. So on the same facts the view prints `work in progress 0 of 1` and `can start (fresh)`, while the queue holds the entry back. Spec-05 says an item is in progress while its item lock is held, that work in progress counts every item in progress, and that `orq status` prints each limit as used and allowed and each wait with its reason and holder. This item makes `orq status` and `orq pending` read the held item locks as the loop does, through the same gathering and with the same text. It also records the defect in `docs/escapes/` as `D7-poc057`.

Status: draft by Claude for the RED. Victor approved the defect-prevention work on 2026-12-09 (item 056's Status) and delegated the delivery of the 0.2 items autonomously (item 049's Status). So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: one gathering for the three commands. `orq status` and `orq pending` list the held item locks with the loop's own lister (`ItemLockFiles`, `ItemLockList::held_items`) and pass them to `gather_queue` as extra ids, as the loop does. The loop's rule for a held lock of a project the file does not name moves from `GatheredFacts::gather` into `gather_projects`, so all three read one set of views. The queue's text does not change. The fail-closed rule for a failed listing stays written in two places, the loop and `queue_view` (Limits).
- choice 2: a project the file does not name, while it holds item locks, is a project that cannot be read, as the loop already treats it (item 036 fact 1). `orq status` prints `project <name>: cannot be read: <the loop's text>`, with no path because the file gives none. Work in progress is then `?`, and an entry that could start waits with `waits: overall work in progress unknown, project <name> cannot be read`, item 028's existing text.
- choice 3: a failed listing fails closed in `orq status` too. The loop already plans with a limit of 0 when the item locks cannot be listed (item 030 choice 8). The view prints `item locks cannot be listed: <detail>` with the loop's detail, `?` for work in progress, overall and per project, and `waits: overall work in progress unknown, item locks cannot be listed` for an entry that could start. The JSON gains `item_locks_error`. Without this, a folder named `<project>-<id>.lock` would bring D7 back (fact 6).
- choice 4: `orq pending` shares the path (fact 7), so it changes too, with no new rule: a project the file does not name, while it holds a lock, is listed as `<name>/project_unread` with item 053's existing `fix_project` text. A failed listing adds no pending entry (Limits).
- choice 5: the `Fixes release:` line names `shipcraft-orchestrator-v0.6.0` (fact 9). No `Reported at:` line: the POC-057 data gives no time of first report.
- choice 6: the area is `status, pending, cli`. The product change is in `crates/orq-core/src/status.rs` (`status`), `crates/orq-cli/src/pending.rs` (`pending`) and `crates/orq-cli/src/main.rs` (`cli`, as item 054 choice 13 names the areas of a `main.rs` change). So the queue keeps this item apart from item 054 (`report, shipcraft, cli`) and item 057 (`argv, cli`), which also change `main.rs`. It may run beside item 055 (`signal`), which also edits `main.rs`; the second to merge rebases (Limits). Dropping `cli` would let it run beside 054 and 057 as well, with more rebase work; the owner may choose that.
- choice 7: the escape record `docs/escapes/D7-poc057.md`, its row in `docs/escapes/README.md` and one sentence in that README's id paragraph go into the docs commit on main that adds this item file, before the RED (as item 055 choice 8 does). Not into the GREEN commit: item 056's GREEN left its record out (dfec887 added it after the merge), and a benchmark later reverts the fix, so the record must survive that revert. The GREEN writes only the spec-04 and spec-05 sentences (Docs).
- choice 8: the record's pre-fix sha is dfec887cc97570775650efc816fb1afcd3ccd777, main when this item was drafted, where the record's script printed the "Observed" block (fact 1). If main has moved when the docs commit is made, the orchestrating session builds the new main (the docs commit's parent), runs the script, and uses that sha instead in the record and the row when the output is the same "Observed" block. If the output differs, or the build or the script cannot run, it stops and reports; it never counts the check as passed.
- choice 9: the item docs of items 030 and 036 are not edited. This item states what changes in them (Limits, "Item docs this item supersedes").
The file is `docs/items/item-064-status-held-locks.md`, so the branch is `item/064-status-held-locks`. Run it with plain `orq run`, or from a queue file without `--draft` (the flag is file-wide). `--draft` is refused here anyway: `.shipcraft.toml` does not set `[roles] green_start = "beside-red"`.

Sources. AGENTS.md (the `--fix` rule; format and lint), `.shipcraft/briefs/red.md` (two cases per rule; controls are fine), spec-04 (the `orq status` text and JSON; `orq pending`), spec-05 ("In progress, done, and waiting for a person"; "`orq queue` and `orq status`"), item 027 (item locks), item 028 (`orq status`, `gather_project`, `status_view`, the JSON schema table), item 030 (the loop, `QueueFacts`, `ItemLockList`; Limits "The view and the loop"), item 036 (fact 1, the orphan rule; its line 55 and fact 2), item 040 (the `Fixes release:` line), item 052 (the card gate reads the same views), item 053 (`orq pending`), items 055 and 056 (the shape of an escape item and of `docs/escapes/`), items 020 and 042 (structure). POC-057 phase B1's defect D7 (summary, the two validators' reproductions and spec quotes) and its matrix harness, in the notes repository. Code read at 7e3ea91 and unchanged on main at dfec887 (item 056 merged as 36c5534 and changed only `orq-adapter-shipcraft`; `docs/escapes/README.md` came with dfec887): `crates/orq-cli/src/main.rs` (`status` 1277, `gather_queue` 1320, `gather_projects` 1359, `GatheredFacts::gather` 1395 to 1428, `status_json` 1656), `crates/orq-cli/src/pending.rs` (`pending` 33 to 70), `crates/orq-core/src/status.rs` (`ProjectView` 282, `gather_project` 575, `StatusView` 702 and its `Display` 787, `status_entry` 985, `status_view` 1129), `crates/orq-core/src/queue_loop.rs` (`QueueFacts`, `ItemLockList` 191 to 199, `plan` 425 to 460), `crates/orq-adapter-journal/src/item_locks.rs` (`probe` 242, `held_items` 277), `crates/orq-core/src/pending.rs` (`pending_view` 250), and the locked tests named under "Locked cases the change could affect".

## Discovery card

- Problem:
  - With the item lock of item 950 held in a project the file lists, and 950 not in the file (no worktree yet), `orq status` prints `limits: work in progress 0 of 1` and `now p1 001: can start (fresh); areas cli`. `orq queue --once` on the same facts prints `orq queue: p1 001 waits: shares the whole project with item 950` and starts nothing.
  - With the item lock of item 950 held for project `p9`, which the file does not name, `orq status` prints the same two lines. `orq queue --once` prints `orq queue: project p9 cannot be read: …` and starts nothing.
  - A person who reads `orq status` to learn why nothing starts, or whether there is room under the limit, is told the opposite of what the queue does. `orq pending` shows nothing in either case.
  - Item 030 recorded the first case as a Limit; spec-05 never got a deviation note for it. POC-057 phase B1 found it on main 4e6f01e, and two blind validators reproduced it.
- Success signal, with real item locks held by the test process and fake `shipcraft`, `gh`, `codex` and `claude` that never run:
  - case B: `orq status` prints `work in progress 1 of 1`, `project p1 <P1>: work in progress 1 of 2: 950 (*)` and `now p1 001: waits: shares the whole project with item 950; areas cli`; the queue's wait line ends with the same text.
  - case A: `orq status` prints `work in progress ?`, `project p9: cannot be read: the queue file does not name it, but it holds the item lock of item 950, so its work in progress cannot be gathered` and `now p1 001: waits: overall work in progress unknown, project p9 cannot be read; areas cli`; `orq pending` lists `p9/project_unread`; the queue's line is byte for byte as today.
  - a failed listing: `orq status` prints `item locks cannot be listed: <the queue's detail>`, `?` for every work in progress count, and the entry waits; a running entry stays running.
  - a lock file that is not held, and a held lock of a Now entry, change nothing.
  - `docs/escapes/D7-poc057.md` and a row in `docs/escapes/README.md` exist, with the reproduction, the pre-fix sha and no local path.
- Out of this item:
  - the view's `started_here` (item 030's Limits, second half): the view still shows `can start` for an item this queue ran and will not run again;
  - a pending entry for a failed listing, and a `next` text written for a project the file does not name (Limits);
  - the other POC-057 defects and their records;
  - the notes repository's tables (the orchestrating session updates them after the merge).
- Process:
  - Before the RED: the orchestrating session commits this file, `docs/escapes/D7-poc057.md` and the two changes of `docs/escapes/README.md` on main, in one docs commit (choices 7 and 8; Docs). It runs criterion 13's "before the RED" checks first.
  - This item is delivered by `orq run`. orq reads the `Fixes release:` line and runs `shipcraft red --fix --fixes-release shipcraft-orchestrator-v0.6.0` (item 040). If the RED session locks the RED itself, it runs that exact command.
  - No stub is needed: the tests run the real binary only. The RED commit holds one new test file and the lock, `test: RED for item 064`. The RED uses exactly the file name and the twelve function names under Acceptance criteria; if it cannot, it stops and reports. Before `shipcraft red`, the RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`. The RED writes no test that reads `docs/`.
  - The GREEN adds the core functions under Frozen interface, changes the CLI as Behavior says, writes the two spec files' sentences under Docs, runs `cargo fmt` and clippy, and makes one commit. The orchestrating session names `docs/specs/spec-04-cli.md` and `docs/specs/spec-05-queue-and-limits.md` in the GREEN's prompt.
  - Before the merge, the orchestrating session runs criterion 13's "on the PR's head" checks.

## Measured for this item

Checked on 2026-12-09 on macOS (Darwin 27.2.0) with the pinned toolchain 1.99.1, in throwaway folders made with `mktemp -d` or under the session's scratch folder, deleted afterwards. orq was built from a `git archive` copy of 7e3ea91, and again of dfec887, into separate target folders (the base build). The fixed build was the 7e3ea91 copy with a first version of the change under Behavior, after `cargo fmt`. Locks were held by a `perl` `flock(LOCK_EX)` process, which `ItemLockFiles::probe` sees as held (it is the same `flock` the test process takes with `File::try_lock`). Fakes `shipcraft`, `gh`, `codex` and `claude` were on `PATH`, each recording that it ran; none ran, `shipcraft` included. Nothing ran in the real checkout. No real agent, `shipcraft` or `gh` ran.

1. The record's reproduction script, exactly as written under Docs, run against the base build of dfec887, printed exactly the block under "Observed at the pre-fix sha" (rechecked after the script was hardened; an earlier version gave the same block at 7e3ea91 and at dfec887). Cases A and B are D7's two cases, with the validators' output. Case C is the failed listing.
2. The first version of the fix printed the block under "Expected" for cases A and B. In case C it printed `project p1 <tmp>/p1: work in progress 0 of 2`; review found that count is a lower bound once the listing failed, so Behavior now prints `?` there. That line, and the new lines of criteria 11 and 12, follow from Behavior and were not run on a fixed build; their other lines were run on the base build (fact 12). The queue's lines were the same on both builds, byte for byte, in the three cases.
3. `orq status --json` on the first fixed build. Case B: `limits.wip` `{"used": 1, "allowed": 1}`; `projects[0].in_progress` `["950"]`; `entries[0]` state `waits`, reason `area_held`, holder `950`, area `*`; item 950's `item_lock` has `held` true and `pid` 4242; `item_locks_error` null. Case A: `limits.wip.used` null; `projects[1]` has `name` `p9`, `path` `""`, `problem` the loop's text, `wip` `{"used": null, "allowed": 0}` and `in_progress` `[]` (other keys as for any project), with one item, 950, whose `item_lock.held` is true; `entries[0]` reason `overall_unknown`. Case C: `item_locks_error` is `item lock failed: cannot read <tmp>/q.toml.orq/items/p1-950.lock: not a regular file`, `limits.wip.used` null, `entries[0]` reason `overall_unknown` with text `waits: overall work in progress unknown, item locks cannot be listed`. The base build has no `item_locks_error` key.
4. Boundaries, base and first fixed builds:
   - two held locks of `p9` (950 and 951): the queue prints `… holds the item lock of items 950, 951, …` on both; the fixed `orq status` prints the same words in its `project p9` line, and the base prints no such line;
   - a held lock of 950 with areas `docs`, limits wip 2, Now `p1 001` (Area `cli`) and `p1 002` (Area `docs`): base `work in progress 0 of 2` and both `can start (fresh)`; fixed `work in progress 1 of 2`, `project p1 <tmp>/p1: work in progress 1 of 2: 950 (docs)`, `now p1 001: can start (fresh); areas cli`, `now p1 002: waits: shares area docs with item 950; areas docs`; the queue prints `orq queue: p1 002 waits: shares area docs with item 950` on both;
   - a lock file of 950 with its holder text but not held: the same output on both builds as with no lock file;
   - a held lock of the Now entry 001 (areas `cli`): on both builds `work in progress 1 of 1`, `project p1 <tmp>/p1: work in progress 1 of 2: 001 (cli)` and `now p1 001: running (pid 4242); areas cli` (counted once).
5. With the first version, every test of `orq-core` and `orq-cli` passed (`cargo test --locked --no-fail-fast -p orq-core -p orq-cli`: 126 `test result: ok` lines, 637 tests passed, 0 failed), and `cargo clippy --workspace --all-targets --locked -- -D warnings` was clean. With this file in `docs/items`, every `orq-adapter-item-files` test passes (`item_areas`, `item_card`, `item_shipped_fix`).
6. `ItemLockList::held_items` fails as a whole when one entry under `items/` cannot be probed (`self.probe(..)?`): a folder named `p1-950.lock` makes it return `item lock failed: cannot read <path>: not a regular file` (orq's own text, `item_locks.rs` 246). The loop then prints its `item locks cannot be listed` line and starts nothing (case C). A fix that ignored this error in `orq status` would still print `can start (fresh)` there: measured on an earlier version of the fix, which printed the base build's case C output.
7. Code paths at dfec887. `orq status` calls `gather_queue(&spec, &[])` (`main.rs` 1299) and `orq pending` calls `crate::gather_queue(&spec, &[])` then `status_view` (`pending.rs` 55 and 56): the same path, so `orq pending` has the defect too. These are the only two callers of `gather_queue`. `pending_view` lists every project with a problem as `project_unread`. The loop lists the held locks (`queue_loop.rs` 428), gathers with them as extra ids, and adds the orphan problem in `GatheredFacts::gather` (`main.rs` 1401 to 1426). No test file holds the orphan text (`grep` over `crates/*/tests`).
8. `ItemLockFiles::held_items` and `probe` open lock files read-only and take a shared `flock` for one probe; they create nothing, and a missing `items` folder lists nothing. `held_items` sorts what it returns (`item_locks.rs` 311), so "items 950, 951" is deterministic. `orq status`'s read-only test (`repeated_text_and_json_keep_every_path_unchanged_and_never_fetch`, with a held lock of an entry) and its no-queue-folder test pass on the first fixed build.
9. `git blame` on `main.rs` 1299 gives b11222c (item 028, #41); `git tag --contains b11222c` lists `shipcraft-orchestrator-v0.6.0` first. Item 027's item locks (7272f8e, #39) are first in v0.6.0 too, so v0.6.0 could already show `can start` beside a held lock of an item not in the file. The loop's orphan text came with 254745e (item 030, #42), first in v0.7.0. `orq pending`'s line came with 4e6f01e (item 053, #85), first in v0.27.0. The tag exists in the clone. `status`, `pending` and `cli` are valid area names under item 023's rules.
10. `gather_project` already gives an empty path to a `QueueProject` with no path (`status.rs` 582), though item 024's reader refuses such a project (`queue_file.rs` 314 to 318). So an empty path cannot mark a project the file does not name; the view keeps a flag for it (Behavior).
11. In `status_json`, a project's `wip.used` is `view.project_wip_used(name)` (`main.rs` 1689), and its `stale_base` is `not_checked` when the view has neither a base state nor a base error. An item built by `ItemStatus::bare` has areas `*`, no worktree and no held areas, and `item_status_json` gives it every key of item 028's item table.
12. The fixtures of criteria 11 and 12 on the dfec887 base build, with the test file's fakes and `fixtures/shipcraft.toml`:
    - criterion 11's facts without the folder: `limits: work in progress 1 of 2, …`, `project p1 <P1>: work in progress 1 of 2: 001 (cli)`, `now p1 001: running (pid 4242); areas cli`, `now p1 002: can start (fresh); areas docs`, `SB`. The same facts plus a plain-folder project `p2` (the existing limit-0 path) give `now p1 001: running (pid 4242); areas cli` and `now p1 002: waits: overall work in progress unknown, project p2 cannot be read; areas docs`: under a closed limit the plan keeps the running entry and gives 002 `OverallLimit`;
    - criterion 12's facts: the queue file with `[projects.p2]` after `[queue]` is accepted; `orq status` prints `limits: work in progress ? of 1, …`, `project p1 <P1>: work in progress 0 of 2`, `project p2 <P2>: cannot be read: git rev-parse failed: <P2> is not the top folder of a git checkout: fatal: not a git repository …`, `now p1 001: waits: overall work in progress unknown, project p2 cannot be read; areas cli`, `now p2 951: waits: project p2 cannot be read`, `SB`, and no `item locks cannot be listed` line; `orq pending --json` has one entry, whose `id` is `p2/project_unread`; `p2` stays empty;
    - every command exited 0 with empty stderr, and no fake ran.

## Choices

1. One gathering, not a second copy of the loop's orphan rule.
   - The loop already turns held locks into views (`gather_projects` with extra ids) and orphans into problems. Moving the orphan rule into `gather_projects` gives `orq status`, `orq pending` and `orq queue` one list of views. A copy in `status()` could drift again, which is how D7 came about.
   - `gather_projects` stays the CLI's; the text and the view of an orphan move to the core (`unlisted_problem`, `gather_unlisted`), where `status_view` and `queue_facts_of` already read views.
   - `gather_unlisted` takes the item-lock port only. It reads nothing else, so no git or item-file adapter is built on an empty path that would resolve against orq's working folder.
2. An orphan project is a project that cannot be read, in the view as in the loop.
   - Item 036 fact 1 explains why the loop fails closed there: after a rename of a project in the file, the old name's child still holds areas. The view must say the same.
   - Its line has no path: `project p9: cannot be read: …`. The file gives none, and the view must not invent one. A private flag on `ProjectView`, set only by `gather_unlisted`, chooses that line; a pathless view from `gather_project` prints as today (fact 10). In the JSON its `path` is `""` (the schema table types `path` as a string, never null), and its `wip.allowed` is 0.
   - Item 028's texts already cover the entries: `waits: overall work in progress unknown, project p9 cannot be read`.
3. A failed listing fails closed (Status choice 3, fact 6).
   - The view gets a new pure constructor, `status_view_locks_unlisted`, so `status_view`'s locked signature does not change. It plans with a limit of 0, as the loop does.
   - The detail is the loop's (`crate::status::tool(&e)`), so the view's line `item locks cannot be listed: <detail>` is the queue's line without `orq queue: ` and without its tail.
   - The view gathers with no extra ids then: the listing gave none it can trust. So every project's count is a lower bound, and the view prints `?` for it, overall and per project. The known held items are still listed after the `?`.
   - When a project also cannot be read, item 028's text for that project wins (`first_unread` is checked first).
4. `orq pending` follows the view and adds no rule. Its `project_unread` entry for `p9` keeps item 053's `next` text, which says "a project of the file". That text is loose for a project the file does not name, but its action (fix what the line says) is right: a person either waits for the run to end or names the project again. A new text is left to a later item (Limits).
5. The lock count stays as the probe reads it. A lock file that is not held counts nothing (fact 4); a held lock of an entry counts once, because `read_project` dedups ids (step 10).
6. The record id is `D7-poc057`, POC-057's defect key and the POC's number. It does not follow the README's `pr<PR>-<sha>-F<n>` form: no PR probe found it. The row fills "Probe sha" with the main the POC ran on and "PR final sha" with `none (found on main)`. The README's id paragraph gains one sentence for this form (Docs).
7. The repository is public. The record has no local path, user name or session folder: the script makes its own folder with `mktemp -d`, removes it on exit, and its output replaces that folder with `<tmp>`. The POC is named by its number, phase and main sha, not by a file of the notes repository.
8. The tests bound every command. `orq queue --once` does not end while the listing fails in a run with children; a GREEN that routes the failed listing wrongly could make it block. So the test helper kills a command after 30 s and fails the case, instead of hanging the hook.

## Behavior

### `orq-core` (`crates/orq-core/src/status.rs`)

- `unlisted_problem(ids)` returns the loop's text, moved from `GatheredFacts::gather` unchanged: `the queue file does not name it, but it holds the item lock of item <id>, so its work in progress cannot be gathered` for one id, and `… of items <id>, <id>, …` (joined by `, `, in the order given) for more.
- `gather_unlisted(name, ids, locks)` returns a `ProjectView` with that name, an empty path, limit 0, card gate off, no base state or base error, one item per id (sorted, deduplicated), each `ItemStatus::bare` with its item-lock probe through `locks.probe`, and the problem `unlisted_problem` of those sorted, deduplicated ids. It calls nothing but `locks.probe`. It sets a private `unlisted: bool` field of `ProjectView` to true; `gather_project` sets it to false.
- `status_view(spec, projects, sessions, runners)` does not change.
- `status_view_locks_unlisted(spec, projects, sessions, runners, error)` is `status_view` with the listing error `tool(error)` kept on the view:
  - work in progress is unknown: `wip_used()` is `None`, `project_wip_used(name)` is `None` for every project, and the plan is `plan_queue_failing_closed` with `unread` true;
  - an entry whose plan state is `Waits(OverallLimit)` gets reason `overall_unknown` and text `waits: overall work in progress unknown, item locks cannot be listed`, unless a project cannot be read, which keeps item 028's text `waits: overall work in progress unknown, project <name> cannot be read`;
  - every other entry is as `status_view` gives it (a running entry stays `running`).
- `StatusView::item_locks_error()` is that detail, or `None` from `status_view`.
- The text view:
  - right after the `limits:` line, when `item_locks_error()` is set, one line `item locks cannot be listed: <detail>` (control characters dropped, as other outside texts);
  - a project view with the `unlisted` flag prints `project <name>: cannot be read: <problem>`;
  - when `item_locks_error()` is set, a project with no problem prints `project <name> <path>: work in progress ? of <allowed>`, then `: <held>` when items of it are in progress (as today), then its stale-base tail as today;
  - every other project line is unchanged.

### `orq-cli`

- `gather_projects(spec, extra)` gathers each project of the file as today, then appends `gather_unlisted(project, ids, &item_locks)` for each project of `extra` that the file does not name, in the order of first appearance, with that project's ids in the order given. `item_locks` is the `ItemLockFiles::new(&spec.folder())` it already builds. No `GitCli` or `ItemFiles` is built for such a project.
- `GatheredFacts::gather(spec, extra)` is `queue_facts_of(&gather_projects(spec, &extra))`. Its orphan loop is gone, so the queue's problem lines come from the views, in the same order (the file's projects first, then the others) and with the same text.
- A new private `queue_view(spec: &QueueSpec) -> StatusView` in `main.rs`, used by `orq status` and `orq pending`. Its name is fixed, because the escape record quotes it for a revert. It calls `ItemLockFiles::new(&spec.folder()).held_items()`:
  - `Ok(held)`: `gather_queue(spec, <held as (&str, &str)>)`, then `status_view`.
  - `Err(e)`: `gather_queue(spec, &[])`, then `status_view_locks_unlisted(…, &e)`.
- `orq status`'s JSON gains the top-level key `"item_locks_error"`: `view.item_locks_error()` (a string or null). Every other key is unchanged; a project's `wip.used` follows `project_wip_used` as today. The schema stays `orq-status` version 1 (the schema table permits extra keys).
- `orq pending` uses `queue_view`; `pending_view` does not change.
- Nothing else changes: exit codes, usage lines, the queue's lines, the idle and done lines, and every file `orq status` and `orq pending` leave alone.

### The outcomes (the contract)

| Facts in the queue file's folder | `orq status` | `orq pending` | `orq queue` |
|---|---|---|---|
| no lock file, or a lock file that is not held | as today | as today | as today |
| a held lock of a Now entry | as today: the entry runs, counted once | as today | as today |
| a held lock of an item not in the file, in a listed project | counted in its project, with its areas; an entry that shares one waits for it, named | as today (an area wait is not a person's) | as today |
| a held lock of a project the file does not name | a `project <name>: cannot be read: …` line, work in progress `?`, entries wait | a `<name>/project_unread` entry | as today, same text |
| a listing that fails | an `item locks cannot be listed: …` line, every work in progress `?`, entries that could start wait, running ones run | as today (Limits) | as today, same detail |

### Docs

In the docs commit before the RED (Status choices 7 and 8), by the orchestrating session:
- `docs/escapes/D7-poc057.md`: exactly the text under "The escape record" below, between its outer four-backtick fences, without the fences. If choice 8 gives a newer pre-fix sha, that sha replaces dfec887's in the record's `Pre-fix sha:` line and in its "Build" paragraph, and nothing else changes.
- `docs/escapes/README.md`, two changes and nothing else:
  - at the end of the paragraph that starts `A record is \`<escape id>.md\`.`, one space and this sentence: ``A defect found by a POC run on main has the id `<defect key>-poc<POC number>`; its Probe sha is the main the POC ran on, and its PR final sha is `none (found on main)`.``
  - this line as the last row of the table, right after the table's last line (with the 12 hex of choice 8's sha in the second cell):

```text
| [D7-poc057](D7-poc057.md): orq status ignores held item locks that orq queue counts | dfec887cc975 | 4e6f01e7d4ec (POC-057 B1, on main) | none (found on main) | wrong_result | shipcraft-orchestrator-v0.6.0 | item 064 |
```

After the merge, a mechanical commit fills the record's `Fix commit:` line with the merge commit's full sha and its `RED commit:` line with the RED commit's full sha from the PR's history. The README's table does not change then.

In the GREEN commit, by the GREEN:
- In `docs/specs/spec-04-cli.md`, in the bullet that starts ``- The text view starts with `orq status of <file>` ``, right after the sentence ``A project whose path cannot be read prints `project <project> <path>: cannot be read: <why>`.``, one space and this sentence:

```text
A held item lock of a project the queue file does not name prints `project <project>: cannot be read: the queue file does not name it, but it holds the item lock of item <id>, so its work in progress cannot be gathered`, and when the held item locks cannot be listed, a line `item locks cannot be listed: <why>` follows the limits line and every project's work in progress is `?`; either makes work in progress `?` and holds every fresh start, as `orq queue` does (item 064).
```

- In the same file, at the end of the bullet that starts ``- `--json` prints one document``, one space and this sentence:

```text
The document also has `item_locks_error`: null, or why the held item locks cannot be listed (item 064).
```

- In `docs/specs/spec-05-queue-and-limits.md`, at the end of the bullet that starts ``- `orq status <file> [--json]` is the read-only view (spec-04).``, after `It also prints each limit as used and allowed.`, one space and this sentence:

```text
It reads the held item locks of the file's folder as `orq queue` does, so an item not in the file counts in its project and names its areas, and a project the file does not name, or a listing that fails, makes work in progress unknown (item 064).
```

- If an anchor sentence is not in its file word for word (a sibling changed it first), the GREEN leaves that file unchanged and says so in its report; criterion 13's fallback adds the sentence. The GREEN changes nothing else under `docs/`.

#### The escape record

````markdown
# D7-poc057: orq status ignores held item locks that orq queue counts

- Found by: POC-057, phase B1 (a matrix of adversarial runs of every orq command against orq main 4e6f01e7d4ec), as defect D7. Two blind validators reproduced it.
- Pre-fix sha: dfec887cc97570775650efc816fb1afcd3ccd777 (main before the fix; the script below printed the "Observed" block there on 2026-12-09).
- Shipped in: shipcraft-orchestrator-v0.6.0 (`orq status`, item 028, squashed as b11222c, with item 027's item locks). `orq pending` (item 053, v0.27.0) reads the same view.
- Fixed by: item 064 (`docs/items/item-064-status-held-locks.md`).
- Fix commit: pending.
- RED commit: pending.
- Severity: wrong_result. `orq status` prints a wrong work in progress and `can start` for an entry that `orq queue` holds back; `orq pending` misses what holds the queue. Nothing starts wrongly: the queue itself counts the locks.
- Class: divergence (two readers of one fact).
- Case C (a listing that fails) was found while drafting item 064, not by POC-057; it is the same divergence and the same fix covers it.
- Known before: item 030's Limits recorded the first case ("the loop passes the held item locks as extra ids and `orq status` does not"), but spec-05 never changed.

## Rule

Spec-05, "In progress, done, and waiting for a person": "An item is in progress while any of these facts holds: … its item lock is held". "Work in progress counts every item in progress". Spec-05, "`orq queue` and `orq status`": `orq status` prints "waits (with the reason and the holder)" and "each limit as used and allowed".

## Reproduction

Build: build `orq` at the pre-fix sha in a throwaway copy, from a clone of the repository: `B=$(mktemp -d); git archive dfec887cc97570775650efc816fb1afcd3ccd777 | tar -x -C "$B"; (cd "$B" && CARGO_TARGET_DIR="$B/target" cargo build --locked -p orq-cli)`. This needs the toolchain `rust-toolchain.toml` pins (1.99.1) and, on a first build, crates.io. Offline, add `--offline` once both are cached. If the build fails, stop: the reproduction has not run. Remove `$B` afterwards.

Then run this script with the binary's path (`$B/target/debug/orq`), absolute or relative to the folder you run it from. It needs `git` (2.28 or later), `perl` and `mktemp`, and uses fake `shipcraft`, `codex`, `claude` and `gh` only, each recording that it ran. A `perl` process holds each item lock with `flock` until the script kills it, as a running `orq run --queue` does. The script removes its folder on exit.

```sh
#!/bin/sh
# Usage: repro.sh <path to a built orq binary, absolute or relative to the current folder>
ORQ=${1:?usage: repro.sh <orq binary>}
case $ORQ in /*) ;; *) ORQ=$(pwd)/$ORQ ;; esac
[ -x "$ORQ" ] || { echo "repro: $ORQ is not an executable orq binary" >&2; exit 2; }
for t in git perl mktemp; do command -v $t >/dev/null || { echo "repro: needs $t" >&2; exit 2; }; done
T=$(mktemp -d) || exit 2; T=$(cd "$T" && pwd -P); cd "$T" || exit 2
HOLDER=
trap '[ -n "$HOLDER" ] && kill $HOLDER 2>/dev/null; cd /; rm -rf "$T"' EXIT
trap 'exit 130' INT TERM
mkdir -p bin home p1/docs/items
# Fakes: shipcraft answers status; every fake records that it ran.
printf '#!/bin/sh\necho shipcraft >> "%s/ran"\ncase "$1" in status) echo "shipcraft: branch main"; echo "shipcraft: open locks: none"; exit 0;; esac\nexit 1\n' "$T" > bin/shipcraft
for n in codex claude gh; do printf '#!/bin/sh\necho %s >> "%s/ran"\nexit 3\n' "$n" "$T" > bin/$n; done
chmod +x bin/*
export PATH="$T/bin:/usr/bin:/bin" HOME="$T/home" GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_COMMON_DIR ORQ_SESSION
{ git init -q -b main p1 &&
  printf '[roles]\nred = "codex"\ngreen = "claude"\n' > p1/.shipcraft.toml &&
  printf '# Item 001: one\n\nArea: cli\n' > p1/docs/items/item-001-one.md &&
  git -C p1 add -A && git -C p1 commit -qm init; } || { echo "repro: git setup failed (needs git 2.28 or later)" >&2; exit 2; }
printf '[limits]\nwip = 1\n[projects.p1]\npath = "%s/p1"\n[queue]\nnow = ["p1 001"]\n' "$T" > q.toml
mkdir -p q.toml.orq/items
# hold LOCK PROJECT ID: a process that holds the item lock until it is killed, as a --queue run does.
hold() {
  printf '{"v":1,"pid":4242,"project":"%s","id":"%s","areas":"*","since":"2026-12-06T14:03:07.120Z"}\n' "$2" "$3" > "q.toml.orq/items/$1"
  perl -e 'use Fcntl ":flock"; open(F, "+<", $ARGV[0]) or die; flock(F, LOCK_EX) or die; $| = 1; print "x\n"; sleep' "q.toml.orq/items/$1" > held &
  HOLDER=$!; i=0
  while [ ! -s held ]; do
    kill -0 $HOLDER 2>/dev/null || { echo "repro: perl could not hold $1" >&2; exit 2; }
    i=$((i+1)); [ $i -le 100 ] || { echo "repro: lock not held after 10 s" >&2; exit 2; }
    sleep 0.1
  done
  rm held
}
for c in A B C; do
  case $c in
    A) echo '--- case A: the lock of item 950 of project p9, which the file does not name'; hold p9-950.lock p9 950;;
    B) echo '--- case B: the lock of item 950 of project p1, not in the file and with no worktree'; hold p1-950.lock p1 950;;
    C) echo '--- case C: the item locks cannot be listed (a folder named p1-950.lock)'; mkdir q.toml.orq/items/p1-950.lock;;
  esac
  for cmd in "status q.toml" "queue q.toml --once" "pending q.toml"; do
    echo "> orq $cmd"; "$ORQ" $cmd > out 2>&1; e=$?; sed "s|$T|<tmp>|g" out; echo "exit $e"
  done
  [ -n "$HOLDER" ] && { kill $HOLDER; wait $HOLDER 2>/dev/null; HOLDER=; }
  rm -rf q.toml.orq/items/*.lock
done
[ -e ran ] && echo "a fake ran: $(cat ran)"
exit 0
```

## Observed at the pre-fix sha

```text
--- case A: the lock of item 950 of project p9, which the file does not name
> orq status q.toml
orq status of <tmp>/q.toml
limits: work in progress 0 of 1, sessions 0 of 2, runners 0 of 1
project p1 <tmp>/p1: work in progress 0 of 2
now p1 001: can start (fresh); areas cli
stale base: not checked; orq status never fetches
exit 0
> orq queue q.toml --once
orq queue: project p9 cannot be read: the queue file does not name it, but it holds the item lock of item 950, so its work in progress cannot be gathered; nothing fresh starts while it cannot
orq queue: done (--once): every child this orq queue started has ended
exit 0
> orq pending q.toml
orq pending of <tmp>/q.toml
pending: 0 waiting for a person; orq status <tmp>/q.toml shows the rest
exit 0
--- case B: the lock of item 950 of project p1, not in the file and with no worktree
> orq status q.toml
orq status of <tmp>/q.toml
limits: work in progress 0 of 1, sessions 0 of 2, runners 0 of 1
project p1 <tmp>/p1: work in progress 0 of 2
now p1 001: can start (fresh); areas cli
stale base: not checked; orq status never fetches
exit 0
> orq queue q.toml --once
orq queue: p1 001 waits: shares the whole project with item 950
orq queue: done (--once): every child this orq queue started has ended
exit 0
> orq pending q.toml
orq pending of <tmp>/q.toml
pending: 0 waiting for a person; orq status <tmp>/q.toml shows the rest
exit 0
--- case C: the item locks cannot be listed (a folder named p1-950.lock)
> orq status q.toml
orq status of <tmp>/q.toml
limits: work in progress 0 of 1, sessions 0 of 2, runners 0 of 1
project p1 <tmp>/p1: work in progress 0 of 2
now p1 001: can start (fresh); areas cli
stale base: not checked; orq status never fetches
exit 0
> orq queue q.toml --once
orq queue: item locks cannot be listed: item lock failed: cannot read <tmp>/q.toml.orq/items/p1-950.lock: not a regular file; nothing fresh starts and this orq queue does not end while they cannot
orq queue: done (--once): every child this orq queue started has ended
exit 0
> orq pending q.toml
orq pending of <tmp>/q.toml
pending: 0 waiting for a person; orq status <tmp>/q.toml shows the rest
exit 0
```

In each case `orq status` says `can start (fresh)` and work in progress 0, while `orq queue` holds the entry back. No fake ran.

## Expected

`orq queue`'s lines stay as above. `orq status` and `orq pending` read the same facts:

```text
--- case A: the lock of item 950 of project p9, which the file does not name
> orq status q.toml
orq status of <tmp>/q.toml
limits: work in progress ? of 1, sessions 0 of 2, runners 0 of 1
project p1 <tmp>/p1: work in progress 0 of 2
project p9: cannot be read: the queue file does not name it, but it holds the item lock of item 950, so its work in progress cannot be gathered
now p1 001: waits: overall work in progress unknown, project p9 cannot be read; areas cli
stale base: not checked; orq status never fetches
exit 0
> orq pending q.toml
orq pending of <tmp>/q.toml
p9/project_unread: cannot be read: the queue file does not name it, but it holds the item lock of item 950, so its work in progress cannot be gathered
  next: fix what the line above says; while a project of the file cannot be read, nothing fresh starts in any project of the file
pending: 1 waiting for a person; orq status <tmp>/q.toml shows the rest
exit 0
--- case B: the lock of item 950 of project p1, not in the file and with no worktree
> orq status q.toml
orq status of <tmp>/q.toml
limits: work in progress 1 of 1, sessions 0 of 2, runners 0 of 1
project p1 <tmp>/p1: work in progress 1 of 2: 950 (*)
now p1 001: waits: shares the whole project with item 950; areas cli
stale base: not checked; orq status never fetches
exit 0
--- case C: the item locks cannot be listed (a folder named p1-950.lock)
> orq status q.toml
orq status of <tmp>/q.toml
limits: work in progress ? of 1, sessions 0 of 2, runners 0 of 1
item locks cannot be listed: item lock failed: cannot read <tmp>/q.toml.orq/items/p1-950.lock: not a regular file
project p1 <tmp>/p1: work in progress ? of 2
now p1 001: waits: overall work in progress unknown, item locks cannot be listed; areas cli
stale base: not checked; orq status never fetches
exit 0
```

`orq pending` stays `pending: 0 waiting for a person` in cases B and C.

## Root cause

`crates/orq-cli/src/main.rs` at the pre-fix sha: `status` gathers with `gather_queue(&spec, &[])` (line 1299), and `orq pending` does the same (`crates/orq-cli/src/pending.rs` line 55). Only the queue loop lists the held item locks (`ItemLockList::held_items`) and passes them as extra ids; the rule for a held lock of a project the file does not name, and the fail-closed rule for a listing that fails, lived only in the loop (`GatheredFacts::gather` and `queue_loop.rs`). So the view planned from fewer facts than the queue.

## Fix

`orq status` and `orq pending` list the held item locks as the loop does and gather with them. The orphan rule moves into the shared gathering (`gather_projects`, with `unlisted_problem` and `gather_unlisted` in the core), so the three commands read one set of views. A failed listing makes the view fail closed (`status_view_locks_unlisted`). The test is `crates/orq-cli/tests/status_held_locks.rs`.

## Reverting for a benchmark

On a copy of the repository after the fix, make `queue_view` in `crates/orq-cli/src/main.rs` call `gather_queue(spec, &[])` and `status_view` in both arms, or build the pre-fix sha directly. Then these nine tests fail: `held_lock_of_item_not_in_file_holds_whole_project`, `held_lock_areas_count_and_name_the_holder`, `held_lock_json_names_holder_and_counts`, `held_lock_of_unnamed_project_makes_wip_unknown`, `two_held_locks_of_unnamed_project_in_json`, `pending_lists_unnamed_project_holding_a_lock`, `failed_listing_fails_closed`, `failed_listing_keeps_running_entry_and_unknown_project_wip` and `failed_listing_with_unread_project_keeps_its_text`. These three are controls and still pass: `released_lock_counts_nothing`, `held_lock_of_now_entry_counts_once` and `queue_line_for_unnamed_project_is_unchanged`. The reproduction prints the observed text again.
````

## Limits and open points for later items (not tested here)

- Item docs this item supersedes, by reference (they are not edited):
  - item 030, Limits, the bullet "The view and the loop": its first sentence (the loop passes the held item locks as extra ids and `orq status` does not) no longer holds. Its second sentence (the view passes no `started_here`) still holds.
  - item 030, Status choice 5's last sentence ("which `orq status` does not (Limits)"): no longer holds.
  - item 036, line 55 ("it still passes no extra ids") and fact 2's last sentence ("`status_view` plans with … no extra ids"): `orq status` now passes the held item locks. It still passes no `started_here`, so the loop still renders its own plan's reasons.
- The view's `started_here` stays as it is (item 030's Limits): `orq status` shows `can start` for an item this queue ran and will not run again.
- The decision "the listing failed, so plan unread and keep `tool(&e)`" is still written twice: in the loop (`QueueLoop::plan`, `listing_works`) and in `queue_view` with `status_view_locks_unlisted`. Both use the same detail and `plan_queue_failing_closed`, and criterion 10 ties the two texts. A later item (area `queue`) may give both one core helper.
- `orq pending` for a project the file does not name uses item 053's `project_unread` text, whose `next` says "a project of the file" (Choices 4). A later item (area `pending`) may give that entry its own `next`: wait for the run to end, or name the project in the file again.
- `orq pending` lists nothing for a failed listing; `orq status` says it. A later item (area `pending`) may add a file-level entry, as it does for a project.
- One unprobeable entry under `items/` fails the whole listing (fact 6), in the loop and now in the view. A later item may skip or report such an entry by name instead; it changes `ItemLockFiles::held_items` (area `journal`).
- The view now probes every lock file under `items/` once to list it, and each held one once more to gather it. Each probe holds a shared `flock` for one read, as item 028's probes do; a run whose item lock take meets one waits it out as item 035 says. The window grows with the number of lock files, not with the number of entries. Not measured beyond the cases above.
- A lock held by a run of a project the file does not name keeps the view at `?` until that run ends or the file names the project again, as it keeps the queue from starting fresh items (item 036 fact 1).
- Files shared with items in flight: `crates/orq-cli/src/main.rs` is also edited by item 055 (`signal`), whose area does not overlap this item's, so the queue may run the two side by side and the second to merge rebases. When this item was drafted, the drafts of items 060 (`worktree`), 061 (`base`) and 063 (`stderr`) also named `main.rs`, 060 and 061 named `crates/orq-core/src/status.rs`, and 063 named `crates/orq-cli/src/pending.rs`; the same holds for them. Items 054 and 057 share `cli` and run before or after this item, never beside it. Every escape item adds a row at the end of `docs/escapes/README.md` in its own docs commit on main; on a conflict, keep both rows.
- The notes repository's escapes table and planned-items table get this item's number and, after the merge, its sha. The orchestrating session does that, outside this repository.
- Live check: none needed. The change reads local lock files and planning is pure; the tests hold real `flock` locks and run the real binary with fakes, and no outside system is involved.

## Frozen interface

Added to `orq-core` (`crates/orq-core/src/status.rs`, exported by `pub use status::*`). The tests do not call them; the GREEN adds them with exactly these signatures, and criterion 13 checks they exist and carry the rule:

```rust
/// Item 064: the problem of a project the queue file does not name while it holds the item
/// locks of `ids` (item 030's text, moved from `orq-cli` unchanged).
pub fn unlisted_problem(ids: &[&str]) -> String;

/// Item 064: the view of such a project: empty path, limit 0, each id (sorted, deduplicated)
/// with its item-lock probe through `locks.probe`, and `unlisted_problem` of those ids.
/// It calls nothing but `locks.probe`.
pub fn gather_unlisted(name: &str, ids: &[&str], locks: &dyn ItemLocks) -> ProjectView;

/// Item 064: `status_view` when the held item locks cannot be listed: work in progress
/// unknown, overall and per project, and an entry held by the overall limit waits with
/// reason `overall_unknown`.
pub fn status_view_locks_unlisted(
    spec: &QueueSpec,
    projects: &[ProjectView],
    sessions: &[SlotState],
    runners: &[SlotState],
    error: &ToolError,
) -> StatusView;

impl StatusView {
    /// Item 064: why the held item locks cannot be listed; `None` from `status_view`.
    pub fn item_locks_error(&self) -> Option<&str>;
}
```

`ProjectView` gains a private field `unlisted: bool` (no public accessor). Unchanged, exactly as on main: `status_view`, `gather_project`, `StatusPorts::new`, `ItemLocks`, `queue_facts_of`, `QueueFacts`, `ItemLockList`, `ItemLockFiles::new`, `pending_view`.

The binary, unchanged in its commands, flags, usage lines and exit codes: `orq status <file> [--json]`, `orq pending <file> [--json]` and `orq queue <file> [--once]`, each exit 0 on the cases below, nothing on stderr. The new texts, exactly:
- the project line of a project the file does not name: `project <name>: cannot be read: the queue file does not name it, but it holds the item lock of item <id>, so its work in progress cannot be gathered`, and with several ids `… the item lock of items <id>, <id>, so …`;
- the line after `limits:` when the listing fails: `item locks cannot be listed: <detail>`, where `<detail>` is the queue's (`item lock failed: cannot read <path>: not a regular file` for a folder at a lock path);
- a readable project's line when the listing fails: `project <name> <path>: work in progress ? of <allowed>`, then `: <id> (<areas>), …` when items of it are in progress; its JSON `wip.used` is null;
- the entry text then: `waits: overall work in progress unknown, item locks cannot be listed`, JSON reason `overall_unknown`;
- the JSON key `"item_locks_error"` at the top level of `orq status --json`: that `<detail>`, or null.

Every other text is an existing one: `waits: shares the whole project with item <id>`, `waits: shares area <area> with item <id>`, `waits: overall work in progress unknown, project <name> cannot be read`, `waits: project <name> cannot be read`, `running (pid <pid>)`, the `project_unread` entry of `orq pending` and the queue's lines.

## Acceptance criteria (countable)

Criteria 1 to 12 are each one `#[test]` function in one new file, `crates/orq-cli/tests/status_held_locks.rs`, with the name given. Criterion 13 has no test: the RED writes no test that reads `docs/`; the orchestrating session runs its commands. "Fails at the base" marks a case that must fail before the GREEN (measured at 7e3ea91 and dfec887, which have the same code); "control" marks a case that passes before and after.

### The test file

Its helpers come from `status.rs` and `queue_wait_lines.rs` and keep only what this file uses (clippy runs with `-D warnings`). It uses `#[path = "fixtures/run_support.rs"] mod support;` (`Case`, `quote`, `text`) and `serde_json`.

- `Fixture::new(name)`: `Case::new(name)` with names prefixed `064-`; `p1 = <root>/p1` a git checkout (`Case::init_at`) with `.shipcraft.toml` from `fixtures/shipcraft.toml` and `README.md`, committed; `p2 = <root>/p2` (not created); the folders `<root>/queues` and `<root>/tmp`; `q = <root>/queues/q.toml`; `f = <root>/queues/q.toml.orq`. It writes `<root>/bin/git`, `#!/bin/sh` then `exec <Case's git program> "$@"` (as `status.rs`), and `<root>/bin/shipcraft`, `gh`, `codex` and `claude`, each `#!/bin/sh` that appends its name and a newline to `<root>/ran`, then exits 97. All mode 755.
- `item(id, area)`: writes `docs/items/item-<id>-w.md` in `p1` as `# Item <id>: w\n\nArea: <area>\n` and commits it.
- `queue(wip, now)`: writes `q` as `[limits]\nwip = <wip>\n[projects.p1]\npath = <p1 as JSON>\n[queue]\nnow = <now as JSON>\n`.
- `hold(project, id, areas) -> File`: creates `<f>/items`, writes `<f>/items/<project>-<id>.lock` as the JSON line `{"v":1,"pid":4242,"project":<project>,"id":<id>,"areas":<areas>,"since":"2026-12-06T14:03:07.120Z"}` and a newline, opens it read and write, takes `File::try_lock` (it must succeed) and returns the file; the lock is held until it is dropped. Each case binds every returned `File` to a named variable (`let _held_950 = f.hold(..);`), never `let _ =`, and keeps it alive until the last command of the case has run.
- `orq(args) -> Output`: runs `env!("CARGO_BIN_EXE_orq")` through `Case::clean_command(<bin>, <root>/queues)` with `PATH` set to `<root>/bin:/usr/bin:/bin`, `TMPDIR` to `<root>/tmp`, and `ORQ_SESSION` removed, then `args`. It spawns the command with stdout and stderr piped and polls `try_wait` every 50 ms. After 30 s it kills the child and panics with `timeout orq <args>`. Otherwise it returns the `Output`.
- `<Q>` is `q`'s display, `<P1>` is `p1`'s, `<P2>` is `p2`'s, `<F>` is `f`'s. `SB` is `stale base: not checked; orq status never fetches`. `D` is `item lock failed: cannot read <F>/items/p1-950.lock: not a regular file`. `DONE` is `orq queue: done (--once): every child this orq queue started has ended`. `NONE` is the two lines `orq pending of <Q>` and `pending: 0 waiting for a person; orq status <Q> shows the rest`.

Every case asserts, for every command it runs: exit 0 and empty stderr. At its end, `<root>/ran` does not exist (no fake ran, so nothing started). "The text is" means stdout's lines equal the lines given, in order.

### `orq status`, an item not in the file, in a listed project

1. `held_lock_of_item_not_in_file_holds_whole_project` (D7 case B). `item("001", "cli")`, `queue(1, ["p1 001"])`, `hold("p1", "950", "*")`. `orq status <Q>`: the text is `orq status of <Q>`, `limits: work in progress 1 of 1, sessions 0 of 2, runners 0 of 1`, `project p1 <P1>: work in progress 1 of 2: 950 (*)`, `now p1 001: waits: shares the whole project with item 950; areas cli`, `SB`. Then, with the lock still held, `orq queue <Q> --once`: the text is `orq queue: p1 001 waits: shares the whole project with item 950` and `DONE`. Then `orq pending <Q>`: the text is `NONE`. Fails at the base.
2. `held_lock_areas_count_and_name_the_holder` (boundary of 1: areas). `item("001", "cli")`, `item("002", "docs")`, `queue(2, ["p1 001", "p1 002"])`, `hold("p1", "950", "docs")`. `orq status <Q>`: the text is `orq status of <Q>`, `limits: work in progress 1 of 2, sessions 0 of 2, runners 0 of 1`, `project p1 <P1>: work in progress 1 of 2: 950 (docs)`, `now p1 001: can start (fresh); areas cli`, `now p1 002: waits: shares area docs with item 950; areas docs`, `SB`. Only `orq status` runs. Fails at the base.
3. `held_lock_json_names_holder_and_counts` (boundary of 1: the JSON). The facts of 1. `orq status <Q> --json`, parsed: `limits.wip` is `{"used": 1, "allowed": 1}`; `projects` has one element, whose `in_progress` is `["950"]` and `wip.used` 1; its `items` hold ids `001` and `950`, and item 950's `item_lock.held` is true and `item_lock.pid` 4242; `entries[0]` has `state` `waits`, `reason` `area_held`, `holder` `950`, `area` `*` and `text` `waits: shares the whole project with item 950`; `item_locks_error` is null (the key is present). Fails at the base.
4. `released_lock_counts_nothing` (control, boundary of 1 to 3). The facts of 1, but the case does not call `hold`: it creates `<F>/items` (`create_dir_all`) and writes `<F>/items/p1-950.lock` with `hold`'s holder line, never locked. `orq status <Q>`: the text is `orq status of <Q>`, `limits: work in progress 0 of 1, sessions 0 of 2, runners 0 of 1`, `project p1 <P1>: work in progress 0 of 2`, `now p1 001: can start (fresh); areas cli`, `SB`. `orq status <Q> --json`: the item ids of `projects[0].items` are exactly `["001"]`.
5. `held_lock_of_now_entry_counts_once` (control, boundary of 1). `item("001", "cli")`, `queue(1, ["p1 001"])`, `hold("p1", "001", "cli")`. `orq status <Q>`: the text is `orq status of <Q>`, `limits: work in progress 1 of 1, sessions 0 of 2, runners 0 of 1`, `project p1 <P1>: work in progress 1 of 2: 001 (cli)`, `now p1 001: running (pid 4242); areas cli`, `SB`.

### `orq status` and `orq pending`, a project the file does not name

6. `held_lock_of_unnamed_project_makes_wip_unknown` (D7 case A). `item("001", "cli")`, `queue(1, ["p1 001"])`, `hold("p9", "950", "*")`. `orq status <Q>`: the text is `orq status of <Q>`, `limits: work in progress ? of 1, sessions 0 of 2, runners 0 of 1`, `project p1 <P1>: work in progress 0 of 2`, `project p9: cannot be read: the queue file does not name it, but it holds the item lock of item 950, so its work in progress cannot be gathered`, `now p1 001: waits: overall work in progress unknown, project p9 cannot be read; areas cli`, `SB`. Fails at the base.
7. `two_held_locks_of_unnamed_project_in_json` (boundary of 6: several ids, and the JSON). The facts of 6 plus `hold("p9", "951", "*")`. `orq status <Q>`: its fourth line is `project p9: cannot be read: the queue file does not name it, but it holds the item lock of items 950, 951, so its work in progress cannot be gathered`. `orq status <Q> --json`, parsed: `limits.wip.used` is null; `item_locks_error` is null (the key is present); `projects` has two elements; `projects[1]` has `name` `p9`, `path` `""`, that `problem` text, `stale_base` `not_checked`, `wip` `{"used": null, "allowed": 0}`, `in_progress` `[]`, and `items` with ids `950` and `951` in that order; each of those items has every key of item 028's item table (`id`, `areas`, `held_areas`, `item_file_error`, `worktree`, `old_layout`, `branches`, `item_lock`, `item_lock_error`, `run_lock`, `run_lock_error`, `last_row`), with `areas` `*`, `worktree` null and `item_lock.held` true; `entries[0]` has `reason` `overall_unknown` and `text` `waits: overall work in progress unknown, project p9 cannot be read`. Fails at the base.
8. `queue_line_for_unnamed_project_is_unchanged` (control: the moved text). The facts of 6. `orq queue <Q> --once`: the text is `orq queue: project p9 cannot be read: the queue file does not name it, but it holds the item lock of item 950, so its work in progress cannot be gathered; nothing fresh starts while it cannot` and `DONE`.
9. `pending_lists_unnamed_project_holding_a_lock` (D7 case A in `orq pending`). The facts of 6. `orq pending <Q>`: the text is `orq pending of <Q>`, `p9/project_unread: cannot be read: the queue file does not name it, but it holds the item lock of item 950, so its work in progress cannot be gathered`, `  next: fix what the line above says; while a project of the file cannot be read, nothing fresh starts in any project of the file`, `pending: 1 waiting for a person; orq status <Q> shows the rest`. Fails at the base.

### `orq status`, a listing that fails

10. `failed_listing_fails_closed` (ordinary). `item("001", "cli")`, `queue(1, ["p1 001"])`, and `<F>/items/p1-950.lock` is a folder (`create_dir_all`). `orq queue <Q> --once`: the text is `orq queue: item locks cannot be listed: ` + `D` + `; nothing fresh starts and this orq queue does not end while they cannot` and `DONE` (a control of the queue). `orq status <Q>`: the text is `orq status of <Q>`, `limits: work in progress ? of 1, sessions 0 of 2, runners 0 of 1`, `item locks cannot be listed: ` + `D`, `project p1 <P1>: work in progress ? of 2`, `now p1 001: waits: overall work in progress unknown, item locks cannot be listed; areas cli`, `SB`. `orq status <Q> --json`, parsed: `item_locks_error` is `D`, `limits.wip.used` is null, `projects[0].wip.used` is null, and `entries[0]` has `state` `waits`, `reason` `overall_unknown` and that text. `orq pending <Q>`: the text is `NONE`. Fails at the base.
11. `failed_listing_keeps_running_entry_and_unknown_project_wip` (boundary of 10: a running entry and a known held item). `item("001", "cli")`, `item("002", "docs")`, `queue(2, ["p1 001", "p1 002"])`, `hold("p1", "001", "cli")`, then `<F>/items/p1-950.lock` is a folder. `orq status <Q>`: the text is `orq status of <Q>`, `limits: work in progress ? of 2, sessions 0 of 2, runners 0 of 1`, `item locks cannot be listed: ` + `D`, `project p1 <P1>: work in progress ? of 2: 001 (cli)`, `now p1 001: running (pid 4242); areas cli`, `now p1 002: waits: overall work in progress unknown, item locks cannot be listed; areas docs`, `SB`. `orq status <Q> --json`, parsed: `limits.wip.used` and `projects[0].wip.used` are null, `projects[0].in_progress` is `["001"]`, `entries[0].state` is `running`, and `entries[1]` has `reason` `overall_unknown`. Fails at the base.
12. `failed_listing_with_unread_project_keeps_its_text` (boundary of 10: item 028's text wins). `item("001", "cli")`; `p2` is created as a plain folder (not a git checkout); `q` is written as `queue(1, ["p1 001", "p2 951"])`'s text followed by `[projects.p2]\npath = <P2 as JSON>\n`; `<F>/items/p1-950.lock` is a folder. `orq status <Q>`: stdout has 8 lines: `orq status of <Q>`, `limits: work in progress ? of 1, sessions 0 of 2, runners 0 of 1`, `item locks cannot be listed: ` + `D`, `project p1 <P1>: work in progress ? of 2`, then a line that starts with `project p2 <P2>: cannot be read: git rev-parse failed: <P2> is not the top folder of a git checkout: `, then `now p1 001: waits: overall work in progress unknown, project p2 cannot be read; areas cli`, `now p2 951: waits: project p2 cannot be read`, `SB`. `orq status <Q> --json`, parsed: `item_locks_error` is `D` and `entries[0]` has `reason` `overall_unknown`. `orq pending <Q> --json`, parsed: the `id` of each element of `entries` is exactly `["p2/project_unread"]`. `p2` is still empty at the end. Fails at the base.

### Docs and design (no test; the orchestrating session checks them)

13. Each of these holds.
    - Before the RED, on the docs commit: `docs/escapes/D7-poc057.md` equals, byte for byte (`diff`), its block under Docs (with choice 8's sha); ``grep -c '^| \[D7-poc057\](D7-poc057.md): ' docs/escapes/README.md`` prints 1 and that line equals the row under Docs; `git diff HEAD^ -- docs/escapes/README.md` shows that row and the one changed paragraph line only; `grep -rnE '/Users/|/home/|/private/|/var/folders/|/tmp/|~/' docs/escapes/D7-poc057.md` prints nothing; the record's script, run against a build of the pre-fix sha, printed exactly the block under "Observed at the pre-fix sha" (choice 8: if the build or the script cannot run, the session stops and reports; it never counts the check as passed).
    - On the PR's head: ``grep -c '(item 064)' docs/specs/spec-04-cli.md`` prints 2 and ``grep -c '(item 064)' docs/specs/spec-05-queue-and-limits.md`` prints 1; `git diff <merge base> -- docs/escapes` prints nothing.
    - On the PR's head, the one gathering: ``grep -c 'fn queue_view' crates/orq-cli/src/main.rs`` prints 1 (the name the record quotes); ``grep -rn 'does not name it, but it holds the item lock' crates/*/src`` prints one line, in `crates/orq-core/src/status.rs`; ``grep -n 'gather_queue(&spec, &\[\])' crates/orq-cli/src/main.rs crates/orq-cli/src/pending.rs`` prints nothing; ``grep -c 'pub fn unlisted_problem\|pub fn gather_unlisted\|pub fn status_view_locks_unlisted\|pub fn item_locks_error' crates/orq-core/src/status.rs`` prints 4.

    A missing spec sentence does not reopen the GREEN (it makes one commit, and `orq run` refuses commits after the lock closed). The orchestrating session adds it on main after the merge as a docs-only commit (AGENTS.md's mechanical lane), and the PR notes it. A failed design check is a Blocking review finding: the orchestrating session does not merge and reports it to the owner.

### Locked cases the change could affect

None changes, and none is expected to fail (facts 5 and 8):
- `crates/orq-cli/tests/status.rs` (item 028), all 14 cases, in particular `repeated_text_and_json_keep_every_path_unchanged_and_never_fetch` (a held lock of an entry; nothing written, twice the same output), `json_walks_every_schema_table_and_preserves_unknown_counts_and_discovered_items` (the schema table permits the new top-level key), `disjoint_areas_start_while_overlap_waits_without_creating_queue_folder` (a missing `items` folder lists nothing and creates nothing), `run_locks_discover_items_and_slot_holders_are_shown` and `a_plain_folder_is_shown_and_makes_overall_work_in_progress_unknown` (item 028's unread texts; the listing works there, so p1's count stays a number).
- `crates/orq-cli/tests/status_card.rs`, `status_stale_base.rs` (items 052 and 031).
- `crates/orq-cli/tests/pending.rs` (item 053), all 13 cases, `p2/project_unread` among them.
- `crates/orq-cli/tests/queue.rs`, `queue_wait_lines.rs` (`held_area_wait_prints_after_independent_start_with_real_locks`), `queue_card.rs`, `queue_restart.rs`, `queue_resume.rs`, `queue_slots.rs`, `queue_stale_base.rs`, `queue_signals.rs` (items 030 to 036 and 052): the loop's gathering changes shape, not result. Tests 20 and 21 of `queue.rs` and `queue_wait_lines.rs` hold a lock of an item not in the file and run `orq queue` only; the moved orphan text gives the same `with_problem` order through `queue_facts_of`.
- `crates/orq-core/tests/status_view.rs`, `status_base.rs`, `status_card.rs`, `draft_rows_readers.rs`: they call `status_view` and `gather_project`, whose signatures and results do not change (no core test has a pathless project with a problem line asserted; the `unlisted` flag is false there).
- `crates/orq-core/tests/queue_loop.rs`, `queue_stop.rs`, `queue_wait_lines.rs`, `queue_stale_base.rs`: fake `QueueFacts`; the trait and `QueueFactsRead` do not change.
- `crates/orq-adapter-item-files/tests/item_areas.rs` (item 023 criterion 10), `item_card.rs` and `item_shipped_fix.rs` load every `docs/items/*.md`, this file among them (they pass, fact 5): its `Area:` line names valid areas and its `Fixes release:` line a well-formed tag. Whether the tag exists is checked when `orq run` starts the RED (item 040).
- `orq-arch`'s blueprint case: no crate and no dependency is added.

Which case is which rule's boundary (red.md's "two cases per rule"):
- "a held lock of an item not in the file counts in its project, with its areas and holder": criterion 1 (ordinary), 2 and 3 (boundaries), 4 and 5 (controls: not held, and an entry's own lock);
- "a held lock of a project the file does not name makes the view fail closed, with the loop's text": criterion 6 (ordinary), 7 (boundary), 8 (control of the moved text), 9 (`orq pending`);
- "a listing that fails makes the view fail closed": criterion 10 (ordinary; it also holds the queue's line as a control and `orq pending`), 11 (boundary: a running entry stays running, and a project's count is `?` with its known item listed), 12 (boundary: an unread project's text wins, and `orq pending` lists only that project).

## Expected size

12 new test cases (criteria 1 to 12, one function each), at most 12. No locked case changes. Nine fail at the base (criteria 1, 2, 3, 6, 7, 9, 10, 11 and 12); three are controls (4, 5 and 8).

Lines, predicted from the first measured change (121 lines added and 41 removed, after `cargo fmt`) plus review's changes:
- product code: about 100 lines in `crates/orq-core/src/status.rs` (`unlisted_problem`, `gather_unlisted`, the `unlisted` flag, `status_view_locks_unlisted` and its private body, `item_locks_error`, `project_wip_used`'s unknown case, the three text-view changes, the `overall_unknown` arm; criteria 1 to 12), about 70 in `crates/orq-cli/src/main.rs` (`queue_view`, `gather_projects`, `GatheredFacts::gather`, the JSON key; criteria 1 to 12), about 5 in `crates/orq-cli/src/pending.rs` (criteria 9, 10 and 12); about 175 in all;
- tests: about 160 lines of helpers (the bounded `orq` helper among them) and about 270 for the twelve cases, about 430 in `status_held_locks.rs`;
- docs in the PR: 3 sentences in the specs (criterion 13). The docs commit before the RED adds about 150 lines of Markdown in `docs/escapes/` (not product code, not in the PR).

About 610 lines in the PR, about 880 at 1.44x, under the 1,000-line split rule. If the RED cannot cover a criterion within 12 cases, it stops before `shipcraft red` and reports.
