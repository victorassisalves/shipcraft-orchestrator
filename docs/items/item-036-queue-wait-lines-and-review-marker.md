# Item 036: the queue's wait lines and `ORQ_SESSION` on `shipcraft pr` (0.2 Flow)

Area: queue, shipcraft

`orq queue` prints one line when a Now entry waits for an area or a fact, with the reason text `orq status` uses, and prints it again only when that text changes. `shipcraft pr` runs with `ORQ_SESSION=<item id>`, so the review session it starts carries the marker.

Status: draft by Claude for the RED, revised after four reviews (contract, testability, interface, failure modes) and a fifth that dropped a third part (held item locks of projects the file does not name; Limits). Victor delegated the delivery of the 0.2 items autonomously. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: no split. 15 criteria, at most 19 cases (17 new, 2 changed), within the 24 the task allows.
- choice 2: the wait lines are on only through a new builder, `QueuePorts::with_wait_lines()`. Without it, `queue_loop` prints no wait line, so none of the 31 core cases of items 030 to 032 changes. `orq queue` turns it on.
- choice 3: a wait line is printed for a Now entry whose state is `Waits(r)` with `r` an area, no facts or an unknown project. A limit wait prints no line. This goes against spec-05, which names "a limit" among the reasons the queue states, and against the task's lean ("probably one line"). The reason: a summary line would change two more locked binary cases whose signal timing was not measured for it (open decision (a) gives the line as written). The GREEN records the deviation in spec-05. A wait for a person prints no line (open decision (b)). No line is printed while the plan fails closed.
- choice 4: the text is a new pure core function, `wait_reason_text(&WaitReason)`, which `orq status`'s entry text calls too. The line is `orq queue: <project> <item> <text>`.
- choice 5: one kept text per entry, as item 031 keeps one per project (`kept[p]`). A line prints only when the text differs, never again at a 30 s tick. The text is forgotten when the entry starts, leaves Now or stops printing a line (for example a limit wait). While the plan fails closed, nothing prints and nothing kept changes, as in item 031.
- choice 6: `ShipcraftCli` gains `with_session_marker(name, value)`. Only `shipcraft pr` gets the variable. `shipcraft status` and `shipcraft red` keep orq's own environment: they start no agent session. `orq run` passes `SESSION_MARKER` and the `session_item` it already gives `AgentCli` (item 029).
- choice 7: the live check that item 029 choice 5 and item 030 open decision (b) asked for was run (fact 3). Shipcraft 2.97.0 passes `ORQ_SESSION` from `shipcraft pr`'s environment to its review agent (codex and claude), to its local CI and to `gh`. So option (a) of item 029 choice 5 holds. spec-05 criterion 27 then covers the review session by that live fact; the tests pin only the `shipcraft pr` child.
- choice 8: two locked cases change in place, under their own names (criteria 14 and 15). Item 032 choice 9 is the precedent. "Additive only" holds for the interface.
- choice 9: the RED runs a plain `shipcraft red`. Both parts are planned features that no release shipped, so items 034 and 035's rule (released behavior fixed means `--fix`) does not apply. The two changed locked cases add a line that did not exist; they fix no shipped defect. The held-lock refinement, which would have changed behavior v0.7.0 shipped (fact 1), is out of this item.

Open decisions for Victor, raised in the PR:
- (a) choice 3, limit waits, a deviation from spec-05. They print no line. A limit wait clears by itself at the next end line, which the queue prints, and `orq status` shows it. The alternative, as written: one summary line `orq queue: <n> Now items wait for a work-in-progress limit; orq status <file> names them`, kept as one text, printed when `<n>` changes and forgotten at 0. It would change two more locked cases (fact 8: `two_children_survive_invalid_file_and_queue_group_interrupt_without_starting_third` in `queue.rs` and `interrupt_leaves_children_alive_and_restart_adopts_them` in `queue_signals.rs`), and criteria 3 and 6 here. spec-05's note in Docs would then name limits too. One line per entry is worse: the limit texts carry `<used> of <allowed>`, so each entry would print again at every start and end. Victor picks.
- (b) choice 3, waits for a person. They print no line. spec-05 gives that reason to `orq status` ("An item that waits for a person stays in Now until the person acts; `orq status <file>` names the reason"), and the done line names `orq status`. Some of their texts need a project view (the branch names), which the loop does not keep. Not measured: which locked cases a line would change.
- (c) choice 6, the other effects of the marker. Local CI and `gh`, which `shipcraft pr` runs, also get `ORQ_SESSION=<id>` (fact 3). So this project's suite runs with the variable set in local CI. Every locked case that starts `orq queue` removes it (fact 9), and the whole suite passed with it set (fact 8).
- (d) the Area line is `queue, shipcraft` as the task fixed it, though `orq-cli`'s `main.rs` changes too (the builder calls and `Settings`), as item 030's open decision (g).
- (e) choice 2, a builder with no port. `with_wait_lines()` takes no argument, unlike item 031's and 032's builders. Every entry that runs `queue_loop` must call it: today `orq queue`, later a board or an MCP entry (ADR-004). Off exists only so the locked core cases of items 030 to 032 keep their exact lines. The other option, wait lines always on, would change most of those 31 cases, whose fixture `s3` has a waiting Now entry.

The file is `docs/items/item-036-queue-wait-lines-and-review-marker.md`, so the branch is `item/036-queue-wait-lines-and-review-marker`.

Sources. From spec-05 (the queue, limits and area lock, 0.2 Flow): "When the first Now item cannot start, because of an area, a limit or a fact, the queue starts the next item that can. It does not start the blocked one, and it says why that one waits", its note from items 030 and 031 after it, its line on `ORQ_SESSION` and the review session, its line "An item that waits for a person stays in Now until the person acts", and its criterion 27. Also:
- spec-04: exit codes, the `orq queue` lines ("Its lines, on stdout") and the `orq status` lines;
- ADR-004 (ports and adapters) and ADR-009 (orq never merges);
- item 022: `plan_queue` and its steps 10 to 14;
- item 027: the item lock and its file name `<project>-<id>.lock`;
- item 028: `status_view`, `status_entry`, the entry texts and their reasons;
- item 029: `SESSION_MARKER`, `with_item`, its choice 5, its Limits and its test hygiene;
- item 030: `queue_loop`, its plan steps, its lines, `QueuePorts`, `ItemLockList`, the fixtures of `queue_loop.rs` and `queue.rs`, its choice 11 and its open decisions (b) and (c);
- item 031: steps 2a and 3a, the `S`, `U`, `V` and `N` lines, and the kept-text rule `kept[p]`;
- item 032: the stop checks, its changed locked case (choice 9);
- items 034 and 035: when the RED runs `--fix`.

Items 001 to 035 are merged on main at 936b829 (v0.10.0). This item builds on that main.

Today only `orq status <file>` says why a Now item waits, except for the stale base. The review session that `shipcraft pr` starts carries no marker, so spec-05 records it as exempt. This item closes those two leftovers of item 030 (its open decisions (b) and (c)), which no item owns.

## Discovery card

- Problem:
  - A person who runs `orq queue` sees a start line for a later Now item and no word on why an earlier one, which shares an area with a running item, did not start. They must run `orq status` in another terminal, and its view has no `started_here` and no held-lock extras, so it can disagree with the loop (item 030's Limits). A Now item that waits for a limit stays silent after this item too (choice 3).
  - spec-05 criterion 27 says every agent session gets `ORQ_SESSION`. The review session is the one exception, recorded until a live check.
- Success signal, with the real binary, real git, real locks and a fake `shipcraft`:
  - with a held item lock `p1/950` on area `a`, and Now items `901` (area `a`) and `902` (area `b`), `orq queue <Q> --once` prints the start line of `902`, then `orq queue: p1 901 waits: shares area a with item 950`, then the end line and the done line;
  - `orq run <project> 002` with `ORQ_SESSION=outer-marker` runs `shipcraft pr` with `ORQ_SESSION=002`, and `shipcraft status` and `shipcraft red` with `outer-marker`.
- Out of this item:
  - lines for limit waits and waits for a person (open decisions (a) and (b));
  - a wait line in `orq status` (it already shows every reason);
  - the spawn gap (item 032's open decision (b)), the fetch timeout (item 031's open decision (b));
  - `orq status` seeing held locks that are not entries (item 030's Limits): it still passes no extra ids;
  - held item locks of projects the file does not name: item 030's merged rule stays as it is (fact 1, Limits).
- Process:
  - The RED writes four new test files: `crates/orq-core/tests/queue_wait_lines.rs`, `crates/orq-adapter-shipcraft/tests/shipcraft_session_marker.rs`, `crates/orq-cli/tests/run_pr_session_marker.rs` and `crates/orq-cli/tests/queue_wait_lines.rs`, and changes two locked cases in place (criteria 14 and 15).
  - Stubs: `wait_reason_text(_reason: &WaitReason) -> Option<String>` in `crates/orq-core/src/status.rs`, returning `None`; `QueuePorts::with_wait_lines` returning `self`; `ShipcraftCli::with_session_marker` returning `self`, its arguments named `_name` and `_value`. The stubs add no field: a private field that nothing reads fails `clippy -D warnings`. The RED changes nothing else in `src`.
  - The RED changes no `Cargo.toml`, `Cargo.lock` or `architecture/blueprint.toml`. It runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`, then a plain `shipcraft red` (choice 9), and commits the tests, the stubs and the lock in one commit.
  - The GREEN writes the docs (Behavior, "Docs") and makes one commit.

## Measured for this item

Checked on 2026-12-08 (UTC) on macOS 27.2.1 with git 2.54.0, rustc and cargo 1.99.1 and shipcraft 2.97.0 (db70f608245d). Main is at 936b829. Nothing ran in the real checkout but reads, `shipcraft --version` and one locked case (fact 12). Facts 3 and 4 ran in a throwaway repository with a local bare `origin` and fakes on `PATH`. Facts 7, 8 and 10 ran in a scratch copy of the tracked files (`git archive`) with a scratch implementation of the first draft of this item, in its own target folder. That draft also had a third part, since dropped (fact 1), so those facts were measured with it. All of it was deleted afterwards. No real agent, `gh` or GitHub call ran.

1. The merged orphan rule. Item 030's GREEN added it as commit e1f7cf3 ("Review round 1, Blocking 1") on `item/030-queue-loop`; it was squashed into 254745e (#42), and `git tag --contains 254745e` lists `shipcraft-orchestrator-v0.7.0` to `v0.10.0`. So v0.7.0 shipped it. It lives in `crates/orq-cli/src/main.rs`, in `GatheredFacts::gather` (lines 1171 to 1197), not in `queue_loop.rs` or `status.rs`. For each held `(p, i)` whose `p` the file does not name, it adds the problem `the queue file does not name it, but it holds the item lock of item <i>, so its work in progress cannot be gathered` for `p`. So `read.unread()` is true: `plan_queue_failing_closed` plans with an overall limit of 0, the loop prints `orq queue: project <p> cannot be read: ...`, and the idle check never passes while the lock is held. Item 030's doc does not describe it. `grep` finds the text in no test file. This item keeps it as it is. Since item 032 a stopped queue leaves its children running, so after a stop, a project rename in the file and a restart, this rule is what keeps an item of the new name from starting in an area that a still-running child of the old name holds. A lock that counted only toward the overall limit would make that procedure unsafe.
2. The status texts (`crates/orq-core/src/status.rs`, `status_entry`, lines 918 to 995). Each `Waits(r)` arm builds its text from `r` alone, except three: `NoFacts` and `OverallLimit` when a project cannot be read (`project_unread`, `overall_unknown`), and `StaleBase` (it names the project's path and base). `status_view` plans with no `started_here` and no extra ids, so its reasons can differ from the loop's; the loop must render its own plan's reasons.
3. The review session's environment, live. In a throwaway repository (`git init -b main`, `shipcraft init --lang other`, an `origin` that is a local bare repository, a branch with one docs commit), with `HOME`, `XDG_CONFIG_HOME` and `XDG_STATE_HOME` in the scratch folder and `PATH` = a folder of fakes, a link to git, `/usr/bin` and `/bin`. The fakes: `gh`, which recorded its arguments and environment and answered `repo view` (`viewerPermission` `WRITE`), `pr list` (`[]`), `pr create` (a PR URL), `pr view` and `api`; and `codex`, `claude` and `gemini`, which wrote `/usr/bin/env` to a file and printed a verdict. The test command wrote its environment too. `ORQ_SESSION=036 ORQ_PROBE_036=yes shipcraft pr --title t`:
   - with `[roles] review = "codex"`: Shipcraft pushed to the bare `origin`, ran local CI, then ran `codex exec --skip-git-repo-check -C <temp>/arvore -s workspace-write ...`. The fake codex recorded `ORQ_SESSION=036` and `ORQ_PROBE_036=yes`, as its only lines for those names;
   - with `review = "claude"` on a new commit: `claude -p --permission-mode bypassPermissions <prompt>` recorded the same two lines;
   - the local CI's test command and every `gh` call recorded them too;
   - the review agent's environment held no `SHIPCRAFT_*` variable, while local CI and `gh` held four (`SHIPCRAFT_JUDGE`, `SHIPCRAFT_PRODUCT_LINES`, `SHIPCRAFT_PR_LOCKS`, `SHIPCRAFT_SHAPE_WARNINGS`). So Shipcraft drops its own variables for the reviewer and passes the rest unchanged.
   - `shipcraft pr` exited 1 both times, on the fake's verdict format (`review gave no verdict (malformed verdict ...)`). That does not matter here: the agent had already run.
   The source at `~/projects/shipcraft-v2` does not contain the binary's commit (db70f608245d), so this run, not the source, is the evidence.
4. `shipcraft status` and `shipcraft red` start no agent session: `red` runs the suite and writes the lock; the RED, GREEN and fix sessions are started by orq's `AgentCli` (item 029). In `orq-adapter-shipcraft` only `status`, `red` and `pr` start a process; `ShipcraftBriefs` and `ShipcraftFix` only read files.
5. Where `orq run` builds the `ShipcraftCli` that calls `pr`: only `run_item` (`main.rs` line 389), which both paths call, the `--worktree` one (line 453, with `path` = the worktree) and the plain one (line 812). The `ShipcraftCli` at line 716 serves only `dry_run` (`shipcraft status`). `main` computes `session_item` once, at lines 749 to 752, in the project's own checkout, and gives it to `AgentCli::with_item`. `run_item` receives `&Settings` (lines 349 to 356), which has no such field today.
6. Defaults (`crates/orq-adapter-item-files/src/queue_file.rs`): a project's `wip` is 2 and `[limits] wip` is 2 when not given. So in every locked binary fixture with three Now items of one project, the third waits for `ProjectLimit { used: 2, allowed: 2 }`.
7. The criteria of the first draft were written as tests and run on the scratch implementation: all passed. Since the reviews, criteria 1, 2, 5, 8, 13 and 14 are unchanged, and 10 and 11 differ only in the marker values. Criteria 3, 4, 6, 7, 9, 15 and the path case of 12 are new or changed; they were traced by hand against `decide`, `plan`, `base_gate` and `idle` at 936b829, not run.
8. Locked cases. At 936b829 there are 683 (`#[test]` in `crates/*/tests/*.rs`). With the scratch implementation, `cargo test --workspace --locked --no-fail-fast` failed exactly 2: `held_ids_outside_now_and_unreadable_projects_block_fresh_cli_starts` (`crates/orq-cli/tests/queue.rs`) and `moving_running_now_item_to_later_retains_child_and_area_until_it_ends` (`crates/orq-cli/tests/queue_restart.rs`). The same 2 failed with `ORQ_SESSION=036` set, and no other. With limit waits printed too, one line per entry, 2 more failed: `two_children_survive_invalid_file_and_queue_group_interrupt_without_starting_third` (`queue.rs`) and `interrupt_leaves_children_alive_and_restart_adopts_them` (`queue_signals.rs`). `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings` were clean on the scratch implementation. Both failing cases pin a wait line (criteria 14 and 15); the dropped third part changed neither, so dropping it adds no failing locked case. The revisions since (nothing kept changes while the plan fails closed, the marker value from `Settings`, the dropped third part) were not run against the suite; no locked case reaches them (Locked cases below).
9. Every locked binary file that runs `orq queue` removes `ORQ_SESSION` from the child (`queue.rs`, `queue_signals.rs`, `queue_restart.rs`, `queue_resume.rs`, `queue_slots.rs`, `queue_stale_base.rs`), as item 029's hygiene asks.
10. The stubs below, in the same scratch copy with its `src` reset to 936b829 and the first draft's tests kept: `cargo clippy --workspace --locked -- -D warnings` was clean. The controls passed and every other criterion failed, criterion 15 by its 30 s `until` timeout. The copied heads of the two binary files needed `#![allow(dead_code)]` and fewer imports to pass `clippy --all-targets` (criteria 12 and 13 say so). As revised, the controls are criteria 8 and 11 and the first half of criterion 2 (Expected size).
11. `decide` (`queue.rs`, lines 594 to 700) checks the area (step 12) before the project limit (step 13) and the overall limit (step 14). `plan_queue_failing_closed` (`status.rs`, lines 119 to 133) only sets the overall limit to 0. So in a plan that fails closed, an area wait keeps its real holder, while limit waits read `allowed` 0 and an unread project's entries read `NoFacts`. A branch with no checkout (`ItemFacts::with_branch()`, step 5) is `WaitsForPerson(BranchExists)` and is not held. `QueueSpec::new` does not check that an entry's project is listed.
12. `crates/orq-adapter-item-files/tests/item_areas.rs`, which loads every file in `docs/items`, passed in the real checkout with this file present (scratch target folder, deleted afterwards).

Read for this item: AGENTS.md; spec-04 and spec-05; items 029, 030 (Status, choices, Behavior, Limits), 031 (Status, the loop, Limits), 032 (Status, the changed case, Expected size), 034 and 035 (Status); `queue_loop.rs`, `status.rs` (`status_entry`, `status_view`, `plan_queue_failing_closed`), `queue.rs` (`plan_queue`, `decide`), `orq-cli/src/main.rs` (`run_item`, `Settings`, `GatheredFacts`, `queue`), `orq-adapter-shipcraft/src/lib.rs`, `orq-adapter-journal/src/item_locks.rs`; the locked tests `queue_loop.rs`, `queue_stale_base.rs` (core and CLI), `queue.rs`, `queue_restart.rs`, `queue_signals.rs`, `queue_resume.rs`, `queue_slots.rs`, `run_pr.rs`, `run_session_marker.rs` and `shipcraft_pr.rs`. Only grepped: the roadmap, the PRD, spec-01 to 03, the ADRs, the blueprint and items 012 to 028.

Not measured: Linux; Shipcraft versions other than 2.97.0; `gemini` as the reviewer (the fake existed, no run chose it); a real `orq queue` with paid agents; which locked cases a line for a person's wait or a limit summary line would change; criterion 12 with the item given as a path.

## Choices

1. Split or not. 15 criteria, at most 19 cases. The two parts are small and touch one loop and one adapter. No split.
2. Opt-in wait lines.
   - `QueuePorts::with_wait_lines()` sets a private flag. Without it, step 2.5 (Behavior) does nothing, so the loop prints no wait line. The core cases of items 030, 031 and 032, whose fixture `s3` has `903` waiting, keep their exact lines.
   - `orq queue` calls it, so every binary run of the queue prints wait lines.
   - Rejected: always on (most core cases of items 030 to 032 would change); a line only when the first Now entry waits, as spec-05's wording could be read (a second blocked entry behind a started one would get no line, and the person asks the same question about it).
3. Which waits print.
   - Printed: `Waits(r)` of a Now entry, for `r` = `AreaHeld`, `NoFacts` or `UnknownProject`. In the binary that is mostly `AreaHeld`. `NoFacts` and `UnknownProject` reach it only through fakes, but they are facts, which spec-05 names.
   - `StartedAlready`: this queue printed the item's start and end lines, and it never starts it again (item 030 choice 7). A line would repeat that after every end.
   - `StaleBase`: item 031's `S`, `U` and `V` lines already say it, per project. So the two sets of lines never name the same wait.
   - `NotInNow`: only Now entries print.
   - `ProjectLimit` and `OverallLimit`: open decision (a).
   - Waits for a person (`WaitsForPerson`): open decision (b).
   - A plan that fails closed (`read.unread()`, or a failed listing) prints no wait line. Its notices already say why nothing fresh starts. Area reasons stay real in it, but limit and fact reasons are the closed plan's (`allowed` 0, `NoFacts` for an unread project, fact 11), and a mix would mislead.
4. One text for both views.
   - `wait_reason_text(reason)` gives the text of every reason whose text needs no project view. `orq status`'s `status_entry` calls it for those reasons, and keeps its own arms for `project_unread`, `overall_unknown` and `stale_base`. Its output does not change: item 028's locked cases pin it.
   - Drift is guarded by tests, not by the call alone: criterion 1 pins the function's texts and item 028's locked status cases pin the same strings.
   - The loop renders its own last plan, the one it spawned from (after item 031's re-plans), not a `status_view` (fact 2).
   - Rejected: carrying item 028's `ProjectView`s in `QueueFactsRead` (no printed reason reads them, and a core test could not build them without item 028's fakes).
5. When a line prints.
   - The loop keeps one text per entry, keyed by `(project, item)`, as item 031 keeps one per project. After each plan that does not fail closed, it forgets every kept entry that prints no line in that plan, then prints each entry's line when it differs from the kept one, and keeps it. So a line prints once per distinct reason, not at each tick.
   - An entry that starts, leaves Now, or waits for a reason that prints no line (a limit, a person) is forgotten, and a later wait prints again.
   - A plan that fails closed prints nothing and changes nothing kept, as item 031 keeps `kept[p]` in the cases it does not print. So a project that cannot be read for one plan does not make every wait line print again once it can. An invalid file makes no plan, so it changes nothing kept either.
6. Where the lines go. After the plan's spawns (step 2.4), so a start line comes before the line of the entry it passed over. After item 031's lines, which come before the spawns. Before item 030's idle check, so the done line or the `waiting for item locks` line comes last. No wait line prints in a plan whose spawn failed (the queue is stopping), or after a stop check in that plan returned a signal.
7. The marker on `shipcraft pr`.
   - `ShipcraftCli::with_session_marker(name, value)` stores the pair. `pr` sets `<name>=<value>` on the `shipcraft pr` command. std's `Command::env` replaces an inherited value, so the child has one line for that name. An empty value gives `1`, as item 029 choice 3 does for `AgentCli`.
   - The name comes from the caller, so `ORQ_SESSION` is still written once, in `orq-adapter-agent` (item 029 choice 6). `orq-adapter-shipcraft` may not depend on another adapter (the blueprint).
   - The value is the `session_item` that `main` already computes for `AgentCli::with_item` (fact 5), passed to `run_item` through `Settings`. `run_item` does not load the item again: on the `--worktree` path its `path` is the worktree, and two reads in two checkouts could differ. So the RED, GREEN, fix and review sessions carry one value.
   - `status` and `red` are not marked (fact 4). Rejected: marking every Shipcraft call (it would reach the commit hook's suite through `shipcraft red` for no session).
   - spec-05's exemption note is replaced (Behavior, "Docs").
8. The changed locked cases. Both pin the exact stdout of a run in which a Now entry waits for an area. Each keeps its name, fixtures and other checks. The hook allows an in-place change of a test whose lock is closed (item 007 fact 1, as item 032 choice 9 used).
9. Where the code lives. Core: `wait_reason_text` in `status.rs`; the flag and step 2.5 in `queue_loop.rs`, which already calls `crate::status::tool`. Adapter: `with_session_marker` in `orq-adapter-shipcraft`. CLI: the two builder calls and a private `Settings` field in `main.rs`; `GatheredFacts::gather` does not change (fact 1). No new crate or dependency.

## Behavior

`F`, `D`, `tool(e)` and the path rules are item 030's. `clean(x)` drops control characters but tab, as item 030's lines do.

### `wait_reason_text` (`orq-core`, pure)

The match is exhaustive, with no wildcard arm. The item that adds a `WaitReason` variant must add its arm here, so it decides the text.
- `NoFacts`: `waits: no facts`
- `OverallLimit { used, allowed }`: `waits: overall limit, <used> of <allowed> in progress`
- `UnknownProject`: `waits: unknown project`
- `NotInNow`: `waits: not in Now`
- `StartedAlready`: `waits: started already`
- `AreaHeld { holder, area }`: `waits: shares the whole project with item <holder>` when `area` is `*`, else `waits: shares area <area> with item <holder>`
- `ProjectLimit { used, allowed }`: `waits: project limit, <used> of <allowed> in progress`
- `StaleBase`: `None`.

`status_entry` uses it for each `Waits(r)` arm it does not keep: it keeps `NoFacts` with an unread project (both its arms), `OverallLimit` with `first_unread`, and `StaleBase`. `orq status`'s text and JSON do not change.

### The loop (`orq-core`, item 030's `queue_loop`)

Lines:
- `W(p, i, t)` = `clean("orq queue: <p> <i> <t>")`.

The loop keeps `waits`, a list of `((p, i), text)`, from its start until it returns.

In item 030's plan (its step 2), with item 031's steps 2a and 3a and item 032's stop checks unchanged:
- 2.5, after the spawns of step 2.4. It runs only when the ports were given `with_wait_lines()`, the plan was made with `unread` false, `stopping` is none, and no stop check in this plan returned a signal. It calls no stop check of its own: a signal that arrives after the last spawn check is seen by the outer loop's check (item 032). Otherwise it does nothing, and `waits` is unchanged.
  1. `now` starts empty. For each entry of the last plan (after 3a), in order, whose list is Now and whose state is `Waits(r)` with `r` = `AreaHeld`, `NoFacts` or `UnknownProject`, and `wait_reason_text(r)` = `Some(t)`: add `((p, i), W(p, i, t))` to `now`, unless `(p, i)` is already in `now`.
  2. Remove from `waits` every key that is not in `now`.
  3. For each `(k, line)` of `now`, in order: when `waits` holds `(k, line)`, nothing; else print `line`, and `waits` holds `(k, line)` for `k`.

The wait lines are never printed while stopping, since no plan runs then. With `--once`, they come only from its one plan. `queue_loop` calls no new port.

### `ShipcraftCli` (`orq-adapter-shipcraft`)

- `with_session_marker(name, value)` stores `(name, value)`, `value` replaced by `1` when empty. A later call replaces an earlier one.
- `pr` runs `shipcraft pr` as today, plus `env(name, value)` when a pair is stored. Its arguments, folder, standard input, body file and errors do not change.
- `status` and `red` never set it. Without the builder, `pr` sets nothing (today's behavior).

### The command line (`orq-cli`)

- `Settings` gains a private field `session: &'a str`. `main` sets it to the `session_item` it gives `AgentCli::with_item` (lines 749 to 752).
- `run_item` builds `ShipcraftCli::new(path).with_session_marker(SESSION_MARKER, settings.session)`. Output, refusals and exit codes do not change.
- `orq queue`'s ports gain `.with_wait_lines()` after `.with_stop(..)`.
- `GatheredFacts::gather` does not change: a held item lock of a project the file does not name still makes the plan fail closed (fact 1).

### Docs (the GREEN)

- spec-05, after "it says why that one waits": the note "Until a later item, only `orq status <file>` says it; the queue's done line names that command (item 030). The stale base is the exception: the queue prints it (item 031)." becomes "The queue prints one line for each Now entry that waits for an area or a fact, with `orq status`'s reason text, and prints it again only when the reason changes (item 036). A limit wait and a wait for a person print no line; `orq status <file>` shows them. The stale base has its own line per project (item 031)."
- spec-05, "The review session that `shipcraft pr` starts is exempt until a live check shows that Shipcraft passes its environment on: orq does not start it (item 030, item 029 choice 5)." becomes "orq sets `ORQ_SESSION=<item id>` on `shipcraft pr`, and Shipcraft 2.97.0 passes it to the review session, its local CI and `gh` (item 036, measured)."
- spec-04's `orq queue` sentence in "Commands" gains: "It prints one line when a Now entry waits for an area or a fact, when the reason changes (item 036)."
- spec-04's "Its lines, on stdout" list under `orq queue <file> [--once]` gains, after the `waits for its base` line:
  - `orq queue: <project> <id> waits: <reason>`, with `orq status`'s reason text for an area, no facts or an unknown project, printed again only when the reason changes (item 036).
- Item 030's Limits gain two lines at their end: "Review round 1 added a rule (e1f7cf3, squashed into 254745e, shipped in v0.7.0): a held item lock of a project the file does not name makes that project unreadable, so the plan fails closed and nothing fresh starts while the lock is held, even when its holder is this queue's own child." and "Since item 032 a stopped queue leaves its children running, so stopping the queue before a rename is not enough: wait until no item lock of the old name is held." Item 030's doc never named that rule, and its Limits line on a renamed project ends "A person who renames a project stops the queue first", which item 032 made too weak.
- Item 029's Limits gain one line: "`shipcraft pr` gets `ORQ_SESSION=<item id>` since item 036, and Shipcraft 2.97.0 passes it to the review session; `shipcraft status` and `shipcraft red` keep orq's own value."

### Limits and open points for later items (not tested here)

- Live check: none needed beyond fact 3, which was the one item 029 and item 030 asked for. The loop's new step is pure over item 030's ports; the binary cases run the real `orq` with a fake `shipcraft`. The first real `orq queue` after the merge shows the wait lines.
- Held item locks of projects the file does not name stay as item 030's merged rule has them (fact 1): the plan fails closed while such a lock is held, even when its holder is this queue's own child, so nothing fresh starts and no wait line prints. A later item may refine it, but it must stay safe after item 032's stop, rename and restart: it must keep the old name's areas held.
- An entry can print a new line at each plan if its reason text keeps changing, for example an area held by a different item each time. Each line is a real change.
- A wait line names the item that holds the area, not its pid or project path; `orq status` shows those.
- The marker reaches local CI and `gh` too (open decision (c)). A project whose suite starts `orq queue` must remove `ORQ_SESSION` in its tests, as this repository does (fact 9).
- A hand `orq run` with an outer `ORQ_SESSION` gives `shipcraft status` and `shipcraft red` the outer value (item 029's Limits).
- Another Shipcraft version may stop passing the variable on. Nothing checks that at run time.
- Criterion 15 accepts the wait line just before or just after `902`'s end line: a 30 s tick between the rename and that end prints it first.

## Frozen interface

```rust
// orq-core, `crates/orq-core/src/status.rs` (exported through item 028's `pub use status::*;`):

/// The text `orq status` gives an entry that waits for `reason` while every project of the
/// queue file can be read (items 028 and 036). `None` for `StaleBase`, whose text names the
/// project's path and base (item 031). The match is exhaustive: a new variant adds its arm.
pub fn wait_reason_text(reason: &WaitReason) -> Option<String>;

// orq-core, `crates/orq-core/src/queue_loop.rs`:

impl<'a> QueuePorts<'a> {
    /// Item 036: the loop prints a line when a Now entry waits for an area or a fact.
    /// Without it, `queue_loop` prints no wait line. Every entry that runs `queue_loop`
    /// (today `orq queue`) calls it; off exists only so the locked core cases of items 030
    /// to 032 keep their exact lines.
    pub fn with_wait_lines(self) -> Self;
}
// `QueuePorts` gains a private field `wait_lines: bool`, false in `new`.

// orq-adapter-shipcraft, `crates/orq-adapter-shipcraft/src/lib.rs`:

impl ShipcraftCli {
    /// Item 036: `shipcraft pr` runs with `<name>=<value>` in its environment, replacing an
    /// inherited value; an empty value gives `1`. `status` and `red` do not get it. A later
    /// call replaces an earlier one.
    pub fn with_session_marker(self, name: &str, value: &str) -> ShipcraftCli;
}
// `ShipcraftCli` gains a private field `marker: Option<(String, String)>`, `None` in
// `with_program`.

// orq-cli: no new public item; the private `Settings` gains `session: &'a str`.
```

The stubs: `wait_reason_text(_reason: &WaitReason) -> Option<String>` returns `None`; `with_wait_lines` and `with_session_marker(self, _name: &str, _value: &str)` return `self`, with no new field. Nothing else in `src` changes in the RED (fact 10).

## Acceptance criteria (countable)

Exact strings below use the helpers of the copied fixtures. `IDLE`, `ONCE`, `NEXT`, `start(p, i, kind, pid)`, `end(p, i, exit, pid)`, `spec`, `pj`, `now`, `d`, `pf`, `fail`, `resume()`, `stale(p, n)`, `only(f, kind)` and the free `run(f, sp, once, answer)` are the helpers of item 031's `crates/orq-core/tests/queue_stale_base.rs` (the first five as in item 030's `queue_loop.rs`). In `spec(es, ps, limit)`, `limit` is the overall limit, and `pj` gives each project `wip` 2. `w(p, i, t)` is `format!("orq queue: {p} {i} {t}")`. `waiting(list)` is `format!("orq queue: waiting for item locks: {list}; orq status /q/q.toml shows their holders")`. `lock(i, ar)` is `ItemFacts::new(i).with_item_lock().with_recorded_areas(Areas::named(&[ar]))`. `held(v)` turns `&[(&str, &str)]` into `Ok(Vec<(String, String)>)` for the fixture's `held` closure. "Before `t`" in a schedule means at a fixture time below `t`. The copied file `queue_stale_base.rs` already defines a function `x()`, so no new helper takes that name.

### In `orq-core`, wait lines (`crates/orq-core/tests/queue_wait_lines.rs`)

The file copies `crates/orq-core/tests/queue_stale_base.rs` from its first line up to, not including, its first `#[test]`: the fakes, `Fixture`, `FakeFetch`, `run` and the helpers, with its `#![allow(dead_code)]`. It adds `Fixture::run_waits(&self, sp, once)`, which is `Fixture::run` with `.with_wait_lines()` on the `QueuePorts`, and `run_fetch_waits(f, sp, once, answer)`, which is the file's free `run` with `.with_base_fetch(&fetch).with_wait_lines()`.

1. `wait_reason_text` gives exactly: `NoFacts` → `waits: no facts`; `OverallLimit { used: 2, allowed: 2 }` → `waits: overall limit, 2 of 2 in progress`; `UnknownProject` → `waits: unknown project`; `NotInNow` → `waits: not in Now`; `StartedAlready` → `waits: started already`; `AreaHeld { holder: "901", area: "a" }` → `waits: shares area a with item 901`; `AreaHeld { holder: "950", area: "*" }` → `waits: shares the whole project with item 950`; `ProjectLimit { used: 3, allowed: 2 }` → `waits: project limit, 3 of 2 in progress`; each as `Some`. `StaleBase` → `None`.
2. Scenario A, without and with the builder. `sp = spec(&[now("p1","901"), now("p1","902"), now("p1","903")], &[pj("p1")], 2)`; facts always `QueueFactsRead::new(vec![pf("p1", vec![d("901","a"), d("902","a"), d("903","b")])])`; ends `901` at 45 000, `903` at 50 000, `902` at 55 000, each `Code(0)`.
   - `f.run(&sp, false)` is `Ok(Idle)` with lines exactly `start("p1","901","fresh",101)`, `start("p1","903","fresh",102)`, `end("p1","901","exit 0",101)`, `start("p1","902","fresh",103)`, `end("p1","903","exit 0",102)`, `end("p1","902","exit 0",103)`, `IDLE`.
   - `f.run_waits(&sp, false)` on a fresh fixture is `Ok(Idle)` with the same lines and `w("p1","902","waits: shares area a with item 901")` right after the second start line.
   - `times("gather")` is `[0, 30000, 45000, 50000, 55000]` in both: the plan at 30 000 printed nothing new, and no line was printed for `901` or `903` once they ended (`StartedAlready`).
3. Scenario B, a new reason prints a new line, and a limit wait forgets. `sp = spec(&[now("p1","901")], &[pj("p1")], 1)`.
   - `held`: before 30 000 `held(&[("p1","950")])`; before 60 000 `held(&[("p1","951")])`; before 90 000 `held(&[("p1","960")])`; before 120 000 `held(&[("p1","950")])`; then `held(&[])`.
   - Facts: before 30 000 `QueueFactsRead::new(vec![pf("p1", vec![d("901","a"), lock("950","a")])])`; before 60 000 the same with `lock("951","a")`; before 90 000 the same with `lock("960","b")`; before 120 000 the same with `lock("950","a")`; then `QueueFactsRead::new(vec![pf("p1", vec![d("901","a")])])`.
   - Ends: `901` at 121 000, `Code(0)`.
   - `f.run_waits(&sp, false)` is `Ok(Idle)` with lines exactly `w("p1","901","waits: shares area a with item 950")`, `waiting("p1/950")`, `w("p1","901","waits: shares area a with item 951")`, `waiting("p1/951")`, `waiting("p1/960")`, `w("p1","901","waits: shares area a with item 950")`, `waiting("p1/950")`, `start("p1","901","fresh",101)`, `end("p1","901","exit 0",101)`, `IDLE`.
   - `times("gather")` is `[0, 30000, 60000, 90000, 120000, 121000]`. From 60 000 to 89 999 `901` waits `OverallLimit { used: 1, allowed: 1 }`, prints nothing and is forgotten, so the same area text prints again at 90 000.
4. Two entries, one line each. `sp = spec(&[now("p1","901"), now("p1","902")], &[pj("p1")], 2)`.
   - `held`: before 30 000 `held(&[("p1","950"), ("p1","960")])`; before 60 000 `held(&[("p1","951"), ("p1","960")])`; then `held(&[])`.
   - Facts: before 30 000 `QueueFactsRead::new(vec![pf("p1", vec![d("901","a"), d("902","b"), lock("950","a"), lock("960","b")])])`; before 60 000 the same with `lock("951","a")` in place of `lock("950","a")`; then `QueueFactsRead::new(vec![pf("p1", vec![d("901","a"), d("902","b")])])`.
   - Ends: `901` at 61 000, `902` at 62 000, `Code(0)`.
   - `f.run_waits(&sp, false)` is `Ok(Idle)` with lines exactly `w("p1","901","waits: shares area a with item 950")`, `w("p1","902","waits: shares area b with item 960")`, `waiting("p1/950, p1/960")`, `w("p1","901","waits: shares area a with item 951")`, `waiting("p1/951, p1/960")`, `start("p1","901","fresh",101)`, `start("p1","902","fresh",102)`, `end("p1","901","exit 0",101)`, `end("p1","902","exit 0",102)`, `IDLE`.
   - `times("gather")` is `[0, 30000, 60000, 61000, 62000]`. The line for `902` does not print again at 30 000.
5. Scenario C, an entry that leaves Now is forgotten. `sp = spec(&[now("p1","901")], &[pj("p1")], 2)`; `sp2 = spec(&[QueueEntry::new("p1","901",QueueList::Next)], &[pj("p1")], 2)`. The source returns `sp2` for times from 30 000 to 59 999, else `sp`. `held`: before 90 000 `held(&[("p1","950")])`, then `held(&[])`. Facts: before 90 000 `QueueFactsRead::new(vec![pf("p1", vec![d("901","a"), lock("950","a")])])`, then `QueueFactsRead::new(vec![pf("p1", vec![d("901","a")])])`. Ends: `901` at 91 000, `Code(0)`. `f.run_waits(&sp, false)` is `Ok(Idle)` with lines exactly `w("p1","901","waits: shares area a with item 950")`, `waiting("p1/950")`, `w("p1","901","waits: shares area a with item 950")`, `start("p1","901","fresh",101)`, `end("p1","901","exit 0",101)`, `IDLE`; `times("gather")` is `[0, 30000, 60000, 90000, 91000]`.
6. Which reasons print, with `--once`.
   - `sp = spec(&[now("p1","901"), now("p1","902"), now("p1","903"), now("p2","951"), now("p1","904"), now("p3","961"), now("p1","906"), now("p5","981"), now("p6","991"), QueueEntry::new("p1","905",QueueList::Next)], &[pj("p1"), pj("p2"), pj("p3"), pj("p6")], 2)`. `p5` is not among the projects.
   - Facts always `QueueFactsRead::new(vec![pf("p1", vec![d("901","a"), d("902","b"), d("903","c"), d("904","a"), d("905","a"), d("906","q").with_branch()]), pf("p2", vec![d("951","x")]).with_stale_base(), pf("p3", vec![d("961","z")])])`. `p6` has no facts.
   - Ends: `901` and `902` at 1 000, `Code(0)`.
   - In that plan `903` waits `ProjectLimit`, `951` `StaleBase`, `904` `AreaHeld`, `961` `OverallLimit`, `906` waits for a person (`BranchExists`, fact 11), `981` `UnknownProject`, `991` `NoFacts` and `905` `NotInNow`.
   - `f.run_waits(&sp, true)` is `Ok(Once)` with lines exactly `start("p1","901","fresh",101)`, `start("p1","902","fresh",102)`, `w("p1","904","waits: shares area a with item 901")`, `w("p5","981","waits: unknown project")`, `w("p6","991","waits: no facts")`, `end("p1","901","exit 0",101)`, `end("p1","902","exit 0",102)`, `ONCE`.
7. A plan that fails closed prints none and keeps what it printed. `sp = spec(&[now("p1","901")], &[pj("p1"), pj("p2")], 2)`.
   - `held`: before 30 000 `held(&[("p1","950")])`; before 60 000 `held(&[("p1","951")])`; before 90 000 `held(&[("p1","950")])`; then `held(&[])`.
   - Facts: before 30 000 `QueueFactsRead::new(vec![pf("p1", vec![d("901","a"), lock("950","a")])])`; before 60 000 `QueueFactsRead::new(vec![pf("p1", vec![d("901","a"), lock("951","a")])]).with_problem("p2", "x")`; before 90 000 `QueueFactsRead::new(vec![pf("p1", vec![d("901","a"), lock("950","a")])])`; then `QueueFactsRead::new(vec![pf("p1", vec![d("901","a")])])`.
   - Ends: `901` at 91 000, `Code(0)`.
   - `f.run_waits(&sp, false)` is `Ok(Idle)` with lines exactly `w("p1","901","waits: shares area a with item 950")`, `waiting("p1/950")`, `orq queue: project p2 cannot be read: x; nothing fresh starts while it cannot`, `start("p1","901","fresh",101)`, `end("p1","901","exit 0",101)`, `IDLE`; `times("gather")` is `[0, 30000, 60000, 90000, 91000]`.
   - A loop that printed during the unread plan would add a line for item `951`; a loop that forgot there would print the `950` line again at 60 000.
8. A plan whose spawn fails prints none (a control). `sp` and facts as in criterion 2; `spawn_errors` maps `903` to `fail("child", "x")`; ends `901` at 1 000, `Code(0)`. `f.run_waits(&sp, false)` is `Err(r)` with lines exactly `start("p1","901","fresh",101)`, `orq queue: p1 903 cannot start: child failed: x; this orq queue starts nothing more`, `end("p1","901","exit 0",101)`. `r.text()` is `orq refused: orq queue stopped starting items: it could not start p1 903`, `Why: child failed: x`, `NEXT`, joined by newlines.
9. With the stale-base gate, the lines come from the plan after the fetch, after item 031's line and the starts.
   - `sp = spec(&[now("p1","901"), now("p1","902"), now("p1","903"), now("p2","951"), now("p2","952")], &[pj("p1"), pj("p2")], 4)`.
   - Facts always `QueueFactsRead::new(vec![pf("p1", vec![d("901","a"), resume(), d("903","a")]), pf("p2", vec![d("951","x"), d("952","x")])]).with_base("p2", Ok(BaseState::NoOrigin))` (`resume()` is item `902`, area `b`, with a worktree).
   - Ends: `902` and `951` at 1 000, `Code(0)`.
   - `run_fetch_waits(&f, &sp, true, |_, _| Ok(BaseState::Behind(2)))` is `Ok(Once)` with lines exactly `stale("p1", 2)`, `start("p1","902","resume",101)`, `start("p2","951","fresh",102)`, `w("p2","952","waits: shares area x with item 951")`, `end("p1","902","exit 0",101)`, `end("p2","951","exit 0",102)`, `ONCE`.
   - `only(&f, "fetch")` is exactly `["fetch@0 p1 main"]`: `p2` is `NoOrigin`, so it is not fetched.
   - The plan before the fetch had `903` waiting for area `a` held by `901`; after the fetch both are `StaleBase`, so neither prints a wait line.

### In `orq-adapter-shipcraft` (`crates/orq-adapter-shipcraft/tests/shipcraft_session_marker.rs`)

The file reaches `fixtures/run_support.rs` as `shipcraft_pr.rs` does. The fake `shipcraft` is written with `Case::script`. On each call it appends `$1` and a newline to `<root>/calls` and writes `/usr/bin/env`'s output to `<root>/env-$1`. Then, for `pr`, it exits 0; for `status`, it prints the adapter's `status.txt` fixture and exits 0; for `red`, it prints the adapter's `red-stdout.txt` fixture and exits 0. `marker(c, call)` is the lines of `<root>/env-<call>` that start with `ORQ_SESSION=`. `own()` is `std::env::var_os("ORQ_SESSION")` as a one-line list `ORQ_SESSION=<value>`, or empty when unset. The values `marker-a` and `marker-b` are carried by no orq session, so an inherited `ORQ_SESSION` (item 029's hygiene: orq's sessions and the commit hook run with it set) can neither pass nor mask a case.

10. The marker on `pr`. `ShipcraftCli::with_program(&c.project, &fake).with_session_marker("ORQ_SESSION", "marker-a").pr("t", "b\n")` is `Ok(())`, and `marker(c, "pr")` is exactly `["ORQ_SESSION=marker-a"]`. In a new `Case`, `.with_session_marker("ORQ_SESSION", "")` gives `["ORQ_SESSION=1"]`. In a third, `.with_session_marker("ORQ_SESSION", "x").with_session_marker("ORQ_SESSION", "marker-b")` gives `["ORQ_SESSION=marker-b"]`.
11. Nothing else changes (a control). With `.with_session_marker("ORQ_SESSION", "marker-a")`, `status()` and `red()` are `Ok(_)`, and `marker(c, "status")` and `marker(c, "red")` each equal `own()`. Without the builder, in a new `Case`, `pr("t", "b\n")` is `Ok(())` and `marker(c, "pr")` equals `own()`.

### In `orq-cli`, the marker through `orq run` (`crates/orq-cli/tests/run_pr_session_marker.rs`)

12. The file copies `crates/orq-cli/tests/run_pr.rs` from its first line up to, not including, its first `#[test]`, with `#![allow(dead_code)]` at its top and the imports its cases do not use removed. Three changes in the copy:
    - in `prepare`, the first argument of the `shipcraft` script's `format!`, `record(c, "shipcraft")`, becomes `&format!("{}printf '%s %s\\n' \"$1\" \"${{ORQ_SESSION-unset}}\" >> {}\n", record(c, "shipcraft"), quote(&c.root.join("marker")))` (with the `&`: a bare `format!` inside the outer `format!` fails clippy's `format_in_format_args` under `-D warnings`);
    - `command(c)` becomes `command(c, item)`, with `item` in place of the literal `"002"` of its `args`;
    - `invoke` is removed (it calls `command(c)`, and no case of this file uses it).
    Two cases, one with the item given as `"002"` and one as `ITEM` (the item file's path, as item 029's `run_session_marker.rs` does). Each: `prepare(&c, "approved")`, then `command(&c, item).env("ORQ_SESSION", "outer-marker").output()`: exit 0, and `read(&c, "marker")` is exactly `status outer-marker\nred outer-marker\nstatus outer-marker\nstatus outer-marker\npr 002\n`.

### In `orq-cli`, the queue (`crates/orq-cli/tests/queue_wait_lines.rs`)

The file copies `crates/orq-cli/tests/queue.rs` from its first line up to, not including, its first `#[test]` (its `Fixture`, fakes and helpers; each child has `ORQ_SESSION` removed), with `#![allow(dead_code)]` at its top and the imports its cases do not use removed. A child's fake `shipcraft` writes `hold/item-<id>.pid`, so these cases do not call `f.no_children()`.

13. A wait line with real locks. `f.project(&[("901","a"), ("902","b")])`, `f.queue(&["901","902"])`, `let _held = f.hold_item("a")` (item lock `p1/950`, area `a`). `f.run(true)`: `ok(&out)`, and stdout's lines are exactly `f.start("902", n)`, `orq queue: p1 901 waits: shares area a with item 950`, `f.end("902", n)`, `ONCE`, with `n` = `pid` of the first line.

### In `orq-cli`, the changed locked cases

14. Item 030's `held_ids_outside_now_and_unreadable_projects_block_fresh_cli_starts` (`crates/orq-cli/tests/queue.rs`) keeps its name, fixtures and every other check. In its first fixture, `assert_eq!(text(&out.stdout), format!("{ONCE}\n"));` becomes `assert_eq!(text(&out.stdout), format!("orq queue: p1 901 waits: shares area a with item 950\n{ONCE}\n"));`. Its second fixture fails closed, so it prints no wait line and does not change. Nothing else in `queue.rs` changes.
15. Item 032's `moving_running_now_item_to_later_retains_child_and_area_until_it_ends` (`crates/orq-cli/tests/queue_restart.rs`) keeps its name, fixtures and every other check. Right after `let f = Fixture::new("032-later");` it gains `let wl = "orq queue: p1 904 waits: shares area a with item 901".to_string();`. Then:
    - the `q.until("902 ended", ..)` condition `ls.len() == 3 && ls[2] == f.end("902", n2)` becomes `ls.len() == 4 && ls[2..4].contains(&f.end("902", n2)) && ls[2..4].contains(&wl)`;
    - `assert_eq!(ls.len(), 7);` becomes `assert_eq!(ls.len(), 8);`, and `let n4 = pid(&ls[4]);` becomes `let n4 = pid(&ls[5]);`;
    - the one `assert_eq!(ls, [...])` of the final lines becomes three checks: `assert_eq!(ls[..2], [f.start("901", n1), f.start("902", n2)]);`, `assert!(ls[2..4] == [f.end("902", n2), wl.clone()] || ls[2..4] == [wl.clone(), f.end("902", n2)]);` and `assert_eq!(ls[4..], [f.end("901", n1), f.start("904", n4), f.end("904", n4), f.idle()]);`.
    A 30 s tick between the rename and `902`'s end prints `wl` first; either order passes, nothing else does. Nothing else in `queue_restart.rs` changes.

### Locked cases the change could affect

Two change in place (criteria 14 and 15). None else is expected to fail (fact 8):
- items 030, 031 and 032's core files `queue_loop.rs` (11), `queue_stale_base.rs` (8) and `queue_stop.rs` (12): they never call `with_wait_lines` (fact 8). Item 030's `idle_waits_for_a_working_lock_listing_and_passes_held_ids_to_gather` still pins that a listing that fails keeps the queue from starting fresh items and from ending;
- item 030's other `queue.rs` cases: #20 has no entry; #22 has one entry, which ends as `StartedAlready`; #23's third item waits for the project limit (no line), and its other lines are unchanged; #21's second fixture fails closed (no wait line);
- `queue_restart.rs`'s other case, `killed_queue_adopts_item_lock_before_worktree_and_duplicate_refuses`: one entry, which is `Running` from its held item lock;
- `queue_signals.rs` (4), `queue_resume.rs` (1), `queue_slots.rs` (1) and `queue_stale_base.rs` (7) in `orq-cli`: their waits are limits, `StartedAlready` or `StaleBase`, or they have one entry;
- item 028's `status.rs` (14) and `status_view.rs` (9), and item 031's `status_stale_base.rs` (4) and `status_base.rs` (1): `status_entry` calls `wait_reason_text` and its texts do not change;
- `shipcraft_pr.rs`, `shipcraft_pr_temp.rs`, `shipcraft_cli.rs`, `shipcraft_fix.rs`, `shipcraft_phase.rs`: no case calls the builder, so `pr` sets nothing;
- `run_pr.rs`, `run_session_marker.rs` and every `orq run` case: `shipcraft pr` gets one more variable, which no locked fake reads (fact 8);
- `orq-arch`'s blueprint case: no crate or dependency changes;
- `crates/orq-adapter-item-files/tests/item_areas.rs`'s `real_items_load_and_item_023_declares_item_files_while_old_fixtures_hold_whole`: this file loads with `Area: queue, shipcraft` (fact 12).

## Expected size

15 criteria: 13 new and 2 changed. Criterion 12 is two cases. The RED may split criterion 2 into two cases (without, then with the builder) and criterion 10 into three (one per value). So 14 to 17 new cases and 2 changed cases, at most 19 (683 locked cases at 936b829, so 697 to 700 after).
- Controls that pass before the GREEN (fact 10): criteria 8 and 11, and the first half of criterion 2.
- Every other case fails before the GREEN: criterion 1 on `None`; the second half of criterion 2 and criteria 3 to 7 and 9 on a missing wait line; criterion 10 on the missing variable; criterion 12 on `pr outer-marker`; criterion 13 on the missing wait line; criteria 14 and 15 on the missing line (criterion 15 after its 30 s wait).

Budget per criterion:
- criteria 1 to 9 (core, wait lines): 1 each, at most 2 for criterion 2 (at most 10);
- criteria 10 and 11 (adapter): 1 each, at most 3 for criterion 10 (at most 4);
- criteria 12 and 13 (binary): 2 and 1 (3);
- criteria 14 and 15 (changed): 1 each (2).

That is at most 19, within the 24 this item allows. The core cases run on item 030's fake clock in milliseconds. The binary cases run the real `orq` with real git and a fake `shipcraft`: criterion 13 takes about a second, criterion 12 a second or two per case. If the RED cannot cover a criterion within its budget, it stops before `shipcraft red` and reports.
